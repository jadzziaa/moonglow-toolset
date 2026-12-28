//! The game's own shaders drawing Moonglow's meshes (`docs/shaders-proposal.md`,
//! M1): a stock program pair (`vslit`/`fslit` and their `_nm`, `_sm`,
//! `_sm_nm` variants) compiled from the install by `mg-shader` and drawn
//! beside Moonglow's WGSL shader, chosen per draw.
//!
//! - **Vertex inputs** are bound by name to [`Vertex`]'s and [`SkinVertex`]'s
//!   fields (notes §B.1): the vertex buffer layout is built from the
//!   program's reflected locations, which glslang numbers in its own order.
//!   The bone indices, floats in the game's shaders, are read from
//!   Moonglow's `u32`s ([`Program::read_input_as_uint`]); inputs Moonglow
//!   has no data for (`vColor`, the engine's baked static light, with
//!   `staticLighting` 0) read zeros from a buffer of their own.
//! - **Varyings** are matched by name ([`Program::link_inputs`]).
//! - **Bind groups**: group 0 holds the shared draw/light/order storage buffers
//!   ([`DRAW_GROUP`]), group 1 holds skinned bone uniforms and framebuffer
//!   textures ([`BONES_GROUP`]), and groups 2 and 3 hold the vertex and fragment
//!   stages' per-material frame blocks and textures ([`STAGE_GROUPS`]).
//! - **The uniform contract**: every member of a block is filled by name
//!   from what the renderer has ([`key`]); names it doesn't know are an
//!   MTR `parameter` of that name, else zero.
//! - **Clip space**: the matrices are OpenGL's, as the engine uploads them
//!   (`m_proj` with depth from -1 to 1); `mg-shader` takes the position to
//!   wgpu's depth range as it leaves the vertex program.

use std::collections::HashMap;
use std::sync::Arc;

use glam::{Mat4, Vec3};
use mg_image::mtr::Param as MtrParam;
use mg_shader::{
    AlphaKeep, Member, Part, Preamble, Program, ProgramCache, Reflection, Scalar, Sources, Stage,
    Texture, UniformBlock, ValueType,
};

use crate::Gpu;
use crate::model::{SkinVertex, Vertex};

/// Where a vertex input of the game's comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Attr {
    /// [`Vertex`], at an offset, in a format.
    Vertex(u64, wgpu::VertexFormat),
    /// [`SkinVertex`].
    Skin(u64, wgpu::VertexFormat),
    /// Zeros: data Moonglow doesn't have.
    Zero,
}

/// A vertex input of the game's shaders, by the name the engine binds it
/// to (notes §B.1), from Moonglow's vertex; `tangents`: whether the
/// engine has tangents for the mesh (the model's, or made for a render
/// hint, the model's or its MTR's), else they are zeros, as the client
/// feeds a custom shader a mesh without (its normal map then draws black:
/// `custom_shader_uvs_look` in `client_render.rs`).
pub(crate) fn attribute(name: &str, skinned: bool, tangents: bool) -> Attr {
    use std::mem::offset_of;

    use wgpu::VertexFormat as F;
    let v = |offset: usize, format| Attr::Vertex(offset as u64, format);
    match name {
        "vPos" => v(offset_of!(Vertex, pos), F::Float32x3),
        "vNormal" => v(offset_of!(Vertex, normal), F::Float32x3),
        "vTcIn" => v(offset_of!(Vertex, uv), F::Float32x2),
        "vTangent" if tangents => v(offset_of!(Vertex, tangent), F::Float32x3),
        // (The bitangent's sign is the tangent's fourth component.)
        "fHandedness" if tangents => v(offset_of!(Vertex, tangent) + 12, F::Float32),
        // The model's `colors`, which the engine hands to custom shaders.
        "vCustomColor" => v(offset_of!(Vertex, color), F::Unorm8x4),
        // The other texture coordinate sets (`tverts1`…`tverts3`).
        "vTcIn1" => v(offset_of!(Vertex, uv1), F::Float32x2),
        "vTcIn2" => v(offset_of!(Vertex, uv2), F::Float32x2),
        "vTcIn3" => v(offset_of!(Vertex, uv3), F::Float32x2),
        "vIndex" if skinned => Attr::Skin(offset_of!(SkinVertex, bones) as u64, F::Uint32x4),
        "vWeight" if skinned => Attr::Skin(offset_of!(SkinVertex, weights) as u64, F::Float32x4),
        // vColor (the engine's baked per-vertex light), vStaticLightDir,
        // fProjectionFrontal; the bones of a mesh without, the tangents of
        // a mesh the engine has none for.
        _ => Attr::Zero,
    }
}

/// A vertex input of `vsparticle`'s, by the engine's name, from Moonglow's
/// [`ParticleVertex`](crate::particles::ParticleVertex): the position (in
/// the world), the texture coordinates, and the particle's color and alpha
/// as `vColor` (gamma space, as `vsparticle` takes it).
pub(crate) fn particle_attribute(name: &str) -> Attr {
    use std::mem::offset_of;

    use wgpu::VertexFormat as F;

    use crate::particles::ParticleVertex as P;
    let v = |offset: usize, format| Attr::Vertex(offset as u64, format);
    match name {
        "vPos" => v(offset_of!(P, pos), F::Float32x3),
        "vTcIn" => v(offset_of!(P, uv), F::Float32x2),
        "vColor" => v(offset_of!(P, color), F::Float32x4),
        _ => Attr::Zero,
    }
}

/// The format a zero input is read in, for the shader's type.
fn zero_format(ty: ValueType) -> Option<wgpu::VertexFormat> {
    use wgpu::VertexFormat as F;
    Some(match ty {
        ValueType::Float => F::Float32,
        ValueType::Int => F::Sint32,
        ValueType::Uint => F::Uint32,
        ValueType::Vector(2, Scalar::Float) => F::Float32x2,
        ValueType::Vector(3, Scalar::Float) => F::Float32x3,
        ValueType::Vector(4, Scalar::Float) => F::Float32x4,
        ValueType::Vector(2, Scalar::Int) => F::Sint32x2,
        ValueType::Vector(3, Scalar::Int) => F::Sint32x3,
        ValueType::Vector(4, Scalar::Int) => F::Sint32x4,
        ValueType::Vector(2, Scalar::Uint) => F::Uint32x2,
        ValueType::Vector(3, Scalar::Uint) => F::Uint32x3,
        ValueType::Vector(4, Scalar::Uint) => F::Uint32x4,
        _ => return None,
    })
}

/// What fills a member of a uniform block.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Key {
    // Transforms (OpenGL's clip space).
    Mv,
    Mvp,
    M,
    Normal,
    Proj,
    ProjInv,
    View,
    ViewInv,
    Vp,
    VpInv,
    /// `m_texture`: a tile's texture turned with it, else the identity
    /// (only `mat2(m_texture)` is read).
    TextureMatrix,
    Bones,
    Skinmesh,
    ScreenParams,
    PixelParams,
    ClipParams,
    BboxMin,
    BboxMax,
    // Material.
    MaterialAmbient,
    MaterialDiffuse,
    MaterialEmissive,
    /// `globalColor`: white, the mesh's alpha its alpha (what the unlit
    /// `fst` draws a decal in: read from the client).
    GlobalColor,
    TextureBound(u8),
    AlphaDiscard,
    EnvMapCube,
    TexEnvBound,
    TexEnvCubeBound,
    /// `texNoiseBound`: 1, `solid_noise` bound to `texUnitNoise` (read
    /// from the client).
    TexNoiseBound,
    // Lights.
    NumLights,
    LightPosition,
    LightColor,
    LightAmbient,
    LightDiffuse,
    LightQuadraticAtten,
    /// The draw's lights' places in the frame's ([`mg_shader::LIGHT_INDEX`],
    /// which the programs read `lightPosition` and `lightColor` through).
    LightIndex,
    LightAreaAmbient,
    LightAreaDiffuse,
    LightAreaDirection,
    LightMaxIntensityInv,
    LightFalloffFactor,
    // Fog.
    FogParams,
    FogColor,
    // Time.
    SceneCurrentFrame,
    WorldTimer,
    ModuleHour,
    ModuleMinutesPerHour,
    ModuleDawnHour,
    ModuleDuskHour,
    ModuleDay,
    ModuleMonth,
    ModuleYear,
    /// `scriptableFloat1` to `scriptableFloat16` (0 to 15), which a
    /// script sets for a player (`SetShaderUniformFloat`): the scene's
    /// ([`crate::scene::Environment::script`]).
    ScriptableFloat(usize),
    /// `scriptableInt1` to `scriptableInt16` (`SetShaderUniformInt`).
    ScriptableInt(usize),
    /// `scriptableVec1` to `scriptableVec16` (`SetShaderUniformVec`).
    ScriptableVec(usize),
    // The camera and the player.
    CameraPosition,
    CameraFocus,
    CameraPitch,
    CameraYaw,
    CameraViewAngle,
    PlayerPosition,
    PlayerCameraDist,
    KeyholeCanDissolve,
    KeyholeDiameterMin,
    KeyholeDiameterMax,
    KeyholeMinZOffset,
    CutawayShift,
    // The area (notes §B.4).
    AreaFlags,
    AreaGlobalWind,
    AreaWeatherType,
    AreaWeatherDensity,
    /// `blendMode`: a particle's blend (0 normal, 1 additive, 2
    /// punch-through, as `fsparticle` names them; read from the client).
    BlendMode,
    /// `particleSoftness`: how sharply a particle fades where it meets
    /// what lies behind it (`crate::particles::softness`).
    ParticleSoftness,
    /// The material's MTR `parameter` of this name, else zero: the
    /// material values (`Specularity`, `Roughness`, `Metallicness`,
    /// `CustomSpecularColor`, `DisplacementOffset`…) and a custom
    /// shader's own (`fSwaySpeed`); and every name the contract doesn't
    /// know.
    Param(String),
    /// [`Key::Param`] of a uniform its program declares with a value
    /// (`uniform float rowHair = 0.172363;`): the MTR's, else that one,
    /// as OpenGL keeps it in the client ([`mg_shader::uniform_defaults`]).
    ParamOr(String, MtrParam),
}

/// The contract (`docs/shaders-proposal.md`, "The uniform contract"):
/// what fills a uniform of this name.
pub(crate) fn key(name: &str) -> Key {
    use Key::*;
    match name {
        "m_mv" => Mv,
        "m_mvp" => Mvp,
        "m_m" => M,
        "m_normal" => Normal,
        "m_proj" => Proj,
        "m_proj_inv" => ProjInv,
        "m_view" => View,
        "m_view_inv" => ViewInv,
        "m_vp" => Vp,
        "m_vp_inv" => VpInv,
        "m_texture" => TextureMatrix,
        "m_bones" => Bones,
        "skinmesh" => Skinmesh,
        "screenParams" => ScreenParams,
        "pixelParams" => PixelParams,
        "clipParams" => ClipParams,
        "bboxMin" => BboxMin,
        "bboxMax" => BboxMax,
        "materialFrontAmbient" => MaterialAmbient,
        "materialFrontDiffuse" => MaterialDiffuse,
        "materialFrontEmissive" => MaterialEmissive,
        "globalColor" => GlobalColor,
        "fAlphaDiscardValue" => AlphaDiscard,
        "envMapCube" => EnvMapCube,
        "texEnvBound" => TexEnvBound,
        "texEnvCubeBound" => TexEnvCubeBound,
        "texNoiseBound" => TexNoiseBound,
        "numLights" => NumLights,
        "lightPosition" => LightPosition,
        "lightColor" => LightColor,
        "lightAmbient" => LightAmbient,
        "lightDiffuse" => LightDiffuse,
        "lightQuadraticAtten" => LightQuadraticAtten,
        mg_shader::LIGHT_INDEX => LightIndex,
        "lightAreaAmbient" => LightAreaAmbient,
        "lightAreaDiffuse" => LightAreaDiffuse,
        "lightAreaDiffuseDirection" => LightAreaDirection,
        "lightMaxIntensityInv" => LightMaxIntensityInv,
        "lightFalloffFactor" => LightFalloffFactor,
        "fogParams" => FogParams,
        "fogColor" => FogColor,
        "sceneCurrentFrame" => SceneCurrentFrame,
        "worldtimerTimeOfDay" => WorldTimer,
        "moduleHour" => ModuleHour,
        "moduleMinutesPerHour" => ModuleMinutesPerHour,
        "moduleDawnHour" => ModuleDawnHour,
        "moduleDuskHour" => ModuleDuskHour,
        "moduleDay" => ModuleDay,
        "moduleMonth" => ModuleMonth,
        "moduleYear" => ModuleYear,
        "cameraPosition" => CameraPosition,
        "cameraFocus" => CameraFocus,
        "cameraPitch" => CameraPitch,
        "cameraYaw" => CameraYaw,
        "cameraViewAngle" => CameraViewAngle,
        "playerPosition" => PlayerPosition,
        "playerCameraDist" => PlayerCameraDist,
        "keyholeCanDissolve" => KeyholeCanDissolve,
        "keyholeDiameterMin" => KeyholeDiameterMin,
        "keyholeDiameterMax" => KeyholeDiameterMax,
        "keyholeMinZOffset" => KeyholeMinZOffset,
        "mgCutawayShift" => CutawayShift,
        "areaFlags" => AreaFlags,
        "areaGlobalWind" => AreaGlobalWind,
        "areaWeatherType" => AreaWeatherType,
        "areaWeatherDensity" => AreaWeatherDensity,
        "blendMode" => BlendMode,
        "particleSoftness" => ParticleSoftness,
        _ => match name.strip_prefix("texture").and_then(|n| n.strip_suffix("Bound")) {
            Some(n) if n.parse::<u8>().is_ok_and(|n| n <= 15) => {
                TextureBound(n.parse().unwrap_or_default())
            }
            _ => scriptable(name).unwrap_or_else(|| Param(name.to_string())),
        },
    }
}

/// A block's members and what fills each.
#[derive(Debug, Clone)]
pub(crate) struct Plan {
    pub(crate) size: u32,
    members: Vec<(Member, Key)>,
    /// Of those, the ones a draw's material alone decides (its textures,
    /// an MTR's parameters): written once into a material's template.
    material: Vec<(Member, Key)>,
    /// Only stages with MTR parameters need a template per value set.
    parameters: bool,
    /// And the draw's own (its transforms, colors, lights), each written
    /// as it is laid out where it is one of the usual kinds ([`Own`]).
    own: Vec<(Own, Member, Key)>,
}

/// How a draw's own member is written: the usual (a `mat4` or a `vec4` of
/// the draw's, at its offset) a vector or a matrix at a time, the rest as
/// any member is ([`fill_member`]). (A frame writes the values of tens of
/// thousands of draws: looked up and matched member by member, they were
/// most of what the game's draws cost more than Moonglow's own.)
#[derive(Debug, Clone, Copy, PartialEq)]
enum Own {
    Mv,
    Mvp,
    M,
    Normal,
    Texture,
    Skinmesh,
    Ambient,
    Diffuse,
    Emissive,
    Any,
}

impl Own {
    fn of(m: &Member, k: &Key) -> Own {
        let mat4 = m.count.is_none() && m.ty == ValueType::Matrix(4, 4);
        let vec4 = m.count.is_none() && m.ty == ValueType::Vector(4, Scalar::Float);
        match k {
            Key::Mv if mat4 => Own::Mv,
            Key::Mvp if mat4 => Own::Mvp,
            Key::M if mat4 => Own::M,
            Key::Normal if mat4 => Own::Normal,
            Key::TextureMatrix if mat4 => Own::Texture,
            Key::Skinmesh if m.count.is_none() && m.ty == ValueType::Int => Own::Skinmesh,
            Key::MaterialAmbient if vec4 => Own::Ambient,
            Key::MaterialDiffuse if vec4 => Own::Diffuse,
            Key::MaterialEmissive if vec4 => Own::Emissive,
            _ => Own::Any,
        }
    }
}

/// Writes a draw's own members ([`Plan::own`]).
fn fill_own(own: &[(Own, Member, Key)], f: &FrameValues, d: &DrawValues<'_>, out: &mut [u8]) {
    let mut mv = None;
    for (how, m, key) in own {
        let mut model_view = || *mv.get_or_insert_with(|| f.view * d.world);
        match how {
            Own::Mv => put_floats(out, m.offset, &model_view().to_cols_array()),
            Own::Mvp => put_floats(out, m.offset, &(f.proj * model_view()).to_cols_array()),
            Own::M => put_floats(out, m.offset, &d.world.to_cols_array()),
            Own::Normal => {
                let normal = model_view().inverse().transpose();
                put_floats(out, m.offset, &normal.to_cols_array());
            }
            Own::Texture => put_floats(out, m.offset, &d.texture_matrix.to_cols_array()),
            Own::Skinmesh => put(out, m.offset, i32::from(!d.bones.is_empty()).to_le_bytes()),
            Own::Ambient => put_floats(out, m.offset, &d.ambient),
            Own::Diffuse => put_floats(out, m.offset, &d.diffuse),
            Own::Emissive => put_floats(out, m.offset, &d.emissive),
            Own::Any => fill_member(m, key, &[], f, d, &mut mv, out),
        }
    }
}

impl Plan {
    pub(crate) fn new(block: &UniformBlock) -> Plan {
        Plan::declared(block, &[])
    }

    /// [`Plan::new`] of a program that declares some of its uniforms
    /// with values (`declared`, [`mg_shader::Program::defaults`]): those
    /// hold them where the MTR gives none ([`Key::ParamOr`]).
    pub(crate) fn declared(
        block: &UniformBlock,
        declared: &[(String, mg_shader::UniformDefault)],
    ) -> Plan {
        let keyed = |m: &Member| match key(&m.name) {
            Key::Param(name) => match declared.iter().find(|(n, _)| *n == name) {
                Some((_, mg_shader::UniformDefault::Float(v))) => {
                    Key::ParamOr(name, MtrParam::Float(v.clone()))
                }
                Some((_, mg_shader::UniformDefault::Int(i))) => {
                    Key::ParamOr(name, MtrParam::Int(*i))
                }
                None => Key::Param(name),
            },
            k => k,
        };
        let members: Vec<(Member, Key)> =
            block.members.iter().map(|m| (m.clone(), keyed(m))).collect();
        let (material, own): (Vec<_>, Vec<_>) = members.iter().cloned().partition(|(_, k)| {
            matches!(
                k,
                Key::TextureBound(_)
                    | Key::AlphaDiscard
                    | Key::EnvMapCube
                    | Key::TexEnvBound
                    | Key::TexEnvCubeBound
                    | Key::Param(_)
                    | Key::ParamOr(..)
            )
        });
        let own = own.into_iter().map(|(m, k)| (Own::of(&m, &k), m, k)).collect();
        let parameters =
            material.iter().any(|(_, k)| matches!(k, Key::Param(_) | Key::ParamOr(..)));
        Plan { size: block.size, members, material, parameters, own }
    }

    /// The bytes a draw of `n` bones fills of a bones block that holds
    /// `m_bones` alone (`mat4`s from its start): the first `n` of them
    /// (no more than the array holds); `None` for a block of any other
    /// layout, all of which a draw fills.
    fn bones_filled(&self, n: usize) -> Option<u32> {
        match self.members.as_slice() {
            [(m, Key::Bones)]
                if m.offset == 0 && m.stride == 64 && m.ty == ValueType::Matrix(4, 4) =>
            {
                let count = m.count.unwrap_or(1) as usize;
                Some((n.min(count) as u32 * 64).min(self.size))
            }
            _ => None,
        }
    }
}

/// What a frame's draws share.
#[derive(Debug, Clone, Default)]
pub(crate) struct FrameValues {
    /// OpenGL's projection (depth from -1 to 1), as the engine's.
    pub(crate) proj: Mat4,
    pub(crate) view: Mat4,
    /// Target size, pixels.
    pub(crate) size: (f32, f32),
    pub(crate) near: f32,
    pub(crate) far: f32,
    /// Linear with enhanced lighting, otherwise gamma.
    pub(crate) area_ambient: Vec3,
    pub(crate) area_diffuse: Vec3,
    /// View space, towards the light.
    pub(crate) area_direction: Vec3,
    pub(crate) legacy_lighting: bool,
    pub(crate) max_intensity_inv: f32,
    pub(crate) falloff: f32,
    /// (enabled, start, end, 1 / (end - start)).
    pub(crate) fog: [f32; 4],
    /// Gamma space.
    pub(crate) fog_color: [f32; 4],
    /// The view's clock in seconds (the scene's time).
    pub(crate) seconds: f32,
    pub(crate) eye: Vec3,
    pub(crate) target: Vec3,
    pub(crate) cutaway: Option<crate::ProjectedCutaway>,
    pub(crate) fov_y: f32,
    /// The area's flags, wind and weather ([`crate::scene::Environment`]).
    pub(crate) environment: crate::scene::Environment,
    /// Made of the above once a frame ([`FrameValues::derive`]).
    pub(crate) derived: Derived,
}

/// What the frame's values make, worked out once a frame, not once a draw.
#[derive(Debug, Clone, Default)]
pub(crate) struct Derived {
    proj_inv: Mat4,
    view_inv: Mat4,
    vp: Mat4,
    vp_inv: Mat4,
    pitch: f32,
    yaw: f32,
}

impl FrameValues {
    /// Works out what the values make (the inverses, the camera's angles).
    pub(crate) fn derive(mut self) -> FrameValues {
        let vp = self.proj * self.view;
        let (pitch, yaw) = pitch_yaw(self.eye, self.target);
        self.derived = Derived {
            proj_inv: self.proj.inverse(),
            view_inv: self.view.inverse(),
            vp,
            vp_inv: vp.inverse(),
            pitch,
            yaw,
        };
        self
    }
}

/// The values an instance supplies for this mesh's material.
#[derive(Debug, Clone, Copy)]
pub(crate) struct MaterialValues<'a> {
    pub(crate) id: u32,
    pub(crate) mtr: &'a str,
    pub(crate) rows: &'a [mg_image::mtr::MaterialValue],
}

/// One draw's own values.
#[derive(Debug, Clone, Default)]
pub(crate) struct DrawValues<'a> {
    /// Model to world.
    pub(crate) world: Mat4,
    /// Bind pose to pose, in the skin node's space; empty: not skinned.
    pub(crate) bones: &'a [[[f32; 4]; 4]],
    /// In the frame's color space. Diffuse alpha is the mesh's.
    pub(crate) ambient: [f32; 4],
    pub(crate) diffuse: [f32; 4],
    pub(crate) emissive: [f32; 4],
    /// Which texture slots have a texture.
    pub(crate) bound: [bool; 16],
    pub(crate) env_cube: bool,
    pub(crate) no_env: bool,
    pub(crate) alpha_discard: f32,
    pub(crate) cutaway: bool,
    /// The frame's lights, each its view-space position (w 1) and its
    /// colour with ±cutoff² as alpha; and those that light the draw, in
    /// order, by their place there.
    pub(crate) frame_lights: &'a [[[f32; 4]; 2]],
    pub(crate) light_index: &'a [u32],
    /// Which lights those are, as a number the frame gives each set
    /// (draws of one number share their lights' values).
    pub(crate) lights: u32,
    pub(crate) bbox: (Vec3, Vec3),
    /// The MTR's parameters.
    pub(crate) params: &'a [(String, MtrParam)],
    /// The instance's values over those parameters.
    pub(crate) overrides: Option<MaterialValues<'a>>,
    /// What the material is, as the renderer numbers it.
    pub(crate) material: u32,
    /// `m_texture`.
    pub(crate) texture_matrix: Mat4,
    /// A particle's `blendMode` ([`Key::BlendMode`]).
    pub(crate) blend_mode: i32,
    /// A particle's `particleSoftness` (0: no fade).
    pub(crate) particle_softness: f32,
    /// What its `bones` are made of, a skinned draw's: its pose's and its
    /// mesh's addresses. Draws of one pose and one mesh in a frame (grass
    /// of a tile turned alike, a crowd posed alike) have the same bones,
    /// and share them ([`GameShaders::push`]); `None`: its own.
    pub(crate) skin: Option<(usize, usize)>,
}

impl DrawValues<'_> {
    /// The last matching override wins. Only a named override can
    /// introduce a parameter the MTR itself did not declare.
    fn param(&self, name: &str) -> Option<&MtrParam> {
        let base = self.params.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, p)| p);
        let Some(values) = self.overrides else { return base };
        values
            .rows
            .iter()
            .rev()
            .find(|row| {
                row.name.eq_ignore_ascii_case(name)
                    && match &row.material {
                        Some(m) => m.eq_ignore_ascii_case(values.mtr),
                        None => base.is_some(),
                    }
            })
            .map(|row| &row.value)
            .or(base)
    }
}

/// A value to write.
#[derive(Debug, Clone, Copy)]
enum Val<'a> {
    F(f32),
    I(i32),
    V([f32; 4]),
    M(Mat4),
    Ms(&'a [[[f32; 4]; 4]]),
    /// Of the frame's lights, those of an index, the position (0) or the
    /// colour (1) of each.
    Lights(&'a [u32], &'a [[[f32; 4]; 2]], usize),
    /// Lights' places in the frame's table ([`GameShaders::light_table`]),
    /// four to a vector: each light's place there, past the zeros at 0.
    Places(&'a [u32]),
    Zero,
}

impl<'a> Val<'a> {
    /// An array's element `index`, of vectors.
    fn vector(&self, index: usize) -> Option<&'a [f32; 4]> {
        match *self {
            Val::Lights(chosen, all, k) => {
                chosen.get(index).and_then(|&i| all.get(i as usize)).map(|l| &l[k])
            }
            _ => None,
        }
    }

    /// How many elements an array's value has.
    fn len(&self) -> usize {
        match self {
            Val::Ms(l) => l.len(),
            Val::Lights(chosen, ..) => chosen.len(),
            Val::Places(chosen) => chosen.len().div_ceil(4),
            _ => 1,
        }
    }
}

