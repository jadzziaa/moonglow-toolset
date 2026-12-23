//! Areas as the area editor shows them: the tile grid with its lights and
//! animation loops, the objects placed in it (the GIT's lists) with their
//! models and outlines, and the area's sun, moon, fog and sky.
//!
//! [`AreaModel`] reads an area (its ARE and GIT) without the GPU, or is
//! built from plain values ([`values`]: what a game client has of an area,
//! with no files); [`AreaScene`] loads the models and builds the renderer's
//! scene from it at a moment of the day, and follows its objects as they
//! are added, moved and taken out ([`AreaScene::update_objects`]), and its
//! tiles as a server sets them anew ([`AreaModel::set_tiles`], then
//! [`AreaScene::update_tiles`] and [`walk::Ground::update_tiles`]: only
//! those tiles loaded again).
//!
//! The editing half (undoable edits, painting, Resize, Change Tileset,
//! the tileset's palette) is the default feature `edit`, with the editor's
//! workspace (mg-edit) and the module's (mg-module); without it, the scene
//! alone.
//!
//! Conventions (checked in the engine, `tests/engine_facings.rs`): tile
//! (x, y) is `Tile_List[y * Width + x]`, 10 m square, its centre at
//! (10x + 5, 10y + 5) and its floor at `Tile_Height` height steps; a tile
//! turns `Tile_Orientation` quarter turns counter-clockwise. The game turns
//! an object's model by its facing less 90°: a door's or placeable's
//! `Bearing` is that turn itself; the other objects' orientation vector
//! points along their facing.

use std::collections::{HashMap, HashSet};
use std::f32::consts::FRAC_PI_2;

use glam::{Mat4, Quat, Vec3};
use mg_core::{ResRef, ResType};
use mg_gff::Struct;
use mg_preview::Preview;
use mg_resman::ResKey;
use mg_rules::GameData;
use mg_set::Tileset;

pub mod arrange;
pub mod border;
#[cfg(feature = "edit")]
pub mod edit;
pub mod grass;
mod grass_view;
pub mod live;
pub mod marker;
pub mod pick;
pub mod player_light;
#[cfg(feature = "edit")]
pub mod reshape;
#[cfg(feature = "edit")]
pub mod retile;
mod scene;
#[cfg(feature = "edit")]
pub mod terrain;
pub mod values;
pub mod walk;

pub use grass_view::{CHUNK, GrassDraw, Grown, chunk_of, grass_chosen};
pub use live::{EffectDuration, EffectKey, Live, Notice, ObjectKey};
pub use mg_rules::rows::{REPLACE_TEX, replacement_row, replacement_value};
pub use scene::{
    AreaScene, BareLight, EffectError, GAME_CAMERA, Projectile, SceneCounts, Sight, SimKey, Usage,
    View, fog, fog_from, overview, placed_models,
};

/// A tile's edge, metres.
pub const TILE_SIZE: f32 = 10.0;

/// How far above the ground sounds are placed, metres (three quarters of
/// the sounds in the shipped areas stand exactly this high).
pub const SOUND_HEIGHT: f32 = 1.5;

/// How near in the ground plane door hooks are to stand one above another
/// ([`AreaModel::hook_stack`]), metres: doorways of two floors of a tile
/// (`trm02`'s tile 331, 4 m apart in height, at one spot).
pub const HOOK_STACK: f32 = 0.5;

/// Why an area's tileset could not be read.
#[derive(Debug, thiserror::Error)]
pub enum AreaError {
    #[error("tileset {0}: not found")]
    NoTileset(ResRef),
    #[error("tileset {0}: {1}")]
    Tileset(ResRef, mg_set::SetError),
}

/// Reads the tileset `resref` (`.set`) through the game's resources.
pub fn tileset(game: &GameData, resref: ResRef) -> Result<Tileset, AreaError> {
    let data = game
        .resman
        .get(&ResKey::new(resref, ResType::SET))
        .map_err(|_| AreaError::NoTileset(resref))?;
    Tileset::parse(&data, game.language.codepage()).map_err(|e| AreaError::Tileset(resref, e))
}

/// A tile of the grid, as the ARE places it.
#[derive(Debug, Clone, PartialEq)]
pub struct AreaTile {
    /// Its index in `Tile_List`.
    pub index: usize,
    pub column: u32,
    pub row: u32,
    /// `Tile_ID`: the tileset's tile.
    pub id: i64,
    /// The tile's model (lower case); `None` when the tileset has no such
    /// tile or was not found.
    pub model: Option<String>,
    /// In height steps.
    pub height: i32,
    /// Quarter turns counter-clockwise.
    pub orientation: u8,
    /// lightcolor.2da rows of main lights 1 and 2 (0: black, none).
    pub main_lights: [u8; 2],
    /// Source lights 1 and 2: the flame animation (`fx_flame01`) played at
    /// the tile's `sl1`/`sl2` node, 0 for none.
    pub source_lights: [u8; 2],
    /// Whether animation loops `animloop01`..`03` play.
    pub anim_loops: [bool; 3],
    /// The texture the model's `replace_tex` is drawn with (lower case):
    /// see [`replacement_row`] (`mg_rules::rows`).
    pub replace_texture: Option<String>,
    /// The centre of the tile's floor.
    pub position: Vec3,
}

impl AreaTile {
    /// Places the tile's model.
    pub fn transform(&self) -> Mat4 {
        Mat4::from_rotation_translation(
            Quat::from_rotation_z(f32::from(self.orientation) * FRAC_PI_2),
            self.position,
        )
    }
}

/// Which of a tile's lights and animation loops its model has: what
/// Aurora's Tile Properties enables (the others are greyed out). The
/// tileset's `MainLight1`..`AnimLoop3` flags don't tell (the game's sets
/// have 1 for every tile); the model does: a light node `<model>ml1` or
/// `ml2` for a main light, a node (a dummy) `<model>sl1` or `sl2` where a
/// source light's flame goes, and an animation `animloop01`..`03` for a
/// loop. Its replacement texture (EE's Tile Properties alone: Aurora has
/// none) where a mesh is drawn with a texture named `replace_tex`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TileFeatures {
    pub main: [bool; 2],
    pub source: [bool; 2],
    pub loops: [bool; 3],
    pub replace: bool,
}

impl TileFeatures {
    /// Every light and loop (what a model not found is taken to have).
    pub const ALL: TileFeatures =
        TileFeatures { main: [true; 2], source: [true; 2], loops: [true; 3], replace: true };

    /// What tile model `model`, read from resource `resref`, has. A node
    /// counts named after the model's own name or the resource's (they
    /// are the same in the game's tilesets), case aside.
    pub fn of(model: &mg_mdl::Model, resref: &str) -> TileFeatures {
        // (A main light is a light node; a source light's place any node.)
        let has = |suffix: &str, light: bool| named_node(model, resref, suffix, light).is_some();
        let source = |slot: usize| source_light_node(model, resref, slot).is_some();
        TileFeatures {
            main: [has("ml1", true), has("ml2", true)],
            source: [source(1), source(2)],
            loops: ["animloop01", "animloop02", "animloop03"].map(|a| model.animation(a).is_some()),
            replace: model.draws_texture(REPLACE_TEX),
        }
    }

    /// What any of `all` has (Aurora's Tile Properties of several tiles
    /// enables what any of them has).
    pub fn union(all: impl IntoIterator<Item = TileFeatures>) -> TileFeatures {
        all.into_iter().fold(TileFeatures::default(), |a, b| TileFeatures {
            main: [a.main[0] | b.main[0], a.main[1] | b.main[1]],
            source: [a.source[0] | b.source[0], a.source[1] | b.source[1]],
            loops: [a.loops[0] | b.loops[0], a.loops[1] | b.loops[1], a.loops[2] | b.loops[2]],
            replace: a.replace | b.replace,
        })
    }
}

/// A place a door can stand: a tile's door hook (the tileset's
/// `[TILEnDOORm]`), where Aurora puts a door placed near it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoorHook {
    pub tile: usize,
    /// doortypes.2da row (0: generic doors).
    pub door_type: i32,
    pub position: Vec3,
    /// The door's `Bearing` there, radians in (−π, π] (the hook's
    /// orientation turned with the tile).
    pub bearing: f32,
}

/// What an object in an area is: the GIT list it is in.
pub use mg_rules::ObjectKind;

