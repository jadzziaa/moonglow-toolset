//! The area editor's header (M4's U3; the Main, Narrow and WideArea
//! boards): every control reachable at every width, the yields at the
//! editor widths the proposal names (section 5.2), the wide row's words
//! (section 5.3), the Overlays switch, and Escape closing a popover alone.

use crate::common::*;
use mg_uikit::header::{self, Place};

/// The header's record: where each item went.
fn places(h: &Harness<'_, Moonglow>) -> Vec<(String, Place)> {
    header::places(&h.ctx, AREA_HEADER)
}

fn place(h: &Harness<'_, Moonglow>, name: &str) -> Option<Place> {
    places(h).iter().find(|(n, _)| n == name).map(|(_, p)| *p)
}

/// The header row's width (the editor's, `Yields`' E).
fn row_width(h: &Harness<'_, Moonglow>) -> f32 {
    header::records(&h.ctx, AREA_HEADER)[0].row.width()
}

/// The window narrowed or widened until the header's row is `width`
/// wide (the docks fold and narrow by the window's width: a few tries).
fn row_at(h: &mut Harness<'_, Moonglow>, width: f32) {
    for _ in 0..8 {
        settle(h);
        let off = width - row_width(h);
        if off.abs() < 0.01 {
            return;
        }
        let window = h.ctx.content_rect();
        h.set_size(egui::vec2(window.width() + off, window.height()));
    }
    panic!("the header's row never {width} wide: {}", row_width(h));
}

/// Check direct targets and the owner of each displaced group. Its
/// contents are exercised via area_tool, including when merged into More.
fn held_names(h: &Harness<'_, Moonglow>) -> Vec<String> {
    let mut names = vec![
        "Show",
        "Day and Night",
        "Lighting",
        "Shadows",
        "Scene",
        "Overlays",
        "Walkmesh",
        "Audio",
        "Area Properties",
        "To Scratch",
        "Customize Header…",
    ];
    if h.state().paint {
        names.extend(["How the brush paints", "Brush"]);
        for name in ["Radius", "Density"] {
            if place(h, name).is_some() {
                names.push(name);
            }
        }
    } else if h.state().area_views.values().any(|v| v.tile_mode) {
        if place(h, "Tiles").is_some() {
            names.extend_from_slice(&TILES_COMMANDS[..4]);
            names.push("Tiles");
        } else {
            names.extend(TILES_COMMANDS);
        }
    } else {
        names.extend(["Snap to Grid", "Snap to Angle"]);
        if place(h, "Together").is_some() {
            names.extend(PLACING_THREE);
        } else {
            names.push("Placing");
        }
    }
    names.into_iter().map(String::from).collect()
}

/// The Placing group's three toggles.
const PLACING_THREE: [&str; 3] = ["Together", "Onto Objects", "Stick to Ground"];

/// The controls inside the popovers, menus and held menus: each found by
/// [`area_tool`] (which opens what holds it) at the widths it is tried at.
const IN_POPOVERS: [&str; 29] = [
    "Show Creatures",
    "Show Start Location",
    "Show All",
    "Show None",
    "Use Area Lighting",
    "Sun and Moon Shadows",
    "Creature Shadows",
    "Light Shadows",
    "High",
    "Fog",
    "Player's Light",
    "Fade Geometry",
    "Animations",
    "Grass",
    "Tile Border",
    "Sky",
    "Shaders",
    "Show Overlays",
    "Grid",
    "Subdivide grid",
    "Minimap",
    "Alignment Guides",
    "Invisible Objects",
    "Traps",
    "Ground Walkmesh",
    "Object Walkmeshes",
    "Sound Ranges",
    "Play Placed Sounds",
    "Play Ambient Music",
];

/// Every control that was on the area's toolbar is the header's, on its
/// row, as an icon or in More (`header_holds`: drawn inside the row,
/// clear of More, or inside More's popover, scrolled to) at every window
/// width from 420 to 1600 and every 40 to 3000 (an unfolded popover's
/// parts each, Shadows, the arrows, Walkmesh and every row, inside the
/// row and clear of each other), and at 420 with the Left Dock unfolded
/// beside it, in both modes (the area is docked in both); and the
/// controls of its popovers are found in what holds them (a popover, More,
/// a held menu, or the wide row's arrows) at every one of these widths,
/// and at 2560 with an object selected (the Right Dock in two columns).
const HEADER_BREAKPOINTS: &[usize] = &[
    420, 489, 490, 549, 550, 660, 795, 796, 961, 962, 989, 990, 1160, 1294, 1295, 1499, 1500, 1600,
    1850, 2200, 2560, 2600, 3000,
];

#[test]
fn the_area_header_holds_every_control_from_420_to_1600() {
    for mode in MODES {
        let Some((mut h, area)) = area_ui_harness(&mode.dir("header-holds")) else { return };
        h.state_mut().settings.open_editors = mode.settings().open_editors;
        // (And on to 3000, where Lighting, Overlays and Audio
        // unfold into the row and fold back: their parts each checked.)
        for &width in HEADER_BREAKPOINTS {
            h.set_size(egui::vec2(width as f32, 800.0));
            settle(&mut h);
            let names = held_names(&h);
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            header_holds(&mut h, AREA_HEADER, &names);
            for name in IN_POPOVERS {
                area_tool(&mut h, name);
                close_area_popover(&mut h);
            }
        }
        // (At 2560 with an object selected: the row narrowed by the Right
        // Dock's two columns, whole.)
        let selection = vec![(mg_area::ObjectKind::Waypoint, 0)];
        h.state_mut().area_views.get_mut(&area).unwrap().selection = selection;
        h.set_size(egui::vec2(2560.0, 800.0));
        settle(&mut h);
        let names = held_names(&h);
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        header_holds(&mut h, AREA_HEADER, &names);
        for name in IN_POPOVERS {
            area_tool(&mut h, name);
            close_area_popover(&mut h);
        }
        h.state_mut().area_views.get_mut(&area).unwrap().selection.clear();
        // (Narrower still: at the window's least, the Left Dock unfolded by
        // hand beside the editor, everything but the end in More.)
        h.set_size(egui::vec2(420.0, 800.0));
        unfold_left_dock(&mut h);
        settle(&mut h);
        let names = held_names(&h);
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        header_holds(&mut h, AREA_HEADER, &names);
    }
}

/// Paint's options in the header's left group (the AreaPaint board),
/// each mode's (Scatter: the mode, Radius, Density, Brush; Row and Fill:
/// the mode and Brush; Erase: Radius too) on the row, as an icon or in
/// More at every window width from 420 to 1600 (and 989, 990) and every
/// 40 to 3000, in both
/// modes; the Show popover on the row (Start, All and None kept); and the
/// Brush popover's controls, each mode's, found where they are at the
/// widest and the narrowest. No control of today's strip is lost.
#[test]
fn paint_s_options_are_held_at_every_width_in_each_mode() {
    use mg_ui::settings::PaintSettings;
    let modes: [(&str, PaintSettings, &[&str]); 4] = [
        (
            "Scatter",
            PaintSettings::default(),
            &[
                "Count all",
                "Spacing",
                "By size",
                "Flow",
                "Turn spread",
                "Scale",
                "Scale to",
                "Height",
                "Lock",
            ],
        ),
        ("Row", PaintSettings { row: true, ..Default::default() }, &["Gap", "Height", "Lock"]),
        ("Fill", PaintSettings { fill: true, ..Default::default() }, &["Gap", "Height", "Lock"]),
        (
            "Erase",
            PaintSettings { erase: true, ..Default::default() },
            &["Snap to Grid", "Snap to Angle"],
        ),
    ];
    for mode in MODES {
        let Some((mut h, _)) = area_ui_harness(&mode.dir("header-paint")) else { return };
        h.state_mut().settings.open_editors = mode.settings().open_editors;
        h.state_mut().paint = true;
        for (name, settings, rows) in &modes {
            h.state_mut().settings.paint = *settings;
            for &width in HEADER_BREAKPOINTS {
                h.set_size(egui::vec2(width as f32, 800.0));
                settle(&mut h);
                // (A segmented control come onto the row this frame has
                // its group's place said the frame after: egui's scope.)
                h.run_steps(1);
                let names = held_names(&h);
                let names: Vec<&str> = names.iter().map(String::as_str).collect();
                header_holds(&mut h, AREA_HEADER, &names);
                if [420, 1600, 3000].contains(&width) {
                    for row in rows.iter().chain(&["Show Start Location", "Show All", "Show None"])
                    {
                        area_tool(&mut h, row);
                        close_area_popover(&mut h);
                    }
                }
            }
            assert_eq!(h.state().settings.paint, *settings, "{mode:?} {name}: as it was");
        }
    }
}

