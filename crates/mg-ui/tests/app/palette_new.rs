//! Palette Categories' New Palette… (the owner's T5): a type's skeleton
//! made anew, from nothing, from the game's categories, or from a skeleton
//! file, with the module's blueprints whose category it lacks moved into
//! its first category, as one step to undo.

use crate::common::*;
use mg_module::palette::{self, BlueprintKind};

const KIND: BlueprintKind = BlueprintKind::Placeable;

/// A module with the game's chest copied (`mg_chest`, in the game's
/// category), the Custom placeable palette shown.
fn harness(name: &str) -> Option<(Harness<'static, Moonglow>, ResKey)> {
    let (mut h, key) = blueprint_harness("plc_chest1", name, ResType::UTP)?;
    h.run();
    let app = h.state_mut();
    // (The chest's editor, a window, would lie over the palette.)
    close_tab(app, &Tab::Blueprint(key));
    show_palette(app);
    app.palette.kind = KIND;
    app.palette.tiles = false;
    app.palette.custom = true;
    h.run();
    Some((h, key))
}

/// More › Categories…, then New Palette….
fn open_new_palette(h: &mut Harness<'static, Moonglow>) {
    palette_more(h).click();
    h.run();
    h.get_by_label("Categories…").click();
    settle(h);
    h.get_by_label("New Palette…").click();
    settle(h);
}

fn category_of(h: &mut Harness<'static, Moonglow>, key: &ResKey) -> Option<i64> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    ws.module.gff(key).unwrap().unwrap().root.integer("PaletteID")
}

fn own_skeleton(h: &mut Harness<'static, Moonglow>) -> Option<Vec<u8>> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    ws.flush().unwrap();
    ws.module.get(&KIND.skeleton_key()).map(<[u8]>::to_vec)
}

/// From nothing: the window says the chest moves to Unsorted; its name
/// changed, Make gives the module a skeleton of one category of that name
/// with the chest in it, and Palette Categories shows it. Undo takes back
/// both; a save after Make lists the chest in the custom palette's one
/// category.
#[test]
fn a_palette_from_nothing_takes_the_module_s_blueprints() {
    let Some((mut h, key)) = harness("new_nothing") else { return };
    let was = category_of(&mut h, &key);
    assert!(was.is_some_and(|c| c != 0), "in a category of the game's");
    open_new_palette(&mut h);
    assert!(h.state().palette_categories.is_none(), "Palette Categories gives way");
    h.get_by_label("New Palette: Placeables");
    h.get_by_label("1 placeable blueprint of the module moves to Unsorted.");
    assert!(h.query_by_label_contains("replaces them").is_none(), "nothing to replace");
    h.state_mut().palette_new.as_mut().unwrap().name = "Props".into();
    settle(&mut h);
    h.get_by_label("1 placeable blueprint of the module moves to Props.");
    h.get_by_label("Make").click();
    settle(&mut h);
    assert!(h.state().palette_new.is_none());
    let bytes = own_skeleton(&mut h).expect("a skeleton of the module's");
    let g = mg_gff::Gff::read(&bytes).unwrap();
    let main = g.root.list("MAIN").unwrap();
    assert_eq!(main.len(), 1);
    assert_eq!(main[0].string("NAME"), Some(&b"Props"[..]));
    assert_eq!(category_of(&mut h, &key), Some(0));
    let w = h.state().palette_categories.as_ref().expect("Palette Categories, on the new list");
    assert!(w.own);
    h.get_by_label("Props  (category 0)");
    // One step to undo.
    h.state_mut().palette_categories = None;
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(own_skeleton(&mut h), None);
    assert_eq!(category_of(&mut h, &key), was);
    h.state_mut().actions.push(mg_ui::Action::Redo);
    settle(&mut h);
    assert_eq!(own_skeleton(&mut h), Some(bytes));
    // Saved: the custom palette is the one category, with the chest.
    h.state_mut().actions.push(mg_ui::Action::Save);
    settle(&mut h);
    let ws = h.state_mut().ws.as_mut().unwrap();
    let palcus = ws.module.gff(&KIND.custom_key()).unwrap().unwrap();
    let main = palcus.root.list("MAIN").unwrap();
    assert_eq!(main.len(), 1, "the one category");
    let listed: Vec<_> =
        main[0].list("LIST").unwrap_or(&[]).iter().filter_map(|e| e.resref("RESREF")).collect();
    assert_eq!(listed, vec![key.resref]);
}