/// An EE visual transform (scale, rotation in degrees and translation of
/// the model, not of the object): `VisTransformList`'s entry for scope 0,
/// or the older `VisualTransform` struct. The fields as the file has them
/// (`ScaleX`… `TranslateZ`); what they do to the model is
/// [`VisualTransform::matrix`], as the game client draws it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VisualTransform {
    /// `ScaleX`, `ScaleY`, `ScaleZ`. The game scales the model by `ScaleX`
    /// alone, the same every way (the script's one `SCALE`); Aurora and
    /// Adjust Location write the three alike.
    pub scale: Vec3,
    /// `RotateX`, `RotateY`, `RotateZ` (Adjust Location's X, Y and Z
    /// Rotation), degrees. Not about the axes they are named for: X Rotation
    /// turns the model about its upright axis (as Bearing does), Y Rotation
    /// tips it about its own X (east at Bearing 0) and Z Rotation leans it
    /// about its own Y.
    pub rotate: Vec3,
    /// `TranslateX`, `TranslateY`, `TranslateZ`: metres along the object's
    /// own axes (turned by its Bearing, not by the rotation above).
    pub translate: Vec3,
}

impl Default for VisualTransform {
    fn default() -> VisualTransform {
        VisualTransform { scale: Vec3::ONE, rotate: Vec3::ZERO, translate: Vec3::ZERO }
    }
}

impl VisualTransform {
    /// A placed object's, as its model is drawn with it (`None` without
    /// one): [`mg_rules::placement::visual_transform`].
    pub fn read(s: &Struct) -> Option<VisualTransform> {
        let t = mg_rules::placement::visual_transform(s)?;
        Some(VisualTransform {
            scale: Vec3::from(t.scale),
            rotate: Vec3::from(t.rotate),
            translate: Vec3::from(t.translate),
        })
    }

    pub fn is_identity(&self) -> bool {
        *self == VisualTransform::default()
    }

    /// The model's placement within the object, as the game client draws
    /// it (`visual_transforms_look` in `client_render.rs`): scaled by
    /// `ScaleX` every way; leaned about its Y by `RotateZ`, then tipped
    /// about its X by `RotateY`, then turned about its upright axis by
    /// `RotateX`; then moved by the translation.
    pub fn matrix(&self) -> Mat4 {
        mg_preview::visual_matrix(self.scale.x, self.rotate.into(), self.translate.into())
    }

    /// The rotation alone (of [`VisualTransform::matrix`]).
    pub fn turn(&self) -> Mat4 {
        mg_preview::visual_turn(self.rotate.into())
    }
}

/// An object placed in the area.
#[derive(Debug, Clone, PartialEq)]
pub struct AreaObject {
    pub kind: ObjectKind,
    /// Its index in its GIT list.
    pub index: usize,
    pub position: Vec3,
    /// The model's turn around Z (its facing less 90°), radians.
    pub rotation: f32,
    /// An item's `XOrientation` and `YOrientation` as read
    /// ([`values::Object::facing`]).
    pub facing: Option<[f32; 2]>,
    pub tag: String,
    /// The blueprint it was made from (`TemplateResRef`; a store's
    /// `ResRef`).
    pub template: Option<ResRef>,
    /// Its models: creatures, doors, items, placeables, and the markers of
    /// waypoints (their flags) and stores. `None` for the others (drawn as markers) and when its
    /// appearance cannot be shown (see `problem`).
    pub preview: Option<Preview>,
    /// Why a creature, door, item or placeable has no preview.
    pub problem: Option<String>,
    /// A trigger's or encounter's outline, world space.
    pub outline: Vec<Vec3>,
    /// Its model's visual transform.
    pub visual: Option<VisualTransform>,
    /// Every entry of its `VisTransformList`: the whole object's (scope 0)
    /// with its animation speed and lerps in progress, and a creature's
    /// head, tail, wings and cloak (drawn on those parts:
    /// `mg_preview::scope_matrix`). What Adjust Location shows of them.
    pub scopes: Vec<mg_rules::placement::Scoped>,
    /// A placeable's `Static`: part of the scenery. The game gives a
    /// static placeable no visual transform (Aurora resets it).
    pub is_static: bool,
    /// A trigger's `Type` (0 generic, 1 area transition, 2 trap).
    pub trigger_type: i64,
    /// Its conversation (`Conversation`), if it has one.
    pub conversation: Option<ResRef>,
    /// An encounter's spawn points (`SpawnPointList`), world space.
    pub spawn_points: Vec<Vec3>,
    /// Each spawn point's facing (`Orientation`): radians anticlockwise
    /// from east, the way what spawns there faces.
    pub spawn_facings: Vec<f32>,
    /// Locked in the area editor ([`LOCKED`]): not picked by clicks or boxes.
    pub locked: bool,
    /// Its outline's own color, red, green and blue ([`OUTLINE_COLOR`],
    /// an encounter's); `None`, its kind's.
    pub outline_color: Option<[u8; 3]>,
    /// Its small height above the floor set by hand ([`LIFTED`]): kept
    /// when it is dragged, copied or pasted.
    pub lifted: bool,
    /// A door's or placeable's `AnimationState` (a door: 0 closed, 1 and 2
    /// open one way or the other).
    pub state: u8,
    /// How an item is turned where it lies (`mg_preview::ground_turn`:
    /// baseitems.2da's `RotateOnGround`).
    pub laid: u8,
    /// Its caller's key ([`values::Object::key`]): what its playback
    /// ([`Live`]) and its particles ([`SimKey`]) are kept by. `None` for
    /// an area read from files.
    pub key: Option<ObjectKey>,
    /// A door's or placeable's trap ([`values::Trap`]); `None`, none.
    pub trap: Option<values::Trap>,
}

/// The field Moonglow marks a locked object with: a byte the game and
/// Aurora don't read (Aurora drops it when it saves). A nasher project
/// keeps it out of its files (`mg_module::locks`).
pub use mg_rules::placement::LOCKED;

/// The field Moonglow keeps a placed encounter's own outline color in
/// (a DWORD 0x00BBGGRR the game and Aurora don't read).
pub use mg_rules::placement::OUTLINE_COLOR;

/// The field Moonglow marks an object with whose small height above the
/// floor the builder set by hand (a byte the game and Aurora don't read).
pub use mg_rules::placement::LIFTED;

impl AreaObject {
    /// Reads the object `index` of the GIT list of `kind`: its values
    /// ([`values::Object::read`]) made an object ([`AreaObject::from_values`]).
    pub fn read(game: &GameData, kind: ObjectKind, index: usize, s: &Struct) -> AreaObject {
        AreaObject::from_values(index, values::Object::read(game, kind, s))
    }

    /// The object `o`, the `index`th of its kind in its area (its place in
    /// its GIT list: what its particles are kept by between updates of the
    /// scene, and [`AreaModel::object`] finds it by).
    pub fn from_values(index: usize, o: values::Object) -> AreaObject {
        let (preview, problem) = o.look.split();
        let (spawn_points, spawn_facings) = o.spawn_points.into_iter().unzip();
        AreaObject {
            kind: o.kind,
            index,
            position: o.position,
            rotation: o.rotation,
            facing: o.facing,
            tag: o.tag,
            template: o.template,
            preview,
            problem,
            outline: o.outline.into_iter().map(|p| o.position + p).collect(),
            visual: o.visual,
            scopes: o.scopes,
            is_static: o.is_static,
            trigger_type: o.trigger_type,
            conversation: o.conversation,
            spawn_points,
            spawn_facings,
            locked: o.locked,
            lifted: o.lifted,
            outline_color: o.outline_color,
            state: o.state,
            laid: o.laid,
            key: o.key,
            trap: o.trap,
        }
    }

    /// Sets a door's or placeable's `AnimationState` (the saved rest state,
    /// [`mg_preview::state_idle`]: a door's 0 closed, 1 `opened1`, 2
    /// `opened2`) and the idle its look stands in, through its
    /// `AnimationReplace` ([`mg_preview::Preview::replaced_name`]): the two
    /// copies kept in step. The scene shows it once told
    /// ([`AreaScene::update_objects`] of it), and where creatures may walk
    /// once told ([`walk::Walkable::update_objects`], or
    /// [`walk::Walkable::set_door`] for a door alone). A playback
    /// ([`Live`]) never sets it: a door opened by `opening1` played once and
    /// held is set to 1 by its caller when the play ends
    /// ([`Notice::Ended`]), and then stopped, blending into its new idle.
    pub fn set_state(&mut self, state: u8) {
        self.state = state;
        if let Some(p) = &mut self.preview
            && let Some(idle) = mg_preview::state_idle(self.kind, state)
        {
            p.idle = Some(p.replaced_name(idle).to_string());
        }
    }

