//! The area editor's header (M4's U3; the proposal's sections 5.2, 5.3,
//! 8.1 and 9.1; the Main, Narrow and WideArea boards), one row on the
//! kit's [`EditorHeader`], named "Area header", as the toolbar rework
//! made it (`docs/area-toolbar-rework-proposal.md`, the owner's rulings
//! TB-1 to TB-8 of 2026-12-08).
//!
//! The left group is the tool in hand's (TB-2): its icon and name, a
//! quiet label that gives way first where the row is short, then only
//! what that tool reads. Select Objects: Snap to Grid and Snap to Angle
//! (their value text gone under 550), Together, Onto Objects and Stick
//! to Ground (into More under 490). Paint: its options (`paint_mode::header_items`: the
//! mode, Radius, Density, the Brush popover with the two snaps). Select
//! Tiles: the tile commands. The Ruler: Copy Measure and Clear. Terrain:
//! the brush in hand and the Eraser.
//!
//! The right group is the view, whatever the tool (TB-1): Show first (the
//! ten kind toggles as a joined group of icons with Show All and Show
//! None on the arrow beside it; under an editor 990 wide, or with
//! another tool than Select Objects in hand, one Show popover whose
//! button carries the count, "Show 5 of 10", which gives way to its icon
//! first and never goes into More), then Day | Night (one moon toggle
//! under 990), the Lighting, Overlays, and Audio popovers (icons under
//! 990; unfolded into the row where it has room, section 5.3), Area
//! Properties (its icon under 990), and the warning for what could not be
//! read. More holds To Scratch and Save as Prefab….
//!
//! A right click on a control is that control's menu (TB-3,
//! [`super::header_menu`]): its settings, Hide, Customize Header…. Every
//! toggle is a command too (TB-6, [`super::controls::Toggle`]), which a
//! key the builder gave it runs ([`AreaView::asked`]), and that key shows
//! last in its tooltip.
//!
//! It yields by the editor's width (`mg_uikit::shell::Yields`), as every
//! editor's header does (Options' old "Editors' toolbar buttons" is
//! retired: M4's U23).

use mg_uikit::PopupMenu as _;
use std::cell::Cell;

use egui::{FontId, Ui, vec2};
use mg_area::ObjectKind;
use mg_core::ResType;
use mg_resman::ResKey;
use mg_uikit::header::{EditorHeader, Item, Joined, Yield};
use mg_uikit::popover::{JoinedAt, PopAction, PopCheck, Popover};
use mg_uikit::{Icon, KitButton, metrics};

use super::controls::{self as names, Toggle};
use super::header_menu::{self, Ask};
use super::tools::AreaTool;
use super::{AreaView, Fade, copy_selection, held_menu, share_shown};
use crate::{Action, Moonglow};

/// The header's accessible name (its group), which tests find its
/// controls in.
pub(crate) const AREA_HEADER: &str = "Area header";

/// The compact header's Show popover, and the full header's menu of All
/// and None beside the kind toggles.
pub(crate) const SHOW: &str = "Show";
pub(crate) const ALL_OR_NONE: &str = "Show All or None";
/// The Lighting popover's master switch (the view's lighting on or off).
pub(crate) const USE_LIGHTING: &str = names::USE_AREA_LIGHTING;
/// The Overlays popover's master switch.
pub(crate) const SHOW_OVERLAYS: &str = "Show Overlays";
/// The wide row's Shadows split button's switch (its arrow is named
/// Shadows, as Lighting's is named Lighting).
pub(crate) const SHOW_SHADOWS: &str = "Show Shadows";
/// The Walkmesh button's switch (its arrow, or its button where it does
/// not unfold, is named Walkmesh).
pub(crate) const SHOW_WALKMESH: &str = "Show Walkmesh";
/// The warning of what could not be read.
pub(crate) const WARNINGS: &str = "Warnings";
/// Together, Onto Objects and Stick to Ground, one joined group.
pub(crate) const PLACING: &str = "Placing";
/// The combo boxes of Snap to Grid and Snap to Angle.
pub(crate) const SNAP_GRID: &str = "Snap Grid";
pub(crate) const SNAP_ANGLE: &str = "Snap Angle";
/// The label that names the tool in hand (TB-2).
pub(crate) const TOOL_IN_HAND: &str = "Tool in Hand";
/// The Ruler's commands (TB-2).
pub(crate) const COPY_MEASURE: &str = "Copy Measure";
pub(crate) const CLEAR_MEASURE: &str = "Clear Measure";
/// Terrain's (TB-2): the brush in hand, and the Eraser.
pub(crate) const BRUSH_IN_HAND: &str = "Brush in Hand";
pub(crate) const ERASER: &str = "Eraser";
/// More's tooltip.
const MORE_TIP: &str = "More: controls with no room on the row, and To Scratch";

/// The width of the arrow at the end of the Show toggles (`.join.kinds`'
/// last button: 16 px).
const ARROW_WIDTH: f32 = 16.0;

/// The gap between a combo box's lead icon and its box.
const LEAD_GAP: f32 = 4.0;

/// `words`' width in the header's text (the kit's body size).
fn text_width(ui: &Ui, words: &str) -> f32 {
    let font = FontId::proportional(metrics::BODY_SIZE);
    ui.painter().layout_no_wrap(words.to_string(), font, egui::Color32::WHITE).size().x
}

/// The width of a combo box showing the widest of `values` (the kit's
/// `button_padding`, 8 at each side; the chevron, 14, 6 after the
/// words), the same in every frame whatever it shows.
fn combo_width(ui: &Ui, values: &[String]) -> f32 {
    let widest = values.iter().map(|v| text_width(ui, v)).fold(0.0, f32::max);
    (widest + 6.0 + 14.0 + 2.0 * metrics::CONTROL_PADDING_X).ceil()
}

/// A combo box's lead icon (`.combo .ic`, `text-2`), `name` its tip.
fn lead_icon(ui: &mut Ui, icon: Icon, name: &str) {
    let side = vec2(metrics::ICON, metrics::CONTROL_HEIGHT);
    let (rect, r) = ui.allocate_exact_size(side, egui::Sense::hover());
    let square = egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(metrics::ICON));
    icon.paint(ui.painter(), square, mg_uikit::tokens(ui.ctx()).text_2);
    r.on_hover_text(name);
}

/// Lays out a combo box and its lead icon in `ui`: 4 apart, its words
/// never cut (its width is measured for its widest value).
fn combo_row(ui: &mut Ui) {
    ui.spacing_mut().item_spacing.x = LEAD_GAP;
    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
}

/// Names a combo box's node `name` (egui's gives it none): tests and a
/// screen reader find Snap Grid and Snap Angle by it.
fn name_combo(ui: &Ui, response: &egui::Response, name: &str) {
    ui.ctx().accesskit_node_builder(response.id, |node| node.set_label(name));
}

/// The Snap grid's choices (centimeters), by what they show.
pub(crate) const GRIDS: [u16; 6] = [25, 50, 100, 200, 250, 500];
/// The Snap angle's choices (degrees), with Other.
pub(crate) const ANGLES: [u16; 4] = [5, 15, 45, 90];

pub(crate) fn grid_text(cm: u16) -> String {
    format!("{} m", f32::from(cm) / 100.0)
}

/// The Snap grids (centimeters) whose steps reach every line of the
/// drawn grid with `squares` across a tile: those that divide its
/// square's side (snapping rounds to multiples of the step from the
/// area's corner, where the tiles' lines are multiples of 10 m).
fn grids_on_lines(squares: u8) -> Vec<u16> {
    let side = 1000 / u16::from(squares.max(1));
    GRIDS.into_iter().filter(|g| side % g == 0).collect()
}

