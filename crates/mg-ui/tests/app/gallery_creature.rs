//! The Appearance Gallery's double click through to Finish: the blueprint
//! its wizard makes.

use crate::appearance_tab::{cells_of, grid_of, kind, open_gallery};
use crate::common::*;
use mg_ui::appearance_gallery::Kind;

/// appearance.2da rows, each other than the races' defaults below and
/// than each other.
const GALLERY: usize = 8; // Badger
const PICKED: usize = 10; // Bat

fn look_name(h: &Harness<'_, Moonglow>, table: &str, column: &str, row: usize) -> String {
    let game = h.state().game.as_deref().unwrap();
    let t = game.table(table).unwrap();
    let strref = t.get_int(row, column).unwrap() as u32;
    game.string(mg_core::StrRef(strref)).unwrap().to_string()
}

/// A race's default appearance (racialtypes.2da), and its name.
fn race(h: &Harness<'_, Moonglow>, race: usize) -> (i64, String) {
    let game = h.state().game.as_deref().unwrap();
    let look = game.table("racialtypes").unwrap().get_int(race, "Appearance").unwrap();
    (i64::from(look), look_name(h, "racialtypes", "Name", race))
}

fn window(name: &str) -> Option<Harness<'static, Moonglow>> {
    let root = mg_testkit::nwn_root()?;
    let dir = mg_testkit::scratch_dir(&format!("ui-gallery-creature-{name}"));
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    let mut h = harness(app, 1100.0, 900.0);
    settle(&mut h);
    Some(h)
}

/// The gallery's picture of `name` (the only one found), double clicked.
fn double_click_picture(h: &mut Harness<'_, Moonglow>, of: Kind, name: &str) {
    open_gallery(h);
    kind(h, of);
    h.state_mut().placeable_gallery.as_mut().unwrap().filter = name.into();
    settle(h);
    let grid = match of {
        Kind::Placeable => "Placeables",
        Kind::Creature => "Creatures",
        Kind::Door => "Doors",
        Kind::Waypoint => "Waypoints",
    };
    let cells = cells_of(h, grid);
    assert!(!cells.is_empty(), "{name} found");
    double_click_now(h, cells[0].1.center());
    settle(h);
}

fn next(h: &mut Harness<'_, Moonglow>) {
    h.get_by_label("Next >").click();
    settle(h);
}

fn choose_race(h: &mut Harness<'_, Moonglow>, name: &str) {
    h.get_by_label(name).scroll_to_me();
    settle(h);
    h.get_by_label(name).click();
    settle(h);
}

fn wizard<'h>(h: &'h Harness<'_, Moonglow>) -> &'h mg_ui::creature_wizard::CreatureWizard {
    h.state().creature_wizard.as_ref().expect("the Creature Wizard")
}

/// From the race page (its race chosen) to Finish: the creature made and
/// its key. `pick`: another appearance, picked on its page.
fn finish(h: &mut Harness<'_, Moonglow>, pick: Option<usize>) -> (ResKey, mg_gff::Struct) {
    while wizard(h).page < 3 {
        next(h);
    }
    if let Some(row) = pick {
        pick_appearance(h, row);
    }
    while wizard(h).page < 5 {
        next(h);
    }
    if wizard(h).first_name.is_empty() {
        h.state_mut().creature_wizard.as_mut().unwrap().first_name = "Hent".into();
        settle(h);
    }
    next(h);
    h.get_by_label("Tutorial").click();
    settle(h);
    next(h);
    next(h);
    press_finish(h);
    made(h, ResType::UTC)
}

fn press_finish(h: &mut Harness<'_, Moonglow>) {
    h.query_all_by_label("Finish")
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        .unwrap()
        .click();
    settle(h);
}

/// The module's one resource of type `t`.
fn made(h: &mut Harness<'_, Moonglow>, t: ResType) -> (ResKey, mg_gff::Struct) {
    let ws = h.state_mut().ws.as_mut().unwrap();
    let keys: Vec<ResKey> = ws.module.keys_of(t).copied().collect();
    assert_eq!(keys.len(), 1, "one made: {keys:?}");
    let root = ws.doc(&keys[0]).unwrap().root.clone();
    (keys[0], root)
}

