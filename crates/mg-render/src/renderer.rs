//! Drawing a scene: opaque meshes first, then blended ones back to front
//! (additive ones last), each with lights chosen by priority and
//! distance, as the game trims its light list.

use std::collections::HashMap;
use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use mg_image::Rgba;
use mg_image::txi::Blending;

use crate::Gpu;
use crate::assets::Assets;
use crate::batch::{Batcher, Bounds};
use crate::model::{SkinVertex, Vertex};
use crate::particles::{ParticleBlend, ParticleVertex};
use crate::reach::{BOX_EDGES, Frustum, LightGrid, ReachCache};
use crate::scene::{Camera, Instance, Scene};
use crate::shadow;
use crate::texture::GpuTexture;

/// The alpha at or below which a texel is cut out, whatever the texture's
/// TXI says (`blending punchthrough` or not, `decal` or not) and with an
/// MTR or without: the client's `fAlphaDiscardValue`, read from it
/// (`cutouts_look` with `MG_DISCARD=1` in `client_render.rs`).
const ALPHA_DISCARD: f32 = 0.2;
/// The alpha from which a see-through mesh's texel is drawn with its solid
/// part (`SOLID_ALPHA` in `shader.wgsl`): [`Pass::Blend`], hiding what is
/// behind it; below, with the rest ([`Pass::Fringe`]).
pub(crate) const SOLID_ALPHA: f32 = 0.95;
/// The depth bias of what is drawn over the solid scene without laying its
/// depth (an additive mesh, a see-through mesh's soft part), towards the
/// eye, by either shader: such a mesh often lies on another (a glow on a
/// body: the Domains of Dread's `dd_ce3_zombieash`, two skins of the same
/// vertices), and where one of the two is drawn by the game's programs and
/// the other by Moonglow's shader their depths differ by the last bits
/// (the projections and the skinning are reckoned apart), which flickered
/// in patches from frame to frame. The client draws both with one program.
/// 8 steps and one of the depth's slope: the least that measured clean
/// from 1.6 to 150 m was 4 and 1.
pub(crate) const OVERLAY_DEPTH_BIAS: wgpu::DepthBiasState =
    wgpu::DepthBiasState { constant: -8, slope_scale: -1.0, clamp: 0.0 };

/// The depth a mesh solid of its own in an instance drawn see-through (a
/// blueprint about to be placed, a brush's tiles) lays first, alone, by
/// Moonglow's shader ([`Draw::depth_first`]): a little away from the eye,
/// so that its colour drawn after at its own depth, by the game's
/// programs, is not hidden by it. Their depth is worked out apart from
/// Moonglow's (OpenGL's clip space taken to wgpu's), and on some back ends
/// came out a little farther: the ghost's floor was hidden (wgpu's OpenGL
/// back end on Mesa, Direct3D 12 on WARP at one sample).
pub(crate) const DEPTH_FIRST_BIAS: wgpu::DepthBiasState =
    wgpu::DepthBiasState { constant: 8, slope_scale: 1.0, clamp: 0.0 };

/// Moonglow's own shaders, each as wgpu is given it: the frame's uniforms
/// (`frame.wgsl`, [`FrameUniform`]'s fields, the one `Frame` of the three)
/// and its own source.
pub(crate) const LIT_WGSL: &str = concat!(
    "const SAMPLER_BIAS: bool = false;\n",
    include_str!("frame.wgsl"),
    include_str!("shader.wgsl")
);
pub(crate) const LIT_SOFTWARE_GL: &str = concat!(
    "const SAMPLER_BIAS: bool = true;\n",
    include_str!("frame.wgsl"),
    include_str!("shader.wgsl")
);
pub(crate) const PARTICLE_WGSL: &str =
    concat!(include_str!("frame.wgsl"), include_str!("particle.wgsl"));
pub(crate) const LINE_WGSL: &str = concat!(include_str!("frame.wgsl"), include_str!("line.wgsl"));

/// What is left of a grid line's opacity (`Scene::lines`) where the fog is
/// thickest, at its end and past it (`line.wgsl`'s `grid_least`, held
/// equal by a test): from its start the line fades as the ground does,
/// down to this. Chosen from pictures of a Medieval City 2 area (8 to
/// 150 m, day and night, the grid red and faint white): at 0.3 the far
/// lines in the fog band are still there to count tiles by, no longer
/// bright lines standing out of the fog as if hung in the sky.
pub const GRID_LEAST_IN_FOG: f32 = 0.3;

/// The frame's uniforms (`frame.wgsl`'s `Frame`).
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct FrameUniform {
    view: [[f32; 4]; 4],
    proj: [[f32; 4]; 4],
    area_ambient: [f32; 4],
    area_diffuse: [f32; 4],
    area_dir: [f32; 4],
    fog: [f32; 4],
    fog_color: [f32; 4],
    light_params: [f32; 4],
    time: [f32; 4],
    cutaway: [f32; 4],
    cut_plane: [f32; 4],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct LightUniform {
    pos: [f32; 4],
    color: [f32; 4],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct DrawUniform {
    world: [[f32; 4]; 4],
    normal_matrix: [[f32; 4]; 4],
    diffuse: [f32; 4],
    ambient: [f32; 4],
    emissive: [f32; 4],
    params: [f32; 4],
    material: [f32; 4],
    maps: [f32; 4],
    maps2: [f32; 4],
    spec_color: [f32; 4],
    extra: [f32; 4],
    water: [f32; 4],
    effect: [f32; 4],
    uv_turn: [f32; 4],
    light_count: [u32; 4],
}

/// How a draw blends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Pass {
    /// The skybox and its horizon fade: first, both sides of each face, at
    /// the far plane.
    Sky,
    SkyFade,
    Opaque,
    /// A see-through mesh's solid parts (what is nearly opaque of it),
    /// which hide what is behind them.
    Blend,
    /// The rest of a see-through mesh, over everything solid, back to
    /// front, hiding nothing: drawn with it, an edge or a pane that came
    /// before what is behind it kept that from showing (a plant's soft
    /// edge before the ground: the water under the ground showed).
    Fringe,
    Additive,
}

impl Pass {
    const ALL: [Pass; 6] =
        [Pass::Sky, Pass::SkyFade, Pass::Opaque, Pass::Blend, Pass::Fringe, Pass::Additive];

    fn sky(self) -> bool {
        matches!(self, Pass::Sky | Pass::SkyFade)
    }

    /// Whether the pass writes its depth. (A see-through mesh's soft part
    /// lays its depth too, as the client's does: what is drawn after it
    /// behind it, shiny water, particles, the same mesh's farther faces, is
    /// hidden: `soft::reading_soft_depth`.)
    fn depth_write(self) -> bool {
        !self.sky() && self != Pass::Additive
    }

    /// The pass's depth test ([`depth_compare`]).
    fn depth_compare(self) -> wgpu::CompareFunction {
        depth_compare(self.sky())
    }
}

/// How a scene's draw tests the depth. The sky and its fade are the first
/// draws on a cleared depth, so nothing is in front of them, and test none
/// (they write none either): with LessEqual there, a farther mesh now and
/// then showed through a nearer one on RADV (`docs/log.md`, 2026-11-30).
pub(crate) fn depth_compare(sky: bool) -> wgpu::CompareFunction {
    if sky { wgpu::CompareFunction::Always } else { wgpu::CompareFunction::LessEqual }
}

mod kept;
pub(crate) mod selection;
pub use kept::{STALE_TEXTURES_KEPT, STALE_TEXTURES_KEPT_INTEGRATED, TextureMemory};
mod pictures;
use pictures::{PictureKey, Pictures};
mod values;

/// A texture as the renderer uses it, by the name it is asked for: its
/// image, which other names may share, and what goes by the name.
#[derive(Debug)]
struct TextureEntry {
    picture: Arc<Picture>,
    /// The alpha mean of the image of its own name, where an MTR has that
    /// name too ([`own_image_mean`]); 1 without such an image or MTR.
    own_mean: f32,
}

impl std::ops::Deref for TextureEntry {
    type Target = Picture;

    fn deref(&self) -> &Picture {
        &self.picture
    }
}

impl TextureEntry {
    /// What tells its image from the others held: the same for the names
    /// that share it.
    fn image(&self) -> usize {
        Arc::as_ptr(&self.picture) as usize
    }
}

/// An image on the GPU and what it and its TXI say, whatever the names it
/// is read by ([`Pictures`]).
#[derive(Debug)]
struct Picture {
    gpu: GpuTexture,
    /// What it takes on the GPU, bytes.
    bytes: u64,
    /// When it was last looked up ([`kept::Kept`]'s seconds), by any of
    /// its names: by a material made of it, or by a draw.
    used: std::sync::atomic::AtomicU32,
    /// Its alpha means something: an alpha channel with texels below
    /// opaque in it (a 32-bit picture all opaque has none, as the game
    /// takes it), or a BioWare DDS's alpha mean below 1.
    alpha: bool,
    /// The game cuts a mesh by it (`NO_DISCARD` 0): it has alpha, or its
    /// TXI's `alphamean` is below 1 (that decides, where given).
    cut: bool,
    /// Its alpha mean as the client takes it ([`client_alpha_mean`]):
    /// tiles' and static placeables' see-through meshes are drawn by it.
    alpha_mean: f32,
    blending: Blending,
    env: Option<String>,
    decal: bool,
    clamp: (bool, bool),
    filtering: Filtering,
    /// A cube map (six faces).
    cube: bool,
    /// It ripples (the game's water): how far, and how fast.
    ripple: Option<(f32, f32)>,
    /// It is water (`bumpmaptexture shinywater`): waves cross it.
    water: bool,
    /// Compressed shiny water with the rippling procedure. The fallback
    /// uses its gray color and the original picture's coarsest alpha.
    gray_water: bool,
}

/// Whether the game's shiny water is drawn with its own programs
/// (`vswater`/`fswater`, which the client draws it with) where the game's
/// shaders are on and the target has its framebuffer copies
/// ([`Renderer::render_targets`]; `docs/framebuffer-proposal.md`): on.
/// `fswater` sees what lies under the water through the copies
/// (`texFBColor`, `texFBDepth`), and is closer to the client than
/// Moonglow's own water (`surfaces_in_the_client`'s far water 10.9 of 255
/// against 12.6, TDoD's fountain 10.6 against 11.7). Moonglow's own draws
/// it with the switch off, without the copies, or where `fswater` fails.
pub const GAME_WATER: bool = true;

/// Texture slots: diffuse, normal, specular, roughness, height,
/// self-illumination; then a custom shader's, `texture6` to `texture10`
/// (an MTR binds up to 11, nwn.wiki's MTR page), of which Moonglow's own
/// shader reads the two a known custom shader reads ([`Effect`]): an
/// alpha mask or lightmap, and a flow map. A builder's tinting shader
/// reads its tint maps and palette from `texture7` to `texture10`: with
/// the last three left white, every body it tinted was drawn white.
pub(crate) const SLOTS: usize = 11;
/// The slots the stock shaders read (the rest are a custom shader's).
const STOCK_SLOTS: usize = 6;

/// What a custom shader Moonglow knows does, drawn by Moonglow's own
/// shader (it runs none of the game's or a tileset's): the
/// `vertexalpha_vs`/`vertexalpha_fs` pair community tilesets ship. It
/// multiplies the model's vertex colors in (baked shading), takes the
/// alpha from the vertex color or from a mask on the second texture
/// coordinates (`texture6`: layers blended into each other), or multiplies
/// that texture in as a lightmap (`fLightmapMode`), and slides the texture
/// along a flow map (`texture7`, `fSlideSpeed`: lava, water).
///
/// And the `mzlm_vs`/`mzlm_fs` pair NWN Mapper's exports name: a baked
/// lightmap (`texture7`, on the second texture coordinates) multiplied in
/// where `LightmapON` is set. Its source is not at hand: this is what the
/// exporter's materials and its own description say of it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Effect {
    /// The vertex colors are baked shading (and the layer's alpha).
    colors: bool,
    slide_speed: f32,
    shadow_reduction: f32,
    shadow_brightening: f32,
    lightmap: bool,
    /// The MTR's `transparency`: drawn blended.
    blend: bool,
}

/// The custom fragment shaders drawn as [`Effect`]s, by the start of their
/// names.
const EFFECT_SHADERS: [&str; 2] = ["vertexalpha", "mzlm"];

/// How a texture is sampled, by its image's TXI (read from the client,
/// `client_render`'s `filter_run`, 2026-12-01: an MTR's own TXI says
/// nothing of it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(crate) enum Filtering {
    /// Linear, between levels too, with anisotropy.
    #[default]
    Linear,
    /// `filter 0`: the nearest texel, near and far, of the nearest level
    /// (its levels are kept unless `mipmap 0` is there too).
    Nearest,
    /// `mipmap 0` alone: linear near, the nearest texel far (of the one
    /// level it has).
    NearestFar,
}

impl Filtering {
    fn of(txi: &mg_image::txi::Txi) -> Filtering {
        match (txi.filter(), txi.mipmap()) {
            (false, _) => Filtering::Nearest,
            (true, false) => Filtering::NearestFar,
            (true, true) => Filtering::Linear,
        }
    }
}

/// How far the textures' samplers filter anisotropically: the most samples
/// a texel is taken from on a surface seen at a slant
/// ([`Renderer::set_anisotropy`]). The game's settings.tml key
/// `graphics.video.anisotropic-filtering.mode` takes the same five values
/// ([`Anisotropy::from_mode`]). 8× by default, as Moonglow has drawn since
/// its samplers took anisotropy. Only textures filtered linearly near, far
/// and between levels take it (wgpu refuses it otherwise): a TXI's
/// `filter 0` or `mipmap 0` samples one texel whatever this is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Anisotropy {
    /// None: one sample, as the game's mode 1 (its default).
    X1,
    X2,
    X4,
    /// Moonglow's default.
    #[default]
    X8,
    X16,
}

impl Anisotropy {
    /// Every value, from the least.
    pub const ALL: [Anisotropy; 5] =
        [Anisotropy::X1, Anisotropy::X2, Anisotropy::X4, Anisotropy::X8, Anisotropy::X16];

    /// The sampler's anisotropy clamp: 1, 2, 4, 8 or 16.
    pub fn clamp(self) -> u16 {
        match self {
            Anisotropy::X1 => 1,
            Anisotropy::X2 => 2,
            Anisotropy::X4 => 4,
            Anisotropy::X8 => 8,
            Anisotropy::X16 => 16,
        }
    }

    /// The value of a mode as the game's settings.tml writes it
    /// (`graphics.video.anisotropic-filtering.mode`: 1, 2, 4, 8 or 16);
    /// `None` for any other number.
    pub fn from_mode(mode: u16) -> Option<Anisotropy> {
        Anisotropy::ALL.into_iter().find(|a| a.clamp() == mode)
    }
}

/// The shader quality the game's programs are assembled with: their
/// preamble's `SHADER_QUALITY_MODE` ([`Renderer::set_shader_quality`]), as
/// the game's settings.tml key `graphics.general.shader-quality` sets it
/// ([`ShaderQuality::from_setting`]). High by default, as Moonglow has
/// always made them. Moonglow's own shaders are not changed by it: they
/// draw as High does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ShaderQuality {
    /// Mode 0: no per-pixel lighting, no specular Fresnel, particles not
    /// faded where they meet what lies behind them.
    Minimal,
    /// Mode 1: the game's default ("Performance"). INFERRED from two
    /// readings of the client (particles faded, which needs a mode above
    /// 0; light not softened, which a mode above 1 does), not read
    /// directly.
    Performance,
    /// Mode 2: "High Quality", lights softened past the terminator.
    #[default]
    High,
}

impl ShaderQuality {
    /// Every value, from the least.
    pub const ALL: [ShaderQuality; 3] =
        [ShaderQuality::Minimal, ShaderQuality::Performance, ShaderQuality::High];

    /// The preamble's `SHADER_QUALITY_MODE`: 0, 1 or 2.
    pub fn mode(self) -> u8 {
        match self {
            ShaderQuality::Minimal => 0,
            ShaderQuality::Performance => 1,
            ShaderQuality::High => 2,
        }
    }

    /// The value of the game's settings.tml string: "High Quality" is
    /// High, "Performance" is Performance, and any other string is
    /// Minimal (a quality the client doesn't know, "Medium", drew
    /// particles as mode 0 draws them).
    pub fn from_setting(setting: &str) -> ShaderQuality {
        match setting.trim() {
            "High Quality" => ShaderQuality::High,
            "Performance" => ShaderQuality::Performance,
            _ => ShaderQuality::Minimal,
        }
    }
}

/// A material's sampler: clamping, and how it filters.
type Sampling = ((bool, bool), Filtering);

/// What a material's sampler is made with: `sampling`'s clamping and
/// filtering, and `anisotropy` where it filters linearly in all three
/// (wgpu refuses anisotropy otherwise).
fn sampler_descriptor(
    sampling: Sampling,
    anisotropy: Anisotropy,
) -> wgpu::SamplerDescriptor<'static> {
    let (clamp, filtering) = sampling;
    use wgpu::{FilterMode as F, MipmapFilterMode as M};
    let (mag_filter, min_filter, mipmap_filter, anisotropy_clamp) = match filtering {
        Filtering::Linear => (F::Linear, F::Linear, M::Linear, anisotropy.clamp()),
        Filtering::Nearest => (F::Nearest, F::Nearest, M::Nearest, 1),
        Filtering::NearestFar => (F::Linear, F::Nearest, M::Nearest, 1),
    };
    let mode = |c| if c { wgpu::AddressMode::ClampToEdge } else { wgpu::AddressMode::Repeat };
    wgpu::SamplerDescriptor {
        label: Some("texture"),
        address_mode_u: mode(clamp.0),
        address_mode_v: mode(clamp.1),
        mag_filter,
        min_filter,
        mipmap_filter,
        anisotropy_clamp,
        ..Default::default()
    }
}

/// A material bind group's key: the slots' textures, the environment map,
/// its sampler (the first texture's).
type MaterialKey = ([Option<String>; SLOTS], String, Sampling);

/// A material's content, for the order its draws are drawn in: its slots'
/// names (a number 0 for a slot of none, else 1 and the name), its
/// environment map and its sampler.
pub(crate) fn material_content(key: &MaterialKey) -> u64 {
    let names = key.0.iter().fold(crate::game::Content::new(), |c, name| match name {
        None => c.number(0),
        Some(n) => c.number(1).text(n),
    });
    let ((u, v), filtering) = key.2;
    let content = names.text(&key.1).number(u.into()).number(v.into());
    // (A linear one's is what it was before there were others: the order
    // its draws are in stays.)
    match filtering {
        Filtering::Linear => content,
        other => content.number(other as u64),
    }
    .value()
}

/// What a mesh's textures and MTR resolve to.
#[derive(Debug, Default)]
struct Slots {
    /// Per slot, the texture name to load.
    names: [Option<String>; SLOTS],
    /// The MTR they resolve to (lower case), if any.
    mtr: Option<String>,
    /// Whether that MTR's own TXI (of its name, `name.txi` beside
    /// `name.mtr`) says `blending punchthrough`: a mesh whose bitmap
    /// names the MTR is a cut-out by it ([`Renderer::surface`]). Read
    /// with the slots, once a material, not once a surface.
    mtr_cut: bool,
    /// MTR parameters (0: none).
    specularity: f32,
    /// How far a custom pair may offset the mesh, meters: the largest of
    /// its MTR's `…Offset…` parameters ([`crate::game::offset_of`]).
    offset: f32,
    roughness: f32,
    metallicness: f32,
    displacement_offset: f32,
    displacement_multiplier: f32,
    /// MTR `CustomSpecularColor`, linear.
    specular_color: Option<glam::Vec3>,
    /// The game's normal-mapped shader variant (`_nm`): a render hint, the
    /// model's or the MTR's. Without one the game draws `fslit`, which reads
    /// no map beyond the diffuse texture (read from the client): the maps
    /// are left out.
    normal_variant: bool,
    /// Lit as the game's normal-mapped programs light (Moonglow's own
    /// shader's `_nm` lighting: no light softened past the terminator, a
    /// light the surface itself faces away from left out): as
    /// [`Slots::normal_variant`], or for a custom pair as its fragment
    /// program defines (`NORMAL_MAP 1`, as `fslit_nm` and Heed's
    /// `fhss_skintile` do), with a render hint or without, as the game
    /// lights it (`heed_interior_look` in `client_render.rs`).
    lit_normal_mapped: bool,
    /// A known custom shader's doings.
    effect: Option<Effect>,
    /// The fragment shader the MTR names has the environment map switched
    /// off (`#define ENVIRONMENT_MAP 0`, as the game's `fslit_nm` has): the
    /// object's environment map is not reflected, and the texture's alpha
    /// is left to the MTR's `transparency`.
    no_env: bool,
    /// The MTR's `transparency`: the mesh is blended.
    transparency: bool,
    /// The MTR's `sample_framebuffer` (1 or 2): a solid mesh drawn after
    /// the framebuffer's copy is made, as the engine draws it (after the
    /// shadows), whether or not its programs read the copy (The Domains
    /// of Dread's two flow materials' don't).
    late: bool,
    /// The MTR's `parameter`s, which the game's shaders take by name.
    params: Vec<(String, mg_image::mtr::Param)>,
    /// The program pair the MTR names (`customshaderVS` and `FS`, both):
    /// drawn with it where the game's shaders are on
    /// ([`Renderer::game_shaders`]).
    custom: Option<(String, String)>,
    /// The MTR names a geometry program (`customshaderGS`) beside its pair,
    /// which wgpu has no stage for: drawn with Moonglow's own shader. (One
    /// named alone is ignored, as the client ignores it.)
    geometry: Option<String>,
    /// The MTR's `twosided`: its faces are drawn from behind too. Nothing
    /// else shows a face's back in the game: not a cut-out texture
    /// (`blending punchthrough`), not `decal` (seen in the client:
    /// `cutouts_look` in `client_render.rs`).
    twosided: bool,
}

/// `m_texture` for a mesh of an instance: a tile's texture turned with it
/// where the mesh asks (`rotatetexture 1`), by the tile's turn; else the
/// identity ([`crate::Instance::tile`]).
fn texture_turn(inst: &Instance, mat: &crate::model::Material) -> Mat4 {
    if !(inst.tile && mat.rotate_texture) {
        return Mat4::IDENTITY;
    }
    let x = inst.transform.x_axis;
    Mat4::from_rotation_z(x.y.atan2(x.x))
}

/// Whether a texture's alpha means something ([`Picture::alpha`]): an
/// alpha channel, with texels below opaque where they can be read (RGBA8
/// pictures: TGA, PLT; a BioWare DDS by its alpha mean).
fn alpha_in(t: &mg_image::Texture) -> bool {
    if !t.has_alpha {
        return false;
    }
    if let Some(mean) = t.alpha_mean {
        return mean < 1.0;
    }
    match (t.format, t.mips.first()) {
        (mg_image::Format::Rgba8, Some(level)) => {
            level.as_chunks::<4>().0.iter().any(|p| p[3] < 255)
        }
        _ => true,
    }
}

/// A texture's alpha mean as the client takes it (`CAurTextureBasic`
/// +0x30, read from its code and confirmed by running it:
/// `docs/findings.md`, "Static placeables' see-through meshes go by their
/// textures' alpha means"). A PLT's is 0.5 (`ConstructImage`); a BioWare
/// DDS's its header's (read with the image, after the TXI, so over a TXI
/// `alphamean`); else a TXI's `alphamean`; else, of a picture stored
/// uncompressed, the mean of its texels' alpha (`ImageGetAlphaMean`: an
/// `f32` sum of each over 255, in order, by their count; 1 without an
/// alpha channel); of a compressed one, 0.5 with an alpha channel (DXT3,
/// DXT5), else 1.
fn client_alpha_mean(t: &mg_image::Texture, txi: &mg_image::txi::Txi, plt: bool) -> f32 {
    if plt {
        return 0.5;
    }
    if let Some(header) = t.alpha_mean {
        return header;
    }
    if let Some(mean) = txi.alpha_mean() {
        return mean;
    }
    match (t.format, t.mips.first()) {
        (mg_image::Format::Rgba8, Some(level)) if t.has_alpha => {
            let texels = level.as_chunks::<4>().0;
            let sum = texels.iter().fold(0f32, |s, p| s + f32::from(p[3]) / 255.0);
            if texels.is_empty() { 0.0 } else { sum / texels.len() as f32 }
        }
        (mg_image::Format::Bc2 | mg_image::Format::Bc3, _) => 0.5,
        _ => 1.0,
    }
}

/// Whether a fragment shader's source switches the environment map off.
fn env_switched_off(source: &str) -> bool {
    defines(source, "ENVIRONMENT_MAP", "0")
}

/// Whether a shader's source has `#define name value`.
fn defines(source: &str, name: &str, value: &str) -> bool {
    source.lines().any(|l| {
        let mut words = l.split_whitespace();
        words.next() == Some("#define") && words.next() == Some(name) && words.next() == Some(value)
    })
}

/// The key of a mesh's slots: MDL bitmap and texture1–3, MTR name, render
/// hint.
type SlotKey = (Option<String>, [Option<String>; 3], Option<String>, bool);

/// What a mesh is drawn with, for an instance of its model: its textures
/// as the instance's renames, colours and environment map leave them, and
/// what they say of how to draw it. Worked out when a model is first seen
/// so dressed and kept ([`Renderer::surfaces`]): looked up by name for
/// every mesh of every frame, it was a fifth of drawing a large area.
#[derive(Debug)]
struct Surface {
    slots: Arc<Slots>,
    /// The slots whose texture there is.
    bound: [bool; SLOTS],
    /// Whether there is a diffuse texture, and its own: how it blends,
    /// whether it is a decal, its ripples and whether it is water.
    textured: bool,
    blending: Blending,
    decal: bool,
    ripple: Option<(f32, f32)>,
    water: bool,
    /// The texture's alpha makes the mesh see-through (not when it is an
    /// environment map's reflectivity).
    has_alpha: bool,
    /// The game cuts it by its texture's alpha (`NO_DISCARD` 0, with the
    /// draw's own reasons: [`crate::game::no_discard`]).
    cut: bool,
    /// Its texture's alpha mean as the client takes it
    /// ([`Picture::alpha_mean`]; 1 untextured).
    alpha_mean: f32,
    /// What chooses the game's stock pair for it.
    traits: crate::game::Traits,
    /// It reflects an environment map, and that is a cube map.
    reflects: bool,
    env_cube: bool,
    /// Its bind group, in [`Renderer::groups`].
    material: u32,
    /// Shiny water's bind group for `fswater`, and whether its map is a
    /// cube: the area's map, as every lit mesh's without one of its own
    /// (read from the client: its `bumpyshinytexture` cube is not bound),
    /// where Moonglow's own water reflects that cube.
    water_material: Option<(u32, bool)>,
    /// The mesh's ambient, diffuse and self-illumination colors, linear
    /// (worked out for every mesh of every frame, they were seen).
    linear: [Vec3; 3],
    /// As [`Picture::gray_water`]. Both shader paths bind the original image.
    gray_water: bool,
    /// Only the built-in shader can ignore the mask without an opaque copy.
    missing_opaque: bool,
}

/// What a model's [`Surface`]s are kept by: the model, and of the
/// instance its texture renames, its environment map (and whether that
/// is its own `default`'s: [`Instance::env_map_default`]) and its PLT
/// colours (the first two by number: [`Renderer::names`],
/// [`Renderer::renames`]), and the scene's environment map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct SurfaceKey {
    model: u64,
    renames: u32,
    /// The object's texture replacements ([`Instance::replaced`]).
    replaced: u32,
    env: u32,
    env_default: bool,
    suppress_reflections: bool,
    /// Only external shaders need an actual opaque texture.
    opaque_mask: bool,
    scene_env: u32,
    plt: Option<[u8; 10]>,
}

/// How many instances a scene has before its sun's shadows are planned on
/// a thread of their own, beside its meshes' draws.
const PLAN_APART: usize = 64;

/// How many solid draws of the game's programs a frame has before they are
/// sorted on a thread of their own, beside the others.
const SORT_APART: usize = 2048;

/// How many models' surfaces are kept before they are worked out anew.
const SURFACES_KEPT: usize = 16_384;

/// One draw, ready to sort.
#[derive(Clone, Copy)]
struct Draw<'a> {
    pass: Pass,
    /// Drawn from behind too ([`Slots::twosided`]).
    twosided: bool,
    depth: f32,
    hint: u32,
    /// A see-through mesh's draw among the others (one of mesh `alpha`
    /// under 1, drawn in one part, or a see-through mesh's soft part):
    /// where it comes ([`see_through_order`]); [`UNORDERED`] for any other
    /// draw.
    order: u16,
    /// Its mesh's place in its model: the order of an object's
    /// see-through meshes among themselves.
    nth: u16,
    /// Its uniforms' place among the frame's.
    uniform: u32,
    /// Its material's bind group, in [`Renderer::groups`].
    material: u32,
    mesh: &'a crate::model::GpuMesh,
    /// Replaced vertices: their bytes in the frame's dynamic buffer, from
    /// and to.
    dynamic: Option<(u64, u64)>,
    /// Drawn with the game's shaders: which of the frame's see-through
    /// game draws it is.
    game: Option<u32>,
    /// That draw's [`crate::game::GameDraw::batch_key`] (looked up there
    /// for every draw, it was a twentieth of a large area's frame).
    game_batch: Option<(u32, u32)>,
    /// Its box in the scene, on the screen for a see-through one (`None`
    /// for a mesh that leaves its box: a skinned or animated one, and the
    /// sky), and which of the frame's instances it is of: for putting draws
    /// of one mesh together ([`crate::batch`]).
    bounds: Option<Bounds>,
    instance: u32,
    selected: bool,
    /// A solid draw the sun's shadows fall on: drawn before the others,
    /// the shadows laid between.
    receives: bool,
    /// A see-through draw of the game's that reads the framebuffer's copy
    /// (shiny water with `transparencyhint`, a material's
    /// `sample_framebuffer`), both its parts: after the copy, which is
    /// made after the other see-through meshes, their soft parts too.
    late: bool,
    /// Moonglow's own shiny water (the Shaders switch off, or the game's
    /// water off): solid, or with `transparencyhint` (most stock tiles')
    /// or of mesh `alpha` under 1 (ttu01's: read of code alone),
    /// but drawn after the see-through meshes' soft parts and the shadows,
    /// as the client draws its water, so that a soft part in front of it
    /// hides it and it takes no shadow (`soft::reading_soft_depth`,
    /// `shadows_on_see_through`, `batch10_static_against_soft`'s pair 16 in
    /// `client_render`). Both parts of an instance drawn whole, and the
    /// rippling DDS of a placement preview, whose floor must show through.
    after_soft: bool,
    /// The depth alone of a mesh solid of its own in an instance drawn
    /// see-through, laid before the rest is drawn, by its own pipeline
    /// ([`DEPTH_FIRST_BIAS`]).
    depth_first: bool,
}

/// [`Draw::order`] of a draw that is not a mesh of `alpha` under 1 drawn
/// in one part.
const UNORDERED: u16 = u16::MAX;

/// The order among themselves of the see-through meshes, as the client
/// draws them in the pictures the rule was made from
/// (`batch10_soft_kinds_in_a_model` and `batch10_static_against_soft` in
/// `client_render.rs`, test cards only; `see_through_fresh` since, the findings'
/// "See-through meshes of every kind go in one list"): the meshes of
/// mesh `alpha` under 1 (drawn in one part) and the soft parts of those of
/// a see-through texture, in one list. A tile's or a static placeable's
/// first (`Some`, its texture's alpha mean; where its bitmap names an
/// MTR, the mean of the image of the bitmap's own name, 1 without one),
/// by the mean, the highest first, whichever tile or placeable holds it
/// and whatever kind of see-through it is; the client draws its static
/// geometry's meshes by texture (`Scene::AddPartsToDrawBuckets` walks
/// `meshbuckets` in `AurTextureGetOrdering`'s order, the textures sorted by
/// alpha mean, the highest first) into the draw buckets before the
/// dynamic objects' (`batch9_static_alpha_mean` and
/// `batch9_static_tile_alpha_mean`). Those of one mean keep the depth's
/// order (the client leaves textures of one mean to `std::sort` over its
/// whole static texture list, an order Moonglow can't know). Then the
/// dynamic objects', by where each object stands, the farthest first,
/// and an object's own meshes in its model's order, those with
/// `transparencyhint` after the others (and grass's by its own depth).
fn see_through_order(sorted: bool, static_mean: Option<f32>) -> u16 {
    match (sorted, static_mean) {
        (false, _) => UNORDERED,
        // (Means of 0 to 2 in 15 bits, the highest the smallest.)
        (true, Some(mean)) => 0x7FFF - (mean.clamp(0.0, 2.0) * 16383.5) as u16,
        (true, None) => DYNAMIC,
    }
}

/// [`Draw::order`] of a dynamic object's see-through draw.
const DYNAMIC: u16 = 0x8000;

/// How many elements libstdc++'s `std::sort` leaves to its insertion
/// sort (`_S_threshold`): so many or fewer keep their order.
const STD_SORT_THRESHOLD: usize = 16;

/// The order libstdc++'s `std::sort` puts elements of `keys` in, the
/// smallest first (each place's element, by its place before): its
/// introsort (the pivot the median of the first after the front, the
/// middle and the last, swapped to the front; the rest partitioned from
/// both ends inwards, so that elements of one key are moved past each
/// other), then an insertion sort. 16 or fewer keep the order of those of
/// one key. The client sorts a dynamic object's meshes with
/// `transparencyhint` so, by it (`batch10_see_through_confirmed`: of 20 of
/// one hint, the 2nd drawn after the 3rd and the 19th after the 20th, as
/// this order has them, the 1st before the 2nd and the 11th before the
/// 12th). (Past the depth limit, where it would sort by a heap, a stable
/// sort stands in: a heap is reached only by a pivot that keeps choosing
/// badly, which keys of a few values don't.)
fn std_sort_order(keys: &[u32]) -> Vec<usize> {
    fn introsort(a: &mut [(u32, usize)], depth: u32) {
        let mut a = a;
        let mut depth = depth;
        while a.len() > STD_SORT_THRESHOLD {
            if depth == 0 {
                a.sort_by_key(|e| e.0);
                return;
            }
            depth -= 1;
            let (mid, last) = (a.len() / 2, a.len() - 1);
            let (x, y, z) = (a[1].0, a[mid].0, a[last].0);
            let median = if x < y {
                if y < z {
                    mid
                } else if x < z {
                    last
                } else {
                    1
                }
            } else if x < z {
                1
            } else if y < z {
                last
            } else {
                mid
            };
            a.swap(0, median);
            let pivot = a[0].0;
            let (mut lo, mut hi) = (1, a.len());
            let cut = loop {
                while a[lo].0 < pivot {
                    lo += 1;
                }
                hi -= 1;
                while pivot < a[hi].0 {
                    hi -= 1;
                }
                if lo >= hi {
                    break lo;
                }
                a.swap(lo, hi);
                lo += 1;
            };
            let (low, high) = std::mem::take(&mut a).split_at_mut(cut);
            introsort(high, depth);
            a = low;
        }
    }
    let mut a: Vec<(u32, usize)> = keys.iter().copied().zip(0..).collect();
    let n = a.len();
    if n > 1 {
        introsort(&mut a, 2 * n.ilog2());
        // (The insertion sort: of one key, none moved.)
        for i in 1..n {
            let mut j = i;
            while j > 0 && a[j].0 < a[j - 1].0 {
                a.swap(j, j - 1);
                j -= 1;
            }
        }
    }
    a.into_iter().map(|e| e.1).collect()
}

/// Puts each dynamic object's see-through draws with `transparencyhint`
/// in the client's order among themselves ([`std_sort_order`]) where
/// it has more than [`STD_SORT_THRESHOLD`] of them: their [`Draw::nth`]
/// made their places in it. (An object's draws come together; the
/// framebuffer's readers, drawn after its copy, are left out.)
fn in_client_hint_order(draws: &mut [Draw<'_>]) {
    let mut start = 0;
    while start < draws.len() {
        let instance = draws[start].instance;
        let end = start + draws[start..].iter().take_while(|d| d.instance == instance).count();
        let mut hinted: Vec<usize> = (start..end)
            .filter(|&k| draws[k].order == DYNAMIC && draws[k].hint > 0 && !draws[k].late)
            .collect();
        if hinted.len() > STD_SORT_THRESHOLD {
            hinted.sort_by_key(|&k| draws[k].nth);
            let keys: Vec<u32> = hinted.iter().map(|&k| draws[k].hint).collect();
            for (place, was) in std_sort_order(&keys).into_iter().enumerate() {
                draws[hinted[was]].nth = place as u16;
            }
        }
        start = end;
    }
}

/// A mesh's pipeline of the game's programs, and a see-through one's
/// fringe's.
type GamePipelines = (Arc<crate::game::GamePipeline>, Option<Arc<crate::game::GamePipeline>>);

/// A mesh the game's shaders drew, and with what
/// ([`Renderer::game_programs`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameProgram {
    /// The model's name and the mesh's node's.
    pub model: String,
    pub node: String,
    /// The program pair, and the preamble's `NO_DISCARD`.
    pub vs: String,
    pub fs: String,
    pub no_discard: bool,
}

