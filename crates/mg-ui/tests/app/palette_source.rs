//! The palette by where a blueprint comes from: the built-in Source
//! grouping's Filter, and the project file's `[palette] stock`, which
//! marks the game's own blueprints or leaves them out (Show the Game's
//! Blueprints shows them again for the session).

use crate::common::*;
use mg_module::palette::BlueprintKind;

/// A module (`sample_module`) with two placeables of its own, made from
/// the game's chest, and `toml` as its project file; its window on the
/// placeables' palette, the Standard one.
fn source_harness(
    root: &std::path::Path,
    name: &str,
    toml: Option<&str>,
) -> Harness<'static, Moonglow> {
    use mg_edit::{Command, Edit};
    let dir = mg_testkit::scratch_dir(name);
    let path = sample_module(&dir);
    if let Some(toml) = toml {
        std::fs::write(dir.join("sample.moonglow.toml"), toml).unwrap();
    }
    let mut app = game_app(root, None);
    app.open_module(&path);
    assert!(app.ws.as_ref().unwrap().module.project_file.warnings.is_empty());
    let game = app.game.as_deref().unwrap();
    let chest = Gff::read(&game.resman.get_named("plc_chest1", ResType::UTP).unwrap()).unwrap();
    let edits = [("my_chest_a", "Oak Chest"), ("my_chest_b", "Iron Chest")]
        .iter()
        .map(|(r, n)| {
            let key = ResKey::parse(r, ResType::UTP).unwrap();
            let mut g = chest.clone();
            g.root.set("TemplateResRef", mg_gff::Value::resref(key.resref));
            let ls = LocString::from_text(Language::ENGLISH, Gender::Male, *n);
            g.root.set("LocName", mg_gff::Value::LocString(ls));
            Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) }
        })
        .collect();
    app.ws.as_mut().unwrap().apply(Command::new("chests", edits)).unwrap();
    show_palette(&mut app);
    app.palette.kind = BlueprintKind::Placeable;
    (app.palette.tiles, app.palette.custom) = (false, false);
    app.palette.filter.clear();
    app.settings.name_resrefs = true;
    let mut h = harness(app, 900.0, 1000.0);
    settle(&mut h);
    h
}

/// The palette's More (the rightmost of the window's: the main window's
/// toolbar has one too).
fn more<'h>(h: &'h Harness<'_, Moonglow>) -> egui_kittest::Node<'h> {
    h.get_all_by_label("More").max_by(|a, b| a.rect().left().total_cmp(&b.rect().left())).unwrap()
}

/// The toolbar's count: "N of M items" (filtered) or "N items".
fn items(h: &Harness<'_, Moonglow>) -> (usize, Option<usize>) {
    let label = h
        .query_all_by_label_contains(" item")
        .filter_map(|n| n.accesskit_node().label().or_else(|| n.accesskit_node().value()))
        .find(|l| l.ends_with(" items") || l.ends_with(" item"))
        .expect("the toolbar's count");
    let words: Vec<&str> = label.split_whitespace().collect();
    let n = words[0].parse().unwrap();
    (n, (words[1] == "of").then(|| words[2].parse().unwrap()))
}

/// Source, in every project's Filter with no project file: Source: Game
/// lets the game's blueprints through and Source: Module the module's;
/// together (OR) both; in the Custom palette, Game none of the module's.
/// Group by offers it too.
#[test]
fn the_source_filter_lets_through_where_blueprints_come_from() {
    let root = mg_testkit::corpus!();
    let mut h = source_harness(&root, "ui-palette-source-filter", None);
    let chosen = |h: &Harness<'_, Moonglow>| h.state().settings.palette_filter.get("utp").cloned();
    let (all, _) = items(&h);
    assert!(all > 100, "the game's placeables: {all}");
    h.get_by_label("Filter").click();
    settle(&mut h);
    h.get_by_label("Source: Game").click();
    settle(&mut h);
    assert_eq!(chosen(&h), Some(vec!["source/Game".to_string()]));
    assert_eq!(items(&h), (all, Some(all)), "the Standard palette is the game's");
    h.get_by_label("Source: Game").click();
    settle(&mut h);
    h.get_by_label("Source: Module").click();
    settle(&mut h);
    assert_eq!(chosen(&h), Some(vec!["source/Module".to_string()]));
    assert_eq!(items(&h), (0, Some(all)), "none of the module's in the Standard palette");
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    // The Custom palette: the module's two chests.
    h.state_mut().palette.custom = true;
    settle(&mut h);
    let (two, of) = items(&h);
    assert_eq!(two, 2, "the module's chests");
    h.state_mut().settings.palette_filter.insert("utp".into(), vec!["source/Game".into()]);
    settle(&mut h);
    assert_eq!(items(&h), (0, of));
    h.state_mut().settings.palette_filter.clear();
    // Group by Source: the module's group, with its two.
    h.state_mut().settings.palette_group_by.insert("utp".into(), "source".into());
    settle(&mut h);
    let module = h.query_all_by_label_contains("Module (").find_map(|n| n.accesskit_node().label());
    assert_eq!(module.as_deref(), Some("Module (2)"));
}