/// Select Tiles' commands in the header's left group (the AreaTiles
/// board), by the names a screen reader and the tests find them by.
const TILES_COMMANDS: [&str; 9] = [
    "Refine Tile",
    "Previous Tile Appearance",
    "Next Tile Appearance",
    "Rotate Tile",
    "Cut Tiles",
    "Copy Tiles",
    "Paste Tiles",
    "Delete Tiles",
    "Tile Properties",
];

/// Select Tiles' commands in the header's left group (the AreaTiles
/// board) in place of the Select tool's options: each on the row, as an
/// icon or in More at every window width from 420 to 1600 (and 989, 990)
/// and every 40 to 3000, in both modes, with tiles selected and with
/// none (grayed then, but Tile Properties); the Show popover on the row
/// (Start, All and None kept). No control of today's tile menu, keys or
/// Tile Properties window is lost (the panel's: `tile_properties.rs`).
#[test]
fn select_tiles_commands_are_held_at_every_width() {
    for mode in MODES {
        let Some((mut h, area)) = area_ui_harness(&mode.dir("header-tiles")) else { return };
        h.state_mut().settings.open_editors = mode.settings().open_editors;
        area_click(&mut h, "Select Tiles");
        for selected in [vec![(1, 1), (2, 1)], Vec::new()] {
            h.state_mut().area_views.get_mut(&area).unwrap().tile_selection = selected.clone();
            for &width in HEADER_BREAKPOINTS {
                h.set_size(egui::vec2(width as f32, 800.0));
                settle(&mut h);
                h.run_steps(1);
                let names = held_names(&h);
                assert!(names.iter().any(|n| n == "Refine Tile"), "{mode:?}: the Tiles state");
                let names: Vec<&str> = names.iter().map(String::as_str).collect();
                header_holds(&mut h, AREA_HEADER, &names);
                if [420, 1600, 3000].contains(&width) {
                    for name in [
                        "Refine Tile",
                        "Delete Tiles",
                        "Show Start Location",
                        "Show All",
                        "Show None",
                    ] {
                        let node = area_tool(&mut h, name);
                        // (What acts on the tiles selected is grayed with
                        // none.)
                        let grayed = node.accesskit_node().is_disabled();
                        let acts = ["Refine Tile", "Delete Tiles"].contains(&name);
                        assert_eq!(grayed, acts && selected.is_empty(), "{mode:?} {width} {name}");
                        close_area_popover(&mut h);
                    }
                }
            }
            assert_eq!(h.state().area_views[&area].tile_selection, selected, "{mode:?}");
        }
    }
}

/// The same in the area's own floating window (its tab dragged out of the
/// editor area): the header yields by the window's width, every 40 from
/// 420 to 1600, in Scatter and Row, Paint's options and the Select tool's
/// each held.
#[test]
fn the_header_holds_its_controls_in_a_floating_area() {
    use mg_ui::settings::PaintSettings;
    let Some((mut h, area)) = area_ui_harness("header-floating") else { return };
    h.set_size(egui::vec2(1700.0, 900.0));
    settle(&mut h);
    let tab = mg_ui::Tab::Area(area);
    let mut moved = false;
    for paint in [
        None,
        Some(PaintSettings::default()),
        Some(PaintSettings { row: true, ..Default::default() }),
    ] {
        h.state_mut().paint = paint.is_some();
        if let Some(p) = paint {
            h.state_mut().settings.paint = p;
        }
        for &width in &[420, 489, 490, 549, 550, 760, 989, 990, 1294, 1295, 1600] {
            let size = egui::vec2(width as f32, 700.0);
            if moved {
                let dock = &mut h.state_mut().dock;
                let surface = dock.find_tab(&tab).expect("the area's tab").surface;
                dock.get_window_state_mut(surface).unwrap().set_size(size);
                h.run_steps(4);
            } else {
                own_window(&mut h, &tab, egui::pos2(20.0, 40.0), size);
                moved = true;
            }
            settle(&mut h);
            h.run_steps(1);
            let row = header::records(&h.ctx, AREA_HEADER)[0].row;
            assert!(row.width() < width as f32, "{width}: the window's header: {row:?}");
            let names = held_names(&h);
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            header_holds(&mut h, AREA_HEADER, &names);
        }
    }
}

/// Walk every width, then change tools on either side of each measured
/// transition. This catches a name shrinking to an icon as well as items
/// moving in and out of More.
#[test]
fn widening_keeps_both_snap_values_and_the_view_targets() {
    let Some((mut h, area)) = area_ui_harness("header-yields") else { return };
    h.state_mut().settings.snapping.grid = 25;
    h.state_mut().settings.snapping.angle = 180;
    let targets = |h: &Harness<'_, Moonglow>| {
        let row = h.get_by_label(AREA_HEADER);
        let right = row.rect().right();
        [
            "Show",
            "Day and Night",
            "Use Area Lighting",
            "Lighting",
            "Show Shadows",
            "Shadows",
            "Scene",
            "Show Overlays",
            "Overlays",
            "Grid",
            "Show Walkmesh",
            "Walkmesh",
            "Audio",
            "Area Properties",
            "More",
        ]
        .map(|name| row.query_by_label(name).map(|n| (right - n.rect().left(), n.rect().width())))
    };
    let mut checks =
        std::collections::BTreeSet::from([342, 442, 567, 767, 947, 992, 1312, 1470, 1872, 2300]);
    let mut last = None;
    for pane in 342..=2300 {
        row_at(&mut h, pane as f32);
        let row = h.get_by_label(AREA_HEADER);
        for (name, value) in [("Snap Grid", "0.25 m"), ("Snap Angle", "180°")] {
            let rect = row.get_by_label(name).rect();
            let words = crate::shell::drawn_texts(&h, rect);
            assert!(words.iter().any(|s| s.contains(value)), "{pane} {name}: {words:?}");
        }
        for name in ["Show", "More", "Show Walkmesh"] {
            row.get_by_label(name);
        }
        if matches!(pane, 342 | 567 | 947 | 992 | 1312) {
            let show = row.get_by_label("Show").rect();
            assert!(
                mg_uikit::icons_drawn(&h.ctx)
                    .iter()
                    .any(|(icon, r)| *icon == mg_uikit::Icon::Eye && show.contains_rect(*r)),
                "Show needs its eye at {pane}"
            );
            if pane >= 567 {
                let words = crate::shell::drawn_texts(&h, show);
                assert!(
                    words.iter().any(|w| w.contains("10/10")),
                    "Show count at {pane}: {words:?}"
                );
            }
        }
        if pane == 567 {
            row.get_by_label("Placing");
        }
        if pane >= 947 {
            assert_eq!(place(&h, "Tool in Hand"), Some(Place::Row));
        }
        if pane < 1700 {
            assert!(row.query_by_label("Show Creatures").is_none());
        }
        let now = targets(&h);
        if last.replace(now).is_some_and(|old| old != now) {
            checks.extend(pane - 1..=pane + 1);
        }
    }
    for pane in checks {
        row_at(&mut h, pane as f32);
        let expected = targets(&h);
        for tool in [
            "Select Tiles",
            "Ruler",
            "Terrain",
            "Scatter",
            "Row",
            "Fill",
            "Erase",
            "Select Objects",
        ] {
            let app = h.state_mut();
            let view = app.area_views.get_mut(&area).unwrap();
            view.tile_mode = tool == "Select Tiles";
            view.ruler_on = tool == "Ruler";
            app.palette.tile_brush = (tool == "Terrain").then(|| mg_ui::terrain_mode::TileBrush {
                tileset: mg_core::ResRef::from_str("ttr01").unwrap(),
                label: "Long terrain brush name ".repeat(8),
                brush: mg_area::terrain::Brush::RaiseLower,
                target: None,
                exact: false,
            });
            app.paint = matches!(tool, "Scatter" | "Row" | "Fill" | "Erase");
            app.settings.paint = mg_ui::settings::PaintSettings {
                row: tool == "Row",
                fill: tool == "Fill",
                erase: tool == "Erase",
                ..Default::default()
            };
            // The Right Dock may gain a column when Tiles is selected.
            // Compare equal pane widths, even if the window has to grow.
            h.run_steps(2);
            row_at(&mut h, pane as f32);
            assert_eq!(targets(&h), expected, "{tool} at {pane}");
        }
    }
}