fn v3(v: Vec3, w: f32) -> [f32; 4] {
    v.extend(w).to_array()
}

/// The camera's pitch, degrees from straight down, and its yaw, degrees
/// anticlockwise from north (-180 to 180), as the client uploads them
/// (read back: 50 and 0 for the default camera of a player facing north,
/// and -45 facing north-east; `program_choice_in_the_client` in
/// `client_render.rs`).
pub(crate) fn pitch_yaw(eye: Vec3, target: Vec3) -> (f32, f32) {
    let d = (target - eye).normalize_or_zero();
    let pitch = d.dot(-Vec3::Z).clamp(-1.0, 1.0).acos().to_degrees();
    let yaw = (d.y.atan2(d.x).to_degrees() + 90.0).rem_euclid(360.0) - 180.0;
    (pitch, yaw)
}

/// A member's value; `mv` the draw's model-view matrix once worked out
/// (`m_mv`, `m_mvp` and `m_normal` all start from it).
fn value<'a>(
    key: &Key,
    set: &[String],
    ty: ValueType,
    f: &FrameValues,
    d: &DrawValues<'a>,
    mv: &mut Option<Mat4>,
) -> Val<'a> {
    use Key::*;
    let mut mv = || *mv.get_or_insert_with(|| f.view * d.world);
    match key {
        Mv => Val::M(mv()),
        Mvp => Val::M(f.proj * mv()),
        M => Val::M(d.world),
        Normal => Val::M(mv().inverse().transpose()),
        Proj => Val::M(f.proj),
        ProjInv => Val::M(f.derived.proj_inv),
        View => Val::M(f.view),
        ViewInv => Val::M(f.derived.view_inv),
        Vp => Val::M(f.derived.vp),
        VpInv => Val::M(f.derived.vp_inv),
        TextureMatrix => Val::M(d.texture_matrix),
        Bones => Val::Ms(d.bones),
        Skinmesh => Val::I(i32::from(!d.bones.is_empty())),
        ScreenParams => Val::V([f.size.0, f.size.1, 0.0, 0.0]),
        PixelParams => Val::V([1.0 / f.size.0, 1.0 / f.size.1, f.size.0 / f.size.1, 0.0]),
        ClipParams => Val::V([f.near, f.far, 1.0 - f.near / f.far, 0.0]),
        BboxMin => Val::V(v3(d.bbox.0, 0.0)),
        BboxMax => Val::V(v3(d.bbox.1, 0.0)),
        MaterialAmbient => Val::V(d.ambient),
        MaterialDiffuse => Val::V(d.diffuse),
        MaterialEmissive => Val::V(d.emissive),
        GlobalColor => Val::V([1.0, 1.0, 1.0, d.diffuse[3]]),
        TextureBound(n) => {
            Val::I(i32::from(d.bound.get(usize::from(*n)).copied().unwrap_or(false)))
        }
        AlphaDiscard => Val::F(d.alpha_discard),
        EnvMapCube | TexEnvCubeBound => Val::I(i32::from(d.env_cube)),
        TexEnvBound => Val::I(i32::from(!d.no_env && !d.env_cube)),
        TexNoiseBound => Val::I(1),
        NumLights => Val::I(d.light_index.len() as i32),
        LightPosition => Val::Lights(d.light_index, d.frame_lights, 0),
        LightColor => Val::Lights(d.light_index, d.frame_lights, 1),
        // Legacy arrays are filled element by element in fill_member.
        LightAmbient | LightDiffuse | LightQuadraticAtten => Val::Zero,
        LightIndex => Val::Places(d.light_index),
        LightAreaAmbient => Val::V(v3(f.area_ambient, 0.0)),
        LightAreaDiffuse => Val::V(v3(f.area_diffuse, 0.0)),
        LightAreaDirection => Val::V(v3(f.area_direction, 0.0)),
        LightMaxIntensityInv => Val::F(f.max_intensity_inv),
        LightFalloffFactor => Val::F(f.falloff),
        FogParams => Val::V(f.fog),
        FogColor => Val::V(f.fog_color),
        // The client's units (measured, `docs/research/notes_shaders.md`
        // §B.4): see `time_values`.
        SceneCurrentFrame => Val::I(time_values(f.seconds).0),
        WorldTimer => Val::I(time_values(f.seconds).1),
        // The module's, as it starts (the editor's clock doesn't run).
        ModuleHour => Val::I(f.environment.clock.hour as i32),
        ModuleMinutesPerHour => Val::I(f.environment.clock.minutes_per_hour as i32),
        ModuleDawnHour => Val::I(f.environment.clock.dawn as i32),
        ModuleDuskHour => Val::I(f.environment.clock.dusk as i32),
        ModuleDay => Val::I(f.environment.clock.day as i32),
        ModuleMonth => Val::I(f.environment.clock.month as i32),
        ModuleYear => Val::I(f.environment.clock.year as i32),
        ScriptableFloat(n) => Val::F(f.environment.script.float(*n)),
        ScriptableInt(n) => Val::I(f.environment.script.int(*n)),
        ScriptableVec(n) => Val::V(f.environment.script.vec(*n)),
        CameraPosition => Val::V(v3(f.eye, 0.0)),
        CameraFocus => Val::V(v3(f.target, 0.0)),
        CameraPitch => Val::F(f.derived.pitch),
        CameraYaw => Val::F(f.derived.yaw),
        CameraViewAngle => Val::F(f.fov_y.to_degrees()),
        PlayerPosition => {
            Val::V(v3(f.cutaway.as_ref().map_or(f.target, |c| c.settings.player), 0.0))
        }
        PlayerCameraDist => {
            Val::F(f.cutaway.as_ref().map_or_else(|| f.eye.distance(f.target), |c| c.depth))
        }
        KeyholeCanDissolve => Val::I(i32::from(d.cutaway)),
        KeyholeDiameterMin => Val::F(f.cutaway.as_ref().map_or(0.0, |c| c.settings.min_diameter)),
        KeyholeDiameterMax => Val::F(f.cutaway.as_ref().map_or(0.0, |c| c.settings.max_diameter)),
        KeyholeMinZOffset => Val::F(f.cutaway.as_ref().map_or(0.0, |c| c.settings.min_height)),
        CutawayShift => Val::V(f.cutaway.as_ref().map_or([0.0; 4], |c| {
            [c.center.x * f.size.0 * 0.5, c.center.y * f.size.1 * 0.5, 0.0, 0.0]
        })),
        AreaFlags => Val::I(f.environment.flags as i32),
        AreaGlobalWind => Val::V(v3(f.environment.wind, 0.0)),
        AreaWeatherType => Val::I(i32::from(f.environment.weather)),
        AreaWeatherDensity => Val::F(f.environment.weather_density),
        BlendMode => Val::I(d.blend_mode),
        ParticleSoftness => Val::F(d.particle_softness),
        Param(name) => d.param(name).map_or(Val::Zero, |p| param_value(p, ty)),
        // A uniform keeps its initializer only until some MTR sets it on
        // this pair of programs. An explicit value always wins.
        ParamOr(name, declared) => match d.param(name) {
            Some(v) => param_value(v, ty),
            None if set.iter().any(|s| s.eq_ignore_ascii_case(name)) => Val::Zero,
            None => param_value(declared, ty),
        },
    }
}

/// An MTR parameter's value (or a uniform's declared one).
/// An object's Type 2 `ShaderParams` supplies four floats even for a
/// scalar uniform, which takes just `Float1`.
fn param_value(p: &MtrParam, ty: ValueType) -> Val<'static> {
    match p {
        MtrParam::Int(i) => Val::I(*i),
        MtrParam::Float(v) if v.len() > 1 && matches!(ty, ValueType::Vector(..)) => {
            Val::V(std::array::from_fn(|i| v.get(i).copied().unwrap_or(0.0)))
        }
        MtrParam::Float(v) => v.first().copied().map_or(Val::Zero, Val::F),
    }
}

/// `sceneCurrentFrame` and `worldtimerTimeOfDay` for a clock of `seconds`.
pub(crate) fn time_values(seconds: f32) -> (i32, i32) {
    let s = f64::from(seconds.max(0.0));
    ((s * TIME_FRAMES_PER_SECOND) as i32, (s * TIME_TIMER_PER_SECOND) as i32)
}

/// `sceneCurrentFrame` counts the client's frames (54-55 a second on the
/// off-screen display, measured: `time_uniforms_in_the_client` in
/// `client_render.rs`); Moonglow draws when something changes, so its
/// clock counts 60 a second.
pub(crate) const TIME_FRAMES_PER_SECOND: f64 = 60.0;
/// `worldtimerTimeOfDay` counts real milliseconds (measured likewise;
/// whatever the module's minutes an hour). Its origin in the client is
/// known (`docs/findings.md`, "The client's clock starts from the
/// machine's"): 23:59:56 of a day of 5 minutes an hour, in steps of two
/// hours of the machine's uptime, whatever the module's hour or day, so a
/// player's machine decides it. Moonglow's starts at 0 by design
/// ([`time_values`]): the stock and TDoD shaders use it as a phase or as
/// seconds.
pub(crate) const TIME_TIMER_PER_SECOND: f64 = 1000.0;

fn put(out: &mut [u8], at: u32, bytes: [u8; 4]) {
    let at = at as usize;
    if let Some(slot) = out.get_mut(at..at + 4) {
        slot.copy_from_slice(&bytes);
    }
}

/// Floats, as they lie in memory (little-endian, as every platform
/// Moonglow runs on and as the GPU reads them): one copy for a vector or a
/// matrix's column, not a call a component (a frame writes the values of
/// thousands of draws, their lights' arrays among them).
fn put_floats(out: &mut [u8], at: u32, values: &[f32]) {
    let at = at as usize;
    if let Some(slot) = out.get_mut(at..at + 4 * values.len()) {
        slot.copy_from_slice(bytemuck::cast_slice(values));
    }
}

/// A scalar of the member's kind.
fn put_scalar(out: &mut [u8], at: u32, kind: Scalar, x: f32) {
    let bytes = match kind {
        Scalar::Float => x.to_le_bytes(),
        Scalar::Int => (x.round() as i32).to_le_bytes(),
        Scalar::Uint | Scalar::Bool => (x.round().max(0.0) as u32).to_le_bytes(),
    };
    put(out, at, bytes);
}

/// One element of type `ty` (an array's, or the member) at `at`.
fn put_one(out: &mut [u8], at: u32, ty: ValueType, v: &Val<'_>, index: usize) {
    let mut scalar = |x: f32, kind| put_scalar(out, at, kind, x);
    match (ty, v) {
        (ValueType::Float, Val::F(x)) => scalar(*x, Scalar::Float),
        (ValueType::Float, Val::I(i)) => scalar(*i as f32, Scalar::Float),
        (ValueType::Int, Val::I(i)) => put(out, at, i.to_le_bytes()),
        (ValueType::Int, Val::F(x)) => scalar(*x, Scalar::Int),
        (ValueType::Uint | ValueType::Bool, Val::I(i)) => scalar(*i as f32, Scalar::Uint),
        (ValueType::Uint | ValueType::Bool, Val::F(x)) => scalar(*x, Scalar::Uint),
        (ValueType::Vector(n, Scalar::Float), Val::V(c)) => {
            put_floats(out, at, &c[..usize::from(n).min(4)])
        }
        (ValueType::Vector(n, Scalar::Float), Val::Lights(..)) => {
            if let Some(c) = v.vector(index) {
                put_floats(out, at, &c[..usize::from(n).min(4)]);
            }
        }
        (ValueType::Vector(n, kind), Val::V(c)) => {
            for (i, x) in c.iter().take(usize::from(n)).enumerate() {
                put_scalar(out, at + 4 * i as u32, kind, *x);
            }
        }
        (ValueType::Vector(n, kind), Val::Lights(..)) => {
            if let Some(c) = v.vector(index) {
                for (i, x) in c.iter().take(usize::from(n)).enumerate() {
                    put_scalar(out, at + 4 * i as u32, kind, *x);
                }
            }
        }
        (ValueType::Matrix(columns, rows), Val::M(m)) => {
            put_matrix(out, at, columns, rows, &m.to_cols_array_2d())
        }
        (ValueType::Matrix(columns, rows), Val::Ms(list)) => {
            if let Some(m) = list.get(index) {
                put_matrix(out, at, columns, rows, m);
            }
        }
        _ => {}
    }
}

/// A matrix's columns at naga's stride for them (a column of two floats
/// takes 8 bytes, of three or four 16).
fn put_matrix(out: &mut [u8], at: u32, columns: u8, rows: u8, m: &[[f32; 4]; 4]) {
    let stride = if rows == 2 { 8 } else { 16 };
    for (c, column) in m.iter().take(usize::from(columns)).enumerate() {
        put_floats(out, at + (c as u32) * stride, &column[..usize::from(rows).min(4)]);
    }
}

/// Fills a block (`out`, zeroed, `plan.size` long) for a draw.
pub(crate) fn fill(plan: &Plan, f: &FrameValues, d: &DrawValues<'_>, out: &mut [u8]) {
    fill_members(&plan.members, &[], f, d, out);
}

/// Fill from the original plan, consulting the pair's MTR declarations
/// only where a shader initializer might apply ([`GameShaders::set_on`]).
fn fill_members(
    members: &[(Member, Key)],
    set: &[String],
    f: &FrameValues,
    d: &DrawValues<'_>,
    out: &mut [u8],
) {
    let mut mv = None;
    for (m, key) in members {
        fill_member(m, key, set, f, d, &mut mv, out);
    }
}

/// Fills member `m` for a draw (`mv`: its model-view matrix, once worked
/// out).
fn fill_member(
    m: &Member,
    key: &Key,
    set: &[String],
    f: &FrameValues,
    d: &DrawValues<'_>,
    mv: &mut Option<Mat4>,
    out: &mut [u8],
) {
    if matches!(key, Key::LightAmbient | Key::LightDiffuse | Key::LightQuadraticAtten) {
        if !f.legacy_lighting {
            return;
        }
        // The older programs divide by 1 + q*d². Factor max_inv out of
        // the denominator and into the color. A light contributes to
        // exactly one of the two color arrays.
        for (i, &light) in d.light_index.iter().take(m.count.unwrap_or(1) as usize).enumerate() {
            let Some([_, [r, g, b, radius2]]) = d.frame_lights.get(light as usize).copied() else {
                continue;
            };
            if radius2 == 0.0 || f.max_intensity_inv <= 0.0 {
                continue;
            }
            let v = if matches!(key, Key::LightQuadraticAtten) {
                Val::F(f.falloff / (f.max_intensity_inv * radius2.abs()))
            } else if matches!(key, Key::LightAmbient) == (radius2 < 0.0) {
                Val::V(v3(Vec3::new(r, g, b) / f.max_intensity_inv, 0.0))
            } else {
                continue;
            };
            put_one(out, m.offset + i as u32 * m.stride, m.ty, &v, 0);
        }
        return;
    }
    let v = value(key, set, m.ty, f, d, mv);
    if matches!(v, Val::Zero) {
        return;
    }
    match m.count {
        None => put_one(out, m.offset, m.ty, &v, 0),
        Some(n) => {
            let n = (n as usize).min(v.len());
            if !put_array(out, m, &v, n) {
                for i in 0..n {
                    put_one(out, m.offset + i as u32 * m.stride, m.ty, &v, i);
                }
            }
        }
    }
}

/// An array of `vec4`s or `mat4`s at their size's stride (the lights, the
/// bones: most of what a frame writes), its first `n` elements copied a
/// vector or a matrix at a time; `false` for any other.
fn put_array(out: &mut [u8], m: &Member, v: &Val<'_>, n: usize) -> bool {
    let at = m.offset as usize;
    let vec4 = m.ty == ValueType::Vector(4, Scalar::Float) && m.stride == 16;
    let mat4 = m.ty == ValueType::Matrix(4, 4) && m.stride == 64;
    match *v {
        Val::Ms(list) if mat4 => {
            let bytes: &[u8] = bytemuck::cast_slice(&list[..n]);
            if let Some(slot) = out.get_mut(at..at + bytes.len()) {
                slot.copy_from_slice(bytes);
            }
        }
        Val::Lights(chosen, all, k) if vec4 => {
            let Some(slots) = out.get_mut(at..at + 16 * n) else { return true };
            for (slot, &i) in slots.as_chunks_mut::<16>().0.iter_mut().zip(chosen) {
                if let Some(l) = all.get(i as usize) {
                    slot.copy_from_slice(bytemuck::bytes_of(&l[k]));
                }
            }
        }
        Val::Places(chosen) => {
            // (Four to an element of the member's stride; a place past the
            // draw's lights 0, the table's zeros.)
            let stride = m.stride.max(16) as usize;
            for (j, &i) in chosen.iter().enumerate().take(4 * n) {
                let at = at + (j / 4) * stride + (j % 4) * 4;
                if let Some(slot) = out.get_mut(at..at + 4) {
                    slot.copy_from_slice(&(i + 1).to_le_bytes());
                }
            }
        }
        _ => return false,
    }
    true
}

/// Which of the renderer's textures a sampler of the game's reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Unit {
    /// A texture slot of the material (`texUnit0`…).
    Slot(usize),
    Env,
    EnvCube,
    Noise,
    /// The framebuffer's copies (bound in group 1, with the bones, not as
    /// a material's).
    FbColor,
    FbDepth,
    /// None that Moonglow has (a custom shader's slot past what it keeps):
    /// white.
    White,
}

/// A sampler's unit, by the name the engine binds it to (notes §C).
pub(crate) fn unit(name: &str) -> Unit {
    match name {
        "texUnitEnv" => Unit::Env,
        "texUnitEnvCube" => Unit::EnvCube,
        "texUnitNoise" => Unit::Noise,
        "texFBColor" => Unit::FbColor,
        "texFBDepth" => Unit::FbDepth,
        _ => match name.strip_prefix("texUnit").and_then(|n| n.parse::<usize>().ok()) {
            Some(n) if n < crate::renderer::SLOTS => Unit::Slot(n),
            _ => Unit::White,
        },
    }
}

/// The script uniform `name` is (`scriptableFloat1`, `scriptableInt1`,
/// `scriptableVec1` to their 16th, as the game's `inc_scriptable`
/// declares them), if it is one.
fn scriptable(name: &str) -> Option<Key> {
    let rest = name.strip_prefix("scriptable")?;
    let (kind, n): (fn(usize) -> Key, &str) = if let Some(n) = rest.strip_prefix("Float") {
        (Key::ScriptableFloat, n)
    } else if let Some(n) = rest.strip_prefix("Int") {
        (Key::ScriptableInt, n)
    } else {
        (Key::ScriptableVec, rest.strip_prefix("Vec")?)
    };
    // (No sign or leading zero: `scriptableFloat01` is no uniform of the game's.)
    let n: usize = n.parse().ok().filter(|_| !n.starts_with(['0', '+']))?;
    (1..=crate::scene::SCRIPT_UNIFORMS).contains(&n).then(|| kind(n - 1))
}

/// Which of a program's parts a uniform goes to
/// ([`Program::split_uniforms`]): the draw's own (its transforms and
/// material, an MTR's parameters), its lights' (shared by the draws the
/// same lights reach), the bones (a skinned draw's), or the frame's,
/// written once a frame for every draw of the program (the
/// projection, the fog, the clock, the camera, the area; and what the
/// contract leaves zero, the wind sources' arrays among them).
pub fn part(m: &Member) -> Part {
    use Key::*;
    match key(&m.name) {
        Mv | Mvp | M | Normal | TextureMatrix | Skinmesh | BboxMin | BboxMax | MaterialAmbient
        | MaterialDiffuse | MaterialEmissive | GlobalColor | TextureBound(_) | AlphaDiscard
        | EnvMapCube | TexEnvBound | TexEnvCubeBound | BlendMode | ParticleSoftness
        | KeyholeCanDissolve => Part::Draw,
        NumLights | LightPosition | LightColor | LightIndex | LightAmbient | LightDiffuse
        | LightQuadraticAtten => Part::Lights,
        Bones => Part::Bones,
        Param(name) if unfilled(&name) => Part::Frame,
        // (An MTR's parameter is one value, a float, a vector or an int:
        // an array, a matrix or a struct of a name the contract doesn't
        // know is zero for every draw.)
        Param(_)
            if m.count.is_none() && !matches!(m.ty, ValueType::Matrix(..) | ValueType::Struct) =>
        {
            Part::Draw
        }
        _ => Part::Frame,
    }
}

/// The engine's uniforms the contract leaves zero (`staticLighting`, as
/// Moonglow has no baked light, and as the client has it for every mesh
/// at fragment lighting; the target and wind sources' values,
/// and a `scriptable…` name past the game's 16, which [`scriptable`]
/// leaves out): the same for every draw, so the frame's, not looked up as
/// an MTR's parameter for each.
fn unfilled(name: &str) -> bool {
    matches!(
        name,
        "staticLighting"
            | "frontLightModelProductSceneColor"
            | "subvariant"
            | "userinputMousePosition"
            | "playerInCutscene"
            | "cameraDialogState"
            | "texFBColor"
            | "texFBDepth"
    ) || ["target", "scriptable", "keyhole", "windPointSource"].iter().any(|p| name.starts_with(p))
}

/// Group 0: the draws' values, in storage buffers a draw's place in them
/// picks (the order of draws at 0, the vertex program's draws and lights at
/// 1 and 2, the fragment program's at 3 and 4); group 1 the bones, a
/// skinned draw's at an offset of its own; groups 2 and 3 the vertex and
/// the fragment program's textures and frame blocks, which change with the
/// material. (Last: a group bound anew has wgpu bind those after it anew,
/// and a material is another every few draws. With the draws' values
/// after, their seven bindings were bound again with each material.)
const DRAW_GROUP: u32 = 0;
const BONES_GROUP: u32 = 1;
const STAGE_GROUPS: [u32; 2] = [2, 3];

/// The storage buffers of group 0 (`DRAW_GROUP`): the variable's name, the
/// stage, the binding.
const STORAGE: [(&str, usize, u32); 7] = [
    (mg_shader::ORDER, 0, 0),
    (mg_shader::DRAWS, 0, 1),
    (mg_shader::LIGHTS, 0, 2),
    (mg_shader::DRAWS, 1, 3),
    (mg_shader::LIGHTS, 1, 4),
    (mg_shader::LIGHT_TABLE, 0, 5),
    (mg_shader::LIGHT_TABLE, 1, 6),
];

/// The framebuffer's copies as the programs name them: the colour, the
/// depth.
const FB_NAMES: [&str; 2] = ["texFBColor", "texFBDepth"];

/// Group 1's first binding of the framebuffer's copies (after the bones'): the colour and its
/// sampler, then the depth and its.
const FB_BINDING: u32 = 7;

/// The framebuffer's entries of group 1's layout. Filter the color and
/// read the depth at the nearest pixel (Depth32Float on GL, R32Float elsewhere).
fn fb_layout_entries() -> [wgpu::BindGroupLayoutEntry; 4] {
    let texture = |binding, filterable| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    };
    let sampler = |binding, ty| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Sampler(ty),
        count: None,
    };
    [
        texture(FB_BINDING, true),
        sampler(FB_BINDING + 1, wgpu::SamplerBindingType::Filtering),
        texture(FB_BINDING + 2, false),
        sampler(FB_BINDING + 3, wgpu::SamplerBindingType::NonFiltering),
    ]
}

/// Group 1's binding of the shadows' mask ([`crate::shadow::Mask`]), after
/// the framebuffer's copies: read by a see-through mesh's soft part
/// ([`GamePass::Fringe`]) drawn after the shadows are laid.
const MASK_BINDING: u32 = FB_BINDING + 4;

/// The shadows' mask's entry of group 1's layout.
fn mask_layout_entry() -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding: MASK_BINDING,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: false },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}

/// The shadows' mask this frame's soft parts read
/// ([`GameShaders::set_mask`]): its number, its view, and the view's
/// copies it is kept for (`None`: the draws without copies).
#[derive(Debug, Clone)]
pub(crate) struct MaskView {
    pub(crate) id: u64,
    pub(crate) view: wgpu::TextureView,
    pub(crate) of: Option<u64>,
}

/// What a pipeline's group 1 made for the frame binds: the copies' number
/// and the mask's (0: white), and the view the mask is kept for.
type FrameKey = (u64, u64, Option<u64>);

/// What a pipeline's group 1 is made of ([`GamePipeline::layouts`]'s
/// last): each stage's bones block (its binding and size), whether it
/// holds the framebuffer's copies and the shadows' mask, and the frame's
/// copies and mask it binds (`None`: white for both). Pipelines of one
/// key share one group: their layouts are one to wgpu, which takes the
/// group bound for one as bound for the next.
type Group1Key = ([Option<(u32, u32)>; 2], bool, bool, Option<FrameKey>);

fn group1_key(p: &GamePipeline, frame: Option<FrameKey>) -> Group1Key {
    let bones = |s: &StagePlan| s.bones.as_ref().map(|b| (b.binding, b.plan.size));
    ([bones(&p.stages[0]), bones(&p.stages[1])], p.reads_fb, p.shaded, frame)
}