/// On the Appearance page, the appearance of `row` found and clicked.
fn pick_appearance(h: &mut Harness<'_, Moonglow>, row: usize) {
    let name = look_name(h, "appearance", "STRING_REF", row);
    h.state_mut().creature_wizard.as_mut().unwrap().appearance_find = name;
    settle(h);
    let cells = cells_of(h, "Appearances");
    let at = cells.first().expect("found").1.center();
    click_pos(h, at);
    settle(h);
    assert_eq!(usize::from(wizard(h).appearance), row, "picked");
}

fn back_to_race(h: &mut Harness<'_, Moonglow>) {
    while wizard(h).page > 1 {
        h.get_by_label("< Back").click();
        settle(h);
    }
}

fn looks(h: &Harness<'_, Moonglow>) -> ((i64, String), (i64, String)) {
    let (human, elf) = (race(h, 6), race(h, 1));
    let all = [human.0, elf.0, GALLERY as i64, PICKED as i64];
    let apart: std::collections::BTreeSet<i64> = all.into_iter().collect();
    assert_eq!(apart.len(), 4, "told apart: {all:?}");
    (human, elf)
}

fn from_gallery(name: &str) -> Option<Harness<'static, Moonglow>> {
    let mut h = window(name)?;
    let look = look_name(&h, "appearance", "STRING_REF", GALLERY);
    double_click_picture(&mut h, Kind::Creature, &look);
    assert_eq!(usize::from(wizard(&h).appearance), GALLERY, "the picture double clicked");
    next(&mut h);
    Some(h)
}

fn from_menu(name: &str) -> Option<Harness<'static, Moonglow>> {
    let mut h = window(name)?;
    menu_command(&mut h, "Wizards", "Creature Wizard…");
    settle(&mut h);
    next(&mut h);
    Some(h)
}

/// The blueprints whose Properties are open, a tab each.
fn opened(h: &Harness<'_, Moonglow>) -> Vec<ResKey> {
    (h.state().dock.iter_all_tabs())
        .filter_map(|(_, t)| match t {
            Tab::Blueprint(k) => Some(*k),
            _ => None,
        })
        .collect()
}

fn clicked_through(
    test: &str,
    of: Kind,
    row: usize,
) -> Option<(String, ResKey, mg_gff::Struct, Vec<ResKey>)> {
    clicked_through_with(test, of, row, |_| {})
}

