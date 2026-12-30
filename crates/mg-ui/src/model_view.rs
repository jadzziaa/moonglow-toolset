//! The model viewer: any model from the resources, or what a creature, item,
//! placeable or door blueprint looks like (`mg_preview`), drawn with the
//! game's lighting, turned by dragging (left: orbit, right or middle: pan,
//! wheel: zoom, as the area view's wheel), with its animations (and its
//! supermodels') to play.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use std::f32::consts::PI;

use glam::{Mat4, Vec3};
use mg_core::ResRef;
use mg_core::ResType;
use mg_edit::{GffPath, Workspace};
use mg_gff::{Gff, Struct};
use mg_mdl::Model;
use mg_preview::compose::Composed;
use mg_preview::compose::Swing;
use mg_preview::{Preview, Wearer};
use mg_render::anim;
use mg_render::dangly::Dangly;
use mg_render::particles::Particles;
use mg_render::{AreaLight, Camera, Gpu, GpuModel, Instance, MeshState, Renderer, Scene, Targets};
use mg_resman::ResKey;

use crate::Moonglow;
use crate::area_view::{Orbit, Wheel};

/// Multisampling for 3D views, unless Options › Area › Anti-aliasing
/// asks for less ([`Viewport3d::set_samples`]).
pub(crate) const SAMPLES: u32 = 4;

/// How often a model that moves (an animation played, particles, dangly
/// meshes, the game's shaders moving it by the clock: wind-swayed grass,
/// flowing water) is drawn again, seconds: as the area view's animations
/// step.
const CLOCK_STEP: f32 = 0.04;

/// The GPU and renderer the 3D views share, from the window's wgpu state.
pub struct Viewport3d {
    pub render_state: egui_wgpu::RenderState,
    pub gpu: Gpu,
    pub renderer: Renderer,
    /// The renderer has its shader cache and waker
    /// ([`crate::Moonglow::shader_cache_dir`]).
    pub(crate) configured: bool,
    /// The game data the area view's textures are read apart from, as the
    /// renderer takes it ([`mg_render::Renderer::read_textures_apart`]):
    /// until the game data is to be changed ([`Viewport3d::release_game_data`]).
    textures_from: Option<Arc<GameAssets>>,
    /// The model viewer's ground ([`ground_model`]), made once.
    ground: Option<Arc<GpuModel>>,
    /// The samples a pixel the GPU takes for the views' targets
    /// ([`Viewport3d::sample_counts`]), found once.
    sample_counts: Vec<u32>,
}

/// The game data as a source of textures read apart.
struct GameAssets(Arc<mg_rules::GameData>);

impl mg_render::Assets for GameAssets {
    fn texture(&self, name: &str) -> Option<mg_render::LoadedTexture> {
        mg_render::Assets::texture(&self.0.resman, name)
    }

    fn texture_kept(
        &self,
        name: &str,
        kept: &mg_render::Palettes,
    ) -> Option<mg_render::LoadedTexture> {
        mg_render::Assets::texture_kept(&self.0.resman, name, kept)
    }

    fn takes_colors(&self, name: &str) -> bool {
        mg_render::Assets::takes_colors(&self.0.resman, name)
    }

    fn material(&self, name: &str) -> Option<mg_image::mtr::Mtr> {
        mg_render::Assets::material(&self.0.resman, name)
    }

    fn txi(&self, name: &str) -> Option<mg_image::txi::Txi> {
        mg_render::Assets::txi(&self.0.resman, name)
    }

    fn shader(&self, name: &str) -> Option<String> {
        mg_render::Assets::shader(&self.0.resman, name)
    }

    fn game_shader(&self, name: &str) -> Option<String> {
        mg_render::Assets::game_shader(&self.0.resman, name)
    }

    fn shader_origin(&self, name: &str) -> Option<String> {
        mg_render::Assets::shader_origin(&self.0.resman, name)
    }

    // (The game data's own: the area view draws with `game.resman`, and
    // what is read apart from here is kept with what it reads.)
    fn source(&self) -> Option<&mg_resman::Identity> {
        mg_render::Assets::source(&self.0.resman)
    }
}

impl std::fmt::Debug for Viewport3d {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Viewport3d").finish_non_exhaustive()
    }
}

impl Viewport3d {
    pub fn new(render_state: egui_wgpu::RenderState) -> Viewport3d {
        let builtins = render_state
            .renderer
            .read()
            .callback_resources
            .get::<Arc<mg_render::BuiltinCache>>()
            .cloned();
        let gpu = match builtins {
            Some(cache) => {
                Gpu::with_builtins(render_state.device.clone(), render_state.queue.clone(), cache)
            }
            None => Gpu::new(render_state.device.clone(), render_state.queue.clone()),
        };
        let mut renderer = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, SAMPLES);
        // (An integrated GPU's memory is the system's, and little of it:
        // less is kept of the textures not drawn lately.)
        if render_state.adapter.get_info().device_type == wgpu::DeviceType::IntegratedGpu {
            renderer.set_stale_textures_kept(mg_render::STALE_TEXTURES_KEPT_INTEGRATED);
        }
        let sample_counts =
            gpu.sample_counts(&render_state.adapter, wgpu::TextureFormat::Rgba8Unorm);
        Viewport3d {
            render_state,
            gpu,
            renderer,
            sample_counts,
            configured: false,
            textures_from: None,
            ground: None,
        }
    }

    /// `game` as the renderer reads textures apart from it: the same while
    /// the game data is, and is not released.
    pub(crate) fn textures_from(
        &mut self,
        game: &Arc<mg_rules::GameData>,
    ) -> Arc<dyn mg_render::Assets + Send + Sync> {
        match &self.textures_from {
            Some(from) if Arc::ptr_eq(&from.0, game) => from.clone(),
            _ => {
                let from = Arc::new(GameAssets(game.clone()));
                self.textures_from = Some(from.clone());
                from
            }
        }
    }

    /// Lets go of the game data the textures were read apart from (the
    /// renderer's readers with it; those read are kept): to be changed, it
    /// must be the window's alone ([`crate::exclusive`]). Taken again by the
    /// next area view drawn. (Kept, a module's haks could not be layered
    /// into the game data, nor its edits, once an area had been drawn; a
    /// builder's report on 2.13.1.)
    pub(crate) fn release_game_data(&mut self) {
        self.textures_from = None;
        self.renderer.read_textures_apart(&self.gpu, None);
    }

    /// Of [`mg_render::SAMPLE_COUNTS`], those the 3D views can be drawn
    /// with on this GPU (Options › Area › Anti-aliasing offers them).
    pub fn sample_counts(&self) -> &[u32] {
        &self.sample_counts
    }

    /// The samples a pixel the 3D views draw with.
    pub(crate) fn samples(&self) -> u32 {
        self.renderer.sample_count()
    }

    /// Draws the 3D views with `samples` samples a pixel from now on: the
    /// renderer made anew (its pipelines are made for a count; the
    /// textures, the game's programs and the stencil volumes are read and
    /// made again as they are drawn), the textures read apart from the
    /// next view drawn. The views' targets are made anew by the caller
    /// (`Moonglow::let_go_of_view_targets`).
    pub(crate) fn set_samples(&mut self, samples: u32) {
        let mut renderer = Renderer::new(&self.gpu, wgpu::TextureFormat::Rgba8Unorm, samples);
        if self.render_state.adapter.get_info().device_type == wgpu::DeviceType::IntegratedGpu {
            renderer.set_stale_textures_kept(mg_render::STALE_TEXTURES_KEPT_INTEGRATED);
        }
        self.renderer = renderer;
        self.configured = false;
        self.textures_from = None;
    }

    /// Whether textures are read apart from `game` ([`Self::textures_from`]).
    pub(crate) fn holds(&self, game: &Arc<mg_rules::GameData>) -> bool {
        self.textures_from.as_ref().is_some_and(|from| Arc::ptr_eq(&from.0, game))
    }

    /// Makes the targets a view of `w` by `h` pixels renders into, and the
    /// egui texture that shows them, when it has none or its size changed
    /// (the texture keeps its id).
    pub(crate) fn size_targets(
        &self,
        held: &mut Option<(Targets, egui::TextureId)>,
        w: u32,
        h: u32,
    ) {
        if held.as_ref().is_some_and(|(t, _)| t.size == (w, h)) {
            return;
        }
        let samples = self.renderer.sample_count();
        let targets = Targets::new(&self.gpu, wgpu::TextureFormat::Rgba8Unorm, samples, w, h);
        let mut egui_renderer = self.render_state.renderer.write();
        let id = match held.take() {
            Some((_, id)) => {
                egui_renderer.update_egui_texture_from_wgpu_texture(
                    &self.gpu.device,
                    &targets.color_view,
                    wgpu::FilterMode::Linear,
                    id,
                );
                id
            }
            None => egui_renderer.register_native_texture(
                &self.gpu.device,
                &targets.color_view,
                wgpu::FilterMode::Linear,
            ),
        };
        *held = Some((targets, id));
    }

    /// Lets go of a view's targets and the egui texture that shows them
    /// (egui's binding of the texture held it on the GPU otherwise, after
    /// the view had let go of it), with what the renderer kept for the
    /// view (its shadow map, and the bind groups that held the targets'
    /// framebuffer copies): made again when it is drawn.
    pub(crate) fn let_go_of_targets(&mut self, held: &mut Option<(Targets, egui::TextureId)>) {
        if let Some((targets, id)) = held.take() {
            self.renderer.let_go_of(&targets);
            self.render_state.renderer.write().free_texture(&id);
        }
    }
}

/// How long a 3D view goes undrawn (its tab behind another, closed, or
/// its window shut) before the targets its picture is drawn into are let
/// go of, seconds: an area view's at 3440 by 1400 pixels are 170 MB, with
/// their samples, depth and framebuffer copies. A view shown again is
/// drawn anew into new ones.
pub(crate) const UNSEEN_AFTER: f64 = 2.0;

/// After a frame: the model views not drawn for [`UNSEEN_AFTER`] let go
/// of their targets; and those no open tab shows (a Model tab closed, a
/// Properties window closed) go whole, with their models on the GPU and
/// the supermodels they read. (Kept, every blueprint chosen in the palette
/// with the Preview open added a view for the session.) One whose tab is
/// behind another keeps its models and its camera, and so does the Right
/// Dock's Preview's of the blueprint chosen in the palette while it stays
/// chosen (its tab behind the Palette's, or a tab in front that brings no
/// panels): its camera, animation, play and lights as left, its targets
/// let go of as every unseen view's.
pub(crate) fn let_go_of_unseen(app: &mut Moonglow, now: f64) {
    // (With no GPU too: without one, every view was kept for the session.)
    let mut vp = app.viewport.as_mut();
    let mut unseen = Vec::new();
    for (source, view) in app.model_views.iter_mut() {
        if view.last_frame.is_some_and(|t| now - t <= UNSEEN_AFTER) {
            continue;
        }
        if view.targets.is_some()
            && let Some(vp) = vp.as_deref_mut()
        {
            view.let_go_of_targets(vp);
        }
        // (Not drawn yet: opened this frame. A hak's too, unseen since: its
        // Preview closed, folded or behind another tab, M4's U21 review.)
        if view.last_frame.is_some() {
            unseen.push(source.clone());
        }
    }
    if unseen.is_empty() {
        return;
    }
    let (mut shown, tiles) = shown_by_tabs(app);
    // (The Preview's, kept while its blueprint is the palette's choice.)
    shown.extend(app.palette.selected.map(Source::Resource));
    let a_tile_s = |s: &Source| tiles && matches!(s, Source::Resource(_)) && s.is_model();
    for source in unseen.into_iter().filter(|s| !shown.contains(s) && !a_tile_s(s)) {
        app.model_views.remove(&source);
    }
}

/// Removes the model views `keep` leaves out, each letting go of its
/// targets first: egui's binding of the texture its picture was shown in
/// held that on the GPU otherwise, for the session.
pub(crate) fn retain_views(
    views: &mut HashMap<Source, ModelView>,
    mut vp: Option<&mut Viewport3d>,
    mut keep: impl FnMut(&Source) -> bool,
) {
    views.retain(|source, view| {
        let kept = keep(source);
        if !kept && let Some(vp) = vp.as_deref_mut() {
            view.let_go_of_targets(vp);
        }
        kept
    });
}

/// What the open tabs show in a model view (a Properties window's page
/// shows its object, the first of several; a Model tab its model), and
/// whether a tile's tab is open (it shows its tile's model, whichever that
/// is). (A hak's resources are shown in its Preview panel since M4's U21,
/// drawn before the editor area, not by its tab.)
pub(crate) fn shown_by_tabs(app: &Moonglow) -> (Vec<Source>, bool) {
    let mut tiles = false;
    let shown = (app.dock.iter_all_tabs())
        .filter_map(|(_, tab)| match tab {
            crate::Tab::Tile { .. } => {
                tiles = true;
                None
            }
            // (A model open read-only is drawn in the model viewer: M5's W6.)
            crate::Tab::Resource(k) if k.restype == ResType::MDL => Some(Source::Resource(*k)),
            crate::Tab::ResourceCopy { key, layer } if key.restype == ResType::MDL => {
                Some(Source::Copy { key: *key, layer: layer.clone() })
            }
            tab => Source::of_editor(tab).or_else(|| Source::of_tab(tab)),
        })
        .collect();
    (shown, tiles)
}

/// Whether an open tab may show `source` in a model view this frame: one
/// of [`shown_by_tabs`], or with a tile's tab open, a model.
pub(crate) fn a_tab_may_show(app: &Moonglow, source: &Source) -> bool {
    let (shown, tiles) = shown_by_tabs(app);
    shown.contains(source) || (tiles && source.is_model())
}

/// What a model's view was read for: the load order
/// ([`Moonglow::load_order`]: a file of the module's folder read again, a
/// hak or the override changed), the module's own bytes of the model (held,
/// and told by `Arc::ptr_eq`: an Import, an Undo of one), and the revision of
/// any open hak editor it comes from.
type ModelRead = (u64, Option<Arc<[u8]>>, Option<u64>);

fn same_arc_bytes(a: &Option<Arc<[u8]>>, b: &Option<Arc<[u8]>>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        (a, b) => a.is_none() && b.is_none(),
    }
}

fn model_read(app: &Moonglow, source: &Source) -> ModelRead {
    let own = source.key().zip(app.ws.as_ref()).and_then(|(k, ws)| ws.module.shared(&k).cloned());
    let hak_rev = match source {
        Source::Hak { hak, .. } => app.haks.iter().find(|d| d.id == *hak).map(|d| d.revision()),
        _ => None,
    };
    (app.load_order, own, hak_rev)
}

fn same_read(a: &ModelRead, b: &ModelRead) -> bool {
    a.0 == b.0 && a.2 == b.2 && same_arc_bytes(&a.1, &b.1)
}

fn preview_models_own(app: &Moonglow, preview: &Preview) -> Vec<(String, Option<Arc<[u8]>>)> {
    let shared_mdl = |name: &str| {
        let key = ResKey::parse(name, ResType::MDL)?;
        app.ws.as_ref()?.module.shared(&key).cloned()
    };
    let mut out = Vec::with_capacity(1 + preview.parts.len());
    out.push((preview.base.model.clone(), shared_mdl(&preview.base.model)));
    for part in &preview.parts {
        out.push((part.model.clone(), shared_mdl(&part.model)));
    }
    out
}

fn same_composed_own(a: &[(String, Option<Arc<[u8]>>)], b: &[(String, Option<Arc<[u8]>>)]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|((na, ba), (nb, bb))| na == nb && same_arc_bytes(ba, bb))
}

impl ModelView {
    /// Lets go of its picture's targets (drawn anew into new ones).
    pub(crate) fn let_go_of_targets(&mut self, vp: &mut Viewport3d) {
        vp.let_go_of_targets(&mut self.targets);
        self.drawn = None;
    }

    /// Whether its picture's targets are held.
    pub fn holds_targets(&self) -> bool {
        self.targets.is_some()
    }

    /// The egui texture its picture is shown in, where it holds targets,
    /// for tests.
    #[doc(hidden)]
    pub fn texture_id(&self) -> Option<egui::TextureId> {
        self.targets.as_ref().map(|(_, id)| *id)
    }
}

#[derive(Debug, Clone, PartialEq)]
struct ModelDrawn {
    size: (u32, u32),
    orbit: Orbit,
    content_gen: u64,
    animation: Option<String>,
    model_lights: bool,
    shadows: bool,
    shaders: bool,
    textures_read: u64,
    paused_anim_time: Option<u32>,
}

/// An open model's view.
#[derive(Debug)]
pub struct ModelView {
    model: Result<Arc<GpuModel>, String>,
    /// Supermodels loaded so far, by name.
    supermodels: RefCell<HashMap<String, Option<Arc<Model>>>>,
    pub animation: Option<String>,
    pub playing: bool,
    /// Light the model with its own light nodes.
    pub model_lights: bool,
    /// How far the sun is turned round from where it stands for a model
    /// seen from +Y (radians): a placeable, seen from its front, is lit on
    /// it.
    lit_from: f32,
    /// The animation's clock, seconds: taken back by an hour
    /// ([`mg_preview::play::REBASE`]) each time it reaches one, so that a
    /// view kept open for days steps as finely as in its first hour, as
    /// the area view's ([`crate::area_view::AreaView::clock`]).
    pub time: f32,
    /// The camera, turned about what it looks at, as the area view's.
    pub orbit: Orbit,
    /// How what is shown is stood for the viewer: an item is modelled
    /// lying down (its length along the ground) and is shown stood on its
    /// end, as its icon shows it; all else as it is.
    stand: Mat4,
    targets: Option<(Targets, egui::TextureId)>,
    /// The pass it was last shown in ([`show`]: once a pass).
    shown_in: Option<u64>,
    last_frame: Option<f64>,
    last_sim_time: Option<f32>,
    particles: Option<Particles>,
    /// The particles of the parts that have emitters (an effect worn as
    /// a tail or wings, a held torch), by their number
    /// ([`mg_preview::compose::Emitting::source`]).
    part_particles: HashMap<usize, Particles>,
    dangly: Option<Dangly>,
    /// How a blueprint's parts' dangly meshes swing (a cape, a robe's
    /// panels, a tail): the base's are [`ModelView::dangly`].
    swing: Swing,
    /// Chunk emitters' models, by name.
    chunk_models: HashMap<String, Option<Arc<GpuModel>>>,
    /// The base model with its attached parts (a blueprint's body parts,
    /// equipment, wings and tails).
    composed: Option<Composed>,
    /// What the blueprint looked like when built, and the workspace revision
    /// it was read at: an edit in its editor rebuilds the view.
    preview: Option<Preview>,
    revision: Option<u64>,
    /// The material providers' answer used for this picture, zero for none.
    material_stamp: u64,
    /// Whose body armor was shown on when it was read (Options ›
    /// General): another choice reads it again.
    wearer: Wearer,
    /// What a model's view was read for.
    read: ModelRead,
    /// The module's own `.mdl` bytes for `preview`'s base and parts when composed.
    composed_own: Vec<(String, Option<Arc<[u8]>>)>,
    /// Bumped whenever the loaded/composed model changes or errors.
    content_gen: u64,
    /// Cached animations and dropdown labels for the current model and supermodels.
    #[allow(clippy::type_complexity)]
    anims_cache: Option<(Arc<Vec<(String, Arc<Model>, f32)>>, Arc<Vec<Option<String>>>)>,
    /// Key and timestamps (`(view.time, wall_now)`) of the last rendered picture.
    drawn: Option<(ModelDrawn, f32, f64)>,
    last_live: bool,
    last_dangly_moving: bool,
    last_timed: usize,
    last_game_pending: usize,
    last_textures_pending: usize,
    /// The box around what it shows at rest, as it is stood: where the
    /// ground that takes its shadow lies ([`ground`]); made when first
    /// drawn with the Shadow switch on.
    rest_box: Option<(Vec3, Vec3)>,
    /// The width of its picture over its height, as last drawn (1 before).
    aspect: f32,
    /// Its camera is where [`ModelView::frame`] put it (not moved or zoomed
    /// since): framed again when the picture's shape changes, so that a
    /// tall, narrow view (the Preview panel's) shows the model whole.
    framed: bool,
    /// What [`ModelView::frame`] made of the model's points last, kept so
    /// that a picture of another shape is framed anew by it alone, not by
    /// the model's points read again (a Right Dock dragged wider fits it
    /// every frame).
    fit: Option<Fit>,
    /// Where its picture was last drawn in the window (for the tests).
    shown_at: Option<egui::Rect>,
    /// Its pictures drawn, all told (once a pass at most), and how many
    /// times a second place showed the picture drawn in the first (the
    /// owner's ruling 19, "one shared preview"): for the tests.
    renders: u64,
    /// Actual GPU renders executed (cache misses only).
    pub gpu_renders: u64,
    followed: u64,
}

/// What the viewer shows: a model or blueprint (from the module or the
/// game), or an object placed in an area (its entry in the area's GIT).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Source {
    Resource(ResKey),
    Instance {
        area: ResRef,
        path: GffPath,
    },
    /// The copy of a resource a layer of the load order has (`layer`, by
    /// its label), which a higher one overrides (the resource browser's).
    Copy {
        key: ResKey,
        layer: String,
    },
    /// A model of a hak open in the hak editor (`hak`, its id) that the
    /// game doesn't read (not one of the module's, or changed and not
    /// saved): drawn from the hak as it is now, over the load order
    /// (`hak_view::resources`), in the editor alone.
    /// (`revision`: the hak's, which it was drawn at: a change to the hak
    /// draws it anew.)
    Hak {
        hak: u32,
        revision: u64,
        key: ResKey,
    },
    /// An appearance of the Appearance Gallery (M4's U26): an object of
    /// `restype` (a placeable, creature, door, or waypoint blueprint)
    /// given row `row` of its table, a creature a plain body
    /// (`appearance_gallery::object_of`), in the gallery's Preview alone.
    Appearance {
        restype: ResType,
        row: u32,
    },
}

impl Source {
    /// What the viewer of a tab shows (`None`: the tab is no model's).
    pub(crate) fn of_tab(tab: &crate::Tab) -> Option<Source> {
        Some(match tab {
            crate::Tab::Model(k) => Source::Resource(*k),
            crate::Tab::InstanceModel { area, path } => {
                Source::Instance { area: *area, path: path.clone() }
            }
            crate::Tab::ModelCopy { key, layer } => {
                Source::Copy { key: *key, layer: layer.clone() }
            }
            _ => return None,
        })
    }