/// The framebuffer's copies a frame's draws read
/// ([`GameShaders::set_framebuffer`]): the colour, the depth, and a number
/// that tells one pair from another.
#[derive(Debug, Clone)]
pub(crate) struct FbViews {
    pub(crate) color: wgpu::TextureView,
    pub(crate) depth: wgpu::TextureView,
    pub(crate) id: u64,
}

/// A block, bound: its binding and what fills it.
#[derive(Debug, Clone)]
struct Bound {
    binding: u32,
    plan: Plan,
}

/// A program's stage, as a pipeline binds it.
#[derive(Debug, Clone)]
struct StagePlan {
    /// A draw's values and its lights': an element of an array in
    /// storage, its size the element's.
    draw: Option<Plan>,
    lights: Option<Plan>,
    /// The frame's (in the stage's group, at the pipeline's place in the
    /// frame's buffer).
    frame: Option<Bound>,
    /// The bones' (in group 3).
    bones: Option<Bound>,
    textures: Vec<(Texture, Unit)>,
}

impl StagePlan {
    /// A program's plan: its parts, and the textures it samples (`used`:
    /// the bindings its entry point uses; the stock includes declare
    /// samplers for vertex programs that never read them, and each a
    /// material binds costs as it is bound).
    fn new(
        r: &Reflection,
        used: &[u32],
        declared: &[(String, mg_shader::UniformDefault)],
    ) -> Result<StagePlan, String> {
        let mut plan =
            StagePlan { draw: None, lights: None, frame: None, bones: None, textures: Vec::new() };
        for b in &r.uniforms {
            // (A part with no members of its own holds nothing to bind.)
            if b.members.is_empty() {
                continue;
            }
            let bound = || Some(Bound { binding: b.binding, plan: Plan::new(b) });
            match b.part {
                Part::Whole => return Err("its uniforms couldn't be split".into()),
                Part::Draw => plan.draw = Some(Plan::declared(b, declared)),
                Part::Lights => plan.lights = Some(Plan::new(b)),
                Part::Frame => plan.frame = bound(),
                Part::Bones => plan.bones = bound(),
            }
        }
        for t in r.textures.iter().filter(|t| used.contains(&t.binding)) {
            if !matches!(t.dim, naga::ImageDimension::D2 | naga::ImageDimension::Cube) {
                return Err(format!("{} is a {:?} texture", t.name, t.dim));
            }
            plan.textures.push((t.clone(), unit(&t.name)));
        }
        Ok(plan)
    }
}

/// Which of the renderer's passes a game draw is in, and so how it blends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum GamePass {
    /// Solid (a cut-out among them): not blended.
    Opaque,
    /// A see-through mesh's nearly opaque part: blended, its depth
    /// written, the fragments below [`crate::renderer::SOLID_ALPHA`]
    /// discarded.
    Solid,
    /// The rest of it: blended over everything solid, its depth written
    /// (as the client writes a soft texel's: `soft::reading_soft_depth`).
    Fringe,
    /// A mesh of mesh `alpha` under 1, whole: blended, its depth written,
    /// in its model's order (as the client draws it).
    Ordered,
    /// An additive mesh (TXI `blending additive`): added to what is behind,
    /// hiding nothing.
    Additive,
    /// The skybox: first, at the far plane, both sides, hiding nothing.
    Sky,
    /// An emitter's particles ([`crate::particles::ParticleVertex`]), in
    /// their blend.
    Particles(crate::particles::ParticleBlend),
}

impl GamePass {
    /// How the pass blends.
    fn blend(self) -> Option<wgpu::BlendState> {
        use crate::particles::ParticleBlend as B;
        let add = |src_factor| wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent::OVER,
        };
        match self {
            GamePass::Opaque | GamePass::Sky | GamePass::Particles(B::PunchThrough) => None,
            GamePass::Solid
            | GamePass::Fringe
            | GamePass::Ordered
            | GamePass::Particles(B::Normal) => Some(wgpu::BlendState::ALPHA_BLENDING),
            // (As Moonglow's own shader adds an additive mesh: by its
            // alpha, as the client does, `reading_additive_blending`.)
            GamePass::Additive => Some(add(wgpu::BlendFactor::SrcAlpha)),
            // (`fsparticle` fades an additive particle by its alpha, into
            // the fog: added as much as its alpha.)
            GamePass::Particles(B::Lighten) => Some(add(wgpu::BlendFactor::SrcAlpha)),
        }
    }

    /// What the pass writes of the picture. One that doesn't blend leaves
    /// its alpha as it was (opaque, as the scene clears it): the programs
    /// write the texture's alpha out (`fslit`: `gl_FragColor =
    /// FragmentColor`), and what a cut-out kept below opaque made the
    /// picture see-through there (a white line along every cut edge of the
    /// Domains of Dread's fur cards, in the views and in `mgv render`). The
    /// client draws those texels solid and never shows its picture's alpha
    /// (`creatures_look` in `client_render.rs`).
    fn write_mask(self) -> wgpu::ColorWrites {
        if self.blend().is_some() { wgpu::ColorWrites::ALL } else { wgpu::ColorWrites::COLOR }
    }

    /// Its depth bias: towards the eye for what is drawn over the solid
    /// scene without laying its depth, as Moonglow's own shader draws it
    /// ([`crate::renderer::OVERLAY_DEPTH_BIAS`]): a glow on a body, one drawn
    /// by these programs and the other by Moonglow's shader, flickered.
    fn depth_bias(self) -> wgpu::DepthBiasState {
        match self {
            GamePass::Additive | GamePass::Fringe => crate::renderer::OVERLAY_DEPTH_BIAS,
            _ => wgpu::DepthBiasState::default(),
        }
    }

    /// Whether the pass writes its depth.
    fn depth_write(self) -> bool {
        use crate::particles::ParticleBlend as B;
        matches!(
            self,
            GamePass::Opaque
                | GamePass::Solid
                | GamePass::Fringe
                | GamePass::Ordered
                | GamePass::Particles(B::PunchThrough)
        )
    }

    /// The pass's depth test ([`crate::renderer::depth_compare`]).
    fn depth_compare(self) -> wgpu::CompareFunction {
        crate::renderer::depth_compare(self == GamePass::Sky)
    }

    /// Whether its faces are drawn from behind whatever the material says.
    fn both_sides(self) -> bool {
        matches!(self, GamePass::Sky | GamePass::Particles(_))
    }
}

/// A pipeline of a program pair.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct PipelineKey {
    pub(crate) vs: String,
    pub(crate) fs: String,
    /// The preamble's `NO_DISCARD` for the material ([`no_discard`]).
    pub(crate) no_discard: bool,
    pub(crate) cutaway: bool,
    pub(crate) skinned: bool,
    /// The engine has tangents for the mesh ([`attribute`]).
    pub(crate) tangents: bool,
    pub(crate) twosided: bool,
    pub(crate) pass: GamePass,
}

/// A pipeline as it is made: its key, and a hash of each of its programs
/// as assembled (its own file, the includes and the preamble; or why it
/// can't be). Two load orders' copies of a program of one name differ;
/// the same text read from two is one pipeline, made once.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Made {
    pub(crate) key: PipelineKey,
    vs: u64,
    fs: u64,
}

impl Made {
    fn of(
        key: &PipelineKey,
        vs: &Result<mg_shader::Assembled, String>,
        fs: &Result<mg_shader::Assembled, String>,
    ) -> Made {
        Made { key: key.clone(), vs: text_hash(vs), fs: text_hash(fs) }
    }
}

/// A hash of a program's assembled text (or of why it can't be).
fn text_hash(a: &Result<mg_shader::Assembled, String>) -> u64 {
    use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
    let hasher = BuildHasherDefault::<DefaultHasher>::default();
    match a {
        Ok(a) => hasher.hash_one((0u8, &a.text)),
        Err(why) => hasher.hash_one((1u8, why)),
    }
}

impl PipelineKey {
    /// A cached and a freshly requested pair must compile the same variant.
    fn assemble(
        &self,
        assets: &dyn crate::Assets,
        base: &Preamble,
    ) -> [Result<mg_shader::Assembled, String>; 2] {
        let preamble =
            Preamble { keyholing: self.cutaway, no_discard: self.no_discard, ..base.clone() };
        // A replacement stage may lack the varying the other would need.
        // Enable the stock decal opening only on an intact pair.
        let decal = self.cutaway
            && matches!(
                (self.vs.as_str(), self.fs.as_str()),
                ("vsvt", "fst") | ("vsvt_sm", "fst_sm")
            )
            && assets.shader_origin(&self.vs).is_none()
            && assets.shader_origin(&self.fs).is_none();
        [(&self.vs, Stage::Vertex), (&self.fs, Stage::Fragment)].map(|(name, stage)| {
            let sources = AssetSources {
                assets,
                decal: decal.then_some(name.as_str()),
                shift: self.cutaway && stage == Stage::Fragment,
            };
            assembled(&sources, &preamble, name, stage)
        })
    }

    /// What the pipeline is, for the order of its draws ([`Content`]): the
    /// key's line. Not its programs' texts, which the line names: they hold
    /// the preamble, so a game's patch would swap which of two touching
    /// meshes wins.
    pub(crate) fn content(&self) -> u64 {
        Content::new().text(&self.line()).value()
    }

    /// The key as a line of text (`vs fs pass` and its four switches as
    /// 0 or 1: `NO_DISCARD`, skinned, tangents, two-sided, with an
    /// optional trailing k for keyholing), as a module's
    /// pipelines are kept between sessions ([`PipelineKey::from_line`]).
    pub(crate) fn line(&self) -> String {
        use crate::particles::ParticleBlend as B;
        let pass = match self.pass {
            GamePass::Opaque => "opaque",
            GamePass::Solid => "solid",
            GamePass::Fringe => "fringe",
            GamePass::Ordered => "ordered",
            GamePass::Additive => "additive",
            GamePass::Sky => "sky",
            GamePass::Particles(B::Normal) => "particles",
            GamePass::Particles(B::Lighten) => "particles-lighten",
            GamePass::Particles(B::PunchThrough) => "particles-punchthrough",
        };
        let flag = |b: bool| if b { '1' } else { '0' };
        format!(
            "{} {} {pass} {}{}{}{}{}",
            self.vs,
            self.fs,
            flag(self.no_discard),
            flag(self.skinned),
            flag(self.tangents),
            flag(self.twosided),
            if self.cutaway { "k" } else { "" }
        )
    }

    /// A key from its [`PipelineKey::line`]; `None` for a line that is no
    /// key (another release's, or written wrong).
    pub(crate) fn from_line(line: &str) -> Option<PipelineKey> {
        use crate::particles::ParticleBlend as B;
        let mut words = line.split_ascii_whitespace();
        let (vs, fs, pass, flags) = (words.next()?, words.next()?, words.next()?, words.next()?);
        if words.next().is_some() || vs.len() > 64 || fs.len() > 64 {
            return None;
        }
        let pass = match pass {
            "opaque" => GamePass::Opaque,
            "solid" => GamePass::Solid,
            "fringe" => GamePass::Fringe,
            "ordered" => GamePass::Ordered,
            "additive" => GamePass::Additive,
            "sky" => GamePass::Sky,
            "particles" => GamePass::Particles(B::Normal),
            "particles-lighten" => GamePass::Particles(B::Lighten),
            "particles-punchthrough" => GamePass::Particles(B::PunchThrough),
            _ => return None,
        };
        let cutaway = flags.ends_with('k');
        let flags: Vec<bool> = flags
            .strip_suffix('k')
            .unwrap_or(flags)
            .chars()
            .map(|c| match c {
                '0' => Some(false),
                '1' => Some(true),
                _ => None,
            })
            .collect::<Option<_>>()?;
        let [no_discard, skinned, tangents, twosided] = flags[..] else { return None };
        Some(PipelineKey {
            cutaway,
            vs: vs.to_ascii_lowercase(),
            fs: fs.to_ascii_lowercase(),
            no_discard,
            skinned,
            tangents,
            twosided,
            pass,
        })
    }
}

/// A program pair ready to draw.
#[derive(Debug)]
pub(crate) struct GamePipeline {
    id: u32,
    /// Upper bound for one more draw, including new lights and alignment.
    max_draw_bytes: u64,
    /// Its key's content ([`PipelineKey::content`]): the order its draws
    /// are drawn in.
    content: u64,
    /// Its values' number: the same for every pipeline of the same
    /// programs (a see-through mesh's two parts share their values).
    values: u32,
    /// Its programs' names, where some uniform of theirs is declared with
    /// a value ([`Key::ParamOr`]): what [`GameShaders::set_on`] is kept by.
    declared: Option<(String, String)>,
    pipeline: wgpu::RenderPipeline,
    /// The layouts of the vertex program's textures and frame block, the
    /// fragment program's, the draws' values and the bones (bound as
    /// groups 2, 3, 0 and 1: [`STAGE_GROUPS`]).
    layouts: [wgpu::BindGroupLayout; 4],
    stages: [StagePlan; 2],
    /// Each stage's frame block's place in the frame's buffer.
    frame_at: [Option<u32>; 2],
    /// The vertex buffer slot of the skin's data, and of the zeros.
    skin_slot: Option<u32>,
    zero_slot: Option<u32>,
    /// A program reads the clock (`worldtimerTimeOfDay`,
    /// `sceneCurrentFrame`): what it draws moves by itself.
    pub(crate) timed: bool,
    /// The vertex program may move a mesh's vertices out of its box: it
    /// reads the clock or the wind (a sway), samples a texture (a height
    /// map), or reads an offset ([`GamePipeline::offsets`]).
    pub(crate) moves: bool,
    /// The uniforms its vertex program reads that offset a mesh by a
    /// distance an MTR's parameter gives, in meters: those named
    /// `…Offset…` (The Domains of Dread's `fTilesetMeshOffsetZ` lifts its
    /// grass 2 m, `fRoofOffsetZ` its roofs).
    pub(crate) offsets: Vec<String>,
    /// Its fragment program reads the framebuffer's copies (`texFBColor`,
    /// `texFBDepth`; `docs/framebuffer-proposal.md`): bound in its group 1,
    /// with the bones ([`FB_BINDING`]), white without them.
    pub(crate) reads_fb: bool,
    /// A draw of it asks for the copies to be made: it reads them, and it
    /// is no particle (a particle asks by its softness).
    pub(crate) wants_fb: bool,
    /// Its fragment program's color is multiplied by the shadows' mask
    /// ([`MASK_BINDING`]; white in its own group 1, which a draw that
    /// receives no shadows binds): a see-through mesh's soft part that
    /// reads no copies.
    pub(crate) shaded: bool,
}

/// A map of small keys, hashed quickly (a frame looks its draws' values up
/// in them tens of thousands of times).
pub(crate) type Fast<K, V> = HashMap<K, V, std::hash::BuildHasherDefault<Quick>>;

/// FxHash's multiply-and-rotate: for numbers, not for what an adversary
/// chooses. The renderer's one quick hasher: the batcher's squares and
/// keys, the lights' choices by their balls, the game's programs' values.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Quick(u64);

impl std::hash::Hasher for Quick {
    fn finish(&self) -> u64 {
        // (The table takes its place from the low bits, which the
        // multiplication leaves the weakest: the high ones folded down,
        // twice. Without, keys that differ in their high bits alone, as
        // the bits of floats on a grid of tiles or addresses do, landed
        // in a few buckets: 1,024 tiles' balls in 32 of 1,024, where
        // these fill 600, and chance would 650.)
        self.0 ^ (self.0 >> 29) ^ (self.0 >> 47)
    }

    /// Eight bytes at a time (a draw's lights are a slice of numbers).
    fn write(&mut self, bytes: &[u8]) {
        let (words, rest) = bytes.as_chunks::<8>();
        for w in words {
            self.write_u64(u64::from_le_bytes(*w));
        }
        if !rest.is_empty() {
            let mut last = [0u8; 8];
            last[..rest.len()].copy_from_slice(rest);
            self.write_u64(u64::from_le_bytes(last));
        }
    }

    fn write_u8(&mut self, n: u8) {
        self.write_u64(u64::from(n));
    }

    fn write_u32(&mut self, n: u32) {
        self.write_u64(u64::from(n));
    }

    fn write_i32(&mut self, n: i32) {
        self.write_u64(n as u64);
    }

    fn write_usize(&mut self, n: usize) {
        self.write_u64(n as u64);
    }

    fn write_u64(&mut self, n: u64) {
        self.0 = (self.0.rotate_left(5) ^ n).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
}

/// Where a pipeline's values are kept ([`GameShaders::regions`]): the
/// vertex program's draws and the fragment program's (0 and 1, by stage),
/// then their lights (2 and 3).
const LIGHTS_REGION: usize = 2;

/// What a game draw draws.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Geometry<'a> {
    /// A mesh, by its indices.
    Mesh(&'a crate::model::GpuMesh),
    /// Particles: vertices of the frame's particle buffer, from and to.
    Particles(u32, u32),
}

impl Geometry<'_> {
    /// A number of its own among the frame's (for keeping draws together).
    fn id(&self) -> usize {
        match self {
            Geometry::Mesh(m) => std::ptr::from_ref(*m) as usize,
            Geometry::Particles(from, _) => usize::MAX - *from as usize,
        }
    }
}

/// One draw through a program pair.
#[derive(Debug)]
pub(crate) struct GameDraw<'a> {
    pub(crate) pipeline: Arc<GamePipeline>,
    /// The material's place among the renderer's.
    pub(crate) material: u32,
    pub(crate) geometry: Geometry<'a>,
    /// Replaced vertices, in the frame's dynamic buffer: from, to.
    pub(crate) dynamic: Option<(u64, u64)>,
    /// Its place among its pipeline's values this frame: each stage's draw
    /// and lights.
    places: [u32; 4],
    /// Each stage's bones offset in the bones buffer, where that stage reads it.
    bones: [Option<u32>; 2],
    /// The instance it is drawn as: its place in the order of draws.
    instance: u32,
    /// Include this mesh in the requested instance mask.
    pub(crate) selected: bool,
    /// Drawn after the framebuffer's copy, which it reads (shiny water
    /// through `fswater`): among the solid draws, last.
    pub(crate) late: bool,
    /// The sun's shadows fall on it ([`crate::Instance::receives_shadows`]):
    /// among the solid draws, first, before the shadows are laid.
    pub(crate) receives: bool,
    /// Drawn after the shadows and darkened by their mask, where its
    /// pipeline is [`GamePipeline::shaded`] (a receiver's soft part).
    pub(crate) shaded: bool,
}

impl GameDraw<'_> {
    /// Its pipeline's number.
    pub(crate) fn pipeline_id(&self) -> u32 {
        self.pipeline.id
    }
}

/// What [`sort`] orders.
pub(crate) trait Sorted {
    /// What it draws, as a number of its own among the frame's.
    fn geometry(&self) -> usize;
    /// Its pipeline's and its material's content ([`Content`]);
    /// `materials` by the material's place.
    fn content(&self, materials: &[u64]) -> (u64, u64);
}

impl Sorted for GameDraw<'_> {
    fn geometry(&self) -> usize {
        self.geometry.id()
    }

    fn content(&self, materials: &[u64]) -> (u64, u64) {
        (self.pipeline.content, materials[self.material as usize])
    }
}

/// The hash of what is drawn that the order of draws goes by ([`sort`]):
/// 64-bit FNV-1a over bytes written out here, so that its values are the
/// same in each renderer, process and run, on every platform and with
/// every compiler (the std's hashers promise no algorithm: a new one would
/// swap which of two touching meshes wins). Nothing is found by it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Content(mg_core::fnv::Fnv1a);

impl Content {
    pub(crate) fn new() -> Content {
        Content(mg_core::fnv::Fnv1a::new())
    }

    fn bytes(mut self, bytes: &[u8]) -> Content {
        self.0.write(bytes);
        self
    }

    /// A number, as eight bytes, the lowest first.
    pub(crate) fn number(self, n: u64) -> Content {
        self.bytes(&n.to_le_bytes())
    }

    /// A text: its length, then its bytes as they are.
    pub(crate) fn text(self, s: &str) -> Content {
        self.number(s.len() as u64).bytes(s.as_bytes())
    }

    pub(crate) fn value(self) -> u64 {
        self.0.finish()
    }
}

/// `draws` in the order they are drawn: by `rank` (which comes first),
/// then what they are best kept together by: the pipeline, the material
/// and the mesh (one bound for all its draws in a row, as instances of
/// one draw). Pipelines and materials by what they are ([`Content`]), not
/// by their numbers, which are what was made before in this renderer, and
/// when: where two meshes of different materials lie in one plane, the
/// same one won only in a renderer with the same history. Draws of one
/// pipeline and material keep the order of their meshes' first draws, as
/// they were pushed: not their meshes' addresses, which change from run to
/// run, so that where two meshes of a pipeline and material lie in one
/// plane (a decal on the ground) the same one wins each run (it didn't, by
/// a few scattered pixels in 8 of Tyrants of the Moonsea's 140 areas). (Two
/// contents with one hash are drawn mixed, by the mesh's first draw: right,
/// bound more often. So would two pipelines of one line be, but none are in
/// a frame: a frame draws one source, which has one pipeline a key.)
pub(crate) fn sort<D: Sorted, K: Ord>(draws: &mut [D], materials: &[u64], rank: impl Fn(&D) -> K) {
    let mut first: Fast<usize, u32> = Fast::default();
    for (i, d) in draws.iter().enumerate() {
        first.entry(d.geometry()).or_insert(i as u32);
    }
    draws.sort_by_cached_key(|d| (rank(d), d.content(materials), first[&d.geometry()]));
}

impl GameDraw<'_> {
    /// What it can be drawn as an instance with others by: its pipeline
    /// and material (and the renderer's mesh); `None` for a skinned draw,
    /// whose bones are its own.
    pub(crate) fn batch_key(&self) -> Option<(u32, u32)> {
        // (A shaded draw binds another group 1: apart from the others, by
        // the material's top bit, which no material's number reaches.)
        let material = self.material | u32::from(self.shaded && self.pipeline.shaded) << 31;
        (self.bones == [None, None]).then_some((self.pipeline.id, material))
    }

    /// Whether `next` can be drawn as the next instance of this draw.
    fn joins(&self, next: &GameDraw<'_>) -> bool {
        self.pipeline.id == next.pipeline.id
            && self.material == next.material
            && matches!((self.geometry, next.geometry), (Geometry::Mesh(a), Geometry::Mesh(b)) if std::ptr::eq(a, b))
            && self.dynamic == next.dynamic
            && self.shaded == next.shaded
            && self.bones == [None, None]
            && next.bones == [None, None]
    }
}

/// What the game's draws left bound in a pass: the pipeline, the
/// material, the mesh. Kept from one call of [`GameShaders::draw`] to the
/// next (see-through draws, one by one); forgotten when Moonglow's own
/// shader draws between.
#[derive(Debug, Default)]
pub(crate) struct Bound3 {
    pipeline: Option<u32>,
    material: Option<u32>,
    /// (Shared with Moonglow's own draws: a mesh's vertices and indices
    /// stay bound whichever program draws it.)
    pub(crate) mesh: crate::renderer::BoundMesh,
    /// How many times a pipeline and a material were set.
    pub(crate) pipelines: usize,
    pub(crate) materials: usize,
    /// The group of the draws' values is bound.
    storage: bool,
    /// The bound pipeline's group 1 is the frame's with the shadows' mask
    /// (a shaded draw's), not its own.
    shaded: bool,
    /// The group 1 bound, and its offsets (pipelines share one where
    /// they can: `GameShaders::group1s`).
    group1: Option<(wgpu::BindGroup, [u32; 2], usize)>,
}

impl Bound3 {
    /// Moonglow's own shader drew since: its pipeline and groups are
    /// bound, and its bones and weights where a program's are.
    pub(crate) fn lost(&mut self) {
        (self.pipeline, self.material, self.storage) = (None, None, false);
        self.group1 = None;
        self.mesh.forget_skin();
    }

    /// A new render pass began (after the framebuffer's copy): nothing is
    /// bound in it. (The counts go on.)
    pub(crate) fn new_pass(&mut self) {
        self.lost();
        self.mesh.new_pass();
    }
}

/// A pipeline's values of one kind this frame.
#[derive(Debug, Default)]
struct Region {
    stride: u32,
    bytes: Vec<u8>,
    /// Where it lies in the frame's buffer, in elements.
    base: u32,
}

impl Region {
    /// Every occupied region gets at most one stride of padding in
    /// GameShaders::upload. Charge for that only at its first use.
    fn extend_by(&mut self, stride: u32) -> u64 {
        self.stride = stride;
        u64::from(stride) + if self.bytes.is_empty() { u64::from(stride.max(16)) } else { 0 }
    }

    /// Start with the material's bytes. Only the per-draw fields will change.
    fn push_template(&mut self, template: &[u8]) -> (u32, &mut [u8]) {
        debug_assert_eq!(template.len(), self.stride as usize);
        let at = self.bytes.len();
        self.bytes.extend_from_slice(template);
        ((at / self.stride.max(1) as usize) as u32, &mut self.bytes[at..])
    }

    /// Room for one more element, zeroed: its place and bytes.
    fn take(&mut self) -> (u32, &mut [u8]) {
        let at = self.bytes.len();
        self.bytes.resize(at + self.stride as usize, 0);
        ((at / self.stride.max(1) as usize) as u32, &mut self.bytes[at..])
    }
}

