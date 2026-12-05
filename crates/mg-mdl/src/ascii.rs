//! ASCII models, as the game reads them: keywords case-insensitive, `#`
//! comments, `true`/`false` for booleans, unknown keywords skipped,
//! non-standard node types (`patch`, `pwk`, …) as dummies, list counts that
//! may be wrong in old files (lists end early at a keyword), key lists
//! ended by `endlist` or by the next keyword.
//!
//! Meshes are de-indexed: a render vertex per distinct (vertex, texture
//! vertex, normal), with normals from the file (EE) or from smoothing
//! groups; per-vertex lists (weights, constraints, colours, tangents,
//! animated vertices) follow each render vertex's source vertex.
//!
//! Integers are read as C reads them: a number's whole part, wrapped to 32
//! bits (`spawntype -1` is 0xFFFFFFFF, as the game's compiler stores it).
//! [`read_mapped`] also tells where each node and animation is in the text
//! and what the reader left out or guessed ([`SourceMap`]).

use std::collections::{HashMap, HashSet};

use crate::ctrl::{self, flags};
use crate::keywords::{LISTS, NAMED_LISTS, is_number, stray_node};
use crate::{
    AabbEntry, AnimMesh, AnimMeshSets, AnimNode, Animation, Classification, Controller, Dangly,
    EMITTER_FLAGS, Emitter, Face, Light, MdlError, Mesh, MeshExtra, Model, Node, NodeKind,
    Reference, Skin, Vec2, Vec3, axis_angle, engine_normalize, face_normal,
};

/// Where things are in an ASCII model's text: line numbers from 1 (0: not
/// in the text, such as a walkmesh's root).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SourceMap {
    /// Per node of [`Model::nodes`] (same order): its `node` … `endnode`
    /// lines.
    pub nodes: Vec<Span>,
    /// Per animation of [`Model::animations`]: its lines and its nodes'.
    pub animations: Vec<AnimationSpan>,
    /// What the reader left out or guessed, in line order.
    pub notes: Vec<Note>,
    /// Per node of [`Model::nodes`]: a mesh's vertices and faces as its
    /// text gives them, before they are merged ([`SourceMesh`]).
    pub meshes: Vec<Option<SourceMesh>>,
    /// The lines of the geometry's nodes left out of the model: in no tree,
    /// as the game leaves them (no `parent` line, nwn-mdl-spec
    /// MDL-ASCII-031). Each takes a part number all the same.
    pub left_out: Vec<Span>,
}

/// A mesh as its text gives it: its `verts` and its `faces` (indices into
/// them), before the merge and before degenerate faces are left out. The
/// game's compiler computes a mesh's bounds from these, and its face
/// records' planes and neighbours (nwn-mdl-spec MDL-MESH-021, -022, -050).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SourceMesh {
    pub vertices: Vec<Vec3>,
    pub faces: Vec<[u32; 3]>,
}

impl SourceMap {
    /// The node of [`Model::nodes`] whose block holds a line.
    pub fn node_at(&self, line: usize) -> Option<usize> {
        self.nodes.iter().position(|s| s.contains(line))
    }
}

/// First and last line of a block (inclusive).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn contains(&self, line: usize) -> bool {
        self.start > 0 && (self.start..=self.end).contains(&line)
    }
}

/// An animation's lines (`newanim` … `doneanim`) and, per node of
/// [`Animation::nodes`], its block's.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimationSpan {
    pub span: Span,
    pub nodes: Vec<Span>,
}

/// Something the reader left out or guessed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub line: usize,
    pub message: String,
}

/// A line's words, without comments, and its number in the text.
struct Line<'a> {
    number: usize,
    words: Vec<&'a str>,
    /// The white lines since the line before it ([`is_white_row`]: in a list
    /// of skin weights, each is a vertex no bone moves).
    blank_before: usize,
    /// The first of them, where there are any.
    first_blank: usize,
}

/// Whether a line holds white space and nothing else: among a skin's
/// weights the game takes it for a row, and skips only a line whose first
/// byte ends it (nwn-mdl-spec MDL-ASCII-050; seen in the client for spaces).
pub(crate) fn is_white_row(line: &str) -> bool {
    !line.is_empty() && !line.starts_with('\r') && line.trim().is_empty()
}

fn lines(text: &str) -> Vec<Line<'_>> {
    let (mut blank, mut first) = (0, 0);
    text.lines()
        .enumerate()
        .filter_map(|(i, l)| {
            if is_white_row(l) {
                blank += 1;
                first = if blank == 1 { i + 1 } else { first };
            }
            let l = l.split('#').next().unwrap_or_default();
            let words: Vec<&str> = l.split_whitespace().collect();
            if words.is_empty() {
                return None;
            }
            let blank_before = std::mem::take(&mut blank);
            Some(Line { number: i + 1, words, blank_before, first_blank: first })
        })
        .collect()
}

fn num(w: Option<&&str>) -> f32 {
    w.and_then(|w| w.parse::<f32>().ok()).unwrap_or(0.0)
}

/// An integer as C reads one: the number's whole part, wrapped to 32 bits.
fn int(w: Option<&&str>) -> u32 {
    let Some(w) = w else { return 0 };
    match w.parse::<i64>() {
        Ok(i) => i as u32,
        Err(_) => w.parse::<f64>().ok().filter(|f| f.is_finite()).map_or(0, |f| f as i64 as u32),
    }
}

fn flag(w: Option<&&str>) -> bool {
    match w {
        Some(w) if w.eq_ignore_ascii_case("true") => true,
        Some(w) => w.parse::<f32>().is_ok_and(|v| v != 0.0),
        None => false,
    }
}

fn resname(w: Option<&&str>) -> Option<String> {
    let w = w?.to_ascii_lowercase();
    (!w.is_empty() && w != "null").then_some(w)
}

/// The most values a key has in a compiled model (the byte that counts
/// them keeps four bits for it); a Bézier key has its two handles besides.
pub(crate) const KEY_VALUES: usize = 15;

/// A list as written: its keyword's line and its rows.
#[derive(Default)]
struct List<'a> {
    line: usize,
    rows: Vec<Vec<&'a str>>,
}

/// A key list: its controller, whether its keys are Bézier keys, and its
/// rows (time first).
struct RawKeys {
    name: String,
    line: usize,
    bezier: bool,
    rows: Vec<Vec<f32>>,
}

/// A node block as written: its type, name, single-line properties, lists
/// and key lists, and its lines.
#[derive(Default)]
struct RawNode<'a> {
    ty: String,
    name: String,
    parent: Option<String>,
    props: Vec<(String, Vec<&'a str>)>,
    lists: HashMap<String, List<'a>>,
    keys: Vec<RawKeys>,
    aabb: Vec<Vec<f32>>,
    span: Span,
}

impl<'a> RawNode<'a> {
    fn prop(&self, key: &str) -> Option<&Vec<&'a str>> {
        self.props.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    fn list(&self, key: &str) -> &[Vec<&'a str>] {
        self.lists.get(key).map_or(&[], |l| l.rows.as_slice())
    }

    fn list_line(&self, key: &str) -> usize {
        self.lists.get(key).map_or(self.span.start, |l| l.line)
    }
}

fn note(notes: &mut Vec<Note>, line: usize, message: String) {
    notes.push(Note { line, message });
}

/// Parses a node block starting after its `node` line; returns the node and
/// the index of the line after `endnode`.
fn node_block<'a>(
    ls: &'a [Line<'a>],
    mut i: usize,
    header: &Line<'a>,
    notes: &mut Vec<Note>,
) -> (RawNode<'a>, usize) {
    let mut n = RawNode {
        ty: header.words.get(1).map(|w| w.to_ascii_lowercase()).unwrap_or_default(),
        name: header.words.get(2).map(|w| w.to_string()).unwrap_or_default(),
        span: Span { start: header.number, end: header.number },
        ..Default::default()
    };
    let mut closed = false;
    while i < ls.len() {
        let l = &ls[i];
        let key = l.words[0].to_ascii_lowercase();
        i += 1;
        n.span.end = l.number;
        match key.as_str() {
            "endnode" => {
                closed = true;
                break;
            }
            "node" if stray_node(&l.words) => {
                let name = &n.name;
                let said = format!("a node line inside node {name}: skipped, as the game does");
                note(notes, l.number, said);
            }
            "node" | "newanim" | "doneanim" | "donemodel" | "endmodelgeom" => {
                i -= 1;
                n.span.end = ls[i - 1].number;
                break;
            }
            // (Read in lower case only, as the game reads it: a node whose
            // `PARENT` it skips is in no tree. nwn-mdl-spec MDL-ASCII-010.)
            "parent" if l.words[0] == "parent" => n.parent = l.words.get(1).map(|w| w.to_string()),
            "parent" => {}
            "aabb" => {
                let mut row: Vec<f32> =
                    l.words[1..].iter().filter_map(|w| w.parse().ok()).collect();
                if !row.is_empty() {
                    n.aabb.push(std::mem::take(&mut row));
                }
                while i < ls.len() && is_number(ls[i].words[0]) {
                    n.aabb.push(ls[i].words.iter().filter_map(|w| w.parse().ok()).collect());
                    n.span.end = ls[i].number;
                    i += 1;
                }
            }
            k if LISTS.contains(&k) => {
                let count = l.words.get(1).and_then(|w| w.parse::<usize>().ok()).unwrap_or(0);
                let named = NAMED_LISTS.contains(&k);
                let mut rows: Vec<Vec<&str>> = Vec::new();
                // Values on the keyword's own line (e.g. `flaresizes 3 1 2 3`).
                if l.words.len() > 2 && !named {
                    for w in &l.words[2..] {
                        rows.push(vec![*w]);
                    }
                }
                // A white line among skin weights is a vertex without any
                // (it stays where the mesh has it), before the first row
                // too and whether or not the list is short; an empty line
                // is nothing. (Rule E, as the client draws the six cards.)
                let (mut white, mut white_line) = (0, 0);
                while rows.len() < count && i < ls.len() {
                    if k == "weights" {
                        let room = count - rows.len();
                        let taken = ls[i].blank_before.min(room);
                        rows.extend(std::iter::repeat_n(Vec::new(), taken));
                        if white == 0 {
                            white_line = ls[i].first_blank;
                        }
                        white += taken;
                        if rows.len() == count {
                            break;
                        }
                    }
                    let first = ls[i].words[0];
                    if first.eq_ignore_ascii_case("endnode")
                        || first.eq_ignore_ascii_case("endlist")
                        || !named && !is_number(first)
                    {
                        break;
                    }
                    rows.push(ls[i].words.clone());
                    n.span.end = ls[i].number;
                    i += 1;
                }
                if white > 0 {
                    let what = if white == 1 {
                        "1 line of white space is a vertex".to_string()
                    } else {
                        format!("{white} lines of white space are vertices")
                    };
                    note(notes, white_line, format!("{k}: {what} no bone weighs"));
                }
                if rows.len() < count {
                    note(notes, l.number, format!("{k}: {} of {count} rows", rows.len()));
                }
                if i < ls.len() && ls[i].words[0].eq_ignore_ascii_case("endlist") {
                    n.span.end = ls[i].number;
                    i += 1;
                }
                n.lists.insert(k.to_string(), List { line: l.number, rows });
            }
            k if k.ends_with("key") && k.len() > 3 => {
                let bezier = k.ends_with("bezierkey");
                let name = k.trim_end_matches("key").trim_end_matches("bezier").to_string();
                let count = l.words.get(1).and_then(|w| w.parse::<usize>().ok());
                let mut rows = Vec::new();
                // A key is as wide as its list's widest row (every other
                // row is filled up to it), so a row is read no further
                // than one value past what a compiled model holds: that
                // is still too wide to compile, and a row of a hundred
                // thousand numbers does not make every key as wide.
                let most = 1 + if bezier { 3 * KEY_VALUES } else { KEY_VALUES } + 1;
                let mut cut = None;
                while i < ls.len() && is_number(ls[i].words[0]) {
                    if count.is_some_and(|c| rows.len() >= c) {
                        break;
                    }
                    let mut row: Vec<f32> =
                        ls[i].words.iter().filter_map(|w| w.parse().ok()).collect();
                    if row.len() > most {
                        row.truncate(most);
                        cut.get_or_insert(ls[i].number);
                    }
                    rows.push(row);
                    n.span.end = ls[i].number;
                    i += 1;
                }
                if let Some(line) = cut {
                    let fit = most - 2;
                    note(notes, line, format!("{k}: a key holds at most {fit} values"));
                }
                if let Some(c) = count.filter(|&c| rows.len() < c) {
                    note(notes, l.number, format!("{k}: {} of {c} keys", rows.len()));
                }
                if i < ls.len() && ls[i].words[0].eq_ignore_ascii_case("endlist") {
                    n.span.end = ls[i].number;
                    i += 1;
                }
                n.keys.push(RawKeys { name, line: l.number, bezier, rows });
            }
            _ => n.props.push((key, l.words[1..].to_vec())),
        }
    }
    if !closed {
        note(notes, header.number, format!("node {} has no endnode", n.name));
    }
    (n, i)
}

