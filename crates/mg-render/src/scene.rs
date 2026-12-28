//! What to draw: model instances, lights, the area light and fog, and the
//! camera looking at them. Z is up, as in the game.

use std::sync::Arc;

use glam::{Mat4, Vec3};

use crate::model::GpuModel;

/// A placed model.
#[derive(Debug, Clone)]
pub struct Instance {
    pub model: Arc<GpuModel>,
    pub transform: Mat4,
    /// Model-space node transforms (a pose); `None` for the rest pose.
    pub pose: Option<Arc<Vec<Mat4>>>,
    /// What animations and dangly meshes change in the meshes; `None` for
    /// the model's own values.
    pub state: Option<Arc<MeshState>>,
    /// The object's environment map (appearance.2da `ENVMAP`, resolved):
    /// meshes whose texture names none reflect it, their texture alpha
    /// being the reflectivity. `None`: only what textures ask for.
    pub env_map: Option<String>,
    /// `env_map` is what the object's own `default` comes to (a
    /// placeable's `Reflection` `default` is `chrome1`, whatever the
    /// area's): a mesh whose texture says `envmaptexture default` reflects
    /// the area's map instead, as it does on an object whose map is
    /// `default` or none; only a map the object names is taken over the
    /// area's (read from the client: `program_choice_in_the_client` in
    /// `client_render.rs`, `MG_LYING_ENVD=1` with `MG_REFLECTION`
    /// `default` and `plc_g_env`).
    pub env_map_default: bool,
    /// Disable environment reflections on this part, including maps its
    /// material requests. Reflection masks stay solid. Ordinary texture
    /// transparency and the part's own opacity still apply.
    ///
    /// For a multipart creature set this on each of its instances. Leave
    /// `env_map` in place so the renderer can recognize its masks.
    pub suppress_reflections: bool,
    /// Colours for PLT textures by layer (skin, hair, metal 1 and 2, cloth
    /// 1 and 2, leather 1 and 2, tattoo 1 and 2); `None`: colour 0.
    pub plt_colors: Option<[u8; 10]>,
    /// Texture names to use instead of the model's (lower case); under the
    /// empty name, the texture of meshes that name none. Moonglow's own
    /// renames (a part's own PLT, a tile's replacement), each slot by
    /// name; the object's own replacements are [`Instance::replaced`].
    pub textures: Option<Arc<std::collections::HashMap<String, String>>>,
    /// The object's texture replacements (EE's `ReplaceObjectTexture`,
    /// saved as `TextureReplace`; lower case, old → new), applied as the
    /// game applies them (GitHub issue 59): to the mesh's own bitmap
    /// alone, the new name taken as a material first, a material named
    /// like the bitmap winning over a picture put in its place, and a
    /// `materialname` material lost. Applied before [`Instance::textures`].
    pub replaced: Option<Arc<std::collections::HashMap<String, String>>>,
    /// How opaque the whole instance is (each mesh's alpha times this):
    /// below 1, see-through, as a blueprint about to be placed.
    pub opacity: f32,
    /// Drawn in its own colours (its texture's and its material's),
    /// whatever the scene's light: an editor's marker (a waypoint's flag),
    /// which must tell apart in a dark area.
    pub unlit: bool,
    /// A tile of an area: the meshes of its model that turn their texture
    /// with them (`rotatetexture 1`, the tilesets' ground) have it turned
    /// by the tile's orientation, through the game's `m_texture` (read
    /// from the client: `program_choice_in_the_client` in
    /// `client_render.rs`). A placeable's are not, however it is turned.
    pub tile: bool,
    /// Static scenery eligible for a [`Scene::cutaway`] alongside the tiles.
    /// Independent of [`Instance::receives_shadows`]. Off by default.
    pub static_placeable: bool,
    /// An area's grass (the tufts the editor grows on its tiles'
    /// walkmesh): the game draws it with `vsgrass`/`fsgrass`, lit at its
    /// corners (read from the client: `surfaces_in_the_client` in
    /// `client_render.rs`).
    pub grass: bool,
    /// The sun's and moon's shadows fall on it ([`Scene::shadows`]): the
    /// client darkens an area's tiles and its static placeables alone,
    /// not what moves (a dynamic placeable, a door, a creature), read
    /// from its pictures (`shadows_look` in `client_render.rs`).
    pub receives_shadows: bool,
    /// Its meshes flagged `shadow` cast shadows (with `render 0` meshes
    /// that only do): on, unless it is a marker, see-through or grass.
    pub casts_shadows: bool,
    /// It casts a shadow from each casting light that reaches it
    /// ([`Scene::light_shadows`]): a creature, as the client's do where
    /// the area has no sun or moon shadows at the time. Its own switch,
    /// whatever [`Instance::casts_shadows`] says (its meshes flagged
    /// `shadow`, solid, cast).
    pub casts_light_shadows: bool,
    /// Of [`Instance::casts_light_shadows`], one capped at High: a
    /// placeable or a door, of which only the
    /// [`crate::MAX_CAPPED_LIGHT_SHADOWS`] nearest each casting light cast
    /// its shadow with the stencil volumes (the owner's ruling of
    /// 2026-11-28, "high cost for placeables: cap"; Fast casts every one;
    /// whether the client does is not settled). A creature is not, unless
    /// the renderer caps them too, a budget of their own
    /// ([`crate::Renderer::cap_creature_light_shadows`], Moonglow
    /// Client's).
    pub light_shadow_capped: bool,
    /// The object it is a part of, where an object is drawn as several
    /// instances (a creature made of body parts, with what it wears and
    /// holds): those of one number are one object, the first of them in
    /// the scene its base (where it stands), and cast one shadow from one
    /// light ([`Scene::light_shadows`]). `None`: an object by itself.
    pub object: Option<u32>,
    /// Its meshes' material ambient and diffuse (linear) in place of their
    /// own: the tile border past an area's edge, which the client draws
    /// in half the sun's diffuse color (`mg_area::border::material`).
    pub material: Option<Vec3>,
    /// Values its materials' programs take in place of their MTRs'
    /// parameters, as a script sets them on one object
    /// (`SetMaterialShaderUniformInt`, `…Vec4`; the object's `Material`
    /// keeps them) and a placeable's tint (`mg_rules::tint`), in the order
    /// they are set: a later one wins. Drawn by the game's shaders alone.
    pub material_values: Option<Arc<[mg_image::mtr::MaterialValue]>>,
}