/// The textures a material binds, for the game's samplers.
#[derive(Debug)]
pub(crate) struct MaterialViews<'a> {
    pub(crate) slots: [Option<&'a wgpu::TextureView>; crate::renderer::SLOTS],
    pub(crate) env: &'a wgpu::TextureView,
    pub(crate) env_cube: &'a wgpu::TextureView,
    pub(crate) noise: &'a wgpu::TextureView,
    pub(crate) white: &'a wgpu::TextureView,
    pub(crate) white_cube: &'a wgpu::TextureView,
    pub(crate) sampler: &'a wgpu::Sampler,
    pub(crate) env_sampler: &'a wgpu::Sampler,
}

/// A buffer of blocks bound at offsets, grown as it needs: its bytes as
/// written, and on the GPU.
#[derive(Debug)]
struct Blocks {
    bytes: Vec<u8>,
    buffer: wgpu::Buffer,
    label: &'static str,
    /// The end of the furthest binding of a block: past `bytes` where
    /// the last block written is shorter than its binding.
    reach: usize,
}

impl Blocks {
    fn new(gpu: &Gpu, label: &'static str) -> Blocks {
        Blocks { bytes: Vec::new(), buffer: blocks_buffer(gpu, label, 1 << 16), label, reach: 0 }
    }

    /// Room for `size` bytes at an offset aligned to `align`, zeroed: its
    /// offset.
    fn take(&mut self, size: u32, align: u32) -> u32 {
        self.take_bound(size, size, align)
    }

    /// Room for `size` bytes at an offset aligned to `align`, zeroed, of
    /// a block bound `bound` bytes long from there: its offset. (The
    /// binding past what is written reads the next block's bytes, or
    /// whatever the buffer holds past the last: the buffer is made to
    /// reach as far, which wgpu requires of a dynamic offset.)
    fn take_bound(&mut self, size: u32, bound: u32, align: u32) -> u32 {
        let align = align as usize;
        let at = self.bytes.len().div_ceil(align) * align;
        self.bytes.resize(at + size as usize, 0);
        self.reach = self.reach.max(at + bound.max(size) as usize);
        at as u32
    }

    /// Lets go of what was written.
    fn clear(&mut self) {
        self.bytes.clear();
        self.reach = 0;
    }

    /// Makes the buffer anew where the bytes, or a binding, outgrew it:
    /// whether it did.
    fn fit(&mut self, gpu: &Gpu) -> bool {
        let bytes = self.bytes.len().max(self.reach) as u64;
        if self.buffer.size() >= bytes {
            return false;
        }
        self.buffer = blocks_buffer(gpu, self.label, bytes.next_power_of_two());
        true
    }
}

fn storage_buffer(gpu: &Gpu, label: &str, size: u64) -> wgpu::Buffer {
    gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn blocks_buffer(gpu: &Gpu, label: &str, size: u64) -> wgpu::Buffer {
    gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// Which pipelines can share the values of their draws. Two programs
/// can have identical source yet disagree on a uniform's default. The
/// client tracks which uniforms the materials set by the pair's names.
#[derive(Debug, Hash, PartialEq, Eq)]
struct ValuesKey {
    vs: u64,
    fs: u64,
    no_discard: bool,
    skinned: bool,
    declared: Option<(String, String)>,
}

/// What determines the material bytes of a draw's uniform block.
#[derive(Debug, Hash, PartialEq, Eq)]
struct TemplateKey {
    program: u32,
    stage: u32,
    material: u32,
    /// The instance's value set, or 0 for the MTR alone.
    values: u32,
    /// Address in the original slots, kept for the life of the material.
    mtr: usize,
}

impl TemplateKey {
    fn new(program: u32, stage: usize, plan: &Plan, d: &DrawValues<'_>) -> Self {
        // Only textures and alpha settings: the material alone decides.
        // With overrides even two MTRs sharing the empty parameters slice
        // can take different named values. Their names live in the slots.
        let (values, mtr) = match (plan.parameters, d.overrides) {
            (false, _) => (0, 0),
            (true, Some(v)) => (v.id, v.mtr.as_ptr() as usize),
            (true, None) => (0, d.params.as_ptr() as usize),
        };
        Self { program, stage: stage as u32, material: d.material, values, mtr }
    }
}

/// Shader variants shared by views with the same compile-time options.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct LightVariant(u32, bool);

/// The game's programs, their pipelines and the frame's blocks.
#[derive(Debug)]
pub(crate) struct GameShaders {
    preamble: Preamble,
    /// Each pair's pipeline, made by the worker (`None`: it can't be), by
    /// its key and its programs' text: two sources' copies of a program
    /// of one name are two pipelines, and the same text from two sources
    /// one ([`Made`]).
    pipelines: HashMap<Made, Option<Arc<GamePipeline>>>,
    /// Those asked of the worker and not yet made.
    pending: std::collections::HashSet<Made>,
    /// What each source's keys were assembled to, by source
    /// ([`crate::Assets::source`]; 0, the one of all that give none):
    /// a key is assembled once a source, not each time it is looked for.
    /// Let go of with the source ([`GameShaders::forget_source`]).
    by_source: HashMap<(u64, LightVariant), HashMap<PipelineKey, Made>>,
    worker: Option<WorkerLink>,
    /// Bumped as the programs are forgotten: what the worker made of the
    /// ones before is dropped.
    era: u64,
    /// Where compiled programs are kept between sessions, if anywhere.
    pub(crate) cache: Option<ProgramCache>,
    /// Where the worker puts each pipeline's modules as it makes them, if
    /// anywhere ([`crate::Renderer::capture_game_modules`]).
    pub(crate) capture: Option<Captured>,
    /// Called when the worker has made a pipeline (a window asks for a
    /// frame); shared with the worker.
    pub(crate) waker: Arc<std::sync::Mutex<Option<Waker>>>,
    /// What the worker did: programs compiled and read from the cache, and
    /// how long it took.
    pub(crate) stats: ShaderStats,
    /// What couldn't be drawn, and why: each reported once.
    pub(crate) failures: Vec<(String, String)>,
    zero: wgpu::Buffer,
    /// The skinned draws' bones, made anew each frame; the first bytes
    /// zero (the bones of a draw without). A draw's slice holds its mesh's
    /// bones alone, bound as long as the program's block.
    bones: Blocks,
    zero_bones: u32,
    /// The slices written this frame of the draws that share theirs
    /// ([`DrawValues::skin`]), by pose, mesh and block size: their offsets.
    shared_bones: Fast<(usize, usize, u32), u32>,
    /// The slices of bones written this frame.
    bone_slices: usize,
    /// The frame's draws' values and lights', by pipeline's values
    /// ([`GamePipeline::values`], numbers from 1) and region (by stage, the
    /// draws' then the lights'): laid out in `data` as the frame is
    /// uploaded.
    regions: Vec<[Region; 4]>,
    /// Bytes charged to the frame so far and the largest power-of-two
    /// storage binding this device accepts for the whole buffer.
    value_bytes: u64,
    value_limit: u64,
    pub(crate) storage_limited: bool,
    /// Each program pair's values' number ([`GamePipeline::values`]).
    value_ids: HashMap<ValuesKey, u32>,
    /// The places of the lights' values written this frame, by pipeline's
    /// values, stage and set (its number plus one: the particles', with
    /// none, `u32::MAX`, at 0); `u32::MAX` where not written.
    light_places: Vec<[Vec<u32>; 2]>,
    templates: Fast<TemplateKey, Vec<u8>>,
    /// The MTR parameter names the materials read so far set on each
    /// custom pair ([`GameShaders::note_set`]). A uniform its programs
    /// declare with a value holds it until an MTR sets it on them, and
    /// from then on is zero where a draw's MTR doesn't, as in the client
    /// (`client_render`'s `item6q`, 12 December 2026).
    set_on: HashMap<(String, String), Vec<String>>,
    data: wgpu::Buffer,
    /// The order of draws: each instance's places (the vertex program's
    /// draw, the fragment program's, their lights).
    order: Vec<[u32; 4]>,
    order_buffer: wgpu::Buffer,
    /// The frame's lights, as the programs read `lightPosition` and
    /// `lightColor` through a draw's places ([`mg_shader::LIGHT_TABLE`]):
    /// zeros first (what a place past a draw's lights reads, as the
    /// arrays had), then each light's position and colour. Written once a
    /// frame.
    lights: Vec<[[f32; 4]; 2]>,
    light_table: wgpu::Buffer,
    /// Each pipeline's frame blocks, at a place of its own, written once a
    /// frame where the pipeline draws.
    frames: Blocks,
    /// The frame each pipeline's frame blocks were last written in (by its
    /// `id - filled_base`); the frame's number; and the places written this frame.
    filled: Vec<u64>,
    filled_base: u32,
    frame: u64,
    written: Vec<(u32, u32)>,
    /// Generation counters bumped independently when storage buffers
    /// (`data`, `light_table`, `order_buffer`), `bones.buffer`, or
    /// `frames.buffer` are reallocated.
    storage_gen: u64,
    bones_gen: u64,
    frames_gen: u64,
    /// Per-(pipeline, material) stage-0 (if stage 0 samples textures) and
    /// stage-1 bind groups.
    groups: Fast<(u32, u32), (Option<wgpu::BindGroup>, wgpu::BindGroup)>,
    /// Shared stage-0 bind group per pipeline whose vertex stage samples no textures.
    stage0_groups: Fast<u32, wgpu::BindGroup>,
    /// Each pipeline's groups 0 and 1 (a pipeline that reads the
    /// framebuffer: its group 1 with white for the copies), paired with their
    /// storage and bones generations.
    draw_groups: Fast<u32, (u64, u64, [wgpu::BindGroup; 2])>,
    /// The group of the draws' values, the same for every pipeline.
    storage_group: Option<wgpu::BindGroup>,
    /// A pipeline's group 1 with the framebuffer's copies or the shadows'
    /// mask, and which.
    fb_groups: Fast<u32, (FrameKey, wgpu::BindGroup)>,
    /// The groups 1 of those and of `draw_groups`, one for the pipelines
    /// whose layouts and resources are the same ([`group1_key`]): a draw
    /// of another pipeline binds it again only where it is another group.
    group1s: Fast<Group1Key, wgpu::BindGroup>,
    /// The copies this frame's draws read, if any.
    fb: Option<FbViews>,
    /// The shadows' mask this frame's soft parts read, if any.
    mask: Option<MaskView>,
    /// Nearest, clamped: the depth copy's sampler.
    nearest: wgpu::Sampler,
    align: u32,
    next_id: u32,
    /// Per-clear counter for [`GamePipeline::values`] so `regions` and
    /// `light_places` stay dense starting from 1 after `clear()`.
    next_values_id: u32,
}

/// What a window is told by when a pipeline is ready (it asks for a
/// frame).
#[derive(Clone)]
pub(crate) struct Waker(pub(crate) Arc<dyn Fn() + Send + Sync>);

impl std::fmt::Debug for Waker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Waker")
    }
}

/// What the worker has done ([`crate::Renderer::game_shader_stats`]).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ShaderStats {
    /// Programs compiled with glslang, and read from the disk cache.
    pub compiled: usize,
    pub cached: usize,
    /// Pipelines made, and those that couldn't be.
    pub pipelines: usize,
    pub failed: usize,
    /// The worker's time making them, in all: seconds.
    pub seconds: f64,
}

/// Whether a pair's pipeline is ready.
#[derive(Debug, Clone)]
pub(crate) enum Ready {
    Yes(Arc<GamePipeline>),
    /// It can't be made (said in [`GameShaders::failures`]).
    No,
    /// The worker is making it.
    Pending,
}

/// The zero buffer's size: 16 inputs of 16 bytes.
const ZERO_SIZE: u64 = 256;

/// Programs from the renderer's assets.
struct AssetSources<'a> {
    assets: &'a dyn crate::Assets,
    decal: Option<&'a str>,
    shift: bool,
}

impl Sources for AssetSources<'_> {
    fn shader(&self, name: &str) -> Option<(std::borrow::Cow<'_, [u8]>, String)> {
        let name = name.to_ascii_lowercase();
        let mut text = self.assets.shader(&name)?;
        if self.decal == Some(name.as_str()) {
            text = text.replacen("#define KEYHOLING 0", "#define KEYHOLING 1", 1);
        }
        if self.shift && name == "inc_keyhole" && text.contains("gl_FragCoord") {
            // The game's include measures from the middle of the screen.
            // Translate only its coordinates, in OpenGL pixels. Other uses
            // (notably framebuffer sampling) must keep their real position.
            let shifted = text.replace("gl_FragCoord", "(gl_FragCoord - mgCutawayShift)");
            // A solid material suppresses both the opening and alpha
            // testing. Allow discard just inside this include. Outside,
            // preserve the material's macros and custom discard behavior.
            text = format!(
                r#"#ifndef MG_CUTAWAY_SHIFT
#define MG_CUTAWAY_SHIFT
uniform vec4 mgCutawayShift;
#ifdef discard
#undef discard
#define MG_RESTORE_DISCARD
#endif
#if NO_DISCARD == 1
#undef NO_DISCARD
#define NO_DISCARD 0
#define MG_RESTORE_OPAQUE
#endif
{shifted}
#ifdef MG_RESTORE_OPAQUE
#undef NO_DISCARD
#define NO_DISCARD 1
#undef MG_RESTORE_OPAQUE
#endif
#ifdef MG_RESTORE_DISCARD
#define discard
#undef MG_RESTORE_DISCARD
#endif
#endif
"#
            );
        }
        Some((std::borrow::Cow::Owned(text.into_bytes()), "assets".into()))
    }
}

/// Runs `f` and returns its value, or the error wgpu raised: a validation
/// error, an internal one or running out of memory. (Direct3D 12 makes a
/// pipeline's programs as it makes the pipeline, naga writing HLSL and
/// FXC or DXC compiling it: what fails there is an internal error, which
/// a scope of validation errors alone let through, to the device's
/// handler, a panic by default.)
pub(crate) fn checked<T>(gpu: &Gpu, f: impl FnOnce() -> T) -> Result<T, String> {
    let scopes = [wgpu::ErrorFilter::Validation, wgpu::ErrorFilter::Internal]
        .map(|filter| gpu.device.push_error_scope(filter));
    let memory = gpu.device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
    let value = f();
    // (Popped as they were pushed, the last first.)
    let mut errors = vec![pollster::block_on(memory.pop())];
    let [validation, internal] = scopes;
    errors.push(pollster::block_on(internal.pop()));
    errors.push(pollster::block_on(validation.pop()));
    let errors: Vec<String> = errors.into_iter().flatten().map(|e| e.to_string()).collect();
    if errors.is_empty() { Ok(value) } else { Err(errors.join("; ")) }
}

/// A pair's program assembled where the assets are (the UI's thread), for
/// the worker to compile; or why it can't be.
fn assembled(
    sources: &AssetSources<'_>,
    preamble: &Preamble,
    name: &str,
    stage: Stage,
) -> Result<mg_shader::Assembled, String> {
    // (A material may name a program for the other stage: an MTR's
    // `customshaderVS fslit_nm`. The game would draw it magenta; it is
    // drawn with Moonglow's own shader.)
    let declared =
        sources.assets.shader(&name.to_ascii_lowercase()).and_then(|text| Stage::declared(&text));
    if let Some(other) = declared.filter(|d| *d != stage) {
        return Err(format!("it is a {} program, named for the {} stage", other.id(), stage.id()));
    }
    mg_shader::assemble(name, stage, preamble, sources).map_err(|e| e.to_string())
}

/// A pipeline to make.
struct Job {
    era: u64,
    key: Made,
    /// Asked for ahead of a draw ([`GameShaders::prepare`]): a failure
    /// is not reported (the draw that needs it asks again and reports it).
    quiet: bool,
    vs: Result<mg_shader::Assembled, String>,
    fs: Result<mg_shader::Assembled, String>,
    format: wgpu::TextureFormat,
    samples: u32,
    cache: Option<ProgramCache>,
    capture: Option<Captured>,
}

/// A pipeline's modules as they go to wgpu ([`CapturedPipeline`]), kept
/// for a test.
pub type Captured = Arc<std::sync::Mutex<Vec<CapturedPipeline>>>;

/// A pipeline of the game's programs as the worker gives it to wgpu:
/// its two modules, after everything the worker does to them (the
/// uniforms split and placed, the passes' alpha kept, the framebuffer's
/// rows), and its bind groups' layouts in the pipeline's order. What a
/// backend makes of them (Direct3D 12's HLSL) can be tried on a machine
/// without that backend.
#[derive(Debug, Clone)]
pub struct CapturedPipeline {
    /// `vs/fs`, and the pass (`Opaque`, `Solid`...), skinned or not.
    pub label: String,
    pub pass: String,
    pub skinned: bool,
    pub vs: naga::Module,
    pub fs: naga::Module,
    pub vs_entry: String,
    pub fs_entry: String,
    pub groups: Vec<Vec<wgpu::BindGroupLayoutEntry>>,
}

/// A pipeline made, without its places in the renderer's buffers.
struct Built {
    pipeline: wgpu::RenderPipeline,
    layouts: [wgpu::BindGroupLayout; 4],
    stages: [StagePlan; 2],
    skin_slot: Option<u32>,
    zero_slot: Option<u32>,
    timed: bool,
    moves: bool,
    offsets: Vec<String>,
    reads_fb: bool,
    wants_fb: bool,
    shaded: bool,
}

/// What the worker made of a job.
struct Done {
    era: u64,
    key: Made,
    quiet: bool,
    built: Result<Built, String>,
    stats: ShaderStats,
}

/// The renderer's end of the worker.
struct WorkerLink {
    jobs: std::sync::mpsc::Sender<Job>,
    done: std::sync::mpsc::Receiver<Done>,
    /// Set as this end goes: the worker takes no more jobs.
    stop: Arc<std::sync::atomic::AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

/// The worker is waited for as its end goes (the renderer dropped as the
/// window closes): the last of the GPU it holds is then let go before the
/// process ends. Left to end by itself, its device was destroyed while
/// the process was ending, after the Vulkan layers' and driver's own
/// state had gone, and the process crashed as it ended (a lone test's,
/// seen every run with the validation layer). It finishes the program it
/// is making, if any, and takes no other.
impl Drop for WorkerLink {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
        drop(std::mem::replace(&mut self.jobs, std::sync::mpsc::channel().0));
        drop(std::mem::replace(&mut self.done, std::sync::mpsc::channel().1));
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl std::fmt::Debug for WorkerLink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("WorkerLink")
    }
}

/// The worker's own: the GPU, and the programs it compiled (this era's).
struct Worker {
    gpu: Gpu,
    era: u64,
    /// By their text (a hash of it), stage and `NO_DISCARD`: two sources'
    /// copies of a program of one name are two.
    programs: HashMap<(u64, Stage, bool), Result<Arc<Program>, String>>,
    stats: ShaderStats,
}

