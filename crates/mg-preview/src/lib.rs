//! Previews of blueprints: the models the game shows for a creature, an
//! item, a placeable or a door, assembled from the blueprint and the rules
//! 2DAs, with their PLT colours and environment maps
//! (`docs/research/notes_models.md` part D).
//!
//! A [`Preview`] names models and where they hang; `compose::Composed`
//! loads them and turns them into renderer instances at a moment of an
//! animation. The renderer's half (`compose`, with mg-render and wgpu) is
//! the feature `render`, on by default: what a preview is made of and the
//! files it loads (`files`, `replaceable`) need no GPU, and `mg` builds
//! with them alone. What an object plays and when ([`play`], its
//! [`play::Player`]) needs no GPU either; `compose` poses it
//! (`Composed::sample`, `Composed::blend`, `Composed::instances_posed`).

use std::collections::BTreeMap;
use std::sync::Arc;

use glam::{Mat4, Vec3};
use mg_2da::TwoDa;
use mg_core::{ResRef, ResType};
use mg_gff::Struct;
use mg_mdl::{Model, NodeKind};
use mg_rules::GameData;

#[cfg(feature = "render")]
pub mod compose;
mod creature;
pub mod files;
mod item;
mod look;
mod object;
pub mod play;
pub mod replaceable;
#[cfg(feature = "render")]
mod text_skin;
#[cfg(feature = "usage")]
pub mod usage;
pub mod vfx;

pub use creature::{
    CREATURE_LIGHT_NODE, CREATURE_LIGHT_OFFSET, CROSSBOW_OVERLAY, CreatureLook, TORCH_OVERLAY,
    creature, creature_look, dressed_look, item_light,
};
pub use item::{
    MissingModel, Wearer, armor_part, armor_part_worn, ground_turn, item, item_on, item_placed,
    item_worn, missing_models,
};
pub use look::{DressedLook, ITEM_SCOPES, ItemLook, LightProperty, VisualTransform, slot};
pub use object::{
    PLACEABLE_DEFAULT_ENV_MAP, PLACEABLE_LIGHT_MODEL, door, placeable, placeable_light,
    placeable_state_of, saved_state, sound, state_idle, store, waypoint,
};