/// The flags of a node type, for controller lookups.
fn type_flags(ty: &str) -> u32 {
    match ty {
        "light" => 0x3,
        "emitter" => 0x5,
        "reference" => 0x11,
        "camera" => 0x9,
        "trimesh" => 0x21,
        "skin" => 0x61,
        "animmesh" => 0xA1,
        "danglymesh" => 0x121,
        "aabb" => 0x221,
        _ => flags::HEADER,
    }
}

fn vec3(words: &[&str]) -> Vec3 {
    [num(words.first()), num(words.get(1)), num(words.get(2))]
}

/// Rows of numbers as vectors (missing values 0).
fn vec3s(rows: &[Vec<&str>]) -> Vec<Vec3> {
    rows.iter().map(|r| vec3(r)).collect()
}

fn vec2s(rows: &[Vec<&str>]) -> Vec<Vec2> {
    rows.iter().map(|r| [num(r.first()), num(r.get(1))]).collect()
}

/// A controller from a key list; orientation rows (axis-angle) become
/// quaternions. Bézier rows hold a value and its two handles, each as wide
/// as the value; rows that cannot be split so are read as linear keys.
fn key_controller(name: &str, rows: &[Vec<f32>], bezier: bool) -> Controller {
    let orientation = name == "orientation";
    let width = rows.iter().map(|r| r.len().saturating_sub(1)).max().unwrap_or(0);
    let bezier = bezier && if orientation { width == 12 } else { width >= 3 && width % 3 == 0 };
    let columns = if bezier { width / 3 } else { width };
    let mut c = Controller {
        name: ctrl::canonical(name).into(),
        columns: if orientation { 4 } else { columns },
        ..Default::default()
    };
    for r in rows {
        c.times.push(r.first().copied().unwrap_or(0.0));
        let v = |i: usize| r.get(i + 1).copied().unwrap_or(0.0);
        let part = |start: usize, out: &mut Vec<f32>| {
            if orientation {
                out.extend(axis_angle([v(start), v(start + 1), v(start + 2)], v(start + 3)));
            } else {
                out.extend((start..start + columns).map(v));
            }
        };
        part(0, &mut c.values);
        if bezier {
            part(columns, &mut c.handles);
            part(2 * columns, &mut c.handles);
        }
    }
    c
}

/// De-indexes a mesh's faces into `m`'s streams; returns the mesh as its
/// text gives it.
fn build_mesh(raw: &RawNode<'_>, m: &mut Mesh, notes: &mut Vec<Note>) -> SourceMesh {
    let verts = vec3s(raw.list("verts"));
    let tangents: Vec<[f32; 4]> = raw
        .list("tangents")
        .iter()
        .map(|r| {
            [num(r.first()), num(r.get(1)), num(r.get(2)), r.get(3).map_or(1.0, |w| num(Some(w)))]
        })
        .collect();
    let tvert_list = |k: &str| vec2s(raw.list(k));
    let mut tverts =
        [tvert_list("tverts"), tvert_list("tverts1"), tvert_list("tverts2"), tvert_list("tverts3")];
    if tverts[0].is_empty() {
        tverts[0] = tvert_list("tverts0");
    }
    let file_normals = vec3s(raw.list("normals"));
    let colors: Vec<[u8; 4]> = raw
        .list("colors")
        .iter()
        .map(|r| {
            let c = vec3(r);
            let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            [b(c[0]), b(c[1]), b(c[2]), 255]
        })
        .collect();
    // Faces: v1 v2 v3 smoothing t1 t2 t3 material.
    struct F {
        v: [usize; 3],
        t: [usize; 3],
        smooth: u32,
        material: u32,
    }
    let walkmesh = raw.ty == "aabb";
    let (mut dropped, mut short) = (0, 0);
    // A walkmesh's face past the vertices: where it is among the faces, a
    // vertex of its own the mesh has (else the first), and its material.
    // Its tree names its faces by number, so it is kept there with no
    // area, after the faces are merged (it takes no part in that).
    let mut stand_ins: Vec<(usize, usize, u32)> = Vec::new();
    let mut faces: Vec<F> = Vec::new();
    for r in raw.list("faces") {
        let n = |i: usize| r.get(i).and_then(|w| w.parse::<f32>().ok()).map(|v| v as i64);
        let material = n(7).unwrap_or(0).max(0) as u32;
        let has = |x: i64| x >= 0 && (x as usize) < verts.len();
        // (A row of fewer than three vertices is no face either, and keeps
        // its place on a walkmesh as one past the vertices does.)
        let (Some(a), Some(b), Some(c)) = (n(0), n(1), n(2)) else {
            short += 1;
            if walkmesh && !verts.is_empty() {
                let on = (0..3).filter_map(n).find(|&x| has(x)).unwrap_or(0) as usize;
                stand_ins.push((faces.len() + stand_ins.len(), on, material));
            }
            continue;
        };
        let v = [a, b, c];
        if !v.iter().all(|&x| has(x)) {
            dropped += 1;
            if walkmesh && !verts.is_empty() {
                let on = v.into_iter().find(|&x| has(x)).unwrap_or(0) as usize;
                stand_ins.push((faces.len() + stand_ins.len(), on, material));
            }
            continue;
        }
        let t = [n(4).unwrap_or(0), n(5).unwrap_or(0), n(6).unwrap_or(0)];
        faces.push(F {
            v: v.map(|x| x as usize),
            t: t.map(|x| x.max(0) as usize),
            smooth: n(3).unwrap_or(0) as u32,
            material,
        });
    }
    let kept = match stand_ins.len() {
        0 => "are left out",
        _ => "are kept with no area, for the walkmesh's tree",
    };
    if dropped > 0 {
        note(
            notes,
            raw.list_line("faces"),
            format!("{dropped} faces refer to vertices past the {} given and {kept}", verts.len()),
        );
    }
    if short > 0 {
        note(
            notes,
            raw.list_line("faces"),
            format!("{short} face rows have fewer than three vertices and {kept}"),
        );
    }
    // Normals per corner: from the file, else from the smoothing groups as
    // the game computes them (nwn-mdl-spec MDL-MESH-031): a corner takes
    // the normal of an earlier face at its vertex that shares a group bit
    // and does not face away; else the area-weighted sum of its face's
    // and the later faces' that share a bit, made unit as the game does
    // (MDL-MESH-032). Group 0 joins no other face.
    let area: Vec<Vec3> =
        faces.iter().map(|f| face_normal(verts[f.v[0]], verts[f.v[1]], verts[f.v[2]])).collect();
    let unit: Vec<Vec3> = area.iter().map(|&n| engine_normalize(n)).collect();
    let given = file_normals.len() >= verts.len();
    let mut at_vertex: Vec<Vec<usize>> = vec![Vec::new(); verts.len()];
    if !given {
        for (fi, f) in faces.iter().enumerate() {
            for &v in &f.v {
                if at_vertex[v].last() != Some(&fi) && !at_vertex[v].contains(&fi) {
                    at_vertex[v].push(fi);
                }
            }
        }
    }
    let mut normals: Vec<[Vec3; 3]> = Vec::with_capacity(faces.len());
    for (fi, f) in faces.iter().enumerate() {
        let mut corner = [[0.0f32; 3]; 3];
        for (c, n) in corner.iter_mut().enumerate() {
            let v = f.v[c];
            if given {
                *n = file_normals[v];
                continue;
            }
            let shares = |g: usize| faces[g].smooth & f.smooth != 0;
            let earlier = at_vertex[v].iter().filter(|&&g| g < fi && shares(g)).find_map(|&g| {
                let k = faces[g].v.iter().position(|&x| x == v)?;
                let n = normals[g][k];
                let d = unit[fi][0] * n[0] + unit[fi][1] * n[1] + unit[fi][2] * n[2];
                (d >= -0.99).then_some(n)
            });
            *n = earlier.unwrap_or_else(|| {
                let mut sum = area[fi];
                for &g in at_vertex[v].iter().filter(|&&g| g > fi && shares(g)) {
                    for k in 0..3 {
                        sum[k] += area[g][k];
                    }
                }
                if sum == [0.0; 3] { unit[fi] } else { engine_normalize(sum) }
            });
        }
        normals.push(corner);
    }
    // Vertices: a corner is a vertex of its values, as the game merges
    // them (MDL-MESH-010, -011): position, normal, the UV sets, colour,
    // tangent, and a skin's weights, a dangly mesh's constraint (an
    // animated mesh's frames: by its source vertex), compared exactly
    // (-0 is 0). Each joins the first equal one before it. A walkmesh
    // merges only through an earlier face with two corners equal to its
    // own (MDL-MESH-012).
    let flat = |x: f32| if x == 0.0 { 0 } else { x.to_bits() };
    let extra_ids: Vec<u32> = match raw.ty.as_str() {
        "skin" => {
            let weights = raw.list("weights");
            let mut intern: HashMap<String, u32> = HashMap::with_capacity(verts.len());
            (0..verts.len())
                .map(|v| {
                    let s = weights
                        .get(v)
                        .map(|r| r.join(" ").to_ascii_lowercase())
                        .unwrap_or_default();
                    let next = intern.len() as u32 + 1;
                    *intern.entry(s).or_insert(next)
                })
                .collect()
        }
        "danglymesh" => {
            let constraints = raw.list("constraints");
            let mut intern: HashMap<&str, u32> = HashMap::with_capacity(verts.len());
            (0..verts.len())
                .map(|v| {
                    let s = constraints.get(v).and_then(|r| r.first()).copied().unwrap_or("");
                    let next = intern.len() as u32 + 1;
                    *intern.entry(s).or_insert(next)
                })
                .collect()
        }
        _ => Vec::new(),
    };
    let uvs_empty: [bool; 4] = std::array::from_fn(|s| tverts[s].is_empty());
    let has_tangents = tangents.len() >= verts.len();
    let has_colors = !colors.is_empty();
    // (A face's `mirrorlist` value, its low byte, is a vertex's too.)
    let mirror: Vec<u8> = raw
        .list("mirrorlist")
        .iter()
        .map(|r| r.first().and_then(|w| w.parse::<i64>().ok()).unwrap_or(0) as u8)
        .collect();
    type Key = (u8, [u32; 3], [u32; 3], [[u32; 2]; 4], Option<[u8; 4]>, Option<[u32; 4]>, u32);
    let animmesh = raw.ty == "animmesh";
    let key = |fi: usize, v: usize, t: usize, n: Vec3| -> Key {
        let uvs: [[u32; 2]; 4] = std::array::from_fn(|set| {
            if uvs_empty[set] {
                [0, 0]
            } else {
                let uv = tverts[set].get(t).copied().unwrap_or([0.0, 0.0]);
                [flat(uv[0]), flat(uv[1])]
            }
        });
        let tangent = has_tangents.then(|| tangents[v].map(flat));
        let color = has_colors.then(|| colors.get(v).copied().unwrap_or([255; 4]));
        let mirrored = mirror.get(fi).copied().unwrap_or(0);
        let extra = if animmesh { v as u32 } else { extra_ids.get(v).copied().unwrap_or(0) };
        (mirrored, verts[v].map(flat), n.map(flat), uvs, color, tangent, extra)
    };
    let mut index: HashMap<Key, u32> =
        if walkmesh { HashMap::new() } else { HashMap::with_capacity(verts.len()) };
    let mut face_keys: Vec<[Key; 3]> =
        if walkmesh { Vec::with_capacity(faces.len()) } else { Vec::new() };
    let mut by_key: HashMap<Key, Vec<usize>> = HashMap::new();
    for (fi, f) in faces.iter().enumerate() {
        let keys: [Key; 3] = std::array::from_fn(|c| key(fi, f.v[c], f.t[c], normals[fi][c]));
        let mut out = [0u32; 3];
        // (A walkmesh's: the vertices of the first earlier face with two
        // corners equal to this one's.)
        let beside = walkmesh
            .then(|| {
                keys.iter()
                    .filter_map(|k| by_key.get(k))
                    .flatten()
                    .copied()
                    .filter(|&g| face_keys[g].iter().filter(|k| keys.contains(k)).count() >= 2)
                    .min()
            })
            .flatten();
        for c in 0..3 {
            let (v, t) = (f.v[c], f.t[c]);
            let found = if walkmesh {
                beside.and_then(|g| {
                    let k = face_keys[g].iter().position(|k| *k == keys[c])?;
                    Some(m.faces[g].vertices[k])
                })
            } else {
                index.get(&keys[c]).copied()
            };
            out[c] = found.unwrap_or_else(|| {
                let i = m.vertices.len() as u32;
                m.vertices.push(verts[v]);
                m.normals.push(normals[fi][c]);
                for (set, list) in tverts.iter().enumerate() {
                    if !list.is_empty() {
                        m.uvs[set].push(list.get(t).copied().unwrap_or([0.0, 0.0]));
                    }
                }
                if has_colors {
                    m.colors.push(colors.get(v).copied().unwrap_or([255; 4]));
                }
                if has_tangents {
                    m.tangents.push(tangents[v]);
                }
                m.source.push(v as u32);
                m.source_uv.push(t as u32);
                if !walkmesh {
                    index.insert(keys[c], i);
                }
                i
            });
        }
        m.faces.push(Face { vertices: out, material: f.material });
        if walkmesh {
            for c in 0..3 {
                if !keys[..c].contains(&keys[c]) {
                    by_key.entry(keys[c]).or_default().push(fi);
                }
            }
            face_keys.push(keys);
        }
    }
    // A face with two corners on one vertex is left out, last to first;
    // its vertices stay (MDL-MESH-020). Not on a walkmesh, whose tree
    // names its faces by number (the game leaves them, its tree then
    // pointing a face too far: MDL-MESH-024).
    if !walkmesh {
        m.faces.retain(|f| {
            let [a, b, c] = f.vertices;
            a != b && b != c && a != c
        });
    }
    let mut source_faces: Vec<[u32; 3]> = faces.iter().map(|f| f.v.map(|v| v as u32)).collect();
    for &(at, on, material) in &stand_ins {
        let v = match m.source.iter().position(|&s| s as usize == on) {
            Some(v) => v as u32,
            None => {
                m.vertices.push(verts[on]);
                m.normals.push([0.0, 0.0, 1.0]);
                for (set, list) in tverts.iter().enumerate() {
                    if !list.is_empty() {
                        m.uvs[set].push(list.first().copied().unwrap_or([0.0, 0.0]));
                    }
                }
                if has_colors {
                    m.colors.push(colors.get(on).copied().unwrap_or([255; 4]));
                }
                if has_tangents {
                    m.tangents.push(tangents[on]);
                }
                m.source.push(on as u32);
                m.source_uv.push(0);
                m.vertices.len() as u32 - 1
            }
        };
        m.faces.insert(at, Face { vertices: [v; 3], material });
        source_faces.insert(at, [on as u32; 3]);
    }
    SourceMesh { faces: source_faces, vertices: verts }
}

