//! Compiled (binary) models: a 32-bit memory dump. After a 12-byte header
//! (zero, raw data offset, raw data size), "pointers" in the model section
//! are offsets from byte 12 and vertex data offsets are from the raw data.
//! A node's type is only in its flags (+0x6C); function pointers, parent
//! pointers and padding hold garbage in EE-compiled files and are ignored.
//! Every offset is bounds-checked. Layout: `docs/research/notes_models.md`
//! §B, from nwnmdlcomp's headers, checked on every compiled model in the
//! game.

use std::cell::Cell;
use std::collections::{HashMap, HashSet};

use mg_core::bin::{CopyBudget, slice};

use crate::ctrl::{self, flags};
use crate::{
    AabbEntry, AnimMesh, AnimMeshSets, AnimNode, Animation, Classification, Controller, Dangly,
    Emitter, Face, Light, MdlError, Mesh, MeshExtra, Model, Node, NodeKind, Reference, Skin, Vec3,
};

/// The most nodes a model (or animation) may have; guards against loops.
const MAX_NODES: usize = 100_000;

/// What a node read copies besides its arrays (the node itself, its
/// mesh's fixed fields), charged to the copy budget per node walked.
const NODE_COST: usize = 512;

struct Bin<'a> {
    data: &'a [u8],
    /// Model data base (file offset 12).
    m: usize,
    /// Raw data base.
    r: usize,
    /// Bytes copied out so far: meshes may share one vertex stream, and
    /// animations one node tree.
    budget: Cell<CopyBudget>,
}

fn err(what: impl Into<String>) -> MdlError {
    MdlError::Binary(what.into())
}

