//! Find in Palette on a placed object (a builder's ask: RulesOfOverwatch):
//! from the area view's right-click menu and from the Outliner's (the
//! module tree's, which it shares), the Palette shown on the object's type
//! with the blueprint it was made from selected and in sight, in the
//! Custom palette where the module has it, else the Standard one; where
//! no palette has it, the log says so.

use crate::common::*;
use mg_area::ObjectKind;

/// The window's height: the Outliner under the Module panel has room for
/// its kinds and some rows (as `outliner.rs` has it).
const HEIGHT: f32 = 1000.0;

/// The custom blueprint the module has: a copy of the game's chest.
const CUSTOM: &str = "mg_fip_chest";

/// [`area_ui_app`]'s area (two waypoints) with four placeables: the
/// game's chest (`FIP_STANDARD`), one of the module's own blueprint
/// [`CUSTOM`] (`FIP_CUSTOM`), one of a blueprint there is none of
/// (`FIP_GONE`) and one naming none (`FIP_NONE`); names shown with their
/// ResRefs (Options › General), the Left Dock unfolded and the Outliner
/// drawn. `before` changes the application before its first frame.
fn harness_with(
    name: &str,
    before: impl FnOnce(&mut Moonglow),
) -> Option<(Harness<'static, Moonglow>, ResRef)> {
    let place = |m: &mut Module, game: &mg_rules::GameData, area: ResRef| {
        use mg_module::instances::{Placement, Placing, instance};
        let chest = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let bp = Gff::read(&game.resman.get(&chest).unwrap()).unwrap();
        let mut own = bp.clone();
        own.root.set("TemplateResRef", mg_gff::Value::resref(ResRef::from_str(CUSTOM).unwrap()));
        let named = LocString::from_text(Language::ENGLISH, Gender::Male, b"Find Me Chest");
        own.root.set("LocName", mg_gff::Value::LocString(named));
        m.set_gff(ResKey::parse(CUSTOM, ResType::UTP).unwrap(), &own).unwrap();
        // (In the module's custom palette, as Aurora's Save writes it.)
        let kind = mg_module::palette::BlueprintKind::Placeable;
        let palette = mg_module::palette::rebuild_custom_palette(m, game, kind).unwrap();
        m.set_gff(kind.custom_key(), &palette).unwrap();
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let mut items = Vec::new();
        for (i, (tag, template)) in [
            ("FIP_STANDARD", Some("plc_chest1")),
            ("FIP_CUSTOM", Some(CUSTOM)),
            ("FIP_GONE", Some("mg_fip_gone")),
            ("FIP_NONE", None),
        ]
        .into_iter()
        .enumerate()
        {
            let from = if template == Some(CUSTOM) { &own.root } else { &bp.root };
            let at = Placement { position: [6.0 + 6.0 * i as f32, 30.0, 0.0], rotation: 0.0 };
            let mut item = instance(&placing, ResType::UTP, from, at, &[]).unwrap();
            item.set("Tag", mg_gff::Value::String(tag.as_bytes().to_vec()));
            let template = template.map_or(ResRef::default(), |t| ResRef::from_str(t).unwrap());
            item.set("TemplateResRef", mg_gff::Value::resref(template));
            items.push(item);
        }
        let git_key = ResKey::new(area, ResType::GIT);
        let mut git = m.gff(&git_key).unwrap().unwrap();
        git.root.set("Placeable List", mg_gff::Value::List(items));
        m.set_gff(git_key, &git).unwrap();
    };
    let (mut app, area) = area_ui_app(name, "ttr01", None, 4, None, &place)?;
    put_in(&mut app, Mode::Floating);
    app.settings.name_resrefs = true;
    before(&mut app);
    let mut h = harness(app, AREA_HARNESS_WIDTH, HEIGHT);
    until(&mut h, "the area in front", |h| h.state().area_views.contains_key(&area));
    unfold_left_dock(&mut h);
    until(&mut h, "the Outliner", |h| h.query_by_label(mg_ui::OUTLINER).is_some());
    Some((h, area))
}

/// The Outliner's row whose name holds `words` ("tag FIP_GONE"), if it
/// is laid out.
fn outliner_row<'t>(
    h: &'t Harness<'_, Moonglow>,
    words: &'t str,
) -> Option<egui_kittest::Node<'t>> {
    h.get_by_label(mg_ui::OUTLINER).query_by_label_contains(words)
}