/// What [`GamePipelines`] are kept by ([`Renderer::game_pipelines`]).
type GamePipelinesKey = (
    usize,
    crate::game::LightVariant,
    crate::game::Traits,
    bool,
    bool,
    bool,
    bool,
    crate::game::GamePass,
);

/// The tile run's hypotheses of how the client gives a tile's meshes of one
/// texture their alpha at night (item 6, paper A; first written for the tile
/// run on branch tile-order-run). Hidden, for the client-render tests only:
/// [`TileBucket::Today`], the default, draws as every other render does.
#[doc(hidden)]
#[derive(Debug, Clone, PartialEq, Default)]
pub enum TileBucket {
    /// Each model's meshes of the same textures with its first one's alpha,
    /// animated or not (`model::buckets`): Moonglow's reading (A1, B1).
    #[default]
    Today,
    /// No bucket on the tiles of these models (lower case): each mesh its
    /// own alpha (A0: the stock tiles, not the run's own control tile,
    /// whose cards the client was read to bucket).
    Own { models: Vec<String> },
    /// A mesh whose alpha an animation keys now, or whose bucket's first
    /// mesh's is, takes its own alpha, animated (B0); still meshes keep
    /// their bucket.
    OwnAnimated,
    /// A bucket of more than one mesh with its first mesh's alpha as the
    /// model has it, its animation's alpha left out (B2; B3 draws the same
    /// on the run's tiles, told apart by the run's control C4).
    File,
    /// Every tile's mesh naming `texture` with `alpha`, whatever its model:
    /// one bucket for the area, its first mesh's alpha (Aa, Ab).
    Area { texture: String, alpha: f32 },
}

#[derive(Debug)]
pub struct Renderer {
    /// Where `Some`, each frame lists there the program pairs the game's
    /// shaders chose for the meshes they draw (for comparing with the
    /// client's choice: `program_choice_in_the_client`).
    pub game_programs: Option<Vec<GameProgram>>,
    /// Lit meshes are drawn with the game's own shaders (`vslit`/`fslit`
    /// and their variants, compiled from the assets' `.shd`) where they
    /// can be, Moonglow's own shader drawing the rest and any whose
    /// program doesn't compile (`docs/shaders-proposal.md`, M1). Off by
    /// default.
    pub game_shaders: bool,
    /// How tiles' meshes of one texture take their alpha: as the client
    /// does by Moonglow's reading ([`TileBucket::Today`], the default), or
    /// by one of the tile run's hypotheses (item 6, paper A's tests only).
    #[doc(hidden)]
    pub tile_bucket: TileBucket,
    /// Shiny water is drawn by the game's `vswater`/`fswater` too, where
    /// the game's shaders are on ([`GAME_WATER`] by default: on; off,
    /// Moonglow's own water, for comparing).
    pub game_water: bool,
    /// The game's programs are compiled, and their pipelines made, while
    /// the frames go on (a view drawn again and again: the area view, the
    /// model viewer), a mesh drawn with Moonglow's own shader until its
    /// pipeline is ready ([`Drawn::game_pending`]); off, a frame waits for
    /// them (a picture drawn once: a thumbnail, a preview, a test). Off by
    /// default.
    pub game_background: bool,
    /// Particles fade where they meet what lies behind them (the game's
    /// `particleSoftness`, through the framebuffer's depth copy), as in
    /// the client. On by default; off, for comparing.
    pub soft_particles: bool,
    /// The draw that fills a target's framebuffer copies
    /// ([`crate::framebuffer`]), made the first time one is filled.
    copier: Option<crate::framebuffer::Copier>,
    /// What draws and reads the shadow maps ([`crate::shadow`]), made at
    /// the first frame with shadows.
    shadow_maps: Option<crate::shadow::ShadowMaps>,
    /// The shadows are the game's own kind, stencil shadow volumes
    /// (`crate::volume`: the area view's Shadows quality High), where
    /// on; off (the default), a shadow map stands in for them (Fast:
    /// cheaper, its edges a texel of the map wide).
    pub shadow_volumes: bool,
    /// The stencil volumes' pipelines and the meshes' volumes, made at the
    /// first frame with [`Renderer::shadow_volumes`].
    volumes: Option<crate::volume::ShadowVolumes>,
    /// The meshes' shadow volumes not made yet are made apart from the
    /// frames, on threads of their own, a caster casting nothing until its
    /// volume is ([`Drawn::volumes_pending`]): a large area's first frame
    /// with High made them for 20 ms. Off (pictures drawn once, tests),
    /// a frame makes them. Off by default.
    pub volumes_apart: bool,
    /// At High ([`Renderer::shadow_volumes`]), the creatures casting the
    /// lights' shadows (those of [`crate::Instance::casts_light_shadows`]
    /// not [`crate::Instance::light_shadow_capped`]) are capped as the
    /// placeables and doors are: only the [`crate::MAX_CAPPED_LIGHT_SHADOWS`]
    /// nearest each casting light cast its shadow, a budget of their own
    /// beside the placeables' (a creature never takes a placeable's place,
    /// nor one walking up switches a crate's shadow off). A cost cut for a
    /// game client's crowds (the owner's ruling of 2026-11-29, Moonglow
    /// Client's alone), not the game's rule: of twelve commoners round a
    /// lamp, ten were read casting in the client and two could not be
    /// read (`batch10_casting_lights`, `creature_ring`). Off by default: the
    /// toolset casts every one.
    pub cap_creature_light_shadows: bool,
    /// Nothing is made apart while it is on ([`Renderer::hold_volumes`]).
    volumes_held: Arc<std::sync::atomic::AtomicBool>,
    /// Shiny water is drawn by the game's programs this frame: they are
    /// on, [`Renderer::game_water`], and the target has its copies.
    water_now: bool,
    game: crate::game::GameShaders,
    /// The pipelines of each mesh's slots ([`Renderer::game_pipelines`]): by
    /// the slots (their place), what chooses its stock pair, its
    /// `NO_DISCARD`, keyholing, skinning, tangents and pass.
    game_pipelines: crate::game::Fast<GamePipelinesKey, Option<GamePipelines>>,
    /// The program pair's key of each of a mesh's slots whose pipeline is
    /// still being made: asked for with it each frame until it is, not
    /// worked out again (its two names, written anew for every such mesh
    /// of every frame while an area's programs compile).
    game_keys_pending: crate::game::Fast<GamePipelinesKey, crate::game::PipelineKey>,
    /// Each material's key, by its place among [`Renderer::groups`] (`None`: freed slot).
    material_keys: Vec<Option<MaterialKey>>,
    /// Each one's content ([`material_content`]): the order its draws are
    /// drawn in.
    material_contents: Vec<u64>,
    /// Draws of one mesh are drawn as instances of one draw (on; off,
    /// each is drawn by itself, in the order they came in: to compare).
    pub instancing: bool,
    color_format: wgpu::TextureFormat,
    sample_count: u32,
    frame_layout: wgpu::BindGroupLayout,
    material_layout: wgpu::BindGroupLayout,
    /// By pass, whether the mesh is skinned and whether it is two-sided.
    /// Moonglow's own pipelines by pass, skinned, two-sided and
    /// [`Draw::depth_first`].
    pipelines: HashMap<(Pass, bool, bool, bool), wgpu::RenderPipeline>,
    /// Prebuilt particle pipeline keys indexed by `[PunchThrough, Normal, Lighten]`.
    particle_keys: [crate::game::PipelineKey; 3],
    /// The frame's uniforms as the particles' and the lines' pipelines bind
    /// them (the one buffer for good: made once).
    particle_frame: wgpu::BindGroup,
    /// The framebuffer's depth copy as Moonglow's particle pipelines read
    /// it (soft particles): its layout, a 1×1 copy for a target without,
    /// and the last target's, by its copies' number.
    particle_depth_layout: wgpu::BindGroupLayout,
    particle_depth_none: wgpu::BindGroup,
    particle_pipelines: HashMap<ParticleBlend, wgpu::RenderPipeline>,
    particle_buffer: wgpu::Buffer,
    line_pipeline: wgpu::RenderPipeline,
    line_buffer: wgpu::Buffer,
    line_copy_pipeline: wgpu::RenderPipeline,
    /// The frame's copies of its line shapes, shape after shape.
    line_copy_buffer: wgpu::Buffer,
    /// The fills' triangles ([`crate::Scene::fills`]) and the frame's
    /// colors, one for each fill.
    fill_pipeline: wgpu::RenderPipeline,
    fill_color_buffer: wgpu::Buffer,
    /// The boxes' edges and lines ([`crate::Scene::boxes`]): the unit
    /// cube's edges as quads (made once), and the frame's copies.
    box_edge_pipeline: wgpu::RenderPipeline,
    box_line_pipeline: wgpu::RenderPipeline,
    box_cube: wgpu::Buffer,
    box_buffer: wgpu::Buffer,
    /// What each view keeps from one of its frames to the next.
    views: crate::views::Views<ViewState>,
    /// Animated and dangly meshes' vertices, rewritten every frame.
    dynamic_buffer: wgpu::Buffer,
    frame_buffer: wgpu::Buffer,
    light_buffer: wgpu::Buffer,
    bone_buffer: wgpu::Buffer,
    /// Every draw's uniforms, one after another, and the draws in the
    /// order they are drawn in: an instance's uniforms are those its
    /// number names there.
    draw_buffer: wgpu::Buffer,
    order_buffer: wgpu::Buffer,
    /// The frame group's buffers' generation (the lights', bones', draws'
    /// and their order's): one more each time one of them is made again,
    /// larger, and every view's frame group ([`ViewState::frame_group`])
    /// is made again on its buffers.
    frame_buffers: u64,
    batcher: Batcher,
    white: Arc<GpuTexture>,
    white_cube: Arc<GpuTexture>,
    /// Bound only for programs on instances with reflections disabled.
    black_env: Option<(GpuTexture, GpuTexture)>,
    /// What is kept of the source the frame draws from (its textures and
    /// what is worked out of them), and of the others ([`Cache`]).
    cache: Cache,
    /// The source [`Renderer::cache`] is of ([`Assets::source`]: 0, the
    /// source of all that give none).
    source: u64,
    /// The other sources' caches, by their sources.
    caches: HashMap<u64, Cache>,
    /// When the materials and textures were last drawn, and how much of
    /// what isn't drawn lately is kept ([`kept`]).
    kept: kept::Kept,
    /// The materials' bind groups (each source's, at places of their own:
    /// [`Cache::materials`]).
    groups: Vec<Option<wgpu::BindGroup>>,
    /// Evicted slots in `groups` and `material_keys` ready for reuse.
    free_materials: Vec<u32>,
    /// Environment maps' names, numbered from 1 (0: none).
    names: HashMap<String, u32>,
    /// Instances' texture renames, numbered from 1 (0: none), by a sum of
    /// their pairs' hashes.
    #[allow(clippy::type_complexity)]
    renames: HashMap<u64, Vec<(Vec<(String, String)>, u32)>>,
    renames_made: u32,
    /// Instances' material values, numbered from 1 (0: none).
    value_sets: values::ValueSets,
    samplers: HashMap<Sampling, wgpu::Sampler>,
    /// The textures' anisotropy asked for ([`Renderer::set_anisotropy`]).
    anisotropy: Anisotropy,
    /// The anisotropy `samplers` and the materials' bind groups were made
    /// with: [`Renderer::anisotropy`]'s, from the start of the frame after
    /// it changed.
    samplers_made_with: Anisotropy,
    /// The game's programs' quality asked for
    /// ([`Renderer::set_shader_quality`]).
    shader_quality: ShaderQuality,
    /// The quality the game's pipelines in `game_pipelines` were assembled
    /// with: [`Renderer::shader_quality`]'s, from the start of the frame
    /// after it changed.
    programs_made_with: ShaderQuality,
    env_sampler: wgpu::Sampler,
    /// A frame's uniforms, bones, replaced vertices, particles, lights,
    /// batching and line scratch buffers: kept from frame to frame, for
    /// their room.
    uniforms: Vec<DrawUniform>,
    bones: Vec<[[f32; 4]; 4]>,
    dynamic: Vec<Vertex>,
    particle_vertices: Vec<ParticleVertex>,
    lights: Vec<LightUniform>,
    sort_keys: Vec<(u64, u32)>,
    batch_of: Vec<u32>,
    starts: Vec<u32>,
    order: Vec<u32>,
    named: Vec<u32>,
    chosen: Vec<crate::reach::Reaching>,
    light_set: Vec<u32>,
    line_vertices: Vec<LineVertex>,
    line_copies: Vec<LineCopyRaw>,
    box_copies: Vec<BoxRaw>,
    particle_draws: Vec<(ParticleBlend, u32, std::ops::Range<u32>, Option<usize>)>,
    particle_softness: Vec<f32>,
    /// How many draws the last frame made: Moonglow's, the game's solid
    /// ones and its others.
    made: (usize, usize, usize),
    /// What reads textures apart ([`Renderer::read_textures_apart`]).
    reader: Option<TextureReader>,
    /// Textures met for the first time are read apart, where there is a
    /// reader ([`Renderer::read_textures_apart`]): a large area's take
    /// seconds, which held the window. A model is drawn once its textures
    /// are read ([`Drawn::textures_pending`]). Off (pictures drawn once,
    /// tests), they are read as they are met. Off by default.
    pub textures_apart: bool,
    /// Where `Some((queries, i))`, the next frame drawn writes timestamps
    /// `i` and `i + 1` of `queries` as its work begins and ends on the GPU,
    /// in its own submission (`wgpu::Features::TIMESTAMP_QUERY`): how long
    /// the GPU takes over it, its encoding on the processor left out.
    pub frame_stamps: Option<(wgpu::QuerySet, u32)>,
    /// A scene drawn into a caller's encoder and not yet submitted:
    /// [`Gpu::submit`]'s count then ([`Renderer::render_targets_encoded`]).
    encoded_at: Option<u64>,
    /// What the last frame drew.
    pub drawn: Drawn,
}

/// What the renderer keeps of one source of textures ([`Assets::source`]:
/// the area's load order, a hak's whose model the model viewer draws):
/// its textures and what is worked out of them by name, which another
/// source may give otherwise under the same names. The frame's source's
/// is [`Renderer::cache`], swapped in as a frame draws from another (a
/// hak's model beside an area view: twice a frame, nothing read again);
/// a source's is let go of with the source ([`Cache::watch`]), and its
/// textures not drawn lately as the others' are ([`kept`]).
#[derive(Default)]
struct Cache {
    textures: HashMap<String, Option<Arc<TextureEntry>>>,
    /// The mean of the mesh's original bitmap where a material supplies
    /// a different picture. Only the number is kept, never a GPU image.
    bitmap_means: HashMap<String, f32>,
    /// Total GPU bytes held across loaded entries in [`Cache::textures`],
    /// an image several of them share counted once.
    textures_bytes: u64,
    /// How many of [`Cache::textures`] hold each image
    /// ([`TextureEntry::image`]).
    holders: HashMap<usize, usize>,
    /// The images read, for the names that share one: the source's, and so
    /// made anew with the cache.
    pictures: Arc<Pictures>,
    /// The PLTs' palettes, kept while the textures are.
    palettes: Arc<crate::Palettes>,
    slots: HashMap<SlotKey, Arc<Slots>>,
    /// The models whose meshes' slots have been made, so their MTRs'
    /// parameters on custom pairs are known before a frame's draws
    /// ([`crate::game::GameShaders::note_set`]).
    models_read: std::collections::HashSet<u64>,
    /// The materials, by their places among the renderer's groups
    /// ([`Renderer::groups`]).
    materials: HashMap<MaterialKey, u32>,
    /// Each model's meshes' surfaces, as its instances dress it (two-generation
    /// cache: misses promote out of `surfaces_prev` before clearing).
    surfaces: HashMap<SurfaceKey, Arc<[Surface]>>,
    surfaces_prev: HashMap<SurfaceKey, Arc<[Surface]>>,
    /// The particles' materials, by their texture's name: a batch's is
    /// found by that alone (kept while the materials are).
    particle_materials: HashMap<Option<String>, u32>,
    /// Checked once per source, on the first batch outside the view.
    particle_positions_fixed: Option<bool>,
    /// Whether the source is still held (`None`: the source of all that
    /// give none, never let go of).
    watch: Option<std::sync::Weak<u64>>,
}

impl std::fmt::Debug for Cache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        (f.debug_struct("Cache"))
            .field("textures", &self.textures.len())
            .field("textures_bytes", &self.textures_bytes)
            .finish_non_exhaustive()
    }
}

impl Cache {
    /// Inserts or replaces a texture, keeping `textures_bytes` exact.
    fn insert_texture(&mut self, name: String, entry: Option<Arc<TextureEntry>>) {
        if let Some(e) = &entry {
            let holders = self.holders.entry(e.image()).or_default();
            *holders += 1;
            if *holders == 1 {
                self.textures_bytes += e.bytes;
            }
        }
        if let Some(Some(prev)) = self.textures.insert(name, entry) {
            self.released(&prev);
        }
    }

    /// Takes a texture out, keeping `textures_bytes` exact.
    fn remove_texture(&mut self, name: &str) {
        if let Some(Some(prev)) = self.textures.remove(name) {
            self.released(&prev);
        }
    }

    /// Notes that one of the textures, `entry`, is held no more: its image
    /// is counted out with the last of them.
    fn released(&mut self, entry: &TextureEntry) {
        let image = entry.image();
        let Some(holders) = self.holders.get_mut(&image) else { return };
        *holders -= 1;
        if *holders == 0 {
            self.holders.remove(&image);
            self.textures_bytes = self.textures_bytes.saturating_sub(entry.bytes);
        }
    }
}

/// A material keeps the textures it binds.
fn kept_texture(cache: &Cache, name: &str) -> Option<Arc<TextureEntry>> {
    cache.textures.get(name).cloned().flatten()
}

/// What a view keeps from one of its frames to the next
/// ([`crate::views`]): another view's frame between them leaves it be.
#[derive(Debug, Default)]
struct ViewState {
    /// The lights each mesh took.
    reach: ReachCache,
    /// The line shapes' lines, by where their `Arc` points: those of the
    /// view's last frame's shapes.
    shapes: HashMap<usize, ShapeBuffer>,
    /// The outlines' lines as the boxes' draws read them, likewise.
    outlines: HashMap<usize, ShapeBuffer>,
    /// The fills' triangles, likewise.
    fills: HashMap<usize, FillBuffer>,
    /// The sun's shadow map and what it holds, from the view's first
    /// frame with the sun's shadows as a map.
    sun: Option<crate::shadow::SunMap>,
    /// The stencil volumes' target, while the view's frames lay them.
    stencil: Option<crate::volume::StencilTarget>,
    /// The shadows' mask, while the view's frames lay shadows.
    mask: Option<crate::shadow::Mask>,
    /// The frame's bind group (its uniforms, lights, bones, draws, their
    /// order and the view's shadows' mask), with the buffers' generation
    /// it was made on ([`Renderer::frame_buffers`]) and the mask's number
    /// (0: white): kept for the view, as its mask is. (One for the
    /// renderer, made again whenever another view's frame had come
    /// between, cost a large area's frame drawn beside a model view a
    /// fiftieth of a millisecond.)
    frame_group: Option<(u64, u64, wgpu::BindGroup)>,
    /// The soft particles' bind group on the view's framebuffer copies
    /// (their number): one for the renderer, two views with soft particles
    /// in a frame made it again each.
    particle_depth: Option<(u64, wgpu::BindGroup)>,
    /// The view whose targets the cached bind groups below bind (its
    /// copies' number): a state another view takes over
    /// ([`crate::views::Views::take`]) has them made again on its own.
    groups_of: Option<u64>,
    /// Cached bind groups on immutable [`Targets`] (`render_targets` only).
    copy_group: Option<wgpu::BindGroup>,
    sun_darken_group: Option<(u64, wgpu::BindGroup)>,
    lights_darken_group: Option<(u64, wgpu::BindGroup)>,
    vol_copy_group: Option<wgpu::BindGroup>,
    vol_darken_groups: [Option<wgpu::BindGroup>; 2],
}

impl ViewState {
    /// Lets go of the bind groups on the targets of the view the state was
    /// last drawn for.
    fn forget_groups(&mut self) {
        self.frame_group = None;
        self.copy_group = None;
        self.sun_darken_group = None;
        self.lights_darken_group = None;
        self.vol_copy_group = None;
        self.vol_darken_groups = [None, None];
    }
}

/// What the renderer keeps for a view ([`Renderer::kept_for`]).
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewKept {
    /// Bind groups on its targets' framebuffer copies.
    pub copies: bool,
    /// Its map of the sun's shadows.
    pub sun_map: bool,
    /// Its stencil volumes' target, of this size.
    pub stencil_target: Option<(u32, u32)>,
    /// How many line shapes' lines.
    pub line_shapes: usize,
    /// How many fills' triangles.
    pub fills: usize,
}

/// What a frame drew ([`Renderer::drawn`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Drawn {
    /// The meshes drawn: one each, two for a see-through one.
    pub meshes: usize,
    /// The draws they were drawn with: meshes of one model in several
    /// places are instances of one draw.
    pub batches: usize,
    /// The meshes left out as out of the camera's sight.
    pub hidden: usize,
    /// How many times a draw's material was another than the draw's
    /// before it.
    pub materials: usize,
    /// How many times a draw's pipeline was another than the draw's before
    /// it (Moonglow's own, or a program pair's of the game's).
    pub pipelines: usize,
    /// How many times a draw's mesh lay in another of the meshes' chunks
    /// than the draw's before it, its vertices bound anew (`pool.rs`; its
    /// indices lie in chunks of their own, bound anew far less often).
    pub chunks: usize,
    /// Of [`Drawn::chunks`], those of the game's solid draws (sorted by
    /// pipeline and material, then their meshes' first draws: their
    /// meshes' places in the pool decide it).
    pub solid_chunks: usize,
    /// How many times a draw's indices lay in another of the index chunks
    /// than the draw's before it, the index buffer bound anew.
    pub index_chunks: usize,
    /// The meshes drawn with the game's own shaders
    /// ([`Renderer::game_shaders`]), each a draw of its own (two for a
    /// see-through one).
    pub game: usize,
    /// Pipelines of the game's programs being made
    /// ([`Renderer::game_background`]): meshes waiting for them were drawn
    /// with Moonglow's own shader, and a frame drawn again once they are
    /// ready shows them otherwise.
    pub game_pending: usize,
    /// Of those, the meshes whose programs read the clock
    /// (`worldtimerTimeOfDay`, `sceneCurrentFrame`): they move by
    /// themselves, and a view that shows them draws them again as time
    /// passes.
    pub timed: usize,
    /// The instances left out for textures still being read
    /// ([`Renderer::read_textures_apart`]): a frame drawn again once they
    /// are shows them.
    pub textures_pending: usize,
    /// The casters that cast no stencil volume for theirs still being made
    /// apart ([`Renderer::volumes_apart`]): a frame drawn again once they
    /// are shows their shadows.
    pub volumes_pending: usize,
    /// The sun's shadow map's casters, and the creatures casting the
    /// lights' shadows.
    pub sun_casters: usize,
    pub light_shadows: usize,
    /// The sun's shadow map was drawn in this frame: not where the view's
    /// map held the frame's casters as they are already.
    pub sun_map_drawn: bool,
    /// The lights' maps drawn in this frame: not those whose tiles held
    /// their creatures as they are already.
    pub light_maps_drawn: usize,
    /// The frame's bind group was made in this frame: not where the
    /// view's own was kept from its frame before (another view's frames
    /// between them leave it be), on the same buffers and mask.
    pub frame_group_made: bool,
    /// The meshes whose lights were chosen anew: not as an earlier frame
    /// chose them for the same ball.
    pub lights_chosen: usize,
    /// The boxes drawn ([`crate::Scene::boxes`]), and the draws they took:
    /// one for their edges (where any has one) and one for their lines.
    pub boxes: usize,
    pub box_draws: usize,
    /// The outlines drawn ([`crate::Scene::outlines`]), a draw each.
    pub outlines: usize,
    /// The fills drawn ([`crate::Scene::fills`]), a draw each, and how
    /// many had their triangles sent in this frame (not those kept from
    /// the view's frame before).
    pub fills: usize,
    pub fills_sent: usize,
    /// The slices of bones written for the game's skinned draws, a draw's
    /// mesh's bones each (draws of one pose and one mesh share one), and
    /// the bytes of bones sent to the GPU for them.
    pub game_bone_slices: usize,
    pub game_bone_bytes: usize,
    /// The game's solid draws, sorted by pipeline and material, and
    /// whether they were sorted on a thread of their own (from
    /// `SORT_APART`, 2,048, of them).
    pub game_solid: usize,
    pub sorted_apart: bool,
}

/// Immutable built-in WGSL pipelines, bind group layouts, and static buffers
/// built once per `(color_format, sample_count)` on a [`wgpu::Device`] and
/// cached on [`Gpu`].
#[derive(Debug)]
pub(crate) struct BuiltinPipelines {
    frame_layout: wgpu::BindGroupLayout,
    material_layout: wgpu::BindGroupLayout,
    pipelines: HashMap<(Pass, bool, bool, bool), wgpu::RenderPipeline>,
    particle_frame_layout: wgpu::BindGroupLayout,
    particle_depth_layout: wgpu::BindGroupLayout,
    particle_depth_none: wgpu::BindGroup,
    particle_pipelines: HashMap<ParticleBlend, wgpu::RenderPipeline>,
    line_pipeline: wgpu::RenderPipeline,
    line_copy_pipeline: wgpu::RenderPipeline,
    fill_pipeline: wgpu::RenderPipeline,
    box_edge_pipeline: wgpu::RenderPipeline,
    box_line_pipeline: wgpu::RenderPipeline,
    box_cube: wgpu::Buffer,
    env_sampler: wgpu::Sampler,
}

impl BuiltinPipelines {
    fn new(
        device: &wgpu::Device,
        color_format: wgpu::TextureFormat,
        sample_count: u32,
    ) -> BuiltinPipelines {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("lit"),
            source: wgpu::ShaderSource::Wgsl(
                if crate::gpu::software_gl(device) { LIT_SOFTWARE_GL } else { LIT_WGSL }.into(),
            ),
        });
        let uniform = |binding, dynamic| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: dynamic,
                min_binding_size: None,
            },
            count: None,
        };
        let frame_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("frame"),
            entries: &[
                uniform(0, false),
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                // (The shadows' mask: [`crate::shadow::Mask`].)
                crate::gpu::texture_2d(
                    5,
                    wgpu::TextureSampleType::Float { filterable: false },
                    false,
                ),
            ],
        });
        let texture_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let sampler_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        };
        let material_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("material"),
            entries: &[
                texture_entry(0),
                texture_entry(1),
                sampler_entry(2),
                sampler_entry(3),
                texture_entry(4),
                texture_entry(5),
                texture_entry(6),
                texture_entry(7),
                texture_entry(8),
                texture_entry(10),
                texture_entry(11),
                wgpu::BindGroupLayoutEntry {
                    binding: 9,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::Cube,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("lit"),
            bind_group_layouts: &[Some(&frame_layout), Some(&material_layout)],
            immediate_size: 0,
        });
        let mut pipelines = HashMap::new();
        for (pass, skinned, twosided, depth_first) in Pass::ALL
            .into_iter()
            .flat_map(|p| [(p, false), (p, true)])
            .flat_map(|(p, s)| [(p, s, false), (p, s, true)])
            .flat_map(|(p, s, t)| {
                // (Only a see-through instance's solid meshes lay their
                // depth first, in the Blend pass.)
                let first = (p == Pass::Blend).then_some((p, s, t, true));
                std::iter::once((p, s, t, false)).chain(first)
            })
        {
            let blend = match pass {
                Pass::Sky | Pass::Opaque => None,
                Pass::SkyFade | Pass::Blend | Pass::Fringe => {
                    Some(wgpu::BlendState::ALPHA_BLENDING)
                }
                // (Added as much as its alpha, as the client adds an
                // additive mesh: `reading_additive_blending`.)
                Pass::Additive => Some(wgpu::BlendState {
                    color: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::SrcAlpha,
                        dst_factor: wgpu::BlendFactor::One,
                        operation: wgpu::BlendOperation::Add,
                    },
                    alpha: wgpu::BlendComponent::OVER,
                }),
            };
            let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("lit"),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(if skinned { "vs_skinned" } else { "vs_main" }),
                    compilation_options: Default::default(),
                    buffers: if skinned {
                        &[Some(Vertex::LAYOUT), Some(SkinVertex::LAYOUT)]
                    } else {
                        &[Some(Vertex::LAYOUT)]
                    },
                },
                primitive: wgpu::PrimitiveState {
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: if pass.sky() || twosided { None } else { Some(wgpu::Face::Back) },
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(pass.depth_write()),
                    depth_compare: Some(pass.depth_compare()),
                    stencil: Default::default(),
                    bias: if depth_first {
                        DEPTH_FIRST_BIAS
                    } else if matches!(pass, Pass::Additive | Pass::Fringe) {
                        OVERLAY_DEPTH_BIAS
                    } else {
                        Default::default()
                    },
                }),
                multisample: wgpu::MultisampleState { count: sample_count, ..Default::default() },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_main"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: color_format,
                        blend,
                        // (A pass that does not blend leaves the picture's
                        // alpha as the scene cleared it, as the game's
                        // programs do, `GamePass::write_mask`: what a solid
                        // draw wrote below opaque, a `vertexalpha` layer's
                        // or a sky's texture's, made the picture
                        // see-through there.)
                        write_mask: match blend {
                            Some(_) => wgpu::ColorWrites::ALL,
                            None => wgpu::ColorWrites::COLOR,
                        },
                    })],
                }),
                multiview_mask: None,
                cache: None,
            });
            pipelines.insert((pass, skinned, twosided, depth_first), pipeline);
        }
        // Particles.
        let particle_frame_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("particle frame"),
                entries: &[uniform(0, false)],
            });
        let particle_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("particles"),
            source: wgpu::ShaderSource::Wgsl(PARTICLE_WGSL.into()),
        });
        let particle_depth_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("particle depth"),
                entries: &[crate::gpu::texture_2d(
                    0,
                    wgpu::TextureSampleType::Float { filterable: false },
                    false,
                )],
            });
        let particle_depth_none = {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("no depth copy"),
                size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: crate::framebuffer::DEPTH_COPY,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            particle_depth_group(
                device,
                &particle_depth_layout,
                &texture.create_view(&Default::default()),
            )
        };
        let particle_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("particles"),
            bind_group_layouts: &[
                Some(&particle_frame_layout),
                Some(&material_layout),
                Some(&particle_depth_layout),
            ],
            immediate_size: 0,
        });
        let mut particle_pipelines = HashMap::new();
        for blend in [ParticleBlend::Normal, ParticleBlend::Lighten, ParticleBlend::PunchThrough] {
            let (entry, state, depth_write) = match blend {
                ParticleBlend::Normal => {
                    ("fs_blend", Some(wgpu::BlendState::ALPHA_BLENDING), false)
                }
                ParticleBlend::PunchThrough => ("fs_punch", None, true),
                ParticleBlend::Lighten => (
                    "fs_add",
                    Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::One,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent::OVER,
                    }),
                    false,
                ),
            };
            let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("particles"),
                layout: Some(&particle_layout),
                vertex: wgpu::VertexState {
                    module: &particle_shader,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[Some(ParticleVertex::LAYOUT)],
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(depth_write),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState { count: sample_count, ..Default::default() },
                fragment: Some(wgpu::FragmentState {
                    module: &particle_shader,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: color_format,
                        blend: state,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            });
            particle_pipelines.insert(blend, pipeline);
        }
        // Lines.
        let line_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("lines"),
            source: wgpu::ShaderSource::Wgsl(LINE_WGSL.into()),
        });
        let line_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("lines"),
            bind_group_layouts: &[Some(&particle_frame_layout)],
            immediate_size: 0,
        });
        let line_pipeline_of =
            |label, entry, fragment, topology, buffers: &[Option<wgpu::VertexBufferLayout<'_>>]| {
                device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some(label),
                    layout: Some(&line_layout),
                    vertex: wgpu::VertexState {
                        module: &line_shader,
                        entry_point: Some(entry),
                        compilation_options: Default::default(),
                        buffers,
                    },
                    primitive: wgpu::PrimitiveState { topology, ..Default::default() },
                    depth_stencil: Some(wgpu::DepthStencilState {
                        format: DEPTH_FORMAT,
                        depth_write_enabled: Some(false),
                        depth_compare: Some(wgpu::CompareFunction::LessEqual),
                        stencil: Default::default(),
                        bias: Default::default(),
                    }),
                    multisample: wgpu::MultisampleState {
                        count: sample_count,
                        ..Default::default()
                    },
                    fragment: Some(wgpu::FragmentState {
                        module: &line_shader,
                        entry_point: Some(fragment),
                        compilation_options: Default::default(),
                        targets: &[Some(wgpu::ColorTargetState {
                            format: color_format,
                            blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                            write_mask: wgpu::ColorWrites::ALL,
                        })],
                    }),
                    multiview_mask: None,
                    cache: None,
                })
            };
        let line_pipeline = line_pipeline_of(
            "lines",
            "vs_main",
            "fs_main",
            wgpu::PrimitiveTopology::LineList,
            &[Some(LineVertex::LAYOUT)],
        );
        let line_copy_pipeline = line_pipeline_of(
            "line copies",
            "vs_copy",
            "fs_plain",
            wgpu::PrimitiveTopology::LineList,
            &[Some(SHAPE_LAYOUT), Some(LineCopyRaw::LAYOUT)],
        );
        let fill_pipeline = line_pipeline_of(
            "fills",
            "vs_main",
            "fs_plain",
            wgpu::PrimitiveTopology::TriangleList,
            &[Some(SHAPE_LAYOUT), Some(FillColorRaw::LAYOUT)],
        );
        let box_pipeline_of = |label, entry| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&line_layout),
                vertex: wgpu::VertexState {
                    module: &line_shader,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    buffers: &[Some(BOX_CUBE_LAYOUT), Some(BoxRaw::LAYOUT)],
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(false),
                    depth_compare: Some(wgpu::CompareFunction::Always),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState { count: sample_count, ..Default::default() },
                fragment: Some(wgpu::FragmentState {
                    module: &line_shader,
                    entry_point: Some("fs_box"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: color_format,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let box_edge_pipeline = box_pipeline_of("box edges", "vs_box_edge");
        let box_line_pipeline = box_pipeline_of("box lines", "vs_box_line");
        let box_cube = {
            use wgpu::util::DeviceExt;
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("box cube"),
                contents: bytemuck::cast_slice(&box_cube_vertices()),
                usage: wgpu::BufferUsages::VERTEX,
            })
        };
        let env_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("env"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        BuiltinPipelines {
            frame_layout,
            material_layout,
            pipelines,
            particle_frame_layout,
            particle_depth_layout,
            particle_depth_none,
            particle_pipelines,
            line_pipeline,
            line_copy_pipeline,
            fill_pipeline,
            box_edge_pipeline,
            box_line_pipeline,
            box_cube,
            env_sampler,
        }
    }
}

/// A line's end ([`crate::Line`]), in world space.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct LineVertex {
    pos: [f32; 3],
    /// Gamma-space colour and alpha.
    color: [f32; 4],
}

/// A copy of a [`crate::LineShape`]: its offset and scale, its colour.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct LineCopyRaw {
    offset_scale: [f32; 4],
    color: [f32; 4],
}

impl LineCopyRaw {
    const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<LineCopyRaw>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![1 => Float32x4, 2 => Float32x4],
    };
}

/// A [`crate::BoxCopy`] as its draws read it (`line.wgsl`'s `BoxIn`).
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct BoxRaw {
    transform: [[f32; 4]; 4],
    line_color: [f32; 4],
    edge_color: [f32; 4],
    /// The line's width and the edge's, pixels (0: none).
    widths: [f32; 2],
}

impl BoxRaw {
    const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<BoxRaw>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![
            2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4,
            6 => Float32x4, 7 => Float32x4, 8 => Float32x2,
        ],
    };

    fn of(b: &crate::BoxCopy) -> BoxRaw {
        let edge = b.edge.unwrap_or(crate::BoxStroke { width: 0.0, color: [0.0; 4] });
        BoxRaw {
            transform: cols(b.transform),
            line_color: b.line.color,
            edge_color: edge.color,
            widths: [b.line.width, edge.width],
        }
    }
}

/// The outlines' lines on the GPU, each as a box's edges are
/// ([`box_cube_vertices`]): those of outlines not drawn in the view's last
/// frame made (and those no longer drawn let go). Each drawn's key in
/// `buffers`, in the outlines' order.
fn outline_buffers(
    gpu: &Gpu,
    outlines: &[crate::Outline],
    buffers: &mut HashMap<usize, ShapeBuffer>,
) -> Vec<usize> {
    use wgpu::util::DeviceExt;
    let mut drawn = Vec::new();
    for outline in outlines.iter().filter(|o| !o.lines.is_empty()) {
        let key = Arc::as_ptr(&outline.lines) as *const () as usize;
        buffers.entry(key).or_insert_with(|| {
            let corners = line_quads(&outline.lines);
            ShapeBuffer {
                _lines: outline.lines.clone(),
                buffer: gpu.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("outline"),
                    contents: bytemuck::cast_slice(&corners),
                    usage: wgpu::BufferUsages::VERTEX,
                }),
                ends: corners.len() as u32,
            }
        });
        drawn.push(key);
    }
    buffers.retain(|key, _| drawn.contains(key));
    drawn
}