/// The appearance of `of` named by `row`, double clicked and clicked
/// through to Finish: the name of the row, and the blueprint made.
fn clicked_through_with(
    test: &str,
    of: Kind,
    row: usize,
    set: impl Fn(&mut Harness<'_, Moonglow>),
) -> Option<(String, ResKey, mg_gff::Struct, Vec<ResKey>)> {
    let (table, column, t) = match of {
        Kind::Placeable => ("placeables", "StrRef", ResType::UTP),
        Kind::Creature => ("appearance", "STRING_REF", ResType::UTC),
        Kind::Door => ("genericdoors", "Name", ResType::UTD),
        Kind::Waypoint => ("waypoint", "STRREF", ResType::UTW),
    };
    let mut h = window(&format!("through-{test}-{}", t.extension().unwrap_or("x")))?;
    set(&mut h);
    let name = look_name(&h, table, column, row);
    double_click_picture(&mut h, of, &name);
    if of == Kind::Creature {
        next(&mut h);
        let human = race(&h, 6).1;
        choose_race(&mut h, &human);
        finish(&mut h, None);
    } else {
        h.state_mut().blueprint_wizard.as_mut().expect("its wizard").category = Some(1);
        settle(&mut h);
        next(&mut h);
        press_finish(&mut h);
    }
    let (key, made) = made(&mut h, t);
    Some((name, key, made, opened(&h)))
}

/// A double click's blueprint opens in its Properties, one window, of
/// whichever kind.
#[test]
fn a_double_click_s_blueprint_opens_of_every_kind() {
    for (of, row) in
        [(Kind::Placeable, 1), (Kind::Door, 1), (Kind::Waypoint, 1), (Kind::Creature, GALLERY)]
    {
        let Some((_, key, _, opened)) = clicked_through("opens", of, row) else { return };
        assert_eq!(opened, [key], "{of:?}");
    }
}

/// A flag chosen in the gallery seeds the wizard. A later pick in the
/// wizard wins, including when the flag list is short.
#[test]
fn the_waypoint_wizard_can_change_the_gallery_s_flag() {
    let Some(mut h) = window("waypoint-flag") else { return };
    let red = look_name(&h, "waypoint", "STRREF", 2);
    let blue = look_name(&h, "waypoint", "STRREF", 1);
    double_click_picture(&mut h, Kind::Waypoint, &red);
    let w = h.state().blueprint_wizard.as_ref().unwrap();
    assert_eq!(w.appearance, 2);
    assert_eq!(w.name, red);
    h.get_all_by_value(&red)
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::ComboBox)
        .unwrap()
        .click();
    settle(&mut h);
    h.get_by(list_filter).click();
    settle(&mut h);
    h.get_by(list_filter).type_text("1");
    settle(&mut h);
    h.get_by_label(&blue).click();
    settle(&mut h);
    assert_eq!(h.state().blueprint_wizard.as_ref().unwrap().appearance, 1);
    h.state_mut().blueprint_wizard.as_mut().unwrap().category = Some(1);
    next(&mut h);
    press_finish(&mut h);
    let (key, result) = made(&mut h, ResType::UTW);
    assert_eq!(result.get("Appearance"), Some(&mg_gff::Value::Byte(1)));
    assert_eq!(result.string("Tag").unwrap(), mg_module::blueprints::tag(&red).as_bytes());
    assert_eq!(opened(&h), [key]);
}

fn appearance(s: &mg_gff::Struct) -> Option<i64> {
    s.integer("Appearance_Type")
}

#[test]
fn the_gallery_s_appearance_stays_as_a_race_is_chosen() {
    let Some(mut h) = from_gallery("race") else { return };
    let (human, _) = looks(&h);
    choose_race(&mut h, &human.1);
    let c = finish(&mut h, None).1;
    assert_eq!(appearance(&c), Some(GALLERY as i64), "the gallery's, not the race's");
}

#[test]
fn the_gallery_s_appearance_stays_as_the_race_is_changed() {
    let Some(mut h) = from_gallery("change") else { return };
    let (human, elf) = looks(&h);
    choose_race(&mut h, &human.1);
    next(&mut h);
    next(&mut h);
    back_to_race(&mut h);
    choose_race(&mut h, &elf.1);
    let c = finish(&mut h, None).1;
    assert_eq!(c.integer("Race"), Some(1), "an elf");
    assert_eq!(appearance(&c), Some(GALLERY as i64), "the gallery's, not a race's");
}

#[test]
fn another_appearance_picked_after_the_gallery_s_wins() {
    let Some(mut h) = from_gallery("picked") else { return };
    let (human, _) = looks(&h);
    choose_race(&mut h, &human.1);
    let c = finish(&mut h, Some(PICKED)).1;
    assert_eq!(appearance(&c), Some(PICKED as i64));
}

/// What was picked behaves as it did: another race gives its default.
#[test]
fn a_race_changed_after_another_is_picked_gives_its_default() {
    let Some(mut h) = from_gallery("picked-change") else { return };
    let (human, elf) = looks(&h);
    choose_race(&mut h, &human.1);
    next(&mut h);
    next(&mut h);
    pick_appearance(&mut h, PICKED);
    back_to_race(&mut h);
    choose_race(&mut h, &elf.1);
    let c = finish(&mut h, None).1;
    assert_eq!(appearance(&c), Some(elf.0));
}

#[test]
fn a_wizard_opened_from_the_menu_takes_the_race_s_default() {
    let Some(mut h) = from_menu("menu") else { return };
    let (human, _) = looks(&h);
    choose_race(&mut h, &human.1);
    let c = finish(&mut h, None).1;
    assert_eq!(appearance(&c), Some(human.0));
}