/// `[palette] stock = "mark"`: a "game" mark beside each of the game's
/// blueprints, none beside the module's.
#[test]
fn the_game_s_blueprints_are_marked() {
    let toml = "[palette]\nstock = \"mark\"\n";
    let root = mg_testkit::corpus!();
    let mut h = source_harness(&root, "ui-palette-stock-mark", Some(toml));
    h.state_mut().palette.filter = "plc_chest1".into();
    settle(&mut h);
    let row = h.get_by_label("Chest (plc_chest1)").rect();
    let marks: Vec<egui::Rect> = h.query_all_by_label("game").map(|n| n.rect()).collect();
    assert!(
        marks.iter().any(|m| (m.center().y - row.center().y).abs() < 4.0 && m.left() > row.right()),
        "a mark after the row: {marks:?} against {row:?}"
    );
    // The module's own: no mark.
    h.state_mut().palette.custom = true;
    h.state_mut().palette.filter = "my_chest".into();
    settle(&mut h);
    h.get_by_label("Oak Chest (my_chest_a)");
    assert_eq!(h.query_all_by_label("game").count(), 0);
    // Without stock, none.
    h.state_mut().palette.custom = false;
    h.state_mut().palette.filter = "plc_chest1".into();
    let ws = h.state_mut().ws.as_mut().unwrap();
    ws.module.project_file.apply("moonglow.toml", "[palette]\nstock = \"show\"\n", false);
    settle(&mut h);
    h.get_by_label("Chest (plc_chest1)");
    assert_eq!(h.query_all_by_label("game").count(), 0);
}

/// `[palette] stock = "hide"`: the game's blueprints are out of the
/// Standard palette and its search, the list says so, the module's stay;
/// More › Show the Game's Blueprints shows them for the session, and off
/// again leaves them out. Find in Palette of one of the game's shows
/// them. The Filter's Source: Game then counts none.
#[test]
fn the_game_s_blueprints_are_hidden_until_shown_for_the_session() {
    let toml = "[palette]\nstock = \"hide\"\n";
    let root = mg_testkit::corpus!();
    let mut h = source_harness(&root, "ui-palette-stock-hide", Some(toml));
    assert_eq!(items(&h), (0, None), "the Standard palette is the game's alone");
    h.get_by_label("The game's blueprints are hidden");
    h.state_mut().palette.filter = "chest".into();
    settle(&mut h);
    assert_eq!(items(&h).0, 0, "nor found by the search");
    h.state_mut().palette.custom = true;
    settle(&mut h);
    assert_eq!(items(&h).0, 2, "the module's two found");
    h.state_mut().palette.filter.clear();
    h.state_mut().palette.custom = false;
    settle(&mut h);
    // Shown for the session from More.
    more(&h).click();
    settle(&mut h);
    h.get_by_label("Show the Game's Blueprints").click();
    settle(&mut h);
    assert!(h.state().palette.show_stock);
    let (all, _) = items(&h);
    assert!(all > 100, "the game's placeables again: {all}");
    assert!(h.query_by_label("The game's blueprints are hidden").is_none());
    assert!(!h.state().settings.palette_filter.contains_key("utp"), "no setting changed");
    more(&h).click();
    settle(&mut h);
    h.get_by_label("Show the Game's Blueprints").click();
    settle(&mut h);
    assert_eq!(items(&h), (0, None), "hidden again");
    // Find in Palette of one of the game's: shown, and selected.
    let chest = mg_core::ResRef::from_str("plc_chest1").unwrap();
    mg_ui::palette_view::find_in_palette(h.state_mut(), BlueprintKind::Placeable, Some(chest));
    settle(&mut h);
    assert!(h.state().palette.show_stock, "shown for the session");
    assert_eq!(h.state().palette.selected.map(|k| k.resref), Some(chest));
    // Source: Game, hidden: nothing passes.
    h.state_mut().palette.show_stock = false;
    h.state_mut().settings.palette_filter.insert("utp".into(), vec!["source/Game".into()]);
    settle(&mut h);
    assert_eq!(items(&h).0, 0);
}