/// Why a preview could not be made.
#[derive(Debug, thiserror::Error)]
pub enum PreviewError {
    #[error("{0}")]
    Rules(#[from] mg_rules::RulesError),
    #[error("{table}.2da has no row {row}")]
    NoRow { table: &'static str, row: i64 },
    #[error("no model {0}")]
    NoModel(String),
    /// What is worn has no model made for the body it is shown on.
    #[error("No model made for this body: {0}")]
    NoneForBody(String),
    /// The object's appearance names no usable model
    /// ([`mg_rules::appearance`], as Verify and the Properties judge it).
    #[error("{0}")]
    Appearance(#[from] mg_rules::appearance::ModelProblem),
}

/// The model an object's appearance names, by [`mg_rules::appearance`]
/// (`None`: a body of parts, or an item, which name none of their own),
/// and the row it is read from.
fn appearance(
    game: &GameData,
    kind: mg_rules::ObjectKind,
    object: &Struct,
) -> Result<(usize, Option<String>), PreviewError> {
    let at = mg_rules::appearance::AppearanceRow::of(kind, object)
        .ok_or_else(|| PreviewError::NoModel(format!("{kind:?}")))?;
    let table = game.table(at.table)?;
    let model = at.model(Some(&table), &game.resman)?;
    // (A row that is there is no less than 0.)
    Ok((at.row as usize, model))
}

/// A model in a preview.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    /// The model's resource name, lower case.
    pub model: String,
    /// The base model's node it hangs from (lower case); `None`: the base's
    /// origin.
    pub attach: Option<String>,
    pub scale: f32,
    /// Textures to use instead of the model's (lower case, from → to).
    pub textures: BTreeMap<String, String>,
    /// The object's texture replacements (lower case, old → new:
    /// [`replaced`]), drawn as the game draws them
    /// (`mg_render::Instance::replaced`). A missing target maps the bitmap
    /// to itself. Even then, the model loses its explicit material names.
    pub replaced: BTreeMap<String, String>,
    /// PLT colours by layer: skin, hair, metal 1 and 2, cloth 1 and 2,
    /// leather 1 and 2, tattoo 1 and 2.
    pub colors: Option<[u8; 10]>,
    /// The object's environment map (texture alpha is reflectivity); `None`:
    /// only what its textures ask for.
    pub env_map: Option<String>,
    /// `env_map` is what the object's own `default` comes to (a
    /// placeable's `Reflection` `default`: `chrome1`), which a texture's
    /// `envmaptexture default` passes over for the area's map
    /// (`mg_render::Instance::env_map_default`).
    pub env_map_default: bool,
    /// Values its materials' programs take in place of their MTRs'
    /// parameters (`mg_render::Instance::material_values`): a placeable's
    /// tint ([`tinted`]).
    pub material_values: Vec<mg_image::mtr::MaterialValue>,
    /// Plays the animation on its own nodes: skinned robes and cloaks (their
    /// bones copy the skeleton's), wings and tails (with their own
    /// animations).
    pub animated: bool,
    /// Its own visual transform, where the object has one for it (a
    /// placed creature's head, tail, wings or cloak: [`scope_matrix`]):
    /// the model placed so within the node it hangs from, as the whole
    /// object's is placed within the object ([`visual_matrix`]).
    pub local: Option<Mat4>,
    /// The model of an item a creature wears or holds (a helmet, a cloak,
    /// a weapon or shield), not of its body: the creature's texture
    /// replacements don't reach it ([`replaced`]).
    pub item: bool,
}

impl Part {
    fn new(model: impl Into<String>) -> Part {
        Part {
            model: model.into().to_ascii_lowercase(),
            attach: None,
            scale: 1.0,
            textures: BTreeMap::new(),
            replaced: BTreeMap::new(),
            colors: None,
            env_map: None,
            env_map_default: false,
            material_values: Vec::new(),
            animated: false,
            local: None,
            item: false,
        }
    }
}

/// A visual transform as the game client draws it (`visual_transforms_look`
/// in `client_render.rs`): the model scaled by `ScaleX` every way (`scale`);
/// leaned about its Y by `RotateZ`, then tipped about its X by `RotateY`,
/// then turned about its upright axis by `RotateX` (`rotate`, degrees);
/// then moved by the translation (meters).
pub fn visual_matrix(scale: f32, rotate: [f32; 3], translate: [f32; 3]) -> Mat4 {
    Mat4::from_translation(Vec3::from(translate))
        * visual_turn(rotate)
        * Mat4::from_scale(Vec3::splat(scale))
}

/// The rotation alone of [`visual_matrix`].
pub fn visual_turn(rotate: [f32; 3]) -> Mat4 {
    let r = Vec3::from(rotate) * (std::f32::consts::PI / 180.0);
    Mat4::from_rotation_z(r.x) * Mat4::from_rotation_x(r.y) * Mat4::from_rotation_y(r.z)
}

/// The visual transform of scope `scope` (`VisTransformList`'s entry: a
/// creature's head 254, tail 253, wings 252, cloak 243) of the placed
/// object `object`, as a matrix ([`visual_matrix`], each axis's goal,
/// `ValueTo`); `None` without one, or with one that changes nothing.
pub fn scope_matrix(object: &Struct, scope: i64) -> Option<Mat4> {
    VisualTransform::of(object, scope)?.matrix()
}

/// A light a preview carries (a placeable's).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PreviewLight {
    /// From the base's origin, metres.
    pub offset: Vec3,
    /// lightcolor.2da values.
    pub color: Vec3,
    pub radius: f32,
    /// Whether it shines: a placeable's **Illuminated** (`LightState`);
    /// one off is still its light, shown as such in the area view.
    pub on: bool,
    /// Whether it casts creatures' shadows, how far above its place they
    /// are cast from (`verticaldisplacement`) and how far they reach
    /// (`shadowradius`): `fx_placeable01`'s light node's, as the game
    /// loads it ([`PreviewLight::SHIPPED`] where it has none).
    pub shadow: bool,
    pub lift: f32,
    pub shadow_radius: f32,
}

impl PreviewLight {
    /// The light of `fx_placeable01` as the game ships it (radius 10,
    /// `shadow 1`, `verticaldisplacement 3`, `shadowradius 15`), at the
    /// base's origin, white: what a placeable's light is where the model
    /// can't be read.
    pub const SHIPPED: PreviewLight = PreviewLight {
        offset: Vec3::ZERO,
        color: Vec3::ONE,
        radius: 10.0,
        on: true,
        shadow: true,
        lift: 3.0,
        shadow_radius: 15.0,
    };
}

/// The light an effect model gives an object, as the game's lighting
/// effects give it (progfx.2da type 4: a model and the animation of it
/// that keys its light's color and radius): a creature's items' Light
/// property ([`item_light`]).
#[derive(Debug, Clone, PartialEq)]
pub struct EffectLight {
    /// The effect model (`fx_light_clr`), lower case.
    pub model: String,
    /// Its animation that keys the light (`Yello_20m`): the light stands
    /// as the animation ends.
    pub animation: String,
    /// Whether it casts creatures' shadows (progfx.2da `Param3`, over the
    /// model's own `shadow` flag).
    pub shadows: bool,
    /// The base's node it is at (lower case; `None`: the base's origin),
    /// as the base stands in its idle animation.
    pub attach: Option<String>,
    /// From there, in the base's space (not turned by the node), metres.
    pub offset: Vec3,
}

/// What to draw for a blueprint.
#[derive(Debug, Clone, PartialEq)]
pub struct Preview {
    /// The base model: a creature's skeleton or body, the item, placeable or
    /// door.
    pub base: Part,
    pub parts: Vec<Part>,
    /// The animation it stands in (`pause1`, `cpause1`, a placeable's
    /// state).
    pub idle: Option<String>,
    /// An animation the base plays over whichever it plays, moving only
    /// the nodes it keys: `torchl`, the left arm raised, for a creature
    /// holding a torch ([`creature::TORCH_OVERLAY`]); `xbowr`, the right
    /// raised, for one holding a crossbow ([`creature::CROSSBOW_OVERLAY`]).
    pub overlay: Option<String>,
    pub lights: Vec<PreviewLight>,
    /// The lights of its effects: its items' Light property.
    pub effect_lights: Vec<EffectLight>,
    /// Its animations replaced (EE's `ReplaceObjectAnimation`, saved as
    /// `AnimationReplace`): old and new names, lower case, in the saved
    /// order ([`replaced`]). [`Preview::idle`] is already the replaced
    /// name; [`Preview::replaced_name`] gives any other's.
    pub animation_replace: Vec<(String, String)>,
    /// A creature's size, as a visual effect takes it for the ground model
    /// it hangs on it ([`vfx::VisualEffect::root_for`]): its
    /// `appearance.2da` row's `SIZECATEGORY`. `None` for other objects and
    /// a row of none, which take [`vfx::OBJECT_SIZE`].
    pub size: Option<u32>,
}

impl Preview {
    /// A model on its own.
    pub fn model(name: &str) -> Preview {
        Preview {
            base: Part::new(name),
            parts: Vec::new(),
            idle: None,
            overlay: None,
            lights: Vec::new(),
            effect_lights: Vec::new(),
            animation_replace: Vec::new(),
            size: None,
        }
    }