impl Worker {
    /// Runs until the renderer's end is dropped: one thread for all the
    /// programs, glslang's compiler being the process's one.
    fn run(
        gpu: Gpu,
        jobs: std::sync::mpsc::Receiver<Job>,
        done: std::sync::mpsc::Sender<Done>,
        waker: Arc<std::sync::Mutex<Option<Waker>>>,
        stop: &std::sync::atomic::AtomicBool,
    ) {
        let stopped = || stop.load(std::sync::atomic::Ordering::SeqCst);
        let mut w = Worker { gpu, era: 0, programs: HashMap::new(), stats: ShaderStats::default() };
        while let Ok(job) = jobs.recv() {
            // (Held back, in a test: the programs pending as long as it
            // wants, or until the renderer goes.)
            while crate::guard::programs_held() && !stopped() {
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            if stopped() {
                break;
            }
            if job.era != w.era {
                w.era = job.era;
                w.programs.clear();
            }
            let t = std::time::Instant::now();
            w.stats = ShaderStats::default();
            let built = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| w.build(&job)))
                .unwrap_or_else(|_| Err("making its pipeline stopped".into()));
            w.stats.seconds = t.elapsed().as_secs_f64();
            if built.is_ok() {
                w.stats.pipelines = 1;
            } else {
                w.stats.failed = 1;
            }
            let reply =
                Done { era: job.era, key: job.key, quiet: job.quiet, built, stats: w.stats };
            if done.send(reply).is_err() {
                break;
            }
            if let Ok(waker) = waker.lock()
                && let Some(wake) = waker.as_ref()
            {
                (wake.0)();
            }
        }
    }

    /// A program, compiled once (and read from the cache where it is).
    fn program(
        &mut self,
        a: &Result<mg_shader::Assembled, String>,
        stage: Stage,
        no_discard: bool,
        cache: Option<&ProgramCache>,
    ) -> Result<Arc<Program>, String> {
        let key = (text_hash(a), stage, no_discard);
        let a = a.as_ref().map_err(Clone::clone)?;
        if let Some(p) = self.programs.get(&key) {
            return p.clone();
        }
        let p = match cache {
            Some(c) => c.compile(a).map(|(p, how)| {
                match how {
                    mg_shader::Cached::Hit => self.stats.cached += 1,
                    mg_shader::Cached::Miss => self.stats.compiled += 1,
                }
                p
            }),
            None => {
                self.stats.compiled += 1;
                mg_shader::compile_assembled(a)
            }
        }
        .map(Arc::new)
        .map_err(|e| e.to_string());
        self.programs.insert(key, p.clone());
        p
    }

    fn build(&mut self, job: &Job) -> Result<Built, String> {
        let key = &job.key.key;
        let w = self;
        let at = |name: &str, e: String| format!("{name}: {e}");
        let cache = job.cache.as_ref();
        let nd = key.no_discard;
        let mut vs =
            (*w.program(&job.vs, Stage::Vertex, nd, cache).map_err(|e| at(&key.vs, e))?).clone();
        let mut fs =
            (*w.program(&job.fs, Stage::Fragment, nd, cache).map_err(|e| at(&key.fs, e))?).clone();
        if key.skinned {
            vs.read_input_as_uint("vIndex").map_err(|e| at(&key.vs, e.to_string()))?;
        }
        fs.link_inputs(&vs.reflection.outputs).map_err(|e| at(&key.fs, e.to_string()))?;
        let keep = match key.pass {
            GamePass::Solid => Some(AlphaKeep::AtLeast(crate::renderer::SOLID_ALPHA)),
            GamePass::Fringe => Some(AlphaKeep::Below(crate::renderer::SOLID_ALPHA)),
            _ => None,
        };
        if let Some(keep) = keep {
            fs.keep_alpha(keep).map_err(|e| at(&key.fs, e.to_string()))?;
        }
        if key.pass == GamePass::Sky {
            vs.at_far_plane().map_err(|e| at(&key.vs, e.to_string()))?;
        }
        let particles = matches!(key.pass, GamePass::Particles(_));
        // The framebuffer's copies, where the fragment program reads them,
        // bound in group 1, with the bones (bound for the pipeline, not the
        // material); and `gl_FragCoord.y` counted from the bottom as OpenGL
        // counts it, the height the copies' (which have OpenGL's rows) or,
        // reading none, `screenParams'`.
        let fs_used = used(&fs);
        let reads_fb = fs.reflection.textures.iter().any(|t| {
            matches!(unit(&t.name), Unit::FbColor | Unit::FbDepth) && fs_used.contains(&t.binding)
        });
        fs.frag_coord_from_bottom(reads_fb).map_err(|e| at(&key.fs, e.to_string()))?;
        let wants_fb = reads_fb && !particles;
        vs.set_group(STAGE_GROUPS[0]).map_err(|e| at(&key.vs, e.to_string()))?;
        fs.set_group(STAGE_GROUPS[1]).map_err(|e| at(&key.fs, e.to_string()))?;
        // Each program's uniforms in parts: the draw's and the lights' are
        // elements of storage arrays (group 0, with the vertex program's
        // order of draws), the bones' in group 1, the frame's where its
        // stage's are.
        for (p, name) in [(&mut vs, &key.vs), (&mut fs, &key.fs)] {
            p.split_uniforms(part).map_err(|e| at(name, e.to_string()))?;
        }
        for (name, stage, binding) in STORAGE {
            let (p, pname) = if stage == 0 { (&mut vs, &key.vs) } else { (&mut fs, &key.fs) };
            p.place_named(name, DRAW_GROUP, binding).map_err(|e| at(pname, e.to_string()))?;
        }
        if reads_fb {
            for (i, name) in FB_NAMES.iter().enumerate() {
                let binding = FB_BINDING + 2 * i as u32;
                for (part, b) in [("image", binding), ("sampler", binding + 1)] {
                    fs.place_named(&format!("{name}_{part}"), BONES_GROUP, b)
                        .map_err(|e| at(&key.fs, e.to_string()))?;
                }
            }
            fs.reflection.textures.retain(|t| !FB_NAMES.contains(&t.name.as_str()));
        }
        // (A see-through mesh's soft part, drawn after the shadows, takes
        // them from their mask: one that reads the copies doesn't.)
        let shaded = key.pass == GamePass::Fringe && !reads_fb;
        if shaded {
            fs.darken_by_mask(BONES_GROUP, MASK_BINDING).map_err(|e| at(&key.fs, e.to_string()))?;
        }
        for (p, binding, name) in [(&mut vs, 0, &key.vs), (&mut fs, 1, &key.fs)] {
            if p.reflection.uniforms.iter().any(|b| b.part == Part::Bones) {
                p.place_block(Part::Bones, BONES_GROUP, binding)
                    .map_err(|e| at(name, e.to_string()))?;
            }
        }
        let timed = [&vs, &fs].iter().any(|p| {
            p.reads_uniform("worldtimerTimeOfDay") || p.reads_uniform("sceneCurrentFrame")
        });
        let stages = [
            StagePlan::new(&vs.reflection, &used(&vs), &vs.defaults).map_err(|e| at(&key.vs, e))?,
            StagePlan::new(&fs.reflection, &used(&fs), &fs.defaults).map_err(|e| at(&key.fs, e))?,
        ];
        let winds: Vec<String> = vs
            .reflection
            .uniforms
            .iter()
            .flat_map(|b| &b.members)
            .filter(|m| m.name.starts_with("windPointSource"))
            .map(|m| m.name.clone())
            .collect();
        // (An MTR's parameters are the draw's part, whose members are
        // those the program reads; the engine's own offsets, the frame's,
        // move nothing of a mesh's.)
        let offsets: Vec<String> = vs
            .reflection
            .uniforms
            .iter()
            .filter(|b| b.part == Part::Draw)
            .flat_map(|b| &b.members)
            .filter(|m| is_offset(&m.name) && matches!(self::key(&m.name), Key::Param(_)))
            .map(|m| m.name.clone())
            .collect();
        let moves = ["worldtimerTimeOfDay", "sceneCurrentFrame", "areaGlobalWind"]
            .iter()
            .copied()
            .chain(winds.iter().map(String::as_str))
            .any(|u| vs.reads_uniform(u))
            || !stages[0].textures.is_empty()
            || !offsets.is_empty();
        let visibility = [wgpu::ShaderStages::VERTEX, wgpu::ShaderStages::FRAGMENT];
        // (The same for every pipeline, its elements' sizes checked as it
        // draws: one group of the draws' values for all, bound once while
        // the pipelines change, as a group of a layout another's is not.)
        let storage: Vec<wgpu::BindGroupLayoutEntry> = STORAGE
            .iter()
            .map(|&(_, stage, binding)| wgpu::BindGroupLayoutEntry {
                binding,
                visibility: visibility[stage],
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            })
            .collect();
        let mut bones: Vec<wgpu::BindGroupLayoutEntry> = stages
            .iter()
            .zip(visibility)
            .filter_map(|(s, v)| s.bones.as_ref().map(|b| block_entry(b, v, true)))
            .collect();
        // (Group 1 holds bones and framebuffer copies so group 0 stays the same
        // for every pipeline.)
        if reads_fb {
            bones.extend(fb_layout_entries());
        }
        if shaded {
            bones.push(mask_layout_entry());
        }
        let group_layout = |label, entries: &[wgpu::BindGroupLayoutEntry]| {
            w.gpu.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some(label),
                entries,
            })
        };
        let layouts = [
            layout(&w.gpu, &stages[0], visibility[0]),
            layout(&w.gpu, &stages[1], visibility[1]),
            group_layout("game draws", &storage),
            group_layout("game bones", &bones),
        ];

        // Vertex buffers: the vertex, the skin's, the zeros.
        let (mut own, mut skin, mut zero) = (Vec::new(), Vec::new(), Vec::new());
        for input in &vs.reflection.inputs {
            let location = input.location;
            let attr = if particles {
                particle_attribute(&input.name)
            } else {
                attribute(&input.name, key.skinned, key.tangents)
            };
            match attr {
                Attr::Vertex(offset, format) => {
                    own.push(wgpu::VertexAttribute { format, offset, shader_location: location })
                }
                Attr::Skin(offset, format) => {
                    skin.push(wgpu::VertexAttribute { format, offset, shader_location: location })
                }
                Attr::Zero => {
                    let format = zero_format(input.ty).ok_or_else(|| {
                        format!("{}: input {} of {:?}", key.vs, input.name, input.ty)
                    })?;
                    let offset = 16 * zero.len() as u64;
                    if offset + 16 > ZERO_SIZE {
                        return Err(format!("{}: too many inputs", key.vs));
                    }
                    zero.push(wgpu::VertexAttribute { format, offset, shader_location: location });
                }
            }
        }
        let stride = if particles {
            std::mem::size_of::<crate::particles::ParticleVertex>()
        } else {
            std::mem::size_of::<Vertex>()
        };
        let mut buffers = vec![Some(wgpu::VertexBufferLayout {
            array_stride: stride as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &own,
        })];
        let skin_slot = key.skinned.then(|| {
            buffers.push(Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<SkinVertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &skin,
            }));
            buffers.len() as u32 - 1
        });
        let zero_slot = (!zero.is_empty()).then(|| {
            buffers.push(Some(wgpu::VertexBufferLayout {
                // (The same zeros for every instance.)
                array_stride: 0,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &zero,
            }));
            buffers.len() as u32 - 1
        });

        let gpu = &w.gpu;
        let device = &gpu.device;
        let modules = checked(gpu, || {
            let make = |label: &str, p: &Program| {
                device.create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some(label),
                    source: wgpu::ShaderSource::Naga(std::borrow::Cow::Owned(p.module.clone())),
                })
            };
            (make(&key.vs, &vs), make(&key.fs, &fs))
        })?;
        let entry = |p: &Program| p.module.entry_points.first().map(|e| e.name.clone());
        let (vs_entry, mut fs_entry) = (entry(&vs), entry(&fs));
        // (Made to fail, in a test: an entry point the module hasn't, which
        // wgpu refuses as it makes the pipeline.)
        if crate::guard::program_made_to_fail(&key.fs) {
            fs_entry = Some("made_to_fail".into());
        }
        // (A test's capture: the modules and layouts as they go to wgpu.)
        if let Some(c) = &job.capture
            && let Ok(mut c) = c.lock()
        {
            c.push(CapturedPipeline {
                label: format!("{}/{}", key.vs, key.fs),
                pass: format!("{:?}", key.pass),
                skinned: key.skinned,
                vs: vs.module.clone(),
                fs: fs.module.clone(),
                vs_entry: vs_entry.clone().unwrap_or_default(),
                fs_entry: fs_entry.clone().unwrap_or_default(),
                groups: vec![
                    storage,
                    bones.clone(),
                    layout_entries(&stages[0], visibility[0]),
                    layout_entries(&stages[1], visibility[1]),
                ],
            });
        }
        let pipeline = checked(gpu, || {
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("game"),
                bind_group_layouts: &[
                    Some(&layouts[2]),
                    Some(&layouts[3]),
                    Some(&layouts[0]),
                    Some(&layouts[1]),
                ],
                immediate_size: 0,
            });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(&format!("{}/{}", key.vs, key.fs)),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &modules.0,
                    entry_point: vs_entry.as_deref(),
                    compilation_options: Default::default(),
                    buffers: &buffers,
                },
                primitive: wgpu::PrimitiveState {
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: if key.twosided || key.pass.both_sides() {
                        None
                    } else {
                        Some(wgpu::Face::Back)
                    },
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: crate::DEPTH_FORMAT,
                    depth_write_enabled: Some(key.pass.depth_write()),
                    depth_compare: Some(key.pass.depth_compare()),
                    stencil: Default::default(),
                    bias: key.pass.depth_bias(),
                }),
                multisample: wgpu::MultisampleState { count: job.samples, ..Default::default() },
                fragment: Some(wgpu::FragmentState {
                    module: &modules.1,
                    entry_point: fs_entry.as_deref(),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: job.format,
                        blend: key.pass.blend(),
                        write_mask: key.pass.write_mask(),
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        })?;
        Ok(Built {
            pipeline,
            layouts,
            stages,
            skin_slot,
            zero_slot,
            timed,
            moves,
            offsets,
            reads_fb,
            wants_fb,
            shaded,
        })
    }
}

impl GamePipeline {
    /// How far its vertex program may move a mesh's vertices out of its
    /// box, in meters each way: `sway` (a sway's reach), and where it reads
    /// an offset ([`GamePipeline::offsets`]) the largest its MTR gives
    /// (`offset`: [`offset_of`] its parameters, worked out with the
    /// material), added.
    pub(crate) fn moved_by(&self, sway: f32, offset: f32) -> f32 {
        sway + if self.offsets.is_empty() { 0.0 } else { offset }
    }
}

/// The largest of an MTR's parameters `named` takes, in meters (a vector's
/// largest component), as an offset: 0 for none.
pub(crate) fn offset_of(params: &[(String, MtrParam)], named: impl Fn(&str) -> bool) -> f32 {
    params
        .iter()
        .filter(|(n, _)| named(n))
        .map(|(_, v)| match v {
            MtrParam::Float(f) => f.iter().fold(0.0f32, |a, x| a.max(x.abs())),
            MtrParam::Int(i) => i.unsigned_abs() as f32,
        })
        .fold(0.0f32, f32::max)
}

/// Whether an MTR's parameter is named as an offset (`…Offset…`): a
/// distance a program may move the mesh by ([`GamePipeline::offsets`]);
/// not the engine's parallax depth (`DisplacementOffset`), which moves
/// none.
pub(crate) fn is_offset(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.contains("offset") && !name.starts_with("displacement")
}