    /// Moves it to `position`, its model turned `rotation` (its facing less
    /// a quarter turn, as [`AreaObject::rotation`]): its outline goes with
    /// it (an encounter's spawn points, which the file keeps where they are
    /// in the area, stay). What a game client does each frame an object
    /// walks; the scene takes it as it is drawn next, with no update
    /// ([`AreaScene::update_objects`] says what does need one).
    pub fn move_to(&mut self, position: Vec3, rotation: f32) {
        let by = position - self.position;
        for p in &mut self.outline {
            *p += by;
        }
        self.position = position;
        self.rotation = rotation;
    }

    /// The object `index` of the GIT list of `kind` as it is placed (where
    /// it stands, how it turns, its outline and fields), without the game:
    /// no preview, and an item not turned as it lies.
    pub fn placed(kind: ObjectKind, index: usize, s: &Struct) -> AreaObject {
        AreaObject::from_values(index, values::Object::placed(kind, s))
    }

    /// Where it stands and how it turns, as the game's server has it
    /// (where its walkmesh lies; [`AreaObject::model_transform`] is where
    /// the client draws its model).
    pub fn transform(&self) -> Mat4 {
        self.turned(self.rotation)
    }

    /// The turn the game client draws its model with: its own cut to a
    /// tenth of a degree below for a door, an item or a placeable, as
    /// the server sends it ([`mg_rules::placement::client_turn`]; issue
    /// 65: a wall of panels turned 90° shows steps between them). An
    /// item's comes from its `XOrientation` and `YOrientation` while it
    /// is turned as read, else from those it would be written with.
    pub fn client_rotation(&self) -> f32 {
        let read = self.facing.filter(|[x, y]| {
            (*x != 0.0 || *y != 0.0) && y.atan2(*x) - std::f32::consts::FRAC_PI_2 == self.rotation
        });
        mg_rules::placement::client_turn(self.kind, self.rotation, read)
    }

    /// [`AreaObject::transform`] turned `rotation` instead.
    fn turned(&self, rotation: f32) -> Mat4 {
        let stands =
            Mat4::from_rotation_translation(Quat::from_rotation_z(rotation), self.position);
        // An item lies as its base item says (`RotateOnGround`): a sword
        // and a shield on their flat, a potion stood up.
        match self.laid {
            1 => stands * Mat4::from_rotation_y(FRAC_PI_2),
            2 => stands * Mat4::from_rotation_x(FRAC_PI_2),
            _ => stands,
        }
    }

    /// Where its model is drawn: where it stands, turned as the client
    /// turns it ([`AreaObject::client_rotation`]), with its visual
    /// transform if it takes one (the game draws a static placeable
    /// upright whatever its file says: `placeables_look`, in the client).
    pub fn model_transform(&self) -> Mat4 {
        let stands = self.turned(self.client_rotation());
        match &self.visual {
            Some(v) if self.takes_visual_transform() => stands * v.matrix(),
            _ => stands,
        }
    }

    /// Whether its model takes a visual transform: creatures, items,
    /// doors and placeables that aren't static.
    pub fn takes_visual_transform(&self) -> bool {
        match self.kind {
            ObjectKind::Creature | ObjectKind::Item | ObjectKind::Door => true,
            ObjectKind::Placeable => !self.is_static,
            _ => false,
        }
    }

    /// Its facing (what `GetFacing` reports), radians counter-clockwise
    /// from east.
    pub fn facing(&self) -> f32 {
        self.rotation + FRAC_PI_2
    }
}

/// The index of the tile under the point (`x`, `y`) of an area of `tiles`
/// tiles laid `width` to a row from the south-west; `None` outside it
/// (west or south of it, past its width or its last tile, or for a
/// coordinate that is no number). The one place a point becomes a tile:
/// a point far off wraps onto no row.
pub fn tile_at(width: u32, tiles: usize, x: f32, y: f32) -> Option<usize> {
    if !(x >= 0.0 && y >= 0.0) {
        return None;
    }
    // (A float past a `u32` becomes the largest one.)
    let (column, row) = ((x / TILE_SIZE) as u32, (y / TILE_SIZE) as u32);
    let i = (row as usize).checked_mul(width as usize)?.checked_add(column as usize)?;
    (column < width && i < tiles).then_some(i)
}

/// The node of tile model `model` (read from resource `resref`) where
/// source light `slot` (1 or 2) has its flame: the one named
/// `<model>sl1` or `<model>sl2`, after the model's own name or the
/// resource's (the same in the game's tilesets), case aside. What Tile
/// Properties enables a source light by and where the area's view puts
/// its flame are this one node: one that only ends in `sl1` (`torchesl1`)
/// is not it.
pub fn source_light_node(model: &mg_mdl::Model, resref: &str, slot: usize) -> Option<usize> {
    named_node(model, resref, &format!("sl{slot}"), false)
}

/// The node of `model` named `<model><suffix>` (by its own name or by
/// `resref`), a light node if `light`.
fn named_node(model: &mg_mdl::Model, resref: &str, suffix: &str, light: bool) -> Option<usize> {
    model.nodes.iter().position(|n| {
        let named = [model.name.as_str(), resref].iter().any(|base| {
            n.name.len() == base.len() + suffix.len()
                && n.name.get(..base.len()).is_some_and(|b| b.eq_ignore_ascii_case(base))
                && n.name.get(base.len()..).is_some_and(|s| s.eq_ignore_ascii_case(suffix))
        });
        named && (!light || matches!(n.kind, mg_mdl::NodeKind::Light(_)))
    })
}

/// Tile `index` of a grid `width` tiles wide settled from its values
/// `t`, as [`AreaModel::from_values`] settles it: its model from the
/// tileset (none for a tile the tileset has not, or a hole in it), its
/// place (`step`: the tileset's height step), its turn modulo 4, its
/// height within 1024 steps and its replacement texture
/// (`replacements`: replacetexture.2da).
fn settle_tile(
    index: usize,
    t: &values::Tile,
    width: u32,
    step: f32,
    tileset: Option<&Tileset>,
    replacements: Option<&mg_2da::TwoDa>,
) -> AreaTile {
    let id = t.id;
    let model = tileset.and_then(|s| {
        let tile = usize::try_from(id).ok().and_then(|i| s.tiles.get(i));
        // (A hole in the tileset: nothing, as in the game.)
        tile.filter(|t| !t.is_hole()).map(|t| t.model.to_ascii_lowercase())
    });
    let (column, row) = (index as u32 % width.max(1), index as u32 / width.max(1));
    let tile_height = t.height.clamp(-1024, 1024);
    AreaTile {
        index,
        column,
        row,
        id,
        model,
        height: tile_height,
        orientation: t.orientation % 4,
        main_lights: t.main_lights,
        source_lights: t.source_lights.map(|s| s.map_or(0, std::num::NonZeroU8::get)),
        anim_loops: t.anim_loops,
        replace_texture: replacements.and_then(|table| {
            let row = usize::try_from(t.replace_texture?).ok()?;
            Some(table.get(row, "TEXTURENAME")?.to_ascii_lowercase())
        }),
        position: Vec3::new(
            (column as f32 + 0.5) * TILE_SIZE,
            (row as f32 + 0.5) * TILE_SIZE,
            tile_height as f32 * step,
        ),
    }
}

/// What [`AreaModel::problems`] says of `tiles` (with their tileset):
/// how many are not in it, and the holes in it they name.
fn tile_problems(tiles: &[AreaTile], tileset: Option<&Tileset>) -> Vec<String> {
    let Some(set) = tileset else { return Vec::new() };
    let mut unknown = 0;
    let mut holes = Vec::new();
    for t in tiles {
        match usize::try_from(t.id).ok().and_then(|i| set.tiles.get(i)) {
            None => unknown += 1,
            Some(tile) if tile.is_hole() && !holes.contains(&t.id) => holes.push(t.id),
            Some(_) => {}
        }
    }
    let mut problems = Vec::new();
    if unknown > 0 {
        problems.push(format!("{unknown} tiles are not in the tileset"));
    }
    if !holes.is_empty() {
        holes.sort_unstable();
        let named: Vec<String> = holes.iter().map(|t| format!("tile {t}")).collect();
        problems.push(format!(
            "the tileset names no model for {} (its section or Model= is missing)",
            named.join(", ")
        ));
    }
    problems
}