#[test]
fn a_wizard_opened_from_the_menu_takes_the_changed_race_s_default() {
    let Some(mut h) = from_menu("menu-change") else { return };
    let (human, elf) = looks(&h);
    choose_race(&mut h, &human.1);
    next(&mut h);
    next(&mut h);
    back_to_race(&mut h);
    choose_race(&mut h, &elf.1);
    let c = finish(&mut h, None).1;
    assert_eq!(appearance(&c), Some(elf.0));
}

fn text(s: &mg_gff::Struct, label: &str) -> String {
    let l = s.locstring(label).cloned().unwrap_or_default();
    l.strings.first().map(|(_, b)| String::from_utf8_lossy(b).into_owned()).unwrap_or_default()
}

/// On to the Name page.
fn to_names(h: &mut Harness<'_, Moonglow>) {
    while wizard(h).page < 5 {
        next(h);
    }
}

/// From the Name page to Finish: the first and last names and the
/// appearance of the creature made.
fn named(h: &mut Harness<'_, Moonglow>) -> (String, String, Option<i64>) {
    next(h);
    h.get_by_label("Tutorial").click();
    settle(h);
    next(h);
    next(h);
    press_finish(h);
    let c = made(h, ResType::UTC).1;
    (text(&c, "FirstName"), text(&c, "LastName"), appearance(&c))
}

/// The first name's field (focused as the page opens) typed over, or
/// cleared.
fn type_name(h: &mut Harness<'_, Moonglow>, name: &str) {
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    h.key_press(egui::Key::Backspace);
    h.run();
    if !name.is_empty() {
        h.event(egui::Event::Text(name.into()));
    }
    settle(h);
    assert_eq!(wizard(h).first_name, name, "typed");
}

/// What is done between naming the creature and Finish: clicked through,
/// another appearance picked, and the race changed after that, or the
/// race changed alone.
const WAYS: [&str; 4] = ["through", "picked", "picked-race", "race"];

/// From the gallery to the Name page, `there` done on it, then `way`, and
/// the Name page again. The appearance it ends with.
fn at_names(
    test: &str,
    way: &str,
    there: impl Fn(&mut Harness<'_, Moonglow>),
) -> Option<(Harness<'static, Moonglow>, i64)> {
    let mut h = from_gallery(&format!("name-{test}-{way}"))?;
    let (human, elf) = looks(&h);
    choose_race(&mut h, &human.1);
    to_names(&mut h);
    there(&mut h);
    let mut look = GALLERY as i64;
    if way.starts_with("picked") {
        while wizard(&h).page > 3 {
            h.get_by_label("< Back").click();
            settle(&mut h);
        }
        pick_appearance(&mut h, PICKED);
        look = PICKED as i64;
    }
    if way.ends_with("race") {
        back_to_race(&mut h);
        choose_race(&mut h, &elf.1);
        assert_eq!(wizard(&h).race, Some(1), "an elf");
        look = if way == "race" { look } else { elf.0 };
    }
    to_names(&mut h);
    Some((h, look))
}

fn badger(test: &str) -> Option<String> {
    let h = window(&format!("name-of-{test}"))?;
    Some(look_name(&h, "appearance", "STRING_REF", GALLERY))
}

/// The gallery's name, as a placeable's, stays whatever else is chosen,
/// and no random last name comes beside it.
#[test]
fn the_gallery_s_name_stays() {
    let Some(name) = badger("given") else { return };
    for way in WAYS {
        let (mut h, look) = at_names("given", way, |_| {}).unwrap();
        assert_eq!(named(&mut h), (name.clone(), String::new(), Some(look)), "{way}");
    }
}

#[test]
fn a_name_typed_over_the_gallery_s_stays() {
    for way in WAYS {
        let Some((mut h, look)) = at_names("typed", way, |h| type_name(h, "Own")) else { return };
        assert_eq!(named(&mut h), ("Own".into(), String::new(), Some(look)), "{way}");
    }
}

/// Cleared, it stays cleared (and Next off); a name typed then is the
/// creature's.
#[test]
fn a_name_cleared_after_the_gallery_s_stays_cleared() {
    for way in WAYS {
        let Some((mut h, look)) = at_names("cleared", way, |h| type_name(h, "")) else { return };
        let w = wizard(&h);
        assert_eq!((w.first_name.as_str(), w.last_name.as_str()), ("", ""), "{way}");
        assert!(h.get_by_label("Next >").accesskit_node().is_disabled(), "{way}");
        type_name(&mut h, "Own");
        assert_eq!(named(&mut h), ("Own".into(), String::new(), Some(look)), "{way}");
    }
}

/// Random after the gallery's name: the builder asked for it, so it is the
/// creature's, with the last name as it was.
#[test]
fn random_replaces_the_gallery_s_name() {
    let Some(name) = badger("random") else { return };
    for way in WAYS {
        let random = std::cell::RefCell::new(String::new());
        let press = |h: &mut Harness<'_, Moonglow>| {
            assert_eq!(wizard(h).first_name, name, "the gallery's to begin with");
            h.get_all_by_label("Random").next().unwrap().click();
            settle(h);
            *random.borrow_mut() = wizard(h).first_name.clone();
        };
        let (mut h, look) = at_names("random", way, press).unwrap();
        let random = random.into_inner();
        assert!(!random.is_empty() && random != name, "{random}");
        assert_eq!(named(&mut h), (random, String::new(), Some(look)), "{way}");
    }
}

