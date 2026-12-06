//! The area editor's header (M4's U3; the proposal's sections 5.2, 5.3,
//! 8.1 and 9.1; the Main, Narrow and WideArea boards): one row on the
//! kit's [`EditorHeader`], named "Area header".
//!
//! The left group is what you do: the ten Show toggles as a joined group
//! of icons with All and None on the menu beside it (under an editor 990
//! wide, one Show popover whose button carries the count, "Show 5 of
//! 10"), Snap and Turn (their value text gone under 550), Together and
//! Onto Objects (into More under 490). While Paint is the tool in hand
//! (the shelf's, `tools`), Paint's options take the group instead
//! (`paint_mode::header_items`: the mode, Radius, Density, the Brush
//! popover with Snap and Turn), the Show popover in More. The right group
//! is how the view looks: Day | Night (one moon toggle under 990), the
//! Lighting, Overlays and Audio popovers (icons under 990; unfolded into
//! the row where it has room, section 5.3), Area Properties (its icon
//! under 990) and the warning for what could not be read. More holds To
//! Scratch and Save as Prefab…. A right click on the row is the menu of
//! which controls to show (`Settings::hidden_area_tools`, by the names it
//! has always kept; Select Tiles and Paint are the shelf's, Reorient
//! Camera and Go to Start Location the compass's).
//!
//! It yields by the editor's width (`mg_uikit::shell::Yields`), as every
//! editor's header does (Options' old "Editors' toolbar buttons" is
//! retired: M4's U23).

use std::cell::Cell;

use egui::{FontId, Ui, vec2};
use mg_area::ObjectKind;
use mg_core::ResType;
use mg_resman::ResKey;
use mg_uikit::header::{EditorHeader, Item, Joined};
use mg_uikit::popover::{JoinedAt, PopAction, PopCheck, Popover};
use mg_uikit::{Icon, KitButton, metrics};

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
pub(crate) const USE_LIGHTING: &str = "Use the area's lighting";
/// The Overlays popover's master switch.
pub(crate) const SHOW_OVERLAYS: &str = "Show overlays";
/// The warning of what could not be read.
pub(crate) const WARNINGS: &str = "Warnings";
/// Together and Onto Objects, one joined group.
pub(crate) const PLACING: &str = "Placing";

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
/// screen reader find Snap and Turn by it.
fn name_combo(ui: &Ui, response: &egui::Response, name: &str) {
    ui.ctx().accesskit_node_builder(response.id, |node| node.set_label(name));
}

/// The Snap grid's choices (centimeters), by what they show.
const GRIDS: [u16; 6] = [25, 50, 100, 200, 250, 500];
/// The Turn angle's choices (degrees), with Other.
const ANGLES: [u16; 4] = [5, 15, 45, 90];