    /// What a Properties form's tab shows in its Preview panel (M4's U11):
    /// its object (the first of several), a blueprint or a placed object
    /// (`None`: the tab is no Properties form's).
    pub(crate) fn of_editor(tab: &crate::Tab) -> Option<Source> {
        Some(match tab {
            crate::Tab::Blueprint(key) => Source::Resource(*key),
            crate::Tab::Blueprints(keys) => Source::Resource(*keys.first()?),
            crate::Tab::Instance { area, path } => {
                Source::Instance { area: *area, path: path.clone() }
            }
            crate::Tab::Instances { objects } => {
                let (area, path) = objects.first()?;
                Source::Instance { area: *area, path: path.clone() }
            }
            _ => return None,
        })
    }

    /// Whether the viewer draws it: a model, or a creature's, an item's, a
    /// placeable's or a door's blueprint or placed object (a store, a
    /// sound, a trigger, a waypoint and an encounter have no model of
    /// their own).
    pub(crate) fn has_model(&self) -> bool {
        matches!(self, Source::Appearance { .. }) || self.restype().is_some_and(previewable)
    }

    /// The tab whose viewer shows it.
    pub(crate) fn tab(&self) -> crate::Tab {
        match self {
            Source::Resource(k) => crate::Tab::Model(*k),
            Source::Instance { area, path } => {
                crate::Tab::InstanceModel { area: *area, path: path.clone() }
            }
            Source::Copy { key, layer } => {
                crate::Tab::ModelCopy { key: *key, layer: layer.clone() }
            }
            // (No tab of its own: shown in its editor.)
            Source::Hak { hak, .. } => crate::Tab::Hak(*hak),
            Source::Appearance { .. } => crate::Tab::PlaceableGallery,
        }
    }
}

impl std::fmt::Display for Source {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Source::Resource(k) => write!(f, "{k}"),
            Source::Instance { area, .. } => write!(f, "an object placed in {area}"),
            Source::Copy { key, layer } => write!(f, "{key} from {layer}"),
            Source::Hak { key, .. } => write!(f, "{key} of the hak"),
            Source::Appearance { restype, row } => write!(f, "appearance {row} ({restype:?})"),
        }
    }
}

impl Source {
    /// The resource it is (none for a placed object).
    pub(crate) fn key(&self) -> Option<ResKey> {
        match self {
            Source::Resource(k) | Source::Copy { key: k, .. } | Source::Hak { key: k, .. } => {
                Some(*k)
            }
            Source::Instance { .. } | Source::Appearance { .. } => None,
        }
    }

    /// Whether it is a model, shown as it is.
    fn is_model(&self) -> bool {
        self.key().is_some_and(|k| k.restype == ResType::MDL)
    }

    /// For a placed object or Gallery row, the type of its blueprint.
    fn restype(&self) -> Option<ResType> {
        match self {
            Source::Instance { path, .. } => crate::blueprint::instance_type(path),
            Source::Appearance { restype, .. } => Some(*restype),
            _ => self.key().map(|k| k.restype),
        }
    }

    /// Whether it is an item (shown lying, or worn).
    fn is_item(&self) -> bool {
        self.restype() == Some(ResType::UTI)
    }

    /// Whether it is a placeable (a placeable blueprint, one placed, or a
    /// placeables.2da row in the Appearance Gallery): a model that faces
    /// −Y, as [`front_yaw`] says.
    fn is_placeable(&self) -> bool {
        self.restype() == Some(ResType::UTP)
    }

    /// `key`'s bytes for it: a layer's copy's own for that copy, else as
    /// [`resource_data`] reads them.
    pub(crate) fn data(&self, app: &Moonglow, key: &ResKey) -> Option<Vec<u8>> {
        match self {
            Source::Copy { key: k, layer } if k == key => {
                let rm = &app.game.as_deref()?.resman;
                let at = crate::browser::requested_source(rm, *key, Some(layer)).ok()?;
                rm.get_in(at, key).ok().map(|d| d.into_owned())
            }
            Source::Hak { .. } => own_resources(app, self)?.get(key).ok().map(|d| d.into_owned()),
            _ => resource_data(app, key),
        }
    }
}

/// The load order a source is drawn from where it isn't the game data's:
/// a hak's being edited, with the hak as it is now in it.
fn own_resources(app: &Moonglow, source: &Source) -> Option<Arc<mg_resman::ResMan>> {
    let Source::Hak { hak, .. } = source else { return None };
    app.haks.iter().find(|d| d.id == *hak)?.resources.clone()
}

/// What a source looks like: a model, a blueprint's preview, or a placed
/// object's (its GIT entry has the blueprint's fields, as edited there).
/// Armor and cloaks on the body Options say.
pub(crate) fn preview_of(app: &Moonglow, source: &Source) -> Result<Preview, String> {
    preview_on(app, source, &app.wearer())
}

/// A resource as the module has it (its editors' copies as last written
/// into it), else as the game's load order does.
fn resource_data(app: &Moonglow, key: &ResKey) -> Option<Vec<u8>> {
    let module = app.ws.as_ref().and_then(|w| w.module.get(key).map(<[u8]>::to_vec));
    module.or_else(|| app.game.as_deref()?.resman.get(key).ok().map(|d| d.into_owned()))
}

/// What a source is of: a blueprint's fields, or a placed object's (its
/// entry in the area's GIT), with the blueprint type it is of; `None` for
/// a model.
fn source_object(app: &Moonglow, source: &Source) -> Result<Option<(ResType, Struct)>, String> {
    let read = |k: &ResKey| source.data(app, k).and_then(|d| Gff::read(&d).ok());
    Ok(Some(match source {
        _ if source.is_model() => return Ok(None),
        Source::Resource(key) | Source::Copy { key, .. } | Source::Hak { key, .. } => {
            let gff = read(key).ok_or_else(|| format!("{key}: not found or not readable"))?;
            (key.restype, gff.root)
        }
        Source::Instance { area, path } => {
            let git = read(&ResKey::new(*area, ResType::GIT))
                .ok_or_else(|| format!("{area}.git: not found or not readable"))?;
            // (A placed object, or an item one holds.)
            let restype = crate::blueprint::instance_type(path)
                .ok_or_else(|| format!("{source}: not an object's entry"))?;
            let object = path.get(&git.root).cloned().ok_or_else(|| format!("{source}: gone"))?;
            (restype, object)
        }
        Source::Appearance { restype, row } => crate::appearance_gallery::object_of(*restype, *row)
            .ok_or_else(|| format!("{source}: no such appearance"))?,
    }))
}

/// [`preview_of`], armor and cloaks on `wearer`'s body.
fn preview_on(app: &Moonglow, source: &Source, wearer: &Wearer) -> Result<Preview, String> {
    let game = app.game.as_deref().ok_or("No game data.")?;
    let Some((restype, object)) = source_object(app, source)? else {
        let key = source.key().expect("a model is a resource");
        if let Source::Copy { layer, .. } = source {
            crate::browser::requested_source(&game.resman, key, Some(layer))?;
        }
        return Ok(Preview::model(&key.resref.to_string()));
    };
    let read = |k: &ResKey| resource_data(app, k).and_then(|d| Gff::read(&d).ok());
    let items = |r: ResRef| read(&ResKey::new(r, ResType::UTI));
    // (A store's and a sound's markers are the same for every one: no
    // picture to tell them by; a waypoint is the flag the area view draws.)
    let kind = mg_rules::ObjectKind::from_restype(restype)
        .filter(|k| !matches!(k, mg_rules::ObjectKind::Store | mg_rules::ObjectKind::Sound));
    match kind.and_then(|k| mg_preview::of_object_worn(game, k, &object, &items, wearer)) {
        Some(preview) => preview.map_err(|e| format!("{source}: {e}")),
        None => Err(format!("{source}: no preview for {restype:?}")),
    }
}

/// An Export Files waiting for an answer: the folder has files of some of
/// its names already.
#[derive(Debug, Clone)]
pub struct ModelExport {
    /// What is exported, for the log.
    what: String,
    dir: std::path::PathBuf,
    /// The files to write, each with where it comes from.
    files: Vec<ExportFile>,
    /// The names of those the folder has already.
    pub existing: Vec<String>,
    /// The game's own files left out.
    left_out: usize,
    /// The models and textures named and found nowhere.
    pub missing: Vec<String>,
}

/// One file of an Export Files.
#[derive(Debug, Clone)]
struct ExportFile {
    /// Its name in the folder.
    name: String,
    /// Where it comes from (`hak:name`, `the module`…).
    origin: String,
    what: Exported,
}

#[derive(Debug, Clone)]
enum Exported {
    /// A resource, as the module has it, else the game's load order.
    Resource(ResKey),
    /// Made for the export (a table's row).
    Text(String),
}

/// Export Files: what the game loads to draw `source` (its models, their
/// walkmeshes, textures and materials), with a blueprint's file (a placed
/// object's: the blueprint it was placed from) and its row of the table
/// its look is chosen by ([`mg_preview::files::look_row`]), written into
/// a folder the user chooses. The game's own models and textures are left
/// out, unless every one of them is the game's. Where the folder has files
/// of those names already, it asks first ([`export_window`]). What the
/// model names and the load order lacks is said in the log.
pub fn export_files(app: &mut Moonglow, source: &Source) {
    // (The editors' copies, which the files are read from.)
    if let Some(ws) = app.ws.as_mut() {
        let _ = ws.flush();
    }
    let (preview, object) = match preview_of(app, source).and_then(|p| {
        let object = source_object(app, source)?;
        Ok((p, object))
    }) {
        Ok(found) => found,
        Err(e) => return app.log.error(e),
    };
    let Some(game) = app.game.clone() else { return };
    let mut gather = mg_preview::files::Gatherer::new(&game.resman);
    gather.preview(&preview);
    let mut out = Vec::new();
    if let Some((restype, object)) = &object {
        // The blueprint itself (a placed object's: the one it was placed
        // from, where it is found).
        let key = match source {
            Source::Resource(key) | Source::Copy { key, .. } | Source::Hak { key, .. } => {
                Some(*key)
            }
            Source::Instance { .. } => {
                object.resref("TemplateResRef").map(|r| ResKey::new(r, *restype))
            }
            Source::Appearance { .. } => None,
        };
        let in_module = |k: &ResKey| app.ws.as_ref().is_some_and(|w| w.module.contains(k));
        if let Some(key) = key.filter(|k| in_module(k) || game.resman.contains(k)) {
            let origin = if in_module(&key) {
                "the module".to_string()
            } else {
                game.resman.origin(&key).unwrap_or_default().to_string()
            };
            out.push(ExportFile { name: key.to_string(), origin, what: Exported::Resource(key) });
        }
        let kind = mg_rules::ObjectKind::from_restype(*restype);
        if let Some(row) = kind.and_then(|k| mg_preview::files::look_row(&game, k, object)) {
            let (name, origin) = (row.file_name(), format!("{}.2da of {}", row.table, row.origin));
            out.push(ExportFile { name, origin, what: Exported::Text(row.text) });
        }
    }
    export_gathered(app, source.to_string(), out, gather);
}

/// Export Model Files… of an area (the module tree's menu): what the game
/// draws it with ([`mg_preview::files::Gatherer::area`]: its tileset, its
/// tiles' models, walkmeshes and minimap pictures, its skybox, and what is
/// placed in it), with its own `.are` and `.git`, as [`export_files`]
/// writes a blueprint's.
pub fn export_area_files(app: &mut Moonglow, area: ResRef) {
    if let Some(ws) = app.ws.as_mut() {
        let _ = ws.flush();
    }
    let Some(game) = app.game.clone() else { return };
    let read = |t: ResType| {
        let key = ResKey::new(area, t);
        resource_data(app, &key).and_then(|d| Gff::read(&d).ok()).map(|g| (key, g.root))
    };
    let Some((are_key, are)) = read(ResType::ARE) else {
        return app.log.error(format!("{area}.are: not found or not readable"));
    };
    let git = read(ResType::GIT);
    let mut gather = mg_preview::files::Gatherer::new(&game.resman);
    gather.area(&game, &are, None, git.as_ref().map(|(_, s)| s));
    let own = [Some(are_key), git.map(|(k, _)| k)];
    let out = own
        .into_iter()
        .flatten()
        .map(|key| ExportFile {
            name: key.to_string(),
            origin: "the module".into(),
            what: Exported::Resource(key),
        })
        .collect();
    export_gathered(app, format!("area {area}"), out, gather);
}

/// What an Export Files writes, after its own files (`out`: a blueprint
/// and its row, an area's ARE and GIT): the files `gather` found, the
/// game's own left out unless every one is the game's, into a folder the
/// user chooses; asked about first where the folder has some of them.
fn export_gathered(
    app: &mut Moonglow,
    what: String,
    mut out: Vec<ExportFile>,
    gather: mg_preview::files::Gatherer<'_>,
) {
    let missing = gather.missing().to_vec();
    let files = gather.into_files();
    if files.is_empty() {
        return app.log.warn(format!("{what}: no model found to export"));
    }
    let stock = files.iter().filter(|f| f.stock).count();
    let all = stock == files.len();
    let Some(dir) = app.dialogs.pick_folder("Export its files into", app.export_dir.as_deref())
    else {
        return;
    };
    out.extend(files.into_iter().filter(|f| all || !f.stock).map(|f| ExportFile {
        name: f.key.to_string(),
        origin: f.origin,
        what: Exported::Resource(f.key),
    }));
    let existing: Vec<String> =
        out.iter().filter(|f| dir.join(&f.name).exists()).map(|f| f.name.clone()).collect();
    let export = ModelExport {
        what,
        dir,
        files: out,
        existing,
        left_out: if all { 0 } else { stock },
        missing,
    };
    if export.existing.is_empty() {
        write_export(app, export, false);
    } else {
        app.model_export = Some(export);
    }
}

/// Writes an export's files: all of them, or (`replace` off) those the
/// folder did not have.
fn write_export(app: &mut Moonglow, export: ModelExport, replace: bool) {
    let listed: std::collections::HashSet<_> = export.existing.iter().collect();
    let dir = &export.dir;
    let mut written = Vec::new();
    for f in export.files {
        let existing = listed.contains(&f.name);
        if !replace && existing {
            continue;
        }
        let (path, data) = match f.what {
            Exported::Resource(key) => (key.path_in(dir), resource_data(app, &key)),
            Exported::Text(text) => (Ok(dir.join(&f.name)), Some(text.into_bytes())),
        };
        let Some(data) = data else { continue };
        if let Err(e) = path.and_then(|p| mg_module::write_export_file(&p, &data, existing)) {
            app.log.error(format!("{}: {e}", dir.join(&f.name).display()));
            if !existing && e.kind() == std::io::ErrorKind::AlreadyExists {
                continue;
            }
            return;
        }

        written.push(format!("{} ({})", f.name, f.origin));
    }
    let mut notes = String::new();
    if export.left_out > 0 {
        notes.push_str(&format!("; {} of the game's own left out", export.left_out));
    }
    if !replace && !export.existing.is_empty() {
        notes.push_str(&format!("; {} already there kept", export.existing.len()));
    }
    app.log.info(format!(
        "Exported {} files of {} to {}{notes}: {}",
        written.len(),
        export.what,
        dir.display(),
        written.join(", ")
    ));
    if !export.missing.is_empty() {
        app.log.warn(format!(
            "{} names what is found nowhere (the game draws it without them): {}",
            export.what,
            export.missing.join(", ")
        ));
    }
    app.export_dir = Some(dir.clone());
}

/// What Compile Models made, of the module's models or a hak's.
pub(crate) struct CompiledModels {
    /// Each model compiled, and its compiled bytes.
    pub made: Vec<(ResKey, Vec<u8>)>,
    /// Each left as text, and why.
    left: Vec<String>,
    /// How many notes the compiler made.
    notes: usize,
}

impl CompiledModels {
    /// Sorts Compile Models' results; `what` says whose they are ("the
    /// module", "the hak") in the log, where the compiler's notes go (three
    /// of each model's). `None`: nothing was kept as text.
    pub(crate) fn sort(
        log: &mut crate::Log,
        what: &str,
        results: Vec<mg_module::models::Compiled>,
    ) -> Option<CompiledModels> {
        let mut sorted = CompiledModels { made: Vec::new(), left: Vec::new(), notes: 0 };
        for c in results {
            match c.result {
                Ok((binary, said)) => {
                    sorted.notes += said.len();
                    for (line, note) in said.iter().take(3) {
                        let at = if *line > 0 { format!(" line {line}") } else { String::new() };
                        log.info(format!("{}{at}: {note}", c.model));
                    }
                    sorted.made.push((c.model, binary));
                }
                Err(why) => sorted.left.push(format!("{}: {why}", c.model)),
            }
        }
        if sorted.made.is_empty() && sorted.left.is_empty() {
            log.info(format!("Compile Models: {what} has no models kept as text"));
            return None;
        }
        Some(sorted)
    }

    /// Says in the log what was compiled and what was left as text (once
    /// the compiled models are in).
    pub(crate) fn say(&self, log: &mut crate::Log) {
        log.info(format!(
            "Compile Models: {} compiled ({} notes of the compiler's), {} left as text",
            self.made.len(),
            self.notes,
            self.left.len()
        ));
        const LISTED: usize = 12;
        for l in self.left.iter().take(LISTED) {
            log.warn(format!("Left as text: {l}"));
        }
        if self.left.len() > LISTED {
            log.warn(format!("…and {} more left as text", self.left.len() - LISTED));
        }
    }
}

/// Asks what to do with the files an Export Files would write over.
pub(crate) fn export_window(app: &mut Moonglow, ctx: &egui::Context) {
    let Some(export) = &app.model_export else { return };
    let Some(answer) = crate::widgets::folder_conflicts(
        ctx,
        &mut app.settings.files_there,
        &export.dir,
        export.files.len(),
        &export.existing,
    ) else {
        return;
    };
    let Some(export) = app.model_export.take() else { return };
    if answer != crate::widgets::Already::Cancel {
        write_export(app, export, answer == crate::widgets::Already::Replace);
    }
}

/// Whether the viewer can show a resource type.
pub(crate) fn previewable(t: ResType) -> bool {
    matches!(t, ResType::MDL | ResType::UTC | ResType::UTI | ResType::UTP | ResType::UTD)
}

/// A preview's models on the GPU, from the module first, then the game.
fn compose(app: &Moonglow, source: &Source, preview: &Preview) -> Result<Composed, String> {
    let vp = app.viewport.as_ref().ok_or("No GPU: the model viewer needs one.")?;
    app.game.as_ref().ok_or("No game data.")?;
    let own = own_resources(app, source);
    let load = |name: &str| -> Option<Arc<Model>> {
        let k = ResKey::parse(name, ResType::MDL)?;
        // (A layer's copy of a model: its own, the rest as the game has
        // them; a hak's being edited, all from it over the load order.)
        let data = match source {
            Source::Copy { key, .. } if *key == k => source.data(app, &k),
            _ => own
                .as_ref()
                .and_then(|rm| rm.get(&k).ok())
                .map(|d| d.into_owned())
                .or_else(|| resource_data(app, &k)),
        }?;
        Model::read(&data).ok().map(Arc::new)
    };
    Composed::new(&vp.gpu, preview, &load)
        .ok_or_else(|| format!("{source}: model {} not found or not readable", preview.base.model))
}

impl ModelView {
    /// Builds it again if the blueprint now looks different (its editor
    /// changed it), keeping the camera, and the animation where the new
    /// model has it.
    fn refresh(&mut self, app: &mut Moonglow, source: &Source, material_stamp: u64) {
        let revision = app.ws.as_ref().map(Workspace::revision);
        let model = source.is_model();
        let wearer = app.wearer();
        // (A model is shown as it is: read again when its bytes are
        // others, exported again from Blender into the module's folder or
        // the override. It never looked at them again.)
        let read = model_read(app, source);
        let load_changed = read.0 != self.read.0 || read.2 != self.read.2;
        let unchanged = match model {
            true => same_read(&read, &self.read),
            false => revision == self.revision && wearer == self.wearer && !load_changed,
        };
        if unchanged && material_stamp == self.material_stamp {
            return;
        }
        self.material_stamp = material_stamp;
        (self.revision, self.wearer, self.read) = (revision, wearer, read);
        // The editors' working copies, which the preview reads.
        if let Some(ws) = app.ws.as_mut() {
            let _ = ws.flush();
        }
        // Nothing to show now (an appearance with no model): why, in place
        // of the picture, rather than what it showed before.
        let mut preview = match preview_of(app, source) {
            Ok(p) => p,
            Err(e) => {
                self.model = Err(e);
                (self.composed, self.preview) = (None, None);
                self.composed_own.clear();
                (self.particles, self.dangly, self.swing) = (None, None, Swing::default());
                self.part_particles.clear();
                self.last_sim_time = None;
                self.content_gen = self.content_gen.wrapping_add(1);
                self.anims_cache = None;
                self.drawn = None;
                return;
            }
        };
        if material_stamp != 0 {
            app.previews.append_model(source, &mut preview);
        }
        let own_models = if model { Vec::new() } else { preview_models_own(app, &preview) };
        let same_models = same_composed_own(&own_models, &self.composed_own);
        let same_preview = self.preview.as_ref() == Some(&preview);
        // (A model's preview is its name, the same whatever its bytes.)
        if !model && !load_changed && same_models && same_preview {
            return;
        }
        let composed = compose(app, source, &preview);
        self.model = composed.as_ref().map(|c| c.base().clone()).map_err(Clone::clone);
        let composed = composed.ok();
        let animations = composed.as_ref().map(Composed::animations).unwrap_or_default();
        if self.animation.as_ref().is_some_and(|a| !animations.contains(a)) {
            self.animation = composed.as_ref().and_then(|c| c.idle.clone());
        }
        self.composed = composed;
        self.rest_box = None;
        self.preview = Some(preview);
        self.composed_own = own_models;
        self.supermodels = RefCell::new(HashMap::new());
        self.content_gen = self.content_gen.wrapping_add(1);
        self.anims_cache = None;
        self.drawn = None;
        self.last_sim_time = None;
        (self.particles, self.dangly, self.swing) = (None, None, Swing::default());
        self.part_particles.clear();
        self.chunk_models.clear();
        // (Another model, framed anew where the camera is where Frame put
        // it: a 2 m wagon changed to a 5 m table in its form was cut at
        // the sides of a tall Preview. Moved by hand, it stays; a model's
        // file read again keeps its camera, and a picture of another shape
        // is framed by its points as they are now, not by the fit kept.)
        if self.framed && !model && !same_preview {
            self.frame();
        }
        if model {
            self.fit = None;
        }
    }

