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

/// What the header holds, by the names its record gives them at this
/// width: the full header's Show toggles one by one (a joined group has
/// no node of its own) and its arrow, or the compact header's Show
/// popover; the rest by their items' names. While Paint is on, its
/// options in place of the Select tool's, as its mode has them (Radius
/// in Scatter and Erase, Density in Scatter), and the Show popover; while
/// Select Tiles is, its commands (the AreaTiles board) and the Show
/// popover. (The tool's name at the left gives way first: not held.)
fn held_names(h: &Harness<'_, Moonglow>) -> Vec<String> {
    let right = ["Day and Night", "Lighting", "Overlays", "Audio", "Area Properties", "To Scratch"]
        .map(String::from);
    if !h.state().paint && h.state().area_views.values().any(|v| v.tile_mode) {
        let names = TILES_COMMANDS.iter().chain(&["Show"]).map(|n| n.to_string());
        return names.chain(right).collect();
    }
    if h.state().paint {
        let p = h.state().settings.paint;
        let mut names = vec!["How the brush paints".to_string()];
        if !p.by_drag() {
            names.push("Radius".into());
        }
        if !p.by_drag() && !p.erase {
            names.push("Density".into());
        }
        names.extend(["Brush", "Show"].map(String::from));
        return names.into_iter().chain(right).collect();
    }
    let full = place(h, "Show All or None").is_some();
    let kinds: Vec<String> = mg_area::ObjectKind::ALL
        .iter()
        .map(|k| format!("Show {}", k.label()))
        .chain(["Show Start Location".to_string(), "Show All or None".to_string()])
        .collect();
    let show = if full { kinds } else { vec!["Show".to_string()] };
    let rest = ["Snap to Grid", "Snap to Angle", "Together", "Onto Objects", "Stick to Ground"];
    show.into_iter().chain(rest.iter().map(|n| n.to_string())).chain(right).collect()
}

/// The Placing group's three toggles.
const PLACING_THREE: [&str; 3] = ["Together", "Onto Objects", "Stick to Ground"];