    /// The animation its model plays when `asked` is asked of it: the new
    /// name of the object's first replacement of `asked`
    /// ([`Preview::animation_replace`]), else `asked`. A replacement to an
    /// empty name leaves `asked`. The game client looks the replacement up
    /// at every state change, for doors and placeables alike: a door whose
    /// `opened2` was replaced by `closed` opened and stood shut
    /// (`client_render/animated_objects.rs`'s
    /// `reading_door_states_and_a_replaced_idle`). That what it plays
    /// between states goes through it too is inferred, not read.
    pub fn replaced_name<'a>(&'a self, asked: &'a str) -> &'a str {
        replaced_name(&self.animation_replace, asked)
    }
}

/// [`Preview::replaced_name`] of `replace`.
pub(crate) fn replaced_name<'a>(replace: &'a [(String, String)], asked: &'a str) -> &'a str {
    match replace.iter().find(|(old, _)| old.eq_ignore_ascii_case(asked)) {
        Some((_, new)) if !new.is_empty() => new,
        _ => asked,
    }
}

/// An object's texture and animation replacements (EE's
/// `ReplaceObjectTexture` and `ReplaceObjectAnimation`, saved as
/// `TextureReplace` and `AnimationReplace`) applied to its preview: each
/// model's texture of an old name drawn with the new one, a PLT's too
/// (drawn plainly, as the client draws a creature's head replaced), as the
/// game draws a replacement on a mesh with a material
/// ([`Part::replaced`], `mg_render::Instance::replaced`: GitHub issue 59),
/// and
/// the idle animation replaced (the whole list kept in
/// [`Preview::animation_replace`] for whatever else it plays). A
/// creature's reach its body, not what it wears or holds ([`Part::item`]: in the client neither the field nor
/// the script call replaces its helmet's or cloak's,
/// `batch6_replaced_textures` in `client_render.rs`, 2026-11-01).
/// A missing target leaves the bitmap in place, including a material
/// named for that bitmap. A new MTR without a `texture0` supplies its
/// other slots over the old bitmap's own image, even if there is a TGA
/// beside the new MTR (`replaced_materials` in `client_render`).
/// `mg-corpus-tests/tests/engine_ee_fields.rs` checks the engine reads
/// them.
pub fn replaced(game: &GameData, p: Preview, object: &Struct) -> Preview {
    replacements(game, p, object, true)
}

fn replacements(game: &GameData, mut p: Preview, object: &Struct, textures: bool) -> Preview {
    let pairs = |outer: &str, list: &str, old: &str, new: &str| -> Vec<(String, String)> {
        let Some(items) = object.child(outer).and_then(|s| s.list(list)) else { return Vec::new() };
        items
            .iter()
            .filter_map(|e| {
                let (o, n) = (e.resref(old)?, e.resref(new)?);
                (!o.is_empty())
                    .then(|| (o.to_lowercase().to_string(), n.to_lowercase().to_string()))
            })
            .collect()
    };
    if textures {
        let lookup = Lookup::of(game);
        for (old, mut new) in
            pairs("TextureReplace", "TextureReplaceLi", "OldTexture", "NewTexture")
        {
            // An empty new name restores the original. A nonempty one
            // rebuilds the model's materials even if no such file exists.
            if new.is_empty() {
                continue;
            }
            if !lookup.has_replacement(&new) {
                new.clone_from(&old);
            }
            for part in std::iter::once(&mut p.base).chain(p.parts.iter_mut().filter(|p| !p.item)) {
                if !part.textures.contains_key(&old) {
                    part.replaced.entry(old.clone()).or_insert_with(|| new.clone());
                }
            }
        }
    }
    p.animation_replace =
        pairs("AnimationReplace", "AnimationReplace", "OldAnimation", "NewAnimation");
    if let Some(idle) = &p.idle {
        p.idle = Some(replaced_name(&p.animation_replace, idle).to_string());
    }
    p
}

/// A placeable with the tint its locals give (The Domains of Dread's
/// colorways, [`mg_rules::tint`]), as its module's script sets it when
/// the module loads: `tdod_tint` on every material whose MTR declares
/// `tdodTint`, then `tdod_tint_<mtr>` on that MTR, at full strength. Not a
/// static one: the client bakes it into the tiles as made, untinted (seen
/// in the game client, The Domains of Dread's trial of 2026-11-06).
pub fn tinted(mut p: Preview, utp: &Struct) -> Preview {
    use mg_rules::tint;
    if !tint::takes_tint(utp) {
        return p;
    }
    let tints = tint::of_object(utp);
    let value = |material: Option<String>, color| mg_image::mtr::MaterialValue {
        material,
        name: tint::PARAMETER.to_string(),
        value: mg_image::mtr::Param::Float(tint::uniform(color).to_vec()),
    };
    let values: Vec<_> = tints
        .all
        .map(|c| value(None, c))
        .into_iter()
        .chain(tints.by_material.into_iter().map(|(m, c)| value(Some(m), c)))
        .collect();
    p.base.material_values.extend(values);
    p
}

/// The materials of a placeable's model that take a tint (The Domains of
/// Dread's colorways, [`mg_rules::tint`]): the MTRs its meshes draw with
/// (the one a mesh names, else one named as its texture, as the renderer
/// takes them) that declare `tdodTint`, lower case, each once.
pub fn tintable_materials(game: &GameData, utp: &Struct) -> Vec<String> {
    let Ok(p) = placeable(game, utp) else { return Vec::new() };
    let Some(model) =
        game.resman.get_named(&p.base.model, ResType::MDL).ok().and_then(|d| Model::read(&d).ok())
    else {
        return Vec::new();
    };
    let mut out: Vec<String> = Vec::new();
    for node in &model.nodes {
        let Some(mesh) = node.mesh().filter(|m| m.render) else { continue };
        let names = [mesh.material.as_deref(), mesh.textures[0].as_deref()];
        let Some((name, mtr)) = names.into_iter().flatten().find_map(|n| {
            let data = game.resman.get_named(n, ResType::MTR).ok()?;
            Some((n.to_ascii_lowercase(), mg_image::mtr::Mtr::parse(&data)))
        }) else {
            continue;
        };
        let tints =
            mtr.params.iter().any(|(n, _)| n.eq_ignore_ascii_case(mg_rules::tint::PARAMETER));
        if tints && !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

/// Where [`of_object`] shows an object, which tells how an item looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    /// On its own (a blueprint's view, a picture of it): an item as
    /// [`item_on`] makes it, armor and cloaks on a woman where `female`.
    Alone { female: bool },
    /// Placed in an area: an item as it lies there ([`item_placed`]).
    Placed,
}

impl Default for Shown {
    fn default() -> Shown {
        Shown::Alone { female: false }
    }
}

/// What to draw for an object of `kind` (a blueprint's fields, or a
/// placed object's entry in its area's GIT), with its texture and
/// animation replacements ([`replaced`]): a creature (the items it wears
/// read through `items`), door, item (as `shown`), placeable, waypoint,
/// or a store's or sound's marker. `None` for a kind of no model (an
/// encounter, a trigger). The one way the area view, a blueprint's view
/// and `mg model-files` make an object's preview.
pub fn of_object(
    game: &GameData,
    kind: mg_rules::ObjectKind,
    object: &Struct,
    items: &dyn Fn(ResRef) -> Option<mg_gff::Gff>,
    shown: Shown,
) -> Option<Result<Preview, PreviewError>> {
    of_object_with(game, kind, object, items, shown, None)
}

/// [`of_object`], reusing `remembered`'s part-model texture caches across a
/// batch of objects (such as loading an entire area).
pub fn of_object_remembered(
    game: &GameData,
    kind: mg_rules::ObjectKind,
    object: &Struct,
    items: &dyn Fn(ResRef) -> Option<mg_gff::Gff>,
    shown: Shown,
    remembered: &Remembered,
) -> Option<Result<Preview, PreviewError>> {
    of_object_with(game, kind, object, items, shown, Some(remembered))
}

/// [`of_object`] of an object on its own ([`Shown::Alone`]), an item's
/// armor or cloak on `wearer`'s body ([`item_worn`]).
pub fn of_object_worn(
    game: &GameData,
    kind: mg_rules::ObjectKind,
    object: &Struct,
    items: &dyn Fn(ResRef) -> Option<mg_gff::Gff>,
    wearer: &Wearer,
) -> Option<Result<Preview, PreviewError>> {
    if kind != mg_rules::ObjectKind::Item {
        return of_object(game, kind, object, items, Shown::default());
    }
    Some(item_worn(game, object, wearer).map(|p| finished(game, kind, p, object)))
}

/// [`of_object`], with what a walk over many objects remembers of the
/// models it has read ([`Remembered`]).
pub(crate) fn of_object_with(
    game: &GameData,
    kind: mg_rules::ObjectKind,
    object: &Struct,
    items: &dyn Fn(ResRef) -> Option<mg_gff::Gff>,
    shown: Shown,
    remembered: Option<&Remembered>,
) -> Option<Result<Preview, PreviewError>> {
    use mg_rules::ObjectKind as K;
    let preview = match kind {
        K::Creature => creature::dressed(game, object, items, remembered),
        K::Door => door(game, object),
        K::Item => match shown {
            Shown::Alone { female } => item_on(game, object, female),
            Shown::Placed => item_placed(game, object),
        },
        K::Placeable => object::placeable_with(game, object, remembered),
        K::Waypoint => waypoint(game, object),
        K::Store => store(game),
        K::Sound => sound(game, object),
        K::Encounter | K::Trigger => return None,
    };
    Some(preview.map(|p| finished(game, kind, p, object)))
}

/// An object's preview with what is set on the object itself: its
/// replacements, its shader parameters, a placeable's tint.
fn finished(
    game: &GameData,
    kind: mg_rules::ObjectKind,
    preview: Preview,
    object: &Struct,
) -> Preview {
    let placeable = kind == mg_rules::ObjectKind::Placeable;
    // (A static placeable is baked into the tiles as made: nothing set
    // on it shows in the client, The Domains of Dread's trial of
    // 2026-11-06.)
    if placeable && !mg_rules::tint::takes_tint(object) {
        return replacements(game, preview, object, false);
    }
    let p = replaced(game, preview, object);
    let p = shader_params(p, object);
    if placeable { tinted(p, object) } else { p }
}

/// The preview with the shader parameters saved on the object
/// (`Material` › `ShaderParams`: what `SetMaterialShaderUniformInt` and
/// `…Vec4` set, which the game reads back as it loads the object,
/// `engine_ee_fields.rs`) on its materials, by MTR name. A creature's
/// reach its body, not what it wears or holds, as its texture
/// replacements ([`replaced`]).
pub fn shader_params(mut p: Preview, object: &Struct) -> Preview {
    let Some(params) = object.child("Material").and_then(|m| m.list("ShaderParams")) else {
        return p;
    };
    let text = |s: &Struct, l: &str| {
        String::from_utf8_lossy(s.string(l).unwrap_or_default()).trim().to_string()
    };
    let values: Vec<mg_image::mtr::MaterialValue> = params
        .iter()
        .filter_map(|e| {
            let (material, name) = (text(e, "Material"), text(e, "Param"));
            let value = match e.integer("Type")? {
                1 => mg_image::mtr::Param::Int(e.integer("Int").unwrap_or(0) as i32),
                2 => mg_image::mtr::Param::Float(
                    (1..=4).map(|k| e.float(&format!("Float{k}")).unwrap_or(0.0)).collect(),
                ),
                _ => return None,
            };
            (!material.is_empty() && !name.is_empty()).then(|| mg_image::mtr::MaterialValue {
                material: Some(material.to_ascii_lowercase()),
                name,
                value,
            })
        })
        .collect();
    append_material_values(&mut p, &values);
    p
}

/// Adds values after the preview's existing material parameters. The last
/// matching value wins. As with [`shader_params`], a creature's values reach
/// its body but skip its equipment. An item preview takes its own values.
pub fn append_material_values(preview: &mut Preview, values: &[mg_image::mtr::MaterialValue]) {
    for part in
        std::iter::once(&mut preview.base).chain(preview.parts.iter_mut().filter(|p| !p.item))
    {
        part.material_values.extend_from_slice(values);
    }
}

/// PLT layers.
const SKIN: usize = 0;
const HAIR: usize = 1;
const TATTOO1: usize = 8;
const TATTOO2: usize = 9;

/// An item's colours in PLT layer order (metal, cloth, leather), over
/// `colors`.
fn item_colors(item: &Struct, mut colors: [u8; 10]) -> [u8; 10] {
    for channel in mg_rules::items::ArmorChannel::ALL {
        if let Some(v) = item.integer(channel.field()) {
            colors[channel.plt_layer()] = v.clamp(0, 255) as u8;
        }
    }
    colors
}

/// A 2DA cell, trimmed; `None` for `****` or blank.
fn cell<'a>(t: &'a TwoDa, row: usize, column: &str) -> Option<&'a str> {
    t.get(row, column).map(str::trim).filter(|v| !v.is_empty() && *v != "****")
}

