//! Models: the game's MDL files, binary (compiled) and ASCII, read into one
//! data model for the renderer.
//!
//! - Nodes are kept in pre-order (`nodes[0]` is the root), with parent and
//!   child indices; a node's type is its [`NodeKind`].
//! - Meshes are stored per corner, as the binary format stores them: every
//!   vertex stream shares one index, which faces use. The ASCII loader
//!   de-indexes its separate vertex and texture-vertex lists, splitting
//!   vertices where smoothing groups give different normals, and keeps each
//!   render vertex's source vertex so per-vertex data (skin weights, dangly
//!   constraints, animated vertices) still applies.
//! - Controllers are keyed by lower-case name (`position`, `orientation`,
//!   `alpha`, `birthrate`, …); orientations are always quaternions
//!   (x, y, z, w), as binary files store them (ASCII's axis-angle is
//!   converted). A model's own controllers are its rest pose; animations
//!   carry keyed ones.
//! - Walkmesh files (`.wok`, `.pwk`, `.dwk`) are read by [`walkmesh`].

pub mod ascii;
pub mod ascii_write;
pub mod binary;
pub mod binary_write;
pub mod compile;
pub mod ctrl;
pub mod facts;
pub mod keywords;
pub mod lint;
pub mod outline;
mod stdsort;
pub mod walkmesh;

use thiserror::Error;

pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
/// A rotation as x, y, z, w.
pub type Quat = [f32; 4];

pub const IDENTITY: Quat = [0.0, 0.0, 0.0, 1.0];

#[derive(Debug, Clone, PartialEq, Error)]
pub enum MdlError {
    #[error("truncated or corrupt binary model: {0}")]
    Binary(String),
    #[error("empty model")]
    Empty,
}

/// What a model is for (the engine's render order and behaviour).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Classification {
    #[default]
    Other,
    Effect,
    Tile,
    Character,
    Door,
}

impl Classification {
    pub fn from_byte(b: u8) -> Classification {
        match b {
            1 => Classification::Effect,
            2 => Classification::Tile,
            4 => Classification::Character,
            8 => Classification::Door,
            _ => Classification::Other,
        }
    }

    pub fn from_name(s: &str) -> Classification {
        match s.to_ascii_lowercase().as_str() {
            "effect" | "effects" => Classification::Effect,
            "tile" => Classification::Tile,
            "character" => Classification::Character,
            "door" => Classification::Door,
            _ => Classification::Other,
        }
    }
}

/// A model.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Model {
    pub name: String,
    /// The model animations and missing nodes come from (`NULL`: none).
    pub supermodel: Option<String>,
    pub classification: Classification,
    pub ignore_fog: bool,
    pub animation_scale: f32,
    /// In pre-order; `nodes[0]` is the root.
    pub nodes: Vec<Node>,
    pub animations: Vec<Animation>,
    /// The node count a compiled model's header holds: its nodes' part
    /// numbers ([`Node::part`]) run below it, past its supermodel's
    /// (`None` for a model read from text). With them, its
    /// [`binary_write::PartNumbers::of`].
    pub part_count: Option<u32>,
}

impl Model {
    /// Reads either format: binary files start with a zero byte.
    pub fn read(data: &[u8]) -> Result<Model, MdlError> {
        if is_binary(data) { binary::read(data) } else { ascii::read(data) }
    }