    fn open(app: &Moonglow, source: &Source) -> ModelView {
        let preview = preview_of(app, source);
        let composed_own = if source.is_model() {
            Vec::new()
        } else {
            preview.as_ref().ok().map(|p| preview_models_own(app, p)).unwrap_or_default()
        };
        let composed = preview.clone().and_then(|p| compose(app, source, &p));
        let model = composed.as_ref().map(|c| c.base().clone()).map_err(Clone::clone);
        let animation = composed
            .as_ref()
            .ok()
            .and_then(|c| c.idle.clone().filter(|i| c.animations().contains(i)));
        let composed = composed.ok();
        // (An item of its own model: not armor or a cloak, shown worn.)
        let item = source.is_item();
        let lying = item
            && preview.as_ref().is_ok_and(|p| {
                p.idle.is_none()
                    && !p.base.model.contains("cloak")
                    && !worn_as_modeled(app, source, p)
            });
        // (A shield from its front, the side away from its bearer, as its
        // thumbnail shows it; a placeable from its front, −Y.)
        let shield = preview.as_ref().is_ok_and(|p| is_shield(app, source, p));
        let yaw = front_yaw(source.is_placeable()) + if shield { PI } else { 0.0 };
        // (The light turned with the view: a placeable seen from its
        // front is lit on it.)
        let lit_from = yaw - front_yaw(false);
        let pitch = 20f32.to_radians();
        let stand = if lying { stood_up(composed.as_ref(), yaw, pitch) } else { Mat4::IDENTITY };
        let mut view = ModelView {
            model,
            stand,
            supermodels: RefCell::new(HashMap::new()),
            animation,
            playing: true,
            model_lights: true,
            time: 0.0,
            // From the front, a little to the side.
            orbit: Orbit { target: Vec3::ZERO, yaw, pitch, distance: 5.0 },
            lit_from,
            targets: None,
            shown_in: None,
            renders: 0,
            gpu_renders: 0,
            followed: 0,
            last_frame: None,
            last_sim_time: None,
            particles: None,
            part_particles: HashMap::new(),
            dangly: None,
            swing: Swing::default(),
            chunk_models: HashMap::new(),
            composed,
            preview: preview.ok(),
            revision: app.ws.as_ref().map(Workspace::revision),
            material_stamp: 0,
            wearer: app.wearer(),
            read: model_read(app, source),
            composed_own,
            content_gen: 1,
            anims_cache: None,
            drawn: None,
            last_live: false,
            last_dangly_moving: false,
            last_timed: 0,
            last_game_pending: 0,
            last_textures_pending: 0,
            rest_box: None,
            aspect: 1.0,
            framed: false,
            fit: None,
            shown_at: None,
        };
        view.frame();
        view
    }

    /// How many nodes the model it shows has (none read: 0).
    pub fn nodes(&self) -> usize {
        self.model.as_ref().map_or(0, |m| m.model.nodes.len())
    }

    /// Whether what it shows is stood up for the viewer (an item modeled
    /// lying), not shown as it is.
    pub fn stood(&self) -> bool {
        self.stand != Mat4::IDENTITY
    }

    /// How many of its parts' emitters (an effect worn as a tail or wings,
    /// a held torch) have particles in the air.
    pub fn parts_emitting(&self) -> usize {
        self.part_particles.values().filter(|p| p.live()).count()
    }

    /// How what it shows is stood for the viewer ([`ModelView::stood`]):
    /// an item modeled lying, its length up and its broad side to the
    /// viewer.
    pub fn stand(&self) -> Mat4 {
        self.stand
    }

    /// What it shows of a blueprint (none for a model).
    pub fn preview(&self) -> Option<&Preview> {
        self.preview.as_ref()
    }

    /// Fits the camera to the model as it stands in the animation it
    /// plays (a dragon at rest lies stretched out, wings spread, far out
    /// of the box around its pause). (The model is there exactly when the
    /// composed preview is: both come of one `compose`.)
    pub fn frame(&mut self) {
        let stood = self.reached();
        let Some((min, max)) = mg_render::box_of(stood.iter().copied()) else { return };
        let fit = Fit::of((min + max) * 0.5, &stood, self.orbit.pitch);
        self.orbit.target = fit.target;
        self.orbit.distance = fit.distance(self.aspect);
        self.fit = Some(fit);
        self.framed = true;
        self.drawn = None;
    }

    /// Framed anew for a picture of another shape, by what the last
    /// [`ModelView::frame`] kept (else framed from the start).
    fn refit(&mut self) {
        match &self.fit {
            Some(fit) => {
                (self.orbit.target, self.orbit.distance) = (fit.target, fit.distance(self.aspect));
                self.drawn = None;
            }
            None => self.frame(),
        }
    }

    fn camera(&self) -> Camera {
        self.orbit.camera()
    }

    /// The box around what it shows at rest, as it is stood
    /// ([`ModelView::rest_box`]).
    fn rest_box(&mut self) -> Option<(Vec3, Vec3)> {
        if self.rest_box.is_none() {
            let c = self.composed.as_ref()?;
            let (low, high) = c.bounds_in(None, 0.0);
            let stood = mg_render::box_corners(low, high).map(|p| self.stand.transform_point3(p));
            self.rest_box = mg_render::box_of(stood);
        }
        self.rest_box
    }
}

/// The viewer's background, gamma space.
const BACKGROUND: [f32; 3] = [0.16, 0.18, 0.21];

/// How dark the model's shadow is on the viewer's ground (an area's
/// Shadow Opacity, of 1): the lighting schemes' 0.35 reads faintly on
/// the viewer's dark background, so more.
const GROUND_SHADOW_OPACITY: f32 = 0.6;

/// What fitting a model's points in a view needs, made once from them
/// ([`Fit::of`]) and kept: where the camera looks (`target`) and, for a
/// picture of any shape, how far from it it stands ([`Fit::distance`]) to
/// show the points whole, a little room round them. The camera sees 20°
/// either way up and down, and across as much more or less as the picture
/// is wider or narrower: what it sees is fitted across and up apart, so
/// that a tall creature fills a tall view's height and a wide door a
/// narrow view's width.
///
/// Fitted for every yaw at the pitch the view is framed at (M5's W8, the
/// owner's rulings "preview turn: a" and "fit: b"): a turn about the up
/// axis never carries a framed model out of the picture and its size holds
/// while it turns. A tilt is not fitted: tilted steeply, a long model in a
/// wide picture can reach past its edges (fitting every pitch too made a
/// creature in the tall Preview about a quarter smaller). Each point is
/// the ring it sweeps about the target's up line (its distance from that
/// line and its height); the distance a ring's point needs, at each yaw,
/// is the larger of two sums of terms linear in those two: convex in them,
/// so the rings at the corners of the hull of those pairs alone are
/// fitted. What the picture's shape changes (the across fit) is kept as a
/// line for each ring's point; the up fit is the same for every shape.
#[derive(Clone, Debug)]
pub(crate) struct Fit {
    pub(crate) target: Vec3,
    /// The distance the up and down fit needs (and in front of the
    /// nearest point), whatever the picture's shape.
    up: f32,
    /// For each ring's point, how far toward the camera it is and how far
    /// across (with the room): it needs `toward + across / tan` of the
    /// picture's across angle.
    across: Vec<(f32, f32)>,
}

impl Fit {
    /// The room round the model.
    const ROOM: f32 = 1.08;
    /// Points round each ring (5° apart: a ring's chord falls short of its
    /// arc by under 0.4% of its radius, well within the room).
    const RING: usize = 72;

    /// The fit of `points` about `target`, seen from `pitch` (radians up
    /// from the ground).
    pub(crate) fn of(target: Vec3, points: &[Vec3], pitch: f32) -> Fit {
        let up_tan = 20f32.to_radians().tan();
        let (sp, cp) = pitch.sin_cos();
        let rings = hull_of(points.iter().map(|p| {
            let rel = *p - target;
            (rel.truncate().length(), rel.z)
        }));
        let (mut up, mut across) = (0.1f32, Vec::with_capacity(rings.len() * Self::RING));
        for (out, height) in rings {
            for k in 0..Self::RING {
                // (The ring's point at `beta` from the camera's side of the
                // up line: across, `out * sin`; toward the camera and up
                // the picture as the pitch turns it.)
                let (sin, cos) = (k as f32 * std::f32::consts::TAU / Self::RING as f32).sin_cos();
                let (ahead, x) = (out * cos, out * sin);
                let toward = ahead * cp + height * sp;
                let y = height * cp - ahead * sp;
                up = up.max(toward + y.abs() * Self::ROOM / up_tan).max(toward + 0.1);
                across.push((toward, x.abs() * Self::ROOM));
            }
        }
        Fit { target, up, across }
    }

    /// How far from the target the camera stands for a picture `aspect`
    /// wide to its height.
    pub(crate) fn distance(&self, aspect: f32) -> f32 {
        let across_tan = 20f32.to_radians().tan() * aspect.max(0.05);
        self.across.iter().map(|(toward, x)| toward + x / across_tan).fold(self.up, f32::max)
    }
}

/// The corners of the convex hull of `points` (all of them where fewer
/// than three, or in a line).
fn hull_of(points: impl Iterator<Item = (f32, f32)>) -> Vec<(f32, f32)> {
    let mut p: Vec<(f32, f32)> = points.collect();
    p.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    p.dedup();
    if p.len() < 3 {
        return p;
    }
    let cross = |o: (f32, f32), a: (f32, f32), b: (f32, f32)| {
        (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
    };
    let mut hull: Vec<(f32, f32)> = Vec::with_capacity(p.len() + 1);
    for pass in [false, true] {
        let start = hull.len();
        let order: Box<dyn Iterator<Item = &(f32, f32)>> =
            if pass { Box::new(p.iter().rev()) } else { Box::new(p.iter()) };
        for &q in order {
            while hull.len() >= start + 2
                && cross(hull[hull.len() - 2], hull[hull.len() - 1], q) <= 0.0
            {
                hull.pop();
            }
            hull.push(q);
        }
        hull.pop();
    }
    if hull.is_empty() { p } else { hull }
}

/// The ground the model viewer's model casts its shadow on (the Shadow
/// switch): a square, unlit, of the viewer's background color, so that it
/// is unseen but for the shadow on it; facing up alone (seen from below,
/// the model shows whole). A 2 m square about the origin, at height 0.
fn ground_model() -> Model {
    use mg_mdl::{Mesh, Node, NodeKind};
    let mesh = Mesh::square(2.0, 0.0, BACKGROUND);
    let mut root = Node::new("mg_ground", NodeKind::Dummy);
    root.children = vec![1];
    let mut m = Node::new("ground", NodeKind::Mesh(Box::new(mesh)));
    m.parent = Some(0);
    Model {
        name: "mg_ground".into(),
        animation_scale: 1.0,
        nodes: vec![root, m],
        ..Default::default()
    }
}

/// The ground under a model whose box at rest (as it is stood) is `box_`:
/// at the box's foot, or at the origin's height where the box is above it
/// (a model hung or floating casts down to where it stands), a centimeter
/// below so that a flat base on it doesn't meet it, wide enough for the
/// shadow of the viewer's sun (high in the north-east, behind the camera
/// as the viewer opens: a shadow about as long as the model is tall), of `model` ([`ground_model`]).
fn ground(model: Arc<GpuModel>, (min, max): (Vec3, Vec3)) -> Instance {
    let size = max - min;
    let half = size.x.max(size.y).max(size.z) * 1.5 + 0.5;
    let middle = (min + max) * 0.5;
    let at = Vec3::new(middle.x, middle.y, min.z.min(0.0) - 0.01);
    Instance {
        unlit: true,
        receives_shadows: true,
        casts_shadows: false,
        ..Instance::new(model, Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(half)))
    }
}

/// How an item modeled lying (its length along the ground, +Y) is stood
/// on its end for a viewer at `yaw` and `pitch`, as its icon shows it: its
/// length up, and turned about it so that its broad side faces the viewer
/// (a sword its flat, not its edge). Of the quarter turns, the first unless
/// another shows half as much again of the base model's surface
/// ([`Composed::seen_area`]), as a picture's side is chosen.
fn stood_up(composed: Option<&Composed>, yaw: f32, pitch: f32) -> Mat4 {
    let up = Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let Some(c) = composed else { return up };
    let towards = Vec3::new(yaw.cos() * pitch.cos(), yaw.sin() * pitch.cos(), pitch.sin());
    let stood = |turn: f32| Mat4::from_rotation_z(turn) * up;
    let shows = |turn: f32| c.seen_area(stood(turn).inverse().transform_vector3(towards));
    let quarter = std::f32::consts::FRAC_PI_2;
    let turn = [quarter, -quarter, 2.0 * quarter]
        .into_iter()
        .fold((0.0, shows(0.0)), |best, turn| {
            let s = shows(turn);
            if s > best.1 * 1.1 + 1e-6 { (turn, s) } else { best }
        })
        .0;
    stood(turn)
}

fn load_super(
    app: &Moonglow,
    own: Option<&mg_resman::ResMan>,
    cache: &RefCell<HashMap<String, Option<Arc<Model>>>>,
    name: &str,
) -> Option<Arc<Model>> {
    let name = name.to_ascii_lowercase();
    if let Some(m) = cache.borrow().get(&name) {
        return m.clone();
    }
    let rm = own.or_else(|| app.game.as_deref().map(|g| &g.resman));
    let m = rm
        .and_then(|rm| rm.get_named(&name, ResType::MDL).ok())
        .and_then(|d| Model::read(&d).ok())
        .map(Arc::new);
    cache.borrow_mut().insert(name, m.clone());
    m
}

/// Where a model view is shown, which decides what goes with it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shown {
    /// The info line (the model's name, its nodes, meshes, parts and
    /// supermodel) over its header row; else its host says it (the
    /// Preview panel's tab bar, [`info`]) or has no room for it (a hak's
    /// or a tile's page).
    pub(crate) info: bool,
    /// Pop Out in its header's More: shown in a tab or window of its own.
    pub(crate) pop_out: bool,
    /// Its camera as a session left it (a tab opened again).
    pub(crate) restore: bool,
    /// Paused where it is first made (a tileset's Preview, M4's U20: a
    /// tile's water and emitters, and the game's programs that read the
    /// clock, asked for a frame every step; its Play animates it, and the
    /// choice is kept as long as the view is).
    pub(crate) paused: bool,
}

/// The viewer as a model's tab: the info line over its header.
pub(crate) fn ui(app: &mut Moonglow, ui: &mut egui::Ui, source: Source) {
    show(app, ui, source, Shown { info: true, pop_out: false, restore: true, paused: false });
}

/// The viewer in an editor's page (a hak's resource, a tile): no info
/// line (the page is narrower than a window), and Pop Out in its header's
/// More. Whether Pop Out was clicked.
pub(crate) fn embedded(app: &mut Moonglow, ui: &mut egui::Ui, source: Source) -> bool {
    show(app, ui, source, Shown { info: false, pop_out: true, restore: false, paused: false })
}

/// The viewer as `shown`, in the Preview panel. Whether Pop Out was
/// clicked.
pub(crate) fn panel(app: &mut Moonglow, ui: &mut egui::Ui, source: Source, shown: Shown) -> bool {
    show(app, ui, source, shown)
}

/// The name of a model view's header row (the kit's `EditorHeader`, the
/// Creature board's Preview panel's `.panel-bar`), as a screen reader and
/// the tests find it.
pub const MODEL_HEADER: &str = "Model header";

/// The info line of `source`'s view as last drawn: its model's name, its
/// nodes and meshes, the blueprint's parts and the supermodel (the
/// Creature board's "c_aribeth: 27 nodes, 18 meshes, supermodel a_fa");
/// `None` where it has no view or no model.
#[doc(hidden)]
impl ModelView {
    /// The pass it was last drawn in (for the tests: a view really drawn).
    pub fn drawn_in(&self) -> Option<u64> {
        self.shown_in
    }

    /// How many pictures it has drawn (at most one a pass).
    pub fn renders(&self) -> u64 {
        self.renders
    }

    /// How many GPU renders executed (cache misses only).
    pub fn gpu_renders(&self) -> u64 {
        self.gpu_renders
    }

    /// The samples a pixel its picture is drawn with (Options › Area ›
    /// Anti-aliasing), where it has targets.
    pub fn picture_samples(&self) -> Option<u32> {
        self.targets.as_ref().map(|(t, _)| t.samples)
    }

    /// Its picture drawn anew at the next frame, though nothing it is
    /// drawn from changed (the textures read again at another size).
    pub(crate) fn redraw_picture(&mut self) {
        self.drawn = None;
    }

    /// How many times a second place in a pass showed its picture.
    pub fn followed(&self) -> u64 {
        self.followed
    }

    /// Where its picture was last drawn in the window.
    pub fn shown_at(&self) -> Option<egui::Rect> {
        self.shown_at
    }

    /// The points what it shows reaches as it stands now, as it is stood
    /// (its meshes' boxes' corners, a skinned mesh's vertices): what Frame
    /// fits in the picture (none without a composed preview).
    pub fn reached(&self) -> Vec<Vec3> {
        let Some(c) = &self.composed else { return Vec::new() };
        let reached = c.reached_in(self.animation.as_deref(), self.time);
        reached.iter().map(|p| self.stand.transform_point3(*p)).collect()
    }
}

pub(crate) fn info(app: &Moonglow, source: &Source) -> Option<String> {
    let view = app.model_views.get(source)?;
    let model = view.model.as_ref().ok()?;
    let mut line = info_line(model, view.composed.as_ref());
    if view.material_stamp != 0 {
        app.previews.model_note(source, &mut line);
    }
    Some(line)
}

fn info_line(model: &GpuModel, composed: Option<&Composed>) -> String {
    let m = &model.model;
    let mut line = format!("{}: {} nodes, {} meshes", m.name, m.nodes.len(), model.meshes.len());
    if let Some(c) = composed.filter(|c| c.part_count() > 0) {
        line.push_str(&format!(" + {} parts", c.part_count()));
    }
    if let Some(s) = &m.supermodel {
        line.push_str(&format!(", supermodel {s}"));
    }
    line
}

/// What a view shown a second time in a pass says over the picture it
/// shares with the first (the owner's ruling 19, "one shared preview").
pub const SHOWN_ELSEWHERE: &str = "The same picture as the other preview of this model.";

/// The name of that shared picture, for a screen reader and the tests.
pub const SHARED_PICTURE: &str = "Preview shared with the other";

/// The width of the header's Animation box (the Creature board's 104).
const ANIMATION_BOX: f32 = 104.0;