impl Instance {
    /// An instance in its rest pose.
    pub fn new(model: Arc<GpuModel>, transform: Mat4) -> Instance {
        Instance {
            model,
            transform,
            pose: None,
            state: None,
            env_map: None,
            env_map_default: false,
            suppress_reflections: false,
            plt_colors: None,
            textures: None,
            replaced: None,
            opacity: 1.0,
            unlit: false,
            tile: false,
            static_placeable: false,
            grass: false,
            receives_shadows: false,
            casts_shadows: true,
            casts_light_shadows: false,
            light_shadow_capped: false,
            object: None,
            material: None,
            material_values: None,
        }
    }
}

/// Per mesh of a [`GpuModel`] (same order): values that replace the
/// model's own at a moment.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MeshState {
    pub meshes: Vec<MeshOverride>,
}

/// A mesh's replaced values.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MeshOverride {
    pub alpha: Option<f32>,
    pub selfillum: Option<Vec3>,
    /// Not drawn, but casting its shadow still: a tile's roofs and upper
    /// walls left out by Fade Geometry, whose shadows the game's still
    /// casts (the faded meshes cast in the client as the others).
    pub hidden: bool,
    /// Vertices (animated or dangly meshes), in the mesh's own order.
    pub vertices: Option<Vec<crate::model::Vertex>>,
}

impl MeshState {
    /// Nothing replaced, for `model`.
    pub fn new(model: &GpuModel) -> MeshState {
        MeshState { meshes: vec![MeshOverride::default(); model.meshes.len()] }
    }
}

/// A point light, as the game uploads it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointLight {
    pub position: Vec3,
    /// Linear colour, at most 1 per channel.
    pub color: Vec3,
    /// The distance where the light ends, in meters, at the default
    /// cutoff multiplier. [`Scene::lighting`] scales it for this frame.
    pub cutoff: f32,
    pub ambient_only: bool,
    /// 1 (highest) to 5: which lights are kept at the draw limit.
    pub priority: u32,
    /// A creature's shadow can be cast from it ([`Scene::light_shadows`]):
    /// a light node flagged `shadow` of a radius of 10 m or more (the
    /// tiles' flames, radius 7, cast none in the client; a placeable's
    /// `LightColor` light, 10, does).
    pub casts_shadows: bool,
    /// How far above the light its shadows are cast from, metres (its
    /// node's `verticaldisplacement`: a placeable's light, 3, casts
    /// shorter shadows than one from where it is, as the client's).
    pub shadow_lift: f32,
    /// How far from where its shadows are cast from they reach, metres:
    /// its node's `shadowradius` (its radius where it has none; a
    /// placeable's light, 15). A shadow ends where that place is this far
    /// away, and fades towards there ([`light_shadow_fall`]).
    pub shadow_radius: f32,
    /// The object it is a light of ([`Instance::object`]: a lamp post's
    /// placeable), which casts no shadow from it, as in the client
    /// (`batch10_casting_lights`' `kinds`); `None` for none.
    pub object: Option<u32>,
}

/// How dark a light's shadow is at `at`, as a share of the area's shadow
/// opacity: the light's shadows cast from `source` (lifted by its
/// `verticaldisplacement`), `shadow_radius` its node's `shadowradius`.
/// The client lays a shadow of a light by its `d` metres from the light
/// along the ground, `(√(r² − h²) − d) / r`, `h` the source's height over
/// `at`: as dark at once in a bright area as in a dim one, and whatever
/// the light's color or radius (`batch6_lamp_shadow_levels`, the findings:
/// "A light's shadow fades with the distance along the ground"). It ends
/// where the source is `r` away, where the client's volumes end. `d`
/// is taken over the client's plane, a fan of [`SHADOW_FAN`] triangles
/// about the light, its alpha worked out at their corners and blended
/// between ([`fan_distance`]).
pub fn light_shadow_fall(source: Vec3, shadow_radius: f32, at: Vec3) -> f32 {
    let h = source.z - at.z;
    let edge = (shadow_radius * shadow_radius - h * h).max(0.0).sqrt();
    let d = fan_distance((at - source).truncate());
    ((edge - d) / shadow_radius.max(1e-3)).clamp(0.0, 1.0)
}

/// How many triangles the client's plane under a light's shadows has, a
/// fan about the light, their corners east of it and every 40 degrees on
/// (`batch10_plane_world`: the plane's alpha is flat over each, in the
/// world, whichever way the lamp and the camera are turned).
pub const SHADOW_FAN: u32 = 9;