#[test]
fn scaled_snaps_and_suspended_shadows_keep_their_settings() {
    let Some((mut h, area)) = area_ui_harness("scaled-splits") else { return };
    h.state_mut().settings.ui_scale = Some(200);
    h.state_mut().settings.light_theme = true;
    h.state_mut().settings.snapping.grid = 25;
    h.state_mut().settings.snapping.angle = 180;
    h.set_size(egui::vec2(2400.0, 1500.0));
    settle(&mut h);
    let row = h.get_by_label(AREA_HEADER);
    for (name, value) in [("Snap Grid", "0.25 m"), ("Snap Angle", "180°")] {
        let words = crate::shell::drawn_texts(&h, row.get_by_label(name).rect());
        assert!(words.iter().any(|s| s.contains(value)), "{words:?}");
    }
    let kinds = |h: &Harness<'_, Moonglow>| {
        let v = &h.state().area_views[&area];
        (v.shadows, v.creature_shadows, v.light_shadows)
    };
    let before = kinds(&h);
    let face = row.get_by_label("Use Area Lighting");
    face.focus();
    h.run_steps(2);
    h.key_press(egui::Key::Space);
    h.run_steps(3);
    assert!(!h.state().area_views[&area].lit);
    assert_eq!(header_open(&h), None);
    let row = h.get_by_label(AREA_HEADER);
    assert_eq!(
        row.get_by_label("Show Shadows").accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::True)
    );
    row.get_by_label("Shadows").click();
    h.run_steps(4);
    h.get_by_label_contains("Area lighting is off");
    assert_eq!(kinds(&h), before);
    h.get_by_label(AREA_HEADER).get_by_label("Scene").click();
    h.run_steps(4);
    assert_eq!(header_open(&h).as_deref(), Some("Scene"));
    assert!(h.query_by_label("Creature Shadows").is_none());
    assert_eq!(kinds(&h), before);
}

#[test]
fn compact_paint_keeps_the_current_mode_and_brush_fields() {
    let Some((mut h, _)) = area_ui_harness("compact-brush") else { return };
    h.state_mut().settings.light_theme = true;
    h.state_mut().paint = true;
    row_at(&mut h, 567.0);
    let row = h.get_by_label(AREA_HEADER);
    row.get_by_label("Brush");
    row.get_by_label("How the brush paints").click();
    h.run_steps(4);
    h.get_by_label("Fill").click();
    h.run_steps(3);
    assert!(h.state().settings.paint.fill);
    assert_eq!(header_open(&h), None);
    area_tool(&mut h, "Gap");
    close_area_popover(&mut h);
    h.get_by_label(AREA_HEADER).get_by_label("How the brush paints").click();
    h.run_steps(4);
    h.get_by_label("Scatter").click();
    h.run_steps(3);
    assert!(!h.state().settings.paint.fill);
    h.get_by_label(AREA_HEADER).get_by_label("Brush").click();
    h.run_steps(4);
    for field in ["Radius", "Density"] {
        assert!(area_tool_shown(&h, field).is_some(), "{field}");
    }
}

#[test]
fn the_overlays_switch_keeps_the_individual_choices() {
    let Some((mut h, area)) = area_harness("header-overlays") else { return };
    {
        let v = h.state_mut().area_views.get_mut(&area).unwrap();
        (v.grid, v.minimap, v.align_guides) = (true, true, false);
        (v.invisible_objects, v.traps, v.sound_ranges) = (true, false, true);
    }
    settle(&mut h);
    let settings = |h: &Harness<'_, Moonglow>| {
        let v = &h.state().area_views[&area];
        [v.grid, v.minimap, v.align_guides, v.invisible_objects, v.traps, v.sound_ranges]
    };
    let drawn =
        |h: &Harness<'_, Moonglow>| settings(h).map(|on| h.state().area_views[&area].overlay(on));
    let expected = [true, true, false, true, false, true];
    assert_eq!(drawn(&h), expected);
    assert!(h.state().area_views[&area].map_rect.is_some(), "the minimap drawn");
    area_click(&mut h, "Show Overlays");
    settle(&mut h);
    assert_eq!(drawn(&h), [false; 6], "none drawn");
    assert!(h.state().area_views[&area].map_rect.is_none(), "the minimap gone");
    assert_eq!(settings(&h), expected, "each kept");
    // (Its rows grayed, ticked as they were.)
    let grid = area_tool(&mut h, "Grid").accesskit_node();
    assert!(grid.is_disabled(), "Grid grayed");
    assert_eq!(grid.toggled(), Some(egui::accesskit::Toggled::True));
    close_area_popover(&mut h);
    area_click(&mut h, "Show Overlays");
    settle(&mut h);
    assert_eq!(drawn(&h), expected, "back as they were");
    assert!(h.state().area_views[&area].map_rect.is_some(), "the minimap again");
}

/// The overlays on the wide row, in the order they stand (the owner's
/// ruling 3A: today's; Walkmesh a button of its own after them, BR91).
const OVERLAY_ICONS: [&str; 6] =
    ["Grid", "Minimap", "Alignment Guides", "Invisible Objects", "Traps", "Sound Ranges"];

/// Four split buttons keep their arrows beside the direct shortcuts.
#[test]
fn the_wide_row_unfolds_the_popovers_and_joins_the_overlays() {
    let Some((mut h, _)) = area_ui_harness("header-wide") else { return };
    h.set_size(egui::vec2(3000.0, 800.0));
    settle(&mut h);
    for name in ["Lighting", "Shadows", "Overlays", "Walkmesh"] {
        assert_eq!(place(&h, name), Some(Place::Unfolded), "{name}: {:?}", places(&h));
    }
    let rect = |h: &Harness<'_, Moonglow>, name: &str| {
        h.get_by_label(AREA_HEADER).get_by_label(name).rect()
    };
    let width = |h: &Harness<'_, Moonglow>, name: &str| rect(h, name).width();
    let icon = mg_uikit::metrics::ICON_BUTTON + 0.5;
    for name in
        ["Day", "Night", "Use Area Lighting", "Show Shadows", "Show Overlays", "Show Walkmesh"]
    {
        assert!(width(&h, name) > icon + 10.0, "{name} with its words: {}", width(&h, name));
    }
    let icons = ["Animations", "Grass", "Tile Border", "Sky", "Shaders", "Play Placed Sounds"];
    for name in
        icons.into_iter().chain(["Play Ambient Sound", "Play Ambient Music"]).chain(OVERLAY_ICONS)
    {
        assert!(width(&h, name) <= icon, "{name} an icon: {}", width(&h, name));
    }
    let arrows_rows = ["Player's Light", "Fade Geometry", "Subdivide grid", "Ground Walkmesh"];
    for name in arrows_rows.into_iter().chain(["Sun and Moon Shadows", "Object Walkmeshes"]) {
        let on_row = h.get_by_label(AREA_HEADER).query_by_label(name).is_some();
        assert!(!on_row, "{name} is the arrow's, not the row's");
    }
    // (Each arrow joined to its switch: a 1 px seam; a button named as its
    // popover.)
    let seam = mg_uikit::popover::JOIN_SEAM;
    let split = [
        ("Use Area Lighting", "Lighting"),
        ("Show Shadows", "Shadows"),
        ("Show Overlays", "Overlays"),
        ("Show Walkmesh", "Walkmesh"),
    ];
    for (switch, arrow) in split {
        let (s, a) = (rect(&h, switch), rect(&h, arrow));
        assert_eq!(a.width(), mg_uikit::metrics::ICON_BUTTON, "{arrow}'s arrow: {a:?}");
        assert!((a.left() - s.right() - seam).abs() < 0.01, "{arrow} joined: {s:?} {a:?}");
        let node = h.get_by_label(AREA_HEADER).get_by_label(arrow);
        assert_eq!(node.accesskit_node().role(), egui::accesskit::Role::Button);
    }
    // (The overlays joined, in today's order, 4 px after the arrow: the
    // ruling's 5A.)
    let arrow = rect(&h, "Overlays");
    let toggles: Vec<egui::Rect> = OVERLAY_ICONS.iter().map(|n| rect(&h, n)).collect();
    assert!(
        (toggles[0].left() - arrow.right() - 4.0).abs() < 0.01,
        "a gap: {arrow:?} {:?}",
        toggles[0]
    );
    for (pair, names) in toggles.windows(2).zip(OVERLAY_ICONS.windows(2)) {
        let gap = pair[1].left() - pair[0].right();
        assert!(
            (gap - if names[0] == "Grid" { 4.0 } else { seam }).abs() < 0.01,
            "{} and {} joined: {gap}",
            names[0],
            names[1]
        );
    }
    // (Its words the switch's: the area's lighting, named for what it does.)
    h.get_by_label(AREA_HEADER).get_by_label("Use Area Lighting").hover();
    let lighting = h.get_by_label(AREA_HEADER).get_by_label("Use Area Lighting");
    assert_eq!(lighting.accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
}