fn cell_f32(t: &TwoDa, row: usize, column: &str) -> Option<f32> {
    cell(t, row, column)?.parse().ok()
}

fn cell_int(t: &TwoDa, row: usize, column: &str) -> Option<i64> {
    let v = cell(t, row, column)?;
    v.parse::<i64>().ok().or_else(|| v.parse::<f32>().ok().map(|f| f as i64))
}

/// An environment map column: `default` (the area's map, the tileset's
/// `EnvMap`, which the renderer resolves: `chrome1` where there is no
/// area; read from the client), a texture, or blank or `****`: none.
fn env_map(value: Option<&str>) -> Option<String> {
    value.map(str::to_ascii_lowercase)
}

/// What a walk over many objects (a module's every placed creature)
/// keeps of the part models it has read, by model name: a body's parts
/// are the same few models on every creature, and each was read and
/// parsed again for each. Good for one game's load order as it is.
#[derive(Debug, Default)]
pub struct Remembered {
    /// [`creature::plt_fallbacks`]' answers.
    fallbacks: std::cell::RefCell<std::collections::HashMap<String, BTreeMap<String, String>>>,
    /// [`creature::helmet_textures`]' answers.
    helmets: std::cell::RefCell<std::collections::HashMap<String, BTreeMap<String, String>>>,
    /// [`Lookup::bitmaps`]' answers.
    bitmaps: std::cell::RefCell<std::collections::HashMap<String, Vec<String>>>,
    /// [`placeable_light`]'s answer: the same for every lit placeable.
    placeable_light: std::cell::OnceCell<PreviewLight>,
}