/// The distance along the ground of a place `v` from the light, as the
/// client's plane has it: blended between its fan's corners, each its
/// own distance, so that between two the distance is longer than the
/// straight one by as much as `1 / cos 20°` (the plane's triangle the
/// place is in, its middle's direction).
pub fn fan_distance(v: glam::Vec2) -> f32 {
    let w = std::f32::consts::TAU / SHADOW_FAN as f32;
    let middle = ((v.y.atan2(v.x) / w).floor() + 0.5) * w;
    v.dot(glam::Vec2::from_angle(middle)) / (w * 0.5).cos()
}

/// How many placeables and doors ([`Instance::light_shadow_capped`]) cast
/// each casting light's shadow at High, the nearest it: the owner's
/// ruling of 2026-11-28, "high cost for placeables: cap" (Fast casts
/// every one in reach; whether the client does is not settled). Six from
/// frame_perf's `lamps` (three lamps chosen by night, 100 armoires by
/// each, 3440×1440, 4× MSAA, close up): their shadows 0.7 to 1.1 ms at High, 1.25 to 1.6
/// with eight, 11 uncapped. As many creatures besides, where the renderer
/// caps them ([`crate::Renderer::cap_creature_light_shadows`]).
pub const MAX_CAPPED_LIGHT_SHADOWS: usize = 6;

/// The least radius of a light a creature's shadow is cast from.
pub const SHADOW_LIGHT_RADIUS: f32 = 10.0;

/// The game's `cutoff-range-multiplier` setting.
pub const CUTOFF_RANGE_MULTIPLIER: f32 = 2.0;

impl PointLight {
    /// A light from a model's (or lightcolor.2da's) colour and radius, the
    /// way the game converts them (checked against its uniforms): a colour
    /// brighter than 1 is scaled down to a largest channel of 1 and reaches
    /// that much further instead; the colour is then linearised.
    pub fn new(
        position: Vec3,
        color: Vec3,
        radius: f32,
        ambient_only: bool,
        priority: u32,
    ) -> Self {
        let intensity = color.max_element().max(1.0);
        PointLight {
            position,
            color: (color / intensity).max(Vec3::ZERO).powf(2.2),
            cutoff: radius * CUTOFF_RANGE_MULTIPLIER * intensity,
            ambient_only,
            priority,
            casts_shadows: false,
            shadow_lift: 0.0,
            shadow_radius: radius,
            object: None,
        }
    }

    /// This light, casting creatures' shadows where `shadow` (its node's
    /// flag) and its `radius` is [`SHADOW_LIGHT_RADIUS`] or more, from
    /// `lift` metres above it, out to `shadow_radius` from there.
    pub fn casting(self, shadow: bool, radius: f32, lift: f32, shadow_radius: f32) -> Self {
        let casts_shadows = shadow && radius >= SHADOW_LIGHT_RADIUS;
        PointLight { casts_shadows, shadow_lift: lift, shadow_radius, ..self }
    }
}

/// The sun or moon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AreaLight {
    /// Linear colours.
    pub ambient: Vec3,
    pub diffuse: Vec3,
    /// World-space direction towards the light.
    pub direction: Vec3,
}

impl AreaLight {
    /// An area light from ARE colours (0xBBGGRR, gamma space).
    pub fn from_are(ambient: u32, diffuse: u32, direction: Vec3) -> AreaLight {
        AreaLight { ambient: bgr_linear(ambient), diffuse: bgr_linear(diffuse), direction }
    }
}

impl Default for AreaLight {
    /// A neutral daylight for previews: the game's default sun direction
    /// (towards 4000, 4500, 7000).
    fn default() -> AreaLight {
        AreaLight {
            ambient: Vec3::splat(0.35_f32.powf(2.2)),
            diffuse: Vec3::splat(0.85_f32.powf(2.2)),
            direction: Vec3::new(4000.0, 4500.0, 7000.0).normalize(),
        }
    }
}

/// An ARE colour (0x00BBGGRR) in linear space.
pub fn bgr_linear(c: u32) -> Vec3 {
    let ch = |shift: u32| (((c >> shift) & 0xFF) as f32 / 255.0).powf(2.2);
    Vec3::new(ch(0), ch(8), ch(16))
}

/// The sun's or moon's shadows over a scene (or the lights'), as the game's shadow plane
/// lays them (`docs/research/notes_shaders.md` §G): what the area light
/// ([`Scene::area`], its direction) shades of what receives them
/// ([`Instance::receives_shadows`]) is darkened, black laid over it as
/// much as the area's Shadow Opacity says, less towards the top of the
/// screen (the plane's fade) and in fog.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SunShadows {
    /// The area's `ShadowOpacity`, 0 to 1.
    pub opacity: f32,
    /// Where the fade of the shadows up the screen ends: the area's fog
    /// clip distance (`FogClipDist`), as the client's fog is always on.
    pub fade_limit: f32,
}

/// Linear fog by view depth, blended in gamma space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fog {
    pub start: f32,
    pub end: f32,
    /// Gamma space.
    pub color: Vec3,
}