/// Snap grid's tooltip: what it is, and, with the grid subdivided
/// (`squares` across a tile), which of its steps reach every line of it.
fn snap_grid_tip(squares: u8) -> String {
    if squares <= 1 {
        return "Choose the grid that objects snap to".into();
    }
    let on: Vec<String> = grids_on_lines(squares).into_iter().map(grid_text).collect();
    let list = match on.as_slice() {
        [one] => one.clone(),
        [a, b] => format!("{a} and {b}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
        [] => String::new(),
    };
    let side = squares_text(squares);
    format!("Choose the grid that objects snap to: {list} reach every line of the {side} grid")
}

pub(crate) fn angle_text(degrees: u16) -> String {
    format!("{degrees}°")
}

/// A snap's on and off button, `icon`, named `name` for tests and a
/// screen reader, which also hears whether it is on.
fn snap_toggle(ui: &mut Ui, on: &mut bool, icon: Icon, name: &str, tip: &str) {
    let r = mg_uikit::icons::icon_toggle(ui, on, icon, tip);
    ui.ctx().accesskit_node_builder(r.id, |node| node.set_label(name));
}

/// The tooltips of Snap to Grid and Snap to Angle, each with its key
/// where the builder gave it one.
#[derive(Clone)]
struct SnapTips {
    grid: String,
    angle: String,
}

/// Snap to Grid and its combo box (`value`: the grid and whether it
/// snaps, `text` whether the box shows the grid).
fn snap_combo(
    ui: &mut Ui,
    value: &Cell<(u16, bool)>,
    width: f32,
    text: bool,
    squares: u8,
    tip: &str,
) {
    let (mut v, mut on) = value.get();
    let shown = if text { grid_text(v) } else { String::new() };
    combo_row(ui);
    snap_toggle(ui, &mut on, crate::icons::SNAP, names::SNAP_TO_GRID, tip);
    let r = crate::widgets::dropdown("snap-grid")
        .selected_text(shown)
        .width(width)
        .show(ui, &mut v, &GRIDS, |g| grid_text(*g))
        .on_hover_text(snap_grid_tip(squares));
    name_combo(ui, &r, SNAP_GRID);
    value.set((v, on));
}

/// Snap to Angle and its combo box, with any other angle in whole
/// degrees.
fn turn_combo(ui: &mut Ui, value: &Cell<(u16, bool)>, width: f32, text: bool, tip: &str) {
    let (mut v, mut on) = value.get();
    let shown = if text { angle_text(v) } else { String::new() };
    combo_row(ui);
    snap_toggle(ui, &mut on, crate::icons::TURN, names::SNAP_TO_ANGLE, tip);
    let r = crate::widgets::dropdown("snap-angle")
        .selected_text(shown)
        .width(width)
        .show_with(
            ui,
            &mut v,
            || ANGLES.to_vec(),
            |ui, angle| {
                for a in ANGLES {
                    ui.selectable_value(angle, a, angle_text(a));
                }
                // Any other angle, in whole degrees.
                ui.horizontal(|ui| {
                    ui.label("Other");
                    let mut degrees = *angle;
                    let field = egui::DragValue::new(&mut degrees).range(1..=180).suffix("°");
                    if ui.add(field).changed() {
                        *angle = degrees;
                    }
                });
            },
        )
        .on_hover_text("Choose the angle that objects snap to and Q and E turn by");
    name_combo(ui, &r, SNAP_ANGLE);
    value.set((v, on));
}

/// The Fade Geometry combo box.
fn fade_combo(ui: &mut Ui, value: &Cell<Fade>, width: f32) {
    let mut v = value.get();
    combo_row(ui);
    lead_icon(ui, crate::icons::FADE, names::FADE_GEOMETRY);
    let tip = "Hide the roofs and upper walls the game fades, to see what is under them";
    let r = crate::widgets::dropdown("fade-geometry")
        .selected_text(v.name())
        .width(width)
        .show(ui, &mut v, &Fade::ALL, |f| f.name())
        .on_hover_text(tip);
    name_combo(ui, &r, names::FADE_GEOMETRY);
    value.set(v);
}

/// What the header changes, read from the view and the settings before
/// it is drawn and written back after (its items hold them while it is).
#[derive(Clone, Copy, PartialEq)]
struct Shadows {
    sun: bool,
    creatures: bool,
    lights: bool,
}

impl Shadows {
    /// Whether any is drawn (Light Shadows alone draw none:
    /// `View::light_shadows_cast`).
    fn any(self) -> bool {
        self.sun || self.creatures || mg_area::View::light_shadows_cast(self.creatures, self.lights)
    }

    /// The Shadows toggle's click (and its command's): every kind off,
    /// or on again as they were (all at first), `before` keeping them.
    fn toggled(self, before: &Cell<Option<[bool; 3]>>) -> Shadows {
        if self.any() {
            before.set(Some([self.sun, self.creatures, self.lights]));
            Shadows { sun: false, creatures: false, lights: false }
        } else {
            let [sun, creatures, lights] = before.take().unwrap_or([true; 3]);
            Shadows { sun, creatures, lights }
        }
    }
}

/// The tool in hand's icon and name, as the shelf has them.
fn tool_name(tool: AreaTool) -> (Icon, &'static str) {
    use super::tools as t;
    match tool {
        AreaTool::Select => (Icon::Select, t::SELECT_OBJECTS),
        AreaTool::Tiles => (crate::icons::SELECT_TILES, t::SELECT_TILES),
        AreaTool::Paint => (crate::icons::PAINT, t::PAINT),
        AreaTool::Ruler => (crate::icons::RULER, t::RULER),
        AreaTool::Terrain => (Icon::Terrain, t::TERRAIN),
    }
}

/// The label that names the tool in hand at the left group's start: its
/// icon and name in `text-2`, as a group's quiet heading.
fn tool_mark(ui: &mut Ui, icon: Icon, name: &str) {
    let t = mg_uikit::tokens(ui.ctx());
    let width = ui.available_width();
    let (rect, r) =
        ui.allocate_exact_size(vec2(width, metrics::CONTROL_HEIGHT), egui::Sense::hover());
    let y = rect.center().y;
    let square = egui::Rect::from_min_size(
        egui::pos2(rect.left(), y - metrics::ICON / 2.0),
        egui::Vec2::splat(metrics::ICON),
    );
    icon.paint(ui.painter(), square, t.text_2);
    let font = FontId::proportional(metrics::BODY_SIZE);
    let at = egui::pos2(square.right() + LEAD_GAP, y);
    ui.painter().text(at, egui::Align2::LEFT_CENTER, name, font, t.text_2);
    let label = format!("Tool in hand: {name}");
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &label));
    r.on_hover_text("The tool in hand. The controls after it are its own.");
}

/// The width of [`tool_mark`] for `name`.
fn tool_mark_width(ui: &Ui, name: &str) -> f32 {
    (metrics::ICON + LEAD_GAP + text_width(ui, name) + LEAD_GAP).ceil()
}