/// Lines, each a quad of two triangles, as [`box_cube_vertices`] makes
/// the unit cube's edges.
fn line_quads(lines: &[[glam::Vec3; 2]]) -> Vec<[[f32; 4]; 2]> {
    let mut out = Vec::with_capacity(lines.len() * 6);
    for [a, b] in lines {
        for (end, side) in
            [(0.0, -1.0), (1.0, -1.0), (1.0, 1.0), (0.0, -1.0), (1.0, 1.0), (0.0, 1.0)]
        {
            out.push([[a.x, a.y, a.z, end], [b.x, b.y, b.z, side]]);
        }
    }
    out
}

/// The unit cube's edges, each a quad of two triangles: for each corner
/// of a quad, the edge's two ends with which end the corner is at and its
/// side (`line.wgsl`'s `BoxIn`'s `a` and `b`).
fn box_cube_vertices() -> Vec<[[f32; 4]; 2]> {
    let corner = |i: usize| [(i & 1) as f32, ((i >> 1) & 1) as f32, ((i >> 2) & 1) as f32];
    let mut out = Vec::with_capacity(BOX_EDGES.len() * 6);
    for (a, b) in BOX_EDGES {
        let (a, b) = (corner(a), corner(b));
        for (end, side) in
            [(0.0, -1.0), (1.0, -1.0), (1.0, 1.0), (0.0, -1.0), (1.0, 1.0), (0.0, 1.0)]
        {
            out.push([[a[0], a[1], a[2], end], [b[0], b[1], b[2], side]]);
        }
    }
    out
}

/// The unit cube's edges' quads' corners, as the boxes' draws read them.
const BOX_CUBE_LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
    array_stride: 32,
    step_mode: wgpu::VertexStepMode::Vertex,
    attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4],
};

/// How many corners the unit cube's edges' quads have.
const BOX_CUBE_CORNERS: u32 = 12 * 6;

/// A shape's line ends, as its copies' draws read them.
const SHAPE_LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
    array_stride: 12,
    step_mode: wgpu::VertexStepMode::Vertex,
    attributes: &wgpu::vertex_attr_array![0 => Float32x3],
};

/// A [`crate::Fill`]'s color as its draw reads it (one instance).
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct FillColorRaw {
    color: [f32; 4],
}

impl FillColorRaw {
    const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<FillColorRaw>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![1 => Float32x4],
    };
}

/// A [`crate::Fill`]'s triangles on the GPU, kept while it is drawn: the
/// triangles (held, so that what they are known by stays theirs), their
/// buffer and how many corners it has.
#[derive(Debug)]
struct FillBuffer {
    _triangles: Arc<[[glam::Vec3; 3]]>,
    buffer: wgpu::Buffer,
    corners: u32,
}

/// A [`crate::LineShape`]'s lines on the GPU, kept while it is drawn:
/// the shape's lines (held, so that what they are known by stays theirs),
/// their buffer and how many ends it has.
#[derive(Debug)]
struct ShapeBuffer {
    _lines: Arc<[[glam::Vec3; 2]]>,
    buffer: wgpu::Buffer,
    ends: u32,
}

impl LineVertex {
    const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<LineVertex>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4],
    };
}

/// A gamma-space colour in linear space.
fn lin(c: glam::Vec3) -> glam::Vec3 {
    c.max(glam::Vec3::ZERO).powf(2.2)
}

/// A material's `CustomSpecularColor` in linear space, where it has one
/// that is not black.
fn custom_specular(mtr: &mg_image::mtr::Mtr) -> Option<glam::Vec3> {
    mtr.float("CustomSpecularColor")
        .filter(|v| v.len() >= 3 && v[..3].iter().any(|&c| c > 0.0))
        .map(|v| lin(glam::Vec3::new(v[0], v[1], v[2])))
}

fn cols(m: Mat4) -> [[f32; 4]; 4] {
    m.to_cols_array_2d()
}

// Internal texture keys. NUL cannot occur in a resource name. Keep an
// opaque copy in the usual texture cache so it follows the same source,
// background reads, aliases, PLT colors, lifetime and memory limits.
const NO_ENV: &str = "\0";
const OPAQUE: &str = "\0opaque:";

fn image_key(assets: &dyn Assets, name: &str) -> Option<String> {
    match name.strip_prefix(OPAQUE) {
        Some(base) => Some(format!("{OPAQUE}{}", assets.image_name(base)?)),
        None => assets.image_name(name),
    }
}

/// A diffuse map's alpha was reflectivity. Ordinary shaders, including
/// custom programs, must see alpha one even in stored compressed mips.
fn remove_mask(t: &mut mg_image::Texture) {
    use mg_image::Format;
    t.has_alpha = false;
    t.alpha_mean = None;
    // Uncompressed pictures and one-bit DXT1 go through to_rgba, which
    // supplies alpha one. DXT3 and DXT5 can go straight to the GPU.
    if matches!(t.format, Format::Bc2 | Format::Bc3) {
        for mip in &mut t.mips {
            for block in mip.as_chunks_mut::<16>().0 {
                // DXT3: sixteen opaque nibbles. DXT5: both endpoints
                // 255, index 7 (the constant one) throughout.
                block[..8].fill(255);
            }
        }
    }
}

/// A texture read and uploaded (a cube map: a TXI with `cube 1` and six
/// faces `name0`…`name5`), and what its TXI says of it; `None` where there
/// is none, or where the GPU won't take it (said, as
/// [`crate::guard::note_gpu_error`]: drawn as one that is missing).
/// `image`: what the source reads it from ([`Assets::image_name`]), where
/// it says: one of `pictures` then, read and uploaded only where no other
/// name has had it so. (A cube map is its own name's, its faces' names
/// made of it: never shared.)
fn load_texture(
    gpu: &Gpu,
    assets: &dyn Assets,
    name: &str,
    image: Option<String>,
    pictures: &Pictures,
    palettes: &crate::Palettes,
    role: Role,
) -> Option<TextureEntry> {
    let base = name.strip_prefix(OPAQUE);
    let name = base.unwrap_or(name);
    if let Some(txi) = assets.txi(name).filter(|t| t.cube()) {
        let faces: Option<Vec<mg_image::Texture>> =
            (0..6).map(|i| assets.texture(&format!("{name}{i}")).map(|t| t.texture)).collect();
        if let Some(faces) = faces.and_then(|f| <[mg_image::Texture; 6]>::try_from(f).ok()) {
            let gpu = refused(name, GpuTexture::try_upload_cube(gpu, name, &faces))?;
            let picture = Arc::new(Picture {
                bytes: gpu.bytes(),
                used: Default::default(),
                gpu,
                alpha: false,
                cut: false,
                alpha_mean: 1.0,
                blending: txi.blending(),
                env: None,
                decal: false,
                clamp: (true, true),
                filtering: Filtering::Linear,
                cube: true,
                ripple: None,
                water: false,
                gray_water: false,
            });
            return Some(TextureEntry { picture, own_mean: 1.0 });
        }
    }
    let read = || {
        let mut t = assets.texture_kept(name, palettes)?;
        if base.is_some() {
            remove_mask(&mut t.texture);
        }
        texture_picture(gpu, name, t, role).map(Arc::new)
    };
    let picture = match image {
        Some(image) => pictures.get_or_read(PictureKey::new(gpu, image, role), read)?,
        None => read()?,
    };
    let own_mean = own_image_mean(assets, name, palettes, picture.alpha_mean);
    Some(TextureEntry { picture, own_mean })
}

/// The alpha mean of the image of `name`'s own name where an MTR has that
/// name too, 1 where there is none of either: what the client's static
/// buckets put a mesh by whose bitmap names an MTR, in `client_render` on
/// static cards with DDS images, the mean in the header, 2026-12-01
/// (`see_through_fresh`: an image of 0.3 beside an MTR whose `texture0` has
/// 0.9; `see_through_mtr`: an image of 0.7 whose MTR names it as its
/// `texture0`, or none). `read` is the mean of what the name reads, its MTR
/// followed ([`Picture::alpha_mean`]): the image's itself where the MTR
/// names no other, else read apart.
fn own_image_mean(assets: &dyn Assets, name: &str, palettes: &crate::Palettes, read: f32) -> f32 {
    let (base, colors) = crate::assets::split_colors(name);
    let Some(mtr) = assets.material(base) else { return 1.0 };
    match &mtr.textures[0] {
        Some(t) if !t.eq_ignore_ascii_case(base) => {
            plain_mean(assets, base, palettes, colors.is_some())
        }
        _ => read,
    }
}

/// The image of the bitmap itself, bypassing any identically named material.
fn plain_mean(assets: &dyn Assets, base: &str, palettes: &crate::Palettes, plt: bool) -> f32 {
    let own = assets.texture_kept(&crate::assets::plain_name(base), palettes);
    own.as_ref().map_or(1.0, |t| client_alpha_mean(&t.texture, &t.txi, plt))
}

/// A mesh's material under its object's texture replacements
/// ([`Instance::replaced`]), as the game draws them (GitHub issue 59,
/// whose reporter measured seventeen cards in the client and read
/// `Gob::ReplaceTexture`, `Material::ReplaceTexture` and
/// `Material::BindAllStandardTextures` there). A replacement reaches only
/// the mesh's own bitmap, never a material's textures or its name. Its new
/// name is asked for as a material first: that material is then the
/// mesh's, every slot and parameter of it. Else the new name is the
/// mesh's own bitmap, and a material named like the old bitmap still
/// gives its `texture0` over it (the bitmap's name kept, which its
/// texture lookup follows to that `texture0`). Its `texture1`–`3` are
/// never renamed: the client renames only the mesh's first texture.
///
/// A `materialname` material is lost after any replacement on the
/// object, even one of a name the mesh does not have: issue 59's client
/// runs show it (cards i, j, k, n, p). Its mesh then takes a material
/// named like its bitmap, if present. See the field and script controls
/// in `client_render::see_through_fresh::replaced_materials`.
fn replaced_material(
    assets: &dyn Assets,
    mat: &crate::model::Material,
    replaced: &HashMap<String, String>,
) -> crate::model::Material {
    let mut out = crate::model::Material { mtr: None, ..mat.clone() };
    let Some(bitmap) = mat.texture.as_deref() else { return out };
    let Some(new) = replaced.get(&bitmap.to_ascii_lowercase()) else { return out };
    if bitmap.eq_ignore_ascii_case(new) {
        return out;
    }
    if let Some(m) = assets.material(new) {
        // The new material supplies the other slots. Its empty slot 0
        // keeps the old bitmap itself, bypassing that bitmap's MTR.
        if m.textures[0].is_none() {
            out.texture = Some(crate::assets::plain_name(bitmap));
        }
        out.mtr = Some(new.clone());
        return out;
    }
    match assets.material(bitmap) {
        Some(m) if m.textures[0].is_some() => {}
        // (Its other slots and parameters kept, its first texture the new.)
        Some(_) => (out.texture, out.mtr) = (Some(new.clone()), Some(bitmap.to_string())),
        None => out.texture = Some(new.clone()),
    }
    out
}

/// A texture read, uploaded with what is known of it.
fn texture_picture(
    gpu: &Gpu,
    name: &str,
    mut t: crate::LoadedTexture,
    role: Role,
) -> Option<Picture> {
    // (Its alpha mean, from the picture as read.)
    let plt = crate::assets::split_colors(name).1.is_some();
    let alpha_mean = client_alpha_mean(&t.texture, &t.txi, plt);
    // What the rippling procedure makes of the picture where it doesn't
    // ripple it: of a DDS, a flat gray (the client loses its picture);
    // with `distort 0`, the channels scaled and moved.
    if let Some(flat) = procedure_picture(&t.texture, &t.txi) {
        t.texture = flat;
    }
    // (What its alpha is, from the texture as read: compressed, its
    // `alpha_mean` would say it.)
    let alpha = alpha_in(&t.texture);
    let cut = t.txi.alpha_mean().map_or(alpha, |mean| mean < 1.0);
    let ripple = ripple_of(&t.texture, &t.txi);
    // (A picture read as RGBA compressed, but where the rippling
    // procedure takes it: a compressed texture is a DDS to it.)
    // (A name in colors is a PLT's colored copy: only a PLT is asked for
    // so, `Assets::takes_colors`.)
    let compressed = (role.compressed(t.txi.blending(), plt) && !t.txi.arturo())
        .then(|| crate::texture::compressed(gpu, &t.texture, t.txi.mipmap()))
        .flatten();
    let uploaded = GpuTexture::try_upload(
        gpu,
        name,
        compressed.as_ref().unwrap_or(&t.texture),
        t.txi.mipmap(),
    );
    let gpu = refused(name, uploaded)?;
    Some(Picture {
        bytes: gpu.bytes(),
        used: Default::default(),
        cube: false,
        alpha,
        cut,
        alpha_mean,
        gpu,
        blending: t.txi.blending(),
        // (Water reflects its `bumpyshinytexture`, as the game's shiny
        // water does: Moonglow's stands in for it.)
        env: t
            .txi
            .envmap()
            .or_else(|| t.txi.water().then(|| t.txi.bumpy_shiny()).flatten())
            .map(str::to_ascii_lowercase),
        decal: t.txi.decal(),
        clamp: t.txi.clamp(),
        filtering: Filtering::of(&t.txi),
        ripple,
        water: t.txi.water(),
        gray_water: t.txi.water() && t.txi.arturo() && t.texture.format != mg_image::Format::Rgba8,
    })
}

/// What a texture is read for: a picture, which may be compressed as it
/// is read ([`crate::texture::compressed`]); a particle's picture; or a
/// material's map (normals, specularity, roughness, height, a custom
/// shader's slots) or data a program reads (`solid_noise`), kept as
/// stored: BC1's 565 colors and blocks would bend normals and steps, and
/// the encoder makes neither BC4 nor BC5.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    Picture,
    Particle,
    Map,
}

impl Role {
    /// The role of a material's slot: the first is its picture.
    fn of_slot(slot: usize) -> Role {
        if slot == 0 { Role::Picture } else { Role::Map }
    }

    /// Whether a texture read for this, blended so, is compressed. Only
    /// a picture drawn over what is behind it: one added to it (a
    /// particle's, most of them Lighten, or a TXI's `blending additive`)
    /// is kept as stored. BC1's 565 colors put a tint of a few levels on
    /// a dark gray (5 bits of red and blue, 6 of green), and where
    /// pictures are added, layer on layer, the tints add up: a white lens
    /// flare's dark rim (`fxpa_lensflare`, gray on black) drew green
    /// specks over area026's floor around its glow. Particles' pictures
    /// are small (64 to 128 pixels).
    ///
    /// Nor a PLT's colored copy (`plt`): its layers (skin, cloth,
    /// leather, metal…) are colored apart, so unrelated colors meet in
    /// sharp edges inside a 4×4 block, which BC's two colors a block
    /// can't hold: on armor dyed as builders dye it, the compressed copies
    /// softened the plates' edges and dulled the metal trim and rivets
    /// (`look_plt_creatures`), errors of up to 72 of 255 in the picture.
    /// A copy is made for each object's colors, so it saves less anyway.
    fn compressed(self, blending: mg_image::txi::Blending, plt: bool) -> bool {
        self == Role::Picture && blending != mg_image::txi::Blending::Additive && !plt
    }
}

/// The picture a DDS with the rippling procedure is drawn with, its own
/// lost as the client loses it: mid-gray at half alpha, whatever the
/// image. Read in the client on standing cards over a backdrop of two
/// colors (`client_render`'s `item6`, start 3, 2026-12-12): the lava's
/// DDS and the floor's alike under the lava's TXI, fitted as one color
/// over the backdrop at one ratio, `a` 0.493 to 0.495 and the color
/// (130, 129, 127), beside a card of our own of (128, 128, 128) at alpha
/// 128 read as `a` 0.499 and (128, 128, 131). An additive card adds it by
/// its alpha (`GamePass::Additive`), half of it: the coals and floor
/// stones of `batch6_procedure_on_dds` (the client's 83 and 92 at their
/// middles) about 77 and 86 as Moonglow lights them, against 86 and 96
/// with the opaque gray of before.
pub(crate) const LOST_PROCEDURE: [u8; 4] = [129, 129, 129, 128];

/// The picture a texture with the rippling procedure (`proceduretype
/// arturo`) is drawn with where the procedure doesn't ripple it, as the
/// client draws it: a DDS (a compressed one: a TGA's or a PLT's picture is
/// read as RGBA) mid-gray at half alpha ([`LOST_PROCEDURE`]), its picture
/// lost whatever it is; with `distort 0`, each
/// channel `c × channelscale + channeltranslate` (`batch6_ripple`; one
/// level, the texture's largest). `None`: the texture as it is, and so
/// for shiny water (`bumpmaptexture shinywater`), which EE draws with its
/// water programs, not the procedure: `fswater` reads the picture's alpha
/// at its smallest level as the water's clarity (0.73 for ttr01's
/// `ttr01_water01` in the client, `shadows_on_see_through` with a painting
/// `fswater`), where the opaque gray hid the floor under every shallow pool.
fn procedure_picture(
    texture: &mg_image::Texture,
    txi: &mg_image::txi::Txi,
) -> Option<mg_image::Texture> {
    if !txi.arturo() || txi.water() {
        return None;
    }
    if texture.format != mg_image::Format::Rgba8 {
        let data = LOST_PROCEDURE.repeat(16);
        return Some(mg_image::Rgba { width: 4, height: 4, data }.into_texture(true));
    }
    let (scale, translate) = txi.channels()?;
    let mut rgba = texture.to_rgba();
    for px in rgba.data.as_chunks_mut::<4>().0 {
        for (i, c) in px.iter_mut().enumerate() {
            let v = f32::from(*c) / 255.0 * scale[i] + translate[i];
            *c = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }
    Some(rgba.into_texture(texture.has_alpha))
}

/// How a texture with the rippling procedure ripples in Moonglow's own
/// shader: the push of its `wave` (per unit, texture coordinates) and the
/// rate of its clock (radians a second). The client's, read with cards
/// whose texels say where they are sampled (`batch6_ripple`): pushed by
/// 0.82 × `distortionamplitude` texels of the texture itself (RMS; the
/// wave's RMS is √2, so 0.58 a unit), whatever its size or `defaultwidth`,
/// changing by 12 texels a second at `speed` 16 and 4.5 at 4 (at the
/// zombie's amplitude, 10): the wave's clock at `0.18 × speed^0.83`,
/// fitted by measuring Moonglow's pictures as the client's were
/// (`a_texture_ripples_as_far_and_as_fast_as_the_client_s`). Shiny water
/// keeps Moonglow's own waves' (EE draws it with its water shader, not
/// this procedure).
fn ripple_of(texture: &mg_image::Texture, txi: &mg_image::txi::Txi) -> Option<(f32, f32)> {
    if txi.water() {
        return txi.ripple().map(|(far, fast)| (far * 0.12, fast * 0.06));
    }
    let (amplitude, speed) = txi.ripple_texels()?;
    let push = 0.58 * amplitude / texture.width.max(1) as f32;
    Some((push, 0.18 * speed.max(0.0).powf(0.83)))
}

/// An MTR's parameters the game's stock programs leave unread, which only a
/// custom pair is given ([`Renderer::slots`]).
const STOCK_IGNORED: [&str; 2] = ["Specularity", "Roughness"];

/// A texture uploaded; or, where the GPU refused it, `None`, said.
fn refused(name: &str, uploaded: Result<GpuTexture, String>) -> Option<GpuTexture> {
    uploaded.map_err(|e| crate::guard::note_gpu_error(&format!("the texture {name}"), &e)).ok()
}

/// A texture is being read apart ([`Renderer::read_textures_apart`]).
#[derive(Debug, Clone, Copy)]
struct Waiting;

/// A texture asked of the threads that read them apart.
struct Ask {
    name: String,
    /// The reader's era as it was asked for ([`TextureReader::era`]).
    era: u64,
    /// None for the bitmap's mean alone.
    upload: Option<Upload>,
}

struct Upload {
    role: Role,
    /// What it is read from, as the frame's source says
    /// ([`Assets::image_name`]).
    image: Option<String>,
    /// The images of the cache it was asked for, which it may share.
    pictures: Arc<Pictures>,
}

enum ReadTexture {
    Picture(Option<Arc<TextureEntry>>),
    Mean(f32),
}

/// What reads textures apart: threads that take names and give back what
/// they read, uploaded.
struct TextureReader {
    assets: Arc<dyn Assets + Send + Sync>,
    /// Its source ([`Assets::source`]), whose textures alone it reads.
    source: u64,
    ask: std::sync::mpsc::Sender<Ask>,
    read: std::sync::mpsc::Receiver<(String, u64, ReadTexture)>,
    /// The names asked for and not yet read.
    asked: std::collections::HashSet<String>,
    /// A name can be wanted as both a picture and the original bitmap
    /// of a mesh drawn with a different picture.
    means: std::collections::HashSet<String>,
    /// How many have been taken.
    taken: u64,
    /// Bumped as the textures are forgotten: what was read before is
    /// dropped. (Shared with the threads.)
    era: u64,
    eras: Arc<std::sync::atomic::AtomicU64>,
    /// The PLTs' palettes the threads keep, made anew as the textures
    /// are forgotten.
    palettes: Arc<std::sync::Mutex<Arc<crate::Palettes>>>,
    /// Its threads, stopped and waited for as it is let go of: each holds
    /// the GPU, and one that dropped the last of it as the process exited
    /// crashed it in the driver (a test's process, the test passed).
    threads: Vec<std::thread::JoinHandle<()>>,
    stop: Arc<std::sync::atomic::AtomicBool>,
}

impl Drop for TextureReader {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        // (Its threads end as the names stop coming, those asked for and
        // not read yet passed by.)
        drop(std::mem::replace(&mut self.ask, std::sync::mpsc::channel().0));
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

impl std::fmt::Debug for TextureReader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextureReader").field("asked", &self.pending()).finish_non_exhaustive()
    }
}

/// How many threads read textures apart: decoding a BioWare DDS or making
/// mipmaps takes the most of a large area's opening.
fn reader_threads() -> usize {
    std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).clamp(1, 4))
}

impl TextureReader {
    fn new(
        gpu: &Gpu,
        assets: Arc<dyn Assets + Send + Sync>,
        waker: Arc<std::sync::Mutex<Option<crate::game::Waker>>>,
    ) -> Option<TextureReader> {
        let (ask, asked) = std::sync::mpsc::channel::<Ask>();
        let (give, read) = std::sync::mpsc::channel();
        let asked = Arc::new(std::sync::Mutex::new(asked));
        let eras = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let palettes: Arc<std::sync::Mutex<Arc<crate::Palettes>>> = Arc::default();
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let mut threads = Vec::new();
        for n in 0..reader_threads() {
            let (gpu, assets, asked, give) =
                (gpu.clone(), assets.clone(), asked.clone(), give.clone());
            let (waker, eras, palettes) = (waker.clone(), eras.clone(), palettes.clone());
            let stopped = stop.clone();
            let spawned = std::thread::Builder::new().name(format!("moonglow textures {n}")).spawn(
                move || {
                    loop {
                        // (One name at a time; the threads end with the
                        // renderer.)
                        let ask = match asked.lock() {
                            Ok(rx) => rx.recv(),
                            Err(_) => return,
                        };
                        let Ok(Ask { name, era, upload }) = ask else { return };
                        if stopped.load(std::sync::atomic::Ordering::Relaxed) {
                            return;
                        }
                        // (Made never to come back, in a test.)
                        if crate::guard::textures_stalled() {
                            continue;
                        }
                        // (Asked for before the textures were forgotten:
                        // the images it would share are those of then, and
                        // the frames ask anew. Forgotten as it is read, it
                        // is dropped by its era as it is taken.)
                        if era != eras.load(std::sync::atomic::Ordering::Relaxed) {
                            continue;
                        }
                        let kept = palettes.lock().map(|p| p.clone()).unwrap_or_default();
                        // (A texture that breaks what reads it is none, as
                        // a model that does is left out.)
                        let assets = assets.as_ref();
                        let entry = if let Some(Upload { role, image, pictures }) = upload {
                            ReadTexture::Picture(
                                crate::guard::guarded(&name, || {
                                    load_texture(&gpu, assets, &name, image, &pictures, &kept, role)
                                        .map(Arc::new)
                                })
                                .flatten(),
                            )
                        } else {
                            ReadTexture::Mean(
                                crate::guard::guarded(&name, || {
                                    plain_mean(assets, &name, &kept, false)
                                })
                                .unwrap_or(1.0),
                            )
                        };
                        if give.send((name, era, entry)).is_err() {
                            return;
                        }
                        let wake = waker.lock().ok().and_then(|w| w.clone());
                        if let Some(w) = wake {
                            (w.0)();
                        }
                    }
                },
            );
            match spawned {
                Ok(thread) => threads.push(thread),
                Err(_) => break,
            }
        }
        // (No thread to read on: textures are read as they are met.)
        let source = assets.source().map_or(0, mg_resman::Identity::id);
        (!threads.is_empty()).then(|| TextureReader {
            assets,
            source,
            ask,
            read,
            asked: Default::default(),
            means: Default::default(),
            taken: 0,
            era: 0,
            eras,
            palettes,
            threads,
            stop,
        })
    }

    fn pending(&self) -> usize {
        self.asked.len() + self.means.len()
    }

    /// Forgets what was asked: what is read of it is dropped.
    fn forget(&mut self) {
        self.era += 1;
        self.eras.store(self.era, std::sync::atomic::Ordering::Relaxed);
        self.asked.clear();
        self.means.clear();
        if let Ok(mut palettes) = self.palettes.lock() {
            *palettes = Arc::default();
        }
    }
}

/// Puts `data` into `buffer`, which is made anew, larger, where it is too
/// small for it (or for `least` bytes, where a binding needs something
/// to be there with no data). The one place a frame's buffer is grown and
/// written: the renderer's, the shadow maps' and the shadow volumes'.
/// Ensures `buffer` can hold `data` (and at least `least` bytes) and
/// writes `data` into it. Returns `true` if `buffer` had to be reallocated
/// (so any bind group holding it must be rebuilt).
pub(crate) fn upload<T: bytemuck::Pod>(
    gpu: &Gpu,
    buffer: &mut wgpu::Buffer,
    label: &'static str,
    usage: wgpu::BufferUsages,
    data: &[T],
    least: usize,
) -> bool {
    let bytes = std::mem::size_of_val(data).max(least) as u64;
    let reallocated = buffer.size() < bytes;
    if reallocated {
        *buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: bytes.next_power_of_two(),
            usage,
            mapped_at_creation: false,
        });
    }
    if !data.is_empty() {
        gpu.queue.write_buffer(buffer, 0, bytemuck::cast_slice(data));
    }
    reallocated
}

/// Whether a mesh is blended by its alpha (its own, `alpha`, times its
/// instance's `opacity`): a cut-out (`blending punchthrough`) is not by
/// its own, which the client leaves solid and cut (a disc of mesh
/// `alpha 0.5` drawn opaque: `client_render.rs`'s
/// `reading_see_through_cut_out`); an instance drawn see-through is.
fn blended_by(alpha: f32, opacity: f32, blending: Blending) -> bool {
    if blending == Blending::Punchthrough { opacity < 1.0 } else { alpha < 1.0 }
}

impl Renderer {
    /// A renderer for a view drawn again and again, as the area view is
    /// drawn in the window ([`Renderer::new`] with
    /// [`Renderer::set_for_view`]`(true)`): the game's programs made
    /// while the frames go on, textures read and stencil volumes made apart
    /// from them. Textures are read apart only once given a source to read
    /// them from ([`Renderer::read_textures_apart`]; the waker,
    /// [`Renderer::set_game_waker`], draws the view again as they come). A
    /// picture drawn once (a thumbnail, a test) takes [`Renderer::new`],
    /// which waits for them.
    pub fn for_view(gpu: &Gpu, color_format: wgpu::TextureFormat, sample_count: u32) -> Renderer {
        let mut r = Renderer::new(gpu, color_format, sample_count);
        r.set_for_view(true);
        r
    }

    /// Sets what a view drawn again and again sets: the game's programs made
    /// in the background ([`Renderer::game_background`]); with `apart`
    /// (the frames kept going, as a window's are), textures read
    /// ([`Renderer::textures_apart`]) and stencil volumes made
    /// ([`Renderer::volumes_apart`]) apart too, and without it (a test
    /// drawing each frame to its end) in the frame.
    pub fn set_for_view(&mut self, apart: bool) {
        self.game_background = true;
        self.textures_apart = apart;
        self.volumes_apart = apart;
    }

