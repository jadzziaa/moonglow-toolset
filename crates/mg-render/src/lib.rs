//! The renderer: models and textures on the GPU, lit the way the game's
//! "enhanced lighting" shaders light them (`docs/research/notes_shaders.md`),
//! drawn into a window's frame or offscreen.

pub mod anim;
pub mod assets;
pub mod backend;
mod batch;
mod cutaway;
pub mod dangly;
pub mod dx12;
pub mod framebuffer;
mod game;
mod gpu;
pub mod guard;
mod lighting;
pub mod model;
pub mod particles;
mod pool;
pub mod present;
pub mod probe;
mod reach;
mod renderer;
pub mod scene;
mod shadow;
pub mod texture;
mod views;
mod volume;
pub mod watch;

pub use assets::{Assets, LoadedTexture, NoAssets, Palettes, colored_name, is_water, split_colors};
pub use cutaway::{Cutaway, ProjectedCutaway};
pub use game::ShaderStats;
/// (For the corpus tests: the game's programs split as the renderer
/// splits them.)
#[doc(hidden)]
pub use game::part as uniform_part;
#[doc(hidden)]
pub use game::{Captured, CapturedPipeline};
pub use gpu::{
    BuiltinCache, Gpu, OPTIONAL_FEATURES, SAMPLE_COUNTS, headless_adapter, headless_adapter_on,
};
pub use lighting::{Lighting, MAX_LIGHTS, attenuation_params, tint_light};
pub use model::{GpuModel, rest_pose, rigid_extent};
pub use pool::{MeshMemory, MeshesTogether};
pub use reach::{BOX_EDGES, Frustum, box_corners, box_of};
#[doc(hidden)]
pub use renderer::ViewKept;
pub use renderer::{
    Anisotropy, DEPTH_FORMAT, Drawn, GAME_WATER, GRID_LEAST_IN_FOG, GameProgram, Renderer,
    STALE_TEXTURES_KEPT, STALE_TEXTURES_KEPT_INTEGRATED, ShaderQuality, Targets, TextureMemory,
    TileBucket,
};
/// Moonglow's own shaders, each as wgpu is given it (a name, and its
/// WGSL), at each count of samples a pixel the renderer may draw with
/// ([`SAMPLE_COUNTS`]): what a backend makes of them (Direct3D 12's HLSL) can
/// be tried on a machine without that backend.
#[doc(hidden)]
pub fn wgsl_sources() -> Vec<(String, String)> {
    let mut out = vec![
        ("shader".to_string(), renderer::LIT_WGSL.to_string()),
        ("shader_software_gl".into(), renderer::LIT_SOFTWARE_GL.into()),
        ("particle".into(), renderer::PARTICLE_WGSL.into()),
        ("line".into(), renderer::LINE_WGSL.into()),
        ("shadow_cast".into(), shadow::CAST.into()),
        ("shadow_volume".into(), volume::VOLUME.into()),
        ("present".into(), present::draw_source(wgpu::TextureFormat::Bgra8Unorm)),
        ("present_srgb".into(), present::draw_source(wgpu::TextureFormat::Bgra8UnormSrgb)),
        ("post_depth".into(), framebuffer::post_source()),
        ("selection".into(), renderer::selection::source(false)),
        ("selection_msaa".into(), renderer::selection::source(true)),
    ];
    out.push(("watch_gl".into(), watch::source(1, true)));
    out.push(("framebuffer_gl".into(), framebuffer::source(1, true)));
    for samples in SAMPLE_COUNTS {
        out.push((format!("framebuffer_{samples}"), framebuffer::source(samples, false)));
        out.push((format!("watch_{samples}"), watch::source(samples, false)));
        out.push((format!("shadow_volume_depth_{samples}"), volume::copy_source(samples)));
        for lights in [false, true] {
            for stencil in [false, true] {
                let name = format!(
                    "shadow_darken_{samples}{}{}",
                    if lights { "_lights" } else { "" },
                    if stencil { "_stencil" } else { "" }
                );
                out.push((name, shadow::darken_source(samples, lights, stencil)));
            }
        }
    }
    out
}

/// Shared headless GPU device for `mg-render` unit tests, returning a fresh
/// [`Gpu`] handle whose immutable built-in pipelines are cached across tests.
#[cfg(test)]
pub(crate) fn test_gpu() -> Option<Gpu> {
    mg_testkit::gpu::hold();
    static BASE: std::sync::OnceLock<Option<Gpu>> = std::sync::OnceLock::new();
    let base = BASE.get_or_init(|| {
        let g = Gpu::headless();
        if g.is_none() {
            eprintln!("skipped: no GPU adapter");
        }
        g
    });
    base.as_ref().map(Gpu::fresh)
}

/// What an object sets on its materials ([`Instance::material_values`]).
pub use mg_image::mtr::MaterialValue;
pub use scene::{
    AreaLight, BoxCopy, BoxStroke, Camera, Environment, Fill, Fog, Instance, Line, LineCopy,
    LineShape, MAX_CAPPED_LIGHT_SHADOWS, MeshOverride, MeshState, ModuleClock, Outline, PointLight,
    SCRIPT_UNIFORMS, SHADOW_FAN, Scene, ScriptUniforms, SunShadows, fan_distance,
    light_shadow_fall,
};