/// Over the module's own skeleton: the window says New Palette replaces
/// it, and Make asks first; Cancel there changes nothing, Replace makes
/// it. The game's categories move nothing, and say which blueprints leave
/// the palette.
#[test]
fn new_palette_asks_before_it_replaces_the_module_s_own() {
    let Some((mut h, key)) = harness("new_replace") else { return };
    {
        let app = h.state_mut();
        let game = app.game.clone().unwrap();
        let ws = app.ws.as_mut().unwrap();
        let mut own = palette::skeleton(&ws.module, &game, KIND).unwrap();
        let (_, camps) = palette::add_category(&mut own, &[], "Camps", game.codepage()).unwrap();
        let mut chest = ws.module.gff(&key).unwrap().unwrap();
        chest.root.set("PaletteID", mg_gff::Value::Byte(camps));
        let edits = vec![
            mg_edit::Edit::SetResource {
                key: KIND.skeleton_key(),
                data: Some(own.to_bytes().unwrap()),
            },
            mg_edit::Edit::SetResource { key, data: Some(chest.to_bytes().unwrap()) },
        ];
        ws.apply(mg_edit::Command::new("setup", edits)).unwrap();
    }
    let before = own_skeleton(&mut h).unwrap();
    let camps = category_of(&mut h, &key);
    open_new_palette(&mut h);
    h.get_by_label("The module has its own categories for placeables. New Palette replaces them.");
    // The game's categories: the chest stays in Camps, which they lack.
    h.get_by_label("The game's categories").click();
    settle(&mut h);
    h.get_by_label("No blueprint of the module moves.");
    h.get_by_label(
        "1 blueprint of the module is in a category the game lacks. It leaves the custom palette.",
    );
    h.get_by_label("Make").click();
    settle(&mut h);
    h.get_by_label("Replace the module's own categories?");
    h.get_by_label("Cancel").click();
    settle(&mut h);
    assert!(h.state().palette_new.is_none());
    assert_eq!(own_skeleton(&mut h), Some(before.clone()), "Cancel changes nothing");
    assert_eq!(category_of(&mut h, &key), camps);
    // Again, from nothing, replaced.
    h.state_mut().palette_categories = None;
    open_new_palette(&mut h);
    h.get_by_label("1 placeable blueprint of the module moves to Unsorted.");
    h.get_by_label("Make").click();
    settle(&mut h);
    h.get_by_label("Replace").click();
    settle(&mut h);
    let now = own_skeleton(&mut h).unwrap();
    assert_ne!(now, before);
    assert_eq!(category_of(&mut h, &key), Some(0));
}

/// A Palette Categories window with changes keeps them: New Palette… says
/// to OK or Cancel them first, and opens nothing.
#[test]
fn new_palette_refuses_over_changes_in_palette_categories() {
    let Some((mut h, _)) = harness("new_refuse") else { return };
    palette_more(&h).click();
    h.run();
    h.get_by_label("Categories…").click();
    settle(&mut h);
    type_into_hint(&mut h, "a category's or group's name", "Ruins");
    h.get_by_label("Add Category").click();
    settle(&mut h);
    h.get_by_label("New Palette…").click();
    settle(&mut h);
    assert!(h.state().palette_new.is_none());
    h.get_by_label("This window has changes: OK or Cancel them first");
    assert!(h.state().palette_categories.is_some(), "kept, with its changes");
}