    /// A node by name (case-insensitive).
    pub fn node(&self, name: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n.name.eq_ignore_ascii_case(name))
    }

    /// The model under another name: its own name, and its root node's,
    /// its animations' roots and their nodes that go by the old name (any
    /// case). The rest, its supermodel among them, stays as it is.
    pub fn renamed(&self, to: &str) -> Model {
        let mut m = self.clone();
        let from = std::mem::replace(&mut m.name, to.to_string());
        let rename = |n: &mut String| {
            if n.eq_ignore_ascii_case(&from) {
                *n = to.to_string();
            }
        };
        for n in &mut m.nodes {
            rename(&mut n.name);
        }
        for a in &mut m.animations {
            rename(&mut a.animroot);
            for n in &mut a.nodes {
                rename(&mut n.name);
            }
        }
        m
    }

    /// An animation by name (case-insensitive).
    pub fn animation(&self, name: &str) -> Option<&Animation> {
        self.animations.iter().find(|a| a.name.eq_ignore_ascii_case(name))
    }

    /// Whether a mesh of it is drawn with texture `name` as its first
    /// texture (its bitmap), case aside: a tile's `replace_tex`, which the
    /// tile's `Tile_ReplaceTex` replaces.
    pub fn draws_texture(&self, name: &str) -> bool {
        self.nodes.iter().any(|n| {
            n.mesh()
                .and_then(|m| m.textures[0].as_deref())
                .is_some_and(|t| t.eq_ignore_ascii_case(name))
        })
    }

    /// Its nodes in the order of a depth-first walk of its tree from its
    /// first root, children in their order: a node's tree position, by
    /// which the engine binds a skin's bones (nwn-mdl-spec MDL-SKIN-011).
    /// Nodes outside the tree follow, in their order.
    pub fn tree_order(&self) -> Vec<usize> {
        let count = self.nodes.len();
        let mut out = Vec::with_capacity(count);
        let mut seen = vec![false; count];
        let root = self.nodes.iter().position(|n| n.parent.is_none());
        let mut stack: Vec<usize> = root.into_iter().collect();
        while let Some(i) = stack.pop() {
            if std::mem::replace(&mut seen[i], true) {
                continue;
            }
            out.push(i);
            let children = self.nodes[i].children.iter().rev();
            stack.extend(children.filter(|&&c| c < count && !seen[c]));
        }
        out.extend((0..count).filter(|&i| !seen[i]));
        out
    }
}

/// Whether the data is a compiled (binary) model: its first byte is zero,
/// which a model's text never is. Compilers write four zero bytes, but
/// the game and Aurora go by the first: a fancy-mapped CTP Babylon hak
/// (dafena's, on the Vault) has 587 tile models that begin `\0CTP` or
/// `\0OMB`, drawn in both, which Moonglow read as text and found empty
/// (a builder's report after 1.32.2: its tiles missing).
pub fn is_binary(data: &[u8]) -> bool {
    data.len() >= 12 && data[0] == 0
}

/// How many triangles a model's geometry draws (its meshes'
/// [`Mesh::triangles`], as [`Model::read`] reads them), when that is more
/// than `limit`; `None` when it is not. A model kept as text with fewer
/// `faces` rows than that is told so from a pass over its words, without
/// building its meshes (a tile model of 6 MB: 6 ms, not 80); the rest
/// are read. An error is [`Model::read`]'s.
pub fn faces_over(data: &[u8], limit: usize) -> Result<Option<usize>, MdlError> {
    if !is_binary(data) {
        let (at_most, geometry) = ascii::faces_at_most(&String::from_utf8_lossy(data));
        if at_most <= limit && geometry {
            return Ok(None);
        }
    }
    let model = Model::read(data)?;
    let faces: usize =
        model.nodes.iter().filter_map(|n| n.mesh()).map(|m| m.triangles().count()).sum();
    Ok((faces > limit).then_some(faces))
}

/// A controller: key times and, per key, `columns` values.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Controller {
    /// Lower case, without `key` or `bezierkey` (e.g. `position`,
    /// `colorstart`).
    pub name: String,
    pub times: Vec<f32>,
    /// Row-major, `times.len() * columns` values.
    pub values: Vec<f32>,
    pub columns: usize,
    /// Bézier keys (`positionbezierkey`, …): per key, the two handles that
    /// follow its value (`2 * columns` values, as written), row-major;
    /// empty for linear keys. No game model has Bézier keys and the
    /// engine's curve through the handles is unknown, so the samplers use
    /// the keys' values as for linear keys.
    pub handles: Vec<f32>,
}

impl Controller {
    /// A single value (a rest-pose setting).
    pub fn constant(name: &str, values: &[f32]) -> Controller {
        Controller {
            name: name.to_string(),
            times: vec![0.0],
            values: values.to_vec(),
            columns: values.len(),
            handles: Vec::new(),
        }
    }

    /// Whether the keys are Bézier keys.
    pub fn is_bezier(&self) -> bool {
        !self.handles.is_empty()
    }

    /// The values of key `i`.
    pub fn row(&self, i: usize) -> &[f32] {
        self.values.get(i * self.columns..(i + 1) * self.columns).unwrap_or(&[])
    }
}