/// The controls inside the popovers, menus and held menus: each found by
/// [`area_tool`] (which opens what holds it) at the widths it is tried at.
const IN_POPOVERS: [&str; 28] = [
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

/// The yields of section 5.2 at the editor widths that change them: the
/// header compact under 990 (the Show popover with its count, the moon,
/// the popovers and Area Properties as icons), the two snaps without
/// their value text under 550, Together, Onto Objects and Stick to
/// Ground in More under 490, each whatever room the row has (the others hidden for the last
/// two, so that the row has room for them).
#[test]
fn the_area_header_yields_at_990_550_and_490() {
    let Some((mut h, _)) = area_ui_harness("header-yields") else { return };
    row_at(&mut h, 990.0);
    assert_eq!(place(&h, "Show All or None"), Some(Place::Row), "990: {:?}", places(&h));
    assert!(place(&h, "Show Creatures").is_some(), "990: the toggles on the row");
    assert!(h.get_by_label(AREA_HEADER).query_by_label("Day").is_some(), "990: Day | Night");
    for name in ["Lighting", "Overlays", "Audio"] {
        // (With its words, or unfolded where the row has room: Audio.)
        let p = place(&h, name);
        assert!(
            matches!(p, Some(Place::Row | Place::Unfolded)),
            "990: {name} with its words: {p:?}"
        );
    }
    row_at(&mut h, 989.0);
    assert_eq!(place(&h, "Show All or None"), None, "989: {:?}", places(&h));
    assert!(place(&h, "Show Creatures").is_none(), "989: no toggles on the row");
    let show = h.get_by_label(AREA_HEADER).get_by_label("Show").rect();
    assert!(show.width() > 60.0, "989: Show with its count: {show:?}");
    // (Its count drawn after its words: the moves file's "5 of 10".)
    let words = crate::shell::drawn_texts(&h, show);
    // (Its words and count one line: "Show10 of 10".)
    let counted = |w: &String| {
        w.starts_with("Show")
            && w.strip_suffix(" of 10").is_some_and(|n| n.ends_with(|c: char| c.is_ascii_digit()))
    };
    assert!(words.iter().any(counted), "989: Show's \"N of 10\" drawn: {words:?}");
    assert!(h.get_by_label(AREA_HEADER).query_by_label("Day").is_none(), "989: the moon alone");
    let night = h.get_by_label(AREA_HEADER).get_by_label("Day and Night");
    assert!(night.rect().width() <= mg_uikit::metrics::ICON_BUTTON + 0.5, "989: the moon");
    for name in ["Lighting", "Overlays", "Audio", "Area Properties"] {
        assert_eq!(place(&h, name), Some(Place::Icon), "989: {name} an icon");
    }

    // The snaps: their value text (the rest hidden: the row has room).
    let all: Vec<String> = AREA_CONTROLS.iter().map(|n| n.to_string()).collect();
    let but = |keep: &[&str]| -> Vec<String> {
        let kinds = mg_area::ObjectKind::ALL.iter().map(|k| format!("Show {}", k.label()));
        let names = all.iter().cloned().chain(kinds);
        names.filter(|n| !keep.contains(&n.as_str())).collect()
    };
    h.state_mut().settings.hidden_area_tools = but(&["Snap to Grid", "Snap to Angle"]);
    // (Each an on and off button and its list: both on the row at
    // either width, the list without its value text under 550.)
    let lists = [("Snap to Grid", "Snap Grid"), ("Snap to Angle", "Snap Angle")];
    row_at(&mut h, 550.0);
    for (toggle, list) in lists {
        let w = h.get_by_label(AREA_HEADER).get_by_label(list).rect().width();
        assert!(w > 40.0, "550: {list} with its value: {w}");
        h.get_by_label(AREA_HEADER).get_by_label(toggle);
    }
    row_at(&mut h, 549.0);
    for (toggle, list) in lists {
        let w = h.get_by_label(AREA_HEADER).get_by_label(list).rect().width();
        assert!(w <= 36.5, "549: {list} without its value: {w}");
        h.get_by_label(AREA_HEADER).get_by_label(toggle);
    }
    h.state_mut().settings.hidden_area_tools = but(&PLACING_THREE);
    row_at(&mut h, 490.0);
    for name in PLACING_THREE {
        assert_eq!(place(&h, name), Some(Place::Row), "490: {name} on the row (the joined group)");
    }
    row_at(&mut h, 489.0);
    for name in PLACING_THREE {
        assert_eq!(place(&h, name), Some(Place::More), "489: {name} in More");
    }
    header_holds(&mut h, AREA_HEADER, &PLACING_THREE);
}

/// The Overlays switch off hides its five overlays from the view, each
/// kept as it was ticked (its row grayed); on again, they are back as
/// they were.
#[test]
fn the_overlays_switch_hides_its_five_and_gives_them_back() {
    let Some((mut h, area)) = area_harness("header-overlays") else { return };
    {
        let v = h.state_mut().area_views.get_mut(&area).unwrap();
        (v.grid, v.minimap, v.walkmesh, v.object_walkmesh, v.sound_ranges) =
            (true, true, false, true, true);
    }
    settle(&mut h);
    let drawn = |h: &Harness<'_, Moonglow>| {
        let v = &h.state().area_views[&area];
        [v.grid, v.minimap, v.walkmesh, v.object_walkmesh, v.sound_ranges].map(|on| v.overlay(on))
    };
    assert_eq!(drawn(&h), [true, true, false, true, true]);
    assert!(h.state().area_views[&area].map_rect.is_some(), "the minimap drawn");
    area_click(&mut h, "Show Overlays");
    settle(&mut h);
    assert_eq!(drawn(&h), [false; 5], "none drawn");
    assert!(h.state().area_views[&area].map_rect.is_none(), "the minimap gone");
    let v = &h.state().area_views[&area];
    assert_eq!(
        [v.grid, v.minimap, v.walkmesh, v.object_walkmesh, v.sound_ranges],
        [true, true, false, true, true],
        "each kept"
    );
    // (Its rows grayed, ticked as they were.)
    let grid = area_tool(&mut h, "Grid").accesskit_node();
    assert!(grid.is_disabled(), "Grid grayed");
    assert_eq!(grid.toggled(), Some(egui::accesskit::Toggled::True));
    close_area_popover(&mut h);
    area_click(&mut h, "Show Overlays");
    settle(&mut h);
    assert_eq!(drawn(&h), [true, true, false, true, true], "back as they were");
    assert!(h.state().area_views[&area].map_rect.is_some(), "the minimap again");
}