/// The tile border of `tiles` (an area `size` tiles, of the tileset
/// `tileset` named `name`, `step` its height step): [`border::border`]
/// with the tileset's edge table; none without the tileset or its table,
/// and whether the tileset was found without its table.
fn tiles_border(
    game: &GameData,
    tileset: Option<&Tileset>,
    name: Option<ResRef>,
    tiles: &[AreaTile],
    size: (u32, u32),
    step: f32,
) -> (Vec<border::BorderTile>, bool) {
    match (tileset, name) {
        (Some(set), Some(name)) => match game.table(&border::edge_table(&name.to_string())) {
            Ok(t) => (border::border(set, &border::edge_rows(&t), tiles, size, step), false),
            Err(_) => (Vec::new(), true),
        },
        _ => (Vec::new(), false),
    }
}

/// The door hooks of `tiles` (with the tileset they are from), each
/// where [`mg_tiles::door_hooks`] puts it.
fn tiles_hooks(tiles: &[AreaTile], tileset: Option<&Tileset>) -> Vec<DoorHook> {
    let Some(set) = tileset else { return Vec::new() };
    let mut out = Vec::new();
    for t in tiles {
        let Some(tile) = usize::try_from(t.id).ok().and_then(|i| set.tiles.get(i)) else {
            continue;
        };
        let hooks = mg_tiles::door_hooks(tile, t.position, t.orientation);
        out.extend(hooks.map(|(door_type, position, bearing)| DoorHook {
            tile: t.index,
            door_type,
            position,
            bearing,
        }));
    }
    out
}

/// Sun or moon settings of an area.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sky {
    /// 0x00BBGGRR.
    pub ambient: u32,
    pub diffuse: u32,
    pub fog_color: u32,
    /// 0 (none) to 15.
    pub fog_amount: u8,
    pub shadows: bool,
}

impl Sky {
    fn read(are: &Struct, prefix: &str) -> Sky {
        let int = |label: &str| are.integer(&format!("{prefix}{label}")).unwrap_or(0);
        Sky {
            ambient: int("AmbientColor") as u32,
            diffuse: int("DiffuseColor") as u32,
            fog_color: int("FogColor") as u32,
            fog_amount: int("FogAmount").clamp(0, 255) as u8,
            shadows: int("Shadows") != 0,
        }
    }
}

/// An area's lighting.
#[derive(Debug, Clone, PartialEq)]
pub struct Lighting {
    pub sun: Sky,
    pub moon: Sky,
    /// Always night (`IsNight`), unless the day cycles.
    pub is_night: bool,
    pub day_night_cycle: bool,
    /// Where fog ends and tiles stop being drawn (`FogClipDist`, 45 when
    /// missing).
    pub fog_clip: f32,
    /// skyboxes.2da row, 0 for none.
    pub sky_box: u32,
    /// The tileset's environment map (`default` textures reflect it).
    pub env_map: Option<String>,
    pub shadow_opacity: u8,
    /// The ARE's `Flags` (1 interior, 2 underground, 4 natural) and
    /// `WindPower` (0 to 2): what the game's shaders read of the area
    /// (`areaFlags`, `areaGlobalWind`: wind-swayed grass and leaves).
    pub flags: u32,
    pub wind_power: i64,
    /// The directions towards the sun and the moon its GIT gives
    /// (`AreaProperties` `SunDirectionX/Y/Z`, `MoonDirectionX/Y/Z`), which
    /// the client lights the area and casts its shadows by (seen:
    /// `reading_git_sun_direction` in `client_render.rs`); `None`: the
    /// game's own.
    pub sun_direction: Option<Vec3>,
    pub moon_direction: Option<Vec3>,
    /// The wallpaper's color its GIT's `tdod_wallpaper` local gives (The
    /// Domains of Dread's colorways, [`mg_rules::tint`]): what the
    /// module's script sets as `scriptableVec1` for a player who enters.
    pub wallpaper: Option<[f32; 3]>,
}

impl Lighting {
    /// [`Lighting::read`], with the directions of the sun and moon the
    /// GIT whose root is `git` gives.
    pub fn read_with(are: &Struct, git: &Struct, tileset: Option<&Tileset>) -> Lighting {
        Lighting::fields(are, git).settled(tileset)
    }

    /// The ARE's and GIT's fields as they are (what is missing a default;
    /// no direction normalized, no range settled, no environment map):
    /// [`values::Area::read`]'s.
    pub(crate) fn fields(are: &Struct, git: &Struct) -> Lighting {
        let props = match git.get("AreaProperties") {
            Some(mg_gff::Value::Struct(p)) => Some(p),
            _ => None,
        };
        let direction = |prefix: &str| {
            let props = props?;
            let c = |axis: &str| props.float(&format!("{prefix}Direction{axis}"));
            Some(Vec3::new(c("X")?, c("Y")?, c("Z")?))
        };
        let to_u32 = |v: i64| v.clamp(0, i64::from(u32::MAX)) as u32;
        Lighting {
            sun: Sky::read(are, "Sun"),
            moon: Sky::read(are, "Moon"),
            is_night: are.integer("IsNight").unwrap_or(0) != 0,
            day_night_cycle: are.integer("DayNightCycle").unwrap_or(0) != 0,
            fog_clip: are.float("FogClipDist").unwrap_or(45.0),
            sky_box: to_u32(are.integer("SkyBox").unwrap_or(0)),
            env_map: None,
            shadow_opacity: are.integer("ShadowOpacity").unwrap_or(0).clamp(0, 255) as u8,
            flags: to_u32(are.integer("Flags").unwrap_or(0)),
            wind_power: are.integer("WindPower").unwrap_or(0),
            sun_direction: direction("Sun"),
            moon_direction: direction("Moon"),
            wallpaper: mg_rules::tint::wallpaper(git),
        }
    }

    /// Settled as the model holds it (from fields or a client's values):
    /// the directions to the sun and moon of unit length (none for one of
    /// no length or not a number), the shadows' opacity at most 100, and
    /// the tileset's environment map.
    pub(crate) fn settled(self, tileset: Option<&Tileset>) -> Lighting {
        let direction = |d: Option<Vec3>| {
            d.filter(|d| d.is_finite() && d.length_squared() > 1e-12).map(Vec3::normalize)
        };
        Lighting {
            sun_direction: direction(self.sun_direction),
            moon_direction: direction(self.moon_direction),
            shadow_opacity: self.shadow_opacity.min(100),
            env_map: tileset
                .and_then(|t| t.general.env_map.clone())
                .map(|e| e.to_ascii_lowercase())
                .filter(|e| !e.is_empty()),
            ..self
        }
    }

    /// The direction towards the sun, or the moon at night: the GIT's,
    /// else the game's own.
    pub fn direction(&self, night: bool) -> Option<Vec3> {
        if night { self.moon_direction } else { self.sun_direction }
    }

    /// The ARE's lighting alone (no direction to the sun or moon, no
    /// wallpaper: the GIT's).
    pub fn read(are: &Struct, tileset: Option<&Tileset>) -> Lighting {
        Lighting::fields(are, &Struct::new(0)).settled(tileset)
    }

    /// Whether the area is shown at night by default: at night always
    /// (`IsNight`) unless the day cycles, when the toolset shows the day.
    pub fn night_by_default(&self) -> bool {
        self.is_night && !self.day_night_cycle
    }

    /// The sun's settings, or the moon's at night.
    pub fn sky(&self, night: bool) -> Sky {
        if night { self.moon } else { self.sun }
    }

    /// The skybox model for the time of day (skyboxes.2da `DAY` or
    /// `NIGHT`), lower case.
    pub fn sky_model(&self, game: &GameData, night: bool) -> Option<String> {
        if self.sky_box == 0 {
            return None;
        }
        let t = game.table("skyboxes").ok()?;
        let v = t.get(self.sky_box as usize, if night { "NIGHT" } else { "DAY" })?.trim();
        (!v.is_empty() && v != "****").then(|| v.to_ascii_lowercase())
    }
}

/// The fields of a placed object that change nothing of what it looks
/// like (what the game draws it with): where it stands and how it turns,
/// its tag, the area editor's lock and an outline's own color (drawn over
/// the scene, not in it). [`AreaModel::touched_objects`]
/// tells edits of these alone.
pub const PLACED_ONLY: &[&str] = &[
    "XPosition",
    "YPosition",
    "ZPosition",
    "XOrientation",
    "YOrientation",
    "ZOrientation",
    "Bearing",
    "Tag",
    LOCKED,
    OUTLINE_COLOR,
    LIFTED,
];