/// A node.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    /// Relative to the parent.
    pub position: Vec3,
    pub orientation: Quat,
    pub scale: f32,
    pub inherit_color: bool,
    /// The node's other rest-pose controllers (alpha, self-illumination,
    /// light colour and radius, emitter parameters, …).
    pub controllers: Vec<Controller>,
    pub kind: NodeKind,
    /// The node's part number, as a compiled model has it (`None` for a
    /// model read from text: its compiler gives the numbers). The game
    /// binds a supermodel's animations to a model's nodes by it.
    pub part: Option<i32>,
}

impl Node {
    pub fn new(name: &str, kind: NodeKind) -> Node {
        Node {
            name: name.to_string(),
            parent: None,
            children: Vec::new(),
            position: [0.0; 3],
            orientation: IDENTITY,
            scale: 1.0,
            inherit_color: false,
            controllers: Vec::new(),
            kind,
            part: None,
        }
    }

    /// A rest-pose controller's values.
    pub fn value(&self, name: &str) -> Option<&[f32]> {
        self.controllers.iter().find(|c| c.name == name).map(|c| c.row(0))
    }

    pub fn mesh(&self) -> Option<&Mesh> {
        match &self.kind {
            NodeKind::Mesh(m) => Some(m),
            _ => None,
        }
    }
}

/// What a node is.
#[derive(Debug, Clone, PartialEq)]
pub enum NodeKind {
    Dummy,
    Light(Light),
    Emitter(Emitter),
    Reference(Reference),
    Camera,
    Mesh(Box<Mesh>),
}

impl NodeKind {
    /// The ASCII node type.
    pub fn type_name(&self) -> &'static str {
        match self {
            NodeKind::Dummy => "dummy",
            NodeKind::Light(_) => "light",
            NodeKind::Emitter(_) => "emitter",
            NodeKind::Reference(_) => "reference",
            NodeKind::Camera => "camera",
            NodeKind::Mesh(m) => match m.extra {
                MeshExtra::None => "trimesh",
                MeshExtra::Skin(_) => "skin",
                MeshExtra::Dangly(_) => "danglymesh",
                MeshExtra::Anim(_) => "animmesh",
                MeshExtra::Aabb(_) => "aabb",
            },
        }
    }
}

/// A light.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Light {
    pub flare_radius: f32,
    pub flare_sizes: Vec<f32>,
    pub flare_positions: Vec<f32>,
    pub flare_color_shifts: Vec<Vec3>,
    pub flare_textures: Vec<String>,
    /// 1 (highest) to 5.
    pub priority: u32,
    pub ambient_only: bool,
    /// Tile lights: 0 main lights, 1 source lights.
    pub dynamic_type: u32,
    pub affect_dynamic: bool,
    pub shadow: bool,
    pub generate_flare: bool,
    pub fading: bool,
}

/// A particle emitter's fixed settings (its particle parameters are
/// controllers).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Emitter {
    pub deadspace: f32,
    pub blast_radius: f32,
    pub blast_length: f32,
    pub xgrid: u32,
    pub ygrid: u32,
    pub spawntype: u32,
    /// Fountain, Single, Explosion, Lightning.
    pub update: String,
    /// Normal, Linked, Billboard_to_Local_Z, …
    pub render: String,
    /// Normal, Punch-Through, Lighten.
    pub blend: String,
    pub texture: Option<String>,
    pub chunk: Option<String>,
    pub two_sided: bool,
    pub looping: bool,
    pub render_order: u32,
    /// p2p 0x1, p2p_sel 0x2, affectedByWind 0x4, m_isTinted 0x8, bounce
    /// 0x10, random 0x20, inherit 0x40, inheritvel 0x80, inherit_local
    /// 0x100, splat 0x200, inherit_part 0x400.
    pub flags: u32,
}

/// Emitter flag names and bits, in [`Emitter::flags`].
pub const EMITTER_FLAGS: [(&str, u32); 11] = [
    ("p2p", 0x1),
    ("p2p_sel", 0x2),
    ("affectedbywind", 0x4),
    ("m_istinted", 0x8),
    ("bounce", 0x10),
    ("random", 0x20),
    ("inherit", 0x40),
    ("inheritvel", 0x80),
    ("inherit_local", 0x100),
    ("splat", 0x200),
    ("inherit_part", 0x400),
];