fn grid_text(cm: u16) -> String {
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

fn angle_text(degrees: u16) -> String {
    format!("{degrees}°")
}

/// A snap's on and off button, `icon`, named `name` for tests and a
/// screen reader, which also hears whether it is on.
fn snap_toggle(ui: &mut Ui, on: &mut bool, icon: Icon, name: &str, tip: &str) {
    let r = mg_uikit::icons::icon_toggle(ui, on, icon, tip);
    ui.ctx().accesskit_node_builder(r.id, |node| node.set_label(name));
}

/// The Snap button and its combo box (`value`: the grid and whether it
/// snaps, `text` whether the box shows the grid).
fn snap_combo(ui: &mut Ui, value: &Cell<(u16, bool)>, width: f32, text: bool, squares: u8) {
    let (mut v, mut on) = value.get();
    let shown = if text { grid_text(v) } else { String::new() };
    combo_row(ui);
    let tip = "Snap moved and placed objects to the grid";
    snap_toggle(ui, &mut on, crate::icons::SNAP, "Snap", tip);
    let r = crate::widgets::dropdown("snap-grid")
        .selected_text(shown)
        .width(width)
        .show(ui, &mut v, &GRIDS, |g| grid_text(*g))
        .on_hover_text(snap_grid_tip(squares));
    name_combo(ui, &r, "Snap grid");
    value.set((v, on));
}

/// The Turn button and its combo box, with any other angle in whole
/// degrees.
fn turn_combo(ui: &mut Ui, value: &Cell<(u16, bool)>, width: f32, text: bool) {
    let (mut v, mut on) = value.get();
    let shown = if text { angle_text(v) } else { String::new() };
    combo_row(ui);
    let tip = "Snap turned objects to the angle";
    snap_toggle(ui, &mut on, crate::icons::TURN, "Turn", tip);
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
    name_combo(ui, &r, "Turn angle");
    value.set((v, on));
}

/// The Fade Geometry combo box.
fn fade_combo(ui: &mut Ui, value: &Cell<Fade>, width: f32) {
    let mut v = value.get();
    combo_row(ui);
    lead_icon(ui, crate::icons::FADE, "Fade Geometry");
    let tip =
        "Fade geometry: hide the roofs and upper walls the game fades, to see what is under them";
    let r = crate::widgets::dropdown("fade-geometry")
        .selected_text(v.name())
        .width(width)
        .show(ui, &mut v, &Fade::ALL, |f| f.name())
        .on_hover_text(tip);
    name_combo(ui, &r, "Fade Geometry");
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

/// Draws the area's header over its view and does what was asked of it.
pub(super) fn header(app: &mut Moonglow, ui: &mut Ui, view: &mut AreaView) {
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
    let editable = view.read_only.is_none();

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
    let unfolded_walks = Cell::new(walks_were);
    let walk_choice_was = app.settings.walkmesh_choice.unwrap_or(GROUND_ALONE);
    let walk_choice = Cell::new(walk_choice_was);
    // (A right click on the wide row's Shadows or Walkmesh opens its own
    // menu, not the header's.)
    let own_menu = Cell::new(false);
    let mut sound_ranges = view.sound_ranges;
    let mut placed = !app.settings.no_placed_sounds;
    let mut ambient = app.settings.ambient_sound;
    let mut music = app.settings.ambient_music;
    let snapping = app.settings.snapping;
    let snap = Cell::new((snapping.grid, snapping.grid_on));
    let turn = Cell::new((snapping.angle, snapping.angle_on));
    let mut together = app.settings.turn_together;
    let mut onto = app.settings.place_onto_objects;
    // (Paint's options take the left group while it is the tool in hand:
    // the AreaPaint board.)
    let painting = app.paint && editable;
    let paint = Cell::new(app.settings.paint);
    // (And Select Tiles' commands while it is the tool in hand: the
    // AreaTiles board.)
    let tiling = view.tile_mode && editable && !painting;
    let mut tile_properties = !app.settings.hide_tile_properties;
    let tile_tips = tiling.then(|| tiles_tips(app, ui.ctx()));
    let selected = view.selection.len();
    let prefab = (selected > 1).then(|| format!("Save {selected} as Prefab…"));
    let warning = warnings(view);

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

    let mut h = EditorHeader::new(AREA_HEADER);

    // The left group: what is shown, and how objects are placed.
    static KIND_NAMES: std::sync::OnceLock<[String; 9]> = std::sync::OnceLock::new();
    let kind_names =
        KIND_NAMES.get_or_init(|| ObjectKind::ALL.map(|k| crate::icons::area_tool_kind(k.label())));
    let mut show_in_more = None;
    if compact || painting || tiling {
        let count = show.iter().filter(|s| **s).count() + usize::from(show_start);
        let mut pop = Popover::new(SHOW).title(Some(Icon::Eye), "Show");
        let mut any = false;
        for ((on, kind), name) in show.iter_mut().zip(ObjectKind::ALL).zip(kind_names.iter()) {
            if shown(name) {
                let row = PopCheck::new(on, kind.label()).name(name.as_str());
                pop = pop.check(row.icon(crate::icons::object(kind)));
                any = true;
            }
        }
        if shown("Start") {
            let row = PopCheck::new(&mut show_start, "Start").name("Show Start");
            pop = pop.check(row.icon(crate::icons::START).tip(START_TIP));
            any = true;
        }
        let (all, none) = (shown("All"), shown("None"));
        if all || none {
            pop = pop.separator();
        }
        if all {
            pop = pop.action(PopAction::new("All").icon(crate::icons::SHOW_ALL).tip("Show All"));
        }
        if none {
            let none = PopAction::new("None").icon(crate::icons::SHOW_NONE).tip("Show None");
            pop = pop.action(none);
        }
        if any || all || none {
            let tip =
                format!("Show: which kinds of placed objects the view draws, {count} of 10 shown");
            let item = Item::popover(Some(Icon::Eye), pop).words_icon(true);
            let item = item.count(format!("{count} of 10")).tip(tip);
            // (While Paint is on, in More after its options: the
            // Outliner's eyes are the board's, but for Start, All and
            // None, kept here.)
            match painting || tiling {
                true => show_in_more = Some(item.in_more()),
                false => h = h.left(item),
            }
        }
    } else {
        let mut parts = Vec::new();
        for ((on, kind), name) in show.iter_mut().zip(ObjectKind::ALL).zip(kind_names.iter()) {
            if shown(name) {
                parts.push(Joined::toggle(crate::icons::object(kind), name.as_str(), on));
            }
        }
        if shown("Start") {
            parts.push(
                Joined::toggle(crate::icons::START, "Show Start", &mut show_start).tip(START_TIP),
            );
        }
        if !parts.is_empty() {
            h = h.left(Item::joined(SHOW, parts));
        }
        let (all, none) = (shown("All"), shown("None"));
        if all || none {
            let pick = &all_or_none;
            let item = Item::custom(ALL_OR_NONE, ARROW_WIDTH, move |ui| {
                all_or_none_arrow(ui, all, none, pick);
            })
            .more(120.0, move |ui| all_or_none_rows(ui, all, none, pick));
            h = h.left(item);
        }
    }
    if painting {
        let (snap, turn) = (&snap, &turn);
        let (show_snap, show_turn) = (shown("Snap"), shown("Turn"));
        let placing = move |ui: &mut Ui| {
            if show_snap {
                snap_combo(ui, snap, snap_width, true, squares_now);
                ui.add_space(LEAD_GAP);
            }
            if show_turn {
                turn_combo(ui, turn, turn_width, true);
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
    h = show_in_more.into_iter().fold(h, EditorHeader::left);
    h = h.left(Item::separator());
    if shown("Snap") && !painting && !tiling {
        let value = &snap;
        let full = lead + snap_width;
        let mut item = Item::custom("Snap", full, move |ui| {
            snap_combo(ui, value, snap_width, true, squares_now)
        })
        .compact(lead + compact_combo, move |ui| {
            snap_combo(ui, value, compact_combo, false, squares_now)
        })
        .more(full, move |ui| {
            ui.horizontal(|ui| snap_combo(ui, value, snap_width, true, squares_now));
        });
        if !yields.value_text {
            // (Under 550 the value text goes whatever the room: its compact
            // form at its full width's step and the next.)
            item = Item::custom("Snap", lead + compact_combo, move |ui| {
                snap_combo(ui, value, compact_combo, false, squares_now)
            })
            .more(full, move |ui| {
                ui.horizontal(|ui| snap_combo(ui, value, snap_width, true, squares_now));
            });
        }
        h = h.left(item);
    }
    if shown("Turn") && !painting && !tiling {
        let value = &turn;
        let full = lead + turn_width;
        let mut item =
            Item::custom("Turn", full, move |ui| turn_combo(ui, value, turn_width, true))
                .compact(lead + compact_combo, move |ui| {
                    turn_combo(ui, value, compact_combo, false)
                })
                .more(full, move |ui| {
                    ui.horizontal(|ui| turn_combo(ui, value, turn_width, true));
                });
        if !yields.value_text {
            item = Item::custom("Turn", lead + compact_combo, move |ui| {
                turn_combo(ui, value, compact_combo, false)
            })
            .more(full, move |ui| {
                ui.horizontal(|ui| turn_combo(ui, value, turn_width, true));
            });
        }
        h = h.left(item);
    }
    // (One joined group, as the boards draw them.)
    let mut placing = Vec::new();
    if shown("Together") {
        let tip = "Together: turn several selected objects about their middle as one. Off, each \
                   turns in place.";
        placing.push(Joined::toggle(crate::icons::TOGETHER, "Together", &mut together).tip(tip));
    }
    if shown("Onto Objects") {
        let tip =
            "Onto objects: place onto the placeable or door under the pointer, not the ground";
        let part = Joined::toggle(crate::icons::ONTO_OBJECTS, "Onto Objects", &mut onto);
        placing.push(part.tip(tip));
    }
    if !placing.is_empty() && !painting && !tiling {
        let item = Item::joined(PLACING, placing);
        h = h.left(if yields.into_more { item.in_more() } else { item });
    }

    // The right group: how the view looks.
    if shown("Night") {
        if compact {
            let item = Item::toggle(Some(crate::icons::NIGHT), "Night", &mut moon)
                .icon_only()
                .tip("Night: show the area at night (off: by day)");
            h = h.right(item);
        } else {
            let value = &night;
            let seg = move |ui: &mut Ui| {
                let mut v = value.get();
                let choices = [(false, "Day", day_night[0].1), (true, "Night", day_night[1].1)];
                mg_uikit::segmented(ui, "Time of day", &mut v, &choices);
                value.set(v);
            };
            let item = Item::custom("Night", day_night_width, seg).more(day_night_width, seg);
            h = h.right(item);
        }
    }
    // (On the wide row, an arrow joined to its switch hangs what the row
    // does not show: the kinds of shadows and their quality, Player's
    // light and Fade Geometry; the owner's ruling 1A and 2A.)
    let mut lighting = Popover::new("Lighting")
        .title(Some(crate::icons::LIGHTING), "Lighting")
        .rows_follow_switch(false)
        .unfolded_arrow(LIGHTING_ARROW_TIP);
    let mut lighting_rows = 0;
    if shown("Lighting") {
        lighting = lighting.switch(&mut lit, USE_LIGHTING).switch_words("Lighting");
        lighting_rows += 1;
    }
    if shown("Shadows") {
        let creatures_on = kinds.creatures;
        let shadow_button =
            KitButton::new(Some(crate::icons::SHADOWS), "Shadows").toggle(true).opens(false);
        let shadow_width = shadow_button.width(ui);
        let (unfolded, before, q, own) = (&unfolded_kinds, &shadows_before, &quality, &own_menu);
        lighting = lighting
            .heading("Shadows")
            .folded_only()
            .check(PopCheck::new(&mut kinds.sun, "Sun and moon shadows").tip(SUN_TIP))
            .folded_only()
            .check(PopCheck::new(&mut kinds.creatures, "Creature shadows").tip(CREATURES_TIP))
            .folded_only()
            .check(
                PopCheck::new(&mut kinds.lights, "Light shadows")
                    .sub()
                    .enabled(creatures_on)
                    .tip(if creatures_on { LIGHTS_TIP } else { LIGHTS_OFF_TIP }),
            )
            .folded_only()
            .custom(move |ui| quality_row(ui, q))
            .folded_only()
            .unfolded_only("Shadows", shadow_width, move |ui| {
                shadows_toggle(ui, unfolded, before, q, own);
            });
        lighting_rows += 1;
    }
    if shown("Fog") {
        lighting = lighting
            .separator()
            .folded_only()
            .check(PopCheck::new(&mut fog, "Fog").icon(crate::icons::FOG).unfolded_words(true));
        lighting_rows += 1;
    }
    if shown("Player's Light") {
        let row = PopCheck::new(&mut player_light, "Player's light")
            .icon(crate::icons::PLAYER_LIGHT)
            .tip(PLAYER_LIGHT_TIP);
        lighting = lighting.check(row).folded_only();
        lighting_rows += 1;
    }
    if shown("Fade Geometry") {
        let value = &fade;
        lighting = lighting
            .custom(move |ui| {
                ui.label("Fade geometry");
                fade_combo(ui, value, fade_width);
            })
            .folded_only();
        lighting_rows += 1;
    }
    let scene = [
        ("Animations", "Animations", crate::icons::ANIMATIONS, &mut animated, ANIMATIONS_TIP),
        ("Grass", "Grass", crate::icons::GRASS, &mut grass, GRASS_TIP),
        (
            "Tile Border",
            "Tile border",
            crate::icons::TILE_BORDER,
            &mut tile_border,
            TILE_BORDER_TIP,
        ),
        ("Sky", "Sky", crate::icons::SKY, &mut sky, sky_tip),
        ("Shaders", "Shaders", crate::icons::SHADERS, &mut shaders, SHADERS_TIP),
    ];
    let mut first = true;
    for (name, words, icon, value, tip) in scene {
        if !shown(name) {
            continue;
        }
        if first {
            lighting = lighting.separator().folded_only();
            first = false;
        }
        let row = PopCheck::new(value, words).icon(icon).tip(tip.0).unfolded_tip(tip.1);
        lighting = lighting.check(row);
        lighting_rows += 1;
    }
    if lighting_rows > 0 {
        let tip = "Lighting, shadows, fog, the player's light and how the scene is drawn";
        h = h.right(pop_item(form, Icon::Light, lighting, tip));
    } else {
        drop(lighting);
    }
    // (On the wide row, the switch and an arrow joined to it, then the six
    // overlays as one joined group of icons; the arrow hangs Subdivide and
    // the walkmeshes, which Grid's and Walkmesh's held menus also have:
    // the owner's ruling 3A, 4A and 5A.)
    let mut overlays_pop = Popover::new("Overlays")
        .title(Some(Icon::Overlays), "Overlays")
        .switch(&mut overlays, SHOW_OVERLAYS)
        .switch_tip(OVERLAYS_TIP)
        .unfolded_arrow(OVERLAYS_ARROW_TIP)
        .join_unfolded();
    let mut overlay_rows = 0;
    if shown("Grid") {
        let (unfolded, sq, own) = (&unfolded_grid, &squares, &own_menu);
        overlays_pop = overlays_pop
            .check(PopCheck::new(&mut grid, "Grid").tip("Display grid"))
            .folded_only()
            .custom(move |ui| subdivide_row(ui, sq, grid_was))
            .folded_only()
            .unfolded_only_joined("Grid", move |ui, at| grid_toggle(ui, at, unfolded, sq, own));
        overlay_rows += 1;
    }
    let icon_rows = [
        ("Minimap", "Minimap", crate::icons::MINIMAP, &mut minimap, MINIMAP_TIP),
        (
            "Alignment Guides",
            "Alignment guides",
            crate::icons::ALIGN_GUIDES,
            &mut align_guides,
            GUIDES_TIP,
        ),
        ("Traps", "Traps", crate::icons::TRAPS, &mut traps, TRAPS_TIP),
    ];
    for (name, words, icon, value, (tip, icon_tip)) in icon_rows {
        if shown(name) {
            let row = PopCheck::new(value, words).unfolded_icon(icon).tip(tip);
            overlays_pop = overlays_pop.check(row.unfolded_tip(icon_tip));
            overlay_rows += 1;
        }
    }
    if shown("Walkmesh…") {
        let (unfolded, own, choice) = (&unfolded_walks, &own_menu, &walk_choice);
        overlays_pop = overlays_pop
            .separator()
            .folded_only()
            .check(PopCheck::new(&mut ground_walk, "Ground walkmesh").tip(GROUND_TIP))
            .folded_only()
            .check(PopCheck::new(&mut object_walk, "Object walkmeshes").tip(OBJECTS_TIP))
            .folded_only()
            .unfolded_only_joined("Walkmesh", move |ui, at| {
                walkmesh_toggle(ui, at, unfolded, choice, own);
            });
        overlay_rows += 1;
    }
    if shown("Sound Ranges") {
        let (tip, icon_tip) = RANGES_TIP;
        let row = PopCheck::new(&mut sound_ranges, "Sound ranges")
            .unfolded_icon(crate::icons::SOUND_RANGES)
            .tip(tip)
            .unfolded_tip(icon_tip);
        overlays_pop = overlays_pop.separator().folded_only().check(row);
        overlay_rows += 1;
    }
    // (While the switch is off, the item stays whatever its rows hidden:
    // it is the one way to turn the overlays back on.)
    if overlay_rows > 0 || !overlays_were {
        let tip = "Grid, minimap, alignment guides, walkmeshes and sound ranges";
        h = h.right(pop_item(form, Icon::Overlays, overlays_pop, tip));
    } else {
        drop(overlays_pop);
    }
    let mut audio = Popover::new("Audio").title(Some(Icon::Speaker), "Audio");
    let mut audio_rows = 0;
    if shown("Sounds") {
        let row = PopCheck::new(&mut placed, "Sounds").name("Play Sounds");
        let row = row.icon(crate::icons::SOUNDS).tip("Play placed sound objects in area");
        audio = audio.check(row.unfolded_tip("Sounds: play the area's placed sound objects"));
        audio_rows += 1;
    }
    if shown("Ambient") {
        let row = PopCheck::new(&mut ambient, "Ambient").icon(crate::icons::AMBIENT);
        let row = row.tip("Play ambient sound in area");
        audio = audio.check(row.unfolded_tip("Ambient: play the area's ambient sound"));
        audio_rows += 1;
    }
    if shown("Music") {
        let row = PopCheck::new(&mut music, "Music").icon(crate::icons::MUSIC);
        let row = row.tip("Play ambient music in area");
        audio = audio.check(row.unfolded_tip("Music: play the area's ambient music"));
        audio_rows += 1;
    }
    if audio_rows > 0 {
        h = h.right(pop_item(form, Icon::Speaker, audio, "Placed sounds, ambient sound and music"));
    } else {
        drop(audio);
    }
    if shown("Area Properties") {
        h = h.right(Item::separator());
        let item =
            Item::button(crate::icons::AREA_PROPERTIES, "Area Properties").tip("Area properties");
        h = h.right(if compact { item.icon_only() } else { item.words_icon(false) });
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
    if shown("To Scratch") {
        let scratch_tip = crate::transfer::scratch_tip(
            app.settings.scratch_dir.as_deref(),
            "the area and the blueprints, scripts and conversations it uses",
        );
        let item = Item::button(crate::icons::TO_SCRATCH, "To Scratch").tip(scratch_tip);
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

    // Its right-click menu: which of its controls it shows.
    if !own_menu.get() {
        out.context_menu(|ui| {
            egui::ScrollArea::vertical().max_height(480.0).show(ui, |ui| {
                super::toolbar_menu(ui, &mut app.settings.hidden_area_tools, false);
            });
        });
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
    (view.walkmesh, view.object_walkmesh) = if (ground_walk, object_walk) != walks_were {
        (ground_walk, object_walk)
    } else {
        unfolded_walks.get()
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
    if painting {
        app.settings.paint = paint.get();
    }
    if tiling {
        tiles_asked(app, view, &out, ui, tile_properties);
    }
    if out.clicked("Area Properties") {
        app.actions.push(Action::OpenTab(crate::Tab::AreaProperties(view.area)));
    }
    if out.clicked("To Scratch") {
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
        refine: with(
            "Refine Tile: the first tile the next that fits there, the others of its kind made \
             that tile too",
            key(Cmd::RefineTile),
        ),
        previous: with(
            "Previous Tile Appearance: a step back through them",
            key(Cmd::PreviousTileAppearance),
        ),
        next: with(
            "Next Tile Appearance: another tile of the same kind here, turned as this one where \
             it fits",
            key(Cmd::NextTileAppearance),
        ),
        rotate: with(
            "Rotate Tile: a quarter turn counterclockwise, where the tile still fits its \
             neighbors",
            rotate,
        ),
        cut: with("Cut tiles", edit('X')),
        copy: with("Copy tiles", edit('C')),
        paste: with("Paste tiles: click to place the copies", edit('V')),
        delete: with(
            "Delete: remove crossers, and a group or a feature whole",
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

pub(crate) const START_TIP: &str = "Show the start location's marker, a blue ring with a red arrow";
const SUN_TIP: &str =
    "The sun's by day and the moon's at night, cast by tiles and static placeables";
const CREATURES_TIP: &str =
    "Creatures, doors and dynamic placeables cast shadows too, as at the game's best detail";
const LIGHTS_TIP: &str = "Without sun or moon, creatures, doors and dynamic placeables cast shadows from the nearest lights";
/// (Grayed out without Creature shadows, its check kept: the lights'
/// shadows are the creatures', as in the game.)
const LIGHTS_OFF_TIP: &str = "Check Creature shadows first: creatures cast these";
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
    "Tile border: draw the tileset's edge tiles past the area's edge",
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
const GROUND_TIP: &str = "The ground's walkmesh, walkable faces green (Aurora's Render AABB Nodes)";
const OBJECTS_TIP: &str =
    "Where placeables and doors keep creatures out: placeables orange, doors blue";
const TRAPS_TIP: (&str, &str) = (
    "Outline trapped doors and placeables in red, as the game shows a found trap",
    "Traps: outline trapped doors and placeables in red",
);
const GUIDES_TIP: (&str, &str) = (
    "Show where a placeable or door you move lines up with others",
    "Alignment guides: show where a moved object lines up",
);
const RANGES_TIP: (&str, &str) = (
    "Show each placed sound's circles: full volume inside, silent outside",
    "Sound ranges: show each placed sound's circles",
);
/// The wide row's arrows and the Overlays switch's icon (the proposal's
/// section 5.2).
const LIGHTING_ARROW_TIP: &str = "More lighting: the player's light, fade geometry, and shadows";
const OVERLAYS_ARROW_TIP: &str = "Overlay settings: grid squares and which walkmeshes";
const OVERLAYS_TIP: &str = "Overlays: show or hide every overlay at once";
const GRID_TIP: &str = "Grid: show the tile grid. Hold or right-click to subdivide it.";
const WALKMESH_TIP: &str =
    "Walkmesh: show the walkmeshes chosen last. Hold or right-click to choose.";

/// A popover's item: its icon and chevron in the compact header, its
/// words in the full one, and its rows unfolded into the row where it has
/// room in the wide layout.
fn pop_item<'a>(form: PopForm, icon: Icon, pop: Popover<'a>, tip: &str) -> Item<'a> {
    let item = Item::popover(Some(icon), pop).tip(tip);
    match form {
        PopForm::Compact => item.icon_only(),
        PopForm::Words => item,
        PopForm::Unfolds => item.unfolds(),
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
fn all_or_none_arrow(ui: &mut Ui, all: bool, none: bool, pick: &Cell<Option<bool>>) {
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
    let r = r.on_hover_text("Show all or none");
    egui::Popup::menu(&r).style(mg_uikit::menu_style).show(|ui| {
        all_or_none_rows(ui, all, none, pick);
    });
}

/// All and None as rows (the arrow's menu; in More).
fn all_or_none_rows(ui: &mut Ui, all: bool, none: bool, pick: &Cell<Option<bool>>) {
    if all && ui.button("All").on_hover_text("Show All").clicked() {
        pick.set(Some(true));
    }
    if none && ui.button("None").on_hover_text("Show None").clicked() {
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

/// The unfolded row's Shadows toggle (WideArea): on while any kind of
/// shadow is drawn; a click turns them all off, or on again as they were
/// (all at first); held or right-clicked, the kinds to choose from and
/// their quality.
fn shadows_toggle(
    ui: &mut Ui,
    kinds: &Cell<Shadows>,
    before: &Cell<Option<[bool; 3]>>,
    quality: &Cell<crate::settings::ShadowQuality>,
    own_menu: &Cell<bool>,
) {
    let mut k = kinds.get();
    // (Light Shadows alone draw none: `View::light_shadows_cast`.)
    let lights = mg_area::View::light_shadows_cast(k.creatures, k.lights);
    let on = k.sun || k.creatures || lights;
    let button = KitButton::new(Some(crate::icons::SHADOWS), "Shadows")
        .toggle(on)
        .opens(false)
        .tip("Show the game's shadows. Hold or right-click to choose which, and their quality.");
    let r = ui.add(button);
    own_menu.set(own_menu.get() || r.secondary_clicked());
    let (clicked, menu) = held_menu(ui, &r);
    if clicked {
        let was = [k.sun, k.creatures, k.lights];
        let again = before.take().unwrap_or([true; 3]);
        if on {
            before.set(Some(was));
        }
        [k.sun, k.creatures, k.lights] = if on { [false; 3] } else { again };
    }
    let width = r.rect.width();
    menu.style(mg_uikit::menu_style).show(|ui| {
        ui.set_min_width(width);
        mg_uikit::menu_check(ui, &mut k.sun, "Sun and moon shadows").on_hover_text(SUN_TIP);
        mg_uikit::menu_check(ui, &mut k.creatures, "Creature shadows").on_hover_text(CREATURES_TIP);
        // (Grayed out without Creature Shadows, its tick kept: the lights'
        // shadows are the creatures', as in the game.)
        let creatures = k.creatures;
        ui.add_enabled_ui(creatures, |ui| {
            mg_uikit::menu_check(ui, &mut k.lights, "Light shadows")
                .on_hover_text(LIGHTS_TIP)
                .on_disabled_hover_text(LIGHTS_OFF_TIP);
        });
        mg_uikit::menu_separator(ui);
        // (A form's row: 10 px in, as a heading.)
        mg_uikit::menu_form(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Quality");
                let mut q = quality.get();
                crate::options::shadow_quality_choice(ui, &mut q);
                quality.set(q);
            })
        });
    });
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
) {
    let mut on = grid.get();
    let button =
        KitButton::new(Some(crate::icons::GRID), "Grid").toggle(on).icon_only(true).tip(GRID_TIP);
    let r = ui.add(at.on(button));
    own_menu.set(own_menu.get() || r.secondary_clicked());
    let (clicked, menu) = held_menu(ui, &r);
    if clicked {
        on = !on;
    }
    let mut v = squares.get();
    let width = r.rect.width();
    menu.style(mg_uikit::menu_style).show(|ui| {
        ui.set_min_width(width);
        mg_uikit::menu_check(ui, &mut on, "Grid").on_hover_text("Display grid");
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
    grid.set(on);
    squares.set(v);
}

/// The walkmeshes the Walkmesh toggle shows until another choice is made:
/// the ground's alone.
const GROUND_ALONE: [bool; 2] = [true, false];

/// The unfolded row's Walkmesh toggle (WideArea): a click hides whichever
/// walkmeshes are shown, or shows those chosen last (the ground's at
/// first); held, or right-clicked, the two to choose from, the ground's
/// and the objects'.
fn walkmesh_toggle(
    ui: &mut Ui,
    at: JoinedAt,
    walks: &Cell<(bool, bool)>,
    choice: &Cell<[bool; 2]>,
    own_menu: &Cell<bool>,
) {
    let (mut ground, mut objects) = walks.get();
    let on = ground || objects;
    let button = KitButton::new(Some(crate::icons::WALKMESH), "Walkmesh")
        .toggle(on)
        .icon_only(true)
        .tip(WALKMESH_TIP);
    let r = ui.add(at.on(button));
    own_menu.set(own_menu.get() || r.secondary_clicked());
    let (clicked, menu) = held_menu(ui, &r);
    if clicked {
        if on {
            choice.set([ground, objects]);
            (ground, objects) = (false, false);
        } else {
            let [g, o] = choice.get();
            (ground, objects) = (g, o);
        }
    }
    let width = r.rect.width();
    menu.style(mg_uikit::menu_style).show(|ui| {
        ui.set_min_width(width);
        mg_uikit::menu_check(ui, &mut ground, "Ground walkmesh").on_hover_text(GROUND_TIP);
        mg_uikit::menu_check(ui, &mut objects, "Object walkmeshes").on_hover_text(OBJECTS_TIP);
    });
    walks.set((ground, objects));
}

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