/// An area as the editor shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct AreaModel {
    pub tileset: Option<ResRef>,
    /// Tiles along X (east) and Y (north).
    pub width: u32,
    pub height: u32,
    /// One step of tile height, metres (the tileset's `Transition`).
    pub height_step: f32,
    pub tiles: Vec<AreaTile>,
    pub objects: Vec<AreaObject>,
    /// The tiles' door hooks.
    pub hooks: Vec<DoorHook>,
    pub lighting: Lighting,
    /// What grass grows on the tiles' walkmesh faces, by surface material
    /// (the tileset's and the area's overrides: [`grass::AreaGrass`]).
    pub grass: Vec<(u32, grass::GrassLook)>,
    /// What the game client draws past the area's edge, the tile border
    /// ([`border`]): none where the tileset has no edge table.
    pub border: Vec<border::BorderTile>,
    /// Whether the tileset was found without its edge table
    /// (`<tileset>_edge.2da`): the tile border is empty then, and the
    /// Status Bar says so while it is shown.
    pub edge_table_missing: bool,
    /// What could not be read: a missing tileset, unknown tiles.
    pub problems: Vec<String>,
}

impl AreaModel {
    /// Reads an area from its ARE and GIT (their root structs) with its
    /// tileset (`None` when it is missing: the tiles have no models): its
    /// fields made values ([`values::Area::read`]) and the values a model
    /// ([`AreaModel::from_values`]), the one way an area's model is made.
    pub fn read(game: &GameData, are: &Struct, git: &Struct, tileset: Option<&Tileset>) -> Self {
        AreaModel::from_values(game, values::Area::read(game, are, git), tileset)
    }

    /// Builds an area's model from values (`area`: what a game client has
    /// of it, or what [`values::Area::read`] read of its files) with its
    /// tileset (`None` when it is missing: the tiles have no models).
    /// Settles what is out of range (a size past 1024 tiles either way, a
    /// turn past three quarters, a height past 1024 steps, a direction of
    /// no length, a tile list of another length than the size says: see
    /// [`values`]) and finds what follows from the tileset and the game's
    /// tables: each tile's model, where it lies, its replacement texture
    /// and door hooks, the tile border, the grass that grows, the
    /// environment map. What could not be found is in
    /// [`AreaModel::problems`].
    pub fn from_values(game: &GameData, area: values::Area, tileset: Option<&Tileset>) -> Self {
        let mut problems = Vec::new();
        let (width, height) = (area.width.min(1024), area.height.min(1024));
        let step = tileset.map_or(0.0, |t| t.general.transition);
        let count = (width * height) as usize;
        if area.tiles.len() != count {
            problems.push(format!(
                "Tile_List has {} tiles for a {width} by {height} area",
                area.tiles.len()
            ));
        }
        let replacements = game.table("replacetexture").ok();
        let tiles: Vec<AreaTile> = (area.tiles.iter().take(count).enumerate())
            .map(|(index, t)| settle_tile(index, t, width, step, tileset, replacements.as_deref()))
            .collect();
        problems.extend(tile_problems(&tiles, tileset));
        let tileset_ref = area.tileset.filter(|r| !r.is_empty());
        if tileset.is_none() {
            problems.push(match tileset_ref {
                Some(r) => format!("tileset {r} not found"),
                None => "no tileset".into(),
            });
        }
        let hooks = tiles_hooks(&tiles, tileset);
        let (border, edge_table_missing) =
            tiles_border(game, tileset, tileset_ref, &tiles, (width, height), step);
        let mut counts = [0usize; ObjectKind::ALL.len()];
        let objects = (area.objects.into_iter())
            .map(|o| {
                let count = &mut counts[o.kind.index()];
                *count += 1;
                AreaObject::from_values(*count - 1, o)
            })
            .collect();
        AreaModel {
            tileset: tileset_ref,
            width,
            height,
            height_step: step,
            tiles,
            objects,
            hooks,
            lighting: area.lighting.settled(tileset),
            grass: area.grass.growing(tileset),
            border,
            edge_table_missing,
            problems,
        }
    }

    /// Sets tiles of the grid anew from values, each `(index, tile)` (what
    /// a server's `SetTile` changes at run time: a tile's id, turn and
    /// height), with the tileset the area was built with (`None` when it
    /// is missing): each settled as [`AreaModel::from_values`] settles one,
    /// and the door hooks, the tile border and what [`AreaModel::problems`]
    /// says of the tiles following them. An index past the grid is left
    /// out; of an index given twice, the last tile is taken. The model is
    /// then the one `from_values` builds of the area's values with these
    /// tiles.
    ///
    /// Returns the indexes of the tiles that changed, in order, each once:
    /// what [`AreaScene::update_tiles`] and
    /// [`walk::Ground::update_tiles`] take, so that only those are loaded
    /// again. A tile set as it was is not among them.
    pub fn set_tiles(
        &mut self,
        game: &GameData,
        tileset: Option<&Tileset>,
        tiles: &[(usize, values::Tile)],
    ) -> Vec<usize> {
        let replacements = game.table("replacetexture").ok();
        let had = tile_problems(&self.tiles, tileset);
        let mut changed = Vec::new();
        for (index, t) in tiles {
            let (width, step) = (self.width, self.height_step);
            let Some(slot) = self.tiles.get_mut(*index) else { continue };
            let tile = settle_tile(*index, t, width, step, tileset, replacements.as_deref());
            if *slot != tile {
                *slot = tile;
                changed.push(*index);
            }
        }
        changed.sort_unstable();
        changed.dedup();
        if changed.is_empty() {
            return changed;
        }
        // (The tiles' problems, where `from_values` puts them: after what
        // it says of the tile list's length, before the tileset's.)
        let now = tile_problems(&self.tiles, tileset);
        let (at, gone) = match had.first().and_then(|p| self.problems.iter().position(|q| q == p)) {
            Some(i) => (i, had.len().min(self.problems.len() - i)),
            None => {
                let listed = self.problems.first().is_some_and(|p| p.starts_with("Tile_List"));
                (usize::from(listed), 0)
            }
        };
        self.problems.splice(at..at + gone, now);
        self.hooks = tiles_hooks(&self.tiles, tileset);
        let size = (self.width, self.height);
        (self.border, self.edge_table_missing) =
            tiles_border(game, tileset, self.tileset, &self.tiles, size, self.height_step);
        changed
    }

    /// The door hook nearest to `p` within `reach` metres in the ground
    /// plane; of the tile `p` is on first (a doorway between two tiles
    /// has a hook in each, facing opposite ways: Aurora takes the one of
    /// the tile under the pointer); of hooks stacked one above another
    /// (a tile of two floors), the one nearest `p`'s height.
    pub fn hook_near(&self, p: Vec3, reach: f32) -> Option<&DoorHook> {
        self.hooks_near(p, reach).next()
    }

    /// Every door hook within `reach` metres of `p`, in the order
    /// [`AreaModel::hook_near`] prefers them: those of the tile `p` is on
    /// first, then the nearest.
    pub fn hooks_near(&self, p: Vec3, reach: f32) -> impl Iterator<Item = &DoorHook> {
        let tile = tile_at(self.width, self.tiles.len(), p.x, p.y);
        let on_tile = |h: &DoorHook| tile == Some(h.tile);
        let mut near: Vec<(&DoorHook, f32)> = self
            .hooks
            .iter()
            .filter(|h| (h.position - p).truncate().length() <= reach)
            .map(|h| (h, (h.position - p).length()))
            .collect();
        near.sort_by(|a, b| on_tile(b.0).cmp(&on_tile(a.0)).then(a.1.total_cmp(&b.1)));
        near.into_iter().map(|(h, _)| h)
    }

    /// The door hooks stacked with `hook` (within [`HOOK_STACK`] of it in
    /// the ground plane: it among them), the lowest first.
    pub fn hook_stack(&self, hook: &DoorHook) -> Vec<&DoorHook> {
        let mut stack: Vec<&DoorHook> = (self.hooks.iter())
            .filter(|h| (h.position - hook.position).truncate().length() <= HOOK_STACK)
            .collect();
        stack.sort_by(|a, b| a.position.z.total_cmp(&b.position.z));
        stack
    }

    /// The door hooks at `p` (within 5 cm).
    pub fn hooks_at(&self, p: Vec3) -> impl Iterator<Item = &DoorHook> {
        self.hooks.iter().filter(move |h| (h.position - p).length() < 0.05)
    }