/// Draws the area's header over its view and does what was asked of it.
pub(super) fn header(app: &mut Moonglow, ui: &mut Ui, view: &mut AreaView) {
    let tool = super::tools::tool_of(app, view);
    let hidden = &app.settings.hidden_area_tools;
    let shown = |name: &str| !hidden.iter().any(|h| h == name);
    let window = ui.ctx().content_rect().width();
    let yields = mg_uikit::shell::Yields::of(window, ui.available_width());
    let compact = yields.header_compact;
    let form = match (compact, yields.wide) {
        (true, _) => PopForm::Compact,
        (false, false) => PopForm::Words,
        (false, true) => PopForm::Unfolds,
    };
    let ctx = ui.ctx().clone();
    // (A key the builder gave a toggle, none at first: last in its tip,
    // TB-6.)
    let keymap = &app.keymap;
    let keyed = |toggle: Toggle, tip: &str| -> String {
        match keymap.label_of(&toggle.id(), &ctx) {
            k if k.is_empty() => tip.to_string(),
            k => format!("{tip} ({k})"),
        }
    };

    // (What its items change, as locals: several are kept inverted or
    // elsewhere, `!no_grass`, the shaders' switch.)
    let was_show = (view.show, view.show_start);
    let mut show = view.show;
    let mut show_start = view.show_start;
    let all_or_none: Cell<Option<bool>> = Cell::new(None);
    let night = Cell::new(view.night);
    let mut moon = view.night;
    let mut lit = view.lit;
    let kinds_were =
        Shadows { sun: view.shadows, creatures: view.creature_shadows, lights: view.light_shadows };
    let mut kinds = kinds_were;
    // (The unfolded Shadows toggle's, apart from the popover's rows: one
    // of the two is drawn.)
    let unfolded_kinds = Cell::new(kinds_were);
    let shadows_before = Cell::new(view.shadows_before);
    let quality = Cell::new(app.settings.shadow_quality);
    let mut fog = view.fog;
    let mut player_light = app.settings.player_light;
    let fade = Cell::new(view.fade);
    let mut animated = !app.settings.still_objects;
    let mut grass = !app.settings.no_grass;
    let mut tile_border = app.settings.tile_border;
    let mut sky = !app.settings.no_sky;
    // (An area with no skybox: Sky changes nothing, and its tip says so.)
    let has_sky = (view.model.as_ref().zip(app.game.as_deref()))
        .is_some_and(|(m, g)| m.lighting.sky_model(g, view.night).is_some());
    let sky_tip = if has_sky { SKY_TIP } else { NO_SKY_TIP };
    let shaders_were = app.game_shaders();
    let mut shaders = shaders_were;
    let mut overlays = !view.hide_overlays;
    let overlays_were = overlays;
    let grid_was = view.grid;
    let mut grid = grid_was;
    let unfolded_grid = Cell::new(grid_was);
    let squares = Cell::new(view.grid_squares);
    let squares_now = view.grid_squares;
    let mut minimap = view.minimap;
    let mut align_guides = view.align_guides;
    let mut traps = view.traps;
    let walks_were = (view.walkmesh, view.object_walkmesh);
    let (mut ground_walk, mut object_walk) = walks_were;
    let walk_choice_was = app.settings.walkmesh_choice.unwrap_or(GROUND_ALONE);
    let walk_choice = Cell::new(walk_choice_was);
    // (A right click on the wide row's Grid opens its own menu, not the
    // header's; what that menu asked of the header.)
    let own_menu = Cell::new(false);
    let held_asked: Cell<Option<Ask>> = Cell::new(None);
    let mut sound_ranges = view.sound_ranges;
    let mut placed = !app.settings.no_placed_sounds;
    let mut ambient = app.settings.ambient_sound;
    let mut music = app.settings.ambient_music;
    let snapping = app.settings.snapping;
    let snap = Cell::new((snapping.grid, snapping.grid_on));
    let turn = Cell::new((snapping.angle, snapping.angle_on));
    let mut together = app.settings.turn_together;
    let mut onto = app.settings.place_onto_objects;
    let mut stick = app.settings.stick_to_ground;
    // (Paint's options take the left group while it is the tool in hand:
    // the AreaPaint board.)
    let painting = tool == AreaTool::Paint;
    let paint = Cell::new(app.settings.paint);
    // (And Select Tiles' commands while it is the tool in hand: the
    // AreaTiles board.)
    let tiling = tool == AreaTool::Tiles;
    let mut tile_properties = !app.settings.hide_tile_properties;
    let tile_tips = tiling.then(|| tiles_tips(app, ui.ctx()));
    let selected = view.selection.len();
    let prefab = (selected > 1).then(|| format!("Save {selected} as Prefab…"));
    let warning = warnings(view);
    // (The Ruler's: whether it has a measure, and its keys.)
    let measured = view.ruler.and_then(|r| r.measure()).is_some();
    let measuring = view.ruler.is_some();
    // (Terrain's: the brush in hand.)
    let brush = crate::terrain_mode::active(app, view);
    let erasing = brush.as_ref().is_some_and(|b| b.brush == mg_area::terrain::Brush::Eraser);
    let mut eraser = erasing;
    let eraser_key = app.keymap.label(crate::keys::Cmd::Eraser, &ctx);

    // The toggles' commands asked since the last frame (TB-6), on the
    // locals as a click would.
    for toggle in std::mem::take(&mut view.asked) {
        use Toggle as T;
        match toggle {
            T::Show(kind) => show[kind.index()] = !show[kind.index()],
            T::ShowStart => show_start = !show_start,
            T::ShowAll => all_or_none.set(Some(true)),
            T::ShowNone => all_or_none.set(Some(false)),
            T::DayAndNight => {
                moon = !moon;
                night.set(!night.get());
            }
            T::UseAreaLighting => lit = !lit,
            T::Shadows => kinds = kinds.toggled(&shadows_before),
            T::Fog => fog = !fog,
            T::PlayersLight => player_light = !player_light,
            T::Animations => animated = !animated,
            T::Grass => grass = !grass,
            T::TileBorder => tile_border = !tile_border,
            T::Sky => sky = !sky,
            T::Shaders => shaders = !shaders,
            T::ShowOverlays => overlays = !overlays,
            T::Grid => grid = !grid,
            T::Minimap => minimap = !minimap,
            T::AlignmentGuides => align_guides = !align_guides,
            T::Traps => traps = !traps,
            T::GroundWalkmesh => ground_walk = !ground_walk,
            T::ObjectWalkmeshes => object_walk = !object_walk,
            T::SoundRanges => sound_ranges = !sound_ranges,
            T::PlayPlacedSounds => placed = !placed,
            T::PlayAmbientSound => ambient = !ambient,
            T::PlayAmbientMusic => music = !music,
            T::SnapToGrid => snap.set((snap.get().0, !snap.get().1)),
            T::SnapToAngle => turn.set((turn.get().0, !turn.get().1)),
            T::Together => together = !together,
            T::OntoObjects => onto = !onto,
            T::StickToGround => stick = !stick,
            // (The command sets it itself: `commands::Id::Header`.)
            T::TileProperties => {}
        }
    }
    let snap_tips = SnapTips {
        grid: keyed(Toggle::SnapToGrid, "Snap to Grid: moved and placed objects stop on the grid"),
        angle: keyed(
            Toggle::SnapToAngle,
            "Snap to Angle: turned objects stop at each step of the angle",
        ),
    };

    // The widths of the parts of the caller's, measured as the header
    // measures its own (the kit's text).
    // (As wide as what they show, the Main board's: measured in the frame
    // they are drawn in, so a value always gives the same row.)
    let snap_width = combo_width(ui, &[grid_text(snap.get().0)]);
    let turn_width = combo_width(ui, &[angle_text(turn.get().0)]);
    let compact_combo = combo_width(ui, &[String::new()]);
    let lead = metrics::ICON_BUTTON + LEAD_GAP;
    let fade_width = combo_width(ui, &[fade.get().name().to_string()]);
    let day_night = [("Day", "Show the area by day"), ("Night", "Show the area at night")];
    let day_night_width = day_night
        .iter()
        .map(|(w, _)| text_width(ui, w) + 2.0 * metrics::CONTROL_PADDING_X)
        .sum::<f32>()
        .ceil()
        + 1.0;

    let mut h = EditorHeader::new(AREA_HEADER).more_tip(MORE_TIP);

    // The left group: the tool in hand, by name, and what it reads.
    let (tool_icon, name) = tool_name(tool);
    let mark = Item::custom(TOOL_IN_HAND, tool_mark_width(ui, name), move |ui| {
        tool_mark(ui, tool_icon, name);
    });
    h = h.left(mark.gives_way_first());
    if painting {
        let (snap, turn) = (&snap, &turn);
        let (show_snap, show_turn) = (shown(names::SNAP_TO_GRID), shown(names::SNAP_TO_ANGLE));
        let tips = snap_tips.clone();
        let placing = move |ui: &mut Ui| {
            if show_snap {
                snap_combo(ui, snap, snap_width, true, squares_now, &tips.grid);
                ui.add_space(LEAD_GAP);
            }
            if show_turn {
                turn_combo(ui, turn, turn_width, true, &tips.angle);
            }
        };
        let placing = (show_snap || show_turn).then_some(placing);
        h = crate::paint_mode::header_items(h, ui, &paint, placing);
    }
    if let Some(tile_tips) = tile_tips.as_ref() {
        let has = !view.tile_selection.is_empty();
        let paste = app.tile_clip.as_ref().zip(view.terrain.as_ref());
        let paste = paste.is_some_and(|(c, t)| c.tileset == t.tileset);
        h = tiles_items(h, has, paste, tile_tips, &mut tile_properties);
    }
    if tool == AreaTool::Ruler {
        let copy = app.keymap.label_of("copy", &ctx);
        let copy = if copy.is_empty() { "Ctrl+C".to_string() } else { copy };
        let item = Item::button(Icon::Copy, COPY_MEASURE)
            .enabled(measured)
            .tip(format!("Copy Measure: the two points and the measure, as text ({copy})"));
        h = h.left(item);
        let item = Item::button(Icon::Close, CLEAR_MEASURE)
            .shown_words("Clear")
            .enabled(measuring)
            .tip("Clear: forget the measure (Esc)");
        h = h.left(item);
    }
    // (The brush's name but where the Eraser is the brush: the lit
    // toggle says it.)
    if tool == AreaTool::Terrain && !eraser {
        let words = brush.as_ref().map_or("No brush in hand".to_string(), |b| b.label.clone());
        let width = (text_width(ui, &words) + 2.0 * LEAD_GAP).ceil();
        let item = Item::custom(BRUSH_IN_HAND, width, move |ui| {
            let t = mg_uikit::tokens(ui.ctx());
            let r = ui.add(egui::Label::new(egui::RichText::new(&words).color(t.text)));
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, BRUSH_IN_HAND));
            r.on_hover_text("The Tiles palette's brush in hand");
        });
        h = h.left(item);
    }
    if tool == AreaTool::Terrain {
        let tip = match eraser_key.as_str() {
            "" => "Eraser: paint each tile back to the tileset's default terrain".to_string(),
            k => format!("Eraser: paint each tile back to the tileset's default terrain ({k})"),
        };
        h = h.left(Item::toggle(Some(crate::icons::ERASER), ERASER, &mut eraser).tip(tip));
    }
    if tool == AreaTool::Select && shown(names::SNAP_TO_GRID) {
        let value = &snap;
        let full = lead + snap_width;
        let (t1, t2, t3) = (snap_tips.grid.clone(), snap_tips.grid.clone(), snap_tips.grid.clone());
        let mut item = Item::custom(names::SNAP_TO_GRID, full, move |ui| {
            snap_combo(ui, value, snap_width, true, squares_now, &t1)
        })
        .compact(lead + compact_combo, move |ui| {
            snap_combo(ui, value, compact_combo, false, squares_now, &t2)
        })
        .more(full, move |ui| {
            ui.horizontal(|ui| snap_combo(ui, value, snap_width, true, squares_now, &t3));
        });
        if !yields.value_text {
            // (Under 550 the value text goes whatever the room: its compact
            // form at its full width's step and the next.)
            let (t1, t2) = (snap_tips.grid.clone(), snap_tips.grid.clone());
            item = Item::custom(names::SNAP_TO_GRID, lead + compact_combo, move |ui| {
                snap_combo(ui, value, compact_combo, false, squares_now, &t1)
            })
            .more(full, move |ui| {
                ui.horizontal(|ui| snap_combo(ui, value, snap_width, true, squares_now, &t2));
            });
        }
        h = h.left(item);
    }
    if tool == AreaTool::Select && shown(names::SNAP_TO_ANGLE) {
        let value = &turn;
        let full = lead + turn_width;
        let (t1, t2, t3) =
            (snap_tips.angle.clone(), snap_tips.angle.clone(), snap_tips.angle.clone());
        let mut item = Item::custom(names::SNAP_TO_ANGLE, full, move |ui| {
            turn_combo(ui, value, turn_width, true, &t1)
        })
        .compact(lead + compact_combo, move |ui| turn_combo(ui, value, compact_combo, false, &t2))
        .more(full, move |ui| {
            ui.horizontal(|ui| turn_combo(ui, value, turn_width, true, &t3));
        });
        if !yields.value_text {
            let (t1, t2) = (snap_tips.angle.clone(), snap_tips.angle.clone());
            item = Item::custom(names::SNAP_TO_ANGLE, lead + compact_combo, move |ui| {
                turn_combo(ui, value, compact_combo, false, &t1)
            })
            .more(full, move |ui| {
                ui.horizontal(|ui| turn_combo(ui, value, turn_width, true, &t2));
            });
        }
        h = h.left(item);
    }
    // (One joined group, as the boards draw them.)
    let mut placing = Vec::new();
    if shown(names::TOGETHER) {
        let tip = keyed(
            Toggle::Together,
            "Together: turn several selected objects about their middle as one. Off, each turns \
             in place.",
        );
        let part = Joined::toggle(crate::icons::TOGETHER, names::TOGETHER, &mut together);
        placing.push(part.tip(tip));
    }
    if shown(names::ONTO_OBJECTS) {
        let tip = keyed(
            Toggle::OntoObjects,
            "Onto Objects: put what is placed, or dragged with Stick to Ground, on the placeable \
             or door under it",
        );
        let part = Joined::toggle(crate::icons::ONTO_OBJECTS, names::ONTO_OBJECTS, &mut onto);
        placing.push(part.tip(tip));
    }
    if shown(names::STICK_TO_GROUND) {
        let tip = keyed(
            Toggle::StickToGround,
            "Stick to Ground: a drag sets placeables, doors, items and stores on the floor under \
             them, and Space held during a drag flips it",
        );
        let icon = crate::icons::STICK_TO_GROUND;
        let part = Joined::toggle(icon, names::STICK_TO_GROUND, &mut stick);
        placing.push(part.tip(tip));
    }
    if !placing.is_empty() && tool == AreaTool::Select {
        let item = Item::joined(PLACING, placing);
        h = h.left(if yields.into_more { item.in_more() } else { item });
    }

    // The right group: the view, whatever the tool (TB-1). Show first.
    static KIND_NAMES: std::sync::OnceLock<[String; 9]> = std::sync::OnceLock::new();
    let kind_names = KIND_NAMES.get_or_init(|| ObjectKind::ALL.map(names::kind_name));
    let start_tip = keyed(Toggle::ShowStart, START_TIP);
    if compact || tool != AreaTool::Select {
        let count = show.iter().filter(|s| **s).count() + usize::from(show_start);
        let mut pop = Popover::new(SHOW).title(Some(Icon::Eye), "Show");
        let mut any = false;
        for ((on, kind), name) in show.iter_mut().zip(ObjectKind::ALL).zip(kind_names.iter()) {
            if shown(name) {
                let row = PopCheck::new(on, kind.label()).name(name.as_str());
                let row = row.icon(crate::icons::object(kind));
                pop = pop.check(row.tip(keyed(Toggle::Show(kind), "Show or hide them")));
                any = true;
            }
        }
        if shown(names::SHOW_START) {
            let row = PopCheck::new(&mut show_start, "Start Location").name(names::SHOW_START);
            pop = pop.check(row.icon(crate::icons::START).tip(start_tip.as_str()));
            any = true;
        }
        let (all, none) = (shown(names::SHOW_ALL), shown(names::SHOW_NONE));
        if all || none {
            pop = pop.separator();
        }
        if all {
            let tip = keyed(Toggle::ShowAll, ALL_TIP);
            pop = pop.action(PopAction::new("All").icon(crate::icons::SHOW_ALL).tip(tip));
        }
        if none {
            let tip = keyed(Toggle::ShowNone, NONE_TIP);
            pop = pop.action(PopAction::new("None").icon(crate::icons::SHOW_NONE).tip(tip));
        }
        if any || all || none {
            let tip =
                format!("Show: which kinds of placed objects the view draws, {count} of 10 shown");
            let item = Item::popover(Some(Icon::Eye), pop).words_icon(true);
            let item = item.count(format!("{count} of 10")).tip(tip);
            // (Its icon first where the row is short, and never into More.)
            h = h.right(item.yields(Yield::Icon).gives_way_first());
        }
    } else {
        let mut parts = Vec::new();
        for ((on, kind), name) in show.iter_mut().zip(ObjectKind::ALL).zip(kind_names.iter()) {
            if shown(name) {
                let part = Joined::toggle(crate::icons::object(kind), name.as_str(), on);
                parts.push(part.tip(keyed(Toggle::Show(kind), name)));
            }
        }
        if shown(names::SHOW_START) {
            let part = Joined::toggle(crate::icons::START, names::SHOW_START, &mut show_start);
            parts.push(part.tip(start_tip.as_str()));
        }
        if !parts.is_empty() {
            h = h.right(Item::joined(SHOW, parts));
        }
        let (all, none) = (shown(names::SHOW_ALL), shown(names::SHOW_NONE));
        if all || none {
            let pick = &all_or_none;
            let tips = (keyed(Toggle::ShowAll, ALL_TIP), keyed(Toggle::ShowNone, NONE_TIP));
            let more_tips = tips.clone();
            let item = Item::custom(ALL_OR_NONE, ARROW_WIDTH, move |ui| {
                all_or_none_arrow(ui, all, none, pick, &tips);
            })
            .more(120.0, move |ui| all_or_none_rows(ui, all, none, pick, &more_tips));
            h = h.right(item);
        }
    }
    if shown(names::DAY_AND_NIGHT) {
        if compact {
            let tip =
                keyed(Toggle::DayAndNight, "Day and Night: show the area at night (off: by day)");
            let item = Item::toggle(Some(crate::icons::NIGHT), names::DAY_AND_NIGHT, &mut moon)
                .icon_only()
                .tip(tip);
            h = h.right(item);
        } else {
            let value = &night;
            let seg = move |ui: &mut Ui| {
                let mut v = value.get();
                let choices = [(false, "Day", day_night[0].1), (true, "Night", day_night[1].1)];
                mg_uikit::segmented(ui, "Time of day", &mut v, &choices);
                value.set(v);
            };
            let item =
                Item::custom(names::DAY_AND_NIGHT, day_night_width, seg).more(day_night_width, seg);
            h = h.right(item);
        }
    }
    // (On the wide row, an arrow joined to its switch hangs what the row
    // does not show: the kinds of shadows and their quality, Player's
    // Light and Fade Geometry; the owner's ruling 1A and 2A.)
    let mut lighting = Popover::new("Lighting")
        .title(Some(crate::icons::LIGHTING), "Lighting")
        .rows_follow_switch(false)
        .unfolded_arrow(LIGHTING_ARROW_TIP);
    let mut lighting_rows = 0;
    if shown(names::USE_AREA_LIGHTING) {
        let tip = keyed(
            Toggle::UseAreaLighting,
            "Use Area Lighting: light the view as the game lights the area. Off, lit evenly.",
        );
        lighting = lighting.switch(&mut lit, USE_LIGHTING).switch_words("Lighting").switch_tip(tip);
        lighting_rows += 1;
    }
    if shown(names::SHADOWS) {
        let creatures_on = kinds.creatures;
        let shadows_tip = keyed(Toggle::Shadows, SHADOWS_TIP);
        // (On the wide row, a split button of its own as Lighting is, which
        // hangs these rows itself: not under Lighting's arrow too. BR91.)
        let shadow_width = {
            let (mut on, mut k, q) = (kinds.any(), kinds, Cell::new(quality.get()));
            shadows_popover(&mut on, &mut k, &q, &shadows_tip).unfolded_width(ui)
        };
        let (unfolded, before, q) = (&unfolded_kinds, &shadows_before, &quality);
        lighting = lighting
            .heading("Shadows")
            .hung_only()
            .check(PopCheck::new(&mut kinds.sun, "Sun and Moon Shadows").tip(SUN_TIP))
            .hung_only()
            .check(PopCheck::new(&mut kinds.creatures, "Creature Shadows").tip(CREATURES_TIP))
            .hung_only()
            .check(
                PopCheck::new(&mut kinds.lights, "Light Shadows")
                    .sub()
                    .enabled(creatures_on)
                    .tip(if creatures_on { LIGHTS_TIP } else { LIGHTS_OFF_TIP }),
            )
            .hung_only()
            .custom(move |ui| quality_row(ui, q))
            .hung_only()
            .unfolded_only(names::SHADOWS, shadow_width, move |ui| {
                shadows_split(ui, unfolded, before, q, &shadows_tip);
            });
        lighting_rows += 1;
    }
    if shown(names::FOG) {
        let row = PopCheck::new(&mut fog, names::FOG).icon(crate::icons::FOG).unfolded_words(true);
        lighting = lighting
            .separator()
            .folded_only()
            .check(row.tip(keyed(Toggle::Fog, "Draw the area's fog")));
        lighting_rows += 1;
    }
    if shown(names::PLAYERS_LIGHT) {
        let row = PopCheck::new(&mut player_light, names::PLAYERS_LIGHT)
            .icon(crate::icons::PLAYER_LIGHT)
            .tip(keyed(Toggle::PlayersLight, PLAYER_LIGHT_TIP));
        lighting = lighting.check(row).folded_only();
        lighting_rows += 1;
    }
    if shown(names::FADE_GEOMETRY) {
        let value = &fade;
        lighting = lighting
            .custom(move |ui| {
                ui.label(names::FADE_GEOMETRY);
                fade_combo(ui, value, fade_width);
            })
            .folded_only();
        lighting_rows += 1;
    }
    let scene = [
        (Toggle::Animations, crate::icons::ANIMATIONS, &mut animated, ANIMATIONS_TIP),
        (Toggle::Grass, crate::icons::GRASS, &mut grass, GRASS_TIP),
        (Toggle::TileBorder, crate::icons::TILE_BORDER, &mut tile_border, TILE_BORDER_TIP),
        (Toggle::Sky, crate::icons::SKY, &mut sky, sky_tip),
        (Toggle::Shaders, crate::icons::SHADERS, &mut shaders, SHADERS_TIP),
    ];
    let mut first = true;
    for (toggle, icon, value, tip) in scene {
        let name = toggle.name();
        if !shown(&name) {
            continue;
        }
        if first {
            lighting = lighting.separator().folded_only();
            first = false;
        }
        let row = PopCheck::new(value, name.into_owned()).icon(icon).tip(keyed(toggle, tip.0));
        lighting = lighting.check(row.unfolded_tip(keyed(toggle, tip.1)));
        lighting_rows += 1;
    }
    if lighting_rows > 0 {
        let tips = ("Lighting", "the area's lighting, shadows, fog, and how the scene is drawn");
        h = h.right(pop_item(form, Icon::Light, lighting, tips));
    } else {
        drop(lighting);
    }
    // (On the wide row, the switch and an arrow joined to it, then the five
    // overlays as one joined group of icons; the arrow hangs Subdivide,
    // which Grid's held menu also has: the owner's ruling 3A, 4A and 5A.
    // Walkmesh is a button of its own after them again: BR91.)
    let mut overlays_pop = Popover::new("Overlays")
        .title(Some(Icon::Overlays), "Overlays")
        .switch(&mut overlays, SHOW_OVERLAYS)
        .switch_tip(keyed(Toggle::ShowOverlays, OVERLAYS_TIP))
        .unfolded_arrow(OVERLAYS_ARROW_TIP)
        .join_unfolded();
    let mut overlay_rows = 0;
    if shown(names::GRID) {
        let (unfolded, sq, own, asked) = (&unfolded_grid, &squares, &own_menu, &held_asked);
        let grid_tip = keyed(Toggle::Grid, GRID_TIP);
        overlays_pop = overlays_pop
            .check(
                PopCheck::new(&mut grid, names::GRID)
                    .tip(keyed(Toggle::Grid, "Show the tile grid")),
            )
            .folded_only()
            .custom(move |ui| subdivide_row(ui, sq, grid_was))
            .folded_only()
            .unfolded_only_joined(names::GRID, move |ui, at| {
                grid_toggle(ui, at, unfolded, sq, own, asked, &grid_tip);
            });
        overlay_rows += 1;
    }
    let icon_rows = [
        (Toggle::Minimap, crate::icons::MINIMAP, &mut minimap, MINIMAP_TIP),
        (Toggle::AlignmentGuides, crate::icons::ALIGN_GUIDES, &mut align_guides, GUIDES_TIP),
        (Toggle::Traps, crate::icons::TRAPS, &mut traps, TRAPS_TIP),
    ];
    for (toggle, icon, value, (tip, icon_tip)) in icon_rows {
        let name = toggle.name();
        if shown(&name) {
            let row = PopCheck::new(value, name.into_owned()).unfolded_icon(icon);
            let row = row.tip(keyed(toggle, tip));
            overlays_pop = overlays_pop.check(row.unfolded_tip(keyed(toggle, icon_tip)));
            overlay_rows += 1;
        }
    }
    if shown(names::SOUND_RANGES) {
        let (tip, icon_tip) = RANGES_TIP;
        let row = PopCheck::new(&mut sound_ranges, names::SOUND_RANGES)
            .unfolded_icon(crate::icons::SOUND_RANGES)
            .tip(keyed(Toggle::SoundRanges, tip))
            .unfolded_tip(keyed(Toggle::SoundRanges, icon_tip));
        overlays_pop = overlays_pop.separator().folded_only().check(row);
        overlay_rows += 1;
    }
    // (While the switch is off, the item stays whatever its rows hidden:
    // it is the one way to turn the overlays back on.)
    if overlay_rows > 0 || !overlays_were {
        let tips = ("Overlays", "the grid, minimap, guides, traps, and sound ranges");
        h = h.right(pop_item(form, Icon::Overlays, overlays_pop, tips));
    } else {
        drop(overlays_pop);
    }
    // (Walkmesh, a button of its own again (the owner's request BR91), as
    // Lighting is: its switch shows the walkmeshes chosen last or hides
    // them, its arrow (its button where it does not unfold) the two to
    // choose from. Drawn whatever the Overlays switch.)
    let walks_on_was = ground_walk || object_walk;
    let mut walks_on = walks_on_was;
    if shown(names::WALKMESH) {
        let ground = PopCheck::new(&mut ground_walk, "Ground Walkmesh")
            .tip(keyed(Toggle::GroundWalkmesh, GROUND_TIP));
        let objects = PopCheck::new(&mut object_walk, "Object Walkmeshes")
            .tip(keyed(Toggle::ObjectWalkmeshes, OBJECTS_TIP));
        let walk_pop = Popover::new(names::WALKMESH)
            .title(Some(crate::icons::WALKMESH), names::WALKMESH)
            .rows_follow_switch(false)
            .switch(&mut walks_on, SHOW_WALKMESH)
            .switch_tip(WALKMESH_TIP)
            .unfolded_arrow(WALKMESH_ARROW_TIP)
            .check(ground)
            .folded_only()
            .check(objects)
            .folded_only();
        let tips = ("Walkmesh", "where creatures can walk, and where objects keep them out");
        h = h.right(pop_item(form, crate::icons::WALKMESH, walk_pop, tips));
    }
    let mut audio = Popover::new("Audio").title(Some(Icon::Speaker), "Audio");
    let mut audio_rows = 0;
    let audio_list = [
        (Toggle::PlayPlacedSounds, "Placed Sounds", crate::icons::SOUNDS, &mut placed, PLACED_TIP),
        (
            Toggle::PlayAmbientSound,
            "Ambient Sound",
            crate::icons::AMBIENT,
            &mut ambient,
            AMBIENT_TIP,
        ),
        (Toggle::PlayAmbientMusic, "Ambient Music", crate::icons::MUSIC, &mut music, MUSIC_TIP),
    ];
    for (toggle, words, icon, value, (tip, icon_tip)) in audio_list {
        let name = toggle.name();
        if shown(&name) {
            let row = PopCheck::new(value, words).name(name.into_owned()).icon(icon);
            let row = row.tip(keyed(toggle, tip)).unfolded_tip(keyed(toggle, icon_tip));
            audio = audio.check(row);
            audio_rows += 1;
        }
    }
    if audio_rows > 0 {
        let tips = ("Audio", "play placed sounds, ambient sound, and music");
        h = h.right(pop_item(form, Icon::Speaker, audio, tips));
    } else {
        drop(audio);
    }
    if shown(names::AREA_PROPERTIES) {
        h = h.right(Item::separator());
        let item = Item::button(crate::icons::AREA_PROPERTIES, names::AREA_PROPERTIES);
        let what = "the area's name, size, scripts, and settings";
        h = h.right(match compact {
            true => item.icon_only().tip(format!("Area Properties: {what}")),
            false => item.words_icon(false).tip(capitalized(what)),
        });
    }
    if let Some((count, tip)) = &warning {
        let words = count.to_string();
        let width = metrics::ICON + LEAD_GAP + text_width(ui, &words) + 2.0 * LEAD_GAP;
        let (count, tip) = (*count, tip.as_str());
        let item = Item::custom(WARNINGS, width.ceil(), move |ui| warning_mark(ui, &words, tip))
            .more(200.0, move |ui| {
                let t = mg_uikit::tokens(ui.ctx());
                let what = match count {
                    1 => "1 warning".to_string(),
                    n => format!("{n} warnings"),
                };
                let r = ui.colored_label(t.warn, what).on_hover_text(tip);
                r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, WARNINGS));
            });
        h = h.right(item);
    }
    if shown(names::TO_SCRATCH) {
        let scratch_tip = crate::transfer::scratch_tip(
            app.settings.scratch_dir.as_deref(),
            "the area and the blueprints, scripts and conversations it uses",
        );
        let item = Item::button(crate::icons::TO_SCRATCH, names::TO_SCRATCH).tip(scratch_tip);
        h = h.right(item.in_more());
    }
    // Several objects chosen: they can be kept as a group to place again
    // (the palette's Prefabs has them).
    if let Some(prefab) = &prefab {
        let item = Item::button(crate::icons::PREFABS, prefab.as_str())
            .tip("Keep the selected objects as a group, to place again in any module");
        h = h.right(item.in_more());
    }
    let out = h.show(ui);

    // Its right-click menu (TB-3): the menu of the control under the
    // pointer, as it was at the click (the menu stays while the pointer
    // moves); the wide row's Grid has its own.
    let latched = out.response.id.with("area-header-right-clicked");
    if out.secondary_clicked {
        let at = ui.input(|i| i.pointer.interact_pos());
        let name: Option<String> = at.and_then(|p| out.item_at(p)).map(str::to_string);
        ui.data_mut(|d| d.insert_temp(latched, name));
    }
    // (By the context menu's key, the menu of the control with the
    // keyboard, under it.)
    let keyed = out.menu_key_item(ui.ctx()).map(|(name, at)| {
        ui.data_mut(|d| d.insert_temp(latched, Some(name)));
        at
    });
    let mut asked = held_asked.get();
    if !own_menu.get() {
        let name: Option<String> = ui.data(|d| d.get_temp(latched)).flatten();
        let control = name.as_deref().and_then(header_menu::control_of);
        let any_hidden = !app.settings.hidden_area_tools.is_empty();
        let (snap, turn) = (&snap, &turn);
        let chosen = out.context_menu_keyed(keyed, |ui| {
            header_menu::control_menu(ui, control, any_hidden, |ui| {
                // (The settings of the snaps: on or off, and the step.)
                match control.map(|c| c.name) {
                    Some(names::SNAP_TO_GRID) => snap_menu(ui, snap, &GRIDS, grid_text),
                    Some(names::SNAP_TO_ANGLE) => snap_menu(ui, turn, &ANGLES, angle_text),
                    _ => {}
                }
            })
        });
        asked = asked.or(chosen.flatten());
    }
    if let Some(ask) = asked {
        header_menu::apply(ask, &mut app.settings.hidden_area_tools, &mut app.actions);
    }

    // What was asked, written back.
    if out.clicked("All") || all_or_none.get() == Some(true) {
        (show, show_start) = ([true; 9], true);
    }
    if out.clicked("None") || all_or_none.get() == Some(false) {
        (show, show_start) = ([false; 9], false);
    }
    view.show = show;
    view.show_start = show_start;
    if (view.show, view.show_start) != was_show {
        share_shown(app, view);
    }
    // Hidden objects cannot stay selected.
    view.selection.retain(|(k, _)| show[k.index()]);
    view.night = if compact { moon } else { night.get() };
    if view.lit != lit {
        view.lit = lit;
        app.settings.unlit_areas = !lit;
    }
    let kinds = if kinds != kinds_were { kinds } else { unfolded_kinds.get() };
    (view.shadows, view.creature_shadows, view.light_shadows) =
        (kinds.sun, kinds.creatures, kinds.lights);
    // (Each kept setting written only where this view changed it: two
    // views open with different choices would otherwise write theirs in
    // turn every frame.)
    if view.shadows_before != shadows_before.get() {
        view.shadows_before = shadows_before.get();
        app.settings.shadows_before = view.shadows_before;
    }
    let s = &mut app.settings;
    if (kinds.sun, kinds.creatures, kinds.lights)
        != (!s.no_shadows, !s.no_creature_shadows, !s.no_light_shadows)
    {
        (s.no_shadows, s.no_creature_shadows, s.no_light_shadows) =
            (!kinds.sun, !kinds.creatures, !kinds.lights);
    }
    s.shadow_quality = quality.get();
    if view.fog != fog {
        view.fog = fog;
        app.settings.area_fog = fog;
    }
    app.settings.player_light = player_light;
    if view.fade != fade.get() {
        view.fade = fade.get();
        app.settings.fade_geometry = view.fade as u8;
    }
    let s = &mut app.settings;
    s.still_objects = !animated;
    s.no_grass = !grass;
    s.tile_border = tile_border;
    s.no_sky = !sky;
    if shaders != shaders_were {
        app.set_game_shaders(shaders);
    }
    if view.hide_overlays == overlays {
        view.hide_overlays = !overlays;
        app.settings.hide_overlays = !overlays;
    }
    let grid = if grid != grid_was { grid } else { unfolded_grid.get() };
    if view.grid != grid {
        view.grid = grid;
        app.settings.no_area_grid = !grid;
    }
    if view.grid_squares != squares.get() {
        view.grid_squares = squares.get();
        app.settings.grid_squares = (view.grid_squares > 1).then_some(view.grid_squares);
    }
    if view.minimap != minimap {
        view.minimap = minimap;
        app.settings.area_minimap = minimap;
    }
    if view.align_guides != align_guides {
        view.align_guides = align_guides;
        app.settings.no_alignment_guides = !align_guides;
    }
    if view.traps != traps {
        view.traps = traps;
        app.settings.area_traps = traps;
    }
    // (The switch's click: whichever are shown hidden, kept to show again,
    // or those chosen last shown.)
    (view.walkmesh, view.object_walkmesh) = match (walks_on != walks_on_was, walks_on_was) {
        (true, true) => {
            walk_choice.set([ground_walk, object_walk]);
            (false, false)
        }
        (true, false) => {
            let [ground, objects] = walk_choice.get();
            (ground, objects)
        }
        (false, _) => (ground_walk, object_walk),
    };
    let walks = (view.walkmesh, view.object_walkmesh);
    if walks != walks_were {
        (app.settings.area_ground_walkmesh, app.settings.area_object_walkmesh) = walks;
    }
    // (Whatever the checks left on is what the toggle brings back; its own
    // click, hiding all, kept what was shown.)
    if walks != walks_were && walks != (false, false) {
        walk_choice.set([walks.0, walks.1]);
    }
    if walk_choice.get() != walk_choice_was {
        app.settings.walkmesh_choice = Some(walk_choice.get());
    }
    if view.sound_ranges != sound_ranges {
        view.sound_ranges = sound_ranges;
        app.settings.sound_ranges = sound_ranges;
    }
    let s = &mut app.settings;
    s.no_placed_sounds = !placed;
    s.ambient_sound = ambient;
    s.ambient_music = music;
    ((s.snapping.grid, s.snapping.grid_on), (s.snapping.angle, s.snapping.angle_on)) =
        (snap.get(), turn.get());
    s.turn_together = together;
    s.place_onto_objects = onto;
    s.stick_to_ground = stick;
    if painting {
        app.settings.paint = paint.get();
    }
    if tiling {
        tiles_asked(app, view, &out, ui, tile_properties);
    }
    if out.clicked(COPY_MEASURE)
        && let Some(text) = view.ruler.and_then(|r| r.text())
    {
        ui.ctx().copy_text(text);
    }
    if out.clicked(CLEAR_MEASURE) {
        view.ruler = None;
    }
    if eraser != erasing
        && let Some(tileset) = view.terrain.as_ref().map(|t| t.tileset)
    {
        crate::terrain_mode::take_tool(app, view, tileset, mg_area::terrain::Brush::Eraser, false);
    }
    if out.clicked(names::AREA_PROPERTIES) {
        app.actions.push(Action::OpenTab(crate::Tab::AreaProperties(view.area)));
    }
    if out.clicked(names::TO_SCRATCH) {
        app.actions.push(Action::ExportFiles {
            keys: vec![ResKey::new(view.area, ResType::ARE)],
            dependencies: true,
            scratch: true,
        });
    }
    if let Some(prefab) = &prefab
        && out.clicked(prefab)
    {
        app.prefab_save = copy_selection(app, view).map(|clip| (String::new(), clip));
    }
}