/// Everything drawn in one frame.
#[derive(Debug, Clone, Default)]
pub struct Scene {
    pub instances: Vec<Instance>,
    /// Open foreground walls for this picture. `None` shows everything.
    pub cutaway: Option<crate::Cutaway>,
    pub lights: Vec<PointLight>,
    /// Independent controls for this view. None preserves the original
    /// 32 lights per mesh and includes all reaching lights in particle
    /// tint. With settings, the limit applies to both.
    pub lighting: Option<crate::Lighting>,
    pub area: AreaLight,
    pub fog: Option<Fog>,
    /// Clear colour, gamma space.
    pub background: [f32; 3],
    /// Particle quads, drawn after the meshes.
    pub particles: Vec<crate::particles::ParticleBatch>,
    /// The area's environment map (the tileset's `EnvMap`), for textures
    /// asking for `default`; `chrome1` when `None`.
    pub env_map: Option<String>,
    /// The skybox: drawn around the camera (about its eye, from the height
    /// its own transform puts it at: the ground where the camera looks, as
    /// the client stands it there, `mg_area::View::ground`), behind
    /// everything, unlit and without fog.
    pub sky: Option<Instance>,
    /// The game's `skyfade1` over the sky's lower part, with the colour it
    /// lays over it (gamma: the area's fog colour) as much as its texture
    /// is white.
    pub sky_fade: Option<(Instance, Vec3)>,
    /// Lines drawn after the meshes, hidden behind them (the area's tile
    /// grid), a pixel wide.
    pub lines: Vec<Line>,
    /// Lines drawn many times over, after [`Scene::lines`] and as they are:
    /// each shape's copies (an area's Sound Ranges, a dotted sphere for
    /// each distance), its lines sent to the GPU once and only the copies
    /// each frame.
    pub line_shapes: Vec<LineShape>,
    /// Translucent flat shapes laid before the lines, after the meshes and
    /// the particles (the area view's, and Moonglow Client's, floor
    /// highlight under the pointer): hidden behind what is nearer, writing
    /// no depth, so the lines over them and what is drawn after them show.
    /// Each fill's triangles are sent to the GPU once, while it is drawn.
    pub fills: Vec<Fill>,
    /// Boxes drawn over the whole picture, after everything else and
    /// with no depth test (the area view's object and selection boxes):
    /// the unit cube's edges sent to the GPU once and only the copies
    /// each frame, every copy's edge under every copy's line.
    pub boxes: Vec<BoxCopy>,
    /// Lines drawn over the whole picture after the boxes, as their lines
    /// are (no depth test, screen pixels wide): each outline's lines sent
    /// to the GPU once, while it is drawn (the area view's tiles
    /// selected, along the ground).
    pub outlines: Vec<Outline>,
    /// Seconds, for what moves by itself: the game's water ripples, and
    /// the game's shaders' clock (`worldtimerTimeOfDay`,
    /// `sceneCurrentFrame`: wind-swayed grass, flowing water).
    pub time: f32,
    /// What the game's shaders read of the area besides its light.
    pub environment: Environment,
    /// The area light's shadows; `None`: none.
    pub shadows: Option<SunShadows>,
    /// The shadows cast from point lights (each object whose instances
    /// [`Instance::casts_light_shadows`] casts one from each casting light
    /// that reaches it, [`Scene::light_shadows_by_day`] saying how many
    /// cast: [`Instance::object`]), as dark as these say; `None`: none.
    pub light_shadows: Option<SunShadows>,
    /// By day: then one light casts the creatures' shadows, the nearest
    /// the camera's target; by night the three nearest, as the client's
    /// (its `max-casting-lights` by night; `batch10_casting_lights`).
    pub light_shadows_by_day: bool,
}

/// What the game's shaders read of an area besides its light
/// (`docs/research/notes_shaders.md` §B.4): its flags, its wind and its
/// weather. Nothing of it changes what Moonglow's own shader draws.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Environment {
    /// `areaFlags`, the ARE's `Flags`: 1 interior, 2 underground, 4
    /// natural.
    pub flags: u32,
    /// `areaGlobalWind`: its length squared 1 for a medium wind, 4 for a
    /// strong one.
    pub wind: Vec3,
    /// `areaWeatherType`: 0 clear, 1 rain, 2 snow.
    pub weather: u8,
    /// `areaWeatherDensity`.
    pub weather_density: f32,
    /// The module's clock (`moduleHour`, `moduleDawnHour`…).
    pub clock: ModuleClock,
    /// The script uniforms (`scriptableFloat1`…, `scriptableInt1`…,
    /// `scriptableVec1`…) a script sets for the player who sees the scene:
    /// zero unless there is a source for one (a client's, as the server
    /// sent them; in the editor, an area's wallpaper tint, `mg_rules::tint`).
    pub script: ScriptUniforms,
}

/// How many of each kind of script uniform the game has: 16 floats, 16
/// ints and 16 vectors (`SHADER_UNIFORM_1` to `SHADER_UNIFORM_16`).
pub const SCRIPT_UNIFORMS: usize = 16;