/// The right-click menu of the Outliner's row of the placeable at `index`
/// tagged `tag`, opened: the placeable selected in the view first, which
/// brings its row into sight.
fn open_row_menu(h: &mut Harness<'_, Moonglow>, area: ResRef, index: usize, tag: &str) {
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(ObjectKind::Placeable, index)];
    let words = format!("tag {tag}");
    until(h, "its row in the Outliner", |h| outliner_row(h, &words).is_some());
    // (Its row at rest: brought into sight, it scrolls there.)
    for _ in 0..10 {
        h.step();
    }
    let at = outliner_row(h, &words).unwrap().rect().center();
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    until(h, "the row's menu", |h| h.get_all_by_label("Properties").any(|n| in_menu(&n)));
}

/// The palette's row whose words hold `resref` (names are shown with
/// their ResRefs: "Chest (plc_chest1)"), wholly in sight in the Right
/// Dock and selected.
fn shown_selected(h: &Harness<'_, Moonglow>, resref: &str) -> bool {
    // (Shown, its place known from the frame it is drawn.)
    let Some(dock) = h.state().right_dock_rect().filter(|_| palette_shown(h.state())) else {
        return false;
    };
    let words = format!("({resref})");
    h.query_all_by_label_contains(&words).any(|n| {
        dock.contains_rect(n.rect())
            && n.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
    })
}

/// The palette's blueprint selected (in hand), its type and source.
fn palette_state(
    h: &Harness<'_, Moonglow>,
) -> (Option<ResKey>, mg_module::palette::BlueprintKind, bool) {
    let p = &h.state().palette;
    (p.selected, p.kind, p.custom)
}

/// The game's chest, from the Outliner's menu, with the placeables'
/// Standard palette opened out (Expand All) and scrolled to its end, and
/// the Preview's tab in front: the Palette comes to the front, the
/// chest's row selected and brought into sight.
#[test]
fn find_in_palette_shows_a_standard_blueprint() {
    let Some((mut h, area)) = harness_with("find-in-palette-standard", |app| {
        app.settings.palette_type = Some("utp".into());
        app.actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Palette));
    }) else {
        return;
    };
    settle(&mut h);
    // Every category open, the list at its end: the chest's row far above.
    let dock = right_dock_rect(&h);
    let expand = h.get_all_by_label("Expand All").find(|n| dock.contains(n.rect().center()));
    expand.expect("the palette's Expand All").click();
    settle(&mut h);
    h.hover_at(dock.center());
    for _ in 0..40 {
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -2000.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(1);
    }
    settle(&mut h);
    let in_sight = |h: &Harness<'_, Moonglow>| {
        let dock = right_dock_rect(h);
        h.query_all_by_label_contains("(plc_chest1)").any(|n| dock.contains_rect(n.rect()))
    };
    assert!(!in_sight(&h), "the chest's row out of sight");
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Preview));
    settle(&mut h);
    assert_eq!(h.state().right_dock_shows(), Some(mg_ui::Panel::Preview), "the Preview in front");
    open_row_menu(&mut h, area, 0, "FIP_STANDARD");
    let items = menu_items(&h, "Properties");
    let find = items.iter().position(|i| i == "Find in Palette").expect("Find in Palette");
    assert_eq!(items[find - 1], "Preview", "after Preview: {items:?}");
    popup_item(&h, "Find in Palette").click();
    until(&mut h, "the chest's row selected in sight", |h| shown_selected(h, "plc_chest1"));
    let chest = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
    assert_eq!(
        palette_state(&h),
        (Some(chest), mg_module::palette::BlueprintKind::Placeable, false),
        "the placeables' Standard palette"
    );
    // (It stays in sight once it is: the request is done, the list still.)
    settle(&mut h);
    assert!(shown_selected(&h, "plc_chest1"), "still in sight");
}