/// From a file: a skeleton picked from disk (an `.itp`, a module's or a
/// hak's), its bytes kept, and only the blueprints whose category it
/// lacks moved into its first category; a file of another type says why
/// it cannot be used, and Make waits.
#[test]
fn a_palette_from_a_skeleton_file_keeps_it() {
    let Some((mut h, key)) = harness("new_file") else { return };
    let dir = mg_testkit::scratch_dir(&crate::dialog_pattern::scratch("ui-palette-new-file"));
    let mut file = mg_gff::Gff::new(*b"ITP ");
    let category = |name: &str, id: u8| {
        let mut s = mg_gff::Struct::new(1);
        s.set("NAME", mg_gff::Value::String(name.as_bytes().to_vec()));
        s.set("ID", mg_gff::Value::Byte(id));
        s
    };
    file.root.set("MAIN", mg_gff::Value::List(vec![category("Sorting", 40), category("Old", 41)]));
    file.root.set("RESTYPE", mg_gff::Value::Word(ResType::UTP.0));
    file.root.set("XTRA", mg_gff::Value::Dword(7));
    let bytes = file.to_bytes().unwrap();
    let good = dir.join("mine.itp");
    std::fs::write(&good, &bytes).unwrap();
    file.root.set("RESTYPE", mg_gff::Value::Word(ResType::UTC.0));
    let wrong = dir.join("creatures.itp");
    std::fs::write(&wrong, file.to_bytes().unwrap()).unwrap();
    // (The last is chosen first.)
    h.state_mut().dialogs =
        Box::new(NoDialogs { open: vec![good.clone(), wrong.clone()], ..Default::default() });
    open_new_palette(&mut h);
    h.get_by_label("A skeleton file").click();
    settle(&mut h);
    h.get_by_label("choose a skeleton file");
    h.get_by_label("Choose File…").click();
    settle(&mut h);
    h.get_by_label_contains("a skeleton of another type (utc, not utp)");
    assert!(h.get_by_label("Make").accesskit_node().is_disabled(), "Make waits");
    h.get_by_label("Choose File…").click();
    settle(&mut h);
    h.get_by_label("1 placeable blueprint of the module moves to Sorting.");
    h.get_by_label("Make").click();
    settle(&mut h);
    assert_eq!(own_skeleton(&mut h), Some(bytes), "the file as it is");
    assert_eq!(category_of(&mut h, &key), Some(40));
}

/// What changes while the window is open stops Make, which then says so:
/// a Palette Categories window of the kind with changes; a blueprint
/// added (Make shows the new count, for another click); a skeleton the
/// module got meanwhile (Make asks first).
#[test]
fn make_checks_the_module_again_at_its_click() {
    let Some((mut h, key)) = harness("new_again") else { return };
    open_new_palette(&mut h);
    h.get_by_label("1 placeable blueprint of the module moves to Unsorted.");
    // A Categories window with changes, opened meanwhile.
    palette_more(&h).click();
    h.run();
    h.get_by_label("Categories…").click();
    settle(&mut h);
    type_into_hint(&mut h, "a category's or group's name", "Ruins");
    h.get_by_label("Add Category").click();
    settle(&mut h);
    // (Its window lies over New Palette's: Make is pressed as a screen
    // reader presses it.)
    h.get_by_label("Make").click_accesskit();
    settle(&mut h);
    h.get_by_label("Palette Categories has changes: OK or Cancel them first");
    assert!(h.state().palette_categories.is_some(), "kept, with its changes");
    assert_eq!(own_skeleton(&mut h), None);
    h.state_mut().palette_categories = None;
    // A second chest, added meanwhile.
    {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let data = ws.module.get(&key).unwrap().to_vec();
        let other = ResKey::parse("new_again2", ResType::UTP).unwrap();
        let edit = mg_edit::Edit::SetResource { key: other, data: Some(data) };
        ws.apply(mg_edit::Command::new("another", vec![edit])).unwrap();
    }
    h.get_by_label("Make").click_accesskit();
    settle(&mut h);
    h.get_by_label("The module changed: this is what Make does now");
    h.get_by_label("2 placeable blueprints of the module move to Unsorted.");
    assert_eq!(own_skeleton(&mut h), None);
    // A skeleton of the module's, made meanwhile: Make asks first.
    {
        let app = h.state_mut();
        let game = app.game.clone().unwrap();
        let ws = app.ws.as_mut().unwrap();
        let own = palette::skeleton(&ws.module, &game, KIND).unwrap();
        let edit = mg_edit::Edit::SetResource {
            key: KIND.skeleton_key(),
            data: Some(own.to_bytes().unwrap()),
        };
        ws.apply(mg_edit::Command::new("own", vec![edit])).unwrap();
    }
    h.get_by_label("Make").click_accesskit();
    settle(&mut h);
    h.get_by_label("Replace the module's own categories?");
    h.get_by_label("Replace").click();
    settle(&mut h);
    assert!(h.state().palette_new.is_none());
    assert_eq!(category_of(&mut h, &key), Some(0));
}