    /// The objects of a GIT (its root struct) that differ from `was`, by
    /// kind and place in its list, where nothing else of the area that
    /// the model reads from it differs: no list longer or shorter (an
    /// object added, taken out or moved in its list), no other field (the
    /// area's sounds and music, its grass). `None` where something else
    /// differs: the area is to be read whole ([`AreaModel::read`]).
    pub fn changed_objects(was: &Struct, now: &Struct) -> Option<Vec<(ObjectKind, usize)>> {
        // (Its fields but the objects' lists.)
        fn others(g: &Struct) -> Vec<&mg_gff::Field> {
            let list = |f: &&mg_gff::Field| {
                ObjectKind::ALL.iter().any(|k| f.label.as_bytes() == k.list().as_bytes())
            };
            g.fields.iter().filter(|f| !list(f)).collect()
        }
        if was.id != now.id || others(was) != others(now) {
            return None;
        }
        let mut changed = Vec::new();
        for kind in ObjectKind::ALL {
            let (a, b) = (was.list(kind.list()), now.list(kind.list()));
            // (A list there in one and not the other, even empty: whole.)
            if a.is_some() != b.is_some() {
                return None;
            }
            let (a, b) = (a.unwrap_or(&[]), b.unwrap_or(&[]));
            if a.len() != b.len() {
                return None;
            }
            changed.extend(
                a.iter().zip(b).enumerate().filter(|(_, (x, y))| x != y).map(|(i, _)| (kind, i)),
            );
        }
        Some(changed)
    }

    /// The objects of the area whose GIT is `git` that the edits
    /// `touched` changed (a field of one, at any depth: an item of its
    /// inventory, a variable, where it stands), as
    /// `mg_edit::Workspace::touched_since` tells them; none for edits
    /// of other resources. `None` where anything else of the area was
    /// touched (its ARE `are`, an object put in or taken out, the GIT's
    /// own fields, the GIT set whole): the area is to be read whole.
    ///
    /// Each with whether only where it stands, its turn, its tag or its
    /// lock changed ([`PLACED_ONLY`]): what [`AreaModel::place_objects`]
    /// reads again, its look kept (a creature's took up to 2 ms to put
    /// together again).
    #[cfg(feature = "edit")]
    pub fn touched_objects(
        touched: &[mg_edit::Touched],
        are: &ResKey,
        git: &ResKey,
    ) -> Option<Vec<((ObjectKind, usize), bool)>> {
        let mut changed: Vec<((ObjectKind, usize), bool)> = Vec::new();
        // (Where each object is in `changed`: a drag of thousands commits
        // a few fields of each.)
        let mut at: HashMap<(ObjectKind, usize), usize> = HashMap::new();
        for t in touched {
            if t.key == *are {
                return None;
            }
            if t.key != *git {
                continue;
            }
            // (An object's own struct, or one inside it.)
            let Some(mg_edit::Step::Item(list, index)) = t.path.0.first() else { return None };
            let kind = ObjectKind::ALL.into_iter().find(|k| k.list() == list.as_str())?;
            if t.whole {
                return None;
            }
            let placed = t.path.0.len() == 1 && PLACED_ONLY.contains(&t.label.as_str());
            match at.entry((kind, *index)) {
                std::collections::hash_map::Entry::Occupied(i) => changed[*i.get()].1 &= placed,
                std::collections::hash_map::Entry::Vacant(v) => {
                    v.insert(changed.len());
                    changed.push(((kind, *index), placed));
                }
            }
        }
        Some(changed)
    }

    /// Reads again where the objects `moved` of the GIT `git` stand, how
    /// they turn, their tags and locks, as [`AreaModel::read`] would; what
    /// they look like is kept (none of these fields changes it).
    /// Returns their places in [`AreaModel::objects`].
    pub fn place_objects(&mut self, git: &Struct, moved: &[(ObjectKind, usize)]) -> Vec<usize> {
        let mut at = Vec::with_capacity(moved.len());
        let places = self.places(moved);
        for &(kind, index) in moved {
            let Some(s) = git.list(kind.list()).and_then(|l| l.get(index)) else { continue };
            let Some(&i) = places.get(&(kind, index)) else { continue };
            let o = &mut self.objects[i];
            let (preview, problem, laid) = (o.preview.take(), o.problem.take(), o.laid);
            *o = AreaObject { preview, problem, laid, ..AreaObject::placed(kind, index, s) };
            at.push(i);
        }
        at
    }

    /// Reads again the objects `changed` of the GIT `git` (as
    /// [`AreaModel::changed_objects`] finds them): the model is then as
    /// [`AreaModel::read`] would read it, the rest kept as it was. An area
    /// of thousands of objects reads one moved in well under a millisecond,
    /// where read whole it took tens.
    /// Returns their places in [`AreaModel::objects`].
    pub fn read_objects(
        &mut self,
        game: &GameData,
        git: &Struct,
        changed: &[(ObjectKind, usize)],
    ) -> Vec<usize> {
        let mut at = Vec::with_capacity(changed.len());
        let mut places = self.places(changed);
        for &(kind, index) in changed {
            let Some(s) = git.list(kind.list()).and_then(|l| l.get(index)) else { continue };
            let read = AreaObject::read(game, kind, index, s);
            let i = *places.entry((kind, index)).or_insert(self.objects.len());
            match self.objects.get_mut(i) {
                Some(o) => *o = read,
                None => self.objects.push(read),
            }
            at.push(i);
        }
        at
    }

    /// Where the objects `keys` are in [`AreaModel::objects`] (the first
    /// of a kind and index, as a search finds it): one pass over them all
    /// for the objects of a call, where a search for each made a commit
    /// of thousands moved quadratic (5,000 of 30,000: 71 ms). A few are
    /// searched for, which costs less than hashing every object.
    fn places(&self, keys: &[(ObjectKind, usize)]) -> HashMap<(ObjectKind, usize), usize> {
        let mut places = HashMap::with_capacity(keys.len());
        if keys.len() <= 16 {
            for &(kind, index) in keys {
                if let Some(i) =
                    self.objects.iter().position(|o| o.kind == kind && o.index == index)
                {
                    places.insert((kind, index), i);
                }
            }
            return places;
        }
        let wanted: HashSet<(ObjectKind, usize)> = keys.iter().copied().collect();
        for (i, o) in self.objects.iter().enumerate() {
            if wanted.contains(&(o.kind, o.index)) {
                places.entry((o.kind, o.index)).or_insert(i);
                if places.len() == wanted.len() {
                    break;
                }
            }
        }
        places
    }

    /// Reads the object `index` of the GIT list of `kind` again from `s`
    /// (its struct, or another made of it: one with the variables a color
    /// being picked gives it), as [`AreaModel::read`] would; its place in
    /// [`AreaModel::objects`].
    pub fn read_object(
        &mut self,
        game: &GameData,
        kind: ObjectKind,
        index: usize,
        s: &Struct,
    ) -> usize {
        let read = AreaObject::read(game, kind, index, s);
        match self.objects.iter().position(|o| o.kind == kind && o.index == index) {
            Some(i) => {
                self.objects[i] = read;
                i
            }
            None => {
                self.objects.push(read);
                self.objects.len() - 1
            }
        }
    }

    /// The object `index` of the GIT list of `kind`.
    pub fn object(&self, kind: ObjectKind, index: usize) -> Option<&AreaObject> {
        self.objects.iter().find(|o| o.kind == kind && o.index == index)
    }

    /// Where the object of caller's key `key` ([`AreaObject::key`]) is
    /// among the area's objects: a search of them all.
    pub fn position_of(&self, key: ObjectKey) -> Option<usize> {
        self.objects.iter().position(|o| o.key == Some(key))
    }