/// `words` with its first letter a capital.
fn capitalized(words: &str) -> String {
    let mut c = words.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// A snap's settings in its right-click menu's Edit group: whether it
/// snaps (`value.1`), and its step among `steps` (`value.0`), each shown
/// by `text`.
fn snap_menu(ui: &mut Ui, value: &Cell<(u16, bool)>, steps: &[u16], text: fn(u16) -> String) {
    let (mut v, mut on) = value.get();
    mg_uikit::menu_check(ui, &mut on, "Snap");
    ui.add_enabled_ui(on, |ui| {
        for &step in steps {
            mg_uikit::menu_radio_choice(ui, &mut v, step, text(step));
        }
    });
    value.set((v, on));
}

/// Select Tiles' commands' names in the header's left group (the
/// AreaTiles board), on the tiles selected.
pub(crate) const REFINE: &str = "Refine Tile";
pub(crate) const PREVIOUS: &str = "Previous Tile Appearance";
pub(crate) const NEXT: &str = "Next Tile Appearance";
pub(crate) const APPEARANCE: &str = "Appearance";
pub(crate) const ROTATE: &str = "Rotate Tile";
pub(crate) const TILE_CLIPBOARD: &str = "Tile Clipboard";
pub(crate) const CUT: &str = "Cut Tiles";
pub(crate) const COPY: &str = "Copy Tiles";
pub(crate) const PASTE: &str = "Paste Tiles";
pub(crate) const DELETE: &str = "Delete Tiles";
pub(crate) const TILE_PROPERTIES: &str = "Tile Properties";

/// Select Tiles' commands' tips, with their keys as bound (the AreaTiles
/// board's words).
struct TilesTips {
    refine: String,
    previous: String,
    next: String,
    rotate: String,
    cut: String,
    copy: String,
    paste: String,
    delete: String,
}

/// Rotate Tile's keys in its tip: `turn` (a quarter counterclockwise)
/// and `clockwise`, each where it is bound.
fn rotate_keys(turn: String, clockwise: String) -> String {
    match (turn, clockwise) {
        (k, c) if c.is_empty() => k,
        (k, c) if k.is_empty() => format!("{c} clockwise"),
        (k, c) => format!("{k}, or {c} clockwise"),
    }
}

/// Delete Tiles' keys in its tip: Delete, and the Eraser's `eraser` where
/// it is bound.
fn delete_keys(eraser: String) -> String {
    match eraser.is_empty() {
        true => "Delete".to_string(),
        false => format!("Delete, or Eraser ({eraser})"),
    }
}

/// The tips of Select Tiles' commands, each with its keys as Options ›
/// Keyboard has them.
fn tiles_tips(app: &Moonglow, ctx: &egui::Context) -> TilesTips {
    use crate::keys::Cmd;
    let key = |cmd: Cmd| app.keymap.label(cmd, ctx);
    let with = |words: &str, keys: String| match keys.is_empty() {
        true => words.to_string(),
        false => format!("{words} ({keys})"),
    };
    let rotate = rotate_keys(key(Cmd::RotateTile), key(Cmd::RotateTileClockwise));
    // (egui's own Copy, Cut and Paste, which Options › Keyboard doesn't
    // bind.)
    let ctrl = if ctx.os() == egui::os::OperatingSystem::Mac { "Cmd" } else { "Ctrl" };
    let edit = |key: char| format!("{ctrl}+{key}");
    TilesTips {
        refine: with("Refine Tile: the next tile that fits here", key(Cmd::RefineTile)),
        previous: with(
            "Previous Tile Appearance: a step back through them",
            key(Cmd::PreviousTileAppearance),
        ),
        next: with("Next Tile Appearance: another tile of this kind", key(Cmd::NextTileAppearance)),
        rotate: with("Rotate Tile: a quarter turn where it still fits", rotate),
        cut: with("Cut Tiles", edit('X')),
        copy: with("Copy Tiles", edit('C')),
        paste: with("Paste Tiles: click to place the copies", edit('V')),
        delete: with(
            "Delete Tiles: remove crossers, and a group or a feature whole",
            delete_keys(key(Cmd::Eraser)),
        ),
    }
}

/// Select Tiles' commands in the header's left group, in place of the
/// Select tool's options (the AreaTiles board): Refine Tile, the joined ‹
/// Appearance ›, Rotate, a line, Cut, Copy and Paste joined, Delete and
/// the Tile Properties toggle. What acts on the tiles selected is grayed
/// with none (`has`); Paste where no tiles of the area's tileset are
/// copied (`paste`).
fn tiles_items<'a>(
    h: EditorHeader<'a>,
    has: bool,
    paste: bool,
    tips: &'a TilesTips,
    tile_properties: &'a mut bool,
) -> EditorHeader<'a> {
    let none = "Select tiles first";
    let tip = |t: &str| if has { t.to_string() } else { format!("{t}. {none}.") };
    let refine = Item::button(crate::icons::REFINE, REFINE).icon_only().enabled(has);
    let appearance = Item::joined(
        APPEARANCE,
        vec![
            Joined::button(crate::icons::PREVIOUS_APPEARANCE, PREVIOUS).tip(tip(&tips.previous)),
            Joined::words(APPEARANCE),
            Joined::button(crate::icons::NEXT_APPEARANCE, NEXT).tip(tip(&tips.next)),
        ],
    )
    .enabled(has);
    let rotate = Item::button(Icon::Rotate, ROTATE)
        .shown_words("Rotate")
        .enabled(has)
        .tip(tip(&tips.rotate));
    let clipboard = Item::joined(
        TILE_CLIPBOARD,
        vec![
            Joined::button(Icon::Cut, CUT).enabled(has).tip(tip(&tips.cut)),
            Joined::button(Icon::Copy, COPY).enabled(has).tip(tip(&tips.copy)),
            Joined::button(Icon::Paste, PASTE).enabled(paste).tip(match paste {
                true => tips.paste.clone(),
                false => format!("{}. Copy tiles of this tileset first.", tips.paste),
            }),
        ],
    );
    let delete = Item::button(Icon::Delete, DELETE).icon_only().enabled(has).tip(tip(&tips.delete));
    let props = Item::toggle(None, TILE_PROPERTIES, tile_properties)
        .tip("Tile Properties of the tiles selected, in the Right Dock");
    h.left(refine.tip(tip(&tips.refine)))
        .left(appearance)
        .left(rotate)
        .left(Item::separator())
        .left(clipboard)
        .left(delete)
        .left(props)
}