/// The Overlays popover's rows have no icons (the Main board; M5's W2,
/// ruling 11): Minimap, Alignment Guides, Invisible Objects, Traps and Sound Ranges paint
/// what Grid's row paints, a box and their words, and so do the Walkmesh
/// popover's two rows; in the wide row their toggles are their icons
/// alone (the owner's ruling on the area toolbar, 2026-12-06).
#[test]
fn the_overlays_rows_have_no_icons_and_their_toggles_are_icons() {
    let Some((mut h, area)) = area_ui_harness("header-overlays-icons") else { return };
    // (Each unticked, so that each row's box paints alike.)
    {
        let v = h.state_mut().area_views.get_mut(&area).unwrap();
        (v.grid, v.minimap, v.walkmesh, v.object_walkmesh, v.sound_ranges) =
            (false, false, false, false, false);
        (v.align_guides, v.invisible_objects, v.traps) = (false, false, false);
    }
    settle(&mut h);
    // (What a row paints but its words, in the popover.)
    let painted = |h: &mut Harness<'_, Moonglow>, name: &str| {
        let row = area_tool(h, name).rect();
        (h.output().shapes.iter())
            .filter(|c| !matches!(c.shape, egui::Shape::Text(_)))
            .filter(|c| row.contains_rect(c.shape.visual_bounding_rect()))
            .count()
    };
    let grid = painted(&mut h, "Grid");
    for name in ["Minimap", "Alignment Guides", "Invisible Objects", "Traps", "Sound Ranges"] {
        assert_eq!(painted(&mut h, name), grid, "{name} paints no icon");
    }
    close_area_popover(&mut h);
    for name in ["Ground Walkmesh", "Object Walkmeshes"] {
        assert_eq!(painted(&mut h, name), grid, "{name} paints no icon");
    }
    close_area_popover(&mut h);
    h.set_size(egui::vec2(3000.0, 800.0));
    settle(&mut h);
    assert_eq!(place(&h, "Overlays"), Some(Place::Unfolded), "{:?}", places(&h));
    // (Each toggle an icon alone, painted: more than its frame.)
    for name in OVERLAY_ICONS {
        let toggle = h.get_by_label(AREA_HEADER).get_by_label(name).rect();
        assert_eq!(toggle.width(), mg_uikit::metrics::ICON_BUTTON, "{name} an icon");
        let painted = (h.output().shapes.iter())
            .filter(|c| toggle.contains_rect(c.shape.visual_bounding_rect()))
            .count();
        assert!(painted >= 2, "{name}: its icon painted ({painted} shapes)");
    }
}

/// An Escape that closes a popover of the header's closes nothing else
/// (the kit's popovers are not egui's popups, which the app's Escape rule
/// asks about): the selection in the view under the pointer stays
/// selected (and after a menu's Escape too), and a window with Cancel
/// over the area (Area Properties) stays open; a second Escape does what
/// it did before.
#[test]
fn an_escape_that_closes_a_header_popover_closes_nothing_else() {
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("header-escape") else { return };
    settle(&mut h);
    let selected = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].selection.len();
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Waypoint, 0)];
    let view = h.state().area_views[&area].rect;
    h.hover_at(view.center());
    settle(&mut h);
    area_tool(&mut h, "Fog");
    h.hover_at(view.center());
    h.run_steps(2);
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    let open = header::records(&h.ctx, AREA_HEADER)[0].open.clone();
    assert_eq!(open, None, "the popover closed");
    assert_eq!(selected(&h), 1, "the selection kept");
    // A menu's Escape, the same (the menu closed before the view reads
    // the key).
    h.get_by_label("View").click();
    h.run_steps(2);
    h.hover_at(view.center());
    h.run_steps(2);
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(!egui::Popup::is_any_open(&h.ctx), "the menu closed");
    assert_eq!(selected(&h), 1, "the selection kept after the menu's Escape");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert_eq!(selected(&h), 0, "a second Escape: nothing selected");

    // A window with Cancel, clicked in last (the window wide enough for
    // the header's More to be clear of it).
    h.set_size(egui::vec2(1800.0, 800.0));
    settle(&mut h);
    let tab = Tab::AreaProperties(area);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
    settle(&mut h);
    assert!(h.state().dock.find_tab(&tab).is_some());
    let advanced = h.get_by_label("Advanced").rect().center();
    h.hover_at(advanced);
    h.run_steps(2);
    h.get_by_label("Advanced").click();
    settle(&mut h);
    // (More opened by the pointer, a click of its own: the window over
    // the area covers the popovers' buttons.)
    let more = h.get_by_label(AREA_HEADER).get_by_label(header::MORE).rect().center();
    h.hover_at(more);
    h.run_steps(2);
    press(&h, more, true, egui::Modifiers::NONE);
    press(&h, more, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let open = header::records(&h.ctx, AREA_HEADER)[0].open.clone();
    assert_eq!(open.as_deref(), Some(header::MORE), "More open");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    let open = header::records(&h.ctx, AREA_HEADER)[0].open.clone();
    assert_eq!(open, None, "More closed");
    assert!(h.state().dock.find_tab(&tab).is_some(), "Area Properties stays open");
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    assert!(h.state().dock.find_tab(&tab).is_none(), "a second Escape: cancelled");
}

/// What could not be read for the view (Part 2, decision 8): a warning
/// sign with its count at the right group's end, its tip saying what; in
/// More where the row is too narrow; none while all was read.
#[test]
fn the_warning_says_what_could_not_be_read() {
    let Some((mut h, area)) = area_ui_harness("header-warning") else { return };
    settle(&mut h);
    assert_eq!(place(&h, "Warnings"), None, "none while all was read");
    {
        let v = h.state_mut().area_views.get_mut(&area).unwrap();
        let problems = &mut v.model.as_mut().unwrap().problems;
        problems.push("A test's problem".into());
        problems.push("Another".into());
    }
    h.set_size(egui::vec2(1600.0, 800.0));
    settle(&mut h);
    assert_eq!(place(&h, "Warnings"), Some(Place::Row), "{:?}", places(&h));
    let sign = h.get_by_label(AREA_HEADER).get_by_label("Warnings").rect();
    assert!(
        mg_uikit::icons_drawn(&h.ctx)
            .iter()
            .any(|(i, r)| { *i == mg_uikit::Icon::Warning && sign.contains_rect(*r) })
    );
    h.hover_at(sign.center());
    let started = std::time::Instant::now();
    while h.query_by_label_contains("A test's problem").is_none() {
        assert!(started.elapsed().as_secs() < 10, "its tip says what");
        h.step();
    }
    h.get_by_label_contains("What could not be read in the area:\nA test's problem\nAnother");
    // (Narrow: in More, a line saying how many.)
    h.hover_at(egui::pos2(5.0, 700.0));
    let mut in_more = false;
    for width in (420..=560).rev().step_by(10) {
        h.set_size(egui::vec2(width as f32, 800.0));
        settle(&mut h);
        header_holds(&mut h, AREA_HEADER, &["Warnings"]);
        in_more |= place(&h, "Warnings") == Some(Place::More);
    }
    // (The editor narrower still: the Left Dock unfolded by hand beside it.)
    unfold_left_dock(&mut h);
    settle(&mut h);
    header_holds(&mut h, AREA_HEADER, &["Warnings"]);
    in_more |= place(&h, "Warnings") == Some(Place::More);
    assert!(in_more, "never in More: {:?} at {}", places(&h), row_width(&h));
}

/// A popover of the header's is not modal (U3's review, the coordinator's
/// decision): the view's keys go on acting while it is open, so the
/// Status Bar keeps the view's hints (`shell::keys_blocked` counts no
/// popover), and Delete over the view deletes what is selected.
#[test]
fn a_header_popover_in_front_keeps_the_view_s_hints_and_keys() {
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_harness("header-hints") else { return };
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Waypoint, 0)];
    settle(&mut h);
    let said = |h: &Harness<'_, Moonglow>, w: &str| h.state().status_said().iter().any(|s| s == w);
    assert!(said(&h, "Drag: Move") && said(&h, "1 selected"), "{:?}", h.state().status_said());
    let waypoints = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
        git.root.list("WaypointList").map_or(0, |l| l.len())
    };
    let before = waypoints(&mut h);
    area_tool(&mut h, "Fog");
    let view = h.state().area_views[&area].rect;
    h.hover_at(egui::pos2(view.left() + 40.0, view.center().y));
    h.run_steps(3);
    assert!(header_open(&h).is_some(), "the popover open");
    assert!(said(&h, "Drag: Move"), "the hints under the popover: {:?}", h.state().status_said());
    h.key_press(egui::Key::Delete);
    h.run_steps(3);
    assert_eq!(waypoints(&mut h), before - 1, "Delete deleted the waypoint");
}

/// The area header's open popover (or More), where one is.
fn header_open(h: &Harness<'_, Moonglow>) -> Option<String> {
    header::records(&h.ctx, AREA_HEADER)[0].open.clone()
}