impl<'a> Bin<'a> {
    fn bytes(&self, at: usize, n: usize) -> Result<&'a [u8], MdlError> {
        slice(self.data, at, n).map_err(|_| err(format!("{n} bytes at {at:#x} are past the end")))
    }

    /// The `N` bytes at model offset `off`.
    #[inline]
    fn fixed<const N: usize>(&self, off: usize) -> Result<[u8; N], MdlError> {
        Ok(self.bytes(self.m.saturating_add(off), N)?.try_into().expect("N bytes"))
    }

    /// Charges `n` bytes about to be copied out to the budget.
    fn charge(&self, n: usize) -> Result<(), MdlError> {
        let mut budget = self.budget.get();
        budget.charge(n).map_err(|e| err(e.to_string()))?;
        self.budget.set(budget);
        Ok(())
    }

    fn u8(&self, off: usize) -> Result<u8, MdlError> {
        Ok(self.fixed::<1>(off)?[0])
    }
    fn u16(&self, off: usize) -> Result<u16, MdlError> {
        Ok(u16::from_le_bytes(self.fixed(off)?))
    }
    fn u32(&self, off: usize) -> Result<u32, MdlError> {
        Ok(u32::from_le_bytes(self.fixed(off)?))
    }
    fn f32(&self, off: usize) -> Result<f32, MdlError> {
        Ok(f32::from_bits(self.u32(off)?))
    }
    fn vec3(&self, off: usize) -> Result<Vec3, MdlError> {
        Ok([self.f32(off)?, self.f32(off + 4)?, self.f32(off + 8)?])
    }

    /// A NUL-terminated name in a fixed field (garbage after the NUL).
    fn name(&self, off: usize, n: usize) -> Result<String, MdlError> {
        let b = self.bytes(self.m + off, n)?;
        let end = b.iter().position(|&c| c == 0).unwrap_or(n);
        Ok(b[..end].iter().map(|&c| c as char).collect())
    }

    /// A texture or model name: lower case, `None` for empty or `NULL`.
    fn resname(&self, off: usize, n: usize) -> Result<Option<String>, MdlError> {
        let s = self.name(off, n)?.to_ascii_lowercase();
        Ok((!s.is_empty() && s != "null").then_some(s))
    }

    /// A NUL-terminated name at an absolute offset (lower case, at most 64
    /// bytes).
    fn cstr_at(&self, abs: usize) -> Result<String, MdlError> {
        let tail =
            self.data.get(abs..).ok_or_else(|| err(format!("name at {abs:#x} is past the end")))?;
        let tail = &tail[..tail.len().min(64)];
        let end = tail.iter().position(|&c| c == 0).unwrap_or(tail.len());
        Ok(tail[..end].iter().map(|&c| (c as char).to_ascii_lowercase()).collect())
    }

    /// An array header: (offset, count), the count checked against the data
    /// for elements of `size` bytes.
    fn array(&self, off: usize, size: usize) -> Result<(usize, usize), MdlError> {
        let offset = self.u32(off)? as usize;
        let count = self.u32(off + 4)? as usize;
        if count == 0 {
            return Ok((0, 0));
        }
        let len = count.saturating_mul(size.max(1));
        self.bytes(self.m + offset, len)?;
        // Arrays may be shared (one face list for many meshes): what is
        // read from them is charged where it is read.
        self.charge(len)?;
        Ok((offset, count))
    }

    /// `n` raw bytes at absolute offset `at`, charged to the budget (they
    /// are about to be copied).
    fn copied(&self, at: usize, n: usize) -> Result<&'a [u8], MdlError> {
        let b = self.bytes(at, n)?;
        self.charge(n)?;
        Ok(b)
    }

    fn f32s(&self, base: usize, count: usize) -> Result<Vec<f32>, MdlError> {
        let b = self.copied(base, count.checked_mul(4).ok_or_else(|| err("count overflow"))?)?;
        Ok(b.as_chunks::<4>().0.iter().map(|c| f32::from_le_bytes(*c)).collect())
    }

    /// A raw-data stream, `None` for the 0xFFFFFFFF null.
    fn raw(&self, off: usize) -> Result<Option<usize>, MdlError> {
        let p = self.u32(off)?;
        Ok((p != u32::MAX).then_some(self.r + p as usize))
    }

    /// Decode a raw vector stream directly into the mesh's arrays.
    fn vectors<const N: usize>(&self, at: usize, count: usize) -> Result<Vec<[f32; N]>, MdlError> {
        let len = count.checked_mul(N * 4).ok_or_else(|| err("count overflow"))?;
        let floats = self.copied(at, len)?.as_chunks::<4>().0;
        Ok(floats.as_chunks::<N>().0.iter().map(|v| v.map(f32::from_le_bytes)).collect())
    }

    fn controllers(&self, node: usize, node_flags: u32) -> Result<Vec<Controller>, MdlError> {
        let (keys, nkeys) = self.array(node + 0x54, 12)?;
        let (data_off, ndata) = self.array(node + 0x60, 4)?;
        let data = if ndata > 0 { self.f32s(self.m + data_off, ndata)? } else { Vec::new() };
        // By name, where in `out`: a repeated controller takes the place
        // at the end and empties the earlier one.
        let mut out: Vec<Option<Controller>> = Vec::with_capacity(nkeys);
        let mut place: HashMap<String, usize> = HashMap::new();
        for i in 0..nkeys {
            let k = keys + i * 12;
            let id = self.u32(k)?;
            let rows = self.u16(k + 4)? as usize;
            let time_at = self.u16(k + 6)? as usize;
            let value_at = self.u16(k + 8)? as usize;
            let cols = self.u8(k + 10)? as i8;
            // −1 means no values; 0x10 marks Bézier keys, whose keys hold
            // their value and two handles (as the game's compiler writes
            // them; no game model has any).
            let bezier = cols >= 0 && cols & 0x10 != 0;
            let columns = if cols < 0 { 0 } else { (cols & 0x0F) as usize };
            let name = ctrl::name(node_flags, id);
            let times = data.get(time_at..time_at + rows).map(<[f32]>::to_vec).unwrap_or_default();
            let stride = if bezier { columns * 3 } else { columns };
            // A declared column count past the data (one light's colour
            // claims 4): fall back to the controller's own.
            let (columns, stride) = match ctrl::columns(node_flags, &name) {
                Some(c) if !bezier && value_at + rows * columns > data.len() => (c, c),
                _ => (columns, stride),
            };
            let keyed = data.get(value_at..value_at + times.len() * stride);
            // Every key record may point at the same floats: what each
            // copies of them is charged, as a shared vertex stream is.
            let copied = if keyed.is_some() { times.len() * (1 + stride) } else { times.len() };
            self.charge(copied * 4)?;
            let (times, values, handles) = match keyed {
                Some(v) if bezier && columns > 0 => {
                    let mut values = Vec::with_capacity(times.len() * columns);
                    let mut handles = Vec::with_capacity(times.len() * columns * 2);
                    for key in v.chunks_exact(stride) {
                        values.extend_from_slice(&key[..columns]);
                        handles.extend_from_slice(&key[columns..]);
                    }
                    (times, values, handles)
                }
                Some(v) => (times, v.to_vec(), Vec::new()),
                None => (Vec::new(), Vec::new(), Vec::new()),
            };
            // A repeated controller (fx_flame01's light has two shadow
            // radii) replaces the earlier one, as a repeated ASCII keyword
            // does.
            if let Some(earlier) = place.insert(name.clone(), out.len()) {
                out[earlier] = None;
            }
            out.push(Some(Controller { name, times, values, columns, handles }));
        }
        Ok(out.into_iter().flatten().collect())
    }

    fn children(&self, node: usize) -> Result<Vec<usize>, MdlError> {
        let (at, n) = self.array(node + 0x48, 4)?;
        (0..n).map(|i| Ok(self.u32(at + i * 4)? as usize)).collect()
    }

    /// Walks a node tree in pre-order: (offset, parent index).
    fn walk(&self, root: usize) -> Result<Vec<(usize, Option<usize>)>, MdlError> {
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        let mut stack = vec![(root, None)];
        while let Some((off, parent)) = stack.pop() {
            if !seen.insert(off) || out.len() >= MAX_NODES {
                return Err(err(format!("node tree loops or is too large at {off:#x}")));
            }
            self.charge(NODE_COST)?;
            let index = out.len();
            out.push((off, parent));
            for c in self.children(off)?.into_iter().rev() {
                stack.push((c, Some(index)));
            }
        }
        Ok(out)
    }

    fn mesh(&self, n: usize, node_flags: u32) -> Result<Mesh, MdlError> {
        let mut m = Mesh {
            diffuse: self.vec3(n + 0xAC)?,
            ambient: self.vec3(n + 0xB8)?,
            specular: self.vec3(n + 0xC4)?,
            shininess: self.f32(n + 0xD0)?,
            shadow: self.u32(n + 0xD4)? != 0,
            beaming: self.u32(n + 0xD8)? != 0,
            render: self.u32(n + 0xDC)? != 0,
            transparency_hint: self.u32(n + 0xE0)?,
            tilefade: self.u32(n + 0x1E8)?,
            rotate_texture: self.u8(n + 0x265)? != 0,
            // The game's compiler: 1 `None`, 2 `NormalAndSpecMapped`, 3
            // `NormalTangents` (other values: none given).
            renderhint: match self.u32(n + 0xE4)? {
                1 => Some("none".into()),
                2 => Some("normalandspecmapped".into()),
                3 => Some("normaltangents".into()),
                _ => None,
            },
            ..Default::default()
        };
        // The fourth slot holds the `materialname`: the game's compiler
        // writes it there (and drops `texture3`).
        for (i, t) in m.textures.iter_mut().take(3).enumerate() {
            *t = self.resname(n + 0xE8 + 64 * i, 64)?;
        }
        m.material = self.resname(n + 0xE8 + 64 * 3, 64)?;
        let count = self.u16(n + 0x230)? as usize;
        if let Some(at) = self.raw(n + 0x22C)?.filter(|_| count > 0) {
            m.vertices = self.vectors::<3>(at, count)?;
        }
        let count = m.vertices.len();
        if count > 0 {
            for (i, uv) in m.uvs.iter_mut().enumerate() {
                if let Some(at) = self.raw(n + 0x234 + 4 * i)? {
                    *uv = self.vectors::<2>(at, count)?;
                }
            }
            if let Some(at) = self.raw(n + 0x244)? {
                m.normals = self.vectors::<3>(at, count)?;
            }
            if let Some(at) = self.raw(n + 0x248)? {
                let b = self.copied(at, count * 4)?;
                m.colors = b.as_chunks::<4>().0.to_vec();
            }
            // With a render hint, the game's compiler stores tangents and
            // the bitangents' signs in what 1.69 files use for water's
            // "bump map animation" streams 4 and 6.
            if m.renderhint.as_deref().is_some_and(|h| h != "none")
                && let (Some(t), Some(h)) = (self.raw(n + 0x258)?, self.raw(n + 0x260)?)
            {
                let tangents = self.vectors::<3>(t, count)?;
                let signs = self.f32s(h, count)?;
                m.tangents =
                    tangents.iter().zip(&signs).map(|(t, &s)| [t[0], t[1], t[2], s]).collect();
            }
        }
        let (faces, nfaces) = self.array(n + 0x78, 32)?;
        let read: Vec<Face> = (0..nfaces)
            .map(|i| {
                let f = faces + i * 32;
                let v = [self.u16(f + 0x1A)?, self.u16(f + 0x1C)?, self.u16(f + 0x1E)?];
                Ok(Face { vertices: v.map(u32::from), material: self.u32(f + 0x10)? })
            })
            .collect::<Result<_, MdlError>>()?;
        // A face naming a vertex past the count is left out, as the text
        // reader leaves it out; the index list, made for the faces as they
        // were, is then not drawn either. A walkmesh's tree names its
        // faces by number, so there it is kept in its place with no area,
        // on a vertex of its own the mesh has (else the first): each leaf
        // still names its face. A walkmesh with no vertices keeps no tree.
        let walkmesh = node_flags & flags::AABB != 0;
        let mut sound = true;
        m.faces = read
            .into_iter()
            .filter_map(|f| {
                if f.vertices.iter().all(|&v| (v as usize) < count) {
                    return Some(f);
                }
                sound = false;
                let on = f.vertices.into_iter().find(|&v| (v as usize) < count).unwrap_or(0);
                (walkmesh && count > 0).then_some(Face { vertices: [on; 3], ..f })
            })
            .collect();
        if sound {
            m.drawn = self.drawn(n, &m.vertices, &m.faces);
        }
        let tree_left_out = walkmesh && count == 0 && nfaces > 0;
        m.source = (0..count as u32).collect();
        m.source_uv = m.source.clone();
        m.extra = if node_flags & flags::SKIN != 0 {
            MeshExtra::Skin(self.skin(n, count)?)
        } else if node_flags & flags::DANGLY != 0 {
            let (at, k) = self.array(n + 0x270, 4)?;
            MeshExtra::Dangly(Dangly {
                constraints: if k > 0 { self.f32s(self.m + at, k)? } else { Vec::new() },
                displacement: self.f32(n + 0x27C)?,
                tightness: self.f32(n + 0x280)?,
                period: self.f32(n + 0x284)?,
            })
        } else if node_flags & flags::ANIM != 0 {
            MeshExtra::Anim(AnimMesh { sample_period: self.f32(n + 0x270)? })
        } else if node_flags & flags::AABB != 0 {
            // No tree where the pointer is null (a walkmesh without faces,
            // as Moonglow's compiler writes it): offset 0 is the model's
            // header, not an entry.
            MeshExtra::Aabb(match self.u32(n + 0x270)? as usize {
                _ if tree_left_out => Vec::new(),
                0 => Vec::new(),
                root => self.aabb(root)?,
            })
        } else {
            MeshExtra::None
        };
        Ok(m)
    }

    /// The mesh's index list (what the game draws), when it differs from the
    /// faces (more triangles or handedness seam split copies) and is sound
    /// (whole triangles matching each face's vertices); else nothing, and the
    /// faces are drawn. Most files' lists repeat their faces; EE files also
    /// have empty ones, and counts that are an allocated size.
    fn drawn(&self, n: usize, vertices: &[Vec3], faces: &[Face]) -> Vec<[u32; 3]> {
        let list = || -> Option<Vec<[u32; 3]>> {
            let (counts, k) = self.array(n + 0x204, 4).ok()?;
            let (lists, l) = self.array(n + 0x210, 4).ok()?;
            if k != 1 || l != 1 {
                return None;
            }
            let indices = self.u32(counts).ok()? as usize;
            if !indices.is_multiple_of(3) || indices / 3 < faces.len() {
                return None;
            }
            let at = self.raw(lists).ok()??;
            let b = self.copied(at, indices.checked_mul(2)?).ok()?;
            let drawn = b
                .as_chunks::<2>()
                .0
                .as_chunks::<3>()
                .0
                .iter()
                .map(|tri| tri.map(|v| u32::from(u16::from_le_bytes(v))));
            // Most lists repeat the faces. Compare before allocating one.
            if drawn.len() == faces.len() && drawn.clone().eq(faces.iter().map(|f| f.vertices)) {
                return None;
            }
            let mut out = Vec::with_capacity(drawn.len());
            for (i, tri) in drawn.enumerate() {
                for (k, v) in tri.into_iter().enumerate() {
                    let point = vertices.get(v as usize)?;
                    if let Some(face) = faces.get(i)
                        && v != face.vertices[k]
                        && vertices.get(face.vertices[k] as usize) != Some(point)
                    {
                        return None;
                    }
                }
                out.push(tri);
            }
            Some(out)
        };
        list().unwrap_or_default()
    }

    fn skin(&self, n: usize, count: usize) -> Result<Skin, MdlError> {
        let mut skin = Skin::default();
        let map_at = self.u32(n + 0x284)? as usize;
        let map_len = self.u32(n + 0x288)? as usize;
        let map = self.copied(self.m + map_at, map_len.saturating_mul(2))?;
        let mut mapped = Vec::new();
        for (node, c) in map.as_chunks::<2>().0.iter().enumerate() {
            let bone = i16::from_le_bytes(*c);
            if bone >= 0 {
                let b = bone as usize;
                if skin.bones.len() <= b {
                    skin.bones.resize(b + 1, 0);
                    mapped.resize(b + 1, false);
                }
                skin.bones[b] = node;
                mapped[b] = true;
            }
        }
        if let (Some(w), Some(r)) = (self.raw(n + 0x27C)?, self.raw(n + 0x280)?) {
            let weights = self.f32s(w, count * 4)?;
            let refs = self.copied(r, count * 8)?;
            skin.weights = (0..count)
                .map(|v| {
                    let mut out = [(0u16, 0.0f32); 4];
                    for (j, o) in out.iter_mut().enumerate() {
                        let at = (v * 4 + j) * 2;
                        let bone = i16::from_le_bytes([refs[at], refs[at + 1]]);
                        // A few skins (c_wings2) weight bones that map to no
                        // node: those vertices are weighed by none, and the
                        // renderer draws none of their faces, as the client.
                        if bone >= 0 && mapped.get(bone as usize).copied().unwrap_or(false) {
                            *o = (bone as u16, weights[v * 4 + j]);
                        }
                    }
                    out
                })
                .collect();
        }
        let (q, nq) = self.array(n + 0x28C, 16)?;
        let (t, nt) = self.array(n + 0x298, 12)?;
        for i in 0..nq.min(nt) {
            // Stored w, x, y, z.
            let w = self.f32(q + i * 16)?;
            let v = self.vec3(q + i * 16 + 4)?;
            skin.inverse_bind.push(([v[0], v[1], v[2], w], self.vec3(t + i * 12)?));
        }
        Ok(skin)
    }

    fn aabb(&self, root: usize) -> Result<Vec<AabbEntry>, MdlError> {
        let mut out = Vec::new();
        let mut stack = vec![root];
        let mut seen = HashSet::new();
        while let Some(e) = stack.pop() {
            if e == 0 && !out.is_empty() || !seen.insert(e) || out.len() > MAX_NODES * 4 {
                continue;
            }
            self.charge(std::mem::size_of::<AabbEntry>())?;
            out.push(AabbEntry {
                min: self.vec3(e)?,
                max: self.vec3(e + 12)?,
                face: self.u32(e + 0x20)? as i32,
            });
            let (left, right) = (self.u32(e + 0x18)? as usize, self.u32(e + 0x1C)? as usize);
            if right != 0 {
                stack.push(right);
            }
            if left != 0 {
                stack.push(left);
            }
        }
        Ok(out)
    }

    fn light(&self, n: usize) -> Result<Light, MdlError> {
        let floats = |off| -> Result<Vec<f32>, MdlError> {
            let (at, k) = self.array(off, 4)?;
            if k == 0 { Ok(Vec::new()) } else { self.f32s(self.m + at, k) }
        };
        let (shifts, ns) = self.array(n + 0x98, 12)?;
        let (names, nn) = self.array(n + 0xA4, 4)?;
        Ok(Light {
            flare_radius: self.f32(n + 0x70)?,
            flare_sizes: floats(n + 0x80)?,
            flare_positions: floats(n + 0x8C)?,
            flare_color_shifts: (0..ns)
                .map(|i| self.vec3(shifts + i * 12))
                .collect::<Result<_, _>>()?,
            flare_textures: (0..nn)
                .map(|i| self.cstr_at(self.m + self.u32(names + i * 4)? as usize))
                .collect::<Result<_, MdlError>>()?,
            priority: self.u32(n + 0xB0)?,
            ambient_only: self.u32(n + 0xB4)? != 0,
            dynamic_type: self.u32(n + 0xB8)?,
            affect_dynamic: self.u32(n + 0xBC)? != 0,
            shadow: self.u32(n + 0xC0)? != 0,
            generate_flare: self.u32(n + 0xC4)? != 0,
            fading: self.u32(n + 0xC8)? != 0,
        })
    }

    fn emitter(&self, n: usize) -> Result<Emitter, MdlError> {
        Ok(Emitter {
            deadspace: self.f32(n + 0x70)?,
            blast_radius: self.f32(n + 0x74)?,
            blast_length: self.f32(n + 0x78)?,
            xgrid: self.u32(n + 0x7C)?,
            ygrid: self.u32(n + 0x80)?,
            spawntype: self.u32(n + 0x84)?,
            update: self.name(n + 0x88, 32)?,
            render: self.name(n + 0xA8, 32)?,
            blend: self.name(n + 0xC8, 32)?,
            texture: self.resname(n + 0xE8, 64)?,
            chunk: self.resname(n + 0x128, 16)?,
            two_sided: self.u32(n + 0x138)? != 0,
            looping: self.u32(n + 0x13C)? != 0,
            render_order: u32::from(self.u16(n + 0x140)?),
            flags: self.u32(n + 0x144)?,
        })
    }

    fn kind(&self, n: usize, node_flags: u32) -> Result<NodeKind, MdlError> {
        Ok(if node_flags & flags::MESH != 0 {
            NodeKind::Mesh(Box::new(self.mesh(n, node_flags)?))
        } else if node_flags & flags::LIGHT != 0 {
            NodeKind::Light(self.light(n)?)
        } else if node_flags & flags::EMITTER != 0 {
            NodeKind::Emitter(self.emitter(n)?)
        } else if node_flags & flags::REFERENCE != 0 {
            NodeKind::Reference(Reference {
                model: self.resname(n + 0x70, 64)?,
                reattachable: self.u32(n + 0xB0)? != 0,
            })
        } else if node_flags & flags::CAMERA != 0 {
            NodeKind::Camera
        } else {
            NodeKind::Dummy
        })
    }

    fn animation(
        &self,
        a: usize,
        vertex_counts: &[(String, usize)],
    ) -> Result<Animation, MdlError> {
        let mut anim = Animation {
            name: self.name(a + 0x08, 64)?,
            length: self.f32(a + 0x70)?,
            transtime: self.f32(a + 0x74)?,
            animroot: self.name(a + 0x78, 64)?,
            ..Default::default()
        };
        let (ev, nev) = self.array(a + 0xB8, 36)?;
        for i in 0..nev {
            anim.events.push((self.f32(ev + i * 36)?, self.name(ev + i * 36 + 4, 32)?));
        }
        let root = self.u32(a + 0x48)? as usize;
        if root == 0 {
            return Ok(anim);
        }
        for (off, parent) in self.walk(root)? {
            let node_flags = self.u32(off + 0x6C)?;
            let name = self.name(off + 0x20, 32)?;
            let mut node = AnimNode {
                controllers: self.controllers(off, node_flags)?,
                part: Some(self.u32(off + 0x1C)? as i32),
                parent,
                ..Default::default()
            };
            if node_flags & flags::ANIM != 0 && node_flags & flags::MESH != 0 {
                let vsets = self.u32(off + 0x2A0)? as usize;
                let tsets = self.u32(off + 0x2A4)? as usize;
                let own = self.u16(off + 0x230)? as usize;
                let count = if own > 0 {
                    own
                } else {
                    vertex_counts
                        .iter()
                        .find(|(n, _)| n.eq_ignore_ascii_case(&name))
                        .map_or(0, |(_, c)| *c)
                };
                if (vsets > 0 || tsets > 0) && count > 0 {
                    let verts = self.u32(off + 0x298)? as usize;
                    let tverts = self.u32(off + 0x29C)? as usize;
                    let v = if vsets > 0 {
                        self.vectors::<3>(self.m + verts, count * vsets)?
                    } else {
                        Vec::new()
                    };
                    let t = if tsets > 0 {
                        self.vectors::<2>(self.m + tverts, count * tsets)?
                    } else {
                        Vec::new()
                    };
                    // Stored vertex-major: index = vertex × sets + set.
                    node.anim_mesh = Some(AnimMeshSets {
                        sample_period: self.f32(off + 0x270)?,
                        vertex_sets: (0..vsets)
                            .map(|s| (0..count).map(|i| v[i * vsets + s]).collect())
                            .collect(),
                        uv_sets: (0..tsets)
                            .map(|s| (0..count).map(|i| t[i * tsets + s]).collect())
                            .collect(),
                    });
                }
            }
            node.name = name;
            anim.nodes.push(node);
        }
        Ok(anim)
    }
}