impl GameShaders {
    pub(crate) fn new(gpu: &Gpu) -> GameShaders {
        let zero = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("game zeros"),
            size: ZERO_SIZE,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        gpu.queue.write_buffer(&zero, 0, &[0; ZERO_SIZE as usize]);
        let limits = gpu.device.limits();
        let limit = limits.max_storage_buffer_binding_size.min(limits.max_buffer_size);
        let value_limit = 1 << limit.max(1).ilog2();
        GameShaders {
            // Keyholing and `NO_DISCARD` belong to the pipeline.
            preamble: Preamble { keyholing: false, ..Preamble::default() },
            pipelines: HashMap::new(),
            pending: std::collections::HashSet::new(),
            by_source: HashMap::new(),
            worker: None,
            era: 0,
            cache: None,
            capture: None,
            waker: Arc::new(std::sync::Mutex::new(None)),
            stats: ShaderStats::default(),
            failures: Vec::new(),
            zero,
            bones: Blocks::new(gpu, "game bones"),
            zero_bones: 0,
            shared_bones: Fast::default(),
            bone_slices: 0,
            regions: Vec::new(),
            value_bytes: 0,
            value_limit,
            storage_limited: false,
            value_ids: HashMap::new(),
            light_places: Vec::new(),
            templates: Fast::default(),
            set_on: HashMap::new(),
            data: storage_buffer(gpu, "game draws' values", value_limit.min(1 << 16)),
            order: Vec::new(),
            order_buffer: storage_buffer(gpu, "game draws' order", 1 << 12),
            lights: Vec::new(),
            light_table: storage_buffer(gpu, "game draws' lights", 1 << 12),
            frames: Blocks::new(gpu, "game frame blocks"),
            filled: Vec::new(),
            filled_base: 0,
            frame: 0,
            written: Vec::new(),
            storage_gen: 0,
            bones_gen: 0,
            frames_gen: 0,
            groups: Fast::default(),
            stage0_groups: Fast::default(),
            draw_groups: Fast::default(),
            storage_group: None,
            fb_groups: Fast::default(),
            group1s: Fast::default(),
            fb: None,
            mask: None,
            nearest: gpu.device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("framebuffer depth"),
                ..Default::default()
            }),
            align: gpu.device.limits().min_uniform_buffer_offset_alignment.max(16),
            next_id: 0,
            next_values_id: 0,
        }
    }

    /// Forgets the programs (the resources changed: a hak's include).
    pub(crate) fn clear(&mut self) {
        self.era += 1;
        self.pending.clear();
        self.pipelines.clear();
        self.by_source.clear();
        self.groups.clear();
        self.stage0_groups.clear();
        self.draw_groups.clear();
        self.fb_groups.clear();
        self.group1s.clear();
        self.regions.clear();
        self.light_places.clear();
        self.templates.clear();
        self.value_ids.clear();
        self.next_values_id = 0;
        self.filled.clear();
        self.filled_base = self.next_id;
        self.frames.clear();
        self.zero_bones = 0;
        self.failures.clear();
    }

    /// Forgets the bind groups and templates of the renderer materials whose
    /// slot indices are in `gone`.
    pub(crate) fn forget_materials_in(&mut self, gone: &std::collections::HashSet<u32>) {
        if gone.is_empty() {
            return;
        }
        self.groups.retain(|&(_, m), _| !gone.contains(&m));
        self.templates.retain(|key, _| !gone.contains(&key.material));
    }

    /// Drop only the templates whose instance values are no longer drawn.
    pub(crate) fn retain_values(&mut self, live: impl Fn(u32) -> bool) {
        self.templates.retain(|key, _| key.values == 0 || live(key.values));
    }

    /// Forgets the bind groups that hold the materials' textures and
    /// samplers (the samplers changed: the anisotropy), made again as
    /// their draws are prepared. The pipelines and templates are kept.
    pub(crate) fn forget_material_groups(&mut self) {
        self.groups.clear();
        self.stage0_groups.clear();
    }

    /// The preamble's `SHADER_QUALITY_MODE` from now on
    /// ([`crate::ShaderQuality`]). A change forgets which pipeline each
    /// source's pairs were assembled to, so that they are assembled again
    /// with it (and made, where no pipeline has that text yet), and the
    /// material groups of the pipelines drawn before. The pipelines made
    /// are kept by their programs' text: a change back finds them.
    pub(crate) fn set_quality(&mut self, quality: u8) {
        if self.preamble.quality == quality {
            return;
        }
        self.preamble.quality = quality;
        self.by_source.clear();
        self.forget_material_groups();
    }

    pub(crate) fn set_lighting(&mut self, lighting: crate::Lighting) {
        self.preamble.max_lights = lighting.max_lights as u32;
        self.preamble.gamma_correction = lighting.enhanced;
        self.preamble.fragment_lighting = lighting.enhanced;
    }

    pub(crate) fn light_variant(&self) -> LightVariant {
        LightVariant(self.preamble.max_lights, self.preamble.gamma_correction)
    }

    pub(crate) fn fail(&mut self, what: &str, why: String) {
        if !self.failures.iter().any(|(w, _)| w == what) {
            // (A warning: in the debug log, where Windows has no console.)
            log::warn!("the game's shader {what} is drawn with Moonglow's own instead: {why}");
            self.failures.push((what.to_string(), why));
        }
    }

    /// The pipeline for a program pair, made on first use by the worker
    /// (`wait`: waited for, as a picture drawn once needs it; else the
    /// draw is Moonglow's own until it is ready); [`Ready::No`], reported
    /// once, where a program doesn't compile or the pair can't be drawn.
    pub(crate) fn pipeline(
        &mut self,
        gpu: &Gpu,
        assets: &dyn crate::Assets,
        key: &PipelineKey,
        format: wgpu::TextureFormat,
        samples: u32,
        wait: bool,
    ) -> Ready {
        let ready = |p: &Option<Arc<GamePipeline>>| p.clone().map_or(Ready::No, Ready::Yes);
        let source = (assets.source().map_or(0, mg_resman::Identity::id), self.light_variant());
        // (Assembled before for this source: made, or being made; one
        // asked for ahead and dropped, failing, is asked for again.)
        if let Some(made) = self.by_source.get(&source).and_then(|m| m.get(key)) {
            if let Some(p) = self.pipelines.get(made) {
                return ready(p);
            }
            if self.pending.contains(made) {
                if !wait {
                    return Ready::Pending;
                }
                let made = made.clone();
                return self.wait_for(&made);
            }
        }
        let [vs, fs] = key.assemble(assets, &self.preamble);
        let made = Made::of(key, &vs, &fs);
        self.by_source.entry(source).or_default().insert(key.clone(), made.clone());
        if let Some(p) = self.pipelines.get(&made) {
            return ready(p);
        }
        if !self.pending.contains(&made) {
            let job = Job {
                era: self.era,
                key: made.clone(),
                quiet: false,
                vs,
                fs,
                format,
                samples,
                cache: self.cache.clone(),
                capture: self.capture.clone(),
            };
            if !self.send(gpu, job) {
                return Ready::No;
            }
        }
        if wait { self.wait_for(&made) } else { Ready::Pending }
    }

    /// Waits for the worker to make `made`'s pipeline.
    fn wait_for(&mut self, made: &Made) -> Ready {
        while self.pending.contains(made) {
            let Some(done) = self.worker.as_ref().and_then(|w| w.done.recv().ok()) else {
                self.worker = None;
                self.pending.clear();
                let key = &made.key;
                self.fail(&format!("{}/{}", key.vs, key.fs), "the compiling thread stopped".into());
                self.pipelines.insert(made.clone(), None);
                return Ready::No;
            };
            self.finish(done);
        }
        self.pipelines.get(made).and_then(Clone::clone).map_or(Ready::No, Ready::Yes)
    }

    /// Lets go of what was kept of `source`'s programs (the source let go
    /// of): what its keys were assembled to, and the pipelines no other
    /// source's keys are.
    pub(crate) fn forget_source(&mut self, source: u64) {
        let before = self.by_source.len();
        self.by_source.retain(|&(id, _), _| id != source);
        if self.by_source.len() == before {
            return;
        }
        let used: std::collections::HashSet<&Made> =
            self.by_source.values().flat_map(HashMap::values).collect();
        let gone: Vec<Made> =
            self.pipelines.keys().filter(|m| !used.contains(m)).cloned().collect();
        for m in gone {
            self.pipelines.remove(&m);
        }
    }

    /// Gives the worker `job` (started the first time): whether it took it.
    /// A pipeline that can't be asked for is reported (unless the job is
    /// quiet) and, but for a quiet one, kept as one that can't be made.
    fn send(&mut self, gpu: &Gpu, job: Job) -> bool {
        let (made, quiet) = (job.key.clone(), job.quiet);
        let failed = |s: &mut Self, why: &str| {
            if !quiet {
                s.fail(&format!("{}/{}", made.key.vs, made.key.fs), why.into());
                s.pipelines.insert(made.clone(), None);
            }
            false
        };
        if self.worker.is_none() {
            let (jobs, inbox) = std::sync::mpsc::channel();
            let (outbox, done) = std::sync::mpsc::channel();
            let (gpu, waker) = (gpu.clone(), self.waker.clone());
            let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let stopping = stop.clone();
            let started = std::thread::Builder::new()
                .name("moonglow shaders".into())
                .spawn(move || Worker::run(gpu, inbox, outbox, waker, &stopping));
            let Ok(thread) = started else {
                return failed(self, "no thread to compile in");
            };
            self.worker = Some(WorkerLink { jobs, done, stop, thread: Some(thread) });
        }
        let sent = self.worker.as_ref().is_some_and(|w| w.jobs.send(job).is_ok());
        if !sent {
            self.worker = None;
            return failed(self, "the compiling thread stopped");
        }
        self.pending.insert(made);
        true
    }

    /// Asks the worker for `key`'s pipeline ahead of any draw (one a
    /// module's areas drew with in an earlier session), unless it is made
    /// or asked for already: whether it was asked for. Quietly: a pair
    /// whose programs the resources haven't (a hak taken away since) is
    /// not asked for, and one that fails isn't reported nor kept (a draw
    /// that needs it asks again).
    pub(crate) fn prepare_pipeline(
        &mut self,
        gpu: &Gpu,
        assets: &dyn crate::Assets,
        key: &PipelineKey,
        format: wgpu::TextureFormat,
        samples: u32,
    ) -> bool {
        let [vs, fs] = key.assemble(assets, &self.preamble);
        if vs.is_err() || fs.is_err() {
            return false;
        }
        let made = Made::of(key, &vs, &fs);
        // (Kept as the source's: what it asks for ahead stays while it does.)
        let source = (assets.source().map_or(0, mg_resman::Identity::id), self.light_variant());
        self.by_source.entry(source).or_default().insert(key.clone(), made.clone());
        if self.pipelines.contains_key(&made) || self.pending.contains(&made) {
            return false;
        }
        let job = Job {
            era: self.era,
            key: made,
            quiet: true,
            vs,
            fs,
            format,
            samples,
            cache: self.cache.clone(),
            capture: self.capture.clone(),
        };
        self.send(gpu, job)
    }

    /// The pipelines made after `mark` ([`GamePrograms::mark`]; 0: all
    /// there are), as their keys, the earliest made first.
    pub(crate) fn made_after(&self, mark: u32) -> Vec<&PipelineKey> {
        let mut made: Vec<(u32, &PipelineKey)> = (self.pipelines.iter())
            .filter_map(|(m, p)| Some((p.as_ref()?.id, &m.key)))
            .filter(|(id, _)| *id > mark)
            .collect();
        made.sort_unstable_by_key(|(id, _)| *id);
        // (A key made from two sources' texts: once, the first.)
        let mut seen = std::collections::HashSet::new();
        made.into_iter().map(|(_, k)| k).filter(|k| seen.insert(*k)).collect()
    }

    /// The newest pipeline's number ([`GamePipeline::id`]: given once,
    /// never again, also across [`GamePrograms::clear`]): those made
    /// later have a greater one.
    pub(crate) fn mark(&self) -> u32 {
        self.next_id
    }

    /// Takes what the worker has made since: whether anything.
    pub(crate) fn poll(&mut self) -> bool {
        let mut any = false;
        while let Some(done) = self.worker.as_ref().and_then(|w| w.done.try_recv().ok()) {
            any |= self.finish(done);
        }
        any
    }

    /// Waits for the worker to make every pipeline asked of it.
    pub(crate) fn finish_all(&mut self) {
        while !self.pending.is_empty() {
            let Some(done) = self.worker.as_ref().and_then(|w| w.done.recv().ok()) else {
                self.pending.clear();
                return;
            };
            self.finish(done);
        }
    }

    /// Whether pipelines are being made.
    pub(crate) fn busy(&self) -> usize {
        self.pending.len()
    }

    /// A pipeline the worker made, given its places in the buffers.
    fn finish(&mut self, done: Done) -> bool {
        if done.era != self.era {
            return false;
        }
        self.pending.remove(&done.key);
        let s = &mut self.stats;
        s.compiled += done.stats.compiled;
        s.cached += done.stats.cached;
        s.pipelines += done.stats.pipelines;
        s.failed += done.stats.failed;
        s.seconds += done.stats.seconds;
        let key = done.key;
        // (One asked for ahead that failed: neither reported nor kept.)
        if done.quiet && done.built.is_err() {
            return false;
        }
        let p = match done.built {
            Ok(b) => {
                // Its frame blocks' places, for good; and room for the
                // bones of a draw without.
                let mut frame_at = [None; 2];
                for (s, at) in b.stages.iter().zip(&mut frame_at) {
                    if let Some(block) = &s.frame {
                        *at = Some(self.frames.take(block.plan.size, self.align));
                    }
                    if let Some(block) = &s.bones {
                        self.zero_bones = self.zero_bones.max(block.plan.size);
                    }
                }
                self.next_id += 1;
                let declared = b
                    .stages
                    .iter()
                    .filter_map(|s| s.draw.as_ref())
                    .any(|p| p.material.iter().any(|(_, k)| matches!(k, Key::ParamOr(..))))
                    .then(|| (key.key.vs.to_ascii_lowercase(), key.key.fs.to_ascii_lowercase()));
                let value_ids = &mut self.value_ids;
                let next_values_id = &mut self.next_values_id;
                let values = *value_ids
                    .entry(ValuesKey {
                        vs: key.vs,
                        fs: key.fs,
                        no_discard: key.key.no_discard,
                        skinned: key.key.skinned,
                        declared: declared.clone(),
                    })
                    .or_insert_with(|| {
                        *next_values_id += 1;
                        *next_values_id
                    });
                let max_draw_bytes = b
                    .stages
                    .iter()
                    .flat_map(|s| s.draw.iter().chain(&s.lights))
                    .map(|p| 2 * u64::from(p.size.max(16)))
                    .sum();
                Some(Arc::new(GamePipeline {
                    max_draw_bytes,
                    id: self.next_id,
                    content: key.key.content(),
                    values,
                    declared,
                    pipeline: b.pipeline,
                    layouts: b.layouts,
                    stages: b.stages,
                    frame_at,
                    skin_slot: b.skin_slot,
                    zero_slot: b.zero_slot,
                    timed: b.timed,
                    moves: b.moves,
                    offsets: b.offsets,
                    reads_fb: b.reads_fb,
                    wants_fb: b.wants_fb,
                    shaded: b.shaded,
                }))
            }
            Err(why) => {
                self.fail(&format!("{}/{}", key.key.vs, key.key.fs), why);
                None
            }
        };
        self.pipelines.insert(key, p);
        true
    }

    /// Starts a frame's blocks, with the frame's lights.
    pub(crate) fn begin(&mut self, lights: &[[[f32; 4]; 2]]) {
        self.value_bytes = 0;
        self.storage_limited = false;
        self.lights.clear();
        self.lights.push([[0.0; 4]; 2]);
        self.lights.extend_from_slice(lights);
        self.frame += 1;
        self.written.clear();
        self.bones.clear();
        self.shared_bones.clear();
        self.bone_slices = 0;
        let zeros = self.zero_bones;
        self.bones.take(zeros, self.align);
        for r in self.regions.iter_mut().flatten() {
            r.bytes.clear();
        }
        for p in self.light_places.iter_mut().flatten() {
            p.clear();
        }
        self.order.clear();
    }

    /// Notes the parameters a material's MTR sets on its custom pair
    /// (`pair`, the programs' names): a uniform they declare with a value
    /// is zero from then on where an MTR doesn't set it ([`Self::set_on`]).
    /// A name new to the pair makes the materials' values again.
    pub(crate) fn note_set(&mut self, pair: &(String, String), params: &[(String, MtrParam)]) {
        let names = self.set_on.entry(pair.clone()).or_default();
        let mut fresh = false;
        for (n, _) in params {
            if !names.iter().any(|k| k.eq_ignore_ascii_case(n)) {
                names.push(n.clone());
                fresh = true;
            }
        }
        if fresh {
            self.templates.clear();
        }
    }

    /// Large legacy light arrays can fit one draw easily and run
    /// out of room in a crowded frame with many different light sets.
    /// Leave further draws to the built-in shader with its compact list.
    pub(crate) fn fits(&mut self, pipeline: &GamePipeline) -> bool {
        if self.value_bytes + pipeline.max_draw_bytes <= self.value_limit {
            return true;
        }
        self.storage_limited = true;
        static NOTICE: std::sync::Once = std::sync::Once::new();
        NOTICE.call_once(|| {
            log::warn!("GPU storage limit reached. Some draws use Moonglow's shader.");
        });
        false
    }

    /// Writes a draw's values (and its pipeline's frame blocks, the first
    /// time the frame draws with it); the draw to make of it.
    pub(crate) fn push<'a>(
        &mut self,
        pipeline: Arc<GamePipeline>,
        material: u32,
        geometry: Geometry<'a>,
        dynamic: Option<(u64, u64)>,
        f: &FrameValues,
        d: &DrawValues<'_>,
    ) -> GameDraw<'a> {
        self.fill_frame(&pipeline, f);
        let id = pipeline.values;
        let at = id as usize;
        if self.regions.len() <= at {
            self.regions.resize_with(at + 1, Default::default);
            self.light_places.resize_with(at + 1, Default::default);
        }
        let mut places = [0u32; 4];
        let set = pipeline
            .declared
            .as_ref()
            .and_then(|k| self.set_on.get(k))
            .map_or(&[][..], Vec::as_slice);
        for (stage, plan) in pipeline.stages.iter().enumerate() {
            if let Some(p) = &plan.draw {
                let r = &mut self.regions[at][stage];
                self.value_bytes += r.extend_by(p.size);
                let (at, out) = if p.material.is_empty() {
                    // Transforms and other per-draw fields alone.
                    r.take()
                } else {
                    let key = TemplateKey::new(id, stage, p, d);
                    let template = self.templates.entry(key).or_insert_with(|| {
                        let mut t = vec![0; p.size as usize];
                        fill_members(&p.material, set, f, d, &mut t);
                        t
                    });
                    r.push_template(template)
                };
                fill_own(&p.own, f, d, out);
                places[stage] = at;
            }
            if let Some(p) = &plan.lights {
                // (Draws the same lights reach share their values.)
                let set = d.lights.wrapping_add(1) as usize;
                let known = &mut self.light_places[at][stage];
                places[LIGHTS_REGION + stage] = match known.get(set) {
                    Some(&place) if place != u32::MAX => place,
                    _ => {
                        let r = &mut self.regions[at][LIGHTS_REGION + stage];
                        self.value_bytes += r.extend_by(p.size);
                        let (place, out) = r.take();
                        fill(p, f, d, out);
                        if known.len() <= set {
                            known.resize(set + 1, u32::MAX);
                        }
                        known[set] = place;
                        place
                    }
                };
            }
        }
        // (A slice of the mesh's bones alone, bound as long as the block:
        // its vertices name none past them. Draws of one pose and mesh
        // share one.)
        let bones = std::array::from_fn(|s| {
            pipeline.stages[s].bones.as_ref().filter(|_| !d.bones.is_empty()).map(|b| {
                let filled = b.plan.bones_filled(d.bones.len());
                let key = d.skin.filter(|_| filled.is_some()).map(|(p, m)| (p, m, b.plan.size));
                if let Some(&at) = key.as_ref().and_then(|k| self.shared_bones.get(k)) {
                    return at;
                }
                let size = filled.unwrap_or(b.plan.size);
                let at = self.bones.take_bound(size, b.plan.size, self.align);
                let end = (at + size) as usize;
                fill(&b.plan, f, d, &mut self.bones.bytes[at as usize..end]);
                self.bone_slices += 1;
                if let Some(k) = key {
                    self.shared_bones.insert(k, at);
                }
                at
            })
        });
        GameDraw {
            pipeline,
            material,
            geometry,
            dynamic,
            places,
            bones,
            instance: 0,
            selected: false,
            late: false,
            receives: false,
            shaded: false,
        }
    }

    /// The same draw through another pipeline of the same programs (a
    /// see-through mesh's other part): the same values.
    pub(crate) fn again<'a>(
        &mut self,
        draw: &GameDraw<'a>,
        pipeline: Arc<GamePipeline>,
        f: &FrameValues,
    ) -> GameDraw<'a> {
        self.fill_frame(&pipeline, f);
        GameDraw { pipeline, ..*draw }
    }

    /// Writes a pipeline's frame blocks, the first time the frame draws
    /// with it.
    fn fill_frame(&mut self, pipeline: &GamePipeline, f: &FrameValues) {
        let id = pipeline.id.saturating_sub(self.filled_base) as usize;
        if self.filled.len() <= id {
            self.filled.resize(id + 1, 0);
        }
        if std::mem::replace(&mut self.filled[id], self.frame) == self.frame {
            return;
        }
        let none = DrawValues::default();
        for (stage, at) in pipeline.stages.iter().zip(pipeline.frame_at) {
            let (Some(b), Some(at)) = (&stage.frame, at) else { continue };
            let size = b.plan.size;
            if let Some(out) = self.frames.bytes.get_mut(at as usize..(at + size) as usize) {
                out.fill(0);
                fill(&b.plan, f, &none, out);
                self.written.push((at, size));
            }
        }
    }

    /// Uploads the frame's values: each pipeline's in a region of the
    /// values' buffer at a multiple of its elements' size (so that an
    /// element's place in the whole buffer is a whole number), and the
    /// order of draws, each draw given its instance: the solid ones as
    /// they will be drawn, then the see-through ones.
    pub(crate) fn upload<'a>(
        &mut self,
        gpu: &Gpu,
        solid: &mut [GameDraw<'a>],
        blended: &mut [GameDraw<'a>],
    ) {
        let mut end = 0u64;
        for r in self.regions.iter_mut().flatten().filter(|r| !r.bytes.is_empty()) {
            let stride = u64::from(r.stride.max(16));
            let at = end.div_ceil(stride) * stride;
            r.base = (at / stride) as u32;
            end = at + r.bytes.len() as u64;
        }
        debug_assert!(end <= self.value_bytes && self.value_bytes <= self.value_limit);
        if self.data.size() < end.max(16) {
            self.data = storage_buffer(gpu, "game draws' values", end.next_power_of_two());
            self.storage_gen += 1;
            self.storage_group = None;
        }
        // (The regions written in one staging buffer, not one each: a
        // dense area has dozens, and each write makes its own. The gaps
        // between them no draw reads.)
        if let Some(mut view) = wgpu::BufferSize::new(end)
            .and_then(|size| gpu.queue.write_buffer_with(&self.data, 0, size))
        {
            for r in self.regions.iter().flatten().filter(|r| !r.bytes.is_empty()) {
                let at = (u64::from(r.base) * u64::from(r.stride.max(16))) as usize;
                view.slice(at..at + r.bytes.len()).copy_from_slice(&r.bytes);
            }
        }
        for d in solid.iter_mut().chain(blended.iter_mut()) {
            d.instance = self.order.len() as u32;
            // (A region with nothing written this frame: its base is
            // stale, and no draw's place is in it.)
            let base =
                |k: usize| self.regions.get(d.pipeline.values as usize).map_or(0, |r| r[k].base);
            self.order.push(std::array::from_fn(|k| base(k) + d.places[k]));
        }
        let table: &[u8] = bytemuck::cast_slice(&self.lights);
        if self.light_table.size() < table.len() as u64 {
            let size = (table.len() as u64).next_power_of_two();
            self.light_table = storage_buffer(gpu, "game draws' lights", size);
            self.storage_gen += 1;
            self.storage_group = None;
        }
        gpu.queue.write_buffer(&self.light_table, 0, table);
        let order: &[u8] = bytemuck::cast_slice(&self.order);
        if self.order_buffer.size() < order.len() as u64 {
            let size = (order.len() as u64).next_power_of_two();
            self.order_buffer = storage_buffer(gpu, "game draws' order", size);
            self.storage_gen += 1;
            self.storage_group = None;
        }
        if !order.is_empty() {
            gpu.queue.write_buffer(&self.order_buffer, 0, order);
        }
        if self.bones.fit(gpu) {
            self.bones_gen += 1;
            self.fb_groups.clear();
            self.group1s.clear();
        }
        if self.frames.fit(gpu) {
            self.frames_gen += 1;
            self.groups.clear();
            self.stage0_groups.clear();
            // (Made anew: every place written again.)
            self.written = vec![(0, self.frames.bytes.len() as u32)];
        }
        if !self.bones.bytes.is_empty() {
            gpu.queue.write_buffer(&self.bones.buffer, 0, &self.bones.bytes);
        }
        // (The frame blocks written this frame in one write, from the
        // first to the last: those between are as the buffer holds them.)
        let first = self.written.iter().map(|&(at, _)| at).min();
        let last = self.written.iter().map(|&(at, size)| at + size).max();
        if let (Some(first), Some(last)) = (first, last) {
            let bytes = &self.frames.bytes[first as usize..last as usize];
            gpu.queue.write_buffer(&self.frames.buffer, u64::from(first), bytes);
        }
    }

    /// Whether the bind groups `draw` needs are made ([`GameShaders::prepare`]).
    pub(crate) fn prepared(&self, draw: &GameDraw<'_>) -> bool {
        self.draw_groups
            .get(&draw.pipeline.id)
            .is_some_and(|&(sg, bg, _)| sg == self.storage_gen && bg == self.bones_gen)
            && self.groups.contains_key(&(draw.pipeline.id, draw.material))
            && (!draw.pipeline.stages[0].textures.is_empty()
                || self.stage0_groups.contains_key(&draw.pipeline.id))
            && self.frame_key(&draw.pipeline).is_none_or(|k| {
                self.fb_groups.get(&draw.pipeline.id).is_some_and(|(of, _)| *of == k)
            })
    }

    /// The slices of bones this frame wrote, and the bytes of them (the
    /// zeros of the draws without among them).
    pub(crate) fn bones_written(&self) -> (usize, usize) {
        (self.bone_slices, self.bones.bytes.len())
    }

    /// The framebuffer's copies this frame's draws read (`None`: white).
    pub(crate) fn set_framebuffer(&mut self, fb: Option<FbViews>) {
        self.fb = fb;
    }

    /// The shadows' mask this frame's soft parts read (`None`: white).
    pub(crate) fn set_mask(&mut self, mask: Option<MaskView>) {
        self.mask = mask;
    }

    /// Lets go of the mask numbered `id` (made again at another size):
    /// the pipelines' groups made with it.
    pub(crate) fn forget_mask(&mut self, id: u64) {
        if self.mask.as_ref().is_some_and(|m| m.id == id) {
            self.mask = None;
        }
        self.fb_groups.retain(|_, ((_, mask, _), _)| *mask != id);
        self.group1s.retain(|(.., frame), _| frame.is_none_or(|(_, mask, _)| mask != id));
    }

    /// Lets go of the copies numbered `id` (their target is let go of):
    /// this frame's, and the pipelines' groups made with them or with the
    /// shadows' mask of their view, which held them on the GPU.
    pub(crate) fn forget_framebuffer(&mut self, id: u64) {
        if self.fb.as_ref().is_some_and(|fb| fb.id == id) {
            self.fb = None;
        }
        if self.mask.as_ref().is_some_and(|m| m.of == Some(id)) {
            self.mask = None;
        }
        self.fb_groups.retain(|_, ((fb, _, of), _)| *fb != id && *of != Some(id));
        self.group1s
            .retain(|(.., frame), _| frame.is_none_or(|(fb, _, of)| fb != id && of != Some(id)));
    }

    /// Whether anything holds the copies numbered `id`, or their view's
    /// mask.
    pub(crate) fn holds_framebuffer(&self, id: u64) -> bool {
        self.fb.as_ref().is_some_and(|fb| fb.id == id)
            || self.mask.as_ref().is_some_and(|m| m.of == Some(id))
            || self.fb_groups.values().any(|((fb, _, of), _)| *fb == id || *of == Some(id))
            || self
                .group1s
                .keys()
                .any(|(.., f)| f.is_some_and(|(fb, _, of)| fb == id || of == Some(id)))
    }

    /// What a pipeline's group 1 made for this frame binds, where it
    /// binds anything of the frame's: the copies it reads, the mask it is
    /// darkened by (`None`: its own group 1, white for both, serves).
    fn frame_key(&self, p: &GamePipeline) -> Option<FrameKey> {
        let fb = self.fb.as_ref().filter(|_| p.reads_fb).map(|fb| fb.id);
        let mask = self.mask.as_ref().filter(|_| p.shaded);
        (fb.is_some() || mask.is_some())
            .then(|| (fb.unwrap_or(0), mask.map_or(0, |m| m.id), mask.and_then(|m| m.of)))
    }

    /// A pipeline's group 1 with this frame's copies and mask, where it is
    /// made.
    fn fb_group(&self, p: &GamePipeline) -> Option<&wgpu::BindGroup> {
        let key = self.frame_key(p)?;
        self.fb_groups.get(&p.id).filter(|(of, _)| *of == key).map(|(_, g)| g)
    }

    /// The group 1 a draw binds: its pipeline's own (the bones; white for
    /// the copies and the mask), or with this frame's framebuffer copies
    /// and, for a draw the shadows are laid on, their mask.
    fn bones_group<'a>(
        &'a self,
        d: &GameDraw<'_>,
        own: &'a [wgpu::BindGroup; 2],
    ) -> &'a wgpu::BindGroup {
        let frame = d.pipeline.reads_fb || d.pipeline.shaded && d.shaded;
        let fb = if frame { self.fb_group(&d.pipeline) } else { None };
        fb.unwrap_or(&own[1])
    }

    /// Makes the bind groups a draw needs, where they aren't made yet.
    pub(crate) fn prepare(&mut self, gpu: &Gpu, draw: &GameDraw<'_>, views: &MaterialViews<'_>) {
        let p = &draw.pipeline;
        // (The copies, with the bones in group 1: white in the pipeline's
        // own group 1, this frame's in one made for them.)
        let fb_entries = |color, depth| -> [wgpu::BindGroupEntry; 4] {
            [
                wgpu::BindGroupEntry {
                    binding: FB_BINDING,
                    resource: wgpu::BindingResource::TextureView(color),
                },
                wgpu::BindGroupEntry {
                    binding: FB_BINDING + 1,
                    resource: wgpu::BindingResource::Sampler(views.env_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: FB_BINDING + 2,
                    resource: wgpu::BindingResource::TextureView(depth),
                },
                wgpu::BindGroupEntry {
                    binding: FB_BINDING + 3,
                    resource: wgpu::BindingResource::Sampler(&self.nearest),
                },
            ]
        };
        let mask_entry = |view| wgpu::BindGroupEntry {
            binding: MASK_BINDING,
            resource: wgpu::BindingResource::TextureView(view),
        };
        let frame_key = self.frame_key(p);
        let need_fb =
            frame_key.is_some_and(|k| self.fb_groups.get(&p.id).is_none_or(|(of, _)| *of != k));
        let (prev_sg, prev_bg) =
            self.draw_groups.get(&p.id).map_or((None, None), |(sg, bg, _)| (Some(*sg), Some(*bg)));
        let need_storage = prev_sg != Some(self.storage_gen);
        let need_bones = prev_bg != Some(self.bones_gen);
        if need_fb || need_storage || need_bones {
            let make_bones = || -> Vec<wgpu::BindGroupEntry> {
                p.stages
                    .iter()
                    .filter_map(|s| s.bones.as_ref())
                    .map(|b| wgpu::BindGroupEntry {
                        binding: b.binding,
                        resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                            buffer: &self.bones.buffer,
                            offset: 0,
                            size: wgpu::BufferSize::new(u64::from(b.plan.size)),
                        }),
                    })
                    .collect()
            };
            if need_fb && let Some(key) = frame_key {
                let mut entries = make_bones();
                if p.reads_fb {
                    entries.extend(match &self.fb {
                        Some(fb) => fb_entries(&fb.color, &fb.depth),
                        None => fb_entries(views.white, views.white),
                    });
                }
                if p.shaded {
                    entries.push(mask_entry(self.mask.as_ref().map_or(views.white, |m| &m.view)));
                }
                let group = self
                    .group1s
                    .entry(group1_key(p, Some(key)))
                    .or_insert_with(|| {
                        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                            label: Some("game bones, framebuffer"),
                            layout: &p.layouts[3],
                            entries: &entries,
                        })
                    })
                    .clone();
                self.fb_groups.insert(p.id, (key, group));
            }
            if need_storage || need_bones {
                let storage = if need_storage {
                    self.storage_group
                        .get_or_insert_with(|| {
                            let entries: Vec<wgpu::BindGroupEntry> = STORAGE
                                .iter()
                                .map(|&(name, _, binding)| wgpu::BindGroupEntry {
                                    binding,
                                    resource: match name {
                                        n if n == mg_shader::ORDER => {
                                            self.order_buffer.as_entire_binding()
                                        }
                                        n if n == mg_shader::LIGHT_TABLE => {
                                            self.light_table.as_entire_binding()
                                        }
                                        _ => self.data.as_entire_binding(),
                                    },
                                })
                                .collect();
                            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                                label: Some("game draws"),
                                layout: &p.layouts[2],
                                entries: &entries,
                            })
                        })
                        .clone()
                } else {
                    self.draw_groups[&p.id].2[0].clone()
                };
                let bones_group = if need_bones {
                    let mut entries = make_bones();
                    if p.reads_fb {
                        entries.extend(fb_entries(views.white, views.white));
                    }
                    if p.shaded {
                        entries.push(mask_entry(views.white));
                    }
                    self.group1s
                        .entry(group1_key(p, None))
                        .or_insert_with(|| {
                            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                                label: Some("game bones"),
                                layout: &p.layouts[3],
                                entries: &entries,
                            })
                        })
                        .clone()
                } else {
                    self.draw_groups[&p.id].2[1].clone()
                };
                self.draw_groups
                    .insert(p.id, (self.storage_gen, self.bones_gen, [storage, bones_group]));
            }
        }
        let stage_group = |i: usize| {
            let stage = &p.stages[i];
            let mut entries = Vec::new();
            if let (Some(b), Some(at)) = (&stage.frame, p.frame_at[i]) {
                entries.push(wgpu::BindGroupEntry {
                    binding: b.binding,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &self.frames.buffer,
                        offset: u64::from(at),
                        size: wgpu::BufferSize::new(u64::from(b.plan.size)),
                    }),
                });
            }
            for (t, unit) in &stage.textures {
                let cube = t.dim == naga::ImageDimension::Cube;
                let (view, sampler) = match unit {
                    _ if cube => (
                        if *unit == Unit::EnvCube { views.env_cube } else { views.white_cube },
                        views.env_sampler,
                    ),
                    Unit::Slot(n) => (views.slots[*n].unwrap_or(views.white), views.sampler),
                    Unit::Env => (views.env, views.env_sampler),
                    Unit::Noise => (views.noise, views.sampler),
                    Unit::EnvCube | Unit::White | Unit::FbColor | Unit::FbDepth => {
                        (views.white, views.sampler)
                    }
                };
                entries.push(wgpu::BindGroupEntry {
                    binding: t.binding,
                    resource: wgpu::BindingResource::TextureView(view),
                });
                if let Some(s) = t.sampler {
                    entries.push(wgpu::BindGroupEntry {
                        binding: s,
                        resource: wgpu::BindingResource::Sampler(sampler),
                    });
                }
            }
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("game"),
                layout: &p.layouts[i],
                entries: &entries,
            })
        };
        let g0_shared = p.stages[0].textures.is_empty();
        if g0_shared && !self.stage0_groups.contains_key(&p.id) {
            self.stage0_groups.insert(p.id, stage_group(0));
        }
        let key = (p.id, draw.material);
        if self.groups.contains_key(&key) {
            return;
        }
        let groups = (if g0_shared { None } else { Some(stage_group(0)) }, stage_group(1));
        self.groups.insert(key, groups);
    }

    /// Draws `draws` into `pass` (their groups prepared, the frame
    /// uploaded): draws of one mesh in a row as instances of one draw.
    pub(crate) fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        draws: &[GameDraw<'_>],
        dynamic: &wgpu::Buffer,
        particles: &wgpu::Buffer,
        bound: &mut Bound3,
    ) -> usize {
        let Bound3 { pipeline, material, mesh, pipelines, materials, storage, shaded, group1 } =
            bound;
        // (Group 1 bound where another group or other offsets are bound.)
        let mut bind_group1 =
            |pass: &mut wgpu::RenderPass<'_>, group: &wgpu::BindGroup, offsets: &[u32]| {
                let mut at = [0u32; 2];
                at[..offsets.len()].copy_from_slice(offsets);
                let want = (at, offsets.len());
                if group1.as_ref().is_none_or(|(g, o, n)| g != group || (*o, *n) != want) {
                    pass.set_bind_group(BONES_GROUP, group, offsets);
                    *group1 = Some((group.clone(), want.0, want.1));
                }
            };
        let mut calls = 0;
        let mut i = 0;
        #[allow(clippy::type_complexity)]
        let mut found_for: Option<(
            (u32, u32),
            (&Option<wgpu::BindGroup>, &wgpu::BindGroup),
            &[wgpu::BindGroup; 2],
        )> = None;
        while i < draws.len() {
            let d = &draws[i];
            // (The draws after it that are its instances: their places
            // follow its in the order.)
            let mut n = 1;
            while let Some(next) = draws.get(i + n) {
                if !d.joins(next) || next.instance != d.instance + n as u32 {
                    break;
                }
                n += 1;
            }
            i += n;
            let id = d.pipeline.id;
            // (Draws of one pipeline and material in a row: their groups
            // looked up once.)
            let found = match found_for {
                Some((at, groups, own)) if at == (id, d.material) => Some((groups, own)),
                _ => self
                    .groups
                    .get(&(id, d.material))
                    .map(|(g0, g1)| (g0, g1))
                    .zip(self.draw_groups.get(&id).map(|(_, _, g)| g)),
            };
            let Some((groups, own)) = found else { continue };
            found_for = Some(((id, d.material), groups, own));
            // (A pipeline of skinned meshes binds each draw's bones; the
            // others, the zeros once.)
            let stage_has =
                [d.pipeline.stages[0].bones.is_some(), d.pipeline.stages[1].bones.is_some()];
            let any_bones = stage_has[0] || stage_has[1];
            let skinned = d.pipeline.skin_slot.is_some() && any_bones;
            let mut bone_offsets = [0u32; 2];
            let mut offset_len = 0usize;
            for (has, at) in stage_has.into_iter().zip(d.bones) {
                if has {
                    bone_offsets[offset_len] = if skinned { at.unwrap_or(0) } else { 0 };
                    offset_len += 1;
                }
            }
            let bone_offsets = &bone_offsets[..offset_len];
            if *pipeline != Some(id) {
                pass.set_pipeline(&d.pipeline.pipeline);
                *pipeline = Some(id);
                *pipelines += 1;
                // (The vertices and indices stay bound; the pipeline's own
                // slots, its zeros' and its bones', are another's.)
                *material = None;
                mesh.forget_skin();
                if let Some(slot) = d.pipeline.zero_slot {
                    mesh.bind_zeros(pass, slot, &self.zero);
                }
                // (The draws' values: one group for every pipeline.)
                if !*storage {
                    pass.set_bind_group(DRAW_GROUP, &own[0], &[]);
                    *storage = true;
                }
                if !skinned {
                    bind_group1(pass, self.bones_group(d, own), bone_offsets);
                    *shaded = d.shaded;
                }
            } else if !skinned && d.pipeline.shaded && *shaded != d.shaded {
                // (A draw the shadows are laid on after one they aren't, or
                // the other way: the mask, or white.)
                bind_group1(pass, self.bones_group(d, own), bone_offsets);
                *shaded = d.shaded;
            }
            if skinned {
                // (Its bones, or the zeros of a draw without.)
                bind_group1(pass, self.bones_group(d, own), bone_offsets);
            }
            if *material != Some(d.material) {
                // (A vertex program that samples no texture binds the same
                // for every material: once a pipeline.)
                if (material.is_none() || !d.pipeline.stages[0].textures.is_empty())
                    && let Some(g0) = groups.0.as_ref().or_else(|| self.stage0_groups.get(&id))
                {
                    pass.set_bind_group(STAGE_GROUPS[0], g0, &[]);
                }
                pass.set_bind_group(STAGE_GROUPS[1], groups.1, &[]);
                *material = Some(d.material);
                *materials += 1;
            }
            let instances = d.instance..d.instance + n as u32;
            let gpu_mesh = match d.geometry {
                Geometry::Mesh(m) => m,
                Geometry::Particles(from, to) => {
                    mesh.forget_vertices();
                    pass.set_vertex_buffer(0, particles.slice(..));
                    pass.draw(from..to, instances);
                    calls += 1;
                    continue;
                }
            };
            // (The chunk the draw before drew from stays bound.)
            let base = mesh.bind(pass, gpu_mesh, d.dynamic, dynamic, d.pipeline.skin_slot);
            let first = gpu_mesh.first_index;
            pass.draw_indexed(first..first + gpu_mesh.index_count, base, instances);
            calls += 1;
        }
        calls
    }
}