/// The five overlays on the wide row, in the order they stand (the owner's
/// ruling 3A: today's; Walkmesh a button of its own after them, BR91).
const OVERLAY_ICONS: [&str; 5] = ["Grid", "Minimap", "Alignment Guides", "Traps", "Sound Ranges"];

/// The wide row (section 5.3, WideArea, as the owner ruled on the area
/// toolbar, 2026-12-06, and the request BR91): the four popovers unfolded
/// into it; Day, Night, Lighting, Shadows and Fog with their words; an
/// arrow named Lighting joined to the Lighting switch, Player's light and
/// Fade Geometry not on the row, and one named Shadows joined to the
/// Shadows switch, the kinds of shadows not on the row; the Overlays
/// switch and an arrow named Overlays joined to it, then the five
/// overlays as one joined group of icons 4 px after it; the Walkmesh
/// switch, an icon, and an arrow named Walkmesh joined to it; and
/// Animations, Grass, Tile border, Sky, Shaders and the three Audio
/// switches icon toggles.
#[test]
fn the_wide_row_unfolds_the_popovers_and_joins_the_overlays() {
    let Some((mut h, _)) = area_ui_harness("header-wide") else { return };
    h.set_size(egui::vec2(3000.0, 800.0));
    settle(&mut h);
    for name in ["Lighting", "Overlays", "Walkmesh", "Audio"] {
        assert_eq!(place(&h, name), Some(Place::Unfolded), "{name}: {:?}", places(&h));
    }
    let rect = |h: &Harness<'_, Moonglow>, name: &str| {
        h.get_by_label(AREA_HEADER).get_by_label(name).rect()
    };
    let width = |h: &Harness<'_, Moonglow>, name: &str| rect(h, name).width();
    let icon = mg_uikit::metrics::ICON_BUTTON + 0.5;
    for name in ["Day", "Night", "Use Area Lighting", "Show Shadows", "Fog"] {
        assert!(width(&h, name) > icon + 10.0, "{name} with its words: {}", width(&h, name));
    }
    let icons = ["Animations", "Grass", "Tile Border", "Sky", "Shaders", "Play Placed Sounds"];
    for name in icons
        .into_iter()
        .chain(["Play Ambient Sound", "Play Ambient Music", "Show Overlays", "Show Walkmesh"])
        .chain(OVERLAY_ICONS)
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
        assert_eq!(a.width(), mg_uikit::popover::ARROW_WIDTH, "{arrow}'s arrow: {a:?}");
        assert!((a.left() - s.right() - seam).abs() < 0.01, "{arrow} joined: {s:?} {a:?}");
        let node = h.get_by_label(AREA_HEADER).get_by_label(arrow);
        assert_eq!(node.accesskit_node().role(), egui::accesskit::Role::Button);
    }
    // (The five joined, in today's order, 4 px after the arrow: the
    // ruling's 5A.)
    let arrow = rect(&h, "Overlays");
    let five: Vec<egui::Rect> = OVERLAY_ICONS.iter().map(|n| rect(&h, n)).collect();
    assert!((five[0].left() - arrow.right() - 4.0).abs() < 0.01, "a gap: {arrow:?} {:?}", five[0]);
    for (pair, names) in five.windows(2).zip(OVERLAY_ICONS.windows(2)) {
        let gap = pair[1].left() - pair[0].right();
        assert!((gap - seam).abs() < 0.01, "{} and {} joined: {gap}", names[0], names[1]);
    }
    // (Its words the switch's: the area's lighting, named for what it does.)
    h.get_by_label(AREA_HEADER).get_by_label("Use Area Lighting").hover();
    let lighting = h.get_by_label(AREA_HEADER).get_by_label("Use Area Lighting");
    assert_eq!(lighting.accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
}