/// A geometry node, and a mesh's as its text gives it.
fn geometry_node(raw: &RawNode<'_>, notes: &mut Vec<Note>) -> (Node, Option<SourceMesh>) {
    let mut source = None;
    let node_flags = type_flags(&raw.ty);
    let p = |k: &str| raw.prop(k);
    let kind = match raw.ty.as_str() {
        "light" => {
            let floats = |k: &str| {
                raw.list(k).iter().filter_map(|r| r.first().and_then(|w| w.parse().ok())).collect()
            };
            NodeKind::Light(Light {
                flare_radius: num(p("flareradius").and_then(|v| v.first())),
                flare_sizes: floats("flaresizes"),
                flare_positions: floats("flarepositions"),
                flare_color_shifts: vec3s(raw.list("flarecolorshifts")),
                flare_textures: raw
                    .list("texturenames")
                    .iter()
                    .filter_map(|r| r.first().map(|w| w.to_ascii_lowercase()))
                    .collect(),
                // (What the game reads, with its values for what is left
                // out: nwn-mdl-spec's zspec_light. It reads no
                // `ambient_only`, `fading_light`, `n_dynamic_type` or
                // `affect_dynamic`, which tools have written.)
                priority: p("lightpriority").map_or(5, |v| int(v.first())),
                ambient_only: flag(p("ambientonly").and_then(|v| v.first())),
                dynamic_type: p("ndynamictype").or(p("isdynamic")).map_or(1, |v| int(v.first())),
                affect_dynamic: p("affectdynamic").is_none_or(|v| flag(v.first())),
                shadow: p("shadow").is_none_or(|v| flag(v.first())),
                generate_flare: flag(p("generateflare").and_then(|v| v.first())),
                fading: p("fadinglight").is_none_or(|v| flag(v.first())),
            })
        }
        "emitter" => {
            let s =
                |k: &str| p(k).and_then(|v| v.first()).map(|w| w.to_string()).unwrap_or_default();
            let mut e = Emitter {
                deadspace: num(p("deadspace").and_then(|v| v.first())),
                blast_radius: num(p("blastradius").and_then(|v| v.first())),
                blast_length: num(p("blastlength").and_then(|v| v.first())),
                xgrid: int(p("xgrid").and_then(|v| v.first())),
                ygrid: int(p("ygrid").and_then(|v| v.first())),
                spawntype: int(p("spawntype").and_then(|v| v.first())),
                update: s("update"),
                render: s("render"),
                blend: s("blend"),
                texture: resname(p("texture").and_then(|v| v.first())),
                chunk: resname(p("chunkname").and_then(|v| v.first())),
                two_sided: flag(p("twosidedtex").and_then(|v| v.first())),
                looping: flag(p("loop").and_then(|v| v.first())),
                // Compiled models keep 16 bits.
                render_order: int(p("renderorder").and_then(|v| v.first())) & 0xFFFF,
                flags: 0,
            };
            for (name, bit) in EMITTER_FLAGS {
                let v = p(name).or(if name == "m_istinted" { p("m_istnited") } else { None });
                if flag(v.and_then(|v| v.first())) {
                    e.flags |= bit;
                }
            }
            NodeKind::Emitter(e)
        }
        "reference" => NodeKind::Reference(Reference {
            model: resname(p("refmodel").and_then(|v| v.first())),
            reattachable: flag(p("reattachable").and_then(|v| v.first())),
        }),
        "camera" => NodeKind::Camera,
        "trimesh" | "skin" | "animmesh" | "danglymesh" | "aabb" => {
            let bool_or = |k: &str, d: bool| p(k).map_or(d, |v| flag(v.first()));
            // Walkmeshes are never drawn (and nwnmdlcomp omits the flags).
            let walkmesh = raw.ty == "aabb";
            let mut m = Mesh {
                diffuse: p("diffuse").map_or([1.0; 3], |v| vec3(v)),
                ambient: p("ambient").map_or([1.0; 3], |v| vec3(v)),
                specular: p("specular").map_or([0.0; 3], |v| vec3(v)),
                shininess: num(p("shininess").and_then(|v| v.first())),
                render: bool_or("render", !walkmesh),
                shadow: bool_or("shadow", !walkmesh),
                beaming: bool_or("beaming", false),
                rotate_texture: bool_or("rotatetexture", false),
                tilefade: int(p("tilefade").and_then(|v| v.first())),
                transparency_hint: int(p("transparencyhint").and_then(|v| v.first())),
                material: resname(p("materialname").and_then(|v| v.first())),
                renderhint: p("renderhint").and_then(|v| v.first()).map(|w| w.to_ascii_lowercase()),
                ..Default::default()
            };
            m.textures[0] = resname(p("texture0").or(p("bitmap")).and_then(|v| v.first()));
            for (i, texture) in m.textures.iter_mut().enumerate().skip(1) {
                *texture = resname(p(&format!("texture{i}")).and_then(|v| v.first()));
            }
            source = Some(build_mesh(raw, &mut m, notes));
            m.extra = match raw.ty.as_str() {
                "danglymesh" => {
                    let c: Vec<f32> =
                        raw.list("constraints").iter().map(|r| num(r.first())).collect();
                    MeshExtra::Dangly(Dangly {
                        constraints: m
                            .source
                            .iter()
                            .map(|&s| c.get(s as usize).copied().unwrap_or(0.0))
                            .collect(),
                        displacement: num(p("displacement").and_then(|v| v.first())),
                        tightness: num(p("tightness").and_then(|v| v.first())),
                        period: num(p("period").and_then(|v| v.first())),
                    })
                }
                "animmesh" => MeshExtra::Anim(AnimMesh {
                    sample_period: num(p("sampleperiod").and_then(|v| v.first())),
                }),
                // (No tree where no face could be kept, for want of a
                // vertex: it would name faces the mesh has not.)
                "aabb" if m.vertices.is_empty() && !raw.list("faces").is_empty() => {
                    MeshExtra::Aabb(Vec::new())
                }
                "aabb" => MeshExtra::Aabb(
                    raw.aabb
                        .iter()
                        .map(|r| {
                            let v = |i: usize| r.get(i).copied().unwrap_or(0.0);
                            AabbEntry {
                                min: [v(0), v(1), v(2)],
                                max: [v(3), v(4), v(5)],
                                face: v(6) as i32,
                            }
                        })
                        .collect(),
                ),
                // Skin weights are resolved once all node names are known.
                "skin" => MeshExtra::Skin(Skin::default()),
                _ => MeshExtra::None,
            };
            NodeKind::Mesh(Box::new(m))
        }
        _ => NodeKind::Dummy,
    };
    let mut node = Node::new(&raw.name, kind);
    if let Some(v) = p("position") {
        node.position = vec3(v);
    }
    if let Some(v) = p("orientation") {
        node.orientation = axis_angle(vec3(v), num(v.get(3)));
    }
    if let Some(v) = p("scale") {
        node.scale = num(v.first());
    }
    node.inherit_color = flag(p("inheritcolor").and_then(|v| v.first()));
    // Rest-pose controllers: single-line values of controller keywords.
    for (k, v) in &raw.props {
        let Some(cols) = ctrl::columns(node_flags, k) else { continue };
        if matches!(k.as_str(), "position" | "orientation" | "scale") {
            continue;
        }
        let values: Vec<f32> = v.iter().take(cols.max(1)).filter_map(|w| w.parse().ok()).collect();
        if values.is_empty() && cols > 0 {
            continue;
        }
        let name = ctrl::canonical(k);
        node.controllers.retain(|c| c.name != name);
        node.controllers.push(Controller::constant(name, &values[..values.len().min(cols)]));
    }
    // And key lists in the geometry (`alphabezierkey`): the game keeps
    // them, and at time 0, where it evaluates them, they are their first
    // value (nwn-mdl-spec MDL-CTRL-023). A single value of the same
    // keyword stands.
    for k in &raw.keys {
        let name = ctrl::canonical(&k.name);
        let transform = matches!(name, "position" | "orientation" | "scale");
        if transform
            || ctrl::columns(node_flags, name).is_none()
            || node.controllers.iter().any(|c| c.name == name)
        {
            continue;
        }
        node.controllers.push(key_controller(name, &k.rows, k.bezier));
    }
    (node, source)
}