    /// A renderer drawing into `color_format` targets with `sample_count`
    /// samples (1 = no MSAA), as the device gives them ([`Gpu::samples`]:
    /// one on OpenGL).
    pub fn new(gpu: &Gpu, color_format: wgpu::TextureFormat, sample_count: u32) -> Renderer {
        let sample_count = gpu.samples(sample_count);
        let device = &gpu.device;
        let builtins = gpu.builtins.get_or_build((color_format, sample_count), || {
            BuiltinPipelines::new(device, color_format, sample_count)
        });
        let frame_layout = builtins.frame_layout.clone();
        let material_layout = builtins.material_layout.clone();
        let pipelines = builtins.pipelines.clone();
        let particle_frame_layout = builtins.particle_frame_layout.clone();
        let particle_depth_layout = builtins.particle_depth_layout.clone();
        let particle_depth_none = builtins.particle_depth_none.clone();
        let particle_pipelines = builtins.particle_pipelines.clone();
        let line_pipeline = builtins.line_pipeline.clone();
        let line_copy_pipeline = builtins.line_copy_pipeline.clone();
        let fill_pipeline = builtins.fill_pipeline.clone();
        let box_edge_pipeline = builtins.box_edge_pipeline.clone();
        let box_line_pipeline = builtins.box_line_pipeline.clone();
        let box_cube = builtins.box_cube.clone();
        let env_sampler = builtins.env_sampler.clone();
        let buffer = |label, size, usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let limit = gpu.storage_limit();
        let storage =
            |label, size: u64| buffer(label, size.min(limit), wgpu::BufferUsages::STORAGE);
        let draw_size = std::mem::size_of::<DrawUniform>() as u64;
        let frame_buffer = buffer(
            "frame",
            std::mem::size_of::<FrameUniform>() as u64,
            wgpu::BufferUsages::UNIFORM,
        );
        let particle_frame = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("particle frame"),
            layout: &particle_frame_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: frame_buffer.as_entire_binding(),
            }],
        });
        let particle_keys = std::array::from_fn(|rank| {
            let blend = match rank {
                0 => ParticleBlend::PunchThrough,
                1 => ParticleBlend::Normal,
                _ => ParticleBlend::Lighten,
            };
            crate::game::PipelineKey {
                vs: "vsparticle".into(),
                fs: "fsparticle".into(),
                no_discard: blend != ParticleBlend::PunchThrough,
                cutaway: false,
                skinned: false,
                tangents: true,
                twosided: false,
                pass: crate::game::GamePass::Particles(blend),
            }
        });
        Renderer {
            game_programs: None,
            game_shaders: false,
            tile_bucket: TileBucket::Today,
            game_water: GAME_WATER,
            game_background: false,
            soft_particles: true,
            copier: None,
            shadow_maps: None,
            shadow_volumes: false,
            volumes: None,
            volumes_apart: false,
            cap_creature_light_shadows: false,
            volumes_held: Default::default(),
            water_now: false,
            game: crate::game::GameShaders::new(gpu),
            game_pipelines: Default::default(),
            game_keys_pending: Default::default(),
            material_keys: Vec::new(),
            material_contents: Vec::new(),
            instancing: true,
            color_format,
            sample_count,
            frame_layout,
            material_layout,
            pipelines,
            particle_keys,
            particle_frame,
            particle_depth_layout,
            particle_depth_none,
            particle_pipelines,
            particle_buffer: buffer("particles", 1 << 16, wgpu::BufferUsages::VERTEX),
            line_pipeline,
            line_buffer: buffer("lines", 1 << 16, wgpu::BufferUsages::VERTEX),
            line_copy_pipeline,
            line_copy_buffer: buffer("line copies", 1 << 12, wgpu::BufferUsages::VERTEX),
            fill_pipeline,
            fill_color_buffer: buffer("fill colors", 1 << 8, wgpu::BufferUsages::VERTEX),
            box_edge_pipeline,
            box_line_pipeline,
            box_cube,
            box_buffer: buffer("boxes", 1 << 12, wgpu::BufferUsages::VERTEX),
            views: Default::default(),
            dynamic_buffer: buffer("dynamic vertices", 1 << 16, wgpu::BufferUsages::VERTEX),
            frame_buffer,
            light_buffer: storage("lights", 32 * 256),
            bone_buffer: storage("bones", 64 * 64),
            draw_buffer: storage("draws", draw_size * 64),
            order_buffer: storage("draw order", 4 * 64),
            frame_buffers: 0,
            batcher: Batcher::default(),
            white: Arc::new(GpuTexture::solid(gpu, "white", [255; 4])),
            black_env: None,
            white_cube: Arc::new(GpuTexture::upload_cube(gpu, "white cube", &{
                let face =
                    mg_image::Rgba { width: 1, height: 1, data: vec![255; 4] }.into_texture(false);
                std::array::from_fn(|_| face.clone())
            })),
            cache: Cache::default(),
            source: 0,
            caches: HashMap::new(),
            kept: Default::default(),
            groups: Vec::new(),
            free_materials: Vec::new(),
            names: HashMap::new(),
            renames: HashMap::new(),
            renames_made: 0,
            value_sets: Default::default(),
            samplers: HashMap::new(),
            anisotropy: Anisotropy::default(),
            samplers_made_with: Anisotropy::default(),
            shader_quality: ShaderQuality::default(),
            programs_made_with: ShaderQuality::default(),
            env_sampler,
            uniforms: Vec::new(),
            bones: Vec::new(),
            dynamic: Vec::new(),
            particle_vertices: Vec::new(),
            lights: Vec::new(),
            sort_keys: Vec::new(),
            batch_of: Vec::new(),
            starts: Vec::new(),
            order: Vec::new(),
            named: Vec::new(),
            chosen: Vec::new(),
            light_set: Vec::new(),
            line_vertices: Vec::new(),
            line_copies: Vec::new(),
            box_copies: Vec::new(),
            particle_draws: Vec::new(),
            particle_softness: Vec::new(),
            made: (0, 0, 0),
            reader: None,
            textures_apart: false,
            frame_stamps: None,
            encoded_at: None,
            drawn: Drawn::default(),
        }
    }

    /// Forgets loaded textures (after the resources change): every
    /// source's.
    pub fn clear_textures(&mut self) {
        if let Some(r) = &mut self.reader {
            r.forget();
        }
        // (The source drawn from stays the one drawn from.)
        self.cache = Cache { watch: self.cache.watch.take(), ..Cache::default() };
        self.caches.clear();
        // Number the surfaces' and uniform templates' keys anew with them.
        self.value_sets.clear();
        self.renames.clear();
        self.renames_made = 0;
        self.names.clear();
        self.kept.materials.clear();
        self.groups.clear();
        self.material_keys.clear();
        self.material_contents.clear();
        self.free_materials.clear();
        self.game.clear();
        self.game_pipelines.clear();
        self.game_keys_pending.clear();
    }

    /// The textures' anisotropy from the next frame on (8× until set:
    /// [`Anisotropy`]), by both shader paths, Moonglow's and the game's.
    /// A change makes the textures' samplers and the materials' bind groups
    /// again at the start of that frame; the textures, meshes and pipelines
    /// are kept.
    pub fn set_anisotropy(&mut self, anisotropy: Anisotropy) {
        self.anisotropy = anisotropy;
    }

    /// The textures' anisotropy ([`Renderer::set_anisotropy`]).
    pub fn anisotropy(&self) -> Anisotropy {
        self.anisotropy
    }

    /// The quality the game's programs are assembled with from the next
    /// frame on (High until set: [`ShaderQuality`]). A change assembles
    /// them again at the start of that frame, and makes the pipelines of
    /// a quality not drawn before (the programs compiled once, then read
    /// from the shader cache); the textures, meshes and Moonglow's own
    /// shaders are kept as they are.
    pub fn set_shader_quality(&mut self, quality: ShaderQuality) {
        self.shader_quality = quality;
    }

    /// The game's programs' quality ([`Renderer::set_shader_quality`]).
    pub fn shader_quality(&self) -> ShaderQuality {
        self.shader_quality
    }

    /// Where the shader quality was changed ([`Renderer::set_shader_quality`]):
    /// the game's preamble takes it, and the pipelines found for the slots
    /// (kept without the preamble) are let go of, to be found again with
    /// it. Called at the start of `draw_scene`, as
    /// [`Renderer::apply_anisotropy`] is.
    fn apply_shader_quality(&mut self) {
        if self.shader_quality == self.programs_made_with {
            return;
        }
        self.programs_made_with = self.shader_quality;
        self.game.set_quality(self.shader_quality.mode());
        self.game_pipelines.clear();
        self.game_keys_pending.clear();
    }

    /// Where the anisotropy was changed ([`Renderer::set_anisotropy`]):
    /// the samplers made again, and every material's bind group, each
    /// source's, in its place (the surfaces know them by it) with the
    /// textures it bound, and the game's programs' groups let go of (made
    /// again as they are drawn). Called at the start of `draw_scene`,
    /// before anything binds a material: every way of drawing a frame
    /// (`render`, `render_with_copies`, `render_targets`, and
    /// `render_image` through it) goes through it.
    fn apply_anisotropy(&mut self, gpu: &Gpu, assets: &dyn Assets) {
        if self.anisotropy == self.samplers_made_with {
            return;
        }
        self.samplers.clear();
        self.samplers_made_with = self.anisotropy;
        // (The source drawn from reads its textures as `material_group`
        // does; the others' are kept in their caches with their materials:
        // a texture let go of lets go of the materials that bound it.)
        let current: Vec<(MaterialKey, u32)> =
            self.cache.materials.iter().map(|(k, &slot)| (k.clone(), slot)).collect();
        let mut remade = Vec::new();
        for (key, slot) in current {
            let textures: Vec<Option<Arc<TextureEntry>>> = (key.0.iter().enumerate())
                .map(|(i, n)| {
                    n.as_deref().and_then(|t| self.texture(gpu, assets, t, Role::of_slot(i)))
                })
                .collect();
            let env = self.texture(gpu, assets, &key.1, Role::Picture);
            remade.push((slot, key.2, textures, env));
        }
        for cache in self.caches.values() {
            for (key, &slot) in &cache.materials {
                let textures: Vec<Option<Arc<TextureEntry>>> = (key.0.iter())
                    .map(|n| n.as_deref().and_then(|t| kept_texture(cache, t)))
                    .collect();
                remade.push((slot, key.2, textures, kept_texture(cache, &key.1)));
            }
        }
        for (slot, sampling, textures, env) in remade {
            let sampler = self.sampler(gpu, sampling);
            let group = self.bind_material(gpu, &textures, env.as_ref(), &sampler);
            if let Some(at) = self.groups.get_mut(slot as usize) {
                *at = Some(group);
            }
        }
        self.game.forget_material_groups();
    }

    /// Draws from `source` from now on ([`Assets::source`]): its cache
    /// taken out of the others (made, the first time), the one drawn from
    /// before put among them. The same source as before: nothing done.
    fn use_source(&mut self, source: Option<&mg_resman::Identity>) {
        let id = source.map_or(0, mg_resman::Identity::id);
        if id == self.source {
            return;
        }
        let cache = (self.caches.remove(&id))
            .unwrap_or_else(|| Cache { watch: source.map(|s| s.watch()), ..Cache::default() });
        let before = std::mem::replace(&mut self.cache, cache);
        self.caches.insert(self.source, before);
        self.source = id;
    }

    /// Lets go of the caches of the sources let go of ([`Cache::watch`]),
    /// with the materials, bind groups and pipelines' places that were
    /// theirs: says how many.
    fn let_go_of_gone_sources(&mut self) -> usize {
        let gone: Vec<u64> = (self.caches.iter())
            .filter(|(_, c)| c.watch.as_ref().is_some_and(|w| w.strong_count() == 0))
            .map(|(id, _)| *id)
            .collect();
        for id in &gone {
            if let Some(c) = self.caches.remove(id) {
                self.forget_cache(c);
            }
            self.game.forget_source(*id);
        }
        gone.len()
    }

    /// Lets go of what `cache` held beyond itself: its materials' places
    /// among the groups, and the game's pipelines kept by its slots (by
    /// where they were: another's made there later must not find them).
    fn forget_cache(&mut self, cache: Cache) {
        let mats: std::collections::HashSet<u32> = cache.materials.values().copied().collect();
        self.free_groups(&mats);
        let places: std::collections::HashSet<usize> =
            cache.slots.values().map(|s| Arc::as_ptr(s) as usize).collect();
        self.game_pipelines.retain(|at, _| !places.contains(&at.0));
        self.game_keys_pending.retain(|at, _| !places.contains(&at.0));
    }

    /// Frees the materials at `gone` among the groups (for others to be
    /// made there), and what the game's programs kept of them. What names
    /// them in a cache is the caller's to forget.
    fn free_groups(&mut self, gone: &std::collections::HashSet<u32>) {
        for &slot in gone {
            let idx = slot as usize;
            self.material_keys[idx] = None;
            self.groups[idx] = None;
            self.free_materials.push(slot);
            if let Some(at) = self.kept.materials.get_mut(idx) {
                *at = 0;
            }
        }
        self.game.forget_materials_in(gone);
    }

    /// Whether a mesh is one the game's shaders draw (with them on): one
    /// whose material names a program pair; else one Moonglow's shader
    /// does nothing of its own for (no known custom shader's effect, no
    /// ripples, no water), with the stock pair (a decal's unlit). Shiny
    /// water only with [`Renderer::game_water`] and the target's framebuffer
    /// copies ([`Renderer::render_targets`]), rippling or not (`fswater`
    /// reads its texture's mean colour alone); a texture that only ripples
    /// (`proceduretype arturo`, a procedure the engine runs on the CPU)
    /// stays Moonglow's, which ripples it.
    fn game_path(&mut self, slots: &Slots, surface: &Surface) -> bool {
        if let Some(g) = &slots.geometry {
            self.game.fail(g, "it is a geometry program, which wgpu has no stage for".into());
            return false;
        }
        if surface.missing_opaque {
            return false;
        }
        let own = if surface.water { !self.water_now } else { surface.ripple.is_some() };
        slots.custom.is_some() || (slots.effect.is_none() && !own)
    }

    /// The pipelines a mesh of these slots is drawn with by the game's
    /// shaders (a see-through one's two parts: its fringe's second); kept
    /// by the slots, so that a frame's draws look up no programs by name.
    #[allow(clippy::too_many_arguments)]
    fn game_pipelines(
        &mut self,
        gpu: &Gpu,
        assets: &dyn Assets,
        slots: &Arc<Slots>,
        traits: crate::game::Traits,
        no_discard: bool,
        cutaway: bool,
        skinned: bool,
        tangents: bool,
        pass: crate::game::GamePass,
    ) -> Option<GamePipelines> {
        use crate::game::{GamePass, PipelineKey};
        let at = (
            Arc::as_ptr(slots) as usize,
            self.game.light_variant(),
            traits,
            no_discard,
            cutaway,
            skinned,
            tangents,
            pass,
        );
        if let Some(p) = self.game_pipelines.get(&at) {
            return p.clone();
        }
        // (As worked out when it was first asked for, while it is made.)
        let key = self.game_keys_pending.remove(&at).unwrap_or_else(|| {
            let (vs, fs, _) = crate::game::program_pair(slots.custom.as_ref(), traits);
            let twosided = slots.twosided;
            PipelineKey { vs, fs, no_discard, cutaway, skinned, tangents, twosided, pass }
        });
        let (format, samples, wait) = (self.color_format, self.sample_count, !self.game_background);
        use crate::game::Ready;
        let made = match self.game.pipeline(gpu, assets, &key, format, samples, wait) {
            Ready::Yes(p) if pass == GamePass::Solid => {
                let fringe = PipelineKey { pass: GamePass::Fringe, ..key.clone() };
                match self.game.pipeline(gpu, assets, &fringe, format, samples, wait) {
                    Ready::Yes(q) => Some(Some((p, Some(q)))),
                    Ready::No => Some(None),
                    Ready::Pending => None,
                }
            }
            Ready::Yes(p) => Some(Some((p, None))),
            Ready::No => Some(None),
            Ready::Pending => None,
        };
        // (Drawn with Moonglow's own until it is made; not kept.)
        let Some(p) = made else {
            self.game_keys_pending.insert(at, key);
            return None;
        };
        self.game_pipelines.insert(at, p.clone());
        p
    }

    /// Keeps the game's compiled programs in `dir` between sessions (the
    /// user's cache folder: what is made of the game's shaders stays on
    /// the user's machine), or nowhere. Read where a program compiled
    /// before is drawn again.
    pub fn set_shader_cache(&mut self, dir: Option<std::path::PathBuf>) {
        self.game.cache = dir.map(mg_shader::ProgramCache::new);
    }

    /// The pipelines of the game's programs made so far, the earliest
    /// first, each as a line of text (its program pair, its pass and the
    /// switches it was made for): what a window keeps of a module's
    /// areas, to make them again as the module opens in the next session
    /// ([`Renderer::prepare_game_pipelines`]).
    pub fn game_pipelines_made(&self) -> Vec<String> {
        self.game_pipelines_made_after(0)
    }

    /// A mark of now among the pipelines of the game's programs: those
    /// made from here on are [`Renderer::game_pipelines_made_after`] it.
    /// It holds across [`Renderer::clear_textures`], which forgets the
    /// pipelines made (unlike a place in [`Renderer::game_pipelines_made`]'s
    /// list, which starts again there, or
    /// [`Renderer::game_shader_stats`]' count, which does not).
    pub fn game_pipelines_mark(&self) -> u32 {
        self.game.mark()
    }

    /// [`Renderer::game_pipelines_made`], those made after `mark` alone
    /// ([`Renderer::game_pipelines_mark`]).
    pub fn game_pipelines_made_after(&self, mark: u32) -> Vec<String> {
        self.game.made_after(mark).into_iter().map(crate::game::PipelineKey::line).collect()
    }

    /// Asks for the pipelines `lines` name ([`Renderer::game_pipelines_made`]
    /// of an earlier session), to be made in the background, so that the
    /// areas that draw with them draw the game's programs from their first
    /// frame: how many were asked for. Those made or asked for already are
    /// passed over, and so are a line that is no pipeline's and a pair
    /// whose programs `assets` hasn't (a hak taken away since); one that
    /// fails is neither reported nor kept (a draw that needs it asks again
    /// and reports it). Nothing is asked for with the game's shaders off.
    pub fn prepare_game_pipelines(
        &mut self,
        gpu: &Gpu,
        assets: &dyn Assets,
        lines: &[String],
    ) -> usize {
        if !self.game_shaders {
            return 0;
        }
        // A saved list belongs to the ordinary view, regardless of which
        // picture happened to draw last.
        self.apply_shader_quality();
        self.game.set_lighting(crate::Lighting::default());
        let (format, samples) = (self.color_format, self.sample_count);
        (lines.iter())
            .filter_map(|l| crate::game::PipelineKey::from_line(l))
            .filter(|key| self.game.prepare_pipeline(gpu, assets, key, format, samples))
            .count()
    }

    /// Calls `wake` when a pipeline of the game's programs is ready
    /// ([`Renderer::game_background`]), from the thread that made it: a
    /// window asks for a frame.
    pub fn set_game_waker(&mut self, wake: impl Fn() + Send + Sync + 'static) {
        if let Ok(mut w) = self.game.waker.lock() {
            *w = Some(crate::game::Waker(Arc::new(wake)));
        }
    }

    /// What has been compiled and read from the cache, and how long the
    /// pipelines took to make.
    pub fn game_shader_stats(&self) -> crate::game::ShaderStats {
        self.game.stats
    }

    /// Waits until the game's pipelines asked for are made (a test that
    /// moves on once they are, whatever the time they take).
    #[doc(hidden)]
    pub fn wait_for_game_programs(&mut self) {
        self.game.finish_all();
    }

    /// From now on, each pipeline of the game's programs made is kept in
    /// what this gives back, its modules and layouts as they go to wgpu
    /// (a test of what a backend makes of them: Direct3D 12's HLSL).
    #[doc(hidden)]
    pub fn capture_game_modules(&mut self) -> crate::game::Captured {
        self.game.capture.get_or_insert_with(Default::default).clone()
    }

    /// The game's shaders that couldn't be drawn ([`Renderer::game_shaders`]),
    /// as `vs/fs` pairs or programs, and why: drawn with Moonglow's own.
    pub fn game_shader_failures(&self) -> &[(String, String)] {
        &self.game.failures
    }

    /// Whether the last frame used the built-in shader for draws whose
    /// values would exceed the GPU storage binding limit. This depends on
    /// the visible meshes and how many of them can share their lights.
    pub fn game_storage_limited(&self) -> bool {
        self.game.storage_limited
    }

    /// A mesh's texture slots and MTR parameters: an MTR named by the model,
    /// else one named like its bitmap, overrides the model's textures slot
    /// by slot.
    fn slots(&mut self, assets: &dyn Assets, mat: &crate::model::Material) -> Arc<Slots> {
        let key: SlotKey =
            (mat.texture.clone(), mat.maps.clone(), mat.mtr.clone(), mat.normal_mapped);
        if let Some(s) = self.cache.slots.get(&key) {
            return s.clone();
        }
        let (mtr_name, mtr) = [mat.mtr.as_deref(), mat.texture.as_deref()]
            .into_iter()
            .flatten()
            .find_map(|n| assets.material(n).map(|m| (n.to_ascii_lowercase(), m)))
            .unzip();
        let mtr_cut = mtr_name.as_deref().and_then(|m| assets.txi(m));
        let mtr_cut = mtr_cut.is_some_and(|t| t.blending() == Blending::Punchthrough);
        let mut out = Slots { mtr: mtr_name, mtr_cut, ..Slots::default() };
        out.names[0] = mat.texture.clone();
        for (i, m) in mat.maps.iter().enumerate() {
            out.names[i + 1] = m.clone();
        }
        if let Some(mtr) = &mtr {
            // Slot 0 keeps the bitmap: its texture lookup follows an MTR of
            // the same name itself (and a PLT's MTR names no texture0).
            if mat.mtr.is_some() && mtr.textures[0].is_some() {
                out.names[0] = mtr.textures[0].clone();
            }
            for i in 1..SLOTS {
                if mtr.textures[i].is_some() {
                    out.names[i] = mtr.textures[i].clone();
                }
            }
            let f = |p: &str| mtr.float(p).and_then(|v| v.first().copied()).unwrap_or(0.0);
            out.specularity = f("Specularity");
            out.roughness = f("Roughness");
            out.metallicness = f("Metallicness");
            out.displacement_offset = f("DisplacementOffset");
            out.displacement_multiplier = f("DisplacementMultiplier");
            out.specular_color = custom_specular(mtr);
            out.params = mtr.params.clone();
            out.custom =
                crate::game::custom_pair(mtr.shader_vs.as_deref(), mtr.shader_fs.as_deref());
            if out.custom.is_some() {
                out.offset = crate::game::offset_of(&out.params, crate::game::is_offset);
            }
            // (Named alone, without a pair, the client ignores it and draws
            // the stock programs: `program_choice_in_the_client`.)
            out.geometry = mtr
                .shader_gs
                .as_deref()
                .map(|g| g.trim().to_ascii_lowercase())
                .filter(|g| !g.is_empty() && g != "null" && out.custom.is_some());
            let fs = mtr.shader_fs.as_deref().unwrap_or_default().to_ascii_lowercase();
            let known = EFFECT_SHADERS.iter().any(|known| fs.starts_with(known));
            out.transparency = mtr.transparency;
            out.late = mtr.sample_framebuffer > 0;
            out.twosided = mtr.twosided;
            out.no_env = !fs.is_empty() && assets.shader(&fs).is_some_and(|s| env_switched_off(&s));
            let mapper = fs.starts_with("mzlm");
            out.effect = known.then(|| Effect {
                colors: !mapper,
                slide_speed: if mapper { 0.0 } else { f("fSlideSpeed") },
                shadow_reduction: f("fShadowReduction"),
                shadow_brightening: f("fShadowBrightening"),
                lightmap: if mapper { f("LightmapON") > 0.5 } else { f("fLightmapMode") > 0.5 },
                blend: mtr.transparency,
            });
            if known
                && let Some((vs, fs)) = &out.custom
                && (assets.shader(vs).is_none() || assets.shader(fs).is_none())
            {
                // (Its source isn't there: NWN Mapper ships none of
                // `mzlm`'s. The hand-ported effect draws it, as with the
                // game's shaders off.)
                out.custom = None;
            }
            if mapper {
                // Its lightmap is where the other pair has its flow map.
                out.names[6] = out.names[7].take();
            }
            if out.custom.is_none() {
                // The stock programs take neither: the client draws a card
                // of `Specularity` and `Roughness` (written `1` or `1.0`),
                // or `Roughness` alone, as one without, where a custom
                // pair's own parameter is read (`client_render`'s
                // `item6d`, 2026-12-12: 0 px apart, cards with no render
                // hint; the owner's ruling extends it to every stock
                // program).
                out.specularity = 0.0;
                out.roughness = 0.0;
                out.params
                    .retain(|(n, _)| !STOCK_IGNORED.iter().any(|i| n.eq_ignore_ascii_case(i)));
            }
        }
        out.normal_variant = mat.normal_mapped
            || mtr.as_ref().is_some_and(|m| m.renderhint != mg_image::mtr::RenderHint::None);
        out.lit_normal_mapped = match &out.custom {
            Some((_, fs)) => {
                assets.shader(fs).map_or(out.normal_variant, |s| defines(&s, "NORMAL_MAP", "1"))
            }
            None => out.normal_variant,
        };
        if out.effect.is_none() && out.custom.is_none() {
            // (A custom shader's own slots mean nothing to the stock ones;
            // nor do the maps to `fslit`, without a render hint.)
            let from = if out.normal_variant { STOCK_SLOTS } else { 1 };
            for name in &mut out.names[from..] {
                *name = None;
            }
        }
        if let Some(pair) = &out.custom {
            self.game.note_set(pair, &out.params);
        }
        let out = Arc::new(out);
        self.cache.slots.insert(key, out.clone());
        out
    }

    /// The bind group for a material key (its place in
    /// [`Renderer::groups`]), made on first use.
    fn material_group(&mut self, gpu: &Gpu, assets: &dyn Assets, key: &MaterialKey) -> u32 {
        if let Some(group) = self.cache.materials.get(key) {
            return *group;
        }
        let textures: Vec<Option<Arc<TextureEntry>>> = key
            .0
            .iter()
            .enumerate()
            .map(|(i, n)| n.as_deref().and_then(|t| self.texture(gpu, assets, t, Role::of_slot(i))))
            .collect();
        let env = self.texture(gpu, assets, &key.1, Role::Picture);
        let sampler = self.sampler(gpu, key.2);
        let group = self.bind_material(gpu, &textures, env.as_ref(), &sampler);
        let at = if let Some(slot) = self.free_materials.pop() {
            self.groups[slot as usize] = Some(group);
            self.material_keys[slot as usize] = Some(key.clone());
            self.material_contents[slot as usize] = material_content(key);
            slot
        } else {
            let at = self.groups.len() as u32;
            self.groups.push(Some(group));
            self.material_keys.push(Some(key.clone()));
            self.material_contents.push(material_content(key));
            at
        };
        self.cache.materials.insert(key.clone(), at);
        at
    }

    /// A material's bind group: its slots' `textures` (white where none),
    /// its environment map `env` (a picture or a cube) and `sampler`.
    fn bind_material(
        &self,
        gpu: &Gpu,
        textures: &[Option<Arc<TextureEntry>>],
        env: Option<&Arc<TextureEntry>>,
        sampler: &wgpu::Sampler,
    ) -> wgpu::BindGroup {
        let (white, white_cube) = (&self.white, &self.white_cube);
        let view = |i: usize| {
            textures.get(i).and_then(Option::as_ref).map_or(&white.view, |t| &t.gpu.view)
        };
        let (env_view, cube_view) = match env {
            Some(t) if t.cube => (&white.view, &t.gpu.view),
            Some(t) => (&t.gpu.view, &white_cube.view),
            None => (&white.view, &white_cube.view),
        };
        let tex = |binding, view| wgpu::BindGroupEntry {
            binding,
            resource: wgpu::BindingResource::TextureView(view),
        };
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("material"),
            layout: &self.material_layout,
            entries: &[
                tex(0, view(0)),
                tex(1, env_view),
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&self.env_sampler),
                },
                tex(4, view(1)),
                tex(5, view(2)),
                tex(6, view(3)),
                tex(7, view(4)),
                tex(8, view(5)),
                tex(9, cube_view),
                tex(10, view(6)),
                tex(11, view(7)),
            ],
        })
    }

    /// An environment map's number (0: none).
    fn name_id(&mut self, name: Option<&str>) -> u32 {
        let Some(name) = name else { return 0 };
        if let Some(id) = self.names.get(name) {
            return *id;
        }
        let id = self.names.len() as u32 + 1;
        self.names.insert(name.to_string(), id);
        id
    }

    /// An instance's texture renames' number (0: none): the same for the
    /// same renames, however they are held.
    fn renames_id(&mut self, renames: &HashMap<String, String>) -> u32 {
        use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
        if renames.is_empty() {
            return 0;
        }
        // (A sum: whatever order the map gives its pairs in.)
        let hasher = BuildHasherDefault::<DefaultHasher>::default();
        let sum = renames.iter().fold(0u64, |sum, pair| sum.wrapping_add(hasher.hash_one(pair)));
        let known = self.renames.entry(sum).or_default();
        let same = |pairs: &[(String, String)]| {
            pairs.len() == renames.len() && pairs.iter().all(|(k, v)| renames.get(k) == Some(v))
        };
        if let Some((_, id)) = known.iter().find(|(pairs, _)| same(pairs)) {
            return *id;
        }
        self.renames_made += 1;
        let pairs = renames.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        known.push((pairs, self.renames_made));
        self.renames_made
    }

    /// An instance's material values' number (0: none): the same for the
    /// same values.
    fn values_id(&mut self, values: &Arc<[mg_image::mtr::MaterialValue]>) -> u32 {
        self.value_sets.id(values)
    }

    /// The surfaces of the meshes of `inst`'s model, as the instance
    /// dresses it (in a scene whose environment map is `scene_env`,
    /// numbered `scene_env_id`).
    fn surfaces(
        &mut self,
        gpu: &Gpu,
        assets: &dyn Assets,
        inst: &Instance,
        scene_env: Option<&str>,
        scene_env_id: u32,
    ) -> Option<Arc<[Surface]>> {
        let key = SurfaceKey {
            model: inst.model.id,
            renames: inst.textures.as_deref().map_or(0, |t| self.renames_id(t)),
            replaced: inst.replaced.as_deref().map_or(0, |t| self.renames_id(t)),
            env: self.name_id(inst.env_map.as_deref()),
            env_default: inst.env_map_default,
            suppress_reflections: inst.suppress_reflections,
            opaque_mask: inst.suppress_reflections && self.game_shaders,
            scene_env: scene_env_id,
            plt: inst.plt_colors,
        };
        if let Some(surfaces) = self.cache.surfaces.get(&key) {
            return Some(surfaces.clone());
        }
        if let Some(surfaces) = self.cache.surfaces_prev.remove(&key) {
            if self.cache.surfaces.len() >= SURFACES_KEPT {
                self.cache.surfaces_prev = std::mem::take(&mut self.cache.surfaces);
            }
            self.cache.surfaces.insert(key, surfaces.clone());
            return Some(surfaces);
        }
        // (A texture still being read: none of the model's, for now. Every
        // mesh's asked for all the same, in the one frame: stopping at the
        // first mesh that waits asked for the next mesh's only once that
        // one's were read, a round of reads a textured mesh: the rural
        // tileset's tile with a rock was left out for six.)
        let made: Vec<Option<Surface>> = inst
            .model
            .meshes
            .iter()
            .map(|mesh| self.surface(gpu, assets, &mesh.material, inst, scene_env))
            .collect();
        let surfaces: Arc<[Surface]> = made.into_iter().collect::<Option<_>>()?;
        if self.cache.surfaces.len() >= SURFACES_KEPT {
            self.cache.surfaces_prev = std::mem::take(&mut self.cache.surfaces);
        }
        self.cache.surfaces.insert(key, surfaces.clone());
        Some(surfaces)
    }

    /// A mesh's surface, for an instance of its model; `None` while a
    /// texture of it is being read ([`Renderer::read_textures_apart`]).
    fn surface(
        &mut self,
        gpu: &Gpu,
        assets: &dyn Assets,
        mat: &crate::model::Material,
        inst: &Instance,
        scene_env: Option<&str>,
    ) -> Option<Surface> {
        let replaced_mat;
        let mat = match inst.replaced.as_deref() {
            Some(replaced) if !replaced.is_empty() => {
                replaced_mat = replaced_material(assets, mat, replaced);
                &replaced_mat
            }
            _ => mat,
        };
        let slots = self.slots(assets, mat);
        // The instance's texture renames, and its PLT colours on the
        // diffuse texture.
        // (A mesh that names none takes the instance's texture
        // for those, under the empty name: a body part's own.)
        let unnamed = || inst.textures.as_ref().and_then(|t| t.get("")).map(String::as_str);
        let names: [Option<String>; SLOTS] = std::array::from_fn(|i| {
            let named =
                slots.names[i].as_deref().or_else(|| if i == 0 { unnamed() } else { None })?;
            let n = inst.textures.as_ref().and_then(|t| t.get(named)).map_or(named, String::as_str);
            // (In its colors where it takes them: a plain DDS or TGA
            // is one texture for every set of colors.)
            Some(match (i, inst.plt_colors) {
                (0, Some(c)) if assets.takes_colors(n) => crate::assets::colored_name(n, c),
                _ => n.to_string(),
            })
        });
        // (Each texture read, or asked for: where one is being read, the
        // surface waits for it.)
        let mut read: [Option<Arc<TextureEntry>>; SLOTS] = Default::default();
        let mut waiting = false;
        for (i, name) in names.iter().enumerate() {
            if let Some(name) = name {
                match self.texture_read(gpu, assets, name, Role::of_slot(i)) {
                    Ok(t) => read[i] = t,
                    Err(Waiting) => waiting = true,
                }
            }
        }
        // Read this alongside the pictures. These surfaces can be shared by
        // static and dynamic instances, whichever appears first.
        let original = if mat.mtr.is_some() && slots.mtr.is_some() && mat.texture != slots.names[0]
        {
            match mat.texture.as_deref().map_or(Ok(1.0), |n| self.bitmap_mean(assets, n)) {
                Ok(mean) => Some(mean),
                Err(Waiting) => {
                    waiting = true;
                    None
                }
            }
        } else {
            None
        };
        if waiting {
            // (The environment maps it may reflect asked for with them: the
            // area's, the object's.)
            let area = scene_env.unwrap_or("chrome1").to_ascii_lowercase();
            let object = inst.env_map.as_deref().filter(|e| !e.eq_ignore_ascii_case("default"));
            for env in std::iter::once(area).chain(object.map(str::to_ascii_lowercase)) {
                let _ = self.texture_read(gpu, assets, &env, Role::Picture);
            }
            return None;
        }
        let tex = read[0].clone();
        let bound: [bool; SLOTS] = std::array::from_fn(|i| read[i].is_some());
        let (blending, env, decal, sampling, has_alpha, cut) = match &tex {
            Some(t) => (t.blending, t.env.clone(), t.decal, (t.clamp, t.filtering), t.alpha, t.cut),
            None => (Blending::Default, None, false, Sampling::default(), false, false),
        };
        // A cut-out by the TXI of the name the mesh binds: where its bitmap
        // names an MTR, the MTR's TXI (`name.txi` beside `name.mtr`), not
        // its texture's, whose `blending punchthrough` the client leaves
        // blended by its alpha (`soft::reading_punch_cut` in
        // `client_render`, 2026-11-27). (An MTR by `materialname` keeps
        // its texture's TXI: read only with the bitmap that texture. A
        // bitmap renamed by its instance to an MTR's name, unread, too.)
        let bitmap_mtr = slots.mtr.as_deref().filter(|m| {
            mat.mtr.as_deref().is_none_or(|n| !n.eq_ignore_ascii_case(m))
                && slots.names[0].as_deref().is_some_and(|n| n.eq_ignore_ascii_case(m))
                && names[0].as_deref().is_some_and(|n| n.eq_ignore_ascii_case(m))
        });
        let bitmap_names_mtr = bitmap_mtr.is_some();
        let blending = match bitmap_mtr {
            Some(_) if tex.is_some() && blending != Blending::Additive => {
                if slots.mtr_cut {
                    Blending::Punchthrough
                } else {
                    Blending::Default
                }
            }
            _ => blending,
        };
        // The environment map a mesh reflects: its texture's (TXI
        // `envmaptexture`), else its object's (placeables.2da
        // `Reflection`, appearance.2da `ENVMAP`); `default` the area's
        // (the tileset's `EnvMap`), else `chrome1` (a placeable's
        // `Reflection` `default` is `chrome1` whatever the area's, and
        // comes here so: `mg_preview::placeable`). A texture's `default`
        // is the object's map where the object names one, else the
        // area's, on a placeable whose own is `default` too
        // (`Instance::env_map_default`); a map the texture names yields to a
        // placeable's `default`. And the one every lit
        // mesh's specular light reflects, bound to `texUnitEnv`: its own,
        // else the area's (read from the client:
        // `program_choice_in_the_client` in `client_render.rs`).
        let area = || scene_env.map_or_else(|| "chrome1".to_string(), str::to_string);
        let resolved = |e: String| if e.eq_ignore_ascii_case("default") { area() } else { e };
        let object = inst.env_map.clone().map(resolved);
        let named = object.clone().filter(|_| !inst.env_map_default);
        let env = match env {
            Some(e) if e.eq_ignore_ascii_case("default") => Some(named.unwrap_or_else(area)),
            // A placeable whose `Reflection` is `default` keeps its own
            // `chrome1` over a map the texture names (the client's, read
            // with a TXI naming a gradient: `chrome1_reflection_look`).
            Some(_) if inst.env_map_default => object,
            Some(e) => Some(e),
            None => object,
        };
        let env_mapped = env.is_some();
        // A shader with the environment map switched off reflects
        // nothing; the engine still takes the texture's alpha for
        // the map's, so without the MTR's `transparency` the mesh
        // is drawn solid, alpha and all (seen in the client:
        // `creatures_look` in `client_render.rs`).
        let see_through = mat.transparency_hint > 0 || slots.transparency;
        let mask = env_mapped && !slots.no_env;
        let reflects = mask && !inst.suppress_reflections;
        let has_alpha = has_alpha && !(env_mapped && slots.no_env && !see_through);
        let (env, env_cube) = if inst.suppress_reflections {
            (NO_ENV.to_string(), false)
        } else {
            let env = env.unwrap_or_else(area).to_ascii_lowercase();
            let cube =
                self.texture_read(gpu, assets, &env, Role::Picture).ok()?.is_some_and(|t| t.cube);
            (env, cube)
        };
        let mut key: MaterialKey = (
            std::array::from_fn(|i| if bound[i] { names[i].clone() } else { None }),
            env,
            sampling,
        );
        // Shiny water still reads the original mip's alpha for clarity,
        // even if its TXI also specifies a reflection map.
        let water = tex.as_ref().is_some_and(|t| t.water);
        let opaque = inst.suppress_reflections && mask && has_alpha;
        let mut missing_opaque = false;
        if self.game_shaders
            && opaque
            && !water
            && let Some(name) = &mut key.0[0]
        {
            let copy = format!("{OPAQUE}{name}");
            if self.texture_read(gpu, assets, &copy, Role::Picture).ok()?.is_some() {
                *name = copy;
            } else {
                missing_opaque = true;
            }
        }
        let hint = slots.normal_variant;
        let water_env = (water && !inst.suppress_reflections).then(|| area().to_ascii_lowercase());
        let water_cube = match &water_env {
            Some(env) => {
                self.texture_read(gpu, assets, env, Role::Picture).ok()?.is_some_and(|t| t.cube)
            }
            None => false,
        };
        let water_material = water_env.map(|env| {
            (self.material_group(gpu, assets, &(key.0.clone(), env, key.2)), water_cube)
        });
        Some(Surface {
            missing_opaque,
            gray_water: tex.as_ref().is_some_and(|t| t.gray_water),
            water_material,
            linear: [lin(mat.ambient), lin(mat.diffuse), lin(mat.emissive)],
            material: self.material_group(gpu, assets, &key),
            slots,
            bound,
            textured: tex.is_some(),
            blending,
            decal,
            ripple: tex.as_ref().and_then(|t| t.ripple),
            water,
            has_alpha: has_alpha && !opaque,
            // (Where its bitmap names an MTR, the client's static buckets
            // take the image of the bitmap's own name, and 1 where there is
            // none: `see_through_fresh`, `see_through_mtr` (2026-12-01),
            // `batch10_static_against_soft`.)
            alpha_mean: original.unwrap_or_else(|| {
                tex.as_ref()
                    .map_or(1.0, |t| if bitmap_names_mtr { t.own_mean } else { t.alpha_mean })
            }),
            reflects,
            // (An environment-mapped texture's alpha is its reflectivity.)
            cut: cut && !env_mapped,
            traits: crate::game::Traits {
                uvs: mat.uvs,
                reflects,
                hint,
                decal,
                water,
                grass: inst.grass,
                sky: false,
            },
            env_cube,
        })
    }

    fn texture(
        &mut self,
        gpu: &Gpu,
        assets: &dyn Assets,
        name: &str,
        role: Role,
    ) -> Option<Arc<TextureEntry>> {
        if name == NO_ENV {
            return None;
        }
        let now = self.kept.now;
        let stamped = |t: &Option<Arc<TextureEntry>>| {
            if let Some(t) = t {
                t.used.store(now, std::sync::atomic::Ordering::Relaxed);
            }
            t.clone()
        };
        if let Some(t) = self.cache.textures.get(name) {
            return stamped(t);
        }
        // (A texture that breaks what reads it is none, as on the threads
        // that read them apart.)
        let (palettes, pictures) = (self.cache.palettes.clone(), self.cache.pictures.clone());
        let entry = crate::guard::guarded(name, || {
            let image = image_key(assets, name);
            load_texture(gpu, assets, name, image, &pictures, &palettes, role).map(Arc::new)
        });
        let entry = stamped(&entry.flatten());
        self.cache.insert_texture(name.to_string(), entry.clone());
        entry
    }

    /// A texture, as [`Renderer::texture`]; or, where textures are read
    /// apart ([`Renderer::read_textures_apart`]) and this one isn't read
    /// yet, asked for and `Waiting`.
    fn texture_read(
        &mut self,
        gpu: &Gpu,
        assets: &dyn Assets,
        name: &str,
        role: Role,
    ) -> Result<Option<Arc<TextureEntry>>, Waiting> {
        let now = self.kept.now;
        if let Some(t) = self.cache.textures.get(name) {
            if let Some(e) = t {
                e.used.store(now, std::sync::atomic::Ordering::Relaxed);
            }
            return Ok(t.clone());
        }
        match &mut self.reader {
            // (Only the reader's own source's: another's are read here.)
            Some(r) if self.textures_apart && r.source == self.source => {
                if r.asked.insert(name.to_string()) {
                    let _ = r.ask.send(Ask {
                        name: name.to_string(),
                        era: r.era,
                        upload: Some(Upload {
                            role,
                            // A custom source that fails to resolve an alias can
                            // still load this name without sharing it.
                            image: crate::guard::guarded(name, || image_key(assets, name))
                                .flatten(),
                            pictures: self.cache.pictures.clone(),
                        }),
                    });
                }
                Err(Waiting)
            }
            _ => Ok(self.texture(gpu, assets, name, role)),
        }
    }

    /// A material with its own texture0 can leave a bitmap unread. The
    /// client's static buckets still go by that bitmap, even when its name
    /// is also the material's (`material_means` in `client_render`).
    fn bitmap_mean(&mut self, assets: &dyn Assets, name: &str) -> Result<f32, Waiting> {
        if let Some(&mean) = self.cache.bitmap_means.get(name) {
            return Ok(mean);
        }
        if let Some(r) = &mut self.reader
            && self.textures_apart
            && r.source == self.source
        {
            if r.means.insert(name.to_string()) {
                let _ = r.ask.send(Ask { name: name.to_string(), era: r.era, upload: None });
            }
            return Err(Waiting);
        }
        let mean =
            crate::guard::guarded(name, || plain_mean(assets, name, &self.cache.palettes, false))
                .unwrap_or(1.0);
        self.cache.bitmap_means.insert(name.to_string(), mean);
        Ok(mean)
    }

    /// Where textures are read apart from ([`Renderer::textures_apart`]):
    /// on threads of their own, from `assets`; `None`, nowhere. The waker
    /// ([`Renderer::set_game_waker`]) is called as each is read.
    pub fn read_textures_apart(
        &mut self,
        gpu: &Gpu,
        assets: Option<Arc<dyn Assets + Send + Sync>>,
    ) {
        let same = match (&self.reader, &assets) {
            (Some(r), Some(a)) => Arc::ptr_eq(&r.assets, a),
            (None, None) => true,
            _ => false,
        };
        if !same {
            self.reader = assets.and_then(|a| TextureReader::new(gpu, a, self.game.waker.clone()));
        }
    }

    /// How many textures read apart have been taken so far: a view whose
    /// picture was drawn without some draws it again as this grows.
    pub fn textures_read(&self) -> u64 {
        self.reader.as_ref().map_or(0, |r| r.taken)
    }

    /// How much of what frames wait for has been finished so far: the
    /// textures read apart and the game's pipelines made (or found that
    /// they can't be). It grows as they are: a frame that waits while it
    /// stays put waits for something that doesn't come
    /// ([`crate::watch::Observation::progress`]).
    pub fn progress(&self) -> u64 {
        let s = &self.game.stats;
        let volumes = self.volumes.as_ref().map_or(0, |v| v.meshes.taken);
        self.textures_read() + (s.pipelines + s.failed) as u64 + volumes
    }

    /// How many meshes' shadow volumes the renderer keeps
    /// ([`Renderer::shadow_volumes`]): let go of with their models, or
    /// when none of a model's has been cast for half a minute.
    pub fn shadow_volumes_kept(&self) -> usize {
        self.volumes.as_ref().map_or(0, |v| v.meshes.count())
    }

    /// Lets go of what is kept of models no longer held (their meshes'
    /// shadow volumes) now, not at the next frame drawn: for a view that
    /// let go of its scene while no other view draws.
    pub fn let_go_of_gone_models(&mut self) {
        if let Some(v) = &mut self.volumes {
            v.meshes.begin(self.kept.now);
        }
    }

    /// Holds the making of shadow volumes apart ([`Renderer::volumes_apart`])
    /// while `held`: those asked for wait (for a test).
    #[doc(hidden)]
    pub fn hold_volumes(&mut self, held: bool) {
        self.volumes_held.store(held, std::sync::atomic::Ordering::SeqCst);
    }

    /// Takes the textures read apart since the last frame now, not at the
    /// next frame drawn, and says how many asked for are still being
    /// read: a view whose picture waits for textures draws it again at
    /// once when none is, not at its animations' next step (which kept
    /// an area's opening two steps, 80 ms, longer than its reading).
    pub fn textures_still_read(&mut self) -> usize {
        self.take_textures();
        self.reader.as_ref().map_or(0, TextureReader::pending)
    }

    /// Takes the game's pipelines made apart since the last frame now, not
    /// at the next frame drawn, and says how many asked for are still being
    /// made: a view whose picture waits for them draws it again at once
    /// when none is, as for the textures ([`Renderer::textures_still_read`]).
    pub fn programs_still_made(&mut self) -> usize {
        self.game.poll();
        self.game.busy()
    }

    /// Takes what was read and made apart since the last frame (the
    /// textures, the game's pipelines) now, not at the next frame drawn:
    /// [`Renderer::progress`] then counts it, for a picture that waits for
    /// it to be drawn again only once it has moved on. And says how much
    /// is still being read and made (none: what a picture waits for was
    /// let go of, as at a change of the textures or the programs, and it
    /// is drawn again to ask anew).
    pub fn take_finished(&mut self) -> usize {
        self.game.poll();
        self.take_textures();
        self.reader.as_ref().map_or(0, TextureReader::pending) + self.game.busy()
    }

    /// How much is being read and made apart (the textures asked for, the
    /// game's pipelines), as [`Renderer::take_finished`] last saw it and
    /// with what was asked since: what a window's work under way counts.
    pub fn still_finishing(&self) -> usize {
        self.reader.as_ref().map_or(0, TextureReader::pending) + self.game.busy()
    }

    /// Takes the textures read apart since the last frame.
    fn take_textures(&mut self) {
        let Some(r) = &mut self.reader else { return };
        let mut taken = Vec::new();
        while let Ok((name, era, entry)) = r.read.try_recv() {
            if era != r.era {
                continue;
            }
            match &entry {
                ReadTexture::Picture(e) => {
                    r.asked.remove(&name);
                    if let Some(e) = e {
                        e.used.store(self.kept.now, std::sync::atomic::Ordering::Relaxed);
                    }
                }
                ReadTexture::Mean(_) => {
                    r.means.remove(&name);
                }
            }
            r.taken += 1;
            taken.push((name, entry));
        }
        // (Into its source's cache, drawn from now or not; none where
        // that was let go of.)
        let source = r.source;
        let cache = if source == self.source {
            Some(&mut self.cache)
        } else {
            self.caches.get_mut(&source)
        };
        if let Some(cache) = cache {
            for (name, entry) in taken {
                match entry {
                    ReadTexture::Picture(texture) => cache.insert_texture(name, texture),
                    ReadTexture::Mean(mean) => {
                        cache.bitmap_means.insert(name, mean);
                    }
                }
            }
        }
    }

    /// A material's sampler, with the anisotropy the frame's samplers are
    /// made with ([`Renderer::apply_anisotropy`]).
    fn sampler(&mut self, gpu: &Gpu, sampling: Sampling) -> wgpu::Sampler {
        let anisotropy = self.samplers_made_with;
        self.samplers
            .entry(sampling)
            .or_insert_with(|| gpu.device.create_sampler(&sampler_descriptor(sampling, anisotropy)))
            .clone()
    }

    /// Draws a scene into `target` (with a depth buffer of the same size
    /// and sample count, [`DEPTH_FORMAT`]). The depth buffer keeps the
    /// scene's depths (as `camera`'s view and projection put them), so a
    /// caller can draw over the scene tested against it (overlays: a
    /// walkmesh, a selection) in a pass that loads both.
    /// Without the target's framebuffer copies: shiny water is Moonglow's
    /// ([`Renderer::render_targets`] has them).
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        gpu: &Gpu,
        assets: &dyn Assets,
        scene: &Scene,
        camera: &Camera,
        target: &wgpu::TextureView,
        resolve: Option<&wgpu::TextureView>,
        depth: &wgpu::TextureView,
        size: (u32, u32),
    ) {
        self.draw_scene(
            gpu, assets, scene, camera, target, resolve, depth, size, None, false, None, None,
        );
    }

    /// [`Renderer::render`] with framebuffer copies of `target`'s size
    /// (a [`Targets`]' own, drawn into with another resolve: a gallery's
    /// pictures, each kept in a texture of its own), so that shiny water
    /// is drawn as [`Renderer::render_targets`] draws it.
    #[allow(clippy::too_many_arguments)]
    pub fn render_with_copies(
        &mut self,
        gpu: &Gpu,
        assets: &dyn Assets,
        scene: &Scene,
        camera: &Camera,
        target: &wgpu::TextureView,
        resolve: Option<&wgpu::TextureView>,
        depth: &wgpu::TextureView,
        size: (u32, u32),
        copies: &crate::framebuffer::Copies,
    ) {
        self.draw_scene(
            gpu,
            assets,
            scene,
            camera,
            target,
            resolve,
            depth,
            size,
            Some(copies),
            false,
            None,
            None,
        );
    }

    /// Draws a scene into `targets`, as [`Renderer::render`] does, with
    /// their framebuffer copies for the game's programs that read them
    /// (shiny water through `fswater`, where [`Renderer::game_water`]).
    pub fn render_targets(
        &mut self,
        gpu: &Gpu,
        assets: &dyn Assets,
        scene: &Scene,
        camera: &Camera,
        targets: &Targets,
    ) {
        self.draw_scene(
            gpu,
            assets,
            scene,
            camera,
            targets.render_view(),
            targets.resolve_view(),
            &targets.depth,
            targets.size,
            Some(&targets.copies),
            true,
            None,
            None,
        );
    }

    /// [`Renderer::render_targets`], drawn into `encoder` (the frame's own,
    /// which the caller goes on to encode into: an interface over the
    /// picture, the present) and not submitted: one submission for the
    /// frame, with [`crate::present::Frame::present_encoded`].
    ///
    /// The scene's values are written to the queue as it is drawn, and
    /// reach the GPU with the next submission: submit `encoder` through
    /// [`Gpu::submit`] (or `Frame::present_encoded`, which does) before
    /// another scene is drawn through this renderer, or that scene's
    /// values are this one's. A caller that drops `encoder` unsubmitted
    /// calls [`Renderer::encoder_dropped`] before drawing again: the
    /// shadow maps drawn into it are kept as drawn otherwise.
    ///
    /// What the renderer checks is the device's count of submissions
    /// through [`Gpu::submit`], not this encoder's: the next scene drawn
    /// with none since panics in a debug build (and draws its shadow maps
    /// again in a release build). A submission of anything else on the
    /// device in between (another renderer's scene, another window's
    /// present) passes the check, so it catches a caller that draws two
    /// scenes in a row with no submission, not every encoder left
    /// unsubmitted.
    pub fn render_targets_encoded(
        &mut self,
        gpu: &Gpu,
        assets: &dyn Assets,
        scene: &Scene,
        camera: &Camera,
        targets: &Targets,
        encoder: &mut wgpu::CommandEncoder,
    ) {
        self.draw_scene(
            gpu,
            assets,
            scene,
            camera,
            targets.render_view(),
            targets.resolve_view(),
            &targets.depth,
            targets.size,
            Some(&targets.copies),
            true,
            Some(encoder),
            None,
        );
    }

    /// The encoder of the last [`Renderer::render_targets_encoded`]
    /// dropped unsubmitted: the shadow maps drawn into it, which never
    /// reached the GPU, are drawn again with the next scene, and the next
    /// scene drawn does not panic.
    pub fn encoder_dropped(&mut self) {
        if self.encoded_at.take().is_some() {
            self.forget_drawn();
        }
    }

    /// The kept shadow maps (every view's sun map, the lights' atlas)
    /// held as nothing.
    fn forget_drawn(&mut self) {
        for view in self.views.each_mut() {
            if let Some(sun) = &mut view.sun {
                sun.forget();
            }
        }
        if let Some(maps) = &mut self.shadow_maps {
            maps.forget_lights();
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_scene(
        &mut self,
        gpu: &Gpu,
        assets: &dyn Assets,
        scene: &Scene,
        camera: &Camera,
        target: &wgpu::TextureView,
        resolve: Option<&wgpu::TextureView>,
        depth: &wgpu::TextureView,
        size: (u32, u32),
        copies: Option<&crate::framebuffer::Copies>,
        stable_targets: bool,
        given: Option<&mut wgpu::CommandEncoder>,
        selection: Option<selection::Request<'_>>,
    ) {
        // (A scene drawn into a caller's encoder reads what this one is
        // about to write to the queue, unless its encoder was submitted
        // first: [`Renderer::render_targets_encoded`].)
        // (Nothing submitted on the device since: the encoder is still
        // the caller's, or was dropped, and what it drew into the kept
        // shadow maps never reached them.)
        if let Some(at) = self.encoded_at.take() {
            let submitted = gpu.submits() > at;
            debug_assert!(
                submitted,
                "a scene drawn through this renderer before the encoder of the scene drawn \
                 into it (render_targets_encoded) was submitted through Gpu::submit or \
                 Frame::present_encoded"
            );
            if !submitted {
                self.forget_drawn();
            }
        }
        // (What was kept for views whose targets are gone, let go of: a
        // view made again at another size.)
        for gone in self.views.take_gone() {
            self.forget_copies(gone);
        }
        // (What isn't drawn lately let go of, where it is too much.)
        self.begin_kept();
        if self.value_sets.begin_frame() {
            self.game.retain_values(|id| self.value_sets.get(id).is_some());
        }
        self.use_source(assets.source());
        self.let_go_of_stale_textures();
        self.apply_anisotropy(gpu, assets);
        self.apply_shader_quality();
        let lighting = scene.lighting.unwrap_or_default();
        self.game.set_lighting(lighting);
        let sources = lighting.lights(&scene.lights);
        let (max_intensity_inv, falloff) = lighting.attenuation_params();
        let ambient = lighting.color(scene.area.ambient);
        let diffuse = lighting.color(scene.area.diffuse);
        if let Some(v) = &mut self.volumes {
            v.meshes.begin(self.kept.now);
        }
        // (A target's copies of its own size only: the game's programs',
        // and Moonglow's soft particles'.)
        let all_copies = copies;
        let copies = copies.filter(|_| self.game_shaders);
        self.water_now = self.game_water && copies.is_some();
        let view = camera.view();
        let aspect = size.0 as f32 / size.1.max(1) as f32;
        let proj = camera.projection(aspect);
        let cutaway = scene.cutaway.and_then(|c| c.project(camera, aspect));
        let area_dir = view.transform_vector3(scene.area.direction).normalize_or_zero();
        // The lights' shadows: which creatures cast them from which light.
        // (The sun's, what casts them and where their map is, are worked
        // out beside the meshes' draws, below.)
        // (Planned for a map, or for the stencil volumes.)
        let for_volumes = self.shadow_volumes;
        // (Its floor set once the sun's plan has walked the receivers.)
        // The shading cutoff does not move casters into or out of the shadow atlas.
        let mut light_plan =
            crate::shadow::light_plan(scene, camera, for_volumes, self.cap_creature_light_shadows);
        // (Whether there may be shadows: what they fall on is drawn first
        // where there are, and among the rest where there aren't.)
        let may_shadow = scene.shadows.is_some_and(|s| s.opacity > 0.0) || light_plan.is_some();
        let fog = scene
            .fog
            .map_or([0.0; 4], |f| [1.0, f.start, f.end, 1.0 / (f.end - f.start).max(1e-3)]);
        let frame = FrameUniform {
            view: cols(view),
            proj: cols(proj),
            area_ambient: ambient.extend(1.0).to_array(),
            area_diffuse: diffuse.extend(1.0).to_array(),
            area_dir: area_dir.extend(0.0).to_array(),
            fog,
            fog_color: scene.fog.map_or([0.0; 4], |f| f.color.extend(1.0).to_array()),
            light_params: [max_intensity_inv, falloff, size.0 as f32, size.1 as f32],
            time: [scene.time, f32::from(!lighting.enhanced), 0.0, 0.0],
            cutaway: cutaway.as_ref().map_or([0.0; 4], |c| {
                [c.center.x, c.center.y, c.settings.min_diameter, c.settings.max_diameter]
            }),
            cut_plane: cutaway
                .as_ref()
                .map_or([0.0; 4], |c| [c.limit, c.settings.player.z, c.settings.min_height, 0.0]),
        };
        gpu.queue.write_buffer(&self.frame_buffer, 0, bytemuck::bytes_of(&frame));
        // What the game's shaders share across the frame's draws.
        let game_frame = self.game_shaders.then(|| {
            crate::game::FrameValues {
                proj: camera.projection_gl(aspect),
                cutaway,
                view,
                size: (size.0.max(1) as f32, size.1.max(1) as f32),
                near: camera.near,
                far: camera.far,
                area_ambient: ambient,
                area_diffuse: diffuse,
                area_direction: area_dir,
                legacy_lighting: !lighting.enhanced,
                max_intensity_inv,
                falloff,
                fog,
                fog_color: frame.fog_color,
                seconds: scene.time,
                eye: camera.eye,
                target: camera.target,
                fov_y: camera.fov_y,
                environment: scene.environment,
                ..Default::default()
            }
            .derive()
        });
        // (What the worker made since the last frame is drawn from now, and
        // the textures read since.)
        self.game.poll();
        self.take_textures();
        // The solid meshes drawn with the game's shaders (drawn after
        // Moonglow's own solid ones), and the see-through ones' two parts
        // (each in `draws`, sorted with the rest).
        // (As many as the last frame had room for: grown a draw at a time,
        // they were seen.)
        let (draws_made, game_made, blended_made) = self.made;
        let mut game_draws: Vec<crate::game::GameDraw<'_>> = Vec::with_capacity(game_made);
        let mut game_blended: Vec<crate::game::GameDraw<'_>> = Vec::with_capacity(blended_made);
        let mut timed = 0;

        // Lights in view space.
        let mut lights = std::mem::take(&mut self.lights);
        lights.clear();
        lights.extend(sources.iter().map(|l| {
            let r2 = l.cutoff * l.cutoff;
            LightUniform {
                pos: view.transform_point3(l.position).extend(1.0).to_array(),
                color: lighting
                    .color(l.color)
                    .extend(if l.ambient_only { -r2 } else { r2 })
                    .to_array(),
            }
        }));
        let mut frame_dirty = upload(
            gpu,
            &mut self.light_buffer,
            "lights",
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            &lights,
            std::mem::size_of::<LightUniform>(),
        );
        self.game.begin(bytemuck::cast_slice(&lights));

        // Draws.
        // The sky first, around the camera ([`sky_place`]).
        let around = |s: &crate::Instance| crate::Instance {
            transform: sky_place(camera) * s.transform,
            ..s.clone()
        };
        let sky = scene.sky.as_ref().map(around);
        let fade = scene.sky_fade.as_ref().map(|(s, c)| (around(s), *c));
        let mut draws: Vec<Draw<'_>> = Vec::with_capacity(draws_made);
        let mut uniforms = std::mem::take(&mut self.uniforms);
        let mut bones = std::mem::take(&mut self.bones);
        let mut dynamic = std::mem::take(&mut self.dynamic);
        uniforms.clear();
        bones.clear();
        dynamic.clear();
        let on_screen = proj * view;
        let frustum = Frustum::new(on_screen);
        let mut reach = LightGrid::new(&sources, lighting.max_lights);
        // Pack the selected indices before the draw order. Spare light slots
        // would otherwise cost every fallback draw the full 128 indices.
        let mut named = std::mem::take(&mut self.named);
        named.clear();
        named.push(0);
        // (What each mesh took in the frames before, while the lights stay.)
        // (The view's own: another view's frame since has left them.)
        let view_key = all_copies.map(|c| c.id);
        let mut kept_view = self.views.take(view_key);
        if kept_view.groups_of != view_key {
            kept_view.forget_groups();
            kept_view.groups_of = view_key;
        }
        let view_key = all_copies.map(|c| (c.id, Arc::downgrade(&c.alive)));
        let mut reach_cache = std::mem::take(&mut kept_view.reach);
        reach_cache.begin(&reach);
        let mut chosen = std::mem::take(&mut self.chosen);
        let mut places = 0;
        // (The lights as a game draw's blocks take them.)
        let frame_lights: &[[[f32; 4]; 2]] = bytemuck::cast_slice(&lights);
        // (A game's draw's lights, as its values take them: their places among
        // the frame's. Their set is numbered by `reach_cache`.)
        let mut light_set = std::mem::take(&mut self.light_set);
        let scene_env = scene.env_map.as_deref();
        let scene_env_id = self.name_id(scene_env);
        let (mut hidden, mut waiting) = (0, 0);
        if let Some(list) = &mut self.game_programs {
            list.clear();
        }
        // (Every mesh's slots of a model new to the renderer made first:
        // what its MTRs set on a custom pair is then known before any of
        // the frame's draws is written, whatever their order.)
        for inst in sky.iter().chain(fade.iter().map(|(s, _)| s)).chain(&scene.instances) {
            if self.cache.models_read.insert(inst.model.id) {
                for mesh in &inst.model.meshes {
                    let _ = self.slots(assets, &mesh.material);
                }
            }
        }
        // (instance, sky, sky fade colour)
        let all = sky
            .iter()
            .map(|s| (s, true, None))
            .chain(fade.iter().map(|(s, c)| (s, true, Some(*c))))
            .chain(scene.instances.iter().map(|i| (i, false, None)));
        // The sun's shadows' plan, on a thread of its own beside the meshes'
        // draws where there are many (every mesh of a large area tried, a
        // twentieth of its frame).
        let plan = || crate::shadow::plan_and_receivers(scene, camera, aspect, for_volumes);
        let (shadow_plan, receivers) = std::thread::scope(|threads| {
            let apart = scene.instances.len() >= PLAN_APART && scene.shadows.is_some();
            let planning = apart.then(|| threads.spawn(plan));
            for (instance, (inst, is_sky, fade_color)) in all.enumerate() {
                let selected = !is_sky && selection.as_ref().is_some_and(|s| (s.mark)(inst));
                let dissolve = cutaway.is_some() && !is_sky && inst.can_cut_away();
                // (Only where the frame has shadows: else the solid draws keep
                // their order.) Grass too, as the client darkens it; it isn't
                // a receiver of the map's (which bounds the map by them).
                let receives = may_shadow && (inst.receives_shadows || inst.grass) && !is_sky;
                // (Where the instance stands from the eye: its meshes of mesh
                // `alpha` under 1 are put in order by it, in the model's order
                // among themselves.)
                let instance_depth = -view.transform_point3(inst.transform.w_axis.truncate()).z;
                let rest = &inst.model.rest;
                let pose: &Vec<Mat4> = inst.pose.as_deref().unwrap_or(rest);
                // (A model whose textures are being read is drawn once they are.)
                let Some(surfaces) = self.surfaces(gpu, assets, inst, scene_env, scene_env_id)
                else {
                    waiting += 1;
                    continue;
                };
                let mut values_id = None;
                for (j, (mesh, surface)) in
                    inst.model.meshes.iter().zip(surfaces.iter()).enumerate()
                {
                    // (Its place among the scene's meshes.)
                    let place = places;
                    places += 1;
                    let replaced = inst.state.as_ref().and_then(|s| s.meshes.get(j));
                    // (Static geometry, a tile or a static placeable: its
                    // meshes of the same textures with the first one's alpha,
                    // and so its blending and `NO_DISCARD`, as the client
                    // draws them in one bucket.)
                    // (The tile run's hypotheses, paper A's tests only:
                    // [`TileBucket`].)
                    let keyed = |k: usize| {
                        inst.state
                            .as_ref()
                            .and_then(|s| s.meshes.get(k))
                            .is_some_and(|r| r.alpha.is_some())
                    };
                    let lead = match &self.tile_bucket {
                        TileBucket::Own { models }
                            if inst.tile
                                && models.contains(&inst.model.model.name.to_ascii_lowercase()) =>
                        {
                            j
                        }
                        TileBucket::OwnAnimated
                            if inst.tile && (keyed(j) || keyed(mesh.bucket)) =>
                        {
                            j
                        }
                        _ if inst.tile || inst.receives_shadows => mesh.bucket,
                        _ => j,
                    };
                    let today = if lead == j {
                        replaced.and_then(|r| r.alpha).unwrap_or(mesh.material.alpha)
                    } else {
                        let first = inst.state.as_ref().and_then(|s| s.meshes.get(lead));
                        let material =
                            inst.model.meshes.get(lead).map_or(1.0, |m| m.material.alpha);
                        first.and_then(|r| r.alpha).unwrap_or(material)
                    };
                    let shared = || {
                        lead != j
                            || inst
                                .model
                                .meshes
                                .iter()
                                .enumerate()
                                .any(|(k, m)| k != j && m.bucket == j)
                    };
                    let alpha = match &self.tile_bucket {
                        TileBucket::Area { texture, alpha }
                            if inst.tile
                                && mesh.material.texture.as_deref() == Some(texture.as_str()) =>
                        {
                            *alpha
                        }
                        TileBucket::File if inst.tile && shared() => {
                            inst.model.meshes.get(lead).map_or(1.0, |m| m.material.alpha)
                        }
                        _ => today,
                    } * inst.opacity;
                    // (Wholly see-through, or left out (Fade Geometry's): nothing
                    // to draw.)
                    if alpha <= 0.0 || replaced.is_some_and(|r| r.hidden) {
                        continue;
                    }
                    let world =
                        inst.transform * pose.get(mesh.node).copied().unwrap_or(Mat4::IDENTITY);
                    let moved = replaced.and_then(|r| r.vertices.as_ref());
                    // Bones: bind pose to current pose, in the skin node's space.
                    let bone_base = bones.len() as u32;
                    if let Some(skin) = &mesh.skin {
                        let skin_now = pose.get(mesh.node).copied().unwrap_or(Mat4::IDENTITY);
                        let to_skin = skin_now.inverse();
                        for (&b, inverse_bind) in skin.bones.iter().zip(&skin.inverse_bind) {
                            let now = pose.get(b).copied().unwrap_or(Mat4::IDENTITY);
                            bones.push(cols(to_skin * now * *inverse_bind));
                        }
                    }
                    // Out of the camera's sight: not drawn. A mesh that stays
                    // in its box, by its box; one a skin moves, by the box its
                    // bones carry it to; one whose vertices an animation
                    // replaces, by theirs. Also drives posed/animated light reach.
                    let (min, max) = if !is_sky {
                        match (moved, &mesh.skin) {
                            (Some(v), _) => vertices_box(v),
                            (None, Some(skin)) => {
                                let bones = &bones[bone_base as usize..];
                                posed_box(mesh.min, mesh.max, skin.weighed, skin.unweighed, bones)
                            }
                            (None, None) => (mesh.min, mesh.max),
                        }
                    } else {
                        (mesh.min, mesh.max)
                    };
                    let half = (max - min) * 0.5;
                    let centre = world.transform_point3((min + max) * 0.5);
                    let mut bounds = None;
                    if !is_sky {
                        let turned = glam::Mat3::from_mat4(world);
                        let around = turned.x_axis.abs() * half.x
                            + turned.y_axis.abs() * half.y
                            + turned.z_axis.abs() * half.z;
                        // (A material's own programs may offset the mesh by its
                        // MTR's `…Offset…` parameters, out of its box: its ball
                        // grown by as far. TDoD's grass, lifted 2 m, was left
                        // out where its box was below the view.)
                        let offset = if self.game_shaders { surface.slots.offset } else { 0.0 };
                        if frustum.hides(centre, around.length() + offset) {
                            bones.truncate(bone_base as usize);
                            hidden += 1;
                            continue;
                        }
                        // (Where it meets other see-through meshes: of a mesh
                        // that stays in its box only.)
                        if mesh.skin.is_none() && moved.is_none() {
                            bounds = Some(Bounds { min: centre - around, max: centre + around });
                        }
                    }
                    // (Linear: the material's as worked out once, else as an
                    // animation has it now.)
                    let [ambient, diffuse, emissive] = surface.linear;
                    // (The instance's own material: the tile border's.)
                    let (ambient, diffuse) = inst.material.map_or((ambient, diffuse), |m| (m, m));
                    let emissive = replaced.and_then(|r| r.selfillum).map_or(emissive, lin);
                    let [ambient, diffuse, emissive] =
                        [ambient, diffuse, emissive].map(|c| lighting.color(c));
                    let dynamic_range = moved.map(|v| {
                        let size = std::mem::size_of::<Vertex>() as u64;
                        let start = dynamic.len() as u64 * size;
                        dynamic.extend_from_slice(v);
                        (start, dynamic.len() as u64 * size)
                    });
                    let radius = world.transform_vector3(half).length();
                    // (The lights' ball: of a mesh a skin or an animation
                    // moves, the posed box's ball within a coarser one, so
                    // that one moving a little, an idle creature's, takes its
                    // lights as chosen frame after frame while it stays in
                    // it; its posed box's own ball changes every frame. They
                    // are chosen for its own ball, as a still mesh's are. A
                    // mesh its node carries about, alike once it has moved: an
                    // object's (a part hung from a node of a body moves by its
                    // instance's place, not by a pose), not a tile's or grass.)
                    let light_ball = if mesh.skin.is_some()
                        || moved.is_some()
                        || (!inst.tile
                            && !inst.grass
                            && reach_cache.moving(place, (centre, radius)))
                    {
                        coarse_ball(centre, radius)
                    } else {
                        (centre, radius)
                    };
                    let mat = &mesh.material;
                    let slots = &surface.slots;
                    let bound = surface.bound;
                    let flag = |b: bool| if b { 1.0 } else { 0.0 };
                    // See-through of its own, whatever the instance's opacity.
                    // (A cut-out is solid where it is not cut: its rim is not
                    // blended, as the client draws it, `transparencyhint 1`
                    // or not: `soft::reading_punch_cut` in `client_render`.)
                    let cut_out = surface.blending == Blending::Punchthrough;
                    let see_through = (surface.has_alpha && !surface.reflects && !cut_out)
                        || (mat.transparency_hint > 0 && !cut_out)
                        || slots.effect.is_some_and(|e| e.blend);
                    let pass = if fade_color.is_some() {
                        Pass::SkyFade
                    } else if is_sky {
                        Pass::Sky
                    } else if surface.blending == Blending::Additive {
                        Pass::Additive
                    } else if blended_by(alpha, inst.opacity, surface.blending) || see_through {
                        Pass::Blend
                    } else {
                        Pass::Opaque
                    };
                    // A mesh of mesh `alpha` under 1, of an instance drawn
                    // whole (not a cut-out, which is drawn solid), is drawn in
                    // one part, blended and writing its depth, in its model's
                    // order (by its instance's place, the meshes in the order
                    // they come), as the client draws them: a card listed after
                    // another and behind it is hidden where they overlap, and
                    // what is drawn after it (a ribbon, a see-through mesh's
                    // soft part) is hidden behind it (`reading_see_through_crossing`,
                    // `batch6_ribbon_sizes`). Its texture's soft edges are
                    // blended as they are, writing their depth as the client's
                    // do: a see-through texture on a mesh of `alpha` 1 (a
                    // plant's soft edge) is still drawn in two parts, below.
                    let ordered = pass == Pass::Blend
                        && inst.opacity >= 1.0
                        && alpha < 1.0
                        && surface.blending != Blending::Punchthrough;
                    // (A tile's or a static placeable's by its texture's
                    // alpha mean, before the dynamic ones': both are in the
                    // client's static buckets, `batch9_static_alpha_mean`
                    // and `batch9_static_tile_alpha_mean`. A dynamic
                    // object's by where it stands, grass by its own depth.)
                    let static_mean = ((inst.receives_shadows || inst.tile) && !inst.grass)
                        .then_some(surface.alpha_mean);
                    let by_object =
                        ordered || (pass == Pass::Blend && static_mean.is_none() && !inst.grass);
                    let sort_depth =
                        if by_object { instance_depth } else { -view.transform_point3(centre).z };
                    let order = see_through_order(pass == Pass::Blend, static_mean);
                    // A mesh solid of its own in an instance drawn see-through
                    // (a tile or a blueprint about to be placed): its depth is
                    // laid first, so that the instance's nearer surfaces hide
                    // its farther ones (a tile's water, nearer the eye by its
                    // middle, was drawn over its bridge).
                    // (A see-through mesh meets another where they do on the
                    // screen: its box there, worked out once for its two parts.)
                    // Wait until the shader is known. If it moves the vertices,
                    // only the enlarged box needs projecting.
                    let project = matches!(pass, Pass::Blend | Pass::Additive);
                    let mut ghost_solid = pass == Pass::Blend
                        && inst.opacity < 1.0
                        && alpha / inst.opacity >= 1.0
                        && !see_through;
                    // A see-through mesh the shadows fall on (a tile's leaves
                    // and decals, grass), drawn whole: its solid part before
                    // they are laid, and so under them, and its soft part,
                    // which hides nothing, after, darkened by their mask, as
                    // the client darkens both. Not water (deep water takes
                    // none in the client; shallow water shows them on its
                    // floor), nor a mesh of `alpha` under 1, drawn in one part
                    // in its model's order, nor an instance drawn see-through.
                    let soft_receives = receives
                        && pass == Pass::Blend
                        && !ordered
                        && inst.opacity >= 1.0
                        && !surface.water;
                    // (None of the sky is cut, whatever its texture's alpha:
                    // the game's sky program is made with `NO_DISCARD`.)
                    let discard = if is_sky { -1.0 } else { ALPHA_DISCARD };
                    // The most important lights that reach the mesh.
                    let set = reach_cache.reaching(
                        &mut reach,
                        light_ball,
                        (centre, radius),
                        place,
                        &mut chosen,
                    );
                    // The game's own shaders, where they can draw it: a mesh
                    // whose material names a program pair, with that pair; else
                    // a lit one Moonglow's shader does nothing of its own for,
                    // with the stock pair the engine would choose. Solid, or
                    // see-through in two parts as Moonglow draws it.
                    let game_pass = match pass {
                        Pass::Opaque => Some(crate::game::GamePass::Opaque),
                        Pass::Blend if ordered => Some(crate::game::GamePass::Ordered),
                        Pass::Blend => Some(crate::game::GamePass::Solid),
                        Pass::Additive => Some(crate::game::GamePass::Additive),
                        Pass::Sky => Some(crate::game::GamePass::Sky),
                        // (The horizon's fade: Moonglow's, in the fog's colour.)
                        Pass::SkyFade | Pass::Fringe => None,
                    };
                    // (The skybox: `vsvt`/`fst`, read from the client.)
                    let traits = crate::game::Traits { sky: is_sky, ..surface.traits };
                    // (Drawn by the game's programs, a mesh solid of its own in
                    // an instance drawn see-through, a blueprint about to be
                    // placed or a brush's tiles, still lays its depth first,
                    // by Moonglow's shader, below.)
                    let mut game_drawn = false;
                    if let Some(f) = &game_frame
                        && let Some(game_pass) = game_pass
                        && !inst.unlit
                        && mesh.skin.as_ref().is_none_or(|s| s.bones.len() <= 64)
                        && self.game_path(slots, surface)
                    {
                        // (`NO_DISCARD`: the material's, and the mesh's alpha
                        // as it is now.)
                        let no_discard = traits.sky
                            || (traits.water && slots.custom.is_none())
                            || crate::game::no_discard(
                                surface.textured,
                                surface.cut,
                                alpha,
                                slots.transparency,
                            );
                        if let Some(list) = &mut self.game_programs {
                            let (vs, fs, _) =
                                crate::game::program_pair(slots.custom.as_ref(), traits);
                            let node =
                                |n: usize| inst.model.model.nodes.get(n).map(|n| n.name.clone());
                            list.push(GameProgram {
                                model: inst.model.model.name.clone(),
                                node: node(mesh.node).unwrap_or_default(),
                                vs,
                                fs,
                                no_discard,
                            });
                        }
                        let pipelines = self.game_pipelines(
                            gpu,
                            assets,
                            slots,
                            traits,
                            no_discard,
                            dissolve,
                            mesh.skin.is_some(),
                            // (The engine makes a mesh tangents for a render
                            // hint alone, the model's or its MTR's.)
                            !mesh.tangents_made || slots.normal_variant,
                            game_pass,
                        );
                        // (Shiny water: the area's map.)
                        let (material, env_cube) = match surface.water_material {
                            Some(m) if traits.water && slots.custom.is_none() => m,
                            _ => (surface.material, surface.env_cube),
                        };
                        if let Some((p, fringe)) = pipelines
                            && self.game.fits(&p)
                        {
                            // (A program that moves the mesh's vertices, a
                            // sway or an offset, takes them out of its box: on
                            // the screen, its box grown by as far as they go.)
                            if project && p.moves {
                                let by = p.moved_by(MOVED, slots.offset);
                                let grown = |b: Bounds| Bounds {
                                    min: b.min - Vec3::splat(by),
                                    max: b.max + Vec3::splat(by),
                                };
                                bounds = bounds.map(grown);
                            }
                            if project {
                                bounds = bounds.map(|b| screen_box(on_screen, &b));
                            }
                            light_set.clear();
                            light_set.extend(chosen.iter().map(|(_, _, i)| *i));
                            // (The game's draws' sets numbered from 0 each frame.)
                            let lights_id = reach_cache.in_frame(set);
                            // Only the game shaders use these values. They
                            // change the uniform template, never the mesh's
                            // surfaces, slots or pipelines.
                            let overrides = inst
                                .material_values
                                .as_ref()
                                .filter(|rows| !rows.is_empty())
                                .zip(slots.mtr.as_deref())
                                .map(|(rows, mtr)| crate::game::MaterialValues {
                                    id: *values_id.get_or_insert_with(|| self.values_id(rows)),
                                    mtr,
                                    rows,
                                });
                            let d = crate::game::DrawValues {
                                world,
                                bones: &bones[bone_base as usize..],
                                ambient: ambient.extend(1.0).to_array(),
                                diffuse: diffuse.extend(alpha).to_array(),
                                emissive: emissive.extend(1.0).to_array(),
                                bound: std::array::from_fn(|i| {
                                    bound.get(i).copied().unwrap_or(false)
                                }),
                                env_cube,
                                no_env: inst.suppress_reflections,
                                alpha_discard: ALPHA_DISCARD,
                                cutaway: dissolve,
                                frame_lights,
                                light_index: &light_set,
                                lights: lights_id,
                                bbox: (mesh.min, mesh.max),
                                params: &slots.params,
                                overrides,
                                material,
                                texture_matrix: texture_turn(inst, mat),
                                blend_mode: 0,
                                particle_softness: 0.0,
                                skin: mesh.skin.as_ref().map(|_| {
                                    (
                                        std::ptr::from_ref(pose) as usize,
                                        std::ptr::from_ref(mesh) as usize,
                                    )
                                }),
                            };
                            timed += usize::from(p.timed);
                            let geometry = crate::game::Geometry::Mesh(mesh);
                            let mut draw =
                                self.game.push(p, material, geometry, dynamic_range, f, &d);
                            draw.selected = selected && pass.depth_write();
                            // (A solid draw that reads the framebuffer's copies,
                            // shiny water through `fswater`, or whose material
                            // samples the framebuffer: after them, and after
                            // the shadows.)
                            let reads_fb =
                                copies.is_some() && (draw.pipeline.wants_fb || slots.late);
                            draw.late = reads_fb && game_pass == crate::game::GamePass::Opaque;
                            // (Not one drawn after the copy, shiny water: its
                            // depth laid before the rest would hide what lies
                            // under it, a fountain's floor, from the copy
                            // it reads, and the ground showed through.)
                            ghost_solid &= !reads_fb;
                            draw.receives = receives
                                && !draw.late
                                && game_pass == crate::game::GamePass::Opaque;
                            match fringe {
                                None if game_pass == crate::game::GamePass::Opaque => {
                                    game_draws.push(draw)
                                }
                                // (Additive, the sky: a draw of its own, in its
                                // place among the others.)
                                None => {
                                    let at = game_blended.len() as u32;
                                    let game_batch = draw.batch_key();
                                    game_blended.push(draw);
                                    draws.push(Draw {
                                        pass,
                                        twosided: slots.twosided,
                                        depth: sort_depth,
                                        hint: mat.transparency_hint,
                                        order: if pass == Pass::Blend && !ordered {
                                            UNORDERED
                                        } else {
                                            order
                                        },
                                        nth: j as u16,
                                        uniform: 0,
                                        material: surface.material,
                                        mesh,
                                        dynamic: dynamic_range,
                                        game: Some(at),
                                        game_batch,
                                        bounds,
                                        instance: instance as u32,
                                        selected,
                                        receives: false,
                                        // (A see-through mesh drawn in one
                                        // part that reads the copy, shiny
                                        // water of `alpha` under 1, the
                                        // Shrine of Umberlee's: after it,
                                        // or it read a copy not yet made.)
                                        late: reads_fb && pass == Pass::Blend,
                                        after_soft: false,
                                        depth_first: false,
                                    });
                                }
                                Some(q) => {
                                    // Its two parts, among the see-through
                                    // meshes (the same blocks for both).
                                    let mut rest = self.game.again(&draw, q, f);
                                    rest.shaded = soft_receives;
                                    let at = game_blended.len() as u32;
                                    let batches = (draw.batch_key(), rest.batch_key());
                                    game_blended.push(draw);
                                    game_blended.push(rest);
                                    let draw = Draw {
                                        pass: Pass::Blend,
                                        twosided: slots.twosided,
                                        depth: sort_depth,
                                        hint: mat.transparency_hint,
                                        order: UNORDERED,
                                        nth: j as u16,
                                        uniform: 0,
                                        material: surface.material,
                                        mesh,
                                        dynamic: dynamic_range,
                                        game: Some(at),
                                        game_batch: batches.0,
                                        bounds,
                                        instance: instance as u32,
                                        selected,
                                        receives: soft_receives && !reads_fb,
                                        late: reads_fb,
                                        after_soft: false,
                                        depth_first: false,
                                    };
                                    draws.push(draw);
                                    draws.push(Draw {
                                        pass: Pass::Fringe,
                                        order,
                                        game: Some(at + 1),
                                        game_batch: batches.1,
                                        receives: false,
                                        ..draw
                                    });
                                }
                            }
                            if !ghost_solid {
                                continue;
                            }
                            game_drawn = true;
                        }
                    }
                    // The depth pass for a ghost keeps the game's box.
                    if project && !game_drawn {
                        bounds = bounds.map(|b| screen_box(on_screen, &b));
                    }
                    // The fallback also runs if a game program failed. Its
                    // rippling DDS uses the coarsest mip for opacity, even
                    // with a reflection or an opaque mean in the header.
                    // Laying its depth first hid a ghost's basin floor.
                    let ripple = surface.gray_water && !cut_out && !game_drawn;
                    ghost_solid &= !ripple;
                    let pass = if pass == Pass::Opaque && ripple {
                        // This mesh was solid when we projected the other
                        // blended meshes. Compare them all in screen space.
                        bounds = bounds.map(|b| screen_box(on_screen, &b));
                        Pass::Blend
                    } else {
                        pass
                    };
                    let first_light = named.len() as u32;
                    named.extend(chosen.iter().map(|&(_, _, i)| i));
                    let normal = if is_sky || fade_color.is_some() || inst.unlit {
                        Mat4::IDENTITY
                    } else {
                        (view * world).inverse().transpose()
                    };
                    let uniform = DrawUniform {
                        world: cols(world),
                        normal_matrix: cols(normal),
                        // MDL colours are gamma space; the game linearises
                        // them (read back from its uniforms).
                        diffuse: match fade_color {
                            // The fade: its colour, gamma space.
                            Some(c) => c.extend(1.0).to_array(),
                            None => diffuse.extend(alpha).to_array(),
                        },
                        ambient: ambient.extend(1.0).to_array(),
                        emissive: emissive.extend(1.0).to_array(),
                        params: [
                            discard,
                            if inst.suppress_reflections { -1.0 } else { flag(surface.reflects) },
                            flag(surface.textured),
                            // Unlit: 2 a marker (in its material's
                            // colour), 1 a decal and the sky.
                            if inst.unlit {
                                2.0
                            } else if surface.decal || is_sky {
                                1.0
                            } else {
                                0.0
                            },
                        ],
                        material: [
                            slots.specularity,
                            slots.roughness,
                            slots.metallicness,
                            flag(surface.has_alpha),
                        ],
                        maps: [flag(bound[1]), flag(bound[2]), flag(bound[3]), flag(bound[4])],
                        maps2: [
                            flag(bound[5]),
                            slots.displacement_offset,
                            slots.displacement_multiplier,
                            flag(slots.lit_normal_mapped),
                        ],
                        spec_color: slots
                            .specular_color
                            .map_or([0.0; 4], |c| lighting.color(c).extend(1.0).to_array()),
                        // (w: which part of a see-through mesh, below; 3 a
                        // cut-out, solid where it is not cut.)
                        extra: [
                            flag(surface.env_cube),
                            flag(is_sky),
                            flag(fade_color.is_some()),
                            if surface.blending == Blending::Punchthrough { 3.0 } else { 0.0 },
                        ],
                        water: {
                            let (far, fast) = surface.ripple.unwrap_or((0.0, 0.0));
                            [
                                far,
                                fast,
                                if surface.gray_water { 2.0 } else { flag(surface.water) },
                                0.0,
                            ]
                        },
                        uv_turn: {
                            let m = texture_turn(inst, mat);
                            [m.x_axis.x, m.x_axis.y, 0.0, 0.0]
                        },
                        effect: match slots.effect {
                            Some(e) => {
                                // 1 vertex colors, 2 alpha mask, 4 lightmap,
                                // 8 flow.
                                let mask = bound[6] && !e.lightmap;
                                let flow = bound[7] && e.slide_speed != 0.0;
                                let bits = u8::from(e.colors)
                                    + 2 * u8::from(mask)
                                    + 4 * u8::from(bound[6] && e.lightmap)
                                    + 8 * u8::from(flow);
                                [
                                    f32::from(bits),
                                    e.slide_speed,
                                    e.shadow_reduction,
                                    e.shadow_brightening,
                                ]
                            }
                            None => [0.0; 4],
                        },
                        // (w: the tangents were made, not the model's: the
                        // tangent frame is taken from the derivatives.)
                        light_count: [
                            chosen.len() as u32,
                            first_light,
                            bone_base,
                            u32::from(mesh.tangents_made) | (u32::from(dissolve) << 1),
                        ],
                    };
                    // A ghost's ripple, like a placed one's, needs the
                    // floor under it even if the model lists the water
                    // first. Keep the usual order for other ghosts.
                    let own_water = surface.water
                        && (pass == Pass::Opaque
                            || (pass == Pass::Blend && (inst.opacity >= 1.0 || ripple)));
                    let draw = Draw {
                        pass,
                        twosided: slots.twosided,
                        depth: sort_depth,
                        hint: mat.transparency_hint,
                        order: if own_water || (pass == Pass::Blend && !ordered) {
                            UNORDERED
                        } else {
                            order
                        },
                        nth: j as u16,
                        uniform: uniforms.len() as u32,
                        material: surface.material,
                        mesh,
                        dynamic: dynamic_range,
                        game: None,
                        game_batch: None,
                        bounds,
                        instance: instance as u32,
                        selected,
                        receives: (receives && pass == Pass::Opaque && !own_water) || soft_receives,
                        late: false,
                        after_soft: own_water,
                        depth_first: false,
                    };
                    // A see-through mesh is drawn in two parts: what is solid
                    // of it, then the rest.
                    if pass == Pass::Blend {
                        let part = |which: f32| {
                            let [cube, sky, fade, _] = uniform.extra;
                            DrawUniform { extra: [cube, sky, fade, which], ..uniform }
                        };
                        // (Its depth alone, before any of the rest is drawn.)
                        if ghost_solid {
                            uniforms.push(part(4.0));
                            draws.push(Draw { depth: f32::INFINITY, depth_first: true, ..draw });
                        }
                        // (The rest the game's programs draw, above: its two
                        // parts, the second a little towards the eye, and this
                        // depth laid a little away from it, so that laid by
                        // another shader it doesn't hide them.)
                        if game_drawn {
                            continue;
                        }
                        // (In one part, its depth written: model order.)
                        if ordered {
                            uniforms.push(part(0.0));
                            draws.push(Draw { uniform: uniforms.len() as u32 - 1, ..draw });
                            continue;
                        }
                        let draw = Draw { uniform: uniforms.len() as u32, ..draw };
                        uniforms.push(part(1.0));
                        draws.push(draw);
                        let [far, fast, water, _] = uniform.water;
                        let shaded = if soft_receives { 1.0 } else { 0.0 };
                        uniforms
                            .push(DrawUniform { water: [far, fast, water, shaded], ..part(2.0) });
                        draws.push(Draw {
                            pass: Pass::Fringe,
                            order: if own_water { UNORDERED } else { order },
                            uniform: draw.uniform + 1,
                            receives: false,
                            ..draw
                        });
                    } else {
                        uniforms.push(uniform);
                        draws.push(draw);
                    }
                }
            }
            match planning {
                Some(p) => p.join().unwrap_or_else(|e| std::panic::resume_unwind(e)),
                None => plan(),
            }
        });
        // (The lights' shadows' floor from the receivers the sun's plan
        // walked, else walked for here: one rule and one walk.)
        if let Some(light_plan) = &mut light_plan {
            let receivers = receivers.unwrap_or_else(|| crate::shadow::receivers(scene));
            light_plan.floor = crate::shadow::floor_of(receivers);
        }
        self.lights = lights;
        self.light_set = light_set;
        let shadowing = shadow_plan.is_some() || light_plan.is_some();
        // (No shadows after all: the solid draws in their order.)
        if may_shadow && !shadowing {
            draws.iter_mut().for_each(|d| d.receives = false);
            game_draws.iter_mut().for_each(|d| d.receives = false);
        }
        self.made = (draws.len(), game_draws.len(), game_blended.len() + 64);
        self.drawn = Drawn {
            meshes: draws.len() + game_draws.len(),
            hidden,
            game: game_draws.len() + game_blended.len(),
            timed,
            game_pending: self.game.busy(),
            textures_pending: waiting,
            sun_casters: shadow_plan.as_ref().map_or(0, |p| p.casters.len()),
            light_shadows: light_plan.as_ref().map_or(0, |p| p.lights.len()),
            lights_chosen: reach_cache.made,
            game_bone_slices: self.game.bones_written().0,
            game_bone_bytes: self.game.bones_written().1,
            game_solid: game_draws.len(),
            sorted_apart: game_draws.len() >= SORT_APART,
            ..Drawn::default()
        };
        // Opaque (in the order they came), then blended back to front
        // (the see-through meshes as `see_through_order` has them), then
        // additive. (Sorted by a number made of each,
        // and its place for the order they came in: sorting the draws
        // themselves by comparing them was a tenth of a large area's frame.)
        let mut keys = std::mem::take(&mut self.sort_keys);
        keys.clear();
        in_client_hint_order(&mut draws);
        keys.extend(draws.iter().enumerate().map(|(i, d)| {
            // (The see-through draws that read the framebuffer's copy, both
            // their parts: after it, and so after the other see-through
            // meshes, their soft parts too, which hide the water behind
            // them as the client's do.)
            let rank: u64 = match d.pass {
                Pass::Sky => 0,
                Pass::SkyFade => 1,
                // (Moonglow's own water: after the soft parts, `after_soft`
                // below.)
                Pass::Opaque if d.after_soft => 4,
                Pass::Opaque => 2,
                Pass::Blend if d.late => 5,
                Pass::Fringe if d.late => 6,
                Pass::Blend => 3,
                Pass::Fringe => 4,
                Pass::Additive => 7,
            };
            let key = if matches!(d.pass, Pass::Sky | Pass::SkyFade | Pass::Opaque) && !d.after_soft
            {
                // (What the shadows fall on first.)
                rank << 61 | u64::from(!d.receives) << 60
            } else if d.receives {
                // (A see-through receiver's solid part: after the solid
                // receivers, before the shadows are laid, by hint, then the
                // farthest first.)
                let bits = d.depth.to_bits();
                let ascending = if bits >> 31 == 1 { !bits } else { bits | 1 << 31 };
                let hint = u64::from(d.hint.min((1 << 27) - 1));
                2 << 61 | 1 << 59 | hint << 32 | u64::from(!ascending)
            } else if !d.late && d.order != UNORDERED {
                // (A see-through mesh's draw among the others, the soft
                // parts' rank: a static one's by its mean, then the
                // farthest first; a dynamic one's by where its object
                // stands, the farthest first, then the hint, then its
                // place in its model: `see_through_order`.)
                let bits = d.depth.to_bits();
                let ascending = if bits >> 31 == 1 { !bits } else { bits | 1 << 31 };
                let far_first = u64::from(!ascending);
                if d.order < DYNAMIC {
                    4 << 61 | u64::from(d.order) << 32 | far_first
                } else {
                    let hint = u64::from(d.hint.min(255));
                    4 << 61 | 1 << 60 | far_first << 24 | hint << 16 | u64::from(d.nth)
                }
            } else if d.after_soft {
                // (Moonglow's own water: after every soft part of the
                // rank, a dynamic one's too, whose keys keep under bit 56,
                // its solid parts, then its soft ones, each the farthest
                // first.)
                let bits = d.depth.to_bits();
                let ascending = if bits >> 31 == 1 { !bits } else { bits | 1 << 31 };
                let soft = u64::from(d.pass == Pass::Fringe);
                4 << 61 | 1 << 60 | 1 << 59 | soft << 32 | u64::from(!ascending)
            } else {
                // (The depth's bits in `total_cmp`'s order, the farthest
                // first.)
                let bits = d.depth.to_bits();
                let ascending = if bits >> 31 == 1 { !bits } else { bits | 1 << 31 };
                let hint = u64::from(d.hint.min((1 << 29) - 1));
                rank << 61 | hint << 32 | u64::from(!ascending)
            };
            (key, i as u32)
        }));
        keys.sort_unstable();
        let mut draws: Vec<Draw<'_>> = keys.iter().map(|&(_, i)| draws[i as usize]).collect();
        self.sort_keys = keys;

        // Draws of one mesh become one draw of as many instances, where
        // that takes no draw past one it meets (`batch.rs`): solid meshes
        // meet where their boxes do in the scene, see-through ones where
        // they do on the screen. And see-through draws of one pipeline and
        // material are drawn one after another where nothing between meets
        // them: in an area seen whole they are the most of its draws, in
        // the order of their depths, and binding a material and a pipeline
        // anew between them was the most of what wgpu did.
        let instancing = self.instancing;
        let batcher = &mut self.batcher;
        let mut batch_of = std::mem::take(&mut self.batch_of);
        let mut starts = std::mem::take(&mut self.starts);
        let mut order = std::mem::take(&mut self.order);
        std::thread::scope(|threads| {
            let contents = &self.material_contents;
            // The game's solid draws by pipeline and material, each set once
            // for its draws (those after the framebuffer's copy last, those
            // the shadows fall on first): sorted beside, on a thread of their
            // own where there are many.
            let solid = &mut game_draws;
            let rank = |d: &crate::game::GameDraw<'_>| (d.late, !d.receives);
            let sorting = if solid.len() >= SORT_APART {
                Some(threads.spawn(move || crate::game::sort(solid, contents, rank)))
            } else {
                crate::game::sort(solid, contents, rank);
                None
            };
            batcher.begin();
            batch_of.clear();
            let (mut pass, mut last) = (None, (u32::MAX, None));
            for d in &draws {
                let solid = matches!(d.pass, Pass::Sky | Pass::SkyFade | Pass::Opaque);
                // (What the shadows fall on and what not are apart: the
                // shadows are laid between.)
                if pass != Some((d.pass, d.receives)) {
                    pass = Some((d.pass, d.receives));
                    last = (u32::MAX, None);
                    // (Squares of a tile's size, and boxes a millimeter into
                    // each other at most taken to touch; on the screen, a
                    // sixteenth of it and a hundredth of a pixel.)
                    if solid { batcher.pass(10.0, 1e-3) } else { batcher.pass(0.125, 1e-5) }
                }
                // (A see-through, additive or sky draw of the game's: with
                // others of its pipeline, material and mesh where they don't
                // meet on the screen, as Moonglow's own; a skinned one by
                // itself.)
                let game_key = d.game.map(|_| d.game_batch);
                let key = match game_key {
                    Some(Some((pipeline, material))) => {
                        (std::ptr::from_ref(d.mesh) as usize, material, pipeline + 1, d.dynamic)
                    }
                    Some(None) => {
                        (usize::MAX - d.game.unwrap_or(0) as usize, u32::MAX, u32::MAX, None)
                    }
                    // (A depth laid first, by a pipeline of its own: not with
                    // the mesh's colour.)
                    None => (
                        std::ptr::from_ref(d.mesh) as usize,
                        d.material,
                        if d.depth_first { u32::MAX } else { 0 },
                        d.dynamic,
                    ),
                };
                let batch = if !instancing || matches!(game_key, Some(None)) {
                    batcher.place(key, None, None, None)
                } else if solid {
                    // (A model's own meshes in the order they came in.)
                    let after = last.1.filter(|_| last.0 == d.instance);
                    let batch = batcher.place(key, None, d.bounds, after);
                    last = (d.instance, Some(batch));
                    batch
                } else {
                    // (The pipeline: the game's, past Moonglow's four.)
                    let pipeline = match game_key {
                        Some(Some((pipeline, _))) => pipeline + 4,
                        _ => {
                            let own = u32::from(d.mesh.skin.is_some()) * 2 + u32::from(d.twosided);
                            if d.depth_first { u32::MAX - own } else { own }
                        }
                    };
                    // (And, for Moonglow's own pipelines, the chunk its
                    // mesh lies in: a dense area's see-through meshes of
                    // one material lie in a dozen, and a run of them in
                    // the order they came bound another chunk's buffers
                    // at most of its draws. The game's are left by
                    // material: their pipelines and groups cost more to
                    // set again than a chunk's buffers.)
                    let own = !(4..=u32::MAX - 4).contains(&pipeline);
                    let chunk = if own { d.mesh.chunk() as u32 } else { 0 };
                    let state = (pipeline, key.1, chunk);
                    batcher.place(key, Some(state), d.bounds, None)
                };
                batch_of.push(batch);
            }
            if let Some(s) = sorting {
                s.join().unwrap_or_else(|e| std::panic::resume_unwind(e));
            }
            batcher.in_order_into(&batch_of, &mut starts, &mut order);
        });
        self.batch_of = batch_of;
        let used = draws.iter().map(|d| d.material);
        self.kept.drawn(used.chain(game_draws.iter().chain(&game_blended).map(|d| d.material)));
        // The game's draws among them in the order they are drawn, so that
        // a batch's are instances in a row.
        if !game_blended.is_empty() {
            let mut taken: Vec<Option<crate::game::GameDraw<'_>>> =
                game_blended.drain(..).map(Some).collect();
            for &k in &order {
                if let Some(i) = draws[k as usize].game {
                    let at = game_blended.len() as u32;
                    game_blended.extend(taken[i as usize].take());
                    draws[k as usize].game = Some(at);
                }
            }
        }
        // (And the game's solid draws', as they are drawn.)
        self.drawn.batches = starts.len() - 1;
        // (Each instance's uniforms, by its number.)
        named[0] = named.len() as u32;
        named.extend(order.iter().map(|&d| draws[d as usize].uniform));
        frame_dirty |= upload(
            gpu,
            &mut self.order_buffer,
            "draw order",
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            &named,
            0,
        );
        self.named = named;

        // Bones: those Moonglow's own shader reads (each skinned draw its
        // first's place among all of them). With every skinned mesh drawn
        // by the game's programs, which take theirs to their own buffer,
        // none is sent here.
        let own_skinned =
            !bones.is_empty() && draws.iter().any(|d| d.game.is_none() && d.mesh.skin.is_some());
        frame_dirty |= upload(
            gpu,
            &mut self.bone_buffer,
            "bones",
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            if own_skinned { &bones[..] } else { &[] },
            64,
        );

        // Replaced vertices.
        upload(
            gpu,
            &mut self.dynamic_buffer,
            "dynamic vertices",
            wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            &dynamic,
            0,
        );

        // Upload per-draw data.
        frame_dirty |= upload(
            gpu,
            &mut self.draw_buffer,
            "draws",
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            &uniforms,
            0,
        );

        // The shadows' mask, while the view's frames lay shadows: what the
        // soft parts drawn after them read ([`crate::shadow::Mask`]).
        if shadowing {
            let samples = self.sample_count;
            if kept_view.mask.as_ref().is_none_or(|m| m.size != size || m.samples != samples) {
                if let Some(old) = kept_view.mask.take() {
                    self.game.forget_mask(old.id);
                }
                kept_view.mask = Some(crate::shadow::Mask::new(&gpu.device, size, samples));
            }
        } else if let Some(old) = kept_view.mask.take() {
            self.game.forget_mask(old.id);
        }
        let mask = kept_view.mask.as_ref();
        self.game.set_mask(mask.map(|m| crate::game::MaskView {
            id: m.id,
            view: m.view.clone(),
            of: all_copies.map(|c| c.id),
        }));
        let mask_id = mask.map_or(0, |m| m.id);

        // Bind groups.
        // (The view's frame group, made again where a buffer it binds was,
        // or its mask.)
        if frame_dirty {
            self.frame_buffers += 1;
        }
        let made_on = (self.frame_buffers, mask_id);
        if kept_view.frame_group.as_ref().is_none_or(|(g, m, _)| (*g, *m) != made_on) {
            let mask_view = mask.map_or(&self.white.view, |m| &m.view);
            let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("frame"),
                layout: &self.frame_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: self.frame_buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: self.light_buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: self.bone_buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: self.draw_buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 4,
                        resource: self.order_buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 5,
                        resource: wgpu::BindingResource::TextureView(mask_view),
                    },
                ],
            });
            kept_view.frame_group = Some((made_on.0, made_on.1, group));
            self.drawn.frame_group_made = true;
        }
        let frame_group = kept_view.frame_group.as_ref().map(|(.., g)| g.clone());

        // Particles: punch-through, then blended by render order, then
        // additive; their textures bind like meshes'.
        // Simulation has already advanced. Avoid the upload and, for the
        // last soft particle, the framebuffer copy. Never cull a shader
        // that might move the batch back into the picture.
        let mut batches: Vec<_> = scene
            .particles
            .iter()
            .filter(|b| {
                if b.vertices.is_empty() {
                    return false;
                }
                let fixed = &mut self.cache.particle_positions_fixed;
                if self.game_shaders && *fixed == Some(false) {
                    return true;
                }
                !frustum.hides_points(b.vertices.iter().map(|v| Vec3::from(v.pos)))
                    || (self.game_shaders
                        && !*fixed.get_or_insert_with(|| assets.projects_particles_in_place()))
            })
            .collect();
        batches.sort_by_key(|b| {
            let rank = match b.blend {
                ParticleBlend::PunchThrough => 0,
                ParticleBlend::Normal => 1,
                ParticleBlend::Lighten => 2,
            };
            (rank, b.render_order)
        });
        let mut particle_vertices = std::mem::take(&mut self.particle_vertices);
        particle_vertices.clear();
        let mut particle_draws = std::mem::take(&mut self.particle_draws);
        particle_draws.clear();
        // (Particles whose texture is being read apart: drawn once it is.)
        if self.textures_apart && self.reader.is_some() {
            let mut kept = Vec::with_capacity(batches.len());
            for b in batches {
                let read =
                    |r: &mut Self, t: &str| r.texture_read(gpu, assets, t, Role::Particle).is_ok();
                if b.texture.as_deref().is_none_or(|t| read(self, t)) && read(self, "chrome1") {
                    kept.push(b);
                }
            }
            batches = kept;
        }
        // (Each draw's `particleSoftness`: the batch's, with
        // `soft_particles`.)
        let mut particle_softness = std::mem::take(&mut self.particle_softness);
        particle_softness.clear();
        for b in &batches {
            let group = match self.cache.particle_materials.get(&b.texture) {
                Some(group) => *group,
                None => {
                    // (Its picture read as a particle's first, so that
                    // the material finds it kept as stored.)
                    let picture = b.texture.as_deref();
                    let picture =
                        picture.and_then(|t| self.texture(gpu, assets, t, Role::Particle));
                    let filtering = picture.map_or(Filtering::Linear, |t| t.filtering);
                    let mut names: [Option<String>; SLOTS] = Default::default();
                    names[0] = b.texture.clone();
                    let key: MaterialKey = (names, "chrome1".into(), ((false, false), filtering));
                    let group = self.material_group(gpu, assets, &key);
                    self.cache.particle_materials.insert(b.texture.clone(), group);
                    group
                }
            };
            let start = particle_vertices.len() as u32;
            match b.tint {
                Some(at) => {
                    let light = crate::lighting::tint(scene, &mut reach, &mut chosen, at);
                    particle_vertices.extend(b.vertices.iter().map(|v| {
                        let mut v = *v;
                        for (c, l) in v.color.iter_mut().zip(light.to_array()) {
                            *c *= l;
                        }
                        v
                    }));
                }
                None => particle_vertices.extend_from_slice(&b.vertices),
            }
            // (Moonglow's own shader fades a soft one through the target's
            // depth copy, as the game's does.)
            let own_soft =
                if self.soft_particles && all_copies.is_some() { b.softness } else { 0.0 };
            for v in &mut particle_vertices[start as usize..] {
                v.softness = own_soft;
            }
            self.kept.drawn([group]);
            particle_draws.push((b.blend, group, start..particle_vertices.len() as u32, None));
            particle_softness.push(if self.soft_particles { b.softness } else { 0.0 });
        }
        // The particles through `vsparticle`/`fsparticle` (read from the
        // client: `NO_DISCARD` 1 but for punch-through, `blendMode` the
        // blend, `particleSoftness` by the emitter's size); where their
        // pipeline isn't ready, Moonglow's own. (A soft one reads the
        // framebuffer's depth copy: the frame makes it.)
        let mut soft_particles = false;
        if let Some(f) = &game_frame {
            use crate::game::Ready;
            let (format, samples, wait) =
                (self.color_format, self.sample_count, !self.game_background);
            for (k, (blend, group, range, game)) in particle_draws.iter_mut().enumerate() {
                let rank = match blend {
                    ParticleBlend::PunchThrough => 0,
                    ParticleBlend::Normal => 1,
                    ParticleBlend::Lighten => 2,
                };
                let Ready::Yes(p) = self.game.pipeline(
                    gpu,
                    assets,
                    &self.particle_keys[rank],
                    format,
                    samples,
                    wait,
                ) else {
                    continue;
                };
                if !self.game.fits(&p) {
                    continue;
                }
                let textured = batches[k]
                    .texture
                    .as_deref()
                    .is_some_and(|t| self.texture(gpu, assets, t, Role::Particle).is_some());
                let mut bound = [false; 16];
                bound[0] = textured;
                let d = crate::game::DrawValues {
                    world: Mat4::IDENTITY,
                    ambient: [1.0; 4],
                    diffuse: [1.0; 4],
                    emissive: [0.0, 0.0, 0.0, 1.0],
                    bound,
                    alpha_discard: ALPHA_DISCARD,
                    lights: u32::MAX,
                    material: *group,
                    texture_matrix: Mat4::IDENTITY,
                    blend_mode: match blend {
                        ParticleBlend::Normal => 0,
                        ParticleBlend::Lighten => 1,
                        ParticleBlend::PunchThrough => 2,
                    },
                    // (Faded through the framebuffer's depth copy: only
                    // where the target has copies.)
                    particle_softness: if copies.is_some() { particle_softness[k] } else { 0.0 },
                    ..Default::default()
                };
                soft_particles |= d.particle_softness > 0.0;
                if let Some(list) = &mut self.game_programs {
                    let key = &self.particle_keys[rank];
                    list.push(GameProgram {
                        model: "(particles)".into(),
                        node: format!("{blend:?}"),
                        vs: key.vs.clone(),
                        fs: key.fs.clone(),
                        no_discard: key.no_discard,
                    });
                }
                let geometry = crate::game::Geometry::Particles(range.start, range.end);
                *game = Some(game_blended.len());
                game_blended.push(self.game.push(p, *group, geometry, None, f, &d));
                self.drawn.game += 1;
            }
            self.drawn.game_pending = self.game.busy();
        }
        upload(
            gpu,
            &mut self.particle_buffer,
            "particles",
            wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            &particle_vertices,
            0,
        );
        let mut line_vertices = std::mem::take(&mut self.line_vertices);
        line_vertices.clear();
        line_vertices.extend(scene.lines.iter().flat_map(|l| {
            [l.from, l.to].map(|p| LineVertex { pos: p.to_array(), color: l.color })
        }));
        upload(
            gpu,
            &mut self.line_buffer,
            "lines",
            wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            &line_vertices,
            0,
        );
        // The line shapes: the lines of those not drawn last frame sent,
        // and every copy; each shape's copies drawn by one draw.
        let shapes = self.line_shapes(gpu, &scene.line_shapes, &mut kept_view.shapes);
        // The fills: the triangles of those not drawn last frame sent, and
        // a color each.
        let fills = self.fill_draws(gpu, &scene.fills, &mut kept_view.fills);
        // The boxes' copies (none sent where there are none), and whether
        // any has an edge to draw under the lines.
        let mut box_copies = std::mem::take(&mut self.box_copies);
        box_copies.clear();
        box_copies.extend(scene.boxes.iter().map(BoxRaw::of));
        let box_edges = box_copies.iter().any(|b| b.widths[1] > 0.0);
        // The outlines: one copy each after the boxes', of their lines
        // kept on the GPU.
        let outlines = outline_buffers(gpu, &scene.outlines, &mut kept_view.outlines);
        box_copies.extend(scene.outlines.iter().filter(|o| !o.lines.is_empty()).map(|o| {
            BoxRaw::of(&crate::BoxCopy {
                transform: glam::Mat4::IDENTITY,
                line: o.line,
                edge: None,
            })
        }));
        if !box_copies.is_empty() {
            upload(
                gpu,
                &mut self.box_buffer,
                "boxes",
                wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                &box_copies,
                0,
            );
        }
        // The game's shaders' blocks and bind groups (the solid draws sorted
        // above).
        // (Those after the framebuffer's copy, last.)
        let early = game_draws.iter().take_while(|d| !d.late).count();
        // (Those the shadows fall on, first.)
        let received = game_draws.iter().take_while(|d| !d.late && d.receives).count();
        // The copies are filled where a draw reads them: the pass is cut
        // after the solid meshes, and the copy made.
        // (And where Moonglow's own particle shader fades a soft one.)
        let own_soft = particle_draws.iter().zip(&batches).any(|((blend, _, _, game), b)| {
            game.is_none() && *blend != ParticleBlend::PunchThrough && b.softness > 0.0
        }) && self.soft_particles;
        let copying = all_copies.filter(|_| {
            own_soft
                || copies.is_some()
                    && (early < game_draws.len()
                        || soft_particles
                        || game_blended.iter().any(|d| d.pipeline.wants_fb))
        });
        if let Some(c) = copying
            && kept_view.particle_depth.as_ref().is_none_or(|(id, _)| *id != c.id)
        {
            let group = particle_depth_group(&gpu.device, &self.particle_depth_layout, &c.depth);
            kept_view.particle_depth = Some((c.id, group));
        }
        self.game.set_framebuffer(copying.map(|c| crate::game::FbViews {
            color: c.color.clone(),
            depth: c.depth.clone(),
            id: c.id,
        }));
        if copying.is_some() && self.copier.is_none() {
            self.copier = Some(crate::framebuffer::Copier::new(
                &gpu.device,
                self.color_format,
                self.sample_count,
            ));
        }
        if !game_draws.is_empty() || !game_blended.is_empty() {
            self.game.upload(gpu, &mut game_draws, &mut game_blended);
            let (white, white_cube) = (self.white.clone(), self.white_cube.clone());
            let noise = self.texture(gpu, assets, "solid_noise", Role::Map);
            let env_sampler = self.env_sampler.clone();
            // (Draws of one pipeline and material in a row: looked up once.)
            let mut last = None;
            for d in game_draws.iter().chain(&game_blended) {
                let this = (d.pipeline_id(), d.material);
                if last == Some(this) || self.game.prepared(d) {
                    last = Some(this);
                    continue;
                }
                last = Some(this);
                let key =
                    self.material_keys[d.material as usize].clone().expect("live material slot");
                let textures: Vec<Option<Arc<TextureEntry>>> = key
                    .0
                    .iter()
                    .enumerate()
                    .map(|(i, n)| {
                        n.as_deref().and_then(|t| self.texture(gpu, assets, t, Role::of_slot(i)))
                    })
                    .collect();
                let env = self.texture(gpu, assets, &key.1, Role::Picture);
                let sampler = self.sampler(gpu, key.2);
                let (env_view, cube_view) = match &env {
                    _ if key.1 == NO_ENV => {
                        let (flat, cube) = self.black_env.get_or_insert_with(|| {
                            let face = mg_image::Rgba { width: 1, height: 1, data: vec![0; 4] }
                                .into_texture(true);
                            (
                                GpuTexture::solid(gpu, "no reflection", [0; 4]),
                                GpuTexture::upload_cube(
                                    gpu,
                                    "no reflection",
                                    &std::array::from_fn(|_| face.clone()),
                                ),
                            )
                        });
                        (&flat.view, &cube.view)
                    }
                    Some(t) if t.cube => (&white.view, &t.gpu.view),
                    Some(t) => (&t.gpu.view, &white_cube.view),
                    None => (&white.view, &white_cube.view),
                };
                let views = crate::game::MaterialViews {
                    slots: std::array::from_fn(|i| textures[i].as_ref().map(|t| &t.gpu.view)),
                    env: env_view,
                    env_cube: cube_view,
                    noise: noise.as_ref().map_or(&white.view, |t| &t.gpu.view),
                    white: &white.view,
                    white_cube: &white_cube.view,
                    sampler: &sampler,
                    env_sampler: &env_sampler,
                };
                self.game.prepare(gpu, d, &views);
            }
        }
        let bg = scene.background;
        // (The caller's encoder, submitted by the caller; else one of its
        // own, submitted at the end.)
        let mut own = None;
        let mut encoder: &mut wgpu::CommandEncoder = match given {
            Some(encoder) => encoder,
            None => own.insert(gpu.device.create_command_encoder(&Default::default())),
        };
        let stamps = self.frame_stamps.take();
        if let Some((queries, i)) = &stamps {
            stamp(encoder, queries, *i);
        }
        // The shadow maps, before the scene (none for the volumes).
        let volumes = self.shadow_volumes;
        // (A view drawn without the volumes lets go of their target: as
        // large as its picture's own depth, with its samples.)
        if !(shadowing && volumes) {
            kept_view.stencil = None;
        }
        if shadowing && !volumes {
            let maps =
                self.shadow_maps.get_or_insert_with(|| crate::shadow::ShadowMaps::new(&gpu.device));
            if let Some(plan) = &shadow_plan {
                self.drawn.sun_map_drawn = maps.cast(gpu, encoder, plan, &mut kept_view.sun);
            }
            if let Some(plan) = &light_plan {
                self.drawn.light_maps_drawn = maps.cast_lights(gpu, encoder, plan, camera, size);
            }
        }
        {
            let frame_group = frame_group.as_ref().expect("frame group built above");
            // (Cut for the framebuffer's copy: the multisampled picture is
            // resolved at the end of the second pass alone.)
            let first_resolve = if copying.is_some() { None } else { resolve };
            // (And cut where the shadows are laid, over what they fall on:
            // resolved after.)
            let mut shadowed = !shadowing;
            let resolve_now = if shadowed { first_resolve } else { None };
            let mut pass = scene_pass(encoder, target, resolve_now, depth, Some(bg));
            pass.set_bind_group(0, frame_group, &[]);
            let mut copied = copying.is_none();
            // (A pipeline or a material that is the last draw's stays as
            // it is, and a draw's own values are found by its instance
            // number: binding a material and the draw's values anew for
            // every draw was a quarter of drawing a large area.)
            let (mut pipeline, mut material) = (None, None);
            let (mut materials, mut pipelines) = (0, 0);
            // The game's shaders' draws, after the solid ones of Moonglow's.
            let mut game_drawn = game_draws.is_empty();
            // (What the game's draws left bound, and whether Moonglow's own
            // must bind its frame again before it draws.)
            let mut game_bound = crate::game::Bound3::default();
            let mut own_lost = false;
            // Ends the pass, lays the shadows over what is drawn and
            // begins the next over it.
            // (The game's solid draws the shadows fall on: before the
            // see-through receivers' solid parts, which blend over them.)
            let mut received_drawn = false;
            macro_rules! draw_received {
                () => {{
                    if !received_drawn {
                        let (dynamic, particles) = (&self.dynamic_buffer, &self.particle_buffer);
                        let received = &game_draws[..received];
                        let before = game_bound.mesh.chunks;
                        self.drawn.batches += self.game.draw(
                            &mut pass,
                            received,
                            dynamic,
                            particles,
                            &mut game_bound,
                        );
                        self.drawn.solid_chunks += game_bound.mesh.chunks - before;
                        received_drawn = true;
                    }
                }};
            }
            macro_rules! lay_shadows {
                () => {{
                    draw_received!();
                    drop(pass);
                    if let Some(mask) = &kept_view.mask {
                        mask.clear(&mut encoder);
                    }
                    let format = (self.color_format, self.sample_count);
                    let mask = kept_view.mask.as_ref().expect("a mask where there are shadows");
                    if volumes {
                        let (device, waker) = (&gpu.device, &self.game.waker);
                        let held = &self.volumes_held;
                        let now = self.kept.now;
                        let vols = self.volumes.get_or_insert_with(|| {
                            let mut v = crate::volume::ShadowVolumes::new(
                                device,
                                waker.clone(),
                                held.clone(),
                            );
                            v.meshes.begin(now);
                            v
                        });
                        vols.meshes.apart = self.volumes_apart;
                        self.drawn.volumes_pending = vols.lay(
                            gpu,
                            &mut encoder,
                            (target, depth),
                            mask,
                            format,
                            (shadow_plan.as_ref(), light_plan.as_ref()),
                            camera,
                            size,
                            scene.fog,
                            &mut kept_view.stencil,
                            stable_targets.then_some(&mut kept_view.vol_copy_group),
                            stable_targets.then_some(&mut kept_view.vol_darken_groups),
                        );
                    }
                    if let (false, Some(plan), Some(maps), Some(map)) =
                        (volumes, &shadow_plan, &mut self.shadow_maps, &kept_view.sun)
                    {
                        let targets = (target, depth);
                        maps.darken(
                            gpu,
                            &mut encoder,
                            targets,
                            mask,
                            format,
                            (plan, map),
                            camera,
                            size,
                            scene.fog,
                            stable_targets.then_some(&mut kept_view.sun_darken_group),
                        );
                    }
                    if let (false, Some(plan), Some(maps)) =
                        (volumes, &light_plan, &mut self.shadow_maps)
                    {
                        let targets = (target, depth);
                        maps.darken_lights(
                            gpu,
                            &mut encoder,
                            targets,
                            mask,
                            format,
                            plan,
                            camera,
                            size,
                            scene.fog,
                            stable_targets.then_some(&mut kept_view.lights_darken_group),
                        );
                    }
                    pass = scene_pass(&mut encoder, target, first_resolve, depth, None);
                    game_bound.new_pass();
                    shadowed = true;
                    own_lost = true;
                }};
            }
            for batch in starts.windows(2) {
                // (A batch's draws are of one mesh and one material.)
                let d = &draws[order[batch[0] as usize] as usize];
                if !shadowed && d.receives && d.pass != Pass::Opaque && !received_drawn {
                    draw_received!();
                    own_lost = true;
                }
                if !shadowed && !(matches!(d.pass, Pass::Sky | Pass::SkyFade) || d.receives) {
                    lay_shadows!();
                }
                // (What is solid of the scene ends at the first draw neither
                // solid nor under the shadows.)
                let solid_draw = matches!(d.pass, Pass::Sky | Pass::SkyFade)
                    || (d.pass == Pass::Opaque && !d.after_soft);
                let past_solid = !(solid_draw || d.receives);
                if !game_drawn && past_solid {
                    let (dynamic, particles) = (&self.dynamic_buffer, &self.particle_buffer);
                    let solid = &game_draws[received..early];
                    let before = game_bound.mesh.chunks;
                    self.drawn.batches +=
                        self.game.draw(&mut pass, solid, dynamic, particles, &mut game_bound);
                    self.drawn.solid_chunks += game_bound.mesh.chunks - before;
                    game_drawn = true;
                    own_lost = true;
                }
                // (The framebuffer's copy after the see-through meshes, as
                // the client's water reads it: before what reads it and
                // what is added.)
                let past_copy = d.late || d.pass == Pass::Additive;
                if !copied && past_copy {
                    drop(pass);
                    let (next, batches) = self.copy_and_draw_late(
                        gpu,
                        encoder,
                        copying,
                        (target, resolve, depth),
                        stable_targets.then_some(&mut kept_view.copy_group),
                        &game_draws[early..],
                        &mut game_bound,
                    );
                    pass = next;
                    self.drawn.batches += batches;
                    copied = true;
                    own_lost = true;
                }
                if let Some(i) = d.game {
                    // (The batch's draws, in a row.)
                    let n = (batch[1] - batch[0]) as usize;
                    let draws = &game_blended[i as usize..i as usize + n];
                    let (dynamic, particles) = (&self.dynamic_buffer, &self.particle_buffer);
                    let _ = self.game.draw(&mut pass, draws, dynamic, particles, &mut game_bound);
                    own_lost = true;
                    continue;
                }
                if own_lost {
                    pass.set_bind_group(0, frame_group, &[]);
                    (pipeline, material) = (None, None);
                    // (The game's draws bind their pipeline and groups
                    // again after; the mesh's vertices and indices stay.)
                    game_bound.lost();
                    own_lost = false;
                }
                let key = (d.pass, d.mesh.skin.is_some(), d.twosided, d.depth_first);
                if pipeline != Some(key) {
                    pass.set_pipeline(&self.pipelines[&key]);
                    pipeline = Some(key);
                    pipelines += 1;
                }
                if material != Some(d.material) {
                    pass.set_bind_group(
                        1,
                        self.groups[d.material as usize].as_ref().expect("live material slot"),
                        &[],
                    );
                    material = Some(d.material);
                    materials += 1;
                }
                let base = game_bound.mesh.bind(
                    &mut pass,
                    d.mesh,
                    d.dynamic,
                    &self.dynamic_buffer,
                    Some(1),
                );
                let first = d.mesh.first_index;
                pass.draw_indexed(first..first + d.mesh.index_count, base, batch[0]..batch[1]);
            }
            if !shadowed {
                lay_shadows!();
            }
            let _ = (shadowed, own_lost, received_drawn);
            if !game_drawn {
                let (dynamic, particles) = (&self.dynamic_buffer, &self.particle_buffer);
                let solid = &game_draws[received..early];
                let before = game_bound.mesh.chunks;
                self.drawn.batches +=
                    self.game.draw(&mut pass, solid, dynamic, particles, &mut game_bound);
                self.drawn.solid_chunks += game_bound.mesh.chunks - before;
            }
            if !copied {
                drop(pass);
                let (next, batches) = self.copy_and_draw_late(
                    gpu,
                    encoder,
                    copying,
                    (target, resolve, depth),
                    stable_targets.then_some(&mut kept_view.copy_group),
                    &game_draws[early..],
                    &mut game_bound,
                );
                pass = next;
                self.drawn.batches += batches;
            }
            self.drawn.materials = materials + game_bound.materials;
            self.drawn.pipelines = pipelines + game_bound.pipelines;
            // (Moonglow's particle pipeline's frame and vertices, bound
            // again after a game draw.)
            let mut own_bound = false;
            for (blend, group, range, game) in &particle_draws {
                if let Some(i) = game {
                    let draw = std::slice::from_ref(&game_blended[*i]);
                    let (dynamic, particles) = (&self.dynamic_buffer, &self.particle_buffer);
                    let _ = self.game.draw(&mut pass, draw, dynamic, particles, &mut game_bound);
                    own_bound = false;
                    continue;
                }
                if !own_bound {
                    pass.set_bind_group(0, &self.particle_frame, &[]);
                    let depth = match (copying, &kept_view.particle_depth) {
                        (Some(c), Some((id, group))) if *id == c.id => group,
                        _ => &self.particle_depth_none,
                    };
                    pass.set_bind_group(2, depth, &[]);
                    pass.set_vertex_buffer(0, self.particle_buffer.slice(..));
                    own_bound = true;
                    // (The game's draws bind theirs again after.)
                    game_bound.lost();
                    game_bound.mesh.forget_vertices();
                }
                pass.set_pipeline(&self.particle_pipelines[blend]);
                pass.set_bind_group(
                    1,
                    self.groups[*group as usize].as_ref().expect("live particle material slot"),
                    &[],
                );
                pass.draw(range.clone(), 0..1);
            }
            self.drawn.chunks = game_bound.mesh.chunks;
            self.drawn.index_chunks = game_bound.mesh.index_chunks;
            // The fills, under the lines: over the ground and the meshes
            // and particles drawn so far, hidden behind what is nearer.
            if !fills.is_empty() {
                pass.set_pipeline(&self.fill_pipeline);
                pass.set_bind_group(0, &self.particle_frame, &[]);
                pass.set_vertex_buffer(1, self.fill_color_buffer.slice(..));
                for (n, key) in fills.iter().enumerate() {
                    let fill = &kept_view.fills[key];
                    pass.set_vertex_buffer(0, fill.buffer.slice(..));
                    pass.draw(0..fill.corners, n as u32..n as u32 + 1);
                }
                self.drawn.fills = fills.len();
            }
            if !line_vertices.is_empty() {
                pass.set_pipeline(&self.line_pipeline);
                pass.set_bind_group(0, &self.particle_frame, &[]);
                pass.set_vertex_buffer(0, self.line_buffer.slice(..));
                pass.draw(0..line_vertices.len() as u32, 0..1);
            }
            if !shapes.is_empty() {
                pass.set_pipeline(&self.line_copy_pipeline);
                pass.set_bind_group(0, &self.particle_frame, &[]);
                pass.set_vertex_buffer(1, self.line_copy_buffer.slice(..));
                for (key, copies) in &shapes {
                    let shape = &kept_view.shapes[key];
                    pass.set_vertex_buffer(0, shape.buffer.slice(..));
                    pass.draw(0..shape.ends, copies.clone());
                }
            }
            // The boxes, over everything: every edge, then every line.
            if !scene.boxes.is_empty() {
                let copies = 0..scene.boxes.len() as u32;
                pass.set_bind_group(0, &self.particle_frame, &[]);
                pass.set_vertex_buffer(0, self.box_cube.slice(..));
                pass.set_vertex_buffer(1, self.box_buffer.slice(..));
                if box_edges {
                    pass.set_pipeline(&self.box_edge_pipeline);
                    pass.draw(0..BOX_CUBE_CORNERS, copies.clone());
                    self.drawn.box_draws += 1;
                }
                pass.set_pipeline(&self.box_line_pipeline);
                pass.draw(0..BOX_CUBE_CORNERS, copies);
                self.drawn.box_draws += 1;
                self.drawn.boxes = scene.boxes.len();
            }
            // And the outlines, as the boxes' lines.
            if !outlines.is_empty() {
                pass.set_pipeline(&self.box_line_pipeline);
                pass.set_bind_group(0, &self.particle_frame, &[]);
                pass.set_vertex_buffer(1, self.box_buffer.slice(..));
                for (n, key) in outlines.iter().enumerate() {
                    let shape = &kept_view.outlines[key];
                    let copy = (scene.boxes.len() + n) as u32;
                    pass.set_vertex_buffer(0, shape.buffer.slice(..));
                    pass.draw(0..shape.ends, copy..copy + 1);
                }
                self.drawn.outlines = outlines.len();
            }
        }
        if let Some(request) = selection {
            self.draw_mask(
                encoder,
                request.mask,
                frame_group.as_ref().expect("frame group built above"),
                &draws,
                &order,
                game_draws.iter().chain(&game_blended),
            );
        }
        if let Some((queries, i)) = &stamps {
            stamp(encoder, queries, i + 1);
        }
        match own {
            Some(own) => {
                gpu.submit([own.finish()]);
            }
            None => self.encoded_at = Some(gpu.submits()),
        }
        drop(draws);
        (self.uniforms, self.bones, self.dynamic) = (uniforms, bones, dynamic);
        (self.starts, self.order) = (starts, order);
        self.chosen = chosen;
        self.particle_vertices = particle_vertices;
        self.particle_draws = particle_draws;
        self.particle_softness = particle_softness;
        self.line_vertices = line_vertices;
        self.box_copies = box_copies;
        kept_view.reach = reach_cache;
        self.views.put(view_key, kept_view);
    }

    /// Lets go of what is kept for the view drawn into `targets`, which
    /// are let go of (a view not shown for a while, a tab closed, a
    /// picture drawn once): the bind groups on their framebuffer copies,
    /// which held the copies on the GPU, and what the view kept from frame
    /// to frame (its shadow map, its stencil volumes' target, its meshes'
    /// lights, its line shapes).
    ///
    /// A view that only drops its targets has the same let go of at the
    /// next frame drawn, of any view; a view that then draws nothing (the
    /// last 3D view closed) holds its copies until then.
    pub fn let_go_of(&mut self, targets: &Targets) {
        self.forget_copies(targets.copies.id);
        self.views.forget(targets.copies.id);
    }

    /// Lets go of the bind groups on the framebuffer copies numbered `id`.
    /// (The view's frame group, which binds its mask, goes with what is
    /// kept for the view.)
    fn forget_copies(&mut self, id: u64) {
        self.game.forget_framebuffer(id);
    }

    /// How many views have something kept for them, for tests.
    #[doc(hidden)]
    pub fn views_kept(&self) -> usize {
        self.views.len()
    }

    /// What is kept for the view drawn into `targets` (`None`: nothing,
    /// as [`Renderer::let_go_of`] leaves it), for tests.
    #[doc(hidden)]
    pub fn kept_for(&self, targets: &Targets) -> Option<ViewKept> {
        let id = targets.copies.id;
        let state = self.views.of(Some(id));
        let copies = state
            .is_some_and(|s| s.particle_depth.as_ref().is_some_and(|(of, _)| *of == id))
            || self.game.holds_framebuffer(id);
        (copies || state.is_some()).then(|| ViewKept {
            copies,
            sun_map: state.is_some_and(|s| s.sun.is_some()),
            stencil_target: state.and_then(|s| s.stencil.as_ref()).map(|(_, size, ..)| *size),
            line_shapes: state.map_or(0, |s| s.shapes.len()),
            fills: state.map_or(0, |s| s.fills.len()),
        })
    }

    /// The frame's fills put on the GPU: the triangles of each not drawn
    /// in the frame before sent (and those of fills no longer drawn let
    /// go), and every color, fill after fill. Each fill's key in `buffers`
    /// (the view's), in the fills' order.
    fn fill_draws(
        &mut self,
        gpu: &Gpu,
        fills: &[crate::Fill],
        buffers: &mut HashMap<usize, FillBuffer>,
    ) -> Vec<usize> {
        use wgpu::util::DeviceExt;
        let mut colors = Vec::new();
        let mut drawn = Vec::new();
        for fill in fills.iter().filter(|f| !f.triangles.is_empty()) {
            let key = Arc::as_ptr(&fill.triangles) as *const () as usize;
            buffers.entry(key).or_insert_with(|| {
                self.drawn.fills_sent += 1;
                let corners: Vec<[f32; 3]> =
                    fill.triangles.iter().flatten().map(|p| p.to_array()).collect();
                FillBuffer {
                    _triangles: fill.triangles.clone(),
                    buffer: gpu.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("fill"),
                        contents: bytemuck::cast_slice(&corners),
                        usage: wgpu::BufferUsages::VERTEX,
                    }),
                    corners: corners.len() as u32,
                }
            });
            colors.push(FillColorRaw { color: fill.color });
            drawn.push(key);
        }
        buffers.retain(|key, _| drawn.contains(key));
        upload(
            gpu,
            &mut self.fill_color_buffer,
            "fill colors",
            wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            &colors,
            0,
        );
        drawn
    }

    /// The frame's line shapes put on the GPU: the lines of each not drawn
    /// in the frame before sent (and those of shapes no longer drawn let
    /// go), and every copy, shape after shape. Each shape's lines (by
    /// their key in `buffers`, the view's) and the range of its copies.
    fn line_shapes(
        &mut self,
        gpu: &Gpu,
        shapes: &[crate::LineShape],
        buffers: &mut HashMap<usize, ShapeBuffer>,
    ) -> Vec<(usize, std::ops::Range<u32>)> {
        use wgpu::util::DeviceExt;
        let mut copies = std::mem::take(&mut self.line_copies);
        copies.clear();
        let mut drawn = Vec::new();
        for shape in shapes.iter().filter(|s| !s.lines.is_empty() && !s.copies.is_empty()) {
            let key = Arc::as_ptr(&shape.lines) as *const () as usize;
            buffers.entry(key).or_insert_with(|| {
                let ends: Vec<[f32; 3]> =
                    shape.lines.iter().flat_map(|l| l.map(|p| p.to_array())).collect();
                ShapeBuffer {
                    _lines: shape.lines.clone(),
                    buffer: gpu.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("line shape"),
                        contents: bytemuck::cast_slice(&ends),
                        usage: wgpu::BufferUsages::VERTEX,
                    }),
                    ends: ends.len() as u32,
                }
            });
            let first = copies.len() as u32;
            copies.extend(shape.copies.iter().map(|c| LineCopyRaw {
                offset_scale: c.offset.extend(c.scale).to_array(),
                color: c.color,
            }));
            drawn.push((key, first..copies.len() as u32));
        }
        buffers.retain(|key, _| drawn.iter().any(|(k, _)| k == key));
        upload(
            gpu,
            &mut self.line_copy_buffer,
            "line copies",
            wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            &copies,
            0,
        );
        self.line_copies = copies;
        drawn
    }

    /// Copies the picture drawn so far for the game's water to read (the
    /// pass drawn in is ended before) and draws the game's `late` draws in
    /// a new pass: the pass, and the batches drawn.
    #[allow(clippy::too_many_arguments)]
    fn copy_and_draw_late<'e>(
        &self,
        gpu: &Gpu,
        encoder: &'e mut wgpu::CommandEncoder,
        copies: Option<&crate::framebuffer::Copies>,
        views: (&wgpu::TextureView, Option<&wgpu::TextureView>, &wgpu::TextureView),
        cache: Option<&mut Option<wgpu::BindGroup>>,
        late: &[crate::game::GameDraw<'_>],
        bound: &mut crate::game::Bound3,
    ) -> (wgpu::RenderPass<'e>, usize) {
        let mut pass =
            Self::copy_framebuffer(self.copier.as_ref(), gpu, encoder, copies, views, cache);
        let (dynamic, particles) = (&self.dynamic_buffer, &self.particle_buffer);
        bound.new_pass();
        let batches = self.game.draw(&mut pass, late, dynamic, particles, bound);
        (pass, batches)
    }

    /// Ends the scene's first pass's work: fills `copies` from what is
    /// drawn so far and begins the second pass over it. Reuses `cache`'s
    /// bind group when drawing into immutable `Targets`.
    fn copy_framebuffer<'e>(
        copier: Option<&crate::framebuffer::Copier>,
        gpu: &Gpu,
        encoder: &'e mut wgpu::CommandEncoder,
        copies: Option<&crate::framebuffer::Copies>,
        (target, resolve, depth): (
            &wgpu::TextureView,
            Option<&wgpu::TextureView>,
            &wgpu::TextureView,
        ),
        cache: Option<&mut Option<wgpu::BindGroup>>,
    ) -> wgpu::RenderPass<'e> {
        if let (Some(copier), Some(copies)) = (copier, copies) {
            let mut scratch = None;
            let slot = cache.unwrap_or(&mut scratch);
            let group = slot.get_or_insert_with(|| copier.make_group(&gpu.device, target, depth));
            copier.copy_with(encoder, group, copies);
        }
        scene_pass(encoder, target, resolve, depth, None)
    }

    /// Draws a scene offscreen and reads it back (rows top first).
    /// The samples a pixel it draws with: as asked, or as the device
    /// gives them ([`Gpu::samples`]: one on OpenGL).
    pub fn sample_count(&self) -> u32 {
        self.sample_count
    }

    pub fn render_image(
        &mut self,
        gpu: &Gpu,
        assets: &dyn Assets,
        scene: &Scene,
        camera: &Camera,
        width: u32,
        height: u32,
    ) -> Rgba {
        let targets = Targets::new(gpu, self.color_format, self.sample_count, width, height);
        self.render_targets(gpu, assets, scene, camera, &targets);
        // (A picture drawn once: nothing is kept for its targets.)
        self.let_go_of(&targets);
        gpu.read_rgba(&targets.color)
    }
}