/// The module's own blueprint, from the Outliner's menu, with the Right
/// Dock folded away, the palettes on the creatures' type and a search
/// that hides it: the Palette unfolded on the placeables' Custom palette,
/// the search cleared, the row selected and in sight; the choices kept
/// for the next start, as the palette's own buttons keep them. A search
/// that finds it is kept. One of a blueprint no palette has, and one
/// naming none: the log says so, and the palette is left as it was.
/// Several chosen: no Find in Palette (one object at a time).
#[test]
fn find_in_palette_shows_a_custom_blueprint_or_says_there_is_none() {
    let Some((mut h, area)) = harness_with("find-in-palette-custom", |app| {
        app.settings.palette_type = Some("utc".into());
        app.settings.palette_search = "zzzz".into();
        app.actions.push(mg_ui::Action::FoldPalettes);
    }) else {
        return;
    };
    settle(&mut h);
    assert!(!palette_shown(h.state()), "the Right Dock folded");
    open_row_menu(&mut h, area, 1, "FIP_CUSTOM");
    popup_item(&h, "Find in Palette").click();
    until(&mut h, "the custom chest's row selected in sight", |h| shown_selected(h, CUSTOM));
    let own = ResKey::parse(CUSTOM, ResType::UTP).unwrap();
    assert_eq!(
        palette_state(&h),
        (Some(own), mg_module::palette::BlueprintKind::Placeable, true),
        "the placeables' Custom palette"
    );
    let app = h.state();
    assert!(app.palette.filter.is_empty(), "the search that hid it cleared");
    assert_eq!(app.settings.palette_type.as_deref(), Some("utp"), "kept for the next start");
    assert!(app.settings.palette_custom);
    assert!(app.settings.palette_search.is_empty());
    // A search that finds it, on another type: kept.
    {
        let app = h.state_mut();
        app.palette.kind = mg_module::palette::BlueprintKind::Creature;
        app.palette.filter = "find me".into();
        app.palette.selected = None;
    }
    settle(&mut h);
    open_row_menu(&mut h, area, 1, "FIP_CUSTOM");
    popup_item(&h, "Find in Palette").click();
    until(&mut h, "found again", |h| shown_selected(h, CUSTOM));
    assert_eq!(h.state().palette.filter, "find me", "the search that finds it kept");

    // No blueprint of that name: said, the palette as it was.
    let said = h.state().log.entries.len();
    open_row_menu(&mut h, area, 2, "FIP_GONE");
    popup_item(&h, "Find in Palette").click();
    settle(&mut h);
    let new: Vec<String> =
        h.state().log.entries.iter().skip(said).map(|(_, m)| m.clone()).collect();
    assert_eq!(new, ["Find in Palette: no blueprint named mg_fip_gone in the palettes"]);
    assert_eq!(palette_state(&h).0, Some(own), "the palette left as it was");
    // No blueprint named at all.
    let said = h.state().log.entries.len();
    open_row_menu(&mut h, area, 3, "FIP_NONE");
    popup_item(&h, "Find in Palette").click();
    settle(&mut h);
    let new: Vec<String> =
        h.state().log.entries.iter().skip(said).map(|(_, m)| m.clone()).collect();
    assert_eq!(
        new,
        ["Find in Palette: the object names no blueprint (its TemplateResRef is empty)"]
    );
    assert_eq!(palette_state(&h).0, Some(own), "the palette left as it was");

    // Two chosen together: the row's menu has none.
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    let two = vec![(ObjectKind::Placeable, 0), (ObjectKind::Placeable, 1)];
    h.state_mut().area_views.get_mut(&area).unwrap().selection = two;
    settle(&mut h);
    let at = outliner_row(&h, "tag FIP_STANDARD").unwrap().rect().center();
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    until(&mut h, "the row's menu", |h| h.get_all_by_label("Properties").any(|n| in_menu(&n)));
    // (Of several chosen: what is done to them together.)
    let items = menu_items(&h, "Properties");
    assert_eq!(
        items,
        ["Go To", "Adjust Location…", "Copy", "Delete", "Properties"],
        "one at a time"
    );
}