/// The last name's own Random gives one beside the gallery's name.
#[test]
fn a_last_name_comes_of_its_own_random() {
    let Some(name) = badger("last") else { return };
    let last = std::cell::RefCell::new(String::new());
    let press = |h: &mut Harness<'_, Moonglow>| {
        h.get_all_by_label("Random").nth(1).unwrap().click();
        settle(h);
        *last.borrow_mut() = wizard(h).last_name.clone();
    };
    let (mut h, look) = at_names("last", "through", press).unwrap();
    let last = last.into_inner();
    assert!(!last.is_empty());
    assert_eq!(named(&mut h), (name, last, Some(look)));
}

/// Clicked through, the blueprint is named for the appearance, of
/// whichever kind.
#[test]
fn a_double_click_s_blueprint_is_named_of_every_kind() {
    for (of, row, label) in [
        (Kind::Placeable, 1, "LocName"),
        (Kind::Door, 1, "LocName"),
        (Kind::Creature, GALLERY, "FirstName"),
    ] {
        let Some((name, _, made, _)) = clicked_through("named", of, row) else { return };
        assert_eq!(text(&made, label), name, "{of:?}");
    }
}

/// A wizard opened from the menu seeds its random name, as it did.
#[test]
fn a_wizard_opened_from_the_menu_has_its_random_name() {
    let Some(mut h) = from_menu("name-menu") else { return };
    let (human, _) = looks(&h);
    choose_race(&mut h, &human.1);
    to_names(&mut h);
    let w = wizard(&h);
    let random = (w.first_name.clone(), w.last_name.clone());
    assert!(!random.0.is_empty());
    let is = named(&mut h);
    assert_eq!((is.0, is.1), random);
}

/// Launch Creature Properties is checked in the gallery's wizard with
/// Options' Open a new blueprint's Properties on and off, and the creature
/// opens; a placeable's and a door's too.
#[test]
fn the_gallery_s_wizards_launch_with_the_setting_on_and_off() {
    for on in [false, true] {
        for (of, row) in
            [(Kind::Placeable, 1), (Kind::Door, 1), (Kind::Waypoint, 1), (Kind::Creature, GALLERY)]
        {
            let set =
                |h: &mut Harness<'_, Moonglow>| h.state_mut().settings.open_new_blueprints = on;
            let Some((_, key, _, opened)) =
                clicked_through_with(&format!("setting-{on}"), of, row, set)
            else {
                return;
            };
            assert_eq!(opened, [key], "{of:?}, the setting {on}");
        }
    }
}