    /// The area's extent: from the origin to its far corner.
    pub fn size(&self) -> (f32, f32) {
        (self.width as f32 * TILE_SIZE, self.height as f32 * TILE_SIZE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mg_gff::Value;

    /// A door, a placeable or an item is drawn turned as the game client
    /// turns it, cut to the tenth of a degree below (issue 65: a Bearing
    /// of 90° is drawn at 89.9°), and stands, for its walkmesh, as its
    /// file says; a creature is drawn as it is turned. An item's turn
    /// comes from its own `XOrientation` and `YOrientation` while it is
    /// turned as read.
    #[test]
    fn objects_are_drawn_turned_as_the_client_turns_them() {
        let mut s = Struct::new(0);
        s.set("Bearing", Value::Float(f32::from_bits(0x3fc9_0fdb)));
        let plc = AreaObject::placed(ObjectKind::Placeable, 0, &s);
        let heading = |m: Mat4| {
            let x = m.transform_vector3(Vec3::X);
            x.y.atan2(x.x).to_degrees()
        };
        assert!((heading(plc.transform()) - 90.0).abs() < 1e-5);
        assert!((heading(plc.model_transform()) - 89.9).abs() < 1e-4);
        let door = AreaObject::placed(ObjectKind::Door, 0, &s);
        assert!((heading(door.model_transform()) - 89.9).abs() < 1e-4);
        // An item facing 38° (what Moonglow writes for it) is drawn at
        // 37.9°, from its vector as read; turned since, from its new turn.
        let mut s = Struct::new(0);
        let [x, y] = mg_rules::placement::facing_vector(38f32.to_radians());
        s.set("XOrientation", Value::Float(x));
        s.set("YOrientation", Value::Float(y));
        let mut item = AreaObject::placed(ObjectKind::Item, 0, &s);
        assert_eq!(item.facing, Some([x, y]));
        assert!((heading(item.model_transform()) - 37.9).abs() < 1e-4);
        item.rotation = 11f32.to_radians();
        assert!((heading(item.model_transform()) - 11.0).abs() < 1e-4);
        let mut creature = AreaObject::placed(ObjectKind::Creature, 0, &s);
        creature.rotation = 38f32.to_radians();
        assert_eq!(creature.model_transform(), creature.transform());
    }

    /// An encounter's outline color is read into its object (none without
    /// the field), and an edit of it alone is one of where an object
    /// stands and how it is marked: its look kept, not read again.
    #[cfg(feature = "edit")]
    #[test]
    fn an_outline_color_is_read_and_its_edit_keeps_the_look() {
        use mg_core::{ResRef, ResType};
        let mut s = Struct::new(7);
        let o = AreaObject::placed(ObjectKind::Encounter, 0, &s);
        assert_eq!(o.outline_color, None);
        s.set(OUTLINE_COLOR, Value::Dword(0x0030_80F0));
        let o = AreaObject::placed(ObjectKind::Encounter, 0, &s);
        assert_eq!(o.outline_color, Some([0xF0, 0x80, 0x30]));
        let area = ResRef::from_str("a1").unwrap();
        let (are, git) = (ResKey::new(area, ResType::ARE), ResKey::new(area, ResType::GIT));
        let touched = |label: &str| mg_edit::Touched {
            key: git,
            path: mg_edit::GffPath::root().item(ObjectKind::Encounter.list(), 1),
            label: label.into(),
            whole: false,
        };
        let changed = AreaModel::touched_objects(&[touched(OUTLINE_COLOR)], &are, &git);
        assert_eq!(changed, Some(vec![((ObjectKind::Encounter, 1), true)]));
        let changed = AreaModel::touched_objects(&[touched("Faction")], &are, &git);
        assert_eq!(changed, Some(vec![((ObjectKind::Encounter, 1), false)]), "another field");
    }

    /// A tile model with main light 1, source light 2's place (named in
    /// another case) and animation loop 2; a light named ml2 of another
    /// model's name is not this tile's.
    #[test]
    fn a_tiles_lights_and_loops_are_its_models() {
        let text = "newmodel tst01_a01_01\nsetsupermodel tst01_a01_01 NULL\n\
classification tile\nbeginmodelgeom tst01_a01_01\n\
node dummy tst01_a01_01\n  parent NULL\nendnode\n\
node light tst01_a01_01ml1\n  parent tst01_a01_01\n  radius 10\nendnode\n\
node light other_ml2\n  parent tst01_a01_01\n  radius 5\nendnode\n\
node dummy TST01_A01_01SL2\n  parent tst01_a01_01\nendnode\n\
endmodelgeom tst01_a01_01\n\
newanim animloop02 tst01_a01_01\n  length 1\n  transtime 0\n  animroot tst01_a01_01\n\
  node dummy tst01_a01_01\n    parent NULL\n  endnode\n\
doneanim animloop02 tst01_a01_01\ndonemodel tst01_a01_01\n";
        let model = mg_mdl::Model::read(text.as_bytes()).unwrap();
        let has = TileFeatures::of(&model, "tst01_a01_01");
        assert_eq!(has.main, [true, false]);
        assert_eq!(has.source, [false, true]);
        assert_eq!(has.loops, [false, true, false]);
        // (Named after the resource, where the model's own name differs.)
        assert_eq!(TileFeatures::of(&model, "renamed"), has);
        let none = TileFeatures::default();
        assert_eq!(TileFeatures::union([has, none]), has);
        let other = TileFeatures { loops: [true, false, false], ..none };
        assert_eq!(TileFeatures::union([has, other]).loops, [true, true, false]);
        assert!(!has.replace, "no mesh drawn with replace_tex");
        // Where the flame goes is the node Tile Properties enables the
        // light by: the tile's own `sl2`, not the first node that ends so.
        let name = |i: usize| model.nodes[i].name.to_ascii_lowercase();
        assert_eq!(
            source_light_node(&model, "tst01_a01_01", 2).map(name),
            Some("tst01_a01_01sl2".into())
        );
        assert_eq!(source_light_node(&model, "tst01_a01_01", 1), None);
        let with_torches = text.replace(
            "node dummy TST01_A01_01SL2\n",
            "node dummy torchesl2\n  parent tst01_a01_01\nendnode\nnode dummy xsl1\n  \
             parent tst01_a01_01\nendnode\nnode dummy TST01_A01_01SL2\n",
        );
        let model = mg_mdl::Model::read(with_torches.as_bytes()).unwrap();
        let name = |i: usize| model.nodes[i].name.to_ascii_lowercase();
        assert!(model.nodes.iter().any(|n| n.name.eq_ignore_ascii_case("torchesl2")));
        assert_eq!(
            source_light_node(&model, "tst01_a01_01", 2).map(name),
            Some("tst01_a01_01sl2".into())
        );
        assert_eq!(source_light_node(&model, "tst01_a01_01", 1), None, "`xsl1` is not its `sl1`");
        assert_eq!(TileFeatures::of(&model, "tst01_a01_01").source, [false, true]);
    }

    /// The tile under a point, of an area 4 wide and 3 high: none past
    /// any edge, nor for a point so far north that its row times the
    /// width is past what a `u32` holds (it came out as a tile of row 0).
    #[test]
    fn the_tile_under_a_point_is_inside_the_area() {
        let at = |x: f32, y: f32| tile_at(4, 12, x, y);
        assert_eq!(at(0.0, 0.0), Some(0));
        assert_eq!(at(39.9, 29.9), Some(11));
        assert_eq!(at(15.0, 25.0), Some(9));
        for (x, y) in [(-0.1, 5.0), (5.0, -0.1), (40.0, 5.0), (5.0, 30.0), (1e12, 5.0)] {
            assert_eq!(at(x, y), None, "({x}, {y})");
        }
        assert_eq!(at(5.0, 1.3e10), None, "far north");
        assert_eq!(at(5.0, 4.294_967_3e10), None);
        assert_eq!(at(f32::NAN, 5.0), None);
        assert_eq!(at(5.0, f32::INFINITY), None);
        assert_eq!(tile_at(0, 0, 5.0, 5.0), None);
        assert_eq!(tile_at(u32::MAX, usize::MAX, 5.0e10, 5.0e10), None);
        // (A list shorter than the size says: no tile past its last.)
        assert_eq!(tile_at(4, 6, 5.0, 25.0), None);
    }

    /// A tile model has a replacement texture where a mesh's bitmap is
    /// `replace_tex` (any case), and not where only another texture is.
    #[test]
    fn a_tile_s_replacement_texture_is_its_model_s() {
        let model = |bitmap: &str| {
            let text = format!(
                "newmodel tst01_a01_01\nsetsupermodel tst01_a01_01 NULL\nclassification tile\n\
beginmodelgeom tst01_a01_01\nnode dummy tst01_a01_01\n  parent NULL\nendnode\n\
node trimesh flag\n  parent tst01_a01_01\n  bitmap {bitmap}\n  verts 3\n    0 0 0\n    1 0 0\n\
    0 1 0\n  faces 1\n    0 1 2 1 0 1 2 1\nendnode\nendmodelgeom tst01_a01_01\n\
donemodel tst01_a01_01\n"
            );
            mg_mdl::Model::read(text.as_bytes()).unwrap()
        };
        assert!(TileFeatures::of(&model("Replace_Tex"), "tst01_a01_01").replace);
        let plain = TileFeatures::of(&model("tst01_grass"), "tst01_a01_01");
        assert!(!plain.replace);
        let with = TileFeatures { replace: true, ..plain };
        assert!(TileFeatures::union([plain, with]).replace, "any of them");
    }

    fn object(fields: &[(&str, f32)]) -> Struct {
        let mut s = Struct::new(0);
        for (label, v) in fields {
            s.set(label, Value::Float(*v));
        }
        s
    }

    fn game() -> GameData {
        GameData::new(mg_resman::ResMan::new(), mg_tlk::Tlk::new(mg_core::Language::ENGLISH))
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn objects_turn_as_the_game_turns_them() {
        let game = game();
        // A placeable's bearing is the model's turn; its facing is 90° more.
        let p = object(&[("X", 1.0), ("Y", 2.0), ("Bearing", 0.5)]);
        let o = AreaObject::read(&game, ObjectKind::Placeable, 3, &p);
        assert_eq!((o.position, o.rotation, o.index), (Vec3::new(1.0, 2.0, 0.0), 0.5, 3));
        assert!(close(o.facing(), 0.5 + FRAC_PI_2));
        // A waypoint facing north (orientation (0, 1)) is not turned.
        let w = object(&[("XPosition", 4.0), ("YOrientation", 1.0), ("XOrientation", 0.0)]);
        let o = AreaObject::read(&game, ObjectKind::Waypoint, 0, &w);
        assert!(close(o.rotation, 0.0) && close(o.facing(), FRAC_PI_2));
        // Facing east: turned a quarter clockwise.
        let c = object(&[("XOrientation", 1.0), ("YOrientation", 0.0)]);
        let o = AreaObject::read(&game, ObjectKind::Creature, 0, &c);
        assert!(close(o.rotation, -FRAC_PI_2));
        assert!(o.preview.is_none() && o.problem.is_some(), "no game data: no appearance");
    }

    #[test]
    fn an_encounters_spawn_points_have_their_facings() {
        let game = game();
        let point = |x: f32, facing: f32| {
            let mut p = Struct::new(2);
            for (label, v) in [("X", x), ("Y", 2.0), ("Z", 0.5), ("Orientation", facing)] {
                p.set(label, Value::Float(v));
            }
            p
        };
        let mut e = object(&[("XPosition", 10.0), ("YPosition", 20.0)]);
        e.set("SpawnPointList", Value::List(vec![point(1.0, 0.0), point(3.0, 1.5)]));
        let o = AreaObject::read(&game, ObjectKind::Encounter, 0, &e);
        assert_eq!(o.spawn_points, [Vec3::new(1.0, 2.0, 0.5), Vec3::new(3.0, 2.0, 0.5)]);
        assert_eq!(o.spawn_facings, [0.0, 1.5]);
        // Only encounters have them.
        let w = AreaObject::read(&game, ObjectKind::Waypoint, 0, &e);
        assert!(w.spawn_points.is_empty() && w.spawn_facings.is_empty());
    }

    #[test]
    fn outlines_are_around_the_position() {
        let game = game();
        let mut t = object(&[("XPosition", 10.0), ("YPosition", 20.0)]);
        let point = |x: f32, y: f32| {
            let mut p = Struct::new(3);
            p.set("PointX", Value::Float(x));
            p.set("PointY", Value::Float(y));
            p.set("PointZ", Value::Float(0.5));
            p
        };
        t.set("Geometry", Value::List(vec![point(0.0, 0.0), point(2.0, 0.0), point(2.0, 3.0)]));
        let o = AreaObject::read(&game, ObjectKind::Trigger, 0, &t);
        assert_eq!(o.outline[2], Vec3::new(12.0, 23.0, 0.5));
        assert_eq!(o.rotation, 0.0);
    }

    #[test]
    fn tiles_stand_on_the_grid() {
        let game = game();
        let mut are = Struct::new(0);
        are.set("Width", Value::Int(2));
        are.set("Height", Value::Int(2));
        let tiles = (0..4)
            .map(|i| {
                let mut t = Struct::new(1);
                t.set("Tile_ID", Value::Int(i));
                t.set("Tile_Orientation", Value::Int(i));
                t.set("Tile_Height", Value::Int(i % 2));
                t.set("Tile_AnimLoop2", Value::Byte(1));
                t
            })
            .collect();
        are.set("Tile_List", Value::List(tiles));
        let area = AreaModel::read(&game, &are, &Struct::new(0xFFFF_FFFF), None);
        let t = &area.tiles[3];
        assert_eq!((t.column, t.row, t.orientation, t.height), (1, 1, 3, 1));
        assert_eq!(t.position, Vec3::new(15.0, 15.0, 0.0), "no tileset: no height step");
        assert_eq!(t.anim_loops, [false, true, false]);
        assert!(t.model.is_none());
        assert_eq!(area.problems, ["no tileset"]);
        assert_eq!(area.lighting.fog_clip, 45.0);
        // Quarter turns counter-clockwise: +X goes to +Y after one.
        let one = &area.tiles[1];
        let x = one.transform().transform_vector3(Vec3::X);
        assert!(close(x.x, 0.0) && close(x.y, 1.0));
    }

    /// The sun's and the moon's directions are the GIT's where it gives
    /// them (as the client lights the area), normalized; none where it
    /// doesn't or gives no direction.
    #[test]
    fn the_sun_and_moon_take_the_git_s_directions() {
        let mut props = Struct::new(100);
        for (axis, v) in [("X", -2.0f32), ("Y", 0.0), ("Z", 0.5)] {
            props.set(&format!("SunDirection{axis}"), Value::Float(v));
            props.set(&format!("MoonDirection{axis}"), Value::Float(0.0));
        }
        let mut git = Struct::new(0xFFFF_FFFF);
        git.set("AreaProperties", Value::Struct(props));
        let l = Lighting::read_with(&Struct::new(0), &git, None);
        let sun = l.direction(false).unwrap();
        assert!((sun - Vec3::new(-2.0, 0.0, 0.5).normalize()).length() < 1e-6);
        assert_eq!(l.direction(true), None, "a zero direction is none");
        let l = Lighting::read_with(&Struct::new(0), &Struct::new(0xFFFF_FFFF), None);
        assert_eq!((l.direction(false), l.direction(true)), (None, None));
    }

    /// The GIT's `tdod_wallpaper` is the scene's `scriptableVec1` at full
    /// strength, as the module's script sets it; without it, zero. A
    /// view's own script uniforms (a client's, from its server) are the
    /// scene's whole, the wallpaper's left out.
    #[test]
    fn the_git_s_wallpaper_local_is_scriptable_vec1() {
        let mut var = Struct::new(0);
        var.set("Name", Value::String(b"tdod_wallpaper".to_vec()));
        var.set("Type", Value::Dword(3));
        var.set("Value", Value::String(b"#ff0000".to_vec()));
        let mut git = Struct::new(0xFFFF_FFFF);
        git.set("VarTable", Value::List(vec![var]));
        let l = Lighting::read_with(&Struct::new(0), &git, None);
        assert_eq!(l.wallpaper, Some([1.0, 0.0, 0.0]));
        assert_eq!(scene::environment(&l, None).script.vec(0), [1.0, 0.0, 0.0, 1.0]);
        let mut sent = mg_render::ScriptUniforms::default();
        sent.set_float(3, 0.5);
        let e = scene::environment(&l, Some(sent));
        assert_eq!((e.script.vec(0), e.script.float(3)), ([0.0; 4], 0.5));
        let l = Lighting::read_with(&Struct::new(0), &Struct::new(0xFFFF_FFFF), None);
        assert_eq!(scene::environment(&l, None).script, mg_render::ScriptUniforms::default());
    }

    #[test]
    fn tiles_take_their_replacement_texture() {
        let mut rm = mg_resman::ResMan::new();
        let mut c = mg_resman::MemContainer::new();
        c.insert(
            mg_resman::ResKey::parse("replacetexture", mg_core::ResType::TWODA).unwrap(),
            b"2DA V2.0\n\n   TEXTURENAME\n0  T_Flag02\n1  T_Flag03\n".to_vec(),
        );
        rm.add(mg_resman::priority::KEY, "game", mg_resman::LayerClass::Key, c);
        let game = GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH));
        let mut are = Struct::new(0);
        are.set("Width", Value::Int(2));
        are.set("Height", Value::Int(1));
        are.set("Width", Value::Int(5));
        // (As the client draws them: the value is one past the row; a tile
        // without the field takes row 0; 0 and a value past the table are
        // no row, which the client crashes on.)
        let tile = |v: Option<u8>| {
            let mut t = Struct::new(1);
            if let Some(v) = v {
                t.set("Tile_ReplaceTex", Value::Byte(v));
            }
            t
        };
        let values = [Some(2), Some(1), None, Some(0), Some(3)];
        are.set("Tile_List", Value::List(values.into_iter().map(tile).collect()));
        let area = AreaModel::read(&game, &are, &Struct::new(0xFFFF_FFFF), None);
        let drawn: Vec<Option<&str>> =
            area.tiles.iter().map(|t| t.replace_texture.as_deref()).collect();
        assert_eq!(drawn, [Some("t_flag03"), Some("t_flag02"), Some("t_flag02"), None, None]);
    }
}