/// The Overlays switch is kept as Grid's neighbours Minimap and Sound
/// ranges are (U3's review): off, it is off in the views opened after,
/// saved with the settings, and a settings file from before it reads it
/// on; and while it is off, the Overlays button stays on the header with
/// all six of its rows hidden, the one way to turn it on again.
#[test]
fn the_overlays_switch_is_kept_and_stays_reachable() {
    let Some((mut h, area)) = area_ui_harness("header-overlays-kept") else { return };
    settle(&mut h);
    area_click(&mut h, "Show Overlays");
    assert!(h.state().settings.hide_overlays, "kept in the settings");
    let saved = serde_json::to_string(&h.state().settings).unwrap();
    let back: mg_ui::Settings = serde_json::from_str(&saved).unwrap();
    assert!(back.hide_overlays, "saved");
    let old: mg_ui::Settings = serde_json::from_str(r#"{"light_theme":true}"#).unwrap();
    assert!(!old.hide_overlays, "on in settings from before");
    // (A view opened after: off.)
    h.state_mut().area_views.remove(&area);
    settle(&mut h);
    assert!(h.state().area_views[&area].hide_overlays, "off in a view opened after");
    // Its overlay rows hidden: the button stays while the switch is off.
    h.state_mut().settings.hidden_area_tools = OVERLAY_ICONS.map(String::from).to_vec();
    settle(&mut h);
    assert!(place(&h, "Overlays").is_some(), "Overlays kept while off: {:?}", places(&h));
    area_click(&mut h, "Show Overlays");
    settle(&mut h);
    assert!(!h.state().area_views[&area].hide_overlays, "on again");
    assert_eq!(place(&h, "Overlays"), None, "and, nothing in it, gone");
}

/// The Walkmesh switch and the walkmeshes shown are kept: a click hides
/// what is shown and shows what was chosen last, the choice made with the
/// checks its arrow hangs; an area view opened after takes the state and
/// the choice. Where the button does not unfold, its popover's switch does
/// the same (BR91).
#[test]
fn the_walkmesh_choice_and_state_are_kept() {
    let Some((mut h, area)) = area_ui_harness("header-walk-kept") else { return };
    h.set_size(egui::vec2(3000.0, 800.0));
    settle(&mut h);
    let walks = |h: &Harness<'_, Moonglow>| {
        let v = &h.state().area_views[&area];
        (v.walkmesh, v.object_walkmesh)
    };
    let toggle = |h: &mut Harness<'_, Moonglow>| {
        h.get_by_label(AREA_HEADER).get_by_label("Show Walkmesh").click();
        settle(h);
    };
    assert_eq!(walks(&h), (false, false));
    area_click(&mut h, "Object Walkmeshes");
    settle(&mut h);
    assert_eq!(walks(&h), (false, true), "the object walkmeshes alone");
    toggle(&mut h);
    assert_eq!(walks(&h), (false, false), "a click hides what is shown");
    assert_eq!(h.state().settings.walkmesh_choice, Some([false, true]), "and keeps it");
    toggle(&mut h);
    assert_eq!(walks(&h), (false, true), "a click shows what was chosen last");
    assert!(h.state().settings.area_object_walkmesh && !h.state().settings.area_ground_walkmesh);
    // A view opened after: as left, and the toggle brings back the choice.
    h.state_mut().area_views.remove(&area);
    settle(&mut h);
    assert_eq!(walks(&h), (false, true), "kept");
    toggle(&mut h);
    h.state_mut().area_views.remove(&area);
    settle(&mut h);
    assert_eq!(walks(&h), (false, false), "hidden, kept");
    toggle(&mut h);
    assert_eq!(walks(&h), (false, true), "the choice, kept");
    // Both, chosen with the checks, become the choice.
    area_click(&mut h, "Ground Walkmesh");
    settle(&mut h);
    assert_eq!(walks(&h), (true, true));
    assert_eq!(h.state().settings.walkmesh_choice, Some([true, true]));
    // The Main board's row: the popover's switch.
    h.set_size(egui::vec2(1600.0, 800.0));
    settle(&mut h);
    assert_eq!(place(&h, "Walkmesh"), Some(Place::Unfolded), "{:?}", places(&h));
    area_click(&mut h, "Show Walkmesh");
    settle(&mut h);
    assert_eq!(walks(&h), (false, false), "the popover's switch hides them");
    area_click(&mut h, "Show Walkmesh");
    settle(&mut h);
    assert_eq!(walks(&h), (true, true), "and brings back the choice");
}

/// A check row (Grid, Fog) turned the other way is kept for the area
/// views opened after.
#[test]
fn grid_and_fog_are_kept_for_the_next_view() {
    let Some((mut h, area)) = area_ui_harness("header-grid-fog-kept") else { return };
    settle(&mut h);
    let now = |h: &Harness<'_, Moonglow>| {
        let v = &h.state().area_views[&area];
        (v.grid, v.fog)
    };
    assert_eq!(now(&h), (true, false), "grid on and fog off at first");
    area_click(&mut h, "Grid");
    area_click(&mut h, "Fog");
    settle(&mut h);
    assert_eq!(now(&h), (false, true));
    let s = &h.state().settings;
    assert!(s.no_area_grid && s.area_fog, "kept in the settings");
    h.state_mut().area_views.remove(&area);
    settle(&mut h);
    assert_eq!(now(&h), (false, true), "as left in a view opened after");
    area_click(&mut h, "Grid");
    area_click(&mut h, "Fog");
    settle(&mut h);
    h.state_mut().area_views.remove(&area);
    settle(&mut h);
    assert_eq!(now(&h), (true, false), "and back");
}

/// Overlays › Subdivide: its list says the squares' sides, it is grayed
/// while the grid is off (its choice kept), and its choice is kept for
/// the views opened after. Unfolded (WideArea), the Grid toggle's held
/// menu has the same choices.
#[test]
fn subdivide_lists_square_sides_and_is_kept() {
    let Some((mut h, area)) = area_ui_harness("header-subdivide") else { return };
    settle(&mut h);
    let squares = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].grid_squares;
    assert_eq!(squares(&h), 1, "the tiles alone at first");
    assert!(!area_tool(&mut h, "Subdivide grid").accesskit_node().is_disabled());
    area_tool(&mut h, "Subdivide grid").click();
    h.run_steps(3);
    for side in ["10 m", "5 m", "2.5 m", "2 m", "1 m"] {
        assert!(h.query_by_label(side).is_some(), "{side} in the list");
    }
    h.get_by_label("2.5 m").click();
    h.run_steps(3);
    close_area_popover(&mut h);
    settle(&mut h);
    assert_eq!(squares(&h), 4);
    assert_eq!(h.state().settings.grid_squares, Some(4), "kept in the settings");
    // The grid off: grayed, the choice kept.
    area_click(&mut h, "Grid");
    settle(&mut h);
    assert!(area_tool(&mut h, "Subdivide grid").accesskit_node().is_disabled(), "grayed");
    close_area_popover(&mut h);
    assert_eq!(squares(&h), 4);
    area_click(&mut h, "Grid");
    settle(&mut h);
    // A view opened after takes it.
    h.state_mut().area_views.remove(&area);
    settle(&mut h);
    assert_eq!(squares(&h), 4, "as left in a view opened after");
    // Unfolded: the Grid toggle right-clicked, its menu's 1 m.
    h.set_size(egui::vec2(3000.0, 800.0));
    settle(&mut h);
    h.get_by_label(AREA_HEADER).get_by_label("Grid").click_secondary();
    h.run_steps(3);
    h.get_by_label("1 m").click();
    h.run_steps(3);
    close_area_popover(&mut h);
    settle(&mut h);
    assert_eq!(squares(&h), 10);
    assert_eq!(h.state().settings.grid_squares, Some(10));
    // And back to the tiles alone: none kept.
    h.get_by_label(AREA_HEADER).get_by_label("Grid").click_secondary();
    h.run_steps(3);
    h.get_by_label("10 m").click();
    h.run_steps(3);
    close_area_popover(&mut h);
    settle(&mut h);
    assert_eq!((squares(&h), h.state().settings.grid_squares), (1, None));
    assert!(h.state().area_views[&area].grid, "the grid still on");
    // With the Overlays switch off, the unfolded Grid toggle is grayed.
    area_click(&mut h, "Show Overlays");
    settle(&mut h);
    let grid = h.get_by_label(AREA_HEADER).get_by_label("Grid").accesskit_node();
    assert!(grid.is_disabled(), "Grid grayed with the overlays off");
    area_click(&mut h, "Show Overlays");
}