/// The values NWScript's `SetShaderUniformFloat`, `SetShaderUniformInt`
/// and `SetShaderUniformVec` set for one player (the server sends them to
/// that player's client, messages 56.1 to 56.3), which the game hands to
/// every shader that player's client runs: the game's `inc_scriptable`
/// declares them as loose uniforms, `uniform float scriptableFloat1` to
/// `scriptableFloat16`, `uniform int scriptableInt1` to `scriptableInt16`
/// and `uniform vec4 scriptableVec1` to `scriptableVec16`. The base game
/// reads none of them; a module's custom shaders do (an MTR's
/// `customshaderVS` and `customshaderFS` pair that includes
/// `inc_scriptable` or declares the names itself).
///
/// A script's index (`SHADER_UNIFORM_1`, 0, to `SHADER_UNIFORM_16`, 15)
/// is the place here: index 0 is `scriptableFloat1`. Each starts at zero,
/// as the client has them before a script sets one, and keeps its value
/// until it is set again (the game doesn't keep them over a rejoin: a
/// module sets them again then). Only the game's own programs read them
/// (the Shaders switch on); Moonglow's own WGSL shaders don't.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ScriptUniforms {
    /// `scriptableFloat1` to `scriptableFloat16`.
    pub floats: [f32; SCRIPT_UNIFORMS],
    /// `scriptableInt1` to `scriptableInt16`.
    pub ints: [i32; SCRIPT_UNIFORMS],
    /// `scriptableVec1` to `scriptableVec16` (x, y, z, w).
    pub vecs: [[f32; 4]; SCRIPT_UNIFORMS],
}

impl ScriptUniforms {
    /// `SetShaderUniformFloat(player, index, value)`: whether `index` is
    /// one of the game's (0 to 15); one past them changes nothing.
    pub fn set_float(&mut self, index: usize, value: f32) -> bool {
        self.floats.get_mut(index).map(|v| *v = value).is_some()
    }

    /// `SetShaderUniformInt(player, index, value)`: whether `index` is one
    /// of the game's (0 to 15); one past them changes nothing.
    pub fn set_int(&mut self, index: usize, value: i32) -> bool {
        self.ints.get_mut(index).map(|v| *v = value).is_some()
    }

    /// `SetShaderUniformVec(player, index, x, y, z, w)`: whether `index`
    /// is one of the game's (0 to 15); one past them changes nothing.
    pub fn set_vec(&mut self, index: usize, value: [f32; 4]) -> bool {
        self.vecs.get_mut(index).map(|v| *v = value).is_some()
    }

    /// `scriptableFloat<index + 1>`; zero past the game's.
    pub fn float(&self, index: usize) -> f32 {
        self.floats.get(index).copied().unwrap_or(0.0)
    }

    /// `scriptableInt<index + 1>`; zero past the game's.
    pub fn int(&self, index: usize) -> i32 {
        self.ints.get(index).copied().unwrap_or(0)
    }

    /// `scriptableVec<index + 1>`; zero past the game's.
    pub fn vec(&self, index: usize) -> [f32; 4] {
        self.vecs.get(index).copied().unwrap_or([0.0; 4])
    }
}

/// The module's clock as the game's shaders read it (`moduleHour`,
/// `moduleMinutesPerHour`, `moduleDawnHour`, `moduleDuskHour`,
/// `moduleDay`, `moduleMonth`, `moduleYear`): the module.ifo's starting
/// hour, day, month and year, its minutes an hour and its dawn and dusk
/// (read back from the client as it starts a module:
/// `program_choice_in_the_client` in `client_render.rs`). The editor's
/// clock doesn't run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModuleClock {
    pub hour: u32,
    pub minutes_per_hour: u32,
    pub dawn: u32,
    pub dusk: u32,
    pub day: u32,
    pub month: u32,
    pub year: u32,
}

impl Default for ModuleClock {
    /// No module's: noon of a day of two minutes an hour, dawn at 6, dusk
    /// at 18 (the toolset's new module's).
    fn default() -> Self {
        ModuleClock {
            hour: 12,
            minutes_per_hour: 2,
            dawn: 6,
            dusk: 18,
            day: 1,
            month: 1,
            year: 1372,
        }
    }
}

impl Environment {
    /// An area's, from its ARE's `Flags` and `WindPower` (0 none, 1
    /// medium, 2 strong). Its weather is clear: the game rolls it from the
    /// ARE's chances as it runs, and the editor runs none.
    pub fn from_are(flags: u32, wind_power: i64) -> Environment {
        Environment {
            flags,
            wind: wind(wind_power),
            weather: 0,
            weather_density: 0.0,
            clock: ModuleClock::default(),
            script: ScriptUniforms::default(),
        }
    }
}

/// `areaGlobalWind` for an ARE's `WindPower`: none, (0.707, 0.707, 0) and
/// (1.414, 1.414, 0), as The Domains of Dread's wind shaders give the
/// toolset's three (their comments, `shd_windgrass_vs`; a length squared of
/// 1 and 4, as notes §B.4 has it), and as the client uploads it (a strong
/// wind read back: `program_choice_in_the_client` in `client_render.rs`).
pub fn wind(power: i64) -> Vec3 {
    let along = std::f32::consts::FRAC_1_SQRT_2 * power.clamp(0, 2) as f32;
    Vec3::new(along, along, 0.0)
}

/// A line in the scene ([`Scene::lines`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    pub from: Vec3,
    pub to: Vec3,
    /// Gamma-space colour and alpha.
    pub color: [f32; 4],
}

/// Lines drawn many times over ([`Scene::line_shapes`]): the same lines,
/// moved and scaled, in each copy's colour. The renderer keeps a shape's
/// lines on the GPU while the shape is drawn, known by its `lines` (the
/// same `Arc` from frame to frame): only the copies are sent each frame.
#[derive(Debug, Clone)]
pub struct LineShape {
    /// The lines' ends, about the origin.
    pub lines: Arc<[[Vec3; 2]]>,
    pub copies: Vec<LineCopy>,
}

/// One of a [`LineShape`]'s copies: each end at `offset + end * scale`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineCopy {
    pub offset: Vec3,
    pub scale: f32,
    /// Gamma-space colour and alpha.
    pub color: [f32; 4],
}