/// The vertices and indices a pass has bound for a mesh's draws: its
/// chunk's ([`crate::pool`]), or an animated mesh's replaced vertices;
/// and a skinned mesh's bones and weights. Bound again only where a draw
/// needs others.
#[derive(Debug, Default)]
pub(crate) struct BoundMesh {
    vertices: Option<(u64, Option<(u64, u64)>)>,
    indices: Option<u64>,
    /// The slot, the chunk, and replaced vertices' first.
    skin: Option<(u32, u64, Option<i32>)>,
    /// The slots the game's zeros are bound at (a bit each), for the
    /// inputs a program declares that a mesh lacks: bound once a pass, not
    /// at every pipeline (the same buffer for all, and a dense area's
    /// see-through draws change pipeline thousands of times a frame).
    zeros: u32,
    /// The chunk of the mesh drawn last in the pass.
    chunk: Option<u64>,
    /// How many times a draw's mesh lay in another chunk than the draw's
    /// before it ([`Drawn::chunks`]).
    pub(crate) chunks: usize,
    /// How many times the index buffer was bound ([`Drawn::index_chunks`]).
    pub(crate) index_chunks: usize,
}

impl BoundMesh {
    /// A pipeline with other vertex buffers than the mesh's at its slots
    /// past the first (the game's zeros) was set: a skinned mesh's bones
    /// and weights are bound again.
    pub(crate) fn forget_skin(&mut self) {
        self.skin = None;
    }