/// What Select Tiles' commands in the header asked, done on the tiles
/// selected in `view`; the Tile Properties toggle's state kept
/// (`Settings::hide_tile_properties`), the panel shown as it is turned on.
fn tiles_asked(
    app: &mut Moonglow,
    view: &mut AreaView,
    out: &mg_uikit::header::HeaderOutput<()>,
    ui: &Ui,
    tile_properties: bool,
) {
    use crate::terrain_mode::{OnSelection, act_on_selection};
    use crate::tile_select::TileStep;
    let shift = ui.input(|i| i.modifiers.shift);
    if out.clicked(REFINE) {
        act_on_selection(app, view, OnSelection::Refine { target: app.palette.tile_choice });
    }
    if out.clicked(PREVIOUS) {
        act_on_selection(app, view, OnSelection::Step(TileStep::Appearance { back: true }));
    }
    if out.clicked(NEXT) {
        act_on_selection(app, view, OnSelection::Step(TileStep::Appearance { back: false }));
    }
    if out.clicked(ROTATE) {
        act_on_selection(app, view, OnSelection::Step(TileStep::Rotate { back: shift }));
    }
    if (out.clicked(CUT) || out.clicked(COPY)) && !view.tile_selection.is_empty() {
        app.tile_clip = crate::tile_select::copy_tiles(app, view);
        if app.tile_clip.is_some() {
            crate::widgets::mark_clipboard(ui.ctx(), "tiles");
        }
        if out.clicked(CUT) {
            crate::tile_select::delete(app, view);
        }
    }
    if out.clicked(PASTE) && app.tile_clip.is_some() {
        view.tile_pasting = true;
    }
    if out.clicked(DELETE) && !view.tile_selection.is_empty() {
        crate::tile_select::delete(app, view);
    }
    if tile_properties == app.settings.hide_tile_properties {
        app.settings.hide_tile_properties = !tile_properties;
        if tile_properties {
            app.actions.push(Action::ShowPanel(crate::Panel::TileProperties));
        }
    }
}