/// The game with a copy of its appearance.2da in which the gallery's row
/// has no StrRef and `label` for a label.
fn relabeled(name: &str, label: Option<&str>) -> Option<Harness<'static, Moonglow>> {
    let root = mg_testkit::nwn_root()?;
    let dir = mg_testkit::scratch_dir(&format!("ui-gallery-creature-{name}"));
    let user = user_folder(&dir, &["override"]);
    let game = game_app(&root, None);
    let mut t = (*game.game.as_deref().unwrap().table("appearance").unwrap()).clone();
    for (column, value) in [("STRING_REF", None), ("LABEL", label)] {
        let column = t.column(column).unwrap();
        t.set(GALLERY, column, value.map(str::to_string)).unwrap();
    }
    std::fs::write(user.join("override/appearance.2da"), t.to_bytes(Default::default()).unwrap())
        .unwrap();
    let path = sample_module(&dir);
    let mut app = game_app(&root, Some(user));
    app.open_module(&path);
    let mut h = harness(app, 1100.0, 900.0);
    settle(&mut h);
    Some(h)
}

/// A row with no StrRef is named by its label, as the gallery lists it.
#[test]
fn a_row_with_a_label_alone_gives_it() {
    let Some(mut h) = relabeled("label", Some("mg_labeled")) else { return };
    double_click_picture(&mut h, Kind::Creature, "mg_labeled");
    let w = wizard(&h);
    assert_eq!((w.first_name.as_str(), usize::from(w.appearance)), ("mg_labeled", GALLERY));
}

/// A row with neither is not among the gallery's pictures, so no double
/// click gives a wizard no name.
#[test]
fn a_row_with_no_name_is_no_picture() {
    let Some(mut h) = relabeled("unnamed", None) else { return };
    let listed = |h: &Harness<'_, Moonglow>| -> Vec<usize> {
        let game = h.state().game.as_deref().unwrap();
        let cols = mg_rules::ChoiceColumns { name: Some("STRING_REF"), label: Some("LABEL") };
        game.choices("appearance", cols).unwrap().into_iter().map(|c| c.row).collect()
    };
    let rows = listed(&h);
    assert!(!rows.contains(&GALLERY) && rows.contains(&PICKED));
    open_gallery(&mut h);
    kind(&mut h, Kind::Creature);
    settle(&mut h);
    assert_eq!(grid_of(&h, "Creatures").1, rows.len(), "its row left out");
}

/// The wizard as it opens for a row with no name
/// (`a_row_without_a_name_gives_the_wizard_none`, the unit test, holds
/// that it is this one): its random name is seeded, a cleared one stays
/// cleared till the race is changed and is seeded again then, as in the
/// menu's wizard, and the appearance given stays.
#[test]
fn a_wizard_given_no_name_seeds_one_and_again_for_another_race() {
    let Some(mut h) = window("no-name") else { return };
    let (human, elf) = looks(&h);
    h.state_mut().creature_wizard = Some(mg_ui::creature_wizard::CreatureWizard {
        appearance: GALLERY as u16,
        given_appearance: Some(GALLERY as u16),
        launch: true,
        ..Default::default()
    });
    settle(&mut h);
    next(&mut h);
    choose_race(&mut h, &human.1);
    to_names(&mut h);
    assert!(!wizard(&h).first_name.is_empty(), "seeded");
    type_name(&mut h, "");
    h.state_mut().creature_wizard.as_mut().unwrap().last_name.clear();
    settle(&mut h);
    assert!(wizard(&h).first_name.is_empty(), "stays cleared");
    back_to_race(&mut h);
    choose_race(&mut h, &elf.1);
    to_names(&mut h);
    let w = wizard(&h);
    let seeded = (w.first_name.clone(), w.last_name.clone());
    assert!(!seeded.0.is_empty(), "seeded again");
    let is = named(&mut h);
    assert_eq!(is, (seeded.0, seeded.1, Some(GALLERY as i64)));
    assert_eq!(opened(&h).len(), 1, "and it opens");
}