    /// A new render pass began: nothing is bound in it. (The count goes
    /// on.)
    pub(crate) fn new_pass(&mut self) {
        *self = BoundMesh {
            chunks: self.chunks,
            index_chunks: self.index_chunks,
            ..BoundMesh::default()
        };
    }

    /// Something else than a mesh's vertices was bound at the first slot
    /// (particles).
    pub(crate) fn forget_vertices(&mut self) {
        self.vertices = None;
    }

    /// Binds the game's zeros at `slot` (`GamePipeline::zero_slot`),
    /// where they aren't bound.
    pub(crate) fn bind_zeros(
        &mut self,
        pass: &mut wgpu::RenderPass<'_>,
        slot: u32,
        zeros: &wgpu::Buffer,
    ) {
        let bit = 1u32.checked_shl(slot).unwrap_or(0);
        if self.zeros & bit == 0 {
            pass.set_vertex_buffer(slot, zeros.slice(..));
            self.zeros |= bit;
            // (A skinned mesh's bones and weights bound there are gone.)
            if self.skin.is_some_and(|(s, _, _)| s == slot) {
                self.skin = None;
            }
        }
    }

    /// Binds what a draw of `mesh` reads (its vertices replaced by those
    /// `dynamic` names in `replaced`, if any; a skinned one's bones and
    /// weights at vertex buffer `skin_slot`), where they aren't bound: the
    /// draw's base vertex.
    pub(crate) fn bind(
        &mut self,
        pass: &mut wgpu::RenderPass<'_>,
        mesh: &crate::model::GpuMesh,
        dynamic: Option<(u64, u64)>,
        replaced: &wgpu::Buffer,
        skin_slot: Option<u32>,
    ) -> i32 {
        let chunk = mesh.chunk();
        if self.chunk != Some(chunk) {
            self.chunk = Some(chunk);
            self.chunks += 1;
        }
        if self.vertices != Some((chunk, dynamic)) {
            match dynamic {
                Some((from, to)) => pass.set_vertex_buffer(0, replaced.slice(from..to)),
                None => pass.set_vertex_buffer(0, mesh.vertices.slice(..)),
            }
            self.vertices = Some((chunk, dynamic));
        }
        if self.indices != Some(mesh.index_chunk()) {
            pass.set_index_buffer(mesh.indices.slice(..), wgpu::IndexFormat::Uint32);
            self.indices = Some(mesh.index_chunk());
            self.index_chunks += 1;
        }
        // (Replaced vertices begin at the first; a skinned mesh's bones
        // and weights are then bound from its own.)
        if let (Some(slot), Some(skin)) = (skin_slot, &mesh.skin) {
            let at = dynamic.map(|_| mesh.base_vertex);
            let key = (slot, chunk, at);
            if self.skin != Some(key) {
                let from = at.map_or(0, |b| b as u64 * std::mem::size_of::<SkinVertex>() as u64);
                pass.set_vertex_buffer(slot, skin.vertices.slice(from..));
                self.skin = Some(key);
                // (The zeros bound there are gone.)
                self.zeros &= !1u32.checked_shl(slot).unwrap_or(0);
            }
        }
        if dynamic.is_some() { 0 } else { mesh.base_vertex }
    }
}