/// A reference (target for emitters that shoot between points).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Reference {
    pub model: Option<String>,
    pub reattachable: bool,
}

/// A triangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Face {
    pub vertices: [u32; 3],
    /// Surface material (`surfacemat.2da`, walkmeshes).
    pub material: u32,
}

/// A mesh, with per-corner vertex streams.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mesh {
    pub diffuse: Vec3,
    pub ambient: Vec3,
    pub specular: Vec3,
    pub shininess: f32,
    pub render: bool,
    pub shadow: bool,
    pub beaming: bool,
    pub rotate_texture: bool,
    pub tilefade: u32,
    pub transparency_hint: u32,
    /// bitmap/texture0 … texture3 (lower case; `NULL`: none).
    pub textures: [Option<String>; 4],
    /// EE: an MTR (`materialname`; compiled models keep it in the
    /// `texture3` slot, where the game's compiler puts it).
    pub material: Option<String>,
    /// EE: `renderhint` (lower case: `none`, `normalandspecmapped`,
    /// `normaltangents`).
    pub renderhint: Option<String>,
    pub vertices: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    /// EE: per vertex, a tangent and the bitangent's sign (`tangents`),
    /// when the model has them: ASCII models that list them, and models
    /// the game compiled with a `renderhint` (it generates them).
    pub tangents: Vec<[f32; 4]>,
    /// UV sets 0–3 (empty when absent).
    pub uvs: [Vec<Vec2>; 4],
    /// Vertex colours (RGBA), when the model has them.
    pub colors: Vec<[u8; 4]>,
    pub faces: Vec<Face>,
    /// The triangles the game draws, where a compiled model's index list
    /// has more than its faces (empty otherwise: the faces are drawn). The
    /// game's compiler leaves such lists in many EE tiles (most of the
    /// Forest - Facelift's cliffs): the faces are the first triangles of
    /// the list, and only the list reaches every vertex.
    pub drawn: Vec<[u32; 3]>,
    /// Each render vertex's vertex in the source list (ASCII) or itself
    /// (binary); per-vertex data such as weights is indexed by it.
    pub source: Vec<u32>,
    /// Each render vertex's texture vertex in the source `tverts` list
    /// (ASCII) or itself (binary); animated UVs are indexed by it.
    pub source_uv: Vec<u32>,
    pub extra: MeshExtra,
}

impl Mesh {
    /// The triangles the game draws: [`drawn`](Self::drawn), else the
    /// faces.
    pub fn triangles(&self) -> impl Iterator<Item = [u32; 3]> + '_ {
        let faces = if self.drawn.is_empty() { self.faces.as_slice() } else { &[] };
        self.drawn.iter().copied().chain(faces.iter().map(|f| f.vertices))
    }

    /// A square `side` across about the origin, flat at height `z` and
    /// facing up (two faces), drawn in `color` (diffuse and ambient), with
    /// no texture and no shadow: the renderer's probe's quads and the model
    /// viewer's ground.
    pub fn square(side: f32, z: f32, color: Vec3) -> Mesh {
        let h = side / 2.0;
        Mesh {
            diffuse: color,
            ambient: color,
            render: true,
            vertices: vec![[-h, -h, z], [h, -h, z], [h, h, z], [-h, h, z]],
            normals: vec![[0.0, 0.0, 1.0]; 4],
            uvs: [vec![[0.0, 0.0]; 4], vec![], vec![], vec![]],
            faces: vec![
                Face { vertices: [0, 1, 2], material: 0 },
                Face { vertices: [0, 2, 3], material: 0 },
            ],
            source: vec![0, 1, 2, 3],
            ..Default::default()
        }
    }
}

/// What a mesh adds.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum MeshExtra {
    #[default]
    None,
    Skin(Skin),
    Dangly(Dangly),
    Anim(AnimMesh),
    Aabb(Vec<AabbEntry>),
}

/// A skinned mesh's bones and weights.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Skin {
    /// Bone nodes (indices into [`Model::nodes`]).
    pub bones: Vec<usize>,
    /// Per render vertex, up to four (bone, weight) pairs; bone indexes
    /// [`Skin::bones`].
    pub weights: Vec<[(u16, f32); 4]>,
    /// The inverse bind pose per node, as stored in binary models
    /// (rotation, translation); empty for ASCII.
    pub inverse_bind: Vec<(Quat, Vec3)>,
    /// An ASCII skin none of whose bone names is a node of its model: the
    /// names and weights as the text gives them, which the game matches
    /// against the skeleton a body part hangs from. Read only: no writer
    /// writes them, and a compiled skin has none.
    pub named: Option<Box<NamedBones>>,
}