pub(crate) const START_TIP: &str =
    "Show Start Location: its marker is a blue ring with a red arrow";
const ALL_TIP: &str = "Show every kind of placed object";
const NONE_TIP: &str = "Hide every kind of placed object";
const SHADOWS_TIP: &str = "Shadows: show the game's shadows, or hide them all";
const SHADOWS_ARROW_TIP: &str = "Which shadows, and their quality";
const PLACED_TIP: (&str, &str) =
    ("Play the area's placed sound objects", "Play Placed Sounds: the area's placed sound objects");
const AMBIENT_TIP: (&str, &str) =
    ("Play the area's ambient sound", "Play Ambient Sound: the area's ambient sound");
const MUSIC_TIP: (&str, &str) =
    ("Play the area's ambient music", "Play Ambient Music: the area's ambient music");
const SUN_TIP: &str =
    "The sun's by day and the moon's at night, cast by tiles and static placeables";
const CREATURES_TIP: &str =
    "Creatures, doors and dynamic placeables cast shadows too, as at the game's best detail";
const LIGHTS_TIP: &str = "Without sun or moon, creatures, doors and dynamic placeables cast shadows from the nearest lights";
/// (Grayed out without Creature shadows, its check kept: the lights'
/// shadows are the creatures', as in the game.)
const LIGHTS_OFF_TIP: &str = "Check Creature Shadows first: creatures cast these";
const PLAYER_LIGHT_TIP: &str =
    "Light the start location as the game lights the player in a dim area";