fn show(app: &mut Moonglow, ui: &mut egui::Ui, source: Source, shown: Shown) -> bool {
    let key = source.clone();
    if !app.model_views.contains_key(&key) {
        // The editors' working copies, which the preview reads.
        if let Some(ws) = app.ws.as_mut() {
            let _ = ws.flush();
        }
        let mut view = ModelView::open(app, &source);
        if shown.paused {
            view.playing = false;
        }
        // (Its camera as a session left it, a tab opened again.)
        if shown.restore
            && let Some((orbit, _)) = app.open_tabs.take_view(&source.tab()).and_then(|v| v.orbit())
        {
            view.orbit = orbit;
            view.framed = false;
        }
        app.model_views.insert(key.clone(), view);
    }
    let mut view = app.model_views.remove(&key).expect("just inserted");
    // (Shown in another place in this pass already: the Preview panel's
    // blueprint and a floating window's own, a tile's view and its model's
    // tab, a model open read-only and its model's tab. A view has one
    // camera and one set of targets: drawn here too, they were made twice
    // a frame at two sizes, and both pictures showed the last. The second
    // place shows the picture the first drew, fitted, its drag and wheel
    // turning the one camera: the owner's ruling 19, "one shared preview".)
    let pass = ui.ctx().cumulative_pass_nr_for(egui::ViewportId::ROOT);
    if view.shown_in == Some(pass) {
        follow(ui, &mut view, &source);
        app.model_views.insert(key, view);
        return false;
    }
    view.shown_in = Some(pass);
    let stamp = crate::preview_values::model(app, &source, ui.ctx());
    view.refresh(app, &source, stamp);
    let model = match &view.model {
        Ok(m) => m.clone(),
        Err(e) => {
            // (In a margin: the Preview panel's body has none.)
            let margin = egui::Margin { left: 8, right: 8, top: 6, bottom: 4 };
            egui::Frame::new().inner_margin(margin).show(ui, |ui| {
                ui.colored_label(ui.visuals().error_fg_color, e);
            });
            // (Shown: let go of as any other once unseen.)
            view.last_frame = Some(ui.input(|i| i.time));
            app.model_views.insert(key, view);
            return false;
        }
    };

    // Animations: the model's own, then its supermodels' (cached per content_gen).
    let (anims, options) = match &view.anims_cache {
        Some((anims, options)) => (anims.clone(), options.clone()),
        None => {
            let own = own_resources(app, &source);
            let anims = Arc::new(anim::animations_scaled(&model.model, &|n| {
                load_super(app, own.as_deref(), &view.supermodels, n)
            }));
            let options: Arc<Vec<Option<String>>> = Arc::new(
                std::iter::once(None)
                    .chain(anims.iter().map(|(name, ..)| Some(name.clone())))
                    .collect(),
            );
            view.anims_cache = Some((anims.clone(), options.clone()));
            (anims, options)
        }
    };
    if shown.info {
        let mut line = info_line(&model, view.composed.as_ref());
        if stamp != 0 {
            app.previews.model_note(&source, &mut line);
        }
        ui.add(egui::Label::new(egui::RichText::new(line).weak()).truncate());
    }
    // One header row over the view (the Creature board's): the animation
    // and how it plays at the left, how the view looks at the right; what
    // has no room goes into More, never onto a second row.
    let (pop_out, export) = {
        use crate::icons::editor as icon;
        use mg_uikit::header::{EditorHeader, Item, Joined};
        let animation = RefCell::new(view.animation.clone());
        let combo = |ui: &mut egui::Ui, label: bool| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            // (Its words painted, not a widget of their own: the box is
            // named Animation, and one node is.)
            if label {
                let color = mg_uikit::tokens(ui.ctx()).text_2;
                let font = egui::FontId::proportional(mg_uikit::metrics::BODY_SIZE);
                let galley = ui.painter().layout_no_wrap("Animation".into(), font, color);
                let size = egui::vec2(galley.size().x, mg_uikit::metrics::CONTROL_HEIGHT);
                let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                let at = egui::pos2(rect.left(), rect.center().y - galley.size().y / 2.0);
                ui.painter().galley(at, galley, color);
            }
            let mut now = animation.borrow().clone();
            let current = now.clone().unwrap_or_else(|| "(rest pose)".into());
            let r = crate::widgets::dropdown(("anim", &key))
                .selected_text(current)
                .width(ANIMATION_BOX)
                .show(ui, &mut now, &options, |a| {
                    a.clone().unwrap_or_else(|| "(rest pose)".into())
                });
            ui.ctx().accesskit_node_builder(r.id, |node| node.set_label("Animation"));
            *animation.borrow_mut() = now;
        };
        let label = {
            let font = egui::FontId::proportional(mg_uikit::metrics::BODY_SIZE);
            ui.painter().layout_no_wrap("Animation".into(), font, egui::Color32::WHITE).size().x
        };
        let full = (label + 6.0 + ANIMATION_BOX).ceil();
        // (What the blueprint names and the load order lacks.)
        let missing = view.composed.as_ref().map(|c| c.missing.as_slice()).unwrap_or(&[]);
        let (words, list) = if missing.is_empty() {
            (String::new(), String::new())
        } else {
            (format!("{} missing", missing.len()), missing.join("\n"))
        };
        let (words, list) = (&words, &list);
        let note = move |ui: &mut egui::Ui| {
            ui.colored_label(ui.visuals().warn_fg_color, words.as_str())
                .on_hover_text(list.as_str());
        };
        let mut lights = view.model_lights;
        let mut shadow = app.settings.model_shadows();
        let mut shaders = app.game_shaders();
        let (shadow_was, shaders_were) = (shadow, shaders);
        let c = &combo;
        let mut h = EditorHeader::new(MODEL_HEADER).left(
            Item::custom("Animation", full, move |ui| c(ui, true))
                .compact(ANIMATION_BOX, move |ui| c(ui, false))
                .more(full, move |ui| {
                    ui.horizontal(|ui| c(ui, true));
                }),
        );
        let (play, play_name) = match view.playing {
            true => (icon::PAUSE, "Pause"),
            false => (icon::PLAY, "Play"),
        };
        let play_tip = match view.playing {
            true => "Pause the animation",
            false => "Play the animation",
        };
        h = h.left(Item::icon(play, play_name).tip(play_tip));
        h = h.left(Item::icon(icon::FRAME, "Frame").tip("Fit the model in the view"));
        let missing_width = (!missing.is_empty()).then(|| {
            let font = egui::FontId::proportional(mg_uikit::metrics::BODY_SIZE);
            let w = ui.painter().layout_no_wrap(words.clone(), font, egui::Color32::WHITE).size().x;
            w.ceil() + 2.0
        });
        if let Some(width) = missing_width {
            h = h.right(Item::custom("Missing", width, note).more(width, note));
        }
        // (Not of an overridden copy: the files it would gather are those
        // the game reads, not the copy's layer's. Its Save As… is there.)
        let copy = matches!(source, Source::Copy { .. } | Source::Hak { .. });
        // (Not of a hak's own model, which no tab shows.)
        let pop = shown.pop_out
            && (!matches!(source, Source::Hak { .. }) || own_resources(app, &source).is_none());
        // Where the row is short, what the view looks like goes into More
        // first, Export Files… then the switches, and the animation and how
        // it plays stay on the row (the coordinator's ruling at U11's
        // review): the kit yields the left group first.
        let into_more = {
            use mg_uikit::header::{HEADER_GAP, HEADER_PADDING, JOIN_SEAM};
            use mg_uikit::metrics::ICON_BUTTON;
            let room = ui.available_width() - 2.0 * HEADER_PADDING;
            let left = ANIMATION_BOX + 2.0 * ICON_BUTTON + 2.0 * HEADER_GAP;
            let look = 3.0 * ICON_BUTTON + 2.0 * JOIN_SEAM;
            let more = ICON_BUTTON + HEADER_GAP;
            let missing = missing_width.map_or(0.0, |w| w + HEADER_GAP);
            let export = if copy { 0.0 } else { ICON_BUTTON + HEADER_GAP };
            let need = |export: f32, look: f32, more: f32| {
                left + HEADER_GAP + missing + look + export + more
            };
            let all = need(export, look, if pop { more } else { 0.0 });
            let without_export = need(0.0, look, more);
            match (all > room, without_export > room) {
                (false, _) => (false, false),
                (true, false) => (true, false),
                (true, true) => (true, true),
            }
        };
        let parts = vec![
            Joined::toggle(icon::LIGHTS, "Lights", &mut lights)
                .tip("Light the model with its own light nodes"),
            Joined::toggle(crate::icons::SHADOWS, "Shadow", &mut shadow)
                .tip("Cast the sun's shadow on an unseen ground under the model"),
            Joined::toggle(crate::icons::SHADERS, "Shaders", &mut shaders)
                .tip("Draw with the game's own shaders, or with Moonglow's own when off"),
        ];
        let look = Item::joined("Look", parts);
        h = h.right(if into_more.1 { look.in_more() } else { look });
        if !copy {
            let tip = "Export this view's models, textures, and materials to a folder";
            let export = Item::icon(icon::EXPORT, "Export Files…").tip(tip);
            h = h.right(if into_more.0 { export.in_more() } else { export });
        }
        if pop {
            let tip = "Open in a separate tab or window";
            h = h.right(Item::icon(icon::POP_OUT, "Pop Out").tip(tip).in_more());
        }
        let out = h.show(ui);
        let was = view.animation.clone();
        view.animation = animation.into_inner();
        if view.animation != was {
            view.time = 0.0;
            view.drawn = None;
            view.last_sim_time = Some(0.0);
        }
        if out.clicked(play_name) {
            view.playing = !view.playing;
        }
        if out.clicked("Frame") {
            view.frame();
        }
        view.model_lights = lights;
        if shadow != shadow_was {
            app.settings.model_shadows = Some(shadow);
        }
        if shaders != shaders_were {
            app.set_game_shaders(shaders);
        }
        (out.clicked("Pop Out"), !copy && out.clicked("Export Files…"))
    };
    if export {
        export_files(app, &source);
    }

    let shaders = app.game_shaders();
    let Some(vp) = app.viewport.as_mut() else {
        ui.label("No GPU.");
        view.last_frame = Some(ui.input(|i| i.time));
        app.model_views.insert(key, view);
        return false;
    };
    let size = ui.available_size().max(egui::vec2(32.0, 32.0));
    let ppp = ui.ctx().pixels_per_point();
    let (w, h) = ((size.x * ppp).round() as u32, (size.y * ppp).round() as u32);
    let (w, h) = (w.clamp(16, 8192), h.clamp(16, 8192));
    // (A picture of another shape: framed anew while the camera is where
    // Frame put it.)
    let aspect = w as f32 / h as f32;
    if (aspect - view.aspect).abs() > 0.01 {
        view.aspect = aspect;
        if view.framed {
            view.refit();
        }
    }

    // Animation time.
    let now = ui.input(|i| i.time);
    let dt = match (view.last_frame, view.playing) {
        // (At most a quarter of a second, as the area view's: frames stop
        // while the window has not the focus, and an hour away is no
        // step of an hour for the particles.)
        (Some(last), true) => ((now - last) as f32).min(0.25),
        _ => 0.0,
    };
    view.time = advanced(view.time, dt);
    view.last_frame = Some(now);
    let has_anim =
        view.animation.as_ref().is_some_and(|name| anims.iter().any(|(n, ..)| n == name));
    let moving = view.playing
        && (has_anim || view.last_live || view.last_dangly_moving || view.last_timed > 0);
    let pending = view.last_game_pending > 0 || view.last_textures_pending > 0;
    let from = ModelDrawn {
        size: (w, h),
        orbit: view.orbit,
        content_gen: view.content_gen,
        animation: view.animation.clone(),
        model_lights: view.model_lights,
        shadows: app.settings.model_shadows(),
        shaders,
        textures_read: vp.renderer.textures_read(),
        paused_anim_time: (has_anim && !view.playing).then_some(view.time.to_bits()),
    };
    let focused = crate::area_view::animates_now(ui, app.settings.animate_unfocused, true, false);
    let anim_since = view.drawn.as_ref().map(|(_, at, _)| view.time - at);
    let wall_since = view.drawn.as_ref().map(|(_, _, at)| now - at);
    let kept = view.targets.as_ref().is_some_and(|(t, _)| t.size == (w, h))
        && view.drawn.as_ref().is_some_and(|(was, _, _)| *was == from)
        && (!moving || anim_since.is_some_and(|s| (0.0..CLOCK_STEP).contains(&s)))
        && (!pending || wall_since.is_some_and(|s| (0.0..f64::from(CLOCK_STEP)).contains(&s)));
    if kept {
        if (moving && focused) || pending {
            ui.ctx().request_repaint_after(std::time::Duration::from_secs_f32(CLOCK_STEP));
        }
    } else {
        let render_dt = view
            .last_sim_time
            .filter(|&last| view.time >= last)
            .map_or(dt, |last| (view.time - last).clamp(0.0, 0.25));
        let own = match &source {
            Source::Hak { hak, .. } => {
                app.haks.iter().find(|d| d.id == *hak).and_then(|d| d.resources.clone())
            }
            _ => None,
        };
        // (At the scale the chain of supermodels plays it at.)
        let playing: Option<(&mg_mdl::Animation, f32)> = view.animation.as_ref().and_then(|name| {
            let (_, owner, scale) = anims.iter().find(|(n, ..)| n == name)?;
            Some((owner.animation(name)?, *scale))
        });
        let pose = playing.map(|(a, s)| Arc::new(anim::pose_scaled(&model.model, a, view.time, s)));
        let playing = playing.map(|(a, _)| a);
        let lights = if view.model_lights {
            let p = pose.as_deref().unwrap_or(&model.rest);
            anim::lights(&model.model, playing, view.time, p, Mat4::IDENTITY, &|_| None)
        } else {
            Vec::new()
        };
        // Particles run whenever the view plays. (Where the base is drawn:
        // stood up, an item made lying.)
        let camera = view.camera();
        let base_at = if view.composed.is_some() { view.stand } else { Mat4::IDENTITY };
        let particles = view.particles.get_or_insert_with(|| Particles::new(&model.model));
        let current_pose: &[Mat4] = pose.as_deref().map_or(&model.rest, Vec::as_slice);
        particles.update(&model.model, playing, view.time, render_dt, current_pose, base_at);
        let mut batches = particles.batches(
            &model.model,
            playing,
            view.time,
            current_pose,
            base_at,
            camera.view(),
        );
        // Animated alpha, self-illumination and vertices; dangly meshes.
        // (Guarded, as building the model is: custom content's animated meshes
        // hold surprises, and the model is then shown at rest.)
        let mut state = playing
            .and_then(|a| {
                let name = &model.model.name;
                mg_render::guard::guarded(name, || anim::mesh_state(&model, a, view.time))
            })
            .unwrap_or_else(|| MeshState::new(&model));
        let dangly = view.dangly.get_or_insert_with(|| Dangly::new(&model));
        dangly.update(render_dt, current_pose, Mat4::IDENTITY, Vec3::ZERO);
        dangly.apply(&mut state, current_pose, Mat4::IDENTITY);
        // Chunk emitters' models.
        let mut chunks = particles.chunks(&model.model, playing, view.time, current_pose, base_at);
        let mut live = particles.live();
        // The parts' emitters (an effect worn as a tail or wings, a held
        // torch's flame), each its own simulation, where the part hangs as
        // drawn below. (The base's are the viewer's own above.)
        if let Some(c) = &view.composed {
            let name = &model.model.name;
            let asked = view.animation.as_deref();
            let emitting = mg_render::guard::guarded(name, || c.emitting(asked, view.time));
            for e in emitting.unwrap_or_default().into_iter().filter(|e| e.source > 0) {
                let (m, keys, pose) = (e.model, e.animation, &e.pose);
                let (at, t) = (view.stand * e.transform, e.held_at.unwrap_or(view.time));
                let sim = view.part_particles.entry(e.source).or_insert_with(|| Particles::new(m));
                sim.update(m, keys, t, render_dt, pose, at);
                batches.extend(sim.batches(m, keys, t, pose, at, camera.view()));
                chunks.extend(sim.chunks(m, keys, t, pose, at));
                live |= sim.live();
            }
        }
        let mut chunk_instances = Vec::new();
        for c in chunks {
            let gm = view
                .chunk_models
                .entry(c.model.clone())
                .or_insert_with(|| {
                    let rm = own.as_deref().or_else(|| app.game.as_deref().map(|g| &g.resman));
                    let m = rm
                        .and_then(|rm| rm.get_named(&c.model, ResType::MDL).ok())
                        .and_then(|d| Model::read(&d).ok())?;
                    // (One that breaks what builds it is left out.)
                    let name = c.model.clone();
                    let gpu = &vp.gpu;
                    mg_render::guard::guarded(&name, || Arc::new(GpuModel::new(gpu, Arc::new(m))))
                })
                .clone();
            if let Some(gm) = gm {
                chunk_instances.push(Instance::new(gm, c.transform));
            }
        }
        // (The parts' dangly meshes swing as the base stands, where it is
        // stood. The base's are the viewer's own above.)
        let asked = view.animation.clone();
        let asked = asked.as_deref();
        let posed = view.composed.as_ref().map(|c| {
            let pose = c.sample(asked, view.time);
            c.swing(&mut view.swing, &pose, render_dt, Vec3::ZERO);
            pose
        });
        let dangly_moving = dangly.moving() || view.swing.swung();
        let has_emitters =
            !particles.is_empty() || view.part_particles.values().any(|p| !p.is_empty());
        // Keep drawing while something moves (an animation, live particles or
        // dangly meshes), a step at a time as the area view's animations step,
        // not a frame every frame (144 a second here).
        // (Behind another program's window, the picture kept as it is.)
        if (pose.is_some() || live || dangly_moving) && view.playing && focused {
            ui.ctx().request_repaint_after(std::time::Duration::from_secs_f32(CLOCK_STEP));
        }

        // (Where the ground under it is, with the Shadow switch on.)
        let shadow = app.settings.model_shadows().then(|| view.rest_box()).flatten();
        // Render into our own texture, shown as an image.
        vp.size_targets(&mut view.targets, w, h);
        let (targets, _) = view.targets.as_ref().expect("made above");
        // The base (with the viewer's animated meshes and dangly state), then
        // what hangs from it.
        let mut instances = match (&view.composed, &posed) {
            (Some(c), Some(pose)) => {
                c.instances_swung(pose, &view.swing, asked, view.time, view.stand)
            }
            _ => vec![Instance::new(model.clone(), Mat4::IDENTITY)],
        };
        if let Some(base) = instances.first_mut() {
            base.pose = pose;
            base.state = Some(Arc::new(state));
        }
        instances.extend(chunk_instances);
        let mut lights = lights;
        if let Some(c) = &view.composed {
            // (The base's light nodes are the viewer's own above, as Lights
            // has them; its parts' as they stand, with them.)
            lights.extend(c.row_lights(Mat4::IDENTITY));
            if view.model_lights {
                lights.extend(c.part_point_lights(view.stand));
            }
        }
        // (The ground that takes its shadow, with the Shadow switch on.)
        if let Some(rest) = shadow {
            let model = vp
                .ground
                .get_or_insert_with(|| Arc::new(GpuModel::new(&vp.gpu, Arc::new(ground_model()))));
            instances.push(ground(model.clone(), rest));
        }
        let scene = Scene {
            instances,
            lights,
            particles: batches,
            area: AreaLight {
                direction: glam::Quat::from_rotation_z(view.lit_from)
                    * AreaLight::default().direction,
                ..AreaLight::default()
            },
            background: BACKGROUND,
            // (Laid as the area view lays the sun's, with no fog: the game's
            // shadow plane's fade up the screen as far as it goes.)
            shadows: shadow.map(|_| mg_render::SunShadows {
                opacity: GROUND_SHADOW_OPACITY,
                fade_limit: 10_000.0,
            }),
            // (The game's shaders' clock: wind sways while the view plays.)
            time: view.time,
            ..Default::default()
        };
        let resman = own.as_deref().or_else(|| app.game.as_deref().map(|g| &g.resman));
        let assets: &dyn mg_render::Assets = match resman {
            Some(rm) => rm,
            None => &mg_render::NoAssets,
        };
        // (Drawn again and again: the game's programs are made while it goes
        // on, Moonglow's own shader drawing until they are.)
        vp.renderer.game_background = true;
        // (Its ground's shadow is a shadow map's, whatever quality the area
        // view last drew its own with: the stencil volumes cast no skin's.)
        vp.renderer.shadow_volumes = false;
        vp.renderer.render_targets(&vp.gpu, assets, &scene, &camera, targets);
        vp.renderer.game_background = false;
        // A program of the game's that reads the clock moves what it draws:
        // drawn again as the area view's animations step, while the view plays;
        // and, while its pipelines are made, until they are.
        if (vp.renderer.drawn.timed > 0 && view.playing && focused)
            || vp.renderer.drawn.game_pending > 0
            || vp.renderer.drawn.textures_pending > 0
        {
            ui.ctx().request_repaint_after(std::time::Duration::from_secs_f32(CLOCK_STEP));
        }
        view.last_live = live || (render_dt == 0.0 && has_emitters);
        view.last_dangly_moving = dangly_moving;
        view.last_timed = vp.renderer.drawn.timed;
        view.last_game_pending = vp.renderer.drawn.game_pending;
        view.last_textures_pending = vp.renderer.drawn.textures_pending;
        view.last_sim_time = Some(view.time);
        view.drawn = Some((
            ModelDrawn { textures_read: vp.renderer.textures_read(), ..from },
            view.time,
            now,
        ));
        view.gpu_renders += 1;
    }
    let (_, id) = view.targets.as_ref().expect("made above");
    let response = ui.add(
        egui::Image::new(egui::load::SizedTexture::new(*id, size))
            .sense(egui::Sense::click_and_drag()),
    );
    view.renders += 1;
    view.shown_at = Some(response.rect);
    scale_bar(ui, response.rect, &view, &source);
    steer(ui, &mut view, &response);
    app.model_views.insert(key, view);
    pop_out
}

/// A second place's view of a source drawn already in this pass (the
/// owner's ruling 19, "one shared preview"): the picture the first drew,
/// fitted to the room (its shape the first's), under a line
/// that says so; its drag and wheel turn, move and zoom the one camera
/// (seen in both places from the next frame). Nothing is drawn again, no
/// target is made or sized, the camera is not framed for this shape.
fn follow(ui: &mut egui::Ui, view: &mut ModelView, source: &Source) {
    view.followed += 1;
    // (No picture to share, no model or no GPU: nothing said over an empty
    // room; the first place says why.)
    let Some((_, id)) = view.targets.as_ref().filter(|_| view.model.is_ok()) else { return };
    let id = *id;
    ui.weak(SHOWN_ELSEWHERE);
    let room = ui.available_rect_before_wrap();
    if room.width() < 8.0 || room.height() < 8.0 {
        return;
    }
    let aspect = view.aspect.max(0.01);
    let size = match room.width() / room.height() > aspect {
        true => egui::vec2(room.height() * aspect, room.height()),
        false => egui::vec2(room.width(), room.width() / aspect),
    };
    let shown = egui::Rect::from_center_size(room.center(), size);
    egui::Image::new(egui::load::SizedTexture::new(id, size)).paint_at(ui, shown);
    scale_bar(ui, shown, view, source);
    let response = ui.allocate_rect(room, egui::Sense::click_and_drag());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, SHARED_PICTURE));
    steer(ui, view, &response);
}

/// One meter at the camera target. If that would be too small to read or
/// too tall for the picture, choose a round length that fits instead.
fn scale_length(per_point: f32, room: f32) -> f32 {
    if (36.0..=room).contains(&per_point.recip()) {
        return 1.0;
    }
    let span = room.min(128.0) * per_point;
    let unit = 10.0_f32.powi(span.log10().floor() as i32);
    if span >= 5.0 * unit {
        5.0 * unit
    } else if span >= 2.0 * unit {
        2.0 * unit
    } else {
        unit
    }
}

/// Creature and placeable pictures fit the model to the view. Give them
/// a common reference at the depth of the camera target. Use the camera
/// that drew the picture, even if a drag has already moved the next one.
fn scale_bar(ui: &egui::Ui, rect: egui::Rect, view: &ModelView, source: &Source) {
    if !matches!(source.restype(), Some(ResType::UTC | ResType::UTP))
        || rect.width() < 100.0
        || rect.height() < 80.0
    {
        return;
    }
    let Some((drawn, ..)) = &view.drawn else { return };
    let per_point = drawn.orbit.camera().per_point(rect.height());
    if !per_point.is_finite() || per_point <= 0.0 {
        return;
    }
    let meters = scale_length(per_point, rect.height() - 40.0);
    let label = if meters >= 1.0 {
        format!("{meters:.0} m")
    } else if meters >= 0.01 {
        format!("{:.0} cm", meters * 100.0)
    } else {
        format!("{:.1} mm", meters * 1000.0)
    };
    let painter = ui.painter_at(rect);
    let t = mg_uikit::tokens(ui.ctx());
    let height = meters / per_point;
    let x = rect.left() + 16.0;
    let y = rect.center().y - 10.0;
    let (top, bottom) = (y - height * 0.5, y + height * 0.5);
    let tick = |y, w| [egui::pos2(x, y), egui::pos2(x + w, y)];
    for stroke in [egui::Stroke::new(3.5, t.overlay), egui::Stroke::new(1.5, t.text)] {
        painter.vline(x, top..=bottom, stroke);
        for line in [tick(top, 8.0), tick(y, 4.0), tick(bottom, 8.0)] {
            painter.line_segment(line, stroke);
        }
    }
    let font = egui::FontId::monospace(mg_uikit::metrics::SMALL_SIZE);
    let words = painter.layout_no_wrap(label, font, t.text);
    let at = egui::pos2(rect.left() + 10.0, bottom + 6.0);
    let badge = egui::Rect::from_min_size(at, words.size()).expand2(egui::vec2(4.0, 2.0));
    painter.rect_filled(badge, mg_uikit::metrics::RADIUS, t.overlay);
    painter.galley(at, words, t.text);
}