/// The unfolded row's held menu (Grid's; Shadows and Walkmesh have split
/// buttons since BR91) is the kit's menu: its check box and radios are
/// menu rows, each as wide
/// as the menu with its mark 8 px in (not flush with the edge), and the
/// menu at least as wide as its button (the owner's report on 5.19.0:
/// Grid's menu narrower than the button, its radios at the edge).
#[test]
fn held_menus_have_rows_as_wide_as_the_menu() {
    use egui::accesskit::Role;
    let Some((mut h, _)) = area_ui_harness("header-held-menu-rows") else { return };
    h.set_size(egui::vec2(3000.0, 800.0));
    settle(&mut h);
    let menus: [(&str, &[&str]); 1] = [("Grid", &["Grid", "10 m", "5 m", "2.5 m", "2 m", "1 m"])];
    for (button, rows) in menus {
        let opener = h.get_by_label(AREA_HEADER).get_by_label(button).rect();
        h.get_by_label(AREA_HEADER).get_by_label(button).click_secondary();
        h.run_steps(3);
        let rects: Vec<egui::Rect> = rows
            .iter()
            .map(|row| {
                let node = h
                    .query_all_by_label(row)
                    .find(|n| {
                        matches!(n.accesskit_node().role(), Role::CheckBox | Role::RadioButton)
                    })
                    .unwrap_or_else(|| panic!("{button}: the row {row}"));
                node.rect()
            })
            .collect();
        for (row, r) in rows.iter().zip(&rects) {
            assert!(
                (r.left() - rects[0].left()).abs() < 0.5
                    && (r.width() - rects[0].width()).abs() < 0.5,
                "{button}: {row} {r:?} a row as wide as the menu's first, {:?}",
                rects[0]
            );
        }
        assert!(
            rects[0].width() >= opener.width() - 0.5,
            "{button}: its menu {:?} as wide as its button {opener:?}",
            rects[0]
        );
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
    }
}

/// Snap's list has 2 m (for the 2 m and 1 m grids), and choosing it
/// snaps to 2 m.
#[test]
fn snap_offers_2_m() {
    let Some((mut h, _)) = area_ui_harness("header-snap-2-m") else { return };
    settle(&mut h);
    area_tool(&mut h, "Snap Grid").click();
    h.run_steps(3);
    for step in ["0.25 m", "0.5 m", "1 m", "2 m", "2.5 m", "5 m"] {
        assert!(h.query_by_label(step).is_some(), "{step} in the list");
    }
    h.get_by_label("2 m").click();
    h.run_steps(3);
    close_area_popover(&mut h);
    settle(&mut h);
    assert_eq!(h.state().settings.snapping.grid, 200);
}

/// A view that shows other choices than the settings (one opened before
/// they were changed in another) leaves the settings alone until its own
/// header changes them: two such views would otherwise write theirs in
/// turn every frame.
#[test]
fn a_view_writes_the_kept_choices_only_when_they_change() {
    let Some((mut h, area)) = area_ui_harness("header-kept-unchanged") else { return };
    settle(&mut h);
    {
        let v = h.state_mut().area_views.get_mut(&area).unwrap();
        (v.grid, v.fog, v.walkmesh, v.object_walkmesh) = (false, true, true, true);
    }
    settle(&mut h);
    let s = &h.state().settings;
    assert!(!s.no_area_grid && !s.area_fog, "grid and fog untouched");
    assert!(!s.area_ground_walkmesh && !s.area_object_walkmesh, "walkmeshes untouched");
}

/// What the unfolded Shadows switch brings back after it turned the
/// shadows off survives a new area view.
#[test]
fn the_shadows_toggle_s_memory_is_kept() {
    let Some((mut h, area)) = area_ui_harness("header-shadows-kept") else { return };
    h.set_size(egui::vec2(3000.0, 800.0));
    settle(&mut h);
    let kinds = |h: &Harness<'_, Moonglow>| {
        let v = &h.state().area_views[&area];
        [v.shadows, v.creature_shadows, v.light_shadows]
    };
    {
        let v = h.state_mut().area_views.get_mut(&area).unwrap();
        (v.shadows, v.creature_shadows, v.light_shadows) = (true, false, true);
    }
    settle(&mut h);
    let toggle = |h: &mut Harness<'_, Moonglow>| {
        h.get_by_label(AREA_HEADER).get_by_label("Show Shadows").click();
        settle(h);
    };
    toggle(&mut h);
    assert_eq!(kinds(&h), [false; 3]);
    assert_eq!(h.state().settings.shadows_before, Some([true, false, true]));
    h.state_mut().area_views.remove(&area);
    settle(&mut h);
    assert_eq!(kinds(&h), [false; 3], "off, kept");
    toggle(&mut h);
    assert_eq!(kinds(&h), [true, false, true], "back as they were, in a view opened after");
}

/// Alignment guides (Overlays) is kept as Minimap is: on at first;
/// unchecked, off in the settings and in the views opened after; checked
/// again, on in both.
#[test]
fn the_alignment_guides_check_is_kept() {
    let Some((mut h, area)) = area_ui_harness("header-guides-kept") else { return };
    settle(&mut h);
    assert!(h.state().area_views[&area].align_guides, "on at first");
    area_click(&mut h, "Alignment Guides");
    assert!(!h.state().area_views[&area].align_guides, "unchecked");
    assert!(h.state().settings.no_alignment_guides, "kept in the settings");
    h.state_mut().area_views.remove(&area);
    settle(&mut h);
    assert!(!h.state().area_views[&area].align_guides, "off in a view opened after");
    area_click(&mut h, "Alignment Guides");
    assert!(h.state().area_views[&area].align_guides, "checked again");
    assert!(!h.state().settings.no_alignment_guides, "and in the settings");
}

/// With Tile Border on, an area whose tileset has no edge table
/// (`tzz01`, a copy of Rural's `.set` kept in the module, with no
/// `tzz01_edge.2da`) has the Status Bar say so, naming the table; with it
/// off, or on a tileset with its table (Rural), nothing is said.
#[test]
fn the_status_bar_says_when_a_tileset_has_no_edge_table() {
    let scratch = |m: &mut mg_module::Module, game: &mg_rules::GameData, area: ResRef| {
        let ttr = game.resman.get(&ResKey::parse("ttr01", ResType::SET).unwrap()).unwrap();
        let set = String::from_utf8_lossy(&ttr).replace("Name=ttr01", "Name=tzz01");
        m.set(ResKey::parse("tzz01", ResType::SET).unwrap(), set.into_bytes());
        let key = ResKey::new(area, ResType::ARE);
        let mut are = m.gff(&key).unwrap().unwrap();
        are.root.set("Tileset", mg_gff::Value::ResRef(b"tzz01".to_vec()));
        m.set_gff(key, &are).unwrap();
    };
    let said =
        |h: &Harness<'_, Moonglow>, text: &str| h.state().status_said().iter().any(|s| s == text);
    const NOTE: &str = "tzz01 has no edge table (tzz01_edge.2da)";
    let Some((mut h, area)) = area_ui_harness_with("edge-note", "ttr01", None, 4, None, &scratch)
    else {
        return;
    };
    {
        let m = h.state().area_views[&area].model.as_ref().unwrap();
        assert!(m.edge_table_missing, "{:?} {:?}", m.tileset, m.problems);
    }
    h.run_steps(2);
    assert!(!said(&h, NOTE), "Tile Border off: {:?}", h.state().status_said());
    h.state_mut().settings.tile_border = true;
    h.run_steps(2);
    assert!(said(&h, NOTE), "{:?}", h.state().status_said());
    // Rural has its table: nothing said.
    let Some((mut h, area)) = area_ui_harness("edge-note-rural") else { return };
    assert!(!h.state().area_views[&area].model.as_ref().unwrap().edge_table_missing);
    h.state_mut().settings.tile_border = true;
    h.run_steps(2);
    let warned = h.state().status_said().iter().any(|s| s.contains("has no edge table"));
    assert!(!warned, "{:?}", h.state().status_said());
}

/// The header's Sky switch (Lighting, unfolded in the wide row): on by
/// default; clicked, the skybox is not drawn ([`Settings::no_sky`], kept
/// for every area view). Its tooltip says what it draws, and, in an area with
/// no skybox, that it changes nothing there.
#[test]
fn the_sky_switch_is_on_by_default_and_its_tip_says_when_there_is_no_skybox() {
    let skybox = |m: &mut mg_module::Module, _: &mg_rules::GameData, area: ResRef| {
        let key = ResKey::new(area, ResType::ARE);
        let mut are = m.gff(&key).unwrap().unwrap();
        are.root.set("SkyBox", mg_gff::Value::Byte(1));
        m.set_gff(key, &are).unwrap();
    };
    let tip_shown = |h: &mut Harness<'_, Moonglow>, tip: &str| {
        h.get_by_label(AREA_HEADER).get_by_label("Sky").hover();
        for _ in 0..120 {
            h.step();
            if h.query_by_label(tip).is_some() {
                return true;
            }
        }
        false
    };
    let made = area_ui_harness_with("header-sky", "ttr01", None, 4, None, &skybox);
    let Some((mut h, _)) = made else { return };
    h.set_size(egui::vec2(3000.0, 800.0));
    settle(&mut h);
    assert!(!h.state().settings.no_sky, "on by default");
    let sky = h.get_by_label(AREA_HEADER).get_by_label("Sky");
    assert_eq!(sky.accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
    assert!(tip_shown(&mut h, "Sky: draw the area's skybox"));
    h.get_by_label(AREA_HEADER).get_by_label("Sky").click();
    settle(&mut h);
    assert!(h.state().settings.no_sky, "off, as the setting");
    // An area with no skybox (the harness's own): the tip says so.
    let Some((mut h, _)) = area_ui_harness("header-no-sky") else { return };
    h.set_size(egui::vec2(3000.0, 800.0));
    settle(&mut h);
    assert!(tip_shown(&mut h, "Sky: this area has no skybox, so Sky changes nothing here"));
}