/// Parent links to pre-order: the order in which nodes appear when each
/// node's children are visited in file order, from the first root. Returns
/// the new order (old indices) and each old index's new index.
fn preorder(parents: &[Option<usize>]) -> (Vec<usize>, Vec<usize>) {
    let n = parents.len();
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut roots = Vec::new();
    for (i, p) in parents.iter().enumerate() {
        match p {
            Some(p) if *p != i => children[*p].push(i),
            _ => roots.push(i),
        }
    }
    let mut order = Vec::with_capacity(n);
    let mut seen = vec![false; n];
    let mut stack: Vec<usize> = roots.into_iter().rev().collect();
    while let Some(i) = stack.pop() {
        if std::mem::replace(&mut seen[i], true) {
            continue;
        }
        order.push(i);
        for &c in children[i].iter().rev() {
            stack.push(c);
        }
    }
    // Nodes in a parent loop: append.
    for (i, s) in seen.iter().enumerate() {
        if !s {
            order.push(i);
        }
    }
    let mut new_index = vec![0; n];
    for (new, &old) in order.iter().enumerate() {
        new_index[old] = new;
    }
    (order, new_index)
}

/// Resolves `parent` names to indices of earlier nodes (case-insensitive;
/// unknown and `NULL` parents make roots, and later roots hang under the
/// first).
fn parents(raws: &[RawNode<'_>], notes: Option<&mut Vec<Note>>) -> Vec<Option<usize>> {
    let mut by_name: HashMap<String, usize> = HashMap::new();
    let mut out = Vec::with_capacity(raws.len());
    let mut unknown = Vec::new();
    for (i, r) in raws.iter().enumerate() {
        let named = r.parent.as_ref().filter(|p| !p.eq_ignore_ascii_case("null"));
        let p = named.and_then(|p| by_name.get(&p.to_ascii_lowercase()).copied());
        if let (Some(name), None) = (named, p)
            && i > 0
        {
            unknown
                .push((r.span.start, format!("{}: parent {name} is not a node before it", r.name)));
        }
        out.push(p);
        by_name.entry(r.name.to_ascii_lowercase()).or_insert(i);
    }
    if let Some(first) = out.iter().position(Option::is_none) {
        for (i, p) in out.iter_mut().enumerate() {
            if p.is_none() && i != first {
                *p = Some(first);
            }
        }
    }
    if let Some(notes) = notes {
        for (line, message) in unknown {
            note(notes, line, format!("{message}; it hangs from the root"));
        }
    }
    out
}

fn anim_node(raw: &RawNode<'_>, source_counts: &HashMap<String, (usize, usize)>) -> AnimNode {
    let node_flags = type_flags(&raw.ty);
    let mut n = AnimNode { name: raw.name.clone(), ..Default::default() };
    for k in &raw.keys {
        n.controllers.push(key_controller(&k.name, &k.rows, k.bezier));
    }
    // Single values hold for the whole animation.
    for (k, v) in &raw.props {
        let is_ctrl = matches!(k.as_str(), "position" | "orientation" | "scale")
            || ctrl::columns(node_flags, k).is_some();
        if !is_ctrl || n.controllers.iter().any(|c| c.name == ctrl::canonical(k)) {
            continue;
        }
        let mut row: Vec<f32> = vec![0.0];
        row.extend(v.iter().filter_map(|w| w.parse::<f32>().ok()));
        n.controllers.push(key_controller(k, &[row], false));
    }
    let verts = vec3s(raw.list("animverts"));
    let tverts = vec2s(raw.list("animtverts"));
    if !verts.is_empty() || !tverts.is_empty() {
        let (count, uv_count) =
            source_counts.get(&raw.name.to_ascii_lowercase()).copied().unwrap_or((0, 0));
        let split3 = |v: &[Vec3]| -> Vec<Vec<Vec3>> {
            if count == 0 { Vec::new() } else { v.chunks(count).map(<[Vec3]>::to_vec).collect() }
        };
        let split2 = |v: &[Vec2]| -> Vec<Vec<Vec2>> {
            if uv_count == 0 {
                Vec::new()
            } else {
                v.chunks(uv_count).map(<[Vec2]>::to_vec).collect()
            }
        };
        n.anim_mesh = Some(AnimMeshSets {
            sample_period: num(raw.prop("sampleperiod").and_then(|v| v.first())),
            vertex_sets: split3(&verts),
            uv_sets: split2(&tverts),
        });
    }
    n
}

/// What a model's text says of its faces without reading it: at most how
/// many faces [`read`] can find (each comes from a row of a `faces` list,
/// and a list has no more rows than its count, besides values on its own
/// line), and whether [`read`] is sure to find geometry (its first `node`
/// is outside an animation: [`read`] sees every line up to it). Read so
/// in one pass over the words, many times faster than [`read`].
pub(crate) fn faces_at_most(text: &str) -> (usize, bool) {
    let mut most = 0usize;
    let mut in_anim = false;
    let mut geometry = None;
    for line in text.lines() {
        let mut w = line.split('#').next().unwrap_or_default().split_whitespace();
        let Some(first) = w.next() else { continue };
        if first.eq_ignore_ascii_case("faces") {
            let count = w.next().and_then(|c| c.parse::<usize>().ok()).unwrap_or(0);
            most = most.saturating_add(count).saturating_add(w.count());
        } else if geometry.is_none() {
            if first.eq_ignore_ascii_case("node") {
                geometry = Some(!in_anim);
            } else if first.eq_ignore_ascii_case("newanim") {
                in_anim = true;
            } else if first.eq_ignore_ascii_case("doneanim") {
                in_anim = false;
            }
        }
    }
    (most, geometry == Some(true))
}

/// Reads an ASCII model.
pub fn read(data: &[u8]) -> Result<Model, MdlError> {
    read_mapped(data).map(|(m, _)| m)
}

/// Reads an ASCII model, and where its nodes and animations are in the
/// text.
pub fn read_mapped(data: &[u8]) -> Result<(Model, SourceMap), MdlError> {
    read_with(data, false)
}

/// Reads an ASCII model; with `implicit_root`, nodes whose parent is not in
/// the file (a walkmesh's, which hang from the object's root) hang from a
/// dummy of that name at the origin.
pub(crate) fn read_with(data: &[u8], implicit_root: bool) -> Result<(Model, SourceMap), MdlError> {
    let text = String::from_utf8_lossy(data);
    let ls = lines(&text);
    let mut notes = Vec::new();
    let mut model = Model { animation_scale: 1.0, ..Default::default() };
    let mut geometry: Vec<RawNode<'_>> = Vec::new();
    let mut anims: Vec<(Animation, Span, Vec<RawNode<'_>>)> = Vec::new();
    let mut in_anim = false;
    let mut i = 0;
    while i < ls.len() {
        let l = &ls[i];
        i += 1;
        match l.words[0].to_ascii_lowercase().as_str() {
            "newmodel" => model.name = l.words.get(1).map(|w| w.to_string()).unwrap_or_default(),
            "setsupermodel" => model.supermodel = resname(l.words.get(2)),
            "classification" => {
                model.classification =
                    Classification::from_name(l.words.get(1).copied().unwrap_or_default());
            }
            "ignorefog" => model.ignore_fog = flag(l.words.get(1)),
            "setanimationscale" => model.animation_scale = num(l.words.get(1)),
            "newanim" => {
                in_anim = true;
                let name = l.words.get(1).map(|w| w.to_string()).unwrap_or_default();
                let span = Span { start: l.number, end: l.number };
                anims.push((Animation { name, ..Default::default() }, span, Vec::new()));
            }
            "doneanim" => {
                if let Some((_, span, _)) = anims.last_mut().filter(|_| in_anim) {
                    span.end = l.number;
                }
                in_anim = false;
            }
            "length" if in_anim => {
                anims.last_mut().expect("in anim").0.length = num(l.words.get(1))
            }
            "transtime" if in_anim => {
                anims.last_mut().expect("in anim").0.transtime = num(l.words.get(1));
            }
            "animroot" if in_anim => {
                anims.last_mut().expect("in anim").0.animroot =
                    l.words.get(1).map(|w| w.to_string()).unwrap_or_default();
            }
            "event" if in_anim => {
                let name = l.words.get(2).map(|w| w.to_string()).unwrap_or_default();
                anims.last_mut().expect("in anim").0.events.push((num(l.words.get(1)), name));
            }
            "node" => {
                let (raw, next) = node_block(&ls, i, l, &mut notes);
                i = next;
                if in_anim {
                    let (_, span, nodes) = anims.last_mut().expect("in anim");
                    span.end = raw.span.end;
                    nodes.push(raw);
                } else {
                    geometry.push(raw);
                }
            }
            _ => {}
        }
    }
    if geometry.is_empty() {
        return Err(MdlError::Empty);
    }
    if implicit_root
        && let Some(parent) = geometry[0].parent.clone()
        && !parent.eq_ignore_ascii_case("null")
        && !geometry.iter().any(|r| r.name.eq_ignore_ascii_case(&parent))
    {
        let root = RawNode { ty: "dummy".into(), name: parent, ..Default::default() };
        geometry.insert(0, root);
    }
    if model.name.is_empty() {
        model.name = geometry[0].name.clone();
    }

    // A node with no `parent` line (or one not read: `PARENT`) is in no
    // tree, and the game leaves it out, with the nodes under it
    // (nwn-mdl-spec MDL-ASCII-031); its number is used all the same
    // (MDL-NODE-010). (The first node is the root either way.)
    let mut out_of_tree: HashSet<String> = HashSet::new();
    let mut kept: HashSet<String> = HashSet::from([geometry[0].name.to_ascii_lowercase()]);
    let mut left_out = Vec::new();
    let mut i = 1;
    while i < geometry.len() {
        let parent = geometry[i].parent.as_ref().map(|p| p.to_ascii_lowercase());
        let under_left_out =
            parent.as_ref().is_some_and(|p| out_of_tree.contains(p) && !kept.contains(p));
        if parent.is_some() && !under_left_out {
            kept.insert(geometry[i].name.to_ascii_lowercase());
            i += 1;
            continue;
        }
        let r = geometry.remove(i);
        let why = if under_left_out { "hangs from a node left out" } else { "has no parent line" };
        note(&mut notes, r.span.start, format!("{}: {why}; left out, as the game does", r.name));
        out_of_tree.insert(r.name.to_ascii_lowercase());
        left_out.push(r.span);
    }

    // Geometry in pre-order.
    let parent_of = parents(&geometry, Some(&mut notes));
    let (order, new_index) = preorder(&parent_of);
    let (mut nodes, meshes): (Vec<Node>, Vec<Option<SourceMesh>>) =
        order.iter().map(|&old| geometry_node(&geometry[old], &mut notes)).unzip();
    for (new, &old) in order.iter().enumerate() {
        nodes[new].parent = parent_of[old].map(|p| new_index[p]);
    }
    for i in 0..nodes.len() {
        if let Some(p) = nodes[i].parent {
            nodes[p].children.push(i);
        }
    }
    // Skin weights: `bone weight` pairs per source vertex, by node name.
    let by_name: HashMap<String, usize> =
        nodes.iter().enumerate().rev().map(|(i, n)| (n.name.to_ascii_lowercase(), i)).collect();
    for (new, &old) in order.iter().enumerate() {
        let raw = &geometry[old];
        let NodeKind::Mesh(m) = &mut nodes[new].kind else { continue };
        let MeshExtra::Skin(skin) = &mut m.extra else { continue };
        let mut bone_of: HashMap<usize, u16> = HashMap::new();
        let mut unknown: HashSet<String> = HashSet::new();
        let mut missing: Vec<String> = Vec::new();
        let mut number: HashMap<String, u16> = HashMap::new();
        let mut missing_rows: Vec<[(u16, f32); 4]> = Vec::new();
        let per_source: Vec<[(u16, f32); 4]> = raw
            .list("weights")
            .iter()
            .map(|r| {
                let mut out = [(0u16, 0.0f32); 4];
                let mut named = [(0u16, 0.0f32); 4];
                for (j, pair) in r.chunks(2).take(4).enumerate() {
                    let (Some(name), Some(w)) = (pair.first(), pair.get(1)) else { continue };
                    let Some(&node) = by_name.get(&name.to_ascii_lowercase()) else {
                        let name = name.to_ascii_lowercase();
                        let n = *number.entry(name.clone()).or_insert_with(|| {
                            missing.push(name.clone());
                            (missing.len() - 1) as u16
                        });
                        named[j] = (n, w.parse().unwrap_or(0.0));
                        unknown.insert(name);
                        continue;
                    };
                    let next = skin.bones.len() as u16;
                    let bone = *bone_of.entry(node).or_insert_with(|| {
                        skin.bones.push(node);
                        next
                    });
                    out[j] = (bone, w.parse().unwrap_or(0.0));
                }
                missing_rows.push(named);
                out
            })
            .collect();
        let mut unknown: Vec<String> = unknown.into_iter().collect();
        unknown.sort();
        for name in unknown {
            note(&mut notes, raw.list_line("weights"), format!("weights: no node {name}"));
        }
        skin.weights = m
            .source
            .iter()
            .map(|&s| per_source.get(s as usize).copied().unwrap_or([(0, 0.0); 4]))
            .collect();
        // (No bone of its own: the names kept for the skeleton a body part
        // hangs from.)
        if skin.bones.is_empty() && !missing.is_empty() {
            let row = |&s: &u32| missing_rows.get(s as usize).copied().unwrap_or([(0, 0.0); 4]);
            let weights = m.source.iter().map(row).collect();
            skin.named = Some(Box::new(crate::NamedBones { names: missing, weights }));
        }
    }
    model.nodes = nodes;
    let mut map = SourceMap {
        nodes: order.iter().map(|&old| geometry[old].span).collect(),
        meshes,
        left_out,
        ..Default::default()
    };

    // Animations: nodes in pre-order, animated vertices and UVs over the
    // mesh's source vertices and texture vertices.
    let source_counts: HashMap<String, (usize, usize)> = geometry
        .iter()
        .map(|r| {
            let uvs =
                if r.list("tverts").is_empty() { r.list("tverts0") } else { r.list("tverts") };
            (r.name.to_ascii_lowercase(), (r.list("verts").len(), uvs.len()))
        })
        .collect();
    for (mut anim, span, raws) in anims {
        let parent_of = parents(&raws, None);
        let (order, new_index) = preorder(&parent_of);
        anim.nodes = order
            .iter()
            .map(|&old| {
                let mut n = anim_node(&raws[old], &source_counts);
                n.parent = parent_of[old].map(|p| new_index[p]);
                n
            })
            .collect();
        for r in &raws {
            for k in r.keys.iter().filter(|k| k.bezier) {
                let width = k.rows.iter().map(|r| r.len().saturating_sub(1)).max().unwrap_or(0);
                if width < 3 || width % 3 != 0 {
                    note(
                        &mut notes,
                        k.line,
                        format!("{}bezierkey: rows need a value and two handles", k.name),
                    );
                }
            }
        }
        map.animations
            .push(AnimationSpan { span, nodes: order.iter().map(|&old| raws[old].span).collect() });
        model.animations.push(anim);
    }
    notes.sort_by_key(|n| n.line);
    map.notes = notes;
    Ok((model, map))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A walkmesh's tree names its faces by number: a face naming a vertex
    /// past `verts` is kept in its place with no area (on a vertex of its
    /// own the mesh has), so that each leaf still names its own face, as
    /// it does in the compiled model. Other meshes leave it out.
    #[test]
    fn a_walkmesh_face_past_the_vertices_keeps_the_tree_s_numbers() {
        let text = |faces: [&str; 3], ty: &str| {
            format!(
                "newmodel m\nbeginmodelgeom m\nnode dummy m\nparent NULL\nendnode\n\
                 node {ty} floor\nparent m\nverts 5\n0 0 0\n1 0 0\n0 1 0\n2 0 0\n2 1 0\n\
                 faces 3\n{}\n{}\n{}\naabb 0 0 0 2 1 0 -1\n0 0 0 1 1 0 0\n\
                 1 0 0 2 1 0 -1\n1 0 0 2 1 0 1\n2 0 0 2 1 0 2\nendnode\n\
                 endmodelgeom m\ndonemodel m\n",
                faces[0], faces[1], faces[2]
            )
        };
        let faces = ["0 1 2 1 0 0 0 1", "1 3 2 1 0 0 0 2", "3 4 2 1 0 0 0 3"];
        let corners = |m: &Mesh, f: &Face| f.vertices.map(|v| m.vertices[v as usize]);
        let sound = read(text(faces, "aabb").as_bytes()).unwrap();
        let sound = sound.nodes[1].mesh().unwrap();
        for (bad, row) in [(0, "0 9 2 1 0 0 0 1"), (2, "3 9 2 1 0 0 0 3")] {
            let mut rows = faces;
            rows[bad] = row;
            let (model, map) = read_mapped(text(rows, "aabb").as_bytes()).unwrap();
            let mesh = model.nodes[1].mesh().unwrap();
            assert_eq!(mesh.faces.len(), 3, "face {bad}");
            let MeshExtra::Aabb(tree) = &mesh.extra else { panic!("no tree") };
            assert!(tree.iter().all(|e| e.face < 3), "face {bad}");
            for (i, (f, g)) in mesh.faces.iter().zip(&sound.faces).enumerate() {
                assert_eq!(f.material, g.material, "face {bad}: face {i}'s material");
                if i != bad {
                    assert_eq!(corners(mesh, f), corners(sound, g), "face {bad}: face {i}");
                }
            }
            let [a, b, c] = mesh.faces[bad].vertices;
            assert!(a == b && b == c && (a as usize) < mesh.vertices.len(), "face {bad}");
            assert!(map.notes.iter().any(|n| n.message.contains("past the 5")), "face {bad}");
            // Compiled, it reads back as it was read.
            let compiled =
                crate::compile::compile(text(rows, "aabb").as_bytes(), &Default::default());
            let back = crate::Model::read(&compiled.unwrap().binary).unwrap();
            let back = back.nodes[1].mesh().unwrap();
            assert_eq!(back.faces.len(), 3, "face {bad}: compiled");
            let MeshExtra::Aabb(tree) = &back.extra else { panic!("no tree") };
            assert!(tree.iter().all(|e| e.face < 3), "face {bad}: compiled");
        }
        // A mesh that is no walkmesh leaves the face out.
        let mut rows = faces;
        rows[0] = "0 9 2 1 0 0 0 1";
        let model = read(text(rows, "trimesh").as_bytes()).unwrap();
        assert_eq!(model.nodes[1].mesh().unwrap().faces.len(), 2);
        // A walkmesh with no vertices keeps no face, and so no tree.
        let none = text(faces, "aabb").replace("verts 5\n0 0 0\n1 0 0\n0 1 0\n2 0 0\n2 1 0\n", "");
        let model = read(none.as_bytes()).unwrap();
        let mesh = model.nodes[1].mesh().unwrap();
        assert!(mesh.faces.is_empty());
        assert_eq!(mesh.extra, MeshExtra::Aabb(Vec::new()));
        // And the lint says what becomes of such a face.
        let said = crate::lint::lint(&text(rows, "aabb"));
        assert!(said.iter().any(|d| d.message.contains("the face is kept with no area")));
    }

    /// A walkmesh's face row with fewer than three vertices (or one that
    /// is no number) keeps its place as one past the vertices does, so
    /// the tree's leaves still name their own faces, and a note says so.
    /// Other meshes leave it out, with a note too.
    #[test]
    fn a_short_walkmesh_face_row_keeps_the_tree_s_numbers() {
        let text = |faces: [&str; 3], ty: &str| {
            format!(
                "newmodel m\nbeginmodelgeom m\nnode dummy m\nparent NULL\nendnode\n\
                 node {ty} floor\nparent m\nverts 5\n0 0 0\n1 0 0\n0 1 0\n2 0 0\n2 1 0\n\
                 faces 3\n{}\n{}\n{}\naabb 0 0 0 2 1 0 -1\n0 0 0 1 1 0 0\n\
                 1 0 0 2 1 0 -1\n1 0 0 2 1 0 1\n2 0 0 2 1 0 2\nendnode\n\
                 endmodelgeom m\ndonemodel m\n",
                faces[0], faces[1], faces[2]
            )
        };
        let faces = ["0 1 2 1 0 0 0 1", "1 3 2 1 0 0 0 2", "3 4 2 1 0 0 0 3"];
        let corners = |m: &Mesh, f: &Face| f.vertices.map(|v| m.vertices[v as usize]);
        let sound = read(text(faces, "aabb").as_bytes()).unwrap();
        let sound = sound.nodes[1].mesh().unwrap();
        for (bad, row) in [(0, "0 1"), (1, "1 3 x 1 0 0 0 2"), (2, "3")] {
            let mut rows = faces;
            rows[bad] = row;
            let (model, map) = read_mapped(text(rows, "aabb").as_bytes()).unwrap();
            let mesh = model.nodes[1].mesh().unwrap();
            assert_eq!(mesh.faces.len(), 3, "face {bad}");
            let MeshExtra::Aabb(tree) = &mesh.extra else { panic!("no tree") };
            assert!(tree.iter().all(|e| e.face < 3), "face {bad}");
            for (i, (f, g)) in mesh.faces.iter().zip(&sound.faces).enumerate() {
                if i != bad {
                    assert_eq!(corners(mesh, f), corners(sound, g), "face {bad}: face {i}");
                    assert_eq!(f.material, g.material, "face {bad}: face {i}'s material");
                }
            }
            let [a, b, c] = mesh.faces[bad].vertices;
            assert!(a == b && b == c && (a as usize) < mesh.vertices.len(), "face {bad}");
            assert!(
                map.notes.iter().any(|n| n.message.contains("fewer than three vertices")),
                "face {bad}: {:?}",
                map.notes
            );
            // Compiled, it reads back as it was read.
            let compiled =
                crate::compile::compile(text(rows, "aabb").as_bytes(), &Default::default());
            let back = crate::Model::read(&compiled.unwrap().binary).unwrap();
            let back = back.nodes[1].mesh().unwrap();
            assert_eq!(back.faces.len(), 3, "face {bad}: compiled");
            // And the lint says what becomes of it.
            let said = crate::lint::lint(&text(rows, "aabb"));
            assert!(said.iter().any(|d| d.message.contains("the face is kept with no area")));
        }
        // A mesh that is no walkmesh leaves the row out, and says so.
        let mut rows = faces;
        rows[0] = "0 1";
        let (model, map) = read_mapped(text(rows, "trimesh").as_bytes()).unwrap();
        assert_eq!(model.nodes[1].mesh().unwrap().faces.len(), 2);
        assert!(map.notes.iter().any(|n| n.message.contains("fewer than three vertices")));
        let said = crate::lint::lint(&text(rows, "trimesh"));
        assert!(said.iter().any(|d| d.message.contains("the face is dropped")));
    }

    /// A key list is as wide as its widest row and every row is filled
    /// up to it: one row of 100,000 numbers among 100,000 rows of one
    /// (400 KB of text) asked for 40 GB. A row is read to one value past
    /// what a compiled model holds, and says so (the review's M2).
    #[test]
    fn one_wide_row_does_not_widen_every_key() {
        for (keyword, most) in [("xkey", 16), ("positionbezierkey", 46), ("alphakey", 16)] {
            let rows = format!("0{}\n{}", " 1".repeat(100_000), "0\n".repeat(100_000));
            let key = format!("{keyword}\n{rows}endlist\n");
            let text = format!(
                "newmodel m\nbeginmodelgeom m\nnode dummy m\nparent NULL\nendnode\n\
                 node trimesh t\nparent m\n{}endnode\nendmodelgeom m\n\
                 newanim a m\nlength 1\nnode dummy m\nparent NULL\n{key}endnode\ndoneanim a m\n\
                 donemodel m\n",
                if keyword == "alphakey" { key.as_str() } else { "" },
            );
            assert!(text.len() < 1_300_000);
            let (model, map) = read_mapped(text.as_bytes()).unwrap();
            let c = if keyword == "alphakey" {
                model.nodes[1].controllers.iter().find(|c| c.name == "alpha").unwrap()
            } else {
                &model.animations[0].nodes[0].controllers[0]
            };
            assert_eq!((c.times.len(), c.columns), (100_001, most), "{keyword}");
            assert_eq!(c.values.len(), 100_001 * most);
            assert!(c.handles.is_empty());
            let said = format!("{keyword}: a key holds at most");
            assert!(map.notes.iter().any(|n| n.message.starts_with(&said)), "{:?}", map.notes);
        }
        // A key of what fits, and of one more, is read as written.
        let text = format!(
            "newmodel m\nbeginmodelgeom m\nnode dummy m\nparent NULL\nendnode\nendmodelgeom m\n\
             newanim a m\nnode dummy m\nparent NULL\nxkey\n0{}\nykey\n0{}\nendnode\n\
             doneanim a m\ndonemodel m\n",
            " 1".repeat(15),
            " 1".repeat(16),
        );
        let (model, map) = read_mapped(text.as_bytes()).unwrap();
        let keys = &model.animations[0].nodes[0].controllers;
        assert_eq!((keys[0].columns, keys[1].columns), (15, 16));
        assert!(map.notes.is_empty(), "{:?}", map.notes);
    }

    /// A blank line among a skin's weights is a vertex without any: the
    /// rows after it stay with their vertices (a Vault model, Mindwitness).
    #[test]
    fn a_blank_line_among_skin_weights_is_a_vertex_without_any() {
        let text = "\
newmodel s
setsupermodel s NULL
beginmodelgeom s
node dummy s
  parent NULL
endnode
node dummy bone_a
  parent s
endnode
node dummy bone_b
  parent s
endnode
node skin hide
  parent s
  bitmap x
  verts 3
    0 0 0
    1 0 0
    0 1 0
  tverts 3
    0 0 0
    1 0 0
    0 1 0
  faces 1
    0 1 2 1 0 1 2 0
  weights 3
    bone_a 1.0
    
    bone_b 1.0
endnode
endmodelgeom s
donemodel s
";
        let m = read(text.as_bytes()).unwrap();
        let hide = m.nodes.iter().find(|n| n.name == "hide").unwrap();
        let NodeKind::Mesh(mesh) = &hide.kind else { panic!("a mesh") };
        let MeshExtra::Skin(skin) = &mesh.extra else { panic!("a skin") };
        let of = |source: u32| {
            let v = mesh.source.iter().position(|&s| s == source).unwrap();
            skin.weights[v]
                .iter()
                .filter(|w| w.1 > 0.0)
                .map(|w| m.nodes[skin.bones[w.0 as usize]].name.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(of(0), ["bone_a"]);
        assert!(of(1).is_empty(), "the blank line's vertex has no bone");
        assert_eq!(of(2), ["bone_b"], "the last keeps its own");
        // An empty line counts for nothing, and each row is its vertex's:
        // the last too in a list with all of its rows. In one short of them
        // the next line is taken as the last row (rule E, the client's card
        // EM: before it, the empty line was the vertex without any).
        let spaced =
            text.replace("    \n    bone_b 1.0\n", "\n    bone_b 1.0\n    bone_a 0.5 bone_b 0.5\n");
        let short = text.replace("    \n    bone_b 1.0\n", "\n    bone_b 1.0\n  shininess 0\n");
        for (text, middle, last) in
            [(spaced, vec!["bone_b"], vec!["bone_a", "bone_b"]), (short, vec!["bone_b"], vec![])]
        {
            let (m, map) = read_mapped(text.as_bytes()).unwrap();
            let notes = &map.notes;
            // (Rule E: the short list's `shininess 0` is its row, whose bone
            // the reader does not find.)
            let no_bone = "weights: no node shininess";
            assert!(
                notes.iter().all(|n| !n.message.contains("weights") || n.message == no_bone),
                "{notes:?}"
            );
            let hide = m.nodes.iter().find(|n| n.name == "hide").unwrap();
            let NodeKind::Mesh(mesh) = &hide.kind else { panic!("a mesh") };
            let MeshExtra::Skin(skin) = &mesh.extra else { panic!("a skin") };
            let of = |source: u32| {
                let v = mesh.source.iter().position(|&s| s == source).unwrap();
                let w = skin.weights[v].iter().filter(|w| w.1 > 0.0);
                w.map(|w| m.nodes[skin.bones[w.0 as usize]].name.as_str()).collect::<Vec<_>>()
            };
            assert_eq!((of(0), of(1), of(2)), (vec!["bone_a"], middle, last));
        }
    }

    /// A skin of `count` vertices whose weights are `rows`, with four
    /// keyword lines after them, as the client's cards of rule E have.
    fn weights_card(count: usize, rows: &str) -> String {
        let verts: String = (0..count).map(|i| format!("    {i} 0 0\n")).collect();
        let faces: String = (2..count)
            .map(|i| format!("    {} {} {i} 1 {} {} {i} 0\n", i - 2, i - 1, i - 2, i - 1))
            .collect();
        format!(
            "newmodel s\nsetsupermodel s NULL\nbeginmodelgeom s\nnode dummy s\n  parent NULL\n\
             endnode\nnode dummy ba\n  parent s\nendnode\nnode dummy bb\n  parent s\nendnode\n\
             node skin hide\n  parent s\n  bitmap x\n  verts {count}\n{verts}  tverts {count}\n\
             {verts}  faces {}\n{faces}  weights {count}\n{rows}{}endnode\nendmodelgeom s\n\
             donemodel s\n",
            count - 2,
            "  shininess 1\n".repeat(4),
        )
    }

    /// A letter a vertex, in the text's order: the bone that weighs it
    /// (`A`, `B`), `-` where none does.
    fn weighed_by(text: &str) -> String {
        let m = read(text.as_bytes()).unwrap();
        let hide = m.nodes.iter().find(|n| n.name == "hide").unwrap();
        let NodeKind::Mesh(mesh) = &hide.kind else { panic!("a mesh") };
        let MeshExtra::Skin(skin) = &mesh.extra else { panic!("a skin") };
        (0..mesh.source.len() as u32)
            .map(|s| {
                let v = mesh.source.iter().position(|&x| x == s).unwrap();
                match skin.weights[v].iter().find(|w| w.1 > 0.0) {
                    Some(w) if m.nodes[skin.bones[w.0 as usize]].name == "ba" => 'A',
                    Some(_) => 'B',
                    None => '-',
                }
            })
            .collect()
    }

    /// The lines of a card, four a letter: `A` and `B` the bones' rows,
    /// `S` a line of four spaces, `E` an empty line.
    fn card_rows(letters: &str) -> String {
        let row = |c| match c {
            'A' => "    ba 1\n",
            'B' => "    bb 1\n",
            'S' => "    \n",
            _ => "\n",
        };
        letters.chars().map(|c| row(c).repeat(4)).collect()
    }

    /// Rule E by the client's six cards and their control (client
    /// 8193.37-17): an empty line among the weights counts for nothing, a
    /// line of spaces is a vertex no bone weighs, and neither the list's
    /// being short nor the line's being before the first row tells.
    #[test]
    fn rule_e_reads_the_clients_cards() {
        let cards = [
            ("BC", "ABAA", "ABAA"),
            ("SP", "ASBA", "A-BA"),
            ("EM", "AEBA", "ABA-"),
            ("WS", "ASBAA", "A-BA"),
            ("WE", "AEBAA", "ABAA"),
            ("LS", "SBAA", "-BAA"),
            ("LE", "EBAA", "BAA-"),
        ];
        let read: Vec<_> = (cards.iter())
            .map(|(card, rows, _)| (*card, weighed_by(&weights_card(16, &card_rows(rows)))))
            .collect();
        let expected: Vec<_> = (cards.iter())
            .map(|(card, _, e)| (*card, e.chars().map(|c| c.to_string().repeat(4)).collect()))
            .collect::<Vec<(_, String)>>();
        assert_eq!(read, expected);
    }

    /// The spec's, not seen in the client: a line whose first byte is CR
    /// (an empty line of a CRLF text, or with a second CR) counts for
    /// nothing, and a CRLF line of spaces is a vertex.
    #[test]
    fn rule_e_by_the_spec_an_empty_crlf_line_counts_for_nothing() {
        for (rows, expected) in [
            ("ba 1\n\nbb 1\nba 1\n", "AB"),
            ("\nba 1\nbb 1\n", "AB"),
            ("ba 1\n\r\nbb 1\n", "AB"),
            ("ba 1\n    \nbb 1\n", "A-"),
        ] {
            let text = weights_card(3, rows).replace('\n', "\r\n");
            assert_eq!(weighed_by(&text)[..2], *expected, "{rows:?}");
        }
    }

    /// The spec's, not seen in the client: a line of tabs, or of tabs and
    /// spaces, is a vertex as a line of spaces is.
    #[test]
    fn rule_e_by_the_spec_a_tab_line_is_a_vertex() {
        for white in ["\t", "\t  ", "  \t"] {
            for (rows, expected) in [
                (format!("{white}\nba 1\nbb 1\n"), "-AB"),
                (format!("ba 1\n{white}\nbb 1\nba 1\n"), "A-B"),
            ] {
                assert_eq!(weighed_by(&weights_card(3, &rows)), expected, "{rows:?}");
            }
        }
    }

    /// The spec's, not seen in the client: a line of spaces is a vertex
    /// with a comment line after it or before it too. (That the comment
    /// itself is a row, MDL-ASCII-003, Moonglow does not follow: it skips
    /// the line, as before rule E.)
    #[test]
    fn rule_e_by_the_spec_a_comment_takes_no_line_of_spaces_away() {
        for (rows, expected) in [
            ("ba 1\n    \n# a\nbb 1\n", "A-B"),
            ("ba 1\n# a\n    \nbb 1\n", "A-B"),
            ("  \n  # a\n  \nbb 1\n", "--B"),
            ("ba 1\n\n# a\nbb 1\nba 1\n", "ABA"),
            ("ba 1\n# a\nbb 1\nba 1\n", "ABA"),
        ] {
            assert_eq!(weighed_by(&weights_card(3, rows)), expected, "{rows:?}");
        }
    }

    /// Lines of spaces past the list's count, or in another list, are
    /// nothing, and a vertex's line before a list's end counts.
    #[test]
    fn rule_e_stops_at_the_lists_count_and_its_end() {
        for (rows, expected) in [
            ("ba 1\n  \n  \n  \n  \n", "A--"),
            ("ba 1\nbb 1\n  \nendlist\n", "AB-"),
            ("ba 1\nbb 1\nba 1\n  \n  \nendlist\n", "ABA"),
        ] {
            assert_eq!(weighed_by(&weights_card(3, rows)), expected, "{rows:?}");
        }
        let spaced =
            weights_card(3, "ba 1\nbb 1\nba 1\n").replace("    1 0 0\n", "  \n    1 0 0\n");
        assert_eq!(weighed_by(&spaced), "ABA");
        // (The vertices are their own rows', and a list white lines fill
        // leaves the line after them to the node.)
        for (text, texture) in [
            (spaced, "x"),
            (weights_card(3, "ba 1\n  \n  \n  bitmap y\n"), "y"),
            (weights_card(3, "ba 1\n  \n  \n  \n  \n  bitmap y\n"), "y"),
        ] {
            let m = read(text.as_bytes()).unwrap();
            let mesh = m.nodes.iter().find(|n| n.name == "hide").unwrap().mesh().unwrap();
            let last = mesh.source.iter().position(|&s| s == 2).unwrap();
            assert_eq!(mesh.vertices[last], [2.0, 0.0, 0.0]);
            assert_eq!(mesh.textures[0].as_deref(), Some(texture), "{text}");
        }
    }

    /// The reader says once a list, at the first such line, that white
    /// lines were taken as vertices, and nothing of empty lines, of those
    /// past the list's count or in another list.
    #[test]
    fn rule_e_is_said_once_a_list_at_its_first_white_line() {
        let one = "weights: 1 line of white space is a vertex no bone weighs";
        let of =
            |n: usize| format!("weights: {n} lines of white space are vertices no bone weighs");
        for (rows, at, said) in [
            ("ba 1\n  \nbb 1\n", 2, Some(one.to_string())),
            ("\t\nba 1\nbb 1\n", 1, Some(one.to_string())),
            ("\n  \n\nba 1\n# a\n\t\n", 2, Some(of(2))),
            ("ba 1\n# a\n  \n# b\nbb 1\n", 3, Some(one.to_string())),
            ("\n# a\n  \n\n  \nbb 1\n", 3, Some(of(2))),
            ("  \n  \n  \n  \n", 1, Some(of(3))),
            ("ba 1\n\nbb 1\n\nba 1\n", 0, None),
            ("ba 1\nbb 1\nba 1\n  \n  \n", 0, None),
        ] {
            for text in [weights_card(3, rows), weights_card(3, rows).replace('\n', "\r\n")] {
                let list = text.lines().position(|l| l.starts_with("  weights")).unwrap() + 1;
                let notes = read_mapped(text.as_bytes()).unwrap().1.notes;
                let found: Vec<_> = (notes.into_iter())
                    .filter(|n| n.message.contains("white space"))
                    .map(|n| (n.line - list, n.message))
                    .collect();
                let expected: Vec<_> = said.iter().map(|s| (at, s.clone())).collect();
                assert_eq!(found, expected, "{rows:?}");
            }
        }
        // Two skins: each list's own lines.
        let card = weights_card(3, "ba 1\n  \nbb 1\n");
        let second = card.find("node skin").unwrap()..card.find("endmodelgeom").unwrap();
        let skin = card[second.clone()].replace("skin hide", "skin hide2");
        let text = format!("{}{skin}{}", &card[..second.end], &card[second.end..]);
        let notes = read_mapped(text.as_bytes()).unwrap().1.notes;
        let said: Vec<_> = notes.iter().filter(|n| n.message == one).map(|n| n.line).collect();
        let lists = text.lines().enumerate().filter(|(_, l)| l.starts_with("  weights"));
        assert_eq!(said, lists.map(|(i, _)| i + 3).collect::<Vec<_>>(), "{notes:?}");
        // Another list's are nothing.
        let spaced = card.replace("    1 0 0\n", "  \n    1 0 0\n").replace("  \nbb 1", "bb 1");
        let notes = read_mapped(spaced.as_bytes()).unwrap().1.notes;
        assert!(!notes.iter().any(|n| n.message.contains("white space")), "{notes:?}");
    }

    /// Cut at every byte, a card reads or is an error, and the linter has
    /// its say: neither panics.
    #[test]
    fn rule_e_survives_a_cut_at_every_byte() {
        for rows in ["  \nba 1\n\t\n\n# a\nbb 1\n", "\r\nba 1\r\n  \r\nbb 1\r\n"] {
            let text = weights_card(4, rows);
            for end in 0..=text.len() {
                let _ = read_mapped(&text.as_bytes()[..end]);
                crate::lint::check(&text[..end]);
            }
        }
    }

    const CUBE_ISH: &str = "\
# a test model
filedependancy test.max
newmodel test
setsupermodel test NULL
classification Character
setanimationscale 1.5
beginmodelgeom test
node dummy test
  parent NULL
endnode
node trimesh Plane01
  parent test
  position 1 2 3
  orientation 0 0 1 3.14159265
  bitmap tex01
  Diffuse 0.5 0.5 0.5 1
  setfillumcolor 0.1 0.2 0.3
  verts 4
    0 0 0
    1 0 0
    1 1 0
    0 1 0
  tverts 4
    0 0 0
    1 0 0
    1 1 0
    0 1 0
  faces 2
    0 1 2 1 0 1 2 3
    0 2 3 1 0 2 3 3
endnode
node danglymesh Cape
  parent Plane01
  verts 3
    0 0 0
    1 0 0
    0 1 0
  faces 1
    0 1 2 0 0 0 0 0
  constraints 3
    0
    128
    255
  displacement 0.5
endnode
node light Light01
  parent test
  color 1 0.5 0
  radius 5
  ndynamictype 1
  flaresizes 2 0.5 1
endnode
endmodelgeom test
newanim walk test
  length 1.0
  transtime 0.25
  animroot test
  event 0.5 snd_footstep
  node dummy test
    parent NULL
  endnode
  node trimesh Plane01
    parent test
    positionkey
      0 0 0 0
      1 0 0 1
    endlist
    orientationkey 1
      0 0 0 1 0
    alpha 0.5
  endnode
doneanim walk test
donemodel test
";

    /// Every prefix of a model (cut inside a keyword, a number, a list, an
    /// animation) reads as a model or is an error: never a panic.
    #[test]
    fn truncated_input_is_an_error_or_a_model() {
        let skin = "newmodel s\nbeginmodelgeom s\nnode dummy s\nparent NULL\nendnode\n\
                    node skin hide\nparent s\nverts 2\n0 0 0\n1 0 0\nfaces 1\n0 1 1 1 0 0 0 0\n\
                    weights 2\ns 1.0\ns 0.5 s 0.5\naabb 0 0 0 1 1 1 -1\nendnode\n\
                    endmodelgeom s\ndonemodel s\n";
        for text in [CUBE_ISH, skin] {
            for len in 0..text.len() {
                let _ = read(&text.as_bytes()[..len]);
                let _ = read_mapped(&text.as_bytes()[..len]);
            }
        }
    }

    #[test]
    fn a_small_model() {
        let m = read(CUBE_ISH.as_bytes()).unwrap();
        assert_eq!(m.name, "test");
        assert_eq!(m.supermodel, None);
        assert_eq!(m.classification, Classification::Character);
        assert_eq!(m.animation_scale, 1.5);
        let names: Vec<&str> = m.nodes.iter().map(|n| n.name.as_str()).collect();
        assert_eq!(names, ["test", "Plane01", "Cape", "Light01"]);
        assert_eq!(m.nodes[1].parent, Some(0));
        assert_eq!(m.nodes[2].parent, Some(1));
        assert_eq!(m.nodes[0].children, [1, 3]);
        let plane = &m.nodes[1];
        assert_eq!(plane.position, [1.0, 2.0, 3.0]);
        assert!((plane.orientation[2] - 1.0).abs() < 1e-6);
        // (`setfillumcolor`, a misspelling, means nothing to the game:
        // nwn-mdl-spec's zspec_setfill.)
        assert_eq!(plane.value("selfillumcolor"), None);
        let mesh = plane.mesh().unwrap();
        assert_eq!(mesh.textures[0].as_deref(), Some("tex01"));
        assert_eq!(mesh.diffuse, [0.5, 0.5, 0.5]);
        // Two triangles sharing an edge, one smoothing group, flat: 4 vertices.
        assert_eq!(mesh.vertices.len(), 4);
        assert_eq!(mesh.faces.len(), 2);
        assert_eq!(mesh.faces[0].material, 3);
        assert_eq!(mesh.normals[0], [0.0, 0.0, 1.0]);
        assert_eq!(mesh.uvs[0][2], [1.0, 1.0]);
        let MeshExtra::Dangly(d) = &m.nodes[2].mesh().unwrap().extra else { panic!("dangly") };
        assert_eq!(d.constraints, [0.0, 128.0, 255.0]);
        assert_eq!(d.displacement, 0.5);
        let NodeKind::Light(l) = &m.nodes[3].kind else { panic!("light") };
        assert_eq!(l.dynamic_type, 1);
        assert_eq!(l.flare_sizes, [0.5, 1.0]);
        assert_eq!(m.nodes[3].value("color"), Some(&[1.0, 0.5, 0.0][..]));
        assert_eq!(m.nodes[3].value("radius"), Some(&[5.0][..]));
        let walk = m.animation("WALK").unwrap();
        assert_eq!(walk.length, 1.0);
        assert_eq!(walk.events, [(0.5, "snd_footstep".to_string())]);
        let a = &walk.nodes[1];
        assert_eq!(a.name, "Plane01");
        let pos = &a.controllers[0];
        assert_eq!(pos.name, "position");
        assert_eq!(pos.times, [0.0, 1.0]);
        assert_eq!(pos.row(1), [0.0, 0.0, 1.0]);
        let o = &a.controllers[1];
        assert_eq!(o.row(0), [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(a.controllers[2].name, "alpha");
    }

    #[test]
    fn smoothing_groups_split_vertices() {
        // Two faces at a right angle sharing an edge: same group smooths
        // (4 vertices), different groups split the edge (6).
        let mdl = |g2: u32| {
            format!(
                "newmodel t\nbeginmodelgeom t\nnode dummy t\nendnode\nnode trimesh m\nparent t\n\
                 verts 4\n0 0 0\n1 0 0\n0 1 0\n0 0 1\nfaces 2\n0 1 2 1 0 0 0 0\n0 3 1 {g2} 0 0 0 0\n\
                 endnode\nendmodelgeom t\ndonemodel t\n"
            )
        };
        let count = |g2| {
            let m = read(mdl(g2).as_bytes()).unwrap();
            m.nodes[1].mesh().unwrap().vertices.len()
        };
        assert_eq!(count(1), 4);
        assert_eq!(count(2), 6);
    }

    #[test]
    fn integers_wrap_as_in_c() {
        let mdl = "newmodel t\nbeginmodelgeom t\nnode dummy t\nendnode\nnode emitter e\nparent t\n\
                   spawntype -1\nxgrid 2.7\nrenderorder -2\nendnode\nendmodelgeom t\n";
        let m = read(mdl.as_bytes()).unwrap();
        let NodeKind::Emitter(e) = &m.nodes[1].kind else { panic!("emitter") };
        assert_eq!(e.spawntype, 0xFFFF_FFFF, "as the game's compiler stores it");
        assert_eq!(e.xgrid, 2);
        assert_eq!(e.render_order, 0xFFFE, "16 bits, as compiled");
    }

    #[test]
    fn bezier_keys_keep_their_handles() {
        let mdl = "newmodel t\nbeginmodelgeom t\nnode dummy t\nendnode\nendmodelgeom t\n\
                   newanim a t\nlength 2\nnode dummy t\nparent NULL\n\
                   positionbezierkey 2\n0 0 0 0 0.1 0.2 0.3 0.4 0.5 0.6\n2 1 1 1 0.7 0.8 0.9 1.1 1.2 1.3\n\
                   endlist\nscalebezierkey 1\n0 1 2\nendnode\ndoneanim a t\n";
        let (m, map) = read_mapped(mdl.as_bytes()).unwrap();
        let c = &m.animations[0].nodes[0].controllers;
        assert_eq!(c[0].name, "position");
        assert_eq!((c[0].columns, c[0].row(1)), (3, &[1.0, 1.0, 1.0][..]));
        assert!(c[0].is_bezier());
        assert_eq!(c[0].handles[..6], [0.1, 0.2, 0.3, 0.4, 0.5, 0.6]);
        // Two values a key cannot be a value and two handles: linear.
        assert!(!c[1].is_bezier() && c[1].columns == 2);
        assert_eq!(map.notes.len(), 1, "{:?}", map.notes);
        assert!(map.notes[0].message.starts_with("scalebezierkey"));
    }

    #[test]
    fn an_animation_s_self_illumination_is_one_controller_under_either_spelling() {
        // Keys under one spelling and a single value under the other: the
        // keys are the controller (as for a keyword spelled alike twice).
        let mdl = "newmodel t\nbeginmodelgeom t\nnode dummy t\nendnode\nnode trimesh m\nparent t\n\
                   endnode\nendmodelgeom t\n\
                   newanim a t\nlength 1\nnode trimesh m\nparent t\n\
                   selfillumcolorkey 2\n0 0 0 0\n1 1 1 1\nendlist\n\
                   setfillumcolor 0.5 0.5 0.5\nendnode\ndoneanim a t\n";
        let m = read(mdl.as_bytes()).unwrap();
        let names: Vec<&str> =
            m.animations[0].nodes[0].controllers.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["selfillumcolor"]);
        assert_eq!(m.animations[0].nodes[0].controllers[0].times.len(), 2);
    }

    /// A light reads as the game reads it (nwn-mdl-spec's zspec_light):
    /// its values for what is left out, and none of the spellings tools
    /// have written that it does not read; a node whose `parent` is in
    /// capitals is in no tree, as the game skips the line.
    #[test]
    fn lights_and_parents_read_as_the_game_reads_them() {
        let mdl = "newmodel t\nbeginmodelgeom t\nnode dummy t\n  parent NULL\nendnode\n\
                   node light bare\n  parent t\nendnode\n\
                   node light spelt\n  parent t\n  ambient_only 1\n  fading_light 0\n\
                   n_dynamic_type 0\n  affect_dynamic 0\nendnode\n\
                   node light given\n  parent t\n  ambientonly 1\n  fadinglight 0\n\
                   ndynamictype 0\n  lightpriority 2\nendnode\n\
                   node dummy caps\n  PARENT bare\nendnode\nendmodelgeom t\ndonemodel t\n";
        let m = read(mdl.as_bytes()).unwrap();
        let light = |name: &str| match &m.nodes.iter().find(|n| n.name == name).unwrap().kind {
            NodeKind::Light(l) => l.clone(),
            _ => panic!("{name} is a light"),
        };
        for name in ["bare", "spelt"] {
            let l = light(name);
            let read = (l.priority, l.ambient_only, l.dynamic_type, l.affect_dynamic, l.fading);
            assert_eq!(read, (5, false, 1, true, true), "{name}");
        }
        let l = light("given");
        assert_eq!((l.priority, l.ambient_only, l.dynamic_type, l.fading), (2, true, 0, false));
        // (`PARENT`: no parent read, so in no tree: left out, as the game
        // leaves it out, MDL-ASCII-031.)
        assert!(m.nodes.iter().all(|n| n.name != "caps"));
    }

    /// A node with no `parent` line is left out with the nodes under it
    /// (nwn-mdl-spec MDL-ASCII-031), and the reader says so; its lines are
    /// kept for its part number. The root needs none.
    #[test]
    fn a_node_with_no_parent_line_is_left_out() {
        let mdl = "newmodel t\nbeginmodelgeom t\nnode dummy t\nendnode\n\
                   node dummy a\n  parent t\nendnode\n\
                   node dummy loose\nendnode\n\
                   node dummy under\n  parent loose\nendnode\n\
                   node dummy b\n  parent a\nendnode\nendmodelgeom t\ndonemodel t\n";
        let (m, map) = read_mapped(mdl.as_bytes()).unwrap();
        let names: Vec<&str> = m.nodes.iter().map(|n| n.name.as_str()).collect();
        assert_eq!(names, ["t", "a", "b"]);
        assert_eq!(map.left_out.len(), 2);
        assert_eq!(map.left_out[0].start, 8);
        assert!(map.notes.iter().any(|n| n.message.contains("loose: has no parent line")));
    }

    #[test]
    fn tangents_follow_their_vertex() {
        let mdl = "newmodel t\nbeginmodelgeom t\nnode dummy t\nendnode\nnode trimesh m\nparent t\n\
                   renderhint NormalAndSpecMapped\nverts 3\n0 0 0\n1 0 0\n0 1 0\n\
                   tangents 3\n1 0 0 1\n0 1 0 -1\n0 0 1 1\nfaces 1\n2 1 0 1 0 0 0 0\n\
                   endnode\nendmodelgeom t\n";
        let m = read(mdl.as_bytes()).unwrap();
        let mesh = m.nodes[1].mesh().unwrap();
        assert_eq!(mesh.renderhint.as_deref(), Some("normalandspecmapped"));
        let at = |v: u32| mesh.tangents[mesh.source.iter().position(|&s| s == v).unwrap()];
        assert_eq!(at(1), [0.0, 1.0, 0.0, -1.0]);
        assert_eq!(at(2), [0.0, 0.0, 1.0, 1.0]);
    }

    #[test]
    fn source_map_and_notes() {
        let text = "\
newmodel t

beginmodelgeom t
node dummy t
  parent NULL
endnode
node trimesh b
  parent a
  verts 3
    0 0 0
    1 0 0
  faces 2
    0 1 2 1 0 0 0 0
    0 1 1 1 0 0 0 0
endnode
node dummy a
  parent t
endmodelgeom t
newanim go t
  node dummy t
    parent NULL
  endnode
doneanim go t
";
        let (m, map) = read_mapped(text.as_bytes()).unwrap();
        let names: Vec<&str> = m.nodes.iter().map(|n| n.name.as_str()).collect();
        assert_eq!(names, ["t", "b", "a"]);
        assert_eq!(map.nodes[0], Span { start: 4, end: 6 });
        assert_eq!(map.nodes[1], Span { start: 7, end: 15 });
        assert_eq!(map.nodes[2], Span { start: 16, end: 17 }, "no endnode: to its last line");
        assert_eq!(map.node_at(10), Some(1));
        assert_eq!(map.node_at(2), None);
        assert_eq!(map.animations[0].span, Span { start: 19, end: 23 });
        assert_eq!(map.animations[0].nodes, [Span { start: 20, end: 22 }]);
        let notes: Vec<(usize, &str)> =
            map.notes.iter().map(|n| (n.line, n.message.as_str())).collect();
        assert_eq!(
            notes,
            [
                (7, "b: parent a is not a node before it; it hangs from the root"),
                (9, "verts: 2 of 3 rows"),
                (12, "1 faces refer to vertices past the 2 given and are left out"),
                (16, "node a has no endnode"),
            ]
        );
    }

    /// The other texture coordinate sets (`tverts1`…`tverts3`, a custom
    /// shader's `vTcIn1`…`vTcIn3`): each corner takes its face's texture
    /// vertex in every set, and corners that differ in any set are
    /// vertices of their own.
    #[test]
    fn every_texture_coordinate_set_is_read() {
        let text = "\
newmodel u
beginmodelgeom u
node dummy u
  parent NULL
endnode
node trimesh card
  parent u
  bitmap x
  verts 4
    0 0 0
    1 0 0
    1 1 0
    0 1 0
  tverts 4
    0 0 0
    1 0 0
    1 1 0
    0 0 0
  tverts1 4
    0.1 0 0
    0.2 0 0
    0.2 1 0
    0.9 0 0
  tverts2 4
    0.3 0 0
    0.4 0 0
    0.4 1 0
    0.3 0 0
  tverts3 4
    0.5 0 0
    0.6 0 0
    0.6 1 0
    0.5 0 0
  faces 2
    0 1 2 1 0 1 2 0
    0 2 3 1 3 2 1 0
endnode
endmodelgeom u
donemodel u
";
        let m = read(text.as_bytes()).unwrap();
        let mesh = m.nodes.iter().find(|n| n.name == "card").unwrap().mesh().unwrap();
        // Vertex 0 of the second face is texture vertex 3: the same as 0 in
        // `tverts`, `tverts2` and `tverts3`, not in `tverts1`: its own.
        assert_eq!(mesh.vertices.len(), 5);
        assert!(mesh.uvs.iter().all(|set| set.len() == 5));
        let second = mesh.faces[1].vertices;
        assert_ne!(second[0], mesh.faces[0].vertices[0]);
        let corner = |set: usize, v: u32| mesh.uvs[set][v as usize];
        assert_eq!(corner(0, second[0]), [0.0, 0.0]);
        assert_eq!(corner(1, second[0]), [0.9, 0.0]);
        assert_eq!(corner(2, second[0]), [0.3, 0.0]);
        assert_eq!(corner(3, second[0]), [0.5, 0.0]);
        // (Its third corner is texture vertex 1, in every set.)
        assert_eq!(
            [0, 1, 2, 3].map(|s| corner(s, second[2])),
            [[1.0, 0.0], [0.2, 0.0], [0.4, 0.0], [0.6, 0.0]]
        );
        // A mesh of `tverts` alone has the other sets empty.
        let one = text.split("  tverts1").next().unwrap().to_string()
            + &text[text.find("  faces").unwrap()..];
        let m = read(one.as_bytes()).unwrap();
        let mesh = m.nodes.iter().find(|n| n.name == "card").unwrap().mesh().unwrap();
        assert_eq!(mesh.uvs.iter().map(Vec::len).collect::<Vec<_>>(), [4, 0, 0, 0]);
    }

    #[test]
    fn preorder_follows_file_order_of_children() {
        let (order, _) = preorder(&[None, Some(0), Some(0), Some(1)]);
        assert_eq!(order, [0, 1, 3, 2]);
    }

    #[test]
    fn orientation_bezier_requires_12_floats_else_falls_back_to_linear() {
        let short = key_controller("orientation", &[vec![0.0, 0.0, 0.0, 1.0, 0.5, 0.1, 0.2]], true);
        assert_eq!(short.columns, 4);
        assert_eq!(short.values.len(), 4);
        assert!(short.handles.is_empty());

        let full = key_controller(
            "orientation",
            &[vec![0.0, 0.0, 0.0, 1.0, 0.5, 0.0, 1.0, 0.0, 0.2, 1.0, 0.0, 0.0, 0.3]],
            true,
        );
        assert_eq!(full.columns, 4);
        assert_eq!(full.values.len(), 4);
        assert_eq!(full.handles.len(), 8);
    }

    /// A skin none of whose bones is a node keeps the names its text gives
    /// ([`Skin::named`]), and neither what is written nor what is compiled
    /// is changed by them; one with a bone of its own keeps none.
    #[test]
    fn a_skin_s_bones_that_are_no_nodes_are_kept_by_name_and_not_written() {
        let text = |first: &str| {
            format!(
                "newmodel s\nsetsupermodel s NULL\nclassification character\nbeginmodelgeom s\n\
                 node dummy s\n  parent NULL\nendnode\nnode dummy mine\n  parent s\nendnode\n\
                 node skin hide\n  parent s\n  bitmap s\n  verts 3\n    0 0 0\n    1 0 0\n    0 1 0\n\
                 tverts 3\n    0 0 0\n    1 0 0\n    0 1 0\n  faces 1\n    0 1 2 1 0 1 2 0\n\
                 weights 3\n    {first} 1\n    Torso_g 0.25 neck_g 0.75\n    torso_g 1\nendnode\n\
                 endmodelgeom s\ndonemodel s\n"
            )
        };
        let skin_of = |m: &Model| {
            let mesh = m.nodes.iter().find_map(|n| n.mesh()).unwrap();
            let MeshExtra::Skin(s) = &mesh.extra else { panic!("a skin") };
            (s.clone(), mesh.source.clone())
        };
        let model = read(text("pelvis_g").as_bytes()).unwrap();
        let (skin, source) = skin_of(&model);
        assert!(skin.bones.is_empty());
        let named = skin.named.expect("kept");
        assert_eq!(named.names, ["pelvis_g", "torso_g", "neck_g"]);
        let at = |s: u32| named.weights[source.iter().position(|&x| x == s).unwrap()];
        assert_eq!(at(0)[0], (0, 1.0));
        assert_eq!(at(1)[..2], [(1, 0.25), (2, 0.75)]);
        assert_eq!(at(2)[0], (1, 1.0));
        // (Without them: the same text and the same binary.)
        let mut without = model.clone();
        for n in &mut without.nodes {
            if let NodeKind::Mesh(m) = &mut n.kind
                && let MeshExtra::Skin(s) = &mut m.extra
            {
                s.named = None;
            }
        }
        assert_ne!(model, without);
        let ascii = |m: &Model| crate::ascii_write::to_ascii(m, &Default::default());
        assert_eq!(ascii(&model), ascii(&without));
        let parts = crate::binary_write::PartNumbers { numbers: vec![0, 1, 2], count: 3 };
        let binary = |m: &Model| crate::binary_write::write(m, &parts).unwrap();
        assert_eq!(binary(&model), binary(&without));
        let (skin, _) = skin_of(&read(text("mine").as_bytes()).unwrap());
        assert_eq!((skin.bones.len(), skin.named), (1, None));
    }
}