/// A view's camera turned by a drag, moved by a right or middle drag, and
/// zoomed by the wheel over `response` (its picture), as the area view's;
/// moved, a frame asked for (the picture was drawn this pass already, and
/// the second place's drag would show only at the next event).
fn steer(ui: &egui::Ui, view: &mut ModelView, response: &egui::Response) {
    let was = view.orbit;
    // Orbit, pan, zoom.
    let o = &mut view.orbit;
    if response.dragged_by(egui::PointerButton::Primary) {
        let d = response.drag_delta();
        o.yaw -= d.x * 0.01;
        o.pitch = (o.pitch + d.y * 0.01).clamp(-1.45, 1.45);
    }
    // (Across the screen and up it, by the pointer's points.)
    let pan = |o: &mut Orbit, d: egui::Vec2| {
        let cam = o.camera();
        let fwd = (cam.target - cam.eye).normalize();
        let right = fwd.cross(Vec3::Z).normalize_or_zero();
        let up = right.cross(fwd);
        o.target += (-right * d.x + up * d.y) * o.distance * 0.0015;
    };
    if response.dragged_by(egui::PointerButton::Secondary)
        || response.dragged_by(egui::PointerButton::Middle)
    {
        pan(o, response.drag_delta());
    }
    // The wheel as the area view's: Shift or Ctrl zooms finer, a pinch
    // zooms, a sideways scroll pans.
    let mut moved = response.dragged_by(egui::PointerButton::Secondary)
        || response.dragged_by(egui::PointerButton::Middle);
    if response.hovered() {
        let wheel = Wheel::read(ui);
        if wheel.zoom != 0.0 {
            o.distance = wheel.zoomed(o.distance, (0.05, 5000.0));
        }
        if wheel.sideways != 0.0 {
            pan(o, egui::vec2(wheel.sideways, 0.0));
        }
        moved |= wheel.zoom != 0.0 || wheel.sideways != 0.0;
    }
    // (Moved or zoomed by hand: kept where it is as the picture's shape
    // changes. Turned, it is still framed.)
    if moved {
        view.framed = false;
    }
    if view.orbit != was {
        ui.ctx().request_repaint();
    }
}

/// Pictures of blueprints, models, creatures' looks and tiles as they look
/// (the galleries, a hovered row's preview, a tile's variants). A view
/// asks for those it shows, every frame it shows them ([`Thumbnails::get`],
/// [`Thumbnails::show`]); those not made yet are made after the frame, a
/// few at a time ([`make_thumbnails`]), and those not asked for any more
/// are let go when there are many.
#[derive(Default)]
pub struct Thumbnails {
    retired: crate::jobs::Retired,
    /// The pictures made; those asked for this frame and not made (or made
    /// before the module last changed), in the order asked; the frames,
    /// counted (the kit's [`Pictures`](mg_uikit::pictures::Pictures)).
    pictures: mg_uikit::pictures::Pictures<Kept, Made>,
    /// The module's revision that the blueprints' looks were last found
    /// at: moved on in a frame only by a change that may change a look
    /// ([`Thumbnails::begin_frame`]).
    revision: Option<u64>,
    /// The module's revision in the frame before.
    seen: Option<u64>,
    /// Whose body armor is shown on in this frame (Options › General): an
    /// item blueprint's picture is on it.
    wearer: Wearer,
    /// The items pictured by their looks ([`Pictured::Item`]), on whose
    /// body, and for one of an armor's parts alone, its models' names
    /// ([`mg_preview::armor_part`]): those asked for and kept.
    items: HashMap<u64, (Struct, Wearer, Option<&'static [&'static str]>)>,
    /// The creatures pictured as they are in other appearances
    /// ([`Pictured::Creature`]): those asked for and kept.
    creatures: HashMap<u64, Box<CreaturePictures>>,
    next_creature: u64,
    creature_forms: Vec<CreatureForm>,
    /// The revision at which the editors' working copies were last written
    /// into the module for the blueprints' looks (once a revision: it
    /// writes every document the workspace has read).
    flushed: Option<u64>,
    /// What every picture is drawn into, before it is resolved into a
    /// texture of its own.
    pub(crate) targets: Option<Targets>,
    /// Reusable destination texture when a thumbnail returns `Waiting` or empty.
    scratch: Option<(wgpu::Texture, wgpu::TextureView)>,
    /// How many pictures have been drawn.
    pub drawn: u64,
    /// How many pictures out of sight are kept, if not [`THUMBNAILS_KEPT`].
    pub keep: Option<usize>,
    /// What reads pictures' models apart ([`make_thumbnail`]), made with
    /// the first it reads.
    reader: Option<PictureReader>,
    /// The pictures whose models are being read apart, and those read,
    /// waiting to be drawn (for their textures, read apart too).
    loading: HashMap<Kept, Loading>,
    ready: HashMap<Kept, Ready>,
    /// The models of pictures drawn this frame, let go of after it on a
    /// thread of their own (a creature's, dropped on the window's, took
    /// 5 to 9 ms: most of a picture's frame).
    drawn_models: Vec<Ready>,
    /// How much the renderer was still reading and making apart as the
    /// pictures of this frame began to be made
    /// ([`mg_render::Renderer::take_finished`]).
    in_flight: usize,
    /// Bumped as pictures are let go of: what was being read before is
    /// dropped as it comes.
    era: u64,
    /// The module's models as they were at a revision, which pictures read
    /// apart are read from.
    #[allow(clippy::type_complexity)]
    module_models: Option<(Option<u64>, Arc<HashMap<ResKey, Arc<[u8]>>>)>,
}

/// The inputs shared by all rows of the creature gallery and the
/// appearance dropdown. Only the row itself varies from picture to picture.
#[derive(PartialEq)]
struct CreaturePictures {
    look: mg_preview::DressedLook,
    overrides: Struct,
}

/// Avoid resolving the same equipment each frame. An edit to the equipped
/// item alone advances the workspace revision too.
struct CreatureForm {
    key: ResKey,
    path: GffPath,
    stamp: (u64, u64, u64),
    rows: CreatureRows,
}

/// An existing part-based appearance can lack all its body fields. A
/// click on the current row does nothing, so only that tile must show
/// the missing parts. Keep this exception out of every other tile's key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CreatureRows {
    id: u64,
    pub(crate) missing_body: Option<u16>,
}

impl CreatureRows {
    pub(crate) fn picture(self, row: u16) -> Pictured {
        Pictured::Creature { id: self.id, row, missing_body: self.missing_body == Some(row) }
    }
}

/// What a picture is kept by: what it is of, and whose body wears it (an
/// item blueprint's; the default's for all else): each body's pictures are
/// kept apart, so choosing one again shows those made before at once.
type Kept = (Pictured, Wearer);

/// A picture made.
struct Made {
    /// Its texture, and egui's name for it; `None`: nothing to draw.
    picture: Option<(wgpu::Texture, egui::TextureId)>,
    /// A blueprint's look when its picture was drawn, and the module's
    /// revision it was last found to look so at: after an edit, the
    /// picture is kept if the blueprint still looks the same.
    look: Option<Preview>,
    revision: Option<u64>,
    /// A blueprint with nothing to draw because its appearance has no
    /// model ([`mg_rules::appearance`]): the palette's Gallery marks it.
    no_model: bool,
}

/// The body and palette shared by a creature's part pictures. No
/// equipment, other parts or transformations can cover the part on show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Body {
    appearance: u16,
    gender: u8,
    phenotype: u32,
    colors: [u8; 4],
}

impl Body {
    pub(crate) fn of(utc: &Struct) -> Self {
        let number = |field| utc.integer(field).unwrap_or(0).max(0);
        Self {
            appearance: mg_rules::items::part_number(utc, "Appearance_Type")
                .unwrap_or(0)
                .try_into()
                .unwrap_or(u16::MAX),
            gender: number("Gender").try_into().unwrap_or(u8::MAX),
            phenotype: number("Phenotype").try_into().unwrap_or(u32::MAX),
            colors: ["Color_Skin", "Color_Hair", "Color_Tattoo1", "Color_Tattoo2"]
                .map(|field| number(field).min(255) as u8),
        }
    }

    fn with_part(self, field: &str, number: u16) -> Option<mg_preview::DressedLook> {
        let mut look = mg_preview::DressedLook {
            appearance: self.appearance,
            gender: self.gender,
            phenotype: self.phenotype,
            colors: self.colors,
            ..Default::default()
        };
        if field == "Appearance_Head" {
            look.head = number;
        } else {
            let i = mg_rules::models::BODY_PARTS.iter().position(|&(_, f, _)| f == field)?;
            look.body_parts[i] = number;
        }
        Some(look)
    }
}

/// What a thumbnail is of: a blueprint or a model, or a creature's look
/// (an appearance with a plain body, for choosing among appearances).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Pictured {
    Resource(ResKey),
    Look(mg_preview::CreatureLook),
    /// A tile's model lying at this many quarter turns, as it would in
    /// an area (a tile's variants, which differ by their turn too).
    Tile(ResKey, u8),
    /// A tileset's group (its index): its tiles' models, each in its place,
    /// as the group is placed (a feature, a building).
    Group(mg_core::ResRef, u32),
    /// An item as its fields make it look (with another model or part, for
    /// choosing among them), by those fields: [`Thumbnails::item`].
    Item(u64),
    /// A creature as its fields make it look (its head, colors, what it
    /// wears), by those fields ([`Thumbnails::creature`]), in another
    /// appearance (an appearance.2da row), for choosing among them.
    Creature {
        id: u64,
        row: u16,
        missing_body: bool,
    },
    /// One bare part, by its GFF field and full EE model number.
    BodyPart(Body, &'static str, u16),
    /// A placeable's model (a placeables.2da row's `ModelName`, of the
    /// Appearance Gallery or a hovered row): pictured from its front, −Y
    /// ([`front_yaw`]), which a model alone is not.
    Placeable(ResKey),
    /// A skybox's model (a skyboxes.2da row's `DAY` or `NIGHT`, of Select
    /// Sky Box): seen from inside, toward the horizon, as an area's view
    /// draws it around its camera ([`draw_sky`]).
    Sky(ResKey),
}

impl Pictured {
    /// Whether an edit of the module may change the picture: a
    /// blueprint's (a model's is its own, whatever the module's
    /// blueprints say).
    fn follows_the_module(self) -> bool {
        matches!(self, Pictured::Resource(k) if k.restype != ResType::MDL)
    }
}

impl Thumbnails {
    /// What `key`'s picture is kept by in this frame: of an item blueprint,
    /// the body armor is shown on.
    fn kept_as(&self, key: Pictured) -> Kept {
        let item = matches!(key, Pictured::Resource(k) if k.restype == ResType::UTI);
        (key, if item { self.wearer } else { Wearer::default() })
    }

    /// `key`'s picture, as this frame shows it (of an item blueprint, the
    /// one of the body armor is shown on): `None` not made yet,
    /// `Some(None)` made with nothing to draw. Looked up, where the
    /// galleries made a map of every picture each frame.
    pub(crate) fn made(&self, key: Pictured) -> Option<Option<egui::TextureId>> {
        self.pictures.get(&self.kept_as(key)).map(Made::id)
    }

    /// A new frame, the module as `ws` has it, armor shown on `wearer`'s
    /// body. A change to the module that touched only what no picture
    /// is made from (an area's objects, its properties, scripts and
    /// conversations) leaves the pictures as they are: each shown was
    /// looked at again after every change (a gallery in sight with an area
    /// edited each frame, 2.5 ms a frame).
    pub(crate) fn begin_frame(&mut self, ws: Option<&mg_edit::Workspace>, wearer: Wearer) {
        self.pictures.begin_frame();
        let now = ws.map(mg_edit::Workspace::revision);
        if now != self.seen {
            let lookless = |t: ResType| {
                matches!(
                    t,
                    ResType::GIT
                        | ResType::ARE
                        | ResType::GIC
                        | ResType::NSS
                        | ResType::NCS
                        | ResType::DLG
                        | ResType::JRL
                        | ResType::FAC
                )
            };
            let looks_kept = match (ws, self.seen) {
                (Some(ws), Some(seen)) => ws
                    .touched_since(seen)
                    .is_some_and(|t| t.iter().all(|t| lookless(t.key.restype))),
                _ => false,
            };
            if !looks_kept {
                self.revision = now;
            }
            self.seen = now;
        }
        self.wearer = wearer;
    }

    /// What pictures `item` (an item's fields: as it would be with another
    /// model or part), on `wearer`'s body (armor and cloaks).
    pub(crate) fn item(&mut self, item: &Struct, wearer: Wearer) -> Pictured {
        self.item_part(item, wearer, None)
    }

    /// What pictures one of armor `item`'s parts alone (`pieces`, its
    /// models' names: [`mg_preview::armor_part`]), on `wearer`'s body;
    /// with no `pieces`, the whole item ([`Thumbnails::item`]).
    pub(crate) fn item_part(
        &mut self,
        item: &Struct,
        wearer: Wearer,
        pieces: Option<&'static [&'static str]>,
    ) -> Pictured {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        // (Its fields as written out: a struct has no hash of its own.)
        format!("{item:?}").hash(&mut h);
        wearer.hash(&mut h);
        pieces.hash(&mut h);
        let id = h.finish();
        self.items.entry(id).or_insert_with(|| (item.clone(), wearer, pieces));
        Pictured::Item(id)
    }

    /// The creature at `path` as it would look in each appearance, for
    /// [`Pictured::Creature`]. Both callers have opened its document.
    pub(crate) fn creature(
        app: &mut Moonglow,
        key: ResKey,
        path: &GffPath,
    ) -> Option<CreatureRows> {
        let ws = app.ws.as_ref()?;
        let game = app.game.as_deref()?;
        let stamp = (ws.identity(), ws.revision(), app.load_order);
        let t = &mut app.thumbnails;
        let here = |c: &CreatureForm| c.key == key && c.path == *path;
        if let Some(c) = t.creature_forms.iter().find(|c| here(c) && c.stamp == stamp)
            && t.creatures.contains_key(&c.rows.id)
        {
            return Some(c.rows);
        }
        let doc = ws.viewed_doc(&key).or_else(|| ws.loaded(&key))?;
        let utc = path.get(&doc.root)?;
        // Read a blueprint from its editor before the saved copy. Resolve
        // the worn items once, with the same wear checks as the Preview.
        let item = |r| {
            Some(Gff {
                root: crate::blueprint::item_blueprint(Some(ws), game, r)?,
                ..Gff::new(*b"UTI ")
            })
        };
        let mut look = mg_preview::DressedLook::from_utc_as_the_game(game, utc, &item);
        let mut missing_body = None;
        if crate::blueprint::needs_body(utc) {
            if let Some(row) = utc.integer("Appearance_Type")
                && game.table("appearance").is_ok_and(|a| crate::blueprint::part_based(&a, row))
            {
                missing_body = u16::try_from(row).ok();
            }
            // The parts a pick would add, including the head. Single-model
            // appearances ignore these.
            let plain = mg_preview::DressedLook::from(mg_preview::CreatureLook::new(0));
            look.head = plain.head;
            look.body_parts = plain.body_parts;
        }
        look.appearance = 0; // Each row supplies its own.
        let mut overrides = Struct::default();
        for name in ["TextureReplace", "AnimationReplace", "Material"] {
            if let Some(value) = utc.get(name) {
                overrides.set(name, value.clone());
            }
        }
        // Compare visual inputs once per revision, never per row. A pick
        // can change the portrait and challenge rating as well as the row.
        let pictures = CreaturePictures { look, overrides };
        let id = match t.creatures.iter().find(|(_, kept)| kept.as_ref() == &pictures) {
            Some((&id, _)) => id,
            None => {
                t.next_creature += 1;
                t.creatures.insert(t.next_creature, Box::new(pictures));
                t.next_creature
            }
        };
        t.creature_forms.retain(|c| !here(c));
        let rows = CreatureRows { id, missing_body };
        t.creature_forms.push(CreatureForm { key, path: path.clone(), stamp, rows });
        if t.creature_forms.len() > 4 {
            t.creature_forms.remove(0);
        }
        Some(rows)
    }

    /// The pictures a view shows this frame: kept while they are shown,
    /// and made if they aren't yet (or looked at again, if the module has
    /// changed since).
    pub(crate) fn show(&mut self, keys: impl IntoIterator<Item = Pictured>) {
        for key in keys {
            let (kept, revision) = (self.kept_as(key), self.revision);
            self.pictures.show(kept, |made| key.follows_the_module() && made.revision != revision);
        }
    }

    /// Whether `key`'s picture is made with nothing to draw because the
    /// blueprint's appearance has no model.
    pub(crate) fn no_model(&self, key: Pictured) -> bool {
        self.pictures.get(&self.kept_as(key)).is_some_and(|m| m.no_model)
    }

    /// [`no_model`](Self::no_model) of blueprint `key`'s picture.
    pub fn blueprint_has_no_model(&self, key: ResKey) -> bool {
        self.no_model(Pictured::Resource(key))
    }

    /// A picture, if it is made (`Some(None)`: there is nothing to draw of
    /// it); it is asked for either way, as [`Thumbnails::show`] asks.
    pub(crate) fn get(&mut self, key: Pictured) -> Option<Option<egui::TextureId>> {
        self.show([key]);
        self.pictures.get(&self.kept_as(key)).map(Made::id)
    }

    /// Lets go of every picture (another module, or the game's data read
    /// anew: the same names may now look different).
    pub(crate) fn forget(&mut self, viewport: Option<&Viewport3d>) {
        let old = self.pictures.forget();
        if let Some(vp) = viewport {
            let mut r = vp.render_state.renderer.write();
            for (_, id) in old.into_iter().filter_map(|made| made.picture) {
                r.free_texture(&id);
            }
        }
        self.items.clear();
        self.creatures.clear();
        self.creature_forms.clear();
        self.flushed = None;
        self.let_go();
        self.ready.clear();
        self.module_models = None;
        self.scratch = None;
    }

    /// Lets go of the pictures of `sets`' groups (tilesets kept in the
    /// module, changed).
    pub(crate) fn forget_tilesets(&mut self, sets: &[ResRef], viewport: Option<&Viewport3d>) {
        let of = |k: &Kept| matches!(k.0, Pictured::Group(t, _) if sets.contains(&t));
        let keys: Vec<Kept> = self.pictures.iter().map(|(k, _)| *k).filter(of).collect();
        let gone: Vec<Made> = keys.iter().filter_map(|k| self.pictures.remove(k)).collect();
        self.ready.retain(|k, _| !of(k));
        self.loading.retain(|k, _| !of(k));
        if let Some(vp) = viewport {
            let mut r = vp.render_state.renderer.write();
            for (_, id) in gone.into_iter().filter_map(|made| made.picture) {
                r.free_texture(&id);
            }
        }
    }

    /// How many pictures are kept.
    pub fn kept(&self) -> usize {
        self.pictures.len()
    }

    /// How many pictures asked for this frame are still to make.
    pub fn waiting(&self) -> usize {
        self.pictures.wanted().len()
    }

    /// How many pictures were asked for in the frame drawn last, made or
    /// not, each time one was: for the tests of what asks for them (only
    /// those in sight and a row ahead, never a whole palette).
    #[doc(hidden)]
    pub fn shown_now(&self) -> usize {
        self.pictures.shown_now()
    }

    /// How many pictures were asked for and are made or still to make:
    /// for the tests of what asks for them.
    #[doc(hidden)]
    pub fn asked(&self) -> usize {
        self.pictures.len() + self.pictures.wanted().len()
    }

    /// The samples a pixel the pictures are drawn with (Options › Area ›
    /// Anti-aliasing), where targets are held.
    #[doc(hidden)]
    pub fn picture_samples(&self) -> Option<u32> {
        self.targets.as_ref().map(|t| t.samples)
    }

    /// The creatures' pictures in other appearances made (a gallery's
    /// opened for one): how many have something to draw, and how many
    /// were made with nothing (their creature not found).
    #[doc(hidden)]
    pub fn creature_pictures(&self) -> (usize, usize) {
        let made =
            self.pictures.iter().filter(|((k, _), _)| matches!(k, Pictured::Creature { .. }));
        made.fold((0, 0), |(drawn, none), (_, m)| match m.picture.is_some() || m.no_model {
            true => (drawn + 1, none),
            false => (drawn, none + 1),
        })
    }

    /// How many pictures are being read apart, or wait to be drawn for
    /// their textures ([`make_thumbnail`]).
    pub fn reading(&self) -> usize {
        self.loading.len() + self.ready.len()
    }
}

impl Made {
    fn id(&self) -> Option<egui::TextureId> {
        self.picture.as_ref().map(|(_, id)| *id)
    }
}

impl std::fmt::Debug for Thumbnails {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Thumbnails").field("made", &self.pictures.len()).finish()
    }
}

/// How large thumbnails are drawn, in pixels.
pub(crate) const THUMBNAIL: u32 = 224;

/// How long a model that emits has run when its thumbnail is drawn: this
/// many steps of this many seconds.
const THUMBNAIL_STEPS: usize = 40;
const THUMBNAIL_STEP: f32 = 0.1;

/// The pictures kept at most, those not shown in this frame or the last:
/// past it, the ones longest unseen are let go. (What a view shows is
/// kept, however much: a gallery over a wide window shows hundreds.)
const THUMBNAILS_KEPT: usize = mg_uikit::pictures::PICTURES_KEPT;

/// How long pictures are made for in a frame: once it has passed, the
/// rest wait for the next frame (one is made in every frame, however
/// long it takes). A picture takes several milliseconds (its models and
/// textures read and uploaded, then drawn), and a gallery wants hundreds:
/// three a frame, as they were made, was 25 ms a frame while it filled.
const THUMBNAIL_TIME: std::time::Duration = std::time::Duration::from_millis(2);