/// A flat translucent shape ([`Scene::fills`]): triangles in world space
/// in one color, unlit, whatever the fog. Triangles, as a [`LineShape`]'s
/// lines are a list of pairs: any shape (convex or not, with holes) is
/// made of them without the renderer choosing how, and either winding is
/// drawn. [`Fill::fan`] makes the triangles of a convex polygon.
///
/// The renderer keeps a fill's triangles on the GPU while it is drawn,
/// known by its `triangles` (the same `Arc` from frame to frame): a still
/// fill costs a draw, and a color's four floats, per frame. It lies a
/// little toward the camera along each corner's ray (as lines do), so the
/// ground it lies on does not hide it, and it blends over what is behind
/// it as `color`'s alpha says.
#[derive(Debug, Clone)]
pub struct Fill {
    pub triangles: Arc<[[Vec3; 3]]>,
    /// Color and alpha in the target's own space: gamma on a Unorm
    /// target, which is what the app uses; linear light on an sRGB one
    /// (the hardware decodes, blends and encodes). Blended over the
    /// picture's own (retail's transition floor: about (4, 7, 230) at
    /// 0.28, in 0..255).
    pub color: [f32; 4],
}

impl Fill {
    /// The triangles of the convex polygon `points` (in order, either
    /// way round), a fan from the first; none for fewer than three. Keep
    /// the `Arc` and make each frame's [`Fill`] from a clone of it.
    pub fn fan(points: &[Vec3]) -> Arc<[[Vec3; 3]]> {
        points.windows(2).skip(1).map(|w| [points[0], w[0], w[1]]).collect()
    }
}

/// A box's twelve edges drawn over the picture ([`Scene::boxes`]): the
/// unit cube, 0 to 1 on each axis, put where `transform` puts it, each
/// edge a line `line.width` pixels wide over an optional darker `edge`.
///
/// The area view builds `transform` as the object's model transform
/// times the box's own, from its least corner to its greatest:
/// `model * Mat4::from_translation(min) * Mat4::from_scale(max - min)`.
/// An object's plain box is a line alone (1.5 pixels in its kind's
/// color, `edge: None`); a selected one a thin line over a wider dark
/// edge, both centered on the box's edge.
///
/// An edge that passes behind the eye is cut at the near plane, and a box
/// wholly behind it draws nothing. The lines are drawn in screen pixels
/// whatever their distance, with a soft edge a pixel wide, as egui
/// feathers its lines, and butt ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoxCopy {
    /// From the unit cube (0 to 1 on each axis) to the box as it is posed.
    pub transform: Mat4,
    /// The line along each of the box's edges.
    pub line: BoxStroke,
    /// The edge drawn under the line (and under every other copy's line),
    /// as wide in all as its `width`: one pixel each side of a line two
    /// narrower. `None`: the line alone.
    pub edge: Option<BoxStroke>,
}

/// Lines drawn over the picture as a box's are ([`Scene::outlines`]). The
/// renderer keeps an outline's lines on the GPU while it is drawn, known
/// by its `lines` (the same `Arc` from frame to frame).
#[derive(Debug, Clone)]
pub struct Outline {
    /// The lines' ends, in the area.
    pub lines: Arc<[[Vec3; 2]]>,
    /// How each line is drawn.
    pub line: BoxStroke,
}

/// How a [`BoxCopy`]'s line or its edge is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoxStroke {
    /// Its whole width, in the target's pixels, centered on the box's
    /// edge. Under a pixel, it is drawn a pixel wide and that much fainter
    /// (as egui draws a thin line); 0 or less draws nothing.
    pub width: f32,
    /// Gamma-space color and alpha (not premultiplied), as
    /// [`LineCopy::color`].
    pub color: [f32; 4],
}

/// A perspective camera.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    pub eye: Vec3,
    pub target: Vec3,
    /// Vertical field of view, radians.
    pub fov_y: f32,
    pub near: f32,
    pub far: f32,
}

impl Camera {
    /// Looking at `target` from `distance` away, at `yaw` (around Z from +X)
    /// and `pitch` (up from the ground plane), in radians.
    pub fn orbit(target: Vec3, distance: f32, yaw: f32, pitch: f32) -> Camera {
        let dir = Vec3::new(pitch.cos() * yaw.cos(), pitch.cos() * yaw.sin(), pitch.sin());
        Camera {
            eye: target + dir * distance,
            target,
            fov_y: 40f32.to_radians(),
            near: (distance * 0.01).max(0.01),
            far: distance * 20.0 + 100.0,
        }
    }

    pub fn view(&self) -> Mat4 {
        Mat4::look_at_rh(self.eye, self.target, Vec3::Z)
    }

    /// How far a point of a view `height` points tall is at the target
    /// (across the view, as up it): what a drag of a point moves there, so
    /// that what is dragged follows the pointer. The area view's pan, its
    /// lift and its arrows seen end on, and the model viewer's pan.
    pub fn per_point(&self, height: f32) -> f32 {
        2.0 * self.eye.distance(self.target) * (self.fov_y / 2.0).tan() / height.max(1.0)
    }

    pub fn projection(&self, aspect: f32) -> Mat4 {
        Mat4::perspective_rh(self.fov_y, aspect.max(1e-3), self.near, self.far)
    }

    /// The projection as the game's shaders take it: OpenGL's, depth from
    /// -1 to 1 (`m_proj`).
    pub fn projection_gl(&self, aspect: f32) -> Mat4 {
        Mat4::perspective_rh_gl(self.fov_y, aspect.max(1e-3), self.near, self.far)
    }
}