/// Resources the builders look up.
struct Lookup<'a> {
    game: &'a GameData,
    /// What the walk this is part of has looked up already.
    remembered: Option<&'a Remembered>,
}

impl<'a> Lookup<'a> {
    fn of(game: &'a GameData) -> Lookup<'a> {
        Lookup { game, remembered: None }
    }

    /// Whether the game has the model (by its lists: nothing is read).
    fn has_model(&self, name: &str) -> bool {
        mg_resman::ResKey::parse(name, ResType::MDL).is_some_and(|k| self.game.resman.contains(&k))
    }

    fn model(&self, name: &str) -> Option<Arc<Model>> {
        let data = self.game.resman.get_named(name, ResType::MDL).ok()?;
        Model::read(&data).ok().map(Arc::new)
    }

    /// Whether the game has a PLT of the name (cut to 16 characters).
    fn has_plt(&self, name: &str) -> bool {
        ResRef::cut(name)
            .is_some_and(|r| self.game.resman.contains(&mg_resman::ResKey::new(r, ResType::PLT)))
    }

    /// Whether the name is a material (MTR) that names a `texture0`: what
    /// a mesh naming it is drawn with, whatever else its part has.
    fn has_material_texture(&self, name: &str) -> bool {
        let Some(r) = ResRef::cut(name) else { return false };
        self.game
            .resman
            .get(&mg_resman::ResKey::new(r, ResType::MTR))
            .is_ok_and(|d| mg_image::mtr::Mtr::parse(&d).textures[0].is_some())
    }

    /// Even a material without its own picture replaces the old material.
    fn has_replacement(&self, name: &str) -> bool {
        let Some(r) = ResRef::cut(name) else { return false };
        let has = |t| self.game.resman.contains(&mg_resman::ResKey::new(r, t));
        [ResType::MTR, ResType::DDS, ResType::TGA, ResType::PLT].into_iter().any(has)
    }

    /// Whether a texture name resolves to anything (DDS, TGA, PLT, or an
    /// MTR that names a `texture0`), by the game's lists: cut to 16
    /// characters, as the renderer and the game find it (a longer name was
    /// taken for none here, and another texture put in its place). An MTR
    /// with no `texture0` (a part's normal and specular maps alone) gives
    /// the name no image, and the game goes on to the fallbacks (GitHub
    /// issue 37: `pfa0_bicepl001`'s own material, drawn in
    /// `pfh0_bicepl001.plt`).
    fn has_texture(&self, name: &str) -> bool {
        let Some(r) = ResRef::cut(name) else { return false };
        let key = |t| mg_resman::ResKey::new(r, t);
        [ResType::DDS, ResType::TGA, ResType::PLT]
            .into_iter()
            .any(|t| self.game.resman.contains(&key(t)))
            || self.has_material_texture(name)
    }

    /// The meshes' textures (lower case).
    fn bitmaps(&self, model: &str) -> Vec<String> {
        let read = || self.model(model).map_or_else(Vec::new, |m| bitmaps(&m));
        let Some(kept) = self.remembered else { return read() };
        if let Some(found) = kept.bitmaps.borrow().get(model) {
            return found.clone();
        }
        let found = read();
        kept.bitmaps.borrow_mut().insert(model.to_string(), found.clone());
        found
    }
}

/// Whether a mesh the model draws names no texture.
fn unnamed_mesh(m: &Model) -> bool {
    m.nodes.iter().any(
        |n| matches!(&n.kind, NodeKind::Mesh(mesh) if mesh.render && mesh.textures[0].is_none()),
    )
}

/// The textures of the meshes a model draws (lower case).
fn bitmaps(m: &Model) -> Vec<String> {
    let mut out: Vec<String> = m
        .nodes
        .iter()
        .filter_map(|n| match &n.kind {
            NodeKind::Mesh(mesh) if mesh.render => mesh.textures[0].clone(),
            _ => None,
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

#[cfg(all(test, feature = "render"))]
pub(crate) fn test_gpu() -> Option<mg_render::Gpu> {
    mg_testkit::gpu::hold();
    static BASE: std::sync::OnceLock<Option<mg_render::Gpu>> = std::sync::OnceLock::new();
    let base = BASE.get_or_init(|| {
        let g = mg_render::Gpu::headless();
        if g.is_none() {
            eprintln!("skipped: no GPU adapter");
        }
        g
    });
    base.as_ref().map(mg_render::Gpu::fresh)
}

#[cfg(test)]
mod tests {
    use mg_gff::Value;

    use super::*;

    fn pair(old: &str, new: &str, labels: (&str, &str)) -> Struct {
        let mut e = Struct::new(0);
        e.set(labels.0, Value::resref(ResRef::from_str(old).unwrap()));
        e.set(labels.1, Value::resref(ResRef::from_str(new).unwrap()));
        e
    }

    /// A scope's entry as a matrix: its goals (`ValueTo`), scaled by
    /// `ScaleX` alone and turned as the whole object's is; none for a scope
    /// the list lacks, or one that changes nothing.
    #[test]
    fn a_scope_s_visual_transform_is_a_matrix() {
        let axis = |v: f32| {
            let mut a = Struct::new(0);
            a.set("ValueTo", Value::Float(v));
            Value::Struct(a)
        };
        let mut head = Struct::new(6);
        head.set("Scope", Value::Int(254));
        head.set("ScaleX", axis(2.0));
        head.set("ScaleZ", axis(5.0));
        head.set("RotateX", axis(90.0));
        head.set("TranslateZ", axis(0.25));
        let mut plain = Struct::new(6);
        plain.set("Scope", Value::Int(253));
        plain.set("ScaleX", axis(1.0));
        let mut o = Struct::new(0);
        assert_eq!(scope_matrix(&o, 254), None);
        o.set("VisTransformList", Value::List(vec![head, plain]));
        let m = scope_matrix(&o, 254).unwrap();
        assert!(m.transform_point3(Vec3::X).abs_diff_eq(Vec3::new(0.0, 2.0, 0.25), 1e-5), "{m}");
        assert!(m.transform_vector3(Vec3::Z).abs_diff_eq(Vec3::Z * 2.0, 1e-5), "ScaleX alone");
        assert_eq!(scope_matrix(&o, 253), None, "changes nothing");
        assert_eq!(scope_matrix(&o, 0), None, "no base entry");
    }

    /// A dynamic placeable's tint locals become its material values, the
    /// object's for every MTR declaring `tdodTint` and a material's own
    /// by its name; a static one's none, as the client draws it.
    #[test]
    fn a_dynamic_placeable_s_tint_locals_reach_its_preview() {
        let var = |name: &str, value: &str| {
            let mut v = Struct::new(0);
            v.set("Name", Value::String(name.into()));
            v.set("Type", Value::Dword(3));
            v.set("Value", Value::String(value.into()));
            v
        };
        let mut utp = Struct::new(0);
        utp.set(
            "VarTable",
            Value::List(vec![var("tdod_tint", "#ff0000"), var("tdod_tint_dd_ctn_bedc", "#00ff00")]),
        );
        let values = tinted(Preview::model("bed"), &utp).base.material_values;
        let value = |m: Option<&str>, v: [f32; 4]| mg_image::mtr::MaterialValue {
            material: m.map(str::to_string),
            name: "tdodTint".into(),
            value: mg_image::mtr::Param::Float(v.to_vec()),
        };
        assert_eq!(
            values,
            [value(None, [1.0, 0.0, 0.0, 1.0]), value(Some("dd_ctn_bedc"), [0.0, 1.0, 0.0, 1.0])]
        );
        utp.set("Static", Value::Byte(1));
        assert_eq!(tinted(Preview::model("bed"), &utp).base.material_values, []);
    }

    /// The shader parameters saved on an object (`Material` ›
    /// `ShaderParams`, as the game writes them) reach its materials by
    /// name, an integer and a vector, before the tint its locals give.
    #[test]
    fn saved_shader_parameters_reach_the_preview() {
        let entry = |param: &str, ty: u8| {
            let mut e = Struct::new(0);
            e.set("Material", Value::String(b"MG_Mat".to_vec()));
            e.set("Param", Value::String(param.into()));
            e.set("Type", Value::Byte(ty));
            e.set("Int", Value::Int(7));
            e.set("Float1", Value::Float(0.5));
            e
        };
        let mut m = Struct::new(7);
        m.set("ShaderParams", Value::List(vec![entry("nOn", 1), entry("vTint", 2), entry("x", 9)]));
        let mut o = Struct::new(0);
        o.set("Material", Value::Struct(m));
        let values = shader_params(Preview::model("chest"), &o).base.material_values;
        let names: Vec<_> =
            values.iter().map(|v| (v.material.as_deref(), v.name.as_str())).collect();
        assert_eq!(
            names,
            [(Some("mg_mat"), "nOn"), (Some("mg_mat"), "vTint")],
            "unknown types left out"
        );
        assert_eq!(values[0].value, mg_image::mtr::Param::Int(7));
        assert_eq!(values[1].value, mg_image::mtr::Param::Float(vec![0.5, 0.0, 0.0, 0.0]));
    }

    #[test]
    fn replacements_reach_the_preview() {
        let mut o = Struct::new(0);
        let mut t = Struct::new(9);
        t.set(
            "TextureReplaceLi",
            Value::List(vec![
                pair("PLC_Chest1", "MG_New", ("OldTexture", "NewTexture")),
                pair("restored", "", ("OldTexture", "NewTexture")),
            ]),
        );
        o.set("TextureReplace", Value::Struct(t));
        let mut a = Struct::new(11);
        let list = [("pause1", "mg_idle"), ("Open", "close"), ("close", ""), ("open", "dead")]
            .map(|(old, new)| pair(old, new, ("OldAnimation", "NewAnimation")))
            .to_vec();
        a.set("AnimationReplace", Value::List(list));
        o.set("AnimationReplace", Value::Struct(a));
        let mut p = Preview::model("plc_chest1");
        p.idle = Some("pause1".into());
        // A PLT's fallback stays.
        p.base.textures.insert("restored".into(), "fallback".into());
        let game = listed_game(&[("mg_new", ResType::TGA)]);
        let placeable = mg_rules::ObjectKind::Placeable;
        o.set("Static", Value::Byte(1));
        let baked = finished(&game, placeable, p.clone(), &o);
        assert!(baked.base.replaced.is_empty());
        assert_eq!(baked.idle.as_deref(), Some("mg_idle"));
        o.set("Static", Value::Byte(0));
        let p = finished(&game, placeable, p, &o);
        assert_eq!(p.base.replaced.get("plc_chest1").map(String::as_str), Some("mg_new"));
        assert_eq!(p.base.textures.get("restored").map(String::as_str), Some("fallback"));
        assert_eq!(p.idle.as_deref(), Some("mg_idle"));
        // The whole list kept, for what else it plays: the first of a name
        // counts; an empty new name leaves the old.
        assert_eq!(p.animation_replace.len(), 4);
        assert_eq!(p.replaced_name("OPEN"), "close");
        assert_eq!(p.replaced_name("close"), "close");
        assert_eq!(p.replaced_name("walk"), "walk");
    }

    /// A door's and a placeable's states, saved as `AnimationState`, or
    /// as `Animation` by the engine for a placeable at run time (75 open,
    /// 76 closed: read in the client, `reading_door_states_and_a_replaced_idle`).
    #[test]
    fn states_are_the_idles_they_stand_in() {
        use mg_rules::ObjectKind::{Creature, Door, Placeable};
        let idles = |kind| (0..7).map(|s| state_idle(kind, s)).collect::<Vec<_>>();
        let door = ["closed", "opened1", "opened2", "closed", "closed", "closed", "closed"];
        assert_eq!(idles(Door), door.map(Some));
        let placeable = ["default", "open", "close", "dead", "on", "off", "default"];
        assert_eq!(idles(Placeable), placeable.map(Some));
        assert_eq!(state_idle(Creature, 1), None);
        let saved = |field: &str, v: i64| {
            let mut s = Struct::new(0);
            s.set(field, Value::Dword(v as u32));
            (saved_state(Placeable, &s), saved_state(Door, &s))
        };
        assert_eq!(saved("AnimationState", 2), (2, 2));
        assert_eq!(saved("Animation", 75), (1, 0), "a door saves AnimationState");
        assert_eq!(saved("Animation", 76), (2, 0));
        assert_eq!(saved("Animation", 3), (0, 0), "a value not read");
        assert_eq!(saved_state(Placeable, &Struct::new(0)), 0);
    }

    /// A creature's replacements reach its body (its PLT head too), not
    /// the items it wears or holds: in the client neither a helmet's nor a
    /// cloak's texture is replaced, by the field or the script call
    /// (`batch6_replaced_textures`, 2026-11-01).
    #[test]
    fn a_creature_s_replacements_leave_its_items_alone() {
        let mut o = Struct::new(0);
        let mut t = Struct::new(9);
        let list = ["pmh0_head001", "helm_001"]
            .map(|old| pair(old, "mgred", ("OldTexture", "NewTexture")))
            .to_vec();
        t.set("TextureReplaceLi", Value::List(list));
        o.set("TextureReplace", Value::Struct(t));
        let mut p = Preview::model("c_body");
        p.parts.push(Part::new("pmh0_head001"));
        p.parts.push(Part { item: true, ..Part::new("helm_001") });
        let p = replaced(&listed_game(&[("mgred", ResType::TGA)]), p, &o);
        let new = |part: &Part, old: &str| part.replaced.get(old).cloned();
        assert_eq!(new(&p.parts[0], "pmh0_head001").as_deref(), Some("mgred"), "the head");
        assert_eq!(new(&p.parts[1], "helm_001"), None, "the helmet");
    }

    /// The client's renames (`part_textures_renamed_look`, 2026-11-25): to
    /// an MTR naming a `texture0` (with a TGA or PLT of the name or not),
    /// or to a TGA alone, made; to an MTR naming none (beside a TGA of the
    /// name too), or to nothing, the old texture kept.
    #[test]
    fn a_rename_to_nothing_drawable_keeps_the_old_texture() {
        let game = listed_game(&[
            ("metal", ResType::MTR),
            ("metal", ResType::TGA),
            ("skin", ResType::PLT),
            ("blue", ResType::TGA),
            ("no_image", ResType::MTR),
            ("no_image", ResType::TGA),
        ]);
        let news = ["metal", "skin", "blue", "no_image", "nothing"];
        let mut o = Struct::new(0);
        let mut t = Struct::new(9);
        let list = news
            .iter()
            .map(|n| pair(&format!("old_{n}"), n, ("OldTexture", "NewTexture")))
            .collect();
        t.set("TextureReplaceLi", Value::List(list));
        o.set("TextureReplace", Value::Struct(t));
        let p = replaced(&game, Preview::model("plc_box"), &o);
        let got: Vec<_> =
            news.iter().map(|n| p.base.replaced.get(&format!("old_{n}")).cloned()).collect();
        let want =
            [Some("metal"), Some("skin"), Some("blue"), Some("no_image"), Some("old_nothing")];
        assert_eq!(got, want.map(|w| w.map(String::from)));
    }

    /// A game whose one hak lists these resources ([`Listed`]).
    fn listed_game(names: &[(&str, ResType)]) -> GameData {
        let keys = names.iter().map(|(n, t)| mg_resman::ResKey::parse(n, *t).unwrap()).collect();
        let mut rm = mg_resman::ResMan::new();
        rm.add(mg_resman::priority::HAK_USER, "hak:x", mg_resman::LayerClass::Erf, Listed(keys));
        GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH))
    }

    /// A container that lists its resources and gives none.
    #[derive(Debug)]
    struct Listed(Vec<mg_resman::ResKey>);

    impl mg_resman::Container for Listed {
        fn contains(&self, key: &mg_resman::ResKey) -> bool {
            self.0.contains(key)
        }
        fn read(
            &self,
            key: &mg_resman::ResKey,
        ) -> Result<std::borrow::Cow<'_, [u8]>, mg_resman::ResError> {
            // (A material is read for its `texture0`: one with none is no
            // texture, `no_image` here.)
            match key.restype {
                ResType::MTR if key.resref.as_str() == Some("no_image") => {
                    Ok(b"texture1 normal_n\n".as_slice().into())
                }
                ResType::MTR => Ok(b"texture0 metal_d\n".as_slice().into()),
                _ => panic!("{key} was read to ask whether it is there"),
            }
        }
        fn keys(&self) -> Box<dyn Iterator<Item = mg_resman::ResKey> + '_> {
            Box::new(self.0.iter().copied())
        }
        fn len(&self) -> usize {
            self.0.len()
        }
    }