/// The scene's pass: cleared to `clear` (the background; the depth far),
/// or drawn on over what is there (`None`: after the framebuffer's copy).
fn scene_pass<'e>(
    encoder: &'e mut wgpu::CommandEncoder,
    target: &wgpu::TextureView,
    resolve: Option<&wgpu::TextureView>,
    depth: &wgpu::TextureView,
    clear: Option<[f32; 3]>,
) -> wgpu::RenderPass<'e> {
    let (color_load, depth_load) = match clear {
        Some(bg) => (
            wgpu::LoadOp::Clear(wgpu::Color {
                r: f64::from(bg[0]),
                g: f64::from(bg[1]),
                b: f64::from(bg[2]),
                a: 1.0,
            }),
            wgpu::LoadOp::Clear(1.0),
        ),
        None => (wgpu::LoadOp::Load, wgpu::LoadOp::Load),
    };
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("scene"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            resolve_target: resolve,
            ops: wgpu::Operations { load: color_load, store: wgpu::StoreOp::Store },
            depth_slice: None,
        })],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: depth,
            depth_ops: Some(wgpu::Operations { load: depth_load, store: wgpu::StoreOp::Store }),
            stencil_ops: None,
        }),
        ..Default::default()
    });
    // (Made to draw nothing, for the tests of what tells it: its first
    // pixel only.)
    if crate::guard::draws_blanked() {
        pass.set_scissor_rect(0, 0, 1, 1);
    }
    pass
}

/// The box around vertices (an animation's, replacing a mesh's).
fn vertices_box(vertices: &[Vertex]) -> (Vec3, Vec3) {
    crate::reach::box_of(vertices.iter().map(|v| Vec3::from(v.pos))).unwrap_or(crate::reach::NO_BOX)
}

/// How far apart the centres of [`coarse_ball`]'s balls are, each way.
const COARSE_BALL: f32 = 0.25;

/// A ball around the ball at `centre` of `radius`, its centre on a grid
/// [`COARSE_BALL`] apart and its radius a multiple of that: the same for
/// a ball that moves or grows a little.
pub(crate) fn coarse_ball(centre: Vec3, radius: f32) -> (Vec3, f32) {
    let at = (centre / COARSE_BALL).round() * COARSE_BALL;
    // (The centre moves by at most half the grid's diagonal.)
    let reach = radius + COARSE_BALL * 0.5 * 3f32.sqrt();
    (at, (reach / COARSE_BALL).ceil() * COARSE_BALL)
}

/// The box a skinned mesh bound in the box `min`…`max` lies in, posed by
/// `bones` (each from the bind pose to the pose, in the skin node's
/// space, as its draw takes them). A posed vertex is its bones' places
/// for it, weighed: made to add up to one (Moonglow's own shader), it
/// lies within the boxes the bones carry the bound box to, so their box
/// holds every vertex, however far the bones go; as they are (the
/// game's programs), within that box shrunk or grown about the skin
/// node's origin by what the weights add up to. A vertex weighed to no
/// bone stays where it was bound (Moonglow's) or goes to the origin (the
/// game's).
fn posed_box(
    min: Vec3,
    max: Vec3,
    [least, most]: [f32; 2],
    unweighed: bool,
    bones: &[[[f32; 4]; 4]],
) -> (Vec3, Vec3) {
    let (centre, half) = ((min + max) * 0.5, (max - min) * 0.5);
    let carried = bones.iter().flat_map(|b| {
        let m = Mat4::from_cols_array_2d(b);
        let turned = glam::Mat3::from_mat4(m);
        let at = m.transform_point3(centre);
        let around = turned.x_axis.abs() * half.x
            + turned.y_axis.abs() * half.y
            + turned.z_axis.abs() * half.z;
        [at - around, at + around]
    });
    let (lo, hi) = crate::reach::box_of(carried).unwrap_or(crate::reach::NO_BOX);
    let (mut lo, mut hi) = (lo.min(lo * least).min(lo * most), hi.max(hi * least).max(hi * most));
    if unweighed {
        (lo, hi) = (lo.min(min).min(Vec3::ZERO), hi.max(max).max(Vec3::ZERO));
    }
    (lo, hi)
}

/// A box of the scene as the camera sees it (`on_screen`: its projection
/// times its view): the rectangle around it on the screen, from -1 to 1
/// each way; all of the screen for one that reaches behind the camera.
fn screen_box(on_screen: Mat4, bounds: &Bounds) -> Bounds {
    let (mut min, mut max) = (glam::Vec2::splat(f32::MAX), glam::Vec2::splat(f32::MIN));
    for at in crate::box_corners(bounds.min, bounds.max) {
        let clip = on_screen * at.extend(1.0);
        if clip.w.is_nan() || clip.w <= 1e-4 {
            (min, max) = (glam::Vec2::splat(-1.0), glam::Vec2::splat(1.0));
            break;
        }
        let at = clip.truncate().truncate() / clip.w;
        (min, max) = (min.min(at), max.max(at));
    }
    // (What is off the screen meets nothing there.)
    Bounds {
        min: min.max(glam::Vec2::splat(-1.0)).extend(0.0),
        max: max.min(glam::Vec2::splat(1.0)).extend(0.0),
    }
}

/// How far a program of the game's that moves a mesh's vertices (a
/// sway: [`crate::game::GamePipeline::moves`]) is taken to move them out of
/// its box, in meters each way, when its draws are put in an order with
/// others ([`crate::batch`]): The Domains of Dread's sway shaders move a
/// vertex by at most `fSwayStrength` / 100 · 5 · √2 each way, 0.35 m at the
/// strongest they use (5). Taken as its box, a leaf's soft edge was blended
/// in another order where it swayed past it. A program that offsets the
/// mesh by an MTR's parameter besides (`…Offset…`: TDoD's grass lifted
/// 2 m) adds the parameter's value ([`crate::game::GamePipeline::moved_by`]).
const MOVED: f32 = 1.0;

/// The bind group of Moonglow's particle pipelines' depth copy.
fn particle_depth_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    depth: &wgpu::TextureView,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("particle depth"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::TextureView(depth),
        }],
    })
}

/// The depth buffer's format.
pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// Offscreen colour (and, with MSAA, multisampled) and depth targets, and
/// their framebuffer copies (made with them: made later, in a full video
/// memory, they were left in the system's and cost 4 ms a copy;
/// `docs/framebuffer-proposal.md`).
#[derive(Debug)]
pub struct Targets {
    pub color: wgpu::Texture,
    pub color_view: wgpu::TextureView,
    pub msaa_view: Option<wgpu::TextureView>,
    pub depth: wgpu::TextureView,
    pub size: (u32, u32),
    /// The samples a pixel they were made with ([`Gpu::samples`]).
    pub samples: u32,
    pub copies: crate::framebuffer::Copies,
}

impl Targets {
    /// Targets of `width` by `height` pixels with `samples` samples a
    /// pixel, as the device gives them ([`Gpu::samples`]: one on OpenGL).
    pub fn new(
        gpu: &Gpu,
        format: wgpu::TextureFormat,
        samples: u32,
        width: u32,
        height: u32,
    ) -> Targets {
        let samples = gpu.samples(samples);
        let (width, height) = (width.max(1), height.max(1));
        let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
        let make = |label, format, samples, usage| {
            gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size,
                mip_level_count: 1,
                sample_count: samples,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
            })
        };
        let color = make(
            "color",
            format,
            1,
            wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::TEXTURE_BINDING,
        );
        // (The picture drawn and its depth are read for the framebuffer's
        // copies.)
        let read = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
        let msaa_view = (samples > 1)
            .then(|| make("msaa", format, samples, read).create_view(&Default::default()));
        let depth = make("depth", DEPTH_FORMAT, samples, read).create_view(&Default::default());
        let color_view = color.create_view(&Default::default());
        let copies = crate::framebuffer::Copies::new(&gpu.device, format, (width, height));
        Targets { color, color_view, msaa_view, depth, size: (width, height), samples, copies }
    }

    /// Where to draw: the multisampled view, else the colour view.
    pub fn render_view(&self) -> &wgpu::TextureView {
        self.msaa_view.as_ref().unwrap_or(&self.color_view)
    }

    /// The resolve target with MSAA.
    pub fn resolve_view(&self) -> Option<&wgpu::TextureView> {
        self.msaa_view.as_ref().map(|_| &self.color_view)
    }
}

/// Where the skybox (and the game's horizon fade over it) is drawn for
/// `camera`: around its eye, at the level of the ground (the scene's sky
/// instance carries that ground's height, the ground where the camera
/// looks: the client's sky goes up and down with the player's, read in
/// `sky_fog_look`), as the client draws it
/// (`grass_and_sky_look`, `sky_under_the_game_s_farthest_camera_look`),
/// so its horizon fade covers what the camera sees of the horizon. The
/// game's camera stands at most [`shadow::GAME_CAMERA_REACH`] from what it
/// looks at (`CameraMaxDist`, 1 to 25 since 1.69; nwn.wiki, "1.69" and
/// "1.74.8163"), over raised tiles as over the lowest: for every such
/// camera the sky is where the client draws it. A view's camera farther
/// off (an area seen whole is 150 m up and more) has the sky raised by
/// what its eye stands higher over its target than the game's camera at
/// its farthest would at the same pitch (as `shadow::camera_fade_point`
/// takes its height), so it stands as high over the sky's ground as that
/// camera does: the skybox (about 460 m to each side, 310 m up from its
/// ground, the fade a bowl 390 m deep under it) is seen as the game's
/// camera sees it, never from above its top, and the fade's bands, in the
/// fog's color, stay as far under the horizon as in the game (from 150 m
/// up they reached the sides of a wide view looking down).
pub(crate) fn sky_place(camera: &Camera) -> Mat4 {
    let along = camera.eye - camera.target;
    let distance = along.length();
    let up = along.normalize_or(Vec3::Z).z;
    let raised = ((distance - shadow::GAME_CAMERA_REACH).max(0.0) * up).max(0.0);
    Mat4::from_translation(camera.eye.with_z(raised))
}

/// Timestamp `index` of `queries`, written as an empty pass begins (which
/// takes `TIMESTAMP_QUERY` alone, not timestamps within an encoder).
fn stamp(encoder: &mut wgpu::CommandEncoder, queries: &wgpu::QuerySet, index: u32) {
    let _ = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
        label: Some("frame time"),
        timestamp_writes: Some(wgpu::ComputePassTimestampWrites {
            query_set: queries,
            beginning_of_pass_write_index: Some(index),
            end_of_pass_write_index: None,
        }),
    });
}

#[cfg(test)]
mod tests {
    use super::{LOST_PROCEDURE, procedure_picture, ripple_of};
    use glam::{Mat4, Vec3};

    /// The material a mesh is drawn with under its object's replacements,
    /// for each of GitHub issue 59's seventeen cards (what the game draws
    /// in the table's last column, in `docs/findings.md`), and the two
    /// ways no card takes: a same-name MTR with no `texture0`, and a mesh
    /// with no bitmap.
    #[test]
    fn a_replacement_reaches_a_mesh_s_material_as_in_the_game() {
        use crate::{Assets, LoadedTexture};
        use mg_image::mtr::Mtr;
        use std::collections::HashMap;
        // (MTRs: `b`'s names its bitmap, `c`'s blue, `m_sep` by
        // `materialname`, `yellow` a material, `n` one with no texture0.)
        struct A;
        impl Assets for A {
            fn texture(&self, _: &str) -> Option<LoadedTexture> {
                None
            }
            fn material(&self, name: &str) -> Option<Mtr> {
                let text = match name {
                    "b" => "texture0 b\n",
                    "c" | "m_sep" => "texture0 blue\n",
                    "yellow" => "texture0 yel\n",
                    "n" => "texture1 n_n\n",
                    _ => return None,
                };
                Some(Mtr::parse(text.as_bytes()))
            }
        }
        let mat = |bitmap: Option<&str>, mtr: Option<&str>| crate::model::Material {
            texture: bitmap.map(String::from),
            maps: [Some("own_n".into()), None, None],
            mtr: mtr.map(String::from),
            normal_mapped: false,
            diffuse: Vec3::ONE,
            ambient: Vec3::ONE,
            emissive: Vec3::ONE,
            alpha: 1.0,
            transparency_hint: 0,
            rotate_texture: false,
            uvs: true,
        };
        // (Bitmap, materialname, old → new; the texture and the MTR then.)
        type Row = (
            &'static str,
            Option<&'static str>,
            (&'static str, &'static str),
            (&'static str, Option<&'static str>),
        );
        let rows: [Row; 17] = [
            ("c", Some("m_sep"), ("c", "n"), ("c!", Some("n"))),
            ("c", Some("m_sep"), ("c", "c"), ("c", None)),
            ("e", None, ("e", "green"), ("green", None)),
            ("b", None, ("b", "green"), ("b", None)),
            ("c", None, ("c", "green"), ("c", None)),
            ("c", None, ("blue", "green"), ("c", None)),
            ("i", Some("m_sep"), ("i", "green"), ("green", None)),
            ("i", Some("m_sep"), ("blue", "green"), ("i", None)),
            ("i", Some("m_sep"), ("m_sep", "green"), ("i", None)),
            ("l", None, ("l", "yellow"), ("l", Some("yellow"))),
            ("b", None, ("b", "yellow"), ("b", Some("yellow"))),
            ("i", Some("m_sep"), ("m_sep", "yellow"), ("i", None)),
            ("i", Some("m_sep"), ("i", "yellow"), ("i", Some("yellow"))),
            ("i", Some("m_sep"), ("nothing", "green"), ("i", None)),
            ("c", None, ("nothing", "green"), ("c", None)),
            // (No card: an MTR of the bitmap's name with no texture0 keeps
            // its other slots, the new picture its first.)
            ("n", None, ("n", "green"), ("green", Some("n"))),
            ("q", None, ("q", "green"), ("green", None)),
        ];
        for (bitmap, mtr, (old, new), (texture, want_mtr)) in rows {
            let replaced = HashMap::from([(old.to_string(), new.to_string())]);
            let got = super::replaced_material(&A, &mat(Some(bitmap), mtr), &replaced);
            let case = format!("{bitmap} {mtr:?} {old} → {new}");
            assert_eq!(got.texture.as_deref(), Some(texture), "{case}");
            assert_eq!(got.mtr.as_deref(), want_mtr, "{case}");
            assert_eq!(got.maps[0].as_deref(), Some("own_n"), "{case}: the normal map kept");
        }
        // (A mesh with no bitmap: only its `materialname` material lost.)
        let replaced = HashMap::from([("x".to_string(), "green".to_string())]);
        let got = super::replaced_material(&A, &mat(None, Some("m_sep")), &replaced);
        assert_eq!((got.texture, got.mtr), (None, None));
    }