/// The bones a skin names that its own model has not ([`Skin::named`]).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NamedBones {
    /// Each name once, in lower case, by first use.
    pub names: Vec<String>,
    /// As [`Skin::weights`], of [`NamedBones::names`].
    pub weights: Vec<[(u16, f32); 4]>,
}

/// A mesh that sways (cloth, hair, plants).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Dangly {
    /// Per render vertex, 0 (fixed) to 255.
    pub constraints: Vec<f32>,
    pub displacement: f32,
    pub tightness: f32,
    pub period: f32,
}

/// A mesh with vertex animation (the sets are in the animations).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnimMesh {
    pub sample_period: f32,
}

/// An entry of a walkmesh's bounding-box tree, in pre-order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AabbEntry {
    pub min: Vec3,
    pub max: Vec3,
    /// The face of a leaf, or −1.
    pub face: i32,
}

/// An animation.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Animation {
    pub name: String,
    pub length: f32,
    pub transtime: f32,
    pub animroot: String,
    pub events: Vec<(f32, String)>,
    /// In pre-order; bound to the model's nodes by name.
    pub nodes: Vec<AnimNode>,
}

/// A node of an animation.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnimNode {
    pub name: String,
    /// The part number of the node it moves, as a compiled model has it
    /// (−1: none of the model's); `None` for a model read from text.
    pub part: Option<i32>,
    pub parent: Option<usize>,
    pub controllers: Vec<Controller>,
    /// Vertex animation: sample period, vertex sets and UV sets, each set a
    /// full list over the mesh's source vertices and source texture
    /// vertices (ASCII) or its vertices (binary).
    pub anim_mesh: Option<AnimMeshSets>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnimMeshSets {
    pub sample_period: f32,
    pub vertex_sets: Vec<Vec<Vec3>>,
    pub uv_sets: Vec<Vec<Vec2>>,
}

/// A rotation of `angle` radians about `axis` (ASCII orientations).
pub fn axis_angle(axis: Vec3, angle: f32) -> Quat {
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if angle == 0.0 {
        return IDENTITY;
    }
    // (A zero axis is +X, as the game normalises it: nwn-mdl-spec
    // MDL-ASCII-032, `orientation 0 0 0 1` turns a radian about X.)
    let (axis, len) = if len < 1e-12 { ([1.0, 0.0, 0.0], 1.0) } else { (axis, len) };
    let (s, c) = (angle / 2.0).sin_cos();
    [axis[0] / len * s, axis[1] / len * s, axis[2] / len * s, c]
}

/// The animations a model can play: its own and its supermodels' (loaded
/// by `load`), each name once, nearest model first.
pub fn animations(
    model: &std::sync::Arc<Model>,
    load: &dyn Fn(&str) -> Option<std::sync::Arc<Model>>,
) -> Vec<(String, std::sync::Arc<Model>)> {
    animations_scaled(model, load).into_iter().map(|(n, m, _)| (n, m)).collect()
}

/// [`animations`], each with the scale the model plays its positions at:
/// 1 for the model's own; for a supermodel's, the `setanimationscale` of
/// the model times that of each supermodel between it and the one whose
/// animation it is, not counting that one's own (the client: a model of
/// 2 on one of 3 plays the owner's animation at 6, the owner's scale,
/// 0.5 or 1, alike; `batch6_supermodel_chain`). A scale that isn't a
/// positive number counts as 1.
///
/// The chain is walked to its end, however long: a builder's skeleton
/// whose animations were split into 23 supermodels lost those past the
/// 17th when the walk stopped there. It stops where a model comes back
/// (a chain that loops) or after [`SUPERMODEL_CHAIN_LIMIT`] links.
pub fn animations_scaled(
    model: &std::sync::Arc<Model>,
    load: &dyn Fn(&str) -> Option<std::sync::Arc<Model>>,
) -> Vec<(String, std::sync::Arc<Model>, f32)> {
    let mut out: Vec<(String, std::sync::Arc<Model>, f32)> = Vec::new();
    let mut names = std::collections::HashSet::new();
    let mut seen = std::collections::HashSet::new();
    seen.insert(model.name.to_ascii_lowercase());
    let mut current = Some(model.clone());
    let mut scale = 1.0;
    while let Some(m) = current {
        for a in &m.animations {
            if names.insert(a.name.to_ascii_lowercase()) {
                out.push((a.name.clone(), m.clone(), scale));
            }
        }
        if m.animation_scale.is_finite() && m.animation_scale > 0.0 {
            scale *= m.animation_scale;
        }
        // (Each loaded by name: a chain that loops names one again.)
        current = m
            .supermodel
            .as_deref()
            .filter(|s| seen.len() <= SUPERMODEL_CHAIN_LIMIT && seen.insert(s.to_ascii_lowercase()))
            .and_then(load);
    }
    out
}