/// The bindings a program's entry point uses.
fn used(p: &Program) -> Vec<u32> {
    if p.module.entry_points.is_empty() {
        return Vec::new();
    }
    let ep = p.info.get_entry_point(0);
    p.module
        .global_variables
        .iter()
        .filter(|(h, _)| !ep[*h].is_empty())
        .filter_map(|(_, g)| g.binding.map(|b| b.binding))
        .collect()
}

/// A block's layout entry.
fn block_entry(
    b: &Bound,
    visibility: wgpu::ShaderStages,
    dynamic: bool,
) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding: b.binding,
        visibility,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: dynamic,
            min_binding_size: wgpu::BufferSize::new(u64::from(b.plan.size)),
        },
        count: None,
    }
}

/// A stage's bind group layout: its frame block, then its textures and
/// samplers.
fn layout(gpu: &Gpu, stage: &StagePlan, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayout {
    gpu.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("game"),
        entries: &layout_entries(stage, visibility),
    })
}

/// What [`layout`] lays out.
fn layout_entries(
    stage: &StagePlan,
    visibility: wgpu::ShaderStages,
) -> Vec<wgpu::BindGroupLayoutEntry> {
    let mut entries = Vec::new();
    if let Some(b) = &stage.frame {
        entries.push(block_entry(b, visibility, false));
    }
    for (t, _) in &stage.textures {
        entries.push(wgpu::BindGroupLayoutEntry {
            binding: t.binding,
            visibility,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: if t.dim == naga::ImageDimension::Cube {
                    wgpu::TextureViewDimension::Cube
                } else {
                    wgpu::TextureViewDimension::D2
                },
                multisampled: false,
            },
            count: None,
        });
        if let Some(s) = t.sampler {
            entries.push(wgpu::BindGroupLayoutEntry {
                binding: s,
                visibility,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            });
        }
    }
    entries
}

/// What of a mesh decides the stock pair the engine draws it with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(crate) struct Traits {
    /// It has texture coordinates.
    pub(crate) uvs: bool,
    /// It reflects an environment map: its texture's TXI names one
    /// (`envmaptexture`), or its object does (placeables.2da `Reflection`,
    /// appearance.2da `ENVMAP`).
    pub(crate) reflects: bool,
    /// Its model or material has a render hint (`NormalAndSpecMapped`).
    pub(crate) hint: bool,
    /// Its texture is a decal (TXI `decal 1`): unlit.
    pub(crate) decal: bool,
    /// Its texture is the game's shiny water (TXI `bumpmaptexture
    /// shinywater`), on a tile or anything else.
    pub(crate) water: bool,
    /// It is an area's grass (the tufts the editor grows on the walkmesh).
    pub(crate) grass: bool,
    /// It is the skybox.
    pub(crate) sky: bool,
}

/// The stock pair the engine draws a mesh with (notes §A.4), as read from
/// the client (`program_choice_in_the_client` in `client_render.rs`,
/// 89.8193.37-17):
///
/// - a decal: `vsvt`/`fst`, unlit and without fog, whatever else;
/// - no texture coordinates: `vslitnotex`/`fslit`, `vslitnt_sm`/`fslit_sm`
///   reflecting;
/// - else `vslit`/`fslit`, `_sm` reflecting an environment map (a TXI's
///   `envmaptexture`, `default` too, an object's `Reflection` or
///   `ENVMAP`; not `bumpyshinytexture`, not the tileset's `EnvMap`), `_nm`
///   with a render hint (a model's or an MTR's; maps named without one
///   are not read: `fslit` samples no normal map), `_sm_nm` with both.
///
/// Vertex colors don't choose `vslitc*`; nothing a content mesh is chose
/// `vsv`, `vsvc` or `vsvtc`.
pub(crate) fn stock_pair(t: Traits) -> (&'static str, &'static str) {
    if t.grass {
        return ("vsgrass", "fsgrass");
    }
    if t.water {
        return ("vswater", "fswater");
    }
    if t.sky {
        return ("vsvt", "fst");
    }
    if t.decal {
        return if t.reflects { ("vsvt_sm", "fst_sm") } else { ("vsvt", "fst") };
    }
    match (t.uvs, t.reflects, t.hint) {
        (false, false, _) => ("vslitnotex", "fslit"),
        (false, true, _) => ("vslitnt_sm", "fslit_sm"),
        (true, false, false) => ("vslit", "fslit"),
        (true, false, true) => ("vslit_nm", "fslit_nm"),
        (true, true, false) => ("vslit_sm", "fslit_sm"),
        (true, true, true) => ("vslit_sm_nm", "fslit_sm_nm"),
    }
}

/// The preamble's `NO_DISCARD` for a material (notes §A.4, open question
/// 10), as read from the client: 1 (the program's `discard`s defined
/// away, early depth kept) but where the mesh may be cut or blended by
/// its alpha: 0 without a texture, with a texture whose alpha means
/// opacity (alpha in its texels, not only an alpha channel; or a TXI
/// `alphamean` below 1), with a mesh alpha below 1, or an MTR's
/// `transparency`. An environment-mapped texture's alpha is its
/// reflectivity: 1. A punch-through TXI on an opaque texture, a
/// transparency hint, a decal: 1.
pub(crate) fn no_discard(textured: bool, cut: bool, alpha: f32, transparency: bool) -> bool {
    textured && !cut && alpha >= 1.0 && !transparency
}

/// The program pair a material names (notes §A.4): its `customshaderVS`
/// and `customshaderFS`, where it names both. One named alone is no pair:
/// the engine draws the mesh with the stock pair it would choose then (the
/// wiki has both needed; and of The Domains of Dread's materials, 250 name
/// `fslit_nm`, a fragment program, alone as `customshaderVS`, which the
/// game would draw magenta if it took one alone, and doesn't).
pub(crate) fn custom_pair(vs: Option<&str>, fs: Option<&str>) -> Option<(String, String)> {
    let name = |n: Option<&str>| {
        n.map(|n| n.trim().to_ascii_lowercase()).filter(|n| !n.is_empty() && n != "null")
    };
    Some((name(vs)?, name(fs)?))
}