/// The area view's right-click menu on a placed chest has Find in Palette
/// after Preview, which shows the game's chest in the Palette; with two
/// objects selected it is left out (one at a time).
#[test]
fn find_in_palette_from_the_area_view() {
    use glam::Vec3;
    let Some((mut h, area)) = area_harness("find-in-palette-view") else { return };
    h.state_mut().settings.name_resrefs = true;
    let git_key = ResKey::new(area, ResType::GIT);
    {
        use mg_module::instances::{Placement, Placing, instance};
        let app = h.state_mut();
        let game = app.game.as_deref().unwrap();
        let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
        let bp = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
        let none = |_: ResRef| None;
        let placing = Placing { game, item: &none };
        let at = Placement { position: [12.0, 30.0, 0.0], rotation: 0.0 };
        let item = instance(&placing, ResType::UTP, &bp, at, &[]).unwrap();
        let edit = mg_edit::Edit::InsertItem {
            key: git_key,
            path: mg_edit::GffPath::root(),
            list: "Placeable List".into(),
            index: 0,
            item,
        };
        app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", vec![edit])));
    }
    settle(&mut h);
    let right_click = |h: &mut Harness<'_, Moonglow>, p: Vec3| {
        let at = screen(h, area, p);
        h.hover_at(at);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        until(h, "the menu", |h| h.get_all_by_label("Properties").any(|n| in_menu(&n)));
    };
    right_click(&mut h, Vec3::new(12.0, 30.0, 0.3));
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Placeable, 0)]);
    let items = menu_items(&h, "Properties");
    assert_eq!(items[..3], ["Preview", "Inventory", "Find in Palette"], "{items:?}");
    popup_item(&h, "Find in Palette").click();
    until(&mut h, "the chest's row selected in sight", |h| shown_selected(h, "plc_chest1"));
    let chest = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
    assert_eq!(
        palette_state(&h),
        (Some(chest), mg_module::palette::BlueprintKind::Placeable, false)
    );
    // (The chest in hand, as a click on its row puts it: let go.)
    h.state_mut().palette.selected = None;
    settle(&mut h);
    // Two selected: left out.
    h.state_mut().area_views.get_mut(&area).unwrap().selection =
        vec![(ObjectKind::Waypoint, 0), (ObjectKind::Waypoint, 1)];
    settle(&mut h);
    right_click(&mut h, Vec3::new(20.0, 20.0, 0.0));
    let items = menu_items(&h, "Properties");
    assert!(!items.contains(&"Find in Palette".to_string()), "one at a time: {items:?}");
}

/// The palette's own Expand All or Collapse All clicked (the Outliner has
/// its own), then the list at rest.
fn palette_fold(h: &mut Harness<'static, Moonglow>, name: &str) {
    let dock = right_dock_rect(h);
    let button = h.get_all_by_label(name).find(|n| dock.contains(n.rect().center()));
    button.unwrap_or_else(|| panic!("the palette's {name}")).click();
    settle(h);
}

/// The palette's list scrolled to its end (every category open, the
/// chest far above), the blueprint in hand let go of, and the chest's
/// row out of sight.
fn palette_to_its_end(h: &mut Harness<'static, Moonglow>) {
    h.state_mut().palette.selected = None;
    palette_fold(h, "Expand All");
    let dock = right_dock_rect(h);
    h.hover_at(dock.center());
    for _ in 0..60 {
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -2000.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(1);
    }
    settle(h);
    let dock = right_dock_rect(h);
    let seen = h.query_all_by_label_contains("(plc_chest1)").any(|n| dock.contains_rect(n.rect()));
    assert!(!seen, "the chest out of sight");
}

/// Find in Palette on the game's chest (the Outliner's menu), until its
/// row or cell is selected and in sight.
fn find_the_chest(h: &mut Harness<'static, Moonglow>, area: ResRef) {
    open_row_menu(h, area, 0, "FIP_STANDARD");
    popup_item(h, "Find in Palette").click();
    until(h, "the chest selected in sight", |h| shown_selected(h, "plc_chest1"));
    let chest = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
    assert_eq!(palette_state(h).0, Some(chest));
    // (And still once the request is done.)
    settle(h);
    assert!(shown_selected(h, "plc_chest1"), "still in sight");
}