/// The reader of a compiled model's bytes; `None` for anything else.
fn bin(data: &[u8]) -> Option<Bin<'_>> {
    if !crate::is_binary(data) {
        return None;
    }
    let raw_offset = u32::from_le_bytes([data[4], data[5], data[6], data[7]]) as usize;
    Some(Bin {
        data,
        m: 12,
        r: 12usize.saturating_add(raw_offset),
        budget: Cell::new(CopyBudget::for_input(data.len())),
    })
}

/// The part number each node of a compiled model holds, its nodes in the
/// order [`read`] gives them (pre-order), and the model's node count:
/// [`PartNumbers::read`](crate::binary_write::PartNumbers::read).
/// `None` for anything else, or a node tree that can't be walked.
pub(crate) fn part_numbers(data: &[u8]) -> Option<(Vec<i32>, u32)> {
    let b = bin(data)?;
    let root = b.u32(0x48).ok()? as usize;
    let nodes = b.walk(root).ok()?;
    let numbers = nodes.iter().map(|&(off, _)| b.u32(off + 0x1C).map(|n| n as i32));
    Some((numbers.collect::<Result<_, _>>().ok()?, b.u32(0x4C).ok()?))
}

/// Reads a compiled model.
pub fn read(data: &[u8]) -> Result<Model, MdlError> {
    let b = bin(data).ok_or_else(|| err("not a compiled model"))?;
    let supermodel = b.resname(0xA8, 64)?;
    let mut model = Model {
        name: b.name(0x08, 64)?,
        supermodel,
        classification: Classification::from_byte(b.u8(0x72)?),
        ignore_fog: b.u8(0x73)? == 0,
        animation_scale: b.f32(0xA4)?,
        part_count: Some(b.u32(0x4C)?),
        ..Default::default()
    };
    let root = b.u32(0x48)? as usize;
    if root == 0 {
        return Err(MdlError::Empty);
    }
    for (off, parent) in b.walk(root)? {
        let node_flags = b.u32(off + 0x6C)?;
        let mut node = Node::new(&b.name(off + 0x20, 32)?, b.kind(off, node_flags)?);
        node.parent = parent;
        node.part = Some(b.u32(off + 0x1C)? as i32);
        node.inherit_color = b.u32(off + 0x18)? != 0;
        for c in b.controllers(off, node_flags)? {
            let row = c.row(0);
            match c.name.as_str() {
                "position" if row.len() == 3 => node.position = [row[0], row[1], row[2]],
                "orientation" if row.len() == 4 => {
                    node.orientation = [row[0], row[1], row[2], row[3]];
                }
                "scale" if row.len() == 1 => node.scale = row[0],
                _ => node.controllers.push(c),
            }
        }
        if let Some(p) = parent {
            let index = model.nodes.len();
            model.nodes[p].children.push(index);
        }
        model.nodes.push(node);
    }
    let vertex_counts: Vec<(String, usize)> = model
        .nodes
        .iter()
        .filter_map(|n| n.mesh().map(|m| (n.name.clone(), m.vertices.len())))
        .collect();
    let (anims, count) = b.array(0x78, 4)?;
    for i in 0..count {
        let at = b.u32(anims + i * 4)? as usize;
        model.animations.push(b.animation(at, &vertex_counts)?);
    }
    Ok(model)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A model section laid out by offset (little-endian).
    #[derive(Default)]
    struct Out(Vec<u8>);

    impl Out {
        fn put(&mut self, at: usize, bytes: &[u8]) {
            if self.0.len() < at + bytes.len() {
                self.0.resize(at + bytes.len(), 0);
            }
            self.0[at..at + bytes.len()].copy_from_slice(bytes);
        }
        fn u32(&mut self, at: usize, v: u32) {
            self.put(at, &v.to_le_bytes());
        }
        fn u16(&mut self, at: usize, v: u16) {
            self.put(at, &v.to_le_bytes());
        }
        fn f32(&mut self, at: usize, v: f32) {
            self.u32(at, v.to_bits());
        }
        fn floats(&mut self, at: usize, v: &[f32]) {
            for (i, x) in v.iter().enumerate() {
                self.f32(at + 4 * i, *x);
            }
        }
        fn name(&mut self, at: usize, s: &str) {
            self.put(at, s.as_bytes());
        }
    }

    /// What `nwmain compilemodel` writes for a mesh with `bitmap tex0`,
    /// `materialname mymaterial` and `renderhint NormalTangents` (the
    /// tangents it generates), and a `positionbezierkey`.
    fn compiled_by_the_game() -> Vec<u8> {
        let mut m = Out::default();
        m.name(0x08, "probe");
        m.u32(0x48, 0x100);
        m.u32(0x78, 0x500);
        m.u32(0x7C, 1);
        m.f32(0xA4, 1.0);
        // The root, with the mesh as its child.
        m.name(0x120, "probe");
        m.u32(0x16C, flags::HEADER);
        m.u32(0x148, 0x1F0);
        m.u32(0x14C, 1);
        m.u32(0x1F0, 0x200);
        let n = 0x200;
        m.name(n + 0x20, "quad");
        m.u32(n + 0x6C, flags::HEADER | flags::MESH);
        m.u32(n + 0x78, 0x480);
        m.u32(n + 0x7C, 1);
        m.u16(0x480 + 0x1C, 1);
        m.u16(0x480 + 0x1E, 2);
        m.u32(n + 0xE4, 3);
        m.name(n + 0xE8, "tex0");
        m.name(n + 0xE8 + 3 * 64, "mymaterial");
        m.u32(n + 0x22C, 0);
        m.u16(n + 0x230, 3);
        for i in 0..4 {
            m.u32(n + 0x234 + 4 * i, u32::MAX);
        }
        m.u32(n + 0x244, 36);
        m.u32(n + 0x248, u32::MAX);
        for i in 0..6 {
            m.u32(n + 0x24C + 4 * i, u32::MAX);
        }
        m.u32(n + 0x258, 72);
        m.u32(n + 0x260, 108);
        m.u32(n + 0x26C, 0);
        // The animation: a Bézier position key (flag 0x10, three columns,
        // the value and two handles).
        m.u32(0x500, 0x510);
        m.name(0x518, "go");
        m.u32(0x558, 0x600);
        m.f32(0x580, 2.0);
        m.name(0x600 + 0x20, "probe");
        m.u32(0x66C, flags::HEADER);
        m.u32(0x654, 0x700);
        m.u32(0x658, 1);
        m.u32(0x700, 8);
        m.u16(0x704, 1);
        m.u16(0x708, 1);
        m.put(0x70A, &[0x13]);
        m.u32(0x660, 0x720);
        m.u32(0x664, 10);
        m.floats(0x720, &[0.0, 1.0, 2.0, 3.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6]);
        m.put(0x7FF, &[0]);
        let mut raw = Out::default();
        raw.floats(0, &[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
        raw.floats(36, &[0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0]);
        raw.floats(72, &[0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0]);
        raw.floats(108, &[-1.0, -1.0, -1.0]);
        let mut file = vec![0; 4];
        file.extend((m.0.len() as u32).to_le_bytes());
        file.extend((raw.0.len() as u32).to_le_bytes());
        file.extend(m.0);
        file.extend(raw.0);
        file
    }

    #[test]
    fn what_the_games_compiler_adds() {
        let model = read(&compiled_by_the_game()).unwrap();
        let mesh = model.nodes[1].mesh().unwrap();
        assert_eq!(mesh.textures[0].as_deref(), Some("tex0"));
        assert_eq!(mesh.textures[3], None);
        assert_eq!(mesh.material.as_deref(), Some("mymaterial"));
        assert_eq!(mesh.renderhint.as_deref(), Some("normaltangents"));
        assert_eq!(mesh.tangents, [[0.0, 1.0, 0.0, -1.0]; 3]);
        let key = &model.animations[0].nodes[0].controllers[0];
        assert_eq!((key.name.as_str(), key.columns), ("position", 3));
        assert_eq!(key.values, [1.0, 2.0, 3.0]);
        assert_eq!(key.handles, [0.1, 0.2, 0.3, 0.4, 0.5, 0.6]);
    }

    /// [`compiled_by_the_game`] with an index list of `indices` on its mesh.
    fn with_index_list(indices: &[u16]) -> Vec<u8> {
        let mut file = Out(compiled_by_the_game());
        let raw = file.0.len() - 12 - u32::from_le_bytes(file.0[4..8].try_into().unwrap()) as usize;
        let n = 12 + 0x200;
        file.u32(n + 0x204, 0x4C0);
        file.u32(n + 0x208, 1);
        file.u32(12 + 0x4C0, indices.len() as u32);
        file.u32(n + 0x210, 0x4C8);
        file.u32(n + 0x214, 1);
        file.u32(12 + 0x4C8, raw as u32);
        let end = file.0.len();
        for (i, v) in indices.iter().enumerate() {
            file.u16(end + 2 * i, *v);
        }
        file.0
    }

    #[test]
    fn an_index_list_longer_than_the_faces_is_what_is_drawn() {
        let mesh = |file: &[u8]| read(file).unwrap().nodes[1].mesh().unwrap().clone();
        // As most files have it: the faces again.
        let m = mesh(&with_index_list(&[0, 1, 2]));
        assert!(m.drawn.is_empty());
        assert_eq!(m.triangles().collect::<Vec<_>>(), [[0, 1, 2]]);
        // The game's compiler: more triangles than faces.
        let m = mesh(&with_index_list(&[0, 1, 2, 2, 1, 0]));
        assert_eq!(m.faces.len(), 1);
        assert_eq!(m.triangles().collect::<Vec<_>>(), [[0, 1, 2], [2, 1, 0]]);
        // Unsound lists are left alone: a vertex the mesh lacks, a list
        // that doesn't start with the faces, part of a triangle.
        for bad in [&[0, 1, 2, 2, 1, 3][..], &[2, 1, 0, 0, 1, 2], &[0, 1, 2, 2, 1]] {
            assert!(mesh(&with_index_list(bad)).drawn.is_empty(), "{bad:?}");
        }
    }

    /// A face that names a vertex past the mesh's count is left out, as
    /// the text reader leaves it out; it never panics the reader, with an
    /// index list (sound or not) beside it or without one.
    #[test]
    fn a_face_past_the_vertices_is_left_out() {
        for indices in [&[0, 1, 2][..], &[0, 1, 5], &[0, 1, 2, 2, 1, 0], &[]] {
            let mut file = Out(if indices.is_empty() {
                compiled_by_the_game()
            } else {
                with_index_list(indices)
            });
            file.u16(12 + 0x480 + 0x1E, 5);
            let model = crate::Model::read(&file.0).unwrap();
            let mesh = model.nodes[1].mesh().unwrap();
            assert!(mesh.faces.is_empty(), "{indices:?}");
            assert!(mesh.drawn.is_empty(), "{indices:?}");
        }
    }

    /// A walkmesh of three faces, compiled: a tree over its faces, each
    /// leaf naming one by number.
    fn three_face_walkmesh() -> Vec<u8> {
        let text = "newmodel m\nbeginmodelgeom m\nnode dummy m\nparent NULL\nendnode\n\
                    node aabb floor\nparent m\nverts 5\n0 0 0\n1 0 0\n0 1 0\n2 0 0\n2 1 0\n\
                    faces 3\n0 1 2 1 0 0 0 1\n1 3 2 1 0 0 0 2\n3 4 2 1 0 0 0 3\n\
                    endnode\nendmodelgeom m\ndonemodel m\n";
        crate::compile::compile(text.as_bytes(), &Default::default()).unwrap().binary
    }

    /// Where face `face`'s corner `corner` is in a [`three_face_walkmesh`].
    fn corner_at(file: &[u8], face: usize, corner: usize) -> usize {
        let at = |o: usize| u32::from_le_bytes(file[12 + o..16 + o].try_into().unwrap()) as usize;
        let root = at(0x48);
        let floor = at(at(root + 0x48));
        12 + at(floor + 0x78) + 32 * face + 0x1A + 2 * corner
    }

    /// Every leaf of a walkmesh's tree names a face it has, and every face
    /// names vertices the mesh has.
    fn whole(mesh: &Mesh) -> Result<(), String> {
        let MeshExtra::Aabb(tree) = &mesh.extra else { return Err("no tree".into()) };
        let (faces, verts) = (mesh.faces.len(), mesh.vertices.len());
        if let Some(e) = tree.iter().find(|e| e.face >= 0 && e.face as usize >= faces) {
            return Err(format!("a leaf names face {} of {faces}", e.face));
        }
        if mesh.faces.iter().any(|f| f.vertices.iter().any(|&v| v as usize >= verts)) {
            return Err("a face names a vertex past the mesh's".into());
        }
        Ok(())
    }

    /// A walkmesh's tree names its faces by number: a face past the
    /// vertices is kept in its place (on one of the mesh's vertices, with
    /// no area), so that every leaf still names its own face, and none
    /// past the list. What the model is written as again reads back so.
    #[test]
    fn a_walkmesh_face_past_the_vertices_keeps_the_tree_s_numbers() {
        let sound = read(&three_face_walkmesh()).unwrap();
        let sound = sound.nodes[1].mesh().unwrap();
        assert_eq!(whole(sound), Ok(()));
        assert_eq!(sound.faces.len(), 3);
        for bad in [0, 2] {
            let mut file = three_face_walkmesh();
            let at = corner_at(&file, bad, 1);
            file[at..at + 2].copy_from_slice(&9u16.to_le_bytes());
            let model = crate::Model::read(&file).unwrap();
            let mesh = model.nodes[1].mesh().unwrap();
            assert_eq!(whole(mesh), Ok(()), "face {bad}");
            assert_eq!(mesh.faces.len(), 3, "face {bad}");
            for (i, (f, g)) in mesh.faces.iter().zip(&sound.faces).enumerate() {
                assert_eq!(f.material, g.material, "face {bad}: face {i}'s material");
                if i != bad {
                    assert_eq!(f.vertices, g.vertices, "face {bad}: face {i}");
                }
            }
            let [a, b, c] = mesh.faces[bad].vertices;
            assert!(a == b && b == c, "face {bad}: no area");
            assert_eq!(mesh.extra, sound.extra, "face {bad}: the tree as it was");
            // Written again, as text and compiled.
            let text = crate::decompile(&file).unwrap();
            let again = crate::Model::read(text.as_bytes()).unwrap();
            assert_eq!(whole(again.nodes[1].mesh().unwrap()), Ok(()), "face {bad}: text");
            let parts = crate::binary_write::PartNumbers::read(&file).unwrap();
            let written = crate::binary_write::write(&model, &parts).unwrap();
            let back = read(&written).unwrap();
            assert_eq!(whole(back.nodes[1].mesh().unwrap()), Ok(()), "face {bad}: written");
            // Its record's plane (normal and distance) is numbers, written
            // either way.
            let compiled = crate::compile::compile(text.as_bytes(), &Default::default());
            for file in [written, compiled.unwrap().binary] {
                let record = corner_at(&file, bad, 0) - 0x1A;
                let plane = (0..4).map(|k| {
                    f32::from_le_bytes(file[record + 4 * k..record + 4 * k + 4].try_into().unwrap())
                });
                assert!(
                    plane.clone().all(f32::is_finite),
                    "face {bad}: {:?}",
                    plane.collect::<Vec<_>>()
                );
            }
        }
    }

    /// A walkmesh with no vertices has no face to keep: its tree, which
    /// names faces it has not, is left out too.
    #[test]
    fn a_walkmesh_without_vertices_keeps_no_tree() {
        let mut file = three_face_walkmesh();
        let at = |o: usize| u32::from_le_bytes(file[12 + o..16 + o].try_into().unwrap()) as usize;
        let floor = at(at(at(0x48) + 0x48));
        file[12 + floor + 0x230..12 + floor + 0x232].copy_from_slice(&0u16.to_le_bytes());
        let model = crate::Model::read(&file).unwrap();
        let mesh = model.nodes[1].mesh().unwrap();
        assert!(mesh.vertices.is_empty() && mesh.faces.is_empty());
        assert_eq!(mesh.extra, MeshExtra::Aabb(Vec::new()));
    }

    /// A compiled model is one whose first byte is zero, as the game and
    /// Aurora read it: a CTP Babylon hak's tiles begin `\0CTP` and `\0OMB`
    /// (a builder's report: their tiles missing in Moonglow, drawn in
    /// both). Text never begins with a zero byte.
    #[test]
    fn a_compiled_model_is_known_by_its_first_byte() {
        let file = compiled_by_the_game();
        let model = crate::Model::read(&file).unwrap();
        for mark in [*b"CTP", *b"OMB"] {
            let mut marked = file.clone();
            marked[1..4].copy_from_slice(&mark);
            assert!(crate::is_binary(&marked));
            assert_eq!(crate::Model::read(&marked).unwrap(), model);
        }
        assert!(!crate::is_binary(b"# ascii\nnewmodel probe\n"));
    }

    /// [`compiled_by_the_game`] with its animation listed `copies` times
    /// and its controller's data `floats` long.
    fn one_animation_many_times(copies: usize, floats: usize) -> Vec<u8> {
        let file = compiled_by_the_game();
        let model_len = u32::from_le_bytes(file[4..8].try_into().unwrap()) as usize;
        let mut m = Out(file[12..12 + model_len].to_vec());
        let raw = &file[12 + model_len..];
        let data_at = m.0.len();
        m.floats(data_at, &vec![0.5; floats]);
        m.u32(0x660, data_at as u32);
        m.u32(0x664, floats as u32);
        let list_at = m.0.len();
        for i in 0..copies {
            m.u32(list_at + 4 * i, 0x510);
        }
        m.u32(0x78, list_at as u32);
        m.u32(0x7C, copies as u32);
        let mut out = vec![0; 4];
        out.extend((m.0.len() as u32).to_le_bytes());
        out.extend((raw.len() as u32).to_le_bytes());
        out.extend(m.0);
        out.extend(raw);
        out
    }

    /// An animation list naming one animation (and so one node tree, with
    /// a large controller) many times would copy it once each: a model of
    /// 1 MiB asking for 600 MiB stops at the copy budget.
    #[test]
    fn one_animation_listed_many_times_hits_the_copy_limit() {
        let model = read(&one_animation_many_times(3, 1 << 18)).unwrap();
        assert_eq!(model.animations.len(), 3);
        assert_eq!(model.animations[2].nodes[0].controllers[0].values, [0.5; 3]);
        let Err(e) = read(&one_animation_many_times(300, 1 << 18)) else { panic!("read") };
        assert!(e.to_string().contains("pointing at the same data"), "{e}");
    }

    /// [`compiled_by_the_game`] with its animation node given `records`
    /// key records, each of `rows` rows of one value at the start of a
    /// controller data array of 65,535 floats: the first `again` of them
    /// the position's (one row), the others of controllers of their own.
    fn many_keys_of_the_same_floats(records: usize, rows: u16, again: usize) -> Vec<u8> {
        let file = compiled_by_the_game();
        let model_len = u32::from_le_bytes(file[4..8].try_into().unwrap()) as usize;
        let mut m = Out(file[12..12 + model_len].to_vec());
        let raw = &file[12 + model_len..];
        let data_at = m.0.len();
        m.floats(data_at, &vec![0.5; 65_535]);
        m.u32(0x660, data_at as u32);
        m.u32(0x664, 65_535);
        let keys_at = m.0.len();
        for i in 0..records {
            let k = keys_at + 12 * i;
            // Ids no controller has: each its own name (`ctrl<id>`).
            m.u32(k, if i < again { 8 } else { 1000 + i as u32 });
            m.u16(k + 4, if i < again { 1 } else { rows });
            m.put(k + 10, &[if i < again { 3 } else { 1 }]);
        }
        m.u32(0x654, keys_at as u32);
        m.u32(0x658, records as u32);
        let mut out = vec![0; 4];
        out.extend((m.0.len() as u32).to_le_bytes());
        out.extend((raw.len() as u32).to_le_bytes());
        out.extend(m.0);
        out.extend(raw);
        out
    }

    /// Key records are 12 bytes each and may all point at the same floats:
    /// a model of half a megabyte whose 20,000 records each copy 65,535
    /// times and values (10 GB), stops at the copy budget (the review's
    /// M1). A model with a few such records reads.
    #[test]
    fn key_records_of_the_same_floats_hit_the_copy_limit() {
        let model = read(&many_keys_of_the_same_floats(4, 65_535, 0)).unwrap();
        let keys = &model.animations[0].nodes[0].controllers;
        assert_eq!(keys.len(), 4);
        assert_eq!((keys[3].times.len(), keys[3].values.len()), (65_535, 65_535));
        let file = many_keys_of_the_same_floats(20_000, 65_535, 0);
        assert!(file.len() < 600_000);
        let started = std::time::Instant::now();
        let Err(e) = read(&file) else { panic!("read") };
        assert!(e.to_string().contains("pointing at the same data"), "{e}");
        assert!(started.elapsed() < std::time::Duration::from_secs(5));
    }

    /// A controller named again replaces the earlier one and stands
    /// where the last of them stood, and a node's key records are read in
    /// one pass: 200,000 of them took minutes while each looked through
    /// all before it.
    #[test]
    fn a_repeated_controller_replaces_the_earlier_one() {
        let model = read(&many_keys_of_the_same_floats(5, 2, 3)).unwrap();
        let keys = &model.animations[0].nodes[0].controllers;
        let names: Vec<&str> = keys.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["position", "ctrl1003", "ctrl1004"]);
        assert_eq!(keys[0].values, [0.5; 3]);
        assert_eq!(keys[2].values, [0.5; 2]);
        let started = std::time::Instant::now();
        let model = read(&many_keys_of_the_same_floats(200_003, 1, 3)).unwrap();
        assert_eq!(model.animations[0].nodes[0].controllers.len(), 200_001);
        assert!(started.elapsed() < std::time::Duration::from_secs(20));
    }

    /// A walkmesh node whose tree pointer is 0 has no tree: the model's
    /// header, which is what lies at offset 0, was read as its first
    /// entry, with the bytes of the model's name as its children's
    /// places (a model of a long name didn't read at all). None of the
    /// 42,782 walkmesh nodes of the game's and a builder's compiled
    /// models has one; Moonglow's own compiler writes it for a walkmesh
    /// without faces (the review's M12).
    #[test]
    fn a_walkmesh_with_a_null_tree_has_no_entries() {
        let tree = |name: &str| {
            let mut file = Out(compiled_by_the_game());
            let n = 12 + 0x200;
            file.u32(n + 0x6C, flags::HEADER | flags::MESH | flags::AABB);
            file.u32(n + 0x270, 0);
            file.name(12 + 0x08, name);
            let model = read(&file.0).unwrap();
            let MeshExtra::Aabb(tree) = &model.nodes[1].mesh().unwrap().extra else { panic!() };
            tree.clone()
        };
        assert_eq!(tree("probe"), []);
        assert_eq!(tree("a_model_of_a_name_of_thirty_two"), []);
        // And as the compiler writes one: a walkmesh without faces.
        let text = "newmodel m\nbeginmodelgeom m\nnode dummy m\nparent NULL\nendnode\n\
                    node aabb floor\nparent m\nendnode\nendmodelgeom m\ndonemodel m\n";
        let compiled = crate::compile::compile(text.as_bytes(), &Default::default()).unwrap();
        let back = read(&compiled.binary).unwrap();
        assert_eq!(back.nodes[1].mesh().unwrap().extra, MeshExtra::Aabb(Vec::new()));
        let again = crate::Model::read(crate::decompile(&compiled.binary).unwrap().as_bytes());
        assert_eq!(again.unwrap().nodes[1].mesh().unwrap().extra, MeshExtra::Aabb(Vec::new()));
    }

    #[test]
    fn truncated_files_are_errors() {
        for file in [compiled_by_the_game(), with_index_list(&[0, 1, 2, 2, 1, 0])] {
            for len in (0..file.len()).step_by(7) {
                let _ = read(&file[..len]);
            }
        }
    }
}