/// The game client's camera over a creature, in the terms a script gives
/// it (`SetCameraFacing(direction, distance, pitch)`), as the client was
/// read drawing it (item 5's batch, 2026-12-12, build 8193.37-17:
/// mg-corpus-tests' `client_render/camera_refs.rs`, run by hand on the
/// off-screen display; `docs/findings.md`, "The client's camera, read").
///
/// The shape: an eye `distance` metres from a point `focus` metres above
/// the creature's feet, looking at that point along `facing` and tilted
/// `pitch` degrees from straight down. The client draws a script's camera
/// from exactly the distance and pitch the script gives (read at 3 m / 80,
/// 5.5 m / 84, 6 m / 60, 12 m / 45 and 25 m / 10, every marker within
/// 0.6 px at 1024×768), with:
///
/// - [`Camera::GAME_FOV`]: a vertical field of view of 45 degrees;
/// - [`Camera::GAME_FOCUS`]: 1.25 m, the elf's focus (the client tests'
///   player is an elf). The focus is the creature's appearance.2da
///   `HEIGHT` less 0.5 m in top-down mode (`[camera] mode = 1`): elf 1.25,
///   dwarf 1.00, human 1.50, half-orc 1.75, a row of `HEIGHT` 2.75 2.25;
/// - [`Camera::GAME_ENTRY`]: 20 m at 50 degrees, the view the client
///   shows as the player enters, where a module's OnClientEnter calls
///   `SetCameraFacing(90, 12, 45)` itself, which the client does not take
///   (it takes a script's camera only given a second after the player
///   enters): the client's own camera there, looking north;
/// - [`Camera::GAME_SCRIPTED_12_45`]: 12 m at 45 degrees for
///   `SetCameraFacing(f, 12, 45)` given a second after the player enters.
///
/// The client tests fitted earlier values (48 degrees, 19 m, 11 m at 44
/// and a script's camera at 0.92 of its distance and a degree less pitch),
/// which the readings refute; the tests not yet judged again keep them as
/// their own (`client_render.rs`'s `FITTED_48_*`).
///
/// The fog does not follow this eye: `mg_area::View::camera` takes the
/// script's distance, as the client's fog was read back against it.
impl Camera {
    /// The client's vertical field of view, degrees (read).
    pub const GAME_FOV: f32 = 45.0;
    /// The height above a creature's feet the client's camera looks at and
    /// turns about, metres: an elf's (`HEIGHT` 1.75 less 0.5; read).
    pub const GAME_FOCUS: f32 = 1.25;
    /// The client's own camera as the player enters: distance (metres) and
    /// pitch (degrees from straight down), read.
    pub const GAME_ENTRY: (f32, f32) = (20.0, 50.0);
    /// The client's camera for `SetCameraFacing(f, 12, 45)` given a second
    /// after the player enters: distance and pitch, read (exactly the
    /// script's).
    pub const GAME_SCRIPTED_12_45: (f32, f32) = (12.0, 45.0);

