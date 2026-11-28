//! The wizards' lists take the keys of a list box (Aurora's): the arrows,
//! Home and End, Page Up and Page Down, and letters typed in quick
//! succession (a prefix; the same letter again goes round the rows that
//! begin with it; a pause starts over), only while the list has the
//! keyboard (a click on it, or the page's opening where it has no text
//! field), so typing in the Area Wizard's name field never moves it.

use crate::common::*;
use egui::Key;
use mg_ui::{AreaWizard, Wizard};

/// The names of the tilesets of the wizard below, in the order the list
/// shows them (a few begin alike; "Crypt" is hidden by the project).
const NAMES: [&str; 12] = [
    "Castle Exterior",
    "Castle Interior",
    "Cave",
    "City Exterior",
    "Crypt",
    "Desert",
    "Dungeon",
    "Forest",
    "Frozen Wastes",
    "Rural",
    "Sewers",
    "Tundra",
];

/// The Area Wizard over `NAMES` (more of them as `extra`, to make the
/// list scroll), the project hiding Crypt, with no game: the window's
/// first page.
fn area_wizard(extra: usize) -> Harness<'static, Moonglow> {
    let mut tilesets: Vec<mg_module::new::TilesetChoice> = NAMES
        .iter()
        .enumerate()
        .map(|(i, n)| mg_module::new::TilesetChoice {
            resref: ResRef::from_str(&format!("tts{i:02}")).unwrap(),
            name: n.to_string(),
        })
        .collect();
    tilesets.extend((0..extra).map(|i| mg_module::new::TilesetChoice {
        resref: ResRef::from_str(&format!("tte{i:02}")).unwrap(),
        name: format!("Zone {i:02}"),
    }));
    let mut w = AreaWizard::new(tilesets, 0);
    w.hidden = vec![ResRef::from_str("tts04").unwrap()];
    w.selected = Some(0);
    let mut h = timed_harness(app_with(Vec::new()), 1200.0, 900.0);
    h.state_mut().wizard = Some(Wizard::NewArea(w));
    settle(&mut h);
    h
}

fn wizard(h: &Harness<'_, Moonglow>) -> AreaWizard {
    match &h.state().wizard {
        Some(Wizard::NewArea(w)) => w.clone(),
        _ => panic!("the Area Wizard is open"),
    }
}

/// The name of the tileset chosen.
fn chosen(h: &Harness<'_, Moonglow>) -> String {
    let w = wizard(h);
    w.tilesets[w.selected.expect("a tileset is chosen")].name.clone()
}

/// A key pressed, and the window's work done.
fn press(h: &mut Harness<'_, Moonglow>, key: Key) {
    h.key_press(key);
    settle(h);
}