    /// With the anisotropy left unset, a material's sampler is made as it
    /// was before the setting (8× where it filters linearly in all three,
    /// one sample elsewhere), field for field: the pictures are today's.
    #[test]
    fn unset_anisotropy_makes_today_s_samplers() {
        use super::{Anisotropy, Filtering, sampler_descriptor};
        use wgpu::{AddressMode, FilterMode as F, MipmapFilterMode as M};
        assert_eq!(Anisotropy::default(), Anisotropy::X8);
        let kinds = [
            (Filtering::Linear, F::Linear, F::Linear, M::Linear, 8),
            (Filtering::Nearest, F::Nearest, F::Nearest, M::Nearest, 1),
            (Filtering::NearestFar, F::Linear, F::Nearest, M::Nearest, 1),
        ];
        let mode = |c| if c { AddressMode::ClampToEdge } else { AddressMode::Repeat };
        for clamp in [(false, false), (true, false), (false, true), (true, true)] {
            for (filtering, mag_filter, min_filter, mipmap_filter, anisotropy_clamp) in kinds {
                // (What `Renderer::sampler` made before the setting.)
                let today = wgpu::SamplerDescriptor {
                    label: Some("texture"),
                    address_mode_u: mode(clamp.0),
                    address_mode_v: mode(clamp.1),
                    mag_filter,
                    min_filter,
                    mipmap_filter,
                    anisotropy_clamp,
                    ..Default::default()
                };
                let made = sampler_descriptor((clamp, filtering), Anisotropy::default());
                assert_eq!(format!("{made:?}"), format!("{today:?}"), "{clamp:?} {filtering:?}");
            }
        }
    }

    /// Each anisotropy reaches the sampler of a texture filtered linearly
    /// in all three, and no other (wgpu refuses it there); the game's
    /// settings.tml modes name the five values and nothing else.
    #[test]
    fn each_anisotropy_reaches_the_linear_sampler_alone() {
        use super::{Anisotropy, Filtering, sampler_descriptor};
        use wgpu::{FilterMode as F, MipmapFilterMode as M};
        assert_eq!(Anisotropy::ALL.map(Anisotropy::clamp), [1, 2, 4, 8, 16]);
        for a in Anisotropy::ALL {
            for clamp in [(false, false), (true, true)] {
                let linear = sampler_descriptor((clamp, Filtering::Linear), a);
                assert_eq!(linear.anisotropy_clamp, a.clamp(), "{a:?}");
                assert_eq!(
                    (linear.mag_filter, linear.min_filter, linear.mipmap_filter),
                    (F::Linear, F::Linear, M::Linear),
                    "{a:?}"
                );
                for f in [Filtering::Nearest, Filtering::NearestFar] {
                    let other = sampler_descriptor((clamp, f), a);
                    assert_eq!(other.anisotropy_clamp, 1, "{a:?} {f:?}");
                }
            }
        }
        for mode in [1, 2, 4, 8, 16] {
            assert_eq!(Anisotropy::from_mode(mode).map(Anisotropy::clamp), Some(mode));
        }
        for mode in [0, 3, 5, 10, 12, 32, u16::MAX] {
            assert_eq!(Anisotropy::from_mode(mode), None, "{mode}");
        }
    }

    /// The shader quality left unset is the quality the game's programs
    /// were always assembled with (the preamble's default, 2), so their
    /// text is today's; each value reaches the preamble's
    /// `SHADER_QUALITY_MODE`; the game's settings.tml strings name them.
    #[test]
    fn each_shader_quality_reaches_the_preamble_and_unset_is_today_s() {
        use super::ShaderQuality;
        use mg_shader::{Preamble, Stage};
        let today = Preamble { keyholing: false, ..Preamble::default() };
        assert_eq!(ShaderQuality::default(), ShaderQuality::High);
        assert_eq!(ShaderQuality::default().mode(), today.quality);
        assert_eq!(ShaderQuality::ALL.map(ShaderQuality::mode), [0, 1, 2]);
        for q in ShaderQuality::ALL {
            let preamble = Preamble { quality: q.mode(), ..today.clone() };
            for stage in [Stage::Vertex, Stage::Fragment] {
                let text = preamble.text(stage);
                let line = format!("#define SHADER_QUALITY_MODE {}\n", q.mode());
                assert!(text.contains(&line), "{q:?} {stage:?}: {text}");
                assert_eq!(text == today.text(stage), q == ShaderQuality::High, "{q:?}");
            }
        }
        assert_eq!(ShaderQuality::from_setting("High Quality"), ShaderQuality::High);
        assert_eq!(ShaderQuality::from_setting(" Performance "), ShaderQuality::Performance);
        for other in ["Medium", "Minimal", "", "high quality"] {
            assert_eq!(ShaderQuality::from_setting(other), ShaderQuality::Minimal, "{other:?}");
        }
    }

    #[test]
    fn removing_a_reflection_mask_preserves_compressed_colors_at_every_level() {
        use mg_image::{Format, Texture};
        // A red block with zero alpha, including a stored mip.
        let mut block = vec![0; 16];
        block[8..10].copy_from_slice(&0xf800_u16.to_le_bytes());
        for format in [Format::Bc2, Format::Bc3] {
            let mut image = Texture {
                format,
                width: 8,
                height: 8,
                mips: vec![block.repeat(4), block.clone()],
                has_alpha: true,
                alpha_mean: Some(0.0),
            };
            super::remove_mask(&mut image);
            for (i, mip) in image.mips.iter().enumerate() {
                let (w, h) = image.level_dims(i);
                let pixels = mg_image::bc::decode(format, w, h, mip);
                assert_eq!(pixels, [255, 0, 0, 255].repeat((w * h) as usize));
            }
        }
    }

    /// The sky and its fade test no depth and write none, and no other pass
    /// is so (what a farther mesh that shows through a nearer one on RADV
    /// came from; a picture can't hold it, needing that driver).
    #[test]
    fn the_sky_and_its_fade_alone_test_no_depth() {
        use super::Pass;
        for pass in Pass::ALL {
            let sky = matches!(pass, Pass::Sky | Pass::SkyFade);
            assert_eq!(pass.depth_compare() == wgpu::CompareFunction::Always, sky, "{pass:?}");
            assert!(!(sky && pass.depth_write()), "{pass:?}");
        }
        assert_eq!(Pass::Opaque.depth_compare(), wgpu::CompareFunction::LessEqual);
    }

    /// libstdc++'s `std::sort`'s order: of one key, 16 or fewer kept in
    /// their order, more moved by its partitions (as a simulation of its
    /// code gives them, and the client's 20 hint meshes were drawn); of
    /// several, by the key, those of one moved so too.
    #[test]
    fn equal_keys_go_in_std_sort_s_order() {
        let order = |n: usize| super::std_sort_order(&vec![1; n]);
        assert_eq!(order(2), [0, 1]);
        assert_eq!(order(16), (0..16).collect::<Vec<_>>());
        assert_eq!(order(17), [8, 16, 15, 14, 13, 12, 11, 10, 9, 0, 7, 6, 5, 4, 3, 2, 1]);
        let twenty = [10, 19, 18, 17, 16, 15, 14, 13, 12, 11, 0, 9, 8, 7, 6, 5, 4, 3, 2, 1];
        assert_eq!(order(20), twenty);
        let forty: Vec<usize> = [30]
            .into_iter()
            .chain(21..30)
            .chain([20])
            .chain(31..40)
            .chain([10])
            .chain(1..10)
            .chain([0])
            .chain(11..20)
            .collect();
        assert_eq!(order(40), forty);
        // (Of three keys, as the simulation of its code gives them.)
        let keys: Vec<u32> = (0..30).map(|i| (i * 7) % 3 + 1).collect();
        let mixed = [
            0, 3, 27, 6, 24, 9, 21, 12, 18, 15, 1, 28, 25, 22, 19, 16, 13, 10, 7, 4, 14, 17, 11,
            20, 8, 23, 5, 26, 2, 29,
        ];
        assert_eq!(super::std_sort_order(&keys), mixed);
        let mut every = order(1000);
        every.sort_unstable();
        assert_eq!(every, (0..1000).collect::<Vec<_>>());
    }

    /// A texture's alpha mean as the client's, from each source it reads:
    /// a PLT's 0.5; a BioWare DDS's header over its TXI; a TXI's
    /// `alphamean`; an uncompressed picture's texels (1 without alpha); a
    /// compressed one's 0.5 with alpha, else 1. And the order it gives:
    /// the highest first, before every draw that isn't a static mesh's.
    #[test]
    fn a_texture_s_alpha_mean_is_the_client_s() {
        use super::{client_alpha_mean, see_through_order};
        use mg_image::{Format, Rgba, txi::Txi};
        let none = Txi::default();
        let txi = Txi::parse(b"alphamean 0.25");
        let picture = |a: &[u8]| {
            let data = a.iter().flat_map(|&a| [9, 9, 9, a]).collect();
            Rgba { width: a.len() as u32, height: 1, data }.into_texture(true)
        };
        let mean = client_alpha_mean(&picture(&[255, 200, 100, 0]), &none, false);
        let sum = [255u8, 200, 100, 0].iter().fold(0f32, |s, &a| s + f32::from(a) / 255.0);
        assert_eq!(mean, sum / 4.0);
        assert_eq!(client_alpha_mean(&picture(&[255, 0]), &txi, false), 0.25);
        assert_eq!(client_alpha_mean(&picture(&[255, 0]), &none, true), 0.5);
        let mut opaque = picture(&[255, 255]);
        opaque.has_alpha = false;
        assert_eq!(client_alpha_mean(&opaque, &none, false), 1.0);
        let compressed = |format| mg_image::Texture { format, ..picture(&[255]) };
        assert_eq!(client_alpha_mean(&compressed(Format::Bc3), &none, false), 0.5);
        assert_eq!(client_alpha_mean(&compressed(Format::Bc1), &none, false), 1.0);
        let bioware = mg_image::Texture { alpha_mean: Some(0.7), ..compressed(Format::Bc3) };
        assert_eq!(client_alpha_mean(&bioware, &txi, false), 0.7);
        let order: Vec<u16> = [Some(1.0), Some(0.961), Some(0.9), Some(0.3), None]
            .map(|mean| see_through_order(true, mean))
            .to_vec();
        assert!(order.is_sorted_by(|a, b| a < b), "{order:?}");
        assert_eq!(see_through_order(false, Some(1.0)), super::UNORDERED);
    }

    /// The mean of the image of a name an MTR has too: that image's, read
    /// without the MTR (a BioWare DDS's header, else a TXI's `alphamean`);
    /// 1 without one, or without an MTR of the name; what the name reads
    /// where the MTR names no other image.
    #[test]
    fn a_bitmap_s_own_image_s_mean_beside_its_mtr() {
        use super::own_image_mean;
        use crate::{Assets, LoadedTexture};
        use mg_image::{mtr::Mtr, txi::Txi};
        struct A(Option<&'static str>, bool);
        fn loaded(mean: f32, header: Option<f32>) -> LoadedTexture {
            let data = vec![9, 9, 9, 255];
            let t = mg_image::Rgba { width: 1, height: 1, data }.into_texture(true);
            LoadedTexture {
                texture: mg_image::Texture { alpha_mean: header, ..t },
                txi: Txi::parse(format!("alphamean {mean}").as_bytes()),
            }
        }
        impl Assets for A {
            fn texture(&self, name: &str) -> Option<LoadedTexture> {
                // (The image: its header's mean, over its TXI's.)
                (name == "m!" && self.1).then(|| loaded(0.2, Some(0.6)))
            }
            fn material(&self, name: &str) -> Option<Mtr> {
                name.eq_ignore_ascii_case("m")
                    .then(|| Mtr::parse(self.0?.as_bytes()).into())
                    .flatten()
            }
        }
        let read = 0.9;
        let mean = |a: A| own_image_mean(&a, "m", &crate::Palettes::default(), read);
        assert_eq!(mean(A(Some("texture0 skin\n"), true)), 0.6);
        assert_eq!(mean(A(Some("texture0 skin\n"), false)), 1.0);
        assert_eq!(mean(A(Some(""), true)), 0.9, "what it reads is its image");
        assert_eq!(mean(A(Some("texture0 M\n"), true)), 0.9, "itself named");
        let a = A(Some("texture0 m\n"), true);
        let capital = own_image_mean(&a, "M", &crate::Palettes::default(), read);
        assert_eq!(capital, 0.9, "itself named, in capitals");
        assert_eq!(mean(A(None, true)), 1.0, "no MTR");
        // (In PLT colors, as our own rule takes it: the client was not seen.)
        let colored = mg_image::plt::colored_name("m", [1; 10]);
        let a = A(Some("texture0 skin\n"), true);
        let mean = own_image_mean(&a, &colored, &crate::Palettes::default(), read);
        assert_eq!(mean, 0.5, "in colors");
    }

    /// The sky is around the camera at the ground's level (0 here: the
    /// scene's sky instance raises it to the ground where the camera
    /// looks) for every camera the game can have (at most
    /// `GAME_CAMERA_REACH` from its target, at any pitch), and raised
    /// with a view's camera farther off to stand as high under it as
    /// under the game's at its farthest at the same pitch: an area seen
    /// whole from 151 m showed the horizon fade's fog-colored band at the
    /// sides of a 2559 by 800 window, and a large area's camera stood over
    /// the skybox's top (310 m).
    #[test]
    fn the_sky_stands_under_the_camera_as_the_game_s() {
        use super::shadow::GAME_CAMERA_REACH as REACH;
        let camera = |target: Vec3, distance: f32, pitch: f32| {
            crate::Camera::orbit(target, distance, -1.0, pitch.to_radians())
        };
        let at = |c: &crate::Camera| super::sky_place(c).transform_point3(Vec3::ZERO);
        // The game's cameras: where the sky stood before M3 T15 (around
        // the eye, at z 0), whatever the target's height (that of the
        // ground under it is the sky instance's own).
        for target in [Vec3::new(30.0, 40.0, 0.0), Vec3::new(30.0, 40.0, 10.0)] {
            for (distance, pitch) in [(REACH, 30.0), (REACH, 89.0), (12.0, 45.0), (1.0, 10.0)] {
                let c = camera(target, distance, pitch);
                assert_eq!(at(&c), c.eye.with_z(0.0), "{target} {distance} m {pitch}°");
            }
        }
        // Looking up from under its target: never lowered.
        let under = camera(Vec3::new(5.0, 5.0, 3.0), 100.0, -20.0);
        assert_eq!(at(&under), under.eye.with_z(0.0), "looking up");
        // Far beyond the reach: raised, the eye as high over the sky's
        // ground as the game's farthest camera's at that pitch.
        for (distance, pitch) in [(151.0, 89.9), (500.0, 89.9), (150.0, 30.0)] {
            let target = Vec3::new(55.0, 55.0, 10.0);
            let c = camera(target, distance, pitch);
            let sky = at(&c);
            assert_eq!(sky.truncate(), c.eye.truncate(), "{distance} m");
            let game = camera(target, REACH, pitch);
            let over = c.eye.z - sky.z;
            assert!((over - game.eye.z).abs() < 1e-3, "{distance} m {pitch}°: {over} over the sky");
            assert!(sky.z > 50.0, "{distance} m {pitch}°: raised {}", sky.z);
        }
    }

    /// Only a picture drawn over what is behind it is compressed: not a
    /// particle's, nor one a TXI adds (`blending additive`), where BC1's
    /// tints on dark grays add up layer on layer; nor a PLT's colored
    /// copy, whose layers' edges BC blurs; nor a map.
    #[test]
    fn only_pictures_drawn_over_what_is_behind_are_compressed() {
        use super::Role;
        use mg_image::txi::Blending::{Additive, Default, Punchthrough};
        for (role, blending, plt, compressed) in [
            (Role::Picture, Default, false, true),
            (Role::Picture, Punchthrough, false, true),
            (Role::Picture, Additive, false, false),
            (Role::Picture, Default, true, false),
            (Role::Particle, Default, false, false),
            (Role::Particle, Additive, false, false),
            (Role::Map, Default, false, false),
        ] {
            assert_eq!(role.compressed(blending, plt), compressed, "{role:?} {blending:?} {plt}");
        }
    }

    /// Pictures read as RGBA, of each kind, as `load_texture` reads them
    /// with the compression on and off: whatever their format on the GPU
    /// (BC1 opaque, BC3 with alpha used, RGBA8 small, a map, a particle's,
    /// an additive one, a PLT's colored copy or the rippling procedure's),
    /// what is known of their alpha (see-through,
    /// cut) is the same, and their texels within BC's error.
    #[test]
    fn a_texture_compressed_as_it_is_read_keeps_what_is_known_of_it() {
        use super::{Role, load_texture};
        struct Pictures;
        fn picture(name: &str) -> Option<mg_image::Rgba> {
            let (w, h) = match name {
                "small" => (32, 32),
                "odd" => (66, 64),
                _ => (128, 64),
            };
            let mut img = mg_image::Rgba::new(w, h);
            for y in 0..h {
                for x in 0..w {
                    let a = match name {
                        "cut" => {
                            if (x / 8 + y / 8) % 2 == 0 {
                                0
                            } else {
                                255
                            }
                        }
                        "soft" => (x * 2) as u8,
                        _ => 255,
                    };
                    let i = ((y * w + x) * 4) as usize;
                    img.data[i..i + 4].copy_from_slice(&[(x * 2) as u8, (y * 4) as u8, 90, a]);
                }
            }
            Some(img)
        }
        impl crate::Assets for Pictures {
            fn texture(&self, name: &str) -> Option<crate::LoadedTexture> {
                let (has_alpha, txi) = match name {
                    "opaque24" => (false, ""),
                    "ripple" => (true, "proceduretype arturo\ndistort 0\n"),
                    "additive" => (false, "blending additive\n"),
                    _ => (true, ""),
                };
                // (A name in colors: a PLT's colored copy.)
                let base = match crate::assets::split_colors(name).0 {
                    "ripple" | "additive" => "opaque32",
                    base => base,
                };
                let texture = picture(base)?.into_texture(has_alpha);
                Some(crate::LoadedTexture {
                    texture,
                    txi: mg_image::txi::Txi::parse(txi.as_bytes()),
                })
            }
        }
        let Some(gpu) = crate::test_gpu() else { return };
        let read = |name: &str, role: Role, on: bool| {
            gpu.set_compress_read_textures(on);
            let e = load_texture(
                &gpu,
                &Pictures,
                name,
                None,
                &Default::default(),
                &Default::default(),
                role,
            )
            .unwrap();
            gpu.set_compress_read_textures(true);
            e
        };
        let bc = gpu.bc_textures();
        use wgpu::TextureFormat::{Bc1RgbaUnorm, Bc3RgbaUnorm, Rgba8Unorm};
        for (name, role, want) in [
            ("opaque24", Role::Picture, Bc1RgbaUnorm),
            ("opaque32", Role::Picture, Bc1RgbaUnorm),
            ("cut", Role::Picture, Bc3RgbaUnorm),
            ("soft", Role::Picture, Bc3RgbaUnorm),
            ("small", Role::Picture, Rgba8Unorm),
            ("odd", Role::Picture, Rgba8Unorm),
            ("soft", Role::Map, Rgba8Unorm),
            ("ripple", Role::Picture, Rgba8Unorm),
            ("opaque32", Role::Particle, Rgba8Unorm),
            ("additive", Role::Picture, Rgba8Unorm),
            ("opaque32#1,2,3,4,5,6,7,8,9,10", Role::Picture, Rgba8Unorm),
        ] {
            let (on, off) = (read(name, role, true), read(name, role, false));
            let want = if bc { want } else { Rgba8Unorm };
            assert_eq!(on.gpu.texture.format(), want, "{name} {role:?}");
            assert_eq!(off.gpu.texture.format(), Rgba8Unorm, "{name} {role:?}: off");
            assert_eq!((on.alpha, on.cut), (off.alpha, off.cut), "{name} {role:?}: its alpha");
            assert_eq!(on.gpu.texture.mip_level_count(), off.gpu.texture.mip_level_count());
            assert_eq!(on.gpu.texture.size(), off.gpu.texture.size(), "{name}");
            if want == Bc1RgbaUnorm {
                // (Its smallest levels take a whole block each.)
                assert!(on.bytes * 7 < off.bytes, "{name}: an eighth: {} {}", on.bytes, off.bytes);
            } else if want == Bc3RgbaUnorm {
                assert!(on.bytes * 3 < off.bytes, "{name}: a quarter: {} {}", on.bytes, off.bytes);
            }
        }
        assert_eq!(
            (read("opaque24", Role::Picture, true).alpha, read("cut", Role::Picture, true).alpha),
            (false, true)
        );
        assert!(read("soft", Role::Picture, true).alpha);
        // A device without BC (some OpenGL and mobile ones): as read.
        let plain = mg_testkit::gpu::open(|| {
            let adapter = crate::headless_adapter()?;
            let descriptor = wgpu::DeviceDescriptor::default();
            let (device, queue) = pollster::block_on(adapter.request_device(&descriptor)).ok()?;
            Some(crate::Gpu::new(device, queue))
        });
        if let Some(plain) = plain {
            assert!(!plain.compresses_read_textures());
            let e = load_texture(
                &plain,
                &Pictures,
                "cut",
                None,
                &Default::default(),
                &Default::default(),
                Role::Picture,
            );
            assert_eq!(e.unwrap().gpu.texture.format(), Rgba8Unorm, "no BC: RGBA8");
        }
    }

    /// Number the keys of the surfaces and templates anew after a reload.
    #[test]
    fn what_the_surfaces_and_templates_are_kept_by_goes_with_them() {
        let Some(gpu) = crate::test_gpu() else { return };
        let mut r = super::Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        let tint = mg_image::mtr::MaterialValue {
            material: None,
            name: "mgTint1".into(),
            value: mg_image::mtr::Param::Int(3),
        };
        let values: std::sync::Arc<[mg_image::mtr::MaterialValue]> = vec![tint].into();
        let renames: std::collections::HashMap<String, String> =
            [("a".to_string(), "b".to_string())].into();
        let numbered = |r: &mut super::Renderer| {
            (r.values_id(&values), r.renames_id(&renames), r.name_id(Some("chrome1")))
        };
        assert_eq!(numbered(&mut r), (1, 1, 1));
        assert_eq!(numbered(&mut r), (1, 1, 1), "the same again");
        assert_eq!(r.name_id(Some("tno01__env")), 2);
        r.clear_textures();
        assert_eq!((r.value_sets.len(), r.renames.len(), r.names.len()), (0, 0, 0));
        assert_eq!(r.name_id(Some("tno01__env")), 1, "numbered anew");
        assert_eq!(numbered(&mut r), (1, 1, 2));
    }

    /// A skinned mesh's posed box holds where every bone carries it, and
    /// the bound box only where a vertex is weighed to no bone; weights
    /// that add up to more or less than one (as the game's programs take
    /// them) grow or shrink it about the skin's origin.
    #[test]
    fn a_skinned_mesh_s_posed_box_holds_what_its_bones_carry() {
        let (min, max) = (Vec3::new(9.0, -1.0, 0.0), Vec3::new(11.0, 1.0, 2.0));
        let bone = |m: Mat4| m.to_cols_array_2d();
        let bones = [
            bone(Mat4::from_translation(Vec3::new(-10.0, 0.0, 0.0))),
            bone(Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        ];
        let (lo, hi) = super::posed_box(min, max, [1.0, 1.0], false, &bones);
        // (Carried to the origin; turned a quarter about it, to x -1…1,
        // y 9…11.)
        assert!(lo.abs_diff_eq(Vec3::new(-1.0, -1.0, 0.0), 1e-4), "{lo}");
        assert!(hi.abs_diff_eq(Vec3::new(1.0, 11.0, 2.0), 1e-4), "{hi}");
        let (lo, hi) = super::posed_box(min, max, [1.0, 1.0], true, &bones[..1]);
        assert!(lo.abs_diff_eq(Vec3::new(-1.0, -1.0, 0.0), 1e-4), "{lo}");
        assert!(hi.abs_diff_eq(Vec3::new(11.0, 1.0, 2.0), 1e-4), "bound box too: {hi}");
        let (lo, hi) = super::posed_box(min, max, [0.5, 2.0], false, &bones[1..]);
        assert!(lo.abs_diff_eq(Vec3::new(-2.0, 4.5, 0.0), 1e-4), "{lo}");
        assert!(hi.abs_diff_eq(Vec3::new(2.0, 22.0, 4.0), 1e-4), "{hi}");
    }

    /// A program's defines, as a custom fragment program has them (Heed's
    /// `fhss_skintile`, the stock `fslit_nm` but for keyholing): what
    /// Moonglow's own shader lights its material as.
    #[test]
    fn a_fragment_programs_defines_are_read() {
        let fs = "#define SHADER_TYPE 2\n\n#define FOG 1\n#define KEYHOLING 0\n\
                  #define LIGHTING 1\n\n#define NORMAL_MAP\t1\n#define SPECULAR_MAP 1\n\
                  #define ENVIRONMENT_MAP 0\n\n#include \"inc_standard\"\n";
        assert!(super::defines(fs, "NORMAL_MAP", "1"));
        assert!(!super::defines(fs, "NORMAL_MAP", "0"));
        assert!(!super::defines(fs, "HEIGHT_MAP", "1"), "not defined");
        assert!(super::env_switched_off(fs));
        let stock = fs.replace("NORMAL_MAP\t1", "NORMAL_MAP 0");
        assert!(!super::defines(&stock, "NORMAL_MAP", "1"));
        // (A line that only mentions it.)
        assert!(!super::defines("// #define NORMAL_MAP 1\n", "NORMAL_MAP", "1"));
    }

    /// A component below zero is no light, not a number that is none (a
    /// power of a negative number), which the shader would spread.
    #[test]
    fn a_specular_color_with_a_negative_component_stays_a_color() {
        let mtr = |line: &str| mg_image::mtr::Mtr::parse(line.as_bytes());
        let c = super::custom_specular(&mtr("parameter float CustomSpecularColor 1.0 -0.5 0.5"));
        let c = c.expect("not black");
        assert!(c.is_finite(), "{c:?}");
        assert_eq!((c.x, c.y), (1.0, 0.0));
        assert!((c.z - 0.5f32.powf(2.2)).abs() < 1e-6);
        // Black, or none: the model's own.
        assert_eq!(super::custom_specular(&mtr("parameter float CustomSpecularColor 0 0 0")), None);
        assert_eq!(super::custom_specular(&mtr("renderhint NormalAndSpecMapped")), None);
    }

    /// What the client draws for tinted white particles (`client_render.rs`
    /// `particles_look`): ambient 0x40 grey and diffuse 0x80 grey give 0xC0;
    /// a red diffuse 0xC0 and green ambient 0x40 give (0xC0, 0x40, 0).
    #[test]
    fn tinted_particles_take_the_area_light_as_the_client() {
        use crate::{AreaLight, Scene};
        use glam::Vec3;
        let scene = |ambient, diffuse| Scene {
            area: AreaLight::from_are(ambient, diffuse, Vec3::Z),
            ..Default::default()
        };
        let tint = crate::tint_light(&scene(0x404040, 0x808080), Vec3::ZERO) * 255.0;
        assert!((tint - Vec3::splat(192.0)).abs().max_element() < 0.5, "{tint}");
        let tint = crate::tint_light(&scene(0x004000, 0x0000C0), Vec3::ZERO) * 255.0;
        assert!((tint - Vec3::new(192.0, 64.0, 0.0)).abs().max_element() < 0.5, "{tint}");
        assert_eq!(crate::tint_light(&scene(0xFFFFFF, 0xFFFFFF), Vec3::ZERO), Vec3::ONE);
    }

    /// The client's `lightMaxIntensityInv` and `lightFalloffFactor` with the
    /// default settings.
    #[test]
    fn attenuation_matches_the_game() {
        let (max_inv, falloff) = crate::attenuation_params();
        assert!((max_inv - 0.4098).abs() < 1e-3, "{max_inv}");
        assert!((falloff - 136.31).abs() < 0.1, "{falloff}");
    }

    /// `line.wgsl`'s least opacity of the grid in the fog is the
    /// renderer's [`super::GRID_LEAST_IN_FOG`].
    #[test]
    fn the_grid_s_least_in_the_fog_is_the_renderer_s() {
        let module = naga::front::wgsl::parse_str(super::LINE_WGSL).unwrap();
        let (_, c) = (module.constants.iter())
            .find(|(_, c)| c.name.as_deref() == Some("grid_least"))
            .expect("grid_least");
        let naga::Expression::Literal(naga::Literal::F32(v)) = module.global_expressions[c.init]
        else {
            panic!("grid_least is no f32 literal");
        };
        assert_eq!(v, super::GRID_LEAST_IN_FOG);
    }

    /// Each of Moonglow's own shaders declares the frame's uniforms as the
    /// renderer writes them: one `Frame`, as large as `FrameUniform` (the
    /// particles' and the lines' had a copy each, a field short).
    #[test]
    fn every_shader_s_frame_is_the_renderer_s() {
        for (name, source) in [
            ("shader.wgsl", super::LIT_WGSL),
            ("particle.wgsl", super::PARTICLE_WGSL),
            ("line.wgsl", super::LINE_WGSL),
        ] {
            assert_eq!(source.matches("struct Frame {").count(), 1, "{name}");
            let module = naga::front::wgsl::parse_str(source).unwrap_or_else(|e| {
                panic!("{name}: {}", e.emit_to_string(source));
            });
            let (_, frame) = module
                .types
                .iter()
                .find(|(_, t)| t.name.as_deref() == Some("Frame"))
                .unwrap_or_else(|| panic!("{name}: no Frame"));
            let naga::TypeInner::Struct { members, span } = &frame.inner else {
                panic!("{name}: Frame is no struct");
            };
            assert_eq!(*span as usize, std::mem::size_of::<super::FrameUniform>(), "{name}");
            assert_eq!(members.len(), 11, "{name}");
            let plane = members.last().unwrap();
            assert_eq!((plane.name.as_deref(), plane.offset), (Some("cut_plane"), 256));
            assert_eq!(std::mem::offset_of!(super::FrameUniform, cut_plane), 256);
            let time = &members[8];
            assert_eq!((time.name.as_deref(), time.offset), (Some("time"), 224), "{name}");
            assert_eq!(std::mem::offset_of!(super::FrameUniform, time), 224);
        }
    }

    /// The WGSL shaders' cube maps, by their names.
    fn cube_maps(source: &str) -> Vec<String> {
        source
            .lines()
            .filter(|l| l.contains("texture_cube"))
            .filter_map(|l| l.split("var ").nth(1)?.split(':').next())
            .map(|n| n.trim().to_string())
            .collect()
    }

    /// No cube map is read with gradients or a bias: naga writes
    /// `textureSampleGrad` on a cube for Metal with 2D gradients
    /// (`metal::gradient2d` of `float3`s), which Metal refuses, and the
    /// whole lit pipeline wasn't made there (M4's CI on macOS).
    #[test]
    fn no_cube_map_is_read_with_gradients() {
        for (name, source) in [
            ("shader.wgsl", super::LIT_WGSL),
            ("particle.wgsl", super::PARTICLE_WGSL),
            ("line.wgsl", super::LINE_WGSL),
        ] {
            let cubes = cube_maps(source);
            for (i, line) in source.lines().enumerate() {
                for cube in &cubes {
                    for call in ["textureSampleGrad(", "textureSampleBias("] {
                        let used = line.replace(' ', "").contains(&format!("{call}{cube},"));
                        assert!(!used, "{name}:{}: {call} on the cube map {cube}", i + 1);
                    }
                }
            }
        }
        assert_eq!(cube_maps(super::LIT_WGSL), ["tex_env_cube"]);
    }

    /// The shaders as naga writes them for Metal: no cube map sampled with
    /// 2D gradients.
    #[test]
    fn the_shaders_written_for_metal_sample_cube_maps_as_cubes() {
        for (name, source) in [
            ("shader.wgsl", super::LIT_WGSL),
            ("particle.wgsl", super::PARTICLE_WGSL),
            ("line.wgsl", super::LINE_WGSL),
        ] {
            let module =
                naga::front::wgsl::parse_str(source).unwrap_or_else(|e| panic!("{name}: {e}"));
            let info = naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::all(),
            )
            .validate(&module)
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
            let options = naga::back::msl::Options {
                lang_version: (2, 1),
                fake_missing_bindings: true,
                ..Default::default()
            };
            let pipeline = naga::back::msl::PipelineOptions::default();
            let (msl, _) = naga::back::msl::write_string(&module, &info, &options, &pipeline)
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            let cubes: Vec<&str> = msl
                .lines()
                .filter(|l| l.contains("metal::texturecube<"))
                .filter_map(|l| l.split('>').nth(1)?.split_whitespace().next())
                .collect();
            if name == "shader.wgsl" {
                assert!(!cubes.is_empty(), "no cube map found in the Metal source");
            }
            for line in msl.lines().filter(|l| l.contains("gradient2d")) {
                for cube in &cubes {
                    assert!(
                        !line.contains(&format!("{cube}.sample(")),
                        "{name}: a cube map with 2D gradients: {line}"
                    );
                }
            }
        }
    }

    /// A fragment shader stops where it discards. On Metal a discarded
    /// fragment that goes on running writes its depth: a see-through mesh's
    /// solid part hid what was behind the whole of it there (the tests of
    /// `tests/render.rs` see that on macOS alone; this one sees its cause
    /// anywhere).
    #[test]
    fn a_shader_returns_where_it_discards() {
        for (name, source) in [
            ("shader.wgsl", super::LIT_WGSL),
            ("particle.wgsl", super::PARTICLE_WGSL),
            ("line.wgsl", super::LINE_WGSL),
        ] {
            let lines: Vec<&str> = source.lines().map(str::trim).collect();
            for (i, line) in lines.iter().enumerate() {
                if line.starts_with("//") || !line.contains("discard;") {
                    continue;
                }
                let next = lines.get(i + 1).copied().unwrap_or_default();
                assert!(
                    *line == "discard;" && next.starts_with("return "),
                    "{name}:{}: a discard without a return on the line after it",
                    i + 1
                );
            }
        }
    }

    /// A DDS with the rippling procedure is drawn mid-gray at half alpha,
    /// its picture lost, as the client draws one (`item6`, start 3), unless it
    /// is shiny water; a TGA's
    /// picture ripples; with `distort 0` the channels are scaled and moved
    /// (the zombie's scale 0 and translation 1: white, `batch6_ripple`).
    #[test]
    fn the_rippling_procedure_s_picture_is_the_client_s() {
        let txi = |t: &str| mg_image::txi::Txi::parse(t.as_bytes());
        let rippling = txi("proceduretype arturo\ndistort 1\ndistortionamplitude 10\nspeed 16\n");
        let picture = mg_image::Rgba { width: 4, height: 4, data: [200, 40, 10, 128].repeat(16) };
        let tga = picture.into_texture(true);
        let dds = mg_image::Texture { format: mg_image::Format::Bc3, ..tga.clone() };
        assert!(procedure_picture(&tga, &rippling).is_none(), "a TGA's picture ripples");
        let flat = procedure_picture(&dds, &rippling).unwrap().to_rgba();
        assert!(flat.data.as_chunks::<4>().0.iter().all(|p| *p == LOST_PROCEDURE));
        assert!(procedure_picture(&dds, &rippling).unwrap().has_alpha, "drawn by its alpha");
        assert!(procedure_picture(&dds, &txi("blending additive\n")).is_none());
        // (Shiny water keeps its picture: its alpha is the water's clarity.)
        let water = txi("bumpmaptexture shinywater\nproceduretype arturo\ndistort 1\n");
        assert!(procedure_picture(&dds, &water).is_none(), "shiny water drawn gray");
        let still = txi("proceduretype arturo\ndistort 0\nchannelscale 4\n0\n0.5\n1\n0\n\
             channeltranslate 4\n1\n0\n0\n0.5\n");
        let scaled = procedure_picture(&tga, &still).unwrap().to_rgba();
        assert_eq!(scaled.pixel(1, 1), [255, 20, 10, 128]);
        // How far and how fast: in texels of the texture itself.
        let (push, rate) = ripple_of(&tga, &rippling).unwrap();
        assert!((push - 0.58 * 10.0 / 4.0).abs() < 1e-6 && rate > 0.0);
        assert!(ripple_of(&tga, &still).is_none());
    }
}