    /// The game's camera over a creature whose feet are at `feet`: looking
    /// along `facing` (degrees anticlockwise from east, as a script's
    /// direction), from `distance` metres, tilted `pitch` degrees from
    /// straight down, at the point `focus` metres above the feet, with a
    /// vertical field of view of `fov` degrees (the client's:
    /// [`Camera::GAME_FOV`]); near 0.1 m and far 200 m. Pitch 0 looks
    /// straight down, along the view's up ([`Camera::view`] has no
    /// direction there): the client's pitch stays above it.
    pub fn game(
        feet: Vec3,
        facing: f32,
        distance: f32,
        pitch: f32,
        focus: f32,
        fov: f32,
    ) -> Camera {
        let elevation = (90.0 - pitch).to_radians();
        let facing = facing.to_radians();
        let target = feet + Vec3::new(0.0, 0.0, focus);
        let back = Vec3::new(
            -facing.cos() * elevation.cos(),
            -facing.sin() * elevation.cos(),
            elevation.sin(),
        );
        Camera {
            eye: target + back * distance,
            target,
            fov_y: fov.to_radians(),
            near: 0.1,
            far: 200.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A script's index is the place (`SHADER_UNIFORM_1`, 0, is
    /// `scriptable…1`), each kind its own; zero before one is set and past
    /// the 16th, which no setter takes.
    #[test]
    fn script_uniforms_are_set_by_the_script_s_index() {
        let mut u = ScriptUniforms::default();
        assert_eq!((u.float(0), u.int(15), u.vec(7)), (0.0, 0, [0.0; 4]));
        assert!(u.set_float(0, 0.25));
        assert!(u.set_int(15, -7));
        assert!(u.set_vec(15, [0.1, 0.2, 0.3, 0.4]));
        assert_eq!(u.floats[0], 0.25);
        assert_eq!(u.ints[15], -7);
        assert_eq!(u.vecs[15], [0.1, 0.2, 0.3, 0.4]);
        assert_eq!((u.float(1), u.int(0), u.vec(0)), (0.0, 0, [0.0; 4]), "each its own");
        let before = u;
        assert!(!u.set_float(SCRIPT_UNIFORMS, 1.0));
        assert!(!u.set_int(16, 1));
        assert!(!u.set_vec(usize::MAX, [1.0; 4]));
        assert_eq!(u, before, "past the 16th, nothing");
        assert_eq!((u.float(16), u.int(16), u.vec(16)), (0.0, 0, [0.0; 4]));
        u.set_float(0, 2.0);
        assert_eq!(u.float(0), 2.0, "set again, the last value");
        assert_eq!(Environment::from_are(0, 0).script, ScriptUniforms::default());
    }

    /// The client's camera as the player enters, over feet at (20, 20, 0)
    /// looking north: the eye south of and above the focus, 20 m from it.
    #[test]
    fn the_game_s_camera_stands_behind_and_above_the_focus() {
        let (distance, pitch) = Camera::GAME_ENTRY;
        let feet = Vec3::new(20.0, 20.0, 0.0);
        let c = Camera::game(feet, 90.0, distance, pitch, Camera::GAME_FOCUS, Camera::GAME_FOV);
        assert_eq!(c.target, Vec3::new(20.0, 20.0, 1.25));
        // 20 m back at 40 degrees above the ground: 20 cos 40 south, 20 sin 40 up.
        assert!(c.eye.abs_diff_eq(Vec3::new(20.0, 4.679_111, 14.105_752), 1e-4), "{}", c.eye);
        assert!((c.eye.distance(c.target) - distance).abs() < 1e-4);
        assert!((c.fov_y - 45f32.to_radians()).abs() < 1e-6);
        assert_eq!((c.near, c.far), (0.1, 200.0));
        // Looking east (0) the eye is west; pitch 90 is level with the focus.
        let (d, _) = Camera::GAME_SCRIPTED_12_45;
        let level = Camera::game(feet, 0.0, d, 90.0, 1.0, 45.0);
        assert!(level.eye.abs_diff_eq(Vec3::new(8.0, 20.0, 1.0), 1e-4), "{}", level.eye);
        // The pitch is from straight down: a larger one is lower.
        let steep = Camera::game(feet, 180.0, 11.0, 30.0, 1.25, 48.0);
        let flat = Camera::game(feet, 180.0, 11.0, 60.0, 1.25, 48.0);
        assert!(steep.eye.z > flat.eye.z && steep.eye.x < flat.eye.x);
        assert!(steep.eye.x > 20.0, "looking west, the eye is east");
        // The view looks from the eye at the focus.
        let ahead = c.view().transform_point3(c.target);
        assert!(ahead.x.abs() < 1e-4 && ahead.y.abs() < 1e-4 && ahead.z < 0.0);
    }

    /// A step of `per_point` at the target, across the view, is a point
    /// on the screen: what is dragged follows the pointer.
    #[test]
    fn a_point_at_the_target_is_per_point_there() {
        let target = Vec3::new(10.0, 20.0, 0.0);
        for distance in [5.0, 40.0, 300.0] {
            let c = Camera::orbit(target, distance, 0.7, 0.9);
            let (w, h) = (1200.0, 800.0);
            let m = c.projection(w / h) * c.view();
            let on_screen = |p: Vec3| {
                let v = m.project_point3(p);
                glam::Vec2::new((v.x + 1.0) / 2.0 * w, (1.0 - v.y) / 2.0 * h)
            };
            let right = (c.target - c.eye).cross(Vec3::Z).normalize();
            let step = on_screen(target + right * c.per_point(h)) - on_screen(target);
            assert!((step.length() - 1.0).abs() < 1e-3, "{distance}: {step}");
        }
    }

    /// The client's uniforms for these lights (read back through a debug
    /// shader): colour and cutoff.
    #[test]
    fn wind_is_the_ares_power() {
        assert_eq!(wind(0), Vec3::ZERO);
        assert!((wind(1).length_squared() - 1.0).abs() < 1e-6);
        assert!((wind(2).length_squared() - 4.0).abs() < 1e-5);
        assert_eq!(wind(7), wind(2));
        let e = Environment::from_are(5, 1);
        assert_eq!((e.flags, e.weather), (5, 0));
        assert!(e.wind.x == e.wind.y && e.wind.z == 0.0 && e.wind.x > 0.7);
    }

    #[test]
    fn lights_convert_like_the_game() {
        let close = |a: Vec3, b: Vec3| (a - b).abs().max_element() < 1e-3;
        let cases = [
            // Tile main light 1, lightcolor White, BrightWhite, DimWhite, Yellow.
            (Vec3::splat(1.2), 10.0, Vec3::ONE, 24.0),
            (Vec3::splat(2.0), 10.0, Vec3::ONE, 40.0),
            (Vec3::splat(0.6), 10.0, Vec3::splat(0.3250), 20.0),
            (Vec3::new(1.9, 1.7, 0.06), 10.0, Vec3::new(1.0, 0.7830, 0.0005), 38.0),
            // Main light 2, White.
            (Vec3::splat(1.2), 5.0, Vec3::ONE, 12.0),
            // Source lights (fx_flame01, radius 7): animation 1, PaleDarkBlue.
            (Vec3::splat(2.0), 7.0, Vec3::ONE, 28.0),
            (Vec3::new(0.7, 0.7, 1.2), 7.0, Vec3::new(0.3055, 0.3055, 1.0), 16.8),
        ];
        for (color, radius, want_color, want_cutoff) in cases {
            let l = PointLight::new(Vec3::ZERO, color, radius, false, 4);
            assert!(close(l.color, want_color), "{color}: {}", l.color);
            assert!((l.cutoff - want_cutoff).abs() < 1e-3, "{color}: {}", l.cutoff);
        }
    }
}