/// Every arrow opens its settings without toggling its switch. The menus
/// retain controls that also have shortcuts on the wide row.
#[test]
fn the_wide_row_s_arrows_keep_all_settings() {
    let Some((mut h, area)) = area_ui_harness("header-arrows") else { return };
    h.set_size(egui::vec2(3000.0, 800.0));
    settle(&mut h);
    let open_arrow = |h: &mut Harness<'_, Moonglow>, arrow: &str| {
        h.get_by_label(AREA_HEADER).get_by_label(arrow).click();
        h.run_steps(3);
        assert_eq!(header_open(h).as_deref(), Some(arrow));
        let node = h.get_by_label(AREA_HEADER).get_by_label(arrow);
        assert_eq!(node.accesskit_node().data().is_expanded(), Some(true), "{arrow} says so");
    };
    // (What the open popover, a group named as the arrow, holds.)
    let holds = |h: &Harness<'_, Moonglow>, group: &str, names: &[&str]| -> Vec<String> {
        let groups: Vec<_> = h.query_all_by_label(group).collect();
        names
            .iter()
            .filter(|n| groups.iter().any(|g| g.query_all_by_label(n).next().is_some()))
            .map(|n| n.to_string())
            .collect()
    };
    let shadow_rows = ["Sun and Moon Shadows", "Creature Shadows", "Light Shadows", "Fast", "High"];
    let lighting_rows = ["Player's Light", "Fog"];
    let lighting_row = ["Use Area Lighting", "Show Shadows", "Animations", "Shaders"];
    open_arrow(&mut h, "Lighting");
    assert_eq!(holds(&h, "Lighting", &lighting_rows), lighting_rows, "the rows not on the row");
    assert!(holds(&h, "Lighting", &lighting_row).is_empty(), "none of the row's");
    assert!(holds(&h, "Lighting", &shadow_rows).is_empty(), "Shadows' own arrow hangs them");
    let light = h.state().settings.player_light;
    h.get_by_label("Player's Light").click();
    h.run_steps(3);
    assert_eq!(h.state().settings.player_light, !light, "Player's light changes the setting");
    close_area_popover(&mut h);
    open_arrow(&mut h, "Scene");
    // (Its words have its name too: the combo box.)
    let fade = (h.query_all_by_label("Fade Geometry"))
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::ComboBox)
        .expect("Fade Geometry's combo box");
    // (A combo box's list opened inside the arrow's popover: a choice
    // changes the setting, and the popover stays open.)
    fade.click();
    h.run_steps(3);
    h.get_by_label("Always").click();
    h.run_steps(3);
    assert_eq!(h.state().settings.fade_geometry, 2, "Fade Geometry: Always");
    assert_eq!(header_open(&h).as_deref(), Some("Scene"), "the scene menu stays open");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert_eq!(header_open(&h), None, "Escape closes it");
    assert!(h.query_by_label("Player's Light").is_none());

    // Shadows': a popover as Lighting's, its title Shadows.
    open_arrow(&mut h, "Shadows");
    assert_eq!(holds(&h, "Shadows", &shadow_rows), shadow_rows, "the kinds and the quality");
    assert!(holds(&h, "Shadows", &lighting_rows).is_empty(), "none of Lighting's");
    let sun = h.state().area_views[&area].shadows;
    h.get_by_label("Sun and Moon Shadows").click();
    h.run_steps(3);
    assert_eq!(h.state().area_views[&area].shadows, !sun, "a kind of shadow changes");
    h.get_by_label("High").click();
    h.run_steps(3);
    assert_eq!(
        h.state().settings.shadow_quality,
        mg_ui::settings::ShadowQuality::High,
        "the quality changes"
    );
    let node = h.get_by_label(AREA_HEADER).get_by_label("Shadows");
    assert_eq!(node.accesskit_node().data().is_expanded(), Some(true), "still open");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(h.query_by_label("Sun and Moon Shadows").is_none(), "Escape closes it");

    let overlay_rows = [
        "Grid",
        "Subdivide grid",
        "Minimap",
        "Alignment Guides",
        "Invisible Objects",
        "Traps",
        "Sound Ranges",
    ];
    let overlay_row = ["Show Overlays"];
    let walk_rows = ["Ground Walkmesh", "Object Walkmeshes"];
    open_arrow(&mut h, "Overlays");
    assert_eq!(holds(&h, "Overlays", &overlay_rows), overlay_rows);
    assert!(holds(&h, "Overlays", &overlay_row).is_empty(), "none of the row's");
    assert!(holds(&h, "Overlays", &walk_rows).is_empty(), "the walkmeshes are Walkmesh's");
    assert_eq!(h.query_all_by_label("Grid").count(), 2, "Grid shortcut and menu");
    h.get_by_label("Subdivide grid").click();
    h.run_steps(3);
    h.get_by_label("2 m").click();
    h.run_steps(3);
    assert_eq!(h.state().area_views[&area].grid_squares, 5, "Subdivide: 2 m squares");
    assert_eq!(header_open(&h).as_deref(), Some("Overlays"), "the arrow's popover open");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);

    open_arrow(&mut h, "Walkmesh");
    assert_eq!(holds(&h, "Walkmesh", &walk_rows), walk_rows);
    let objects = h.state().area_views[&area].object_walkmesh;
    h.get_by_label("Object Walkmeshes").click();
    h.run_steps(3);
    assert_eq!(h.state().area_views[&area].object_walkmesh, !objects, "a walkmesh changes");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    // The Overlays switch off: its arrow's rows grayed, kept; Walkmesh's
    // not, a button of its own.
    h.get_by_label(AREA_HEADER).get_by_label("Show Overlays").click();
    settle(&mut h);
    open_arrow(&mut h, "Overlays");
    let subdivide = h.get_by_label("Subdivide grid").accesskit_node();
    assert!(subdivide.is_disabled(), "grayed with the overlays off");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    open_arrow(&mut h, "Walkmesh");
    let ground = h.get_by_label("Ground Walkmesh").accesskit_node();
    assert!(!ground.is_disabled(), "Walkmesh's rows whatever the Overlays switch");
    let switch = h.get_by_label(AREA_HEADER).get_by_label("Show Walkmesh").accesskit_node();
    assert!(!switch.is_disabled(), "and its switch");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    h.get_by_label(AREA_HEADER).get_by_label("Show Overlays").click();
    settle(&mut h);
}

/// The arrows open by the keyboard as the header's popovers do: the focus
/// on the arrow, Enter opens it and the focus goes in; Escape closes it.
#[test]
fn the_wide_row_s_arrows_open_by_the_keyboard() {
    let Some((mut h, _)) = area_ui_harness("header-arrows-keys") else { return };
    h.set_size(egui::vec2(3000.0, 800.0));
    settle(&mut h);
    // The first focusable setting under each arrow.
    let arrows =
        [("Lighting", "Fog"), ("Shadows", "Sun and Moon Shadows"), ("Walkmesh", "Ground Walkmesh")];
    for (arrow, first) in arrows {
        h.get_by_label(AREA_HEADER).get_by_label(arrow).focus();
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        h.run_steps(4);
        let node = h.get_by_label(AREA_HEADER).get_by_label(arrow);
        let open = node.accesskit_node().data().is_expanded() == Some(true);
        assert!(open, "Enter opens {arrow}'s arrow");
        assert_eq!(header_open(&h).as_deref(), Some(arrow));
        let row = h.query_all_by_label(first).last().expect("its first row");
        assert!(row.accesskit_node().is_focused(), "{arrow}: the focus went in, on {first}");
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        let node = h.get_by_label(AREA_HEADER).get_by_label(arrow);
        assert!(node.accesskit_node().is_focused(), "Escape restores focus to {arrow}");
        assert_ne!(node.accesskit_node().data().is_expanded(), Some(true), "Escape closes it");
        assert_eq!(header_open(&h), None, "Escape closes {arrow}'s");
    }
}