/// The header of the branch that begins with `start` ("Favorites ("),
/// if the palette draws it.
fn branch(h: &Harness<'_, Moonglow>, start: &str) -> Option<String> {
    h.query_all_by_label_contains(start)
        .filter_map(|n| n.accesskit_node().label())
        .find(|l| l.starts_with(start))
}

/// Favorites and Recent follow `stock`: with "hide" the game's
/// blueprints are out of them too (a module's are not), with "mark"
/// they are marked there; and the module's own copy of a game's
/// blueprint (its ResRef) is the module's, unmarked in the Standard
/// palette, from the moment it is made.
#[test]
fn favorites_recent_and_the_module_s_copies_follow_stock() {
    use mg_edit::{Command, Edit};
    let root = mg_testkit::corpus!();
    let toml = "[palette]\nstock = \"hide\"\n";
    let mut h = source_harness(&root, "ui-palette-stock-remembered", Some(toml));
    {
        let s = &mut h.state_mut().settings;
        s.palette_favorites = vec!["utp:plc_chest1".into(), "utp:my_chest_a".into()];
        s.palette_recent = vec!["utp:plc_chest2".into()];
    }
    settle(&mut h);
    assert_eq!(branch(&h, "Favorites ("), None, "the Standard palette's favorites: none left");
    assert_eq!(branch(&h, "Recent ("), None);
    assert!(h.query_by_label_contains("(plc_chest1)").is_none());
    h.state_mut().palette.custom = true;
    settle(&mut h);
    assert_eq!(branch(&h, "Favorites (").as_deref(), Some("Favorites (1)"), "the module's");
    h.state_mut().palette.custom = false;
    // Marked: in Favorites and Recent too.
    let ws = h.state_mut().ws.as_mut().unwrap();
    ws.module.project_file.apply("moonglow.toml", "[palette]\nstock = \"mark\"\n", false);
    settle(&mut h);
    assert_eq!(branch(&h, "Favorites (").as_deref(), Some("Favorites (1)"));
    assert_eq!(branch(&h, "Recent (").as_deref(), Some("Recent (1)"));
    // (Opened where they are closed.)
    for label in ["Favorites (1)", "Recent (1)"] {
        let header = h.get_by_label(label).rect();
        let under = |h: &Harness<'_, Moonglow>| {
            h.query_all_by_label_contains("(plc_chest").any(|n| {
                let r = n.rect();
                r.top() >= header.bottom() - 1.0 && r.top() < header.bottom() + 30.0
            })
        };
        if !under(&h) {
            h.get_by_label(label).click();
            settle(&mut h);
        }
        assert!(under(&h), "{label} open");
    }
    let marks = h.query_all_by_label("game").count();
    assert!(marks >= 2, "the favorite and the recent one marked: {marks}");
    // The module's copy of plc_chest1: the Standard palette's row of it
    // is the module's, so not marked.
    let game = h.state().game.clone().unwrap();
    let chest = game.resman.get_named("plc_chest1", ResType::UTP).unwrap().to_vec();
    drop(game);
    let key = ResKey::parse("plc_chest1", ResType::UTP).unwrap();
    let edit = Edit::SetResource { key, data: Some(chest) };
    h.state_mut().ws.as_mut().unwrap().apply(Command::new("copy", vec![edit])).unwrap();
    h.state_mut().settings.palette_favorites.clear();
    h.state_mut().settings.palette_recent.clear();
    h.state_mut().palette.filter = "plc_chest1".into();
    settle(&mut h);
    h.get_by_label("Chest (plc_chest1)");
    assert_eq!(h.query_all_by_label("game").count(), 0, "the module's own copy");
}