/// The most supermodels a chain is followed through ([`animations_scaled`]):
/// far past any builder's (23 in the longest seen), a stop for a chain
/// that never ends.
pub const SUPERMODEL_CHAIN_LIMIT: usize = 256;

/// `a` less `b`.
pub(crate) fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// The dot product.
pub(crate) fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The cross product.
pub(crate) fn cross(u: Vec3, v: Vec3) -> Vec3 {
    [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
}

/// Face normals from positions, area-weighted (the cross product's length).
pub(crate) fn face_normal(a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    cross(sub(b, a), sub(c, a))
}

/// A vector made unit as the game makes it (`Vector::Normalize`,
/// nwn-mdl-spec MDL-MESH-032): one within 1e-5 of unit length squared is
/// kept, zero is +X, and the rest is scaled by `sqrt(1 / length²)` in
/// single precision. A last-bit difference splits a vertex the game
/// merges.
pub(crate) fn engine_normalize(v: Vec3) -> Vec3 {
    let l2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    if (l2 - 1.0).abs() <= 1e-5 {
        return v;
    }
    if l2 == 0.0 {
        return [1.0, 0.0, 0.0];
    }
    let k = (1.0 / l2).sqrt();
    [v[0] * k, v[1] * k, v[2] * k]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axis_angle_quaternions() {
        let q = axis_angle([0.0, 0.0, 1.0], std::f32::consts::PI);
        assert!((q[2] - 1.0).abs() < 1e-6 && q[3].abs() < 1e-6);
        // A zero axis is +X, as the game normalises it (nwn-mdl-spec
        // MDL-ASCII-032, its probe zspec_orient); no angle is no turn.
        let x = axis_angle([0.0, 0.0, 0.0], 1.0);
        assert!((x[0] - 0.5f32.sin()).abs() < 1e-6 && (x[3] - 0.5f32.cos()).abs() < 1e-6);
        assert_eq!(x[1..3], [0.0, 0.0]);
        assert_eq!(axis_angle([0.0, 0.0, 0.0], 0.0), IDENTITY);
    }

    /// The classification byte as the game's compiler writes it
    /// (nwn-mdl-spec MDL-ASCII-021, its classification table): any word
    /// but these four leaves the byte 0, `gui` and `item` among them (as
    /// 323 and 126 of the game's text models declare), and only `effects`
    /// has a plural. A compiled model's byte reads back the same way.
    #[test]
    fn a_classification_the_game_does_not_know_is_other() {
        let known = [
            ("effect", Classification::Effect),
            ("Effects", Classification::Effect),
            ("TILE", Classification::Tile),
            ("character", Classification::Character),
            ("door", Classification::Door),
        ];
        for (word, class) in known {
            assert_eq!(Classification::from_name(word), class, "{word}");
        }
        for word in ["gui", "GUI", "item", "other", "tiles", "characters", "doors", "placeable"] {
            assert_eq!(Classification::from_name(word), Classification::Other, "{word}");
        }
        let bytes = [
            (0, Classification::Other),
            (1, Classification::Effect),
            (2, Classification::Tile),
            (4, Classification::Character),
            (8, Classification::Door),
        ];
        for (byte, class) in bytes {
            assert_eq!(Classification::from_byte(byte), class, "{byte}");
        }
    }

    /// The client's chain of scaled supermodels (`batch6_supermodel_chain`):
    /// a model of 2 on one of 3 plays the owner's animation at 6, the
    /// supermodel's own at 2, its own at 1; the owner's scale (0.5) not
    /// counted; a scale of 0 counts as 1.
    #[test]
    fn a_chain_of_supermodels_scales_by_each_link_but_the_owner() {
        use std::sync::Arc;
        let model = |name: &str, scale: f32, sup: Option<&str>, anims: &[&str]| {
            Arc::new(Model {
                name: name.into(),
                animation_scale: scale,
                supermodel: sup.map(Into::into),
                animations: anims
                    .iter()
                    .map(|a| Animation { name: (*a).into(), ..Default::default() })
                    .collect(),
                ..Default::default()
            })
        };
        let owner = model("owner", 0.5, None, &["walk", "run"]);
        let middle = model("middle", 3.0, Some("owner"), &["run", "sit"]);
        let zero = model("zero", 0.0, Some("middle"), &[]);
        let load = |n: &str| match n {
            "owner" => Some(owner.clone()),
            "middle" => Some(middle.clone()),
            "zero" => Some(zero.clone()),
            _ => None,
        };
        let top = model("top", 2.0, Some("middle"), &["idle"]);
        let got: Vec<(String, String, f32)> = animations_scaled(&top, &load)
            .into_iter()
            .map(|(n, m, s)| (n, m.name.clone(), s))
            .collect();
        let want = [("idle", "top", 1.0), ("run", "middle", 2.0), ("sit", "middle", 2.0)];
        let want: Vec<(String, String, f32)> =
            want.iter().map(|(a, b, s)| (a.to_string(), b.to_string(), *s)).collect();
        assert_eq!(got[..3], want[..]);
        assert_eq!(got[3], ("walk".into(), "owner".into(), 6.0));
        let on_zero = model("on_zero", 1.0, Some("zero"), &[]);
        let walk = animations_scaled(&on_zero, &load).into_iter().find(|a| a.0 == "walk");
        assert_eq!(walk.map(|a| a.2), Some(3.0));
        assert_eq!(animations(&top, &load).len(), 4);
    }

    /// A builder's skeleton has its animations in a chain of 23
    /// supermodels (a builder's report, 2026-11-04): those of the 18th and
    /// on were lost where the walk stopped at 17. Every link's are found;
    /// a chain that loops back ends where it comes back.
    #[test]
    fn a_long_chain_of_supermodels_is_followed_to_its_end() {
        use std::sync::Arc;
        let link = |i: usize, sup: Option<String>| {
            Arc::new(Model {
                name: format!("link{i}"),
                animation_scale: 1.0,
                supermodel: sup,
                animations: vec![Animation { name: format!("anim{i}"), ..Default::default() }],
                ..Default::default()
            })
        };
        let chain: Vec<Arc<Model>> =
            (0..30).map(|i| link(i, (i < 29).then(|| format!("link{}", i + 1)))).collect();
        let load = |n: &str| {
            let i: usize = n.strip_prefix("link")?.parse().ok()?;
            chain.get(i).cloned()
        };
        let found = animations(&chain[0], &load);
        assert_eq!(found.len(), 30);
        assert_eq!(found[29].0, "anim29");
        // (link2 → link0: back to the start.)
        let looped: Vec<Arc<Model>> =
            (0..3).map(|i| link(i, Some(format!("link{}", (i + 1) % 3)))).collect();
        let load = |n: &str| looped.get(n.strip_prefix("link")?.parse::<usize>().ok()?).cloned();
        assert_eq!(animations(&looped[0], &load).len(), 3);
    }

    /// A plane whose `faces` list says `count` and has `rows`.
    fn plane(count: usize, rows: &[&str]) -> String {
        let rows: String = rows.iter().map(|r| format!("    {r}\n")).collect();
        format!(
            "newmodel m\nbeginmodelgeom m\nnode trimesh plane\n  parent NULL\n  verts 3\n    0 0 0\n\
             \x20   1 0 0\n    0 1 0\n  faces {count}\n{rows}endnode\nendmodelgeom m\ndonemodel m\n"
        )
    }

    fn read_faces(data: &[u8]) -> usize {
        let m = Model::read(data).unwrap();
        m.nodes.iter().filter_map(|n| n.mesh()).map(|m| m.triangles().count()).sum()
    }

    #[test]
    fn faces_over_a_limit_are_counted_as_the_reader_counts_them() {
        const FACE: &str = "0 1 2 1 0 0 0 0";
        let three = plane(3, &[FACE, FACE, FACE]);
        assert_eq!(read_faces(three.as_bytes()), 3);
        assert_eq!(faces_over(three.as_bytes(), 2).unwrap(), Some(3));
        assert_eq!(faces_over(three.as_bytes(), 3).unwrap(), None);
        // A count past the rows: read, and the rows counted.
        let short = plane(5, &[FACE, FACE]);
        assert_eq!(faces_over(short.as_bytes(), 1).unwrap(), Some(2));
        assert_eq!(faces_over(short.as_bytes(), 3).unwrap(), None);
        // A count short of the rows: the reader reads as many as it says.
        let long = plane(1, &[FACE, FACE, FACE]);
        assert_eq!(read_faces(long.as_bytes()), 1);
        assert_eq!(faces_over(long.as_bytes(), 0).unwrap(), Some(1));
        assert_eq!(faces_over(long.as_bytes(), 1).unwrap(), None);
        // A face on one vertex twice is left out; a vertex past the list too.
        let left_out = plane(3, &["0 0 2 1 0 0 0 0", "0 1 9 1 0 0 0 0", FACE]);
        assert_eq!(faces_over(left_out.as_bytes(), 0).unwrap(), Some(1));
        // Compiled models are read.
        let compiled = crate::compile::compile(three.as_bytes(), &Default::default()).unwrap();
        assert_eq!(faces_over(&compiled.binary, 2).unwrap(), Some(read_faces(&compiled.binary)));
    }

    /// Text the reader finds no geometry in is its error, under the limit
    /// or not: no nodes, or nodes in an animation alone.
    #[test]
    fn faces_over_keeps_the_reader_s_errors() {
        assert!(matches!(faces_over(b"", 10), Err(MdlError::Empty)));
        assert!(matches!(faces_over(b"newmodel m\ndonemodel m\n", 10), Err(MdlError::Empty)));
        let animated = "newmodel m\nnewanim a m\nnode trimesh plane\n  parent NULL\n  faces 0\n\
                        endnode\ndoneanim a m\ndonemodel m\n";
        assert!(matches!(faces_over(animated.as_bytes(), 10), Err(MdlError::Empty)));
        // (Geometry after the animation is found.)
        let after =
            animated.replace("donemodel m", "node dummy m\n  parent NULL\nendnode\ndonemodel m");
        assert_eq!(faces_over(after.as_bytes(), 10).unwrap(), None);
    }
}

/// Why a model could not be written as text.
#[derive(Debug, Error)]
pub enum DecompileError {
    #[error("not a compiled model (it is already ASCII)")]
    NotBinary,
    #[error(transparent)]
    Read(#[from] MdlError),
}

/// A compiled model as ASCII, its nodes in the order of their part
/// numbers, so that compiling the text again keeps them.
pub fn decompile(data: &[u8]) -> Result<String, DecompileError> {
    decompile_with(data, &|_| None)
}

/// [`decompile`], `lookup` giving a model's file by name: a body part's
/// skin bound to the creature's skeleton it is worn on has its bones named
/// from that skeleton (`pmh0` for `pmh0_neck001`: nwn-mdl-spec
/// MDL-SKIN-040), which is looked up only for such a part.
pub fn decompile_with(
    data: &[u8],
    lookup: &dyn Fn(&str) -> Option<Vec<u8>>,
) -> Result<String, DecompileError> {
    if !is_binary(data) {
        return Err(DecompileError::NotBinary);
    }
    let model = Model::read(data)?;
    let order = match binary_write::PartNumbers::of(&model) {
        Some(parts) => ascii_write::file_order(&model, &parts.numbers),
        None => (0..model.nodes.len()).collect(),
    };
    let bound = model.nodes.iter().any(|n| {
        n.mesh().is_some_and(|m| match &m.extra {
            MeshExtra::Skin(s) => ascii_write::bound_elsewhere(&model, s),
            _ => false,
        })
    });
    let skeleton = bound
        .then(|| ascii_write::skeleton_of(&model.name))
        .flatten()
        .and_then(lookup)
        .and_then(|d| Model::read(&d).ok());
    let opts = ascii_write::Options::default();
    Ok(ascii_write::to_ascii_on(&model, &opts, &order, skeleton.as_ref()))
}