/// `text` typed as a keyboard does: each letter's key and its text.
fn type_letters(h: &mut Harness<'_, Moonglow>, text: &str) {
    for c in text.chars() {
        let key = Key::from_name(&c.to_ascii_uppercase().to_string()).expect("a letter");
        h.input_mut().events.push(egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
        h.input_mut().events.push(egui::Event::Text(c.to_string()));
        h.run_steps(1);
        h.input_mut().events.push(egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed: false,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(1);
    }
    settle(h);
}

/// The tileset list given the keys: a click on the row chosen.
fn give_keys(h: &mut Harness<'_, Moonglow>, name: &str) {
    h.get_by_label(name).click();
    settle(h);
    assert_eq!(chosen(h), name);
}

#[test]
fn the_area_wizard_s_arrows_home_and_end_move_the_tileset_chosen() {
    let mut h = area_wizard(0);
    give_keys(&mut h, "Cave");
    press(&mut h, Key::ArrowDown);
    assert_eq!(chosen(&h), "City Exterior");
    // (Crypt is hidden: the list goes on past it.)
    press(&mut h, Key::ArrowDown);
    assert_eq!(chosen(&h), "Desert");
    press(&mut h, Key::ArrowUp);
    assert_eq!(chosen(&h), "City Exterior");
    press(&mut h, Key::End);
    assert_eq!(chosen(&h), "Tundra");
    press(&mut h, Key::ArrowDown);
    assert_eq!(chosen(&h), "Tundra", "the end stops it");
    press(&mut h, Key::Home);
    assert_eq!(chosen(&h), "Castle Exterior");
    press(&mut h, Key::ArrowUp);
    assert_eq!(chosen(&h), "Castle Exterior", "the start stops it");
    // Enter and a double click are as they were: the double click goes on.
    assert_eq!(wizard(&h).page, 0);
}

#[test]
fn the_area_wizard_s_page_keys_move_by_a_page_and_keep_the_row_in_sight() {
    let mut h = area_wizard(40);
    give_keys(&mut h, "Castle Exterior");
    let in_sight = |h: &Harness<'_, Moonglow>, name: &str| {
        let top = h.get_by_label("Tileset").rect().bottom();
        let bottom = h.get_by_label("Next >").rect().top();
        let r = h.get_by_label(name).rect();
        r.top() >= top && r.bottom() <= bottom
    };
    let index = |h: &Harness<'_, Moonglow>| wizard(h).selected.unwrap();
    press(&mut h, Key::PageDown);
    let page = index(&h);
    assert!((3..30).contains(&page), "a page of the rows in sight, not {page}");
    assert!(in_sight(&h, &chosen(&h)), "{} is scrolled into sight", chosen(&h));
    press(&mut h, Key::PageDown);
    // (Crypt, hidden, is not a row: places are among those shown.)
    let place = |i: usize| if i > 4 { i - 1 } else { i };
    assert_eq!(place(index(&h)), 2 * place(page), "a second page, as far");
    press(&mut h, Key::PageUp);
    assert_eq!(index(&h), page);
    press(&mut h, Key::PageUp);
    assert_eq!(chosen(&h), "Castle Exterior");
    press(&mut h, Key::End);
    assert_eq!(chosen(&h), "Zone 39");
    assert!(in_sight(&h, "Zone 39"), "End scrolls to the last");
    press(&mut h, Key::Home);
    assert!(in_sight(&h, "Castle Exterior"), "Home scrolls back");
}

#[test]
fn the_area_wizard_s_tilesets_go_to_the_letters_typed() {
    let mut h = area_wizard(0);
    give_keys(&mut h, "Cave");
    // A letter: the next row that begins with it.
    type_letters(&mut h, "d");
    assert_eq!(chosen(&h), "Desert");
    advance_clock(&mut h, 2.0);
    // Its first letters, in either case: the first row they begin.
    type_letters(&mut h, "FR");
    assert_eq!(chosen(&h), "Frozen Wastes");
    advance_clock(&mut h, 2.0);
    type_letters(&mut h, "fo");
    assert_eq!(chosen(&h), "Forest");
    advance_clock(&mut h, 2.0);
    // The same letter again goes round the rows that begin with it
    // (Crypt, hidden, is not one of them).
    type_letters(&mut h, "c");
    assert_eq!(chosen(&h), "Castle Exterior");
    type_letters(&mut h, "c");
    assert_eq!(chosen(&h), "Castle Interior");
    type_letters(&mut h, "c");
    assert_eq!(chosen(&h), "Cave");
    type_letters(&mut h, "c");
    assert_eq!(chosen(&h), "City Exterior");
    type_letters(&mut h, "c");
    assert_eq!(chosen(&h), "Castle Exterior", "round the end");
    // A letter no row begins with leaves it.
    advance_clock(&mut h, 2.0);
    type_letters(&mut h, "q");
    assert_eq!(chosen(&h), "Castle Exterior");
}

#[test]
fn a_pause_starts_the_letters_typed_over() {
    let mut h = area_wizard(0);
    give_keys(&mut h, "Cave");
    type_letters(&mut h, "s");
    assert_eq!(chosen(&h), "Sewers");
    // Quickly: "se" are both its. After a pause "e" begins nothing.
    type_letters(&mut h, "e");
    assert_eq!(chosen(&h), "Sewers", "s and e, one word");
    advance_clock(&mut h, 2.0);
    type_letters(&mut h, "e");
    assert_eq!(chosen(&h), "Sewers", "e alone begins no name: it stays");
    advance_clock(&mut h, 2.0);
    // After a pause "d" is a new word, not "sed" or "ed".
    type_letters(&mut h, "d");
    assert_eq!(chosen(&h), "Desert");
    type_letters(&mut h, "u");
    assert_eq!(chosen(&h), "Dungeon", "d and u, one word: du");
}

#[test]
fn the_hidden_tilesets_are_skipped_and_shown_again_with_the_check_box() {
    let mut h = area_wizard(0);
    give_keys(&mut h, "City Exterior");
    // (The c goes to the next row that begins with it, round the end; "cr"
    // begins none shown, so it stays there.)
    type_letters(&mut h, "cr");
    assert_eq!(chosen(&h), "Castle Exterior", "Crypt is hidden: nothing begins cr");
    h.get_by_label_contains("Show hidden tilesets").click();
    settle(&mut h);
    advance_clock(&mut h, 2.0);
    give_keys(&mut h, "City Exterior");
    press(&mut h, Key::ArrowDown);
    assert_eq!(chosen(&h), "Crypt", "shown, it is a row of the list");
}

#[test]
fn typing_the_name_leaves_the_tilesets_alone_and_down_hands_the_keys_over() {
    let mut h = area_wizard(0);
    // The name's field has the keyboard as the wizard opens.
    let before = wizard(&h).selected;
    h.input_mut().events.push(egui::Event::Text("Tundra".into()));
    settle(&mut h);
    for key in [Key::ArrowUp, Key::End, Key::Home] {
        press(&mut h, key);
    }
    assert_eq!(wizard(&h).selected, before, "the field's keys are not the list's");
    assert!(wizard(&h).name.contains("Tundra"), "the name was typed: {}", wizard(&h).name);
    // Down goes from the field into the list (the first row the keys
    // are, from the one chosen), and what is typed then picks a row.
    press(&mut h, Key::ArrowDown);
    assert_eq!(chosen(&h), "Castle Interior");
    let name = wizard(&h).name;
    type_letters(&mut h, "t");
    assert_eq!(chosen(&h), "Tundra");
    assert_eq!(wizard(&h).name, name, "the name is as it was");
}

#[test]
fn the_creature_wizard_s_faction_list_has_the_keys_as_its_page_opens() {
    let Some(mut h) = game_harness("keys-creature-factions") else { return };
    let mut w = mg_ui::creature_wizard::CreatureWizard::default();
    (w.page, w.race, w.faction) = (4, Some(6), 2);
    h.state_mut().creature_wizard = Some(w);
    settle(&mut h);
    let faction = |h: &Harness<'_, Moonglow>| h.state().creature_wizard.as_ref().unwrap().faction;
    // (No click: the list has the keyboard where the page has no field.)
    press(&mut h, Key::ArrowDown);
    assert_eq!(faction(&h), 3);
    press(&mut h, Key::Home);
    assert_eq!(faction(&h), 1);
    press(&mut h, Key::End);
    assert_eq!(faction(&h), 4);
    advance_clock(&mut h, 2.0);
    type_letters(&mut h, "h");
    assert_eq!(faction(&h), 1, "Hostile");
    advance_clock(&mut h, 2.0);
    type_letters(&mut h, "me");
    assert_eq!(faction(&h), 3, "Merchant");
}

#[test]
fn the_creature_wizard_s_races_and_classes_and_the_item_types_have_the_keys() {
    let Some(mut h) = game_harness("keys-creature-races") else { return };
    // The racial types.
    let w = mg_ui::creature_wizard::CreatureWizard { page: 1, ..Default::default() };
    h.state_mut().creature_wizard = Some(w);
    settle(&mut h);
    let race = |h: &Harness<'_, Moonglow>| h.state().creature_wizard.as_ref().unwrap().race;
    press(&mut h, Key::Home);
    let first = race(&h).expect("Home chose the first racial type");
    press(&mut h, Key::ArrowDown);
    let second = race(&h).expect("Down chose the next");
    assert_ne!(first, second);
    press(&mut h, Key::ArrowUp);
    assert_eq!(race(&h), Some(first));
    press(&mut h, Key::End);
    let last = race(&h).unwrap();
    assert_ne!(last, first);
    // The classes (not those added).
    let mut w = mg_ui::creature_wizard::CreatureWizard::default();
    (w.page, w.race) = (2, Some(6));
    h.state_mut().creature_wizard = Some(w);
    settle(&mut h);
    let class =
        |h: &Harness<'_, Moonglow>| h.state().creature_wizard.as_ref().unwrap().chosen_class;
    press(&mut h, Key::Home);
    let first = class(&h).expect("Home chose the first class");
    press(&mut h, Key::ArrowDown);
    assert_ne!(class(&h), Some(first));
    press(&mut h, Key::End);
    assert!(class(&h).is_some());
    // The Blueprint Wizard's item types.
    h.state_mut().creature_wizard = None;
    h.state_mut().blueprint_wizard = Some(mg_ui::blueprint_wizard::BlueprintWizard::new(
        mg_module::palette::BlueprintKind::Item,
    ));
    settle(&mut h);
    let item = |h: &Harness<'_, Moonglow>| h.state().blueprint_wizard.as_ref().unwrap().base_item;
    assert_eq!(item(&h), None);
    press(&mut h, Key::Home);
    let first = item(&h).expect("Home chose the first item type");
    press(&mut h, Key::ArrowDown);
    assert_ne!(item(&h), Some(first));
    press(&mut h, Key::ArrowUp);
    assert_eq!(item(&h), Some(first));
}

#[test]
fn enter_is_still_next_with_the_tileset_list_having_the_keys() {
    let mut h = area_wizard(0);
    give_keys(&mut h, "Cave");
    press(&mut h, Key::ArrowDown);
    press(&mut h, Key::Enter);
    assert_eq!(wizard(&h).page, 1, "Enter goes on from the list, as from a double click");
}

/// The Store Setup Wizard's store page: the stores listed, the list given
/// the keyboard by a click on a store, then Down, End, Home and a letter
/// typed (a store whose name begins with it).
#[test]
fn the_store_wizard_s_stores_take_the_keys() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    // (A module whose start area holds a creature: the shopkeeper.)
    let dir = mg_testkit::scratch_dir("ui-wizard-keys-store-list");
    let path = sample_module(&dir);
    let mut m = Module::open(&path).unwrap();
    let mut g = Gff::new(*b"GIT ");
    let mut keeper = mg_gff::Struct::new(9);
    keeper.set("Tag", mg_gff::Value::String(b"keeper".to_vec()));
    g.root.set("Creature List", mg_gff::Value::List(vec![keeper]));
    m.set(ResKey::parse("start", ResType::GIT).unwrap(), g.to_bytes().unwrap());
    m.save().unwrap();
    let mut app = game_app(&root, None);
    app.open_module(&path);
    let mut h = harness(app, 1000.0, 800.0);
    mg_ui::store_wizard::open(
        h.state_mut(),
        ResRef::from_str("start").unwrap(),
        "Creature List",
        0,
    );
    settle(&mut h);
    h.state_mut().store_wizard.as_mut().expect("the wizard").page =
        mg_ui::store_wizard::Page::Store;
    settle(&mut h);
    let store = |h: &Harness<'_, Moonglow>| h.state().store_wizard.as_ref().unwrap().store;
    // A store's row, by the ResRef its label ends with.
    let label_of = |h: &Harness<'_, Moonglow>, r: ResRef| -> String {
        let end = format!("({r})");
        h.query_all_by(|n| n.label().is_some_and(|l| l.ends_with(&end)))
            .next()
            .and_then(|n| n.accesskit_node().label())
            .expect("the store's row is in the list")
            .to_string()
    };
    // The keys are given by a click on a store: the first row in sight.
    let rows: Vec<String> = h
        .query_all_by(|n| n.label().is_some_and(|l| l.ends_with(')') && l.contains(" (")))
        .filter_map(|n| n.accesskit_node().label().map(|l| l.to_string()))
        .collect();
    assert!(rows.len() >= 3, "the game has stores: {rows:?}");
    h.get_by_label(&rows[1]).click();
    settle(&mut h);
    let second = store(&h).expect("a click chose it");
    press(&mut h, Key::Home);
    let first = store(&h).expect("Home chose the first");
    assert_ne!(first, second);
    press(&mut h, Key::ArrowDown);
    assert_eq!(store(&h), Some(second), "Down goes to the next");
    press(&mut h, Key::End);
    let last = store(&h).expect("End chose the last");
    assert_ne!(last, first);
    press(&mut h, Key::ArrowDown);
    assert_eq!(store(&h), Some(last), "the end stops it");
    // A letter goes to a store that begins with it: the first row's.
    let letter = label_of(&h, first).chars().next().unwrap().to_ascii_lowercase();
    advance_clock(&mut h, 2.0);
    type_letters(&mut h, &letter.to_string());
    let typed = store(&h).expect("a store");
    let name = label_of(&h, typed);
    assert!(name.to_lowercase().starts_with(letter), "{name} begins with {letter}");
    assert_ne!(typed, last, "it moved off the last");
}