    /// Whether a model or a texture is there is asked of the lists, not by
    /// reading it (a creature asks of every part it might wear, and a
    /// hak's resource is read from its file each time); only a material
    /// that is a name's one resource is read, for its `texture0`.
    #[test]
    fn asking_whether_a_model_or_a_texture_is_there_reads_nothing() {
        let key = |n: &str, t| mg_resman::ResKey::parse(n, t).unwrap();
        let listed = Listed(vec![
            key("c_orc", ResType::MDL),
            key("c_orc", ResType::DDS),
            key("old", ResType::TGA),
            key("skin", ResType::PLT),
            key("metal", ResType::MTR),
            key("no_image", ResType::MTR),
            key("c_drgdeep_hed_ne", ResType::DDS),
        ]);
        let mut rm = mg_resman::ResMan::new();
        rm.add(mg_resman::priority::HAK_USER, "hak:x", mg_resman::LayerClass::Erf, listed);
        let game = GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH));
        let lk = Lookup::of(&game);
        assert!(lk.has_model("c_orc") && !lk.has_model("c_elf"));
        assert!(!lk.has_model("a name too long for a resource"));
        for texture in ["c_orc", "old", "skin", "metal"] {
            assert!(lk.has_texture(texture), "{texture}");
        }
        assert!(!lk.has_texture("none"));
        assert!(!lk.has_texture("no_image"), "a material with no texture0");
        // A longer name, as the game reads it: its first 16 characters.
        assert!(lk.has_texture("c_drgdeep_hed_new"));
    }
}