// (Each pair: the popover row's tip beside its words, and the tip of its
// icon alone on the wide row, which names it first: the style guide.)
const ANIMATIONS_TIP: (&str, &str) = (
    "Play placed objects' animations, in every area view. Off, they hold still.",
    "Animations: play placed objects' animations in every area view. Off, they hold still.",
);
const GRASS_TIP: (&str, &str) = (
    "Draw the tileset's and the area's own grass, in every area view",
    "Grass: draw the tileset's and the area's own grass, in every area view",
);
const TILE_BORDER_TIP: (&str, &str) = (
    "Draw the tileset's edge tiles past the area's edge, as the game does",
    "Tile Border: draw the tileset's edge tiles past the area's edge",
);
const SKY_TIP: (&str, &str) = (
    "Draw the area's skybox around the view, as the game does",
    "Sky: draw the area's skybox around the view, as the game does",
);
const NO_SKY_TIP: (&str, &str) = (
    "This area has no skybox, so Sky changes nothing here",
    "Sky: this area has no skybox, so Sky changes nothing here",
);
const SHADERS_TIP: (&str, &str) = (
    "Draw with the game's own shaders. Off, with Moonglow's own (every 3D view).",
    "Shaders: draw with the game's own shaders. Off, with Moonglow's own.",
);
const MINIMAP_TIP: (&str, &str) = (
    "Show the area's map in a corner: click or drag on it to look there",
    "Minimap: the area's map in a corner. Click it to look there.",
);
const GROUND_TIP: &str = "Show the ground's walkmesh, walkable faces in green";
const OBJECTS_TIP: &str =
    "Show where placeables and doors keep creatures out: placeables orange, doors blue";
const TRAPS_TIP: (&str, &str) = (
    "Outline trapped doors and placeables in red, as the game shows a found trap",
    "Traps: outline trapped doors and placeables in red",
);
const GUIDES_TIP: (&str, &str) = (
    "Show where a placeable or door you move lines up with others",
    "Alignment Guides: show where a moved object lines up",
);
const RANGES_TIP: (&str, &str) = (
    "Show each placed sound's circles: full volume inside, silent outside",
    "Sound Ranges: show each placed sound's circles",
);
/// The wide row's arrows and the Overlays switch's icon (the proposal's
/// section 5.2).
const LIGHTING_ARROW_TIP: &str = "More lighting: Player's Light and Fade Geometry";
const OVERLAYS_ARROW_TIP: &str = "Overlay settings: the grid's squares";
const OVERLAYS_TIP: &str = "Overlays: show or hide every overlay at once";
const GRID_TIP: &str = "Grid: show the tile grid. Hold or right-click to subdivide it.";
const WALKMESH_TIP: &str = "Walkmesh: show the walkmeshes chosen last, or hide them";
const WALKMESH_ARROW_TIP: &str = "Which walkmeshes: the ground's and the objects'";

/// A popover's item: its icon and chevron in the compact header, its
/// words in the full one, and its rows unfolded into the row where it has
/// room in the wide layout.
/// Its tip names it first where its icon stands alone (`tips`: its name,
/// and what it holds).
fn pop_item<'a>(form: PopForm, icon: Icon, pop: Popover<'a>, tips: (&str, &str)) -> Item<'a> {
    let (name, what) = tips;
    let item = Item::popover(Some(icon), pop);
    match form {
        PopForm::Compact => item.icon_only().tip(format!("{name}: {what}")),
        PopForm::Words => item.tip(capitalized(what)),
        PopForm::Unfolds => item.unfolds().tip(capitalized(what)),
    }
}

/// How the header's popovers stand: icons (compact), their words, or
/// unfolded into the row where it has room (the wide layout, a window
/// from 2560: section 5.3; the Main board's row at 1600 keeps them as
/// buttons whatever room it has).
#[derive(Clone, Copy)]
enum PopForm {
    Compact,
    Words,
    Unfolds,
}

/// The arrow after the Show toggles (the Main board's "Show all or
/// none"): a menu of All and None (those not hidden), whichever is
/// chosen set in `pick`.
fn all_or_none_arrow(
    ui: &mut Ui,
    all: bool,
    none: bool,
    pick: &Cell<Option<bool>>,
    tips: &(String, String),
) {
    let t = mg_uikit::tokens(ui.ctx());
    let size = vec2(ARROW_WIDTH, metrics::CONTROL_HEIGHT);
    let (rect, r) = ui.allocate_exact_size(size, egui::Sense::click());
    let enabled = ui.is_enabled();
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, ALL_OR_NONE));
    let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&r));
    let fill = if r.hovered() || open { t.raised_hover } else { t.raised };
    let corners = egui::CornerRadius { nw: 0, sw: 0, ne: metrics::RADIUS, se: metrics::RADIUS };
    ui.painter().rect_filled(rect, corners, fill);
    mg_uikit::controls::paint_chevron(ui.painter(), rect.center(), 1.0, t.text_2);
    let r = r.on_hover_text("Show All or Show None");
    egui::Popup::menu(&r).style(mg_uikit::menu_style).show_menu(|ui| {
        all_or_none_rows(ui, all, none, pick, tips);
    });
}

/// All and None as rows (the arrow's menu; in More).
fn all_or_none_rows(
    ui: &mut Ui,
    all: bool,
    none: bool,
    pick: &Cell<Option<bool>>,
    tips: &(String, String),
) {
    if all && ui.button(names::SHOW_ALL).on_hover_text(&tips.0).clicked() {
        pick.set(Some(true));
    }
    if none && ui.button(names::SHOW_NONE).on_hover_text(&tips.1).clicked() {
        pick.set(Some(false));
    }
}

/// What could not be read for the view (Part 2, decision 8): the count
/// of problems and missing models, and a tip saying what they are.
fn warnings(view: &AreaView) -> Option<(usize, String)> {
    let m = view.model.as_ref()?;
    let missing = view.scene.as_ref().map(|s| s.missing.as_slice()).unwrap_or_default();
    let count = m.problems.len() + missing.len();
    if count == 0 {
        return None;
    }
    let mut tip = Vec::new();
    if !m.problems.is_empty() {
        tip.push(format!("What could not be read in the area:\n{}", m.problems.join("\n")));
    }
    if !missing.is_empty() {
        tip.push(format!("Models not found:\n{}", missing.join("\n")));
    }
    Some((count, tip.join("\n\n")))
}