/// The pair a mesh is drawn with: its material's ([`custom_pair`]), else
/// the stock pair ([`stock_pair`]); and whether it is the material's.
pub(crate) fn program_pair(
    custom: Option<&(String, String)>,
    traits: Traits,
) -> (String, String, bool) {
    match custom {
        Some((vs, fs)) => (vs.clone(), fs.clone(), true),
        None => {
            let (vs, fs) = stock_pair(traits);
            (vs.into(), fs.into(), false)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    #[test]
    fn material_templates_keep_the_offsets_and_bytes_of_each_draw() {
        let mut r = super::Region { stride: 4, ..Default::default() };
        let template = [7, 2, 3, 4];
        for index in 0..4 {
            assert_eq!(r.extend_by(4), if index == 0 { 20 } else { 4 });
            let (at, bytes) = r.push_template(&template);
            assert_eq!(at, index);
            assert_eq!(bytes, &template);
            bytes[0] = index as u8;
        }
        let (at, zero) = r.take();
        assert_eq!(at, 4);
        assert_eq!(zero, &[0; 4]);
        assert_eq!(r.bytes, [0, 2, 3, 4, 1, 2, 3, 4, 2, 2, 3, 4, 3, 2, 3, 4, 0, 0, 0, 0]);
        r.bytes.clear();
        assert_eq!(r.extend_by(4), 20);
        let (at, fresh) = r.push_template(&template);
        assert_eq!(at, 0);
        assert_eq!(fresh, &template);
    }

    /// The game's script uniforms by `inc_scriptable`'s names, 1 to 16 the
    /// places 0 to 15, written once a frame; other names alike are an
    /// MTR's parameters, or zero as the frame's.
    #[test]
    fn the_script_uniforms_are_keyed_by_inc_scriptable_s_names() {
        use super::Key;
        let k = |n: &str| super::key(n);
        assert_eq!(k("scriptableFloat1"), Key::ScriptableFloat(0));
        assert_eq!(k("scriptableFloat16"), Key::ScriptableFloat(15));
        assert_eq!(k("scriptableInt1"), Key::ScriptableInt(0));
        assert_eq!(k("scriptableInt9"), Key::ScriptableInt(8));
        assert_eq!(k("scriptableVec1"), Key::ScriptableVec(0));
        assert_eq!(k("scriptableVec16"), Key::ScriptableVec(15));
        for not in ["scriptableFloat0", "scriptableFloat17", "scriptableInt01", "scriptableVec+2"]
            .into_iter()
            .chain(["scriptableVec", "scriptableBool1", "scriptablefloat1"])
        {
            assert_eq!(k(not), Key::Param(not.to_string()), "{not}");
            assert!(super::unfilled(not), "{not}: zero, the frame's");
        }
        for name in ["scriptableFloat3", "scriptableInt3", "scriptableVec3"] {
            let m = mg_shader::Member {
                name: name.into(),
                offset: 0,
                ty: mg_shader::ValueType::Float,
                count: None,
                stride: 4,
                size: 4,
                members: Vec::new(),
            };
            assert_eq!(super::part(&m), mg_shader::Part::Frame, "{name}");
        }
    }

    /// A draw as [`sort`](super::sort) sees it: its pipeline's content,
    /// its material's place and its mesh.
    #[derive(Debug, Clone, PartialEq)]
    struct Stub(u64, usize, usize);

    impl super::Sorted for Stub {
        fn geometry(&self) -> usize {
            self.2
        }

        fn content(&self, materials: &[u64]) -> (u64, u64) {
            (self.0, materials[self.1])
        }
    }

    /// The content's hash is FNV-1a's, and what is written to it, by values
    /// known: another release or platform draws in the same order.
    #[test]
    fn contents_hash_to_known_values() {
        let new = super::Content::new;
        // (FNV-1a's own.)
        assert_eq!(new().bytes(b"foobar").value(), 0x8594_4171_f739_67e8);
        assert_eq!(new().text("tnr_wall").number(7).text("").value(), 0x5049_6c87_ed78_a05b);
        // A material's key, as the renderer writes it.
        let mut names: [Option<String>; 11] = Default::default();
        names[0] = Some("tno01_wall01".into());
        names[1] = Some("Tno01_wall01_n".into());
        use crate::renderer::Filtering;
        let mut key = (names, "chrome1".to_string(), ((true, false), Filtering::Linear));
        let linear = crate::renderer::material_content(&key);
        assert_eq!(linear, 0x8331_1d09_5a61_3d33);
        // (Another sampler is another material.)
        key.2.1 = Filtering::Nearest;
        let nearest = crate::renderer::material_content(&key);
        key.2.1 = Filtering::NearestFar;
        let far = crate::renderer::material_content(&key);
        assert!(linear != nearest && nearest != far && far != linear);
        // A pipeline's: its line.
        let key = super::PipelineKey {
            vs: "vslit".into(),
            fs: "fslit".into(),
            no_discard: false,
            cutaway: false,
            skinned: false,
            tangents: true,
            twosided: false,
            pass: super::GamePass::Opaque,
        };
        assert_eq!(key.content(), 0xb90d_89ce_e3a4_c5a2);
    }

    /// Where the materials' places are does not decide the order of the
    /// draws, what they are does; draws of one pipeline and material stay
    /// together, in the order of their meshes' first draws, and two
    /// contents of one hash are in that order too.
    #[test]
    fn draws_are_sorted_by_content_and_not_by_place() {
        // (The draws of a frame, by the materials' names 0 to 5.)
        let frame: Vec<(u64, usize, usize)> =
            (0..60).map(|i| ((i * 7 % 3) as u64, i * 5 % 6, 100 + i * 11 % 20)).collect();
        let contents = [40u64, 10, 70, 20, 70, 5];
        let drawn = |place: [usize; 6]| {
            let mut materials = [0; 6];
            for (name, &p) in place.iter().enumerate() {
                materials[p] = contents[name];
            }
            let mut draws: Vec<Stub> =
                frame.iter().map(|&(p, m, g)| Stub(p, place[m], g)).collect();
            super::sort(&mut draws, &materials, |_| ());
            let back = |p: usize| place.iter().position(|&q| q == p).unwrap();
            draws.iter().map(|d| (d.0, back(d.1), d.2)).collect::<Vec<_>>()
        };
        let one = drawn([0, 1, 2, 3, 4, 5]);
        for place in [[5, 4, 3, 2, 1, 0], [3, 0, 5, 1, 4, 2], [1, 2, 3, 4, 5, 0]] {
            assert_eq!(drawn(place), one, "{place:?}");
        }
        let keys: Vec<(u64, u64)> = one.iter().map(|d| (d.0, contents[d.1])).collect();
        assert!(keys.is_sorted(), "by pipeline, then material: {keys:?}");
        // One pipeline and content's draws, by their meshes' first draws.
        let first = |g: usize| frame.iter().position(|d| d.2 == g).unwrap();
        for w in one.windows(2) {
            if (w[0].0, contents[w[0].1]) == (w[1].0, contents[w[1].1]) {
                assert!(first(w[0].2) <= first(w[1].2), "{w:?}");
            }
        }
        // Ranks before all.
        let mut draws = vec![Stub(1, 0, 1), Stub(0, 0, 2), Stub(0, 0, 3)];
        super::sort(&mut draws, &[0], |d| d.2 != 3);
        assert_eq!(draws, [Stub(0, 0, 3), Stub(0, 0, 2), Stub(1, 0, 1)]);
    }

    /// The quick hasher spreads keys that differ in their high bits alone
    /// over a table's buckets (which go by the low bits): the meshes'
    /// balls of an area, their floats' bits on a grid of tiles, landed in
    /// a few buckets before the high bits were folded down; so addresses
    /// (whose low bits are all alike).
    #[test]
    fn the_quick_hasher_spreads_keys_that_differ_in_their_high_bits() {
        use std::hash::{BuildHasher, BuildHasherDefault};
        let hasher = BuildHasherDefault::<super::Quick>::default();
        let buckets = |hashes: Vec<u64>| {
            let mut low: Vec<u64> = hashes.iter().map(|h| h & 1023).collect();
            low.sort_unstable();
            low.dedup();
            low.len()
        };
        // 1,024 balls on a grid of tiles, 10 m apart, one radius.
        let balls: Vec<[u32; 4]> = (0..32)
            .flat_map(|x| (0..32).map(move |y| (x as f32 * 10.0 + 5.0, y as f32 * 10.0 + 5.0)))
            .map(|(x, y)| [x, y, 0.0, 7.5f32].map(f32::to_bits))
            .collect();
        let spread = buckets(balls.iter().map(|b| hasher.hash_one(b)).collect());
        // (1,024 keys thrown at 1,024 buckets fill about 647 of them.)
        assert!(spread > 550, "{spread} of 1024 buckets for the tiles' balls");
        let places: Vec<usize> = (0..1024).map(|i| 0x7f3a_0000_0000 + i * 4096).collect();
        let spread = buckets(places.iter().map(|p| hasher.hash_one(p)).collect());
        assert!(spread > 550, "{spread} of 1024 buckets for addresses a page apart");
    }

    #[test]
    fn a_material_names_a_pair_only_with_both_programs() {
        let pair = |vs, fs| custom_pair(vs, fs);
        assert_eq!(
            pair(Some("shd_windgrass_vs"), Some(" SHD_WindGrass_FS ")),
            Some(("shd_windgrass_vs".into(), "shd_windgrass_fs".into()))
        );
        // One alone (The Domains of Dread's `customshadervs fslit_nm`), or
        // an empty name: the stock pair.
        assert_eq!(pair(Some("fslit_nm"), None), None);
        assert_eq!(pair(None, Some("fs_plt_hair")), None);
        assert_eq!(pair(Some(""), Some("fslit")), None);
        assert_eq!(pair(Some("null"), Some("fslit")), None);
        let custom = ("vs_a".to_string(), "fs_a".to_string());
        let hinted = Traits { uvs: true, hint: true, ..Traits::default() };
        assert_eq!(program_pair(Some(&custom), hinted), ("vs_a".into(), "fs_a".into(), true));
        assert_eq!(program_pair(None, hinted), ("vslit_nm".into(), "fslit_nm".into(), false));
    }

    /// A pipeline's key is kept as a line of text and read back the same,
    /// for every pass; a line that is no key's is none.
    #[test]
    fn a_pipeline_s_key_is_kept_as_a_line() {
        use crate::particles::ParticleBlend as B;
        let passes = [
            GamePass::Opaque,
            GamePass::Solid,
            GamePass::Fringe,
            GamePass::Ordered,
            GamePass::Additive,
            GamePass::Sky,
            GamePass::Particles(B::Normal),
            GamePass::Particles(B::Lighten),
            GamePass::Particles(B::PunchThrough),
        ];
        for (i, pass) in passes.into_iter().enumerate() {
            let key = PipelineKey {
                vs: "vslit_nm".into(),
                fs: "fs_tdod_grass".into(),
                no_discard: i % 2 == 0,
                cutaway: i <= 1,
                skinned: i % 3 == 0,
                tangents: i % 4 == 0,
                twosided: i % 5 == 0,
                pass,
            };
            assert_eq!(PipelineKey::from_line(&key.line()), Some(key.clone()), "{}", key.line());
        }
        for bad in [
            "",
            "vslit fslit",
            "vslit fslit opaque 10",
            "vslit fslit glow 1000",
            "a b opaque 1000 x",
            "a b opaque 1000kk",
        ] {
            assert_eq!(PipelineKey::from_line(bad), None, "{bad}");
        }
    }

    /// The sky tests no depth and writes none, and no other pass is so
    /// ([`crate::renderer::depth_compare`]).
    #[test]
    fn the_sky_alone_tests_no_depth() {
        use crate::particles::ParticleBlend as B;
        let passes = [
            GamePass::Opaque,
            GamePass::Solid,
            GamePass::Fringe,
            GamePass::Ordered,
            GamePass::Additive,
            GamePass::Sky,
            GamePass::Particles(B::Normal),
            GamePass::Particles(B::Lighten),
            GamePass::Particles(B::PunchThrough),
        ];
        for pass in passes {
            let sky = pass == GamePass::Sky;
            assert_eq!(pass.depth_compare() == wgpu::CompareFunction::Always, sky, "{pass:?}");
            assert!(!(sky && pass.depth_write()), "{pass:?}");
        }
    }

    /// A pass that doesn't blend leaves the picture's alpha as it was
    /// (opaque): the programs write a cut-out's kept texels' alpha out, below
    /// 1 at its edges. One that blends writes it, and over opaque it stays
    /// opaque.
    #[test]
    fn a_pass_that_does_not_blend_leaves_the_picture_s_alpha() {
        use crate::particles::ParticleBlend as B;
        let passes = [
            GamePass::Opaque,
            GamePass::Solid,
            GamePass::Fringe,
            GamePass::Ordered,
            GamePass::Additive,
            GamePass::Sky,
            GamePass::Particles(B::Normal),
            GamePass::Particles(B::Lighten),
            GamePass::Particles(B::PunchThrough),
        ];
        for pass in passes {
            match pass.blend() {
                None => assert_eq!(pass.write_mask(), wgpu::ColorWrites::COLOR, "{pass:?}"),
                Some(b) => {
                    assert_eq!(pass.write_mask(), wgpu::ColorWrites::ALL, "{pass:?}");
                    // (Alpha a over 1: a + 1 · (1 - a).)
                    assert_eq!(b.alpha, wgpu::BlendComponent::OVER, "{pass:?}");
                }
            }
        }
        assert_eq!(GamePass::Opaque.write_mask(), wgpu::ColorWrites::COLOR);
    }

    /// The meshes drawn over the solid scene (additive, a see-through
    /// mesh's soft part) are drawn nearer the eye by the same bias as
    /// Moonglow's own shader draws them, so that one lying on a mesh drawn
    /// by the other shader doesn't fight with it; the additive ones lay no
    /// depth, the soft part lays its own (as the client's soft texels do);
    /// the other passes that lay their depth have no bias.
    #[test]
    fn overlays_are_biased_towards_the_eye_as_moonglow_s_own() {
        use crate::particles::ParticleBlend as B;
        let bias = crate::renderer::OVERLAY_DEPTH_BIAS;
        assert!(bias.constant < 0 && bias.slope_scale < 0.0, "towards the eye: {bias:?}");
        for pass in [GamePass::Additive, GamePass::Fringe] {
            assert_eq!(pass.depth_write(), pass == GamePass::Fringe, "{pass:?}");
            assert_eq!(pass.depth_bias(), bias, "{pass:?}");
        }
        for pass in [GamePass::Opaque, GamePass::Solid, GamePass::Particles(B::PunchThrough)] {
            assert!(pass.depth_write(), "{pass:?}");
            assert_eq!(pass.depth_bias(), wgpu::DepthBiasState::default(), "{pass:?}");
        }
    }

    /// A card read: what it is, its traits, its pair, `NO_DISCARD`'s
    /// inputs (textured, cut, alpha, MTR transparency) and `NO_DISCARD`.
    type Seen = (&'static str, Traits, (&'static str, &'static str), (bool, bool, f32, bool), bool);

    /// The engine's choice, as the client showed it
    /// (`program_choice_in_the_client` in `client_render.rs`, 89.8193.37-17;
    /// `docs/research/notes_shaders.md` §A.4): each card's traits, the
    /// pair, and `NO_DISCARD` (textured, cut, alpha, MTR transparency).
    #[test]
    fn the_engine_s_choice_of_program_and_no_discard() {
        let t =
            |uvs, reflects, hint, decal| Traits { uvs, reflects, hint, decal, ..Traits::default() };
        // (What, traits, pair, `NO_DISCARD`'s inputs, `NO_DISCARD`.)
        let seen: [Seen; 17] = [
            (
                "plain",
                t(true, false, false, false),
                ("vslit", "fslit"),
                (true, false, 1.0, false),
                true,
            ),
            (
                "alpha",
                t(true, false, false, false),
                ("vslit", "fslit"),
                (true, true, 1.0, false),
                false,
            ),
            (
                "32-bit, all opaque",
                t(true, false, false, false),
                ("vslit", "fslit"),
                (true, false, 1.0, false),
                true,
            ),
            (
                "decal",
                t(true, false, false, true),
                ("vsvt", "fst"),
                (true, false, 1.0, false),
                true,
            ),
            (
                "decal, alpha",
                t(true, false, false, true),
                ("vsvt", "fst"),
                (true, true, 1.0, false),
                false,
            ),
            (
                "envmaptexture",
                t(true, true, false, false),
                ("vslit_sm", "fslit_sm"),
                (true, false, 1.0, false),
                true,
            ),
            // (An environment-mapped texture's alpha is not cut: the
            // surface says so.)
            (
                "envmaptexture, alpha",
                t(true, true, false, false),
                ("vslit_sm", "fslit_sm"),
                (true, false, 1.0, false),
                true,
            ),
            (
                "envmaptexture, mesh alpha",
                t(true, true, false, false),
                ("vslit_sm", "fslit_sm"),
                (true, false, 0.5, false),
                false,
            ),
            (
                "mesh alpha 0.5",
                t(true, false, false, false),
                ("vslit", "fslit"),
                (true, false, 0.5, false),
                false,
            ),
            (
                "no texture",
                t(true, false, false, false),
                ("vslit", "fslit"),
                (false, false, 1.0, false),
                false,
            ),
            (
                "no tverts",
                t(false, false, false, false),
                ("vslitnotex", "fslit"),
                (true, false, 1.0, false),
                true,
            ),
            (
                "no texture or tverts",
                t(false, false, false, false),
                ("vslitnotex", "fslit"),
                (false, false, 1.0, false),
                false,
            ),
            (
                "no tverts, envmaptexture",
                t(false, true, false, false),
                ("vslitnt_sm", "fslit_sm"),
                (true, false, 1.0, false),
                true,
            ),
            (
                "render hint",
                t(true, false, true, false),
                ("vslit_nm", "fslit_nm"),
                (true, false, 1.0, false),
                true,
            ),
            (
                "render hint, envmaptexture",
                t(true, true, true, false),
                ("vslit_sm_nm", "fslit_sm_nm"),
                (true, false, 1.0, false),
                true,
            ),
            (
                "MTR transparency",
                t(true, false, false, false),
                ("vslit", "fslit"),
                (true, false, 1.0, true),
                false,
            ),
            (
                "alphamean 0.5",
                t(true, false, false, false),
                ("vslit", "fslit"),
                (true, true, 1.0, false),
                false,
            ),
        ];
        for (what, traits, pair, (textured, cut, alpha, transparency), nd) in seen {
            assert_eq!(stock_pair(traits), pair, "{what}");
            assert_eq!(no_discard(textured, cut, alpha, transparency), nd, "{what}");
        }
        // M5 (`surfaces_in_the_client`): a decal reflecting; water, the
        // grass and the skybox by what they are, whatever else (the water
        // card had an envmap of its TXI's, the sky's texture may be a
        // decal's).
        let lit = t(true, true, false, true);
        assert_eq!(stock_pair(lit), ("vsvt_sm", "fst_sm"), "decal envmap");
        assert_eq!(stock_pair(Traits { water: true, ..lit }), ("vswater", "fswater"));
        assert_eq!(stock_pair(Traits { grass: true, ..lit }), ("vsgrass", "fsgrass"));
        assert_eq!(stock_pair(Traits { sky: true, ..lit }), ("vsvt", "fst"));
        // (An additive mesh is chosen for as any other: `vslit`/`fslit`,
        // `_sm` with an envmap, a decal's `vsvt`/`fst`.)
        assert_eq!(stock_pair(t(true, false, false, false)), ("vslit", "fslit"));
    }

    use super::*;

    #[test]
    fn vertex_inputs_are_moonglow_s_fields_by_the_engine_s_names() {
        use wgpu::VertexFormat as F;
        assert_eq!(attribute("vPos", false, true), Attr::Vertex(0, F::Float32x3));
        assert_eq!(attribute("vNormal", false, true), Attr::Vertex(12, F::Float32x3));
        assert_eq!(attribute("vTcIn", false, true), Attr::Vertex(24, F::Float32x2));
        assert_eq!(attribute("vTangent", false, true), Attr::Vertex(32, F::Float32x3));
        assert_eq!(attribute("fHandedness", false, true), Attr::Vertex(44, F::Float32));
        assert_eq!(attribute("vCustomColor", false, true), Attr::Vertex(48, F::Unorm8x4));
        // (The mesh's `tverts1`, `tverts2` and `tverts3`, each its own.)
        assert_eq!(attribute("vTcIn1", false, true), Attr::Vertex(52, F::Float32x2));
        assert_eq!(attribute("vTcIn2", false, true), Attr::Vertex(60, F::Float32x2));
        assert_eq!(attribute("vTcIn3", true, true), Attr::Vertex(68, F::Float32x2));
        assert_eq!(attribute("vIndex", true, true), Attr::Skin(0, F::Uint32x4));
        assert_eq!(attribute("vWeight", true, true), Attr::Skin(16, F::Float32x4));
        // A mesh without a skin, the engine's baked light.
        for name in ["vIndex", "vWeight", "vColor", "vStaticLightDir"] {
            assert_eq!(attribute(name, false, true), Attr::Zero, "{name}");
        }
        // A mesh the engine has no tangents for (none in the model, no
        // render hint): zeros, the rest as before.
        for name in ["vTangent", "fHandedness"] {
            assert_eq!(attribute(name, false, false), Attr::Zero, "{name}");
        }
        assert_eq!(attribute("vTcIn1", false, false), Attr::Vertex(52, F::Float32x2));
        assert_eq!(zero_format(ValueType::Vector(4, Scalar::Float)), Some(F::Float32x4));
        assert_eq!(zero_format(ValueType::Matrix(4, 4)), None);
    }

    #[test]
    fn uniforms_and_samplers_are_known_by_name() {
        assert_eq!(key("m_mv"), Key::Mv);
        assert_eq!(key("lightColor"), Key::LightColor);
        assert_eq!(key("texture3Bound"), Key::TextureBound(3));
        assert_eq!(key("texture16Bound"), Key::Param("texture16Bound".into()));
        assert_eq!(key("fSwaySpeed"), Key::Param("fSwaySpeed".into()));
        assert_eq!(unit("texUnit0"), Unit::Slot(0));
        assert_eq!(unit("texUnit5"), Unit::Slot(5));
        // (An MTR binds texture0 to texture10.)
        assert_eq!(unit("texUnit9"), Unit::Slot(9));
        assert_eq!(unit("texUnit10"), Unit::Slot(10));
        assert_eq!(unit("texUnit11"), Unit::White);
        assert_eq!(unit("texUnitEnv"), Unit::Env);
        assert_eq!(unit("texUnitEnvCube"), Unit::EnvCube);
        assert_eq!(unit("texUnitNoise"), Unit::Noise);
        assert_eq!(unit("texFBColor"), Unit::FbColor);
        assert_eq!(unit("texFBDepth"), Unit::FbDepth);
        assert_eq!(key("texNoiseBound"), Key::TexNoiseBound);
        assert_eq!(key("moduleDay"), Key::ModuleDay);
    }

    #[test]
    fn the_camera_s_angles_are_the_client_s() {
        // Looking north, 50 degrees from straight down; then north-east.
        let at =
            |dir: Vec3| pitch_yaw(Vec3::new(20.0, 20.0, 1.25) - dir, Vec3::new(20.0, 20.0, 1.25));
        let north = Vec3::new(0.0, 50f32.to_radians().sin(), -50f32.to_radians().cos());
        let (pitch, yaw) = at(north);
        assert!((pitch - 50.0).abs() < 1e-3 && yaw.abs() < 1e-3, "{pitch} {yaw}");
        let north_east = Vec3::new(1.0, 1.0, -1.0).normalize();
        assert!((at(north_east).1 + 45.0).abs() < 1e-3, "{:?}", at(north_east));
    }

    /// An authored program with uniforms of every kind the contract
    /// fills: matrices, arrays of vectors, ints, a vec3, an MTR's
    /// parameters (a float and a vec4), a name nothing knows.
    fn block() -> UniformBlock {
        let fs = r#"
#define SHADER_TYPE 2
uniform mat4 m_mv;
uniform mat4 m_proj;
uniform mat4 m_texture;
uniform vec4 lightPosition[4];
uniform vec4 lightColor[4];
uniform int numLights;
uniform vec3 lightAreaAmbient;
uniform int texture0Bound;
uniform int texture1Bound;
uniform float fAlphaDiscardValue;
uniform vec4 fogParams;
uniform float fSwaySpeed;
uniform vec4 vOverrideColor;
uniform float fNobodyKnows;
uniform int worldtimerTimeOfDay;
uniform int areaFlags;
uniform vec3 areaGlobalWind;
uniform float fSwayStrength;
uniform int iRoofInterior;
void main ()
{
    vec4 c = m_mv * m_proj * m_texture * lightPosition[numLights] + lightColor[1];
    c.rgb += lightAreaAmbient * float(texture0Bound + texture1Bound + worldtimerTimeOfDay);
    c += fogParams * fAlphaDiscardValue * fSwaySpeed * fNobodyKnows + vOverrideColor;
    c.xyz += areaGlobalWind * float(areaFlags + iRoofInterior) * fSwayStrength;
    gl_FragColor = c;
}
"#;
        let src: BTreeMap<String, String> = [("fs_block".to_string(), fs.to_string())].into();
        let p =
            mg_shader::compile("fs_block", Stage::Fragment, &Preamble::default(), &src).unwrap();
        p.reflection.uniforms[0].clone()
    }

    /// A draw's own members, written a matrix or a vector at a time where
    /// they are of the usual kinds, come out as written member by member.
    #[test]
    fn a_draw_s_own_members_are_written_as_any_member_is() {
        let vs = r#"
#define SHADER_TYPE 1
uniform mat4 m_mv;
uniform mat4 m_mvp;
uniform mat4 m_m;
uniform mat4 m_normal;
uniform mat3 m_normal3;
uniform mat4 m_texture;
uniform vec4 materialFrontAmbient;
uniform vec4 materialFrontDiffuse;
uniform vec3 materialFrontEmissive;
uniform vec4 globalColor;
uniform int skinmesh;
uniform vec4 bboxMin;
attribute vec4 vPos;
void main ()
{
    vec4 c = materialFrontAmbient + materialFrontDiffuse + globalColor + bboxMin;
    c.xyz += materialFrontEmissive + m_normal3 * vec3(float(skinmesh));
    gl_Position = m_mv * m_mvp * m_m * m_normal * m_texture * vPos + c;
}
"#;
        let src: BTreeMap<String, String> = [("vs_own".to_string(), vs.to_string())].into();
        let p = mg_shader::compile("vs_own", Stage::Vertex, &Preamble::default(), &src).unwrap();
        let plan = Plan::new(&p.reflection.uniforms[0]);
        let kinds: Vec<Own> = plan.own.iter().map(|(o, _, _)| *o).collect();
        for kind in [
            Own::Mv,
            Own::Mvp,
            Own::M,
            Own::Normal,
            Own::Texture,
            Own::Skinmesh,
            Own::Ambient,
            Own::Diffuse,
        ] {
            assert!(kinds.contains(&kind), "{kind:?} in {kinds:?}");
        }
        // (A vec3, a mat3: as any member.)
        assert!(
            plan.own.iter().any(|(o, m, _)| *o == Own::Any && m.name == "materialFrontEmissive")
        );
        let f = FrameValues {
            proj: Mat4::perspective_rh_gl(0.8, 1.5, 0.1, 100.0),
            view: Mat4::from_rotation_translation(
                glam::Quat::from_rotation_x(0.7),
                Vec3::new(1.0, -2.0, -5.0),
            ),
            ..Default::default()
        }
        .derive();
        let d = DrawValues {
            world: Mat4::from_scale_rotation_translation(
                Vec3::new(1.0, 2.0, 0.5),
                glam::Quat::from_rotation_z(1.1),
                Vec3::new(3.0, 4.0, 5.0),
            ),
            ambient: [0.1, 0.2, 0.3, 1.0],
            diffuse: [0.4, 0.5, 0.6, 0.7],
            emissive: [0.8, 0.9, 1.0, 1.0],
            bbox: (Vec3::splat(-1.0), Vec3::splat(2.0)),
            texture_matrix: Mat4::from_scale_rotation_translation(
                Vec3::new(2.0, 0.5, 1.0),
                glam::Quat::from_rotation_z(0.3),
                Vec3::new(0.25, 0.5, 0.0),
            ),
            ..Default::default()
        };
        let own: Vec<(Member, Key)> =
            plan.own.iter().map(|(_, m, k)| (m.clone(), k.clone())).collect();
        // (Without bones and with: `skinmesh` 0 and 1.)
        let bones = [Mat4::IDENTITY.to_cols_array_2d()];
        let skinned = DrawValues { bones: &bones, params: d.params, ..d };
        for d in [&d, &skinned] {
            let size = plan.size as usize;
            let (mut quick, mut each) = (vec![0u8; size], vec![0u8; size]);
            fill_own(&plan.own, &f, d, &mut quick);
            fill_members(&own, &[], &f, d, &mut each);
            assert_eq!(quick, each);
            assert!(quick.iter().any(|&b| b != 0));
        }
    }

    fn f32_at(b: &[u8], at: u32) -> f32 {
        f32::from_le_bytes(b[at as usize..at as usize + 4].try_into().unwrap())
    }

    fn i32_at(b: &[u8], at: u32) -> i32 {
        i32::from_le_bytes(b[at as usize..at as usize + 4].try_into().unwrap())
    }

    #[test]
    fn a_block_is_filled_by_name() {
        let block = block();
        let plan = Plan::new(&block);
        let view = Mat4::from_translation(Vec3::new(0.0, 0.0, -5.0));
        let f = FrameValues {
            proj: Mat4::perspective_rh_gl(0.8, 1.5, 0.1, 100.0),
            view,
            size: (300.0, 200.0),
            near: 0.1,
            far: 100.0,
            area_ambient: Vec3::new(0.1, 0.2, 0.3),
            fog: [1.0, 10.0, 40.0, 1.0 / 30.0],
            seconds: 2.5,
            environment: crate::scene::Environment::from_are(5, 2),
            ..Default::default()
        }
        .derive();
        // (The frame's lights; the draw's are the third and the first, in
        // that order.)
        let frame_lights = [
            [[4.0, 5.0, 6.0, 1.0], [1.0, 1.0, 1.0, -9.0]],
            [[7.0, 7.0, 7.0, 1.0], [7.0, 7.0, 7.0, 7.0]],
            [[1.0, 2.0, 3.0, 1.0], [0.5, 0.25, 0.125, 400.0]],
        ];
        let params = vec![
            ("fswayspeed".to_string(), MtrParam::Float(vec![0.75])),
            ("vOverrideColor".to_string(), MtrParam::Float(vec![0.1, 0.2, 0.3, 0.4])),
            ("FSWAYSTRENGTH".to_string(), MtrParam::Float(vec![3.0])),
            ("iRoofInterior".to_string(), MtrParam::Int(1)),
        ];
        let mut bound = [false; 16];
        bound[0] = true;
        let world = Mat4::from_translation(Vec3::new(1.0, 2.0, 3.0));
        let d = DrawValues {
            world,
            bound,
            alpha_discard: 0.2,
            frame_lights: &frame_lights,
            light_index: &[2, 0],
            params: &params,
            ..Default::default()
        };
        let mut out = vec![0u8; plan.size as usize];
        fill(&plan, &f, &d, &mut out);
        let m = |name: &str| block.member(name).unwrap_or_else(|| panic!("{name}"));
        // Matrices, column by column.
        let mv = (view * world).to_cols_array();
        let at = m("m_mv").offset;
        let got: Vec<f32> = (0..16).map(|i| f32_at(&out, at + 4 * i)).collect();
        assert_eq!(got, mv);
        // The identity, not zeros (only mat2(m_texture) is read).
        let at = m("m_texture").offset;
        assert_eq!(
            (f32_at(&out, at), f32_at(&out, at + 20), f32_at(&out, at + 4)),
            (1.0, 1.0, 0.0)
        );
        // A tile's texture turned a quarter with it (`rotatetexture`): the
        // client's [[0, 1], [-1, 0]], column by column.
        let turned = DrawValues {
            texture_matrix: Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2),
            ..Default::default()
        };
        let mut t = vec![0u8; plan.size as usize];
        fill(&plan, &f, &turned, &mut t);
        let at = m("m_texture").offset;
        let quarter: Vec<f32> = [0, 4, 16, 20].iter().map(|i| f32_at(&t, at + i)).collect();
        assert!(quarter.iter().zip([0.0, 1.0, -1.0, 0.0]).all(|(a, b)| (a - b).abs() < 1e-6));
        assert_eq!(f32_at(&out, m("m_proj").offset + 56), f.proj.w_axis.z);
        // Arrays at their stride; past the draw's lights, zeros.
        let (lp, lc) = (m("lightPosition"), m("lightColor"));
        assert_eq!(f32_at(&out, lp.offset), 1.0);
        assert_eq!(f32_at(&out, lp.offset + lp.stride + 4), 5.0);
        assert_eq!(f32_at(&out, lc.offset + 12), 400.0);
        assert_eq!(f32_at(&out, lc.offset + lc.stride + 12), -9.0);
        assert_eq!(f32_at(&out, lp.offset + 2 * lp.stride), 0.0);
        // The same lights by their places in the frame's table (past its
        // zeros: the third light 3), what the programs read them through.
        let places = m(mg_shader::LIGHT_INDEX);
        assert_eq!(i32_at(&out, places.offset), 3);
        assert_eq!(i32_at(&out, places.offset + 4), 1);
        assert_eq!(i32_at(&out, places.offset + 8), 0);
        // Ints, a vec3, floats.
        assert_eq!(i32_at(&out, m("numLights").offset), 2);
        assert_eq!(i32_at(&out, m("texture0Bound").offset), 1);
        assert_eq!(i32_at(&out, m("texture1Bound").offset), 0);
        assert_eq!(f32_at(&out, m("lightAreaAmbient").offset + 8), 0.3);
        assert_eq!(f32_at(&out, m("fAlphaDiscardValue").offset), 0.2);
        assert_eq!(f32_at(&out, m("fogParams").offset + 8), 40.0);
        assert_eq!(i32_at(&out, m("worldtimerTimeOfDay").offset), time_values(2.5).1);
        // MTR parameters by name (any case), a vector one too; a name
        // nobody knows is zero.
        assert_eq!(f32_at(&out, m("fSwaySpeed").offset), 0.75);
        assert_eq!(f32_at(&out, m("vOverrideColor").offset + 12), 0.4);
        assert_eq!(f32_at(&out, m("fNobodyKnows").offset), 0.0);
        assert_eq!(f32_at(&out, m("fSwayStrength").offset), 3.0);
        assert_eq!(i32_at(&out, m("iRoofInterior").offset), 1);
        // The area's flags and wind (a strong one).
        assert_eq!(i32_at(&out, m("areaFlags").offset), 5);
        let wind = m("areaGlobalWind").offset;
        assert!((f32_at(&out, wind) - std::f32::consts::SQRT_2).abs() < 1e-5);
        assert_eq!(f32_at(&out, wind + 8), 0.0);

        // The same mesh under two sets of overrides. A stage reading
        // only texture flags can still reuse one template for both.
        let key = |stage: &Plan, id| {
            let overrides = Some(MaterialValues { id, mtr: "cloth", rows: &[] });
            TemplateKey::new(1, 0, stage, &DrawValues { overrides, ..d.clone() })
        };
        assert_ne!(key(&plan, 1), key(&plan, 2));
        let mut flags = block;
        flags.members.retain(|m| m.name == "texture0Bound");
        let flags = Plan::new(&flags);
        assert_eq!(flags.material.len(), 1);
        assert_eq!(key(&flags, 1), key(&flags, 2));
    }

    /// A saved Type 2 ShaderParams entry supplies four floats even for a
    /// scalar. Only the shader knows how many components to use.
    #[test]
    fn saved_shader_floats_follow_the_uniform_type() {
        let fs = r#"
#define SHADER_TYPE 2
uniform float weight = 0.125;
uniform int stepCount;
uniform uint layer;
uniform bool enabled;
uniform vec4 tint;
void main() {
    gl_FragColor = enabled ? tint * weight : vec4(float(stepCount) + float(layer));
}
"#;
        let src: BTreeMap<String, String> = [("fs_saved".into(), fs.into())].into();
        let p =
            mg_shader::compile("fs_saved", Stage::Fragment, &Preamble::default(), &src).unwrap();
        let block = &p.reflection.uniforms[0];
        let plan = Plan::declared(block, &p.defaults);
        let at = |name: &str| block.member(name).unwrap().offset;
        let tint = [0.25, 0.5, 0.75, 1.0];
        let params = [
            ("weight".into(), MtrParam::Float(vec![0.625, 0.0, 0.0, 0.0])),
            ("stepCount".into(), MtrParam::Float(vec![-2.75, 1.0, 2.0, 3.0])),
            ("layer".into(), MtrParam::Float(vec![3.75, 0.0, 0.0, 0.0])),
            ("enabled".into(), MtrParam::Float(vec![1.0, 0.0, 0.0, 0.0])),
            ("tint".into(), MtrParam::Float(tint.to_vec())),
        ];
        let d = DrawValues { params: &params, ..Default::default() };
        let mut out = vec![0u8; plan.size as usize];
        fill(&plan, &FrameValues::default().derive(), &d, &mut out);
        assert_eq!(f32_at(&out, at("weight")), 0.625);
        assert_eq!(i32_at(&out, at("stepCount")), -3);
        assert_eq!(i32_at(&out, at("layer")), 4);
        assert_eq!(i32_at(&out, at("enabled")), 1);
        assert_eq!([0, 4, 8, 12].map(|i| f32_at(&out, at("tint") + i)), tint);
    }

    /// A uniform its program declares with a value holds it where the MTR
    /// gives none, as OpenGL keeps it in the client (a builder's tinting
    /// shader's `rowHair = 0.172363` and `illumColor = vec4(1.0, …)`); the
    /// MTR's parameter goes first, and one declared without a value is
    /// zero as before.
    #[test]
    fn a_uniform_declared_with_a_value_holds_it() {
        let fs = r#"
#define SHADER_TYPE 2
uniform float rowHair = 0.25;
uniform vec4 illumColor = vec4(1.0, 0.5, 0.25, 1.0);
uniform int xivOpacityUV = 3;
uniform float fAlphaClipRef = 0.01;
uniform float fPlain;
void main ()
{
    gl_FragColor = illumColor * (rowHair + fAlphaClipRef + fPlain + float(xivOpacityUV));
}
"#;
        let src: BTreeMap<String, String> = [("fs_declared".to_string(), fs.to_string())].into();
        let p =
            mg_shader::compile("fs_declared", Stage::Fragment, &Preamble::default(), &src).unwrap();
        let block = &p.reflection.uniforms[0];
        let plan = Plan::declared(block, &p.defaults);
        let params = vec![("FALPHACLIPREF".to_string(), MtrParam::Float(vec![1.1]))];
        let d = DrawValues { params: &params, ..Default::default() };
        let mut out = vec![0u8; plan.size as usize];
        fill(&plan, &FrameValues::default().derive(), &d, &mut out);
        let m = |name: &str| block.member(name).unwrap_or_else(|| panic!("{name}")).offset;
        assert_eq!(f32_at(&out, m("rowHair")), 0.25);
        let illum: Vec<f32> = (0..4).map(|i| f32_at(&out, m("illumColor") + 4 * i)).collect();
        assert_eq!(illum, [1.0, 0.5, 0.25, 1.0]);
        assert_eq!(i32_at(&out, m("xivOpacityUV")), 3);
        assert_eq!(f32_at(&out, m("fAlphaClipRef")), 1.1, "the MTR's first");
        assert_eq!(f32_at(&out, m("fPlain")), 0.0);
        // (Without the declarations, as before: zeros.)
        let mut bare = vec![0u8; plan.size as usize];
        fill(&Plan::new(block), &FrameValues::default().derive(), &d, &mut bare);
        assert_eq!(f32_at(&bare, m("rowHair")), 0.0);
    }

    /// Once an MTR sets a declared uniform on its programs, a draw whose
    /// MTR doesn't set it reads zero, and the uniforms no MTR sets keep
    /// their declared values, as the client draws them (`client_render`'s
    /// `item6q`, 12 December 2026: unset on a lone program, the value; on
    /// one a sibling MTR sets, 0). The names are taken in any case.
    #[test]
    fn a_declared_uniform_an_mtr_sets_on_its_programs_is_zero_where_unset() {
        let fs = r#"
#define SHADER_TYPE 2
uniform float MgGain = 0.4;
uniform vec4 MgTint = vec4(0.4, 0.4, 0.4, 1.0);
void main ()
{
    gl_FragColor = MgTint * MgGain;
}
"#;
        let src: BTreeMap<String, String> = [("fs_set".to_string(), fs.to_string())].into();
        let p = mg_shader::compile("fs_set", Stage::Fragment, &Preamble::default(), &src).unwrap();
        let block = &p.reflection.uniforms[0];
        let plan = Plan::declared(block, &p.defaults);
        let m = |name: &str| block.member(name).unwrap_or_else(|| panic!("{name}")).offset;
        let unset = DrawValues::default();
        // (A sibling's MTR set `mggain` on these programs, not `MgTint`.)
        let set = vec!["mggain".to_string()];
        let mut out = vec![0u8; plan.size as usize];
        fill_members(&plan.material, &set, &FrameValues::default().derive(), &unset, &mut out);
        assert_eq!(f32_at(&out, m("MgGain")), 0.0, "set on the programs, unset here: zero");
        assert_eq!(f32_at(&out, m("MgTint")), 0.4, "set by no MTR: the declared value");
        // (A draw that sets it reads its own.)
        let params = vec![("MgGain".to_string(), MtrParam::Float(vec![0.8]))];
        let own = DrawValues { params: &params, ..Default::default() };
        fill_members(&plan.material, &set, &FrameValues::default().derive(), &own, &mut out);
        assert_eq!(f32_at(&out, m("MgGain")), 0.8);
        // (Before any MTR sets it: the declared value.)
        fill_members(&plan.material, &[], &FrameValues::default().derive(), &unset, &mut out);
        assert_eq!(f32_at(&out, m("MgGain")), 0.4);
    }

    /// The renderer's end of the shader worker waits for the worker as it
    /// goes, and the worker takes no more jobs: the GPU it holds is let go
    /// before the renderer's drop returns. Left to end by itself, the
    /// worker's device was destroyed while the process ended, which
    /// crashed it (a lone test of model_view's, with the validation layer).
    #[test]
    fn the_shader_worker_has_let_the_gpu_go_when_its_renderer_goes() {
        struct Unhold;
        impl Drop for Unhold {
            fn drop(&mut self) {
                crate::guard::hold_programs(false);
            }
        }
        // (Holding the programs back is the process's: no other test makes
        // any meanwhile.)
        mg_testkit::gpu::alone();
        let Some(gpu) = crate::test_gpu() else { return };
        let _unhold = Unhold;
        // (The worker kept waiting with its job: it ends at once only by
        // being told to.)
        crate::guard::hold_programs(true);
        let mut shaders = GameShaders::new(&gpu);
        let waker = shaders.waker.clone();
        let key = PipelineKey {
            vs: "vslit".into(),
            fs: "fslit".into(),
            no_discard: false,
            cutaway: false,
            skinned: false,
            tangents: false,
            twosided: false,
            pass: GamePass::Opaque,
        };
        let (vs, fs) = (Err("none".into()), Err("none".into()));
        let job = Job {
            era: 0,
            key: Made::of(&key, &vs, &fs),
            quiet: true,
            vs,
            fs,
            format: wgpu::TextureFormat::Rgba8Unorm,
            samples: 1,
            cache: None,
            capture: None,
        };
        assert!(shaders.send(&gpu, job), "the worker took the job");
        // (Time for the worker to reach its job and wait there: just
        // started, it could end within the drop by itself.)
        std::thread::sleep(std::time::Duration::from_millis(100));
        // (Dropped on a thread of its own: a drop waiting for a worker that
        // never ends fails here in seconds, not by hanging the test.)
        let (dropped, done) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            drop(shaders);
            let _ = dropped.send(());
        });
        let waited = done.recv_timeout(std::time::Duration::from_secs(5));
        assert!(waited.is_ok(), "the renderer's drop did not return in 5 s");
        // (The waker's other holder is the worker.)
        assert_eq!(std::sync::Arc::strong_count(&waker), 1, "the worker still runs");
    }
}