/// After a frame: makes the pictures its views asked for and lack, for
/// [`THUMBNAIL_TIME`], and asks for another frame if there are more (or
/// to show those made).
pub(crate) fn make_thumbnails(app: &mut Moonglow, ctx: &egui::Context) {
    let wanted = app.thumbnails.pictures.take_wanted();
    // (What was read apart since the last frame taken, so that a picture
    // that waited for it sees it has come: [`Ready::waited`].)
    if !app.thumbnails.ready.is_empty()
        && let Some(vp) = app.viewport.as_mut()
    {
        app.thumbnails.in_flight = vp.renderer.take_finished();
    }
    let started = std::time::Instant::now();
    let revision = app.thumbnails.revision;
    // The editors' working copies, which a blueprint's look is read from.
    if app.thumbnails.flushed != revision
        && wanted.iter().any(|(k, _)| k.follows_the_module())
        && let Some(ws) = app.ws.as_mut()
    {
        let _ = ws.flush();
        app.thumbnails.flushed = revision;
    }
    app.thumbnails.take_read();
    // (Read apart and no longer asked for: let go of; and those waiting
    // to be read, taken out of the readers' queue. Left in it, first in,
    // first out, a gallery of thousands dragged to its end had every row
    // seen for a frame read, uploaded and dropped before those in sight.)
    let asked: std::collections::HashSet<Kept> = wanted.iter().copied().collect();
    // (Let go of on a thread of their own: their models' buffers and
    // textures, dropped on the window's, took 57 ms in a frame of a
    // gallery dragged past hundreds of rows.)
    let gone: Vec<Ready> =
        app.thumbnails.ready.extract_if(|k, _| !asked.contains(k)).map(|(_, r)| r).collect();
    if !gone.is_empty() {
        app.thumbnails.retired.let_go(gone);
    }
    if let Some(reader) = &app.thumbnails.reader {
        for kept in reader.keep(&asked) {
            app.thumbnails.loading.remove(&kept);
        }
    }
    let (mut made, mut waiting) = (0, Vec::new());
    let budget = mg_uikit::pictures::Budget { time: THUMBNAIL_TIME, most: usize::MAX };
    for key in wanted {
        let current = (app.thumbnails.pictures.get(&key))
            .is_some_and(|m| !key.0.follows_the_module() || m.revision == revision);
        // (Asked for twice in the frame, and made the first time.)
        if current {
            continue;
        }
        if !budget.more(made, started) {
            waiting.push(key);
            continue;
        }
        make_thumbnail(app, key);
        made += 1;
    }
    if made > 0 || !waiting.is_empty() {
        ctx.request_repaint();
    }
    // (Being read apart: looked for again soon.)
    if !app.thumbnails.loading.is_empty() || !app.thumbnails.ready.is_empty() {
        ctx.request_repaint_after(std::time::Duration::from_millis(8));
    }
    let drawn = std::mem::take(&mut app.thumbnails.drawn_models);
    if !drawn.is_empty() {
        app.thumbnails.retired.let_go(drawn);
    }
    app.thumbnails.pictures.set_wanted(waiting);
    // Those not shown any more go, the longest unseen first, when there
    // are many.
    let thumbnails = &mut app.thumbnails;
    let keep = thumbnails.keep.unwrap_or(THUMBNAILS_KEPT);
    let gone = thumbnails.pictures.let_go_unseen(keep);
    if !gone.is_empty()
        && let Some(vp) = &app.viewport
    {
        let mut r = vp.render_state.renderer.write();
        for (_, id) in gone.into_iter().filter_map(|made| made.picture) {
            r.free_texture(&id);
        }
    }
    // The items pictured by their looks that are neither kept nor still
    // to make (a row the pointer has left).
    let thumbnails = &mut app.thumbnails;
    if !thumbnails.items.is_empty() {
        let pictures = &thumbnails.pictures;
        thumbnails.items.retain(|id, _| {
            let key = (Pictured::Item(*id), Wearer::default());
            pictures.get(&key).is_some() || pictures.wanted().contains(&key)
        });
    }
    if !thumbnails.creatures.is_empty() {
        let mut used = std::collections::HashSet::new();
        // Keep the same id while a reader has the first pictures. They
        // have left the waiting list but are not in the cache yet.
        for (key, _) in thumbnails.pictures.iter().map(|(k, _)| k).chain(&asked) {
            if let Pictured::Creature { id, .. } = key {
                used.insert(*id);
            }
        }
        thumbnails.creatures.retain(|id, _| used.contains(id));
    }
}

/// Makes a picture, or finds the one made before the module changed to be
/// what the blueprint still looks like. Where the window keeps going
/// ([`Moonglow::background_jobs`]), a picture's models are read apart
/// ([`PictureReader`]) and its textures too: it is drawn in a later frame,
/// once they are (a model with large textures took a frame of 7 to 9 ms,
/// read on the window's thread). Else it is made at once.
fn make_thumbnail(app: &mut Moonglow, kept: Kept) {
    let revision = app.thumbnails.revision;
    let key = kept.0;
    // Its models read apart: drawn once its textures are read too.
    if let Some(mut ready) = app.thumbnails.ready.remove(&kept) {
        // (Nothing read or made since it last waited, while something
        // is: it would wait again. Drawn again each frame, a gallery's
        // pictures in sight were drawn and thrown away three times in
        // five. Nothing being read or made: drawn, to ask again for what
        // was let go of.)
        let progress = app.viewport.as_ref().map(|v| v.renderer.progress());
        if ready.waited.is_some() && ready.waited == progress && app.thumbnails.in_flight > 0 {
            app.thumbnails.ready.insert(kept, ready);
            return;
        }
        let drawn = match &ready.subject {
            Some((source, preview)) => match ready.composed.first() {
                Some((composed, _)) => draw_composed(app, key, source, preview, composed, true),
                None => Ok(None),
            },
            None => draw_group(app, &ready.composed, true),
        };
        match drawn {
            Err(Waiting) => {
                ready.waited = app.viewport.as_ref().map(|v| v.renderer.progress());
                app.thumbnails.ready.insert(kept, ready);
            }
            Ok(picture) => {
                let (look, revision) = (ready.look.take(), ready.revision);
                keep_made(app, kept, Made { picture, look, revision, no_model: false });
                app.thumbnails.drawn_models.push(ready);
            }
        }
        return;
    }
    // (Being read.)
    if app.thumbnails.loading.contains_key(&kept) {
        return;
    }
    let apart = app.background_jobs && app.viewport.is_some() && app.game.is_some();
    if let Pictured::Group(tileset, group) = key {
        if apart {
            let tiles = group_tiles(app, tileset, group).unwrap_or_default();
            let parts = tiles.iter().map(|(_, preview, at)| (preview.clone(), *at)).collect();
            let loading = Loading { subject: None, look: None, revision };
            read_apart(app, kept, parts, loading);
            return;
        }
        let picture = draw_group_thumbnail(app, tileset, group);
        keep_made(app, kept, Made { picture, look: None, revision, no_model: false });
        return;
    }
    let look = pictured_look(app, kept);
    let same = key.follows_the_module().then_some(look.as_ref().map(|(_, preview)| preview));
    if let (Some(made), Some(now)) = (app.thumbnails.pictures.get_mut(&kept), same)
        && made.look.as_ref() == now
    {
        made.revision = revision;
        return;
    }
    let kept_look = look.as_ref().map(|(_, p)| p.clone()).filter(|_| key.follows_the_module());
    if apart && let Some((source, preview)) = look {
        let parts = vec![(preview.clone(), Mat4::IDENTITY)];
        let loading = Loading { subject: Some((source, preview)), look: kept_look, revision };
        read_apart(app, kept, parts, loading);
        return;
    }
    let picture =
        look.as_ref().and_then(|(source, preview)| draw_thumbnail(app, key, source, preview));
    // (Nothing to draw: whether for an appearance with no model.)
    let no_model = look.is_none() && has_no_model(app, key);
    keep_made(app, kept, Made { picture, look: kept_look, revision, no_model });
}

/// Whether `key` is a blueprint whose appearance has no model to draw
/// (as its Properties and Verify judge it).
fn has_no_model(app: &Moonglow, key: Pictured) -> bool {
    let Pictured::Resource(k) = key else { return false };
    let Some(kind) = mg_rules::ObjectKind::from_restype(k.restype) else { return false };
    let (Some(game), Some(gff)) = (app.game.as_deref(), crate::area_tools::blueprint(app, k))
    else {
        return false;
    };
    // (Not a part's model: the rest of the object is drawn.)
    game.appearance_problem(kind, &gff.root).is_some_and(|p| !p.problem.is_part())
}

/// Keeps a picture made, letting go of the one it takes the place of.
fn keep_made(app: &mut Moonglow, kept: Kept, made: Made) {
    app.thumbnails.drawn += 1;
    if let Some(old) = app.thumbnails.pictures.insert(kept, made)
        && let (Some((_, id)), Some(vp)) = (old.picture, &app.viewport)
    {
        vp.render_state.renderer.write().free_texture(&id);
    }
}

/// Asks for a picture's models (`parts`: each preview and where it stands)
/// to be read apart, from the module's models as they are now and the
/// game's.
fn read_apart(app: &mut Moonglow, kept: Kept, parts: Vec<(Preview, Mat4)>, loading: Loading) {
    let (Some(vp), Some(game)) = (&app.viewport, &app.game) else { return };
    let thumbnails = &mut app.thumbnails;
    let revision = thumbnails.revision;
    let module = match &thumbnails.module_models {
        Some((at, models)) if *at == revision => models.clone(),
        _ => {
            let models: HashMap<ResKey, Arc<[u8]>> = (app.ws.as_ref())
                .map(|ws| {
                    (ws.module.keys_of(ResType::MDL))
                        .filter_map(|k| Some((*k, ws.module.shared(k)?.clone())))
                        .collect()
                })
                .unwrap_or_default();
            let models = Arc::new(models);
            thumbnails.module_models = Some((revision, models.clone()));
            models
        }
    };
    let reader = thumbnails.reader.get_or_insert_with(|| PictureReader::new(vp.gpu.clone()));
    let era = thumbnails.era;
    reader.ask(PictureJob { kept, era, parts, module, game: game.clone() });
    thumbnails.loading.insert(kept, loading);
}

/// A picture whose models are being read apart ([`Thumbnails::loading`]):
/// what it is of (none for a tileset's group) and what is kept with it.
struct Loading {
    subject: Option<(Source, Preview)>,
    look: Option<Preview>,
    revision: Option<u64>,
}

/// A picture whose models are read, drawn once its textures are
/// ([`Thumbnails::ready`]).
struct Ready {
    subject: Option<(Source, Preview)>,
    composed: Vec<(Composed, Mat4)>,
    look: Option<Preview>,
    revision: Option<u64>,
    /// How far the renderer's reading and making had come
    /// ([`mg_render::Renderer::progress`]) when it was last drawn and had
    /// to wait: drawn again only once that has moved on.
    waited: Option<u64>,
}

/// What a [`PictureReader`] is asked to read: a picture's previews' models,
/// from the module's (as they were when asked) and the game's.
struct PictureJob {
    kept: Kept,
    era: u64,
    parts: Vec<(Preview, Mat4)>,
    module: Arc<HashMap<ResKey, Arc<[u8]>>>,
    game: Arc<mg_rules::GameData>,
}

/// What it read: each part's models on the GPU (`None`: not found or not
/// readable), where it stands.
struct PictureDone {
    kept: Kept,
    era: u64,
    composed: Vec<(Option<Composed>, Mat4)>,
}

/// How many threads read pictures' models apart.
const PICTURE_READERS: usize = 2;

/// Threads that read pictures' models apart from the window (a gallery's:
/// [`make_thumbnail`]), uploading them, as the renderer reads textures
/// apart. The jobs waiting are let go of with the game data they hold
/// ([`Thumbnails::let_go`]); the threads end with it.
struct PictureReader {
    queue: Arc<(std::sync::Mutex<PictureQueue>, std::sync::Condvar)>,
    done: std::sync::mpsc::Receiver<PictureDone>,
    /// Its threads, waited for as it is let go of: each holds the GPU, and
    /// one that dropped the last of it as the process exited crashed it
    /// in the driver (a test's process, its test passed).
    threads: Vec<std::thread::JoinHandle<()>>,
}

#[derive(Default)]
struct PictureQueue {
    jobs: std::collections::VecDeque<PictureJob>,
    stop: bool,
}

impl PictureReader {
    fn new(gpu: Gpu) -> PictureReader {
        let queue: Arc<(std::sync::Mutex<PictureQueue>, std::sync::Condvar)> = Default::default();
        let (give, done) = std::sync::mpsc::channel();
        let mut threads = Vec::new();
        for n in 0..PICTURE_READERS {
            let (queue, give, gpu) = (queue.clone(), give.clone(), gpu.clone());
            let read = move || {
                loop {
                    let job = {
                        let (lock, ready) = &*queue;
                        let Ok(mut q) = lock.lock() else { return };
                        loop {
                            if q.stop {
                                return;
                            }
                            if let Some(job) = q.jobs.pop_front() {
                                break job;
                            }
                            q = match ready.wait(q) {
                                Ok(q) => q,
                                Err(_) => return,
                            };
                        }
                    };
                    let composed = read_picture(&gpu, &job);
                    let done = PictureDone { kept: job.kept, era: job.era, composed };
                    // (The game data let go of before it is said.)
                    drop(job);
                    if give.send(done).is_err() {
                        return;
                    }
                }
            };
            let name = format!("moonglow pictures {n}");
            // (No thread: the jobs wait; the window reads none apart.)
            threads.extend(std::thread::Builder::new().name(name).spawn(read).ok());
        }
        PictureReader { queue, done, threads }
    }

    fn ask(&self, job: PictureJob) {
        let (lock, ready) = &*self.queue;
        if let Ok(mut q) = lock.lock() {
            q.jobs.push_back(job);
            ready.notify_one();
        }
    }

    /// Lets go of the jobs waiting (and the game data they hold).
    fn clear(&self) {
        if let Ok(mut q) = self.queue.0.lock() {
            q.jobs.clear();
        }
    }

    /// Takes the jobs waiting whose pictures are not `asked` for any more
    /// out of the queue: those pictures.
    fn keep(&self, asked: &std::collections::HashSet<Kept>) -> Vec<Kept> {
        self.queue.0.lock().map(|mut q| q.keep(asked)).unwrap_or_default()
    }
}

impl PictureQueue {
    /// [`PictureReader::keep`].
    fn keep(&mut self, asked: &std::collections::HashSet<Kept>) -> Vec<Kept> {
        let mut gone = Vec::new();
        self.jobs.retain(|job| {
            let kept = asked.contains(&job.kept);
            if !kept {
                gone.push(job.kept);
            }
            kept
        });
        gone
    }
}