/// The warning on the row: its icon and count in `warn`, `tip` saying
/// what was read.
fn warning_mark(ui: &mut Ui, words: &str, tip: &str) {
    let t = mg_uikit::tokens(ui.ctx());
    let width = ui.available_width();
    let (rect, r) =
        ui.allocate_exact_size(vec2(width, metrics::CONTROL_HEIGHT), egui::Sense::hover());
    let y = rect.center().y;
    let square = egui::Rect::from_min_size(
        egui::pos2(rect.left() + LEAD_GAP, y - metrics::ICON / 2.0),
        egui::Vec2::splat(metrics::ICON),
    );
    Icon::Warning.paint(ui.painter(), square, t.warn);
    let font = FontId::proportional(metrics::BODY_SIZE);
    let at = egui::pos2(square.right() + LEAD_GAP, y);
    ui.painter().text(at, egui::Align2::LEFT_CENTER, words, font, t.warn);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, WARNINGS));
    r.on_hover_text(tip);
}

/// The Lighting popover's Quality row (the kit sheet's Lighting cell):
/// Fast | High at the row's right, as in Options › Area.
fn quality_row(ui: &mut Ui, quality: &Cell<crate::settings::ShadowQuality>) {
    use crate::settings::ShadowQuality::{Fast, High};
    ui.label("Quality");
    let choices = [
        (Fast, "Fast", "A shadow map: cheap in every area, its edges stepped up close"),
        (
            High,
            "High",
            "Stencil shadow volumes, as sharp as the game's. Slower in the largest areas.",
        ),
    ];
    let width: f32 = (choices.iter())
        .map(|(_, w, _)| text_width(ui, w) + 2.0 * metrics::CONTROL_PADDING_X)
        .sum::<f32>()
        + 1.0;
    ui.add_space((ui.available_width() - width).max(0.0));
    let mut v = quality.get();
    mg_uikit::segmented(ui, "Quality", &mut v, &choices);
    quality.set(v);
}

/// The Shadows popover (the wide row's split button, BR91): the title,
/// its switch (on while any kind of shadow is drawn), and the kinds and
/// their quality, which its arrow hangs.
fn shadows_popover<'a>(
    on: &'a mut bool,
    kinds: &'a mut Shadows,
    quality: &'a Cell<crate::settings::ShadowQuality>,
    tip: &str,
) -> Popover<'a> {
    let creatures_on = kinds.creatures;
    let Shadows { sun, creatures, lights } = kinds;
    // (Grayed out without Creature Shadows, its tick kept: the lights'
    // shadows are the creatures', as in the game.)
    let lights = PopCheck::new(lights, "Light Shadows")
        .sub()
        .enabled(creatures_on)
        .tip(if creatures_on { LIGHTS_TIP } else { LIGHTS_OFF_TIP });
    Popover::new(names::SHADOWS)
        .title(Some(crate::icons::SHADOWS), names::SHADOWS)
        .rows_follow_switch(false)
        .switch(on, SHOW_SHADOWS)
        .switch_words(names::SHADOWS)
        .switch_tip(tip)
        .unfolded_arrow(SHADOWS_ARROW_TIP)
        .check(PopCheck::new(sun, "Sun and Moon Shadows").tip(SUN_TIP))
        .folded_only()
        .check(PopCheck::new(creatures, "Creature Shadows").tip(CREATURES_TIP))
        .folded_only()
        .check(lights)
        .folded_only()
        .custom(move |ui| quality_row(ui, quality))
        .folded_only()
}

/// The unfolded row's Shadows (WideArea): a split button as Lighting's.
/// A click on the switch turns every kind off, or on again as they were
/// (all at first); the arrow hangs the kinds and their quality.
fn shadows_split(
    ui: &mut Ui,
    kinds: &Cell<Shadows>,
    before: &Cell<Option<[bool; 3]>>,
    quality: &Cell<crate::settings::ShadowQuality>,
    tip: &str,
) {
    let mut k = kinds.get();
    let was = k.any();
    let mut on = was;
    shadows_popover(&mut on, &mut k, quality, tip).show_unfolded(ui);
    if on != was {
        k = kinds.get().toggled(before);
    }
    kinds.set(k);
}

/// Overlays › Subdivide's tooltip.
const SUBDIVIDE_TIP: &str = "Divide each tile of the grid into smaller squares";
const SUBDIVIDE_OFF_TIP: &str = "Check Grid first: Subdivide divides its tiles";

/// A Subdivide choice's words: the side of its squares.
fn squares_text(squares: u8) -> String {
    format!("{} m", super::grid_square_side(squares))
}

/// The Overlays popover's Subdivide row: the grid's squares (disabled
/// while the grid is off, the choice kept).
fn subdivide_row(ui: &mut Ui, squares: &Cell<u8>, grid: bool) {
    ui.label("Subdivide");
    let texts: Vec<String> = super::GRID_SQUARES.iter().map(|n| squares_text(*n)).collect();
    let width = combo_width(ui, &texts);
    ui.add_space((ui.available_width() - width).max(0.0));
    let mut v = squares.get();
    ui.add_enabled_ui(grid, |ui| {
        crate::widgets::dropdown("grid-subdivide")
            .name("Subdivide grid")
            .selected_text(squares_text(v))
            .width(width)
            .show(ui, &mut v, &super::GRID_SQUARES, |n| squares_text(*n))
            .on_hover_text(SUBDIVIDE_TIP)
            .on_disabled_hover_text(SUBDIVIDE_OFF_TIP);
    });
    squares.set(v);
}

/// The unfolded row's Grid toggle (WideArea): a click shows or hides the
/// grid; held, or right-clicked, the grid and its squares to choose from.
fn grid_toggle(
    ui: &mut Ui,
    at: JoinedAt,
    grid: &Cell<bool>,
    squares: &Cell<u8>,
    own_menu: &Cell<bool>,
    asked: &Cell<Option<Ask>>,
    tip: &str,
) {
    let mut on = grid.get();
    let button =
        KitButton::new(Some(crate::icons::GRID), names::GRID).toggle(on).icon_only(true).tip(tip);
    let r = ui.add(at.on(button));
    // (Its menu by the context menu's key too, with the keyboard on it.)
    let keyed = r.has_focus() && ui.input_mut(mg_uikit::take_menu_key);
    own_menu.set(own_menu.get() || r.secondary_clicked() || keyed);
    let (clicked, menu) = held_menu(ui, &r);
    if clicked {
        on = !on;
    }
    let mut v = squares.get();
    let width = r.rect.width();
    let at = keyed.then(|| r.rect.left_bottom());
    mg_uikit::keyed_menu(menu, &r, r.secondary_clicked(), at, |ui| {
        ui.set_min_width(width);
        let chosen = header_menu::control_menu(ui, names::find(names::GRID), false, |ui| {
            mg_uikit::menu_check(ui, &mut on, names::GRID).on_hover_text("Show the tile grid");
            mg_uikit::menu_separator(ui);
            mg_uikit::menu_heading(ui, "Subdivide");
            ui.add_enabled_ui(on, |ui| {
                for n in super::GRID_SQUARES {
                    mg_uikit::menu_radio_choice(ui, &mut v, n, squares_text(n))
                        .on_hover_text(SUBDIVIDE_TIP)
                        .on_disabled_hover_text(SUBDIVIDE_OFF_TIP);
                }
            });
        });
        if chosen.is_some() {
            asked.set(chosen);
        }
    });
    grid.set(on);
    squares.set(v);
}

/// The walkmeshes the Walkmesh toggle shows until another choice is made:
/// the ground's alone.
const GROUND_ALONE: [bool; 2] = [true, false];

#[cfg(test)]
mod tests {
    use super::*;

    /// Snap's steps that reach every line of each Subdivide's grid: those
    /// that divide its square's side, worked out by hand.
    #[test]
    fn snap_grids_that_reach_every_drawn_line() {
        assert_eq!(GRIDS, [25, 50, 100, 200, 250, 500], "2 m among them");
        assert_eq!(grids_on_lines(1), GRIDS.to_vec(), "10 m: every one");
        assert_eq!(grids_on_lines(2), [25, 50, 100, 250, 500], "5 m");
        assert_eq!(grids_on_lines(4), [25, 50, 250], "2.5 m");
        assert_eq!(grids_on_lines(5), [25, 50, 100, 200], "2 m");
        assert_eq!(grids_on_lines(10), [25, 50, 100], "1 m");
        // (Each step lands on a line every so many steps: the side over it.)
        for n in super::super::GRID_SQUARES {
            let side = super::super::grid_square_side(n);
            for g in grids_on_lines(n) {
                let steps = side / (f32::from(g) / 100.0);
                assert_eq!(steps, steps.round(), "{g} cm on {side} m squares");
            }
        }
        assert_eq!(
            snap_grid_tip(4),
            "Choose the grid that objects snap to: 0.25 m, 0.5 m, and 2.5 m reach every line \
             of the 2.5 m grid"
        );
        assert_eq!(snap_grid_tip(1), "Choose the grid that objects snap to", "as before");
        assert_eq!(GRIDS.map(grid_text)[3], "2 m");
        assert_eq!(
            super::super::GRID_SQUARES.map(squares_text),
            ["10 m", "5 m", "2.5 m", "2 m", "1 m"]
        );
    }

    /// Rotate Tile's tip says which key turns clockwise (not both), and
    /// Delete's names the Eraser only where a key is bound to it.
    #[test]
    fn tile_tips_name_each_key_for_what_it_does() {
        let s = |t: &str| t.to_string();
        assert_eq!(rotate_keys(s("R"), s("Shift+R")), "R, or Shift+R clockwise");
        assert_eq!(rotate_keys(s("R"), s("")), "R");
        assert_eq!(rotate_keys(s(""), s("Shift+R")), "Shift+R clockwise");
        assert_eq!(delete_keys(s("E")), "Delete, or Eraser (E)");
        assert_eq!(delete_keys(s("")), "Delete", "no empty parentheses when Eraser is unbound");
    }
}
