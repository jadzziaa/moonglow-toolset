//! The area viewer: an area's tiles and objects drawn with its lighting,
//! a camera to move around it, objects to select, move, turn, raise and
//! delete, and blueprints from the palette to place, each change one
//! undoable command on the area's GIT.
//!
//! The bindings (`input` for what the pointer does to the area,
//! `camera_input` for the camera), Aurora's where it has them: a click
//! selects, a drag on the ground selects what is in the box, a drag
//! moves the selection over the ground, Alt + right drag turns it and
//! Alt + drag raises or lowers it (with nothing selected, and in every
//! other mode, Alt + drag moves the camera); Ctrl + drag moves the
//! camera, a right or a middle drag turns it and Alt + middle drag moves
//! it (the two middle drags swapped by Options › Area), the wheel zooms
//! (Shift or Ctrl: slowly), numpad 4, 6, 8, 2 (or W, A, S, D) and the
//! arrow keys move it, 7, 9, 1, 3 turn it and 5 looks straight down, Z
//! and C (or Ctrl + Shift + the wheel or a middle drag) move it up and
//! down, and Alt + middle click (Blender's) puts its focus on the ground
//! clicked. With a blueprint chosen in the palette, a click places it
//! (Shift + click keeps it chosen; right click or Escape lets it go);
//! triggers and encounters are drawn point by point, a double click
//! closing the outline. Ctrl + click adds to the selection and Delete
//! deletes it.

use std::f32::consts::FRAC_PI_2;

use egui::{Color32, Pos2, Rect, Stroke};
use glam::{Vec2, Vec3};
use mg_area::pick::{Ray, pick_precisely};
use mg_area::walk::Ground;
use mg_area::{AreaModel, AreaScene, ObjectKind, TILE_SIZE, View};
use mg_core::{ResRef, ResType};
use mg_edit::Command;
use mg_gff::{Gff, Value};
use mg_render::{Camera, Targets};
use mg_resman::ResKey;
use mg_schema::{StructExt, ifo};
use mg_set::Tileset;

use crate::menu::{self, MenuGroup};
use crate::{Action, Moonglow};

mod bar;
pub mod controls;
pub mod guides;
mod handles;
mod header;
pub(crate) mod header_menu;
pub mod ruler;
mod walk_overlay;
pub(crate) use header::START_TIP;
pub(crate) mod tools;
pub(crate) mod tour;
pub(crate) use bar::status;

/// How far from a door hook a click places a door on it, metres.
const DOOR_REACH: f32 = 4.0;

/// Where a door put down with the pointer somewhere goes: on the door
/// hook within [`DOOR_REACH`] of the ground there, facing as it does
/// (Aurora's only place for one), else freely, where a placeable would
/// go, turned as Q and E turned it. `held_off`: a hook was in reach and
/// Alt kept the door off it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum DoorAt {
    Hook(mg_area::DoorHook),
    Free { at: Vec3, held_off: bool },
}

/// Whether the doors' Alt is held: a door placed, dropped or dragged then
/// goes where the pointer is, on no door hook.
fn hooks_off(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.modifiers.alt)
}

/// Where a door put down with the pointer at `pos` goes ([`DoorAt`]), Alt
/// held or not (`off`); `None` off the area.
fn door_at(view: &AreaView, pos: Pos2, off: bool) -> Option<DoorAt> {
    let model = view.model.as_ref()?;
    let near = view.ground_at(pos, 0.0).and_then(|g| model.hook_near(g, DOOR_REACH)).copied();
    let hook = view.picked_hook(model, near);
    match hook {
        Some(h) if !off => Some(DoorAt::Hook(h)),
        _ => {
            let at = view.placed_at(pos, ObjectKind::Door)?;
            Some(DoorAt::Free { at, held_off: hook.is_some() })
        }
    }
}

/// The steepest the camera looks down (just short of straight down, where
/// "up" on screen would be undefined).
const MAX_PITCH: f32 = 1.5695;

/// The camera: orbiting a point on the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Orbit {
    pub target: Vec3,
    /// Around Z from +X, radians: −90° looks north.
    pub yaw: f32,
    /// Up from the ground, radians.
    pub pitch: f32,
    pub distance: f32,
}

impl Orbit {
    /// Looking straight down (north up) at the area's centre from where all
    /// of it shows, as Aurora first shows an area.
    pub fn overview(area: &AreaModel) -> Orbit {
        let (w, h) = area.size();
        let span = w.max(h).max(TILE_SIZE);
        Orbit {
            target: Vec3::new(w / 2.0, h / 2.0, 0.0),
            yaw: -FRAC_PI_2,
            pitch: MAX_PITCH,
            distance: span * 1.45,
        }
    }

    /// [`Orbit::overview`] with its target at the ground's level where it
    /// looks, the area's middle (`ground`'s level of the tile there, else
    /// of the nearest tile with one, else 0): some tilesets build their
    /// ground above the tiles' height (Medieval City 2, 5 m), and from a
    /// target at the tiles' height, zoomed in, the camera was under that
    /// ground (M5 V3, the owner's ruling). The middle, as that is where the
    /// view looks and where a zoom from it comes down.
    pub fn overview_over(area: &AreaModel, ground: Option<&Ground>) -> Orbit {
        let mut o = Orbit::overview(area);
        if let Some(g) = ground {
            o.target.z = ground_level(area, g, o.target.truncate()).unwrap_or(0.0);
        }
        o
    }

    pub fn camera(&self) -> Camera {
        let mut c = Camera::orbit(self.target, self.distance, self.yaw, self.pitch);
        c.far = c.far.max(self.distance * 4.0 + 400.0);
        c
    }
}

/// The ground's level at `at` ([`Ground::level_at`]: the tile's there),
/// else that of the tile nearest `at` that has one (a tile with no
/// walkmesh in the middle); `None` where no tile has one.
fn ground_level(area: &AreaModel, ground: &Ground, at: Vec2) -> Option<f32> {
    ground.level_at(at).or_else(|| {
        (area.tiles.iter().enumerate())
            .filter_map(|(i, t)| {
                Some((ground.tile_level(i)?, t.position.truncate().distance_squared(at)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(z, _)| z)
    })
}

/// The wheel over a 3D view in a frame (the area view's, the model
/// viewer's), as both take it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Wheel {
    /// How far to zoom, in the wheel's points, up (positive) nearer: the
    /// wheel; Shift and the wheel, which egui reports sideways; Ctrl and
    /// the wheel, which it reports as a zoom; and a pinch on a touchpad.
    pub zoom: f32,
    /// Shift or Ctrl is held: the zoom is half as fast.
    pub fine: bool,
    /// A sideways scroll (a wheel tilted, a second wheel, two fingers
    /// across a touchpad), not Shift and the wheel: the view pans left and
    /// right, as the screen has it (GitHub issue 26).
    pub sideways: f32,
}

impl Wheel {
    pub(crate) fn read(ui: &egui::Ui) -> Wheel {
        let zoom_speed = ui.ctx().options(|o| o.input_options.scroll_zoom_speed);
        ui.input(|i| {
            let d = i.smooth_scroll_delta;
            let shift = i.modifiers.shift;
            let mut zoom = if shift && d.y == 0.0 { d.x } else { d.y };
            // (Ctrl and the wheel while Ctrl is held: egui goes on with
            // the zoom over the frames after, which Ctrl let go of leaves
            // alone. A pinch is its zoom events.)
            let pinch: f32 = (i.events.iter())
                .filter_map(|e| if let egui::Event::Zoom(by) = e { Some(*by) } else { None })
                .product();
            let factor = if i.modifiers.command { i.zoom_delta() } else { pinch };
            if zoom == 0.0 && zoom_speed > 0.0 {
                zoom = factor.ln() / zoom_speed;
            }
            Wheel {
                zoom,
                fine: shift || i.modifiers.command,
                sideways: if shift { 0.0 } else { d.x },
            }
        })
    }

    /// `distance` zoomed by it, kept within `range`.
    pub(crate) fn zoomed(&self, distance: f32, (near, far): (f32, f32)) -> f32 {
        let rate = if self.fine { 0.001 } else { 0.002 };
        (distance * (-self.zoom * rate).exp()).clamp(near, far)
    }
}

/// Objects copied from an area (Ctrl+C), to paste in any area.
#[derive(Debug, Clone)]
pub struct ObjectClip {
    /// Each object as it was: its GIT struct, where it stood, and how high
    /// above the ground.
    pub objects: Vec<(mg_area::AreaObject, mg_gff::Struct, f32)>,
    /// The matching GIC rows at copy time, including any editor metadata.
    pub comments: Vec<Option<mg_gff::Struct>>,
    /// Where the first stood: the others keep their places around it.
    pub anchor: Vec3,
}

/// The press the view has. egui ends a widget's drag when any button is
/// let go, so the release of a second button (the middle one's, after a
/// swing of the camera) would end what the first is doing: here a press
/// goes on until every button is up.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Held {
    on: bool,
    /// The left, right and middle buttons.
    down: [bool; 3],
    /// How far the pointer moved this frame.
    delta: egui::Vec2,
    pos: Option<Pos2>,
    /// Escape ended it: what was being done is dropped.
    cancelled: bool,
}

impl Held {
    fn read(ui: &egui::Ui, response: &egui::Response, was: Held) -> Held {
        use egui::PointerButton::{Middle, Primary, Secondary};
        // (An Escape that closes a popover of the header's ends nothing.)
        let popover = mg_uikit::popover::Popover::any_open(ui.ctx());
        ui.input(|i| {
            let escape = i.key_pressed(egui::Key::Escape) && !popover;
            let on = response.dragged() || (was.on && i.pointer.any_down() && !escape);
            Held {
                on,
                down: [Primary, Secondary, Middle].map(|b| on && i.pointer.button_down(b)),
                // (The first frame of a drag: all the way from the press,
                // not the frame's step alone. egui counts a drag only once
                // the pointer has gone a few points, and those were lost:
                // the view lagged behind the ground held.)
                delta: match (on, was.on, i.pointer.press_origin(), i.pointer.latest_pos()) {
                    (true, false, Some(from), Some(to)) => to - from,
                    (true, ..) => i.pointer.delta(),
                    _ => egui::Vec2::ZERO,
                },
                pos: i.pointer.latest_pos(),
                cancelled: was.on && escape,
            }
        })
    }

    /// The press goes on with `button` down.
    pub(crate) fn by(&self, button: egui::PointerButton) -> bool {
        match button {
            egui::PointerButton::Primary => self.down[0],
            egui::PointerButton::Secondary => self.down[1],
            egui::PointerButton::Middle => self.down[2],
            _ => false,
        }
    }

    /// Where the pointer is.
    pub(crate) fn pos(&self) -> Option<Pos2> {
        self.pos
    }

    pub(crate) fn cancelled(&self) -> bool {
        self.cancelled
    }
}

/// What a drag does.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Drag {
    /// Moves the selection by the travel of the ground point under the
    /// pointer since `from` (where it was pressed).
    Move { from: Vec3, offset: Vec2, outside: bool },
    /// Turns each selected object about itself.
    Turn { angle: f32 },
    /// Turns them as the ring is led around `pivot`: by the
    /// angle the pointer has gone round it since `grip`.
    Spin { pivot: Vec3, grip: f32, angle: f32 },
    /// Moves them along one axis (0 east, 1 north, 2 up) as that axis's
    /// arrow is led along it: by the pointer's travel along the line
    /// through `pivot` since `grip` (a distance along it).
    /// With `screen`, by the pointer's travel on screen from where it was
    /// pressed instead (each point of it times this): for an arrow that
    /// points at the camera, whose line the pointer can't follow.
    Slide { axis: usize, pivot: Vec3, grip: f32, by: f32, screen: Option<(Pos2, egui::Vec2)> },
    /// Tilts their models (the visual transform's rotation about X or Y)
    /// as a tilt ring is led round: by the angle the pointer has gone
    /// round it, in the ring's plane, since `grip`.
    /// `screen`, as for an arrow: for a ring seen edge-on, the pointer's
    /// travel along the ring's line on screen.
    Tilt { ring: TiltRing, grip: f32, angle: f32, screen: Option<(Pos2, egui::Vec2)> },
    /// Scales their models (the visual transform's scale), each about its
    /// feet, as a scale handle is pulled from the object or pushed toward
    /// it: by `factor`, how far the pointer is from `pivot` on screen
    /// against how far it was when pressed at `from`.
    Scale { pivot: Vec3, from: Pos2, factor: f32 },
    /// Raises or lowers the selection (not creatures: they stand on the
    /// ground).
    Lift { by: f32 },
    /// Turns spawn point `point` of the encounter at `object` (its place
    /// in the model) to face the pointer: `facing`, radians.
    FaceSpawn { object: usize, point: usize, pivot: Vec3, facing: f32 },
    /// Moves spawn point `point` of the encounter at `object`, held by the
    /// foot of its post, over the ground: where it is now and where it was.
    MoveSpawn { object: usize, point: usize, at: Vec3, was: Vec3 },
    /// Moves corner `corner` of the outline of the trigger or encounter at
    /// `object` (its place in the model) over the ground: where it is now
    /// and where it was.
    MoveCorner { object: usize, corner: usize, at: Vec3, was: Vec3 },
    /// Moves the start location (held by its ring or its arrow's shaft,
    /// `grip` from its middle) or, held by the arrow's tip, turns it:
    /// where it is and faces now, and where it was.
    Start { turn: bool, grip: Vec2, at: Vec3, facing: f32, was: (Vec3, f32) },
    /// Selects what is inside the box (extending the selection when `adds`).
    Box { from: Pos2, to: Pos2, adds: bool },
}

/// The ring around the selection for turning it: taken anywhere on it and
/// led round with the pointer.
#[derive(Debug, Clone, Copy, PartialEq)]
struct TurnRing {
    /// Its object (kind and index), whatever pose the model has it in.
    of: (ObjectKind, usize),
    /// The object's place: the ring lies level around it.
    pivot: Vec3,
    radius: f32,
    /// The way the object faces: a mark on the ring is there.
    facing: f32,
}

/// A ring for tilting the selection's models: upright around the first
/// one's, about the axis its visual transform turns it on. Shown while
/// Shift is held.
#[derive(Debug, Clone, Copy, PartialEq)]
struct TiltRing {
    /// 0: about the model's X (Y Rotation tips it so), 1: about its Y (Z
    /// Rotation leans it so).
    axis: usize,
    /// Its object (kind and index).
    of: (ObjectKind, usize),
    pivot: Vec3,
    radius: f32,
    /// The ring's plane: `u` × `v` is the axis it turns about.
    u: Vec3,
    v: Vec3,
}

impl TiltRing {
    /// The field of the visual transform's rotation it sets (an index
    /// into `rotate`): Y Rotation about X, Z Rotation about Y
    /// ([`mg_area::VisualTransform::matrix`]).
    fn field(&self) -> usize {
        self.axis + 1
    }

    fn point(&self, angle: f32) -> Vec3 {
        self.pivot + (self.u * angle.cos() + self.v * angle.sin()) * self.radius
    }

    fn segment(&self, k: usize) -> (Vec3, Vec3) {
        let at = |k: usize| self.point(std::f32::consts::TAU * k as f32 / RING_SEGMENTS as f32);
        (at(k), at(k + 1))
    }
}

/// An arrow for moving the selection along one axis alone: east (red),
/// north (green) or up (blue), from the first selected object, taken by
/// its head. Shown while Shift is held, with the tilt rings.
#[derive(Debug, Clone, Copy, PartialEq)]
struct AxisArrow {
    /// 0 east, 1 north, 2 up.
    axis: usize,
    /// Its object (kind and index).
    of: (ObjectKind, usize),
    pivot: Vec3,
    radius: f32,
}

impl AxisArrow {
    fn along(&self) -> Vec3 {
        Vec3::AXES[self.axis]
    }

    /// Its head's ends: clear of the rings, which reach the radius.
    fn head(&self) -> (Vec3, Vec3) {
        let along = self.along() * self.radius;
        (self.pivot + along * 1.2, self.pivot + along * 1.7)
    }
}

/// A handle of the selection's (or the start location's marker), as
/// [`AreaView::handle_under`] finds one under the pointer and a drag
/// holds one: lit, named in a chip, the pointer a hand over it.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Handle {
    /// A spawn point's arrow's tip (the encounter's place in the model,
    /// the point's in its list): turns it.
    SpawnTip(usize, usize),
    /// A spawn point's post's foot: moves it.
    SpawnFoot(usize, usize),
    /// A corner of a selected trigger's or encounter's outline (its place
    /// in the model, the corner's in its outline): moves it.
    Corner(usize, usize),
    /// A scale handle: its object, and its object's place.
    Scale((ObjectKind, usize), Vec3),
    Arrow(AxisArrow),
    Tilt(TiltRing),
    Ring(TurnRing),
    /// The start location's arrow's tip, selected: turns it.
    StartTip,
    /// The start location's ring or arrow: moves it.
    StartBody,
}

impl Handle {
    /// Whether it is the same handle as `other`: of the same object (kind
    /// and index) and kind of handle, whatever pose the model has it in
    /// (Q and E's turning not yet a command turns the rings drawn, not
    /// those a press finds).
    fn same(&self, other: &Handle) -> bool {
        match (self, other) {
            (Handle::Ring(a), Handle::Ring(b)) => a.of == b.of,
            (Handle::Tilt(a), Handle::Tilt(b)) => a.of == b.of && a.axis == b.axis,
            (Handle::Arrow(a), Handle::Arrow(b)) => a.of == b.of && a.axis == b.axis,
            (Handle::Scale(a, _), Handle::Scale(b, _)) => a == b,
            (a, b) => a == b,
        }
    }

    /// Its object (kind and index), for a handle of an object's set.
    fn object(&self) -> Option<(ObjectKind, usize)> {
        match self {
            Handle::Ring(r) => Some(r.of),
            Handle::Tilt(r) => Some(r.of),
            Handle::Arrow(a) => Some(a.of),
            Handle::Scale(of, _) => Some(*of),
            _ => None,
        }
    }

    /// What its name chip says (the gizmo rulings' 4: what a drag on it
    /// does; a tilt ring by the field it sets, as its readout and Adjust
    /// Location name it).
    fn name(&self) -> &'static str {
        match self {
            Handle::SpawnTip(..) => "Turn Spawn Point",
            Handle::SpawnFoot(..) => "Move Spawn Point",
            Handle::Corner(..) => "Move Corner",
            Handle::Scale(..) => "Scale",
            Handle::Arrow(a) => {
                ["Move East or West", "Move North or South", "Raise or Lower"][a.axis]
            }
            Handle::Tilt(r) => ["Tilt (Y Rotation)", "Tilt (Z Rotation)"][r.axis],
            Handle::Ring(_) => "Turn",
            Handle::StartTip => "Turn Start Location",
            Handle::StartBody => "Move Start Location",
        }
    }
}

/// The most selected objects that get rings and arrows of their own.
const TOOLS_MAX: usize = 32;

/// How near the ring's line the pointer takes it, points: it is a thin
/// target otherwise.
const RING_REACH: f32 = 11.5;

/// The handles' radius by the eye's distance from what they are about:
/// with the view's 40° field, about a tenth of its height.
const HANDLE_SHARE: f32 = 0.0765;

/// The least radius of the handles, meters: for an object at the eye.
const HANDLE_LEAST: f32 = 0.005;

/// Half the side of a scale handle's square, points.
const SCALE_HANDLE: f32 = 5.0;

/// The side of an outline's corner handle's square, points.
const CORNER_HANDLE: f32 = 7.0;

/// The mode and tool a view's pointer works in: Paint on, Select Tiles
/// on, the tile brush in hand, objects being pasted, tiles being pasted,
/// the Ruler (none of them: the objects' own mode).
type Tool = (bool, bool, Option<mg_area::terrain::Brush>, bool, bool, bool);

/// Ctrl + wheel scaling under way: what is scaled, by how much so far and
/// when the wheel turned last (the input's time).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct WheelScale {
    selection: Vec<(ObjectKind, usize)>,
    factor: f32,
    at: f64,
}

/// How long the wheel rests before its scaling is made a command, seconds.
const WHEEL_REST: f64 = 0.4;

/// Q and E turning the selection, not yet a command: what is turned, by
/// how much so far (radians) and when a key turned it last (the input's
/// time). Shown at once, as the turning ring's drag is, and made one
/// command when the keys rest ([`KEY_TURN_REST`]): each press made one,
/// and with it the area read again, which a held key did some thirty
/// times a second (the owner's report: lag in busy areas, where the ring
/// had none).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct KeyTurn {
    selection: Vec<(ObjectKind, usize)>,
    by: f32,
    at: f64,
}

/// How long Q and E rest before their turning is made a command, seconds
/// (longer than a held key's wait before it repeats).
const KEY_TURN_REST: f64 = 0.6;

/// How much a point of the wheel's turning scales by: a notch about a
/// twentieth.
const WHEEL_SCALE: f32 = 0.001;

/// The straight pieces the ring is drawn (and taken) as.
const RING_SEGMENTS: usize = 48;

impl TurnRing {
    fn point(&self, angle: f32) -> Vec3 {
        self.pivot + Vec3::new(angle.cos(), angle.sin(), 0.0) * self.radius
    }

    /// The ends of its `k`th piece.
    fn segment(&self, k: usize) -> (Vec3, Vec3) {
        let at = |k: usize| self.point(std::f32::consts::TAU * k as f32 / RING_SEGMENTS as f32);
        (at(k), at(k + 1))
    }
}

/// A brush cursor's outlines (their points on the ground) and colours.
pub type CursorShapes = std::sync::Arc<[(Vec<Vec3>, Color32)]>;

/// An open area's view.
#[derive(Debug)]
pub struct AreaView {
    pub area: ResRef,
    pub model: Option<AreaModel>,
    /// The camera's projection times its view, with the orbit and aspect
    /// it was made for and the near plane: [`AreaView::screen_pos`] is
    /// asked thousands of times a frame (an overlay's every face).
    projection: std::cell::Cell<Option<(Orbit, f32, glam::Mat4, f32)>>,
    pub(crate) scene: Option<AreaScene>,
    /// Where each object is in `model.objects`, by kind and place in its
    /// GIT list: made as the model is shown ([`show`]). The selection is
    /// looked up in it, each object of thousands every frame of a drag.
    places: std::collections::HashMap<(ObjectKind, usize), usize>,
    /// How high above the ground each object being moved stood as its
    /// drag began ([`AreaView::lift_of`]): asked of the walkmesh once a
    /// drag, not every frame of it. By place in the model's objects, with
    /// the object it was for (not a map: a drag of 5,000 hashed each one
    /// each frame).
    lifts: std::cell::RefCell<Vec<Option<Lift>>>,
    /// The placeables and doors that what a drag moves with Stick to
    /// Ground and Onto Objects on may stand on (not the selection), each
    /// with its box's extent seen from above: found once for the drag, as
    /// the lifts are (with 5,000 selected and as many not, a ray at each
    /// box for each was 0.6 s a frame), by the squares they reach into.
    drag_surfaces: std::cell::RefCell<Option<Footprints>>,
    /// The outlines of tile-sized squares laid along the ground
    /// ([`AreaView::tile_outline`]), by the square's place: asked of the
    /// walkmesh once for the ground as it is, not every frame (every tile
    /// of a hilly area selected was tens of thousands of lookups a
    /// frame). And how many were laid (for tests).
    outlines: std::cell::RefCell<std::collections::HashMap<[u32; 3], std::sync::Arc<Vec<Vec3>>>>,
    outlines_laid: std::cell::Cell<u64>,
    /// The selected tiles' outlines along the ground, in the area, as last
    /// drawn into the picture, and what for: kept while the area and the
    /// tiles selected stay as they were (`tile_select::selection_outline`;
    /// the camera's turning moves them on the GPU: every tile of a hilly
    /// area selected, put on screen each turning frame, took 0.8 to
    /// 1.1 ms). And how many times they were made (for tests).
    pub(crate) tile_lines_kept: std::cell::RefCell<Option<(TileLinesKey, TileLines)>>,
    pub tile_lines_made: std::cell::Cell<u64>,
    /// The model with a drag, Q and E's turning or Adjust Location
    /// applied to what they move, as the last frame drew it, and which of
    /// its objects were posed: kept from frame to frame, those objects
    /// alone set back and posed again ([`pose_kept`]), where the whole
    /// model was copied every frame.
    posed: Option<(AreaModel, Vec<usize>)>,
    /// The workspace revision `model` was read at.
    pub(crate) revision: Option<u64>,
    /// The outline a plain click cycled away from (the selection before
    /// it): a double click whose first click cycled goes back to it, the
    /// outline that was double-clicked. Taken by the next click on an
    /// object in the view, whatever its keys. (egui counts a double click
    /// only where both clicks are within its click distance, so its second
    /// click is always that next click.)
    cycled_from: Option<(ObjectKind, usize)>,
    /// The ARE and GIT `model` was read from: what an edit changed of
    /// them is read again, not the whole area (`refresh`).
    read_from: Option<(Gff, Gff)>,
    /// The objects read again since `read_from` was read, from what the
    /// workspace said its edits touched: `model` has them as the GIT had
    /// them then, not as `read_from` does, so a comparison with
    /// `read_from` reads them again too.
    read_since: std::collections::HashSet<(ObjectKind, usize)>,
    /// How many times the area was read whole (for tests: an edit of some
    /// of its objects reads only those).
    pub whole_reads: usize,
    /// The objects drawn with variables a color being picked gives them
    /// ([`Moonglow::var_preview`]), and the workspace's revision they were
    /// read at.
    var_previewed: (Vec<(mg_edit::GffPath, Vec<mg_gff::Struct>)>, Option<u64>),
    /// Other tiles shown in place of the area's own, and what the view
    /// draws for them.
    pub swaps: crate::swaps::Swaps,
    pub(crate) swapped: crate::swaps::Swapped,
    /// What plugins' layers add to the view.
    pub layers: crate::layers::Drawn,
    /// Moved on whenever `model` is another or changed.
    pub(crate) model_gen: u64,
    pub(crate) materials: crate::preview_values::Applied,
    /// How many times the ARE's lists had been rewritten then
    /// ([`mg_edit::Workspace::rewrites`]).
    rewrites: Option<u64>,
    /// The tileset read, or why it could not be.
    pub(crate) tileset: Option<(ResRef, Result<Tileset, String>)>,
    /// The tileset's tile index and rules, for painting.
    pub(crate) terrain: Option<crate::terrain_mode::Tools>,
    /// Where the pointer is, for the tileset brushes.
    pub(crate) spot: Option<crate::terrain_mode::Spot>,
    /// The quarters of tiles a crosser drag has passed (tile and edge).
    pub crossing: Vec<((u32, u32), usize)>,
    /// Where the crosser drag's pointer was last (on the ground).
    pub(crate) crossing_at: Option<Vec3>,
    /// Shift is held in a crosser drag: the tile under the pointer, the
    /// far corner of the rectangle whose outline the crosser follows.
    pub(crate) crossing_outline: Option<(u32, u32)>,
    /// The walkmesh is drawn over the view (Aurora's Render AABB Nodes).
    pub walkmesh: bool,
    /// surfacemat.2da's `Walk` by row, read once.
    walkable: Option<Vec<bool>>,
    /// Placeables' and doors' walkmeshes (`.pwk`, `.dwk`) are drawn over
    /// the view.
    pub object_walkmesh: bool,
    object_walks: mg_area::walk::ObjectWalkmeshes,
    /// Their faces in the area, with each one's object; read again when the
    /// area is.
    object_faces: Option<Vec<([Vec3; 3], usize)>>,
    /// Counted up each time the area is read again or reloaded (its
    /// ground and its objects' walkmeshes may have changed): the walkmesh
    /// overlays' kept meshes are made again.
    pub(crate) overlay_generation: u64,
    /// The ground's walkmesh overlay as last made, and what for: kept
    /// while the camera, the view's rect and the area stay as they were.
    walk_mesh: Option<walk_overlay::Overlay>,
    /// The objects' walkmesh overlay as last made (its faces and their
    /// edges), and what for.
    object_walk_mesh:
        Option<(ObjectOverlayKey, std::sync::Arc<egui::Mesh>, std::sync::Arc<[egui::Shape]>)>,
    /// How many times the ground's and the objects' walkmesh overlays
    /// have been made (the tests' count of a kept one).
    pub overlay_builds: [u64; 2],
    /// The turning rings' lines on screen, kept for the view and the
    /// rings they were made for (`handles::selection`).
    #[allow(clippy::type_complexity)]
    rings_kept: std::cell::RefCell<
        Option<(OverlayKey, Vec<TurnRing>, std::sync::Arc<Vec<handles::RingLines>>)>,
    >,
    /// What Adjust Location shows of its values, worked out for them and
    /// the model as it was (its revision and the overlays' generation):
    /// not worked out each frame of 5,000 chosen.
    #[allow(clippy::type_complexity)]
    previewed_kept: Option<(
        (Option<u64>, u64),
        crate::area_tools::AdjustLocation,
        crate::area_tools::Previewed,
    )>,
    /// Sound Ranges' sounds as last read from the GIT, and the
    /// workspace's revision and the selection they were read at: read
    /// again only when either changes ([`sound_ranges_of`]).
    #[allow(clippy::type_complexity)]
    sound_ranges_kept: Option<((u64, Vec<(ObjectKind, usize)>), std::sync::Arc<Vec<SoundRange>>)>,
    /// Sound Ranges' spheres and circles in the last picture made: each
    /// one's middle, size (its distance) and opacity.
    pub sound_rings: Vec<(Vec3, f32, f32)>,
    /// Tiles are selected rather than objects (Aurora's Select Terrain).
    pub tile_mode: bool,
    /// The Ruler is the tool in hand ([`tools::AreaTool::Ruler`]).
    pub ruler_on: bool,
    /// The header's toggles asked by their commands since its last frame
    /// (a key the builder gave one, Quick Open: TB-6), done by the header
    /// as a click on them would be.
    pub asked: Vec<controls::Toggle>,
    /// The Ruler's measure: its first point, and its second once clicked.
    pub ruler: Option<ruler::Ruler>,
    /// The selected tiles (column, row).
    pub tile_selection: Vec<(u32, u32)>,
    /// The box being dragged to select tiles (screen points).
    pub(crate) tile_box: Option<(Pos2, Pos2)>,
    /// That box adds its tiles to those selected (Shift held as it began).
    pub(crate) tile_box_adds: bool,
    /// Copied tiles follow the pointer, to be placed with a click.
    pub tile_pasting: bool,
    /// Where the tile menu was opened.
    pub(crate) tile_menu_at: Option<Pos2>,
    /// How far a tile group being placed is turned (quarter turns).
    pub(crate) group_turns: u8,
    /// Why the last stroke did nothing.
    pub(crate) notice: Option<String>,
    /// The pointer was over the view at the last frame: one coming in
    /// gives the view the arrow keys back (`camera_input`).
    pub(crate) pointer_was_in: bool,
    /// The tiles that refused the terrain stroke asked for last, and when:
    /// they flash red for a moment, as in Aurora.
    pub refused: Option<(Vec<(u32, u32)>, std::time::Instant)>,
    /// Ctrl + wheel scaling under way: shown as a scale drag is, and made
    /// one command when the wheel rests or Ctrl is let go.
    pub(crate) wheel_scale: Option<WheelScale>,
    /// Q and E turning the selection, not yet a command.
    pub(crate) key_turn: Option<KeyTurn>,
    /// When Ctrl + wheel last found only objects that take no scale (a
    /// static placeable): the status line says so for a moment.
    wheel_refused: Option<f64>,
    /// Why the last corner edit was refused (`reshape`, `remove_corner`),
    /// and when: said in the Status Bar for four seconds.
    pub(crate) corner_refused: Option<(String, f64)>,
    /// The corner the context menu was opened on (its object's place in
    /// the model, its own in the outline): the menu's Remove Corner.
    pub(crate) menu_corner: Option<(usize, usize)>,
    /// The tiles' walkmeshes.
    ground: Option<Ground>,
    /// The first reading, going on ([`refresh`]).
    reading: Option<Reading>,
    pub error: Option<String>,
    pub orbit: Option<Orbit>,
    /// Selected objects: kind and index in its GIT list.
    pub selection: Vec<(ObjectKind, usize)>,
    pub night: bool,
    pub fog: bool,
    /// Tiles without their fading parts (roofs): Aurora's Fade Geometry.
    pub fade: Fade,
    /// Lit by the area's lighting (off: an even working light).
    pub lit: bool,
    /// The sun's or moon's shadows, where the area has them: cast by the
    /// tiles and static placeables.
    pub shadows: bool,
    /// Creatures, dynamic placeables and doors cast the sun's or moon's
    /// shadows too.
    pub creature_shadows: bool,
    /// Point lights flagged `shadow` cast shadows, where creature shadows
    /// are on too (`mg_area::View::light_shadows_cast`): kept as ticked
    /// while they are off.
    pub light_shadows: bool,
    /// The kinds of shadow the Shadows button turned off (sun and moon,
    /// creatures, lights), which a click turns on again.
    shadows_before: Option<[bool; 3]>,
    /// Circles where each placed sound is heard at full volume and where
    /// it stops.
    pub sound_ranges: bool,
    /// The header's Minimap (Overlays): the area's map in the view's corner.
    pub minimap: bool,
    /// The header's Alignment guides (Overlays): while a placeable or
    /// door is moved, lines where its box lines up with those near it
    /// ([`guides`]).
    pub align_guides: bool,
    /// The header's Traps (Overlays): each trapped door and placeable
    /// outlined in the game's color for a found trap, and its trap named
    /// in the readout while the pointer is on it ([`TRAP_COLOR`]).
    pub traps: bool,
    /// Show the bounds of both Invisible Object placeables without selecting them.
    pub invisible_objects: bool,
    /// The alignment guides drawn last frame (none while nothing moves).
    guides: Vec<guides::Guide>,
    /// The map, as last drawn ([`crate::minimap::of`]), and where it is
    /// on the screen while it is shown.
    map: Option<crate::minimap::Map>,
    pub map_rect: Option<Rect>,
    /// Where the compass and its buttons are on the screen (the view's
    /// top right corner, `tools::corner`), which the view's input leaves
    /// to them.
    pub corner_rect: Option<Rect>,
    /// Where the coordinates' line at the view's bottom left was drawn
    /// last (cut short before the map).
    pub readout_rect: Option<Rect>,
    pub grid: bool,
    /// Overlays › Subdivide: the squares across each tile's side of the
    /// grid, one of [`GRID_SQUARES`] (1: the tiles alone).
    pub grid_squares: u8,
    /// The header's Overlays switch is off: the grid, the minimap, the
    /// walkmeshes, the sound ranges and the alignment guides are not
    /// drawn, each kept as it was ticked ([`AreaView::overlay`]).
    pub hide_overlays: bool,
    /// Which kinds of object are shown, by [`ObjectKind::index`].
    pub show: [bool; 9],
    pub show_start: bool,
    /// Whether the start location's marker is selected (with no object).
    pub start_selected: bool,
    drag: Option<Drag>,
    /// The objects the edits about to run take out and put another in
    /// place of, each at its place (Replace Selected, its Undo and Redo):
    /// what holds one of them holds the one in its place after
    /// ([`held_objects`], [`objects_moved`]).
    replaced: Vec<(ObjectKind, usize)>,
    /// The mode and tool the view's input was last read for ([`Tool`]):
    /// when it is another, what was in hand for the old one is let go of.
    tool: Tool,
    /// The press on the view, as of this frame.
    pub(crate) held: Held,
    /// Options › Area: the turning ring shows around the selection.
    pub turn_ring: bool,
    /// Why the area is read-only here, where it is (another builder's, in
    /// a project that keeps those read-only: `claims::access`): it is
    /// looked at and selected in, its tools off, its forms gray.
    pub(crate) read_only: Option<String>,
    /// The outline being drawn for a trigger or encounter.
    pub outline: Vec<Vec3>,
    /// Alt was pressed with the outline's first corner set: the next click
    /// makes the rectangle to there, Alt held or not. (Many Linux window
    /// managers keep an Alt + click for themselves, to move the window:
    /// the view is never told of it, and of Alt no longer.)
    rectangle: bool,
    /// Alt is held, since the pointer was over the view: and whether it
    /// led the view about meanwhile (a middle or right button), which is
    /// not asking for a rectangle.
    alt_held: Option<bool>,
    /// The copied objects follow the pointer, to be placed with a click.
    pub pasting: bool,
    /// How far Q and E have turned what is being pasted (radians), about
    /// where it is put down.
    pub paste_turn: f32,
    /// How many of them were drawn, see-through, last frame.
    pub pasted_shown: usize,
    /// The box outlined around what would be placed, last frame: its
    /// model's transform and the model's own box.
    pub ghost_box: Option<(glam::Mat4, (Vec3, Vec3))>,
    /// The placed objects' particles, from frame to frame
    /// (`AreaScene::particles`).
    particles: std::collections::HashMap<mg_area::SimKey, mg_render::particles::Particles>,
    /// How many particles were drawn last frame.
    pub particles_shown: usize,
    /// The blueprint about to be placed (dragged over the view, or chosen
    /// in the palette), as an object to show where it would go; `None` in
    /// it when it can't be placed.
    ghost: Option<(ResKey, Option<u64>, Option<mg_area::AreaObject>)>,
    trap_brush: Option<TrapBrush>,
    /// The blueprint about to be placed as the last frame showed it.
    pub ghost_shown: Option<mg_area::AreaObject>,
    /// Where the door about to be placed goes, as its ghost shows it (on
    /// a hook or free); `None` for other blueprints.
    pub(crate) ghost_door: Option<DoorAt>,
    /// The door hook Page Up or Page Down chose among hooks stacked one
    /// above another ([`AreaModel::hook_stack`]): a door placed, dropped or
    /// dragged there goes on it rather than on the nearest. Let go as the
    /// pointer leaves that stack ([`AreaView::picked_hook`]).
    hook_pick: std::cell::Cell<Option<mg_area::DoorHook>>,
    /// The door hook the first door of a paste goes on where the pointer
    /// is (set by `pasted_places`): for Page Up and Page Down among
    /// stacked hooks, and the Status Bar.
    paste_hook: std::cell::Cell<Option<mg_area::DoorHook>>,
    /// Alt is held ([`hooks_off`], read each frame): a door placed,
    /// dropped or dragged goes on no door hook.
    hooks_off: bool,
    /// How far Q and E have turned the blueprint about to be placed
    /// (radians, anticlockwise); it is placed so.
    ghost_turn: f32,
    /// How many flat surfaces Page Up (up) and Page Down (down) have moved
    /// the blueprint about to be placed from where the pointer puts it
    /// down ([`AreaView::placed_at`]); it is placed so.
    ghost_step: i32,
    /// Where the context menu was opened (on the ground).
    menu_at: Option<Vec3>,
    /// Where on the screen that was: the menu's Paste takes its point as
    /// a click of Ctrl+V's paste does ([`paste_point`]).
    menu_pos: Option<Pos2>,
    /// The tile the area's menu was opened on, with no object there.
    menu_tile: Option<(u32, u32)>,
    /// Snapping as it applies now (the settings', copied each frame, each
    /// flipped while F is held during a drag): grid in meters, angle in
    /// degrees, `None` where it is off.
    snap: (Option<f32>, Option<f32>),
    /// The Turn list's angle (degrees), on or off: what Q and E turn by.
    turn_step: f32,
    /// V, held during a drag, flips the snapping for the drag.
    snap_flipped: bool,
    /// A drag that snaps is under way (not a box): V flips its snapping.
    snap_dragging: bool,
    /// Several selected objects turn about their middle as one
    /// (Options: the header's Together).
    turn_together: bool,
    /// What is placed goes onto the placeable or door under the pointer
    /// (the settings', copied each frame: the header's Onto Objects); with
    /// Stick to Ground, what is dragged too.
    onto_objects: bool,
    /// A drag sets placeables, doors, items and stores on the floor under
    /// them (the settings', the header's Stick to Ground, flipped while
    /// Space is held during the drag: set each frame).
    pub(crate) stick_to_ground: bool,
    /// Space, held during a drag that moves the selection, flips Stick to
    /// Ground for the drag ([`STICK_FLIP`]).
    stick_flipped: bool,
    /// The ground point under the pointer, shown in the corner.
    pub pointer: Option<Vec3>,
    /// The tileset brush's cursor as the last frame drew it: its shapes'
    /// points on the ground, and their colours.
    pub brush_cursor: CursorShapes,
    /// The tiles a tile brush's click would make, as the last frame showed
    /// them under the pointer.
    pub tile_preview: std::sync::Arc<Vec<mg_area::AreaTile>>,
    /// Chooses among the tiles that fit for the preview, and so for the
    /// click it shows (then anew).
    pub(crate) preview_seed: u64,
    /// The last tile preview worked out, and what it was worked out for.
    pub(crate) preview_cache:
        Option<(crate::terrain_mode::PreviewKey, Option<crate::terrain_mode::Preview>)>,
    /// The brush's cursor last worked out, and what for.
    pub(crate) cursor_cache: Option<(crate::terrain_mode::PreviewKey, CursorShapes)>,
    /// A terrain brush's drag: the corners it is painting.
    pub(crate) terrain_drag: Option<crate::terrain_mode::TerrainDrag>,
    /// The press going on (or the last one) began with Ctrl held, or
    /// with Alt where Alt + drag moves the view: it is the camera's
    /// ([`camera_input`]), and every mode leaves it alone.
    pub(crate) camera_press: bool,
    /// With a tile or group brush in hand: the primary press going on (or
    /// the last one) began on what a press picks in object mode, an
    /// object or a handle of the selection ([`object_takes_press`]); it is
    /// the objects' until it is let go, and the brush places nothing with
    /// it (`terrain_mode::input`). Decided as it is pressed.
    pub(crate) object_press: bool,
    /// With a tile or group brush in hand: the pointer is over what a
    /// press would pick ([`object_takes_press`]): the brush promises
    /// nothing there (no ghost, no cursor) and the status line says the
    /// press goes to the object.
    pub over_object: bool,
    /// What the log was told this area lacks (problems reading it, models
    /// not found): told once.
    told: Vec<String>,
    /// Why each model the scene left out is left out: not found, or found
    /// and not readable (worked out once a model).
    left_out: std::collections::HashMap<String, String>,
    /// A trigger or encounter whose outline is being drawn anew.
    pub redraw: Option<(ObjectKind, usize)>,
    /// The Create Set window's name, while it is open.
    pub set_name: Option<String>,
    targets: Option<(Targets, egui::TextureId)>,
    /// What the picture in `targets` was drawn from, and when (`time`):
    /// while that stays as it is, the picture is kept, and drawn anew only
    /// as the animations step ([`AreaView::animation_step`]).
    drawn: Option<(Drawn, f64)>,
    /// Its picture, drawn last, waits for textures, programs or shadow
    /// volumes still being made ([`AreaView::drawn_whole`]).
    waits: bool,
    /// How many times the picture has been drawn.
    pub pictures: u64,
    /// How long the GPU takes over the pictures, where it can say
    /// ([`crate::gpu_timer`]); made with the first picture (`None` within:
    /// the device takes no timestamps).
    gpu_timer: Option<Option<crate::gpu_timer::GpuTimer>>,
    /// A GPU time a picture takes, milliseconds, taken instead of the one
    /// measured (for tests: a GPU that takes longer than it does).
    #[doc(hidden)]
    pub gpu_ms_given: Option<f32>,
    /// The boxes of the objects selected or marked as last made
    /// ([`object_boxes`]), and what for: kept while nothing they show
    /// changes (made each frame something poses the objects).
    boxes_kept: Option<(BoxesKey, PictureBoxes)>,
    /// How many times those boxes have been made (the tests' count of
    /// kept ones).
    pub box_builds: u64,
    /// How many times the posed copy of the model has been made anew
    /// (`posed`: kept from frame to frame of a drag; the tests' count).
    pub posed_builds: u64,
    /// The watch on what the GPU draws of it ([`mg_render::watch`]).
    pub watching: Watching,
    /// How many textures read apart the picture was drawn with
    /// ([`mg_render::Renderer::textures_read`]).
    textures_drawn: u64,
    /// Whether the picture was drawn while some of the game's programs it
    /// draws with were being made (Moonglow's own shader drawing those
    /// meshes meanwhile): drawn again as soon as they are made.
    programs_waited: bool,
    /// Seconds since it opened, as its animations count them: kept to the
    /// microsecond for days, and given to the scene within the hour
    /// ([`AreaView::clock`]).
    time: f64,
    last_frame: Option<f64>,
    /// Where the view was last drawn, in points.
    pub rect: Rect,
    /// The placeable brush's stroke (Paint).
    pub paint: crate::paint_mode::PaintState,
}

/// What an area's picture is drawn from, the animations' time aside: the
/// camera, how the view shows the area, and whether something in it
/// follows the pointer (a blueprint or tiles about to be placed, a drag),
/// which is drawn every frame. (The area itself: a view that reads it
/// anew forgets what it drew.)
#[derive(Debug, Clone, PartialEq)]
struct Drawn {
    size: (u32, u32),
    orbit: Orbit,
    /// (Its time left at 0.)
    settings: View,
    /// The grid's squares across a tile, while it is drawn.
    grid: Option<u8>,
    background: Option<[u8; 3]>,
    merchant_signs: bool,
    follows: bool,
    /// Where Adjust Location shows the objects it changes, before OK or
    /// Apply (none while it is closed).
    adjusted: crate::area_tools::Previewed,
    /// Opaque stamp of the current Paint brush ghosts (`0` when none).
    paint_stamp: u64,
    /// What the layers draw ([`crate::layers::Drawn`]).
    layers: u64,
    /// The Shaders switch.
    shaders: bool,
    /// Options › Area › Shadows quality is High: stencil shadow volumes.
    high_shadows: bool,
    /// The placed sounds' ranges drawn (Sound Ranges).
    sound_ranges: std::sync::Arc<Vec<SoundRange>>,
    /// The boxes of the objects selected or marked, as posed
    /// ([`object_boxes`]).
    boxes: PictureBoxes,
    /// The selected tiles' outlines (Select Tiles), and their width in
    /// the picture's pixels.
    tile_lines: Option<(TileLines, f32)>,
}

/// The boxes a picture is drawn with ([`object_boxes`]), shared with the
/// list kept: the same list is the same at once (a pointer), at rest with
/// 5,000 selected, and one made anew is compared by its boxes.
#[derive(Debug, Clone, Default)]
struct PictureBoxes(std::sync::Arc<[mg_render::BoxCopy]>);

impl PartialEq for PictureBoxes {
    fn eq(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.0, &other.0) || self.0[..] == other.0[..]
    }
}

/// What the boxes of the objects selected or marked were made for: the
/// workspace's revision the area was read at and the overlays' generation
/// (a variable's preview), the selection, the kinds shown, the boxes'
/// two colors, the picture's pixels a point, whether a merchant's sign
/// stands for a store (which objects draw, and their bounds) and where
/// Adjust Location shows the objects it changes.
#[derive(Clone, Debug, PartialEq)]
struct BoxesKey {
    revision: Option<u64>,
    generation: u64,
    selection: Vec<(ObjectKind, usize)>,
    show: [bool; 9],
    colors: (Color32, Color32),
    ppp: f32,
    merchant_signs: bool,
    traps: bool,
    invisible_objects: bool,
    adjusted: crate::area_tools::Previewed,
}

/// A positional sound's distances as Sound Ranges draws them in the
/// picture ([`sound_range_shapes`]): its place in the GIT's list, its
/// `MinDistance` and `MaxDistance`, random-position reach, and whether it is selected.
#[derive(Debug, Clone, PartialEq)]
struct SoundRange {
    index: usize,
    min: f32,
    max: f32,
    reach: Option<glam::Vec2>,
    chosen: bool,
}

/// How long the area's picture is kept while nothing but its animations
/// moves, seconds: the tiles' and objects' animations and the particles
/// step this often (the camera and what is dragged are drawn every
/// frame). The picture costs far more than the rest of a frame, and a
/// frame is drawn for every move of the pointer over a menu or key typed
/// in a window in front of the area. Where the GPU takes longer over a
/// picture than a frame's budget, they step less often
/// ([`AreaView::animation_step`]).
const ANIMATION_STEP: f32 = 0.04;

/// The area view's watch on what the GPU draws ([`mg_render::watch`]):
/// every [`mg_render::watch::EVERY`] seconds a picture drawn is looked at,
/// the look read when the GPU is done, and judged. What it sees goes to
/// the debug log, sparingly ([`Watching::note`]): the first look judged,
/// a wait on frames not ready every [`WAIT_NOTED`] seconds, a collapse as
/// it begins and ends, a look lost, the verdict.
#[derive(Debug, Default)]
pub struct Watching {
    pub watch: mg_render::watch::Watch,
    sampler: Option<mg_render::watch::Sampler>,
    /// The look under way ([`Taken`]).
    pending: Option<Taken>,
    last: Option<f64>,
    /// The last look's numbers and verdict, and how many there have been.
    pub seen: Option<(mg_render::watch::Observation, mg_render::watch::Verdict)>,
    pub looks: u64,
    /// The last look's points expected, drawn and in a color other than
    /// the background's.
    pub colored: usize,
    /// What the debug log has been told.
    noted: Noted,
}

/// How often a wait on frames not ready is noted in the debug log,
/// seconds.
const WAIT_NOTED: f64 = 10.0;

/// What a look under way was taken from: whether its frame was ready
/// (and if not, what it waited for: textures, the game's programs), the
/// renderer's progress, the points of tiles that failed, the frame's
/// background, and when (the window's clock, seconds).
#[derive(Debug, Clone)]
struct Taken {
    ready: bool,
    textures: usize,
    programs: usize,
    progress: u64,
    failed: mg_render::watch::Expected,
    background: [f32; 3],
    at: f64,
}

/// What the debug log has been told of the watch.
#[derive(Debug, Default)]
struct Noted {
    judged: bool,
    /// The last wait noted, when.
    waiting: Option<f64>,
    collapse: bool,
    lost: bool,
    failed: bool,
}

impl Watching {
    /// The depth binding depends on the sample count. Drop the sampler
    /// and its in-flight look together, keeping the watch's history.
    pub(crate) fn samples_changed(&mut self) {
        self.sampler = None;
        self.pending = None;
    }

    /// After a picture is drawn (`frame`, by `camera`, into `targets`, at
    /// `now`): a look at it, if one is due. The tiles expected are the
    /// frame's drawn whole (not a brush's see-through preview), and those
    /// that would be drawn but failed (`failed`: their middles), each at
    /// its ground's level (`ground`'s, where it is read): Medieval City 2
    /// builds its ground 5 m above its tiles' height, and a camera between
    /// the two, under the ground, expected the ground it couldn't see and
    /// failed (M5 V3).
    #[allow(clippy::too_many_arguments)]
    fn after_drawing(
        &mut self,
        vp: &crate::model_view::Viewport3d,
        frame: &mg_render::Scene,
        failed: &[glam::Vec3],
        ground: Option<&Ground>,
        camera: &mg_render::Camera,
        targets: &mg_render::Targets,
        now: f64,
    ) {
        use mg_render::watch;
        // (A look the GPU never gave back: given up, and the next taken.)
        if let Some(s) = self.sampler.as_mut()
            && s.give_up(&vp.gpu, now)
        {
            self.pending = None;
            if !std::mem::replace(&mut self.noted.lost, true) {
                crate::trace::note(format!(
                    "graphics watch: a look at the area view was lost (the GPU didn't give it \
                     back in {} s)",
                    watch::LOST
                ));
            }
        }
        let busy = self.sampler.as_ref().is_some_and(watch::Sampler::busy);
        if busy || self.last.is_some_and(|t| now - t < watch::EVERY) {
            return;
        }
        // (The samples the targets were made with: one on OpenGL.)
        let samples = targets.samples;
        let sampler = self.sampler.get_or_insert_with(|| watch::Sampler::new(&vp.gpu, samples));
        let mut tiles: Vec<glam::Vec3> = frame
            .instances
            .iter()
            .filter(|i| i.tile && !i.grass && i.opacity >= 1.0 && !i.model.meshes.is_empty())
            .map(|i| i.transform.w_axis.truncate())
            .collect();
        let mut failed = failed.to_vec();
        for p in tiles.iter_mut().chain(&mut failed) {
            if let Some(z) = ground.and_then(|g| g.level_at(p.truncate())) {
                p.z = z;
            }
        }
        tiles.extend_from_slice(&failed);
        let (w, h) = targets.size;
        let aspect = w as f32 / h.max(1) as f32;
        let expected = watch::expected(&tiles, camera, aspect);
        let failed = if failed.is_empty() {
            watch::Expected(Vec::new())
        } else {
            watch::expected(&failed, camera, aspect)
        };
        let drawn = &vp.renderer.drawn;
        let ready = drawn.game_pending == 0 && drawn.textures_pending == 0;
        sampler.look(&vp.gpu, targets, expected, now);
        self.pending = Some(Taken {
            ready,
            textures: drawn.textures_pending,
            programs: drawn.game_pending,
            progress: vp.renderer.progress(),
            failed,
            background: frame.background,
            at: now,
        });
        self.last = Some(now);
    }

    /// The look under way, if the GPU is done with it: judged (and told
    /// the debug log, as [`Watching`] says; `area` names the view). The
    /// failure, the first time there is one.
    fn read(
        &mut self,
        vp: &crate::model_view::Viewport3d,
        area: &str,
    ) -> Option<mg_render::watch::Failure> {
        use mg_render::watch::{Observation, Verdict};
        let look = self.sampler.as_mut()?.take(&vp.gpu)?;
        let taken = self.pending.take()?;
        let (expected, drawn) = look.counted();
        let failed = taken.failed.0.iter().filter(|&&f| f).count();
        let o = Observation {
            expected,
            drawn,
            ready: taken.ready,
            progress: taken.progress,
            failed,
            at: taken.at,
        };
        let before = self.watch.failure();
        let verdict = self.watch.judge(o);
        self.colored = look.colored(taken.background);
        self.seen = Some((o, verdict));
        self.looks += 1;
        self.note(area, &taken, o, verdict);
        match verdict {
            Verdict::Failed(f) if before.is_none() => Some(f),
            _ => None,
        }
    }

    /// Tells the debug log what a look found, where it is news.
    fn note(
        &mut self,
        area: &str,
        taken: &Taken,
        o: mg_render::watch::Observation,
        verdict: mg_render::watch::Verdict,
    ) {
        use mg_render::watch::{COLUMNS, Quiet, ROWS, Verdict};
        let colored = self.colored;
        let numbers = || {
            let mut s = format!(
                "{} of {} points of the ground expected, {} drawn, {colored} of them in a color \
                 other than the background's",
                o.expected,
                COLUMNS * ROWS,
                o.drawn,
            );
            if o.failed > 0 {
                s += &format!(", {} expected of tiles that failed", o.failed);
            }
            if !o.ready {
                s += &format!(
                    "; not ready: {} instances waiting for textures, {} of the game's programs \
                     being made",
                    taken.textures, taken.programs
                );
            }
            s
        };
        let noted = &mut self.noted;
        match verdict {
            Verdict::Quiet(Quiet::NotReady) => {
                let since = *noted.waiting.get_or_insert(o.at);
                if o.at - since >= WAIT_NOTED {
                    noted.waiting = Some(o.at);
                    crate::trace::note(format!("graphics watch: area {area} waits: {}", numbers()));
                }
                return;
            }
            Verdict::Quiet(Quiet::WarmingUp) => return,
            _ => {}
        }
        noted.waiting = None;
        if !std::mem::replace(&mut noted.judged, true) {
            crate::trace::note(format!(
                "graphics watch: area {area}, the first look judged ({verdict:?}): {}",
                numbers()
            ));
        }
        match verdict {
            Verdict::Doubt { .. } if !noted.collapse => {
                noted.collapse = true;
                crate::trace::note(format!(
                    "graphics watch: area {area}, too little drawn: {}",
                    numbers()
                ));
            }
            Verdict::Quiet(_) if noted.collapse => {
                noted.collapse = false;
                crate::trace::note(format!(
                    "graphics watch: area {area} is drawn again: {}",
                    numbers()
                ));
            }
            Verdict::Failed(_) if !std::mem::replace(&mut noted.failed, true) => {
                crate::trace::note(format!(
                    "graphics watch: area {area}, at the verdict: {}",
                    numbers()
                ));
            }
            _ => {}
        }
    }
}

impl AreaView {
    /// Show a checked overlay while the header's Overlays switch is on.
    /// The walkmeshes have a separate switch (BR91).
    pub fn overlay(&self, on: bool) -> bool {
        on && !self.hide_overlays
    }

    /// Whether its first reading is under way, on a thread of its own.
    pub(crate) fn reading(&self) -> bool {
        self.reading.is_some()
    }

    /// Reads the area's tiles and objects again from the game data (after
    /// Reload Resources), keeping the camera.
    /// The tileset its tiles were read from, once read.
    pub(crate) fn tileset_read(&self) -> Option<ResRef> {
        let terrain = self.terrain.as_ref().map(|t| t.tileset);
        self.tileset.as_ref().map(|(name, _)| *name).or(terrain)
    }

    pub(crate) fn reload(&mut self) {
        self.revision = None;
        self.tileset = None;
        self.left_out.clear();
        self.terrain = None;
        self.scene = None;
        self.materials = Default::default();
        self.ground = None;
        self.outlines.borrow_mut().clear();
        self.walkable = None;
        self.walk_mesh = None;
        self.object_walks = Default::default();
        self.object_faces = None;
        self.map = None;
        self.cursor_cache = None;
        self.preview_cache = None;
        self.ghost = None;
        self.trap_brush = None;
        self.paint.clear_caches();
        self.overlay_generation += 1;
        self.drawn = None;
    }

    /// Lets go of its picture's targets (drawn anew into new ones).
    pub(crate) fn let_go_of_targets(&mut self, vp: &mut crate::model_view::Viewport3d) {
        vp.let_go_of_targets(&mut self.targets);
        self.drawn = None;
    }

    /// Its picture drawn anew at the next frame (what it was drawn with
    /// changed: the textures read again).
    pub(crate) fn redraw_picture(&mut self) {
        self.drawn = None;
    }

    /// Whether its picture was drawn whole: drawn, nothing of it waiting
    /// (models read, textures and the game's programs ready). A picture
    /// of it for a command waits for this (`project_commands::run`).
    pub(crate) fn drawn_whole(&self) -> bool {
        self.drawn.is_some() && self.targets.is_some() && !self.waits && !self.reading()
    }

    /// Whether its picture is being drawn: the area being read, or its
    /// targets held and its picture not yet drawn whole. (A view behind
    /// another tab, its targets let go of, is drawn no more.)
    pub(crate) fn being_drawn(&self) -> bool {
        self.reading() || self.targets.is_some() && !self.drawn_whole()
    }

    /// Its picture as it was drawn last (camera, objects, lighting, and
    /// the boxes and outlines drawn in it), read back from its targets:
    /// rows top first, opaque. None where none is drawn whole (its targets
    /// let go of, not drawn into yet, or drawn with something still
    /// waiting: [`AreaView::drawn_whole`]); `Err` where the GPU failed to
    /// give it back.
    pub(crate) fn read_picture(
        &self,
        gpu: &mg_render::Gpu,
    ) -> Option<Result<mg_image::Rgba, String>> {
        let (targets, _) = self.targets.as_ref().filter(|_| self.drawn_whole())?;
        Some(gpu.try_read_rgba(&targets.color).map(|mut picture| {
            // (The scene's alpha is not what the window shows: it puts the
            // picture down opaque.)
            picture.data.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
            picture
        }))
    }

    /// The size its picture is drawn at, pixels, while its targets are held.
    pub fn picture_size(&self) -> Option<(u32, u32)> {
        self.targets.as_ref().map(|(t, _)| t.size)
    }

    /// The samples a pixel its picture is drawn with (Options › Area ›
    /// Anti-aliasing), where it has targets.
    pub fn picture_samples(&self) -> Option<u32> {
        self.targets.as_ref().map(|(t, _)| t.samples)
    }

    /// Whether its picture's targets are held (drawn into, and shown).
    pub fn holds_targets(&self) -> bool {
        self.targets.is_some()
    }

    /// Sets its animations' clock to `seconds` (as if the view had been
    /// open so long), its next frame drawing its picture anew there with
    /// no time passed: pictures of a view compared from run to run, where
    /// tiles animate (`frame_perf`'s `FRAME_SHOTS`).
    pub fn set_clock(&mut self, seconds: f32) {
        (self.time, self.last_frame, self.drawn) = (f64::from(seconds), None, None);
    }

    /// Its animations' clock as the scene takes it ([`mg_area::View::time`]):
    /// the seconds since it opened, taken back by an hour
    /// ([`mg_preview::play::REBASE`]) each time they reach one, as a
    /// player's time is, so that a view kept open for days steps its
    /// animations as finely as in its first hour (an `f32` of a day's
    /// seconds keeps only a hundredth of a second). The tiles' and objects'
    /// loops take one step at each hour, where an hour is no whole number
    /// of their rounds.
    pub fn clock(&self) -> f32 {
        clock_of(self.time)
    }

    /// The alignment guides the last frame drew (`guides`): none while
    /// nothing moves or the switch is off.
    pub fn guides(&self) -> &[guides::Guide] {
        &self.guides
    }

    /// The boxes its last picture was drawn with (`mg_render::Scene::boxes`):
    /// for the tests.
    pub fn picture_boxes(&self) -> &[mg_render::BoxCopy] {
        self.drawn.as_ref().map_or(&[], |(d, _)| &d.boxes.0)
    }

    /// Object `i` (its place in the model's objects) as the last frame
    /// posed it (a drag, a key, a handle, Adjust Location), else as the
    /// model has it: for the tests.
    pub fn shown_object(&self, i: usize) -> Option<&mg_area::AreaObject> {
        match &self.posed {
            Some((posed, _)) => posed.objects.get(i),
            None => self.model.as_ref()?.objects.get(i),
        }
    }

    /// Whether its scene is on the GPU (its tiles' and objects' models).
    pub fn holds_scene(&self) -> bool {
        self.scene.is_some()
    }

    /// What its last scene went through ([`mg_area::AreaScene::counts`]):
    /// whether its tiles were made anew, and how many instances.
    pub fn scene_counts(&self) -> Option<mg_area::SceneCounts> {
        self.scene.as_ref().map(mg_area::AreaScene::counts)
    }
}

/// After a frame: the area views not drawn for
/// [`UNSEEN_AFTER`](crate::model_view::UNSEEN_AFTER) let go of their
/// picture's targets (their tab is behind another, or closed); and those
/// whose tab is closed, of their scene too (its models and their meshes on
/// the GPU, the particles, the grass): the view keeps its camera,
/// selection and tools, and is read again when its tab opens again, as
/// Reload Resources reads it. (Kept, every area opened in a session held
/// its targets and scene until the module closed.)
pub(crate) fn let_go_of_unseen(app: &mut Moonglow, now: f64) {
    let Some(vp) = app.viewport.as_mut() else { return };
    let after = crate::model_view::UNSEEN_AFTER;
    for (area, view) in app.area_views.iter_mut() {
        // (Held, the picture is all they show: `Moonglow::areas_held`.)
        if app.areas_held || view.last_frame.is_some_and(|t| now - t <= after) {
            continue;
        }
        if view.targets.is_some() {
            view.let_go_of_targets(vp);
        }
        if view.scene.is_some() && app.dock.find_tab(&crate::Tab::Area(*area)).is_none() {
            view.reload();
            view.particles.clear();
            // (Its models' shadow volumes too, which the renderer keeps,
            // though no view draws again.)
            vp.renderer.let_go_of_gone_models();
        }
    }
}

impl AreaView {
    /// The area's tiles were laid out anew (another size, turned, another
    /// tileset, the file read again): the tile tools let go of the corners
    /// and tiles they held of the ground as it was, the pointer's (until
    /// it moves), a drag's going on, and the selected tiles, which are
    /// others now or none. (The preview and the cursor are worked out
    /// before the pointer's spot is read again: one kept from a larger
    /// area was looked up in the smaller one's lattice, issue 31.)
    /// Lets go of what the pointer held for the mode or tool before this
    /// one, without making it a step: a drag of the selection, of a
    /// handle or of the start location, a terrain or crosser drag, the
    /// box selecting tiles, a brush's stroke. A key that changes the mode
    /// in the middle of a drag (a tile tool's, Paint's, Select Tiles',
    /// Ctrl+V) left the drag held with nothing reading it: the object
    /// stayed drawn where it was dragged, and the move was made a step
    /// when the mode was next left.
    fn let_go(&mut self) {
        self.drag = None;
        self.terrain_drag = None;
        self.crossing.clear();
        self.crossing_at = None;
        self.crossing_outline = None;
        self.tile_box = None;
        self.paint.drop_stroke();
    }

    /// The picture and what is drawn over it made again.
    pub(crate) fn redraw_all(&mut self) {
        self.posed = None;
        self.drawn = None;
        self.overlay_generation += 1;
    }

    fn ground_changed(&mut self) {
        self.spot = None;
        self.terrain_drag = None;
        self.crossing.clear();
        self.crossing_at = None;
        self.crossing_outline = None;
        self.preview_cache = None;
        self.cursor_cache = None;
        self.tile_preview = Default::default();
        self.tile_selection.clear();
        self.menu_tile = None;
        self.refused = None;
    }

    pub(crate) fn new(area: ResRef) -> AreaView {
        AreaView {
            area,
            model: None,
            projection: std::cell::Cell::new(None),
            scene: None,
            places: Default::default(),
            lifts: Default::default(),
            drag_surfaces: Default::default(),
            outlines: Default::default(),
            outlines_laid: Default::default(),
            tile_lines_kept: Default::default(),
            tile_lines_made: Default::default(),
            posed: None,
            reading: None,
            textures_drawn: 0,
            programs_waited: false,
            revision: None,
            cycled_from: None,
            read_from: None,
            read_since: Default::default(),
            whole_reads: 0,
            var_previewed: (Vec::new(), None),
            swaps: Default::default(),
            swapped: Default::default(),
            layers: Default::default(),
            model_gen: 0,
            materials: Default::default(),
            rewrites: None,
            tileset: None,
            terrain: None,
            spot: None,
            crossing: Vec::new(),
            crossing_at: None,
            crossing_outline: None,
            walkmesh: false,
            walkable: None,
            object_walkmesh: false,
            object_walks: Default::default(),
            object_faces: None,
            overlay_generation: 0,
            walk_mesh: None,
            object_walk_mesh: None,
            overlay_builds: [0; 2],
            rings_kept: Default::default(),
            previewed_kept: None,
            sound_ranges_kept: None,
            sound_rings: Vec::new(),
            tile_mode: false,
            ruler_on: false,
            asked: Vec::new(),
            ruler: None,
            tile_selection: Vec::new(),
            tile_box: None,
            tile_box_adds: false,
            tile_pasting: false,
            tile_menu_at: None,
            group_turns: 0,
            notice: None,
            pointer_was_in: false,
            refused: None,
            wheel_scale: None,
            key_turn: None,
            wheel_refused: None,
            corner_refused: None,
            menu_corner: None,
            ground: None,
            error: None,
            orbit: None,
            selection: Vec::new(),
            night: false,
            fog: false,
            fade: Fade::Never,
            lit: true,
            shadows: true,
            creature_shadows: true,
            light_shadows: true,
            shadows_before: None,
            sound_ranges: false,
            align_guides: true,
            traps: false,
            invisible_objects: true,
            guides: Vec::new(),
            minimap: false,
            map: None,
            map_rect: None,
            corner_rect: None,
            readout_rect: None,
            grid: true,
            grid_squares: 1,
            hide_overlays: false,
            show: [true; 9],
            show_start: true,
            start_selected: false,
            drag: None,
            held: Held::default(),
            turn_ring: true,
            read_only: None,
            outline: Vec::new(),
            rectangle: false,
            alt_held: None,
            pasting: false,
            paste_turn: 0.0,
            pasted_shown: 0,
            ghost_box: None,
            particles: std::collections::HashMap::new(),
            particles_shown: 0,
            ghost: None,
            trap_brush: None,
            ghost_shown: None,
            ghost_door: None,
            hook_pick: Default::default(),
            paste_hook: Default::default(),
            hooks_off: false,
            ghost_turn: 0.0,
            ghost_step: 0,
            menu_at: None,
            menu_pos: None,
            tool: Default::default(),
            replaced: Vec::new(),
            menu_tile: None,
            snap: (None, None),
            turn_step: f32::from(crate::settings::Snapping::ANGLE),
            snap_flipped: false,
            snap_dragging: false,
            turn_together: false,
            onto_objects: false,
            stick_to_ground: false,
            stick_flipped: false,
            pointer: None,
            brush_cursor: std::sync::Arc::from([]),
            terrain_drag: None,
            camera_press: false,
            object_press: false,
            over_object: false,
            told: Vec::new(),
            left_out: std::collections::HashMap::new(),
            tile_preview: Default::default(),
            preview_seed: fastrand::u64(..),
            preview_cache: None,
            cursor_cache: None,
            redraw: None,
            set_name: None,
            targets: None,
            drawn: None,
            waits: false,
            pictures: 0,
            gpu_timer: None,
            gpu_ms_given: None,
            boxes_kept: None,
            box_builds: 0,
            posed_builds: 0,
            watching: Watching::default(),
            time: 0.0,
            last_frame: None,
            rect: Rect::NOTHING,
            paint: Default::default(),
        }
    }

    pub(crate) fn git(&self) -> ResKey {
        ResKey::new(self.area, ResType::GIT)
    }

    /// The area's walkmesh, once read.
    pub(crate) fn ground(&self) -> Option<&Ground> {
        self.ground.as_ref()
    }

    /// Reads surfacemat.2da's `Walk` (once): which surface materials are
    /// walked on.
    pub(crate) fn read_walkable(&mut self, app: &Moonglow) {
        if self.walkable.is_none() {
            let walkable = app.game.as_deref().and_then(|g| g.table("surfacemat").ok()).map(|t| {
                (0..t.len()).map(|r| t.get_int(r, "Walk").unwrap_or(0) != 0).collect::<Vec<bool>>()
            });
            self.walkable = Some(walkable.unwrap_or_default());
        }
    }

    /// Whether surface material `material` (surfacemat.2da row) is walked
    /// on, as [`read_walkable`](Self::read_walkable) read it.
    pub(crate) fn walked_on(&self, material: u32) -> bool {
        self.walkable.as_ref().and_then(|w| w.get(material as usize)).copied().unwrap_or(false)
    }

    /// The box of `o`'s model (its own space, unturned), as the view
    /// draws it: its models loaded and kept, as the area's are.
    pub(crate) fn bounds_of(
        &mut self,
        app: &Moonglow,
        o: &mg_area::AreaObject,
    ) -> Option<(Vec3, Vec3)> {
        let clock = self.clock();
        let (scene, vp, game) =
            (self.scene.as_mut()?, app.viewport.as_ref()?, app.game.as_deref()?);
        Some(scene.ghost(&vp.gpu, game, o, clock, 1.0).1)
    }

    /// The box of the area's object `i` (of its model's objects) in its
    /// own space, as the view draws it (`None` before its scene is made).
    pub(crate) fn object_bounds(&self, i: usize) -> Option<(Vec3, Vec3)> {
        Some(self.scene.as_ref()?.bounds(self.model.as_ref()?, i))
    }

    /// The workspace's revision the area was read at.
    pub(crate) fn read_at(&self) -> Option<u64> {
        self.revision
    }

    /// How far Q and E have turned what is about to be placed (radians).
    pub(crate) fn ghost_turn(&self) -> f32 {
        self.ghost_turn
    }

    /// The grid step placed objects snap to (meters), if they do.
    pub(crate) fn snap_grid(&self) -> Option<f32> {
        self.snap.0
    }

    /// The angle turned objects snap to (degrees), if they do.
    pub(crate) fn snap_angle(&self) -> Option<f32> {
        self.snap.1
    }

    /// The turns (radians) a turning ring's drag lands on with the Turn
    /// snap set: the first selected object's rotation snapped to each of
    /// the step's multiples within half a turn of it (the drag turns the
    /// short way round), less its rotation; each ring is turned by as
    /// much. None without the snap. (For any step, one that does not
    /// divide 360 too: the multiples, negative ones among them, about the
    /// rotation itself.)
    fn snap_landings(&self) -> Vec<f32> {
        let (Some(step), Some(model)) = (self.snap.1.filter(|s| *s >= 1.0), &self.model) else {
            return Vec::new();
        };
        let first = self.selection.first().and_then(|&(k, i)| self.object_at(k, i));
        let Some(r) = first.map(|i| model.objects[i].rotation.to_degrees()) else {
            return Vec::new();
        };
        let lowest = ((r - 180.0) / step).ceil() as i64;
        let highest = ((r + 180.0) / step).floor() as i64;
        (lowest..=highest)
            .map(|n| n as f32 * step)
            // (Half a turn either way is one facing: kept once.)
            .filter(|&a| a - r < 180.0 - 1e-3)
            .map(|a| (a - r).to_radians())
            .collect()
    }

    /// The camera.
    pub fn camera(&self) -> Option<Camera> {
        self.orbit.map(|o| o.camera())
    }

    /// What grows on each surface material in the view's scene (the
    /// area's grass, or what Area Properties › Grass is trying out).
    pub fn grass_grown(&self) -> Option<&[(u32, mg_area::grass::GrassLook)]> {
        self.scene.as_ref().map(AreaScene::grass_grown)
    }

    /// Where a point shows on screen (last drawn view).
    pub fn screen_pos(&self, p: Vec3) -> Option<Pos2> {
        self.projector()?.at(p)
    }

    /// Whether a point is within the picture last drawn (one behind
    /// something counts as seen); none is before the first.
    pub(crate) fn in_sight(&self, p: Vec3) -> bool {
        self.screen_pos(p).is_some_and(|at| self.rect.contains(at))
    }

    /// What puts points on screen as [`AreaView::screen_pos`] does, for
    /// many points: the camera worked out once.
    fn projector(&self) -> Option<Projector> {
        let (orbit, aspect) = (self.orbit?, self.aspect());
        let (matrix, near) = match self.projection.get() {
            Some((o, a, m, n)) if o == orbit && a == aspect => (m, n),
            _ => {
                let camera = orbit.camera();
                let m = camera.projection(aspect) * camera.view();
                self.projection.set(Some((orbit, aspect, m, camera.near)));
                (m, camera.near)
            }
        };
        Some(Projector { matrix, near, rect: self.rect })
    }

    /// The selection as a set: the overlays look up every object in it
    /// each frame (thousands selected, by a box over the area or the
    /// module tree's Go To).
    fn selected_set(&self) -> std::collections::HashSet<(ObjectKind, usize)> {
        self.selection.iter().copied().collect()
    }

    /// A flat polygon as it shows on screen: the part of it `least` or
    /// further from the eye along the view (the camera's near plane, if
    /// none is given), as corners in order. Empty: none of it shows.
    pub(crate) fn screen_polygon(&self, corners: &[Vec3], least: Option<f32>) -> Vec<Pos2> {
        let Some(camera) = self.camera() else { return Vec::new() };
        let least = least.unwrap_or(camera.near);
        let cut = mg_area::pick::clip_polygon(&camera, corners, least);
        cut.iter().filter_map(|c| self.screen_pos(*c)).collect()
    }

    /// The part of a line that shows on screen (cut at the camera's near
    /// plane), if any does.
    pub(crate) fn screen_segment(&self, a: Vec3, b: Vec3) -> Option<[Pos2; 2]> {
        let camera = self.camera()?;
        let (a, b) = mg_area::pick::clip_segment(&camera, a, b, camera.near)?;
        Some([self.screen_pos(a)?, self.screen_pos(b)?])
    }

    fn aspect(&self) -> f32 {
        (self.rect.width() / self.rect.height().max(1.0)).max(1e-3)
    }

    fn ray(&self, pos: Pos2) -> Option<Ray> {
        let camera = self.camera()?;
        let at = Vec2::new(
            (pos.x - self.rect.min.x) / self.rect.width().max(1.0),
            (pos.y - self.rect.min.y) / self.rect.height().max(1.0),
        );
        Some(Ray::from_screen(&camera, self.aspect(), at))
    }

    /// The position of object (kind, index) in `model.objects`.
    fn object_at(&self, kind: ObjectKind, index: usize) -> Option<usize> {
        self.place_in(self.model.as_ref()?, kind, index)
    }

    /// [`AreaView::object_at`] in `model`: the view's own, or a copy of
    /// it with objects posed. By the places kept as the model was shown;
    /// where an object is not at its place (the model changed since, by
    /// a reading of one object), by going through them.
    pub(crate) fn place_in(
        &self,
        model: &AreaModel,
        kind: ObjectKind,
        index: usize,
    ) -> Option<usize> {
        let is = |o: &mg_area::AreaObject| o.kind == kind && o.index == index;
        let kept = self.places.get(&(kind, index)).copied();
        kept.filter(|&i| model.objects.get(i).is_some_and(is))
            .or_else(|| model.objects.iter().position(is))
    }

    /// The point lights its scene casts `t` seconds into its objects'
    /// animations, lit as the area first shows (`View::of`): a flickering
    /// light Moonglow made changes with `t` where its placeable is dynamic,
    /// and holds still where it is static.
    pub fn lights_at(&self, t: f32) -> Vec<mg_render::PointLight> {
        let (Some(scene), Some(model)) = (&self.scene, &self.model) else { return Vec::new() };
        let view = mg_area::View { time: t, lit: true, animate: true, ..mg_area::View::of(model) };
        scene.scene(model, &view).lights
    }

    /// Where the picture last drawn put the player whose light Player's
    /// Light gives (`View::player`: the start location as shown, and its
    /// facing), if it did: for the tests.
    #[doc(hidden)]
    pub fn player_drawn(&self) -> Option<(Vec3, f32)> {
        self.drawn.as_ref().and_then(|(d, _)| d.settings.player)
    }

    /// The placed object `index` of `kind` as a light with nothing to see
    /// ([`AreaScene::bare_light`]), if it is one.
    pub fn bare_light(&self, kind: ObjectKind, index: usize) -> Option<mg_area::BareLight> {
        let i = self.object_at(kind, index)?;
        self.scene.as_ref()?.bare_light(self.model.as_ref()?, i)
    }

    /// Where the selected objects are in `model.objects`, in the order
    /// they were selected.
    fn selected_indices(&self) -> impl Iterator<Item = usize> + '_ {
        self.selection.iter().filter_map(|&(k, i)| self.object_at(k, i))
    }

    fn selected(&self, i: usize) -> bool {
        let Some(o) = self.model.as_ref().and_then(|m| m.objects.get(i)) else { return false };
        self.selection.contains(&(o.kind, o.index))
    }

    /// The object under the pointer.
    pub fn pick(&self, pos: Pos2) -> Option<usize> {
        // (Locked objects can't be picked: a click passes them by.)
        self.pick_by(pos, &|o| !o.locked)
    }

    /// The nearest object shown under `pos` that `keep` takes.
    fn pick_by(&self, pos: Pos2, keep: &dyn Fn(&mg_area::AreaObject) -> bool) -> Option<usize> {
        let (model, scene, ray) = (self.model.as_ref()?, self.scene.as_ref()?, self.ray(pos)?);
        // (By the models themselves: a click through the empty part of a
        // wide box reaches what is behind it.)
        pick_precisely(
            model,
            &ray,
            &|i| scene.bounds(model, i),
            &|i| scene.ray_hit(model, i, &ray),
            &|o| self.show[o.kind.index()] && keep(o),
        )
    }

    /// All pickable objects under the pointer, nearest hit first.
    pub fn pick_all(&self, pos: Pos2) -> Vec<usize> {
        let (Some(model), Some(scene), Some(ray)) =
            (self.model.as_ref(), self.scene.as_ref(), self.ray(pos))
        else {
            return Vec::new();
        };
        mg_area::pick::pick_all_precisely(
            model,
            &ray,
            &|i| scene.bounds(model, i),
            &|i| scene.ray_hit(model, i, &ray),
            &|o| self.show[o.kind.index()] && !o.locked,
        )
    }

    /// Of `hits` ([`AreaView::pick_all`]'s, nearest first), the one a press
    /// acts on: the nearest, unless it is an outline (a trigger's or an
    /// encounter's, which lies on the ground) and a selected outline is
    /// under the pointer too, which keeps it (a right-click on the encounter
    /// already selected among overlapping ones, for Add Spawn Point). What
    /// stands inside a selected outline is nearer, and is what it acts on.
    fn press_target(&self, hits: &[usize]) -> Option<usize> {
        let front = *hits.first()?;
        if !self.is_outline(front) {
            return Some(front);
        }
        hits.iter().copied().find(|&i| self.is_outline(i) && self.selected(i)).or(Some(front))
    }

    fn is_outline(&self, i: usize) -> bool {
        self.model.as_ref().and_then(|m| m.objects.get(i)).is_some_and(|o| o.kind.has_outline())
    }

    /// Whether object `i`, under `pos`, is seen there: nearer the eye than
    /// the ground the ray meets (a tile's raised ground in front of it
    /// hides it), as [`AreaView::put_down_at`] weighs a model against the
    /// ground. (`pick` weighs objects alone.)
    fn seen_before_ground(&self, i: usize, pos: Pos2) -> bool {
        let (Some(ray), Some(model), Some(scene)) =
            (self.ray(pos), self.model.as_ref(), self.scene.as_ref())
        else {
            return true;
        };
        let Some(ground) = self.ground.as_ref().and_then(|g| g.hit(&ray)) else { return true };
        let along = (ground - ray.origin).length() / ray.dir.length().max(1e-6);
        scene.ray_hit(model, i, &ray).flatten().is_none_or(|t| t <= along)
    }

    /// The trap of the door or placeable under `pos`, for the view's
    /// readout (Traps): its name (traps.2da's `TrapName`, else its
    /// `Label`, else its row) and its detect and disarm DCs: "Trap: Holy
    /// Trap, Average (detect DC 20, disarm DC 25)". `None` where the
    /// object there has no trap. A locked object, which a click passes by,
    /// is named too: its red box is drawn (review 5.16 AV3).
    pub fn trap_under(&self, game: &mg_rules::GameData, pos: Pos2) -> Option<TrapReadout> {
        let o = &self.model.as_ref()?.objects[self.pick_by(pos, &|_| true)?];
        let trap = o.trap?;
        let name = trap_name(game, usize::from(trap.kind));
        Some(TrapReadout { name, detect_dc: trap.detect_dc, disarm_dc: trap.disarm_dc })
    }

    /// The tile at a column and row, for the view's readout: its model's
    /// name (the tileset's tile), its height and its turn.
    pub fn tile_named(&self, column: u32, row: u32) -> Option<String> {
        let tile =
            self.model.as_ref()?.tiles.iter().find(|t| t.column == column && t.row == row)?;
        let model = tile.model.clone().unwrap_or_else(|| format!("tile {} (no model)", tile.id));
        let mut out = format!("{model} at {column}, {row}");
        if tile.height != 0 {
            out.push_str(&format!(", height {}", tile.height));
        }
        if tile.orientation != 0 {
            out.push_str(&format!(", turned {}°", u32::from(tile.orientation) * 90));
        }
        Some(out)
    }

    /// The terrain brush's spot under a screen point: `None` where no
    /// ground of the area is there (for tests).
    pub fn ground_spot(&self, pos: Pos2) -> Option<(u32, u32)> {
        let model = self.model.as_ref()?;
        let p = self.ground_at(pos, 0.0)?;
        crate::terrain_mode::spot(p, model.width, model.height).map(|s| s.cell)
    }

    /// The ground point under the pointer: on the walkmesh, else on the
    /// plane at height `z`. The plane has no end: with the view pitched
    /// low, a point past the area's far edge is kilometres off
    /// ([`AreaView::area_point`] for what is put down there).
    pub(crate) fn ground_at(&self, pos: Pos2, z: f32) -> Option<Vec3> {
        let ray = self.ray(pos)?;
        self.ground.as_ref().and_then(|g| g.hit(&ray)).or_else(|| ray.at_height(z))
    }

    /// The ground point under the pointer where that is in the area (over
    /// its tiles' rectangle): where an object, a paste, a light or the
    /// start location is put down, an outline's corner set and the area's
    /// menu opened. `None` on the void around the area, as Aurora places
    /// nothing there.
    pub(crate) fn area_point(&self, pos: Pos2) -> Option<Vec3> {
        self.floor_at(pos).filter(|p| self.in_area(*p))
    }

    /// The ground point under the pointer: on the walkmesh, else on the
    /// floor of the tile the ray meets (at the tile's height: a tile with
    /// no walkmesh, where the game keeps a placeable as it is put), else
    /// on the plane at height 0.
    pub(crate) fn floor_at(&self, pos: Pos2) -> Option<Vec3> {
        self.focus_at(pos).or_else(|| self.ground_at(pos, 0.0))
    }

    /// `p`, a point of the walkmesh under the pointer at `pos`, raised to
    /// the drawn water over it where there is water there (a lake's
    /// surface, its walkmesh its bed): where the ray meets that surface,
    /// as Aurora puts a placeable on what it draws.
    pub(crate) fn afloat_at(&self, pos: Pos2, p: Vec3) -> Vec3 {
        let Some(g) = &self.ground else { return p };
        let Some(w) = g.water_over(p.truncate(), p.z) else { return p };
        match self.ray(pos).and_then(|r| r.at_height(w)) {
            Some(q) if g.water_over(q.truncate(), w - 0.01).is_some() => q,
            _ => p.truncate().extend(w),
        }
    }

    /// Whether `p` is over the area's tiles (anywhere, before it is
    /// read): to a centimeter, a point on the very edge being a rounding
    /// error either side of it.
    pub(crate) fn in_area(&self, p: Vec3) -> bool {
        const EDGE: f32 = 0.01;
        self.model.as_ref().is_none_or(|m| {
            let (east, north) = m.size();
            (-EDGE..=east + EDGE).contains(&p.x) && (-EDGE..=north + EDGE).contains(&p.y)
        })
    }

    /// `p` kept over the area's tiles: where a drag that strays past the
    /// area's edge leaves what it leads, at the edge.
    fn kept_in_area(&self, p: Vec3) -> Vec3 {
        let Some((east, north)) = self.model.as_ref().map(AreaModel::size) else { return p };
        Vec3::new(p.x.clamp(0.0, east), p.y.clamp(0.0, north), p.z)
    }

    /// Allow the pointer over the whole tile border, even if hidden. Farther
    /// out, a ray near the horizon can meet the plane kilometers away. Keep
    /// the last good offset there instead of jumping to the far edge.
    fn in_drag_reach(&self, p: Vec3) -> bool {
        const BORDER: f32 = mg_area::border::DEPTH as f32 * TILE_SIZE;
        self.model.as_ref().is_some_and(|m| {
            let (east, north) = m.size();
            (-BORDER..=east + BORDER).contains(&p.x) && (-BORDER..=north + BORDER).contains(&p.y)
        })
    }

    /// The point Alt + middle click puts the camera's focus on: where the ray
    /// under `pos` meets the walkmesh, else the floor of the tile it meets
    /// (at the tile's height), nearest the eye. `None` on the sky and off
    /// the area.
    pub fn focus_at(&self, pos: Pos2) -> Option<Vec3> {
        let ray = self.ray(pos)?;
        if let Some(p) = self.ground.as_ref().and_then(|g| g.hit(&ray)) {
            return Some(p);
        }
        let model = self.model.as_ref()?;
        let half = TILE_SIZE / 2.0;
        model
            .tiles
            .iter()
            .filter_map(|t| {
                let p = ray.at_height(t.position.z)?;
                let d = (p - t.position).truncate().abs();
                (d.x <= half && d.y <= half).then_some(p)
            })
            .min_by(|a, b| (*a - ray.origin).length().total_cmp(&(*b - ray.origin).length()))
    }

    /// The ground's height at `p` (on its walkmesh, nearest the level of
    /// the tile `p` is in), else `p`'s own: where the brushes' cursors are
    /// drawn, so that they lie on the ground the pointer picks.
    pub(crate) fn ground_height(&self, p: Vec3) -> f32 {
        let Some(g) = &self.ground else { return p.z };
        let index = self
            .model
            .as_ref()
            .and_then(|m| tile_of(p, m.width, m.height).map(|(x, y)| (y * m.width + x) as usize));
        let near = index.and_then(|i| g.tile_level(i)).unwrap_or(p.z);
        g.height(p.truncate(), near).unwrap_or(near)
    }

    /// A tile-sized square ([`tile_square`]) as it lies on the ground the
    /// pointer picks, on screen; `None` where a corner is out of view.
    pub(crate) fn square_on_screen(&self, x: f32, y: f32, z: f32) -> Option<Vec<Pos2>> {
        let corners = self.on_ground(&tile_square(x, y, z));
        let screen: Vec<Pos2> = corners.iter().filter_map(|p| self.screen_pos(*p)).collect();
        (screen.len() == 4).then_some(screen)
    }

    /// [`tile_outline`](Self::tile_outline), kept while the ground is as
    /// it is.
    pub(crate) fn tile_outline_kept(&self, x: f32, y: f32, z: f32) -> std::sync::Arc<Vec<Vec3>> {
        let key = [x, y, z].map(f32::to_bits);
        let kept = self.outlines.borrow().get(&key).cloned();
        kept.unwrap_or_else(|| {
            let laid = std::sync::Arc::new(self.tile_outline(x, y, z));
            self.outlines_laid.set(self.outlines_laid.get() + 1);
            let mut outlines = self.outlines.borrow_mut();
            // (Squares that follow the pointer, a paste's: not kept for
            // ever.)
            if outlines.len() > 8192 {
                outlines.clear();
            }
            outlines.insert(key, laid.clone());
            laid
        })
    }

    /// How often the animations step, seconds: [`ANIMATION_STEP`], longer
    /// while the GPU takes more than a frame's budget over a picture
    /// ([`crate::gpu_timer::animation_step`]).
    pub fn animation_step(&self) -> f32 {
        crate::gpu_timer::animation_step(ANIMATION_STEP, self.picture_gpu_ms())
    }

    /// How long the GPU takes over the view's pictures, milliseconds,
    /// smoothed; `None` until one is timed, or where the device takes no
    /// timestamps.
    pub fn picture_gpu_ms(&self) -> Option<f32> {
        self.gpu_ms_given.or_else(|| self.gpu_timer.as_ref()?.as_ref()?.smoothed)
    }

    /// How many pictures the GPU has timed (none where it takes no
    /// timestamps).
    pub fn pictures_timed(&self) -> u64 {
        self.gpu_timer.as_ref().and_then(Option::as_ref).map_or(0, |t| t.read)
    }

    /// How many tile outlines were laid along the ground (for tests: not
    /// every frame).
    pub fn outlines_laid(&self) -> u64 {
        self.outlines_laid.get()
    }

    /// A tile-sized square's outline laid along the ground the pointer
    /// picks, in the area: each edge in steps of half a metre, each step on
    /// the ground a little inside the square, so that over a cliff or a
    /// slope the outline follows the tile's own ground rather than cutting
    /// straight across from corner to corner (on a cliff's corner turned
    /// away from the view, a thin strip). A tile whose corners and middle
    /// are level is its four corners (a large selection of flat tiles asks
    /// the ground no more than that).
    pub fn tile_outline(&self, x: f32, y: f32, z: f32) -> Vec<Vec3> {
        const STEPS: usize = 20;
        let corners = tile_square(x, y, z);
        let middle = corners.iter().copied().sum::<Vec3>() / 4.0;
        let on = |p: Vec3| p.truncate().extend(self.ground_height(p.lerp(middle, 0.02)) + 0.05);
        let laid = corners.map(on);
        let level = on(middle).z;
        let steps = if laid.iter().all(|p| (p.z - level).abs() < 0.1) { 1 } else { STEPS };
        let mut out = Vec::with_capacity(4 * steps);
        for k in 0..4 {
            out.push(laid[k]);
            let (a, b) = (corners[k], corners[(k + 1) % 4]);
            out.extend((1..steps).map(|i| on(a.lerp(b, i as f32 / steps as f32))));
        }
        out
    }

    /// A shape's corners laid on the ground ([`ground_height`](Self::ground_height),
    /// a little above it): each corner's height taken a little inside the
    /// shape, so that at a cliff's edge it takes this side's. Some
    /// tilesets build their ground above the tiles' heights, and slopes and
    /// cliffs are not at a corner's.
    pub(crate) fn on_ground(&self, points: &[Vec3]) -> Vec<Vec3> {
        let middle = points.iter().copied().sum::<Vec3>() / points.len().max(1) as f32;
        points
            .iter()
            .map(|p| p.truncate().extend(self.ground_height(p.lerp(middle, 0.02)) + 0.05))
            .collect()
    }

    /// How high above the ground under it an object stands (a placeable
    /// on a table): kept when it is moved, copied and pasted. Creatures
    /// stand on the ground, and so does anything where the view has no
    /// ground yet.
    pub(crate) fn lift_of(&self, o: &mg_area::AreaObject) -> f32 {
        lift_on(self.ground.as_ref(), o)
    }

    /// Where an object moved by `offset` stands: at the same height above
    /// the ground as before (on it, for most; creatures always on it).
    /// One over no floor of its own (at the foot of a building's wall, the
    /// block under its middle) keeps its height until it comes over a
    /// floor up to [`SUNK`] above it, and stands on that: it neither
    /// climbs onto the block nor sinks under the street.
    /// Outlines keep their height.
    /// (`i`: its place in the model's objects.)
    fn moved(&self, i: usize, o: &mg_area::AreaObject, offset: Vec2) -> Vec3 {
        self.moved_by(i, o, offset, false).0
    }

    /// [`AreaView::moved`], with Stick to Ground's rule when `stick`
    /// ([`drag_lift`]): and the height of the floor it stands over, where
    /// there is one.
    fn moved_by(
        &self,
        i: usize,
        o: &mg_area::AreaObject,
        offset: Vec2,
        stick: bool,
    ) -> (Vec3, Option<f32>) {
        let to = o.position.truncate() + offset;
        let ground = self.ground.as_ref().filter(|_| !o.kind.has_outline());
        let Some(g) = ground else { return (to.extend(o.position.z), None) };
        let lift = {
            let mut lifts = self.lifts.borrow_mut();
            if lifts.len() <= i {
                lifts.resize(i + 1, None);
            }
            match lifts[i] {
                Some((of, lift)) if of == (o.kind, o.index) => lift,
                _ => {
                    let lift = lift_over(Some(g), o);
                    lifts[i] = Some(((o.kind, o.index), lift));
                    lift
                }
            }
        };
        let afloat = o.kind == ObjectKind::Placeable;
        // Beyond the tiles there is no floor. Each object keeps its own
        // original Z there, even with Stick to Ground or Onto Objects on.
        let Some(lift) = lift else {
            let floor = match afloat {
                true => g.floor_under_afloat(to, o.position.z, SUNK),
                false => g.floor_under(to, o.position.z, SUNK),
            };
            return (to.extend(floor.unwrap_or(o.position.z)), floor);
        };
        // (The floor is found by the height it stood at: its own lift.)
        let near = o.position.z - lift;
        let ground = g.height(to, near).map(|z| if afloat { g.afloat(to, z) } else { z });
        let lift = drag_lift(o.kind, lift, stick);
        (ground.map_or(to.extend(o.position.z), |z| to.extend(z + lift)), ground)
    }

    /// Where a placeable, door, item or store dragged by `offset` with
    /// Stick to Ground on stands ([`drag_lift`]): on the floor under it,
    /// or as deep in it as it was sunk. With Onto Objects on too, on the
    /// top of the placeable or door under its center up to [`ONTO_REACH`]
    /// above that floor (their models; not the selection's), as Drop onto
    /// Object sets it.
    fn stuck(&self, i: usize, o: &mg_area::AreaObject, offset: Vec2) -> Vec3 {
        let (at, floor) = self.moved_by(i, o, offset, true);
        let (Some(floor), true, Some(model), Some(scene)) =
            (floor, self.onto_objects, self.model.as_ref(), self.scene.as_ref())
        else {
            return at;
        };
        // (Only an object's top: from above the floor, down to it.)
        let ray = Ray { origin: at.truncate().extend(floor + ONTO_REACH), dir: Vec3::NEG_Z };
        let mut surfaces = self.drag_surfaces.borrow_mut();
        let surfaces = surfaces.get_or_insert_with(|| self.surfaces_from_above(model, scene));
        let hit = (surfaces.under(at.truncate()))
            .filter_map(|j| scene.ray_hit(model, j, &ray).flatten())
            .filter(|t| *t >= 0.0 && *t < ONTO_REACH)
            .min_by(f32::total_cmp);
        hit.map_or(at, |t| ray.origin - Vec3::Z * t)
    }

    /// The placeables and doors shown that are not selected, each with
    /// its model's box's extent seen from above, a hair wider (min x, min
    /// y, max x, max y; everywhere for one without a box): what
    /// [`AreaView::stuck`] may set an object on.
    fn surfaces_from_above(&self, model: &AreaModel, scene: &AreaScene) -> Footprints {
        const PAD: f32 = 1e-3;
        let mut chosen = vec![false; model.objects.len()];
        self.selected_indices().for_each(|i| chosen[i] = true);
        let boxes = (0..model.objects.len())
            .filter(|&j| !chosen[j] && self.surface_kind(model, j))
            .map(|j| {
                let Some((min, max)) = scene.model_bounds(model, j) else {
                    return (j, [f32::MIN, f32::MIN, f32::MAX, f32::MAX]);
                };
                let to = model.objects[j].model_transform();
                let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
                for k in 0..8 {
                    let corner = Vec3::new(
                        if k & 1 == 0 { min.x } else { max.x },
                        if k & 2 == 0 { min.y } else { max.y },
                        if k & 4 == 0 { min.z } else { max.z },
                    );
                    let p = to.transform_point3(corner);
                    b = [b[0].min(p.x), b[1].min(p.y), b[2].max(p.x), b[3].max(p.y)];
                }
                (j, [b[0] - PAD, b[1] - PAD, b[2] + PAD, b[3] + PAD])
            })
            .collect();
        Footprints::new(boxes)
    }

    /// Where an object put down with the pointer at `pos` stands (before
    /// its own lift): on the ground there, snapped to the grid; with Onto
    /// Objects on, on the top of the placeable or door the pointer is on
    /// (its model, not its box) where that is up to [`ONTO_REACH`] above
    /// the ground below it, as Drop onto Object sets it. (Higher, a
    /// tree's canopy: on the ground, as off.)
    pub(crate) fn put_down_at(&self, pos: Pos2, kind: ObjectKind) -> Option<Vec3> {
        let ground = self.area_point(pos)?;
        // (A placeable on a lake's drawn water, not on its walkmesh's bed.)
        let ground =
            if kind == ObjectKind::Placeable { self.afloat_at(pos, ground) } else { ground };
        if !self.onto_objects {
            return Some(self.snapped(ground));
        }
        // (No models to stand on yet: the ground.)
        let (Some(ray), Some(model), Some(scene)) =
            (self.ray(pos), self.model.as_ref(), self.scene.as_ref())
        else {
            return Some(self.snapped(ground));
        };
        let along = (ground - ray.origin).length() / ray.dir.length().max(1e-6);
        // The nearest placeable or door the ray meets before the ground,
        // low enough to stand on.
        let on = (self.surface_hit(model, scene, &ray, along, &|_| false))
            .map(|t| ray.origin + ray.dir * t)
            .filter(|p| {
                let below = self.ground.as_ref().and_then(|g| g.height(p.truncate(), p.z));
                below.is_none_or(|z| p.z - z <= ONTO_REACH)
            });
        let Some(p) = on else { return Some(self.snapped(ground)) };
        let xy = match self.snap.0 {
            Some(_) => mg_area::arrange::snap_point(p.truncate(), self.snap.0),
            None => p.truncate(),
        };
        let floor = self.ground.as_ref().and_then(|g| g.height(xy, p.z)).unwrap_or(ground.z);
        let from = xy.extend(floor + ONTO_REACH);
        let z = self.surface_below(from, &|_| false).unwrap_or(floor);
        Some(xy.extend(z))
    }

    /// Where the blueprint about to be placed goes with the pointer at
    /// `pos` (before its own lift): where [`AreaView::put_down_at`] puts
    /// it, moved up or down by Page Up and Page Down's steps.
    pub(crate) fn placed_at(&self, pos: Pos2, kind: ObjectKind) -> Option<Vec3> {
        let at = self.put_down_at(pos, kind)?;
        Some(self.stepped(at, self.ghost_step).0)
    }

    /// `at` moved `steps` flat surfaces up (down, below 0) from its height,
    /// as [`AreaView::surfaces_at`] finds them there: as far as there are
    /// (the last there is where there are fewer), with how many it was.
    fn stepped(&self, at: Vec3, steps: i32) -> (Vec3, i32) {
        if steps == 0 {
            return (at, 0);
        }
        let surfaces = self.surfaces_at(at.truncate(), &|_| false);
        let ways: Vec<f32> = match steps > 0 {
            true => surfaces.into_iter().filter(|s| *s > at.z + ON_SURFACE).collect(),
            false => surfaces.into_iter().rev().filter(|s| *s < at.z - ON_SURFACE).collect(),
        };
        // (Surfaces within ON_SURFACE of each other count once.)
        let mut apart: Vec<f32> = Vec::with_capacity(ways.len());
        for z in ways {
            if apart.last().is_none_or(|l| (z - l).abs() > ON_SURFACE) {
                apart.push(z);
            }
        }
        let n = (steps.unsigned_abs() as usize).min(apart.len());
        match n {
            0 => (at, 0),
            n => (at.truncate().extend(apart[n - 1]), n as i32 * steps.signum()),
        }
    }

    /// Whether object `j` of `model` is one a thing can be set on: a
    /// placeable or door, shown.
    fn surface_kind(&self, model: &AreaModel, j: usize) -> bool {
        let k = model.objects[j].kind;
        matches!(k, ObjectKind::Placeable | ObjectKind::Door) && self.show[k.index()]
    }

    /// How far along `ray` (from 0, before `before`) it first meets the
    /// model of a placeable or door shown (not those `except` names). An
    /// object whose box the ray misses there is passed by without its
    /// meshes being met (with 5,000 placeables, a point each frame took
    /// 1.8 ms, debug).
    fn surface_hit(
        &self,
        model: &AreaModel,
        scene: &AreaScene,
        ray: &Ray,
        before: f32,
        except: &dyn Fn(usize) -> bool,
    ) -> Option<f32> {
        (0..model.objects.len())
            .filter(|&j| {
                !except(j)
                    && self.surface_kind(model, j)
                    && Self::box_met(model, scene, ray, j, before)
            })
            .filter_map(|j| scene.ray_hit(model, j, ray).flatten())
            .filter(|t| *t >= 0.0 && *t < before)
            .min_by(f32::total_cmp)
    }

    /// Whether `ray` meets object `j`'s model box (a hair wider) before
    /// `before`, or the object has no box: an object whose box the ray
    /// misses need not have its meshes met.
    fn box_met(model: &AreaModel, scene: &AreaScene, ray: &Ray, j: usize, before: f32) -> bool {
        // (A hair wider: a face on the box's side is met as without it.)
        const PAD: Vec3 = Vec3::splat(1e-3);
        match scene.model_bounds(model, j) {
            Some((min, max)) => {
                (ray.hits_box(min - PAD, max + PAD, model.objects[j].model_transform()))
                    .is_some_and(|t| t < before)
            }
            None => true,
        }
    }

    /// The height of the first surface straight below `from`: the top of a
    /// placeable or door there (their models; not those `except` names),
    /// else the ground.
    fn surface_below(&self, from: Vec3, except: &dyn Fn(usize) -> bool) -> Option<f32> {
        let (model, scene) = (self.model.as_ref()?, self.scene.as_ref()?);
        let ray = Ray { origin: from, dir: Vec3::NEG_Z };
        let on_object = self.surface_hit(model, scene, &ray, f32::INFINITY, except);
        let on_ground = self.ground.as_ref().and_then(|g| g.hit(&ray)).map(|p| from.z - p.z);
        let t = match (on_object, on_ground) {
            (Some(a), Some(b)) => a.min(b),
            (a, b) => a.or(b)?,
        };
        Some(from.z - t)
    }

    /// The heights of every flat surface straight above or below `at`, from
    /// the lowest: the ground's levels and the tops of the placeables and
    /// doors there (their models' faces that face up within
    /// [`mg_area::walk::FLAT`]; not those `except` names), however high.
    fn surfaces_at(&self, at: Vec2, except: &dyn Fn(usize) -> bool) -> Vec<f32> {
        let mut out = self.ground.as_ref().map(|g| g.flat_heights(at)).unwrap_or_default();
        if let (Some(model), Some(scene)) = (self.model.as_ref(), self.scene.as_ref()) {
            // (From well above anything placed, straight down.)
            let top = model.objects.iter().map(|o| o.position.z).fold(0.0_f32, f32::max) + 100.0;
            let ray = Ray { origin: at.extend(top), dir: Vec3::NEG_Z };
            let meets = |j| Self::box_met(model, scene, &ray, j, f32::INFINITY);
            for j in (0..model.objects.len())
                .filter(|&j| !except(j) && self.surface_kind(model, j) && meets(j))
            {
                let crossings = scene.ray_crossings(model, j, &ray).unwrap_or_default();
                let tops = crossings.into_iter().filter(|(_, n)| n.z >= mg_area::walk::FLAT);
                out.extend(tops.map(|(t, _)| top - t));
            }
        }
        out.sort_by(f32::total_cmp);
        out
    }

    /// A point snapped to the grid, on the ground there.
    pub(crate) fn snapped(&self, at: Vec3) -> Vec3 {
        if self.snap.0.is_none() {
            return at;
        }
        let xy = mg_area::arrange::snap_point(at.truncate(), self.snap.0);
        let z = self.ground.as_ref().and_then(|g| g.height(xy, at.z)).unwrap_or(at.z);
        xy.extend(z)
    }

    /// The selected objects that are shown and not locked, as `model` has
    /// them: at most [`TOOLS_MAX`], the first selected first (a selection of
    /// hundreds would bury the view in rings).
    fn chosen<'a>(&'a self, model: &'a AreaModel) -> impl Iterator<Item = &'a mg_area::AreaObject> {
        self.selection
            .iter()
            .filter_map(|&(k, i)| self.place_in(model, k, i).map(|at| &model.objects[at]))
            .filter(|o| self.show[o.kind.index()] && !o.locked)
            .take(TOOLS_MAX)
    }

    /// The radius of the handles about a selected object at `at` (its
    /// rings; its arrows and scale handle reach out from it by so much),
    /// meters, seen by `camera`: the same share of the view on screen at
    /// any distance (about a tenth of its height, the arrows' heads ending
    /// at a sixth), so that from close by (fruit placed on a table) they
    /// are as small as the object and stay in the view; a view narrower
    /// than it is tall takes that share of its width. (They were half a
    /// meter at the least, which from a meter away ran out of the view.)
    fn handle_radius(&self, camera: &Camera, at: Vec3) -> f32 {
        let size = self.rect.size();
        let narrow = if size.x > 0.0 && size.y > 0.0 { (size.x / size.y).min(1.0) } else { 1.0 };
        ((camera.eye - at).length() * HANDLE_SHARE * narrow).max(HANDLE_LEAST)
    }

    /// Whether a drag in the view is under way (a handle held, a box
    /// drawn, the camera led). For the window's tests.
    #[doc(hidden)]
    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// The radius of the handles of a selected object at `at`, as the
    /// view draws them now: for the tests.
    pub fn handle_radius_at(&self, at: Vec3) -> Option<f32> {
        Some(self.handle_radius(&self.camera()?, at))
    }

    /// Where the selection's handles are on screen, as the view would draw
    /// them now (with Shift held, `shift`; `None` behind the eye): the
    /// turning rings' pieces' ends, or the tilt rings', the arrows' heads
    /// and the scale handles.
    /// For the tests.
    pub fn handle_points(&self, shift: bool) -> Vec<Option<Pos2>> {
        let Some(model) = self.model.as_ref() else { return Vec::new() };
        let mut points: Vec<Vec3> = Vec::new();
        if shift {
            for ring in self.tilt_rings(model) {
                points.extend((0..RING_SEGMENTS).map(|k| ring.segment(k).0));
            }
            for arrow in self.axis_arrows(model) {
                let (neck, tip) = arrow.head();
                points.extend([neck, tip]);
            }
            points.extend(self.scale_handles(model).into_iter().map(|(_, handle)| handle));
        } else {
            for ring in self.turn_rings(model) {
                points.extend((0..RING_SEGMENTS).map(|k| ring.segment(k).0));
            }
        }
        points.into_iter().map(|p| self.screen_pos(p)).collect()
    }

    /// The rings for turning the selection, one around each selected
    /// object that turns (as `model` has it): about the same size on
    /// screen however far the camera is.
    fn turn_rings(&self, model: &AreaModel) -> Vec<TurnRing> {
        let Some(camera) = self.camera().filter(|_| self.turn_ring) else { return Vec::new() };
        self.chosen(model)
            .filter(|o| turns(o.kind))
            .map(|o| {
                let radius = self.handle_radius(&camera, pivot(o));
                TurnRing { of: (o.kind, o.index), pivot: pivot(o), radius, facing: ring_mark(o) }
            })
            .collect()
    }

    /// The box object `i` is selected and clicked by, in its own space:
    /// for the tests.
    pub fn box_of(&self, i: usize) -> Option<(Vec3, Vec3)> {
        Some(self.scene.as_ref()?.bounds(self.model.as_ref()?, i))
    }

    /// Says `notice` as a step refused would (Select Tiles' and a brush's
    /// notice): for the tests of the Status Bar.
    #[doc(hidden)]
    pub fn notice_for_tests(&mut self, notice: &str) {
        self.notice = Some(notice.to_string());
    }

    /// Where the turning rings are and which way each is marked: for the
    /// tests.
    pub fn ring_places(&self) -> Vec<(Vec3, f32)> {
        let Some(model) = self.model.as_ref() else { return Vec::new() };
        self.turn_rings(model).into_iter().map(|r| (r.pivot, r.facing)).collect()
    }

    /// A point on screen where a press and a drag move object `i` (its
    /// place in the model's objects): on it, as picked, and on none of the
    /// selection's handles there without a key held (a turning ring, a
    /// spawn point's arrow or foot); its box's middle first, then about
    /// it. For the tests that drag one: an object's feet are its ring's.
    pub fn move_grip(&self, i: usize) -> Option<Pos2> {
        let (model, scene) = (self.model.as_ref()?, self.scene.as_ref()?);
        let o = model.objects.get(i)?;
        let (min, max) = scene.bounds(model, i);
        let t = o.model_transform();
        let free = |p: Pos2| {
            self.rect.contains(p)
                && self.pick(p) == Some(i)
                && self.ring_at(p).is_none()
                && self.spawn_arrow_at(p).is_none()
                && self.spawn_foot_at(p).is_none()
        };
        const ALONG: [f32; 5] = [0.5, 0.35, 0.65, 0.2, 0.8];
        let points = ALONG.iter().flat_map(|&z| {
            ALONG.iter().flat_map(move |&y| ALONG.iter().map(move |&x| Vec3::new(x, y, z)))
        });
        points
            .filter_map(|f| self.screen_pos(t.transform_point3(min + (max - min) * f)))
            .find(|&p| free(p))
    }

    /// The ring whose line `pos` is on (or within [`RING_REACH`] of).
    /// A selected outline's ring gives way where the nearest object under
    /// `pos` is not an outline (it stands inside or across it, and is
    /// pressed as itself, as [`AreaView::press_target`] has it); over bare
    /// ground and other outlines the ring still wins.
    fn ring_at(&self, pos: Pos2) -> Option<TurnRing> {
        let mut object_in_front = None;
        let mut gives_way = |ring: &TurnRing| {
            ring.of.0.has_outline()
                && *object_in_front.get_or_insert_with(|| {
                    self.pick_all(pos).first().is_some_and(|&i| !self.is_outline(i))
                })
        };
        (self.turn_rings(self.model.as_ref()?).into_iter())
            .find(|ring| self.on_ring(ring, pos) && !gives_way(ring))
    }

    fn on_ring(&self, ring: &TurnRing, pos: Pos2) -> bool {
        // (Nowhere near the square the ring lies in, as it shows on screen:
        // passed over without its segments, each ring of 5,000 selected
        // looked at every frame.)
        let r = ring.radius;
        let corners = [(-r, -r), (r, -r), (r, r), (-r, r)]
            .map(|(x, y)| self.screen_pos(ring.pivot + Vec3::new(x, y, 0.0)));
        if corners.iter().all(Option::is_some) {
            let square = egui::Rect::from_points(&corners.map(Option::unwrap));
            if !square.expand(RING_REACH).contains(pos) {
                return false;
            }
        }
        self.on_line(&|k| ring.segment(k), pos)
    }

    /// The rings for tilting the selection's models, about X (Y Rotation)
    /// and about Y (Z Rotation): around each selected object whose model
    /// tilts (as `model` has it). Each lies across the axis its angle
    /// turns the model on, with the turns outside it applied (X Rotation
    /// about the upright axis, then Y Rotation about X: the game's order,
    /// [`mg_area::VisualTransform::matrix`]).
    fn tilt_rings(&self, model: &AreaModel) -> Vec<TiltRing> {
        let Some(camera) = self.camera().filter(|_| self.turn_ring) else { return Vec::new() };
        self.chosen(model)
            .filter(|o| o.takes_visual_transform())
            .flat_map(|o| {
                let visual = o.visual.unwrap_or_default();
                let r = visual.rotate * (std::f32::consts::PI / 180.0);
                let stands = glam::Quat::from_rotation_z(o.rotation);
                let about_x = stands * glam::Quat::from_rotation_z(r.x);
                let about_y = about_x * glam::Quat::from_rotation_x(r.y);
                let pivot = o.transform().transform_point3(visual.translate);
                let radius = self.handle_radius(&camera, pivot);
                let ring = |axis: usize, n: Vec3| {
                    let u = n.any_orthonormal_vector();
                    TiltRing { axis, of: (o.kind, o.index), pivot, radius, u, v: n.cross(u) }
                };
                [ring(0, about_x * Vec3::X), ring(1, about_y * Vec3::Y)]
            })
            .collect()
    }

    /// The handles for scaling the selection's models: one beside each
    /// selected object whose model scales (as `model` has it), up and to
    /// the camera's right of its feet. Each is the object's place and the
    /// handle's.
    fn scale_handles(&self, model: &AreaModel) -> Vec<(Vec3, Vec3)> {
        self.scale_handles_of(model).into_iter().map(|(_, pivot, handle)| (pivot, handle)).collect()
    }

    /// [`AreaView::scale_handles`], each with its object (kind and index).
    fn scale_handles_of(&self, model: &AreaModel) -> Vec<((ObjectKind, usize), Vec3, Vec3)> {
        let Some(camera) = self.camera().filter(|_| self.turn_ring) else { return Vec::new() };
        let right = (camera.target - camera.eye).cross(Vec3::Z).try_normalize().unwrap_or(Vec3::X);
        let out = (right + Vec3::Z).normalize();
        self.chosen(model)
            .filter(|o| o.takes_visual_transform())
            .map(|o| {
                let radius = self.handle_radius(&camera, o.position);
                ((o.kind, o.index), o.position, o.position + out * radius * 1.25)
            })
            .collect()
    }

    /// The scale handle `pos` is on: its object and its place.
    fn scale_handle_of_at(&self, pos: Pos2) -> Option<((ObjectKind, usize), Vec3)> {
        let handles = self.scale_handles_of(self.model.as_ref()?);
        let near = |h: &&((ObjectKind, usize), Vec3, Vec3)| {
            self.screen_pos(h.2).is_some_and(|at| (at - pos).length() <= SCALE_HANDLE + 3.0)
        };
        handles.iter().find(near).map(|h| (h.0, h.1))
    }

    /// Where the scale handle of the object at `pivot` (its stalk's end
    /// at `handle`) is drawn on screen: while a scale drag is under way it
    /// follows the pointer, the one taken under it and the others' out
    /// along their stalks by as much.
    fn scale_handle_drawn(&self, pivot: Vec3, handle: Vec3, pointer: Option<Pos2>) -> Option<Pos2> {
        let at = self.screen_pos(handle)?;
        let Some(Drag::Scale { pivot: taken, factor, .. }) = self.drag else { return Some(at) };
        if taken == pivot
            && let Some(p) = pointer
        {
            return Some(p);
        }
        let foot = self.screen_pos(pivot)?;
        Some(foot + (at - foot) * factor)
    }

    /// How much a scale drag from `from` to `pos` scales by: the
    /// pointer's distance from the object on screen, against what it was.
    fn scale_factor(&self, pivot: Vec3, from: Pos2, pos: Pos2) -> Option<f32> {
        let middle = self.screen_pos(pivot)?;
        let was = (from - middle).length().max(4.0);
        Some(((pos - middle).length() / was).clamp(0.01, 100.0))
    }

    /// Each selected object's visual transform with the scale drag
    /// applied: scaled by its factor, to a hundredth (with the snapping
    /// grid on, to a twentieth), within what Adjust Location takes.
    fn scaled(&self) -> Vec<(usize, mg_area::VisualTransform)> {
        match (self.drag, &self.wheel_scale) {
            (Some(Drag::Scale { factor, .. }), _) => self.scaled_by(&self.selection, factor),
            // (Ctrl + wheel: the same, of what was selected when it began.)
            (_, Some(wheel)) => self.scaled_by(&wheel.selection, wheel.factor),
            _ => Vec::new(),
        }
    }

    /// The visual transforms of those of `selection` that take one (and
    /// aren't locked), scaled by `factor`.
    fn scaled_by(
        &self,
        selection: &[(ObjectKind, usize)],
        factor: f32,
    ) -> Vec<(usize, mg_area::VisualTransform)> {
        let Some(model) = &self.model else { return Vec::new() };
        let step = if self.snap.0.is_some() { 0.05 } else { 0.01 };
        selection
            .iter()
            .filter_map(|&(k, i)| self.object_at(k, i))
            .filter(|&i| model.objects[i].takes_visual_transform() && !model.objects[i].locked)
            .map(|i| {
                let mut v = model.objects[i].visual.unwrap_or_default();
                let to = ((v.scale.x * factor / step).round() * step).clamp(0.01, 100.0);
                v.scale = Vec3::splat(to);
                (i, v)
            })
            .collect()
    }

    /// The arrows for moving the selection along an axis (as `model` has
    /// it): east and north from each selected object, and up from each
    /// that lifts (not creatures, which stand on the ground, nor
    /// outlines).
    fn axis_arrows(&self, model: &AreaModel) -> Vec<AxisArrow> {
        let Some(camera) = self.camera().filter(|_| self.turn_ring) else { return Vec::new() };
        let mut arrows = Vec::new();
        for o in self.chosen(model) {
            let radius = self.handle_radius(&camera, o.position);
            let axes = if lifts(o.kind) { 0..3 } else { 0..2 };
            let of = (o.kind, o.index);
            arrows.extend(axes.map(|axis| AxisArrow { axis, of, pivot: o.position, radius }));
        }
        arrows
    }

    /// The axis (0 east, 1 north, 2 up) of the selection's arrow whose
    /// head `pos` is on, where the arrows are shown (Shift held).
    pub fn arrow_axis_at(&self, pos: Pos2) -> Option<usize> {
        self.axis_arrow_at(pos).map(|a| a.axis)
    }

    /// The arrow whose head `pos` is on.
    fn axis_arrow_at(&self, pos: Pos2) -> Option<AxisArrow> {
        self.axis_arrows(self.model.as_ref()?).into_iter().find(|arrow| {
            let (a, b) = arrow.head();
            let (Some(a), Some(b)) = (self.screen_pos(a), self.screen_pos(b)) else { return false };
            near_segment(a, b, pos) <= RING_REACH
        })
    }

    /// How far along the line from `pivot` the way `along` goes its point
    /// nearest the pointer's ray is (`None` looking straight down it).
    fn distance_along(&self, pivot: Vec3, along: Vec3, pos: Pos2) -> Option<f32> {
        let ray = self.ray(pos)?;
        let dir = ray.dir.normalize_or_zero();
        let (b, w) = (along.dot(dir), pivot - ray.origin);
        let across = 1.0 - b * b;
        (across > 0.02).then(|| (b * dir.dot(w) - along.dot(w)) / across)
    }

    /// The tilt ring whose line `pos` is on (the nearer the camera sees
    /// more of, when on both).
    fn tilt_ring_at(&self, pos: Pos2) -> Option<TiltRing> {
        let rings = self.tilt_rings(self.model.as_ref()?);
        let ray = self.ray(pos)?;
        rings.into_iter().filter(|r| self.on_line(&|k| r.segment(k), pos)).max_by(|a, b| {
            let facing = |r: &TiltRing| r.u.cross(r.v).dot(ray.dir).abs();
            facing(a).total_cmp(&facing(b))
        })
    }

    /// The angle around a tilt ring of the point under `pos`, in the
    /// ring's plane.
    fn angle_on(&self, ring: &TiltRing, pos: Pos2) -> Option<f32> {
        let ray = self.ray(pos)?;
        let n = ring.u.cross(ring.v);
        let toward = ray.dir.dot(n);
        // (Seen edge-on, the plane has no point under the pointer.)
        if toward.abs() < 0.05 {
            return None;
        }
        let t = (ring.pivot - ray.origin).dot(n) / toward;
        let d = ray.origin + ray.dir * t - ring.pivot;
        (t > 0.0 && d.length() > 1e-3).then(|| d.dot(ring.v).atan2(d.dot(ring.u)))
    }

    /// The spawn point whose arrow's tip is under `pos`, of a selected
    /// encounter: the encounter's place in the model, the point's in its
    /// list, and where the point is.
    fn spawn_arrow_at(&self, pos: Pos2) -> Option<(usize, usize, Vec3)> {
        self.spawn_handles()
            .find(|&(_, _, p, facing)| {
                self.screen_pos(spawn_arrow_tip(p, facing))
                    .is_some_and(|tip| tip.distance(pos) <= RING_REACH)
            })
            .map(|(i, k, p, _)| (i, k, p))
    }

    /// The spawn points that have handles: those of the selected
    /// encounters that are shown and not locked, on an area that is not
    /// read-only, in the model's order. Each with its encounter's place in
    /// the model, its own in the encounter's list, where it is and the
    /// way it faces.
    fn spawn_handles(&self) -> impl Iterator<Item = (usize, usize, Vec3, f32)> + '_ {
        let objects = self.model.iter().flat_map(|m| m.objects.iter().enumerate());
        objects
            .filter(|(i, o)| {
                o.kind == ObjectKind::Encounter
                    && self.selected(*i)
                    && !o.locked
                    && self.read_only.is_none()
                    && self.show[o.kind.index()]
            })
            .flat_map(|(i, o)| {
                o.spawn_points
                    .iter()
                    .enumerate()
                    .map(move |(k, p)| (i, k, *p, o.spawn_facings.get(k).copied().unwrap_or(0.0)))
            })
    }

    /// The spawn point whose post's foot is under `pos`, of a selected
    /// encounter: as [`spawn_arrow_at`](Self::spawn_arrow_at).
    fn spawn_foot_at(&self, pos: Pos2) -> Option<(usize, usize, Vec3)> {
        self.spawn_handles()
            .find(|&(_, _, p, _)| {
                self.screen_pos(p).is_some_and(|foot| foot.distance(pos) <= RING_REACH)
            })
            .map(|(i, k, p, _)| (i, k, p))
    }

    /// The selected triggers and encounters whose outlines can be
    /// reshaped (shown, not locked, the area not read-only): their places
    /// in the model and their objects.
    fn reshaped(&self) -> impl Iterator<Item = (usize, &mg_area::AreaObject)> + '_ {
        let objects = self.model.iter().flat_map(|m| m.objects.iter().enumerate());
        objects.filter(|(i, o)| {
            o.kind.has_outline()
                && o.outline.len() >= 3
                && self.selected(*i)
                && !o.locked
                && self.read_only.is_none()
                && self.show[o.kind.index()]
        })
    }

    /// The corner under `pos` of a selected trigger's or encounter's
    /// outline ([`reshaped`](Self::reshaped)): its object's place in the
    /// model and its own in the outline, the nearest within reach.
    pub(crate) fn corner_at(&self, pos: Pos2) -> Option<(usize, usize)> {
        let corners = self.reshaped().flat_map(|(i, o)| {
            o.outline.iter().enumerate().filter_map(move |(k, p)| {
                let d = self.screen_pos(*p)?.distance(pos);
                (d <= RING_REACH).then_some((d, i, k))
            })
        });
        corners.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, i, k)| (i, k))
    }

    /// The edge under `pos` of a selected trigger's or encounter's
    /// outline, away from its corners (which [`corner_at`](Self::corner_at)
    /// takes): its object's place in the model, the place a corner put on
    /// it takes in the outline (after the edge's first corner), and the
    /// point of the edge nearest the ground under the pointer. Not where
    /// another object is picked at `pos` (a door or waypoint on the edge
    /// is clicked as itself): only on that outline or nothing.
    pub(crate) fn edge_at(&self, pos: Pos2) -> Option<(usize, usize, Vec3)> {
        use mg_module::instances::nearest_on_edge;
        if self.corner_at(pos).is_some() {
            return None;
        }
        let xy = |p: Pos2| [p.x, p.y];
        let edges = self.reshaped().flat_map(|(i, o)| {
            let n = o.outline.len();
            (0..n).filter_map(move |k| {
                let (a, b) = (o.outline[k], o.outline[(k + 1) % n]);
                let (sa, sb) = (self.screen_pos(a)?, self.screen_pos(b)?);
                let t = nearest_on_edge(xy(sa), xy(sb), xy(pos));
                let d = sa.lerp(sb, t).distance(pos);
                (d <= RING_REACH).then_some((d, i, k, t))
            })
        });
        let (_, i, k, t) = edges.min_by(|a, b| a.0.total_cmp(&b.0))?;
        if self.press_target(&self.pick_all(pos)).is_some_and(|p| p != i) {
            return None;
        }
        let o = &self.model.as_ref()?.objects[i];
        let (a, b) = (o.outline[k], o.outline[(k + 1) % o.outline.len()]);
        // (Along the edge on the ground: the screen's measure is not the
        // ground's, seen at a slant.)
        let t = match self.ground_at(pos, a.z) {
            Some(g) => nearest_on_edge([a.x, a.y], [b.x, b.y], [g.x, g.y]),
            None => t,
        };
        Some((i, k + 1, a.lerp(b, t)))
    }

    /// The handle a primary press at `pos` would take, as the press reads
    /// them (`input`) with `modifiers` held: a corner of a selected
    /// outline (without Shift), a spawn point's arrow's tip or
    /// foot (the nearer; with its markers shown, `spawn_markers`), with
    /// Shift a scale handle, an arrow's head or a tilt ring, without it a
    /// turning ring; none with Ctrl (the camera's) or Alt (raising and
    /// turning by the drag); else the start location's marker at `start`
    /// where no object is picked there. The handle lit under the pointer,
    /// named in its chip and given the grab cursor.
    fn handle_under(
        &self,
        pos: Pos2,
        modifiers: egui::Modifiers,
        spawn_markers: bool,
        start: Option<(Vec3, f32)>,
    ) -> Option<Handle> {
        let (shift, alt) = (modifiers.shift, modifiers.alt);
        if modifiers.command || alt {
            return None;
        }
        if !shift && let Some((object, corner)) = self.corner_at(pos) {
            return Some(Handle::Corner(object, corner));
        }
        if !shift && spawn_markers {
            let spawn = self.spawn_arrow_at(pos);
            let foot = self.spawn_foot_at(pos);
            // (Seen from afar the two handles of a point are close: the
            // nearer one is meant, as a press takes it.)
            let nearer = |p: Vec3| self.screen_pos(p).map_or(f32::MAX, |q| q.distance(pos));
            let spawn = spawn.filter(|&(object, point, at)| {
                let facing = (self.model.as_ref())
                    .and_then(|m| m.objects[object].spawn_facings.get(point).copied())
                    .unwrap_or(0.0);
                foot.is_none_or(|f| nearer(spawn_arrow_tip(at, facing)) < nearer(f.2))
            });
            if let Some((object, point, _)) = spawn {
                return Some(Handle::SpawnTip(object, point));
            }
            if let Some((object, point, _)) = foot {
                return Some(Handle::SpawnFoot(object, point));
            }
        }
        if shift {
            if let Some((of, pivot)) = self.scale_handle_of_at(pos) {
                return Some(Handle::Scale(of, pivot));
            }
            if let Some(arrow) = self.axis_arrow_at(pos) {
                return Some(Handle::Arrow(arrow));
            }
            if let Some(ring) = self.tilt_ring_at(pos) {
                return Some(Handle::Tilt(ring));
            }
            return None;
        }
        if let Some(ring) = self.ring_at(pos) {
            return Some(Handle::Ring(ring));
        }
        // (What stands on the marker comes first; asked only where the
        // marker is under the pointer: a pick each frame costs.)
        let turn = start.and_then(|s| self.start_grab(s, pos))?;
        if self.pick(pos).is_some() {
            return None;
        }
        Some(if turn { Handle::StartTip } else { Handle::StartBody })
    }

    /// Whether `pos` is over the view itself: in it, and not over a window
    /// in front of it (a tooltip lets it through). What follows the
    /// pointer (the coordinates, a brush, a see-through copy, an outline
    /// of what is to be pasted) shows only so: the ground under a window
    /// is not where the pointer is. `ui` is the view's own.
    pub(crate) fn is_over(&self, ui: &egui::Ui, pos: Pos2) -> bool {
        let layer = ui.ctx().layer_id_at(pos);
        self.rect.contains(pos)
            && !self.map_rect.is_some_and(|r| r.expand(2.0).contains(pos))
            && !self.corner_rect.is_some_and(|r| r.expand(2.0).contains(pos))
            && !layer.is_some_and(|l| l != ui.layer_id() && l.order != egui::Order::Tooltip)
    }

    /// Where the pointer is over the view ([`AreaView::is_over`]), if it
    /// is.
    pub(crate) fn pointer_over(&self, ui: &egui::Ui) -> Option<Pos2> {
        ui.ctx().pointer_hover_pos().filter(|p| self.is_over(ui, *p))
    }

    fn retain_shown_selection(&mut self) {
        self.selection.retain(|(k, _)| self.show[k.index()]);
        if !self.show_start {
            self.start_selected = false;
            if matches!(self.drag, Some(Drag::Start { .. })) {
                self.drag = None;
            }
        }
    }

    /// Whether the start location's marker is what is selected.
    pub(crate) fn start_is_selected(&self) -> bool {
        self.show_start && self.start_selected && self.selection.is_empty()
    }

    /// How a press at `pos` takes hold of the start location's marker, at
    /// `p` facing `facing`: by the arrow's tip to turn it (true), by the
    /// ring or the arrow's lines to move it.
    fn start_grab(&self, (p, facing): (Vec3, f32), pos: Pos2) -> Option<bool> {
        if !self.show_start {
            return None;
        }
        let m = StartMarker::new(p, facing);
        // (The tip is a handle once the marker is selected.)
        if self.start_is_selected()
            && self.screen_pos(m.tip).is_some_and(|tip| tip.distance(pos) <= RING_REACH)
        {
            return Some(true);
        }
        let near = |a: Vec3, b: Vec3| {
            self.screen_pos(a)
                .zip(self.screen_pos(b))
                .is_some_and(|(a, b)| near_segment(a, b, pos) <= RING_REACH)
        };
        let step = std::f32::consts::TAU / RING_SEGMENTS as f32;
        let ring = |k: usize| m.around(k as f32 * step);
        (near(m.tail, m.tip)
            || near(m.guard.0, m.guard.1)
            || (0..RING_SEGMENTS).any(|k| near(ring(k), ring(k + 1))))
        .then_some(false)
    }

    /// How a press at `pos` leads a tilt ring: the angle taken hold of,
    /// and, for a ring seen too nearly edge-on to follow in its plane, how
    /// the pointer's travel on screen turns it (along the ring's line
    /// there).
    fn tilt_grip(&self, ring: &TiltRing, pos: Pos2) -> Option<(f32, Option<(Pos2, egui::Vec2)>)> {
        let facing = self.ray(pos)?.dir.normalize_or_zero().dot(ring.u.cross(ring.v)).abs();
        if facing >= 0.3
            && let Some(grip) = self.angle_on(ring, pos)
        {
            return Some((grip, None));
        }
        // The ring's point nearest the pointer, and its line there.
        let step = std::f32::consts::TAU / RING_SEGMENTS as f32;
        let (grip, at) = (0..RING_SEGMENTS)
            .map(|k| k as f32 * step)
            .filter_map(|a| Some((a, self.screen_pos(ring.point(a))?)))
            .min_by(|a, b| a.1.distance(pos).total_cmp(&b.1.distance(pos)))?;
        let ahead = self.screen_pos(ring.point(grip + 0.05))?;
        let per_radian = (ahead - at) / 0.05;
        (per_radian.length() > 2.0)
            .then(|| (grip, Some((pos, per_radian / per_radian.length_sq()))))
    }

    /// How a press at `pos` leads an arrow: the distance along it taken
    /// hold of, and, for an arrow pointing too nearly at the camera, how
    /// the pointer's travel on screen moves it (along the arrow there, or
    /// up and down the screen for one seen end on).
    fn slide_grip(&self, arrow: &AxisArrow, pos: Pos2) -> (f32, Option<(Pos2, egui::Vec2)>) {
        let along = arrow.along();
        let toward = self.ray(pos).map_or(1.0, |r| r.dir.normalize_or_zero().dot(along).abs());
        if toward < 0.92
            && let Some(grip) = self.distance_along(arrow.pivot, along, pos)
        {
            return (grip, None);
        }
        let per_meter = self
            .screen_pos(arrow.pivot)
            .zip(self.screen_pos(arrow.pivot + along))
            .map(|(a, b)| b - a)
            .filter(|v| v.length() > 8.0);
        let per_point = match per_meter {
            Some(v) => v / v.length_sq(),
            // End on: up the screen is along it, as Alt + drag raises.
            None => egui::vec2(0.0, -self.orbit.map_or(0.02, |o| o.distance * 0.002)),
        };
        (0.0, Some((pos, per_point)))
    }

    /// Each selected object's visual transform with the tilt drag applied.
    fn tilted(&self) -> Vec<(usize, mg_area::VisualTransform)> {
        let (Some(model), Some(Drag::Tilt { ring, angle, .. })) = (&self.model, self.drag) else {
            return Vec::new();
        };
        let tilts: Vec<usize> = self
            .selected_indices()
            .filter(|&i| model.objects[i].takes_visual_transform() && !model.objects[i].locked)
            .collect();
        // Snapping turns the first to the angle; the others by as much.
        let mut by = angle.to_degrees();
        if let (Some(&first), Some(_)) = (tilts.first(), self.snap.1) {
            let was = model.objects[first].visual.unwrap_or_default().rotate[ring.field()];
            let to = mg_area::arrange::snap_rotation((was + by).to_radians(), self.snap.1);
            by = to.to_degrees() - was;
        }
        tilts
            .into_iter()
            .map(|i| {
                let mut v = model.objects[i].visual.unwrap_or_default();
                // Within half a turn either way, to a hundredth of a degree.
                let to = (v.rotate[ring.field()] + by + 180.0).rem_euclid(360.0) - 180.0;
                v.rotate[ring.field()] = (to * 100.0).round() / 100.0;
                (i, v)
            })
            .collect()
    }

    /// Whether `pos` is on the line of the pieces `segment` gives (or
    /// within [`RING_REACH`] of it).
    fn on_line(&self, segment: &dyn Fn(usize) -> (Vec3, Vec3), pos: Pos2) -> bool {
        (0..RING_SEGMENTS).any(|k| {
            let (a, b) = segment(k);
            let (Some(a), Some(b)) = (self.screen_pos(a), self.screen_pos(b)) else { return false };
            near_segment(a, b, pos) <= RING_REACH
        })
    }

    /// The angle around `pivot` of the point under `pos` (on the level
    /// plane through it).
    fn angle_about(&self, pivot: Vec3, pos: Pos2) -> Option<f32> {
        let d = self.ray(pos)?.at_height(pivot.z)? - pivot;
        (d.truncate().length() > 1e-3).then(|| d.y.atan2(d.x))
    }

    /// Whether a Ctrl + wheel scaling is under way (not yet a command).
    pub fn wheel_scaling(&self) -> bool {
        self.wheel_scale.is_some()
    }

    /// The middle of the selection to turn it about as one (Together, with
    /// more than one object selected): the middle of the box around where
    /// they stand.
    fn middle(&self, model: &AreaModel) -> Option<Vec2> {
        if !self.turn_together || self.selection.len() < 2 {
            return None;
        }
        let at: Vec<Vec2> =
            self.selected_indices().map(|i| model.objects[i].position.truncate()).collect();
        if at.len() < 2 {
            return None;
        }
        let low = at.iter().copied().reduce(Vec2::min)?;
        let high = at.iter().copied().reduce(Vec2::max)?;
        Some((low + high) / 2.0)
    }

    /// `position` led round `middle` by `angle` (where it is, with none).
    fn turned_about(middle: Option<Vec2>, position: Vec3, angle: f32) -> Vec3 {
        match middle {
            Some(m) => {
                let to = m + Vec2::from_angle(angle).rotate(position.truncate() - m);
                to.extend(position.z)
            }
            None => position,
        }
    }

    /// The door hook a door dragged by `offset` goes onto: the selection
    /// one door, a hook within [`DOOR_REACH`] of where the drag leads it,
    /// Alt not held. With the door's place in the model's objects.
    fn door_drag_hook(
        &self,
        model: &AreaModel,
        offset: Vec2,
    ) -> Option<(usize, mg_area::DoorHook)> {
        if self.hooks_off {
            return None;
        }
        let mut chosen = self.selected_indices();
        let (Some(i), None) = (chosen.next(), chosen.next()) else { return None };
        let o = &model.objects[i];
        if o.kind != ObjectKind::Door {
            return None;
        }
        let to = o.position.truncate() + offset;
        let near = model.hook_near(to.extend(o.position.z), DOOR_REACH).copied();
        self.picked_hook(model, near).map(|h| (i, h))
    }

    /// The hook a door goes on where `nearest` is the hook nearest to it:
    /// the one Page Up or Page Down chose among the hooks stacked with it
    /// ([`AreaView::hook_pick`]), else `nearest`. A choice of another stack
    /// (or of none) is let go: the pointer moved away from it.
    fn picked_hook(
        &self,
        model: &AreaModel,
        nearest: Option<mg_area::DoorHook>,
    ) -> Option<mg_area::DoorHook> {
        let picked = self
            .hook_pick
            .get()
            .filter(|p| nearest.is_some_and(|n| model.hook_stack(&n).into_iter().any(|h| h == p)));
        self.hook_pick.set(picked);
        picked.or(nearest)
    }

    /// The door hook a door dragged now, the blueprint about to be placed,
    /// or the first door of a paste would go on: for Page Up and Page Down
    /// among stacked hooks.
    fn door_hook_now(&self) -> Option<mg_area::DoorHook> {
        if self.pasting {
            return self.paste_hook.get();
        }
        if let Some(DoorAt::Hook(h)) = self.ghost_door {
            return Some(h);
        }
        let model = self.model.as_ref()?;
        let Some(Drag::Move { offset, .. }) = self.drag else { return None };
        self.door_drag_hook(model, offset).map(|(_, h)| h)
    }

    /// The door hook the door about to be placed (or a paste's first door)
    /// goes on, the bright one, if it goes on one: for the tests.
    pub fn ghost_hook(&self) -> Option<mg_area::DoorHook> {
        if self.pasting {
            return self.paste_hook.get();
        }
        match self.ghost_door {
            Some(DoorAt::Hook(h)) => Some(h),
            _ => None,
        }
    }

    /// Page Up (`up`) or Page Down while a door goes on a hook with others
    /// stacked above or below it: the next one up or down taken
    /// ([`AreaView::hook_pick`]). False where there is none that way (the
    /// keys then do what they do otherwise).
    pub(crate) fn step_hook(&mut self, up: bool) -> bool {
        let (Some(now), Some(model)) = (self.door_hook_now(), self.model.as_ref()) else {
            return false;
        };
        let stack = model.hook_stack(&now);
        let next = if up {
            stack.iter().find(|h| h.position.z > now.position.z + 0.1)
        } else {
            stack.iter().rev().find(|h| h.position.z < now.position.z - 0.1)
        };
        let Some(&&next) = next else { return false };
        self.hook_pick.set(Some(next));
        true
    }

    /// Whether the door hook a door goes on now (the blueprint about to be
    /// placed, or a door dragged) has others above or below it, which Page
    /// Up and Page Down choose ([`AreaView::step_hook`]): for the Status Bar.
    pub fn hooks_stacked(&self) -> bool {
        let (Some(now), Some(model)) = (self.door_hook_now(), self.model.as_ref()) else {
            return false;
        };
        model.hook_stack(&now).iter().any(|h| (h.position.z - now.position.z).abs() > 0.1)
    }

    /// Whether a door dragged now goes onto a hook (`Some(true)`) or
    /// freely (`Some(false)`, Alt held where one is in reach too): for the
    /// Status Bar and the tests. `None` while no lone door is moved.
    pub fn door_drag_hooked(&self) -> Option<bool> {
        let model = self.model.as_ref()?;
        let Some(Drag::Move { offset, .. }) = self.drag else { return None };
        let mut chosen = self.selected_indices();
        let (Some(i), None) = (chosen.next(), chosen.next()) else { return None };
        (model.objects[i].kind == ObjectKind::Door)
            .then(|| self.door_drag_hook(model, offset).is_some())
    }

    /// Where each selected object stands and turns with the drag applied
    /// (and Q and E's turning under way): its place in the model's
    /// objects, position and turn.
    pub fn dragged(&self) -> Vec<(usize, Vec3, f32)> {
        let Some(model) = &self.model else { return Vec::new() };
        let moves = |d: &Drag| {
            !matches!(
                d,
                Drag::Box { .. }
                    | Drag::Tilt { .. }
                    | Drag::Scale { .. }
                    | Drag::FaceSpawn { .. }
                    | Drag::MoveSpawn { .. }
                    | Drag::MoveCorner { .. }
                    | Drag::Start { .. }
            )
        };
        // (No drag: Q and E's turning under way, if any.)
        let Some(mut drag) = self.drag.filter(moves) else {
            // (And nothing stands at a height kept for a drag.)
            if !self.lifts.borrow().is_empty() {
                self.lifts.borrow_mut().clear();
            }
            if self.drag_surfaces.borrow().is_some() {
                self.drag_surfaces.borrow_mut().take();
            }
            return self.key_turned();
        };
        if let Drag::Spin { angle, .. } = drag {
            drag = Drag::Turn { angle };
        }
        // An arrow's drag: along its axis alone.
        let mut locked = None;
        if let Drag::Slide { axis, pivot, by, .. } = drag {
            drag = if axis == 2 {
                Drag::Lift { by }
            } else {
                locked = Some(axis);
                Drag::Move { from: pivot, offset: Vec3::AXES[axis].truncate() * by, outside: false }
            };
        }
        // Snapping moves and turns the first selected object to the grid or
        // angle; the others keep their places and turns relative to it.
        let first = self.selection.first().and_then(|&(k, i)| self.object_at(k, i));
        if let Some(o) = first.map(|i| &model.objects[i]) {
            use mg_area::arrange::{snap_point, snap_rotation};
            match &mut drag {
                Drag::Move { offset, .. } if self.snap.0.is_some() => {
                    let to = snap_point(o.position.truncate() + *offset, self.snap.0);
                    *offset = to - o.position.truncate();
                    if let Some(axis) = locked {
                        offset[1 - axis] = 0.0;
                    }
                }
                Drag::Turn { angle } if self.snap.1.is_some() => {
                    *angle = snap_rotation(o.rotation + *angle, self.snap.1) - o.rotation;
                }
                _ => {}
            }
        }
        // (Only a turn goes about it: a move of 5,000 found where they all
        // were for nothing, a fifth of its cost.)
        let middle = match drag {
            Drag::Turn { .. } => self.middle(model),
            _ => None,
        };
        // (An outline on its own turns about its middle, not its position.)
        let own = |o: &mg_area::AreaObject| o.kind.has_outline().then(|| pivot(o).truncate());
        // Q and E pressed while it is dragged: their turning with it, as
        // it would turn where it stands, carried along (a turn's drag
        // turns it already). Seen as it goes, and part of the drag's
        // command: an owner's report, it waited until the keys rested.
        let turning: std::collections::HashMap<usize, (Vec3, f32)> = match drag {
            Drag::Turn { .. } | Drag::Spin { .. } => Default::default(),
            _ => self.key_turned().into_iter().map(|(i, p, r)| (i, (p, r))).collect(),
        };
        let with_turn = |(i, p, r): (usize, Vec3, f32)| match turning.get(&i) {
            Some(&(tp, tr)) => (i, p + (tp - model.objects[i].position), tr),
            None => (i, p, r),
        };
        // A door dragged alone onto a hook in reach: on it, facing as it
        // does (Alt keeps it free).
        let hooked = match drag {
            Drag::Move { offset, .. } if locked.is_none() => self.door_drag_hook(model, offset),
            _ => None,
        };
        if let Some((i, h)) = hooked {
            return vec![(i, h.position, h.bearing)];
        }
        self.selected_indices()
            .map(|i| {
                let o = &model.objects[i];
                match drag {
                    // (An X or Y arrow keeps the height: a builder's
                    // report, it followed the ground, which put a raised
                    // placeable back on the walkmesh.)
                    Drag::Move { offset, .. } if locked.is_some() => {
                        (i, (o.position.truncate() + offset).extend(o.position.z), o.rotation)
                    }
                    Drag::Move { offset, .. } if self.stick_to_ground && sticks(o.kind) => {
                        (i, self.stuck(i, o, offset), o.rotation)
                    }
                    Drag::Move { offset, .. } => (i, self.moved(i, o, offset), o.rotation),
                    Drag::Turn { angle } | Drag::Spin { angle, .. } => (
                        i,
                        Self::turned_about(middle.or(own(o)), o.position, angle),
                        if turns(o.kind) { o.rotation + angle } else { o.rotation },
                    ),
                    Drag::Lift { by } | Drag::Slide { by, .. } => {
                        let by = if lifts(o.kind) { by } else { 0.0 };
                        (i, o.position + Vec3::Z * by, o.rotation)
                    }
                    Drag::Box { .. }
                    | Drag::Tilt { .. }
                    | Drag::Scale { .. }
                    | Drag::FaceSpawn { .. }
                    | Drag::MoveSpawn { .. }
                    | Drag::MoveCorner { .. }
                    | Drag::Start { .. } => (i, o.position, o.rotation),
                }
            })
            .map(with_turn)
            .collect()
    }
}

/// The start location's marker: a ring on the ground and an arrow the way
/// the player faces, with a cross-guard.
struct StartMarker {
    middle: Vec3,
    tail: Vec3,
    tip: Vec3,
    ahead: Vec3,
    side: Vec3,
    guard: (Vec3, Vec3),
}

impl StartMarker {
    /// The arrow's barbs and half its cross-guard, meters.
    const BARB: f32 = START_RING * 0.35;

    fn new(p: Vec3, facing: f32) -> Self {
        let middle = p + Vec3::Z * 0.05;
        let ahead = Vec3::new(facing.cos(), facing.sin(), 0.0);
        let side = Vec3::new(-ahead.y, ahead.x, 0.0);
        Self {
            middle,
            tail: middle - ahead * START_RING * 0.75,
            tip: middle + ahead * START_RING * 0.75,
            ahead,
            side,
            guard: (middle - side * Self::BARB, middle + side * Self::BARB),
        }
    }

    /// The ring's point at angle `a`.
    fn around(&self, a: f32) -> Vec3 {
        self.middle + Vec3::new(a.cos(), a.sin(), 0.0) * START_RING
    }
}

/// The tip of a spawn point's arrow (a meter along its facing, a little
/// above the ground).
fn spawn_arrow_tip(point: Vec3, facing: f32) -> Vec3 {
    point + Vec3::Z * 0.1 + Vec3::new(facing.cos(), facing.sin(), 0.0)
}

/// Whether objects of `kind` are raised and lowered: not creatures, which
/// stand on the ground, nor outlines.
fn lifts(kind: ObjectKind) -> bool {
    kind != ObjectKind::Creature && !kind.has_outline()
}

/// Whether Stick to Ground sets objects of `kind` on the floor in a drag:
/// placeables, doors, items and stores. Not waypoints and sounds, which
/// keep their height (a sound's is its own), nor creatures (on the floor
/// already) and outlines.
fn sticks(kind: ObjectKind) -> bool {
    use ObjectKind as K;
    matches!(kind, K::Placeable | K::Door | K::Item | K::Store)
}

/// The height above the floor under it that an object of `kind`, `lift`
/// above it ([`lift_over`]), is moved at by a drag: its own, or with
/// Stick to Ground on (`stick`, a builder's request of 12 December
/// 2026), for a kind it [`sticks`], none: on the floor. One sunk into it
/// stays as deep (the owner's ruling).
fn drag_lift(kind: ObjectKind, lift: f32, stick: bool) -> f32 {
    if stick && sticks(kind) { lift.min(0.0) } else { lift }
}

/// The surfaces a drag with Stick to Ground and Onto Objects may set what
/// it moves on ([`AreaView::surfaces_from_above`]), by where they are seen
/// from above: each one's place in the model and its box's extent (min x,
/// min y, max x, max y), listed in each square of a grid that it reaches
/// into. An object looks only at those of its own square (each of 2,500
/// dragged over 2,500 at all of them was 2.6 ms a frame, release).
#[derive(Debug, Default)]
struct Footprints {
    boxes: Vec<(usize, [f32; 4])>,
    /// The boxes (by place in `boxes`) that reach into each square.
    squares: std::collections::HashMap<(i32, i32), Vec<u32>>,
    /// Those over more squares than [`Footprints::MOST`] a side, or with no
    /// box: looked at everywhere.
    everywhere: Vec<u32>,
}

impl Footprints {
    /// A square's side, meters: about a placeable's.
    const SQUARE: f32 = 2.0;
    /// The most squares a side a box is listed in.
    const MOST: f32 = 32.0;

    fn square(p: f32) -> i32 {
        (p / Self::SQUARE).floor() as i32
    }

    fn new(boxes: Vec<(usize, [f32; 4])>) -> Footprints {
        let mut out = Footprints::default();
        for (k, (_, b)) in boxes.iter().enumerate() {
            let k = k as u32;
            let wide = (b[2] - b[0]).max(b[3] - b[1]) / Self::SQUARE;
            if !wide.is_finite() || wide > Self::MOST {
                out.everywhere.push(k);
                continue;
            }
            for x in Self::square(b[0])..=Self::square(b[2]) {
                for y in Self::square(b[1])..=Self::square(b[3]) {
                    out.squares.entry((x, y)).or_default().push(k);
                }
            }
        }
        out.boxes = boxes;
        out
    }

    /// The places in the model of those whose boxes `xy` is over.
    fn under(&self, xy: Vec2) -> impl Iterator<Item = usize> + '_ {
        let square = (Self::square(xy.x), Self::square(xy.y));
        let listed = self.squares.get(&square).into_iter().flatten();
        (listed.chain(&self.everywhere))
            .map(|&k| self.boxes[k as usize])
            .filter(move |(_, b)| xy.x >= b[0] && xy.y >= b[1] && xy.x <= b[2] && xy.y <= b[3])
            .map(|(j, _)| j)
    }
}

/// How far `pos` is from the piece from `a` to `b`.
fn near_segment(a: Pos2, b: Pos2, pos: Pos2) -> f32 {
    let (ab, ap) = (b - a, pos - a);
    let t = if ab.length_sq() > 0.0 { (ap.dot(ab) / ab.length_sq()).clamp(0.0, 1.0) } else { 0.0 };
    (a + ab * t).distance(pos)
}

/// An area's first reading, on a thread of its own: its tileset, its
/// model, the tiles' walkmeshes and its scene (models read and uploaded).
/// A large area's took a fifth of a second and more, the window held.
#[derive(Debug)]
struct Reading {
    /// What the thread hands back.
    read: std::sync::mpsc::Receiver<Read>,
    /// Read again (Reload Resources): the area shown before is let go of
    /// as a new one is (its tile tools' hold on the ground).
    again: bool,
}

/// What a [`Reading`] read.
#[derive(Debug)]
struct Read {
    tileset: (ResRef, Result<Tileset, String>),
    /// The tileset's tile index and rules, for painting.
    terrain: Option<crate::terrain_mode::Tools>,
    model: AreaModel,
    ground: Ground,
    scene: AreaScene,
}

/// Reads the area again when the workspace changed. The first time, with
/// the window kept going ([`Moonglow::background_jobs`]: the desktop
/// app), on a thread of its own: the view shows it once it is read, its
/// models as their textures are ([`mg_render::Renderer::textures_apart`]).
/// Draws the objects a color is being picked for with it
/// ([`Moonglow::var_preview`]: the Variables page's swatch, the Tint
/// section's), each read again from its struct with those variables, as
/// an edit of them reads it; and those no longer picked for as they are.
/// No command is made: the window makes one as its picker closes.
fn preview_variables(app: &mut Moonglow, view: &mut AreaView) {
    let git_key = view.git();
    let wanted: Vec<(mg_edit::GffPath, Vec<mg_gff::Struct>)> = (app.var_preview.iter())
        .filter(|(k, _, _)| *k == git_key)
        .map(|(_, p, l)| (p.clone(), l.clone()))
        .collect();
    let (Some(ws), Some(game)) = (app.ws.as_mut(), app.game.clone()) else { return };
    let revision = Some(ws.revision());
    let (was, at) = &view.var_previewed;
    if *was == wanted && (wanted.is_empty() || *at == revision) {
        return;
    }
    let (Some(model), Ok(git)) = (view.model.as_mut(), ws.doc(&git_key)) else { return };
    let mut paths: Vec<&mg_edit::GffPath> = was.iter().map(|(p, _)| p).collect();
    paths.extend(wanted.iter().map(|(p, _)| p).filter(|p| !was.iter().any(|(w, _)| w == *p)));
    let mut read = Vec::new();
    for path in paths {
        let [mg_edit::Step::Item(list, index)] = path.0.as_slice() else { continue };
        let (Some(kind), Some(s)) = (ObjectKind::from_list(list.as_str()), path.get(&git.root))
        else {
            continue;
        };
        let mut s = s.clone();
        if let Some((_, vars)) = wanted.iter().find(|(p, _)| p == path) {
            s.set("VarTable", mg_gff::Value::List(vars.clone()));
        }
        read.push(model.read_object(&game, kind, *index, &s));
    }
    view.posed = None;
    if let (Some(scene), Some(vp)) = (&mut view.scene, &app.viewport) {
        scene.update_objects(&vp.gpu, &game, model, &read);
        view.materials.reread(&read);
    }
    view.drawn = None;
    // (Their models changed with no edit: the overlays kept are made
    // again, and the picture drawn with their boxes.)
    view.overlay_generation += 1;
    view.model_gen += 1;
    view.var_previewed = (wanted, revision);
}

fn refresh(app: &mut Moonglow, view: &mut AreaView, ctx: &egui::Context) {
    // (The first reading going on: taken once done.)
    if let Some(reading) = &view.reading {
        match reading.read.try_recv() {
            Ok(read) => {
                let again = reading.again;
                view.reading = None;
                let Some(game) = app.game.clone() else { return };
                view.terrain = read.terrain;
                view.tileset = Some(read.tileset);
                view.ground = Some(read.ground);
                view.scene = Some(read.scene);
                view.materials = Default::default();
                show(app, view, &game, read.model, again, again);
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                view.reading = None;
                view.error = Some(format!("Area {} could not be read", view.area));
            }
        }
        return;
    }
    let (Some(ws), Some(game)) = (app.ws.as_mut(), app.game.clone()) else { return };
    if view.revision == Some(ws.revision()) {
        return;
    }
    let was = view.revision;
    view.revision = Some(ws.revision());
    // (Read anew: so is its picture drawn.)
    view.drawn = None;
    let area = view.area;
    let started = std::time::Instant::now();
    let step = |what: &str| {
        crate::trace::note(format!("area {area}: {what} ({:.0?} in)", started.elapsed()));
    };
    step(&format!("reading at revision {}", ws.revision()));
    // What the edits since touched (the workspace says): of its objects
    // alone, those read again, the rest kept; nothing of the area (another
    // resource edited), nothing. Read whole, an area of a thousand objects
    // took 4 to 15 ms at every edit (`frame_perf`'s `refresh_parts`),
    // noticed in busy areas.
    if view.scene.is_some()
        && view.model.is_some()
        && let Some(touched) = was.and_then(|r| ws.touched_since(r))
        && let Some(changed) =
            AreaModel::touched_objects(&touched, &ResKey::new(view.area, ResType::ARE), &view.git())
    {
        if changed.is_empty() {
            step("nothing of it changed");
            return;
        }
        let mut model = view.model.take().expect("checked above");
        // (Moved, turned, tagged or locked alone: their looks kept, and
        // their scene's models with them.)
        let objects = |placed: bool| -> Vec<(ObjectKind, usize)> {
            changed.iter().filter(|(_, only)| *only == placed).map(|(o, _)| *o).collect()
        };
        let (placed, read) = (objects(true), objects(false));
        let at = match ws.doc(&view.git()) {
            Ok(git) => {
                model.place_objects(&git.root, &placed);
                model.read_objects(&game, &git.root, &read)
            }
            Err(e) => {
                step(&format!("its GIT can't be read: {e}"));
                view.model = Some(model);
                view.error = Some(e.to_string());
                return;
            }
        };
        step(&format!("{} of its objects read again", changed.len()));
        view.read_since.extend(changed.iter().map(|(o, _)| *o));
        // (The ground, the tiles' alone, is kept as it is.)
        if let (Some(s), Some(vp)) = (&mut view.scene, &app.viewport) {
            s.update_objects(&vp.gpu, &game, &model, &at);
            view.materials.reread(&at);
        }
        show(app, view, &game, model, false, false);
        return;
    }
    let are_key = ResKey::new(view.area, ResType::ARE);
    // (Its tiles laid out anew since, not painted where they are.)
    let rewrites = ws.rewrites(&are_key);
    let rewritten = view.rewrites.is_some_and(|r| r != rewrites);
    view.rewrites = Some(rewrites);
    let (tileset_ref, same_are) = match ws.doc(&are_key) {
        Ok(are) => (
            are.root.resref("Tileset").unwrap_or(ResRef::EMPTY),
            view.scene.is_some()
                && view.model.is_some()
                && view.read_from.as_ref().is_some_and(|(was_are, _)| was_are == are),
        ),
        Err(e) => {
            step(&format!("its ARE can't be read: {e}"));
            view.error = Some(e.to_string());
            return;
        }
    };
    let git_ok = ws.doc(&view.git()).is_ok();
    step(&format!("tileset {tileset_ref}, GIT {}", if git_ok { "read" } else { "none" }));
    // Only some of its objects changed (an object moved, turned, edited
    // in its Properties; or nothing of the area at all, another resource
    // edited): those read again, the rest kept. Read whole, an area of a
    // thousand objects took 4 to 15 ms at every edit (`frame_perf`'s
    // `refresh_parts`), noticed in busy areas.
    if same_are {
        // (As `Gff::new` makes a GIT's root, what the area was read from
        // without one: else every edit read it whole.)
        let empty_git_root = mg_gff::Struct::new(mg_gff::ROOT_STRUCT_ID);
        let changed = {
            let git_root = ws.doc(&view.git()).map_or(&empty_git_root, |g| &g.root);
            view.read_from
                .as_ref()
                .and_then(|(_, was_git)| AreaModel::changed_objects(&was_git.root, git_root))
        };
        if let Some(mut changed) = changed {
            // (And those the model has as an edit since left them, which may
            // be set back by now: an object moved, the move undone while
            // another tab was in front, the module saved.)
            let since = std::mem::take(&mut view.read_since);
            let known: std::collections::HashSet<_> = changed.iter().copied().collect();
            changed.extend(since.into_iter().filter(|o| !known.contains(o)));
            changed.sort();
            let mut model = view.model.take().expect("checked above");
            if changed.is_empty() {
                step("nothing of it changed");
                view.model = Some(model);
                return;
            }
            let git = ws.doc(&view.git()).cloned().unwrap_or_else(|_| Gff::new(*b"GIT "));
            let at = model.read_objects(&game, &git.root, &changed);
            step(&format!("{} of its objects read again", changed.len()));
            // (The ground, the tiles' alone, is kept as it is.)
            if let (Some(s), Some(vp)) = (&mut view.scene, &app.viewport) {
                s.update_objects(&vp.gpu, &game, &model, &at);
                view.materials.reread(&at);
            }
            if let Some((_, was_git)) = &mut view.read_from {
                *was_git = git;
            }
            show(app, view, &game, model, false, false);
            return;
        }
    }
    let are = ws.doc(&are_key).expect("checked above").clone();
    // An area without a GIT has no objects yet.
    let git = ws.doc(&view.git()).cloned().unwrap_or_else(|_| Gff::new(*b"GIT "));
    // The first reading, and a reading again of its models and textures
    // (Reload Resources), where the window is kept going: on a thread.
    // (An edit reads the area here: what it changed is shown at once, its
    // models mostly read already.)
    if app.background_jobs
        && view.scene.is_none()
        && let Some(vp) = &app.viewport
    {
        let again = view.model.is_some();
        let (tx, rx) = std::sync::mpsc::channel();
        let (gpu, game, ctx) = (vp.gpu.clone(), game.clone(), ctx.clone());
        // (Kept here too, to read here if no thread can be had.)
        let (are, git) = (are.clone(), git.clone());
        // (What the thread reads it from.)
        view.read_from = Some((are.clone(), git.clone()));
        view.read_since.clear();
        view.whole_reads += 1;
        let work = move || {
            let set = mg_area::tileset(&game, tileset_ref).map_err(|e| e.to_string());
            let terrain = set.as_ref().ok().map(|t| {
                crate::terrain_mode::Tools::new(tileset_ref, std::sync::Arc::new(t.clone()))
            });
            let model = AreaModel::read(&game, &are.root, &git.root, set.as_ref().ok());
            let ground = Ground::new(&game, &model);
            // (A model that fails is left out, as on the window's thread:
            // `mg_render::guard`.)
            let scene = AreaScene::new(&gpu, &game, &model);
            let _ = tx.send(Read { tileset: (tileset_ref, set), terrain, model, ground, scene });
            ctx.request_repaint();
        };
        match std::thread::Builder::new().name(format!("moonglow area {area}")).spawn(work) {
            Ok(_) => {
                step("reading on a thread of its own");
                view.reading = Some(Reading { read: rx, again });
                return;
            }
            Err(e) => step(&format!("no thread to read it on ({e}): read here")),
        }
    }
    // (Another than the one read before; none read yet, or read again
    // after Reload Resources, is not.)
    let other_tileset = view.tileset.as_ref().is_some_and(|(r, _)| *r != tileset_ref);
    if view.tileset.as_ref().is_none_or(|(r, _)| *r != tileset_ref) {
        let set = mg_area::tileset(&game, tileset_ref).map_err(|e| e.to_string());
        if let Err(e) = &set {
            step(&format!("the tileset can't be read: {e}"));
        }
        view.terrain = set
            .as_ref()
            .ok()
            .map(|t| crate::terrain_mode::Tools::new(tileset_ref, std::sync::Arc::new(t.clone())));
        view.tileset = Some((tileset_ref, set));
    }
    let tileset = view.tileset.as_ref().and_then(|(_, t)| t.as_ref().ok());
    let model = AreaModel::read(&game, &are.root, &git.root, tileset);
    view.read_from = Some((are, git));
    view.read_since.clear();
    view.whole_reads += 1;
    step(&format!(
        "model read: {} by {} tiles, {} objects, tileset {}",
        model.width,
        model.height,
        model.objects.len(),
        if tileset.is_some() { "read" } else { "missing" }
    ));
    match &mut view.ground {
        Some(g) => g.update(&game, &model),
        None => view.ground = Some(Ground::new(&game, &model)),
    }
    step("ground (walkmeshes) made");
    // (Read again after Reload Resources.)
    if view.scene.is_none() && view.model.is_some() {
        crate::swaps::drop_all(app, view);
    }
    if let Some(vp) = &app.viewport {
        match &mut view.scene {
            Some(s) => s.update(&vp.gpu, &game, &model),
            None => view.scene = Some(AreaScene::new(&vp.gpu, &game, &model)),
        }
        view.materials = Default::default();
        step("scene (models and textures) made");
    } else {
        step("no 3D viewport: no scene");
    }
    show(app, view, &game, model, rewritten, other_tileset);
}

/// Makes `model`, read with its ground and scene, the one the view shows:
/// what it lacks told, the selection and the tile tools following it.
/// (`rewritten`: its tiles were laid out anew; `other_tileset`: of
/// another tileset than before.)
fn show(
    app: &mut Moonglow,
    view: &mut AreaView,
    game: &mg_rules::GameData,
    model: AreaModel,
    rewritten: bool,
    other_tileset: bool,
) {
    view.object_faces = None;
    view.overlay_generation += 1;
    if view.orbit.is_none() {
        view.orbit = Some(Orbit::overview_over(&model, view.ground.as_ref()));
        view.night = model.lighting.night_by_default();
    }
    // What couldn't be read or found is named in the log, once (the
    // header only counts it): a tileset or a hak the module wants and
    // this machine lacks.
    let mut lacking: Vec<String> = model.problems.clone();
    // (A tileset that is there and can't be read is not "not found".)
    if let Some((r, Err(e))) = &view.tileset {
        let not_found = format!("tileset {r} not found");
        for l in lacking.iter_mut().filter(|l| **l == not_found) {
            *l = e.clone();
        }
    }
    if let Some(s) = &view.scene {
        let left_out = &mut view.left_out;
        lacking.extend(
            s.missing.iter().map(|m| {
                left_out.entry(m.clone()).or_insert_with(|| why_left_out(game, m)).clone()
            }),
        );
    }
    let new: Vec<&String> = lacking.iter().filter(|l| !view.told.contains(l)).collect();
    if !new.is_empty() {
        const NAMED: usize = 12;
        let more = new.len().saturating_sub(NAMED);
        let mut text = new.iter().take(NAMED).map(|l| l.as_str()).collect::<Vec<_>>().join("; ");
        if more > 0 {
            text.push_str(&format!("; and {more} more (rest the pointer on the view's count)"));
        }
        app.log.warn(format!("Area {}: {text}", view.area));
    }
    view.told = lacking;
    // Objects that went away are no longer selected.
    view.selection.retain(|&(k, i)| model.object(k, i).is_some());
    // (A spawn point held by its object's place in the list: Undo while it
    // is held may have taken an object before it away, so that place is
    // another's now.)
    if matches!(
        view.drag,
        Some(Drag::FaceSpawn { .. } | Drag::MoveSpawn { .. } | Drag::MoveCorner { .. })
    ) {
        view.drag = None;
    }
    // The tiles laid out anew (Resize Area or Rotate Area, done, undone or
    // redone; the list set whole by a plugin, the file read again) or of
    // another tileset: the tile tools let go of what they held of the
    // ground as it was (GitHub issue 31). (Tile Properties sees it itself:
    // `tile_select::tiles_moved`.)
    let size = |m: &AreaModel| (m.width, m.height);
    if rewritten || other_tileset || view.model.as_ref().is_some_and(|m| size(m) != size(&model)) {
        view.ground_changed();
        crate::swaps::drop_all(app, view);
    }
    view.error = None;
    view.drawn = None;
    view.places = model.objects.iter().enumerate().map(|(at, o)| ((o.kind, o.index), at)).collect();
    view.lifts.borrow_mut().clear();
    view.drag_surfaces.borrow_mut().take();
    view.outlines.borrow_mut().clear();
    view.posed = None;
    view.model_gen += 1;
    view.model = Some(model);
}

/// Why the scene left model `name` out: not found in the haks or the
/// game, or found (where) and not readable (why). A builder's tiles, in
/// a hak Aurora reads, were all said to be "not found".
fn why_left_out(game: &mg_rules::GameData, name: &str) -> String {
    let Some(key) = ResKey::parse(name, ResType::MDL) else {
        return format!("model {name}: no resource has such a name");
    };
    let Some(layer) = game.resman.find(&key) else { return format!("model {name} not found") };
    let from = &game.resman.layers()[layer].label;
    match game
        .resman
        .get(&key)
        .map_err(|e| e.to_string())
        .and_then(|d| mg_mdl::Model::read(&d).map(|_| ()).map_err(|e| e.to_string()))
    {
        Err(e) => format!("model {name} (in {from}) can't be read: {e}"),
        Ok(()) => format!("model {name} (in {from}) can't be drawn"),
    }
}

/// The module's clock as it starts, as the game's shaders read it
/// (`moduleHour`, `moduleDawnHour`…: the module.ifo's).
fn module_clock(app: &mut Moonglow) -> mg_render::ModuleClock {
    let info = app.ws.as_mut().and_then(|ws| ws.doc(&crate::module_props::info_key()).ok());
    let Some(r) = info.map(|i| &i.root) else { return mg_render::ModuleClock::default() };
    mg_render::ModuleClock {
        hour: r.read(&ifo::MOD_START_HOUR).into(),
        minutes_per_hour: r.read(&ifo::MOD_MIN_PER_HOUR).into(),
        dawn: r.read(&ifo::MOD_DAWN_HOUR).into(),
        dusk: r.read(&ifo::MOD_DUSK_HOUR).into(),
        day: r.read(&ifo::MOD_START_DAY).into(),
        month: r.read(&ifo::MOD_START_MONTH).into(),
        year: r.read(&ifo::MOD_START_YEAR),
    }
}

/// The module's start location, if it is in this area: position and facing.
pub(crate) fn start_location(app: &mut Moonglow, area: ResRef) -> Option<(Vec3, f32)> {
    let ws = app.ws.as_mut()?;
    let info = ws.doc(&crate::module_props::info_key()).ok()?;
    let r = &info.root;
    if r.read(&ifo::MOD_ENTRY_AREA) != area {
        return None;
    }
    let p =
        Vec3::new(r.read(&ifo::MOD_ENTRY_X), r.read(&ifo::MOD_ENTRY_Y), r.read(&ifo::MOD_ENTRY_Z));
    Some((p, r.read(&ifo::MOD_ENTRY_DIR_Y).atan2(r.read(&ifo::MOD_ENTRY_DIR_X))))
}

/// The start location `start` (on the ground, in the view's area) as the
/// view shows it: where it is being dragged to, or as Adjust Location
/// has it, changed.
fn start_shown(app: &Moonglow, view: &AreaView, start: Option<(Vec3, f32)>) -> Option<(Vec3, f32)> {
    match view.drag {
        Some(Drag::Start { at, facing, .. }) => Some((at, facing)),
        _ => match app.adjust.as_ref().filter(|a| a.start && a.area == view.area) {
            Some(a) => start.map(|s| crate::area_tools::previewed_start(a, s)),
            None => start,
        },
    }
}

/// Brings the view to the start location, if it is in its area.
fn look_at_start(app: &mut Moonglow, view: &mut AreaView) -> bool {
    let (Some((p, _)), Some(o)) = (start_on_ground(app, view), &mut view.orbit) else {
        return false;
    };
    o.target = p;
    o.distance = o.distance.min(30.0);
    true
}

/// Axis-aligned world corners for framing object `i` of `model`: an
/// outline's box for triggers and encounters; for an object whose model
/// `scene` draws, that model's box where it stands (turned, tilted and
/// scaled as drawn, the box selected objects show), so that the view
/// looks at the middle of what is seen rather than its feet; else (a
/// waypoint's arrow, a sound, a model not loaded yet) its position.
fn object_bounds_for_focus(scene: Option<&AreaScene>, model: &AreaModel, i: usize) -> (Vec3, Vec3) {
    let o = &model.objects[i];
    if o.kind.has_outline() && !o.outline.is_empty() {
        let mut min = o.outline[0];
        let mut max = o.outline[0];
        for &p in &o.outline[1..] {
            min = min.min(p);
            max = max.max(p);
        }
        return (min, max);
    }
    let Some((low, high)) = scene.and_then(|s| s.model_bounds(model, i)) else {
        return (o.position, o.position);
    };
    let t = o.model_transform();
    let corners = mg_render::box_corners(low, high).map(|p| t.transform_point3(p));
    let min = corners.iter().copied().reduce(Vec3::min).unwrap_or(o.position);
    let max = corners.iter().copied().reduce(Vec3::max).unwrap_or(o.position);
    (min, max)
}

/// Frames the camera on the center of `min..=max`, pulling back if wide,
/// or if nearer than shows all of it.
fn focus_bounds(orbit: &mut Orbit, min: Vec3, max: Vec3) {
    let center = (min + max) * 0.5;
    let half_extent = ((max - min) * 0.5).length();
    orbit.target = center;
    orbit.distance = if half_extent > 8.0 {
        (half_extent * 2.4).clamp(12.0, 200.0)
    } else {
        orbit.distance.min(25.0).max(half_extent * 2.4)
    };
}

/// Frames the current selection (or start location) in `view`'s camera.
fn focus_selection(app: &mut Moonglow, view: &mut AreaView) -> bool {
    if view.start_is_selected() {
        return look_at_start(app, view);
    }
    let (Some(model), Some(orbit)) = (&view.model, &mut view.orbit) else {
        return false;
    };
    let scene = view.scene.as_ref();
    let mut bounds: Option<(Vec3, Vec3)> = None;
    for &(kind, index) in &view.selection {
        let Some(i) = model.objects.iter().position(|o| o.kind == kind && o.index == index) else {
            continue;
        };
        let (omin, omax) = object_bounds_for_focus(scene, model, i);
        bounds = Some(match bounds {
            Some((bmin, bmax)) => (bmin.min(omin), bmax.max(omax)),
            None => (omin, omax),
        });
    }
    let Some((min, max)) = bounds else {
        return false;
    };
    focus_bounds(orbit, min, max);
    true
}

/// Whether the context menu's key was pressed for `view`: its tab the
/// active editor, the keys the area's (no list's), nothing typed in and
/// nothing over it.
fn menu_key(app: &Moonglow, ui: &egui::Ui, view: &AreaView) -> bool {
    let ctx = ui.ctx();
    crate::table_view::active_tab(app) == Some(crate::Tab::Area(view.area))
        && !crate::palette_view::has_arrows(ctx)
        && !ctx.egui_wants_keyboard_input()
        && !crate::shell::keys_blocked(ctx)
        && !mg_uikit::popover::Popover::any_open(ctx)
        && ui.input_mut(mg_uikit::take_menu_key)
}

/// Where the context menu's key opens a tile's menu ([`menu_key`]): at
/// the first tile selected (its middle on the ground), or the view's
/// middle; the menu's tile the one there.
fn tile_menu_key(
    app: &Moonglow,
    ui: &egui::Ui,
    view: &mut AreaView,
    response: &egui::Response,
) -> Option<Pos2> {
    if !menu_key(app, ui, view) {
        return None;
    }
    let half = mg_area::TILE_SIZE / 2.0;
    let middle = |&(x, y): &(u32, u32)| {
        let at = Vec3::new(
            x as f32 * mg_area::TILE_SIZE + half,
            y as f32 * mg_area::TILE_SIZE + half,
            0.0,
        );
        view.screen_pos(at)
    };
    let at = view.tile_selection.first().and_then(middle).filter(|p| response.rect.contains(*p));
    let at = at.unwrap_or(response.rect.center());
    view.tile_menu_at = Some(at);
    Some(at)
}

/// Where the selection shows on screen: the middle of its first object
/// (or the start location `start`, selected).
fn selection_on_screen(view: &AreaView, start: Option<Vec3>) -> Option<Pos2> {
    if view.start_is_selected() {
        return view.screen_pos(start?);
    }
    let model = view.model.as_ref()?;
    let &(kind, index) = view.selection.first()?;
    let i = model.objects.iter().position(|o| o.kind == kind && o.index == index)?;
    let (min, max) = object_bounds_for_focus(view.scene.as_ref(), model, i);
    view.screen_pos((min + max) / 2.0)
}

/// Opens the area the module starts in, its view at the start location
/// (Aurora's Go to Start Location).
pub(crate) fn go_to_start(app: &mut Moonglow) {
    let Some(ws) = app.ws.as_mut() else { return };
    let Ok(info) = ws.doc(&crate::module_props::info_key()) else { return };
    let area: ResRef = info.root.read(&ifo::MOD_ENTRY_AREA);
    if !ws.module.contains(&ResKey::new(area, ResType::ARE)) {
        app.log.error(format!(
            "The module's start location is in an area it does not have (\"{area}\"): set it \
             in an area's view (right-click the ground, Set Start Location Here)."
        ));
        return;
    }
    app.start_focus = Some(area);
    app.actions.push(Action::OpenTab(crate::Tab::Area(area)));
}

/// The start location as the view shows it: on the ground above or below
/// the stored point (a new module's start is at height 0, under the ground
/// of tilesets that build it higher; the game puts players on the walkmesh).
fn start_on_ground(app: &mut Moonglow, view: &AreaView) -> Option<(Vec3, f32)> {
    let (p, facing) = start_location(app, view.area)?;
    let z = view.ground.as_ref().and_then(|g| g.height(p.truncate(), p.z)).unwrap_or(p.z);
    Some((p.with_z(z), facing))
}

/// Where the view's primary press goes with the mode in hand: one
/// decision, which `input` dispatches its modes by and the overlays ask
/// before they light, name or give the hand to a handle (only where the
/// press reaches the objects' handles, [`PressTo::reaches_handles`]).
/// In `input`'s order: a terrain brush (one that leaves a press on an
/// object to it, a tile or group, apart), Paint's brush, a paste of tiles,
/// Select Tiles, a paste of objects, an outline drawn anew, the start
/// location placed, an appearance, a light or the palette's blueprint
/// placed by a click; else the objects'.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PressTo {
    /// The Ruler: a click sets a point.
    Ruler,
    Terrain,
    /// A tile or group brush: a press on what object mode takes is the
    /// objects' (`terrain_mode::objects_keep_their_presses`).
    TerrainLeaving,
    Paint,
    TilePaste,
    Tiles,
    Pasting,
    Redraw,
    PlacingStart,
    Appearance,
    Light,
    Brush,
    Objects,
}

impl PressTo {
    /// What the press goes to in `view` now.
    pub(crate) fn of(app: &Moonglow, view: &AreaView) -> PressTo {
        let writable = view.read_only.is_none();
        if let Some(b) = crate::terrain_mode::active(app, view) {
            return if crate::terrain_mode::objects_keep_their_presses(&b) {
                PressTo::TerrainLeaving
            } else {
                PressTo::Terrain
            };
        }
        match () {
            _ if view.ruler_on && !ruler::displaced(app, view) => PressTo::Ruler,
            _ if writable && crate::paint_mode::active(app).is_some() => PressTo::Paint,
            _ if writable && view.tile_pasting => PressTo::TilePaste,
            _ if writable && view.tile_mode => PressTo::Tiles,
            _ if view.pasting => PressTo::Pasting,
            _ if view.redraw.is_some() => PressTo::Redraw,
            // (Paint on with no placeable chosen: what a click would place
            // is not, and the press is the objects' as with Paint off.)
            _ if !clicks_place(app) => PressTo::Objects,
            _ if app.palette.placing_start => PressTo::PlacingStart,
            _ if writable && app.palette.placing_appearance.is_some() => PressTo::Appearance,
            _ if writable && app.palette.placing_light.is_some() => PressTo::Light,
            _ if writable && brush(app).is_some() => PressTo::Brush,
            _ => PressTo::Objects,
        }
    }

    /// Whether a press on a handle is the handle's.
    pub(crate) fn reaches_handles(self) -> bool {
        matches!(self, PressTo::Objects | PressTo::TerrainLeaving)
    }
}

/// Whether a primary press at `pos` is one object mode would take for an
/// object, `shift` held or not: a handle of the selection (its rings,
/// arrows and scale handle, a spawn point's arrow or foot, an outline's
/// corner), an object
/// [`AreaView::pick`] picks there (shown, not locked) that is seen, not
/// behind the ground under the pointer, or the start location's marker.
/// A tile or group brush leaves such a press to the objects
/// (`terrain_mode::objects_keep_their_presses`); the painting brushes
/// take it.
pub(crate) fn object_takes_press(
    app: &mut Moonglow,
    view: &AreaView,
    pos: Pos2,
    shift: bool,
) -> bool {
    // (The handles as a press takes them, the start location's marker
    // among them: [`AreaView::handle_under`], as the press and the hover.)
    let modifiers = if shift { egui::Modifiers::SHIFT } else { egui::Modifiers::NONE };
    let start = start_on_ground(app, view);
    if view.handle_under(pos, modifiers, !app.settings.no_spawn_markers, start).is_some() {
        return true;
    }
    view.pick(pos).is_some_and(|i| view.seen_before_ground(i, pos))
}

/// [`object_takes_press`] for `area`'s view, `None` without one: for the
/// hand-run timing of the Exact Tile brush's hover in a large area
/// (`tile_edges::exact_tile_hover_decision_timing`).
#[doc(hidden)]
pub fn object_takes_press_in(
    app: &mut Moonglow,
    area: ResRef,
    pos: Pos2,
    shift: bool,
) -> Option<bool> {
    let view = app.area_views.remove(&area)?;
    let taken = object_takes_press(app, &view, pos, shift);
    app.area_views.insert(area, view);
    Some(taken)
}

/// When tiles are drawn without their fading parts (Aurora's Environment ›
/// Fade Geometry).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Fade {
    #[default]
    Never,
    /// While objects are worked on: not with Select Tiles on or a terrain
    /// brush chosen.
    Objects,
    Always,
}

impl Fade {
    const ALL: [Fade; 3] = [Fade::Never, Fade::Objects, Fade::Always];

    fn name(self) -> &'static str {
        match self {
            Fade::Never => "Never",
            Fade::Objects => "Object Mode Only",
            Fade::Always => "Always",
        }
    }

    /// As the settings keep it.
    fn of(kept: u8) -> Fade {
        Fade::ALL.get(usize::from(kept)).copied().unwrap_or_default()
    }

    /// Whether the parts are left out now, working on `tiles` or objects.
    fn now(self, tiles: bool) -> bool {
        match self {
            Fade::Never => false,
            Fade::Objects => !tiles,
            Fade::Always => true,
        }
    }
}

pub(crate) fn ui(app: &mut Moonglow, ui: &mut egui::Ui, area: ResRef) {
    let mut view = app.area_views.remove(&area).unwrap_or_else(|| {
        // Lighting, Sound Ranges and what is shown as they were last left.
        let mut view = AreaView::new(area);
        (view.show, view.show_start) = shown_of(&app.settings.hidden_in_areas);
        view.lit = !app.settings.unlit_areas;
        view.shadows = !app.settings.no_shadows;
        view.creature_shadows = !app.settings.no_creature_shadows;
        view.light_shadows = !app.settings.no_light_shadows;
        view.sound_ranges = app.settings.sound_ranges;
        view.minimap = app.settings.area_minimap;
        view.align_guides = !app.settings.no_alignment_guides;
        view.traps = app.settings.area_traps;
        view.invisible_objects = !app.settings.hide_invisible_objects;
        view.hide_overlays = app.settings.hide_overlays;
        view.walkmesh = app.settings.area_ground_walkmesh;
        view.object_walkmesh = app.settings.area_object_walkmesh;
        view.grid = !app.settings.no_area_grid;
        view.grid_squares = grid_squares_of(app.settings.grid_squares);
        view.fog = app.settings.area_fog;
        view.shadows_before = app.settings.shadows_before;
        view.fade = Fade::of(app.settings.fade_geometry);
        // (Where its camera was, if a module's kept tabs opened it again.)
        if let Some((orbit, night)) =
            app.open_tabs.take_view(&crate::Tab::Area(area)).and_then(|v| v.orbit())
        {
            view.orbit = Some(orbit);
            view.night = night.unwrap_or(view.night);
        }
        view
    });
    refresh(app, &mut view, ui.ctx());
    preview_variables(app, &mut view);
    if crate::trace::on() {
        let r = ui.max_rect();
        let trace_key = (
            [r.min.x.to_bits(), r.min.y.to_bits(), r.max.x.to_bits(), r.max.y.to_bits()],
            view.error.as_deref(),
            view.model.as_ref().map(|m| m.objects.len()),
            view.tileset.as_ref().map(|(name, res)| (*name, res.is_ok(), res.as_ref().err())),
            view.ground.is_some(),
            view.scene.is_some(),
            view.orbit.is_some(),
            view.targets.as_ref().map(|(t, _)| t.size),
            app.game.is_some(),
            app.viewport.is_some(),
        );
        crate::trace::changed_for(
            "area_view",
            &area,
            &trace_key,
            || format!("area {area} view"),
            || {
                format!(
                    "in {:?}; error {:?}; model {}; tileset {}; ground {}; scene {}; camera {}; \
                     drawn at {:?}; game data {}; 3D viewport {}",
                    ui.max_rect(),
                    view.error,
                    view.model
                        .as_ref()
                        .map_or("none".into(), |m| format!("{} objects", m.objects.len())),
                    match &view.tileset {
                        Some((r, Ok(_))) => format!("{r} read"),
                        Some((r, Err(e))) => format!("{r} NOT read: {e}"),
                        None => "none".into(),
                    },
                    view.ground.is_some(),
                    view.scene.is_some(),
                    view.orbit.is_some(),
                    view.targets.as_ref().map(|(t, _)| t.size),
                    app.game.is_some(),
                    app.viewport.is_some(),
                )
            },
        );
    }
    // Desktop and in-app areas can be visible at once. The shared
    // commands and listener follow the same area as the Outliner.
    let targeted = app.desktop.area_target.is_none_or(|a| a == area);
    if targeted {
        app.palette.area = Some(area);
    }
    snapping(app, ui.ctx(), &mut view);
    view.turn_together = app.settings.turn_together;
    view.onto_objects = app.settings.place_onto_objects;
    // An object to go to (from Find Instance or double-click in Tree/Outliner;
    // their Adjust Location… leaves the camera where it shows already).
    if let Some((a, kind, index)) = app.area_focus
        && a == area
        && let Some(model) = &view.model
    {
        if let Some(i) = model.objects.iter().position(|o| o.kind == kind && o.index == index) {
            let (min, max) = object_bounds_for_focus(view.scene.as_ref(), model, i);
            view.selection = vec![(kind, index)];
            view.start_selected = false;
            let adjusting = app.area_adjust == Some(area);
            if !(adjusting && view.in_sight((min + max) * 0.5))
                && let Some(orbit) = &mut view.orbit
            {
                focus_bounds(orbit, min, max);
            }
        }
        // (Gone since it was found: not kept for the next object placed
        // that gets its place in the list.)
        app.area_focus = None;
    }
    // Objects to select (the module tree's Go To on several).
    if let Some((a, objects)) = &app.area_select
        && *a == area
        && view.model.is_some()
    {
        view.selection = objects.clone();
        app.area_select = None;
        // (The module tree's Adjust Location…: for them.)
        if app.area_adjust.take_if(|a| *a == area).is_some() {
            app.adjust = crate::area_tools::adjust(&view);
        }
    }
    // The start location to select (its row in the module tree, the
    // area's tab not open when it was clicked), and Adjust Location for it
    // where its menu asked: as the view opens, so that Adjust Location
    // never sees it unselected.
    if let Some((_, adjust)) = app.start_pick.take_if(|p| p.0 == area) {
        view.tile_mode = false;
        view.tile_selection.clear();
        view.selection.clear();
        view.start_selected = true;
        if adjust && let Some(at) = start_location(app, area) {
            app.adjust = Some(crate::area_tools::adjust_start(area, at));
        }
    }
    // The start location to go to (Go to Start Location).
    if app.start_focus == Some(area) && view.orbit.is_some() {
        app.start_focus = None;
        look_at_start(app, &mut view);
    }
    // Another builder's, kept read-only: what would change it is off.
    view.read_only = crate::claims::read_only(app, area);
    if view.read_only.is_some() {
        view.tile_mode = false;
        view.pasting = false;
        view.redraw = None;
        view.drag = view.drag.filter(|d| matches!(d, Drag::Box { .. }));
    }
    let top = ui.cursor().top();
    header::header(app, ui, &mut view);
    // Whose the area is, where it isn't the builder's (the claims table).
    crate::claims::banner(app, ui, area);
    crate::layers::frame(app, ui.ctx(), &mut view);
    crate::swaps::bar(app, ui, &mut view);
    // The tool shelf at the left of what is under them (the view, or what
    // says why there is none), the whole height left.
    let body = ui.available_rect_before_wrap();
    let shelf_rect =
        Rect::from_min_size(body.min, egui::vec2(mg_uikit::metrics::TOOL_SHELF, body.height()));
    ui.scope_builder(egui::UiBuilder::new().max_rect(shelf_rect), |ui| {
        tools::shelf(app, ui, &mut view);
    });
    let rest = Rect::from_min_max(egui::pos2(shelf_rect.right(), body.top()), body.max);
    ui.scope_builder(egui::UiBuilder::new().max_rect(rest), |ui| {
        let start = start_on_ground(app, &view);
        // (The compass's place is kept from the frame before, as the
        // map's: what follows the pointer is worked out before they are
        // drawn. Without the view, none.)
        let drawn = view.error.is_none()
            && app.game.is_some()
            && app.viewport.is_some()
            && view.reading.is_none();
        if !drawn {
            view.corner_rect = None;
        }
        if let Some(e) = &view.error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        } else if app.game.is_none() {
            ui.label("No game data: the area viewer needs the game's tilesets and models.");
        } else if app.viewport.is_none() {
            ui.label("No GPU: the area viewer needs one.");
        } else if view.reading.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(format!("Reading area {}…", view.area));
            });
        } else {
            viewport(app, ui, &mut view, start);
        }
    });
    ui.advance_cursor_after_rect(body);
    // The shelf's tools' keys, with the pointer anywhere over the editor
    // (its header, its shelf, its view; the toolbar rework's section 6:
    // B and M as F10, so that the key a tooltip names works where it is
    // read): F10, as in Aurora, selects tiles or objects, B is Paint, M
    // the Ruler (in a read-only area too: it changes nothing), the other
    // tools put down (`tools::toggle`); not the menu bar's then
    // (`commands::menu_keys`). Select Objects and Terrain have no key at
    // first.
    let editor = Rect::from_min_max(egui::pos2(body.left(), top), body.max);
    let over = ui.rect_contains_pointer(editor);
    app.area_hovered |= over;
    if over && !keyboard_taken(ui.ctx()) {
        use crate::keys::Cmd;
        let keys = [
            (Cmd::SelectTiles, tools::AreaTool::Tiles),
            (Cmd::PaintPlaceables, tools::AreaTool::Paint),
            (Cmd::Ruler, tools::AreaTool::Ruler),
            (Cmd::SelectObjects, tools::AreaTool::Select),
            (Cmd::Terrain, tools::AreaTool::Terrain),
        ];
        if let Some((_, tool)) = keys.iter().find(|(c, _)| ui.input(|i| app.keymap.pressed(i, *c)))
        {
            tools::toggle(app, &mut view, *tool);
        }
    }
    set_window(app, ui, &mut view);
    // Its sounds are heard from where the view looks (Options › Sounds).
    if targeted && let Some(o) = &view.orbit {
        app.heard = Some((area, o.target, view.night));
    }
    // (Read while the view is out of the map, being drawn: whether the
    // area brings Tile Properties, `shell::brings_of`.)
    if view.tile_mode && view.read_only.is_none() {
        app.tile_mode_areas.insert(area);
    } else {
        app.tile_mode_areas.remove(&area);
    }
    app.area_views.insert(area, view);
}

/// What the area header shows, from the kinds it hides
/// ([`crate::settings::Settings::hidden_in_areas`]): each kind, and the
/// start location's marker.
fn shown_of(hidden: &[String]) -> ([bool; 9], bool) {
    let shown = |name: &str| !hidden.iter().any(|h| h == name);
    // Stores were Merchants in 1.35 and before.
    let kind = |k: ObjectKind| shown(k.label()) && (k != ObjectKind::Store || shown("Merchants"));
    (ObjectKind::ALL.map(kind), shown("Start"))
}

/// [`shown_of`] the other way round.
fn hidden_of(show: [bool; 9], show_start: bool) -> Vec<String> {
    let kinds = ObjectKind::ALL.into_iter().filter(|k| !show[k.index()]).map(|k| k.label());
    kinds.chain((!show_start).then_some("Start")).map(String::from).collect()
}

/// What `view` shows, made what every area view shows, as in Aurora: the
/// other open ones and those opened later. (`view` is out of
/// `app.area_views` while it is drawn.)
fn share_shown(app: &mut Moonglow, view: &AreaView) {
    share(app, view.show, view.show_start);
}

/// Each kind shown (`show`) and the start location's marker
/// (`show_start`), made what every area view shows and what those opened
/// later will ([`share_shown`]); an object of a kind hidden is no longer
/// selected in any.
fn share(app: &mut Moonglow, show: [bool; 9], show_start: bool) {
    app.settings.hidden_in_areas = hidden_of(show, show_start);
    for other in app.area_views.values_mut() {
        (other.show, other.show_start) = (show, show_start);
        other.retain_shown_selection();
    }
}

/// What `area`'s view shows of each kind (by [`ObjectKind::index`]): the
/// area header's Show toggles' state, which the Outliner's eyes show too;
/// as every view will (Options' kept state) where its view is not open.
pub(crate) fn kinds_shown(app: &Moonglow, area: mg_core::ResRef) -> [bool; 9] {
    match app.area_views.get(&area) {
        Some(view) => view.show,
        None => shown_of(&app.settings.hidden_in_areas).0,
    }
}

/// `kind` shown (`on`) or hidden in `area`'s view, and so in every area
/// view, as its Show toggle in the area header does: one state, which the
/// header and the Outliner's eye both show, from this frame on where the
/// Outliner is drawn before the view (the Left Dock is).
pub(crate) fn show_kind(app: &mut Moonglow, area: mg_core::ResRef, kind: ObjectKind, on: bool) {
    let (mut show, start) = match app.area_views.get(&area) {
        Some(view) => (view.show, view.show_start),
        None => shown_of(&app.settings.hidden_in_areas),
    };
    show[kind.index()] = on;
    share(app, show, start);
}

/// Whether `area`'s view shows the start location's marker: the area
/// header's Show Start toggle, which the Outliner's eye on the Start
/// Location row shows too (as [`kinds_shown`]).
pub(crate) fn start_marker_shown(app: &Moonglow, area: mg_core::ResRef) -> bool {
    match app.area_views.get(&area) {
        Some(view) => view.show_start,
        None => shown_of(&app.settings.hidden_in_areas).1,
    }
}

/// The start location's marker shown (`on`) or hidden in `area`'s view,
/// and so in every area view, as the header's Show Start toggle does (as
/// [`show_kind`] for a kind).
pub(crate) fn show_start_marker(app: &mut Moonglow, area: mg_core::ResRef, on: bool) {
    let show = match app.area_views.get(&area) {
        Some(view) => view.show,
        None => shown_of(&app.settings.hidden_in_areas).0,
    };
    share(app, show, on);
}

/// The area the module starts in (its IFO's `Mod_Entry_Area`), if any:
/// the one whose Outliner and module tree list the Start Location row.
pub(crate) fn start_area(app: &mut Moonglow) -> Option<mg_core::ResRef> {
    let ws = app.ws.as_mut()?;
    let info = ws.doc(&crate::module_props::info_key()).ok()?;
    let area: mg_core::ResRef = info.root.read(&ifo::MOD_ENTRY_AREA);
    (!area.is_empty()).then_some(area)
}

/// The tiles' outlines (Display Grid), drawn in the scene so that what
/// stands on the ground hides them: at each tile's ground, and at the
/// area's foot under a tile that is raised; with Subdivide, each tile's
/// smaller squares too, at its ground. `size` is the picture's, pixels.
fn grid_lines(view: &AreaView, shown: &AreaModel, size: (u32, u32)) -> Vec<mg_render::Line> {
    let pitch = view.orbit.as_ref().map_or(MAX_PITCH, |o| o.pitch);
    let tiles = shown.tiles.iter().enumerate().map(|(i, t)| {
        // At the tile's ground, which some tilesets build above the tile's
        // height.
        let level = view.ground.as_ref().and_then(|g| g.tile_level(i));
        t.position.truncate().extend(level.unwrap_or(t.position.z))
    });
    let screen = view.orbit.map(|o| {
        let camera = o.camera();
        let aspect = size.0 as f32 / size.1.max(1) as f32;
        GridScreen {
            matrix: camera.projection(aspect) * camera.view(),
            near: camera.near,
            size: Vec2::new(size.0 as f32, size.1 as f32),
        }
    });
    tile_grid(tiles, view.grid_squares, pitch, screen.as_ref())
}

/// The Subdivide choices: squares across a tile's side (10 m, 5 m, 2.5 m,
/// 2 m and 1 m squares).
pub const GRID_SQUARES: [u8; 5] = [1, 2, 4, 5, 10];

/// A kept Subdivide (`Settings::grid_squares`) as squares across a tile's
/// side: one of [`GRID_SQUARES`], else one (the tiles alone).
pub fn grid_squares_of(kept: Option<u8>) -> u8 {
    kept.filter(|n| GRID_SQUARES.contains(n)).unwrap_or(1)
}

/// The side of a grid's square (meters) with `squares` across a tile.
pub fn grid_square_side(squares: u8) -> f32 {
    TILE_SIZE / f32::from(squares.max(1))
}

/// How points come to the picture: the camera's projection and view, its
/// near plane and the picture's size in pixels.
struct GridScreen {
    matrix: glam::Mat4,
    near: f32,
    size: Vec2,
}

impl GridScreen {
    /// The pixels between a tile's middle `c` and a point `step` meters
    /// from it, along x and along y, the fewer of the two. Where a point is
    /// not in front of the camera (the tile under or behind the eye),
    /// none: as close as can be.
    fn gap(&self, c: Vec3, step: f32) -> Option<f32> {
        let at =
            |p: Vec3| mg_area::pick::project_by(self.matrix, self.near, p).map(|q| q * self.size);
        let middle = at(c)?;
        let x = at(c + Vec3::new(step, 0.0, 0.0))?;
        let y = at(c + Vec3::new(0.0, step, 0.0))?;
        Some(middle.distance(x).min(middle.distance(y)))
    }
}

/// How much of a subdivision's line is drawn where the squares are `gap`
/// pixels apart: none closer than [`GRID_SPARSE_FROM`], all from
/// [`GRID_DENSE_UNTIL`], in proportion between (so that close lines do
/// not run together into a gray sheet as the view draws away).
fn grid_density(gap: f32) -> f32 {
    ((gap - GRID_SPARSE_FROM) / (GRID_DENSE_UNTIL - GRID_SPARSE_FROM)).clamp(0.0, 1.0)
}

/// The pixels between subdivisions' lines below which they are not drawn,
/// and from which they are drawn whole.
const GRID_SPARSE_FROM: f32 = 6.0;
const GRID_DENSE_UNTIL: f32 = 14.0;

/// The grid's lines over tiles whose middles are `tiles` (at their
/// ground), with `squares` across each tile, from a view `pitch` radians
/// above the ground, put on the picture by `screen` (none: subdivisions
/// drawn whole).
fn tile_grid(
    tiles: impl Iterator<Item = Vec3>,
    squares: u8,
    pitch: f32,
    screen: Option<&GridScreen>,
) -> Vec<mg_render::Line> {
    // Faint from above, where it lies over the ground; Aurora's red, and
    // plain to see, as the view comes down to look along the ground from
    // the area's edge (where the grid is what tiles are counted by).
    let low = ((GRID_FAINT_FROM - pitch) / (GRID_FAINT_FROM - GRID_RED_AT)).clamp(0.0, 1.0);
    let mix = |faint: f32, red: f32| faint + (red - faint) * low;
    // (Subdivided, the tiles' lines stronger, to stand out among the
    // squares' fainter ones.)
    let squares = squares.max(1);
    let faint = if squares > 1 { GRID_TILE_SUBDIVIDED } else { 40.0 / 255.0 };
    let color = [1.0, mix(1.0, 0.0), mix(1.0, 0.0), mix(faint, 0.9)];
    // The squares' lines fade as the grid turns red: low down, they would
    // crowd the tiles that are counted by it.
    let square_alpha = GRID_TILE_SUBDIVIDED * GRID_SQUARE_SHARE * (1.0 - low);
    let step = grid_square_side(squares);
    let mut out = Vec::new();
    let mut inner = Vec::new();
    let h = TILE_SIZE / 2.0;
    for c in tiles {
        let corners = [(-h, -h), (h, -h), (h, h), (-h, h)].map(|(x, y)| c + Vec3::new(x, y, 0.0));
        for k in 0..4 {
            out.push(mg_render::Line { from: corners[k], to: corners[(k + 1) % 4], color });
        }
        // And at the area's foot, as Aurora paints it there: under raised
        // ground it is hidden from above, and seen from the side at the
        // area's edge, where builders count tiles to line areas up.
        if c.z.abs() > GRID_FOOT_APART {
            let foot = corners.map(|p| p.truncate().extend(0.0));
            for k in 0..4 {
                out.push(mg_render::Line { from: foot[k], to: foot[(k + 1) % 4], color });
            }
        }
        if squares == 1 || square_alpha <= 0.0 {
            continue;
        }
        // The squares, at the tile's ground alone (none at the foot).
        let density = screen.map_or(1.0, |s| s.gap(c, step).map_or(1.0, grid_density));
        let alpha = square_alpha * density;
        if alpha <= 0.0 {
            continue;
        }
        let color = [color[0], color[1], color[2], alpha];
        for k in 1..squares {
            let d = -h + f32::from(k) * step;
            inner.push(mg_render::Line {
                from: c + Vec3::new(d, -h, 0.0),
                to: c + Vec3::new(d, h, 0.0),
                color,
            });
            inner.push(mg_render::Line {
                from: c + Vec3::new(-h, d, 0.0),
                to: c + Vec3::new(h, d, 0.0),
                color,
            });
        }
    }
    out.extend(inner);
    out
}

/// The view's pitch (radians above the ground) from which the grid is
/// faint, and at which it is Aurora's red (in between, something of each).
const GRID_FAINT_FROM: f32 = 0.6;
const GRID_RED_AT: f32 = 0.2;

/// The tiles' lines' opacity from above while the grid is subdivided (else
/// 40 of 255), and the squares' lines' share of it.
const GRID_TILE_SUBDIVIDED: f32 = 0.35;
const GRID_SQUARE_SHARE: f32 = 0.6;

/// How far a tile's ground is from the area's foot before the grid is
/// drawn at both, meters.
const GRID_FOOT_APART: f32 = 0.05;

fn viewport(
    app: &mut Moonglow,
    ui: &mut egui::Ui,
    view: &mut AreaView,
    start: Option<(Vec3, f32)>,
) {
    // (None of the handles that change it on a read-only area.)
    view.turn_ring = !app.settings.no_turn_ring && view.read_only.is_none();
    if let Some(scene) = view.scene.as_mut() {
        scene.merchant_signs = app.settings.merchant_signs;
    }
    // The blueprint about to be placed, see-through where it would go.
    let ghost = ghost(app, ui, view);
    view.ghost_shown.clone_from(&ghost);
    // What a tile brush's click would make, under the pointer: the tiles in
    // place of those they replace.
    // The grass: as Area Properties › Grass tries it out, else the area's.
    crate::swaps::follow(app, view);
    crate::preview_values::area(app, view, ui.ctx());
    if let (Some(scene), Some(model), Some(vp), Some(game)) = (
        view.scene.as_mut(),
        view.swapped.over(&view.model),
        app.viewport.as_ref(),
        app.game.as_deref(),
    ) {
        let tried = crate::area_grass::tried(ui.ctx(), view.area);
        let growing = tried.as_deref().unwrap_or(&model.grass);
        if scene.grass_grown() != growing {
            scene.update_grass(&vp.gpu, game, model, growing);
            view.drawn = None;
        }
    }
    // The player's light at the start location as it is shown (dragged,
    // or as Adjust Location tries it out), with Player's Light on.
    let player = app.settings.player_light.then(|| start_shown(app, view, start)).flatten();
    let settings = View {
        player,
        time: view.clock(),
        night: view.night,
        fog: view.fog,
        lit: view.lit,
        shadows: view.shadows,
        creature_shadows: view.creature_shadows,
        light_shadows: view.light_shadows,
        border: app.settings.tile_border,
        sky: !app.settings.no_sky,
        show: view.show,
        animate: !app.settings.still_objects,
        fade: view.fade.now(view.tile_mode || crate::terrain_mode::active(app, view).is_some()),
        // (As far as the view sees, near and far: the picture's size is
        // what is left of the panel.)
        grass: view.orbit.filter(|_| !app.settings.no_grass).map(|o| {
            let size = ui.available_size().max(egui::vec2(32.0, 32.0));
            mg_area::Sight::of(&o.camera(), size.x / size.y)
        }),
        // (Every object posed: the view poses its own only every
        // `ANIMATION_STEP`, and a game client's sight is its camera's.)
        sight: None,
        camera: fog_camera(view.orbit.map(|o| o.distance)),
        // (The sky on the ground where the view looks: the orbit's target
        // stands on it.)
        ground: sky_ground(view.orbit),
        // (No script runs in the editor: its own, the wallpaper's tint.)
        script_uniforms: None,
        cutaway: None,
    };
    // The grass far off, put together by chunks on a thread of its own
    // (drawn tile by tile until it is, the same tufts: the picture stays as
    // it is); the view is drawn again until they are taken up.
    if let (Some(sight), Some(scene), Some(model), Some(vp)) = (
        &settings.grass,
        view.scene.as_mut(),
        view.swapped.over(&view.model),
        app.viewport.as_ref(),
    ) && scene.grow_grass(&vp.gpu, model, sight)
    {
        ui.ctx().request_repaint();
    }
    let shift = ui.input(|i| i.modifiers.shift);
    let preview = crate::terrain_mode::preview(app, view, shift);
    let (preview_instances, hidden) =
        match (preview, view.scene.as_mut(), app.viewport.as_ref(), app.game.as_deref()) {
            (Some((tiles, hidden)), Some(scene), Some(vp), Some(game)) => {
                let instances =
                    scene.preview_tiles(&vp.gpu, game, &tiles, &settings, PREVIEW_OPACITY);
                view.tile_preview = tiles;
                (instances, hidden)
            }
            _ => {
                if !view.tile_preview.is_empty() {
                    view.tile_preview = Default::default();
                }
                (Vec::new(), Default::default())
            }
        };
    let (ghost_instances, ghost_box) =
        match (&ghost, view.scene.as_mut(), app.viewport.as_ref(), app.game.as_deref()) {
            (Some(o), Some(scene), Some(vp), Some(game)) => {
                let (instances, bounds) =
                    scene.ghost(&vp.gpu, game, o, clock_of(view.time), GHOST_OPACITY);
                // Outlined too, to stand out from what is around it.
                (instances, Some((o.model_transform(), bounds)))
            }
            _ => (Vec::new(), None),
        };
    // What is about to be pasted (copied objects, or a prefab), where the
    // pointer would put it: see-through too, each object in its place
    // around the others.
    let mut ghost_instances = ghost_instances;
    let pasted: Vec<mg_area::AreaObject> = match (&app.object_clip, view.pasting) {
        (Some(clip), true) => {
            let at = view.pointer_over(ui).and_then(|p| paste_point(view, clip, p));
            let at = at.map(|at| view.snapped(at));
            at.map_or_else(Vec::new, |at| {
                let places = pasted_places(view, clip, at);
                let placed = clip.objects.iter().zip(places).map(|((o, _, _), (p, r))| {
                    let mut o = o.clone();
                    pose(&mut o, p, r);
                    o
                });
                placed.collect()
            })
        }
        _ => Vec::new(),
    };
    // (Each outlined by its model's own box, as a blueprint being placed
    // is: a fixed marker's box at a large placeable's foot hid what it was.)
    let mut paste_boxes = Vec::new();
    if let (Some(scene), Some(vp), Some(game)) =
        (view.scene.as_mut(), app.viewport.as_ref(), app.game.as_deref())
    {
        for o in &pasted {
            let (instances, bounds) =
                scene.ghost(&vp.gpu, game, o, clock_of(view.time), GHOST_OPACITY);
            ghost_instances.extend(instances);
            paste_boxes.push((o.model_transform(), bounds));
        }
    }
    view.pasted_shown = pasted.len();
    view.ghost_box = ghost_box;
    // What the placeable brush has painted in the stroke going on, and the
    // dab it would lay next.
    let (painted, paint_stamp) = if view.read_only.is_none() {
        crate::paint_mode::ghosts(app, ui, view)
    } else {
        (std::sync::Arc::from([]), 0)
    };
    // Adjust Location's values, shown as they are changed.
    let mut adjusting = (app.adjust.as_ref().filter(|a| a.area == view.area))
        .zip(view.model.as_ref())
        .map(|(a, model)| {
            let at = (view.revision, view.overlay_generation);
            match &view.previewed_kept {
                Some((was, kept, shown)) if *was == at && kept == a => shown.clone(),
                _ => {
                    let shown = crate::area_tools::previewed(a, &model.objects);
                    view.previewed_kept = Some((at, a.clone(), shown.clone()));
                    shown
                }
            }
        })
        .unwrap_or_default();
    // And the scale a creature's Properties are giving it.
    let now = ui.ctx().cumulative_frame_nr();
    if let (Some(s), Some(model), None) = (&app.scaling, &view.model, &view.read_only)
        && s.git == ResKey::new(view.area, ResType::GIT)
        && s.frame + 1 >= now
    {
        let scaled = s.previewed(&model.objects);
        adjusting.1.retain(|(i, _)| scaled.iter().all(|(j, _)| j != i));
        adjusting.1.extend(scaled);
    }
    // What follows the pointer is drawn every frame it is there (and once
    // more when it is gone). (Adjust Location's values are the picture's
    // key instead: drawn again as they change, kept while they rest. Its
    // window open on 5,000 objects drew them all every frame.)
    let follows = view.drag.is_some()
        || view.key_turn.is_some()
        || !ghost_instances.is_empty()
        || !preview_instances.is_empty()
        || !hidden.is_empty();
    let clock = module_clock(app);
    let background = app.background_jobs;
    let shaders = app.game_shaders();
    let high_shadows = app.settings.shadow_quality == crate::settings::ShadowQuality::High;
    let sound_ranges = sound_ranges_of(app, view);
    let game_arc = app.game.clone();
    let merchant_signs = view.scene.as_ref().map(|s| s.merchant_signs);
    let (Some(_model), Some(merchant_signs), Some(orbit), Some(vp), Some(game)) =
        (&view.model, merchant_signs, view.orbit, app.viewport.as_mut(), app.game.as_deref())
    else {
        return;
    };
    let size = ui.available_size().max(egui::vec2(32.0, 32.0));
    // (Options › Area › Area view resolution: so many of a hundred pixels
    // each way, the picture stretched to the view.)
    let share = app.settings.area_resolution.map_or(1.0, |p| f32::from(p.clamp(25, 100)) / 100.0);
    let ppp = ui.ctx().pixels_per_point() * share;
    let (w, h) = ((size.x * ppp).round() as u32, (size.y * ppp).round() as u32);
    let (w, h) = (w.clamp(16, 8192), h.clamp(16, 8192));

    let now = ui.input(|i| i.time);
    let dt = view.last_frame.map_or(0.0, |last| now - last).min(0.25);
    view.time += dt;
    view.last_frame = Some(now);

    // The picture is kept while what it was drawn from stays as it is,
    // until the animations step.
    let mut from = Drawn {
        size: (w, h),
        orbit,
        settings: View { time: 0.0, ..settings },
        grid: view.overlay(view.grid).then_some(view.grid_squares),
        background: app.settings.area_background,
        merchant_signs,
        follows,
        adjusted: adjusting.clone(),
        paint_stamp,
        layers: view.layers.stamp,
        shaders,
        high_shadows,
        sound_ranges: sound_ranges.clone(),
        boxes: PictureBoxes::default(),
        tile_lines: crate::tile_select::selection_lines(view).map(|l| (l, 2.0 * ppp)),
    };
    // The scene, with the drag (or Adjust Location) applied to what it
    // moves.
    let (dragged, tilted, scaled) = (view.dragged(), view.tilted(), view.scaled());
    let spawn = match view.drag {
        Some(Drag::FaceSpawn { object, point, facing, .. }) => {
            Some((object, point, Led::Face(facing)))
        }
        Some(Drag::MoveSpawn { object, point, at, .. }) => Some((object, point, Led::Spawn(at))),
        Some(Drag::MoveCorner { object, corner, at, .. }) => {
            Some((object, corner, Led::Corner(at)))
        }
        _ => None,
    };
    // (Where nothing but Adjust Location poses the objects: their boxes
    // kept while its values rest. Not while a drag, a key or a handle
    // poses what it moves.)
    let kept_poses = (dragged.is_empty() && tilted.is_empty() && scaled.is_empty())
        .then(|| spawn.is_none().then(|| adjusting.clone()))
        .flatten();
    let mut poses = adjusting.0;
    poses.extend(dragged);
    let mut visuals = adjusting.1;
    visuals.extend(tilted);
    visuals.extend(scaled);
    // (A copy of the model kept from frame to frame, the objects posed
    // set back and posed again: not the whole model copied every frame.)
    // (With other tiles shown, the model that has them.)
    let Some(model) = view.swapped.over(&view.model) else { return };
    let mut copy = view.posed.take();
    if poses.is_empty() && visuals.is_empty() && spawn.is_none() {
        copy = None;
    } else {
        if copy.is_none() {
            view.posed_builds += 1;
        }
        let (posed, last) = copy.get_or_insert_with(|| (model.clone(), Vec::new()));
        pose_kept(&mut posed.objects, last, &model.objects, &poses, &visuals, spawn);
    }
    let shown: &AreaModel = copy.as_ref().map_or(model, |(posed, _)| posed);
    // The boxes of the objects selected or marked, as this frame poses
    // them: drawn in the picture, over everything 3D (thousands of lines
    // over the view took egui milliseconds a frame), and part of what
    // the picture is drawn from, so that it is drawn again as they
    // change. (A width in points is so many of the picture's pixels.)
    // Kept while what they show stays as it was: 5,000 selected took 70
    // to 110 us a frame to make at rest.
    {
        let scene = view.scene.as_ref().expect("checked above");
        let colors = handles::Colors::of(&mg_uikit::tokens(ui.ctx()));
        let traps = view.overlay(view.traps);
        let invisible_objects = view.overlay(view.invisible_objects);
        let same = |key: &BoxesKey| {
            let adjusted = kept_poses.as_ref();
            (key.revision, key.generation, key.show, key.colors, key.ppp, key.merchant_signs)
                == (
                    view.revision,
                    view.overlay_generation,
                    view.show,
                    (colors.edge, colors.turn.0),
                    ppp,
                    scene.merchant_signs,
                )
                && key.traps == traps
                && key.invisible_objects == invisible_objects
                && key.selection == view.selection
                && adjusted == Some(&key.adjusted)
        };
        from.boxes = match &view.boxes_kept {
            Some((key, boxes)) if same(key) => boxes.clone(),
            _ => {
                let lit =
                    Lit { selection: &view.selection, show: view.show, traps, invisible_objects };
                let made = object_boxes(scene, shown, lit, &colors, ppp);
                let boxes = PictureBoxes(made.into());
                view.box_builds += 1;
                view.boxes_kept = kept_poses.clone().map(|adjusted| {
                    let key = BoxesKey {
                        revision: view.revision,
                        generation: view.overlay_generation,
                        selection: view.selection.clone(),
                        show: view.show,
                        colors: (colors.edge, colors.turn.0),
                        ppp,
                        merchant_signs: scene.merchant_signs,
                        traps,
                        invisible_objects,
                        adjusted,
                    };
                    (key, boxes.clone())
                });
                boxes
            }
        };
    }
    let since = view.drawn.as_ref().map(|(_, at)| (view.time - at) as f32);
    // (Every texture the picture waited for read: drawn again now, not at
    // the next step.)
    let read_all = vp.renderer.drawn.textures_pending > 0
        && vp.renderer.textures_still_read() == 0
        && vp.renderer.textures_read() != view.textures_drawn;
    // (Likewise every program of the game's it waited for made: kept to
    // the next step, the picture drawn with Moonglow's own shader in their
    // place was the one shown, and looked at, once nothing was under way:
    // an area read again, its programs made anew, was drawn brighter.)
    let made_all = view.programs_waited && vp.renderer.programs_still_made() == 0;
    // (While a command holds the haks closed, the picture drawn with them,
    // at the size it has: `Moonglow::areas_held`.)
    let held = app.areas_held && view.targets.is_some() && view.drawn.is_some();
    let kept = held
        || !follows
            && !read_all
            && !made_all
            && view.targets.as_ref().is_some_and(|(t, _)| t.size == (w, h))
            && view.drawn.as_ref().is_some_and(|(was, _)| *was == from)
            && since.is_some_and(|s| (0.0..view.animation_step()).contains(&s));
    // (Textures read apart since the picture was drawn: shown at the next
    // step, a frame asked for then.)
    if kept
        && let Some(s) = since
        && (vp.renderer.textures_read() != view.textures_drawn
            || vp.renderer.drawn.textures_pending > 0
            || vp.renderer.drawn.volumes_pending > 0)
    {
        crate::jobs::repaint_in(ui.ctx(), f64::from(view.animation_step() - s));
    }

    let paint_instances = if !kept && !painted.is_empty() {
        let scene = view.scene.as_mut().expect("checked above");
        let mut out = Vec::new();
        for o in painted.iter() {
            let (instances, _) = scene.ghost(&vp.gpu, game, o, clock_of(view.time), GHOST_OPACITY);
            out.extend(instances);
        }
        out
    } else {
        Vec::new()
    };
    if !held {
        vp.size_targets(&mut view.targets, w, h);
    }
    let (targets, id) = view.targets.as_ref().expect("made above");
    if !kept {
        let scene = view.scene.as_ref().expect("checked above");
        let mut frame = scene.scene_hiding(shown, &settings, &hidden);
        frame.environment.clock = clock;
        frame.boxes = from.boxes.0.to_vec();
        if let Some((lines, width)) = &from.tile_lines {
            frame.outlines.push(crate::tile_select::outline(lines, *width));
        }
        // Flames, sparks and portals: with the animations (they need
        // frames), moved on by the time since they were last drawn.
        if settings.animate {
            let camera = orbit.camera().view();
            let step = since.map_or(dt as f32, |s| s.clamp(0.0, 0.25));
            let sims = &mut view.particles;
            let (particles, chunks) =
                scene.particles_and_chunks(shown, &settings, sims, step, camera);
            frame.particles = particles;
            // (A chunk emitter's models: rubble thrown.)
            frame.instances.extend(chunks);
        } else {
            view.particles.clear();
        }
        view.particles_shown = frame.particles.iter().map(|b| b.vertices.len() / 4).sum();
        frame.fog = frame.fog.map(|f| view_fog(f, orbit.distance));
        let place = |kind, index| view.place_in(shown, kind, index);
        let added = view.layers.placed(scene, shown, &place);
        frame.instances.extend(mg_area::placed_models(&settings, &added));
        frame.instances.extend(ghost_instances);
        frame.instances.extend(paint_instances);
        frame.instances.extend(preview_instances);
        if view.overlay(view.grid) {
            frame.lines = grid_lines(view, shown, (w, h));
        }
        let placed: Vec<(usize, Vec3)> = if sound_ranges.is_empty() {
            Vec::new()
        } else {
            (shown.objects.iter())
                .filter(|o| o.kind == ObjectKind::Sound)
                .map(|o| (o.index, o.position))
                .collect()
        };
        let size = (w as f32, h as f32);
        frame.line_shapes = sound_range_shapes(&placed, &sound_ranges, &orbit.camera(), size);
        view.sound_rings = (frame.line_shapes.iter())
            .flat_map(|s| s.copies.iter().map(|c| (c.offset, c.scale, c.color[3])))
            .collect();
        // Options › Area: the background colour, if chosen (gamma space).
        if let Some([r, g, b]) = app.settings.area_background {
            frame.background = [r, g, b].map(|c| f32::from(c) / 255.0);
        }
        let camera = orbit.camera();
        // (As the picture's key has it: the switch may have changed this
        // frame.)
        vp.renderer.game_shaders = from.shaders;
        vp.renderer.shadow_volumes = from.high_shadows;
        // (As a view drawn again and again, `Renderer::for_view`: the game's
        // programs made while the view goes on, Moonglow's own shader
        // drawing until they are, so no frame waits on them; the view is
        // drawn again as the animations step, and when one is ready. Where
        // the window is kept going, textures met for the first time read
        // apart (a large area's took seconds; a model shows once its
        // textures are read) and the casters' stencil volumes made apart (a
        // large area's first frame with High made them for 20 ms; a caster
        // casts once its volume is made).)
        vp.renderer.set_for_view(background);
        if background && let Some(game) = &game_arc {
            let from = vp.textures_from(game);
            vp.renderer.read_textures_apart(&vp.gpu, Some(from));
        }
        // (With the targets' framebuffer copies: shiny water by the
        // game's `fswater`.)
        // (Timed by the GPU where it can say: the animations step less
        // often while a picture costs more than a frame.)
        let timer = view.gpu_timer.get_or_insert_with(|| crate::gpu_timer::GpuTimer::new(&vp.gpu));
        if let Some(t) = timer.as_mut() {
            t.begin(&vp.gpu, &mut vp.renderer);
        }
        vp.renderer.render_targets(&vp.gpu, &game.resman, &frame, &camera, targets);
        if let Some(t) = timer.as_mut() {
            t.end(&vp.gpu, &mut vp.renderer);
        }
        // (The watch: a look at what was drawn, now and then.)
        let failed = scene.failed_tiles(shown, &hidden);
        let ground = view.ground.as_ref();
        view.watching.after_drawing(vp, &frame, &failed, ground, &camera, targets, now);
        vp.renderer.game_background = false;
        vp.renderer.textures_apart = false;
        vp.renderer.volumes_apart = false;
        view.textures_drawn = vp.renderer.textures_read();
        view.programs_waited = vp.renderer.drawn.game_pending > 0;
        view.drawn = Some((from, view.time));
        view.pictures += 1;
    }
    // (What the picture still waits for: drawn again when it comes.)
    let drawn = &vp.renderer.drawn;
    let pending = drawn.textures_pending > 0 || drawn.game_pending > 0 || drawn.volumes_pending > 0;
    // (The renderer's count is of the picture drawn last, which is this
    // view's only where it drew this frame.)
    if !kept {
        view.waits = pending;
    }
    let watch_failed = view.watching.read(vp, &view.area.to_string());
    let response = ui.add(
        egui::Image::new(egui::load::SizedTexture::new(*id, size))
            .sense(egui::Sense::click_and_drag()),
    );
    view.rect = response.rect;
    if let Some(f) = watch_failed {
        crate::renderer_check::watch_failed(app, f);
    }
    // A blueprint can be dragged here or chosen in the palette.
    let dragged = egui::DragAndDrop::payload::<crate::palette_view::Dragged>(ui.ctx()).map(|d| d.0);
    let placing = dragged.or_else(|| brush(app));
    let door_brush = placing.is_some_and(|k| k.restype == ResType::UTD);
    let (height, width) = app.settings.spawn_marker_size.unwrap_or(SPAWN_MARKER);
    // (Whether the handles take a press here: the decision `input`
    // dispatches by.)
    let press = PressTo::of(app, view);
    let trap = if view.read_only.is_some() {
        None
    } else if dragged.is_some() || press == PressTo::Brush {
        placing
            .filter(|k| k.restype == ResType::UTT)
            .and_then(|key| TrapBrush::at(app, &mut view.trap_brush, key, None))
    } else if let (PressTo::Redraw, Some((ObjectKind::Trigger, i))) = (press, view.redraw) {
        let git = view.git();
        TrapBrush::at(app, &mut view.trap_brush, git, Some(i))
    } else {
        None
    };
    let marks = Marks {
        trap,
        answers: press.reaches_handles(),
        press_start: start_on_ground(app, view),
        spawn_points: (!app.settings.no_spawn_markers)
            .then_some((f32::from(height) / 10.0, f32::from(width) / 10.0)),
        door_arrows: !app.settings.no_door_arrows,
        walk_route: walk_route(app, view, shown),
        guides: alignment_guides(view, shown, ghost.as_ref(), ghost_box, &pasted, &paste_boxes),
        ghost_box,
        paste_boxes,
    };
    // The start location where it is being dragged to.
    let start = match view.drag {
        Some(Drag::Start { at, facing, .. }) => Some((at, facing)),
        // About to be placed (the palette's Start Location): under the
        // pointer, facing the way the view looks.
        _ if app.palette.placing_start && clicks_place(app) => {
            view.pointer_over(ui).and_then(|p| view.area_point(p)).map(|at| (at, view_facing(view)))
        }
        _ => start_shown(app, view, start),
    };
    let guides = marks.guides.clone();
    overlays(ui, view, shown, start, app.object_clip.as_ref(), door_brush, marks);
    sound_range_overlay(ui, view, shown, &sound_ranges);
    view.posed = copy;
    view.guides = guides;
    // Where the pointer is, to the centimeter (Aurora shows whole meters):
    // the ground under it, or, with a placeable about to be placed, the
    // height it would be placed at (a lake's drawn water).
    let placing = readout_afloat(
        view.ghost_shown.as_ref().map(|o| o.kind),
        app.object_clip
            .as_ref()
            .filter(|_| view.pasting)
            .and_then(|c| Some(c.objects.first()?.0.kind)),
        crate::paint_mode::active(app).is_some(),
    );
    view.pointer = view.pointer_over(ui).and_then(|p| {
        let at = view.ground_at(p, 0.0)?;
        Some(if placing { view.afloat_at(p, at) } else { at })
    });
    view.readout_rect = None;
    if let Some(p) = view.pointer {
        let painter = ui.painter_at(view.rect);
        let mut text = format!("{:.2}, {:.2}, {:.2}", p.x, p.y, p.z);
        // The tile there (Aurora names a selected tile's model in its
        // status bar), and the tile selected, if it is one.
        let there = view.model.as_ref().and_then(|m| tile_of(p, m.width, m.height));
        if let Some(tile) = there.and_then(|(column, row)| view.tile_named(column, row)) {
            text.push_str(&format!("   {tile}"));
        }
        if let [(column, row)] = view.tile_selection[..]
            && let Some(tile) = view.tile_named(column, row)
        {
            text.push_str(&format!("   selected: {tile}"));
        }
        // (With Traps on, the trap of the door or placeable the pointer is
        // on, in the trap's color.)
        let trap = view
            .overlay(view.traps)
            .then(|| view.trap_under(app.game.as_deref()?, view.pointer_over(ui)?))
            .flatten();
        let font = egui::FontId::monospace(12.0);
        let at = view.rect.left_bottom() + egui::vec2(8.0, -8.0);
        // (Cut short before the map at the bottom right, where the view is
        // too narrow for both: as the map was drawn last frame.)
        let room = view.map_rect.map_or(f32::INFINITY, |m| m.left() - READOUT_GAP - at.x);
        let line = |text: String, color: Color32| {
            let mut job = egui::text::LayoutJob::simple_singleline(text, font.clone(), color);
            job.wrap = egui::text::TextWrapping::truncate_at_width(room.max(0.0));
            painter.layout_job(job)
        };
        let galley = line(text, Color32::WHITE);
        let mut bg = Rect::from_min_size(
            at - egui::vec2(3.0, galley.size().y + 2.0),
            galley.size() + egui::vec2(6.0, 4.0),
        );
        // (The trap on a line of its own above, so that the tile's name
        // does not push it off the view; in short where the long one does
        // not fit, cut short after that.)
        let trap = trap.map(|t| {
            let long = line(t.long(), TRAP_COLOR);
            if long.elided { line(t.short(), TRAP_COLOR) } else { long }
        });
        if let Some(trap) = &trap {
            let size = trap.size() + egui::vec2(6.0, 2.0);
            bg = bg.union(Rect::from_min_size(bg.left_top() - egui::vec2(0.0, size.y), size));
        }
        painter.rect_filled(bg, 3.0, Color32::from_black_alpha(140));
        view.readout_rect = Some(bg);
        let top = at - egui::vec2(0.0, galley.size().y);
        if let Some(trap) = trap {
            painter.galley(top - egui::vec2(0.0, trap.size().y), trap, TRAP_COLOR);
        }
        painter.galley(top, galley, Color32::WHITE);
    }
    walkmesh_overlay(app, ui, view);
    object_walkmesh_overlay(app, ui, view);
    crate::terrain_mode::overlay(app, ui, view);
    if view.read_only.is_none() {
        crate::paint_mode::overlay(app, ui, view);
    }
    crate::tile_select::overlay(ui, view, app.tile_clip.as_ref());
    crate::tile_select::refused_overlay(ui, view);
    crate::tile_heights::overlay(app, ui, view);
    // Tiles animate: keep drawing while the view is on screen, when their
    // next step is due; while the window has the focus (behind another
    // program's, the picture is kept as it is, until a frame comes or the
    // window is gone back to: a toolset left open drew 25 pictures a
    // second that no one looked at, an integrated GPU's every moment).
    if animates_now(ui, app.settings.animate_unfocused, view.drawn.is_some(), pending) {
        let step = view.animation_step();
        let due = view.drawn.as_ref().map_or(0.0, |(_, at)| step - (view.time - at) as f32);
        // (Due already, or the clock odd: at once.)
        match crate::jobs::wait(f64::from(due.min(1.0))) {
            Some(after) => ui.ctx().request_repaint_after(after),
            None => ui.ctx().request_repaint(),
        }
    }
    // The compass and its buttons at the top right; the map last, over
    // the rest, and the pointer's there.
    tools::corner(app, ui, view);
    minimap_overlay(app, ui, view);
    // (The first-run card over it all, TB-8.)
    tour::card(app, ui, view);
    input(app, ui, view, &response);
}

/// The area tools and camera commands Quick Open lists while an area is
/// in front (the toolbar rework's TB-6; their keys are Options ›
/// Keyboard's Area group): each with whether it can run now.
pub(crate) fn palette_commands(app: &Moonglow) -> Vec<(crate::keys::Cmd, bool)> {
    use crate::keys::Cmd;
    let Some(view) = crate::commands::shown_area(app).and_then(|a| app.area_views.get(&a)) else {
        return Vec::new();
    };
    let editable = view.read_only.is_none();
    let selected = !view.selection.is_empty() || view.start_is_selected();
    vec![
        (Cmd::SelectObjects, true),
        (Cmd::SelectTiles, editable),
        (Cmd::PaintPlaceables, editable),
        (Cmd::Ruler, true),
        (Cmd::Terrain, editable),
        (Cmd::FocusSelection, selected),
        (Cmd::Overview, view.model.is_some()),
    ]
}

/// Runs a command of [`palette_commands`] on the area in front.
pub(crate) fn run_palette_command(app: &mut Moonglow, cmd: crate::keys::Cmd) {
    use crate::keys::Cmd;
    use tools::AreaTool;
    let Some(area) = crate::commands::shown_area(app) else { return };
    let Some(mut view) = app.area_views.remove(&area) else { return };
    match cmd {
        Cmd::SelectObjects => tools::choose(app, &mut view, AreaTool::Select),
        Cmd::SelectTiles => tools::toggle(app, &mut view, AreaTool::Tiles),
        Cmd::PaintPlaceables => tools::toggle(app, &mut view, AreaTool::Paint),
        Cmd::Ruler => tools::toggle(app, &mut view, AreaTool::Ruler),
        Cmd::Terrain => tools::choose(app, &mut view, AreaTool::Terrain),
        Cmd::FocusSelection => {
            focus_selection(app, &mut view);
        }
        Cmd::Overview => tools::view_whole_area(&mut view),
        _ => {}
    }
    app.area_views.insert(area, view);
}

/// Whether a 3D view's animations step now: while the window has the
/// focus or the builder keeps them going behind other windows (`always`:
/// Options › Area › Keep animating behind other windows), or its picture
/// is still to be drawn whole (`drawn` is false, or it waits for textures
/// or the game's programs: `pending`).
pub(crate) fn animates_now(ui: &egui::Ui, always: bool, drawn: bool, pending: bool) -> bool {
    !drawn || pending || always || ui.input(|i| i.focused)
}

/// The area's map in the view's bottom right corner (the Overlays
/// popover's Minimap), as the game's map draws it: where the camera looks (its
/// target, and the way it faces), and the objects selected. A click or a
/// drag on it moves the camera's target there.
fn minimap_overlay(app: &mut Moonglow, ui: &egui::Ui, view: &mut AreaView) {
    view.map_rect = None;
    if !view.overlay(view.minimap) {
        return;
    }
    let mut kept = view.map.take();
    let map = crate::minimap::of(app, ui.ctx(), view.area, &mut kept).cloned();
    view.map = kept;
    let Some(map) = map else { return };
    let mut side = (view.rect.width().min(view.rect.height()) * 0.3).clamp(80.0, MINIMAP_SIDE);
    // (At the bottom right, the Main board's place, under the compass and
    // its buttons: in a view too short for both, smaller, or not at all.)
    if let Some(corner) = view.corner_rect {
        let room = view.rect.bottom() - MINIMAP_INSET - (corner.bottom() + MINIMAP_INSET);
        if room < MINIMAP_LEAST {
            return;
        }
        side = side.min(room);
    }
    let corner = view.rect.right_bottom() - egui::vec2(MINIMAP_INSET, MINIMAP_INSET);
    let rect = map.placed(corner, side);
    let rect = rect.translate(egui::vec2(0.0, -rect.height()));
    let painter = ui.painter_at(view.rect);
    map.draw(&painter, rect);
    let map_painter = painter.with_clip_rect(rect);
    if let Some(model) = &view.model {
        for o in view.chosen(model) {
            let at = map.to_map(rect, o.position.truncate());
            map_painter.circle_filled(at, 2.5, Color32::YELLOW);
        }
    }
    if let Some(o) = view.orbit {
        let camera = o.camera();
        let at = map.to_map(rect, o.target.truncate());
        // The way it looks: from the target on, as far as the camera is
        // (a little at least).
        if let Some(ahead) = (camera.target - camera.eye).truncate().try_normalize() {
            let reach = (o.distance * 0.5).clamp(4.0, 40.0);
            let tip = map.to_map(rect, o.target.truncate() + ahead * reach);
            let wing = |turn: f32| {
                let d = Vec2::from_angle(turn).rotate(ahead);
                map.to_map(rect, o.target.truncate() + d * reach * 0.6)
            };
            let fill = Color32::from_rgba_unmultiplied(255, 255, 255, 50);
            let edge = Stroke::new(1.0, Color32::from_gray(230));
            let wedge = vec![at, wing(0.5), tip, wing(-0.5)];
            map_painter.add(egui::Shape::convex_polygon(wedge.clone(), fill, Stroke::NONE));
            outline(&map_painter, &wedge, edge);
        }
        map_painter.circle_filled(at, 3.5, Color32::WHITE);
        map_painter.circle_stroke(at, 3.5, Stroke::new(1.0, Color32::BLACK));
    }
    let id = ui.scope_id().with(("minimap", view.area));
    // (Not focusable: a click on the map leaves the keys to the view.)
    let r = ui.interact(rect, id, egui::Sense::CLICK | egui::Sense::DRAG);
    let r = r.on_hover_cursor(egui::CursorIcon::PointingHand);
    if (r.clicked() || r.dragged())
        && let Some(p) = r.interact_pointer_pos()
        && let Some(o) = view.orbit.as_mut()
    {
        let to = map.point_under(rect, p);
        let z = o.target.z;
        let ground = view.ground.as_ref().and_then(|g| g.height(to, z));
        o.target = to.extend(ground.unwrap_or(z));
        ui.ctx().request_repaint();
    }
    view.map_rect = Some(rect);
}

/// The longest side of the view's map, points (the Main board's 132).
const MINIMAP_SIDE: f32 = 132.0;
/// The room between the coordinates' line and the map, points.
const READOUT_GAP: f32 = 8.0;
/// The least room the map is drawn in, points (under the compass).
const MINIMAP_LEAST: f32 = 40.0;
/// How far the map is from the view's edges (its frame 2 more out).
const MINIMAP_INSET: f32 = 10.0;

/// Puts points on screen as [`AreaView::screen_pos`] does
/// ([`AreaView::projector`]).
#[derive(Clone, Copy)]
struct Projector {
    matrix: glam::Mat4,
    near: f32,
    rect: Rect,
}

impl Projector {
    fn at(&self, p: Vec3) -> Option<Pos2> {
        let at = mg_area::pick::project_by(self.matrix, self.near, p)?;
        Some(self.rect.min + egui::vec2(at.x * self.rect.width(), at.y * self.rect.height()))
    }
}

/// How far a point is from the eye along the view, less the near
/// plane's distance, as `mg_area::pick::depth` has it.
struct NearDepth {
    eye: Vec3,
    ahead: Vec3,
    near: f32,
}

impl NearDepth {
    fn of(camera: &Camera) -> NearDepth {
        let to_target = camera.target - camera.eye;
        NearDepth {
            eye: camera.eye,
            ahead: to_target / to_target.length().max(1e-6),
            near: camera.near,
        }
    }

    fn of_point(&self, p: Vec3) -> f32 {
        (p - self.eye).dot(self.ahead) - self.near
    }
}

/// A triangle on screen, as [`AreaView::screen_polygon`] puts it there
/// (cut at the near plane: up to four corners, and how many), without
/// cutting one wholly in front of the eye.
fn face_on_screen(
    view: &AreaView,
    depth: &NearDepth,
    to_screen: &Projector,
    corners: [Vec3; 3],
) -> ([Pos2; 4], usize) {
    let mut points = [Pos2::ZERO; 4];
    let mut count = 0;
    if corners.iter().all(|&c| depth.of_point(c) >= 0.0) {
        for p in corners.into_iter().filter_map(|c| to_screen.at(c)) {
            points[count] = p;
            count += 1;
        }
    } else {
        // (Cut where it passes behind the eye: not left out whole.)
        for p in view.screen_polygon(&corners, None).into_iter().take(points.len()) {
            points[count] = p;
            count += 1;
        }
    }
    (points, count)
}

/// Whether points on screen all lie beyond one side of `rect` (a shape
/// with those corners is wholly out of it).
pub(crate) fn beside(points: &[Pos2], rect: Rect) -> bool {
    points.iter().all(|p| p.x < rect.min.x)
        || points.iter().all(|p| p.x > rect.max.x)
        || points.iter().all(|p| p.y < rect.min.y)
        || points.iter().all(|p| p.y > rect.max.y)
}

/// What a walkmesh overlay's mesh was made for: the camera (its matrix
/// and near plane), the view's rect and the area as read
/// ([`AreaView::overlay_generation`]). The same again: the mesh is kept.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct OverlayKey {
    matrix: glam::Mat4,
    near: f32,
    rect: Rect,
    generation: u64,
}

impl OverlayKey {
    pub(crate) fn of(view: &AreaView) -> Option<OverlayKey> {
        let to_screen = view.projector()?;
        Some(OverlayKey {
            matrix: to_screen.matrix,
            near: to_screen.near,
            rect: to_screen.rect,
            generation: view.overlay_generation,
        })
    }
}

/// How high above the ground an object being moved stood as its drag
/// began (`None`: over no floor of its own, [`lift_over`]), and the
/// object (kind, index) it was for ([`AreaView::lifts`]).
type Lift = ((ObjectKind, usize), Option<f32>);

/// What the selected tiles' outlines were made for: the area as read
/// ([`AreaView::overlay_generation`]), the workspace's revision it was
/// read at and the tiles.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TileLinesKey {
    pub(crate) generation: u64,
    pub(crate) revision: Option<u64>,
    pub(crate) tiles: Vec<(u32, u32)>,
}

/// The selected tiles' outlines a picture is drawn with: the same lines
/// are the same at once (a pointer, kept while their key rests).
#[derive(Debug, Clone)]
pub(crate) struct TileLines(pub(crate) std::sync::Arc<[[Vec3; 2]]>);

impl PartialEq for TileLines {
    fn eq(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.0, &other.0) || self.0[..] == other.0[..]
    }
}

/// What the objects' walkmesh overlay was made for: as [`OverlayKey`],
/// and the selection, the kinds shown and the stamp of faces Bake Walkmesh
/// to Transform shows.
#[derive(Clone, Debug, PartialEq)]
struct ObjectOverlayKey {
    at: OverlayKey,
    selection: Vec<(ObjectKind, usize)>,
    show: [bool; 9],
    baked: Option<u64>,
}

/// The ground's walkmesh over the view: walkable faces (surfacemat.2da
/// `Walk`) green, the others red. (Every face of a large area, made
/// again only when the camera, the view's rect or the area changes, and
/// kept while they rest: a tile wholly out of the view is passed by,
/// and a face wholly in front of the eye is put on screen without being
/// cut, as [`AreaView::screen_polygon`] would leave it.)
fn walkmesh_overlay(app: &Moonglow, ui: &egui::Ui, view: &mut AreaView) {
    // (Whatever the Overlays switch: Walkmesh is a button of its own, BR91.)
    if !view.walkmesh {
        return;
    }
    view.read_walkable(app);
    let Some(key) = OverlayKey::of(view) else { return };
    if let Some(overlay) = &view.walk_mesh
        && overlay.key == key
    {
        ui.painter_at(view.rect).add(egui::Shape::Mesh(overlay.mesh.clone()));
        return;
    }
    let (Some(ground), Some(walkable), Some(camera), Some(to_screen)) =
        (view.ground.as_ref(), view.walkable.as_ref(), view.camera(), view.projector())
    else {
        return;
    };
    let mut overlay = view
        .walk_mesh
        .take()
        .filter(|old| old.key.generation == key.generation)
        .unwrap_or_else(|| walk_overlay::Overlay::new(key, ground.tiles(), walkable));
    overlay.key = key;
    overlay.project(view, &NearDepth::of(&camera), &to_screen);
    view.overlay_builds[0] += 1;
    ui.painter_at(view.rect).add(egui::Shape::Mesh(overlay.mesh.clone()));
    view.walk_mesh = Some(overlay);
}

/// Where a placed sound may play from (the Sound Ranges switch), if its
/// place is random: a rectangle about where it stands, its ranges wide,
/// as Aurora draws it; the selection's brighter. Its distances are drawn
/// in the picture, hidden by what stands in front of them
/// ([`sound_range_shapes`]).
fn sound_range_overlay(
    ui: &egui::Ui,
    view: &AreaView,
    shown: &AreaModel,
    sound_ranges: &[SoundRange],
) {
    if sound_ranges.is_empty()
        || !view.overlay(view.sound_ranges)
        || !view.show[ObjectKind::Sound.index()]
    {
        return;
    }
    let painter = ui.painter_at(view.rect);
    for range in sound_ranges {
        let Some(reach) = range.reach else { continue };
        let o = view
            .places
            .get(&(ObjectKind::Sound, range.index))
            .and_then(|&at| shown.objects.get(at))
            .filter(|o| o.kind == ObjectKind::Sound && o.index == range.index)
            .or_else(|| shown.object(ObjectKind::Sound, range.index));
        let Some(o) = o else { continue };
        let alpha = if range.chosen { 255 } else { 150 };
        let stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(240, 150, 60, alpha));
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(x, y)| o.position + Vec3::new(x * reach.x, y * reach.y, 0.0));
        for k in 0..4 {
            if let Some(line) = view.screen_segment(corners[k], corners[(k + 1) % 4]) {
                painter.line_segment(line, stroke);
            }
        }
    }
}

/// The positional sounds whose distances Sound Ranges draws (none while
/// it is off or the sounds are hidden), read from the area's GIT, in its
/// list's order; kept while the workspace's revision and the selection
/// stay as they were (an area of 317 sounds was read every frame).
fn sound_ranges_of(app: &mut Moonglow, view: &mut AreaView) -> std::sync::Arc<Vec<SoundRange>> {
    if !view.overlay(view.sound_ranges) || !view.show[ObjectKind::Sound.index()] {
        return std::sync::Arc::new(Vec::new());
    }
    let Some(ws) = app.ws.as_mut() else { return std::sync::Arc::new(Vec::new()) };
    let revision = ws.revision();
    if let Some(((at, selection), ranges)) = &view.sound_ranges_kept
        && *at == revision
        && *selection == view.selection
    {
        return ranges.clone();
    }
    let key = (revision, view.selection.clone());
    let chosen = view.selected_set();
    let Ok(doc) = ws.doc(&view.git()) else { return std::sync::Arc::new(Vec::new()) };
    let list = doc.root.list(ObjectKind::Sound.list()).unwrap_or(&[]);
    let ranges: std::sync::Arc<Vec<SoundRange>> = std::sync::Arc::new(
        (list.iter().enumerate())
            .filter_map(|(index, raw)| {
                let s = crate::area_audio::PlacedSound::from_git(raw);
                s.positional.then(|| SoundRange {
                    index,
                    min: s.min_distance,
                    max: s.max_distance,
                    reach: random_reach(raw),
                    chosen: chosen.contains(&(ObjectKind::Sound, index)),
                })
            })
            .collect(),
    );
    view.sound_ranges_kept = Some((key, ranges.clone()));
    ranges
}

/// Sound Ranges in the picture, as Aurora draws them (captured
/// 2026-10-29: a sound of distances 3 and 12, from above and pitched):
/// about each positional sound a dotted sphere of its `MinDistance` (full
/// volume inside) and one of its `MaxDistance` (silent outside), and a
/// level circle at its height of the `MaxDistance`; the selection's
/// brighter. Lines of the scene, so the ground and what stands in front
/// hide them (the spheres' lower halves go under the floor); each
/// sphere's rings have as many dots as its size on the picture calls for
/// (the picture's size in pixels), and those wholly out of the picture
/// are left out. Each a copy of a sphere or circle of that many dots
/// ([`sound_shapes`]): an area of hundreds of sounds is a hundred
/// thousand dashes, which the GPU keeps (sent each frame, they were most
/// of a frame's time).
fn sound_range_shapes(
    placed: &[(usize, Vec3)],
    ranges: &[SoundRange],
    camera: &mg_render::Camera,
    (width, height): (f32, f32),
) -> Vec<mg_render::LineShape> {
    if ranges.is_empty() {
        return Vec::new();
    }
    let (spheres, circles) = sound_shapes();
    let mut sphere_copies = vec![Vec::new(); spheres.len()];
    let mut circle_copies = vec![Vec::new(); circles.len()];
    // (Pixels a metre is across at a metre from the eye.)
    let tan_y = (camera.fov_y / 2.0).tan();
    let tan_x = tan_y * width / height.max(1.0);
    let per_metre = height / 2.0 / tan_y;
    let view = camera.view();
    // Whether a sphere is out of the picture (wholly beside, above, below
    // or behind it): none of it drawn.
    let out_of_sight = |centre: Vec3, radius: f32| {
        let p = view.transform_point3(centre);
        let depth = -p.z;
        let beside =
            |along: f32, tan: f32| along.abs() > depth * tan + radius * (1.0 + tan * tan).sqrt();
        depth < -radius || beside(p.x, tan_x) || beside(p.y, tan_y)
    };
    // (`ranges` are in the GIT's order, as [`sound_ranges_of`] reads
    // them: each found by its index without a map made each frame.)
    for &(index, position) in placed {
        let Ok(at) = ranges.binary_search_by_key(&index, |r| r.index) else { continue };
        let range = &ranges[at];
        if out_of_sight(position, range.min.max(range.max)) {
            continue;
        }
        let alpha = if range.chosen { 1.0 } else { 0.8 };
        let color = [240.0 / 255.0, 220.0 / 255.0, 80.0 / 255.0, alpha];
        // A ring's length on the picture, in pixels, at its nearest.
        let across = |radius: f32| {
            let far = (position.distance(camera.eye) - radius).max(0.5);
            std::f32::consts::TAU * radius * per_metre / far
        };
        for radius in [range.min, range.max] {
            if radius <= 0.0 {
                continue;
            }
            let dots = ((across(radius) / 18.0) as usize).clamp(SPHERE_DOTS.0, SPHERE_DOTS.1);
            let copy = mg_render::LineCopy { offset: position, scale: radius, color };
            sphere_copies[dots - SPHERE_DOTS.0].push(copy);
        }
        if range.max > 0.0 {
            let steps = ((across(range.max) / 10.0) as usize).clamp(CIRCLE_STEPS.0, CIRCLE_STEPS.1);
            let copy = mg_render::LineCopy { offset: position, scale: range.max, color };
            circle_copies[steps - CIRCLE_STEPS.0].push(copy);
        }
    }
    let shapes = spheres.iter().zip(sphere_copies).chain(circles.iter().zip(circle_copies));
    shapes
        .filter(|(_, copies)| !copies.is_empty())
        .map(|(lines, copies)| mg_render::LineShape { lines: lines.clone(), copies })
        .collect()
}

/// The dots a ring of a Sound Ranges sphere has, fewest and most.
const SPHERE_DOTS: (usize, usize) = (8, 32);
/// The steps of a Sound Ranges circle, fewest and most.
const CIRCLE_STEPS: (usize, usize) = (16, 64);

/// Sound Ranges' shapes, made once: a sphere a metre across about the
/// origin ([`sound_sphere`]) for each number of dots a ring
/// ([`SPHERE_DOTS`]), and a circle ([`sound_circle`]) for each number of
/// steps ([`CIRCLE_STEPS`]); each sound's are copies of them, moved to it
/// and scaled to its distance.
#[allow(clippy::type_complexity)]
fn sound_shapes() -> &'static (Vec<std::sync::Arc<[[Vec3; 2]]>>, Vec<std::sync::Arc<[[Vec3; 2]]>>) {
    static SHAPES: std::sync::OnceLock<(
        Vec<std::sync::Arc<[[Vec3; 2]]>>,
        Vec<std::sync::Arc<[[Vec3; 2]]>>,
    )> = std::sync::OnceLock::new();
    SHAPES.get_or_init(|| {
        let spheres = (SPHERE_DOTS.0..=SPHERE_DOTS.1)
            .map(|dots| sound_sphere(Vec3::ZERO, 1.0, dots).into())
            .collect();
        let circles = (CIRCLE_STEPS.0..=CIRCLE_STEPS.1)
            .map(|steps| {
                let points = sound_circle(Vec3::ZERO, 1.0, steps);
                (0..points.len()).map(|k| [points[k], points[(k + 1) % points.len()]]).collect()
            })
            .collect();
        (spheres, circles)
    })
}

/// How far east or west and north or south of itself a placed sound may
/// play, if its position is random: half its `RandomRangeX` and
/// `RandomRangeY`, which are the rectangle's width and depth, as Aurora
/// draws it (captured 2026-10-29: a sound of 6 and 2 has a rectangle 6 m
/// by 2 about it).
fn random_reach(sound: &mg_gff::Struct) -> Option<glam::Vec2> {
    let reach = glam::Vec2::new(
        sound.float("RandomRangeX").unwrap_or(0.0),
        sound.float("RandomRangeY").unwrap_or(0.0),
    ) / 2.0;
    (sound.integer("RandomPosition").unwrap_or(0) != 0 && reach.max_element() > 0.0)
        .then_some(reach)
}

/// The dots of a sphere of `radius` about `centre`, as Sound Ranges draws
/// a distance, each a short dash along its ring: rings at three heights
/// (its middle and 45° above and below) and through its poles four
/// ways, `dots` a ring.
pub(crate) fn sound_sphere(centre: Vec3, radius: f32, dots: usize) -> Vec<[Vec3; 2]> {
    use std::f32::consts::{PI, TAU};
    let step = TAU / dots.max(1) as f32;
    // (A dash a third of the way to the next dot.)
    let dash = step / 3.0;
    let mut out = Vec::new();
    for latitude in [-45f32, 0.0, 45.0] {
        let (z, r) = (latitude.to_radians().sin() * radius, latitude.to_radians().cos() * radius);
        let at = |a: f32| centre + Vec3::new(a.cos() * r, a.sin() * r, z);
        out.extend((0..dots).map(|k| k as f32 * step).map(|a| [at(a), at(a + dash)]));
    }
    // (Each meridian a great circle through the poles.)
    for m in 0..4 {
        let along = m as f32 / 4.0 * PI;
        let (cx, cy) = (along.cos(), along.sin());
        let at = |a: f32| centre + Vec3::new(cx * a.cos(), cy * a.cos(), a.sin()) * radius;
        out.extend((0..dots).map(|k| k as f32 * step).map(|a| [at(a), at(a + dash)]));
    }
    out
}

/// The `points` points of a level circle around `centre`.
fn sound_circle(centre: Vec3, radius: f32, points: usize) -> Vec<Vec3> {
    (0..points)
        .map(|k| {
            let a = k as f32 / points as f32 * std::f32::consts::TAU;
            centre + Vec3::new(a.cos(), a.sin(), 0.0) * radius
        })
        .collect()
}

/// Placeables' and doors' walkmeshes over the view: placeables orange,
/// doors blue, the selection's brighter; and while Bake Walkmesh to
/// Transform is open on this area, the selection's as baked, green.
/// (Made again only when what it shows or the camera changes, as the
/// ground's is: [`ObjectOverlayKey`].)
fn object_walkmesh_overlay(app: &Moonglow, ui: &egui::Ui, view: &mut AreaView) {
    if !view.object_walkmesh {
        return;
    }
    let (Some(game), Some(model)) = (app.game.as_deref(), view.model.as_ref()) else { return };
    let Some(at) = OverlayKey::of(view) else { return };
    let baked_stamp = crate::bake_view::after_stamp(app, model, view.area);
    if let Some((kept, fill, edges)) = &view.object_walk_mesh
        && (kept.at, kept.show) == (at, view.show)
        && kept.selection == view.selection
        && kept.baked == baked_stamp
    {
        let painter = ui.painter_at(view.rect);
        painter.add(egui::Shape::Mesh(fill.clone()));
        painter.extend(edges.iter().cloned());
        return;
    }
    let (Some(camera), Some(to_screen)) = (view.camera(), view.projector()) else { return };
    let depth = NearDepth::of(&camera);
    let baked = crate::bake_view::after_faces(app, model, view.area);
    let key = ObjectOverlayKey {
        at,
        selection: view.selection.clone(),
        show: view.show,
        baked: baked_stamp,
    };
    if view.object_faces.is_none() {
        view.object_faces = Some(view.object_walks.faces(game, model));
    }
    let Some(faces) = view.object_faces.as_ref() else { return };
    let mut mesh = egui::Mesh::default();
    let mut edge_lines: Vec<([Pos2; 2], Stroke)> = Vec::new();
    let chosen = view.selected_set();
    let push_face = |mesh: &mut egui::Mesh,
                     edge_lines: &mut Vec<([Pos2; 2], Stroke)>,
                     points: &[Pos2],
                     fill_color: Color32,
                     edge_stroke: Stroke| {
        fan(mesh, points, fill_color);
        for k in 0..points.len() {
            edge_lines.push(([points[k], points[(k + 1) % points.len()]], edge_stroke));
        }
    };
    for (corners, object) in faces {
        let Some(o) = model.objects.get(*object) else { continue };
        if !view.show[o.kind.index()] {
            continue;
        }
        let lifted = corners.map(|c| c + Vec3::Z * 0.05);
        let (points, count) = face_on_screen(view, &depth, &to_screen, lifted);
        let points = &points[..count];
        if points.len() < 3 || beside(points, view.rect) {
            continue;
        }
        let (r, g, b) = if o.kind == ObjectKind::Door { (70, 140, 255) } else { (255, 150, 40) };
        let alpha = if chosen.contains(&(o.kind, o.index)) { 150 } else { 80 };
        push_face(
            &mut mesh,
            &mut edge_lines,
            points,
            egui::Color32::from_rgba_unmultiplied(r, g, b, alpha),
            Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(r, g, b, 200)),
        );
    }
    let green = crate::bake_view::after_color();
    let [gr, gg, gb, _] = green.to_array();
    let baked_fill = egui::Color32::from_rgba_unmultiplied(gr, gg, gb, 140);
    let baked_stroke = Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(gr, gg, gb, 230));
    for corners in baked {
        // (A little above the walkmesh as it is, to be seen over it.)
        let lifted = corners.map(|c| c + Vec3::Z * 0.08);
        let (points, count) = face_on_screen(view, &depth, &to_screen, lifted);
        let points = &points[..count];
        if points.len() < 3 || beside(points, view.rect) {
            continue;
        }
        push_face(&mut mesh, &mut edge_lines, points, baked_fill, baked_stroke);
    }
    let fill = std::sync::Arc::new(mesh);
    let edges = outlines(&edge_lines);
    let painter = ui.painter_at(view.rect);
    painter.add(egui::Shape::Mesh(fill.clone()));
    painter.extend(edges.iter().cloned());
    view.overlay_builds[1] += 1;
    view.object_walk_mesh = Some((key, fill, edges));
}

/// A header button with a menu behind it (Walkmesh, Shadows, unfolded
/// into the wide header): a click
/// is the button's own (`true` the first of the two returned), and
/// holding it a moment (0.35 s) or a right-click opens the menu, whose
/// release is no click; the menu, to show its choices in.
pub(crate) fn held_menu<'r>(ui: &egui::Ui, r: &'r egui::Response) -> (bool, egui::Popup<'r>) {
    // Held a moment: the choice opens, and the release is no click.
    let held_id = r.id.with("held-open");
    let was_held = ui.data(|d| d.get_temp::<bool>(held_id)).unwrap_or(false);
    let down = r.is_pointer_button_down_on();
    let long =
        down && ui.input(|i| i.pointer.press_start_time().is_some_and(|at| i.time - at > 0.35));
    if down {
        ui.ctx().request_repaint();
    }
    let open = (long && !was_held) || r.secondary_clicked();
    if open {
        ui.data_mut(|d| d.insert_temp(held_id, true));
    }
    let clicked = r.clicked() && !was_held && !open;
    // (The hold's release is a click outside the menu, which would close
    // it: kept open through it.)
    let released = !down && was_held;
    if released {
        ui.data_mut(|d| d.insert_temp(held_id, false));
    }
    let close = if released {
        egui::PopupCloseBehavior::IgnoreClicks
    } else {
        egui::PopupCloseBehavior::CloseOnClickOutside
    };
    // (Laid out as `Popup::menu` lays out a menu, its rows justified: each
    // as wide as the menu, their fills from edge to edge.)
    // (Its caller shows it with `show_menu` or `keyed_menu`, so that it scrolls where it
    // is taller than the window.)
    let menu = egui::Popup::from_response(r)
        .layout(egui::Layout::top_down_justified(egui::Align::Min))
        .open_memory(open.then_some(egui::SetOpenCommand::Bool(true)))
        .close_behavior(close);
    (clicked, menu)
}

/// The corners of the tile-sized square whose low corner is at tile
/// (`x`, `y`), at height `z`: round the square, from that corner.
pub(crate) fn tile_square(x: f32, y: f32, z: f32) -> [Vec3; 4] {
    [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
        .map(|(dx, dy)| Vec3::new((x + dx) * TILE_SIZE, (y + dy) * TILE_SIZE, z))
}

/// A closed outline over the view, each edge a line of its own. (As one
/// closed line, egui joins the edges with mitered corners, and a face or a
/// square seen nearly edge-on has corners so sharp that the joins shot
/// across the view: spikes from every placeable's walkmesh as the camera
/// turned, which a builder saw three times before the cause was found.)
pub(crate) fn outline(painter: &egui::Painter, points: &[Pos2], stroke: impl Into<Stroke>) {
    let stroke = stroke.into();
    for k in 0..points.len() {
        painter.line_segment([points[k], points[(k + 1) % points.len()]], stroke);
    }
}

/// Aurora's spawn point markers: Height 12 and Width 4 (tenths of a metre).
pub(crate) const SPAWN_MARKER: (u8, u8) = (12, 4);

/// What Options › Area adds over the view, the box of a blueprint about
/// to be placed (placed by the transform, in its own space), and whether
/// the handles take a press in the mode in hand.
#[derive(Clone)]
struct Marks {
    /// The trap being drawn, whether or not the Traps overlay is on.
    trap: Option<String>,
    /// A post over each encounter spawn point: its height and width (m).
    spawn_points: Option<(f32, f32)>,
    /// An arrow along each door's facing.
    door_arrows: bool,
    ghost_box: Option<(glam::Mat4, (Vec3, Vec3))>,
    /// The selected creature and its numbered waypoints, in walk order.
    walk_route: Vec<Vec3>,
    /// The alignment guides of what moves ([`alignment_guides`]).
    guides: Vec<guides::Guide>,
    /// Each copy being pasted: where its model stands and its box (none
    /// where the ghost isn't drawn).
    paste_boxes: Vec<(glam::Mat4, (Vec3, Vec3))>,
    /// The handles take a press here (lit under the pointer, named, a
    /// hand): [`PressTo::reaches_handles`].
    answers: bool,
    /// The start location as a press takes it (on the ground under it).
    press_start: Option<(Vec3, f32)>,
}

/// The width of a selected outline drawn in its own color (an
/// encounter's Outline color), over the dark edge: a point wider than an
/// outline unselected, so the selection shows by width and edge alone.
const OWN_SELECTED_WIDTH: f32 = 2.5;

/// Which objects of the selection `selection` are selected, by kind and
/// place (a set of 5,000 was hashed each frame a drag posed them).
pub(crate) type Chosen = [Vec<bool>; ObjectKind::ALL.len()];

pub(crate) fn chosen_of(selection: &[(ObjectKind, usize)]) -> Chosen {
    let mut chosen = Chosen::default();
    for &(kind, index) in selection {
        let of = &mut chosen[kind.index()];
        if of.len() <= index {
            of.resize(index + 1, false);
        }
        of[index] = true;
    }
    chosen
}

/// Whether an object of `kind` (of a kind shown) has a box: selected, or
/// a marker's where the scene does not draw it (`in_scene`). Not an
/// outline (drawn as it is), nor a waypoint or a store left undrawn,
/// which is an arrow over the view while it is not selected.
fn has_box(kind: ObjectKind, selected: bool, in_scene: bool) -> bool {
    !kind.has_outline() && (selected || (!in_scene && !kind.has_arrow()))
}

/// A marker's box's color, by its object's kind.
fn marker_color(kind: ObjectKind) -> Color32 {
    match kind {
        ObjectKind::Waypoint => Color32::from_rgb(90, 170, 255),
        ObjectKind::Sound => Color32::from_rgb(240, 220, 80),
        ObjectKind::Store => Color32::from_rgb(120, 220, 120),
        _ => Color32::from_rgb(230, 70, 70),
    }
}

/// The color the game draws a found trap in ("hostile": nwnplayer.ini's
/// `[Trap Colors] HostileColor=255,0,0`, a trapped placeable's name in
/// its popup `ff0101`; nwn.wiki's Colour Tokens and 1.69's notes): the
/// Traps overlay's boxes and its name in the readout.
/// The trap under the pointer, for its own line of the readout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrapReadout {
    /// traps.2da's TrapName (or its label, or the row).
    pub name: String,
    pub detect_dc: u8,
    pub disarm_dc: u8,
}

impl TrapReadout {
    /// "Trap: Holy Trap, Average · detect DC 20 · disarm DC 25".
    pub fn long(&self) -> String {
        format!("Trap: {} · detect DC {} · disarm DC {}", self.name, self.detect_dc, self.disarm_dc)
    }

    /// Where the long line does not fit: "Trap: Holy Trap, Average · DC 20 / 25".
    pub fn short(&self) -> String {
        format!("Trap: {} · DC {} / {}", self.name, self.detect_dc, self.disarm_dc)
    }
}

pub(crate) const TRAP_COLOR: Color32 = Color32::from_rgb(255, 0, 0);
const PLACEMENT_OUTLINE: Color32 = Color32::from_rgb(120, 230, 255);
const TRAP_OUTLINE: Color32 = Color32::from_rgb(230, 60, 60);

fn trap_name(game: &mg_rules::GameData, row: usize) -> String {
    let table = game.table("traps").ok();
    table
        .as_ref()
        .and_then(|t| {
            let tlk = t.get(row, "TrapName")?.parse::<u32>().ok()?;
            game.string(mg_core::StrRef(tlk))
        })
        .filter(|n| !n.trim().is_empty())
        .or_else(|| table.as_ref().and_then(|t| t.get(row, "Label")).map(str::to_string))
        .unwrap_or_else(|| format!("traps.2da row {row}"))
}

/// A trigger has no ghost. Read its type and trap name only when the
/// brush or module changes, including edits in an open Properties window.
#[derive(Debug)]
struct TrapBrush {
    key: ResKey,
    index: Option<usize>,
    revision: u64,
    label: Option<String>,
}

impl TrapBrush {
    fn label(app: &Moonglow, key: ResKey, index: Option<usize>) -> Option<String> {
        let stored;
        let doc = if let Some(doc) = app.ws.as_ref()?.loaded(&key) {
            doc
        } else {
            stored = crate::area_tools::blueprint(app, key)?;
            &stored
        };
        let trigger = match index {
            Some(i) => doc.root.list(ObjectKind::Trigger.list())?.get(i)?,
            None => &doc.root,
        };
        if trigger.integer("Type") != Some(2) {
            return None;
        }
        let row = trigger.integer("TrapType").and_then(|n| usize::try_from(n).ok());
        let Some(row) = row else { return Some("Trap".into()) };
        Some(format!("Trap: {}", trap_name(app.game.as_deref()?, row)))
    }

    fn at(
        app: &Moonglow,
        brush: &mut Option<Self>,
        key: ResKey,
        index: Option<usize>,
    ) -> Option<String> {
        let revision = app.ws.as_ref()?.revision();
        if brush.as_ref().is_none_or(|b| (b.key, b.index, b.revision) != (key, index, revision)) {
            *brush = Some(Self { key, index, revision, label: Self::label(app, key, index) });
        }
        brush.as_ref()?.label.clone()
    }
}

/// Which visible objects get boxes in addition to the usual markers.
#[derive(Clone, Copy)]
struct Lit<'a> {
    selection: &'a [(ObjectKind, usize)],
    show: [bool; 9],
    traps: bool,
    invisible_objects: bool,
}

/// The boxes of `shown`'s objects of the kinds shown that have one
/// ([`has_box`] or a matching overlay), for the picture
/// (`mg_render::Scene::boxes`): each round its model as `scene` draws
/// it, posed where `shown` has it; a marker's in its kind's color 1.5
/// points wide. Invisible Objects get light blue over a dark edge.
/// Those selected use the selection's color over a dark edge, as the
/// handles have them (`colors`); a trapped one not
/// selected the same in [`TRAP_COLOR`]; drawn after the markers' (their
/// lines over them), the selection's last. `ppp`: so many of the
/// picture's pixels a point; every line at least a pixel wide, the dark
/// edge two wider than the line.
fn object_boxes(
    scene: &AreaScene,
    shown: &AreaModel,
    lit: Lit,
    colors: &handles::Colors,
    ppp: f32,
) -> Vec<mg_render::BoxCopy> {
    let Lit { selection, show, traps, invisible_objects } = lit;
    // (At least a pixel of the picture wide: under one the renderer draws
    // a pixel that much fainter, and at a lower Area view resolution the
    // boxes faded. The owner's ruling of 26 November.)
    let stroke = |s: Stroke| {
        let color = s.color.to_srgba_unmultiplied().map(|c| f32::from(c) / 255.0);
        mg_render::BoxStroke { width: (s.width * ppp).max(1.0), color }
    };
    let (edge, line) = handles::box_strokes(colors);
    let (mut edge, line) = (stroke(edge), stroke(line));
    // (The dark edge a pixel wider than the line on each side, however
    // small the picture: it shows either side of it.)
    edge.width = edge.width.max(line.width + 2.0);
    let trap_line = mg_render::BoxStroke {
        color: TRAP_COLOR.to_srgba_unmultiplied().map(|c| f32::from(c) / 255.0),
        ..line
    };
    let invisible_line = stroke(Stroke::new(1.5, PLACEMENT_OUTLINE));
    let chosen = chosen_of(selection);
    let (mut markers, mut selected) = (Vec::new(), Vec::with_capacity(selection.len()));
    let mut trapped = Vec::new();
    for (i, o) in shown.objects.iter().enumerate() {
        if !show[o.kind.index()] {
            continue;
        }
        let picked = chosen[o.kind.index()].get(o.index).copied().unwrap_or(false);
        let trap = traps && o.trap.is_some();
        // Check the resolved models. A hak can move either appearance to
        // another row. Lights and effects can have no visible mesh, too.
        let invisible = invisible_objects
            && o.kind == ObjectKind::Placeable
            && o.preview.as_ref().is_some_and(|p| {
                let model = &p.base.model;
                model.eq_ignore_ascii_case("plc_u02") || model.eq_ignore_ascii_case("plc_inv")
            });
        if !invisible && !trap && !has_box(o.kind, picked, scene.draws(shown, i)) {
            continue;
        }
        let (min, max) = scene.bounds(shown, i);
        let transform = o.model_transform()
            * glam::Mat4::from_translation(min)
            * glam::Mat4::from_scale(max - min);
        // (Nowhere to draw one placed at no number, from a GIT's broken
        // values: and a box unequal to itself would draw the picture
        // again every frame, its key never the same.)
        if !transform.is_finite() {
            continue;
        }
        if picked {
            selected.push(mg_render::BoxCopy { transform, line, edge: Some(edge) });
        } else if trap {
            trapped.push(mg_render::BoxCopy { transform, line: trap_line, edge: Some(edge) });
        } else if invisible {
            markers.push(mg_render::BoxCopy { transform, line: invisible_line, edge: Some(edge) });
        } else {
            let line = stroke(Stroke::new(1.5, marker_color(o.kind)));
            markers.push(mg_render::BoxCopy { transform, line, edge: None });
        }
    }
    markers.extend(trapped);
    markers.extend(selected);
    markers
}

/// The alignment guides of what moves now (Alignment guides, in the
/// header's Overlays): a placeable or door dragged (moved, slid along an
/// arrow or raised: the first selected, the one snapping moves, when
/// several are), else the blueprint about to be placed (its ghost), else
/// the first placeable or door being pasted. Lined up with the
/// placeables and doors shown within [`guides::REACH`] whose middles
/// are in the view, the selection's own left out; level marks only while
/// it is raised. Nothing while nothing moves: the area's objects are
/// looked at only then, each by its place before its box.
fn alignment_guides(
    view: &AreaView,
    shown: &AreaModel,
    ghost: Option<&mg_area::AreaObject>,
    ghost_box: Option<(glam::Mat4, (Vec3, Vec3))>,
    pasted: &[mg_area::AreaObject],
    paste_boxes: &[(glam::Mat4, (Vec3, Vec3))],
) -> Vec<guides::Guide> {
    use guides::GuideBox;
    let Some(scene) = view.scene.as_ref().filter(|_| view.overlay(view.align_guides)) else {
        return Vec::new();
    };
    let lines_up = |kind: ObjectKind| matches!(kind, ObjectKind::Placeable | ObjectKind::Door);
    let boxed = |(transform, bounds): (glam::Mat4, (Vec3, Vec3))| GuideBox { transform, bounds };
    let dragged = match view.drag {
        Some(Drag::Move { .. }) => Some(false),
        Some(Drag::Slide { axis, .. }) => Some(axis == 2),
        Some(Drag::Lift { .. }) => Some(true),
        _ => None,
    };
    let mut chosen = None;
    let mover = if let Some(level) = dragged {
        let first = view.selection.first().and_then(|&(k, i)| view.place_in(shown, k, i));
        chosen = Some(chosen_of(&view.selection));
        first.filter(|&i| lines_up(shown.objects[i].kind)).map(|i| {
            let b = boxed((shown.objects[i].model_transform(), scene.bounds(shown, i)));
            (b, level)
        })
    } else if let Some(b) = ghost_box.filter(|_| ghost.is_some_and(|o| lines_up(o.kind))) {
        Some((boxed(b), false))
    } else {
        let first = pasted.iter().position(|o| lines_up(o.kind));
        first.and_then(|k| paste_boxes.get(k)).map(|&b| (boxed(b), false))
    };
    let Some((mover, level)) = mover else { return Vec::new() };
    let at = mover.transform.w_axis.truncate();
    // (Four points across the view at its distance, in meters: a meter
    // to the camera's right, which the view does not foreshorten.)
    let right = view.camera().map(|c| (c.target - c.eye).cross(Vec3::Z).normalize_or_zero());
    let right = right.filter(|r| *r != Vec3::ZERO).unwrap_or(Vec3::X);
    let across = view.screen_pos(at).zip(view.screen_pos(at + right)).map(|(a, b)| a.distance(b));
    let tolerance = guides::tolerance(across.unwrap_or(0.0));
    let reach = guides::REACH * guides::REACH;
    let others = (shown.objects.iter().enumerate())
        .filter(|(_, o)| lines_up(o.kind) && view.show[o.kind.index()])
        .filter(|(_, o)| (o.position - at).truncate().length_squared() <= reach)
        .filter(|(_, o)| {
            let picked = chosen.as_ref().map(|c| &c[o.kind.index()]);
            !picked.is_some_and(|c| c.get(o.index).copied().unwrap_or(false))
        })
        .filter_map(|(i, o)| {
            let b = boxed((o.model_transform(), scene.bounds(shown, i)));
            let (min, max) = b.bounds;
            let middle = b.transform.transform_point3((min + max) * 0.5);
            let seen = view.screen_pos(middle).is_some_and(|p| view.rect.contains(p));
            seen.then_some(((o.kind, o.index), b))
        });
    guides::find(&mover, others, tolerance, level)
}

/// Aurora matches the complete tag, including case. Compare the GIT bytes directly:
/// different game-codepage tags can look identical after lossy UTF-8 decoding.
/// A number beyond the list length cannot be reached without a gap.
fn walk_indices(tag: &[u8], waypoints: &[mg_gff::Struct]) -> impl Iterator<Item = usize> {
    let prefix = [b"WP_".as_slice(), tag, b"_"].concat();
    let mut order = vec![None; waypoints.len()];
    for (i, point) in waypoints.iter().enumerate() {
        let Some(digits) =
            point.string("Tag").and_then(|name| name.strip_prefix(prefix.as_slice()))
        else {
            continue;
        };
        // Only 01, 02, ... 09, 10, ... 99, 100, ... in the exact case.
        if digits.len() < 2
            || (digits.len() > 2 && digits[0] == b'0')
            || !digits[0].is_ascii_digit()
        {
            continue;
        }
        if let Some(n) = std::str::from_utf8(digits).ok().and_then(|s| s.parse::<usize>().ok())
            && (1..=order.len()).contains(&n)
        {
            // Aurora uses the first in the area's waypoint list for a duplicate.
            order[n - 1].get_or_insert(i);
        }
    }
    order.into_iter().map_while(std::convert::identity)
}

/// Take the positions from the model being shown, including an ongoing drag.
fn walk_route(app: &Moonglow, view: &AreaView, shown: &AreaModel) -> Vec<Vec3> {
    use ObjectKind::{Creature, Waypoint};
    let [(Creature, index)] = *view.selection.as_slice() else { return Vec::new() };
    if !view.show[Creature.index()] || !view.show[Waypoint.index()] {
        return Vec::new();
    }
    let Some(git) = app.ws.as_ref().and_then(|ws| ws.loaded(&view.git())) else {
        return Vec::new();
    };
    let Some(tag) =
        git.root.list(Creature.list()).and_then(|l| l.get(index)).and_then(|c| c.string("Tag"))
    else {
        return Vec::new();
    };
    let Some(points) = git.root.list(Waypoint.list()) else { return Vec::new() };
    let position = |k, i| view.place_in(shown, k, i).map(|at| shown.objects[at].position);
    let Some(start) = position(Creature, index) else { return Vec::new() };
    let mut route = Vec::new();
    for i in walk_indices(tag, points) {
        let Some(point) = position(Waypoint, i) else { break };
        if route.is_empty() {
            route.push(start);
        }
        route.push(point);
    }
    route
}

/// Draw the creature's numbered waypoints in order, under the edit handles.
/// Project each leg separately. A point behind the camera can have a visible
/// leg on either side of it, with no line between the two clipped ends.
fn walk_guide(
    canvas: &mut handles::Canvas,
    rect: Rect,
    route: &[Vec3],
    segment: &dyn Fn(Vec3, Vec3) -> Option<[Pos2; 2]>,
) {
    for leg in route.windows(2) {
        let Some([a, b]) = segment(leg[0], leg[1]) else { continue };
        // The segment is already cut at the near plane. Keep a crossing
        // even when both ends are outside. The area painter clips it.
        let length_sq = a.distance_sq(b);
        if length_sq.is_finite() && length_sq > 0.0 && rect.intersects(Rect::from_two_pos(a, b)) {
            canvas.path(vec![a, b], false, 1.25, Color32::from_gray(230), 1.0, handles::Lay::Back);
        }
    }
}

/// The alignment guides over the view, in `color` over the handles' dark
/// edge (under the handles): an edge's or a middle's line through both
/// boxes, with a dot at each end of the other's edge; a level mark a
/// dashed line between the two bases, with a dot on the other's.
/// `segment`: a line in the world on the screen, as `overlays` cuts it.
fn guide_lines(
    canvas: &mut handles::Canvas,
    guides: &[guides::Guide],
    color: Color32,
    segment: &dyn Fn(Vec3, Vec3) -> Option<[Pos2; 2]>,
) {
    use handles::Lay;
    for g in guides {
        let Some([a, b]) = segment(g.line.0, g.line.1) else { continue };
        if g.kind == guides::GuideKind::Level {
            let (length, dash) = (a.distance(b), GUIDE_DASH);
            let mut s = 0.0;
            while s < length {
                let e = (s + dash).min(length);
                canvas.path(
                    vec![a.lerp(b, s / length), a.lerp(b, e / length)],
                    false,
                    1.5,
                    color,
                    1.0,
                    Lay::Back,
                );
                s += dash * 2.0;
            }
        } else {
            canvas.path(vec![a, b], false, 1.5, color, 1.0, Lay::Back);
        }
        for &m in &g.marks {
            if let Some([p, _]) = segment(m, m) {
                canvas.dot(p, GUIDE_DOT, color, 1.0, Lay::Back);
            }
        }
    }
}

/// An alignment guide's dashes (and the gaps between them) and its dots'
/// radius, points.
const GUIDE_DASH: f32 = 6.0;
const GUIDE_DOT: f32 = 2.5;

/// Markers for objects without models, outlines, the grid, the start
/// location and the selection, drawn over the view.
fn overlays(
    ui: &egui::Ui,
    view: &AreaView,
    shown: &AreaModel,
    start: Option<(Vec3, f32)>,
    clip: Option<&ObjectClip>,
    door_brush: bool,
    marks: Marks,
) {
    let painter = ui.painter_at(view.rect);
    let at = |p: Vec3| view.screen_pos(p);
    // Where the pointer is over the view itself, not over a window in
    // front of it: what follows the pointer (a paste's outlines, the door
    // hooks, an outline's next edge) and the handles lit under it go by
    // this, as the see-through copies do. (Each asked the pointer on its
    // own: a paste's boxes showed under a window where its copies did
    // not.)
    let hover = view.pointer_over(ui);
    // The handles' look (the kit's handle tokens, one value in both
    // themes) and what is painted over the boxes, in its layers.
    let t = mg_uikit::tokens(ui.ctx());
    let colors = handles::Colors::of(&t);
    let mut canvas = handles::Canvas::new(colors.edge);
    // The handle under the pointer, as a press there would take it (where
    // the mode in hand leaves presses to the objects, `answers`), and
    // which are lit: it, or what a drag holds.
    let modifiers = ui.input(|i| i.modifiers);
    let spawn_markers = marks.spawn_points.is_some();
    let under = hover
        .filter(|_| marks.answers && view.drag.is_none())
        .and_then(|p| view.handle_under(p, modifiers, spawn_markers, marks.press_start));
    let lit = handles::Lit::held(view.drag).or(under.map(handles::Lit::One));
    // (A line is cut where it passes behind the eye, as
    // `AreaView::screen_segment` cuts it: the camera worked out once for
    // the thousands of lines of a large selection.)
    let (camera, to_screen) = (view.camera(), view.projector());
    let segment = |a: Vec3, b: Vec3| {
        let (camera, to_screen) = (camera.as_ref()?, to_screen?);
        let (a, b) = mg_area::pick::clip_segment(camera, a, b, camera.near)?;
        Some([to_screen.at(a)?, to_screen.at(b)?])
    };
    walk_guide(&mut canvas, view.rect, &marks.walk_route, &segment);
    let line = |a: Vec3, b: Vec3, stroke: Stroke| {
        if let Some(points) = segment(a, b) {
            painter.line_segment(points, stroke);
        }
    };
    let scene = view.scene.as_ref();
    let chosen = chosen_of(&view.selection);
    for (i, o) in shown.objects.iter().enumerate() {
        if !view.show[o.kind.index()] {
            continue;
        }
        let selected = chosen[o.kind.index()].get(o.index).copied().unwrap_or(false);
        // (Selected, an outline and its spawn points are in the
        // selection's color over the handles' dark edge.)
        let highlight = Stroke::new(1.5, colors.turn.0);
        if o.kind.has_outline() {
            // Encounters orange; triggers green, area transitions blue,
            // traps red; or the outline's own color (an encounter's
            // Outline color, `MG_OutlineColor`).
            let own = o.outline_color.map(|[r, g, b]| Color32::from_rgb(r, g, b));
            let color = match (own, o.kind, o.trigger_type) {
                (Some(c), _, _) => c,
                (_, ObjectKind::Encounter, _) => {
                    let [r, g, b] = crate::blueprint::ENCOUNTER_OUTLINE;
                    Color32::from_rgb(r, g, b)
                }
                (_, _, 1) => Color32::from_rgb(80, 150, 255),
                (_, _, 2) => TRAP_OUTLINE,
                _ => Color32::from_rgb(80, 200, 120),
            };
            // (Selected, one of its own color keeps it, wider over the
            // dark edge: in the selection's color, it was lost exactly
            // while its Properties were open.)
            let stroke = match (selected, own) {
                (true, Some(c)) => Stroke::new(OWN_SELECTED_WIDTH, c),
                (true, None) => highlight,
                (false, _) => Stroke::new(1.5, color),
            };
            // (Selected, over the handles' edge.)
            let draw = |canvas: &mut handles::Canvas, a: Vec3, b: Vec3| {
                if !selected {
                    line(a, b, stroke);
                } else if let Some(points) = segment(a, b) {
                    handles::edged_line(canvas, points, stroke.width, stroke.color);
                }
            };
            let n = o.outline.len();
            for k in 0..n {
                draw(&mut canvas, o.outline[k], o.outline[(k + 1) % n]);
            }
            // Selected, each corner is a handle: led over the ground, it
            // moves that corner (`AreaView::corner_at`).
            if selected && !o.locked && view.read_only.is_none() && n >= 3 {
                for (k, &p) in o.outline.iter().enumerate() {
                    if let Some(c) = at(p) {
                        let on = handles::Lit::lights(lit, &Handle::Corner(i, k));
                        handles::foot_handle(&mut canvas, &colors, c, CORNER_HANDLE, on);
                    }
                }
            }
            if let Some((height, width)) = marks.spawn_points {
                for (k, &p) in o.spawn_points.iter().enumerate() {
                    let facing = o.spawn_facings.get(k).copied().unwrap_or(0.0);
                    let ahead = Vec3::new(facing.cos(), facing.sin(), 0.0);
                    let right = Vec3::new(ahead.y, -ahead.x, 0.0);
                    let top_z = Vec3::Z * height;
                    let nose = p + ahead * (width * 0.9);
                    let back_l = p - ahead * (width * 0.65) - right * (width * 0.6);
                    let back_r = p - ahead * (width * 0.65) + right * (width * 0.6);
                    let (top_nose, top_l, top_r) = (nose + top_z, back_l + top_z, back_r + top_z);
                    for (a, b) in [
                        (nose, back_l),
                        (back_l, back_r),
                        (back_r, nose),
                        (top_nose, top_l),
                        (top_l, top_r),
                        (top_r, top_nose),
                        (nose, top_nose),
                        (back_l, top_l),
                        (back_r, top_r),
                    ] {
                        draw(&mut canvas, a, b);
                    }
                    // The way what spawns there faces: an arrow on the
                    // ground.
                    let side = Vec3::new(-ahead.y, ahead.x, 0.0) * 0.3;
                    let (base, tip) = (p + Vec3::Z * 0.1, p + Vec3::Z * 0.1 + ahead);
                    draw(&mut canvas, base, tip);
                    draw(&mut canvas, tip, tip - ahead * 0.4 + side);
                    draw(&mut canvas, tip, tip - ahead * 0.4 - side);
                    // Selected, the tip is a handle: led round, it turns
                    // the way what spawns there faces.
                    if let (true, Some(c)) = (selected && !o.locked, at(spawn_arrow_tip(p, facing)))
                    {
                        let handle = Handle::SpawnTip(i, k);
                        let on = handles::Lit::lights(lit, &handle);
                        handles::round_handle(&mut canvas, &colors, c, 4.5, on);
                        if matches!(view.drag, Some(Drag::FaceSpawn { object, point, .. })
                            if object == i && point == k)
                        {
                            let text = format!("{:.0}°", facing.to_degrees().rem_euclid(360.0));
                            let at = c + handles::RING_CHIP;
                            canvas.chip(&painter, &t, at, text, colors.turn.0);
                        }
                    }
                    // And the post's foot another: led over the ground,
                    // it moves the point, the encounter staying.
                    if let (true, Some(c)) = (selected && !o.locked, at(p)) {
                        let on = handles::Lit::lights(lit, &Handle::SpawnFoot(i, k));
                        handles::foot_handle(&mut canvas, &colors, c, 8.0, on);
                    }
                }
            }
            continue;
        }
        // Doors: a cyan arrow along their facing (Options › Area).
        if marks.door_arrows && o.kind == ObjectKind::Door {
            let ahead = Vec3::new(o.facing().cos(), o.facing().sin(), 0.0);
            let side = Vec3::new(-ahead.y, ahead.x, 0.0) * 0.4;
            let base = o.position + Vec3::Z * 0.1;
            let tip = base + ahead * 1.5;
            let stroke = Stroke::new(1.5, Color32::from_rgb(80, 220, 230));
            line(base, tip, stroke);
            line(tip, tip - ahead * 0.5 + side, stroke);
            line(tip, tip - ahead * 0.5 - side, stroke);
        }
        // What the scene draws (models, marker models, the arrow) is hidden
        // by what stands in front of it. Without a scene (no GPU), waypoints
        // and stores are a yellow arrow along their facing, over the
        // view.
        let in_scene = scene.is_some_and(|s| s.draws(shown, i));
        if o.kind.has_arrow() && !selected && !in_scene {
            let ahead = Vec3::new(o.facing().cos(), o.facing().sin(), 0.0);
            let side = Vec3::new(-ahead.y, ahead.x, 0.0) * 0.6;
            let (tip, base) = (o.position + ahead * 1.0, o.position - ahead * 0.6);
            if let (Some(t), Some(l), Some(r)) = (at(tip), at(base + side), at(base - side)) {
                let yellow = Color32::from_rgb(240, 210, 40);
                painter.add(egui::Shape::convex_polygon(vec![t, l, r], yellow, Stroke::NONE));
                outline(&painter, &[t, l, r], Stroke::new(1.0, Color32::from_rgb(120, 100, 0)));
            }
            continue;
        }
        // A light with nothing to see: a small sun in its color, where it
        // shines from; dark gray with Illuminated off.
        if let Some(light) = scene.and_then(|s| s.bare_light(shown, i))
            && let Some(c) = at(o.position)
        {
            let (color, on) = (light.color, light.on);
            let top = color.max_element().max(1e-3);
            let rgb =
                if on { (color / top * 255.0).to_array().map(|v| v as u8) } else { [70, 70, 70] };
            let fill = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
            let dark = Stroke::new(1.5, Color32::from_black_alpha(200));
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let d = egui::vec2(a.cos(), a.sin());
                painter.line_segment([c + d * 9.0, c + d * 14.0], Stroke::new(2.0, fill));
            }
            painter.circle(c, 6.5, fill, dark);
            // Selected, how far it reaches: where the game's light ends
            // (20 m, further for a color brighter than 1), level with it.
            if selected {
                let mut ring = [Pos2::ZERO; 96];
                let mut count = 0;
                for k in 0..96 {
                    let a = k as f32 / 96.0 * std::f32::consts::TAU;
                    let Some(p) = at(o.position + Vec3::new(a.cos(), a.sin(), 0.0) * light.reach)
                    else {
                        break;
                    };
                    ring[count] = p;
                    count += 1;
                }
                if count == 96 {
                    let faint = Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], 150);
                    outline(&painter, &ring, Stroke::new(1.5, faint));
                }
            }
        }
    }
    // (Where the pasted doors would go: the hooks they take are lit.)
    let mut pasted_doors: Vec<(Vec3, f32)> = Vec::new();
    let pasting_doors = view.pasting
        && clip.is_some_and(|c| c.objects.iter().any(|(o, _, _)| o.kind == ObjectKind::Door));
    if view.pasting
        && let Some(clip) = clip
        && let Some(at) = hover.and_then(|p| paste_point(view, clip, p))
    {
        let stroke = Stroke::new(1.5, PLACEMENT_OUTLINE);
        let places = pasted_places(view, clip, view.snapped(at));
        for (k, ((o, _, _), (p, r))) in clip.objects.iter().zip(places).enumerate() {
            if o.kind == ObjectKind::Door {
                pasted_doors.push((p, r));
            }
            if o.kind.has_outline() {
                let mut o = o.clone();
                pose(&mut o, p, r);
                let n = o.outline.len();
                for k in 0..n {
                    line(o.outline[k], o.outline[(k + 1) % n], stroke);
                }
                continue;
            }
            // (Its model's box where its ghost is drawn, else a marker's.)
            let (t, (min, max)) = marks.paste_boxes.get(k).copied().unwrap_or_else(|| {
                let t = glam::Mat4::from_rotation_translation(glam::Quat::from_rotation_z(r), p);
                (t, mg_area::pick::marker_bounds(o.kind))
            });
            for (a, b) in box_edges(t, min, max) {
                line(a, b, stroke);
            }
        }
    }
    // A blueprint about to be placed: its box (its models', else its
    // marker's).
    if let Some((t, (min, max))) = marks.ghost_box {
        let stroke = Stroke::new(1.5, PLACEMENT_OUTLINE);
        for (a, b) in box_edges(t, min, max) {
            line(a, b, stroke);
        }
    }
    // The alignment guides of what moves, in the accent's dark-theme
    // value in both themes, as the handles keep one value: the light
    // theme's dark blue was lost on a dark area.
    guide_lines(&mut canvas, &marks.guides, mg_uikit::Tokens::DARK.accent, &segment);
    if door_brush || pasting_doors {
        // The door hooks: a short line across the doorway, the one the door
        // would go on bright (none with Alt, which places it freely); for
        // a paste, those its doors take.
        let off = hooks_off(ui.ctx());
        let near = match hover.and_then(|p| door_at(view, p, off)) {
            Some(DoorAt::Hook(h)) if !pasting_doors => Some(h),
            _ => None,
        };
        for h in &shown.hooks {
            let lit = near.is_some_and(|n| n.position == h.position && n.bearing == h.bearing)
                || pasted_doors.contains(&(h.position, h.bearing));
            let color =
                if lit { Color32::from_rgb(120, 255, 140) } else { Color32::from_rgb(60, 140, 80) };
            let across = Vec3::new(h.bearing.cos(), h.bearing.sin(), 0.0);
            line(
                h.position - across,
                h.position + across,
                Stroke::new(if lit { 3.0 } else { 1.5 }, color),
            );
        }
    }
    // The selection's handles: the turning rings, with Shift the tilt
    // rings, the arrows and the scale handles.
    handles::selection(ui, view, shown, lit, (&t, &colors), &mut canvas, &painter, &segment);
    // Ctrl + wheel: the size beside the pointer, as a scale drag shows it.
    if view.wheel_scale.is_some()
        && let Some(c) = ui.ctx().pointer_latest_pos()
        && let Some((_, visual)) = view.scaled().first()
    {
        let text = format!("Scale {:.2}", visual.scale.x);
        canvas.chip(&painter, &t, c + handles::SCALE_CHIP, text, colors.scale.0);
    }
    if let Some(Drag::Box { from, to, .. }) = view.drag {
        let r = Rect::from_two_pos(from, to);
        painter.rect(
            r,
            0.0,
            t.accent_fill.gamma_multiply(0.14),
            Stroke::new(1.5, t.accent),
            egui::StrokeKind::Inside,
        );
    }
    if !view.outline.is_empty() {
        let color = if marks.trap.is_some() { TRAP_OUTLINE } else { PLACEMENT_OUTLINE };
        let stroke = Stroke::new(2.0, color);
        for w in view.outline.windows(2) {
            line(w[0], w[1], stroke);
        }
        let pointer = hover.and_then(|p| view.ground_at(p, 0.0));
        // (With Alt held after the first corner: the rectangle a click
        // would make.)
        let alt = view.rectangle || view.alt_held == Some(false);
        match pointer.and_then(|p| rectangle_to(&view.outline, p, alt)) {
            Some(corners) => {
                for k in 0..4 {
                    line(corners[k], corners[(k + 1) % 4], Stroke::new(1.0, stroke.color));
                }
            }
            None => {
                if let (Some(last), Some(p)) = (view.outline.last(), pointer) {
                    line(*last, p, Stroke::new(1.0, stroke.color));
                }
            }
        }
        for p in &view.outline {
            if let Some(c) = at(*p) {
                painter.circle_filled(c, 3.0, stroke.color);
            }
        }
    }
    // The start location, as Aurora marks it: a blue ring on the ground
    // and a red arrow the way the player faces on arriving.
    if let (true, Some((p, facing))) = (view.show_start, start) {
        let m = StartMarker::new(p, facing);
        // Brighter while it is held; over the handles' dark edge.
        // (Lit, brighter and a point thicker: held, or its ring or arrow
        // under the pointer.)
        let held = matches!(view.drag, Some(Drag::Start { .. }));
        let on = held || handles::Lit::lights(lit, &Handle::StartBody);
        let width = if on { 4.0 } else { 3.0 };
        let pick = |(idle, bright): (Color32, Color32)| if on { bright } else { idle };
        let (blue, red) = (pick(colors.start[0]), pick(colors.start[1]));
        let edged = |canvas: &mut handles::Canvas, a: Vec3, b: Vec3, color: Color32| {
            if let Some(points) = segment(a, b) {
                handles::edged_line(canvas, points, width, color);
            }
        };
        const PIECES: usize = 24;
        let around = |k: usize| m.around(std::f32::consts::TAU * k as f32 / PIECES as f32);
        let ring: Vec<Vec3> = (0..PIECES).map(around).collect();
        for (points, closed) in handles::runs(&ring, &segment) {
            canvas.path(points, closed, width, blue, 1.0, handles::Lay::Front);
        }
        edged(&mut canvas, m.tail, m.tip, red);
        let barb = StartMarker::BARB;
        edged(&mut canvas, m.tip, m.tip - m.ahead * barb + m.side * barb, red);
        edged(&mut canvas, m.tip, m.tip - m.ahead * barb - m.side * barb, red);
        // (And its cross-guard.)
        edged(&mut canvas, m.guard.0, m.guard.1, red);
        // Selected, a box round it as round an object: where a character
        // would stand.
        let selected = view.start_is_selected();
        if selected {
            let t = glam::Mat4::from_translation(p) * glam::Mat4::from_rotation_z(facing);
            let (min, max) = (Vec3::new(-1.0, -1.0, 0.0), Vec3::new(1.0, 1.0, 1.8));
            let edges = box_edges(t, min * START_RING, max * START_RING);
            let (dark, lines) =
                handles::box_lines(edges.filter_map(|(a, b)| segment(a, b)), &colors);
            for (points, stroke) in dark.into_iter().chain(lines) {
                canvas.add(handles::Layer::Box, egui::Shape::LineSegment { points, stroke });
            }
        }
        // Selected, the arrow's tip is a handle: led round, it turns the
        // marker.
        if let (true, Some(c)) = (selected, at(m.tip)) {
            let turning = matches!(view.drag, Some(Drag::Start { turn: true, .. }));
            let on = handles::Lit::lights(lit, &Handle::StartTip);
            handles::round_handle(&mut canvas, &colors, c, 6.0, on);
            if turning {
                let text = format!("{:.0}°", facing.to_degrees().rem_euclid(360.0));
                canvas.chip(&painter, &t, c + handles::RING_CHIP, text, colors.turn.0);
            }
        }
    }
    // The handle under the pointer named beside it (the gizmo rulings'
    // 4), before it is taken.
    if let (Some(h), Some(p)) = (under, hover) {
        handles::name_chip(&mut canvas, &painter, &t, &colors, &h, p);
    }
    // On an edge of a selected outline, away from its corners: where a
    // double click puts a corner, a hollow handle.
    let edge = hover.filter(|_| marks.answers && view.drag.is_none() && under.is_none());
    if let Some((_, _, p)) = edge.and_then(|p| view.edge_at(p))
        && let Some(c) = at(p)
    {
        handles::hollow_dot(&mut canvas, c, CORNER_HANDLE * 0.5, colors.turn.1);
    }
    // A corner led where the outline would cross itself: said beside it,
    // in the X axis's red (the drop puts it back).
    if let Some(Drag::MoveCorner { object, at: to, .. }) = view.drag
        && let Some(now) = shown.objects.get(object)
        && let Some(was) = view.model.as_ref().and_then(|m| m.objects.get(object))
        && let Some(refused) = Refused::of(&was.outline, &now.outline)
        && let Some(c) = at(to)
    {
        let text = refused.chip().to_owned();
        canvas.chip(&painter, &t, c + handles::RING_CHIP, text, colors.axes[0].0);
    }
    if let (Some(label), Some(p)) = (marks.trap, hover)
        && view.drag.is_none()
        && view.area_point(p).is_some()
        && ui.input(|i| {
            !i.pointer.secondary_down()
                && !i.pointer.middle_down()
                && (!i.modifiers.command || i.modifiers.alt || view.rectangle)
        })
    {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        // Move below the crosshair near the top, where the chip can
        // otherwise cover it when clamped to the right edge.
        let mut corner = p + handles::NAME_CHIP_OFFSET;
        if corner.y - handles::CHIP_HEIGHT < view.rect.top() + 4.0 {
            corner.y = p.y + handles::CHIP_HEIGHT + 12.0;
        }
        canvas.chip(&painter, &t, corner, label, TRAP_OUTLINE);
    }
    // The Ruler's measure, over the rest.
    if view.ruler_on {
        ruler::draw(view, hover, (&t, &colors), &mut canvas, &painter, &segment);
    }
    canvas.paint(&painter);
    // The pointer says a handle can be taken hold of: a hand, closed while
    // one is held (the gizmo rulings' 5; the start location's marker had
    // it alone).
    if handles::Lit::held(view.drag).is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    } else if under.is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
}

fn input(app: &mut Moonglow, ui: &egui::Ui, view: &mut AreaView, response: &egui::Response) {
    let (shift, command, alt) =
        ui.input(|i| (i.modifiers.shift, i.modifiers.command, i.modifiers.alt));
    view.hooks_off = hooks_off(ui.ctx());
    // Alt with an outline's first corner set: a rectangle from there on,
    // until the outline is done or dropped; while it is held, and after
    // it was let go (or taken away with the click, see `rectangle`).
    let leading = ui.input(|i| {
        i.pointer.button_down(egui::PointerButton::Middle)
            || i.pointer.button_down(egui::PointerButton::Secondary)
    });
    view.alt_held = match (alt, view.alt_held) {
        (true, Some(led)) => Some(led || leading),
        (true, None) => response.hovered().then_some(leading),
        (false, held) => {
            view.rectangle |= held == Some(false);
            None
        }
    };
    view.rectangle &= view.outline.len() == 1;
    let rectangle = view.rectangle || view.alt_held == Some(false);
    // (Whether something was in hand when the frame began: Escape drops it
    // and no more.)
    let in_hand = view.drag.is_some()
        || view.key_turn.is_some()
        || view.pasting
        || brush(app).is_some()
        || app.paint
        || view.held.on;
    // (And said to the windows over the view: Escape with the pointer here
    // drops what is in hand and leaves the Properties window in front open.)
    if in_hand
        || view.tile_mode
        || view.redraw.is_some()
        || crate::terrain_mode::active(app, view).is_some()
    {
        app.area_tool_at = ui.ctx().cumulative_pass_nr();
    }
    view.held = Held::read(ui, response, view.held);
    key_turns(app, ui, view, response);
    let scaling = wheel_scales(app, ui, view, response, (command, shift));
    // (Shift + wheel sizes the placeable brush, rather than zooming.)
    let scaling = crate::paint_mode::wheel(app, ui, response) || scaling;
    app.area_hovered |= response.hovered();
    let was_tile_mode = view.tile_mode;
    let middle_moves = app.settings.middle_drag_moves;
    // Alt + drag moves the view unless it raises the selection: with
    // nothing selected, on a read-only area, and in every mode that is
    // not the objects' (Paint with placeables to paint, Select Tiles, a
    // tile brush in hand). Paint with none is Select Objects here.
    let alt_pans = view.selection.is_empty()
        || view.read_only.is_some()
        || crate::paint_mode::active(app).is_some()
        || view.tile_mode
        || crate::terrain_mode::active(app, view).is_some();
    let camera = (middle_moves, alt_pans);
    if camera_input(ui, view, response, (alt, shift, command), camera, &app.keymap, scaling) {
        focus_selection(app, view);
    }
    // F10 into tile mode: the tile brush is put down (it would sit on top).
    if view.tile_mode && !was_tile_mode {
        app.palette.tile_brush = None;
    }
    // A read-only area (another builder's): looked at, selected in and
    // its objects' Properties opened (gray), nothing changed. What would
    // change it is off: what is dropped on it is not placed, and the
    // brushes, pastes and handles do nothing. (The start location is the
    // module's, not the area's: it still moves.)
    let read_only = view.read_only.clone();
    let refused = |app: &mut Moonglow, why: &str| {
        app.log.warn(format!("Not placed: {why}, and the project keeps others' areas read-only"));
    };
    // (Asked of each kind only when that is what is dragged: asking takes
    // the payload, whatever it is.)
    type Blueprint = crate::palette_view::Dragged;
    type Appearance = crate::appearance_gallery::DraggedAppearance;
    if egui::DragAndDrop::has_payload_of_type::<Blueprint>(ui.ctx())
        && let Some(dragged) = response.dnd_release_payload::<Blueprint>()
    {
        match &read_only {
            Some(why) => refused(app, why),
            None => drop_blueprint(app, view, response, dragged.0),
        }
        return;
    }
    if egui::DragAndDrop::has_payload_of_type::<Appearance>(ui.ctx())
        && let Some(dragged) = response.dnd_release_payload::<Appearance>()
    {
        match &read_only {
            Some(why) => refused(app, why),
            None => drop_appearance(app, view, response, &dragged),
        }
        return;
    }
    // A tile from the tiles palette's Gallery: placed where it is dropped.
    type Tile = crate::terrain_mode::DraggedTile;
    if egui::DragAndDrop::has_payload_of_type::<Tile>(ui.ctx())
        && let Some(dragged) = response.dnd_release_payload::<Tile>()
    {
        match &read_only {
            Some(why) => refused(app, why),
            None => crate::terrain_mode::drop_tile(app, view, response, &dragged),
        }
        return;
    }
    let read_only = read_only.is_some();
    // Page Up and Page Down with a door going on a hook that has others
    // stacked above or below it (a tile of two floors): the next hook up
    // or down. The keys are taken then, and move nothing else; with no
    // hook that way they do what they do otherwise (below).
    if !read_only && !ui.ctx().memory(|m| m.focused().is_some()) {
        use crate::keys::Cmd;
        for (cmd, up) in [(Cmd::SurfaceAbove, true), (Cmd::SurfaceBelow, false)] {
            if ui.input(|i| app.keymap.pressed(i, cmd)) && view.step_hook(up) {
                ui.ctx().input_mut(|i| app.keymap.consume(i, cmd));
                ui.ctx().request_repaint();
            }
        }
    }
    // Q and E turn a blueprint about to be placed (dragged, or chosen in
    // the palette), as they turn a selection; a door on a hook faces as
    // the hook does.
    let on_hook = matches!(view.ghost_door, Some(DoorAt::Hook(_)));
    let placing = view.ghost_shown.as_ref().filter(|_| !on_hook).is_some()
        || crate::paint_mode::active(app).is_some()
        || view.pasting;
    if placing && !keyboard_taken(ui.ctx()) {
        for (cmd, by) in turn_keys(view) {
            if ui.input(|i| app.keymap.pressed(i, cmd)) {
                // (What is being pasted turns about where it is put down.)
                if view.pasting {
                    view.paste_turn += by;
                } else {
                    view.ghost_turn += by;
                }
            }
        }
        // Page Up and Page Down: up or down to the next flat surface, as
        // they move a selection (not the brush's, which paints many).
        use crate::keys::Cmd;
        let up = ui.input(|i| app.keymap.pressed(i, Cmd::SurfaceAbove));
        let down = ui.input(|i| app.keymap.pressed(i, Cmd::SurfaceBelow));
        let pointer = response.hover_pos().or_else(|| ui.input(|i| i.pointer.latest_pos()));
        if (up || down)
            && let Some(kind) = view.ghost_shown.as_ref().map(|o| o.kind)
            && let Some(at) = pointer.and_then(|pos| view.put_down_at(pos, kind))
        {
            step_ghost(app, view, at, up);
        }
    }
    // (B and M, the shelf's Paint and Ruler: with F10, over the whole
    // editor, `area_view`.)
    let typing = keyboard_taken(ui.ctx());
    // The tile tools' keys: on the tiles selected, or the tool chosen.
    // (Not while a tree goes to its lines by letters, as the camera's.)
    if !typing
        && !read_only
        && response.hovered()
        && !app.paint
        && !crate::palette_view::letters_taken(ui.ctx())
    {
        crate::terrain_mode::tool_keys(app, ui, view);
    }
    // Another mode or tool than the input was last read for (by a key
    // just now, or since the last frame): what was in hand is let go of.
    let tool: Tool = (
        app.paint,
        view.tile_mode,
        crate::terrain_mode::active(app, view).map(|b| b.brush),
        view.pasting,
        view.tile_pasting,
        view.ruler_on,
    );
    if view.tool != tool {
        view.tool = tool;
        view.let_go();
    }
    // Shift + right click on the ground: the tile there steps to the next
    // that fits, in any mode, as Aurora's does (a builder's ask: it took
    // Select Tiles), and no menu opens. On an object, its menu as ever;
    // Select Tiles does it itself.
    if !read_only
        && !view.tile_mode
        && shift
        && !command
        && response.secondary_clicked()
        && view.terrain.is_some()
        && let Some(pos) = response.interact_pointer_pos()
        && view.pick(pos).is_none()
        && let Some(tile) = crate::tile_select::tile_at(view, pos)
    {
        crate::tile_select::next_variant(app, view, tile, false);
        return;
    }
    if crate::terrain_mode::input(app, ui, view, response) {
        // A right click with a brush that has none of its own: the tile
        // menu, the brush kept (Aurora's right click puts it down; here
        // the menu's first item and Escape do).
        if crate::terrain_mode::active(app, view)
            .is_some_and(|b| crate::terrain_mode::menu_on_right_click(&b))
            && !view.camera_press
        {
            if response.secondary_clicked() {
                view.tile_menu_at = response.interact_pointer_pos();
            }
            let keyed = tile_menu_key(app, ui, view, response);
            let at = view.tile_menu_at;
            mg_uikit::context_menu_keyed_at(response, keyed, |ui| {
                crate::tile_select::context_menu(app, view, ui, at)
            });
        }
        return;
    }
    if !read_only && crate::paint_mode::input(app, ui, view, response) {
        return;
    }
    if !read_only && crate::tile_select::paste_input(app, ui, view, response) {
        return;
    }
    if !read_only && crate::tile_select::input(app, ui, view, response) {
        if response.secondary_clicked() {
            view.tile_menu_at = response.interact_pointer_pos();
        }
        // (Not for Shift + right click, which steps the tile; Shift held
        // otherwise, Shift+F10's among them, leaves the menu as it is.)
        let keyed = tile_menu_key(app, ui, view, response);
        if !(shift && response.secondary_clicked()) {
            let at = view.tile_menu_at;
            mg_uikit::context_menu_keyed_at(response, keyed, |ui| {
                crate::tile_select::context_menu(app, view, ui, at)
            });
        }
        return;
    }
    // The Ruler: its clicks, Escape and Ctrl+C are its own. (Down, where
    // a paste or something else to place was taken meanwhile.)
    if view.ruler_on && ruler::displaced(app, view) {
        (view.ruler_on, view.ruler) = (false, None);
    }
    if PressTo::of(app, view) == PressTo::Ruler {
        ruler::input(app, ui, view, response);
        return;
    }
    let hovered = response.hovered();

    // Copy, cut and paste (egui's events, or the keys where it sends none).
    let typing = keyboard_taken(ui.ctx());
    let (copy, cut, pasted) = crate::widgets::copy_cut_paste(ui);
    if hovered && !typing {
        if copy || cut {
            copy_to_clipboard(app, view, ui.ctx(), cut);
        }
        if pasted && !read_only && app.object_clip.is_some() {
            view.pasting = true;
            view.paste_turn = 0.0;
            // (Its ghost is drawn before the keys are read: shown at the
            // next frame, asked for now, not when the pointer next moves.)
            ui.ctx().request_repaint();
        }
    }
    // (What the press goes to, as the overlays read it: after a paste
    // asked for just now.)
    let press = PressTo::of(app, view);
    if press == PressTo::Pasting {
        let cancel = cancelled(ui, response);
        if cancel {
            view.pasting = false;
        } else if response.clicked()
            && let Some(pos) = response.interact_pointer_pos()
            && let Some(at) = app.object_clip.as_ref().and_then(|clip| paste_point(view, clip, pos))
        {
            paste_at(app, view, at);
            view.pasting = false;
        }
        return;
    }

    // Drawing a trigger's or encounter's outline anew.
    if let (PressTo::Redraw, Some((kind, index))) = (press, view.redraw) {
        let cancel = cancelled(ui, response);
        if cancel {
            view.redraw = None;
            view.outline.clear();
        } else if response.clicked()
            && let Some(pos) = response.interact_pointer_pos()
            && let Some(at) = view.area_point(pos)
        {
            // Alt and a click after the first corner: the rectangle from
            // there to here, closed at once.
            if let Some(corners) = rectangle_to(&view.outline, at, rectangle) {
                view.outline.clear();
                redraw_outline(
                    app,
                    view,
                    (kind, index),
                    &corners,
                    StandAt::FirstClick,
                    "Redraw Polygon",
                );
                view.redraw = None;
                return;
            }
            if view.outline.last().is_none_or(|p| (*p - at).length() > 0.05) {
                view.outline.push(at);
            }
            let closing = response.double_clicked() || response.triple_clicked();
            if closing && view.outline.len() >= 3 {
                let outline = std::mem::take(&mut view.outline);
                redraw_outline(
                    app,
                    view,
                    (kind, index),
                    &outline,
                    StandAt::FirstClick,
                    "Redraw Polygon",
                );
                view.redraw = None;
            }
        }
        return;
    }

    // Paint on with something chosen that it doesn't paint (a door, a
    // waypoint, a gallery's appearance or light, the start location): the
    // click that would place it places nothing, and is no other click
    // either, as with Paint off it would be no selecting click. Only a
    // click that would go to placing: a paste's, an outline's drawn anew,
    // Select Tiles' and a tile paste's are theirs (dispatched above). The
    // rest (dragging, Delete, copy and paste, the camera) is as with Paint
    // off. (Not on a read-only area, where Paint's Escape isn't read and
    // a click selects as ever.)
    if !read_only
        && press == PressTo::Objects
        && !clicks_place(app)
        && to_place(app)
        && (response.clicked() || response.double_clicked() || response.triple_clicked())
    {
        return;
    }

    // Placing the start location (the palette's Start Location): where a
    // click puts it, facing the way the view looks, as the menu's Set
    // Start Location Here.
    if press == PressTo::PlacingStart {
        // (Its marker shown, to be seen where it would go.)
        if !view.show_start {
            view.show_start = true;
            share_shown(app, view);
        }
        if cancelled(ui, response) {
            app.palette.placing_start = false;
        } else if response.clicked()
            && let Some(pos) = response.interact_pointer_pos()
            && let Some(at) = view.area_point(pos)
        {
            set_start_location(app, view, at, view_facing(view));
            view.selection.clear();
            view.start_selected = true;
            if !shift {
                app.palette.placing_start = false;
            }
        }
        return;
    }

    // Placing an appearance taken from the Appearance Gallery by a click:
    // a placeable of it where a click puts it (its ghost showing where),
    // as a drag from there does; Shift + click places another.
    if let (PressTo::Appearance, Some(taken)) = (press, app.palette.placing_appearance.clone()) {
        if cancelled(ui, response) {
            app.palette.placing_appearance = None;
            view.ghost = None;
        } else if response.clicked() {
            drop_appearance(app, view, response, &taken);
            if !shift {
                app.palette.placing_appearance = None;
            }
        }
        return;
    }
    // Placing a light (the palette's Lights): where a click puts it, as
    // the menu's Add Light Here.
    if let (PressTo::Light, Some(row)) = (press, app.palette.placing_light) {
        if cancelled(ui, response) {
            app.palette.placing_light = None;
        } else if response.clicked()
            && let Some(pos) = response.interact_pointer_pos()
            && let Some(at) = view.area_point(pos)
            && let Some(light) = light_of_row(app, row)
        {
            let at = view.afloat_at(pos, at);
            add_light(app, view, &light, at);
            if !shift {
                app.palette.placing_light = None;
            }
        }
        return;
    }

    // Placing the palette's blueprint.
    if let (PressTo::Brush, Some(key)) = (press, brush(app)) {
        let cancel = cancelled(ui, response);
        if cancel {
            app.palette.selected = None;
            view.outline.clear();
            return;
        }
        // (Not with Ctrl held, which leads the view about; but with Alt
        // too it is the right Alt of many keyboards, AltGr, which Windows
        // reports as Ctrl and Alt together: the rectangle's click.)
        if response.clicked()
            && (!command || alt || rectangle)
            && let Some(pos) = response.interact_pointer_pos()
            && let Some(at) = view.area_point(pos)
        {
            let kind = ObjectKind::from_restype(key.restype).expect("a brush places objects");
            if kind.has_outline() {
                // Alt and a click after the first corner: the rectangle
                // from there to here, placed at once.
                if let Some(corners) = rectangle_to(&view.outline, at, rectangle) {
                    view.outline.clear();
                    place(app, view, key, corners[0], 0.0, &corners);
                    if !shift {
                        app.palette.selected = None;
                    }
                    return;
                }
                // A double click's second click closes the outline.
                if view.outline.last().is_none_or(|p| (*p - at).length() > 0.05) {
                    view.outline.push(at);
                }
                // (Quick clicks after the last corner count as a triple.)
                let closing = response.double_clicked() || response.triple_clicked();
                if closing && view.outline.len() >= 3 {
                    let outline = std::mem::take(&mut view.outline);
                    place(app, view, key, outline[0], 0.0, &outline);
                    if !shift {
                        app.palette.selected = None;
                    }
                }
            } else if kind == ObjectKind::Door {
                // On the door hook in reach (Aurora places doors nowhere
                // else); away from one, or with Alt, where clicked.
                if let Some(door) = door_at(view, pos, alt) {
                    place_door(app, view, key, door);
                    if !shift {
                        app.palette.selected = None;
                    }
                }
            } else if let Some(at) = view.placed_at(pos, kind) {
                place(app, view, key, at, view.ghost_turn, &[]);
                if !shift {
                    app.palette.selected = None;
                }
            }
        }
        return;
    }
    view.outline.clear();

    // Selection. (A click on a ring, an arrow or another handle of the
    // selection leaves it be, even with an object behind the handle: a
    // builder's report, a press on an arrow that didn't move far enough
    // to drag selected the placeable behind it.) A click on the start
    // location's marker selects it, alone.
    if response.clicked()
        && !shift
        && !command
        && let Some(pos) = response.interact_pointer_pos()
        && view.pick(pos).is_none()
        && start_on_ground(app, view).is_some_and(|s| view.start_grab(s, pos).is_some())
    {
        view.selection.clear();
        view.start_selected = true;
    } else if response.clicked()
        && let Some(pos) = response.interact_pointer_pos()
        && view
            .handle_under(pos, ui.input(|i| i.modifiers), !app.settings.no_spawn_markers, None)
            .is_none()
        && view.edge_at(pos).is_none()
    {
        let hits: Vec<(ObjectKind, usize)> = view
            .pick_all(pos)
            .into_iter()
            .filter_map(|i| {
                let o = &view.model.as_ref()?.objects[i];
                Some((o.kind, o.index))
            })
            .collect();
        let double = response.double_clicked() || response.triple_clicked();
        // What a click picks among: the nearest object, or, where that is
        // an outline (a trigger's or an encounter's, lying on the ground),
        // every outline under the pointer, which repeated clicks cycle
        // through. (What stands inside an outline is nearer, and is picked
        // as itself: a click on a selected waypoint keeps it.)
        let among: Vec<(ObjectKind, usize)> = match hits.first() {
            Some(front) if front.0.has_outline() => {
                hits.iter().copied().filter(|h| h.0.has_outline()).collect()
            }
            Some(&front) => vec![front],
            None => Vec::new(),
        };
        let cycled_from = view.cycled_from.take();
        match (hits.is_empty(), command, shift) {
            (false, true, _) => {
                let h = hits[0];
                if let Some(k) = view.selection.iter().position(|s| *s == h) {
                    view.selection.remove(k);
                } else {
                    view.selection.push(h);
                }
                view.start_selected = false;
            }
            (false, false, true) => {
                let add =
                    among.iter().copied().find(|h| !view.selection.contains(h)).unwrap_or(among[0]);
                if !view.selection.contains(&add) {
                    view.selection.push(add);
                }
                view.start_selected = false;
            }
            (false, false, false) => {
                if double && view.selection.len() == 1 && among.contains(&view.selection[0]) {
                    // Keep the already-selected overlap on the second click
                    // of a double-click; where the first click cycled away
                    // from the one selected, back to that one.
                    if let Some(was) = cycled_from.filter(|was| among.contains(was)) {
                        view.selection = vec![was];
                    }
                } else if !double
                    && view.selection.len() == 1
                    && among.len() > 1
                    && let Some(at) = among.iter().position(|h| *h == view.selection[0])
                {
                    view.cycled_from = Some(view.selection[0]);
                    view.selection = vec![among[(at + 1) % among.len()]];
                } else {
                    view.selection = vec![among[0]];
                }
                view.start_selected = false;
            }
            (true, true, _) | (true, false, true) => {}
            (true, false, false) => {
                view.selection.clear();
                view.start_selected = false;
            }
        }
    }
    // A right click on a corner of a selected outline: its menu's Remove
    // Corner, the selection kept (an object behind the corner is not
    // picked).
    if response.secondary_clicked() {
        let pos = response.interact_pointer_pos();
        view.menu_corner = pos.and_then(|p| view.corner_at(p)).filter(|_| !read_only);
    }
    if response.secondary_clicked()
        && view.menu_corner.is_none()
        && let Some(pos) = response.interact_pointer_pos()
    {
        // (Kept where what the press acts on is selected: one of several,
        // or the encounter already picked among overlapping ones, for Add
        // Spawn Point.)
        if let Some(i) = view.press_target(&view.pick_all(pos))
            && !view.selected(i)
            && let Some(o) = view.model.as_ref().map(|m| &m.objects[i])
        {
            view.selection = vec![(o.kind, o.index)];
            view.start_selected = false;
        }
    }
    // A right click on the start location's marker, nothing else selected,
    // selects it: its menu's Adjust Location is the start location's. (With
    // objects selected the menu stays theirs.)
    if response.secondary_clicked()
        && view.selection.is_empty()
        && let Some(pos) = response.interact_pointer_pos()
        && view.pick(pos).is_none()
        && start_on_ground(app, view).is_some_and(|s| view.start_grab(s, pos).is_some())
    {
        view.selection.clear();
        view.start_selected = true;
    }
    // A double click shows the object's Properties in the Right Dock's
    // panel (ruling Q1; a quick one after another click counts as a
    // triple).
    let double = response.double_clicked() || response.triple_clicked();
    let double_click_picked = double
        .then(|| response.interact_pointer_pos())
        .flatten()
        .and_then(|pos| view.press_target(&view.pick_all(pos)));
    // On an edge of a selected outline, a corner put there (before the
    // object's Properties).
    let on_edge = double
        .then(|| response.interact_pointer_pos())
        .flatten()
        .filter(|_| view.drag.is_none())
        .and_then(|pos| view.edge_at(pos));
    if let Some((object, at, p)) = on_edge {
        if let Some(mut outline) =
            view.model.as_ref().and_then(|m| m.objects.get(object)).map(|o| o.outline.clone())
        {
            outline.insert(at.min(outline.len()), p);
            let now = ui.input(|i| i.time);
            reshape(app, view, object, &outline, ("Add Corner", "added"), now);
        }
    } else if let Some(i) = double_click_picked
        && let Some(o) = view.model.as_ref().map(|m| &m.objects[i])
    {
        let (kind, index) = (o.kind, o.index);
        show_properties(app, view, kind, index);
    } else if response.double_clicked()
        && !read_only
        && view.drag.is_none()
        && !view.pasting
        && brush(app).is_none()
        && let Some(pos) = response.interact_pointer_pos()
        && view.pick(pos).is_none()
        && let Some(tile) = crate::tile_select::tile_at(view, pos)
    {
        // A double click on the ground: over to the tiles, that one
        // selected (a click on an object there comes back to objects), so
        // going between the two needs no trip to the header. (Paint, on
        // with no placeable chosen, goes off: one tool at a time.)
        app.paint = false;
        view.tile_mode = true;
        view.selection.clear();
        view.start_selected = false;
        view.tile_selection = vec![tile];
    }
    if response.secondary_clicked() {
        view.menu_pos = response.interact_pointer_pos();
        view.menu_at = view.menu_pos.and_then(|p| view.area_point(p));
        // On the ground with no object there: the tile's items too (as
        // Aurora's menu has Tile Properties for a tile).
        view.menu_tile = response
            .interact_pointer_pos()
            .filter(|p| view.pick(*p).is_none())
            .and_then(|p| crate::tile_select::tile_at(view, p))
            .filter(|_| view.terrain.is_some());
    }
    // The context menu's key, the view with the keys: the menu of what
    // is selected, at it (Paste there too), or at the view's middle, as a
    // right click there would.
    let keyed = menu_key(app, ui, view).then(|| {
        let start = start_on_ground(app, view).map(|(p, _)| p);
        let at = selection_on_screen(view, start).filter(|p| response.rect.contains(*p));
        let at = at.unwrap_or(response.rect.center());
        // (The rows a right click there gives: the tile's too, on the
        // ground. With nothing selected the menu is the ground's, whatever
        // stands at the middle.)
        let on_ground = view.selection.is_empty() || view.pick(at).is_none();
        view.menu_pos = Some(at);
        view.menu_at = view.area_point(at);
        view.menu_tile = (on_ground && view.terrain.is_some())
            .then(|| crate::tile_select::tile_at(view, at))
            .flatten();
        at
    });
    mg_uikit::context_menu_keyed_at(response, keyed, |ui| context_menu(app, view, ui));

    // Moving, turning, raising; selecting by a box. A drag starts once the
    // pointer has moved: pick where it was pressed. It goes on until its
    // own button is let go, whatever another does meanwhile (the middle
    // one, swinging the camera).
    let held = view.held;
    let origin = ui.input(|i| i.pointer.press_origin());
    if response.drag_started_by(egui::PointerButton::Primary)
        && view.drag.is_none()
        && !command
        && let Some(pos) = origin
    {
        let hit = view.press_target(&view.pick_all(pos));
        // (The handle a press here takes: the one the hover lit, named and
        // gave the hand, by the same call.)
        let modifiers = ui.input(|i| i.modifiers);
        let start = start_on_ground(app, view);
        let taken = view.handle_under(pos, modifiers, !app.settings.no_spawn_markers, start);
        let spawn_point = |object: usize, point: usize| {
            let o = view.model.as_ref().map(|m| &m.objects[object]);
            let at = o.and_then(|o| o.spawn_points.get(point).copied()).unwrap_or_default();
            (at, o.and_then(|o| o.spawn_facings.get(point).copied()).unwrap_or(0.0))
        };
        view.drag = if let Some(Handle::SpawnTip(object, point)) = taken {
            let (pivot, facing) = spawn_point(object, point);
            Some(Drag::FaceSpawn { object, point, pivot, facing })
        } else if let Some(Handle::Corner(object, corner)) = taken {
            let o = view.model.as_ref().and_then(|m| m.objects.get(object));
            let was = o.and_then(|o| o.outline.get(corner).copied());
            was.map(|was| Drag::MoveCorner { object, corner, at: was, was })
        } else if let Some(Handle::SpawnFoot(object, point)) = taken {
            let (was, _) = spawn_point(object, point);
            Some(Drag::MoveSpawn { object, point, at: was, was })
        } else if let Some(Handle::Scale(_, pivot)) = taken {
            Some(Drag::Scale { pivot, from: pos, factor: 1.0 })
        } else if let Some(Handle::Arrow(arrow)) = taken {
            let (grip, screen) = view.slide_grip(&arrow, pos);
            Some(Drag::Slide { axis: arrow.axis, pivot: arrow.pivot, grip, by: 0.0, screen })
        } else if let Some(Handle::Tilt(ring)) = taken {
            view.tilt_grip(&ring, pos).map(|(grip, screen)| Drag::Tilt {
                ring,
                grip,
                angle: 0.0,
                screen,
            })
        } else if let Some(Handle::Ring(ring)) = taken {
            view.angle_about(ring.pivot, pos).map(|grip| Drag::Spin {
                pivot: ring.pivot,
                grip,
                angle: 0.0,
            })
        } else if let (Some(Handle::StartTip | Handle::StartBody), Some(was)) = (taken, start) {
            // The start location, by its marker's lines or (selected) its
            // arrow's tip (what stands on it comes first).
            let turn = taken == Some(Handle::StartTip);
            let grip = view.ground_at(pos, was.0.z).map_or(Vec2::ZERO, |g| (g - was.0).truncate());
            view.selection.clear();
            view.start_selected = true;
            Some(Drag::Start { turn, grip, at: was.0, facing: was.1, was })
        } else if alt {
            // With a selection, it is raised or lowered wherever the drag
            // begins, as Aurora's Alt + drag does (a builder's ask: it
            // took a press on the selection); with none, the camera moves
            // (GitHub issue 25), as Ctrl + drag moves it always: the
            // press is the camera's then (`camera_input`).
            (!view.camera_press).then_some(Drag::Lift { by: 0.0 })
        } else if let Some(i) = hit {
            let o = view.model.as_ref().map(|m| m.objects[i].clone()).expect("picked");
            if !view.selected(i) {
                let h = (o.kind, o.index);
                if shift {
                    if !view.selection.contains(&h) {
                        view.selection.push(h);
                    }
                } else {
                    view.selection = vec![h];
                }
                view.start_selected = false;
            }
            // (Read-only: picked, and not moved.)
            let from = view.ground_at(pos, o.position.z).filter(|p| !read_only && p.is_finite());
            from.map(|from| Drag::Move {
                // The press can project to the horizon too. Anchor at the
                // picked object then, so even a distant one can come back.
                from: if view.in_drag_reach(from) { from } else { o.position },
                offset: Vec2::ZERO,
                outside: app.settings.drag_outside_area
                    && view.selection.iter().all(|&(kind, _)| kind == ObjectKind::Placeable),
            })
        } else {
            Some(Drag::Box { from: pos, to: pos, adds: shift })
        };
    }
    if response.drag_started_by(egui::PointerButton::Secondary)
        && view.drag.is_none()
        && !read_only
        && alt
        && !command
        && !view.selection.is_empty()
    {
        view.drag = Some(Drag::Turn { angle: 0.0 });
    }
    let pointer = held.pos;
    let button = match view.drag {
        Some(Drag::Turn { .. }) => egui::PointerButton::Secondary,
        _ => egui::PointerButton::Primary,
    };
    match view.drag {
        Some(Drag::Move { from, outside, .. }) if held.by(button) => {
            if let Some(now) = pointer.and_then(|p| view.ground_at(p, from.z))
                && now.is_finite()
                && (!outside || view.in_drag_reach(now))
            {
                let now = if outside { now } else { view.kept_in_area(now) };
                view.drag = Some(Drag::Move { from, offset: (now - from).truncate(), outside });
            }
        }
        Some(Drag::Lift { by }) if held.by(button) => {
            let scale = view.orbit.map_or(0.02, |o| o.distance * 0.002);
            view.drag = Some(Drag::Lift { by: by - held.delta.y * scale });
        }
        Some(Drag::Box { from, adds, .. }) if held.by(button) => {
            if let Some(to) = pointer {
                view.drag = Some(Drag::Box { from, to, adds });
            }
        }
        Some(Drag::Spin { pivot, grip, .. }) if held.by(button) => {
            if let Some(now) = pointer.and_then(|p| view.angle_about(pivot, p)) {
                // The short way round from where it was taken.
                let angle = (now - grip + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                    - std::f32::consts::PI;
                view.drag = Some(Drag::Spin { pivot, grip, angle });
            }
        }
        Some(Drag::FaceSpawn { object, point, pivot, .. }) if held.by(button) => {
            if let Some(to) = pointer.and_then(|p| view.angle_about(pivot, p)) {
                let facing = mg_area::arrange::snap_rotation(to, view.snap.1);
                view.drag = Some(Drag::FaceSpawn { object, point, pivot, facing });
            }
        }
        Some(Drag::MoveSpawn { object, point, was, .. }) if held.by(button) => {
            if let Some(now) = pointer.and_then(|p| view.ground_at(p, was.z)) {
                // On the ground there.
                let to = view.kept_in_area(view.snapped(now));
                let z = view.ground.as_ref().and_then(|g| g.height(to.truncate(), to.z));
                let at = to.with_z(z.unwrap_or(to.z));
                view.drag = Some(Drag::MoveSpawn { object, point, at, was });
            }
        }
        Some(Drag::MoveCorner { object, corner, was, .. }) if held.by(button) => {
            if let Some(now) = pointer.and_then(|p| view.ground_at(p, was.z)) {
                // On the ground there, Aurora's lift above it, as drawn.
                let to = view.kept_in_area(view.snapped(now));
                let z = view.ground.as_ref().and_then(|g| g.height(to.truncate(), to.z));
                let lift = mg_module::instances::OUTLINE_LIFT;
                let at = to.with_z(z.map_or(to.z, |z| z + lift));
                view.drag = Some(Drag::MoveCorner { object, corner, at, was });
            }
        }
        Some(Drag::Start { turn: true, grip, at, was, .. }) if held.by(button) => {
            if let Some(to) = pointer.and_then(|p| view.angle_about(at, p)) {
                let facing = mg_area::arrange::snap_rotation(to, view.snap.1);
                view.drag = Some(Drag::Start { turn: true, grip, at, facing, was });
            }
        }
        Some(Drag::Start { turn: false, grip, facing, was, .. }) if held.by(button) => {
            if let Some(now) = pointer.and_then(|p| view.ground_at(p, was.0.z)) {
                // On the ground there, as the marker is shown.
                let to = view.snapped((now.truncate() - grip).extend(now.z));
                let to = view.kept_in_area(to);
                let z = view.ground.as_ref().and_then(|g| g.height(to.truncate(), to.z));
                let at = to.with_z(z.unwrap_or(to.z));
                view.drag = Some(Drag::Start { turn: false, grip, at, facing, was });
            }
        }
        Some(Drag::Slide { axis, pivot, grip, screen, .. }) if held.by(button) => {
            let along = Vec3::AXES[axis];
            let by = match (screen, pointer) {
                (Some((from, per_point)), Some(p)) => Some((p - from).dot(per_point)),
                (None, Some(p)) => view.distance_along(pivot, along, p).map(|now| now - grip),
                _ => None,
            };
            if let Some(by) = by {
                view.drag = Some(Drag::Slide { axis, pivot, grip, by, screen });
            }
        }
        Some(Drag::Tilt { ring, grip, screen, .. }) if held.by(button) => {
            let half = std::f32::consts::PI;
            let angle = match (screen, pointer) {
                (Some((from, per_point)), Some(p)) => Some((p - from).dot(per_point)),
                (None, Some(p)) => view.angle_on(&ring, p).map(|now| now - grip),
                _ => None,
            };
            if let Some(angle) = angle {
                // The short way round from where it was taken.
                let angle = (angle + half).rem_euclid(std::f32::consts::TAU) - half;
                view.drag = Some(Drag::Tilt { ring, grip, angle, screen });
            }
        }
        Some(Drag::Scale { pivot, from, .. }) if held.by(button) => {
            if let Some(factor) = pointer.and_then(|p| view.scale_factor(pivot, from, p)) {
                view.drag = Some(Drag::Scale { pivot, from, factor });
            }
        }
        Some(Drag::Turn { angle }) if held.by(button) => {
            view.drag = Some(Drag::Turn { angle: angle - held.delta.x * 0.01 });
        }
        _ => {}
    }
    if held.cancelled() {
        // Escape: nothing moves.
        view.drag = None;
    }
    if !held.by(button) {
        match view.drag.take() {
            Some(Drag::Box { from, to, adds }) => {
                let inside = boxed(view, Rect::from_two_pos(from, to));
                if !(adds || command || shift) {
                    view.selection.clear();
                }
                if !inside.is_empty() {
                    view.start_selected = false;
                }
                for h in inside {
                    if !view.selection.contains(&h) {
                        view.selection.push(h);
                    }
                }
            }
            Some(Drag::FaceSpawn { object, point, facing, .. }) => {
                if let Some(o) = view.model.as_ref().and_then(|m| m.objects.get(object))
                    && o.spawn_facings.get(point).is_some_and(|was| *was != facing)
                {
                    let path = mg_edit::GffPath::root()
                        .item(o.kind.list(), o.index)
                        .item("SpawnPointList", point);
                    let edit = mg_edit::Edit::SetField {
                        key: view.git(),
                        path,
                        label: "Orientation".into(),
                        value: Some(mg_gff::Value::Float(facing)),
                    };
                    app.actions.push(Action::Apply(Command::new("Turn Spawn Point", vec![edit])));
                }
            }
            Some(Drag::MoveSpawn { object, point, at, was }) => {
                if let Some(o) = view.model.as_ref().and_then(|m| m.objects.get(object))
                    && at != was
                {
                    let path = mg_edit::GffPath::root()
                        .item(o.kind.list(), o.index)
                        .item("SpawnPointList", point);
                    let edits = [("X", at.x), ("Y", at.y), ("Z", at.z)]
                        .into_iter()
                        .map(|(label, v)| mg_edit::Edit::SetField {
                            key: view.git(),
                            path: path.clone(),
                            label: label.into(),
                            value: Some(mg_gff::Value::Float(v)),
                        })
                        .collect();
                    app.actions.push(Action::Apply(Command::new("Move Spawn Point", edits)));
                }
            }
            Some(Drag::MoveCorner { object, corner, at, was }) => {
                let o = view.model.as_ref().and_then(|m| m.objects.get(object));
                if let Some(mut outline) = o.map(|o| o.outline.clone())
                    && corner < outline.len()
                    && at.truncate() != was.truncate()
                {
                    outline[corner] = at;
                    let now = ui.input(|i| i.time);
                    reshape(app, view, object, &outline, ("Move Corner", "moved"), now);
                }
            }
            Some(Drag::Start { turn, at, facing, was, .. }) => {
                if turn && facing != was.1 {
                    turn_start_location(app, facing);
                } else if !turn && at != was.0 {
                    move_start_location(app, at);
                }
            }
            Some(drag @ Drag::Tilt { .. }) => {
                view.drag = Some(drag);
                let tilted = view.tilted();
                view.drag = None;
                commit_visuals(app, view, "Tilt", &tilted);
            }
            Some(drag @ Drag::Scale { .. }) => {
                view.drag = Some(drag);
                let scaled = view.scaled();
                view.drag = None;
                commit_scale(app, view, &scaled);
            }
            Some(drag) => {
                view.drag = Some(drag);
                let moved = view.dragged();
                let label = match drag {
                    Drag::Turn { .. } | Drag::Spin { .. } => "Rotate",
                    Drag::Lift { .. } | Drag::Slide { axis: 2, .. } => "Raise",
                    _ => "Move",
                };
                view.drag = None;
                // (Q and E's turning during it is in its moves: one command.)
                if !matches!(drag, Drag::Turn { .. } | Drag::Spin { .. }) {
                    view.key_turn = None;
                }
                match label {
                    "Raise" => commit_hand_moves(app, view, &moved, label),
                    // (Stick to Ground's: those set on the floor are put
                    // there as Drop to Ground puts them, the rest moved.)
                    "Move" if view.stick_to_ground && matches!(drag, Drag::Move { .. }) => {
                        if let Some(command) = moves_command(app, view, &moved, label, &sticks) {
                            app.actions.push(Action::Apply(command));
                        }
                    }
                    _ => commit_moves(app, view, &moved, label),
                }
            }
            None => {}
        }
    }
    // Q and E (Options › Keyboard) turn the selection by the snapping angle
    // (15° when free), Shift + Q and E by 90°; G drops it to the ground.
    // (While placing, they turn what is being placed instead.)
    if hovered && !typing && !placing && !read_only && !view.selection.is_empty() {
        use crate::keys::Cmd;
        // (Which were pressed first: what they do changes the app, not
        // the keys.)
        let pressed = |c: Cmd| ui.input(|i| app.keymap.pressed(i, c));
        let turns: Vec<f32> =
            turn_keys(view).into_iter().filter(|(cmd, _)| pressed(*cmd)).map(|t| t.1).collect();
        let drop = pressed(Cmd::DropToGround);
        let onto = pressed(Cmd::DropOntoObject);
        let (raise, lower) = (pressed(Cmd::SurfaceAbove), pressed(Cmd::SurfaceBelow));
        // (Turned at once, and made a command when the keys rest.)
        if !turns.is_empty() {
            let by: f32 = turns.iter().sum();
            let now = ui.input(|i| i.time);
            match &mut view.key_turn {
                Some(k) if k.selection == view.selection => {
                    k.by += by;
                    k.at = now;
                }
                _ => {
                    commit_key_turn(app, view, false);
                    view.key_turn =
                        Some(KeyTurn { selection: view.selection.clone(), by, at: now });
                }
            }
            ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(KEY_TURN_REST));
        }
        if drop {
            drop_to_ground(app, view);
        } else if onto {
            drop_onto_objects(app, view);
        } else if raise || lower {
            step_to_surface(app, view, raise);
        }
    }
    // And the start location's marker, selected: Q and E turn it.
    if hovered && !typing && !placing && view.start_is_selected() && view.drag.is_none() {
        let pressed = |c: crate::keys::Cmd| ui.input(|i| app.keymap.pressed(i, c));
        let by: f32 = turn_keys(view).into_iter().filter(|(c, _)| pressed(*c)).map(|t| t.1).sum();
        if by != 0.0
            && let Some((_, facing)) = start_on_ground(app, view)
        {
            turn_start_location(app, facing + by);
        }
    }
    // (Delete in a text field is the field's, as the tile selection has it:
    // it deleted the selection under the pointer too.)
    // (Nor while a list has the keyboard: a form's inventory, whose Delete
    // removes its rows.)
    if hovered
        && !typing
        && !read_only
        && !view.selection.is_empty()
        && !crate::list_keys::has_keyboard(ui.ctx())
        && ui.input(|i| i.key_pressed(egui::Key::Delete))
    {
        // (The pointer on a corner of a selected outline: that corner,
        // not the selection; at three corners, nothing.)
        let corner = view.pointer_over(ui).and_then(|p| view.corner_at(p));
        match corner {
            Some((object, corner)) => {
                remove_corner(app, view, object, corner, ui.input(|i| i.time));
            }
            None => delete(app, view),
        }
    }
    // Escape with nothing in hand (no drag, brush or paste, which it drops
    // first): nothing selected.
    let idle = !in_hand && view.drag.is_none() && !view.pasting && brush(app).is_none();
    if idle
        && !view.held.on
        && escaped(ui, response)
        && crate::terrain_mode::active(app, view).is_none()
    {
        view.selection.clear();
        view.tile_selection.clear();
        view.start_selected = false;
    }
}

/// Escape pressed over the view (not where a window in front of it, or
/// a field elsewhere, takes it; nor where it closes a menu, a list or a
/// popover of the header's that was open as the frame began): what is in
/// hand is put down.
pub(crate) fn escaped(ui: &egui::Ui, response: &egui::Response) -> bool {
    response.hovered()
        && ui.input(|i| i.key_pressed(egui::Key::Escape))
        && !mg_uikit::popover::Popover::any_open(ui.ctx())
        && !crate::widgets::escape_closes_a_popup(ui.ctx())
}

/// Escape over the view ([`escaped`]) or a right click on it: the brush,
/// a paste, an outline being drawn, a stroke, put down.
pub(crate) fn cancelled(ui: &egui::Ui, response: &egui::Response) -> bool {
    response.secondary_clicked() || escaped(ui, response)
}

/// The camera: Ctrl + drag moves it, Ctrl + right or middle drag (or a
/// middle drag) turns it, Alt + middle drag moves it (the middle drags
/// swapped with `middle_moves`, Options › Area › Middle drag moves the
/// view), the wheel zooms,
/// Ctrl + Shift + the wheel or a middle drag moves it up and down,
/// Alt + middle click (as in Blender) puts its focus on the ground
/// clicked; the keys of Options › Keyboard (WASD, the arrows
/// and the number keys).
fn camera_input(
    ui: &egui::Ui,
    view: &mut AreaView,
    response: &egui::Response,
    (alt, shift, command): (bool, bool, bool),
    // Options › Area's Middle drag moves the view; and Alt + left drag
    // moves it (it raises nothing here).
    (middle_moves, alt_pans): (bool, bool),
    keys: &crate::keys::Keymap,
    // The wheel is scaling the selection: it does not zoom.
    scaling: bool,
) -> bool {
    let rect = view.rect;
    // The keys drive the area view the pointer was in last, wherever the
    // pointer is now (over the palette, the module tree).
    let last = egui::Id::unique("area-view-camera-keys");
    if response.hovered() {
        ui.data_mut(|d| d.insert_temp(last, view.area));
    }
    // (The arrow keys are the camera's again, if a list or a panel had
    // them, once the pointer comes into the view, or moves or presses in
    // it: a pointer resting there, after a click on a tile, took back
    // every pane F6 gave them to, at the next frame.)
    let moved = ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO || i.pointer.any_pressed());
    let came_in = response.hovered() && !std::mem::replace(&mut view.pointer_was_in, true);
    if !response.hovered() {
        view.pointer_was_in = false;
    }
    // (Not the keys a command gave a pane, M4's U28 review: they are held
    // until a press, here or anywhere.)
    let held = crate::palette_view::keys_held(ui.ctx());
    let pressed = ui.input(|i| i.pointer.any_pressed());
    if response.hovered() && (if held { pressed } else { moved || came_in }) {
        crate::palette_view::give_arrows(ui.ctx(), false);
    }
    let active = ui.data(|d| d.get_temp::<ResRef>(last)) == Some(view.area);
    let focus_active = ui.data(|d| d.get_temp::<ResRef>(last)).is_none_or(|a| a == view.area);
    // Alt + middle click, as in Blender: the focus on the ground clicked,
    // at its height, the distance and the turn kept. Alt alone (a plain
    // middle click does nothing, so a short middle drag never jumps the
    // view), and not with another button down (the middle button
    // swinging the view in a drag of the selection).
    let others = ui.input(|i| {
        i.pointer.button_down(egui::PointerButton::Primary)
            || i.pointer.button_down(egui::PointerButton::Secondary)
    });
    let focus =
        (response.clicked_by(egui::PointerButton::Middle) && alt && !command && !shift && !others)
            .then(|| response.interact_pointer_pos())
            .flatten()
            .and_then(|pos| view.focus_at(pos));
    let held = view.held;
    // A press begun with Ctrl held, or with Alt where Alt + drag moves
    // the view, is the camera's until it is let go, the key held or not:
    // the one rule for every mode, each of which leaves such a press
    // alone. (Each mode had its own: Alt + drag moved the view in the
    // objects' mode only, selected tiles in Select Tiles and painted
    // with a tile brush.)
    let (pressed, primary) = ui.input(|i| (i.pointer.any_pressed(), i.pointer.primary_down()));
    if pressed {
        view.camera_press = command || (alt && alt_pans && primary);
    }
    let camera_drag = view.camera_press && held.by(egui::PointerButton::Primary);
    let Some(o) = &mut view.orbit else { return false };
    if let Some(p) = focus {
        o.target = p.clamp(
            Vec3::new(f32::MIN, f32::MIN, TARGET_HEIGHTS.0),
            Vec3::new(f32::MAX, f32::MAX, TARGET_HEIGHTS.1),
        );
    }
    let d = held.delta;
    // A right drag turns it too, as in most 3D views (Alt + right drag
    // turns the selection; a right click is still the menu). With Shift
    // held it turns as without: Shift shows the selection's handles, and
    // the view is turned to get at them.
    // A middle drag turns it and Alt + middle drag moves it, or the
    // other way round when asked (Options › Area).
    let middle = held.by(egui::PointerButton::Middle);
    let (middle_turns, middle_pans) =
        (middle && alt == middle_moves, middle && alt != middle_moves);
    let turning = middle_turns || (!alt && held.by(egui::PointerButton::Secondary));
    // What a pixel is on the ground at the target.
    let per_pixel = o.camera().per_point(rect.height());
    if command && shift && held.by(egui::PointerButton::Middle) {
        // Ctrl + Shift + middle drag: up and down, the view following the
        // pointer.
        raise(o, d.y * per_pixel);
    } else if turning {
        o.yaw -= d.x * 0.01;
        o.pitch = (o.pitch + d.y * 0.01).clamp(0.05, MAX_PITCH);
    } else if (command && held.by(egui::PointerButton::Primary)) || camera_drag || middle_pans {
        // The ground follows the pointer, a closed hand showing it held.
        // (GitHub issue 25.)
        pan(o, Vec2::new(-d.x, d.y) * per_pixel);
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    }
    let wheel = Wheel::read(ui);
    let scroll = if scaling { 0.0 } else { wheel.zoom };
    if scroll != 0.0 && response.hovered() && command && shift {
        // Ctrl + Shift + wheel: up and down, finer the nearer the view.
        raise(o, scroll * 0.0006 * o.distance);
    } else if scroll != 0.0 && response.hovered() {
        o.distance = wheel.zoomed(o.distance, (1.0, 2000.0));
    }
    // The ground following a sideways scroll as it does a drag.
    if wheel.sideways != 0.0 && response.hovered() && !scaling {
        pan(o, Vec2::new(-wheel.sideways, 0.0) * per_pixel);
    }
    use crate::keys::Cmd;
    // No key moves the camera while a field has the
    // keyboard (in a window over the view).
    // (A picture grid's focus is not a field's: it takes the arrows.)
    let typing = keyboard_taken(ui.ctx());
    let grid = mg_uikit::gallery::grid_has_focus(ui.ctx());
    // Nor the arrow keys while they are the palette's (after a click in
    // its tree, until the pointer is back in an area's view) or a picture
    // grid's (it has the focus).
    // Nor the letters and digits while a tree goes to its lines by them.
    let taken = crate::keys::Taken {
        arrows: grid || crate::palette_view::has_arrows(ui.ctx()),
        letters: crate::palette_view::letters_taken(ui.ctx()),
    };
    let focus_selection =
        focus_active && ui.input(|i| keys.pressed_but(i, Cmd::FocusSelection, typing, taken));
    if !active {
        return focus_selection;
    }
    let held = |c: Cmd| ui.input(|i| keys.held_but(i, c, typing, taken));
    let axis =
        |plus: Cmd, minus: Cmd| f32::from(u8::from(held(plus))) - f32::from(u8::from(held(minus)));
    let dt = ui.input(|i| i.stable_dt).min(0.1);
    let travel = Vec2::new(
        axis(Cmd::CameraRight, Cmd::CameraLeft),
        axis(Cmd::CameraForward, Cmd::CameraBack),
    );
    let turn = Vec2::new(
        axis(Cmd::CameraTurnRight, Cmd::CameraTurnLeft),
        axis(Cmd::CameraTiltUp, Cmd::CameraTiltDown),
    );
    let rise = axis(Cmd::CameraUp, Cmd::CameraDown);
    if travel != Vec2::ZERO {
        pan(o, travel * o.distance * dt);
    }
    if rise != 0.0 {
        raise(o, rise * o.distance * 0.25 * dt);
    }
    if turn != Vec2::ZERO {
        o.yaw -= turn.x * 1.5 * dt;
        o.pitch = (o.pitch + turn.y * 1.0 * dt).clamp(0.05, MAX_PITCH);
    }
    if travel != Vec2::ZERO || turn != Vec2::ZERO || rise != 0.0 {
        ui.ctx().request_repaint();
    }
    if !typing
        && ui.input(|i| keys.pressed(i, Cmd::Overview))
        && let Some(model) = &view.model
    {
        view.orbit = Some(Orbit::overview_over(model, view.ground.as_ref()));
    }
    focus_selection
}

/// Whether a field (or another widget) has the keyboard, so the view's
/// letter keys are not its: a picture grid's focus is not (it takes the
/// arrows and the Page keys alone, `mg_uikit::gallery::grid_has_focus`).
pub(crate) fn keyboard_taken(ctx: &egui::Context) -> bool {
    ctx.memory(|m| m.focused().is_some()) && !mg_uikit::gallery::grid_has_focus(ctx)
}

/// The objects (shown) whose position shows inside `rect`.
fn boxed(view: &AreaView, rect: Rect) -> Vec<(ObjectKind, usize)> {
    let Some(model) = &view.model else { return Vec::new() };
    model
        .objects
        .iter()
        .filter(|o| view.show[o.kind.index()] && !o.locked)
        .filter(|o| {
            let at = if o.kind.has_outline() && !o.outline.is_empty() {
                o.outline.iter().copied().sum::<Vec3>() / o.outline.len() as f32
            } else {
                o.position
            };
            view.screen_pos(at).is_some_and(|p| rect.contains(p))
        })
        .map(|o| (o.kind, o.index))
        .collect()
}

/// A blueprint dragged from the palette and dropped on the view: placed
/// where it was dropped (a door on the door hook in reach, unless Alt
/// keeps it free: [`door_at`]); a trigger or
/// encounter begins its outline there, to be drawn on with clicks.
fn drop_blueprint(app: &mut Moonglow, view: &mut AreaView, response: &egui::Response, key: ResKey) {
    let Some(kind) = ObjectKind::from_restype(key.restype) else { return };
    // (A widget being dragged leaves the view unhovered: the pointer's place.)
    let pointer = response.ctx.input(|i| i.pointer.latest_pos());
    let Some(at) = pointer.and_then(|pos| view.ground_at(pos, 0.0)) else { return };
    if kind.has_outline() {
        app.palette.selected = Some(key);
        view.outline = vec![at];
        app.log.info("Click each corner and double-click to close the outline");
        return;
    } else if kind == ObjectKind::Door {
        let off = hooks_off(&response.ctx);
        if let Some(door) = pointer.and_then(|pos| door_at(view, pos, off)) {
            place_door(app, view, key, door);
        }
    } else if let Some(at) = pointer.and_then(|pos| view.placed_at(pos, kind)) {
        place(app, view, key, at, view.ghost_turn, &[]);
    }
    // Placed, as a click places it: the palette's choice is let go (with
    // Shift it stays), so what was dropped can be picked up and moved
    // rather than a click placing another.
    if !response.ctx.input(|i| i.modifiers.shift) {
        app.palette.selected = None;
    }
}

/// An instance made directly from a gallery row, with the same defaults
/// as its wizard. Both the ghost and the object placed use it.
fn appearance_item(
    app: &Moonglow,
    dragged: &crate::appearance_gallery::DraggedAppearance,
    placement: mg_module::instances::Placement,
) -> Option<mg_gff::Struct> {
    use mg_module::instances::{Placing, instance};
    let game = app.game.as_deref()?;
    use crate::appearance_gallery::Kind;
    use mg_module::blueprints;
    let tag = blueprints::tag(&dragged.name);
    let blueprint = match dragged.kind {
        Kind::Waypoint => {
            blueprints::waypoint(ResRef::EMPTY, &tag, u8::try_from(dragged.row).ok()?, 0)
        }
        Kind::Placeable => {
            let mut blueprint = blueprints::placeable(ResRef::EMPTY, &dragged.name, 0);
            blueprint.root.set("Appearance", mg_gff::Value::Dword(dragged.row as u32));
            blueprint.root.set("Tag", mg_gff::Value::String(crate::text::encode(&tag)));
            // A static placeable cannot play a light's flicker.
            if let Ok(table) = game.table("placeables") {
                mg_module::lights::dynamic_if_flickering(&mut blueprint.root, &table);
            }
            blueprint
        }
        Kind::Creature | Kind::Door => return None,
    };
    let none = |_: ResRef| None;
    let placing = Placing { game, item: &none };
    instance(&placing, dragged.kind.restype(), &blueprint.root, placement, &[])
}

/// Place an appearance at the pointer, without creating a blueprint.
fn drop_appearance(
    app: &mut Moonglow,
    view: &mut AreaView,
    response: &egui::Response,
    dragged: &crate::appearance_gallery::DraggedAppearance,
) {
    use mg_module::instances::Placement;
    let pointer = response.ctx.input(|i| i.pointer.latest_pos());
    // (Where its ghost showed it: onto objects, stepped by Page Up and Down.)
    let kind = dragged.kind.object();
    let Some(at) = pointer.and_then(|pos| view.placed_at(pos, kind)) else {
        return;
    };
    let placement = Placement { position: at.to_array(), rotation: view.ghost_turn };
    let Some(item) = appearance_item(app, dragged, placement) else { return };
    let what = format!("Place {}", dragged.name);
    append_object(app, view, kind, item, what, "gallery");
}

/// Adds `item` at the end of the area's objects of `kind`, as one command
/// named `what` (with the edits of the plugins' handlers of objects
/// placed: `by` says what placed it), and selects it. Whether there was a
/// module to add it to.
fn append_object(
    app: &mut Moonglow,
    view: &mut AreaView,
    kind: ObjectKind,
    item: mg_gff::Struct,
    what: String,
    by: &'static str,
) -> bool {
    // (Put down onto an object, or stepped by Page Up and Page Down: a
    // small height set by hand, marked so: review 5.16 AV4.)
    let mut item = item;
    let at = ["XPosition", "YPosition", "ZPosition"].map(|l| item.float(l).unwrap_or(0.0));
    if hand_lifted(view.ground.as_ref(), kind, Vec3::from(at)) {
        item.set(mg_area::LIFTED, mg_gff::Value::Byte(1));
    }
    let Some(ws) = app.ws.as_mut() else { return false };
    let git = view.git();
    let index = ws.doc(&git).ok().and_then(|g| g.root.list(kind.list())).map_or(0, <[_]>::len);
    let edit = mg_edit::Edit::insert_item(git, mg_edit::GffPath::root(), kind.list(), index, item);
    let placed = mg_plugin::Selected::Object { area: git.resref, kind, index };
    let made = crate::plugin_events::Made::objects(by, vec![placed], false);
    app.actions.push(Action::ApplyMade(Command::new(what, vec![edit]), made));
    view.selection = vec![(kind, index)];
    true
}

/// How many blueprints the palette's Recent keeps.
const RECENT: usize = 12;

/// The palette's chosen blueprint, if it is one to place.
fn brush(app: &Moonglow) -> Option<ResKey> {
    let key = app.palette.selected.filter(|k| ObjectKind::from_restype(k.restype).is_some());
    key.filter(|_| clicks_place(app))
}

/// Whether a click on the view may place what is in hand to place (the
/// palette's blueprint, a gallery's appearance or light, the start
/// location): not with Paint on, which places only its own placeables
/// (none at all where none is chosen, a door or a waypoint not among
/// them). The ghost follows it: none where a click would place nothing.
fn clicks_place(app: &Moonglow) -> bool {
    !app.paint
}

/// Whether something is in hand for a click to place ([`clicks_place`]
/// or not).
fn to_place(app: &Moonglow) -> bool {
    let p = &app.palette;
    p.selected.is_some_and(|k| ObjectKind::from_restype(k.restype).is_some())
        || p.placing_appearance.is_some()
        || p.placing_light.is_some()
        || p.placing_start
}

/// Places blueprint `key` at `at` (a trigger or encounter along `outline`,
/// standing at its first point, its points in Aurora's order,
/// [`mg_module::instances::outline_order`]), as Aurora does, and selects
/// it.
fn place(
    app: &mut Moonglow,
    view: &mut AreaView,
    key: ResKey,
    at: Vec3,
    rotation: f32,
    outline: &[Vec3],
) {
    use mg_module::instances::{OUTLINE_LIFT, Placement};
    let Some(kind) = ObjectKind::from_restype(key.restype) else { return };
    // (`at` is on the grid already, or onto an object: `put_down_at`;
    // a door on its hook, `door_at`. Outlines are drawn point by point.)
    let ground = |p: Vec3| view.ground.as_ref().and_then(|g| g.height(p.truncate(), p.z));
    let position = at + Vec3::Z * lift(kind);
    let mut relative: Vec<[f32; 3]> = outline
        .iter()
        .map(|p| [p.x - at.x, p.y - at.y, ground(*p).unwrap_or(p.z) + OUTLINE_LIFT])
        .collect();
    if matches!(kind, ObjectKind::Trigger | ObjectKind::Encounter) {
        relative = in_aurora_order(&relative);
    }
    let placement = Placement { position: position.to_array(), rotation };
    let item = match instance_of(app, key, placement, &relative) {
        Ok(Some(item)) => item,
        Ok(None) => return,
        Err(e) => {
            app.log.error(e);
            return;
        }
    };
    if !append_object(app, view, kind, item, format!("Place {}", key.resref), "palette") {
        return;
    }
    // Remembered in the palette's Recent, the last first.
    let recent = &mut app.settings.palette_recent;
    let r = crate::palette_view::remembered(key);
    recent.retain(|x| *x != r);
    recent.insert(0, r);
    recent.truncate(RECENT);
}

/// Places door blueprint `key` where [`door_at`] said: on its hook,
/// facing as the hook does, or freely, turned as its ghost was.
fn place_door(app: &mut Moonglow, view: &mut AreaView, key: ResKey, door: DoorAt) {
    match door {
        DoorAt::Hook(h) => place(app, view, key, h.position, h.bearing, &[]),
        DoorAt::Free { at, .. } => place(app, view, key, at, view.ghost_turn, &[]),
    }
}

/// The snapping that applies this frame ([`AreaView::snap`]): the
/// settings', each flipped while V ([`SNAP_FLIP`]) is held during a drag
/// (a move, a turn, a handle's, the start location's, a blueprint dragged
/// to be placed, a paint stroke; not a box), with Shift too (the
/// handles'), not with Ctrl (Ctrl+V pastes).
fn snapping(app: &Moonglow, ctx: &egui::Context, view: &mut AreaView) {
    let placing = egui::DragAndDrop::has_any_payload(ctx) && view.ghost_shown.is_some();
    view.snap_dragging =
        placing || view.paint.painting || view.drag.is_some_and(|d| !matches!(d, Drag::Box { .. }));
    let typing = keyboard_taken(ctx);
    view.snap_flipped = view.snap_dragging
        && !typing
        && ctx.input(|i| i.key_down(SNAP_FLIP) && !i.modifiers.command);
    let s = app.settings.snapping;
    let flip = view.snap_flipped;
    view.snap = (
        (s.grid_on != flip).then(|| f32::from(s.grid) / 100.0),
        (s.angle_on != flip).then(|| f32::from(s.angle)),
    );
    view.turn_step = f32::from(s.angle);
    // (And Stick to Ground, flipped while Space is held during a move.)
    view.stick_flipped = matches!(view.drag, Some(Drag::Move { .. }))
        && !typing
        && ctx.input(|i| i.key_down(STICK_FLIP) && !i.modifiers.command);
    view.stick_to_ground = app.settings.stick_to_ground != view.stick_flipped;
}

/// The key that flips Stick to Ground while it is held during a drag
/// that moves the selection (not along an arrow), as V flips the
/// snapping: the owner's ruling of 12 December 2026, "E key: Space"
/// (free in every tool of the area view, under the thumb of a hand on W,
/// A, S and D, and Space on every keyboard layout). As V's, refused
/// while a widget has the keyboard (Space would press it too).
pub(crate) const STICK_FLIP: egui::Key = egui::Key::Space;

/// The key that flips the snapping while it is held during a drag, Shift
/// held or not: the owner's choice for 5.15.2 (5.15.0 had Ctrl, which
/// moves the camera; 5.15.1 F, which is Focus Selection's too). V is free
/// in the area view with and without Shift.
pub(crate) const SNAP_FLIP: egui::Key = egui::Key::V;

/// The turn keys and how far each turns (radians, anticlockwise): Q and E
/// by the Turn list's angle, on or off, Shift + Q and E by 90°.
fn turn_keys(view: &AreaView) -> [(crate::keys::Cmd, f32); 4] {
    use crate::keys::Cmd;
    let step = view.turn_step.to_radians();
    [
        (Cmd::TurnLeft, step),
        (Cmd::TurnRight, -step),
        (Cmd::TurnLeft90, std::f32::consts::FRAC_PI_2),
        (Cmd::TurnRight90, -std::f32::consts::FRAC_PI_2),
    ]
}

/// The tile (column, row) of a `width` by `height` area that ground point
/// `p` is in; `None` off the area. The one rule for it: the tile tools'
/// tile under the pointer, the ground's level there and the corner's
/// readout each had their own. (A brush's spot, `terrain_mode::spot`,
/// reaches half a tile past the edge, to the nearest tile.)
pub(crate) fn tile_of(p: Vec3, width: u32, height: u32) -> Option<(u32, u32)> {
    let (x, y) = ((p.x / TILE_SIZE).floor(), (p.y / TILE_SIZE).floor());
    let inside = x >= 0.0 && y >= 0.0 && x < width as f32 && y < height as f32;
    inside.then_some((x as u32, y as u32))
}

/// A polygon's corners (on screen, in order) added to `mesh` as a fan of
/// triangles in `color`: a walkmesh's face, an object's, a baked one.
fn fan(mesh: &mut egui::Mesh, points: &[Pos2], color: Color32) {
    let first = mesh.vertices.len() as u32;
    for p in points {
        mesh.colored_vertex(*p, color);
    }
    for k in 1..(points.len() as u32).saturating_sub(1) {
        mesh.add_triangle(first, first + k, first + k + 1);
    }
}

/// The twelve edges of the box `min`–`max` placed by `t`.
fn box_edges(t: glam::Mat4, min: Vec3, max: Vec3) -> impl Iterator<Item = (Vec3, Vec3)> {
    let c = mg_render::box_corners(min, max).map(|p| t.transform_point3(p));
    mg_render::BOX_EDGES.into_iter().map(move |(a, b)| (c[a], c[b]))
}

/// The farthest the game's camera stands from the player (metres; the
/// camera as a player enters, NWScript's SetCameraFacing): the view's fog
/// is measured from that near its target.
const GAME_CAMERA: f32 = mg_area::GAME_CAMERA;

/// The game's camera whose fog a view `distance` from its target shows
/// (`View::camera`): as near as the view, as the game's fog starts nearer
/// for its camera nearer the player, but no farther than [`GAME_CAMERA`]
/// (from farther off, [`view_fog`] moves the fog back); the game's own
/// as a player enters without a view yet.
///
/// `View::camera` wants the distance as the game keeps it (a script's
/// `SetCameraFacing` distance); the orbit's is an eye's, which the client
/// puts at the distance as given (`docs/findings.md`, "The client's
/// camera, read"). The orbit's is taken as it is.
/// The ground the skybox stands on in the view ([`View::ground`]): the
/// height of the orbit's target, which stands on the ground where the
/// view looks, as the client stands the sky on its player's ground; 0
/// with no orbit yet.
fn sky_ground(orbit: Option<Orbit>) -> f32 {
    orbit.map_or(0.0, |o| o.target.z)
}

fn fog_camera(distance: Option<f32>) -> f32 {
    distance.map_or(GAME_CAMERA, |d| d.min(GAME_CAMERA))
}

/// The game's fog `f` (for its camera at [`GAME_CAMERA`] or nearer:
/// `View::camera`) as a view `distance` from its target shows it. The
/// game measures fog from its camera, which stays near the player (at most
/// [`GAME_CAMERA`] off); the view often looks from much farther, where the
/// game's fog would hide what it looks at. So the fog is the game's as a
/// camera that near the target would see it: what is around the target
/// clear, the distance fading as in the game.
fn view_fog(f: mg_render::Fog, distance: f32) -> mg_render::Fog {
    let beyond = (distance - GAME_CAMERA).max(0.0);
    mg_render::Fog { start: f.start + beyond, end: f.end + beyond, ..f }
}

/// How opaque the tiles a tile brush's click would make are drawn.
const PREVIEW_OPACITY: f32 = 0.85;

/// How opaque a blueprint about to be placed is drawn. (At 0.6 a dark
/// model, a stone statue on cobbles, all but vanished into the ground
/// it stood on.)
const GHOST_OPACITY: f32 = 0.8;

/// How far above the ground an object of `kind` is placed (sounds, at
/// Aurora's height).
fn lift(kind: ObjectKind) -> f32 {
    if kind == ObjectKind::Sound { mg_area::SOUND_HEIGHT } else { 0.0 }
}

/// Blueprint `key` as an instance at `placement` (`relative`: an outline
/// from there), its blueprint (and items) as their editors have them, not
/// as last saved; an error if the blueprint can't be read.
fn instance_of(
    app: &mut Moonglow,
    key: ResKey,
    placement: mg_module::instances::Placement,
    relative: &[[f32; 3]],
) -> Result<Option<mg_gff::Struct>, String> {
    placing(app, |placing, read| {
        let blueprint = read(key).ok_or_else(|| format!("{key}: not found or not readable"))?;
        let made =
            mg_module::instances::instance(placing, key.restype, &blueprint, placement, relative);
        Ok(made)
    })
    .unwrap_or(Ok(None))
}

/// Makes placed objects of blueprints as their editors have them now, not
/// as last saved (the workspace is flushed first): the module's, else the
/// game's ([`mg_module::instances::with_placing`]). `None` without a
/// module or game data.
pub(crate) fn placing<R>(
    app: &mut Moonglow,
    f: impl FnOnce(&mg_module::instances::Placing<'_>, &dyn Fn(ResKey) -> Option<mg_gff::Struct>) -> R,
) -> Option<R> {
    let (Some(game), Some(ws)) = (app.game.as_deref(), app.ws.as_mut()) else { return None };
    let _ = ws.flush();
    Some(mg_module::instances::with_placing(game, Some(&ws.module), f))
}

/// Blueprint `key` as an object not yet placed (at the origin, unturned),
/// as the view would show it; `None` if it can't be read.
pub(crate) fn template(app: &mut Moonglow, key: ResKey) -> Option<mg_area::AreaObject> {
    let kind = ObjectKind::from_restype(key.restype)?;
    let placement = mg_module::instances::Placement { position: [0.0; 3], rotation: 0.0 };
    let item = instance_of(app, key, placement, &[]).ok().flatten()?;
    Some(mg_area::AreaObject::read(app.game.as_deref()?, kind, usize::MAX, &item))
}

/// The blueprint about to be placed, where it would go if the pointer
/// placed it now: one dragged (from the palette or the module tree) over
/// the view, else the palette's choice while the pointer is over it.
/// Snapped to the grid, a door on the hook in reach (else free, as
/// [`door_at`] has it); not for triggers and encounters (drawn point by
/// point).
fn ghost(app: &mut Moonglow, ui: &egui::Ui, view: &mut AreaView) -> Option<mg_area::AreaObject> {
    // (Said anew each frame: with the pointer off the view, no door goes
    // anywhere.)
    view.ghost_door = None;
    // (Nothing is placed in a read-only area.)
    if view.read_only.is_some() {
        return None;
    }
    let dragged = egui::DragAndDrop::payload::<crate::palette_view::Dragged>(ui.ctx());
    // An appearance dragged from the gallery, kept under its own key.
    type Appearance = crate::appearance_gallery::DraggedAppearance;
    // (Or taken by a click to place, the gallery's.)
    let appearance = egui::DragAndDrop::payload::<Appearance>(ui.ctx()).or_else(|| {
        let taken = app.palette.placing_appearance.clone().filter(|_| clicks_place(app));
        taken.map(std::sync::Arc::new)
    });
    let unnamed = appearance
        .as_ref()
        .and_then(|a| ResKey::parse(&format!("plc_app_{}", a.row), a.kind.restype()));
    // (With Paint on, the palette's choice is not placed by a click
    // ([`brush`]): the brush shows its own placeables, and nothing else.)
    let key = unnamed.or(dragged.map(|d| d.0)).or_else(|| brush(app));
    let Some(key) = key.filter(|_| !view.pasting && !view.ruler_on && view.outline.is_empty())
    else {
        view.ghost = None;
        return None;
    };
    let kind = ObjectKind::from_restype(key.restype).filter(|k| !k.has_outline())?;
    let pos = view.pointer_over(ui)?;
    // A door on the hook in reach, facing as it does; else (or with Alt)
    // freely, as the others go.
    let (at, rotation) = if kind == ObjectKind::Door {
        let door = door_at(view, pos, hooks_off(ui.ctx()))?;
        view.ghost_door = Some(door);
        match door {
            DoorAt::Hook(h) => (h.position, Some(h.bearing)),
            DoorAt::Free { at, .. } => (at, None),
        }
    } else {
        (view.placed_at(pos, kind)?, None)
    };
    // (Read again after the module changes too: the blueprint edited while
    // it is the brush looks as it does now.)
    let revision = app.ws.as_ref().map(|w| w.revision());
    let same = view.ghost.as_ref().is_some_and(|(k, _, _)| *k == key);
    if !same || view.ghost.as_ref().is_some_and(|(_, r, _)| *r != revision) {
        let placement = mg_module::instances::Placement { position: [0.0; 3], rotation: 0.0 };
        let item = match &appearance {
            Some(a) => appearance_item(app, a, placement),
            None => instance_of(app, key, placement, &[]).ok().flatten(),
        };
        let object = item.and_then(|item| {
            let game = app.game.as_deref()?;
            Some(mg_area::AreaObject::read(game, kind, usize::MAX, &item))
        });
        view.ghost = Some((key, revision, object));
        // A blueprint chosen anew starts unturned, where the pointer puts
        // it down.
        if !same {
            view.ghost_turn = 0.0;
            view.ghost_step = 0;
        }
    }
    let mut o = view.ghost.as_ref()?.2.clone()?;
    o.position = at + Vec3::Z * lift(kind);
    // A door on a hook faces as the hook does; the others (a free door
    // too) as Q and E turned them.
    o.rotation = rotation.unwrap_or(o.rotation + view.ghost_turn);
    Some(o)
}

/// Moves the camera's target along the ground: `by.x` to the right of the
/// view, `by.y` ahead.
fn pan(o: &mut Orbit, by: Vec2) {
    let ahead = Vec3::new(-o.yaw.cos(), -o.yaw.sin(), 0.0);
    let right = Vec3::new(ahead.y, -ahead.x, 0.0);
    o.target += right * by.x + ahead * by.y;
}

/// The lowest and highest the camera's target goes, metres: under the
/// deepest pits and over the tallest tiles.
const TARGET_HEIGHTS: (f32, f32) = (-50.0, 200.0);

/// Moves the camera's target (and so the camera) up by `by` metres.
fn raise(o: &mut Orbit, by: f32) {
    o.target.z = (o.target.z + by).clamp(TARGET_HEIGHTS.0, TARGET_HEIGHTS.1);
}

/// One command that puts each object (by its position in the model) where
/// the drag left it.
fn commit_moves(app: &mut Moonglow, view: &AreaView, moved: &[(usize, Vec3, f32)], label: &str) {
    if let Some(command) = moves_command(app, view, moved, label, &|_| false) {
        app.actions.push(Action::Apply(command));
    }
}

/// [`commit_moves`] for a height set by hand (Alt + drag, Page Up and
/// Page Down, Drop onto Object, Drop to Ground): each object's small lift
/// is marked so ([`hand_lift_edit`]).
fn commit_hand_moves(
    app: &mut Moonglow,
    view: &AreaView,
    moved: &[(usize, Vec3, f32)],
    label: &str,
) {
    if let Some(command) = moves_command(app, view, moved, label, &|_| true) {
        app.actions.push(Action::Apply(command));
    }
}

/// The edit that marks object `o`, standing at `to` with its height set
/// by hand, as lifted so ([`mg_area::LIFTED`]): where its height above
/// the floor under it is over 0 and up to [`ON_GROUND`], which a drag or
/// a copy would otherwise put on the floor; the mark taken away where it
/// is anywhere else. `None` where the mark is as it should be already.
pub(crate) fn hand_lift_edit(
    ground: Option<&Ground>,
    git: ResKey,
    o: &mg_area::AreaObject,
    to: Vec3,
) -> Option<mg_edit::Edit> {
    let want = hand_lifted(Some(ground?), o.kind, to);
    (want != o.lifted).then(|| mg_edit::Edit::SetField {
        key: git,
        path: mg_edit::GffPath::root().item(o.kind.list(), o.index),
        label: mg_area::LIFTED.into(),
        value: want.then_some(mg_gff::Value::Byte(1)),
    })
}

/// Whether an object of `kind` standing at `to`, its height set by hand,
/// is marked lifted ([`mg_area::LIFTED`]): it is over 0 and up to
/// [`ON_GROUND`] above the floor under it.
fn hand_lifted(ground: Option<&Ground>, kind: ObjectKind, to: Vec3) -> bool {
    let lift = ground.and_then(|g| g.floor_under(to.truncate(), to.z, SUNK)).map(|f| to.z - f);
    lifts(kind) && lift.is_some_and(|l| l > 0.0 && l <= ON_GROUND)
}

/// The command that stands each object (by its place in the model) where
/// `moved` says, turned as it says; none where nothing changes. Those of
/// a kind `hand` names have their height set by hand
/// ([`commit_hand_moves`]).
fn moves_command(
    app: &mut Moonglow,
    view: &AreaView,
    moved: &[(usize, Vec3, f32)],
    label: &str,
    hand: &dyn Fn(ObjectKind) -> bool,
) -> Option<Command> {
    let (Some(model), Some(ws)) = (&view.model, app.ws.as_mut()) else { return None };
    let git = view.git();
    let doc = ws.doc(&git).ok()?;
    let mut edits = Vec::new();
    // (A trigger moved across the ground goes back on it.)
    let on = |p: Vec2, near: f32| view.ground.as_ref().and_then(|g| g.height(p, near));
    for &(i, position, rotation) in moved {
        let o = &model.objects[i];
        let Some(s) = doc.root.list(o.kind.list()).and_then(|l| l.get(o.index)) else { continue };
        edits.extend(mg_area::edit::move_edits_on(git, o, s, position, rotation, Some(&on)));
        if hand(o.kind) {
            edits.extend(hand_lift_edit(view.ground.as_ref(), git, o, position));
        }
    }
    (!edits.is_empty()).then(|| Command::new(label, edits))
}

/// A scaling made a command, if it changes anything (a handle let go
/// where it was taken, a wheel turned back, changes nothing).
fn commit_scale(app: &mut Moonglow, view: &AreaView, scaled: &[(usize, mg_area::VisualTransform)]) {
    let model = view.model.as_ref();
    let changed = scaled
        .iter()
        .any(|(i, v)| model.is_some_and(|m| m.objects[*i].visual.unwrap_or_default() != *v));
    if changed {
        commit_visuals(app, view, "Scale", scaled);
    }
}

/// Ctrl + wheel with the pointer over the view scales the models of the
/// objects selected that take a scale (creatures, items, doors and
/// placeables that aren't static), as Aurora's does: shown at once, and
/// made one command when the wheel rests, Ctrl is let go or the selection
/// changes (Escape drops it). Whether the wheel was taken: the camera
/// then does not zoom by it. With nothing selected it does nothing, as
/// Aurora's (captured 2026-10-29: the view stayed as it was); with
/// something selected that takes no scale, or the pointer off the
/// selection, the wheel is the camera's (a static placeable selected: the
/// status line says why).
fn wheel_scales(
    app: &mut Moonglow,
    ui: &egui::Ui,
    view: &mut AreaView,
    response: &egui::Response,
    (command, shift): (bool, bool),
) -> bool {
    let now = ui.input(|i| i.time);
    if let Some(wheel) = &view.wheel_scale {
        let rest = WHEEL_REST - (now - wheel.at);
        if escaped(ui, response) {
            view.wheel_scale = None;
        } else if rest <= 0.0 || !command || wheel.selection != view.selection {
            let scaled = view.scaled_by(&wheel.selection, wheel.factor);
            view.wheel_scale = None;
            commit_scale(app, view, &scaled);
        } else {
            crate::jobs::repaint_in(ui.ctx(), rest);
        }
    }
    // (With Ctrl held, egui reports the wheel as a zoom.)
    let speed = ui.ctx().options(|o| o.input_options.scroll_zoom_speed);
    let turned = ui.input(|i| i.zoom_delta().ln()) / speed.max(f32::EPSILON);
    // The pointer on one of the selected objects (or a scaling under way,
    // which a model shrunk from under the pointer goes on with): elsewhere
    // Ctrl + wheel zooms slowly. With nothing selected it does nothing. Ctrl
    // also moves the view (Ctrl + drag), and a builder who then turned the
    // wheel to zoom scaled the placeable selected.
    let on_selected = || {
        view.wheel_scale.is_some()
            || response.hover_pos().and_then(|p| view.pick(p)).is_some_and(|i| view.selected(i))
    };
    let wheeled = turned != 0.0
        && command
        && !shift
        && response.hovered()
        && view.drag.is_none()
        && crate::terrain_mode::active(app, view).is_none();
    if wheeled && view.selection.is_empty() && view.wheel_scale.is_none() {
        return true;
    }
    if !(wheeled && on_selected()) {
        return false;
    }
    let Some(model) = &view.model else { return false };
    let chosen = || view.selection.iter().filter_map(|&(k, i)| model.object(k, i));
    if !chosen().any(|o| o.takes_visual_transform() && !o.locked) {
        if chosen().any(|o| o.kind == ObjectKind::Placeable && o.is_static) {
            view.wheel_refused = Some(now);
        }
        return false;
    }
    let selection = view.selection.clone();
    let wheel = view.wheel_scale.get_or_insert(WheelScale { selection, factor: 1.0, at: now });
    wheel.factor = (wheel.factor * (turned * WHEEL_SCALE).exp()).clamp(0.01, 100.0);
    wheel.at = now;
    ui.ctx().request_repaint();
    true
}

/// Makes a Ctrl + wheel scaling under way in any area a command at once
/// (before the module is saved: it is part of what is saved).
pub(crate) fn commit_wheel_scales(app: &mut Moonglow) {
    let pending: Vec<ResRef> =
        app.area_views.iter().filter(|(_, v)| v.wheel_scale.is_some()).map(|(a, _)| *a).collect();
    for area in pending {
        let Some(mut view) = app.area_views.remove(&area) else { continue };
        if let Some(wheel) = view.wheel_scale.take() {
            let scaled = view.scaled_by(&wheel.selection, wheel.factor);
            if let Some(command) = visuals_command(app, &view, "Scale", &scaled)
                && let Err(e) = app.apply(command)
            {
                app.log.error(e.to_string());
            }
        }
        app.area_views.insert(area, view);
    }
}

/// Drops a Ctrl + wheel scaling under way in any area (Undo, while one
/// is, takes that back): whether there was one.
pub(crate) fn drop_wheel_scale(app: &mut Moonglow) -> bool {
    let mut dropped = false;
    for view in app.area_views.values_mut() {
        dropped |= view.wheel_scale.take().is_some();
    }
    dropped
}

/// One command that gives each object (by its position in the model) the
/// visual transform a tilt or a scaling left it.
fn commit_visuals(
    app: &mut Moonglow,
    view: &AreaView,
    what: &str,
    tilted: &[(usize, mg_area::VisualTransform)],
) {
    if let Some(command) = visuals_command(app, view, what, tilted) {
        app.actions.push(Action::Apply(command));
    }
}

/// [`commit_visuals`]'s command, if it changes anything.
fn visuals_command(
    app: &mut Moonglow,
    view: &AreaView,
    what: &str,
    tilted: &[(usize, mg_area::VisualTransform)],
) -> Option<Command> {
    let (Some(model), Some(ws)) = (&view.model, app.ws.as_mut()) else { return None };
    let git = view.git();
    let doc = ws.doc(&git).ok()?;
    let mut edits = Vec::new();
    for &(i, visual) in tilted {
        let o = &model.objects[i];
        let Some(s) = doc.root.list(o.kind.list()).and_then(|l| l.get(o.index)) else { continue };
        edits.extend(mg_area::edit::visual_transform_edits(git, o, s, visual));
    }
    (!edits.is_empty()).then(|| Command::new(what, edits))
}

/// A double click on a placed object (ruling Q1, in either mode of the
/// Open editors switch): the Properties panel shown in front, the Right
/// Dock unfolded on it, the object selected whatever key was held (a
/// second click with Ctrl took it out of the selection: it is put back,
/// with the others), so that the panel shows it; in a dragged out area's
/// window its own pane shows it, and where that window is too narrow for
/// the pane, the Properties window opens. With Select Tiles in hand, the
/// window. Open in Tab and the context menu's Properties open the window
/// of today ([`open_properties`]).
fn show_properties(app: &mut Moonglow, view: &mut AreaView, kind: ObjectKind, index: usize) {
    // (With Select Tiles in hand the lower section is Tile Properties and
    // the objects are not selected: the window, as before the panel. Its
    // clicks are Select Tiles' own, which takes them before this, today.)
    if view.tile_mode {
        open_properties(app, view, kind, index);
        return;
    }
    if !view.selection.contains(&(kind, index)) {
        view.selection.push((kind, index));
        view.start_selected = false;
    }
    // (Asked for once the frame is drawn: while the editor area is drawn
    // the dock is out of `app`, and which editor is docked in front not
    // known.)
    app.actions.push(Action::ShowProperties(view.area));
}

/// Opens (or shows) the Properties of the placed object `index` of `kind`.
fn open_properties(app: &mut Moonglow, view: &AreaView, kind: ObjectKind, index: usize) {
    let path = mg_edit::GffPath::root().item(kind.list(), index);
    crate::properties_panel::pop_out(app, crate::Tab::Instance { area: view.area, path });
}

fn delete(app: &mut Moonglow, view: &mut AreaView) {
    let selected = std::mem::take(&mut view.selection);
    delete_objects(app, view, &selected, "Delete");
}

/// Deletes `objects` (kind and place in its list) from `view`'s area, as
/// one command named `label` (the selection let go: its places move).
pub(crate) fn delete_objects(
    app: &mut Moonglow,
    view: &mut AreaView,
    objects: &[(ObjectKind, usize)],
    label: &str,
) {
    let edits = mg_area::edit::delete_edits(view.git(), objects);
    view.selection.clear();
    // (A Ctrl + wheel scaling or Q and E's turning under way of these
    // alone goes with them: not made a step for what is deleted, nor
    // given to the objects that take their places.)
    let all_gone = |held: &[(ObjectKind, usize)]| held.iter().all(|o| objects.contains(o));
    if view.wheel_scale.as_ref().is_some_and(|w| all_gone(&w.selection)) {
        view.wheel_scale = None;
    }
    if view.key_turn.as_ref().is_some_and(|k| all_gone(&k.selection)) {
        view.key_turn = None;
    }
    // Objects after the deleted ones move up their lists: their Properties
    // would show others.
    let area = view.area;
    crate::tabs::close_tabs(&mut app.dock, |t| !t.edits_in(area));
    if !edits.is_empty() {
        app.actions.push(Action::Apply(Command::new(label, edits)));
    }
}

/// The palette's Replace Selected: each selected object of the
/// blueprint's type becomes one made from blueprint `key`, as Update
/// Instances makes one again ([`mg_module::instances::replaced`]): where
/// it stands, facing as it faces, with its outline (a trigger's or an
/// encounter's), its visual transform and an encounter's spawn points;
/// its tag, name, scripts and variables become the blueprint's, or, with
/// `own`, stay its own ([`mg_module::instances::replaced_keeping_own`]).
/// One command; objects of other types and locked ones are left. How many
/// were replaced.
pub(crate) fn replace_selected(app: &mut Moonglow, area: ResRef, key: ResKey, own: bool) -> usize {
    use mg_module::instances::{replaced, replaced_keeping_own};
    let Some(kind) = ObjectKind::from_restype(key.restype) else { return 0 };
    let Some(view) = app.area_views.get(&area) else { return 0 };
    let git = view.git();
    let chosen: Vec<usize> = view
        .selection
        .iter()
        .filter(|(k, _)| *k == kind)
        .filter(|&&(k, i)| {
            view.model.as_ref().and_then(|m| m.object(k, i)).is_some_and(|o| !o.locked)
        })
        .map(|&(_, i)| i)
        .collect();
    let Some(ws) = app.ws.as_mut() else { return 0 };
    let olds: Vec<(usize, mg_gff::Struct)> = match ws.doc(&git) {
        Ok(doc) => {
            let list = doc.root.list(kind.list()).unwrap_or(&[]);
            chosen.iter().filter_map(|&i| Some((i, list.get(i)?.clone()))).collect()
        }
        Err(_) => return 0,
    };
    let made = placing(app, |placing, read| {
        let blueprint = read(key)?;
        let mut edits = Vec::new();
        for (index, old) in &olds {
            let made = if own {
                replaced_keeping_own(placing, key.restype, old, &blueprint)
            } else {
                replaced(placing, key.restype, old, &blueprint)
            };
            let Some(item) = made else { continue };
            let (path, list) = (mg_edit::GffPath::root(), kind.list().to_string());
            edits.push(mg_edit::Edit::remove_item(git, path.clone(), list.clone(), *index));
            edits.push(mg_edit::Edit::insert_item(git, path, list, *index, item));
        }
        Some(edits)
    });
    let Some(made) = made else { return 0 };
    let Some(edits) = made else {
        app.log.error(format!("{key}: not found or not readable"));
        return 0;
    };
    let replaced = edits.len() / 2;
    if replaced == 0 {
        app.log.warn("Select objects of this blueprint's type in the area first");
        return 0;
    }
    let what = format!("Replace with {}", key.resref);
    // (Each is taken out and another put in its place: the selection,
    // which follows its objects, would let go of them. They stay
    // selected, as the objects in those places.)
    let selection = app.area_views.get(&area).map(|v| v.selection.clone());
    match app.apply_or_ask(Command::new(what, edits), None) {
        Ok(true) => {}
        Ok(false) => return 0,
        Err(e) => {
            app.log.error(e.to_string());
            return 0;
        }
    }
    if let (Some(view), Some(selection)) = (app.area_views.get_mut(&area), selection) {
        view.selection = selection;
    }
    replaced
}

/// Save as Prefab for the selection of `area`'s view (the palette's
/// Prefabs asks for it): whether there was a selection to save.
pub(crate) fn save_selection_as_prefab(app: &mut Moonglow, area: ResRef) -> bool {
    let Some(view) = app.area_views.remove(&area) else { return false };
    let clip = copy_selection(app, &view, false);
    app.area_views.insert(area, view);
    let Some(clip) = clip else { return false };
    app.prefab_save = Some((String::new(), clip));
    true
}

/// The selected objects, with their GIT structs and heights above the
/// ground, for the clipboard.
fn copy_selection(app: &mut Moonglow, view: &AreaView, cut: bool) -> Option<ObjectClip> {
    let model = view.model.as_ref()?;
    let doc = app.ws.as_mut()?.doc(&view.git()).ok()?;
    let mut objects = Vec::new();
    for &(kind, index) in &view.selection {
        let (Some(o), Some(s)) =
            (model.object(kind, index), doc.root.list(kind.list()).and_then(|l| l.get(index)))
        else {
            continue;
        };
        objects.push((o.clone(), s.clone(), view.lift_of(o)));
    }
    let anchor = objects.first()?.0.position;
    match ObjectClip::capture(app.ws.as_mut()?, view.git().resref, objects, anchor, cut) {
        Ok(clip) => Some(clip),
        Err(e) => {
            app.log.error(e.to_string());
            None
        }
    }
}

impl ObjectClip {
    pub(crate) fn capture(
        ws: &mut mg_edit::Workspace,
        area: mg_core::ResRef,
        mut objects: Vec<(mg_area::AreaObject, mg_gff::Struct, f32)>,
        anchor: Vec3,
        cut: bool,
    ) -> Result<Self, mg_edit::EditError> {
        if !cut {
            for (o, s, _) in &mut objects {
                mg_module::uuids::unassign(o.kind.restype(), s);
            }
        }
        let comments = objects
            .iter()
            .map(|(o, _, _)| mg_edit::comments::row(ws, area, o.kind, o.index).map(|r| r.cloned()))
            .collect::<Result<_, _>>()?;
        Ok(Self { objects, anchor, comments })
    }
}

/// Whether the position line shows the height a placeable would be
/// placed at (on a lake, its drawn water) rather than the ground under
/// the pointer: while a placeable is about to be placed where the
/// pointer is, from the palette (`ghost`, the kind of its ghost), by a
/// paste (`paste`, the kind of the clip's first object), or by Paint
/// (`paint`, placeables chosen). With nothing to place, it reports the
/// ground (the walkmesh) the pointer is over.
fn readout_afloat(ghost: Option<ObjectKind>, paste: Option<ObjectKind>, paint: bool) -> bool {
    ghost == Some(ObjectKind::Placeable) || paste == Some(ObjectKind::Placeable) || paint
}

/// Where a paste with the pointer at `pos` (Ctrl+V's, or the menu's
/// Paste where it was opened) puts its first object: the
/// area's point there, on a lake's drawn water where that object is a
/// placeable ([`AreaView::afloat_at`]).
fn paste_point(view: &AreaView, clip: &ObjectClip, pos: Pos2) -> Option<Vec3> {
    let at = view.area_point(pos)?;
    let placeable = clip.objects.first().is_some_and(|(o, _, _)| o.kind == ObjectKind::Placeable);
    Some(if placeable { view.afloat_at(pos, at) } else { at })
}

/// Where each copied object would stand with the first at `at` (the ground
/// under the pointer), and how it would be turned: the same places around
/// it, the same heights above the ground (outlines at their own), all
/// turned together by Q and E ([`AreaView::paste_turn`]). A door goes on
/// the door hook within [`DOOR_REACH`] of where it would stand, facing as
/// the hook does, as a door placed from the palette goes ([`door_at`]);
/// one hook to a door, and none with Alt held (`AreaView::hooks_off`).
/// The first door takes the hook Page Up or Page Down chose among those
/// stacked with its own ([`AreaView::picked_hook`]).
fn pasted_places(view: &AreaView, clip: &ObjectClip, at: Vec3) -> Vec<(Vec3, f32)> {
    // (Turned by Q and E as one, about where it is put down: each led
    // round with the rest, each facing turned with it but a sound's.)
    let round = Vec2::from_angle(view.paste_turn);
    let hooks = view.model.as_ref().filter(|_| !view.hooks_off);
    let mut taken: Vec<Vec3> = Vec::new();
    let mut first_door = true;
    view.paste_hook.set(None);
    clip.objects
        .iter()
        .map(|(o, _, lift)| {
            let xy = at.truncate() + round.rotate((o.position - clip.anchor).truncate());
            let r = if turns(o.kind) { o.rotation + view.paste_turn } else { o.rotation };
            if o.kind.has_outline() {
                return (xy.extend(o.position.z), r);
            }
            let ground = view.ground.as_ref().and_then(|g| {
                let z = g.height(xy, at.z)?;
                // (A placeable on a lake's drawn water, not its bed.)
                Some(if o.kind == ObjectKind::Placeable { g.afloat(xy, z) } else { z })
            });
            let p = xy.extend(ground.unwrap_or(at.z) + lift);
            let hook = hooks.filter(|_| o.kind == ObjectKind::Door).and_then(|m| {
                let free = |h: &&mg_area::DoorHook| !taken.contains(&h.position);
                let near = m.hooks_near(p, DOOR_REACH).find(free).copied();
                if !std::mem::take(&mut first_door) {
                    return near;
                }
                let hook = view.picked_hook(m, near);
                view.paste_hook.set(hook);
                hook
            });
            match hook {
                Some(h) => {
                    taken.push(h.position);
                    (h.position, h.bearing)
                }
                None => (p, r),
            }
        })
        .collect()
}

/// Places copies of the clipboard's objects with the first at `at` (one
/// command), and selects them.
fn paste_at(app: &mut Moonglow, view: &mut AreaView, at: Vec3) {
    let Some(clip) = app.object_clip.clone() else { return };
    let at = view.snapped(at);
    let git = view.git();
    let Some(ws) = app.ws.as_mut() else { return };
    let Ok(doc) = ws.doc(&git) else { return };
    let mut counts: std::collections::HashMap<ObjectKind, usize> = ObjectKind::ALL
        .into_iter()
        .map(|k| (k, doc.root.list(k.list()).map_or(0, <[_]>::len)))
        .collect();
    let mut edits = Vec::new();
    let copied = clip
        .objects
        .iter()
        .enumerate()
        .map(|(i, (o, _, _))| (o.kind, clip.comments.get(i).cloned().flatten()));
    let companion = match mg_edit::comments::paste(ws, git.resref, copied) {
        Ok(v) => v,
        Err(e) => {
            app.log.error(e.to_string());
            return;
        }
    };
    let mut selection = Vec::new();
    // (A trigger goes on this area's ground, the floor nearest the
    // pointer's; where the view has read no ground yet, its points keep
    // their heights.)
    let on = |p: Vec2, _: f32| view.ground.as_ref().and_then(|g| g.height(p, at.z));
    let mut ids = crate::blueprint::PastedIds::default();
    for ((o, s, _), (position, rotation)) in clip.objects.iter().zip(pasted_places(view, &clip, at))
    {
        let count = counts.get_mut(&o.kind).expect("every kind");
        let mut placed = mg_area::edit::moved_on(o, s, position, rotation, Some(&on));
        ids.reserve(ws, o.kind.restype(), &mut placed);
        edits.push(mg_edit::Edit::insert_item(
            git,
            mg_edit::GffPath::root(),
            o.kind.list(),
            *count,
            placed,
        ));
        selection.push((o.kind, *count));
        *count += 1;
    }
    if !edits.is_empty() {
        // (The plugins' handlers of objects pasted first, in the same
        // command: one Undo takes both back.)
        let pasted = (selection.iter())
            .map(|&(kind, index)| mg_plugin::Selected::Object { area: git.resref, kind, index })
            .collect();
        let pasted = crate::plugin_events::Made::objects("paste", pasted, true);
        edits.extend(companion);
        app.actions.push(Action::ApplyMade(Command::new("Paste", edits), pasted));
        // (The tags it puts on a second object are said as it is applied:
        // `tag_clash::made_by`.)
        view.selection = selection;
    }
}

/// Whether an object of this kind turns: all but sounds. A trigger or an
/// encounter turns by its outline, about the outline's middle.
fn turns(kind: ObjectKind) -> bool {
    kind != ObjectKind::Sound
}

/// Whether an object of this kind has a facing of its own (outlines and
/// sounds don't).
fn faces(kind: ObjectKind) -> bool {
    !kind.has_outline() && kind != ObjectKind::Sound
}

/// The rectangle an outline begun with one corner becomes at a click at
/// `to` once Alt was pressed: its sides along the area's own (east and north), the
/// two corners clicked opposite each other, the other two at their
/// heights' middle. `None` unless `alt` is held with one corner set, or
/// for a rectangle with no width or depth.
fn rectangle_to(outline: &[Vec3], to: Vec3, alt: bool) -> Option<[Vec3; 4]> {
    let [from] = outline else { return None };
    let across = (to - *from).truncate().abs();
    if !alt || across.x < 0.05 || across.y < 0.05 {
        return None;
    }
    let z = (from.z + to.z) / 2.0;
    Some([*from, Vec3::new(to.x, from.y, z), to, Vec3::new(from.x, to.y, z)])
}

/// What an object turns about on its own: an outline's middle, else where
/// it stands. (The middle in height too: an outline's corners have their
/// own, and a trigger on ground built up may be stored at height 0 with
/// its corners 5 m above, where its ring belongs.)
fn pivot(o: &mg_area::AreaObject) -> Vec3 {
    if o.kind.has_outline() && !o.outline.is_empty() {
        let low = o.outline.iter().copied().reduce(Vec3::min).unwrap_or(o.position);
        let high = o.outline.iter().copied().reduce(Vec3::max).unwrap_or(o.position);
        (low + high) / 2.0
    } else {
        o.position
    }
}

/// The way an object's turning ring is marked: its facing, or, for an
/// outline (which has none of its own), the way from its middle to its
/// first corner, so that the mark goes round as the outline is turned.
fn ring_mark(o: &mg_area::AreaObject) -> f32 {
    match o.outline.first().filter(|_| o.kind.has_outline()) {
        Some(first) => {
            let to = (*first - pivot(o)).truncate();
            if to.length() > 1e-4 { to.y.atan2(to.x) } else { o.facing() }
        }
        None => o.facing(),
    }
}

impl AreaView {
    /// Where each selected object stands and turns, turned in place by
    /// `by` radians (as Q and E turn it).
    fn turned(&self, by: f32) -> Vec<(usize, Vec3, f32)> {
        let Some(model) = &self.model else { return Vec::new() };
        // Together: all by the same angle about their middle, those that
        // don't turn (a sound) led round with the rest.
        if let Some(middle) = self.middle(model) {
            return self
                .selected_indices()
                .map(|i| {
                    let o = &model.objects[i];
                    let r = if turns(o.kind) { o.rotation + by } else { o.rotation };
                    (i, Self::turned_about(Some(middle), o.position, by), r)
                })
                .collect();
        }
        // (Snapped from where each was: the same as turning it a step at
        // a time, the steps being the snapping angle or a quarter turn.)
        self.selected_indices()
            .filter(|&i| turns(model.objects[i].kind))
            .map(|i| {
                let o = &model.objects[i];
                let r = mg_area::arrange::snap_rotation(o.rotation + by, self.snap.1);
                let about = o.kind.has_outline().then(|| pivot(o).truncate());
                (i, Self::turned_about(about, o.position, r - o.rotation), r)
            })
            .collect()
    }

    /// Q and E's turning under way, as [`AreaView::turned`] has it.
    fn key_turned(&self) -> Vec<(usize, Vec3, f32)> {
        self.key_turn.as_ref().map(|k| self.turned(k.by)).unwrap_or_default()
    }

    /// Whether Q and E's turning is under way (not yet a command).
    pub fn key_turning(&self) -> bool {
        self.key_turn.is_some()
    }
}

/// Stands `o` at `p`, turned to `r` (an outline's turn is its points', led
/// round its position).
fn pose(o: &mut mg_area::AreaObject, p: Vec3, r: f32) {
    let (was, round) = (o.position, Vec2::from_angle(r - o.rotation));
    let led = |q: &mut Vec3| *q = p + round.rotate((*q - was).truncate()).extend(q.z - was.z);
    if o.kind.has_outline() {
        o.outline.iter_mut().for_each(led);
        o.spawn_points.iter_mut().for_each(led);
    } else {
        o.rotation = r;
    }
    o.position = p;
}

/// A point of an encounter or trigger being dragged: its object's place in
/// the model, the point's place among its spawn points or corners, and
/// what is led.
type SpawnPosed = (usize, usize, Led);

/// What a drag leads of a point of an outline object: a spawn point to a
/// place or to face a way (radians), or a corner of the outline to a
/// place (on the ground, plus Aurora's lift, as drawn corners are).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Led {
    Spawn(Vec3),
    Face(f32),
    Corner(Vec3),
}

/// Poses `posed`, a copy of the model's objects `base` kept from frame
/// to frame: the objects posed last time (`last`) and those posed now are
/// set back to where `base` has them, then stood at `poses` (place in
/// the model, position, turn), given `visuals` and the spawn point led.
/// `last` becomes those posed now. The same as posing a fresh copy of
/// `base`, without copying it: a selection of thousands dragged copied
/// the whole area every frame.
fn pose_kept(
    posed: &mut [mg_area::AreaObject],
    last: &mut Vec<usize>,
    base: &[mg_area::AreaObject],
    poses: &[(usize, Vec3, f32)],
    visuals: &[(usize, mg_area::VisualTransform)],
    spawn: Option<SpawnPosed>,
) {
    let now: Vec<usize> = (poses.iter().map(|p| p.0))
        .chain(visuals.iter().map(|v| v.0))
        .chain(spawn.map(|s| s.0))
        .collect();
    // (What a pose changes of an object, set back; the lists only where
    // they differ: most objects have none.)
    for &i in last.iter().chain(&now) {
        let (Some(o), Some(was)) = (posed.get_mut(i), base.get(i)) else { continue };
        (o.position, o.rotation, o.visual) = (was.position, was.rotation, was.visual);
        if o.outline != was.outline {
            o.outline.clone_from(&was.outline);
        }
        if o.spawn_points != was.spawn_points {
            o.spawn_points.clone_from(&was.spawn_points);
        }
        if o.spawn_facings != was.spawn_facings {
            o.spawn_facings.clone_from(&was.spawn_facings);
        }
    }
    for &(i, p, r) in poses {
        if let Some(o) = posed.get_mut(i) {
            pose(o, p, r);
        }
    }
    for &(i, v) in visuals {
        if let Some(o) = posed.get_mut(i) {
            o.visual = Some(v);
        }
    }
    if let Some((object, point, to)) = spawn
        && let Some(o) = posed.get_mut(object)
    {
        let slot = match to {
            Led::Spawn(at) => o.spawn_points.get_mut(point).map(|p| (p, at)),
            Led::Corner(at) => o.outline.get_mut(point).map(|p| (p, at)),
            Led::Face(facing) => {
                if let Some(f) = o.spawn_facings.get_mut(point) {
                    *f = facing;
                }
                None
            }
        };
        if let Some((p, at)) = slot {
            *p = at;
        }
    }
    *last = now;
}

/// Many lines as one mesh, a quad a line (its edges not smoothed): the
/// boxes of a selection of hundreds, which as shapes of their own egui
/// lays out one by one, twelve an object.
pub(crate) fn lines_mesh(lines: &[([Pos2; 2], Stroke)]) -> egui::Mesh {
    let mut mesh = egui::Mesh::default();
    mesh.reserve_vertices(lines.len() * 4);
    mesh.reserve_triangles(lines.len() * 2);
    for &([a, b], stroke) in lines {
        let along = b - a;
        let length = along.length();
        if length <= 0.0 || !length.is_finite() {
            continue;
        }
        let side = egui::vec2(-along.y, along.x) / length * (stroke.width / 2.0);
        let first = mesh.vertices.len() as u32;
        for p in [a + side, b + side, b - side, a - side] {
            mesh.colored_vertex(p, stroke.color);
        }
        mesh.add_triangle(first, first + 1, first + 2);
        mesh.add_triangle(first, first + 2, first + 3);
    }
    mesh
}

/// From how many lines on the boxes of the objects selected or marked
/// are drawn as one mesh ([`lines_mesh`]): some eighty boxes. (Below it
/// they are egui's own, smoothed; as are the outlines of [`outlines`].)
pub(crate) const BOXES_MESHED: usize = 1000;

/// Outlines' lines as shapes to paint: egui's own line segments, their
/// edges smoothed, and past [`BOXES_MESHED`] of them one mesh (laid out
/// one by one, thousands took longer than the frame has).
pub(crate) fn outlines(lines: &[([Pos2; 2], Stroke)]) -> std::sync::Arc<[egui::Shape]> {
    if lines.len() > BOXES_MESHED {
        return std::sync::Arc::from([egui::Shape::mesh(lines_mesh(lines))]);
    }
    lines.iter().map(|&(points, stroke)| egui::Shape::LineSegment { points, stroke }).collect()
}

/// Makes Q and E's turning under way one command, and turns the view's
/// model with it at once: what is done after it before the area is read
/// again (G, a drag, another command) starts from where it left them.
/// (`now`: applied at once, rather than as an action after this frame's
/// others: before another edit, which then comes after it.)
fn commit_key_turn(app: &mut Moonglow, view: &mut AreaView, now: bool) {
    let Some(k) = view.key_turn.take() else { return };
    // (What it was begun on, not what is selected by now.)
    let selected = std::mem::replace(&mut view.selection, k.selection);
    let moved = view.turned(k.by);
    view.selection = selected;
    if let Some(command) = moves_command(app, view, &moved, "Rotate", &|_| false) {
        if !now {
            app.actions.push(Action::Apply(command));
        } else if let Err(e) = app.apply(command) {
            app.log.error(e.to_string());
        }
    }
    // (Refused where the area is another builder's by now, kept read-only:
    // then they are drawn as the file has them.)
    if crate::claims::read_only(app, view.area).is_none()
        && let Some(model) = view.model.as_mut()
    {
        for (i, p, r) in moved {
            pose(&mut model.objects[i], p, r);
        }
    }
    view.posed = None;
    view.lifts.borrow_mut().clear();
    view.drag_surfaces.borrow_mut().take();
}

/// Q and E's turning, each frame: made a command when the keys rest, the
/// selection changes, or the view is clicked or another key pressed (what
/// they do starts from where the turn left the selection); Escape drops
/// it, as it drops a Ctrl + wheel scaling.
fn key_turns(app: &mut Moonglow, ui: &egui::Ui, view: &mut AreaView, response: &egui::Response) {
    let Some(k) = &view.key_turn else { return };
    // (Not while the selection is dragged: the drag's command takes it.)
    let dragging = view
        .drag
        .is_some_and(|d| matches!(d, Drag::Move { .. } | Drag::Lift { .. } | Drag::Slide { .. }));
    // (Escape ends a drag with the pointer led off the view too, which
    // `escaped` doesn't see: the turn the drag carries is dropped with it,
    // not made a command once the drag is gone.)
    if escaped(ui, response) || (dragging && view.held.cancelled()) {
        view.key_turn = None;
        return;
    }
    let now = ui.input(|i| i.time);
    let rest = KEY_TURN_REST - (now - k.at);
    let turning = turn_keys(view).iter().any(|(c, _)| ui.input(|i| app.keymap.pressed(i, *c)));
    let other = ui.input(|i| {
        i.events.iter().any(|e| match e {
            egui::Event::Key { pressed: true, .. } => !turning,
            egui::Event::PointerButton { pressed: true, .. } => true,
            _ => false,
        })
    });
    if (rest <= 0.0 && !dragging) || k.selection != view.selection || other {
        commit_key_turn(app, view, false);
    } else if !dragging {
        crate::jobs::repaint_in(ui.ctx(), rest);
    }
    // (While dragged, no frame is asked for: the turn waits for the drag's
    // end, which is input and has a frame of its own. A wait asked for
    // then was the rest less the drag's length, negative once the drag
    // went on longer, and 4.1.0 stopped at it.)
}

/// Makes Q and E's turning under way in any area a command at once:
/// before another edit, a save, or the module going.
pub(crate) fn commit_key_turns(app: &mut Moonglow) {
    let pending: Vec<ResRef> =
        app.area_views.iter().filter(|(_, v)| v.key_turn.is_some()).map(|(a, _)| *a).collect();
    for area in pending {
        let Some(mut view) = app.area_views.remove(&area) else { continue };
        commit_key_turn(app, &mut view, true);
        app.area_views.insert(area, view);
    }
}

/// Drops Q and E's turning under way in any area (Undo, while one is,
/// takes that back): whether there was one.
pub(crate) fn drop_key_turn(app: &mut Moonglow) -> bool {
    let mut dropped = false;
    for view in app.area_views.values_mut() {
        dropped |= view.key_turn.take().is_some();
    }
    dropped
}

/// Turns each selected object to a facing of its own, at random (one
/// command): Aurora's random rotation, for scenery placed in numbers.
fn random_facing(app: &mut Moonglow, view: &AreaView) {
    let Some(model) = &view.model else { return };
    let moved: Vec<(usize, Vec3, f32)> = view
        .selected_indices()
        .filter(|&i| faces(model.objects[i].kind))
        .map(|i| {
            let o = &model.objects[i];
            let any = fastrand::f32() * std::f32::consts::TAU;
            (i, o.position, mg_area::arrange::snap_rotation(any, view.snap.1))
        })
        .collect();
    commit_moves(app, view, &moved, "Random Facing");
}

/// Puts the selected objects on the ground under them (creatures are
/// there already). A trigger or an encounter comes down, or up, as a
/// whole, until its lowest corner is on the ground under that corner.
fn drop_to_ground(app: &mut Moonglow, view: &AreaView) {
    let (Some(model), Some(ground)) = (&view.model, &view.ground) else { return };
    let moved: Vec<(usize, Vec3, f32)> = view
        .selected_indices()
        .filter_map(|i| {
            let o = &model.objects[i];
            if o.kind == ObjectKind::Creature {
                return None;
            }
            if o.kind.has_outline() {
                let low = o.outline.iter().copied().min_by(|a, b| a.z.total_cmp(&b.z))?;
                let xy = low.truncate();
                let z = ground.height(xy, low.z - 0.01).or_else(|| ground.height(xy, low.z))?;
                let by = z - low.z;
                return (by.abs() > 1e-4).then_some((i, o.position + Vec3::Z * by, o.rotation));
            }
            // The ground below it, else the nearest; for a placeable, a
            // lake's drawn water below it too.
            let xy = o.position.truncate();
            let z = match o.kind {
                ObjectKind::Placeable => ground
                    .floor_under_afloat(xy, o.position.z, 0.01)
                    .or_else(|| Some(ground.afloat(xy, ground.height(xy, o.position.z)?)))?,
                _ => ground
                    .height(xy, o.position.z - 0.01)
                    .or_else(|| ground.height(xy, o.position.z))?,
            };
            ((z - o.position.z).abs() > 1e-4).then_some((i, xy.extend(z), o.rotation))
        })
        .collect();
    commit_hand_moves(app, view, &moved, "Drop to Ground");
}

/// How far above an object Drop onto Object looks for a surface, meters:
/// enough for an object put near a table or an altar, on the ground beside
/// it or sunk into it, and short of the canopies of the trees around.
const ONTO_REACH: f32 = 2.0;

/// Drop onto Object (Shift+G): each selected object (not a creature, which
/// the game stands on the ground) is set on the surface below its center:
/// the top of a placeable or door there (their models, not their boxes),
/// up to [`ONTO_REACH`] above it, else the ground. For a skull on an altar
/// or a book on a table, which Aurora leaves to the height typed in.
fn drop_onto_objects(app: &mut Moonglow, view: &AreaView) {
    let Some(model) = &view.model else { return };
    let chosen: Vec<usize> = view.selected_indices().collect();
    // (Looked up for every object under every one chosen: a set.)
    let is_chosen: std::collections::HashSet<usize> = chosen.iter().copied().collect();
    let moved: Vec<(usize, Vec3, f32)> = chosen
        .iter()
        .filter_map(|&i| {
            let o = &model.objects[i];
            if o.kind == ObjectKind::Creature || o.kind.has_outline() {
                return None;
            }
            let from = o.position + Vec3::Z * ONTO_REACH;
            let z = view.surface_below(from, &|j| is_chosen.contains(&j))?;
            ((z - o.position.z).abs() > 1e-4).then_some((
                i,
                o.position.truncate().extend(z),
                o.rotation,
            ))
        })
        .collect();
    commit_hand_moves(app, view, &moved, "Drop onto Object");
}

/// How near a surface an object counts as standing on it, meters (what
/// moves it past the one it is on to the next).
const ON_SURFACE: f32 = 0.01;

/// Page Up and Page Down: the selection raised (`up`) or lowered to the
/// next flat surface above or below the first object selected, which it is
/// moved onto: the top of a placeable or door (a fruit onto a market
/// stall's counter, then its awning), a floor or bridge of the ground, the
/// ground. The others move with it, keeping their heights to it; creatures
/// and outlines stay (the game stands creatures on the ground).
fn step_to_surface(app: &mut Moonglow, view: &AreaView, up: bool) {
    let Some(model) = &view.model else { return };
    let Some(first) = view.selection.first().and_then(|&(k, i)| view.object_at(k, i)) else {
        return;
    };
    let o = &model.objects[first];
    if !lifts(o.kind) {
        let what = if o.kind == ObjectKind::Creature { "a creature" } else { "an outline" };
        app.log.warn(format!(
            "Not moved to a surface: the first object selected is {what}, which keeps to the ground"
        ));
        return;
    }
    let chosen: Vec<usize> = view.selected_indices().collect();
    let is_chosen: std::collections::HashSet<usize> = chosen.iter().copied().collect();
    let surfaces = view.surfaces_at(o.position.truncate(), &|j| is_chosen.contains(&j));
    let z = o.position.z;
    let to = match up {
        true => surfaces.iter().copied().find(|s| *s > z + ON_SURFACE),
        false => surfaces.iter().rev().copied().find(|s| *s < z - ON_SURFACE),
    };
    let Some(to) = to else {
        app.log.info(if up { "No surface above it" } else { "No surface below it" });
        return;
    };
    let by = to - z;
    let moved: Vec<(usize, Vec3, f32)> = chosen
        .iter()
        .map(|&i| &model.objects[i])
        .zip(&chosen)
        .filter(|(o, _)| lifts(o.kind))
        .map(|(o, &i)| (i, o.position + Vec3::Z * by, o.rotation))
        .collect();
    let label = if up { "Raise to Surface" } else { "Lower to Surface" };
    commit_hand_moves(app, view, &moved, label);
}

/// Page Up and Page Down while placing: the blueprint about to be placed
/// (put down at `at` by the pointer) one flat surface up (`up`) or down
/// from where it is shown, as [`step_to_surface`] moves a selection; it
/// stays as many surfaces from where the pointer puts it as the pointer
/// moves, and is placed so.
fn step_ghost(app: &mut Moonglow, view: &mut AreaView, at: Vec3, up: bool) {
    let (_, now) = view.stepped(at, view.ghost_step);
    let want = now + if up { 1 } else { -1 };
    let (_, got) = view.stepped(at, want);
    if got == want {
        view.ghost_step = want;
    } else {
        view.ghost_step = now;
        app.log.info(if up { "No surface above it" } else { "No surface below it" });
    }
}

/// Arranges the selection (lined up, spaced out, facing alike, mirrored),
/// keeping each object's height above the ground.
fn arrange_selection(
    app: &mut Moonglow,
    view: &AreaView,
    how: mg_area::arrange::Arrange,
    label: &str,
) {
    let Some(model) = &view.model else { return };
    let chosen: Vec<usize> = view.selected_indices().collect();
    let before: Vec<(Vec2, f32)> = chosen
        .iter()
        .map(|&i| (model.objects[i].position.truncate(), model.objects[i].rotation))
        .collect();
    let after = mg_area::arrange::arrange(how, &before);
    let moved: Vec<(usize, Vec3, f32)> = chosen
        .iter()
        .zip(after)
        .map(|(&i, (xy, r))| {
            let o = &model.objects[i];
            let position = view.moved(i, o, xy - o.position.truncate());
            (i, position, if faces(o.kind) { r } else { o.rotation })
        })
        .collect();
    commit_moves(app, view, &moved, label);
}

/// Locks the selected objects (or, with `false`, unlocks them) so clicks
/// and boxes pass them by.
fn set_locked(
    app: &mut Moonglow,
    view: &mut AreaView,
    objects: &[(ObjectKind, usize)],
    lock: bool,
) {
    let git = view.git();
    let edits: Vec<mg_edit::Edit> = objects
        .iter()
        .map(|&(kind, index)| mg_edit::Edit::SetField {
            key: git,
            path: mg_edit::GffPath::root().item(kind.list(), index),
            label: mg_area::LOCKED.into(),
            value: lock.then_some(Value::Byte(1)),
        })
        .collect();
    if lock {
        view.selection.clear();
    }
    if !edits.is_empty() {
        let label = if lock { "Lock" } else { "Unlock" };
        app.actions.push(Action::Apply(Command::new(label, edits)));
    }
}

/// What the area view's menu was opened on, worked out once before its
/// rows are drawn. (The selection looked up as a set: 5,000 selected,
/// each object looked for in the list took 2.8 ms a frame while the menu
/// was open.)
struct Opened {
    /// The one object selected.
    single: Option<(ObjectKind, usize)>,
    /// Several selected, all of one kind (Properties opens them together).
    same_kind: bool,
    /// Whether any object is selected.
    any: bool,
    /// The start location, where it is selected (alone).
    start: Option<(Vec3, f32)>,
    /// A corner of a selected outline the menu was opened on: the object,
    /// the corner, how many it has, its kind.
    corner: Option<(usize, usize, usize, ObjectKind)>,
    /// The tile under a click on the ground with no object there.
    tile: Option<(u32, u32)>,
    /// The kinds of the objects selected, one for each.
    kinds: Vec<ObjectKind>,
    /// The placeables selected: index, static, has a visual transform.
    placeables: Vec<(usize, bool, bool)>,
    /// The area's locked objects.
    locked: Vec<(ObjectKind, usize)>,
    /// The game's lights (placeables that are a light and nothing to see).
    lights: std::sync::Arc<Vec<StockLight>>,
    /// The selection, where every object is one of the game's lights.
    stock_chosen: Vec<(ObjectKind, usize)>,
    /// The selection, where every object is a light Moonglow made.
    made_chosen: Vec<(ObjectKind, usize)>,
    /// Whether Custom Light is on.
    custom: bool,
    /// The plugins' commands.
    commands: std::sync::Arc<[crate::plugins::PluginCommand]>,
}

impl Opened {
    fn of(app: &mut Moonglow, view: &AreaView) -> Self {
        let single = match view.selection.as_slice() {
            [one] => Some(*one),
            _ => None,
        };
        let same_kind = view.selection.len() > 1
            && view.selection.iter().all(|(k, _)| *k == view.selection[0].0);
        let editable = view.read_only.is_none();
        let start = view.start_is_selected().then(|| start_location(app, view.area)).flatten();
        let corner = view.menu_corner.and_then(|(object, corner)| {
            let o = view.model.as_ref()?.objects.get(object)?;
            (corner < o.outline.len()).then_some((object, corner, o.outline.len(), o.kind))
        });
        let chosen = view.selected_set();
        let placeables: Vec<(usize, bool, bool)> = view.model.as_ref().map_or_else(Vec::new, |m| {
            m.objects
                .iter()
                .filter(|o| o.kind == ObjectKind::Placeable)
                .filter(|o| chosen.contains(&(o.kind, o.index)))
                .map(|o| (o.index, o.is_static, o.visual.is_some()))
                .collect()
        });
        let locked: Vec<(ObjectKind, usize)> = view
            .model
            .as_ref()
            .map(|m| m.objects.iter().filter(|o| o.locked).map(|o| (o.kind, o.index)).collect())
            .unwrap_or_default();
        let lights = if editable { stock_lights(app) } else { Default::default() };
        // The game's lights selected, and those Moonglow made: each offered
        // only where every object selected is one, so gone through until
        // one is neither (5,000 placeables selected were each looked at
        // twice every frame the menu was open).
        let (mut stock_chosen, mut made_chosen) = (Vec::new(), Vec::new());
        if !lights.is_empty() {
            for &(k, i) in &view.selection {
                let at = view.object_at(k, i);
                let light = at
                    .zip(view.scene.as_ref().zip(view.model.as_ref()))
                    .and_then(|(i, (s, m))| s.bare_light(m, i));
                match light {
                    Some(l) if l.stock => stock_chosen.push((k, i)),
                    Some(_) => made_chosen.push((k, i)),
                    None => {
                        (stock_chosen, made_chosen) = (Vec::new(), Vec::new());
                        break;
                    }
                }
            }
        }
        let custom = !lights.is_empty() && crate::light_maker::generated_lights(app);
        Opened {
            single,
            same_kind,
            any: !view.selection.is_empty(),
            start,
            corner: corner.filter(|_| editable),
            tile: view.menu_tile,
            kinds: view.selection.iter().map(|(k, _)| *k).collect(),
            placeables,
            locked,
            lights,
            stock_chosen,
            made_chosen,
            custom,
            commands: if editable { app.plugin_menu_commands_cached() } else { Default::default() },
        }
    }

    /// Whether every object selected (one at least) is of kind `k`.
    fn all(&self, k: ObjectKind) -> bool {
        !self.kinds.is_empty() && self.kinds.iter().all(|x| *x == k)
    }
}

/// A submenu that needs `applies` (Position with objects selected,
/// Arrange with several): left out where it cannot apply
/// ([`menu::rulings::LEAVE_OUT_WHAT_CANNOT_APPLY`]), else grayed there.
fn submenu_if(
    ui: &mut egui::Ui,
    applies: bool,
    label: &str,
    add: impl FnOnce(&mut egui::Ui),
) -> Option<egui::Response> {
    if !applies && menu::rulings::LEAVE_OUT_WHAT_CANNOT_APPLY {
        return None;
    }
    Some(ui.add_enabled_ui(applies, |ui| mg_uikit::menu_button(ui, label, add).response).inner)
}

/// A fixed key as this system shows it (`Ctrl+C`; `⌘C` on a Mac), for a
/// menu row of a command the view reads by that key.
fn fixed_keys(ctx: &egui::Context, modifiers: egui::Modifiers, key: egui::Key) -> String {
    let mac = ctx.os() == egui::os::OperatingSystem::Mac;
    crate::keys::shown(&egui::KeyboardShortcut::new(modifiers, key), mac)
}

/// The context menu of the selection, or of the ground: its rows in the
/// groups every menu has (`menu::menu_groups`): what opens or looks
/// (Preview, Find in Palette, Focus Selection), Adjust Location,
/// Position and Arrange, what the object's type offers (Aurora's
/// `pmViewerArea`), Cut, Copy and Paste, what acts where it was opened
/// (a light, the start location, Test From Here), Reuse, the plugins'
/// commands, Delete; last, as in Aurora, Variables and Properties. Runs
/// of related commands are submenus of one level, as the wide header's
/// Shadows and Walkmesh keep theirs behind one button. A read-only area's
/// has what looks at it, nothing that changes it.
fn context_menu(app: &mut Moonglow, view: &mut AreaView, ui: &mut egui::Ui) {
    let on = Opened::of(app, view);
    let read_only = view.read_only.clone();
    // The tile clicked has its rows among the menu's with nothing
    // selected; with a selection (objects, or the start location, whose
    // rows the menu then has), in a submenu of its own (CM-9), or the
    // menu's first rows under a heading.
    let selected = on.any || on.start.is_some();
    let tile_rows = on.tile.filter(|_| read_only.is_none() && !selected);
    let tile_apart = on.tile.filter(|_| read_only.is_none() && selected);
    menu::menu_groups(ui, |ui, group| {
        if let Some(why) = &read_only {
            return read_only_rows(app, view, ui, &on, why, group);
        }
        match group {
            MenuGroup::About => {
                if let Some(t) = tile_rows {
                    mg_uikit::menu_heading(ui, crate::tile_select::heading(t));
                }
                if let Some(t) = tile_apart
                    && !menu::rulings::TILE_SUBMENU_WITH_A_SELECTION
                {
                    crate::tile_select::ground_items(app, view, ui, t);
                }
            }
            MenuGroup::Open => open_rows(app, view, ui, &on, true),
            MenuGroup::Edit => edit_rows(app, view, ui, &on),
            MenuGroup::Kind => {
                if let Some(t) = tile_rows {
                    crate::tile_select::ground_rows(app, view, ui, t, group);
                }
                kind_rows(app, view, ui, &on);
            }
            MenuGroup::Clipboard => clipboard_rows(app, view, ui, &on),
            MenuGroup::New => {
                if let Some(t) = tile_apart
                    && menu::rulings::TILE_SUBMENU_WITH_A_SELECTION
                {
                    crate::tile_select::ground_submenu(app, view, ui, t);
                }
                new_rows(app, view, ui, &on);
            }
            MenuGroup::View => {
                if let Some(t) = tile_rows {
                    crate::tile_select::ground_rows(app, view, ui, t, group);
                }
            }
            MenuGroup::Export => reuse_rows(app, view, ui, &on),
            MenuGroup::Plugins => plugin_rows(app, view, ui, &on),
            MenuGroup::Delete => {
                let keys = fixed_keys(ui.ctx(), egui::Modifiers::NONE, egui::Key::Delete);
                if menu::keyed_if(ui, on.any, menu::labels::DELETE, &keys)
                    .is_some_and(|r| r.clicked())
                {
                    delete(app, view);
                    ui.close();
                }
            }
            MenuGroup::Properties => {
                if let Some(t) = tile_rows {
                    crate::tile_select::ground_rows(app, view, ui, t, group);
                }
                properties_rows(app, view, ui, &on, true);
            }
        }
    });
}

/// A read-only area's menu, group by group: why it is read-only, what
/// looks (the Open group, as the editable menu has it but Conversation
/// and Inventory), the other tiles shown at the tile clicked, and
/// Properties.
fn read_only_rows(
    app: &mut Moonglow,
    view: &mut AreaView,
    ui: &mut egui::Ui,
    on: &Opened,
    why: &str,
    group: MenuGroup,
) {
    match group {
        MenuGroup::About => {
            mg_uikit::menu_note(ui, format!("{why}: read-only here"));
        }
        MenuGroup::Open => open_rows(app, view, ui, on, false),
        MenuGroup::View => {
            if let Some(t) = on.tile {
                crate::swaps::menu_items(view, ui, t);
            }
        }
        MenuGroup::Properties => properties_rows(app, view, ui, on, false),
        _ => {}
    }
}

/// The Open group: Preview, Open in Moonglow Viewer, the object's parts
/// (Conversation, Inventory: where the area may be changed), Find in
/// Palette, Go to Destination and Go to What Leads Here, Focus Selection.
/// They only look, so a read-only area's menu has them too.
fn open_rows(
    app: &mut Moonglow,
    view: &mut AreaView,
    ui: &mut egui::Ui,
    on: &Opened,
    editable: bool,
) {
    let single = on.single;
    // Preview: the object selected in the model viewer, as it is placed
    // (as its Properties' Preview shows it).
    let preview = single.filter(|(kind, _)| crate::tree::previewable(*kind));
    if menu::row_if(ui, preview.is_some(), menu::labels::PREVIEW)
        .is_some_and(|r| r.on_hover_text(menu::PREVIEW_TIP).clicked())
        && let Some((kind, index)) = preview
    {
        let path = mg_edit::GffPath::root().item(kind.list(), index);
        app.actions.push(Action::OpenTab(crate::Tab::InstanceModel { area: view.area, path }));
        ui.close();
    }
    // (As it is placed: its own colors and parts, as a blueprint of it.)
    if let Some((kind, index)) = single.filter(|(k, _)| {
        matches!(
            k,
            ObjectKind::Creature | ObjectKind::Item | ObjectKind::Placeable | ObjectKind::Door
        )
    }) {
        let path = mg_edit::GffPath::root().item(kind.list(), index);
        let source = crate::model_view::Source::Instance { area: view.area, path };
        crate::open_in_viewer::menu_row_for(app, ui, source);
    }
    if editable {
        let picked = single.and_then(|(k, i)| view.model.as_ref()?.object(k, i).cloned());
        if let Some(o) = &picked
            && let Some(dialog) = o.conversation
            && ui.button("Conversation").clicked()
        {
            let key = ResKey::new(dialog, ResType::DLG);
            let local = app.ws.as_ref().is_some_and(|w| w.module.contains(&key));
            app.actions.push(Action::OpenTab(if local {
                crate::Tab::Dialog(key)
            } else {
                crate::Tab::Resource(key)
            }));
            ui.close();
        }
        if let Some((kind, index)) = single.filter(|(k, _)| {
            matches!(k, ObjectKind::Creature | ObjectKind::Placeable | ObjectKind::Store)
        }) && ui.button("Inventory").clicked()
        {
            let path = mg_edit::GffPath::root().item(kind.list(), index);
            app.blueprint_pages.insert((view.git(), path.clone()), "Inventory");
            app.actions.push(Action::OpenTab(crate::Tab::Instance { area: view.area, path }));
            ui.close();
        }
    }
    // Find in Palette: the blueprint the object selected was made from,
    // shown in the Palette (`palette_view::find_in_palette`). For one
    // object at a time, as the module tree's menu has it.
    if let Some((kind, index)) = single
        && menu::find_in_palette(ui).clicked()
    {
        crate::palette_view::find_placed_in_palette(app, view.area, kind, index);
        ui.close();
    }
    // Go to Destination and Go to What Leads Here, for one placed door,
    // trigger or waypoint (`destination`).
    if let Some((kind, index)) = single
        && matches!(kind, ObjectKind::Door | ObjectKind::Trigger | ObjectKind::Waypoint)
        && let Some(links) = crate::destination::links(app)
    {
        let object = mg_edit::transition::Placed::new(view.area, kind, index);
        if let Some(to) = crate::destination::menu_items(ui, &links, object) {
            crate::destination::go(app, to);
        }
    }
    let keys = app.keymap.label(crate::keys::Cmd::FocusSelection, ui.ctx());
    if menu::keyed_if(ui, on.any || on.start.is_some(), "Focus Selection", &keys)
        .is_some_and(|r| r.clicked())
    {
        focus_selection(app, view);
        ui.close();
    }
}

/// The Edit group: Adjust Location… (the start location's too, at the
/// top as in Aurora's menu), Position, Arrange, Lock, Unlock All.
fn edit_rows(app: &mut Moonglow, view: &mut AreaView, ui: &mut egui::Ui, on: &Opened) {
    let any = on.any;
    if menu::row_if(ui, any || on.start.is_some(), "Adjust Location…").is_some_and(|r| r.clicked())
    {
        app.adjust = match on.start {
            Some(at) => Some(crate::area_tools::adjust_start(view.area, at)),
            None => crate::area_tools::adjust(view),
        };
        ui.close();
    }
    // The quick ways of setting where the selection stands and which way
    // it faces, together.
    submenu_if(ui, any, "Position", |ui| {
        mg_uikit::menu_rows(ui);
        use crate::keys::Cmd;
        let keys = |cmd| app.keymap.label(cmd, ui.ctx());
        let (drop, onto) = (keys(Cmd::DropToGround), keys(Cmd::DropOntoObject));
        let (above, below) = (keys(Cmd::SurfaceAbove), keys(Cmd::SurfaceBelow));
        if menu::keyed(ui, "Drop to Ground", &drop).clicked() {
            drop_to_ground(app, view);
            ui.close();
        }
        if menu::keyed(ui, "Drop onto Object", &onto)
            .on_hover_text("Lower each object onto the placeable, door, or ground below")
            .clicked()
        {
            drop_onto_objects(app, view);
            ui.close();
        }
        if menu::keyed(ui, "Up to the Next Surface", &above)
            .on_hover_text("Raise the selection to the next flat surface, such as a counter")
            .clicked()
        {
            step_to_surface(app, view, true);
            ui.close();
        }
        if menu::keyed(ui, "Down to the Next Surface", &below)
            .on_hover_text("Lower the selection to the next flat surface or the ground")
            .clicked()
        {
            step_to_surface(app, view, false);
            ui.close();
        }
        if ui
            .button("Random Facing")
            .on_hover_text("Turn each selected object randomly, respecting the snap angle")
            .clicked()
        {
            random_facing(app, view);
            ui.close();
        }
        // (Placeables alone: Bake Walkmesh to Transform…, Unbake.)
        crate::bake_view::menu_items(app, view, ui);
    })
    .map(|r| r.on_hover_text("Drop to Ground, Drop onto Object, Random Facing"));
    submenu_if(ui, view.selection.len() > 1, "Arrange", |ui| {
        mg_uikit::menu_rows(ui);
        use mg_area::arrange::Arrange;
        let items = [
            (
                Arrange::LineUpWestEast,
                "Line Up West–East",
                "On a west–east line through the first selected",
            ),
            (
                Arrange::LineUpSouthNorth,
                "Line Up South–North",
                "On a south–north line through the first selected",
            ),
            (Arrange::Distribute, "Space Evenly", "Evenly spaced between the two farthest apart"),
            (Arrange::SameFacing, "Face Alike", "Facing as the first selected does"),
            (Arrange::MirrorWestEast, "Mirror West–East", "Mirrored about the selection's middle"),
            (
                Arrange::MirrorSouthNorth,
                "Mirror South–North",
                "Mirrored about the selection's middle",
            ),
        ];
        for (how, text, hint) in items {
            if ui.button(text).on_hover_text(hint).clicked() {
                arrange_selection(app, view, how, text);
                ui.close();
            }
        }
    });
    if menu::row_if(ui, any, "Lock").is_some_and(|r| {
        r.on_hover_text("Skip locked objects when selecting (Unlock All includes them again)")
            .clicked()
    }) {
        let chosen = view.selection.clone();
        set_locked(app, view, &chosen, true);
        ui.close();
    }
    if !on.locked.is_empty() && ui.button(format!("Unlock All ({})", on.locked.len())).clicked() {
        set_locked(app, view, &on.locked, false);
        ui.close();
    }
}

/// The Kind group: what the objects' type offers (Aurora's
/// `pmViewerArea`).
fn kind_rows(app: &mut Moonglow, view: &mut AreaView, ui: &mut egui::Ui, on: &Opened) {
    let single = on.single;
    if let Some((kind, index)) = single.filter(|(k, _)| k.has_outline())
        && ui.button("Redraw Polygon").clicked()
    {
        view.redraw = Some((kind, index));
        view.outline.clear();
        ui.close();
    }
    // Opened on a corner of a selected outline: Remove Corner, off at
    // three corners (an outline keeps three).
    if let Some((object, corner, n, kind)) = on.corner {
        let item = ui.add_enabled(n > 3, egui::Button::new("Remove Corner"));
        let item = item.on_disabled_hover_text(least_corners(kind));
        if item.clicked() {
            remove_corner(app, view, object, corner, ui.input(|i| i.time));
            ui.close();
        }
    }
    // Placeables: static (part of the scenery; the game gives those no
    // visual transform, so they don't tilt) or dynamic.
    let git = view.git();
    let path = |i: usize| mg_edit::GffPath::root().item(ObjectKind::Placeable.list(), i);
    let set = |i: usize, label: &str, value: Option<mg_gff::Value>| mg_edit::Edit::SetField {
        key: git,
        path: path(i),
        label: label.into(),
        value,
    };
    let placeables = &on.placeables;
    if placeables.iter().any(|p| p.1)
        && ui
            .button("Make Dynamic")
            .on_hover_text("Clear Static to tilt or scale this placeable")
            .clicked()
    {
        let fixed = placeables.iter().filter(|p| p.1);
        let edits = fixed.map(|p| set(p.0, "Static", Some(mg_gff::Value::Byte(0)))).collect();
        app.actions.push(Action::Apply(Command::new("Make Dynamic", edits)));
        ui.close();
    }
    if placeables.iter().any(|p| !p.1)
        && ui
            .button("Make Static")
            .on_hover_text(
                "Make scenery static and remove its visual transform, disabling tilt and scale",
            )
            .clicked()
    {
        let mut edits = Vec::new();
        for p in placeables.iter().filter(|p| !p.1) {
            edits.push(set(p.0, "Static", Some(mg_gff::Value::Byte(1))));
            if p.2 {
                edits.push(set(p.0, "VisTransformList", None));
                edits.push(set(p.0, "VisualTransform", None));
            }
        }
        app.actions.push(Action::Apply(Command::new("Make Static", edits)));
        ui.close();
    }
    if on.all(ObjectKind::Door) {
        if ui.button("Reverse Door").clicked() {
            reverse_doors(app, view);
            ui.close();
        }
        initial_state(
            app,
            view,
            ui,
            &[(1, "Opened Forward"), (2, "Opened Backward"), (0, "Closed")],
        );
    }
    if on.all(ObjectKind::Placeable) {
        let states = [
            (0, "Default"),
            (1, "Opened"),
            (2, "Closed"),
            (3, "Destroyed"),
            (4, "Activated"),
            (5, "Deactivated"),
        ];
        initial_state(app, view, ui, &states);
    }
    if on.all(ObjectKind::Sound) {
        if ui.button("Mute").clicked() {
            set_on_selection(app, view, "Mute", "Active", Value::Byte(0));
            ui.close();
        }
        if ui.button("Turn On").clicked() {
            set_on_selection(app, view, "Turn On", "Active", Value::Byte(1));
            ui.close();
        }
    }
    // Lights: the game's selected given another color; those Moonglow
    // made, other settings (another row).
    if !on.stock_chosen.is_empty() && on.stock_chosen.len() == view.selection.len() {
        mg_uikit::menu_button(ui, "Light Color", |ui| {
            mg_uikit::menu_rows(ui);
            for light in on.lights.iter() {
                if light_button(ui, light).clicked() {
                    let row = Value::Dword(light.row as u32);
                    set_on_selection(app, view, "Light Color", "Appearance", row);
                    ui.close();
                }
            }
        });
    }
    if on.custom
        && !on.made_chosen.is_empty()
        && on.made_chosen.len() == view.selection.len()
        && ui.button("Change Light…").clicked()
    {
        let mut draft = crate::light_maker::LightDraft::new(app, view.area, None);
        draft.change = on.made_chosen.clone();
        app.light_draft = Some(draft);
        app.tools.bring = Some(crate::shell::Panel::LightMaker);
        ui.close();
    }
    if let Some((ObjectKind::Creature, index)) = single
        && ui.button("Levelup Wizard…").clicked()
    {
        let path = mg_edit::GffPath::root().item(ObjectKind::Creature.list(), index);
        crate::levelup_view::open(app, view.git(), path);
        ui.close();
    }
    if let Some((kind @ (ObjectKind::Creature | ObjectKind::Placeable), index)) = single
        && ui.button("Setup Store…").clicked()
    {
        crate::store_wizard::open(app, view.area, kind.list(), index);
        ui.close();
    }
    if let Some((ObjectKind::Placeable, index)) = single
        && ui.button("Add Popup Text…").clicked()
    {
        app.popup_text = Some(crate::store_wizard::PopupText::of(app, view.area, index));
        ui.close();
    }
    if on.all(ObjectKind::Waypoint) && ui.button("Create Set…").clicked() {
        view.set_name = Some(String::new());
        ui.close();
    }
}

/// Initial State, a door's or a placeable's: `states`, each the value of
/// `AnimationState` and its name.
fn initial_state(
    app: &mut Moonglow,
    view: &mut AreaView,
    ui: &mut egui::Ui,
    states: &[(u8, &str)],
) {
    mg_uikit::menu_button(ui, "Initial State", |ui| {
        mg_uikit::menu_rows(ui);
        for &(state, text) in states {
            if ui.button(text).clicked() {
                set_on_selection(app, view, "Initial State", "AnimationState", Value::Byte(state));
                ui.close();
            }
        }
    });
}

/// The Clipboard group (CM-6): Cut and Copy the selection, Paste where
/// the menu was opened; what the view's Ctrl+X, Ctrl+C and Ctrl+V do,
/// with their keys.
fn clipboard_rows(app: &mut Moonglow, view: &mut AreaView, ui: &mut egui::Ui, on: &Opened) {
    if !menu::rulings::AREA_CLIPBOARD_ROWS {
        return;
    }
    let ctx = ui.ctx().clone();
    let keys = |key| fixed_keys(&ctx, egui::Modifiers::COMMAND, key);
    if menu::keyed_if(ui, on.any, menu::labels::CUT, &keys(egui::Key::X))
        .is_some_and(|r| r.clicked())
    {
        copy_to_clipboard(app, view, &ctx, true);
        ui.close();
    }
    if menu::keyed_if(ui, on.any, menu::labels::COPY, &keys(egui::Key::C))
        .is_some_and(|r| r.clicked())
    {
        copy_to_clipboard(app, view, &ctx, false);
        ui.close();
    }
    if let Some(pos) = view.menu_pos.filter(|_| view.menu_at.is_some()) {
        let copied = app.object_clip.is_some();
        let paste = ui
            .add_enabled_ui(copied, |ui| menu::keyed(ui, menu::labels::PASTE, &keys(egui::Key::V)))
            .inner
            .on_disabled_hover_text("Nothing copied to paste");
        if paste.clicked() {
            view.paste_turn = 0.0;
            if let Some(at) = app.object_clip.as_ref().and_then(|clip| paste_point(view, clip, pos))
            {
                paste_at(app, view, at);
            }
            ui.close();
        }
    }
}

/// The selection copied to the clipboard (`cut`: and deleted), as Ctrl+C
/// and Ctrl+X do in the view.
fn copy_to_clipboard(app: &mut Moonglow, view: &mut AreaView, ctx: &egui::Context, cut: bool) {
    if view.selection.is_empty() {
        return;
    }
    app.object_clip = copy_selection(app, view, cut);
    if let Some(clip) = &app.object_clip {
        let n = clip.objects.len();
        let what = if n == 1 { "1 object".to_string() } else { format!("{n} objects") };
        crate::widgets::mark_clipboard(ctx, &what);
    }
    if cut && app.object_clip.is_some() && view.read_only.is_none() {
        delete(app, view);
    }
}

/// The New group: what acts where the menu was opened (not when it is
/// opened from the keys): a light, a spawn point, a waypoint, the start
/// location, Test From Here.
fn new_rows(app: &mut Moonglow, view: &mut AreaView, ui: &mut egui::Ui, on: &Opened) {
    let Some(at) = view.menu_at else { return };
    let single = on.single;
    // A light (the game's placeables that are a light and nothing to
    // see: "Light, White" and its kin) put where the menu was opened.
    if !on.lights.is_empty() {
        mg_uikit::menu_button(ui, "Add Light Here", |ui| {
            mg_uikit::menu_rows(ui);
            let at = view.menu_pos.map_or(at, |pos| view.afloat_at(pos, at));
            for light in on.lights.iter() {
                if light_button(ui, light).clicked() {
                    add_light(app, view, light, at);
                    ui.close();
                }
            }
            // (Lights of any color and reach, as content: only with the
            // option on.)
            if on.custom {
                let made = made_lights(app);
                if !made.is_empty() {
                    mg_uikit::menu_separator(ui);
                }
                for light in made.iter() {
                    if light_button(ui, light).clicked() {
                        let name = format!("Light, {}", light.name);
                        add_light_row(app, view, light.row, &name, at, false);
                        ui.close();
                    }
                }
                mg_uikit::menu_separator(ui);
                if ui
                    .button("Custom Light…")
                    .on_hover_text(
                        "Create a light with custom color, reach, and shadows in a chosen hak",
                    )
                    .clicked()
                {
                    let draft = crate::light_maker::LightDraft::new(app, view.area, Some(at));
                    app.light_draft = Some(draft);
                    app.tools.bring = Some(crate::shell::Panel::LightMaker);
                    ui.close();
                }
            }
        })
        .response
        .on_hover_text("Use the game's invisible light placeable without custom content");
    }
    if let Some((ObjectKind::Encounter, index)) = single
        && ui.button("Add Spawn Point").clicked()
    {
        add_spawn_point(app, view, index, at);
        ui.close();
    }
    if let Some((ObjectKind::Creature, index)) = single
        && ui.button("Create Waypoint").clicked()
    {
        create_waypoint(app, view, index, at);
        ui.close();
    }
    // The module's start location, here, facing the way the camera looks
    // (Aurora places it from the palette).
    if ui
        .button("Set Start Location Here")
        .on_hover_text("Start players here facing the camera's viewing direction")
        .clicked()
    {
        set_start_location(app, view, at, view_facing(view));
        ui.close();
    }
    // Test the module as it is now, starting here, facing the way the
    // camera looks: with the first local character, or one chosen in the
    // game's character selection.
    let tests = [
        (
            "Test From Here",
            "Start the game here with unsaved changes, without saving the module",
            false,
        ),
        (
            "Test From Here, Choose Character",
            "As Test From Here, choosing the character in the game",
            true,
        ),
    ];
    mg_uikit::menu_button(ui, "Test", |ui| {
        mg_uikit::menu_rows(ui);
        for (label, tip, choose) in tests {
            if ui.button(label).on_hover_text(tip).clicked() {
                let facing = view.orbit.as_ref().map_or(0.0, |o| o.yaw + std::f32::consts::PI);
                let area = view.area;
                let at = at.to_array();
                app.actions.push(Action::TestFromHere { area, at, facing, choose });
                ui.close();
            }
        }
    })
    .response
    .on_hover_text("Test From Here, and Test From Here, Choose Character");
}

/// The Export group: Reuse, what is selected kept to place again: a
/// blueprint of one (in the palette, or in an archive for another
/// module), a prefab of them.
fn reuse_rows(app: &mut Moonglow, view: &mut AreaView, ui: &mut egui::Ui, on: &Opened) {
    let single = on.single;
    submenu_if(ui, on.any, "Reuse", |ui| {
        mg_uikit::menu_rows(ui);
        if let Some((kind, index)) = single
            && ui.button("Add to Palette").clicked()
        {
            add_to_palette(app, view, kind, index);
            ui.close();
        }
        if let Some((kind, index)) = single
            && ui
                .button("Export as Blueprint…")
                .on_hover_text("Export the blueprint and its items to an .erf for another module")
                .clicked()
        {
            app.actions.push(Action::ExportObject { area: view.area, kind, index });
            ui.close();
        }
        if ui.button("Save as Prefab…").clicked() {
            app.prefab_save = copy_selection(app, view, false).map(|clip| (String::new(), clip));
            ui.close();
        }
    })
    .map(|r| r.on_hover_text("Save objects for reuse as a blueprint or prefab"));
}

/// The Plugins group: the plugins' commands for what is selected (with
/// nothing selected, for the area), run on it; with objects selected,
/// the area's own in The Area.
fn plugin_rows(app: &mut Moonglow, view: &mut AreaView, ui: &mut egui::Ui, on: &Opened) {
    let commands = &on.commands;
    if commands.is_empty() {
        return;
    }
    use mg_plugin::{Selected, Target};
    let area = view.area;
    let (kinds, selected): (Vec<Target>, Vec<Selected>) = if view.selection.is_empty() {
        (vec![Target::Area], vec![Selected::Area(area)])
    } else {
        let mut kinds: Vec<Target> = on.kinds.iter().map(|k| Target::Placed(*k)).collect();
        kinds.sort();
        kinds.dedup();
        let selected = view.selection.iter();
        (kinds, selected.map(|&(kind, index)| Selected::Object { area, kind, index }).collect())
    };
    if let Some(i) = crate::plugins::menu_commands(ui, commands, &kinds) {
        app.actions.push(crate::plugins::run_on(&commands[i], selected));
    }
    let area_kinds = [Target::Area];
    if !view.selection.is_empty() && commands.iter().any(|c| c.fits(&area_kinds)) {
        mg_uikit::menu_button(ui, "The Area", |ui| {
            mg_uikit::menu_rows(ui);
            if let Some(i) = crate::plugins::menu_commands(ui, commands, &area_kinds) {
                app.actions.push(crate::plugins::run_on(&commands[i], vec![Selected::Area(area)]));
            }
        });
    }
}

/// The Properties group, the menu's last as in Aurora's: Variables…
/// (where the area may be changed), then Properties (one object, or
/// several of one kind together).
fn properties_rows(
    app: &mut Moonglow,
    view: &mut AreaView,
    ui: &mut egui::Ui,
    on: &Opened,
    editable: bool,
) {
    if let Some((kind, index)) = on.single
        && editable
        && ui.button(menu::labels::VARIABLES).clicked()
    {
        let path = mg_edit::GffPath::root().item(kind.list(), index);
        crate::widgets::open_variables(app, view.git(), path);
        ui.close();
    }
    let one_kind = on.single.is_some() || on.same_kind;
    if menu::row_if(ui, one_kind, menu::labels::PROPERTIES).is_some_and(|r| r.clicked()) {
        match on.single {
            Some((kind, index)) => open_properties(app, view, kind, index),
            None => {
                let paths: Vec<_> = view
                    .selection
                    .iter()
                    .map(|(k, i)| mg_edit::GffPath::root().item(k.list(), *i))
                    .collect();
                app.actions.push(Action::OpenTab(crate::Tab::instances(view.area, paths)));
            }
        }
        ui.close();
    }
}

/// The start location's ring, meters across its radius.
const START_RING: f32 = 1.0;

/// Makes `at`, in the view's area, the module's start location (the
/// IFO's `Mod_Entry_*`), facing `facing` radians counter-clockwise from
/// east, as one command.
fn set_start_location(app: &mut Moonglow, view: &mut AreaView, at: Vec3, facing: f32) {
    let mut edits = vec![start_field("Mod_Entry_Area", Value::resref(view.area))];
    edits.extend(start_at(at));
    edits.extend(start_facing(facing));
    app.actions.push(Action::Apply(Command::new("Set Start Location", edits)));
    if !view.show_start {
        view.show_start = true;
        share_shown(app, view);
    }
}

/// The way the view looks along the ground (radians anticlockwise from
/// east): the way a start location set from it faces.
fn view_facing(view: &AreaView) -> f32 {
    view.orbit.as_ref().map_or(0.0, |o| o.yaw + std::f32::consts::PI)
}

/// Moves the start location to `at`, in the area it is in (a drag of its
/// marker).
pub(crate) fn move_start_location(app: &mut Moonglow, at: Vec3) {
    let edits = start_at(at).to_vec();
    app.actions.push(Action::Apply(Command::new("Move Start Location", edits)));
}

/// Turns the start location to face `facing` (a drag of its arrow's tip).
pub(crate) fn turn_start_location(app: &mut Moonglow, facing: f32) {
    let edits = start_facing(facing).to_vec();
    app.actions.push(Action::Apply(Command::new("Turn Start Location", edits)));
}

/// An edit of one of the IFO's fields.
pub(crate) fn start_field(label: &str, value: Value) -> mg_edit::Edit {
    mg_edit::Edit::SetField {
        key: crate::module_props::info_key(),
        path: mg_edit::GffPath::root(),
        label: label.into(),
        value: Some(value),
    }
}

pub(crate) fn start_at(at: Vec3) -> [mg_edit::Edit; 3] {
    [
        start_field("Mod_Entry_X", Value::Float(at.x)),
        start_field("Mod_Entry_Y", Value::Float(at.y)),
        start_field("Mod_Entry_Z", Value::Float(at.z)),
    ]
}

fn start_facing(facing: f32) -> [mg_edit::Edit; 2] {
    [
        start_field("Mod_Entry_Dir_X", Value::Float(facing.cos())),
        start_field("Mod_Entry_Dir_Y", Value::Float(facing.sin())),
    ]
}

/// A placeable appearance that is a light and nothing to see.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct StockLight {
    /// Its placeables.2da row.
    pub row: usize,
    pub name: String,
    pub color: Color32,
}

/// How far above the ground a light is put (a lamp's height).
const LIGHT_HEIGHT: f32 = 1.5;

/// The lights there are to place: placeables.2da's rows with a
/// `LightColor` whose model is the game's invisible one (`dag_invisible`):
/// "Light, Blue" to "Light, Yellow" in the game's own table, and any a
/// hak adds in the same way.
pub(crate) fn stock_lights(app: &Moonglow) -> std::sync::Arc<Vec<StockLight>> {
    lights(app).map(|l| l.0).unwrap_or_default()
}

/// The lights of placeables.2da, the game's ([`stock_lights`]) and those
/// Moonglow made ([`made_lights`]): found by going through the table
/// once for each reading of it (and of lightcolor.2da, which colors the
/// game's), and kept while the game data has those readings. The
/// area's menu and the status line of a light being placed asked for
/// them every frame: a persistent world's table has tens of thousands of
/// rows, for a list of some ten lights.
pub(crate) struct LightsKept {
    tables: [Option<std::sync::Arc<mg_2da::TwoDa>>; 2],
    lights: Lights,
}

/// The game's lights, and those Moonglow made.
type Lights = (std::sync::Arc<Vec<StockLight>>, std::sync::Arc<Vec<StockLight>>);

fn lights(app: &Moonglow) -> Option<Lights> {
    let game = app.game.as_deref()?;
    let table = game.table("placeables").ok()?;
    let tables = [Some(table), game.table("lightcolor").ok()];
    let same = |a: &Option<std::sync::Arc<mg_2da::TwoDa>>, b: &Option<_>| match (a, b) {
        (Some(a), Some(b)) => std::sync::Arc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    };
    let mut kept = app.lights_kept.borrow_mut();
    if !kept
        .as_ref()
        .is_some_and(|k| same(&k.tables[0], &tables[0]) && same(&k.tables[1], &tables[1]))
    {
        let colors = crate::tile_select::light_colors(app);
        let (stock, made) = lights_of(tables[0].as_deref()?, &colors);
        let lights = (std::sync::Arc::new(stock), std::sync::Arc::new(made));
        *kept = Some(LightsKept { tables, lights });
    }
    kept.as_ref().map(|k| k.lights.clone())
}

/// The lights among `table`'s rows (placeables.2da): the game's kind,
/// colored by `colors` (lightcolor.2da's rows), and those Moonglow made.
fn lights_of(table: &mg_2da::TwoDa, colors: &[Color32]) -> (Vec<StockLight>, Vec<StockLight>) {
    let (mut stock, mut made) = (Vec::new(), Vec::new());
    for row in 0..table.len() {
        let Some(model) = table.get(row, "ModelName") else { continue };
        let label = table.get(row, "Label").unwrap_or("Light");
        let name = label.strip_prefix("Light, ").unwrap_or(label).to_string();
        if mg_module::lights::is_generated(model) {
            let hex = name.strip_prefix('#').and_then(|h| h.get(..6));
            let rgb = hex.and_then(|h| u32::from_str_radix(h, 16).ok()).unwrap_or(0);
            let color = Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8);
            made.push(StockLight { row, name: name.clone(), color });
        }
        if model.eq_ignore_ascii_case("dag_invisible")
            && let Some(color) = table.get_int(row, "LightColor").filter(|c| *c > 0)
        {
            let color = usize::try_from(color).ok().and_then(|c| colors.get(c).copied());
            stock.push(StockLight { row, name, color: color.unwrap_or(Color32::BLACK) });
        }
    }
    (stock, made)
}

/// A light's row in a menu: its color and its name.
fn light_button(ui: &mut egui::Ui, light: &StockLight) -> egui::Response {
    light_row(ui, light, None)
}

/// A light's row: one button, a dot of its color inside its padding as an
/// icon is (not at the menu's very edge), then its name; with `on`, a
/// choice, filled while chosen. Its accessible name is the name alone.
fn light_row(ui: &mut egui::Ui, light: &StockLight, on: Option<bool>) -> egui::Response {
    let id = egui::IdSalt::new("mg-light-dot");
    let atoms = (egui::Atom::custom(id, egui::vec2(12.0, 12.0)), light.name.as_str());
    let button = match on {
        Some(on) => egui::Button::selectable(on, atoms),
        None => egui::Button::new(atoms),
    };
    let drawn = button.atom_ui(ui);
    if let Some(rect) = drawn.rect(id) {
        ui.painter().circle_filled(rect.center(), 5.0, light.color);
    }
    drawn.response
}

/// A light's row in the palette: its color and its name, chosen (`on`)
/// while it is about to be placed.
pub(crate) fn light_toggle(ui: &mut egui::Ui, light: &StockLight, on: bool) -> egui::Response {
    light_row(ui, light, Some(on))
}

/// Puts light `light` over the ground point `at`: a plain, static
/// placeable of that appearance, selected.
fn add_light(app: &mut Moonglow, view: &mut AreaView, light: &StockLight, at: Vec3) {
    add_light_row(app, view, light.row, &format!("Light, {}", light.name), at, false);
}

/// Puts a light of placeables.2da row `row` (named `name`) over the ground
/// point `at`, as [`add_light`] puts one of the game's: a light Moonglow
/// made too (`mg_module::lights`). `flickers`: a light just written that
/// flickers, made dynamic whether or not the game data read again has its
/// row yet (else the row tells it).
pub(crate) fn add_light_row(
    app: &mut Moonglow,
    view: &mut AreaView,
    row: usize,
    name: &str,
    at: Vec3,
    flickers: bool,
) {
    use mg_module::instances::Placement;
    let at = view.snapped(at) + Vec3::Z * LIGHT_HEIGHT;
    let dragged = crate::appearance_gallery::DraggedAppearance {
        kind: crate::appearance_gallery::Kind::Placeable,
        row,
        name: name.to_string(),
    };
    let placement = Placement { position: at.to_array(), rotation: 0.0 };
    let Some(mut item) = appearance_item(app, &dragged, placement) else { return };
    if flickers {
        mg_module::lights::make_flickering(&mut item);
    }
    let what = format!("Add {}", dragged.name);
    append_object(app, view, ObjectKind::Placeable, item, what, "light");
}

/// Change Light: every selected light given placeables.2da row `row`, a
/// light Moonglow made, in one command; dynamic where it flickers (the
/// game plays no static placeable's flicker; Plot too, which a static one
/// is by itself), static again where it no longer does, and otherwise as
/// it was.
pub(crate) fn change_light(app: &mut Moonglow, view: &AreaView, row: usize, flickers: bool) {
    let table = app.game.as_deref().and_then(|g| g.table("placeables").ok());
    let Some(ws) = app.ws.as_mut() else { return };
    let Ok(git) = ws.doc(&view.git()) else { return };
    let mut edits = Vec::new();
    for &(kind, index) in &view.selection {
        let path = mg_edit::GffPath::root().item(kind.list(), index);
        let set = |label: &str, value: Value| mg_edit::Edit::SetField {
            key: view.git(),
            path: path.clone(),
            label: label.into(),
            value: Some(value),
        };
        edits.push(set("Appearance", Value::Dword(row as u32)));
        let placed = path.get(&git.root);
        let was =
            placed.and_then(|p| p.integer("Appearance")).and_then(|r| usize::try_from(r).ok());
        let flickered =
            was.zip(table.as_deref()).is_some_and(|(r, t)| mg_module::lights::row_flickers(t, r));
        let is_static = placed.and_then(|p| p.integer("Static")).unwrap_or(0) != 0;
        if flickers {
            let plot = placed.and_then(|p| p.integer("Plot")).unwrap_or(0) != 0;
            if is_static {
                edits.push(set("Static", Value::Byte(0)));
            }
            if !plot {
                edits.push(set("Plot", Value::Byte(1)));
            }
        } else if !flickers && flickered && !is_static {
            edits.push(set("Static", Value::Byte(1)));
        }
    }
    app.actions.push(Action::Apply(Command::new("Change Light", edits)));
}

/// The lights Moonglow made that the game data has (placeables.2da rows
/// whose model is one of `mg_module::lights`'), each with its color as
/// its label says.
pub(crate) fn made_lights(app: &Moonglow) -> std::sync::Arc<Vec<StockLight>> {
    lights(app).map(|l| l.1).unwrap_or_default()
}

/// The light of placeables.2da row `row`: one of the game's, or one
/// Moonglow made.
fn light_of_row(app: &Moonglow, row: usize) -> Option<StockLight> {
    let stock = stock_lights(app).iter().find(|l| l.row == row).cloned();
    stock.or_else(|| made_lights(app).iter().find(|l| l.row == row).cloned())
}

/// Sets a field on every selected object (one command).
fn set_on_selection(app: &mut Moonglow, view: &AreaView, what: &str, label: &str, value: Value) {
    let edits = view
        .selection
        .iter()
        .map(|&(kind, index)| mg_edit::Edit::SetField {
            key: view.git(),
            path: mg_edit::GffPath::root().item(kind.list(), index),
            label: label.into(),
            value: Some(value.clone()),
        })
        .collect();
    app.actions.push(Action::Apply(Command::new(what, edits)));
}

/// Turns the selected doors half round (Aurora's Reverse Door).
fn reverse_doors(app: &mut Moonglow, view: &AreaView) {
    let moved: Vec<(usize, Vec3, f32)> = view
        .selection
        .iter()
        .filter_map(|&(k, i)| {
            let o = view.model.as_ref()?.object(k, i)?;
            let at = view.object_at(k, i)?;
            let turned = (o.rotation + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU);
            Some((at, o.position, turned))
        })
        .collect();
    commit_moves(app, view, &moved, "Reverse Door");
}

/// Adds a spawn point to encounter `index` at `at` (Aurora's Add Spawn
/// Point): a SpawnPointList entry (struct 2) in area coordinates.
fn add_spawn_point(app: &mut Moonglow, view: &AreaView, index: usize, at: Vec3) {
    let Some(ws) = app.ws.as_mut() else { return };
    let path = mg_edit::GffPath::root().item(ObjectKind::Encounter.list(), index);
    let count = ws
        .doc(&view.git())
        .ok()
        .and_then(|g| path.get(&g.root))
        .and_then(|s| s.list("SpawnPointList"))
        .map_or(0, <[_]>::len);
    let mut point = mg_gff::Struct::new(2);
    for (label, v) in [("X", at.x), ("Y", at.y), ("Z", at.z), ("Orientation", 0.0)] {
        point.set(label, Value::Float(v));
    }
    let edit = mg_edit::Edit::insert_item(view.git(), path, "SpawnPointList", count, point);
    app.actions.push(Action::Apply(Command::new("Add Spawn Point", vec![edit])));
}

/// An outline's points (X and Y relative to where the object stands) in
/// the order Aurora saves a trigger's or an encounter's: counterclockwise
/// from the point of smallest X, the earliest of equals
/// ([`mg_module::instances::outline_order`]); the game draws an area
/// transition whose points run clockwise not at all.
fn in_aurora_order(points: &[[f32; 3]]) -> Vec<[f32; 3]> {
    let xy: Vec<[f32; 2]> = points.iter().map(|p| [p[0], p[1]]).collect();
    mg_module::instances::outline_order(&xy).into_iter().map(|i| points[i]).collect()
}

/// Why a corner edit of an outline is refused.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Refused {
    /// It would cross itself (`mg_module::instances::outline_crosses`):
    /// the game takes an area transition's inside by the way its corners
    /// run, which such an outline runs both ways.
    Crosses,
    /// Two neighboring corners would be within 5 cm, as drawing takes no
    /// click so near the last.
    Close,
}

impl Refused {
    /// Why the outline `was` may not become `now`: what it would have
    /// that it had not (an outline that crossed itself already takes the
    /// edits that may untangle it).
    fn of(was: &[Vec3], now: &[Vec3]) -> Option<Refused> {
        let crosses = |o: &[Vec3]| {
            let xy: Vec<[f32; 2]> = o.iter().map(|p| [p.x, p.y]).collect();
            mg_module::instances::outline_crosses(&xy)
        };
        let close = |o: &[Vec3]| {
            let n = o.len();
            (0..n).any(|k| (o[k] - o[(k + 1) % n]).truncate().length() < 0.05)
        };
        if crosses(now) && !crosses(was) {
            Some(Refused::Crosses)
        } else if close(now) && !close(was) {
            Some(Refused::Close)
        } else {
            None
        }
    }

    /// Beside the corner while it is led there.
    fn chip(self) -> &'static str {
        match self {
            Refused::Crosses => "Crosses itself",
            Refused::Close => "On the next corner",
        }
    }

    /// The Status Bar's reason.
    fn why(self) -> &'static str {
        match self {
            Refused::Crosses => "the outline would cross itself",
            Refused::Close => "it would be on the next corner",
        }
    }
}

/// The outline of the object at `object` (its place in the model) made
/// `outline`, as [`redraw_outline`] makes it, in one step named
/// `label` ("Move Corner", "Add Corner", "Remove Corner"); or refused
/// ([`Refused`]), said in the Status Bar for four seconds as "Corner not
/// {`done`}: why".
fn reshape(
    app: &mut Moonglow,
    view: &mut AreaView,
    object: usize,
    outline: &[Vec3],
    (label, done): (&str, &str),
    now: f64,
) {
    let Some(o) = view.model.as_ref().and_then(|m| m.objects.get(object)) else { return };
    let (kind, index) = (o.kind, o.index);
    if let Some(refused) = Refused::of(&o.outline, outline) {
        view.corner_refused = Some((format!("Corner not {done}: {}", refused.why()), now));
        return;
    }
    view.corner_refused = None;
    redraw_outline(app, view, (kind, index), outline, StandAt::FirstSaved, label);
}

/// Removes corner `corner` of the outline of the object at `object` (its
/// place in the model), as [`reshape`] does; at three corners, refused
/// and said why (an outline keeps three).
fn remove_corner(app: &mut Moonglow, view: &mut AreaView, object: usize, corner: usize, now: f64) {
    let Some(o) = view.model.as_ref().and_then(|m| m.objects.get(object)) else { return };
    if corner >= o.outline.len() {
        return;
    }
    if o.outline.len() <= 3 {
        let why = least_corners(o.kind).replacen('A', "a", 1);
        view.corner_refused = Some((format!("Corner not removed: {why}"), now));
        return;
    }
    let mut outline = o.outline.clone();
    outline.remove(corner);
    reshape(app, view, object, &outline, ("Remove Corner", "removed"), now);
}

/// Why a trigger's or encounter's last three corners stay: Remove
/// Corner's tooltip.
fn least_corners(kind: ObjectKind) -> &'static str {
    match kind {
        ObjectKind::Encounter => "An encounter keeps at least three corners",
        _ => "A trigger keeps at least three corners",
    }
}

/// Where a redrawn outline puts its object: at its first corner as given
/// (Redraw Polygon's first click, as Aurora's puts it) or at its first
/// corner as saved (the corner handles' edits, which have no click).
#[derive(Debug, Clone, Copy, PartialEq)]
enum StandAt {
    FirstClick,
    FirstSaved,
}

/// Replaces a trigger's or encounter's outline with `outline` (world
/// points; each put on the ground plus Aurora's lift), as Aurora's Redraw
/// Polygon does, in one step named `label`: the object moved to the first
/// corner (`at`, [`StandAt`]) at height 0, its `XPosition`, `YPosition`
/// and `ZPosition` (which the game adds to the points': an object lifted or
/// pasted off the ground comes back down onto it), and the points relative
/// to it in Aurora's order ([`in_aurora_order`]: counterclockwise from the
/// point of smallest X, the earliest of equals). Triggers and encounters alike: Aurora's captures
/// `transition-triggers/36-r2-e-redraw.mod` (a trigger) and
/// `encounter-redraw/01-redrawn.mod` (encounters raised 0.5 m and 2 m).
fn redraw_outline(
    app: &mut Moonglow,
    view: &AreaView,
    (kind, index): (ObjectKind, usize),
    outline: &[Vec3],
    at: StandAt,
    label: &str,
) {
    let Some(o) = view.model.as_ref().and_then(|m| m.object(kind, index)) else { return };
    let Some(&first) = outline.first() else { return };
    let (id, labels) = match kind {
        ObjectKind::Trigger => (3, ["PointX", "PointY", "PointZ"]),
        _ => (1, ["X", "Y", "Z"]),
    };
    // (The first as saved stays first relative to itself: a difference
    // rounds the same way as the values it is of.)
    let stand = match at {
        StandAt::FirstClick => first,
        StandAt::FirstSaved => {
            let xy: Vec<[f32; 2]> = outline.iter().map(|p| [p.x, p.y]).collect();
            mg_module::instances::outline_order(&xy).first().map_or(first, |&i| outline[i])
        }
    };
    let lift = mg_module::instances::OUTLINE_LIFT;
    let relative: Vec<[f32; 3]> = outline
        .iter()
        .map(|p| {
            let ground = view.ground.as_ref().and_then(|g| g.height(p.truncate(), p.z));
            [p.x - stand.x, p.y - stand.y, ground.unwrap_or(p.z) + lift]
        })
        .collect();
    let points = in_aurora_order(&relative)
        .into_iter()
        .map(|c| {
            let mut s = mg_gff::Struct::new(id);
            for (label, v) in labels.iter().zip(c) {
                s.set(label, Value::Float(v));
            }
            s
        })
        .collect();
    let path = mg_edit::GffPath::root().item(kind.list(), index);
    let mut edits = Vec::new();
    let place = [("XPosition", o.position.x, stand.x), ("YPosition", o.position.y, stand.y)];
    for (field, was, now) in place.into_iter().chain([("ZPosition", o.position.z, 0.0)]) {
        if was != now {
            let (key, path) = (view.git(), path.clone());
            let value = Some(Value::Float(now));
            edits.push(mg_edit::Edit::SetField { key, path, label: field.into(), value });
        }
    }
    let value = Some(Value::List(points));
    edits.push(mg_edit::Edit::SetField { key: view.git(), path, label: "Geometry".into(), value });
    app.actions.push(Action::Apply(Command::new(label, edits)));
}

/// The waypoints' tags of the module's areas, kept area by area: an area
/// not open is read from the module's copy of its GIT, once for each
/// copy of its bytes the module holds, and not kept as a document (as
/// `mg_module::tags::TagCache` reads tags). Create Waypoint and Create
/// Set read every area's GIT into the workspace at each click, where
/// they stayed until the next save: seconds, in a world of thousands of
/// areas.
#[derive(Debug, Default)]
pub(crate) struct WaypointTags {
    parts: std::collections::HashMap<ResRef, TagsRead>,
}

/// An area's GIT as the module held it (its bytes), and its waypoints'
/// tags as read from it.
type TagsRead = (std::sync::Arc<[u8]>, Vec<Vec<u8>>);

impl WaypointTags {
    /// Every waypoint's tag in the module as it is now (the documents
    /// the workspace holds as they are edited, the module's bytes for
    /// the rest), as the game's codepage reads them.
    fn of(&mut self, ws: &mg_edit::Workspace) -> Vec<String> {
        let tags_of = |git: &mg_gff::Struct| -> Vec<Vec<u8>> {
            let waypoints = git.list(ObjectKind::Waypoint.list()).unwrap_or(&[]);
            waypoints.iter().filter_map(|w| w.string("Tag").map(<[u8]>::to_vec)).collect()
        };
        let git = |area: ResRef| ResKey::new(area, ResType::GIT);
        // (Those gone, or held by the workspace now, are let go.)
        self.parts.retain(|a, _| ws.module.contains(&git(*a)) && ws.loaded(&git(*a)).is_none());
        let mut areas: Vec<ResRef> = ws.module.keys_of(ResType::ARE).map(|k| k.resref).collect();
        areas.sort();
        let mut tags = Vec::new();
        for area in areas {
            if let Some(doc) = ws.loaded(&git(area)) {
                tags.extend(tags_of(&doc.root).iter().map(|t| crate::text::decode(t)));
                continue;
            }
            let Some(bytes) = ws.module.shared(&git(area)) else { continue };
            let kept = self.parts.get(&area).filter(|(b, _)| std::sync::Arc::ptr_eq(b, bytes));
            if kept.is_none() {
                let read = Gff::read(bytes).map(|g| tags_of(&g.root)).unwrap_or_default();
                self.parts.insert(area, (bytes.clone(), read));
            }
            tags.extend(self.parts[&area].1.iter().map(|t| crate::text::decode(t)));
        }
        tags
    }
}

/// Every waypoint tag in the module's areas.
fn waypoint_tags(app: &mut Moonglow) -> Vec<String> {
    let Some(ws) = app.ws.as_ref() else { return Vec::new() };
    app.waypoint_tags.of(ws)
}

/// Aurora's Create Waypoint: one of the creature's walk waypoints
/// (`WP_<its tag>_NN`) where the menu was opened.
fn create_waypoint(app: &mut Moonglow, view: &mut AreaView, creature: usize, at: Vec3) {
    let git = view.git();
    let tags = waypoint_tags(app);
    let Some(ws) = app.ws.as_mut() else { return };
    let Ok(doc) = ws.doc(&git) else { return };
    let tag = doc
        .root
        .list(ObjectKind::Creature.list())
        .and_then(|l| l.get(creature))
        .and_then(|c| c.string("Tag"))
        .map(crate::text::decode)
        .unwrap_or_default();
    let index = doc.root.list(ObjectKind::Waypoint.list()).map_or(0, <[_]>::len);
    let tag = mg_module::instances::set_tag(&format!("WP_{tag}"), &tags);
    let item = mg_module::instances::walk_waypoint(&crate::text::encode(&tag), at.to_array());
    let edit = mg_edit::Edit::insert_item(
        git,
        mg_edit::GffPath::root(),
        ObjectKind::Waypoint.list(),
        index,
        item,
    );
    let placed =
        mg_plugin::Selected::Object { area: git.resref, kind: ObjectKind::Waypoint, index };
    let made = crate::plugin_events::Made::objects("create-waypoint", vec![placed], false);
    app.actions.push(Action::ApplyMade(Command::new("Create Waypoint", vec![edit]), made));
    view.selection = vec![(ObjectKind::Waypoint, index)];
}

/// Aurora's Create Set: the selected waypoints named `<name>_01`,
/// `<name>_02`, … in the order they were selected.
fn create_set(app: &mut Moonglow, view: &AreaView, name: &str) {
    let tags = waypoint_tags(app);
    let edits = set_edits(view.git(), &view.selection, name, tags);
    if !edits.is_empty() {
        app.actions.push(Action::Apply(Command::new("Create Set", edits)));
    }
}

/// [`create_set`]'s edits: the waypoints of `selection` (in `git`) each
/// given the next tag of the set `name` that is not among `tags` (the
/// module's waypoints'), written as the game reads text, as Create
/// Waypoint writes its tag.
fn set_edits(
    git: ResKey,
    selection: &[(ObjectKind, usize)],
    name: &str,
    mut tags: Vec<String>,
) -> Vec<mg_edit::Edit> {
    let mut edits = Vec::new();
    for &(kind, index) in selection {
        if kind != ObjectKind::Waypoint {
            continue;
        }
        let tag = mg_module::instances::set_tag(name, &tags);
        edits.push(mg_edit::Edit::SetField {
            key: git,
            path: mg_edit::GffPath::root().item(kind.list(), index),
            label: "Tag".into(),
            value: Some(Value::String(crate::text::encode(&tag))),
        });
        tags.push(tag);
    }
    edits
}

/// The Create Set window.
fn set_window(app: &mut Moonglow, ui: &egui::Ui, view: &mut AreaView) {
    let Some(mut name) = view.set_name.take() else { return };
    let mut open = true;
    let footed = crate::widgets::dialog(ui.ctx(), "Create Set", &mut open)
        .collapsible(false)
        .resizable(false)
        .show_foot(ui.ctx(), |ui| {
            ui.horizontal(|ui| {
                ui.label("What is the name of the set?");
                let field = ui.add(mg_uikit::text_field(&mut name).hint_text("set name"));
                crate::widgets::autofocus(ui, &field);
            });
            ((), crate::widgets::Foot::new().main("OK", !name.trim().is_empty()).cancel())
        });
    let done = footed.as_ref().is_some_and(|f| f.pressed.main());
    let cancel = footed.as_ref().is_some_and(|f| f.pressed.cancelled());
    if done {
        create_set(app, view, name.trim());
    } else if open && !cancel {
        view.set_name = Some(name);
    }
}

/// How high above `ground` an object stands (a creature always on it;
/// on it where the ground isn't known).
pub(crate) fn lift_on(ground: Option<&Ground>, o: &mg_area::AreaObject) -> f32 {
    lift_over(ground, o).unwrap_or(0.0)
}

/// How far an object may be sunk into the floor under it and still stand
/// on that floor ([`Ground::floor_under`]): a rock half buried.
const SUNK: f32 = 1.0;

/// How high above the floor it stands on an object stands
/// ([`Ground::floor_under`]; creatures on it): `None` where the view has
/// no ground, or where every face under its middle is higher than it, as
/// the block of a building is over a planter set against its wall. (The
/// face nearest its height was that block's, 3 to 9 m up on Medieval
/// City 2, and a paste put the copy as far under the street.)
///
/// Up to [`ON_GROUND`] above that floor, it stands on it (0): a post put
/// on the drawn treads of steps a little over their walkmesh's ramp, or
/// left so by another program, otherwise floated as far over the gravel
/// when copied there (the owner's report, 5.16.0). Not one whose height
/// was set so by hand ([`mg_area::LIFTED`], [`hand_lift_edit`]): it keeps
/// it (the owner's ruling on review 5.16's AV4).
fn lift_over(ground: Option<&Ground>, o: &mg_area::AreaObject) -> Option<f32> {
    let (g, xy) = (ground?, o.position.truncate());
    // (A placeable stands on a lake's drawn water as on a floor.)
    let floor = match o.kind {
        ObjectKind::Placeable => g.floor_under_afloat(xy, o.position.z, SUNK)?,
        _ => g.floor_under(xy, o.position.z, SUNK)?,
    };
    let lift = o.position.z - floor;
    Some(match o.kind {
        ObjectKind::Creature => 0.0,
        // (Unless its height was set so by hand: review 5.16 AV4.)
        _ if lift > 0.0 && lift <= ON_GROUND && !o.lifted => 0.0,
        _ => lift,
    })
}

/// How high above the floor under it an object still stands on it, for
/// a drag, a paste, the module tree's Copy and a prefab (the owner's
/// rule, 5.16.0): higher, it keeps its height above the floor, as one
/// raised with Alt does.
pub(crate) const ON_GROUND: f32 = 0.25;

/// An area's ground, read for an area whose view isn't open (the module
/// tree's Copy, which carries an object's height above it): its tiles'
/// walkmeshes, as the view reads them.
pub(crate) fn ground_of(
    game: &mg_rules::GameData,
    ws: &mut mg_edit::Workspace,
    area: ResRef,
) -> Option<Ground> {
    let are = ws.doc(&ResKey::new(area, ResType::ARE)).ok()?.root.clone();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).ok()?.root.clone();
    let tileset = are.resref("Tileset")?;
    let set = mg_area::tileset(game, tileset).ok();
    let model = AreaModel::read(game, &are, &git, set.as_ref());
    Some(Ground::new(game, &model))
}

/// Aurora's Add to Palette: the object made into a new custom blueprint
/// (with the items it holds), the object naming it; its editor opens.
fn add_to_palette(app: &mut Moonglow, view: &AreaView, kind: ObjectKind, index: usize) {
    let git = view.git();
    let (Some(game), Some(ws)) = (app.game.as_deref(), app.ws.as_mut()) else { return };
    let Some(placed) = ws
        .doc(&git)
        .ok()
        .and_then(|g| g.root.list(kind.list()).and_then(|l| l.get(index)).cloned())
    else {
        return;
    };
    let module = &ws.module;
    let original = |k: ResKey| mg_module::gff_root(Some(module), game, &k);
    let taken = |k: &ResKey| module.contains(k) || game.resman.get(k).is_ok();
    // (By the builder's code, in a project with one.)
    let naming = module.project_file.naming_for(kind.restype());
    let Some(added) = mg_module::palette_add::add_to_palette(
        game,
        kind.restype(),
        &placed,
        &original,
        &taken,
        &naming,
    ) else {
        app.log.error("Add to Palette: no blueprint name is free");
        return;
    };
    let mut edits = Vec::new();
    for (key, gff) in &added.blueprints {
        match gff.to_bytes() {
            Ok(data) => edits.push(mg_edit::Edit::SetResource { key: *key, data: Some(data) }),
            Err(e) => {
                app.log.error(format!("{key}: {e}"));
                return;
            }
        }
    }
    // The object names it (and the items it holds theirs): the fields that
    // change, set where it is, for its window's Cancel to set back.
    let at = mg_edit::GffPath::root().item(kind.list(), index);
    let label = |f: &mg_gff::Field| f.label.to_string_lossy();
    let gone = placed.fields.iter().filter(|f| !added.instance.contains(&label(f)));
    let gone = gone.map(|f| (label(f), None));
    let changed = (added.instance.fields.iter())
        .filter(|f| placed.get(&label(f)) != Some(&f.value))
        .map(|f| (label(f), Some(f.value.clone())));
    for (label, value) in gone.chain(changed) {
        edits.push(mg_edit::Edit::SetField { key: git, path: at.clone(), label, value });
    }
    let first = added.blueprints[0].0;
    let held = added.blueprints.len() - 1;
    let keys = added.blueprints.iter().map(|(k, _)| *k).collect();
    let made = crate::plugin_events::Made::resources("add-to-palette", keys);
    // (With what the plugins do on what is made, in the same command.)
    let cmd = crate::plugin_events::with_plugins(app, Command::new("Add to Palette", edits), &made);
    // Its window opens on it, whose Cancel takes it back, as Aurora's Add
    // to Palette makes it only at OK.
    crate::blueprint::note_made(app, first, &[(git, at)], &cmd);
    app.actions.push(Action::Apply(cmd));
    app.actions.push(Action::OpenTab(crate::Tab::Blueprint(first)));
    app.log.info(if held > 0 {
        format!("Added {first} to the palette, and the {held} items it holds")
    } else {
        format!("Added {first} to the palette")
    });
}

/// Resources Used's rows (Build › Area Statistics, Aurora's Resources
/// Used; a Bottom Dock tab since M4's U28): what the area's view has
/// loaded, a few numbers it keeps.
pub(crate) fn resources_used(view: &AreaView) -> Vec<(&'static str, String)> {
    let mut rows: Vec<(&'static str, String)> = Vec::new();
    if let Some(m) = &view.model {
        rows.push(("Tiles", format!("{} ({} by {})", m.tiles.len(), m.width, m.height)));
        rows.push(("Objects", m.objects.len().to_string()));
    }
    if let Some(u) = view.scene.as_ref().map(|s| s.usage()) {
        rows.extend([
            ("Tile models", u.tile_models.to_string()),
            ("Object models", u.object_models.to_string()),
            ("Meshes", u.meshes.to_string()),
            ("Triangles", u.triangles.to_string()),
            ("Model memory", crate::text::megabytes(u.buffer_bytes)),
            ("Textures", u.textures.to_string()),
        ]);
    }
    rows
}

/// Where the placed object `index` of `kind` is in `area`'s GIT, as
/// [`crate::blueprint::follow`] names a place.
fn place_of(area: ResRef, kind: ObjectKind, index: usize) -> crate::blueprint::follow::Place {
    (area, mg_edit::GffPath::root().item(kind.list(), index))
}

/// The placed objects that the area views and the windows and tools over
/// them hold by kind and place in the GIT's list: a view's selection, a
/// Ctrl + wheel scaling and Q and E's turning under way, the outline
/// being drawn anew and the eraser's stroke; Adjust Location's, Bake
/// Walkmesh's and Change Light's objects. An object put in or taken out
/// before one of them moves it in its list (Undo, Redo, a plugin's edit,
/// a delete from the module tree): [`objects_moved`] then points each at
/// where its object went, as the Properties windows are.
///
/// Those in `areas`, and only the places the GITs have now: a view that
/// places or pastes selects what its command will put in before the
/// command runs, and those places are no object's yet.
pub(crate) fn held_objects(
    app: &mut Moonglow,
    areas: &[ResRef],
    edits: &[mg_edit::Edit],
) -> Vec<crate::blueprint::follow::Place> {
    // (An object taken out and another put in at its place, one edit
    // after the other: replaced where it stands, not gone.)
    for view in app.area_views.values_mut() {
        view.replaced.clear();
    }
    for pair in edits.windows(2) {
        if let [
            mg_edit::Edit::RemoveItem { key, path, list, index },
            mg_edit::Edit::InsertItem { key: k, path: p, list: l, index: i, .. },
        ] = pair
            && (key, path, list, index) == (k, p, l, i)
            && key.restype == ResType::GIT
            && path.0.is_empty()
            && let Some(kind) = ObjectKind::from_list(list)
            && let Some(view) = app.area_views.get_mut(&key.resref)
        {
            view.replaced.push((kind, *index));
        }
    }
    let mut out = held_places(app);
    out.retain(|(area, _)| areas.contains(area));
    if out.is_empty() {
        return out;
    }
    let Some(ws) = app.ws.as_mut() else { return Vec::new() };
    let mut sizes = std::collections::HashMap::new();
    for &area in areas {
        let Ok(git) = ws.doc(&ResKey::new(area, ResType::GIT)) else { continue };
        for kind in ObjectKind::ALL {
            let n = git.root.list(kind.list()).map_or(0, |l| l.len());
            sizes.insert((area, kind.list()), n);
        }
    }
    out.retain(|(area, path)| match path.0.as_slice() {
        [mg_edit::Step::Item(list, i)] => sizes.get(&(*area, list.as_str())).is_some_and(|n| i < n),
        _ => false,
    });
    out
}

/// [`held_objects`], wherever and whether or not they are.
fn held_places(app: &Moonglow) -> Vec<crate::blueprint::follow::Place> {
    let mut out = Vec::new();
    for (&area, view) in &app.area_views {
        let lists = [
            Some(&view.selection),
            view.wheel_scale.as_ref().map(|w| &w.selection),
            view.key_turn.as_ref().map(|k| &k.selection),
        ];
        for &(kind, index) in lists.into_iter().flatten().flatten().chain(&view.redraw) {
            out.push(place_of(area, kind, index));
        }
        out.extend(view.paint.erasing.iter().map(|&i| place_of(area, ObjectKind::Placeable, i)));
    }
    if let Some(a) = &app.adjust {
        out.extend(a.objects.iter().map(|&(k, i)| place_of(a.area, k, i)));
    }
    if let Some(d) = &app.bake.draft {
        out.extend(d.objects.iter().map(|&i| place_of(d.area, ObjectKind::Placeable, i)));
    }
    if let Some(d) = &app.light_draft {
        out.extend(d.change.iter().map(|&(k, i)| place_of(d.area, k, i)));
    }
    // (The module tree's Go To or Adjust Location on several, waiting for
    // the area's view to be ready: an edit meanwhile renumbers them.)
    if let Some((area, objects)) = &app.area_select {
        out.extend(objects.iter().map(|&(k, i)| place_of(*area, k, i)));
    }
    // (And the object the camera goes to, likewise.)
    if let Some((area, kind, index)) = app.area_focus {
        out.push(place_of(area, kind, index));
    }
    out
}

/// Where the object `(kind, index)` of `area` is after the edits `moved`
/// tells of: `None` where it is gone (or no longer an object of that
/// area's lists).
fn object_now(
    moved: &crate::blueprint::follow::Followed,
    area: ResRef,
    (kind, index): (ObjectKind, usize),
) -> Option<(ObjectKind, usize)> {
    match moved.get(&place_of(area, kind, index)) {
        // (Not among those that moved.)
        None => Some((kind, index)),
        Some(Some((to, path))) if *to == area => match path.0.as_slice() {
            [mg_edit::Step::Item(list, i)] => Some((ObjectKind::from_list(list)?, *i)),
            _ => None,
        },
        Some(_) => None,
    }
}

/// Points what [`held_objects`] names at where its objects went (`moved`,
/// worked out before the edits ran); what is gone is let go of, and a
/// window or tool whose objects are all gone closes. (Bake Walkmesh
/// closes where any is: its plan is by its objects, in their order.)
pub(crate) fn objects_moved(app: &mut Moonglow, moved: &crate::blueprint::follow::Followed) {
    if moved.is_empty() {
        return;
    }
    // (Replaced where it stands: held still, as the object in its place.)
    let replaced: std::collections::HashMap<ResRef, Vec<(ObjectKind, usize)>> = (app.area_views)
        .iter_mut()
        .map(|(area, view)| (*area, std::mem::take(&mut view.replaced)))
        .filter(|(_, r)| !r.is_empty())
        .collect();
    let object_now = |moved: &crate::blueprint::follow::Followed, area: ResRef, o| {
        let stays = replaced.get(&area).is_some_and(|r| r.contains(&o));
        object_now(moved, area, o).or(stays.then_some(o))
    };
    let follow = |area: ResRef, objects: &mut Vec<(ObjectKind, usize)>| {
        if objects.iter().any(|&o| object_now(moved, area, o) != Some(o)) {
            *objects = objects.iter().filter_map(|&o| object_now(moved, area, o)).collect();
        }
    };
    for (&area, view) in app.area_views.iter_mut() {
        follow(area, &mut view.selection);
        if let Some(w) = &mut view.wheel_scale {
            follow(area, &mut w.selection);
            if w.selection.is_empty() {
                view.wheel_scale = None;
            }
        }
        if let Some(k) = &mut view.key_turn {
            follow(area, &mut k.selection);
            if k.selection.is_empty() {
                view.key_turn = None;
            }
        }
        if let Some(o) = view.redraw {
            view.redraw = object_now(moved, area, o);
            if view.redraw.is_none() {
                view.outline.clear();
            }
        }
        view.paint.erasing = (view.paint.erasing.iter())
            .filter_map(|&i| object_now(moved, area, (ObjectKind::Placeable, i)))
            .filter(|(k, _)| *k == ObjectKind::Placeable)
            .map(|(_, i)| i)
            .collect();
    }
    if let Some(a) = app.adjust.as_mut().filter(|a| !a.start) {
        follow(a.area, &mut a.objects);
        if a.objects.is_empty() {
            app.adjust = None;
        }
    }
    if let Some(d) = &mut app.bake.draft {
        let now: Option<Vec<usize>> = (d.objects.iter())
            .map(|&i| match object_now(moved, d.area, (ObjectKind::Placeable, i)) {
                Some((ObjectKind::Placeable, i)) => Some(i),
                _ => None,
            })
            .collect();
        match now {
            Some(now) => d.objects = now,
            None => app.bake.draft = None,
        }
    }
    if let Some(d) = app.light_draft.as_mut().filter(|d| !d.change.is_empty()) {
        follow(d.area, &mut d.change);
        // (With none left it would place a new light.)
        if d.change.is_empty() {
            app.light_draft = None;
        }
    }
    if let Some((area, objects)) = &mut app.area_select {
        follow(*area, objects);
    }
    if let Some((area, kind, index)) = app.area_focus {
        app.area_focus = object_now(moved, area, (kind, index)).map(|(k, i)| (area, k, i));
    }
}

/// [`AreaView::clock`] of `seconds` since the view opened.
fn clock_of(seconds: f64) -> f32 {
    (seconds % f64::from(mg_preview::play::REBASE)) as f32
}

#[cfg(test)]
mod tests {
    #[test]
    fn walk_indices_follow_numbering_across_both_decimal_boundaries() {
        let points: Vec<_> = (1..=101)
            .rev()
            .map(|n| {
                mg_module::instances::walk_waypoint(
                    format!("WP_Gate_Guard_{n:02}").as_bytes(),
                    [0.; 3],
                )
            })
            .collect();
        assert!(super::walk_indices(b"Gate_Guard", &points).eq((0..101).rev()));
        assert!(super::walk_indices(b"Gate", &points).next().is_none());
        assert!(super::walk_indices(b"Gate_Guard", &points[..100]).next().is_none());
    }

    #[test]
    fn walk_indices_require_a_continuous_set_and_exact_game_bytes() {
        let tags: &[&[u8]] = &[
            b"WP_G\xe9_02",
            b"WN_G\xe9_01",
            b"WP_G\xe8_01",
            b"WP_G\xe9_01",
            b"WP_G\xe9_00",
            b"WP_G\xe9_3",
            b"WP_G\xe9_003",
            b"WP_G\xe9_+3",
            b"WP_G\xe9_04",
            b"WP_G\xe9_03x",
            b"WP_G\xe9_99999999999999999999999",
        ];
        let points: Vec<_> =
            tags.iter().map(|t| mg_module::instances::walk_waypoint(t, [0.; 3])).collect();
        assert!(super::walk_indices(b"G\xe9", &points).eq([3, 0]));
    }

    #[test]
    fn walk_indices_take_the_first_exact_match_in_list_order() {
        let tags = ["wp_Scout_01", "WP_scout_01", "WP_Scout_01", "WP_Scout_01", "WP_SCOUT_02"];
        let points: Vec<_> = tags
            .iter()
            .map(|t| mg_module::instances::walk_waypoint(t.as_bytes(), [0.; 3]))
            .collect();
        assert!(super::walk_indices(b"Scout", &points).eq([2]));
        assert!(super::walk_indices(b"scout", &points).eq([1]));
        assert!(super::walk_indices(b"SCOUT", &points).next().is_none());
    }

    #[test]
    fn walk_guide_keeps_crossings_and_leaves_separate_legs_apart() {
        let rect = Rect::from_min_max(egui::pos2(10.0, 10.0), egui::pos2(110.0, 110.0));
        let p = |x, y| Vec3::new(x, y, 0.0);
        let route = [
            p(0.0, 30.0),
            p(130.0, 30.0), // crosses the view with neither endpoint inside
            p(130.0, 60.0), // outside
            p(50.0, 60.0),
            p(50.0, 60.0), // coincident
            p(f32::NAN, 50.0),
            p(60.0, 90.0),
            p(80.0, 90.0),
        ];
        let mut out = egui::Context::default().run_ui(Default::default(), |ui| {
            let mut canvas = handles::Canvas::new(Color32::BLACK);
            walk_guide(&mut canvas, rect, &route, &|a, b| {
                Some([egui::pos2(a.x, a.y), egui::pos2(b.x, b.y)])
            });
            canvas.paint(&ui.painter_at(rect));
        });
        out.textures_delta.clear();
        let lines: Vec<_> = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Path(path) if path.stroke.width == 1.25 => {
                    Some(path.points.as_slice())
                }
                _ => None,
            })
            .collect();
        use egui::pos2;
        assert_eq!(
            lines,
            [
                [pos2(0.0, 30.0), pos2(130.0, 30.0)],
                [pos2(130.0, 60.0), pos2(50.0, 60.0)],
                [pos2(60.0, 90.0), pos2(80.0, 90.0)],
            ]
        );
    }

    #[test]
    fn the_position_line_is_afloat_only_while_a_placeable_is_to_be_placed() {
        use super::{ObjectKind as K, readout_afloat};
        assert!(!readout_afloat(None, None, false), "nothing to place: the ground");
        assert!(readout_afloat(Some(K::Placeable), None, false), "a palette ghost");
        assert!(readout_afloat(None, Some(K::Placeable), false), "a paste");
        assert!(readout_afloat(None, None, true), "Paint");
        assert!(!readout_afloat(Some(K::Creature), None, false), "a creature: the walkmesh");
        assert!(!readout_afloat(None, Some(K::Waypoint), false), "a waypoint first");
    }

    /// Stick to Ground's rule: a placeable, door, item or store raised
    /// above the floor is dragged on it, one sunk into it as deep; a
    /// waypoint and a sound keep their height; off, every one keeps it.
    #[test]
    fn stick_to_ground_sets_on_the_floor_what_it_sticks() {
        use super::{ObjectKind as K, drag_lift};
        for kind in [K::Placeable, K::Door, K::Item, K::Store] {
            assert_eq!(drag_lift(kind, 1.5, true), 0.0, "{kind:?} raised: on the floor");
            assert_eq!(drag_lift(kind, 0.1, true), 0.0, "{kind:?} lifted by hand: on it");
            assert_eq!(drag_lift(kind, -0.4, true), -0.4, "{kind:?} sunk: as deep");
            assert_eq!(drag_lift(kind, 1.5, false), 1.5, "{kind:?} off: kept");
        }
        for kind in [K::Waypoint, K::Sound, K::Creature, K::Trigger, K::Encounter] {
            assert_eq!(drag_lift(kind, 1.5, true), 1.5, "{kind:?}: kept");
        }
    }

    /// The surfaces under a point are those whose boxes it is over, in
    /// its square or across squares, and one with no box everywhere.
    #[test]
    fn footprints_find_the_boxes_under_a_point() {
        use super::Footprints;
        let boxes = vec![
            (10, [0.5, 0.5, 1.5, 1.5]),
            (11, [1.9, 1.9, 2.1, 2.1]),
            (12, [f32::MIN, f32::MIN, f32::MAX, f32::MAX]),
            (13, [-100.0, -100.0, 100.0, 100.0]),
        ];
        let f = Footprints::new(boxes);
        let under = |x: f32, y: f32| {
            let mut v: Vec<usize> = f.under(Vec2::new(x, y)).collect();
            v.sort_unstable();
            v
        };
        assert_eq!(under(1.0, 1.0), [10, 12, 13]);
        assert_eq!(under(2.05, 2.05), [11, 12, 13], "across the squares' corner");
        assert_eq!(under(1.95, 1.95), [11, 12, 13]);
        assert_eq!(under(50.0, -50.0), [12, 13]);
        assert_eq!(under(500.0, 0.0), [12]);
    }

    use super::*;

    /// The grid as 5.18.0 drew it (its \`grid_lines\` copied, the tiles
    /// given): what Subdivide at 10 m must still draw, line for line.
    fn grid_before_subdivide(tiles: &[Vec3], pitch: f32) -> Vec<mg_render::Line> {
        let low = ((GRID_FAINT_FROM - pitch) / (GRID_FAINT_FROM - GRID_RED_AT)).clamp(0.0, 1.0);
        let mix = |faint: f32, red: f32| faint + (red - faint) * low;
        let color = [1.0, mix(1.0, 0.0), mix(1.0, 0.0), mix(40.0 / 255.0, 0.9)];
        let mut out = Vec::new();
        for &c in tiles {
            let h = TILE_SIZE / 2.0;
            let corners =
                [(-h, -h), (h, -h), (h, h), (-h, h)].map(|(x, y)| c + Vec3::new(x, y, 0.0));
            for k in 0..4 {
                out.push(mg_render::Line { from: corners[k], to: corners[(k + 1) % 4], color });
            }
            if c.z.abs() > GRID_FOOT_APART {
                let foot = corners.map(|p| p.truncate().extend(0.0));
                for k in 0..4 {
                    out.push(mg_render::Line { from: foot[k], to: foot[(k + 1) % 4], color });
                }
            }
        }
        out
    }

    /// Some tiles: flat, raised and sunk.
    fn grid_tiles() -> Vec<Vec3> {
        vec![
            Vec3::new(5.0, 5.0, 0.0),
            Vec3::new(15.0, 5.0, 5.0),
            Vec3::new(5.0, 15.0, -2.5),
            Vec3::new(15.0, 15.0, 0.01),
        ]
    }

    /// A camera's screen over the tiles: \`distance\` meters from the
    /// middle of the four, \`pitch\` radians above the ground, on a
    /// 1920×1080 picture.
    fn grid_screen(distance: f32, pitch: f32) -> GridScreen {
        let o = Orbit { target: Vec3::new(10.0, 10.0, 0.0), distance, yaw: -2.2, pitch };
        let camera = o.camera();
        GridScreen {
            matrix: camera.projection(1920.0 / 1080.0) * camera.view(),
            near: camera.near,
            size: Vec2::new(1920.0, 1080.0),
        }
    }

    /// Subdivide at 10 m (one square a tile) draws the grid exactly as
    /// before it was added, at every pitch and with or without a camera.
    #[test]
    fn the_grid_at_10_m_is_the_grid_as_it_was() {
        let tiles = grid_tiles();
        for pitch in [MAX_PITCH, 0.85, 0.6, 0.4, 0.2, 0.05] {
            let before = grid_before_subdivide(&tiles, pitch);
            let screen = grid_screen(30.0, pitch);
            for s in [None, Some(&screen)] {
                assert_eq!(tile_grid(tiles.iter().copied(), 1, pitch, s), before, "{pitch}");
            }
        }
        assert_eq!(grid_before_subdivide(&tiles, MAX_PITCH).len(), 4 * 4 + 2 * 4, "the foot too");
    }

    /// At 2.5 m (four squares a tile), from above: the tiles' lines as
    /// before but stronger, and three lines each way across each tile at
    /// its own ground (none at the foot), faint.
    #[test]
    fn the_grid_at_2_5_m_adds_three_lines_each_way_a_tile() {
        let tiles = grid_tiles();
        let lines = tile_grid(tiles.iter().copied(), 4, MAX_PITCH, None);
        let before = grid_before_subdivide(&tiles, MAX_PITCH);
        let (outline, squares) = lines.split_at(before.len());
        for (a, b) in outline.iter().zip(&before) {
            assert_eq!((a.from, a.to), (b.from, b.to));
            assert_eq!(a.color, [1.0, 1.0, 1.0, GRID_TILE_SUBDIVIDED], "stronger");
        }
        assert_eq!(squares.len(), tiles.len() * 2 * 3);
        for (t, c) in tiles.iter().enumerate() {
            let mine = &squares[t * 6..t * 6 + 6];
            for l in mine {
                assert_eq!(l.color, [1.0, 1.0, 1.0, GRID_TILE_SUBDIVIDED * GRID_SQUARE_SHARE]);
                assert!(l.from.z == c.z && l.to.z == c.z, "at the tile's ground");
                assert!((l.from.distance(l.to) - TILE_SIZE).abs() < 1e-4, "across the tile");
            }
            let mut xs: Vec<f32> = (mine.iter().step_by(2)).map(|l| l.from.x - c.x).collect();
            xs.sort_by(f32::total_cmp);
            assert_eq!(xs, [-2.5, 0.0, 2.5]);
            let mut ys: Vec<f32> =
                (mine.iter().skip(1).step_by(2)).map(|l| l.from.y - c.y).collect();
            ys.sort_by(f32::total_cmp);
            assert_eq!(ys, [-2.5, 0.0, 2.5]);
        }
        // (The other choices: so many lines.)
        for (n, each) in [(2, 1), (5, 4), (10, 9)] {
            let lines = tile_grid(tiles.iter().copied(), n, MAX_PITCH, None);
            assert_eq!(lines.len() - before.len(), tiles.len() * 2 * each, "{n}");
        }
    }

    /// The squares fade below 14 pixels apart and are gone below 6; low
    /// enough to turn the grid red, they are gone too; a tile under the eye
    /// (its middle behind the camera) keeps them whole.
    #[test]
    fn the_grid_s_squares_fade_when_dense_and_low() {
        assert_eq!(grid_density(0.0), 0.0);
        assert_eq!(grid_density(GRID_SPARSE_FROM), 0.0);
        assert_eq!(grid_density(10.0), 0.5);
        assert_eq!(grid_density(GRID_DENSE_UNTIL), 1.0);
        assert_eq!(grid_density(100.0), 1.0);
        let tiles = grid_tiles();
        let squares = |n, distance, pitch| {
            let screen = grid_screen(distance, pitch);
            let lines = tile_grid(tiles.iter().copied(), n, pitch, Some(&screen));
            lines.into_iter().skip(grid_before_subdivide(&tiles, pitch).len()).collect::<Vec<_>>()
        };
        // Close: all of them, whole.
        let close = squares(4, 30.0, 0.85);
        assert_eq!(close.len(), tiles.len() * 6);
        assert!(close.iter().all(|l| l.color[3] == GRID_TILE_SUBDIVIDED * GRID_SQUARE_SHARE));
        // Far: none (1 m squares 1,000 m away are a pixel or so apart).
        assert!(squares(10, 1000.0, 0.85).is_empty());
        // In between: some fainter.
        let gap = |d| grid_screen(d, 0.85).gap(Vec3::new(5.0, 5.0, 0.0), 1.0).unwrap();
        let d = (10..2000).map(|d| d as f32).find(|d| gap(*d) < 10.0).unwrap();
        let mid = squares(10, d, 0.85);
        assert!(mid.iter().any(|l| l.color[3] < GRID_TILE_SUBDIVIDED * GRID_SQUARE_SHARE));
        // Red: none; halfway to red, half as strong.
        assert!(squares(4, 30.0, GRID_RED_AT).is_empty());
        let half = squares(4, 30.0, (GRID_FAINT_FROM + GRID_RED_AT) / 2.0);
        assert!(
            half.iter()
                .all(|l| l.color[3] <= GRID_TILE_SUBDIVIDED * GRID_SQUARE_SHARE / 2.0 + 1e-6)
        );
        // A tile behind the camera: whole, not lost.
        let screen = grid_screen(30.0, 0.85);
        let eye =
            Orbit { target: Vec3::new(10.0, 10.0, 0.0), distance: 30.0, yaw: -2.2, pitch: 0.85 }
                .camera()
                .eye;
        // (A tile raised to the eye's height, behind it.)
        let behind = eye + (eye - Vec3::new(10.0, 10.0, 0.0)).with_z(0.0).normalize() * 20.0;
        assert_eq!(screen.gap(behind, 2.5), None);
        let lines = tile_grid(std::iter::once(behind), 4, 0.85, Some(&screen));
        assert_eq!(lines.len(), 4 + 4 + 6, "its lines, at the foot too, and its squares");
    }

    /// A kept Subdivide reads as one of its choices, anything else as the
    /// tiles alone.
    #[test]
    fn a_kept_subdivide_reads_as_a_choice() {
        assert_eq!(grid_squares_of(None), 1);
        for n in GRID_SQUARES {
            assert_eq!(grid_squares_of(Some(n)), n);
        }
        for n in [0, 3, 6, 11, 255] {
            assert_eq!(grid_squares_of(Some(n)), 1, "{n}");
        }
        assert_eq!(GRID_SQUARES.map(grid_square_side), [10.0, 5.0, 2.5, 2.0, 1.0]);
    }

    /// The view's clock kept for days steps as finely as in its first
    /// hour: a frame's step at 144 frames a second moves it a frame on
    /// (an `f32` of three days' seconds moved by a 64th of a second at
    /// best), and within the first hour it is the seconds themselves, the
    /// pictures of a view as before.
    #[test]
    fn the_area_view_s_clock_kept_for_days_stays_fine() {
        let frame = 1.0 / 144.0;
        assert_eq!(clock_of(1234.5), 1234.5);
        let mut seconds = 3.0 * 86_400.0 + 0.25;
        let f32_step = (seconds as f32 + frame as f32) - seconds as f32;
        assert!(f32_step == 0.0 || (f32_step - frame as f32).abs() > 0.001, "{f32_step}");
        for _ in 0..4 {
            let before = clock_of(seconds);
            seconds += frame;
            let step = clock_of(seconds) - before;
            assert!((step - frame as f32).abs() < 1e-5, "a frame on: {step}");
        }
        assert!(clock_of(seconds) < mg_preview::play::REBASE);
    }

    /// The module tree's Go To (or Adjust Location) on several objects
    /// holds them by their places until the area's view is ready, which
    /// its first reading, on a thread of its own, takes a while: an Undo
    /// key or a plugin's edit meanwhile left them on the objects that took
    /// their places. They follow them now (the last pass's item 19).
    #[test]
    fn objects_to_select_follow_their_objects_until_the_view_takes_them() {
        use mg_module::{Module, ModuleLocation};
        let dir = mg_testkit::scratch_dir("ui-area-select-follows");
        let mut m = Module::new();
        let area = ResRef::from_str("yard").unwrap();
        let mut git = mg_gff::Gff::new(*b"GIT ");
        let creature = |tag: &str| {
            let mut s = mg_gff::Struct::new(4);
            s.set("Tag", mg_gff::Value::String(tag.as_bytes().to_vec()));
            s
        };
        let list = vec![creature("first"), creature("second"), creature("third")];
        git.root.set("Creature List", mg_gff::Value::List(list));
        m.set(ResKey::new(area, ResType::GIT), git.to_bytes().unwrap());
        m.save_as(&ModuleLocation::Archive(dir.join("m.mod"))).unwrap();
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        app.open_module(&dir.join("m.mod"));
        app.area_select = Some((area, vec![(ObjectKind::Creature, 1), (ObjectKind::Creature, 2)]));
        app.area_focus = Some((area, ObjectKind::Creature, 1));
        let remove = |index| mg_edit::Edit::RemoveItem {
            key: ResKey::new(area, ResType::GIT),
            path: mg_edit::GffPath::root(),
            list: "Creature List".into(),
            index,
        };
        app.apply(Command::new("Delete", vec![remove(0)])).unwrap();
        let held = app.area_select.as_ref().map(|(_, o)| o.clone());
        assert_eq!(held, Some(vec![(ObjectKind::Creature, 0), (ObjectKind::Creature, 1)]));
        assert_eq!(app.area_focus, Some((area, ObjectKind::Creature, 0)));
        // One of them gone: the other stays, and the camera goes nowhere.
        app.apply(Command::new("Delete", vec![remove(0)])).unwrap();
        let held = app.area_select.as_ref().map(|(_, o)| o.clone());
        assert_eq!(held, Some(vec![(ObjectKind::Creature, 0)]));
        assert_eq!(app.area_focus, None);
    }

    /// The review's A29: which tile a ground point is in is one rule
    /// (the tile tools', the ground's level, the corner's readout): the
    /// tile its column and row fall in, none off the area, the far edges
    /// the next tile's.
    #[test]
    fn a_ground_point_is_in_one_tile_or_off_the_area() {
        let at = |x: f32, y: f32| tile_of(Vec3::new(x, y, 3.0), 4, 2);
        assert_eq!(at(0.0, 0.0), Some((0, 0)));
        assert_eq!(at(9.99, 19.99), Some((0, 1)));
        assert_eq!(at(10.0, 5.0), Some((1, 0)));
        assert_eq!(at(39.9, 0.1), Some((3, 0)));
        for (x, y) in [(-0.01, 5.0), (5.0, -0.01), (40.0, 5.0), (5.0, 20.0), (f32::NAN, 1.0)] {
            assert_eq!(at(x, y), None, "{x}, {y}");
        }
        assert_eq!(tile_of(Vec3::ZERO, 0, 0), None, "an area of no tiles");
    }

    /// The review's A21: the lights of placeables.2da are found by one
    /// pass over the table (kept for that reading of it): the game's
    /// invisible lights with their color from lightcolor.2da, and those
    /// Moonglow made, named by their color.
    #[test]
    fn the_lights_of_a_placeables_table_are_found_in_one_pass() {
        let spec = mg_module::lights::LightSpec { color: [255, 128, 0], ..Default::default() };
        let (made, label) = (spec.model_name(), spec.label());
        assert!(mg_module::lights::is_generated(&made.to_string()));
        let text = format!(
            "2DA V2.0\n\n   Label           ModelName      LightColor\n\
             0  Chest           plc_a01        ****\n\
             1  \"Light, Blue\"   DAG_Invisible  2\n\
             2  Torch           plc_torch      3\n\
             3  \"{label}\" {made} ****\n\
             4  \"Light, Dark\"   dag_invisible  0\n\
             5  \"Light, Far\"    dag_invisible  9\n"
        );
        let table = mg_2da::TwoDa::parse(text.as_bytes(), mg_core::Codepage::WINDOWS_1252).unwrap();
        let colors = [Color32::BLACK, Color32::RED, Color32::BLUE];
        let (stock, ours) = lights_of(&table, &colors);
        let light = |row: usize, name: &str, color| StockLight { row, name: name.into(), color };
        // (A light with no color is none; one whose color the table of
        // colors lacks is shown black.)
        assert_eq!(stock, [light(1, "Blue", Color32::BLUE), light(5, "Far", Color32::BLACK)]);
        let name = label.strip_prefix("Light, ").unwrap();
        assert_eq!(ours, [light(3, name, Color32::from_rgb(255, 128, 0))]);
    }

    /// The review's A10: Create Set wrote its tags as UTF-8, where Create
    /// Waypoint and every reader use the game's codepage: a set named
    /// `Straße` in a Central European module read back as `StraÃŸe_01`,
    /// and a second set of the name was numbered from 01 again.
    #[test]
    fn create_set_writes_its_tags_in_the_game_s_codepage() {
        crate::text::set_game_codepage(Some(mg_core::Codepage::WINDOWS_1250));
        let git = ResKey::parse("area", ResType::GIT).unwrap();
        let selection =
            [(ObjectKind::Waypoint, 0), (ObjectKind::Placeable, 3), (ObjectKind::Waypoint, 2)];
        let tag = |e: &mg_edit::Edit| match e {
            mg_edit::Edit::SetField { label, value: Some(Value::String(b)), .. }
                if label == "Tag" =>
            {
                b.clone()
            }
            other => panic!("{other:?}"),
        };
        let first = set_edits(git, &selection, "Straße", Vec::new());
        let tags: Vec<Vec<u8>> = first.iter().map(tag).collect();
        assert_eq!(tags, [b"Stra\xdfe_01".to_vec(), b"Stra\xdfe_02".to_vec()]);
        // Read back as the module's waypoints' tags, the next set of the
        // name goes on from them.
        let read: Vec<String> = tags.iter().map(|t| crate::text::decode(t)).collect();
        assert_eq!(read, ["Straße_01", "Straße_02"]);
        let next = set_edits(git, &selection[..1], "Straße", read);
        assert_eq!(tag(&next[0]), b"Stra\xdfe_03");
        crate::text::set_game_codepage(None);
    }

    /// The review's A16: the model with a drag applied is a copy kept
    /// from frame to frame, the objects posed set back and posed again.
    /// Whatever is posed from one frame to the next (a drag, then Q and
    /// E's turning with it, then another selection scaled, a spawn point
    /// led, nothing), it is as a fresh copy of the model posed.
    #[test]
    fn a_kept_copy_posed_again_is_as_a_fresh_copy_posed() {
        let placed = |kind: ObjectKind, index: usize, x: f32| {
            let mut s = mg_gff::Struct::new(0);
            for (label, v) in [("X", x), ("Y", 20.0), ("Z", 0.0), ("Bearing", 0.5)] {
                s.set(label, Value::Float(v));
            }
            mg_area::AreaObject::placed(kind, index, &s)
        };
        let mut base: Vec<mg_area::AreaObject> =
            (0..6).map(|i| placed(ObjectKind::Placeable, i, 10.0 + i as f32)).collect();
        let mut encounter = placed(ObjectKind::Encounter, 0, 30.0);
        encounter.position = Vec3::new(30.0, 20.0, 0.0);
        encounter.outline = vec![
            Vec3::new(29.0, 19.0, 0.0),
            Vec3::new(31.0, 19.0, 0.0),
            Vec3::new(30.0, 21.0, 0.0),
        ];
        encounter.spawn_points = vec![Vec3::new(30.0, 20.0, 0.0), Vec3::new(30.5, 20.0, 0.0)];
        encounter.spawn_facings = vec![0.0, 1.0];
        base.push(encounter);
        let v = |s: f32| mg_area::VisualTransform { scale: Vec3::splat(s), ..Default::default() };
        type Frame =
            (Vec<(usize, Vec3, f32)>, Vec<(usize, mg_area::VisualTransform)>, Option<SpawnPosed>);
        let frames: Vec<Frame> = vec![
            (vec![(0, Vec3::new(1.0, 2.0, 3.0), 1.0), (2, Vec3::ONE, 2.0)], vec![], None),
            (vec![(2, Vec3::new(5.0, 5.0, 0.0), 0.2)], vec![(3, v(2.0))], None),
            (vec![(6, Vec3::new(40.0, 22.0, 1.0), 1.2)], vec![], None),
            (vec![], vec![], Some((6, 1, Led::Spawn(Vec3::new(33.0, 20.0, 0.0))))),
            (vec![], vec![(4, v(0.5)), (5, v(3.0))], Some((6, 0, Led::Face(2.5)))),
            (vec![], vec![], Some((6, 2, Led::Corner(Vec3::new(30.0, 23.0, 0.0))))),
            (vec![(1, Vec3::ZERO, 0.0)], vec![(1, v(1.5))], None),
            (vec![], vec![], None),
        ];
        let (mut kept, mut last) = (base.clone(), Vec::new());
        for (n, (poses, visuals, spawn)) in frames.iter().enumerate() {
            pose_kept(&mut kept, &mut last, &base, poses, visuals, *spawn);
            let (mut fresh, mut none) = (base.clone(), Vec::new());
            pose_kept(&mut fresh, &mut none, &base, poses, visuals, *spawn);
            assert!(kept == fresh, "frame {n}");
            // (And a pose is one: the copy differs from the model where
            // something was posed.)
            let posed = !(poses.is_empty() && visuals.is_empty() && spawn.is_none());
            assert_eq!(kept != base, posed, "frame {n}");
        }
        assert!(kept == base && last.is_empty(), "nothing posed at the end");
    }

    /// Outlines are egui's smoothed line segments up to `BOXES_MESHED`
    /// lines, and one mesh past it (the review's C-13: a walkmesh's few
    /// edges and a small tile selection were drawn as a mesh, unsmoothed,
    /// stair-stepped where they slant).
    #[test]
    fn outlines_are_smoothed_until_there_are_many() {
        let line = ([Pos2::new(0.0, 0.0), Pos2::new(10.0, 3.0)], Stroke::NONE);
        let few = outlines(&vec![line; BOXES_MESHED]);
        assert_eq!(few.len(), BOXES_MESHED);
        assert!(few.iter().all(|s| matches!(s, egui::Shape::LineSegment { .. })));
        let many = outlines(&vec![line; BOXES_MESHED + 1]);
        assert!(matches!(&many[..], [egui::Shape::Mesh(_)]), "one mesh");
    }

    /// Lines as one mesh: a quad a line, as wide as its stroke, in its
    /// color; a line of no length left out.
    #[test]
    fn lines_are_meshed_a_quad_each() {
        let red = Stroke::new(2.0, Color32::RED);
        let lines = [
            ([Pos2::new(0.0, 0.0), Pos2::new(10.0, 0.0)], red),
            ([Pos2::new(5.0, 5.0), Pos2::new(5.0, 5.0)], red),
            ([Pos2::new(0.0, 0.0), Pos2::new(0.0, 4.0)], Stroke::new(4.0, Color32::BLUE)),
        ];
        let mesh = lines_mesh(&lines);
        assert_eq!((mesh.vertices.len(), mesh.indices.len()), (8, 12));
        assert!(mesh.is_valid());
        let bounds = |v: &[egui::epaint::Vertex]| {
            v.iter().fold(Rect::NOTHING, |r, v| r.union(Rect::from_min_max(v.pos, v.pos)))
        };
        let first = bounds(&mesh.vertices[..4]);
        assert_eq!(first, Rect::from_min_max(Pos2::new(0.0, -1.0), Pos2::new(10.0, 1.0)));
        let second = bounds(&mesh.vertices[4..]);
        assert_eq!(second, Rect::from_min_max(Pos2::new(-2.0, 0.0), Pos2::new(2.0, 4.0)));
        assert!(mesh.vertices[..4].iter().all(|v| v.color == Color32::RED));
        assert!(mesh.vertices[4..].iter().all(|v| v.color == Color32::BLUE));
    }

    /// The header's hidden kinds (its Show toggles), saved in the settings by name: Stores
    /// were saved as Merchants before they were renamed, and stay hidden.
    #[test]
    fn stores_hidden_as_merchants_stay_hidden() {
        let store = ObjectKind::Store.index();
        let hidden =
            |names: &[&str]| shown_of(&names.iter().map(|n| n.to_string()).collect::<Vec<_>>());
        let (shown, start) = hidden(&["Merchants"]);
        assert!(!shown[store] && start);
        assert_eq!(shown.iter().filter(|s| !**s).count(), 1);
        assert!(!hidden(&["Stores"]).0[store]);
        // Saved again, under the new name.
        assert_eq!(hidden_of(hidden(&["Merchants", "Start"]).0, false), ["Stores", "Start"]);
        assert!(hidden(&[]).0.iter().all(|s| *s));
    }

    /// Nothing drawn over an area's view is a closed line or a polygon
    /// with a stroke: egui joins such a stroke's edges with mitered
    /// corners, which shoot across the view from a shape seen nearly
    /// edge-on ([`outline`] draws the edges one by one).
    #[test]
    fn overlays_have_no_mitered_outlines() {
        let sources = [
            ("area_view.rs", include_str!("area_view.rs")),
            ("tile_select.rs", include_str!("tile_select.rs")),
            ("terrain_mode.rs", include_str!("terrain_mode.rs")),
        ];
        for (name, source) in sources {
            // (Not this test's own words for them.)
            let code: String =
                source.lines().filter(|l| !l.trim_start().starts_with("//")).collect();
            assert!(!code.contains(concat!("closed", "_line(")), "{name}: a closed line");
            for part in code.split(concat!("convex", "_polygon(")).skip(1) {
                let call = part.split(';').next().unwrap_or_default();
                assert!(call.contains("Stroke::NONE"), "{name}: a polygon with a stroke: {call}");
            }
        }
    }

    #[test]
    fn a_sound_s_random_place_has_a_reach() {
        let mut sound = mg_gff::Struct::new(6);
        sound.set("RandomRangeX", mg_gff::Value::Float(4.0));
        sound.set("RandomRangeY", mg_gff::Value::Float(2.5));
        // Not random: none, whatever the ranges say.
        assert_eq!(random_reach(&sound), None);
        sound.set("RandomPosition", mg_gff::Value::Byte(1));
        // Half each way: the ranges are the rectangle's size, as Aurora's.
        assert_eq!(random_reach(&sound), Some(glam::Vec2::new(2.0, 1.25)));
        sound.set("RandomRangeX", mg_gff::Value::Float(0.0));
        sound.set("RandomRangeY", mg_gff::Value::Float(0.0));
        assert_eq!(random_reach(&sound), None);
    }

    #[test]
    fn the_camera_goes_up_and_down_within_its_heights() {
        let mut o =
            Orbit { target: Vec3::new(5.0, 5.0, 0.0), yaw: 0.0, pitch: 1.0, distance: 20.0 };
        raise(&mut o, 2.5);
        assert_eq!(o.target, Vec3::new(5.0, 5.0, 2.5));
        // The camera goes up with its target.
        assert!((o.camera().eye.z - (2.5 + 20.0 * 1f32.sin())).abs() < 1e-3);
        raise(&mut o, -1000.0);
        assert_eq!(o.target.z, TARGET_HEIGHTS.0);
        raise(&mut o, 1e6);
        assert_eq!(o.target.z, TARGET_HEIGHTS.1);
    }

    /// What Adjust Location… from the module tree leaves the camera for:
    /// a point in the picture, not one beside it or behind the eye, and
    /// none before the first picture.
    #[test]
    fn a_point_is_in_sight_in_the_picture_alone() {
        let mut view = AreaView::new(ResRef::EMPTY);
        let target = Vec3::new(50.0, 50.0, 0.0);
        assert!(!view.in_sight(target), "no camera yet");
        view.orbit = Some(Orbit { target, yaw: -FRAC_PI_2, pitch: 0.2, distance: 12.0 });
        assert!(!view.in_sight(target), "nothing drawn yet");
        view.rect = Rect::from_min_size(egui::pos2(30.0, 40.0), egui::vec2(800.0, 500.0));
        assert!(view.in_sight(target));
        assert!(view.in_sight(target + Vec3::new(2.0, 1.0, 0.0)));
        // (It looks north from 12 m south of the target.)
        assert!(!view.in_sight(target - Vec3::new(0.0, 40.0, 0.0)), "behind the eye");
        assert!(!view.in_sight(target + Vec3::new(40.0, 0.0, 0.0)), "beside the picture");
    }

    /// The walkmesh's faces on screen are where
    /// [`AreaView::screen_polygon`] puts them, those in front of the eye
    /// and those it cuts; a face beside the view is known to be.
    #[test]
    fn walkmesh_faces_are_put_on_screen_as_polygons_are() {
        let mut view = AreaView::new(ResRef::EMPTY);
        view.rect = Rect::from_min_size(egui::pos2(30.0, 40.0), egui::vec2(800.0, 500.0));
        let orbit =
            Orbit { target: Vec3::new(50.0, 50.0, 0.0), yaw: 0.7, pitch: 0.2, distance: 12.0 };
        view.orbit = Some(orbit);
        let camera = view.camera().unwrap();
        let (depth, to_screen) = (NearDepth::of(&camera), view.projector().unwrap());
        let mut seed = 5u64;
        let mut next = || {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (seed >> 40) as f32 / (1u64 << 24) as f32
        };
        let (mut cut, mut whole, mut out) = (0, 0, 0);
        for _ in 0..2000 {
            let at = camera.eye + Vec3::new(next() - 0.5, next() - 0.5, next() - 0.5) * 60.0;
            let corners = [0, 1, 2].map(|_| at + Vec3::new(next(), next(), next() * 0.2) * 8.0);
            let (points, count) = face_on_screen(&view, &depth, &to_screen, corners);
            let polygon = view.screen_polygon(&corners, None);
            assert_eq!(&points[..count], &polygon[..], "{corners:?}");
            let ahead = corners.iter().filter(|c| depth.of_point(**c) >= 0.0).count();
            match ahead {
                3 => whole += 1,
                0 => {}
                _ => cut += 1,
            }
            out += usize::from(count >= 3 && beside(&polygon, view.rect));
        }
        assert!(cut > 100 && whole > 100 && out > 100, "{cut} cut, {whole} whole, {out} beside");
        let r = view.rect;
        assert!(beside(
            &[r.left_top() - egui::vec2(1.0, 0.0), r.left_bottom() - egui::vec2(5.0, 0.0)],
            r
        ));
        assert!(!beside(&[r.left_top() - egui::vec2(1.0, 0.0), r.right_bottom()], r));
    }

    /// Sound Ranges' copies of its shapes are each sound's spheres and
    /// circle, moved and scaled to it.
    #[test]
    fn sound_ranges_copies_are_its_spheres() {
        let placed = [(0, Vec3::new(20.0, 20.0, 1.0)), (1, Vec3::new(30.0, 25.0, 0.0))];
        let ranges = [
            SoundRange { index: 0, min: 3.0, max: 12.0, reach: None, chosen: false },
            SoundRange { index: 1, min: 5.0, max: 20.0, reach: None, chosen: true },
        ];
        let camera = mg_render::Camera::orbit(Vec3::new(25.0, 20.0, 0.0), 60.0, 0.3, 0.8);
        let shapes = sound_range_shapes(&placed, &ranges, &camera, (1000.0, 1000.0));
        let mut drawn: Vec<[Vec3; 2]> = Vec::new();
        for s in &shapes {
            for c in &s.copies {
                drawn.extend(s.lines.iter().map(|l| l.map(|p| c.offset + p * c.scale)));
            }
        }
        for (&(_, at), r) in placed.iter().zip(&ranges) {
            for radius in [r.min, r.max] {
                let on = |p: Vec3| (p.distance(at) - radius).abs() < 1e-3;
                let dots = drawn.iter().filter(|[a, b]| on(*a) && on(*b)).count();
                assert!(dots >= 7 * SPHERE_DOTS.0, "{radius} m about {at}: {dots}");
            }
        }
        let alphas: Vec<f32> =
            shapes.iter().flat_map(|s| s.copies.iter().map(|c| c.color[3])).collect();
        assert!(alphas.contains(&1.0) && alphas.contains(&0.8), "the selection's brighter");
    }

    #[test]
    fn a_sounds_circle_is_level_around_it() {
        let centre = Vec3::new(10.0, 20.0, 1.5);
        let circle = sound_circle(centre, 7.0, 64);
        assert_eq!(circle.len(), 64);
        assert!(circle.iter().all(|p| p.z == 1.5 && ((*p - centre).length() - 7.0).abs() < 1e-4));
    }

    /// A sound's distance is a dotted sphere about it, as Aurora draws it:
    /// every dot (a short dash) on it, above and below its height, as many
    /// a ring as asked: three rings and four meridians.
    #[test]
    fn a_sound_s_distance_is_a_sphere_of_dots() {
        let centre = Vec3::new(10.0, 20.0, 1.5);
        for radius in [3.0, 12.0] {
            let dashes = sound_sphere(centre, radius, 24);
            assert_eq!(dashes.len(), 7 * 24);
            let on = |p: Vec3| ((p - centre).length() - radius).abs() < 1e-3;
            assert!(dashes.iter().all(|[a, b]| on(*a) && on(*b)));
            assert!(dashes.iter().all(|[a, b]| a.distance(*b) < radius * 0.2), "short");
            let top = dashes.iter().map(|[a, _]| a.z).fold(f32::MIN, f32::max);
            let bottom = dashes.iter().map(|[a, _]| a.z).fold(f32::MAX, f32::min);
            assert!((top - (1.5 + radius)).abs() < 0.05 && (bottom - (1.5 - radius)).abs() < 0.05);
        }
    }

    /// Sound Ranges in the picture: lines of the scene (hidden by what is
    /// in front), as many dots a ring as the sphere's size on the picture
    /// calls for: few for one far off, more near, none while off.
    #[test]
    fn sound_ranges_draw_fewer_dots_far_off() {
        let placed = [(0, Vec3::new(20.0, 20.0, 0.0))];
        let ranges = [SoundRange { index: 0, min: 3.0, max: 12.0, reach: None, chosen: false }];
        let lines = |distance: f32| {
            let camera = mg_render::Camera::orbit(Vec3::new(20.0, 20.0, 0.0), distance, 0.0, 0.8);
            let shapes = sound_range_shapes(&placed, &ranges, &camera, (1000.0, 1000.0));
            shapes.iter().map(|s| s.lines.len() * s.copies.len()).sum::<usize>()
        };
        let (near, far) = (lines(20.0), lines(400.0));
        assert!(far < near && far >= 2 * 7 * 8 + 16, "near {near}, far {far}");
        let camera = mg_render::Camera::orbit(Vec3::ZERO, 20.0, 0.0, 0.8);
        assert!(sound_range_shapes(&placed, &[], &camera, (1000.0, 1000.0)).is_empty());
        // (Out of the picture, behind the eye: none.)
        let away =
            mg_render::Camera::orbit(Vec3::new(200.0, 20.0, 0.0), 5.0, std::f32::consts::PI, 0.0);
        assert!(sound_range_shapes(&placed, &ranges, &away, (1000.0, 1000.0)).is_empty());
    }

    #[test]
    fn the_fog_is_measured_from_a_game_camera_near_the_target() {
        let city = mg_render::Fog { start: -5.0, end: 45.0, color: Vec3::splat(0.4) };
        // As near as the game's camera: the game's fog, for its camera as
        // near as the view (`fog_camera`: the area gives it).
        assert_eq!(view_fog(city, 15.0), city);
        assert_eq!(fog_camera(Some(15.0)), 15.0);
        // The sky on the ground the orbit looks at (a raised tile's 5 m).
        let raised =
            Orbit { target: Vec3::new(5.0, 5.0, 5.0), yaw: 0.0, pitch: 0.5, distance: 20.0 };
        assert_eq!(sky_ground(Some(raised)), 5.0);
        assert_eq!(sky_ground(None), 0.0);
        assert_eq!(fog_camera(Some(60.0)), GAME_CAMERA);
        assert_eq!(fog_camera(None), GAME_CAMERA);
        assert_eq!(view_fog(city, GAME_CAMERA), city);
        // From 60 m: moved back 40 m, so the target (60 m off) is as clear
        // as the game shows a player 20 m from its camera.
        let far = view_fog(city, 60.0);
        assert_eq!((far.start, far.end, far.color), (35.0, 85.0, city.color));
    }
}