impl Drop for PictureReader {
    fn drop(&mut self) {
        let (lock, ready) = &*self.queue;
        if let Ok(mut q) = lock.lock() {
            q.jobs.clear();
            q.stop = true;
        }
        ready.notify_all();
        // (Each ends after the picture it reads, if any.)
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

/// A job's models read and uploaded, as [`compose`] reads them.
fn read_picture(gpu: &Gpu, job: &PictureJob) -> Vec<(Option<Composed>, Mat4)> {
    let load = |name: &str| -> Option<Arc<Model>> {
        let k = ResKey::parse(name, ResType::MDL)?;
        let model = match job.module.get(&k) {
            Some(data) => Model::read(data),
            None => Model::read(&job.game.resman.get(&k).ok()?),
        };
        model.ok().map(Arc::new)
    };
    (job.parts.iter()).map(|(preview, at)| (Composed::new(gpu, preview, &load), *at)).collect()
}

impl Thumbnails {
    /// Takes the pictures whose models were read apart since the last
    /// frame: each to be drawn once its textures are.
    fn take_read(&mut self) {
        let Some(reader) = &self.reader else { return };
        while let Ok(done) = reader.done.try_recv() {
            if done.era != self.era {
                continue;
            }
            let Some(loading) = self.loading.remove(&done.kept) else { continue };
            let composed = done.composed.into_iter().filter_map(|(c, at)| Some((c?, at))).collect();
            let Loading { subject, look, revision } = loading;
            let ready = Ready { subject, composed, look, revision, waited: None };
            self.ready.insert(done.kept, ready);
        }
    }

    /// Lets go of what reads pictures apart holds of the game data, to
    /// have it changed ([`Moonglow::release_game_data`]): the jobs waiting
    /// (asked for again by the views that want them).
    pub(crate) fn let_go(&mut self) {
        if let Some(reader) = &self.reader {
            reader.clear();
        }
        self.era += 1;
        self.loading.clear();
    }
}

/// What a picture is drawn from: `None` for what has no picture.
fn pictured_look(app: &Moonglow, (key, wearer): Kept) -> Option<(Source, Preview)> {
    match key {
        Pictured::Resource(key)
        | Pictured::Tile(key, _)
        | Pictured::Placeable(key)
        | Pictured::Sky(key) => {
            // (A blueprint's, or a model's own: a gallery of appearances.)
            if !matches!(
                key.restype,
                ResType::UTC
                    | ResType::UTD
                    | ResType::UTI
                    | ResType::UTP
                    | ResType::UTW
                    | ResType::MDL
            ) {
                return None;
            }
            let source = Source::Resource(key);
            let preview = preview_on(app, &source, &wearer).ok()?;
            Some((source, preview))
        }
        Pictured::Item(id) => {
            let (item, wearer, pieces) = app.thumbnails.items.get(&id)?;
            let game = app.game.as_deref()?;
            let preview = match pieces {
                Some(pieces) => mg_preview::armor_part_worn(game, item, wearer, pieces).ok()?,
                None => mg_preview::item_worn(game, item, wearer).ok()?,
            };
            // (Named as an item's, which tells a shield's from the others'.)
            let source = Source::Resource(ResKey::parse("item", ResType::UTI)?);
            Some((source, mg_preview::replaced(game, preview, item)))
        }
        Pictured::BodyPart(body, field, number) => {
            let look = body.with_part(field, number)?;
            let preview = mg_preview::dressed_look(app.game.as_deref()?, &look).ok()?;
            if preview.parts.is_empty() {
                return None;
            }
            Some((Source::Resource(ResKey::parse("appearance", ResType::TWODA)?), preview))
        }
        Pictured::Creature { id, row, missing_body } => {
            let creature = app.thumbnails.creatures.get(&id)?;
            let game = app.game.as_deref()?;
            let mut look = creature.look.clone();
            look.appearance = row;
            if missing_body {
                look.head = 0;
                look.body_parts.fill(0);
            }
            let preview = mg_preview::dressed_look(game, &look).ok()?;
            let preview = mg_preview::replaced(game, preview, &creature.overrides);
            let preview = mg_preview::shader_params(preview, &creature.overrides);
            Some((Source::Resource(ResKey::parse("appearance", ResType::TWODA)?), preview))
        }
        Pictured::Look(look) => {
            let preview = mg_preview::creature_look(app.game.as_deref()?, &look).ok()?;
            // (Named, for a message, by the table its row is of.)
            Some((Source::Resource(ResKey::parse("appearance", ResType::TWODA)?), preview))
        }
        // (Several models: drawn by `draw_group_thumbnail`.)
        Pictured::Group(..) => None,
    }
}

/// The side a picture or the Preview first sees a model from (the
/// camera's yaw, radians from +X): its front, a little to the side. A
/// creature faces +Y; a placeable at Bearing 0 faces −Y, as the game client
/// shows it seen from the south and Aurora's Placeable Properties pictures
/// it (a throne, a chair). (Items, doors and models alone are seen as a
/// creature is.)
fn front_yaw(placeable: bool) -> f32 {
    if placeable { 240f32.to_radians() } else { 60f32.to_radians() }
}

/// Whether a preview is a shield's: an item of a base item that goes in
/// the left hand alone (`EquipableSlots`: 0x20 and not the right hand's
/// 0x10, which a torch has too), by its model's name (`ItemClass` and
/// what follows). A shield's model faces its bearer: its front, which
/// tells one from another, is the side away from where models face.
fn is_shield(app: &Moonglow, source: &Source, preview: &Preview) -> bool {
    worn_slots(app, source, preview).is_some_and(|s| s & 0x30 == 0x20)
}

/// Whether a preview is an item modeled as it is worn, a helmet (on the
/// head, `EquipableSlots` 0x1) or a shield ([`is_shield`]): shown so, not
/// stood up as an item modeled lying is (a helmet lay on its side, a
/// shield on its back, a builder's report).
fn worn_as_modeled(app: &Moonglow, source: &Source, preview: &Preview) -> bool {
    worn_slots(app, source, preview).is_some_and(|s| s & 0x30 == 0x20 || s & 0x1 != 0)
}

/// The slots an item's preview is worn in (baseitems.2da's
/// `EquipableSlots`, by its model's name: `ItemClass` and what follows);
/// `None` if it is no item's.
fn worn_slots(app: &Moonglow, source: &Source, preview: &Preview) -> Option<i32> {
    let item = source.is_item();
    let t = app.game.as_deref().filter(|_| item)?.table("baseitems").ok()?;
    let class = preview.base.model.split('_').next().unwrap_or_default();
    (0..t.len())
        .filter(|row| t.get(*row, "ItemClass").is_some_and(|c| c.eq_ignore_ascii_case(class)))
        .find_map(|row| t.get_int(row, "EquipableSlots"))
}

/// A picture drawn, or not drawn yet: a texture it needs is being read
/// apart ([`mg_render::Renderer::read_textures_apart`]).
type Drawn = Result<Option<(wgpu::Texture, egui::TextureId)>, Waiting>;

/// A picture waits for its textures.
#[derive(Debug, Clone, Copy)]
struct Waiting;

fn draw_thumbnail(
    app: &mut Moonglow,
    key: Pictured,
    source: &Source,
    preview: &Preview,
) -> Option<(wgpu::Texture, egui::TextureId)> {
    let composed = compose(app, source, preview).ok()?;
    draw_composed(app, key, source, preview, &composed, false).ok().flatten()
}

/// How far above the ground a picture sees a model from (radians).
const THUMBNAIL_PITCH: f32 = 20.0 * PI / 180.0;

/// The side a picture of `key` sees it from (the camera's yaw, radians
/// from +X): its front ([`front_yaw`]; a shield's, the side away from its
/// bearer), a tile from the south-west, as an area opens; or another side
/// where that shows much more of it.
fn thumbnail_yaw(key: Pictured, source: &Source, composed: &Composed, shield: bool) -> f32 {
    // (A tile is seen from one side always, turned as it lies.)
    let turned = match key {
        Pictured::Tile(_, quarters) => Some(f32::from(quarters % 4) * std::f32::consts::FRAC_PI_2),
        _ => None,
    };
    let pitch = THUMBNAIL_PITCH;
    // From the side that shows the most of it: a thing made for a wall has
    // a face and no back, and from behind there is nothing to see.
    let towards =
        |yaw: f32| Vec3::new(yaw.cos() * pitch.cos(), yaw.sin() * pitch.cos(), pitch.sin());
    let usual = front_yaw(source.is_placeable() || matches!(key, Pictured::Placeable(_)));
    // (Of `first` and the others, the side that shows half as much again.)
    let best = |first: f32, others: [f32; 3]| {
        others
            .into_iter()
            .fold((first, composed.facing(towards(first))), |best, yaw| {
                let shows = composed.facing(towards(yaw));
                if shows > best.1 * 1.5 + 1e-3 { (yaw, shows) } else { best }
            })
            .0
    };
    let quarter = std::f32::consts::FRAC_PI_2;
    match turned {
        // From the south-west, as an area opens (the camera goes round the
        // other way from the tile's turn), or from another corner where
        // that shows much more: a chasm's wall faces into the chasm, and
        // from behind it showed only its lip and the floor far below.
        Some(by) => {
            let sw = -120f32.to_radians() - by;
            best(sw, [sw + quarter, sw - quarter, sw + 2.0 * quarter])
        }
        // (A shield from its front.)
        None if shield => usual + PI,
        None => best(usual, [usual + PI, usual + 1.57, usual - 1.57]),
    }
}

/// [`draw_thumbnail`] of a preview's models read already; `apart`: its
/// textures met for the first time are read apart, and it is not drawn
/// until they are.
fn draw_composed(
    app: &mut Moonglow,
    key: Pictured,
    source: &Source,
    preview: &Preview,
    composed: &Composed,
    apart: bool,
) -> Drawn {
    if matches!(key, Pictured::Sky(_)) {
        return draw_sky(app, composed, apart);
    }
    let turned = matches!(key, Pictured::Tile(..));
    let shield = is_shield(app, source, preview);
    // (Drawn with the GPU: none, no picture.)
    if app.viewport.is_none() {
        return Ok(None);
    }
    // As the viewer frames it: from the front, a little to the side.
    // A model that emits (flames, sparks, a shaft of light: some are
    // nothing else) is drawn a few seconds in, its particles in the frame.
    let idle = composed.idle.as_deref();
    let mut points = composed.points_in(&composed.stance(idle, 0.0));
    let pitch = THUMBNAIL_PITCH;
    let yaw = thumbnail_yaw(key, source, composed, shield);
    // (Its base's and its parts': an effect worn as a tail, a held
    // torch's flame.)
    let mut particles = Vec::new();
    for e in composed.emitting(idle, 0.0) {
        let (model, playing, pose, at) = (e.model, e.animation, &e.pose, e.transform);
        let mut sim = Particles::new(model);
        let time = |t: f32| e.held_at.unwrap_or(t);
        for step in 0..THUMBNAIL_STEPS {
            let t = step as f32 * THUMBNAIL_STEP;
            sim.update(model, playing, time(t), THUMBNAIL_STEP, pose, at);
        }
        // (Drawn for a camera on that side; where exactly comes after.)
        let rough = Camera::orbit(Vec3::ZERO, 10.0, yaw, pitch);
        let seconds = THUMBNAIL_STEPS as f32 * THUMBNAIL_STEP;
        let batches = sim.batches(model, playing, time(seconds), pose, at, rough.view());
        points.extend(batches.iter().flat_map(|b| &b.vertices).map(|v| Vec3::from(v.pos)));
        particles.extend(batches);
    }
    // Framed tightly on what it shows, as the picture sees it: a dragon,
    // long and winged, filled a corner of its picture framed by a ball
    // around its box. (A creature stands in its animation, which moves it
    // from where it stands at its start: it is given more room.)
    let room = if idle.is_some() { 1.15 } else { 1.06 };
    let fov = Camera::orbit(Vec3::ZERO, 1.0, yaw, pitch).fov_y;
    let corners = || {
        let (min, max) = composed.bounds_in(idle, 0.0);
        (0..8).map(move |c| {
            let pick = |bit: i32, axis: usize| if c & bit == 0 { min[axis] } else { max[axis] };
            Vec3::new(pick(1, 0), pick(2, 1), pick(4, 2))
        })
    };
    // (Nothing drawn, an emitter that has thrown nothing yet: its box.)
    if points.is_empty() {
        points.extend(corners());
    }
    let (target, distance) =
        mg_preview::compose::framed_on(&points, (yaw, pitch), fov, 1.0).expect("some points");
    let camera = Camera::orbit(target, (distance * room).max(0.1), yaw, pitch);
    // The sun goes round with the view: a thing seen from another side
    // than the usual (a shield, a banner) is lit on the side seen.
    let mut area = AreaLight::default();
    if !turned {
        area.direction = glam::Quat::from_rotation_z(yaw - front_yaw(false)) * area.direction;
    }
    let scene = Scene {
        instances: composed.instances(idle, 0.0, Mat4::IDENTITY),
        lights: composed.point_lights(Mat4::IDENTITY),
        area,
        background: [0.16, 0.18, 0.21],
        particles,
        ..Default::default()
    };
    render_picture(app, &scene, &camera, apart)
}

/// How high above the ground a skybox's picture is seen from (metres):
/// about where the game's camera stands when it is turned most nearly to
/// the horizon.
const SKY_EYE: f32 = 5.0;
/// How far above the horizon a skybox's picture looks (radians), and its
/// field of view: the horizon a little under the middle, the sky above it.
const SKY_PITCH: f32 = 10.0 * PI / 180.0;
const SKY_FOV: f32 = 60.0 * PI / 180.0;

/// A skybox's picture ([`Pictured::Sky`]): drawn as an area's view draws
/// it ([`Scene::sky`]: around the eye, on the ground, unlit), from
/// [`SKY_EYE`] up, looking toward its horizon.
fn draw_sky(app: &mut Moonglow, composed: &Composed, apart: bool) -> Drawn {
    let Some(sky) = composed.instances(None, 0.0, Mat4::IDENTITY).into_iter().next() else {
        return Ok(None);
    };
    let eye = Vec3::new(0.0, 0.0, SKY_EYE);
    let look = Vec3::new(SKY_PITCH.cos(), 0.0, SKY_PITCH.sin());
    let camera = Camera { eye, target: eye + look * 10.0, fov_y: SKY_FOV, near: 0.1, far: 1000.0 };
    let scene = Scene { sky: Some(sky), background: [0.16, 0.18, 0.21], ..Default::default() };
    render_picture(app, &scene, &camera, apart)
}

/// A tileset's group as a picture: as it stands placed, unturned, in open
/// ground, with the tiles around it that its placement changes (a castle's
/// gate, a single tile, in the castle its corners call for), seen from the
/// south-west and a little above, as a tile's picture is. `None` where
/// none of its tiles can be drawn.
fn draw_group_thumbnail(
    app: &mut Moonglow,
    tileset: mg_core::ResRef,
    group: u32,
) -> Option<(wgpu::Texture, egui::TextureId)> {
    let tiles = group_tiles(app, tileset, group)?;
    let parts: Vec<(Composed, Mat4)> = (tiles.iter())
        .filter_map(|(source, preview, at)| Some((compose(app, source, preview).ok()?, *at)))
        .collect();
    draw_group(app, &parts, false).ok().flatten()
}

/// The tiles a group's picture shows: each tile's model, as a source and
/// its preview, and where it lies ([`draw_group_thumbnail`]).
fn group_tiles(
    app: &Moonglow,
    tileset: mg_core::ResRef,
    group: u32,
) -> Option<Vec<(Source, Preview, Mat4)>> {
    let set = app.tileset(tileset)?;
    let g = set.groups.get(group as usize)?;
    let index = (app.open_tileset(tileset).map(|t| t.index.clone()))
        .unwrap_or_else(|| mg_tiles::TileIndex::new(&set));
    // The tiles and their places: as placed (the group's first tile at
    // the origin), else the group's own tiles alone.
    let placed: Vec<((i64, i64), mg_tiles::Placement)> =
        match mg_tiles::paint::group_placed(&index, &set, group as usize) {
            Some(placed) => {
                let m = i64::from(mg_tiles::paint::GROUP_MARGIN);
                let at = |(x, y): (u32, u32)| (i64::from(x) - m, i64::from(y) - m);
                placed.into_iter().map(|(cell, p)| (at(cell), p)).collect()
            }
            None => (g.tiles.iter().enumerate())
                .filter_map(|(k, t)| {
                    let p = mg_tiles::Placement { tile: (*t)?, orientation: 0, height: 0 };
                    Some((mg_tiles::group_slot(k, g.columns, 0), p))
                })
                .collect(),
        };
    let mut tiles = Vec::new();
    for ((c, r), p) in placed {
        let Some(t) = set.tiles.get(p.tile as usize) else { continue };
        let Some(key) = ResKey::parse(&t.model.to_ascii_lowercase(), ResType::MDL) else {
            continue;
        };
        let source = Source::Resource(key);
        let Ok(preview) = preview_of(app, &source) else { continue };
        let at = Vec3::new(
            c as f32 * mg_area::TILE_SIZE,
            r as f32 * mg_area::TILE_SIZE,
            p.height as f32 * set.general.transition,
        );
        let turn =
            glam::Quat::from_rotation_z(f32::from(p.orientation % 4) * std::f32::consts::FRAC_PI_2);
        tiles.push((source, preview, Mat4::from_rotation_translation(turn, at)));
    }
    Some(tiles)
}

/// A group's picture of its tiles' models read already, each where it
/// lies; `apart` as [`draw_composed`]'s. `Ok(None)` where there are none.
fn draw_group(app: &mut Moonglow, parts: &[(Composed, Mat4)], apart: bool) -> Drawn {
    if parts.is_empty() {
        return Ok(None);
    }
    let placed = parts.iter().flat_map(|(composed, at)| {
        let (low, high) = composed.bounds();
        [at.transform_point3(low), at.transform_point3(high)]
    });
    let (min, max) = mg_render::box_of(placed).unwrap_or((Vec3::ZERO, Vec3::ZERO));
    let (mut instances, mut lights) = (Vec::new(), Vec::new());
    for (composed, at) in parts {
        instances.extend(composed.instances(None, 0.0, *at));
        // (A group's tiles: their light nodes are main lights, which the
        // area's tiles colour; the picture is drawn without them.)
        lights.extend(composed.row_lights(*at));
    }
    let pitch = 30f32.to_radians();
    let yaw = -120f32.to_radians();
    let target = (min + max) * 0.5;
    let radius = ((max - min).length() * 0.5).max(0.1);
    let distance = radius / 20f32.to_radians().sin() * 0.9;
    let camera = Camera::orbit(target, distance, yaw, pitch);
    let scene = Scene {
        instances,
        lights,
        area: AreaLight::default(),
        background: [0.16, 0.18, 0.21],
        ..Default::default()
    };
    render_picture(app, &scene, &camera, apart)
}

/// A picture of `scene` from `camera`, in a texture of its own, and egui's
/// name for it: a thumbnail. `apart`: textures met for the first time are
/// read apart from the window ([`mg_render::Renderer::read_textures_apart`])
/// and the picture waits for them (`Err`); else they are read as they are
/// met.
fn render_picture(app: &mut Moonglow, scene: &Scene, camera: &Camera, apart: bool) -> Drawn {
    let game = app.game.clone();
    let Some(vp) = app.viewport.as_mut() else { return Ok(None) };
    // Drawn into the targets every picture is drawn into, and resolved
    // into a texture of its own: what is kept of it. (Each kept its own
    // multisampled and depth targets, nine times its picture's memory.)
    let size = THUMBNAIL;
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let targets = app.thumbnails.targets.get_or_insert_with(|| {
        Targets::new(&vp.gpu, format, vp.renderer.sample_count(), size, size)
    });
    let (picture, view) = app.thumbnails.scratch.take().unwrap_or_else(|| {
        let picture = vp.gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("thumbnail"),
            size: wgpu::Extent3d { width: size, height: size, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            // (Read back by a test: the pictures the same whatever the model
            // viewer's switches.)
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = picture.create_view(&Default::default());
        (picture, view)
    });
    let (target, resolve) = match &targets.msaa_view {
        Some(multisampled) => (multisampled, Some(&view)),
        None => (&view, None),
    };
    let resman = game.as_deref().map(|g| &g.resman);
    let assets: &dyn mg_render::Assets = match resman {
        Some(rm) => rm,
        None => &mg_render::NoAssets,
    };
    // (As the area view reads them apart: from the game data, which it
    // lets go of to have it changed, `Viewport3d::release_game_data`.)
    let apart = apart && game.is_some();
    if let Some(game) = game.as_ref().filter(|_| apart) {
        let from = vp.textures_from(game);
        vp.renderer.read_textures_apart(&vp.gpu, Some(from));
    }
    vp.renderer.textures_apart = apart;
    // (And the game's programs a picture is the first to draw with made
    // apart too, the picture waiting for them: made in the frame, one
    // took 13 to 27 ms.)
    vp.renderer.game_background = apart;
    // (With the targets' framebuffer copies: shiny water drawn by the
    // game's `fswater` where the Shaders switch is on, as the area view
    // and the model view draw it; without them it was Moonglow's own pale
    // water, a builder's report on 3.1.4.)
    vp.renderer.render_with_copies(
        &vp.gpu,
        assets,
        scene,
        camera,
        target,
        resolve,
        &targets.depth,
        (size, size),
        &targets.copies,
    );
    vp.renderer.textures_apart = false;
    vp.renderer.game_background = false;
    let drawn = &vp.renderer.drawn;
    if apart && (drawn.textures_pending > 0 || drawn.game_pending > 0) {
        app.thumbnails.scratch = Some((picture, view));
        return Err(Waiting);
    }
    // (Nothing of it drawn: its meshes wholly see-through, as an invisible
    // creature's are (Null Human's, alpha 0, which the renderer leaves
    // out), and no particles. No picture, as one that failed: the kind's
    // icon and "No picture" in a gallery, not an empty tile; U30's #12.)
    if drawn.meshes == 0 && drawn.game == 0 && scene.particles.is_empty() {
        app.thumbnails.scratch = Some((picture, view));
        return Ok(None);
    }
    let id = vp.render_state.renderer.write().register_native_texture(
        &vp.gpu.device,
        &view,
        wgpu::FilterMode::Linear,
    );
    Ok(Some((picture, id)))
}

/// A tile's model seen from straight above, its 10 m square filling
/// `size` pixels: a minimap picture. Rendered four times larger and
/// averaged down; rows bottom first. `None` without a GPU or the model.
pub(crate) fn render_tile_from_above(
    app: &mut Moonglow,
    model: &str,
    size: u32,
) -> Option<mg_image::Rgba> {
    let key = ResKey::parse(model, ResType::MDL)?;
    let source = Source::Resource(key);
    let preview = preview_of(app, &source).ok()?;
    let composed = compose(app, &source, &preview).ok()?;
    let vp = app.viewport.as_mut()?;
    let (min, max) = composed.bounds();
    // Nearly orthographic: a 2° view from far above, its square the tile's
    // (tiles' models are centred on their origin). A hair off vertical,
    // from the south, so north is up.
    let fov = 2f32.to_radians();
    let distance = (mg_area::TILE_SIZE / 2.0) / (fov / 2.0).tan();
    let centre = Vec3::new(0.0, 0.0, (min.z + max.z) * 0.5);
    let mut camera =
        Camera::orbit(centre, distance, -std::f32::consts::FRAC_PI_2, 89.9f32.to_radians());
    camera.fov_y = fov;
    let scene = Scene {
        instances: composed.instances(None, 0.0, Mat4::IDENTITY),
        // (A tile's light nodes are main lights, which the area's tiles
        // colour: the picture is drawn without them.)
        lights: composed.row_lights(Mat4::IDENTITY),
        area: AreaLight::default(),
        background: [0.0, 0.0, 0.0],
        ..Default::default()
    };
    let assets: &dyn mg_render::Assets = match app.game.as_deref() {
        Some(g) => &g.resman,
        None => &mg_render::NoAssets,
    };
    let big = size * 4;
    let image = vp.renderer.render_image(&vp.gpu, assets, &scene, &camera, big, big);
    let mut out = mg_image::Rgba::new(size, size);
    for y in 0..size {
        for x in 0..size {
            let mut sum = [0u32; 3];
            for dy in 0..4 {
                for dx in 0..4 {
                    let p = image.pixel(x * 4 + dx, y * 4 + dy);
                    for c in 0..3 {
                        sum[c] += u32::from(p[c]);
                    }
                }
            }
            let i = ((y * size + x) * 4) as usize;
            out.data[i..i + 4].copy_from_slice(&[
                (sum[0] / 16) as u8,
                (sum[1] / 16) as u8,
                (sum[2] / 16) as u8,
                255,
            ]);
        }
    }
    // Rendered rows come top first; pictures keep them bottom first.
    Some(out.top_down())
}

/// The model view's clock `time` moved on by `dt` ([`ModelView::time`]).
fn advanced(time: f32, dt: f32) -> f32 {
    (time + dt) % mg_preview::play::REBASE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creature_pictures_follow_the_look_across_revisions() {
        use mg_gff::Value;
        let game = mg_rules::GameData::new(
            mg_resman::ResMan::new(),
            mg_tlk::Tlk::new(mg_core::Language::ENGLISH),
        );
        let key = ResKey::parse("bandit", ResType::UTC).unwrap();
        let mut module = mg_module::Module::new();
        module.set_gff(key, &Gff::new(*b"UTC ")).unwrap();
        let mut app =
            Moonglow::new_with_game(None, Some(game), Box::new(crate::NoDialogs::default()));
        app.ws = Some(Workspace::new(module));
        app.ws.as_mut().unwrap().doc(&key).unwrap();
        let id = |app: &mut Moonglow| Thumbnails::creature(app, key, &GffPath::root()).unwrap();
        let first = id(&mut app);
        assert_eq!(id(&mut app), first);
        assert_eq!(app.thumbnails.creatures[&first.id].look.head, 1, "the head a pick will add");
        let mut change = |label: &str, value| {
            let field = mg_edit::Edit::SetField {
                key,
                path: GffPath::root(),
                label: label.into(),
                value: Some(value),
            };
            app.ws.as_mut().unwrap().apply(mg_edit::Command::new("change", vec![field])).unwrap();
            id(&mut app)
        };
        assert_eq!(change("Appearance_Type", Value::Word(6)), first);
        assert_eq!(change("PortraitId", Value::Word(11)), first);
        assert_eq!(change("ChallengeRating", Value::Float(2.5)), first);
        assert_eq!(change("Tag", Value::String(b"other".to_vec())), first);
        assert_ne!(change("Appearance_Head", Value::Byte(0)), first, "explicitly headless");
        let mut previous = change("Appearance_Head", Value::Byte(2));
        assert_ne!(previous, first);
        for name in ["TextureReplace", "AnimationReplace", "Material"] {
            let now = change(name, Value::Struct(Struct::default()));
            assert_ne!(now, previous);
            previous = now;
        }
        app.thumbnails.creatures.clear();
        assert_ne!(id(&mut app), previous, "a pruned picture can be requested again");
    }

    /// An item's picture is kept by the body that wears it: an item
    /// blueprint's by the frame's, an item as it would be by the one asked
    /// for; all else by none.
    #[test]
    fn an_item_s_picture_is_kept_by_the_body_that_wears_it() {
        let mut t = Thumbnails::default();
        let dwarf = Wearer::new(0, false, 0);
        t.begin_frame(None, dwarf);
        let of = |name: &str, r| Pictured::Resource(ResKey::parse(name, r).unwrap());
        let (armor, chest) = (of("armor", ResType::UTI), of("chest", ResType::UTP));
        assert_eq!(t.kept_as(armor), (armor, dwarf));
        assert_eq!(t.kept_as(chest), (chest, Wearer::default()));
        let item = Struct::new(0);
        let large = Wearer::new(6, false, 2);
        let a = t.item(&item, dwarf);
        assert!(a == t.item(&item, dwarf));
        assert!(a != t.item(&item, large) && a != t.item(&item, Wearer::default()));
    }

    /// The model view's clock is its seconds within the first hour (its
    /// pictures as before), then taken back by an hour: kept open for
    /// days, a frame's step still moves it a frame on.
    #[test]
    fn the_model_view_s_clock_stays_within_the_hour() {
        let frame = 1.0 / 144.0;
        assert_eq!(advanced(1234.5, 0.25), 1234.75);
        let mut t = 0.0;
        for _ in 0..(3 * 24 * 144) {
            t = advanced(t, 3600.0 / 144.0 + 0.001);
        }
        assert!(t < mg_preview::play::REBASE);
        let step = advanced(t, frame) - t;
        assert!((step - frame).abs() < 1e-3 || t + frame >= mg_preview::play::REBASE, "{step}");
    }

    /// The blueprints' pictures are kept through a change to the module
    /// that no picture is made from (an area's), and looked at again after
    /// one to a blueprint, or another module.
    #[test]
    fn pictures_are_kept_through_an_area_s_edit() {
        use mg_edit::{Command, Edit, GffPath, Workspace};
        let mut m = mg_module::Module::new();
        let area = ResKey::parse("field", ResType::ARE).unwrap();
        let chest = ResKey::parse("chest", ResType::UTP).unwrap();
        m.set_gff(area, &Gff::new(*b"ARE ")).unwrap();
        m.set_gff(chest, &Gff::new(*b"UTP ")).unwrap();
        let mut ws = Workspace::new(m);
        let set = |key: ResKey| {
            let value = Some(mg_gff::Value::String(b"x".to_vec()));
            let edit =
                Edit::SetField { key, path: GffPath::root(), label: "Comment".into(), value };
            Command::new("Set", vec![edit])
        };
        let mut t = Thumbnails::default();
        t.begin_frame(Some(&ws), Wearer::default());
        let first = t.revision;
        assert_eq!(first, Some(ws.revision()));
        ws.apply(set(area)).unwrap();
        t.begin_frame(Some(&ws), Wearer::default());
        assert_eq!(t.revision, first, "an area's edit");
        ws.apply(set(chest)).unwrap();
        t.begin_frame(Some(&ws), Wearer::default());
        assert_eq!(t.revision, Some(ws.revision()), "a blueprint's edit");
        let other = Workspace::new(mg_module::Module::new());
        t.begin_frame(Some(&other), Wearer::default());
        assert_eq!(t.revision, Some(other.revision()), "another module");
        t.begin_frame(None, Wearer::default());
        assert_eq!(t.revision, None, "none");
    }

    /// Pictures scrolled past are not made before those in sight (the
    /// review's B25): a thousand asked for in one frame and ten others in
    /// the next, the ten are served first, the thousand taken out of what
    /// waits (they are asked for again if shown again).
    #[test]
    fn pictures_no_longer_asked_for_are_taken_out_of_the_queue() {
        let game = Arc::new(mg_rules::GameData::new(
            mg_resman::ResMan::new(),
            mg_tlk::Tlk::new(mg_core::Language::ENGLISH),
        ));
        let job = |i: u64| PictureJob {
            kept: (Pictured::Item(i), Wearer::default()),
            era: 0,
            parts: Vec::new(),
            module: Arc::default(),
            game: game.clone(),
        };
        let mut queue = PictureQueue::default();
        queue.jobs.extend((0..1000).map(job));
        // The next frame asks for ten others, and two of the thousand.
        let next: Vec<Kept> = [998, 999]
            .into_iter()
            .chain(1000..1010)
            .map(|i| (Pictured::Item(i), Wearer::default()))
            .collect();
        let asked: std::collections::HashSet<Kept> = next.iter().copied().collect();
        let gone = queue.keep(&asked);
        assert_eq!(gone.len(), 998);
        assert!(gone.iter().all(|k| !asked.contains(k)));
        queue.jobs.extend((1000..1010).map(job));
        let served: Vec<Kept> = queue.jobs.iter().map(|j| j.kept).collect();
        assert_eq!(served, next, "those asked for, in their order");
    }

    #[test]
    fn creature_part_pictures_keep_wide_numbers_and_independent_sides() {
        let body = Body { appearance: 6, gender: 1, phenotype: 301, colors: [2, 4, 6, 8] };
        for (i, (_, field, _)) in mg_rules::models::BODY_PARTS.iter().enumerate() {
            let look = body.with_part(field, 520).unwrap();
            assert_eq!(look.phenotype, 301);
            assert_eq!(look.colors, [2, 4, 6, 8]);
            assert_eq!(look.head, 0);
            assert_eq!(look.body_parts[i], 520);
            assert_eq!(look.body_parts.iter().filter(|&&n| n > 0).count(), 1);
        }
        let head = body.with_part("Appearance_Head", 710).unwrap();
        assert_eq!(head.head, 710);
        assert_eq!(head.body_parts, [0; 18]);
    }

    #[test]
    fn creature_part_pictures_omit_equipment_and_use_the_fallback_body() {
        let Some(root) = mg_testkit::nwn_root() else { return };
        let install = mg_resman::GameInstall::new(&root, None, "en");
        let app = Moonglow::new(Some(install), Box::new(crate::NoDialogs::default()));
        let game = app.game.as_deref().unwrap();
        let data = game.resman.get_named("nw_bandit001", ResType::UTC).unwrap();
        let mut utc = Gff::read(&data).unwrap().root;
        utc.set("Appearance_Type", mg_gff::Value::Word(6));
        utc.set("Phenotype", mg_gff::Value::Int(1));
        utc.set("Color_Tattoo1", mg_gff::Value::Byte(31));
        let chest = |c: &Struct| Pictured::BodyPart(Body::of(c), "BodyPart_Torso", 1);
        let key = chest(&utc);
        let (_, one) = pictured_look(&app, (key, Wearer::default())).unwrap();
        assert_eq!(one.parts.len(), 1);
        assert_eq!(one.parts[0].model, "pmh0_chest001");
        utc.set("Color_Tattoo1", mg_gff::Value::Byte(12));
        assert_ne!(key, chest(&utc));
        let (_, other) = pictured_look(&app, (chest(&utc), Wearer::default())).unwrap();
        assert_ne!(one.parts[0].colors, other.parts[0].colors);
    }

    /// A creature pictured in another appearance (its Appearance list,
    /// the Appearance Gallery) wears what it wears: the bandit's armor
    /// (torso 28) and longsword on a half-elf's body, not the bare body of
    /// a plain look.
    #[test]
    fn a_creature_in_another_appearance_wears_its_armor() {
        let Some(root) = mg_testkit::nwn_root() else {
            eprintln!("skipped: no game install");
            return;
        };
        let install = mg_resman::GameInstall::new(&root, None, "en");
        let mut app = Moonglow::new(Some(install), Box::new(crate::NoDialogs::default()));
        let game = app.game.clone().unwrap();
        let key = ResKey::parse("nw_bandit001", ResType::UTC).unwrap();
        let armor = ResKey::parse("nw_aarcl009", ResType::UTI).unwrap();
        let mut module = mg_module::Module::new();
        for k in [key, armor] {
            module.set(k, game.resman.get(&k).unwrap().into_owned());
        }
        app.ws = Some(Workspace::new(module));
        app.ws.as_mut().unwrap().doc(&key).unwrap();
        let rows = Thumbnails::creature(&mut app, key, &GffPath::root()).unwrap();
        // (appearance.2da row 4: a half-elf, a body of parts.)
        let (_, dressed) = pictured_look(&app, (rows.picture(4), Wearer::default())).unwrap();
        let models: Vec<&str> = dressed.parts.iter().map(|p| p.model.as_str()).collect();
        assert!(models.iter().any(|m| m.ends_with("_head001")), "the new body's head: {models:?}");
        assert!(models.iter().any(|m| m.ends_with("_chest028")), "the armor's torso: {models:?}");
        assert!(models.iter().any(|m| m.starts_with("wswls_")), "the sword: {models:?}");
        let (_, bare) = pictured_look(
            &app,
            (Pictured::Look(mg_preview::CreatureLook::new(4)), Wearer::default()),
        )
        .unwrap();
        assert!(bare.parts.iter().any(|p| p.model.ends_with("_chest001")), "a plain body's own");
        assert_ne!(dressed, bare);

        // An unsaved edit to the armor alone changes the next picture.
        let edit = mg_edit::Edit::SetField {
            key: armor,
            path: GffPath::root(),
            label: "ArmorPart_Torso".into(),
            value: Some(mg_gff::Value::Byte(1)),
        };
        app.ws.as_mut().unwrap().apply(mg_edit::Command::new("armor", vec![edit])).unwrap();
        let changed = Thumbnails::creature(&mut app, key, &GffPath::root()).unwrap();
        assert_ne!(rows, changed);
        let (_, now) = pictured_look(&app, (changed.picture(4), Wearer::default())).unwrap();
        assert!(now.parts.iter().any(|p| p.model.ends_with("_chest001")));

        // A file can already specify a part-based appearance but no
        // parts. Only this row would leave the creature unchanged.
        let edit = mg_edit::Edit::SetField {
            key,
            path: GffPath::root(),
            label: "Appearance_Type".into(),
            value: Some(mg_gff::Value::Word(4)),
        };
        app.ws.as_mut().unwrap().apply(mg_edit::Command::new("row", vec![edit])).unwrap();
        let missing = Thumbnails::creature(&mut app, key, &GffPath::root()).unwrap();
        assert_eq!(missing.picture(6), changed.picture(6));
        let (_, current) = pictured_look(&app, (missing.picture(4), Wearer::default())).unwrap();
        assert!(!current.parts.iter().any(|p| p.model.contains("_head")));
    }

    fn test_app_with_gpu(root: &std::path::Path) -> Option<Moonglow> {
        mg_testkit::gpu::hold();
        static STATE: std::sync::OnceLock<
            Option<(egui_wgpu::RenderState, Arc<mg_render::BuiltinCache>)>,
        > = std::sync::OnceLock::new();
        let (base, builtins) = STATE
            .get_or_init(|| {
                if mg_render::Gpu::headless().is_none() {
                    eprintln!("skipped: no GPU adapter");
                    return None;
                }
                let rs = egui_kittest::wgpu::create_render_state(
                    crate::graphics_setup(egui_kittest::wgpu::default_wgpu_setup()),
                    egui_wgpu::RendererOptions::PREDICTABLE,
                );
                Some((rs, Arc::new(mg_render::BuiltinCache::default())))
            })
            .as_ref()?;
        let mut rs = base.clone();
        let mut renderer = egui_wgpu::Renderer::new(
            &rs.device,
            rs.target_format,
            egui_wgpu::RendererOptions::PREDICTABLE,
        );
        renderer.callback_resources.insert(builtins.clone());
        rs.renderer = Arc::new(egui::epaint::mutex::RwLock::new(renderer));

        static TLK: mg_testkit::Shared<(std::path::PathBuf, String), Option<Arc<mg_tlk::Tlk>>> =
            mg_testkit::Shared::new();
        let install = mg_resman::GameInstall::new(root, None, "en");
        let rm = mg_testkit::shared_resman(&install).ok()?;
        let tlk = TLK.get(&(install.root.clone(), install.language.clone()), || {
            mg_rules::GameData::open_tlk(&install).ok().map(Arc::new)
        })?;
        let game = mg_rules::GameData::with_shared_tlk(rm, tlk);
        let mut app = Moonglow::new_with_game(
            Some(install),
            Some(game),
            Box::new(crate::NoDialogs::default()),
        );
        app.set_render_state(rs);
        Some(app)
    }

    /// With the Shaders switch on, a gallery's picture draws shiny water
    /// as the area view does, by the game's `fswater` through the
    /// pictures' framebuffer copies (a builder's report on 3.1.4: the
    /// pictures drew it with Moonglow's own pale water, with no copies to
    /// read). (A placeable's water, as the fountain's, is no shiny water:
    /// `fslit`, in the area as in its picture.)
    #[test]
    fn a_picture_s_water_is_drawn_as_the_area_view_draws_it() {
        let Some(root) = mg_testkit::nwn_root() else {
            eprintln!("skipped: no game install");
            return;
        };
        let Some(mut app) = test_app_with_gpu(&root) else { return };
        app.set_game_shaders(true);
        // A rural and a city water tile.
        for model in ["ttr01_b20_01", "tcn01_b02_01"] {
            let key = ResKey::parse(model, ResType::MDL).unwrap();
            let source = Source::Resource(key);
            let preview = preview_of(&app, &source).unwrap();
            app.viewport.as_mut().unwrap().renderer.game_programs = Some(Vec::new());
            let picture = draw_thumbnail(&mut app, Pictured::Tile(key, 0), &source, &preview);
            assert!(picture.is_some(), "{model}: drawn");
            let r = &app.viewport.as_ref().unwrap().renderer;
            let programs = r.game_programs.as_deref().unwrap_or_default();
            let fs: Vec<&str> = programs.iter().map(|p| p.fs.as_str()).collect();
            assert!(fs.contains(&"fswater"), "{model}: its water by fswater, not {fs:?}");
        }
    }

    /// The model viewer's Shadow switch is the viewer's alone (the owner's
    /// word, 2026-11-02): the pictures of the galleries, the palettes and
    /// a hovered row's preview are drawn as they were, pixel for pixel,
    /// with it on as with it off (a creature, a placeable, an item and a
    /// tile).
    #[test]
    fn the_shadow_switch_leaves_the_pictures_as_they_were() {
        let Some(root) = mg_testkit::nwn_root() else {
            eprintln!("skipped: no game install");
            return;
        };
        let Some(mut app) = test_app_with_gpu(&root) else { return };
        app.set_game_shaders(false);
        let pictures = [
            (ResKey::parse("nw_bandit001", ResType::UTC).unwrap(), false),
            (ResKey::parse("plc_a01", ResType::MDL).unwrap(), false),
            (ResKey::parse("nw_wswls001", ResType::UTI).unwrap(), false),
            (ResKey::parse("ttr01_a01_01", ResType::MDL).unwrap(), true),
        ];
        for (key, tile) in pictures {
            let source = Source::Resource(key);
            let preview = preview_of(&app, &source).unwrap();
            let pictured = if tile { Pictured::Tile(key, 0) } else { Pictured::Resource(key) };
            let mut drawn = Vec::new();
            for on in [false, true] {
                app.settings.model_shadows = Some(on);
                let (texture, _) = draw_thumbnail(&mut app, pictured, &source, &preview)
                    .unwrap_or_else(|| panic!("{key}: drawn"));
                drawn.push(app.viewport.as_ref().unwrap().gpu.read_rgba(&texture).data);
            }
            assert!(drawn[0].iter().any(|&b| b > 0), "{key}: a picture");
            assert!(drawn[0] == drawn[1], "{key}: the same with the Shadow switch on");
        }
    }

    /// A skybox is pictured from inside, toward its horizon, as an area's
    /// view draws it (Select Sky Box): every model of the game's
    /// skyboxes.2da is drawn, fills its picture (no background left
    /// showing), and each differs from the others; the day's sky is
    /// lighter than the night's. With the game's shaders and Moonglow's
    /// own; drawn at once, and as the window draws it, its models and
    /// textures read apart (`background_jobs`), the same picture. The
    /// pictures are written to `target/test-output/sky-pictures/`.
    #[test]
    fn a_skybox_is_pictured_from_inside_toward_its_horizon() {
        let Some(root) = mg_testkit::nwn_root() else {
            eprintln!("skipped: no game install");
            return;
        };
        let Some(mut app) = test_app_with_gpu(&root) else { return };
        let ctx = egui::Context::default();
        let dir = mg_testkit::scratch_dir("sky-pictures");
        let models =
            ["sky_001", "skyn_001", "ssky_001", "dsky_001", "wsky_001", "isky_001", "skybl_001"];
        let brightness = |p: &mg_image::Rgba| p.data.iter().map(|&b| u64::from(b)).sum::<u64>();
        for shaders in [true, false] {
            app.set_game_shaders(shaders);
            let mut drawn = Vec::new();
            for model in models {
                let key = ResKey::parse(model, ResType::MDL).unwrap();
                let source = Source::Resource(key);
                let preview = preview_of(&app, &source).unwrap();
                app.background_jobs = false;
                let (texture, _) = draw_thumbnail(&mut app, Pictured::Sky(key), &source, &preview)
                    .unwrap_or_else(|| panic!("{model}: drawn"));
                let rgba = app.viewport.as_ref().unwrap().gpu.read_rgba(&texture);
                // As the window makes it: read apart, drawn once all is read.
                app.background_jobs = true;
                app.thumbnails.forget(app.viewport.as_ref());
                let kept = (Pictured::Sky(key), Wearer::default());
                let started = std::time::Instant::now();
                while app.thumbnails.get(Pictured::Sky(key)).is_none() {
                    assert!(started.elapsed().as_secs() < 60, "{model}: made apart in time");
                    make_thumbnails(&mut app, &ctx);
                    std::thread::sleep(std::time::Duration::from_millis(2));
                }
                let made = app.thumbnails.pictures.get(&kept).unwrap();
                let (texture, _) = made.picture.as_ref().expect("made apart");
                let apart = app.viewport.as_ref().unwrap().gpu.read_rgba(texture);
                assert!(rgba.data == apart.data, "{model} (shaders {shaders}): the same apart");
                let name = format!("{model}{}.png", if shaders { "" } else { "-own" });
                let (w, h) = (rgba.width, rgba.height);
                image::RgbaImage::from_raw(w, h, rgba.data.clone())
                    .unwrap()
                    .save(dir.join(name))
                    .unwrap();
                drawn.push((model, rgba));
            }
            for (model, p) in &drawn {
                let background = p.data.chunks(4).filter(|c| c[..3] == [41, 46, 54]).count();
                assert!(background * 100 < p.data.len() / 4, "{model}: the sky fills its picture");
            }
            for (i, (a, p)) in drawn.iter().enumerate() {
                for (b, q) in &drawn[i + 1..] {
                    assert!(p.data != q.data, "{a} and {b}: told apart");
                }
            }
            assert!(brightness(&drawn[0].1) > brightness(&drawn[1].1) * 3 / 2, "day over night");
        }
        drop(app);
    }

    /// A placeable is pictured and previewed from its front, −Y: the side
    /// the game client shows at Bearing 0 seen from the south and Aurora's
    /// Placeable Properties pictures (the owner's report, 2026-11-29: the
    /// palette's thrones and chairs showed their backs). Its blueprint's
    /// picture, its appearance's (a placeables.2da row's model) and its
    /// Preview; a creature still from +Y, the way it faces.
    #[test]
    fn a_placeable_is_pictured_from_its_front() {
        let Some(root) = mg_testkit::nwn_root() else {
            eprintln!("skipped: no game install");
            return;
        };
        let Some(app) = test_app_with_gpu(&root) else { return };
        // (Where the camera is, seen from the model: +1 on its +Y side.)
        let side = |yaw: f32| yaw.sin();
        let utp = |r: &str| ResKey::parse(r, ResType::UTP).unwrap();
        let mdl = |r: &str| ResKey::parse(r, ResType::MDL).unwrap();
        // Thrones good, evil and of wood, the big chair: each has a back
        // that hides its seat (Aurora's pictures, the client's).
        let cases = [
            (Pictured::Resource(utp("plc_thronegood")), Source::Resource(utp("plc_thronegood"))),
            (Pictured::Resource(utp("plc_throneevil")), Source::Resource(utp("plc_throneevil"))),
            (Pictured::Placeable(mdl("plc_x0_thw")), Source::Resource(mdl("plc_x0_thw"))),
            (Pictured::Placeable(mdl("plc_x0_chb")), Source::Resource(mdl("plc_x0_chb"))),
        ];
        for (key, source) in &cases {
            let preview = preview_of(&app, source).unwrap();
            let composed = compose(&app, source, &preview).unwrap();
            let yaw = thumbnail_yaw(*key, source, &composed, false);
            assert!(side(yaw) < -0.5, "{key:?}: pictured from its front, −Y, not yaw {yaw}");
        }
        for r in ["plc_thronegood", "plc_throneevil"] {
            let source = Source::Resource(utp(r));
            let view = ModelView::open(&app, &source);
            assert!(side(view.orbit.yaw) < -0.5, "{r}: the Preview from its front");
        }
        let creature = Source::Resource(ResKey::parse("nw_bandit001", ResType::UTC).unwrap());
        let view = ModelView::open(&app, &creature);
        assert!(side(view.orbit.yaw) > 0.5, "a creature from +Y, the way it faces");
        let preview = preview_of(&app, &creature).unwrap();
        let composed = compose(&app, &creature, &preview).unwrap();
        let key = Pictured::Resource(ResKey::parse("nw_bandit001", ResType::UTC).unwrap());
        assert!(side(thumbnail_yaw(key, &creature, &composed, false)) > 0.5, "its picture too");
    }

    /// A long plank's points (6 m along x, 0.3 by 0.4 m), every vertex of
    /// a mesh of `n` along it, about its middle.
    fn plank(n: usize) -> Vec<Vec3> {
        (0..n)
            .map(|i| {
                let t = i as f32 / (n - 1).max(1) as f32;
                let corner = i % 4;
                let y = if corner & 1 == 0 { -0.15 } else { 0.15 };
                let z = if corner & 2 == 0 { 0.0 } else { 0.4 };
                Vec3::new(-3.0 + 6.0 * t, y, z)
            })
            .collect()
    }

    /// M5's W8 (the owner's rulings "preview turn: a" and "fit: b"): the
    /// fit holds every point inside the picture at every yaw at the pitch
    /// it is made for, in a tall picture and a wide one, and comes near the
    /// picture's edge at some yaw (no larger than it needs); it is the fit
    /// of the hull's corners alone (the same for the points inside them).
    #[test]
    fn the_fit_holds_the_points_at_every_turn() {
        let points = plank(400);
        let target = Vec3::new(0.0, 0.0, 0.2);
        let corners: Vec<Vec3> = [-3.0f32, 3.0]
            .iter()
            .flat_map(|x| {
                [(-0.15f32, 0.0f32), (0.15, 0.0), (-0.15, 0.4), (0.15, 0.4)]
                    .map(|(y, z)| Vec3::new(*x, y, z))
            })
            .collect();
        for pitch in [-0.8f32, 0.0, 0.35, 20f32.to_radians(), 1.2] {
            let fit = Fit::of(target, &points, pitch);
            for aspect in [319.0 / 864.0, 906.0 / 631.0, 1.0] {
                let d = fit.distance(aspect);
                let corners_d = Fit::of(target, &corners, pitch).distance(aspect);
                assert!(
                    (d - corners_d).abs() < 1e-3,
                    "{pitch} {aspect}: {d} by every point, {corners_d} by the corners"
                );
                let mut most = 0f32;
                for y in 0..144 {
                    let yaw = y as f32 * 2.5f32.to_radians() + 0.01;
                    let camera = Orbit { target, yaw, pitch, distance: d }.camera();
                    for c in &corners {
                        let at = mg_area::pick::project(&camera, aspect, *c).expect("in front");
                        let inside = (0.0..=1.0).contains(&at.x) && (0.0..=1.0).contains(&at.y);
                        assert!(inside, "{aspect}: yaw {yaw}, pitch {pitch}: {c} at {at}");
                        most = most.max((2.0 * at.x - 1.0).abs().max((2.0 * at.y - 1.0).abs()));
                    }
                }
                assert!(most > 0.9, "{pitch} {aspect}: larger than it needs, nearest {most}");
            }
        }
    }

    /// What framing costs (M5's W8, review D's 1.7 ms for 50,000 points
    /// fitted every frame of a dock's drag): made once from the points,
    /// then a picture of another shape fitted from what was kept. By hand:
    /// `cargo test -p mg-ui --release --lib -- fit_costs --ignored --nocapture`.
    #[test]
    #[ignore]
    fn fit_costs() {
        let points = plank(50_000);
        let target = Vec3::new(0.0, 0.0, 0.2);
        let started = std::time::Instant::now();
        let fit = Fit::of(target, &points, 0.35);
        let made = started.elapsed();
        let started = std::time::Instant::now();
        let mut sum = 0.0;
        for i in 0..10_000 {
            sum += fit.distance(0.3 + i as f32 * 1e-4);
        }
        let shaped = started.elapsed() / 10_000;
        println!("made from 50,000 points: {made:?}; a shape fitted from it: {shaped:?} ({sum})");
    }
}
