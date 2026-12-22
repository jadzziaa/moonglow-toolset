//! Filtered trees in the blueprint editors: a search opens the categories
//! it finds in once for each change of what is typed, and a category the
//! builder folds while it is there stays folded (reported by a builder:
//! the item's Available Properties held them open, a click on the arrow
//! undone the next frame), as the module tree's and the palette's do.

use egui_kittest::Harness;
use mg_core::ResType;
use mg_ui::Moonglow;

use crate::common::*;

/// Runs a few frames, for a fold's animation to end.
fn frames(h: &mut Harness<'_, Moonglow>) {
    h.run_steps(30);
}

/// Whether any row's label contains `text`.
fn shows(h: &Harness<'_, Moonglow>, text: &str) -> bool {
    h.query_all_by_label_contains(text).next().is_some()
}

/// An item's Available Properties, searched: Cast Spell, opened by the
/// search, folds with a click and with Left, stays folded, and opens again
/// when the search changes.
#[test]
fn a_searched_property_kind_folds() {
    let Some((mut h, _key)) = blueprint_harness("nw_wswls001", "sword_fold", ResType::UTI) else {
        return;
    };
    h.run();
    page(&mut h, "Properties");
    h.run();
    let search =
        |n: &egui_kittest::kittest::AccessKitNode<'_>| n.placeholder() == Some("Search properties");
    h.get(egui_kittest::kittest::by().predicate(search)).scroll_to_me();
    h.run();
    // (Cast Spell opened before the search; subtypes are virtualized, so
    // check a top spell in sight while unfiltered.)
    h.get_by_label("Cast Spell").scroll_to_me();
    h.run();
    h.get_by_label("Cast Spell").click();
    frames(&mut h);
    assert!(shows(&h, "Acid Fog"));
    // Type-ahead reaches an off-screen spell under open Cast Spell and scrolls
    // it into sight.
    h.event(egui::Event::Text("fireball".into()));
    frames(&mut h);
    assert!(shows(&h, "Fireball (10)"), "type-ahead scrolls off-screen spell into sight");
    h.get(egui_kittest::kittest::by().predicate(search)).scroll_to_me();
    h.run();
    type_into_hint(&mut h, "Search properties", "cast fireball");
    frames(&mut h);
    assert!(shows(&h, "Fireball (10)"), "the search opens Cast Spell");
    // Folded with a click on its row: it stays folded.
    h.get_by_label("Cast Spell").click();
    frames(&mut h);
    assert!(!shows(&h, "Fireball (10)"), "Cast Spell folds while the search is there");
    // Another change of the search opens it again.
    // (A space: another search, that finds the same.)
    // (The field given the keys first: the click on the row took them.)
    h.get_all_by_value("cast fireball").next().unwrap().click();
    h.run_steps(3);
    h.get_all_by_value("cast fireball").next().unwrap().type_text(" ");
    frames(&mut h);
    assert!(shows(&h, "Fireball (10)"), "a change of the search opens what it finds");
    // Left on the kind (the keys at its row) folds it too.
    h.get_by_label("Cast Spell").click();
    frames(&mut h);
    h.get_by_label("Cast Spell").click();
    frames(&mut h);
    assert!(shows(&h, "Fireball (10)"), "opened again by a click");
    h.key_press(egui::Key::ArrowLeft);
    frames(&mut h);
    assert!(!shows(&h, "Fireball (10)"), "Left folds Cast Spell while the search is there");
    // Cleared, the list is folded as it was before the search: Cast Spell
    // open (opened before it), Damage Bonus folded.
    in_page(&h, "Properties").get_by_label("Clear").click();
    frames(&mut h);
    h.get_by_label("Cast Spell").scroll_to_me();
    frames(&mut h);
    assert!(shows(&h, "Acid Fog"), "Cast Spell open again, as it was");
    assert!(!shows(&h, "Bludgeoning"), "Damage Bonus folded, as it was");
}

/// A store's Inventory palette, searched: a branch the search opened folds
/// with a click and stays folded, and opens again when the search changes.
#[test]
fn a_searched_palette_branch_folds() {
    let Some((mut h, _key)) = blueprint_harness("nw_storebar01", "store_fold", ResType::UTM) else {
        return;
    };
    h.run();
    page(&mut h, "Inventory");
    settle(&mut h);
    type_into_hint(&mut h, "Find", "longsword");
    frames(&mut h);
    let row = "Longsword";
    assert!(shows(&h, row), "the search opens the branches with a longsword");
    // The innermost branch over the first longsword: the row above it.
    let at = h.query_all_by_label(row).next().unwrap().rect().top();
    let branch = h
        .query_all(egui_kittest::kittest::by())
        // (Every node: the tree's root has no rect, which `rect` takes.)
        .filter(|n| n.accesskit_node().bounding_box().is_some())
        .filter(|n| n.rect().bottom() <= at + 1.0 && n.rect().width() > 100.0)
        .filter(|n| n.accesskit_node().label().is_some_and(|l| !l.is_empty()))
        .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .map(|n| n.accesskit_node().label().unwrap().to_string())
        .unwrap();
    h.get_by_label(&branch).click();
    frames(&mut h);
    let longswords = |h: &Harness<'_, Moonglow>| h.query_all_by_label(row).count();
    assert_eq!(longswords(&h), 0, "{branch} folds while the search is there");
    // (A space: another search, that finds the same.)
    // (The field given the keys first: the click on the row took them.)
    h.get_all_by_value("longsword").next().unwrap().click();
    h.run_steps(3);
    h.get_all_by_value("longsword").next().unwrap().type_text(" ");
    frames(&mut h);
    assert!(longswords(&h) > 0, "a change of the search opens {branch} again");
}

/// A keyed list with fewer rows than its height takes the rows' room, and
/// so does its outline: a magic sword's Assigned Properties (one row) ends
/// above its Add, and the Available Properties searched down to a few rows
/// above the Identified box. (Its outline was the whole 200 and 380
/// points, over the buttons and the box under it.)
#[test]
fn a_short_keyed_list_s_outline_is_its_rows() {
    let Some((mut h, _key)) = blueprint_harness("nw_wswmls010", "sword_outline", ResType::UTI)
    else {
        return;
    };
    h.run();
    page(&mut h, "Properties");
    settle(&mut h);
    let list = |h: &Harness<'_, Moonglow>, name: &str| h.get_by_label(name).rect();
    let assigned = list(&h, "Assigned properties");
    let add = in_page(&h, "Properties").get_by_label("Add").rect();
    assert!(assigned.height() > 0.0);
    assert!(assigned.bottom() <= add.top(), "{assigned:?} over Add {add:?}");
    type_into_hint(&mut h, "Search properties", "cast fireball");
    frames(&mut h);
    let available = list(&h, "Available properties");
    let identified = h.get_by_label("Identified").rect();
    assert!(available.bottom() <= identified.top(), "{available:?} over {identified:?}");
}