/// The Overlays popover's rows have no icons (the Main board; M5's W2,
/// ruling 11): Minimap, Alignment guides, Traps and Sound ranges paint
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
        (v.align_guides, v.traps) = (false, false);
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
    for name in ["Minimap", "Alignment Guides", "Traps", "Sound Ranges"] {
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
    // Its five rows hidden: the button stays while the switch is off.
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
    assert_eq!(place(&h, "Walkmesh"), Some(Place::Row), "{:?}", places(&h));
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
    assert!(tip_shown(&mut h, "Sky: draw the area's skybox around the view, as the game does"));
    h.get_by_label(AREA_HEADER).get_by_label("Sky").click();
    settle(&mut h);
    assert!(h.state().settings.no_sky, "off, as the setting");
    // An area with no skybox (the harness's own): the tip says so.
    let Some((mut h, _)) = area_ui_harness("header-no-sky") else { return };
    h.set_size(egui::vec2(3000.0, 800.0));
    settle(&mut h);
    assert!(tip_shown(&mut h, "Sky: this area has no skybox, so Sky changes nothing here"));
}

/// The wide row's arrows (the owner's ruling on the area toolbar,
/// 2026-12-06: 1A, 2A, 4A, and the request BR91): each opens by a click,
/// says it is open, and hangs the rows that the row does not show and no
/// other; their rows change the settings; Escape closes them. Lighting's:
/// Player's light and Fade Geometry. Shadows': the kinds of shadows and
/// their quality. Overlays': Subdivide, grayed while the switch is off.
/// Walkmesh's: the two walkmeshes, whatever the Overlays switch.
#[test]
fn the_wide_row_s_arrows_hang_what_the_row_does_not_show() {
    let Some((mut h, area)) = area_ui_harness("header-arrows") else { return };
    h.set_size(egui::vec2(3000.0, 800.0));
    settle(&mut h);
    // (Shadows' popover is the Lighting part's own, not the header's: it
    // says it is open by its arrow alone.)
    let open_arrow = |h: &mut Harness<'_, Moonglow>, arrow: &str| {
        h.get_by_label(AREA_HEADER).get_by_label(arrow).click();
        h.run_steps(3);
        if arrow != "Shadows" {
            assert_eq!(header_open(h).as_deref(), Some(arrow), "{arrow}'s arrow opens");
        }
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
    let lighting_rows = ["Player's Light", "Fade Geometry"];
    let lighting_row = ["Use Area Lighting", "Show Shadows", "Fog", "Animations", "Shaders"];
    open_arrow(&mut h, "Lighting");
    assert_eq!(holds(&h, "Lighting", &lighting_rows), lighting_rows, "the rows not on the row");
    assert!(holds(&h, "Lighting", &lighting_row).is_empty(), "none of the row's");
    assert!(holds(&h, "Lighting", &shadow_rows).is_empty(), "Shadows' own arrow hangs them");
    let light = h.state().settings.player_light;
    h.get_by_label("Player's Light").click();
    h.run_steps(3);
    assert_eq!(h.state().settings.player_light, !light, "Player's light changes the setting");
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
    assert_eq!(header_open(&h).as_deref(), Some("Lighting"), "the arrow's popover open");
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

    let overlay_rows = ["Subdivide grid"];
    let overlay_row = ["Show Overlays", "Minimap", "Alignment Guides", "Traps", "Sound Ranges"];
    let walk_rows = ["Ground Walkmesh", "Object Walkmeshes"];
    open_arrow(&mut h, "Overlays");
    assert_eq!(holds(&h, "Overlays", &overlay_rows), overlay_rows);
    assert!(holds(&h, "Overlays", &overlay_row).is_empty(), "none of the row's");
    assert!(holds(&h, "Overlays", &walk_rows).is_empty(), "the walkmeshes are Walkmesh's");
    // (Grid is the row's toggle: its check row is not the arrow's.)
    assert_eq!(h.query_all_by_label("Grid").count(), 1, "Grid once, on the row");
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
    // (The first of its rows that takes the focus. Shadows' popover is
    // the Lighting part's own: its arrow says it is open.)
    let arrows = [
        ("Lighting", "Player's Light"),
        ("Shadows", "Sun and Moon Shadows"),
        ("Walkmesh", "Ground Walkmesh"),
    ];
    for (arrow, first) in arrows {
        h.get_by_label(AREA_HEADER).get_by_label(arrow).focus();
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        h.run_steps(4);
        let node = h.get_by_label(AREA_HEADER).get_by_label(arrow);
        let open = node.accesskit_node().data().is_expanded() == Some(true);
        assert!(open, "Enter opens {arrow}'s arrow");
        if arrow != "Shadows" {
            assert_eq!(header_open(&h).as_deref(), Some(arrow), "the header's open popover");
        }
        let row = h.query_all_by_label(first).last().expect("its first row");
        assert!(row.accesskit_node().is_focused(), "{arrow}: the focus went in, on {first}");
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        let node = h.get_by_label(AREA_HEADER).get_by_label(arrow);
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
    let tips = [
        ("Show Overlays", "Overlays: show or hide every overlay at once"),
        ("Overlays", "Overlay settings: the grid's squares"),
        ("Grid", "Grid: show the tile grid. Hold or right-click to subdivide it."),
        ("Minimap", "Minimap: the area's map in a corner. Click it to look there."),
        ("Alignment Guides", "Alignment Guides: show where a moved object lines up"),
        ("Traps", "Traps: outline trapped doors and placeables in red"),
        ("Sound Ranges", "Sound Ranges: show each placed sound's circles"),
        ("Show Walkmesh", "Walkmesh: show the walkmeshes chosen last, or hide them"),
        ("Walkmesh", "Which walkmeshes: the ground's and the objects'"),
        ("Lighting", "More lighting: Player's Light and Fade Geometry"),
        ("Show Shadows", "Shadows: show the game's shadows, or hide them all"),
        ("Shadows", "Which shadows, and their quality"),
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

/// The reason for the ruling's 1A: in a window 2560 wide the wide row is
/// whole (Lighting, Overlays and Audio unfolded, nothing but To Scratch in
/// More) with nothing selected and with one object selected, which gives
/// the Right Dock its two columns and narrows the row.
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
        for name in ["Lighting", "Overlays", "Audio"] {
            let at = place(&h, name);
            assert_eq!(at, Some(Place::Unfolded), "{name}, selected {selected}: {:?}", places(&h));
        }
        let in_more: Vec<String> =
            (places(&h).into_iter()).filter(|(_, p)| *p == Place::More).map(|(n, _)| n).collect();
        assert_eq!(in_more, ["To Scratch"], "selected {selected}");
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
    let hidden = ["Use Area Lighting", "Shadows", "Player's Light", "Fade Geometry"];
    h.state_mut().settings.hidden_area_tools = hidden.map(String::from).to_vec();
    settle(&mut h);
    assert_eq!(place(&h, "Lighting"), Some(Place::Unfolded), "{:?}", places(&h));
    assert!(h.get_by_label(AREA_HEADER).query_by_label("Lighting").is_none(), "no arrow");
    h.get_by_label(AREA_HEADER).get_by_label("Fog");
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
    assert_eq!(place(&h, "Lighting"), Some(Place::Row));
    if header_open(&h).as_deref() == Some("Lighting") {
        assert!(h.query_by_label("Use Area Lighting").is_some(), "the whole popover");
    }
    close_area_popover(&mut h);
}