/// Each overlay's icon on the wide row toggles its overlay, and its
/// tooltip names it first (the ruling's 6A, the proposal's section 5.2);
/// the switches and the arrows too, Walkmesh's and Shadows' (BR91).
#[test]
fn each_overlay_icon_toggles_and_names_itself_in_its_tip() {
    let Some((mut h, area)) = area_ui_harness("header-overlay-icons") else { return };
    h.set_size(egui::vec2(3000.0, 800.0));
    settle(&mut h);
    let state = |h: &Harness<'_, Moonglow>, name: &str| {
        let v = &h.state().area_views[&area];
        match name {
            "Grid" => v.grid,
            "Minimap" => v.minimap,
            "Alignment Guides" => v.align_guides,
            "Invisible Objects" => v.invisible_objects,
            "Traps" => v.traps,
            "Sound Ranges" => v.sound_ranges,
            "Show Overlays" => !v.hide_overlays,
            "Show Walkmesh" => v.walkmesh || v.object_walkmesh,
            _ => unreachable!(),
        }
    };
    for name in OVERLAY_ICONS.into_iter().chain(["Show Overlays", "Show Walkmesh"]) {
        let was = state(&h, name);
        h.get_by_label(AREA_HEADER).get_by_label(name).click();
        settle(&mut h);
        assert_eq!(state(&h, name), !was, "{name} toggles");
        h.get_by_label(AREA_HEADER).get_by_label(name).click();
        settle(&mut h);
        assert_eq!(state(&h, name), was, "{name} back");
    }
    // The angle applies to the configured turn keys, even with snapping off.
    use mg_ui::keys::Cmd;
    h.state_mut()
        .keymap
        .set(Cmd::TurnLeft, vec![egui::KeyboardShortcut::new(egui::Modifiers::NONE, egui::Key::R)]);
    h.state_mut().keymap.set(Cmd::TurnRight, Vec::new());
    settle(&mut h);
    let tips = [
        ("Snap Angle", "Set the angle for snapping and turning (R)"),
        ("Show Overlays", "Overlays: show or hide every overlay at once"),
        ("Overlays", "Overlays: choose which guides and markers to show"),
        ("Grid", "Grid: show the tile grid (hold or right-click to subdivide)"),
        ("Minimap", "Minimap: show the corner map and click or drag to look around"),
        ("Alignment Guides", "Alignment Guides: show where a moved object lines up"),
        ("Invisible Objects", "Invisible Objects: outline both sizes in light blue"),
        ("Traps", "Traps: outline trapped doors and placeables in red"),
        ("Sound Ranges", "Sound Ranges: show each placed sound's circles"),
        ("Show Walkmesh", "Walkmesh: show or hide the last selected walkmeshes"),
        ("Walkmesh", "Walkmesh: choose ground and object walkmeshes"),
        ("Lighting", "Lighting settings: Fog and Player's Light"),
        ("Show Shadows", "Shadows: show or hide all shadows"),
        ("Shadows", "Shadows: choose shadow types and quality"),
    ];
    for (name, tip) in tips {
        let rect = h.get_by_label(AREA_HEADER).get_by_label(name).rect();
        let shown = tip_at(&mut h, rect);
        assert_eq!(shown.as_deref(), Some(tip), "{name}'s tip");
        h.get_by_label(AREA_HEADER).get_by_label("Day").hover();
        h.run_steps(3);
    }
}

/// Grid's held menu still works on the joined icons (the ruling's 4A, and
/// the held menus' fix on 5.19.0): a right click opens it and a row
/// changes the setting. Shadows and Walkmesh, split buttons since BR91,
/// have no held menus: a right click on their switch or arrow opens the
/// header's menu, whose Hide hides the control.
#[test]
fn grid_s_held_menu_and_the_split_buttons_right_click() {
    let Some((mut h, area)) = area_ui_harness("header-held-icons") else { return };
    h.set_size(egui::vec2(3000.0, 800.0));
    settle(&mut h);
    h.get_by_label(AREA_HEADER).get_by_label("Grid").click_secondary();
    h.run_steps(3);
    h.get_by_label("5 m").click();
    h.run_steps(3);
    close_area_popover(&mut h);
    settle(&mut h);
    assert_eq!(h.state().area_views[&area].grid_squares, 2, "Grid's menu: 5 m squares");
    for (part, control) in [
        ("Show Walkmesh", "Walkmesh"),
        ("Walkmesh", "Walkmesh"),
        ("Show Shadows", "Shadows"),
        ("Shadows", "Shadows"),
    ] {
        h.state_mut().settings.hidden_area_tools.clear();
        settle(&mut h);
        h.get_by_label(AREA_HEADER).get_by_label(part).click_secondary();
        h.run_steps(3);
        let hide = format!("Hide {control}");
        assert!(h.query_by_label(&hide).is_some(), "{part}: the header's menu, {hide}");
        h.get_by_label(&hide).click();
        settle(&mut h);
        let hidden = &h.state().settings.hidden_area_tools;
        assert_eq!(hidden, &vec![control.to_string()], "{part}: {control} hidden");
        assert!(h.get_by_label(AREA_HEADER).query_by_label(part).is_none(), "{part} gone");
    }
    h.state_mut().settings.hidden_area_tools.clear();
    settle(&mut h);
}

/// The four split buttons stay put on the row even when the selection
/// opens a second column in the Right Dock.
#[test]
fn the_wide_row_stays_whole_at_2560_with_and_without_a_selection() {
    use mg_area::ObjectKind;
    let Some((mut h, area)) = area_ui_harness("header-2560") else { return };
    let mut rows = Vec::new();
    for selected in [false, true] {
        h.state_mut().area_views.get_mut(&area).unwrap().selection =
            if selected { vec![(ObjectKind::Waypoint, 0)] } else { Vec::new() };
        h.set_size(egui::vec2(2560.0, 1000.0));
        settle(&mut h);
        for name in ["Lighting", "Shadows", "Overlays", "Walkmesh"] {
            let at = place(&h, name);
            assert_eq!(at, Some(Place::Unfolded), "{name}, selected {selected}: {:?}", places(&h));
        }
        let in_more: Vec<String> =
            (places(&h).into_iter()).filter(|(_, p)| *p == Place::More).map(|(n, _)| n).collect();
        assert_eq!(in_more, ["To Scratch", "Customize Header…"], "selected {selected}");
        rows.push(row_width(&h));
    }
    // (The measured rows: 1872, and 1470 with the Right Dock's columns.)
    assert!(rows[1] < rows[0] - 300.0, "the selection narrows the row: {rows:?}");
    assert!(rows[1] < 1480.0, "the narrow case measured: {rows:?}");
}

/// The Lighting switch hidden (Use Area Lighting): the arrow
/// stands alone, its icon and a chevron (36 px), and opens the same rows;
/// the rows it hangs hidden too, no arrow.
#[test]
fn the_lighting_arrow_alone_and_gone() {
    let Some((mut h, _)) = area_ui_harness("header-arrow-alone") else { return };
    h.set_size(egui::vec2(3000.0, 800.0));
    h.state_mut().settings.hidden_area_tools = vec!["Use Area Lighting".to_string()];
    settle(&mut h);
    assert!(h.get_by_label(AREA_HEADER).query_by_label("Use Area Lighting").is_none());
    let arrow = h.get_by_label(AREA_HEADER).get_by_label("Lighting").rect();
    assert!((arrow.width() - 36.0).abs() < 0.5, "an icon and a chevron: {arrow:?}");
    area_tool(&mut h, "Player's Light");
    close_area_popover(&mut h);
    let hidden = ["Use Area Lighting", "Shadows", "Player's Light", "Fog"];
    h.state_mut().settings.hidden_area_tools = hidden.map(String::from).to_vec();
    settle(&mut h);
    assert_eq!(place(&h, "Lighting"), None);
    area_tool(&mut h, "Creature Shadows");
}

/// An arrow open while the row folds (the window narrowed under 2560):
/// what stays open is the popover's button and the whole popover, or
/// nothing; never the arrow's rows hung from where the arrow was.
#[test]
fn an_arrow_open_as_the_row_folds() {
    let Some((mut h, _)) = area_ui_harness("header-arrow-fold") else { return };
    h.set_size(egui::vec2(3000.0, 800.0));
    settle(&mut h);
    h.get_by_label(AREA_HEADER).get_by_label("Lighting").click();
    h.run_steps(3);
    assert_eq!(header_open(&h).as_deref(), Some("Lighting"));
    h.set_size(egui::vec2(1920.0, 800.0));
    settle(&mut h);
    assert_eq!(place(&h, "Lighting"), Some(Place::Unfolded));
    if header_open(&h).as_deref() == Some("Lighting") {
        assert!(h.query_by_label("Use Area Lighting").is_some(), "the whole popover");
    }
    close_area_popover(&mut h);
}