/// The placeables grouped by the project's grouping (Group by, as
/// TDoD's project has it: a group of chests, Other last): Find in Palette
/// finds the chest in the palette as grouped, with every group folded
/// (Collapse All), and again with every group open and the list scrolled
/// to its end, the group's row open and the chest selected and in sight.
#[test]
fn find_in_palette_finds_a_blueprint_in_a_grouped_palette() {
    let name = "find-in-palette-grouped";
    let Some((mut h, area)) = harness_with(name, |app| {
        // (The project's groupings beside the module, read as it opens.)
        let dir = mg_testkit::test_output().join(format!("ui-area-{name}"));
        let groupings = "[palette.kind]\ntypes = [\"utp\"]\n[[palette.kind.group]]\n\
                         name = \"Chests\"\ntypes = [\"utp\"]\nnames = [\"chest\"]\n";
        std::fs::write(dir.join("area.moonglow.toml"), groupings).unwrap();
        app.open_module(&dir.join("area.mod"));
        let warnings = &app.ws.as_ref().unwrap().module.project_file.warnings;
        assert!(warnings.is_empty(), "{warnings:?}");
        app.settings.palette_type = Some("utp".into());
        app.settings.palette_group_by.insert("utp".into(), "kind".into());
        app.actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Palette));
    }) else {
        return;
    };
    settle(&mut h);
    // (The Chests group's row: whether it is open, if it is there.)
    let group = |h: &Harness<'_, Moonglow>| -> Option<bool> {
        let row = h
            .query_all_by_label_contains("Chests (")
            .find(|n| n.accesskit_node().label().is_some_and(|l| l.starts_with("Chests (")))?;
        Some(row.accesskit_node().data().is_expanded() == Some(true))
    };
    assert!(group(&h).is_some(), "grouped: the Chests group's row");
    // Every group folded.
    palette_fold(&mut h, "Collapse All");
    assert!(
        !h.query_all_by_label_contains("(plc_chest1)").any(|_| true),
        "the chest's row folded away"
    );
    find_the_chest(&mut h, area);
    assert_eq!(group(&h), Some(true), "its group opened");
    // Every group open, the list at its end.
    h.key_press(egui::Key::Escape);
    palette_to_its_end(&mut h);
    find_the_chest(&mut h, area);
}

/// The palette's Gallery: Find in Palette on the game's chest, with every
/// category open and the list scrolled to its end, selects its cell and
/// brings it into sight; the module's own blueprint, in the Custom
/// palette's Gallery, the same. (No GPU: the cells' places are the grid's
/// arithmetic, drawn with or without their pictures.)
#[test]
fn find_in_palette_finds_a_blueprint_in_the_gallery() {
    let Some((mut h, area)) = harness_with("find-in-palette-gallery", |app| {
        app.settings.palette_type = Some("utp".into());
        app.settings.palette_gallery = true;
        app.actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Palette));
    }) else {
        return;
    };
    settle(&mut h);
    palette_to_its_end(&mut h);
    assert!(h.query_all_by_label("Pictures").next().is_some(), "the Gallery's grids");
    find_the_chest(&mut h, area);
    // The module's own, in the Custom palette's Gallery.
    open_row_menu(&mut h, area, 1, "FIP_CUSTOM");
    popup_item(&h, "Find in Palette").click();
    until(&mut h, "the custom chest's cell selected in sight", |h| shown_selected(h, CUSTOM));
    assert!(h.state().palette.custom, "the Custom palette");
}

/// The Outliner with the keys: the context menu's key opens the cursor's
/// row's menu, the rows a right click gives, its first row with the
/// keyboard; Escape closes it, the cursor kept.
#[test]
fn the_outliner_s_menu_opens_by_the_keys() {
    use crate::menu_groups::{focused_label, press_menu_key};
    let Some((mut h, area)) = harness_with("outliner-menu-key", |_| {}) else { return };
    open_row_menu(&mut h, area, 0, "FIP_STANDARD");
    let clicked = menu_items(&h, "Properties");
    for _ in 0..2 {
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
    }
    for menu in [false, true] {
        // (A click on the row: the Outliner has the keys, its cursor there.)
        outliner_row(&h, "tag FIP_STANDARD").unwrap().click();
        settle(&mut h);
        let cursor = h.state().outliner_cursor_for_test();
        assert!(cursor.is_some(), "its cursor");
        press_menu_key(&mut h, menu);
        assert_eq!(menu_items(&h, "Properties"), clicked, "menu key {menu}");
        assert_eq!(focused_label(&h).as_deref(), Some(clicked[0].as_str()), "its first row");
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        assert!(h.query_all_by_label("Properties").all(|n| !in_menu(&n)), "closed");
        assert_eq!(h.state().outliner_cursor_for_test(), cursor, "the cursor kept");
    }
}
