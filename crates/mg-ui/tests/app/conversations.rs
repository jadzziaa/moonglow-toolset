//! The conversation editor and its tree's keys.

use crate::common::*;

#[test]
fn conversation_lines_show_their_talk_table_text() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-dialog-tlk");
    let path = sample_module(&dir);
    // A line whose text is the game's talk table's string 12 alone.
    let mut g = mg_module::dialog::new_dialog();
    mg_module::dialog::add_node(&mut g, mg_module::dialog::Parent::Root, "");
    let entries = g.root.list_mut("EntryList").unwrap();
    entries[0].set("Text", mg_gff::Value::LocString(LocString::from_strref(mg_core::StrRef(12))));
    let mut m = Module::open(&path).unwrap();
    let key = ResKey::parse("tlkdlg", ResType::DLG).unwrap();
    m.set_gff(key, &g).unwrap();
    m.save().unwrap();
    let mut app = game_app(&root, None);
    app.open_module(&path);
    let mut h = harness(app, 1200.0, 800.0);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Dialog(key)));
    h.run();
    h.get_by_label_contains("[OWNER] - Paladin").click();
    h.run();
    h.get_by_label_contains("From the talk table (string 12): Paladin");
}

/// A line whose text is the talk table's (its own text empty, a strref
/// set) counts the letters and words shown, the talk table's string, not
/// "0 letters, 0 words" (the proposal's finding 13.2, fixed in M4's U14):
/// a talk table of our own, no game data.
#[test]
fn a_talk_table_line_counts_the_text_shown() {
    let dir = mg_testkit::scratch_dir("ui-dialog-tlk-count");
    let path = sample_module(&dir);
    let mut g = mg_module::dialog::new_dialog();
    mg_module::dialog::add_node(&mut g, mg_module::dialog::Parent::Root, "");
    let entries = g.root.list_mut("EntryList").unwrap();
    entries[0].set("Text", mg_gff::Value::LocString(LocString::from_strref(mg_core::StrRef(1))));
    let mut m = Module::open(&path).unwrap();
    let key = ResKey::parse("tlkcount", ResType::DLG).unwrap();
    m.set_gff(key, &g).unwrap();
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    let mut tlk = mg_tlk::Tlk::new(mg_core::Language::ENGLISH);
    tlk.entries.push(mg_tlk::TlkEntry::text("Bad Strref"));
    tlk.entries.push(mg_tlk::TlkEntry::text("Well met, traveler. Rest here."));
    let rm = mg_resman::ResMan::new();
    app.game = Some(std::sync::Arc::new(mg_rules::GameData::new(rm, tlk)));
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Dialog(key)));
    let mut h = harness(app, 1600.0, 900.0);
    settle(&mut h);
    h.get_by_label_contains("Well met, traveler").click();
    settle(&mut h);
    h.get_by_label_contains("From the talk table (string 1): Well met, traveler. Rest here.");
    let count = h.get_by_label_contains("letters,").accesskit_node().value().unwrap_or_default();
    let count = match count.is_empty() {
        true => h.get_by_label_contains("letters,").accesskit_node().label().unwrap_or_default(),
        false => count,
    };
    assert!(count.starts_with("Line: 30 letters, 5 words."), "{count}");
    // The Text field shows the talk-table string inline, and Token… inserts into it instead of wiping it.
    let text_field = h
        .query_all(egui_kittest::kittest::by().role(egui::accesskit::Role::MultilineTextInput))
        .find(|n| {
            n.accesskit_node().value().is_some_and(|v| v.contains("Well met, traveler. Rest here."))
        })
        .expect("Text field displays talk-table text inline");
    let _ = text_field;
    h.get_by_label("Token…").click();
    settle(&mut h);
    h.get_by_label("<CUSTOM100>").click();
    settle(&mut h);
    let updated = h
        .query_all(egui_kittest::kittest::by().role(egui::accesskit::Role::MultilineTextInput))
        .find(|n| {
            n.accesskit_node().value().is_some_and(|v| {
                v.contains("Well met, traveler. Rest here.") && v.contains("<CUSTOM100>")
            })
        });
    assert!(updated.is_some(), "Token… kept talk-table text alongside <CUSTOM100>");
}

#[test]
fn conversation_editor_builds_and_links() {
    let dir = mg_testkit::scratch_dir("ui-dialog");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    // New lines' text edited in place (the Input Text popup off).
    app.settings.dialog_no_text_popup = true;
    app.open_module(&path);
    app.new_dialog = Some("capdlg".into());
    // (The window at the size it opens at: on a screen of 800 by 600,
    // its tree has room for three lines.)
    let mut h = harness(app, 1200.0, 900.0);
    h.run();
    h.get_by_label("Create").click();
    h.run();
    let key = ResKey::parse("capdlg", ResType::DLG).unwrap();
    assert!(h.state().dock.find_tab(&Tab::Dialog(key)).is_some());

    let is_text = |n: &egui_kittest::Node<'_>| {
        n.accesskit_node().role() == egui::accesskit::Role::MultilineTextInput
    };
    let add_line = |h: &mut Harness<'_, Moonglow>, text: &str| {
        dialog_click(h, "Add");
        h.get_all_by_role(egui::accesskit::Role::MultilineTextInput).find(is_text).unwrap().click();
        h.run();
        h.get_all_by_role(egui::accesskit::Role::MultilineTextInput)
            .find(is_text)
            .unwrap()
            .type_text(text);
        h.run();
        h.key_press(egui::Key::Tab);
        h.run();
    };
    let click = |h: &mut Harness<'_, Moonglow>, label: &str| {
        match HEADER_NAMES.contains(&label) {
            true => dialog_click(h, label),
            false => h.get_by_label(label).click(),
        }
        h.run();
    };
    add_line(&mut h, "Hello there.");
    add_line(&mut h, "Who are you?");
    add_line(&mut h, "A traveller.");
    click(&mut h, "Root");
    add_line(&mut h, "Go away.");
    click(&mut h, "Who are you?");
    click(&mut h, "Copy");
    click(&mut h, "[OWNER] - Go away.");
    click(&mut h, "Paste As Link");

    let doc = |h: &mut Harness<'_, Moonglow>| {
        h.state_mut().ws.as_mut().unwrap().doc(&key).unwrap().clone()
    };
    let ours = doc(&mut h);
    let texts = |g: &Gff| -> Vec<String> {
        mg_module::dialog::outline(g)
            .iter()
            .map(|l| l.split('|').take(3).collect::<Vec<_>>().join("|"))
            .collect()
    };
    assert_eq!(
        texts(&ours),
        [
            "Entry|Hello there.|",
            "  Reply|Who are you?|",
            "    Entry|A traveller.|",
            "Entry|Go away.|",
            "  Reply|Who are you?|link"
        ]
    );
    assert_eq!(ours.root.dword("NumWords"), Some(9));
    if let Some(capture) = mg_testkit::aurora_capture("dialog/capdlg.dlg") {
        let aurora = Gff::read(&std::fs::read(capture).unwrap()).unwrap();
        assert_eq!(texts(&ours), texts(&aurora));
    }

    // Deleting "Hello there." takes its branch and the link to it; undo
    // brings both back.
    click(&mut h, "[OWNER] - Hello there.");
    click(&mut h, "Delete");
    assert_eq!(texts(&doc(&mut h)), ["Entry|Go away.|"]);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(texts(&doc(&mut h)).len(), 5);
}

/// The conversation header's controls (M4's U14): a click on one of
/// these names in a test goes through [`dialog_click`] (in More where the
/// window is narrow).
const HEADER_NAMES: [&str; 9] = [
    "Add",
    "Copy",
    "Cut",
    "Paste",
    "Paste As Link",
    "Delete",
    "Expand All",
    "Collapse All",
    "Test",
];

/// A script parameter typed in the conversation editor is saved in the
/// game's codepage, the one it is shown in: "é" as the byte 0xE9, shown
/// back as "é" (it was saved as UTF-8, two bytes shown back as "Ã©").
#[test]
fn conversation_script_parameters_are_saved_in_the_game_s_codepage() {
    use mg_module::dialog::{Kind, Parent, add_node, new_dialog, node};
    let dir = mg_testkit::scratch_dir("ui-dialog-params");
    let path = sample_module(&dir);
    let key = ResKey::parse("talk", ResType::DLG).unwrap();
    let mut g = new_dialog();
    add_node(&mut g, Parent::Root, "Hello there.");
    let mut m = Module::open(&path).unwrap();
    m.set_gff(key, &g).unwrap();
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Dialog(key)));
    let mut h = harness(app, 1200.0, 900.0);
    h.run_steps(3);
    h.get_by_label_contains("Hello there.").click();
    h.run_steps(3);
    in_section(&h, "Actions Taken", "Add Parameter").click();
    h.run_steps(3);
    // (The fields of the Actions Taken section, M4's U14: its sections are
    // on one scroll.)
    let fields = |h: &Harness<'_, Moonglow>| -> Vec<egui::Rect> {
        let script = in_section(h, "Actions Taken", "Add Set").rect().bottom();
        let other = h.get_by_label("Other Actions").rect().top();
        h.get_all_by_role(egui::accesskit::Role::TextInput)
            .filter(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
            .map(|n| n.rect())
            .filter(|r| r.top() > script && r.bottom() < other)
            .collect()
    };
    // The new parameter's name and value: the section's last two fields.
    let at = fields(&h);
    let (name, value) = (at[at.len() - 2], at[at.len() - 1]);
    for (rect, text) in [(name, "who"), (value, "café")] {
        h.get_all_by_role(egui::accesskit::Role::TextInput)
            .filter(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
            .find(|n| n.rect() == rect)
            .unwrap()
            .click();
        h.run();
        h.get_all_by_role(egui::accesskit::Role::TextInput)
            .filter(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
            .find(|n| n.rect() == rect)
            .unwrap()
            .type_text(text);
        h.run();
    }
    h.key_press(egui::Key::Tab);
    h.run_steps(3);
    let g = h.state_mut().ws.as_mut().unwrap().doc(&key).unwrap().clone();
    let line = node(&g, Kind::Entry, 0).unwrap();
    let p = &line.list("ActionParams").unwrap()[0];
    assert_eq!(p.string("Key"), Some(&b"who"[..]));
    assert_eq!(p.string("Value"), Some(&b"caf\xe9"[..]));
    // Shown back as typed.
    let shown: Vec<String> = h
        .get_all_by_role(egui::accesskit::Role::TextInput)
        .filter(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
        .filter_map(|n| n.accesskit_node().value())
        .collect();
    assert!(shown.iter().any(|v| v == "café"), "{shown:?}");
    assert!(!shown.iter().any(|v| v.contains('Ã')), "{shown:?}");
}

/// The conversation editor's text has a size of its own (Options ›
/// Conversation Editor): its lines and the fields under them, and nothing
/// outside it.
#[test]
fn the_conversation_editor_s_text_has_its_own_size() {
    use mg_module::dialog::{Parent, add_node, new_dialog};
    let dir = mg_testkit::scratch_dir("ui-dialog-font");
    let path = sample_module(&dir);
    let key = ResKey::parse("talk", ResType::DLG).unwrap();
    let mut g = new_dialog();
    add_node(&mut g, Parent::Root, "Hello there.");
    let mut m = Module::open(&path).unwrap();
    m.set_gff(key, &g).unwrap();
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Dialog(key)));
    let mut h = window_harness(app);
    h.run();
    h.get_by_label_contains("Hello there.").click();
    h.run_steps(3);
    // (Its line, a button of its Data, M4's U14's panel, and its header's
    // Expand All, which keeps the kit's size: the header is chrome, as
    // the Top Bar is.)
    // (And a section's heading of Data: panel content, larger with its
    // labels, the coordinator's ruling at U14's review.)
    let heights = |h: &mut Harness<'_, Moonglow>| {
        let line = h.get_by_label_contains("Hello there.").rect().height();
        let token = h.get_by_label("Token…").rect().height();
        let heading = h.get_by_label("Text Appears When…").rect().height();
        let expand = dialog_tool(h, "Expand All").rect().height();
        ((line, token, heading), expand, h.get_by_label("File").rect().height())
    };
    let ((line, button, heading), header, menu) = heights(&mut h);
    h.state_mut().settings.dialog_font_size = Some(24);
    settle(&mut h);
    let ((large, large_button, large_heading), same_header, same_menu) = heights(&mut h);
    assert!(large > line * 1.5, "{line} to {large}");
    assert!(large_button > button * 1.5, "{button} to {large_button}");
    assert!(large_heading > heading * 1.4, "the heading {heading} to {large_heading}");
    assert_eq!(same_header, header, "the header as it was");
    assert_eq!(same_menu, menu, "the window's own text is as it was");
}

#[test]
fn conversation_search_bookmarks_and_test() {
    use mg_module::dialog::{Kind, Parent, add_link, add_node, new_dialog};
    let dir = mg_testkit::scratch_dir("ui-dialog-tools");
    let path = sample_module(&dir);
    let key = ResKey::parse("talk", ResType::DLG).unwrap();
    let mut g = new_dialog();
    let hello = add_node(&mut g, Parent::Root, "Hello there.");
    let who = add_node(&mut g, Parent::Node(Kind::Entry, hello), "Who are you?");
    add_node(&mut g, Parent::Node(Kind::Reply, who), "A traveller.");
    let go = add_node(&mut g, Parent::Root, "Go away.");
    add_link(&mut g, Parent::Node(Kind::Entry, go), who);
    let mut m = Module::open(&path).unwrap();
    m.set_gff(key, &g).unwrap();
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Dialog(key)));
    let mut h = window_harness(app);
    h.run();
    let click = |h: &mut Harness<'_, Moonglow>, label: &str| {
        h.get_by_label(label).click();
        h.run();
    };

    // Search finds the line and selects it in the tree. Ctrl+F, with the
    // pointer over the editor, opens the Search pane; F3 finds.
    assert!(h.query_by_label("Find What").is_none());
    let over = h.get_all_by_label_contains("Hello there.").next().unwrap().rect().center();
    h.hover_at(over);
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F);
    h.run_steps(3);
    h.get_by_label("Find What");
    h.state_mut().dialog_views.get_mut(&key).unwrap().search.find = "traveller".into();
    h.run();
    // F3 with the Find What field still having the keyboard, as in
    // Aurora (Sacha's report: it took a click back into the editor).
    h.key_press(egui::Key::F3);
    h.run();
    let results = h.state().dialog_views[&key].search.results.clone();
    assert_eq!(results.len(), 1, "F3 finds");
    click(&mut h, "Find");
    let results = h.state().dialog_views[&key].search.results.clone();
    assert_eq!(results.len(), 1);
    // Match Case, ticked in the pane, is what Find and Replace All go by
    // (the script editor's options): "Traveller" finds nothing with it.
    h.state_mut().dialog_views.get_mut(&key).unwrap().search.find = "Traveller".into();
    click(&mut h, "Match Case");
    assert!(h.state().dialog_views[&key].search.options.match_case);
    click(&mut h, "Find");
    assert!(h.state().dialog_views[&key].search.results.is_empty(), "Match Case");
    click(&mut h, "Match Case");
    click(&mut h, "Find");
    let results = h.state().dialog_views[&key].search.results.clone();
    assert_eq!(results.len(), 1, "case set aside");
    click(&mut h, &format!("Entry {}: A traveller.", results[0].2));
    let selected = h.state().dialog_views[&key].selected.unwrap();
    assert_eq!(selected.parent, Parent::Node(Kind::Reply, who));

    // A bookmark on it.
    click(&mut h, "Bookmark");
    assert_eq!(h.state().dialog_views[&key].bookmarks, [(Kind::Entry, results[0].2)]);

    // Replace All in this conversation.
    h.state_mut().dialog_views.get_mut(&key).unwrap().search.find = "Go away.".into();
    h.state_mut().dialog_views.get_mut(&key).unwrap().search.replace = "Leave.".into();
    h.run();
    click(&mut h, "Replace All");
    let doc = h.state_mut().ws.as_mut().unwrap().doc(&key).unwrap().clone();
    assert!(mg_module::dialog::outline(&doc).iter().any(|l| l.starts_with("Entry|Leave.|")));

    // Test mode: the greeting said, the reply chosen, the answer said;
    // back a turn.
    dialog_click(&mut h, "Test");
    h.get_by_label("NPC: Hello there.");
    click(&mut h, "1. Who are you?");
    h.get_by_label("NPC: A traveller.");
    h.get_by_label("[END DIALOGUE]");
    assert_eq!(h.state().dialog_views[&key].test.as_ref().unwrap().len(), 2);
    click(&mut h, "< Back");
    assert!(h.state().dialog_views[&key].test.as_ref().unwrap().is_empty());
    click(&mut h, "Done");
    assert!(h.state().dialog_views[&key].test.is_none());
}

/// A conversation's Search lists what it found a line each, and lays out
/// the lines in sight (every result was copied and drawn with its whole
/// text every frame: the review of November 2026, D24); over all the
/// module's conversations it reads the others without making them the
/// workspace's documents. A result clicked selects its line.
#[test]
fn a_conversation_s_search_lays_out_the_results_in_sight() {
    use mg_module::dialog::{Kind, Parent, add_node, new_dialog};
    let dir = mg_testkit::scratch_dir("ui-dialog-search-rows");
    let path = sample_module(&dir);
    let key = ResKey::parse("talk", ResType::DLG).unwrap();
    let other = ResKey::parse("talk_two", ResType::DLG).unwrap();
    let mut g = new_dialog();
    for i in 0..500 {
        add_node(&mut g, Parent::Root, &format!("The road, line {i:03}.\nAnd a second line."));
    }
    let mut two = new_dialog();
    add_node(&mut two, Parent::Root, "The road elsewhere.");
    let mut m = Module::open(&path).unwrap();
    m.set_gff(key, &g).unwrap();
    m.set_gff(other, &two).unwrap();
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Dialog(key)));
    let mut h = window_harness(app);
    h.run();
    h.state_mut().show_conversation_search(key);
    {
        let view = h.state_mut().dialog_views.get_mut(&key).unwrap();
        view.search.find = "road".into();
        view.search.all_files = true;
    }
    h.run();
    h.get_by_label("Find").click();
    h.run();
    let results = h.state().dialog_views[&key].search.results.clone();
    assert_eq!(results.len(), 501, "this conversation's and the other's");
    assert!(results.iter().any(|r| r.0 == other));
    assert!(
        h.state().ws.as_ref().unwrap().loaded(&other).is_none(),
        "read for the look, not kept as a document"
    );
    // A line each, the first of its text; those in sight alone.
    h.get_by_label("Entry 0: The road, line 000.");
    let laid_out = h.query_all_by_label_contains(": The road, line ").count();
    assert!((1..200).contains(&laid_out), "{laid_out} of 500 laid out");
    assert!(h.query_by_label("Entry 499: The road, line 499.").is_none());
    h.get_by_label("Entry 1: The road, line 001.").click();
    h.run();
    let selected = h.state().dialog_views[&key].selected.unwrap();
    assert_eq!((selected.parent, selected.pos), (Parent::Root, 1));
    let _ = Kind::Entry;
}

/// A link goes to the line it links to, where that is owned, its parents
/// opened out: by a double click on it, as in Aurora, and by its menu's
/// Go to Linked (a builder's report: nothing happened).
#[test]
fn a_conversation_link_goes_to_its_line() {
    use mg_module::dialog::{Kind, Parent, add_link, add_node, new_dialog};
    let dir = mg_testkit::scratch_dir("ui-dialog-go-to-linked");
    let path = sample_module(&dir);
    let key = ResKey::parse("talk", ResType::DLG).unwrap();
    let mut g = new_dialog();
    let hello = add_node(&mut g, Parent::Root, "Hello there.");
    let who = add_node(&mut g, Parent::Node(Kind::Entry, hello), "Who are you?");
    let go = add_node(&mut g, Parent::Root, "Go away.");
    add_link(&mut g, Parent::Node(Kind::Entry, go), who);
    let mut m = Module::open(&path).unwrap();
    m.set_gff(key, &g).unwrap();
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Dialog(key)));
    // (Frames a sixtieth of a second apart: the two clicks of a double
    // click in a frame each.)
    let mut h = Harness::builder()
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
    h.run();
    // The greeting folded: only the link's row shows.
    h.state_mut().dialog_views.get_mut(&key).unwrap().collapsed.insert((Kind::Entry, hello));
    h.run();
    assert!(h.query_by_label("Who are you? [END DIALOGUE]").is_none());
    let owned = mg_ui::dialog_view::Row { parent: Parent::Node(Kind::Entry, hello), pos: 0 };
    // A double click on the link.
    let at = h.get_by_label("Who are you?").rect().center();
    h.hover_at(at);
    h.run_steps(60);
    let (button, modifiers) = (egui::PointerButton::Primary, egui::Modifiers::NONE);
    for pressed in [true, false, true, false] {
        h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
    }
    h.run();
    let view = &h.state().dialog_views[&key];
    assert_eq!(view.selected, Some(owned), "the line where it is owned");
    assert!(!view.collapsed.contains(&(Kind::Entry, hello)), "its parent opened out");
    h.get_by_label("Who are you? [END DIALOGUE]");
    // The link's menu: Go to Linked.
    let link = mg_ui::dialog_view::Row { parent: Parent::Node(Kind::Entry, go), pos: 0 };
    h.state_mut().dialog_views.get_mut(&key).unwrap().selected = Some(link);
    h.state_mut().dialog_views.get_mut(&key).unwrap().collapsed.insert((Kind::Entry, hello));
    h.run();
    h.get_by_label("Who are you?").click_secondary();
    h.run();
    // The line's menu, top to bottom, with the editor's keys at the right.
    assert_eq!(
        menu_items(&h, "Delete Delete"),
        [
            "Go to Linked",
            "Cut Ctrl+X",
            "Copy Ctrl+C",
            "Paste Ctrl+V",
            "Paste As Link",
            "Add Ctrl+A",
            "Bookmark F5",
            "Delete Delete"
        ]
    );
    h.get_by_label("Go to Linked").click();
    h.run();
    assert_eq!(h.state().dialog_views[&key].selected, Some(owned));
    // Not on a row that is no link.
    h.get_all_by_label_contains("Hello there.").next().unwrap().click_secondary();
    h.run();
    assert!(h.query_by_label("Go to Linked").is_none());
}

#[test]
fn add_popup_text_gives_a_placeable_a_one_line_conversation() {
    use mg_module::instances::{Placement, Placing, instance};
    use mg_module::new::{AreaSpec, add_area, new_module};
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let game = game_data(&root);
    let mut rng = fastrand::Rng::with_seed(6);
    let mut m = new_module(&game, "Barrel", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Field".into(),
        tileset: ResRef::from_str("ttr01").unwrap(),
        width: 2,
        height: 2,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let bp = game.resman.get(&ResKey::parse("x3_plc_barrel1", ResType::UTP).unwrap()).unwrap();
    let bp = Gff::read(&bp).unwrap();
    let none = |_: ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let at = Placement { position: [5.0, 5.0, 0.0], rotation: 0.0 };
    let barrel = instance(&placing, ResType::UTP, &bp.root, at, &[]).unwrap();
    let git = ResKey::new(area, ResType::GIT);
    let mut g = m.gff(&git).unwrap().unwrap();
    g.root.set("Placeable List", mg_gff::Value::List(vec![barrel]));
    m.set_gff(git, &g).unwrap();
    let path = mg_testkit::scratch_dir("ui-popup-text").join("barrel.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();

    let mut app = game_app(&root, None);
    app.open_module(&path);
    app.popup_text = Some(mg_ui::store_wizard::PopupText {
        area,
        placeable: 0,
        text: "Just an old barrel.".into(),
        name: "mg_popup".into(),
    });
    let mut h = window_harness(app);
    h.run();
    h.get_by_label("OK").click();
    h.run();
    assert!(h.state().popup_text.is_none());
    let ws = h.state_mut().ws.as_mut().unwrap();
    let dlg = ws.doc(&ResKey::parse("mg_popup", ResType::DLG).unwrap()).unwrap().root.clone();
    assert_eq!(dlg.list("EntryList").map(<[_]>::len), Some(1));
    assert_eq!(dlg.list("ReplyList").map(<[_]>::len), Some(0));
    let g = ws.doc(&git).unwrap();
    let barrel = &g.root.list("Placeable List").unwrap()[0];
    assert_eq!(barrel.resref("Conversation"), Some(ResRef::from_str("mg_popup").unwrap()));
}

#[test]
fn conversation_lines_without_speaker_names_when_chosen() {
    let dir = mg_testkit::scratch_dir("ui-dialog-names");
    let path = sample_module(&dir);
    let key = ResKey::parse("mg_talk", ResType::DLG).unwrap();
    let mut g = mg_module::dialog::new_dialog();
    mg_module::dialog::add_node(&mut g, mg_module::dialog::Parent::Root, "Hello there");
    let mut m = Module::open(&path).unwrap();
    m.set(key, g.to_bytes().unwrap());
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.settings.dialog_hide_names = true; // Options › Conversation Editor
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Dialog(key)));
    let mut h = window_harness(app);
    h.run();
    h.get_by_label("Hello there");
    assert!(h.query_by_label("[OWNER] - Hello there").is_none());
}

#[test]
fn conversation_lines_show_their_scripts_and_play_as_the_game_plays_them() {
    use mg_module::dialog::{Kind, Parent, add_node, new_dialog, node_mut, set_condition};
    let dir = mg_testkit::scratch_dir("ui-dialog-play");
    let path = sample_module(&dir);
    let key = ResKey::parse("mg_keeper", ResType::DLG).unwrap();
    let mut g = new_dialog();
    // Two greetings: the first only for those seen before.
    let again = add_node(&mut g, Parent::Root, "Back again?");
    set_condition(&mut g, Parent::Root, 0, "c_seen");
    let hello = add_node(&mut g, Parent::Root, "Hello, stranger.");
    let n = node_mut(&mut g, Kind::Entry, hello).unwrap();
    n.set("Script", mg_gff::Value::resref(ResRef::from_str("a_hello").unwrap()));
    n.set("Quest", mg_gff::Value::String(b"q_intro".to_vec()));
    n.set("QuestEntry", mg_gff::Value::Dword(10));
    let who = add_node(&mut g, Parent::Node(Kind::Entry, hello), "Who are you?");
    set_condition(&mut g, Parent::Node(Kind::Entry, hello), 0, "c_curious");
    add_node(&mut g, Parent::Node(Kind::Entry, hello), "Bye.");
    add_node(&mut g, Parent::Node(Kind::Reply, who), "I am the keeper.");
    let _ = again;
    let mut m = Module::open(&path).unwrap();
    m.set(key, g.to_bytes().unwrap());
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Dialog(key)));
    let mut h = harness(app, 1100.0, 800.0);
    h.run();
    // The lines name their scripts and journal updates.
    h.get_by_label("if c_seen");
    // (Each mark its own label: M5's W4 draws a mark whole or not at all.)
    h.get_by_label("do a_hello");
    h.get_by_label("journal q_intro 10");
    dialog_click(&mut h, "Scripts");
    assert!(h.state().settings.dialog_hide_scripts);
    assert!(h.query_by_label("if c_seen").is_none());
    // Played through: the first greeting whose condition passes.
    dialog_click(&mut h, "Test");
    h.get_by_label("NPC: Back again?");
    h.get_by_label("if c_seen: TRUE").click();
    h.run();
    h.get_by_label("(not said) Back again?");
    h.get_by_label("NPC: Hello, stranger.");
    h.get_by_label("do a_hello  journal q_intro 10");
    // A reply whose condition fails is hidden.
    h.get_by_label("if c_curious: TRUE").click();
    h.run();
    h.get_by_label("(hidden) Who are you?");
    h.get_by_label("if c_curious: FALSE").click();
    h.run();
    h.get_by_label("2. Bye.");
    h.get_by_label("1. Who are you?").click();
    h.run();
    h.get_by_label("NPC: I am the keeper.");
    h.get_by_label("You: Who are you?");
    h.get_by_label("[END DIALOGUE]");
}

#[test]
fn conversations_export_and_import() {
    use mg_module::dialog::{Kind, Parent, add_node, new_dialog, nodes, text};
    let dir = mg_testkit::scratch_dir("ui-dialog-io");
    let path = sample_module(&dir);
    let key = ResKey::parse("mg_guard", ResType::DLG).unwrap();
    let mut g = new_dialog();
    let halt = add_node(&mut g, Parent::Root, "Halt!");
    add_node(&mut g, Parent::Node(Kind::Entry, halt), "Sorry.");
    let mut m = Module::open(&path).unwrap();
    m.set(key, g.to_bytes().unwrap());
    m.save().unwrap();
    // A Twine export, then the CSV edited and read back.
    let twee = dir.join("guard.twee");
    let csv = dir.join("guard.csv");
    let mut app = Moonglow::new(
        None,
        Box::new(NoDialogs { save: vec![csv.clone(), twee.clone()], ..Default::default() }),
    );
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Dialog(key)));
    let mut h = harness(app, 1100.0, 800.0);
    h.run();
    // Options › Language French (this test thread's): the CSV has a
    // column for it, to be translated into.
    mg_ui::set_edit_language(mg_core::Language::FRENCH);
    for format in ["Twine (Twee)…", "CSV…"] {
        dialog_click(&mut h, "Export");
        h.get_by_label(format).click();
        h.run();
    }
    mg_ui::set_edit_language(mg_core::Language::ENGLISH);
    assert!(std::fs::read_to_string(&twee).unwrap().contains("[[Sorry.->END]]"));
    let exported = std::fs::read_to_string(&csv).unwrap();
    assert!(exported.starts_with("id,speaker,text,condition,action,parent,comment,text_fr\r\n"));
    let edited = (exported.replace("Halt!", "Stop right there!"))
        .replace("start,,\r\n", "start,,Halte-là !\r\n");
    std::fs::write(&csv, edited).unwrap();
    h.state_mut().dialogs = Box::new(NoDialogs { open: vec![csv], ..Default::default() });
    dialog_click(&mut h, "Import Lines…");
    let line = |h: &mut Harness<'_, Moonglow>, k: ResKey| {
        let g = h.state_mut().ws.as_mut().unwrap().doc(&k).unwrap().clone();
        text(&nodes(&g, Kind::Entry)[0])
    };
    assert_eq!(line(&mut h, key), "Stop right there!");
    let g = h.state_mut().ws.as_mut().unwrap().doc(&key).unwrap().clone();
    let french = nodes(&g, Kind::Entry)[0].locstring("Text").unwrap().clone();
    let french = french.text(mg_core::Language::FRENCH, mg_core::Gender::Male).unwrap();
    assert_eq!(french, "Halte-là !");
    // An Ink story, as a new conversation named after its file.
    let ink = dir.join("Night Watch.ink");
    std::fs::write(&ink, "-> gate\n=== gate ===\nWho goes there?\n+ [A friend.] -> END\n").unwrap();
    let new = h.state_mut().import_conversation(&ink).expect("imported");
    h.run();
    assert_eq!(new.resref.to_string(), "night_watch");
    assert!(h.state().dock.find_tab(&Tab::Dialog(new)).is_some());
    assert_eq!(line(&mut h, new), "Who goes there?");
}

#[test]
fn speaker_tags_come_from_the_module_s_creatures() {
    use egui_kittest::kittest::Queryable;
    use mg_module::instances::{Placement, Placing, instance};
    use mg_module::new::{AreaSpec, add_area, new_module};
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let game = game_data(&root);
    let mut rng = fastrand::Rng::with_seed(8);
    let mut m = new_module(&game, "Speakers", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Field".into(),
        tileset: ResRef::from_str("ttr01").unwrap(),
        width: 2,
        height: 2,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let bp = game.resman.get(&ResKey::parse("nw_bandit001", ResType::UTC).unwrap()).unwrap();
    let none = |_: ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let at = Placement { position: [5.0, 5.0, 0.0], rotation: 0.0 };
    let mut bandit =
        instance(&placing, ResType::UTC, &Gff::read(&bp).unwrap().root, at, &[]).unwrap();
    bandit.set("Tag", mg_gff::Value::String(b"MG_SPEAKER".to_vec()));
    let git = ResKey::new(area, ResType::GIT);
    let mut g = m.gff(&git).unwrap().unwrap();
    g.root.set("Creature List", mg_gff::Value::List(vec![bandit]));
    m.set_gff(git, &g).unwrap();
    let key = ResKey::parse("mg_talk", ResType::DLG).unwrap();
    let mut d = mg_module::dialog::new_dialog();
    mg_module::dialog::add_node(&mut d, mg_module::dialog::Parent::Root, "Hello there");
    m.set(key, d.to_bytes().unwrap());
    let path = mg_testkit::scratch_dir("ui-speaker-tags").join("speakers.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();

    let mut app = game_app(&root, None);
    // (The module opens on its Properties, not on an area.)
    app.settings.no_last_area = true;
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Dialog(key)));
    let mut h = harness(app, 1100.0, 800.0);
    h.run();
    h.get_by_label("[OWNER] - Hello there").click();
    h.run();
    // (The speaker's: not the palette's dropdown of types.)
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let speaker = |n: &egui_kittest::Node<'_>| {
        let value = n.accesskit_node().value().unwrap_or_default();
        !PALETTE_TYPES.iter().any(|glyph| value.starts_with(glyph))
    };
    h.query_all(combo).find(speaker).expect("the speaker's dropdown").click();
    h.run();
    h.get_by_label("MG_SPEAKER").click();
    h.run();
    let ws = h.state_mut().ws.as_mut().unwrap();
    let dlg = ws.doc(&key).unwrap().root.clone();
    assert_eq!(dlg.list("EntryList").unwrap()[0].string("Speaker"), Some(&b"MG_SPEAKER"[..]));
}

#[test]
fn conversation_options_popup_link_directions_drag_and_backup() {
    let dir = mg_testkit::scratch_dir("ui-dialog-options");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    app.conversation_backups = Some(dir.join("backups"));
    app.new_dialog = Some("optdlg".into());
    let mut h = window_harness(app);
    h.run();
    h.get_by_label("Create").click();
    h.run();
    let key = ResKey::parse("optdlg", ResType::DLG).unwrap();
    let outline = |h: &mut Harness<'_, Moonglow>| -> Vec<String> {
        let g = h.state_mut().ws.as_mut().unwrap().doc(&key).unwrap().clone();
        mg_module::dialog::outline(&g)
            .iter()
            .map(|l| l.split('|').take(3).collect::<Vec<_>>().join("|"))
            .collect()
    };
    let click = |h: &mut Harness<'_, Moonglow>, label: &str| {
        match HEADER_NAMES.contains(&label) {
            true => dialog_click(h, label),
            false => h.get_all_by_label(label).last().unwrap().click(),
        }
        h.run();
    };
    // The popup's text field (its text is also a text run).
    fn input<'h>(h: &'h mut Harness<'_, Moonglow>) -> egui_kittest::Node<'h> {
        let role = egui::accesskit::Role::MultilineTextInput;
        h.get_all_by_value("<< Enter text here >>")
            .find(|n| n.accesskit_node().role() == role)
            .expect("the Input Text field")
    }
    // Add asks for the text (the placeholder selected, typed over); the
    // parent stays selected.
    let add = |h: &mut Harness<'_, Moonglow>, text: &str| {
        click(h, "Add");
        input(h).type_text(text);
        h.run();
        click(h, "OK");
    };
    add(&mut h, "Hello");
    assert!(h.query_by_label("Enter what the NPC says next:").is_none());
    click(&mut h, "Add");
    assert!(h.query_by_label("Enter what the NPC says next:").is_some());
    click(&mut h, "Cancel");
    add(&mut h, "Second");
    click(&mut h, "[OWNER] - Hello");
    click(&mut h, "Add");
    assert!(h.query_by_label("Enter what the player says next:").is_some());
    input(&mut h).type_text("Hi");
    h.run();
    click(&mut h, "OK");
    assert_eq!(outline(&mut h), ["Entry|Hello|", "  Reply|Hi|", "Entry|Second|"]);

    // Paste As Link, Aurora's default: the selected line links to the
    // copied one.
    click(&mut h, "[OWNER] - Second");
    click(&mut h, "Copy");
    click(&mut h, "Hi [END DIALOGUE]");
    click(&mut h, "Paste As Link");
    assert_eq!(
        outline(&mut h),
        ["Entry|Hello|", "  Reply|Hi|", "    Entry|Second|link", "Entry|Second|"]
    );
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    // The same from the line's right-click menu, which selects it.
    click(&mut h, "[OWNER] - Second");
    h.get_by_label("Hi [END DIALOGUE]").click_secondary();
    h.run();
    h.get_all_by_label("Paste As Link").last().unwrap().click();
    h.run();
    h.run();
    assert_eq!(
        outline(&mut h),
        ["Entry|Hello|", "  Reply|Hi|", "    Entry|Second|link", "Entry|Second|"]
    );
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    // Link Source To Destination: the copied line links to the selected.
    h.state_mut().settings.dialog_paste_source_to_dest = true;
    click(&mut h, "Hi [END DIALOGUE]");
    click(&mut h, "Paste As Link");
    assert_eq!(
        outline(&mut h),
        ["Entry|Hello|", "  Reply|Hi|", "Entry|Second|", "  Reply|Hi|link"]
    );
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();

    // A drag moves Hi under Second; with Ctrl, Hi links to Second.
    let drag = |h: &mut Harness<'_, Moonglow>, from: &str, to: &str, ctrl: bool| {
        let a = h.get_by_label(from).rect().center();
        let b = h.get_by_label(to).rect().center();
        h.hover_at(a);
        h.run();
        h.drag_at(a);
        h.run();
        h.hover_at(a + egui::vec2(10.0, 4.0));
        h.run();
        h.hover_at(b);
        h.run();
        if ctrl {
            h.event(egui::Event::ModifiersChanged(egui::Modifiers::CTRL));
        }
        h.drop_at(b);
        h.run();
        h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        h.run();
    };
    drag(&mut h, "Hi [END DIALOGUE]", "[OWNER] - Second", true);
    assert_eq!(
        outline(&mut h),
        ["Entry|Hello|", "  Reply|Hi|", "    Entry|Second|link", "Entry|Second|"]
    );
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    drag(&mut h, "Hi [END DIALOGUE]", "[OWNER] - Second", false);
    assert_eq!(outline(&mut h), ["Entry|Hello|", "Entry|Second|", "  Reply|Hi|"]);

    // The backup: the open, changed conversation as optdlg.bak, once.
    let written = h.state_mut().backup_conversations();
    let bak = dir.join("backups").join("sample").join("optdlg.bak");
    assert_eq!(written, std::slice::from_ref(&bak));
    let g = Gff::read(&std::fs::read(&bak).unwrap()).unwrap();
    assert_eq!(mg_module::dialog::outline(&g).len(), 3);
    assert!(h.state_mut().backup_conversations().is_empty(), "unchanged since");
}

/// The sample module with conversation `talk` (`g`), opened as a builder
/// opens it: a click on it in the module tree, which takes the keys, and
/// Enter. In its window, as a conversation opens.
fn dialog_from_tree(name: &str, g: &Gff) -> (Harness<'static, Moonglow>, ResKey) {
    let dir = mg_testkit::scratch_dir(name);
    let path = sample_module(&dir);
    let key = ResKey::parse("talk", ResType::DLG).unwrap();
    let mut m = Module::open(&path).unwrap();
    m.set_gff(key, g).unwrap();
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = harness(app, 1200.0, 800.0);
    h.run();
    // (The builder unfolds the Left Dock, folded at this width.)
    unfold_left_dock(&mut h);
    h.get_by_label_contains("Conversations").click();
    h.run();
    h.get_by_label("talk").click();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    h.run();
    assert!(h.state().dock.find_tab(&Tab::Dialog(key)).is_some());
    (h, key)
}

/// A greeting with a nested branch, a second greeting with a link to the
/// first's reply (a line linked from elsewhere).
fn branching_dialog() -> Gff {
    use mg_module::dialog::{Kind, Parent, add_link, add_node, new_dialog};
    let mut g = new_dialog();
    let hello = add_node(&mut g, Parent::Root, "Hello there.");
    let who = add_node(&mut g, Parent::Node(Kind::Entry, hello), "Who are you?");
    let traveller = add_node(&mut g, Parent::Node(Kind::Reply, who), "A traveller.");
    add_node(&mut g, Parent::Node(Kind::Entry, traveller), "Farewell.");
    add_node(&mut g, Parent::Node(Kind::Entry, hello), "Bye.");
    let go = add_node(&mut g, Parent::Root, "Go away.");
    add_link(&mut g, Parent::Node(Kind::Entry, go), who);
    g
}

const BRANCHING: [&str; 7] = [
    "Entry|Hello there.|",
    "  Reply|Who are you?|",
    "    Entry|A traveller.|",
    "      Reply|Farewell.|",
    "  Reply|Bye.|",
    "Entry|Go away.|",
    "  Reply|Who are you?|link",
];

/// A greeting with three replies, and a second greeting with none.
fn replies_dialog() -> Gff {
    use mg_module::dialog::{Kind, Parent, add_node, new_dialog};
    let mut g = new_dialog();
    let hello = add_node(&mut g, Parent::Root, "Hello.");
    for reply in ["Gone.", "Kept one.", "Kept two."] {
        add_node(&mut g, Parent::Node(Kind::Entry, hello), reply);
    }
    add_node(&mut g, Parent::Root, "Other.");
    g
}

/// The conversation clipboard names the copied line by its number, for
/// Paste As Link. With an earlier line deleted since the Copy, the link
/// went to whatever line had the number by then (the review of November
/// 2026, D11): the clipboard follows its lines as the bookmarks do, and
/// a line cut has none to link to.
#[test]
fn paste_as_link_goes_to_the_line_copied_after_a_delete() {
    use mg_module::dialog::{Kind, Parent};
    use mg_ui::dialog_view::Row;
    let (mut h, key) = dialog_from_tree("ui-dialog-clip-follows", &replies_dialog());
    let select = |h: &mut Harness<'_, Moonglow>, parent: Parent, pos: usize| {
        h.state_mut().dialog_views.get_mut(&key).unwrap().selected = Some(Row { parent, pos });
        h.run();
    };
    let click = |h: &mut Harness<'_, Moonglow>, label: &str| {
        match HEADER_NAMES.contains(&label) {
            true => dialog_click(h, label),
            false => h.get_all_by_label(label).next().unwrap().click(),
        }
        h.run();
        h.run();
    };
    let hello = Parent::Node(Kind::Entry, 0);
    // "Kept one." copied, then "Gone." before it deleted: it is reply 0.
    select(&mut h, hello, 1);
    click(&mut h, "Copy");
    select(&mut h, hello, 0);
    click(&mut h, "Delete");
    assert_eq!(
        dialog_lines(&mut h, key),
        ["Entry|Hello.|", "  Reply|Kept one.|", "  Reply|Kept two.|", "Entry|Other.|"]
    );
    // "Other." links to the line that was copied, not to reply 1.
    select(&mut h, Parent::Root, 1);
    click(&mut h, "Paste As Link");
    assert_eq!(
        dialog_lines(&mut h, key),
        [
            "Entry|Hello.|",
            "  Reply|Kept one.|",
            "  Reply|Kept two.|",
            "Entry|Other.|",
            "  Reply|Kept one.|link"
        ]
    );
    // Undo twice (the link, the delete): the clipboard's line is reply 1
    // again, and the link goes to it.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run();
    h.run();
    select(&mut h, Parent::Root, 1);
    click(&mut h, "Paste As Link");
    assert_eq!(
        dialog_lines(&mut h, key).last().map(String::as_str),
        Some("  Reply|Kept one.|link")
    );
    // A line cut is gone: nothing to link to, and the button is off.
    select(&mut h, hello, 2);
    click(&mut h, "Cut");
    select(&mut h, Parent::Root, 1);
    let button = dialog_tool(&mut h, "Paste As Link");
    assert!(button.accesskit_node().is_disabled(), "the line cut is no line to link to");
}

/// Input Text asks for a new line's text under a line it kept by number,
/// and doesn't stop the editor: with an earlier line deleted behind it,
/// OK put the new line under whatever had the number, or under nothing
/// (the review of November 2026, D15). Its line is followed, and the
/// popup closes when the line is gone.
#[test]
fn input_text_adds_under_its_line_after_a_delete_behind_it() {
    use mg_module::dialog::{Kind, Parent, remove};
    use mg_ui::dialog_view::Row;
    let (mut h, key) = dialog_from_tree("ui-dialog-input-follows", &replies_dialog());
    let other = Row { parent: Parent::Root, pos: 1 };
    h.state_mut().dialog_views.get_mut(&key).unwrap().selected = Some(other);
    h.run();
    dialog_click(&mut h, "Add");
    h.get_by_label("Enter what the player says next:");
    // The first greeting deleted behind the popup: "Other." is entry 0.
    let delete_first = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let mut g = ws.doc(&key).unwrap().clone();
        remove(&mut g, Parent::Root, 0);
        let edit = mg_edit::Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) };
        ws.apply(mg_edit::Command::new("Delete line", vec![edit])).unwrap();
    };
    delete_first(&mut h);
    h.run();
    assert_eq!(dialog_lines(&mut h, key), ["Entry|Other.|"]);
    let role = egui::accesskit::Role::MultilineTextInput;
    h.get_all_by_value("<< Enter text here >>")
        .find(|n| n.accesskit_node().role() == role)
        .expect("the Input Text field")
        .type_text("Under it");
    h.run();
    h.get_all_by_label("OK").last().unwrap().click();
    h.run();
    h.run();
    assert_eq!(dialog_lines(&mut h, key), ["Entry|Other.|", "  Reply|Under it|"]);
    assert_eq!(
        h.state().dialog_views[&key].input.as_ref().map(|i| i.parent),
        None,
        "answered: closed"
    );
    // Its line deleted behind it: the popup closes, and nothing is added.
    h.state_mut().dialog_views.get_mut(&key).unwrap().selected =
        Some(Row { parent: Parent::Node(Kind::Entry, 0), pos: 0 });
    h.run();
    dialog_click(&mut h, "Add");
    h.get_by_label("Enter what the NPC says next:");
    delete_first(&mut h);
    h.run();
    h.run();
    assert!(h.query_by_label("Enter what the NPC says next:").is_none(), "its line is gone");
    assert!(dialog_lines(&mut h, key).is_empty());
}

/// String Edit of a line's text holds the line by its number too: it
/// goes where its line goes, and closes when the line is deleted.
#[test]
fn string_edit_of_a_line_follows_the_line() {
    use mg_edit::GffPath;
    use mg_module::dialog::{Kind, Parent, remove};
    use mg_ui::widgets::{FieldTarget, LocStringEdit};
    let (mut h, key) = dialog_from_tree("ui-dialog-string-edit-follows", &replies_dialog());
    let delete = |h: &mut Harness<'_, Moonglow>, parent: Parent| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let mut g = ws.doc(&key).unwrap().clone();
        remove(&mut g, parent, 0);
        let edit = mg_edit::Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) };
        ws.apply(mg_edit::Command::new("Delete line", vec![edit])).unwrap();
        h.run();
        h.run();
    };
    // Of "Kept two." (reply 2), then "Gone." (reply 0) deleted behind it.
    let path = |i: usize| GffPath::root().item(Kind::Reply.list(), i);
    let target = FieldTarget::new(key, path(2), "Text");
    h.state_mut().loc_edit = Some(LocStringEdit::new(target, "Line text", &LocString::default()));
    h.run();
    delete(&mut h, Parent::Node(Kind::Entry, 0));
    assert_eq!(h.state().loc_edit.as_ref().map(|w| w.target.path.clone()), Some(path(1)));
    // The greeting deleted, and its replies with it: the window closes.
    delete(&mut h, Parent::Root);
    assert!(h.state().loc_edit.is_none(), "its line is gone");
}

/// String Edit of a line follows it with the conversation's tab behind
/// another, where the editor is not drawn: an OK after a line was deleted
/// (or an Undo elsewhere put one back) wrote by the old number (the last
/// pass's item 13, seen by the NUI drawing fixer).
#[test]
fn string_edit_of_a_line_follows_it_with_the_conversation_behind_another_tab() {
    use mg_edit::GffPath;
    use mg_module::dialog::{Kind, Parent, remove};
    use mg_ui::widgets::{FieldTarget, LocStringEdit};
    let (mut h, key) = dialog_from_tree("ui-dialog-string-edit-behind", &replies_dialog());
    let path = |i: usize| GffPath::root().item(Kind::Reply.list(), i);
    let target = FieldTarget::new(key, path(2), "Text");
    h.state_mut().loc_edit = Some(LocStringEdit::new(target, "Line text", &LocString::default()));
    h.run();
    // Another tab in front of the conversation's, in its place.
    let ifo = ResKey::parse("module", ResType::IFO).unwrap();
    let at = h.state().dock.find_tab(&Tab::Dialog(key)).unwrap();
    h.state_mut()
        .dock
        .set_focused_node_and_surface(egui_dock::NodePath { surface: at.surface, node: at.node });
    h.state_mut().dock.push_to_focused_leaf(Tab::Resource(ifo));
    h.run();
    h.run();
    let behind = h.state().dock.find_tab(&Tab::Dialog(key)).unwrap();
    let front = h.state().dock.find_tab(&Tab::Resource(ifo)).unwrap();
    let place = |p: egui_dock::TabPath| (p.surface, p.node);
    assert_eq!(place(front), place(behind), "in the conversation's place, in front of it");
    let ws = h.state_mut().ws.as_mut().unwrap();
    let mut g = ws.doc(&key).unwrap().clone();
    remove(&mut g, Parent::Node(Kind::Entry, 0), 0);
    let edit = mg_edit::Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) };
    ws.apply(mg_edit::Command::new("Delete line", vec![edit])).unwrap();
    h.run();
    h.run();
    assert_eq!(h.state().loc_edit.as_ref().map(|w| w.target.path.clone()), Some(path(1)));
}

/// Use the same controls for a greeting, a reply and another way into
/// the conversation. Undo removes the scripts too. Cancel restores the
/// conversation alone, since scripts can be edited and used elsewhere.
#[test]
fn quick_scripts_set_only_empty_conditions_and_keep_the_first_visit_together() {
    use mg_module::dialog::{Kind, Parent, add_node, new_dialog, params_value};
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-dialog-quick-scripts");
    let path = sample_module(&dir);
    let key = ResKey::parse("talk", ResType::DLG).unwrap();
    let mut m = Module::open(&path).unwrap();
    let mut g = new_dialog();
    let greeting = add_node(&mut g, Parent::Root, "Greetings.");
    add_node(&mut g, Parent::Node(Kind::Entry, greeting), "Who are you?");
    add_node(&mut g, Parent::Root, "Elven greeting.");
    add_node(&mut g, Parent::Root, "Other.");
    g.root.list_mut("StartingList").unwrap()[2]
        .set("ConditionParams", params_value(&pairs(&[("KEEP", "1")])));
    let line = &mut g.root.list_mut("EntryList").unwrap()[0];
    line.set("Script", mg_gff::Value::resref(ResRef::from_str("my_action").unwrap()));
    m.set_gff(key, &g).unwrap();
    let reserved = [
        ResKey::parse("sc_001", ResType::NSS).unwrap(),
        ResKey::parse("sc_002", ResType::NCS).unwrap(),
        ResKey::parse("at_001", ResType::NSS).unwrap(),
    ];
    for k in reserved {
        m.set(k, b"keep".to_vec());
    }
    m.save().unwrap();
    let mut app = game_app(root, None);
    app.settings.dialog_no_backup = true;
    app.open_module(&path);
    // A script-created handler can make other files alongside the script.
    let plugins = dir.join("plugins");
    let notes = plugins.join("notes");
    std::fs::create_dir_all(&notes).unwrap();
    std::fs::write(notes.join("plugin.cfg"), concat!(
        "[plugin]\nid = \"test.quick_notes\"\nname = \"Notes\"\nversion = \"1\"\napi = \"0.5\"\nlicense = \"MIT\"\n",
        "[event]\nid = \"made\"\non = \"resource-created\"\nfor = \"nss\"\n",
    )).unwrap();
    std::fs::write(
        notes.join("main.luau"),
        r#"local mg = require("@moonglow")
mg.on("made", function(ctx) ctx.edit:write("made.txt", ctx.event.resource) end)"#,
    )
    .unwrap();
    app.plugin_dir = Some(plugins);
    app.load_plugins();
    app.enable_plugin("test.quick_notes", true);
    let note = ResKey::parse("made", ResType::TXT).unwrap();
    app.actions.push(mg_ui::Action::OpenTab(Tab::Dialog(key)));
    let mut h = harness(app, 1320.0, 820.0);
    let click = |h: &mut Harness<'_, Moonglow>, name: &str| {
        h.get_by_label(name).click();
        settle(h);
    };
    let doc = |h: &mut Harness<'_, Moonglow>| {
        h.state_mut().ws.as_mut().unwrap().doc(&key).unwrap().clone()
    };
    let written = |h: &Harness<'_, Moonglow>, name: &str| {
        let m = &h.state().ws.as_ref().unwrap().module;
        let bytes = |t| m.get(&ResKey::parse(name, t).unwrap()).unwrap();
        assert!(bytes(ResType::NCS).starts_with(b"NCS V1.0"));
        String::from_utf8(bytes(ResType::NSS).to_vec()).unwrap()
    };
    let missing = |h: &Harness<'_, Moonglow>, name: &str| {
        for t in [ResType::NSS, ResType::NCS] {
            assert!(
                !h.state().ws.as_ref().unwrap().module.contains(&ResKey::parse(name, t).unwrap())
            );
        }
    };
    settle(&mut h);
    click(&mut h, "[OWNER] - Other.");
    assert!(h.get_by_label("Quick Scripts").accesskit_node().is_disabled());
    click(&mut h, "[OWNER] - Elven greeting.");
    click(&mut h, "Quick Scripts");
    click(&mut h, "Elf");
    let race = condition(&mut h, &key, 1).0;
    let source = written(&h, &race);
    assert!(source.contains("GetRacialType(") && source.contains("== 1;"), "{source}");
    assert!(h.get_by_label("Quick Scripts").accesskit_node().is_disabled());
    undo_redo(&mut h, mg_ui::Action::Undo);
    missing(&h, &race);
    assert_eq!(doc(&mut h), g);
    undo_redo(&mut h, mg_ui::Action::Redo);
    let elves = doc(&mut h);

    click(&mut h, "[OWNER] - Greetings.");
    click(&mut h, "Quick Scripts");
    click(&mut h, "First Conversation");
    let first = condition(&mut h, &key, 0).0;
    let test = written(&h, &first);
    assert!(test.contains("GetLocalInt(") && !test.contains("SetLocalInt("));
    assert_eq!(action(&mut h, &key, 0).0, "my_action");
    let after = doc(&mut h);
    let end = after.root.resref("EndConversation").unwrap();
    assert_eq!(Some(end), after.root.resref("EndConverAbort"));
    let source = written(&h, &end.to_string());
    assert!(source.contains("SetLocalInt(") && source.contains("nw_walk_wp"));
    undo_redo(&mut h, mg_ui::Action::Undo);
    assert_eq!(doc(&mut h), elves);
    missing(&h, &first);
    missing(&h, &end.to_string());
    undo_redo(&mut h, mg_ui::Action::Redo);
    h.get_by_label_contains("Who are you?").click();
    settle(&mut h);
    click(&mut h, "Quick Scripts");
    click(&mut h, "First Conversation");
    let again = doc(&mut h);
    assert_eq!(Some(end), again.root.resref("EndConversation"));
    let reply = &again.root.list("EntryList").unwrap()[0].list("RepliesList").unwrap()[0];
    let again = reply.resref("Active").unwrap().to_string();
    assert_eq!(written(&h, &again), test);
    let with_script = format!("{again}.nss");
    let made = |h: &Harness<'_, Moonglow>| {
        assert_eq!(h.state().ws.as_ref().unwrap().module.get(&note), Some(with_script.as_bytes()));
    };
    made(&h);
    let edit = mg_edit::Edit::SetResource {
        key: ResKey::parse(&first, ResType::NSS).unwrap(),
        data: Some(format!("{test}// edited\n").into_bytes()),
    };
    h.state_mut()
        .actions
        .push(mg_ui::Action::Apply(mg_edit::Command::new("Save Script", vec![edit])));
    settle(&mut h);
    click(&mut h, "Cancel");
    assert_eq!(doc(&mut h), g);
    assert!(written(&h, &first).ends_with("// edited\n"));
    made(&h);
    assert_eq!(written(&h, &end.to_string()), source);
    for k in reserved {
        assert_eq!(h.state().ws.as_ref().unwrap().module.get(&k), Some(&b"keep"[..]));
    }

    // A custom abort handler rules out only the shortcut that would replace it.
    let custom = mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: "EndConverAbort".into(),
        value: Some(mg_gff::Value::resref(ResRef::from_str("on_abort").unwrap())),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Abort", vec![custom])));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Dialog(key)));
    settle(&mut h);
    click(&mut h, "[OWNER] - Greetings.");
    click(&mut h, "Quick Scripts");
    assert!(h.get_by_label("First Conversation").accesskit_node().is_disabled());
    click(&mut h, "Elf");
    let after = doc(&mut h);
    assert_eq!(after.root.resref("EndConverAbort").unwrap().to_string(), "on_abort");
    assert_eq!(after.root.resref("EndConversation"), g.root.resref("EndConversation"));
    assert!(!condition(&mut h, &key, 0).0.is_empty());
}

/// A project keeps a script's source, but drops its compiled copy.
#[test]
fn first_conversation_survives_reopening_a_nasher_project_and_renaming_the_dialog() {
    use mg_module::dialog::{Parent, add_node, new_dialog};
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-quick-project");
    let project = dir.join("project");
    let key = ResKey::parse("first", ResType::DLG).unwrap();
    let copy = ResKey::parse("second", ResType::DLG).unwrap();
    let mut g = new_dialog();
    for text in ["Hi.", "Next.", "Bye."] {
        add_node(&mut g, Parent::Root, text);
    }
    let mut m = Module::open(&sample_module(&dir)).unwrap();
    m.set_gff(key, &g).unwrap();
    m.save_as(&mg_module::ModuleLocation::Project {
        root: project.clone(),
        target: "default".into(),
    })
    .unwrap();
    let open = |k| {
        let mut app = game_app(&root, None);
        app.settings.no_last_area = true;
        app.settings.dialog_no_backup = true;
        app.open_module(&project);
        app.actions.push(mg_ui::Action::OpenTab(Tab::Dialog(k)));
        let mut h = harness(app, 1320.0, 820.0);
        settle(&mut h);
        h
    };
    let first = |h: &mut Harness<'_, Moonglow>, name: &str| {
        for button in [name, "Quick Scripts", "First Conversation"] {
            let b = h.get_by_label(button);
            assert!(!b.accesskit_node().is_disabled(), "{button}");
            b.click();
            settle(h);
        }
    };
    let mut h = open(key);
    first(&mut h, "[OWNER] - Hi.");
    let name = condition(&mut h, &key, 0).0;
    let ws = h.state_mut().ws.as_mut().unwrap();
    ws.flush().unwrap();
    let end = ws.doc(&key).unwrap().root.resref("EndConversation").unwrap();
    let ncs = ResKey::new(end, ResType::NCS);
    let compiled = ws.module.get(&ncs).unwrap().to_vec();
    ws.module.save().unwrap();
    drop(h);

    let mut h = open(key);
    assert!(!h.state().ws.as_ref().unwrap().module.contains(&ncs));
    first(&mut h, "[OWNER] - Next.");
    let ws = h.state_mut().ws.as_mut().unwrap();
    assert_eq!(ws.module.get(&ncs), Some(compiled.as_slice()));
    let now = ws.doc(&key).unwrap().clone();
    assert_eq!(now.root.resref("EndConverAbort"), Some(end));
    ws.module.set_gff(copy, &now).unwrap();
    ws.module.save().unwrap();
    drop(h);

    let mut h = open(copy);
    first(&mut h, "[OWNER] - Bye.");
    let again = condition(&mut h, &copy, 2).0;
    let m = &h.state().ws.as_ref().unwrap().module;
    let text = |n: &str| m.get(&ResKey::parse(n, ResType::NSS).unwrap()).unwrap();
    assert_eq!(text(&again), text(&name), "the same visit marker as the existing helper");
}

/// The Script Wizard holds its line by its number too, and is a window over
/// a conversation that stays live behind it: with an earlier reply deleted
/// while it was up, Finish set the script on the reply that had taken the
/// number (the review of November 2026, N5). It finds its line again, and
/// stays open, saying why, when the line is gone. A closed module takes
/// it along.
#[test]
fn the_script_wizard_sets_its_script_on_its_line_after_a_delete() {
    use mg_edit::GffPath;
    use mg_module::dialog::{Kind, Parent, nodes, remove, text};
    use mg_ui::script_wizard::{ScriptWizard, Step};
    let (mut h, key) = dialog_from_tree("ui-dialog-wizard-follows", &replies_dialog());
    let doc = |h: &mut Harness<'_, Moonglow>| {
        h.state_mut().ws.as_mut().unwrap().doc(&key).unwrap().clone()
    };
    let delete = |h: &mut Harness<'_, Moonglow>, pos: usize| {
        let mut g = doc(h);
        remove(&mut g, Parent::Node(Kind::Entry, 0), pos);
        let edit = mg_edit::Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) };
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.apply(mg_edit::Command::new("Delete line", vec![edit])).unwrap();
        h.run();
        h.run();
    };
    // The actions of "Kept two." (reply 2), at the wizard's last page.
    let open = |h: &mut Harness<'_, Moonglow>, reply: usize, name: &str| {
        let path = GffPath::root().item(Kind::Reply.list(), reply);
        let lists = std::sync::Arc::new(Default::default());
        let mut w = ScriptWizard::new(key, path, "Script", false, lists, name.into());
        w.step = Step::Name;
        h.state_mut().script_wizard = Some(w.opened_on(&doc(h)));
        h.run();
    };
    let scripts = |h: &mut Harness<'_, Moonglow>| -> Vec<(String, String)> {
        let g = doc(h);
        (nodes(&g, Kind::Reply).iter())
            .map(|n| (text(n), n.resref("Script").unwrap_or_default().to_string()))
            .collect()
    };
    let has = |h: &Harness<'_, Moonglow>, name: &str| {
        let module = &h.state().ws.as_ref().unwrap().module;
        module.contains(&ResKey::parse(name, ResType::NSS).unwrap())
    };
    open(&mut h, 2, "at_001");
    // "Gone." (reply 0) deleted behind it: "Kept two." is reply 1.
    delete(&mut h, 0);
    h.get_by_label("Finish").click();
    h.run();
    let set = |a: &str, b: &str| vec![(a.to_string(), b.to_string())];
    assert_eq!(scripts(&mut h), [set("Kept one.", ""), set("Kept two.", "at_001")].concat());
    assert!(has(&h, "at_001") && h.state().script_wizard.is_none());
    // Its line deleted behind it: nothing is written, the log says why,
    // and the wizard stays with what was chosen in it.
    open(&mut h, 0, "at_002");
    delete(&mut h, 0);
    h.get_by_label("Finish").click();
    h.run();
    assert_eq!(scripts(&mut h), set("Kept two.", "at_001"));
    assert!(!has(&h, "at_002"));
    assert!(h.state().script_wizard.is_some(), "it stays open");
    let said = h.state().log.entries.iter().any(|(_, m)| {
        m.starts_with("Script Wizard: the line this script was for is no longer in talk.dlg")
    });
    assert!(said, "{:?}", h.state().log.entries);
    assert!(!h.state().log.entries.iter().any(|(_, m)| m.contains("wrote at_002")));
    h.state_mut().close();
    assert!(h.state().script_wizard.is_none(), "a closed module's wizard is gone");
}

/// How a line is deleted.
#[derive(Debug, Clone, Copy)]
enum DeleteBy {
    /// The Delete key, after a click on the line.
    Key,
    /// Its right-click menu's Delete.
    Menu,
    /// The toolbar's Delete, after a click on the line.
    Button,
}

/// Deletes the `nth` row labelled `label` of conversation `key`.
fn delete_line(h: &mut Harness<'_, Moonglow>, key: ResKey, label: &str, nth: usize, by: DeleteBy) {
    let at = h.get_all_by_label(label).nth(nth).unwrap().rect().center();
    match by {
        DeleteBy::Key | DeleteBy::Button => {
            h.get_all_by_label(label).nth(nth).unwrap().click();
            h.run();
            h.hover_at(at);
            h.run();
            if matches!(by, DeleteBy::Key) {
                h.key_press(egui::Key::Delete);
            } else {
                dialog_click(h, "Delete");
            }
        }
        DeleteBy::Menu => {
            h.get_all_by_label(label).nth(nth).unwrap().click_secondary();
            h.run();
            // (The menu's, with its key: the header's Delete has none.)
            popup_item(h, "Delete Delete").click();
        }
    }
    h.run();
    h.run();
    assert_eq!(h.state().confirm_delete, None, "{label} ({by:?}): not the whole conversation");
    assert_eq!(h.state().dialog_views[&key].selected, None, "{label} ({by:?})");
}

/// Sacha's report: Delete on a line of a conversation opened from the
/// module tree asked to delete the whole conversation (the module tree
/// still had the keys), and Yes closed Moonglow. Each kind of line goes,
/// by the Delete key, the line's menu and the toolbar; with it its branch
/// and the links to what it owned; undo brings them back.
#[test]
fn deleting_conversation_lines_by_key_menu_and_button() {
    let mut cases: Vec<(&str, usize, Vec<&str>)> = Vec::new();
    let without = |gone: &[usize]| -> Vec<&str> {
        BRANCHING.iter().enumerate().filter(|(i, _)| !gone.contains(i)).map(|(_, l)| *l).collect()
    };
    // A link (the line it links to stays).
    cases.push(("Who are you?", 1, without(&[6])));
    // A line linked from elsewhere: its branch, and the link to it.
    cases.push(("Who are you?", 0, without(&[1, 2, 3, 6])));
    // A starting line with lines under it.
    cases.push(("[OWNER] - Hello there.", 0, without(&[0, 1, 2, 3, 4, 6])));
    // The last starting line, with a link under it.
    cases.push(("[OWNER] - Go away.", 0, without(&[5, 6])));
    // A line deep in a branch, with a line under it.
    cases.push(("[OWNER] - A traveller.", 0, without(&[2, 3])));
    // A line at the end of a branch.
    cases.push(("Farewell. [END DIALOGUE]", 0, without(&[3])));
    for (label, nth, after) in cases {
        for by in [DeleteBy::Key, DeleteBy::Menu, DeleteBy::Button] {
            let (mut h, key) = dialog_from_tree("ui-dialog-delete", &branching_dialog());
            assert_eq!(dialog_lines(&mut h, key), BRANCHING);
            delete_line(&mut h, key, label, nth, by);
            assert_eq!(dialog_lines(&mut h, key), after, "{label} ({by:?})");
            assert!(h.state().dock.find_tab(&Tab::Dialog(key)).is_some(), "still open");
            h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
            h.run();
            assert_eq!(dialog_lines(&mut h, key), BRANCHING, "{label} ({by:?}): undone");
        }
    }
}

/// The Save Conversation As window.
fn save_as_window<'h>(h: &'h Harness<'_, Moonglow>) -> egui_kittest::Node<'h> {
    h.get_all_by_label("Save Conversation As")
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Window)
        .expect("the window")
}

/// Types over what the window's name field holds.
fn name_it(h: &mut Harness<'_, Moonglow>, typed: &str) {
    save_as_window(h)
        .get_all_by_role(egui::accesskit::Role::TextInput)
        .find(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
        .unwrap()
        .type_text(typed);
    h.run_steps(2);
}

/// [`name_it`], then the window's button `press`.
pub(crate) fn save_as(h: &mut Harness<'_, Moonglow>, typed: &str, press: &str) {
    name_it(h, typed);
    save_as_window(h).get_by_label(press).click();
    settle(h);
}

/// The conversation editor open on `key`, and on no other of `others`.
#[track_caller]
fn editor_on(h: &Harness<'_, Moonglow>, key: ResKey, others: &[ResKey]) {
    assert!(h.state().dock.find_tab(&Tab::Dialog(key)).is_some(), "the editor's on {key}");
    for other in others {
        assert!(h.state().dock.find_tab(&Tab::Dialog(*other)).is_none(), "not on {other}");
    }
}

fn undo_redo(h: &mut Harness<'_, Moonglow>, action: mg_ui::Action) {
    h.state_mut().actions.push(action);
    settle(h);
}

/// Save As writes the conversation as edited under the new name, which the
/// editor goes on with, and sets the original back as its window found it,
/// in one Undo step (Aurora's Save As; a builder's request).
#[test]
fn save_conversation_as_copies_what_is_edited_and_leaves_the_original() {
    let (mut h, key) = dialog_from_tree("ui-dialog-save-as", &branching_dialog());
    let before = module_gff(&mut h, "talk", ResType::DLG).unwrap();
    delete_line(&mut h, key, "Farewell. [END DIALOGUE]", 0, DeleteBy::Key);
    let edited = dialog_lines(&mut h, key);
    assert_ne!(edited, BRANCHING);
    dialog_click(&mut h, "Save As…");
    // (Cut to a ResRef as Aurora's: lower case, no spaces, 16.)
    save_as(&mut h, "Talk Copy of the long name", "Save");
    let copy = ResKey::parse("talkcopyofthelon", ResType::DLG).unwrap();
    assert!(h.state().dock.find_tab(&Tab::Dialog(copy)).is_some(), "the editor's on the copy");
    assert!(h.state().dock.find_tab(&Tab::Dialog(key)).is_none());
    assert_eq!(dialog_lines(&mut h, copy), edited);
    assert_eq!(dialog_lines(&mut h, key), BRANCHING);
    assert_eq!(module_gff(&mut h, "talk", ResType::DLG).unwrap(), before);
    // One Undo step: the copy gone, the original edited again, and the
    // editor back on it; Redo takes it to the copy again.
    undo_redo(&mut h, mg_ui::Action::Undo);
    assert!(module_gff(&mut h, "talkcopyofthelon", ResType::DLG).is_none());
    editor_on(&h, key, &[copy]);
    assert_eq!(dialog_lines(&mut h, key), edited);
    undo_redo(&mut h, mg_ui::Action::Redo);
    editor_on(&h, copy, &[key]);
    assert_eq!(dialog_lines(&mut h, copy), edited);
    assert_eq!(dialog_lines(&mut h, key), BRANCHING);
    // Back on the original, its Cancel is what it was before Save As.
    undo_redo(&mut h, mg_ui::Action::Undo);
    h.get_by_label(mg_ui::dialog_view::CONVERSATION_HEADER).get_by_label("Cancel").click();
    settle(&mut h);
    assert!(h.state().dock.find_tab(&Tab::Dialog(key)).is_none());
    assert_eq!(dialog_lines(&mut h, key), BRANCHING);
}

/// The copy's own window has nothing to take back: its Cancel leaves it.
/// Undone with its editor closed and the original opened again, the
/// copy's is closed and the original's is left alone by Redo.
#[test]
fn save_conversation_as_and_the_editors_closed_or_opened_again() {
    let (mut h, key) = dialog_from_tree("ui-dialog-save-as-reopen", &branching_dialog());
    let copy = ResKey::parse("copy", ResType::DLG).unwrap();
    delete_line(&mut h, key, "Farewell. [END DIALOGUE]", 0, DeleteBy::Key);
    let edited = dialog_lines(&mut h, key);
    dialog_click(&mut h, "Save As…");
    save_as(&mut h, "copy", "Save");
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Dialog(key)));
    settle(&mut h);
    undo_redo(&mut h, mg_ui::Action::Undo);
    editor_on(&h, key, &[copy]);
    undo_redo(&mut h, mg_ui::Action::Redo);
    editor_on(&h, key, &[copy]);
    h.state_mut().actions.push(mg_ui::Action::CloseTab(Tab::Dialog(key)));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Dialog(copy)));
    settle(&mut h);
    h.get_by_label(mg_ui::dialog_view::CONVERSATION_HEADER).get_by_label("Cancel").click();
    settle(&mut h);
    assert_eq!(dialog_lines(&mut h, copy), edited);
}

/// A conversation only looked at (one of the game's) saved under another
/// name is the module's, edited there; Undo goes back to looking at it.
#[test]
fn save_conversation_as_from_one_only_looked_at() {
    let (mut h, _) = dialog_from_tree("ui-dialog-save-as-viewed", &branching_dialog());
    h.state_mut()
        .actions
        .push(mg_ui::Action::CloseTab(Tab::Dialog(ResKey::parse("talk", ResType::DLG).unwrap())));
    settle(&mut h);
    let game = ResKey::parse("game_talk", ResType::DLG).unwrap();
    let copy = ResKey::parse("mine", ResType::DLG).unwrap();
    h.state_mut().ws.as_mut().unwrap().view(game, branching_dialog());
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Dialog(game)));
    settle(&mut h);
    dialog_click(&mut h, "Save As…");
    save_as(&mut h, "mine", "Save");
    editor_on(&h, copy, &[game]);
    assert_eq!(dialog_lines(&mut h, copy), BRANCHING);
    assert!(!h.state().ws.as_ref().unwrap().module.contains(&game), "the game's not taken");
    delete_line(&mut h, copy, "Farewell. [END DIALOGUE]", 0, DeleteBy::Key);
    undo_redo(&mut h, mg_ui::Action::Undo);
    undo_redo(&mut h, mg_ui::Action::Undo);
    editor_on(&h, game, &[copy]);
    assert_eq!(dialog_lines(&mut h, game), BRANCHING);
    assert!(module_gff(&mut h, "mine", ResType::DLG).is_none());
}

/// With the module saved while the window is open, the original is left
/// as saved, not as the window found it.
#[test]
fn save_conversation_as_leaves_the_original_as_the_module_was_saved() {
    let (mut h, key) = dialog_from_tree("ui-dialog-save-as-saved", &branching_dialog());
    delete_line(&mut h, key, "Farewell. [END DIALOGUE]", 0, DeleteBy::Key);
    let saved = dialog_lines(&mut h, key);
    h.state_mut().actions.push(mg_ui::Action::Save);
    settle(&mut h);
    delete_line(&mut h, key, "Bye. [END DIALOGUE]", 0, DeleteBy::Key);
    let edited = dialog_lines(&mut h, key);
    dialog_click(&mut h, "Save As…");
    save_as(&mut h, "copy", "Save");
    let copy = ResKey::parse("copy", ResType::DLG).unwrap();
    assert_eq!(dialog_lines(&mut h, copy), edited);
    assert_eq!(dialog_lines(&mut h, key), saved);
}

/// Save As a name the module has says it is replaced, and replaces it; a
/// name of nothing is refused; its own name, or Cancel, changes nothing.
#[test]
fn save_conversation_as_over_another_and_refused_names() {
    let (mut h, key) = dialog_from_tree("ui-dialog-save-as-taken", &branching_dialog());
    let other = ResKey::parse("other", ResType::DLG).unwrap();
    let data = mg_module::dialog::new_dialog().to_bytes().unwrap();
    let edit = mg_edit::Edit::SetResource { key: other, data: Some(data) };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Other", vec![edit])));
    settle(&mut h);
    let taken = "The module has a conversation of this name; it will be replaced.";
    dialog_click(&mut h, "Save As…");
    assert!(h.query_by_label(taken).is_none(), "its own name is not another's");
    save_as(&mut h, "talk", "Save");
    assert_eq!(dialog_lines(&mut h, key), BRANCHING);
    dialog_click(&mut h, "Save As…");
    save_as(&mut h, "!! ??", "Save");
    assert!(h.query_by_label("Save Conversation As").is_some(), "Save refused: no name");
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    assert!(h.query_by_label("Save Conversation As").is_none());
    assert!(dialog_lines(&mut h, other).is_empty());
    dialog_click(&mut h, "Save As…");
    name_it(&mut h, "other");
    assert!(h.query_by_label(taken).is_some(), "said before it is replaced");
    save_as_window(&h).get_by_label("Save").click();
    settle(&mut h);
    assert_eq!(dialog_lines(&mut h, other), BRANCHING);
    assert_eq!(dialog_lines(&mut h, key), BRANCHING);
    assert!(h.state().dock.find_tab(&Tab::Dialog(other)).is_some());
}

/// Deleting lines one after another as the lines left are numbered anew,
/// down to the last; a selection the tree no longer has (redone under it)
/// is let go; Delete with nothing selected does nothing.
#[test]
fn deleting_conversation_lines_down_to_the_last() {
    let (mut h, key) = dialog_from_tree("ui-dialog-delete-all", &branching_dialog());
    // The first greeting: the second is the first line now.
    delete_line(&mut h, key, "[OWNER] - Hello there.", 0, DeleteBy::Key);
    assert_eq!(dialog_lines(&mut h, key), ["Entry|Go away.|"]);
    // Undone; a line deep in the branch selected; redone under it.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    h.get_by_label("Farewell. [END DIALOGUE]").click();
    h.run();
    assert!(h.state().dialog_views[&key].selected.is_some());
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Y);
    h.run();
    h.run();
    assert_eq!(dialog_lines(&mut h, key), ["Entry|Go away.|"]);
    assert_eq!(h.state().dialog_views[&key].selected, None, "no such line now");
    // Keys with that selection gone.
    for k in [egui::Key::ArrowRight, egui::Key::ArrowLeft, egui::Key::ArrowDown] {
        h.key_press(k);
        h.run();
    }
    assert_eq!(dialog_lines(&mut h, key), ["Entry|Go away.|"]);
    // The last line.
    delete_line(&mut h, key, "[OWNER] - Go away.", 0, DeleteBy::Key);
    assert!(dialog_lines(&mut h, key).is_empty());
    // Nothing selected (Root): Delete deletes nothing, asks nothing.
    h.key_press(egui::Key::Delete);
    h.run();
    h.run();
    assert_eq!(h.state().confirm_delete, None);
    assert!(h.state().dock.find_tab(&Tab::Dialog(key)).is_some());
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(dialog_lines(&mut h, key), ["Entry|Go away.|"]);
}

/// The second half of Sacha's crash: deleting the conversation (the
/// module tree's Delete…, answered Delete) while it is open in its window
/// closed Moonglow (egui_dock drew the window left empty). The window
/// closes with it, and undo brings the conversation back.
#[test]
fn deleting_a_conversation_open_in_its_window() {
    let (mut h, key) = dialog_from_tree("ui-dialog-delete-file", &branching_dialog());
    let window = |h: &Harness<'_, Moonglow>| {
        h.state()
            .dock
            .iter_surfaces()
            .filter(|s| matches!(s, egui_dock::Surface::Window(..)))
            .count()
    };
    assert_eq!(window(&h), 1, "the conversation's window");
    h.state_mut().actions.push(mg_ui::Action::DeleteDialog(key));
    h.run();
    h.get_by_label("Delete from Module");
    // (The toolbar's Delete is off: no line is selected.)
    let delete = h.get_all_by_label("Delete").find(|n| !n.accesskit_node().is_disabled());
    delete.unwrap().click();
    h.run();
    h.run();
    h.run();
    assert!(!h.state().ws.as_ref().unwrap().module.contains(&key));
    assert!(h.state().dock.find_tab(&Tab::Dialog(key)).is_none());
    assert_eq!(window(&h), 0, "its window went with it");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert!(h.state().ws.as_ref().unwrap().module.contains(&key));
}

/// A conversation opened from the module tree has the keys at once, as
/// Aurora gives them to the conversation it opens: Delete before any
/// click in the editor asks nothing of the whole conversation (the module
/// tree's Delete, which still had the keys, did), and Down goes to its
/// first line.
#[test]
fn a_conversation_opened_from_the_tree_has_the_keys() {
    let (mut h, key) = dialog_from_tree("ui-dialog-opened-keys", &branching_dialog());
    h.key_press(egui::Key::Delete);
    h.run();
    h.run();
    assert_eq!(h.state().confirm_delete, None, "not the module tree's Delete");
    assert!(h.query_by_label("Delete from Module").is_none());
    assert!(h.state().ws.as_ref().unwrap().module.contains(&key));
    h.key_press(egui::Key::ArrowDown);
    h.run();
    assert!(h.state().dialog_views[&key].selected.is_some(), "the tree's Down");
}

/// A list of choices in the conversation editor reached with Tab keeps the
/// arrow keys, though the tree has the keys: Down chooses the next
/// animation, and the tree's selection stays.
#[test]
fn a_conversation_s_list_reached_with_tab_keeps_the_arrows() {
    use mg_module::dialog::ANIMATIONS;
    let (mut h, key) = dialog_from_tree("ui-dialog-list-arrows", &branching_dialog());
    let selected = |h: &Harness<'_, Moonglow>| h.state().dialog_views[&key].selected;
    h.get_by_label("[OWNER] - Hello there.").click();
    h.run();
    let line = selected(&h);
    assert!(line.is_some());
    let combo = egui::accesskit::Role::ComboBox;
    let shows = |h: &Harness<'_, Moonglow>, v: &str| {
        h.query_all_by_role(combo).any(|n| n.accesskit_node().value().as_deref() == Some(v))
    };
    let animation = |h: &Harness<'_, Moonglow>| {
        h.get_all_by_role(combo)
            .find(|n| n.accesskit_node().value().as_deref() == Some(ANIMATIONS[0].0))
            .map(|n| n.is_focused())
    };
    assert_eq!(animation(&h), Some(false), "Play Animation, not in focus");
    // From Actions Taken's Script Wizard…, the section before Other
    // Actions on the Data panel's scroll (M4's U14), Tab from widget to
    // widget until the list's.
    in_section(&h, "Actions Taken", "Script Wizard…").focus();
    h.run_steps(2);
    for _ in 0..30 {
        if animation(&h) == Some(true) {
            break;
        }
        h.key_press(egui::Key::Tab);
        h.run_steps(2);
    }
    assert_eq!(animation(&h), Some(true), "Tab reached Play Animation");
    h.key_press(egui::Key::ArrowDown);
    h.run_steps(3);
    assert!(shows(&h, ANIMATIONS[1].0), "Down chose the next animation");
    assert_eq!(selected(&h), line, "and left the tree's selection");
    h.key_press(egui::Key::ArrowUp);
    h.run_steps(3);
    assert!(shows(&h, ANIMATIONS[0].0), "and Up the first again");
    assert_eq!(selected(&h), line);
}

/// Sacha's report: in Aurora the arrow keys go from line to line of a
/// conversation; in Moonglow nothing happened (they were the module
/// tree's). After a click in the tree, as Windows' tree control (Aurora's)
/// has them: Up and Down to the row above or below, Right opens a line
/// out and then goes to its first line, Left folds it and then goes to
/// the line it is under, Home and End to the first row (Root) and the
/// last, Page Up and Page Down a page.
#[test]
fn the_conversation_tree_by_the_arrow_keys() {
    use mg_module::dialog::{Kind, Parent};
    use mg_ui::dialog_view::Row;
    let (mut h, key) = dialog_from_tree("ui-dialog-arrows", &branching_dialog());
    let tree_cursor = h.state().tree_cursor;
    assert!(tree_cursor.is_some(), "the module tree had the keys");
    let selected = |h: &Harness<'_, Moonglow>| h.state().dialog_views[&key].selected;
    let press = |h: &mut Harness<'_, Moonglow>, k: egui::Key| {
        h.key_press(k);
        h.run();
        h.run();
    };
    let row = |parent: Parent, pos: usize| Some(Row { parent, pos });
    let hello = row(Parent::Root, 0);
    let who = row(Parent::Node(Kind::Entry, 0), 0);
    let traveller = row(Parent::Node(Kind::Reply, 0), 0);
    let farewell = row(Parent::Node(Kind::Entry, 1), 0);
    let bye = row(Parent::Node(Kind::Entry, 0), 1);
    let go = row(Parent::Root, 1);
    let link = row(Parent::Node(Kind::Entry, 2), 0);
    h.get_by_label("[OWNER] - Hello there.").click();
    h.run();
    assert_eq!(selected(&h), hello);
    // Down and Up, row by row, as they are drawn.
    for want in [who, traveller, farewell, bye, go, link] {
        press(&mut h, egui::Key::ArrowDown);
        assert_eq!(selected(&h), want);
    }
    press(&mut h, egui::Key::ArrowDown);
    assert_eq!(selected(&h), link, "the last row stays");
    assert_eq!(h.state().tree_cursor, tree_cursor, "not the module tree's keys");
    press(&mut h, egui::Key::ArrowUp);
    assert_eq!(selected(&h), go);
    // Home: Root; Up there stays; End: the last row.
    press(&mut h, egui::Key::Home);
    assert_eq!(selected(&h), None);
    press(&mut h, egui::Key::ArrowUp);
    assert_eq!(selected(&h), None);
    press(&mut h, egui::Key::End);
    assert_eq!(selected(&h), link);
    // A link has nothing under it: Right does nothing, Left goes up.
    press(&mut h, egui::Key::ArrowRight);
    assert_eq!(selected(&h), link);
    press(&mut h, egui::Key::ArrowLeft);
    assert_eq!(selected(&h), go);
    // Left folds an open line; again, up to Root; Right from Root goes to
    // the first line; Right opens the folded one, and again goes into it.
    press(&mut h, egui::Key::Home);
    press(&mut h, egui::Key::ArrowRight);
    assert_eq!(selected(&h), hello);
    press(&mut h, egui::Key::ArrowLeft);
    assert!(h.state().dialog_views[&key].collapsed.contains(&(Kind::Entry, 0)));
    assert!(h.query_by_label("Bye. [END DIALOGUE]").is_none(), "folded");
    assert_eq!(selected(&h), hello);
    press(&mut h, egui::Key::ArrowDown);
    assert_eq!(selected(&h), go, "past the folded lines");
    press(&mut h, egui::Key::ArrowUp);
    press(&mut h, egui::Key::ArrowLeft);
    assert_eq!(selected(&h), None, "Root");
    press(&mut h, egui::Key::ArrowDown);
    press(&mut h, egui::Key::ArrowRight);
    assert!(!h.state().dialog_views[&key].collapsed.contains(&(Kind::Entry, 0)));
    h.get_by_label("Bye. [END DIALOGUE]");
    assert_eq!(selected(&h), hello);
    press(&mut h, egui::Key::ArrowRight);
    assert_eq!(selected(&h), who);
    // Left from a line with lines under it, open: folds it; again: up.
    press(&mut h, egui::Key::ArrowLeft);
    assert_eq!(selected(&h), who);
    press(&mut h, egui::Key::ArrowLeft);
    assert_eq!(selected(&h), hello);
    // Page Down and Page Up: as far as there are rows, here.
    press(&mut h, egui::Key::PageDown);
    assert_eq!(selected(&h), link);
    press(&mut h, egui::Key::PageUp);
    assert_eq!(selected(&h), None);
    // Alt+Up and Alt+Down still move the line.
    press(&mut h, egui::Key::End);
    press(&mut h, egui::Key::ArrowUp);
    assert_eq!(selected(&h), go);
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowUp);
    h.run();
    h.run();
    assert_eq!(selected(&h), hello, "moved up: the first line now");
    assert_eq!(dialog_lines(&mut h, key)[0], "Entry|Go away.|");
}

/// The arrow keys are the tree's only while no field is typed in: in the
/// line's Text and in the Find What field they move the text cursor.
#[test]
fn the_conversation_tree_s_keys_leave_text_fields_alone() {
    let (mut h, key) = dialog_from_tree("ui-dialog-arrows-text", &branching_dialog());
    let selected = |h: &Harness<'_, Moonglow>| h.state().dialog_views[&key].selected;
    h.get_all_by_label("Who are you?").next().unwrap().click();
    h.run();
    let who = selected(&h);
    assert!(who.is_some());
    // The line's text: Home, then typing, puts the text first.
    let is_text = |n: &egui_kittest::Node<'_>| {
        n.accesskit_node().role() == egui::accesskit::Role::MultilineTextInput
    };
    h.get_all_by_role(egui::accesskit::Role::MultilineTextInput).find(is_text).unwrap().click();
    h.run();
    for k in [egui::Key::ArrowDown, egui::Key::ArrowUp, egui::Key::End, egui::Key::Home] {
        h.key_press(k);
        h.run();
    }
    assert_eq!(selected(&h), who, "the selection stays");
    h.event(egui::Event::Text("So, ".into()));
    h.run();
    h.key_press(egui::Key::Tab);
    h.run();
    h.run();
    assert!(dialog_lines(&mut h, key).contains(&"  Reply|So, Who are you?|".to_string()));
    // The Find What field.
    h.get_all_by_label("So, Who are you?").next().unwrap().click();
    h.run();
    let over = h.get_all_by_label("So, Who are you?").next().unwrap().rect().center();
    h.hover_at(over);
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F);
    h.run();
    h.run();
    assert!(h.ctx.egui_wants_keyboard_input(), "Find What has the keyboard");
    h.event(egui::Event::Text("ab".into()));
    h.run();
    h.key_press(egui::Key::ArrowLeft);
    h.run();
    h.event(egui::Event::Text("X".into()));
    h.run();
    assert_eq!(h.state().dialog_views[&key].search.find, "aXb");
    h.key_press(egui::Key::ArrowDown);
    h.run();
    assert_eq!(selected(&h), who, "the selection stays");
}

/// A step of the arrow keys scrolls the line it goes to into sight.
#[test]
fn the_conversation_tree_s_keys_scroll_to_the_line() {
    use mg_module::dialog::{Parent, add_node, new_dialog};
    let mut g = new_dialog();
    for i in 0..80 {
        add_node(&mut g, Parent::Root, &format!("Line {i}."));
    }
    let (mut h, key) = dialog_from_tree("ui-dialog-arrows-scroll", &g);
    h.get_by_label("[OWNER] - Line 0.").click();
    h.run();
    let line = |h: &Harness<'_, Moonglow>, i: usize| {
        h.get_by_label(&format!("[OWNER] - Line {i}.")).rect()
    };
    assert!(line(&h, 79).top() > 800.0, "out of sight");
    h.key_press(egui::Key::End);
    h.run();
    h.run();
    h.run();
    let shown = line(&h, 79);
    assert!(shown.top() > 0.0 && shown.bottom() <= 800.0, "{shown:?}");
    assert!(line(&h, 0).top() < 0.0, "scrolled away");
    // Page Up: a page of rows above, drawn.
    h.key_press(egui::Key::PageUp);
    h.run();
    h.run();
    h.run();
    let at = h.state().dialog_views[&key].selected.unwrap().pos;
    assert!((40..79).contains(&at), "{at}");
    let shown = line(&h, at);
    assert!(shown.top() > 0.0 && shown.bottom() <= 800.0, "{shown:?}");
    // Down from there, one row.
    h.key_press(egui::Key::ArrowDown);
    h.run();
    assert_eq!(h.state().dialog_views[&key].selected.unwrap().pos, at + 1);
    // Ctrl+Up and Ctrl+Down scroll a row, the selection staying.
    let selected = h.state().dialog_views[&key].selected;
    let top = line(&h, at).top();
    for _ in 0..2 {
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::ArrowUp);
        h.run();
        h.run();
    }
    let up = line(&h, at).top() - top;
    assert!((30.0..80.0).contains(&up), "two rows down the window: {up}");
    assert_eq!(h.state().dialog_views[&key].selected, selected);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::ArrowDown);
    h.run();
    h.run();
    let down = line(&h, at).top() - top;
    assert!((up * 0.4..up * 0.6).contains(&down), "a row back: {down} of {up}");
    assert_eq!(h.state().dialog_views[&key].selected, selected);
}

/// The other keys of Windows' tree control (Aurora's): Backspace to the
/// line a row is under; the keypad's + and − open and fold the selected
/// line, * opens everything under it; a letter typed goes to the next
/// line whose text begins with it (not the speaker an NPC's row names
/// first), round the end; with the tree's keys only, not in a text field.
#[test]
fn the_conversation_tree_s_other_keys() {
    use mg_module::dialog::{Kind, Parent};
    use mg_ui::dialog_view::Row;
    use mg_ui::keys::Cmd;
    let (mut h, key) = dialog_from_tree("ui-dialog-tree-keys", &branching_dialog());
    let selected = |h: &Harness<'_, Moonglow>| h.state().dialog_views[&key].selected;
    let folded = |h: &Harness<'_, Moonglow>, line| {
        h.state().dialog_views[&key].collapsed.contains(&(Kind::Entry, line))
    };
    let press = |h: &mut Harness<'_, Moonglow>, k: egui::Key| {
        h.key_press(k);
        h.run();
        h.run();
    };
    let typed = |h: &mut Harness<'_, Moonglow>, t: &str| {
        h.event(egui::Event::Text(t.into()));
        h.run();
        h.run();
    };
    let row = |parent: Parent, pos: usize| Some(Row { parent, pos });
    let hello = row(Parent::Root, 0);
    let who = row(Parent::Node(Kind::Entry, 0), 0);
    let traveller = row(Parent::Node(Kind::Reply, 0), 0);
    let bye = row(Parent::Node(Kind::Entry, 0), 1);
    let go = row(Parent::Root, 1);
    let link = row(Parent::Node(Kind::Entry, 2), 0);
    // Backspace: up the branch to Root, and no further. (On macOS Delete
    // Line has Backspace too, the Mac's delete key, and a command's key
    // wins: there it is Delete alone here.)
    h.state_mut().keymap.set(
        Cmd::DeleteLine,
        vec![egui::KeyboardShortcut::new(egui::Modifiers::NONE, egui::Key::Delete)],
    );
    h.get_by_label("Farewell. [END DIALOGUE]").click();
    h.run();
    for want in [traveller, who, hello, None, None] {
        press(&mut h, egui::Key::Backspace);
        assert_eq!(selected(&h), want);
    }
    // Letters, each after a pause, from Root: "b" goes to Bye; "w" to Who
    // and to the link to it, then round the end; "[" to the NPC lines, as
    // their rows begin (Aurora's go by the row: watched), and "[owner] -
    // g" typed at once to "Go away."; "h" to no row; "r" to Root; a letter
    // no row begins with stays.
    let pause = |h: &mut Harness<'_, Moonglow>| h.run_steps(5);
    typed(&mut h, "b");
    assert_eq!(selected(&h), bye);
    for want in [link, who, link] {
        pause(&mut h);
        typed(&mut h, "w");
        assert_eq!(selected(&h), want);
    }
    pause(&mut h);
    typed(&mut h, "[");
    assert_eq!(selected(&h), hello);
    pause(&mut h);
    typed(&mut h, "[owner] - G");
    assert_eq!(selected(&h), go);
    pause(&mut h);
    typed(&mut h, "h");
    assert_eq!(selected(&h), go, "no row begins with h");
    pause(&mut h);
    typed(&mut h, "r");
    assert_eq!(selected(&h), None, "Root");
    pause(&mut h);
    typed(&mut h, "x");
    assert_eq!(selected(&h), None);
    // The keypad's −, then +: Hello folded, opened, the selection
    // staying on it; each again does nothing.
    press(&mut h, egui::Key::ArrowDown);
    press(&mut h, egui::Key::Minus);
    assert!(folded(&h, 0) && h.query_by_label("Bye. [END DIALOGUE]").is_none());
    press(&mut h, egui::Key::Minus);
    assert!(folded(&h, 0));
    assert_eq!(selected(&h), hello);
    press(&mut h, egui::Key::Plus);
    assert!(!folded(&h, 0));
    h.get_by_label("Bye. [END DIALOGUE]");
    assert_eq!(selected(&h), hello);
    // A letter finds only lines drawn: in a folded branch, none.
    press(&mut h, egui::Key::Minus);
    typed(&mut h, "f");
    assert_eq!(selected(&h), hello);
    // *: Hello's branch opened all through, a line folded deeper too;
    // not Go's.
    press(&mut h, egui::Key::Plus);
    h.get_by_label("[OWNER] - A traveller.").click();
    h.run();
    press(&mut h, egui::Key::Minus);
    assert!(folded(&h, 1));
    h.get_by_label("[OWNER] - Go away.").click();
    h.run();
    press(&mut h, egui::Key::Minus);
    h.get_by_label("[OWNER] - Hello there.").click();
    h.run();
    press(&mut h, egui::Key::Minus);
    typed(&mut h, "*");
    assert!(!folded(&h, 0) && !folded(&h, 1), "Hello's branch open");
    h.get_by_label("Farewell. [END DIALOGUE]");
    assert!(folded(&h, 2), "Go away still folded");
    // From Root: everything.
    press(&mut h, egui::Key::Home);
    typed(&mut h, "*");
    assert!(h.state().dialog_views[&key].collapsed.is_empty());
    // Typing in the line's text types there.
    h.get_by_label("[OWNER] - Go away.").click();
    h.run();
    let text = h.get_all_by_role(egui::accesskit::Role::MultilineTextInput).next().unwrap();
    text.click();
    h.run();
    press(&mut h, egui::Key::End);
    typed(&mut h, "b");
    press(&mut h, egui::Key::Minus);
    press(&mut h, egui::Key::Backspace);
    typed(&mut h, "-x*");
    h.key_press(egui::Key::Tab);
    h.run();
    h.run();
    assert_eq!(selected(&h), go, "the selection stays");
    assert!(!folded(&h, 2));
    assert!(dialog_lines(&mut h, key).contains(&"Entry|Go away.-x*|".to_string()));
}

/// The conversation Aurora was watched typing in: an NPC's greeting with
/// three replies, the second answered by an NPC line beginning with "O"
/// with a reply beginning with "O" under it.
fn typing_dialog() -> Gff {
    use mg_module::dialog::{Kind, Parent, add_node, new_dialog};
    let mut g = new_dialog();
    let hello = add_node(&mut g, Parent::Root, "Hello there.");
    add_node(&mut g, Parent::Node(Kind::Entry, hello), "Goodbye.");
    let gold = add_node(&mut g, Parent::Node(Kind::Entry, hello), "Gold, please.");
    let over = add_node(&mut g, Parent::Node(Kind::Reply, gold), "Over here.");
    add_node(&mut g, Parent::Node(Kind::Entry, over), "Off I go.");
    add_node(&mut g, Parent::Node(Kind::Entry, hello), "Hmm.");
    g
}

/// Letters typed in the tree go by its rows as drawn, as Aurora's did
/// (watched): "o" goes to "Off I go.", not to the NPC's "Over here.", whose
/// row begins with `[OWNER]`. Typed in quick succession they go by all of
/// them ("gol": "Gold, please."), the same letter again to the next row
/// beginning with it, and a pause starts over.
#[test]
fn the_conversation_tree_s_letters_typed_quickly() {
    use mg_module::dialog::{Kind, Parent};
    use mg_ui::dialog_view::Row;
    let (mut h, key) = dialog_from_tree("ui-dialog-type-ahead", &typing_dialog());
    let selected = |h: &Harness<'_, Moonglow>| h.state().dialog_views[&key].selected;
    let row = |parent: Parent, pos: usize| Some(Row { parent, pos });
    let (goodbye, gold) =
        (row(Parent::Node(Kind::Entry, 0), 0), row(Parent::Node(Kind::Entry, 0), 1));
    let off = row(Parent::Node(Kind::Entry, 1), 0);
    let hmm = row(Parent::Node(Kind::Entry, 0), 2);
    // (Each letter a step after the last: a quarter of a second.)
    let typed = |h: &mut Harness<'_, Moonglow>, t: &str| {
        for c in t.chars() {
            h.event(egui::Event::Text(c.to_string()));
        }
        h.run();
        h.run();
    };
    let home = |h: &mut Harness<'_, Moonglow>| {
        h.key_press(egui::Key::Home);
        h.run();
        h.run();
    };
    h.get_by_label("Root").click();
    h.run();
    typed(&mut h, "o");
    assert_eq!(selected(&h), off, "the row's text, its speaker first");
    home(&mut h);
    typed(&mut h, "h");
    assert_eq!(selected(&h), hmm);
    home(&mut h);
    typed(&mut h, "gol");
    assert_eq!(selected(&h), gold);
    home(&mut h);
    typed(&mut h, "gg");
    assert_eq!(selected(&h), gold, "the same letter: Goodbye, then Gold");
    home(&mut h);
    typed(&mut h, "g");
    assert_eq!(selected(&h), goodbye);
    h.run_steps(5);
    typed(&mut h, "o");
    assert_eq!(selected(&h), off, "after a pause, o alone");
}

/// A key the tree reads that a conversation command was given in Options
/// › Keyboard is the command's (a Mac's delete key is Backspace): Delete
/// Line on Backspace deletes the line, rather than going to the one it is
/// under, and Add Line on N adds one rather than looking for a line.
#[test]
fn a_conversation_command_on_a_tree_key_wins() {
    let (mut h, key) = dialog_from_tree("ui-dialog-key-command", &branching_dialog());
    let chosen = &mut h.state_mut().settings.key_bindings;
    chosen.insert("delete-line".into(), vec!["Backspace".into()]);
    chosen.insert("add-line".into(), vec!["N".into()]);
    h.run();
    h.get_by_label("Bye. [END DIALOGUE]").click();
    h.run();
    h.key_press(egui::Key::Backspace);
    h.run();
    h.run();
    assert!(!dialog_lines(&mut h, key).contains(&"  Reply|Bye.|".to_string()), "deleted");
    h.get_by_label("[OWNER] - Go away.").click();
    h.run();
    let n = |pressed| egui::Event::Key {
        key: egui::Key::N,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    h.event(n(true));
    h.event(egui::Event::Text("n".into()));
    h.event(n(false));
    h.run();
    h.run();
    assert!(h.state().dialog_views[&key].input.is_some(), "Add Line's popup");
}

/// Delete and the conversation's other commands work while its tree has
/// the keys, wherever the pointer is (Aurora's control with the focus has
/// them), not only with the pointer over the editor.
#[test]
fn conversation_commands_go_where_the_tree_s_keys_are() {
    let (mut h, key) = dialog_from_tree("ui-dialog-keys-commands", &branching_dialog());
    h.get_by_label("Bye. [END DIALOGUE]").click();
    h.run();
    // The pointer over the module tree, left of the editor.
    let tree = h.get_by_label_contains("Conversations").rect();
    let editor = h.get_by_label("Root").rect();
    assert!(tree.right() < editor.left(), "{tree:?} {editor:?}");
    h.hover_at(tree.center());
    h.run();
    h.key_press(egui::Key::Delete);
    h.run();
    h.run();
    assert_eq!(h.state().confirm_delete, None, "not the module tree's Delete");
    assert!(!dialog_lines(&mut h, key).contains(&"  Reply|Bye.|".to_string()), "deleted");
}

/// Escape hands the tree's keys back, as the module tree's Escape does
/// (Aurora's Escape does nothing in its tree: watched); not the Escape
/// that takes the keyboard from the line's Text, after which the arrows
/// are the tree's again.
#[test]
fn escape_hands_the_conversation_tree_s_keys_back() {
    use mg_module::dialog::{Kind, Parent};
    use mg_ui::dialog_view::Row;
    let (mut h, key) = dialog_from_tree("ui-dialog-keys-escape", &branching_dialog());
    let selected = |h: &Harness<'_, Moonglow>| h.state().dialog_views[&key].selected;
    let press = |h: &mut Harness<'_, Moonglow>, k: egui::Key| {
        h.key_press(k);
        h.run();
        h.run();
    };
    let traveller = Some(Row { parent: Parent::Node(Kind::Reply, 0), pos: 0 });
    let farewell = Some(Row { parent: Parent::Node(Kind::Entry, 1), pos: 0 });
    h.get_all_by_label("Who are you?").next().unwrap().click();
    h.run();
    h.get_all_by_role(egui::accesskit::Role::MultilineTextInput).next().unwrap().click();
    h.run();
    assert!(h.ctx.text_edit_focused());
    press(&mut h, egui::Key::Escape);
    assert!(!h.ctx.text_edit_focused());
    press(&mut h, egui::Key::ArrowDown);
    assert_eq!(selected(&h), traveller, "the tree's keys still");
    press(&mut h, egui::Key::Escape);
    press(&mut h, egui::Key::ArrowDown);
    assert_eq!(selected(&h), traveller, "handed back");
    h.get_by_label("[OWNER] - A traveller.").click();
    h.run();
    press(&mut h, egui::Key::ArrowDown);
    assert_eq!(selected(&h), farewell, "a click gives them again");
}

/// Tab out of the line's Text goes to a button; an arrow then moves the
/// tree's selection, not egui's focus from widget to widget too: the keys
/// are the tree's.
#[test]
fn an_arrow_after_tab_moves_the_tree_alone() {
    use mg_module::dialog::{Kind, Parent};
    use mg_ui::dialog_view::Row;
    let (mut h, key) = dialog_from_tree("ui-dialog-keys-tab", &branching_dialog());
    let selected = |h: &Harness<'_, Moonglow>| h.state().dialog_views[&key].selected;
    h.get_all_by_label("Who are you?").next().unwrap().click();
    h.run();
    h.get_all_by_role(egui::accesskit::Role::MultilineTextInput).next().unwrap().click();
    h.run();
    h.key_press(egui::Key::Tab);
    h.run();
    h.run();
    let focused = h.ctx.memory(|m| m.focused());
    assert!(focused.is_some() && !h.ctx.text_edit_focused(), "a button has the focus");
    h.key_press(egui::Key::ArrowDown);
    h.run();
    h.run();
    assert_eq!(selected(&h), Some(Row { parent: Parent::Node(Kind::Reply, 0), pos: 0 }));
    assert_eq!(h.ctx.memory(|m| m.focused()), None, "the focus went nowhere else");
}

/// Bookmarks and folded lines follow their lines across a change the
/// editor didn't make (a plugin's, the file changed outside Moonglow):
/// found again in it by what they say and the lines over them, a line
/// gone with its bookmark; undo brings it back.
#[test]
fn bookmarks_and_folded_lines_follow_their_lines_across_a_change_made_elsewhere() {
    use mg_module::dialog::{Kind, Parent, remove};
    let (e, r) = (Kind::Entry, Kind::Reply);
    let (mut h, key) = dialog_from_tree("ui-dialog-bookmarks-elsewhere", &branching_dialog());
    let marks = |h: &Harness<'_, Moonglow>| h.state().dialog_views[&key].bookmarks.clone();
    let folds = |h: &Harness<'_, Moonglow>| h.state().dialog_views[&key].collapsed.clone();
    for label in ["[OWNER] - Go away.", "Farewell. [END DIALOGUE]", "Bye. [END DIALOGUE]"] {
        h.get_by_label(label).click();
        h.run();
        h.get_by_label("Bookmark").click();
        h.run();
    }
    h.get_by_label("[OWNER] - Go away.").click();
    h.run();
    h.key_press(egui::Key::ArrowLeft);
    h.run();
    h.run();
    assert_eq!((marks(&h), folds(&h)), (vec![(e, 2), (r, 1), (r, 2)], [(e, 2)].into()));
    // The traveller deleted by something else: Go away is entry 1, Bye
    // reply 1.
    let mut g = branching_dialog();
    remove(&mut g, Parent::Node(r, 0), 0);
    let edit = mg_edit::Edit::SetResource { key, data: g.to_bytes().ok() };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Plugin", vec![edit])));
    h.run();
    h.run();
    assert_eq!(marks(&h), [(e, 1), (r, 1)]);
    assert_eq!(folds(&h), [(e, 1)].into());
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    h.run();
    assert_eq!(dialog_lines(&mut h, key), BRANCHING);
    assert_eq!(marks(&h), [(e, 2), (r, 1), (r, 2)]);
    assert_eq!(folds(&h), [(e, 2)].into());
}

/// Folding a branch with its Collapse button while a line in it is selected
/// selects the line folded, as Windows' tree control does (the selection
/// was left out of sight, and the keys went on from Root); Collapse All
/// selects the first line it is under.
#[test]
fn folding_over_the_selection_selects_the_line_folded() {
    use mg_module::dialog::{Kind, Parent};
    use mg_ui::dialog_view::Row;
    let (mut h, key) = dialog_from_tree("ui-dialog-fold-selection", &branching_dialog());
    let selected = |h: &Harness<'_, Moonglow>| h.state().dialog_views[&key].selected;
    let who = Some(Row { parent: Parent::Node(Kind::Entry, 0), pos: 0 });
    let hello = Some(Row { parent: Parent::Root, pos: 0 });
    h.get_by_label("Farewell. [END DIALOGUE]").click();
    h.run();
    // Who's Collapse, named with its line and said open.
    let who_arrow = h.get_by_label("Collapse Who are you?");
    assert_eq!(who_arrow.accesskit_node().data().is_expanded(), Some(true));
    who_arrow.click();
    h.run();
    h.run();
    assert!(h.state().dialog_views[&key].collapsed.contains(&(Kind::Reply, 0)));
    assert_eq!(selected(&h), who);
    // The keys go on from there: Down to Bye.
    h.key_press(egui::Key::ArrowDown);
    h.run();
    h.run();
    assert_eq!(selected(&h), Some(Row { parent: Parent::Node(Kind::Entry, 0), pos: 1 }));
    // Closed, said so, and named for what it does now.
    let who_arrow = h.get_by_label("Expand Who are you?");
    assert_eq!(who_arrow.accesskit_node().data().is_expanded(), Some(false));
    // A fold elsewhere leaves the selection.
    h.get_by_label("Collapse [OWNER] - Go away.").click();
    h.run();
    h.run();
    assert!(h.state().dialog_views[&key].collapsed.contains(&(Kind::Entry, 2)));
    assert_eq!(selected(&h), Some(Row { parent: Parent::Node(Kind::Entry, 0), pos: 1 }));
    dialog_click(&mut h, "Expand All");
    h.run();
    h.get_by_label("[OWNER] - A traveller.").click();
    h.run();
    dialog_click(&mut h, "Collapse All");
    h.run();
    h.run();
    assert_eq!(selected(&h), hello);
}

/// Sacha's report: deleting a line numbered the lines after it anew, and
/// the editor's bookmarks and folded lines, kept by number, then named
/// other lines. They follow their lines: a bookmark on a line deleted
/// goes; undo brings it back, in its place, and redo takes it again.
#[test]
fn bookmarks_and_folded_lines_follow_their_lines_across_a_delete() {
    use mg_module::dialog::Kind;
    let (e, r) = (Kind::Entry, Kind::Reply);
    let (mut h, key) = dialog_from_tree("ui-dialog-bookmarks-delete", &branching_dialog());
    let marks = |h: &Harness<'_, Moonglow>| h.state().dialog_views[&key].bookmarks.clone();
    let folds = |h: &Harness<'_, Moonglow>| h.state().dialog_views[&key].collapsed.clone();
    // Go away (entry 2), Farewell (reply 1) and Bye (reply 2) bookmarked;
    // Go away folded (its link to Who hidden).
    for label in ["[OWNER] - Go away.", "Farewell. [END DIALOGUE]", "Bye. [END DIALOGUE]"] {
        h.get_by_label(label).click();
        h.run();
        h.get_by_label("Bookmark").click();
        h.run();
    }
    assert_eq!(marks(&h), [(e, 2), (r, 1), (r, 2)]);
    h.get_by_label("[OWNER] - Go away.").click();
    h.run();
    h.key_press(egui::Key::ArrowLeft);
    h.run();
    h.run();
    assert_eq!(folds(&h), [(e, 2)].into());
    assert_eq!(h.get_all_by_label("Who are you?").count(), 1, "the link hidden");
    // The traveller deleted, Farewell with it: Go away is entry 1 now,
    // Bye reply 1.
    delete_line(&mut h, key, "[OWNER] - A traveller.", 0, DeleteBy::Key);
    h.run();
    assert_eq!(marks(&h), [(e, 1), (r, 1)]);
    assert_eq!(folds(&h), [(e, 1)].into());
    // (Who has nothing under it now: the conversation ends there.)
    h.get_by_label("Who are you? [END DIALOGUE]");
    assert!(h.query_by_label("Who are you?").is_none(), "the link still hidden");
    // (Its bookmarks in the Outliner, M4's U15: their rows follow them;
    // its window too narrow for the pane, folded to its strip: unfolded.)
    settle(&mut h);
    crate::conversation_outliner::unfold_window_outliner(&mut h);
    let rows = |h: &Harness<'_, Moonglow>| {
        let rows = crate::conversation_outliner::outliner_rows(h);
        rows.into_iter().map(|(name, _)| name).collect::<Vec<_>>()
    };
    assert_eq!(rows(&h), ["Entry 1: Go away.", "Reply 1: Bye."]);
    assert!(h.query_by_label_contains("Farewell").is_none());
    // Undone: as they were, in their order; redone: as after the delete.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    h.run();
    assert_eq!(dialog_lines(&mut h, key), BRANCHING);
    assert_eq!(marks(&h), [(e, 2), (r, 1), (r, 2)]);
    assert_eq!(folds(&h), [(e, 2)].into());
    settle(&mut h);
    assert_eq!(rows(&h), ["Entry 2: Go away.", "Reply 1: Farewell.", "Reply 2: Bye."]);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Y);
    h.run();
    h.run();
    assert_eq!(marks(&h), [(e, 1), (r, 1)]);
    assert_eq!(folds(&h), [(e, 1)].into());
}

/// A letter typed to go to a line (the conversation tree's) or a row (the
/// module tree's, while it has the keys) moved the camera of the area view
/// the pointer was in last too: W, A, S, D, Z, C and the keypad's digits
/// are its keys wherever the pointer is. A tree that takes a letter has
/// it alone; W moves the camera again once the area's view has the keys.
#[test]
fn a_letter_typed_in_a_tree_leaves_the_area_camera() {
    use mg_module::dialog::{Kind, Parent};
    use mg_ui::dialog_view::Row;
    let key = ResKey::parse("talk", ResType::DLG).unwrap();
    let prepare = |m: &mut Module, _: &mg_rules::GameData, _: ResRef| {
        m.set_gff(key, &branching_dialog()).unwrap();
    };
    let Some((mut h, area)) = area_harness_with("tree-letters", "ttr01", None, 4, None, &prepare)
    else {
        return;
    };
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    let target = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].orbit.unwrap().target;
    // W held a few frames, as typed: its key, then its letter.
    let hold = |h: &mut Harness<'_, Moonglow>, key: egui::Key, text: &str| {
        let event = |pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        h.event(event(true));
        h.event(egui::Event::Text(text.into()));
        h.run_steps(4);
        h.event(event(false));
        h.run_steps(1);
    };
    let centre = screen(&h, area, glam::Vec3::new(20.0, 20.0, 0.0));
    h.hover_at(centre);
    h.run_steps(2);
    let start = target(&h);
    // The conversation opened, clicked in: its tree has the keys.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Dialog(key)));
    h.run_steps(3);
    h.get_by_label("Root").click();
    h.run_steps(2);
    hold(&mut h, egui::Key::W, "w");
    let who = Some(Row { parent: Parent::Node(Kind::Entry, 0), pos: 0 });
    assert_eq!(h.state().dialog_views[&key].selected, who, "the tree's W");
    assert_eq!(target(&h), start, "not the camera's");
    // The module tree, clicked, the pointer over it: its W.
    h.get_by_label_contains("Conversations").click();
    h.run_steps(2);
    let row = h.get_by_label_contains("Conversations").rect().center();
    h.hover_at(row);
    h.run_steps(2);
    hold(&mut h, egui::Key::W, "w");
    assert_eq!(target(&h), start, "the module tree's, not the camera's");
    // The pointer over the conversation (its window over the area): the
    // tree still has the keys, and W.
    h.hover_at(centre);
    h.run_steps(2);
    hold(&mut h, egui::Key::W, "w");
    assert_eq!(target(&h), start, "the module tree's, the pointer elsewhere");
    // Back in the area's view (the conversation closed): W is the
    // camera's.
    h.state_mut().actions.push(mg_ui::Action::CloseTab(Tab::Dialog(key)));
    h.run_steps(3);
    h.hover_at(centre);
    h.run_steps(2);
    hold(&mut h, egui::Key::W, "w");
    assert!((target(&h) - start).length() > 0.1, "W moves the view");
}

/// GitHub issue 18, in the conversation editor: Ctrl+Z with a line's text
/// typed in is the text's own, not the module's Undo (the conversation's
/// earlier change stays); the field left, it is the module's again.
#[test]
fn undo_in_a_conversation_line_s_text_is_the_text_s() {
    let (mut h, key) = dialog_from_tree("ui-dialog-undo-in-text", &branching_dialog());
    // An earlier change of the conversation: Delete on a line.
    delete_line(&mut h, key, "Bye. [END DIALOGUE]", 0, DeleteBy::Key);
    let earlier = dialog_lines(&mut h, key);
    assert_eq!(earlier.len(), 6);
    h.get_by_label("[OWNER] - Go away.").click();
    h.run();
    let text = egui::accesskit::Role::MultilineTextInput;
    h.get_all_by_role(text).next().unwrap().click();
    h.run();
    h.key_press(egui::Key::End);
    h.event(egui::Event::Text(" Now".into()));
    h.run_steps(2);
    assert!(h.ctx.egui_wants_keyboard_input());
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Y);
    h.run_steps(2);
    let lines = dialog_lines(&mut h, key);
    assert_eq!(lines.len(), 6, "the delete is not undone: {lines:?}");
    // The field left: Ctrl+Z is the module's, back past the delete.
    h.get_by_label("Root").click();
    h.run_steps(2);
    assert!(!h.ctx.egui_wants_keyboard_input());
    for _ in 0..3 {
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
        h.run_steps(2);
    }
    assert_eq!(dialog_lines(&mut h, key), BRANCHING, "the module's undo, down to the delete");
}

/// The window holds still as a conversation's line is switched to its
/// Actions Taken page (Troubletcat's report after 3.1.0: the jittering
/// came back there). At 125%, at some sizes, the area view beside it, in
/// egui_dock's scroll area, never settled: its scroll bars came and went
/// every frame. At each size of a sweep and the display scales builders
/// have, the window ends its repaints and its controls stay put.
#[test]
fn a_line_s_actions_taken_page_holds_still() {
    use mg_module::dialog::{Parent, add_node, new_dialog};
    let dir = mg_testkit::scratch_dir("ui-dialog-actions-still");
    let path = sample_module(&dir);
    let key = ResKey::parse("talk", ResType::DLG).unwrap();
    let mut g = new_dialog();
    add_node(&mut g, Parent::Root, "Hello there, traveller. What brings you to these parts?");
    let mut m = Module::open(&path).unwrap();
    m.set_gff(key, &g).unwrap();
    m.save().unwrap();
    let mut moving = Vec::new();
    for scale in [1.0, 1.25, 1.5] {
        let mut app = app_with(Vec::new());
        app.open_module(&path);
        app.actions.push(mg_ui::Action::OpenTab(Tab::Dialog(key)));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1200.0, 900.0))
            .with_pixels_per_point(scale)
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run_steps(6);
        h.get_by_label_contains("Hello there, traveller").click();
        h.run_steps(3);
        for (w, ht) in [
            (600.0, 500.0),
            (600.0, 950.0),
            (729.3, 613.1),
            (858.6, 726.2),
            (1031.0, 839.3),
            (1246.5, 950.0),
            (1300.0, 500.0),
        ] {
            let size = egui::vec2(w, ht);
            h.set_size(size);
            h.run_steps(10);
            // Switched to the line from Root: it settles (its repaints
            // end) and stays where it settled. (Its sections on one
            // scroll since M4's U14: no page to switch to.)
            h.get_by_label("Root").click();
            h.run_steps(3);
            h.get_by_label_contains("Hello there, traveller").click();
            let settled = (0..3).any(|_| h.try_run().is_ok());
            let mut at = Vec::new();
            for _ in 0..6 {
                h.run_steps(1);
                let rects: Vec<egui::Rect> =
                    (h.get_all_by_role(egui::accesskit::Role::Button)).map(|n| n.rect()).collect();
                at.push(rects);
            }
            if !settled || at.windows(2).any(|p| p[0] != p[1]) {
                moving.push(format!("x{scale} at {size:?}: settled {settled}"));
            }
        }
    }
    assert!(moving.is_empty(), "{} sizes moved:\n{}", moving.len(), moving.join("\n"));
}

/// Select Token and Conversation Test resize from a corner that stays under
/// the pointer, their top left where it was (the owner's ask after GitHub
/// issue 40's Import Resources: held by their middle, they moved half of
/// each resize away from it).
#[test]
fn select_token_and_conversation_test_resize_from_the_corner_dragged() {
    let dir = mg_testkit::scratch_dir("ui-dialog-resize");
    let path = sample_module(&dir);
    let key = ResKey::parse("mg_talk", ResType::DLG).unwrap();
    let mut g = mg_module::dialog::new_dialog();
    mg_module::dialog::add_node(&mut g, mg_module::dialog::Parent::Root, "Hello there");
    let mut m = Module::open(&path).unwrap();
    m.set(key, g.to_bytes().unwrap());
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.settings.dialog_hide_names = true;
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Dialog(key)));
    let mut h = harness(app, 1100.0, 800.0);
    settle(&mut h);
    let is_window =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::Window;
    let window = |h: &Harness<'_, Moonglow>, title: &str| {
        h.get_all_by_label(title).find(is_window).expect("the window").rect()
    };
    // Its bottom right corner dragged down and right by `by`.
    let drag = |h: &mut Harness<'_, Moonglow>, title: &str, by: egui::Vec2| {
        let was = window(h, title);
        let corner = was.right_bottom() - egui::vec2(3.0, 3.0);
        h.hover_at(corner);
        h.run_steps(2);
        press(h, corner, true, egui::Modifiers::NONE);
        for k in 1..=6 {
            h.hover_at(corner + by * k as f32 / 6.0);
            h.run_steps(1);
        }
        press(h, corner + by, false, egui::Modifiers::NONE);
        settle(h);
        let now = window(h, title);
        assert!(now.height() > was.height() + by.y - 10.0, "{title} resized: {now:?} from {was:?}");
        assert!((now.left_top() - was.left_top()).length() < 2.0, "{title}'s top left stays");
        let pointer = corner + by;
        assert!((now.right_bottom() - pointer).length() < 12.0, "{title}'s corner at the pointer");
    };
    h.get_by_label("Hello there").click();
    settle(&mut h);
    h.get_by_label("Token…").click();
    settle(&mut h);
    drag(&mut h, "Select Token", egui::vec2(60.0, 120.0));
    let picker = window(&h, "Select Token");
    let cancel = h.get_all_by_label("Cancel").find(|n| picker.contains(n.rect().center()));
    cancel.expect("Select Token's Cancel").click();
    settle(&mut h);
    assert!(h.query_by_label("Select Token").is_none());
    dialog_click(&mut h, "Test");
    settle(&mut h);
    let title = format!("Conversation Test: {key}");
    drag(&mut h, &title, egui::vec2(80.0, 100.0));
    // (A picture to look at, where there is a GPU.)
    if let Some(dir) = shot_dir("ui-dialog-resize")
        && adapter()
    {
        mg_testkit::gpu::hold();
        let img = h.render().expect("render");
        img.save(dir.join("conversation-test.png")).unwrap();
    }
}

/// A conversation of two NPC lines, "Hello there." (its condition the
/// builder's `ttc_c_skillcheck` with CHECK = 12, DC = 1, FEEDBACK = 1,
/// SHOW_DC = 1) and "Go away." (no script, DC = 20 and MINE = 7), open
/// in the editor, its parameter sets kept in a scratch folder; and
/// another conversation, `farewell`, of one NPC line, "Farewell.", with
/// no script.
fn parameter_sets_harness(name: &str) -> (Harness<'static, Moonglow>, ResKey, std::path::PathBuf) {
    use mg_module::dialog::{Parent, add_node, new_dialog, params_value};
    let dir = mg_testkit::scratch_dir(name);
    let path = sample_module(&dir);
    let key = ResKey::parse("talk", ResType::DLG).unwrap();
    let mut g = new_dialog();
    add_node(&mut g, Parent::Root, "Hello there.");
    add_node(&mut g, Parent::Root, "Go away.");
    {
        let links = g.root.list_mut("StartingList").unwrap();
        links[0]
            .set("Active", mg_gff::Value::resref(ResRef::from_str("ttc_c_skillcheck").unwrap()));
        links[0].set(
            "ConditionParams",
            params_value(&pairs(&[
                ("CHECK", "12"),
                ("DC", "1"),
                ("FEEDBACK", "1"),
                ("SHOW_DC", "1"),
            ])),
        );
        links[1].set("ConditionParams", params_value(&pairs(&[("DC", "20"), ("MINE", "7")])));
    }
    let mut other = new_dialog();
    add_node(&mut other, Parent::Root, "Farewell.");
    let mut m = Module::open(&path).unwrap();
    m.set_gff(key, &g).unwrap();
    m.set_gff(ResKey::parse("farewell", ResType::DLG).unwrap(), &other).unwrap();
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    let sets = dir.join("parameter-sets");
    app.param_set_dir = Some(sets.clone());
    app.actions.push(mg_ui::Action::OpenTab(Tab::Dialog(key)));
    let mut h = harness(app, 1300.0, 900.0);
    settle(&mut h);
    (h, key, sets)
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect()
}

/// A starting link's condition: its script and parameters.
fn condition(
    h: &mut Harness<'_, Moonglow>,
    key: &ResKey,
    i: usize,
) -> (String, Vec<(String, String)>) {
    let g = h.state_mut().ws.as_mut().unwrap().doc(key).unwrap().clone();
    let link = &g.root.list("StartingList").unwrap()[i];
    let script = link.resref("Active").unwrap_or(ResRef::EMPTY).to_string();
    (script, mg_module::dialog::params_in(link, "ConditionParams", mg_core::Codepage::WINDOWS_1252))
}

/// A line's action: its script and parameters.
fn action(h: &mut Harness<'_, Moonglow>, key: &ResKey, i: u32) -> (String, Vec<(String, String)>) {
    use mg_module::dialog::{Kind, node};
    let g = h.state_mut().ws.as_mut().unwrap().doc(key).unwrap().clone();
    let line = node(&g, Kind::Entry, i).unwrap();
    let script = line.resref("Script").unwrap_or(ResRef::EMPTY).to_string();
    (script, mg_module::dialog::params_in(line, "ActionParams", mg_core::Codepage::WINDOWS_1252))
}

/// The text fields' values, as shown.
fn shown_fields(h: &Harness<'_, Moonglow>) -> Vec<String> {
    h.get_all_by_role(egui::accesskit::Role::TextInput)
        .filter(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
        .filter_map(|n| n.accesskit_node().value())
        .collect()
}

/// The builder's request: a line's script and parameters saved as a
/// set (Save Set…, its name taking Enter), and added to another line's
/// condition: the script put in its Script field, the parameters merged
/// by name (one of the same name takes the set's value, the rest after),
/// one Undo putting both back; and a value being typed when the set is
/// added is kept, not undone by it.
#[test]
fn parameter_sets_are_saved_and_added_to_another_line() {
    let (mut h, key, sets) = parameter_sets_harness("ui-dialog-param-sets");
    h.get_by_label_contains("Hello there.").click();
    settle(&mut h);
    // Nothing saved yet: the menu says so.
    let when = "Text Appears When…";
    in_section(&h, when, "Add Set").click();
    settle(&mut h);
    assert!(h.query_by_label("No parameter sets saved yet").is_some());
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    set_commands(&mut h, when);
    h.get_by_label("Save Set…").click();
    settle(&mut h);
    let before = h.state_mut().ws.as_mut().unwrap().doc(&key).unwrap().clone();
    // (The name's field, beside its label.)
    let y = h.get_by_label("Set name").rect().center().y;
    h.get_all_by_role(egui::accesskit::Role::TextInput)
        .find(|n| (n.rect().center().y - y).abs() < 8.0)
        .expect("the set's name's field")
        .type_text("Skill check");
    h.run();
    assert!(h.query_by_label("A set of that name is replaced.").is_none(), "none kept yet");
    // (A set of the name kept: said, as the variable sets' row says it.
    // The last pass's item 16.)
    mg_ui::param_sets::save(&sets, "Skill check", &Default::default()).unwrap();
    h.run();
    assert!(h.query_by_label("A set of that name is replaced.").is_some());
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    let saved = mg_ui::param_sets::load(&sets, "Skill check").unwrap();
    assert_eq!(saved.script, Some(ResRef::from_str("ttc_c_skillcheck").unwrap()));
    assert_eq!(
        saved.parameters,
        pairs(&[("CHECK", "12"), ("DC", "1"), ("FEEDBACK", "1"), ("SHOW_DC", "1")])
    );
    assert!(h.query_by_label("Set name").is_none(), "the name's row closed");
    let after = h.state_mut().ws.as_mut().unwrap().doc(&key).unwrap().clone();
    assert_eq!(before, after, "the conversation is as it was (Enter was the name's)");
    // Added to "Go away."'s condition.
    h.get_by_label_contains("Go away.").click();
    settle(&mut h);
    in_section(&h, when, "Add Set").click();
    settle(&mut h);
    h.get_by_label("Skill check").hover();
    settle(&mut h);
    assert!(
        h.query_by_label("Script: ttc_c_skillcheck\nCHECK = 12\nDC = 1\nFEEDBACK = 1\nSHOW_DC = 1")
            .is_some(),
        "what the set holds is its tip"
    );
    h.get_by_label("Skill check").click();
    settle(&mut h);
    let expect =
        pairs(&[("DC", "1"), ("MINE", "7"), ("CHECK", "12"), ("FEEDBACK", "1"), ("SHOW_DC", "1")]);
    assert_eq!(condition(&mut h, &key, 1), ("ttc_c_skillcheck".into(), expect.clone()));
    let shown = shown_fields(&h);
    assert!(shown.iter().any(|v| v == "ttc_c_skillcheck"), "the Script field: {shown:?}");
    assert!(shown.iter().any(|v| v == "SHOW_DC"), "{shown:?}");
    // One Undo puts both back; Redo both again.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(condition(&mut h, &key, 1), (String::new(), pairs(&[("DC", "20"), ("MINE", "7")])));
    assert!(!shown_fields(&h).iter().any(|v| v == "ttc_c_skillcheck"), "shown back");
    h.state_mut().actions.push(mg_ui::Action::Redo);
    settle(&mut h);
    assert_eq!(condition(&mut h, &key, 1).1, expect);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    // A value typed (MINE's 7 made 75), and the set added: the value
    // stays, and the set's step takes back only what the set did.
    let mine = h
        .get_all_by_role(egui::accesskit::Role::TextInput)
        .filter(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
        .find(|n| n.accesskit_node().value().as_deref() == Some("7"))
        .unwrap()
        .rect();
    for typing in [false, true] {
        let field = h
            .get_all_by_role(egui::accesskit::Role::TextInput)
            .filter(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
            .find(|n| n.rect() == mine);
        match typing {
            false => field.unwrap().click(),
            true => field.unwrap().type_text("5"),
        }
        h.run();
        if !typing {
            h.key_press(egui::Key::End);
        }
    }
    assert!(h.ctx.text_edit_focused(), "the value is being typed");
    assert!(shown_fields(&h).iter().any(|v| v == "75"));
    in_section(&h, when, "Add Set").click();
    settle(&mut h);
    h.get_by_label("Skill check").click();
    settle(&mut h);
    let mut typed = expect.clone();
    typed[1].1 = "75".into();
    assert_eq!(condition(&mut h, &key, 1), ("ttc_c_skillcheck".into(), typed));
    for _ in 0..3 {
        h.run();
    }
    assert_eq!(condition(&mut h, &key, 1).1[1].1, "75", "not put back by the field's buffer");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(condition(&mut h, &key, 1), (String::new(), pairs(&[("DC", "20"), ("MINE", "75")])));
    // The other line kept its own.
    assert_eq!(condition(&mut h, &key, 0).1.len(), 4);
}

/// Actions Taken has them too: a line's action saved to a file of one's
/// choosing (named for its script), and files added (several at once, a
/// later one's parameter of a name taking its value; one with no script
/// leaving the Script field as it is, one that isn't a set said so in
/// the log); with nothing to save, Save Set… and Save to File… can't be
/// pressed.
#[test]
fn parameter_sets_are_kept_in_files_of_ones_choosing() {
    use mg_ui::param_sets::{self, ParamSet};
    let (mut h, key, _) = parameter_sets_harness("ui-dialog-param-files");
    h.get_by_label_contains("Hello there.").click();
    settle(&mut h);
    let taken = "Actions Taken";
    // Nothing yet: nothing to save.
    set_commands(&mut h, taken);
    assert!(h.get_by_label("Save Set…").accesskit_node().is_disabled());
    assert!(h.get_by_label("Save to File…").accesskit_node().is_disabled());
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    let scratch = mg_testkit::scratch_dir("ui-dialog-param-files-elsewhere");
    let gold = scratch.join("gold.params.json");
    let gold_set = ParamSet {
        script: Some(ResRef::from_str("ttc_a_givegold").unwrap()),
        parameters: pairs(&[("GOLD", "50"), ("SAY", "Thank you")]),
    };
    param_sets::save_file(&gold, &gold_set).unwrap();
    let more = scratch.join("more.params.json");
    std::fs::write(
        &more,
        "{ \"parameters\": [ { \"name\": \"GOLD\", \"value\": 75 }, \
         { \"name\": \"XP\", \"value\": \"10\" } ] }",
    )
    .unwrap();
    let broken = scratch.join("broken.params.json");
    std::fs::write(&broken, "{ \"parameters\": [ { \"name\": \"X\" } ] }").unwrap();
    h.state_mut().dialogs = Box::new(NoDialogs {
        open_many: vec![vec![gold.clone(), broken, more]],
        ..Default::default()
    });
    in_section(&h, taken, "Add Set").click();
    settle(&mut h);
    h.get_by_label("Add from File…").click();
    settle(&mut h);
    assert_eq!(
        action(&mut h, &key, 0),
        ("ttc_a_givegold".into(), pairs(&[("GOLD", "75"), ("SAY", "Thank you"), ("XP", "10")]))
    );
    let log: Vec<String> = h.state().log.entries.iter().map(|(_, m)| m.clone()).collect();
    assert!(
        log.iter().any(|l| l.contains("broken.params.json") && l.contains("X has no value")),
        "{log:?}"
    );
    // One Undo takes the files' sets back together.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(action(&mut h, &key, 0), (String::new(), Vec::new()));
    h.state_mut().actions.push(mg_ui::Action::Redo);
    settle(&mut h);
    // Saved to a file where the dialog says (the dialog's name given its
    // ending).
    let out = scratch.join("given");
    h.state_mut().dialogs = Box::new(NoDialogs { save: vec![out], ..Default::default() });
    set_commands(&mut h, taken);
    h.get_by_label("Save to File…").click();
    settle(&mut h);
    let back = param_sets::load_file(&scratch.join("given.params.json")).unwrap();
    assert_eq!(back.script, Some(ResRef::from_str("ttc_a_givegold").unwrap()));
    assert_eq!(back.parameters.len(), 3);
    // The condition's are its own.
    assert!(!condition(&mut h, &key, 0).1.iter().any(|(n, _)| n == "GOLD"));
}

/// The menu of the parameter sets' commands of the section `heading`
/// (Save Set…, Copy Set, Paste Set, Save to File…: the board's `…`),
/// opened.
fn set_commands(h: &mut Harness<'_, Moonglow>, heading: &str) {
    // (Scrolled into sight first: Data's sections are on one scroll.)
    in_section(h, heading, mg_ui::dialog_view::SET_COMMANDS).scroll_to_me();
    settle(h);
    in_section(h, heading, mg_ui::dialog_view::SET_COMMANDS).click();
    settle(h);
}

/// What was copied to the clipboard in the frame just run.
fn copied(h: &Harness<'_, Moonglow>) -> Option<String> {
    h.output().platform_output.commands.iter().find_map(|c| match c {
        egui::OutputCommand::CopyText(t) => Some(t.clone()),
        _ => None,
    })
}

/// Paste Set pressed, which asks for the clipboard, and the clipboard's
/// `text` given as the backend gives it: as the next frame's Paste.
fn paste_set(h: &mut Harness<'_, Moonglow>, heading: &str, text: &str) {
    set_commands(h, heading);
    h.get_by_label("Paste Set").click();
    h.step();
    let asked = (h.output().viewport_output.get(&egui::ViewportId::ROOT))
        .is_some_and(|v| v.commands.contains(&egui::ViewportCommand::RequestPaste));
    assert!(asked, "Paste Set asks for the clipboard");
    h.event(egui::Event::Paste(text.into()));
    h.step();
    settle(h);
}

/// The builder's request: a line's script and parameters copied (Copy
/// Set, as a set file's text) and pasted on another line (Paste Set),
/// added as Add Set adds a saved set: the parameters merged by name, the
/// script put in the Script field, one Undo taking both back; pasted in
/// another conversation too; never the conversation's own Paste of lines
/// with the pointer over the editor; text that isn't a set logged and
/// nothing changed; a paste that never comes not waited for past a
/// click; and with nothing to copy, Copy Set can't be pressed.
#[test]
fn parameter_sets_are_copied_and_pasted_without_saving_one() {
    use mg_ui::param_sets::{self, ParamSet};
    let (mut h, key, sets) = parameter_sets_harness("ui-dialog-param-copy");
    h.get_by_label_contains("Hello there.").click();
    settle(&mut h);
    let when = "Text Appears When…";
    set_commands(&mut h, when);
    h.get_by_label("Copy Set").click();
    h.step();
    let text = copied(&h).expect("the set copied");
    let skill = pairs(&[("CHECK", "12"), ("DC", "1"), ("FEEDBACK", "1"), ("SHOW_DC", "1")]);
    assert_eq!(
        param_sets::from_text(&text).unwrap(),
        ParamSet {
            script: Some(ResRef::from_str("ttc_c_skillcheck").unwrap()),
            parameters: skill.clone(),
        }
    );
    assert_eq!(text, param_sets::to_text(&param_sets::from_text(&text).unwrap()), "a set's text");
    settle(&mut h);
    assert!(param_sets::list(Some(&sets)).is_empty(), "no set saved");
    // The line copied too (the editor's Copy): Paste Set's paste is the
    // set's, not the lines'.
    dialog_click(&mut h, "Copy");
    settle(&mut h);
    assert!(h.state().dialog_clip.is_some());
    let lines = |h: &mut Harness<'_, Moonglow>| {
        let g = h.state_mut().ws.as_mut().unwrap().doc(&key).unwrap().clone();
        (g.root.list("StartingList").unwrap().len(), g.root.list("EntryList").unwrap().len())
    };
    let before = lines(&mut h);
    // Pasted on "Go away."'s condition.
    h.get_by_label_contains("Go away.").click();
    settle(&mut h);
    paste_set(&mut h, when, &text);
    let expect =
        pairs(&[("DC", "1"), ("MINE", "7"), ("CHECK", "12"), ("FEEDBACK", "1"), ("SHOW_DC", "1")]);
    assert_eq!(condition(&mut h, &key, 1), ("ttc_c_skillcheck".into(), expect));
    assert_eq!(lines(&mut h), before, "no lines pasted");
    assert!(shown_fields(&h).iter().any(|v| v == "ttc_c_skillcheck"), "the Script field");
    let step = h.state().ws.as_ref().unwrap().can_undo().map(str::to_string);
    assert_eq!(step.as_deref(), Some("Paste parameter set"));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    let was = (String::new(), pairs(&[("DC", "20"), ("MINE", "7")]));
    assert_eq!(condition(&mut h, &key, 1), was);
    // Text that isn't a set (what Moonglow puts there for copied lines):
    // said so, nothing changed.
    paste_set(&mut h, when, "Moonglow Toolset: conversation lines");
    assert_eq!(condition(&mut h, &key, 1), was);
    assert_eq!(lines(&mut h), before, "no lines pasted");
    let log: Vec<String> = h.state().log.entries.iter().map(|(_, m)| m.clone()).collect();
    assert!(
        log.iter().any(|l| l.contains("Paste Set") && l.contains("doesn't hold a parameter set")),
        "{log:?}"
    );
    // A paste that doesn't come (nothing on the clipboard) isn't waited
    // for past a click: a later paste isn't Paste Set's.
    h.state_mut().dialog_clip = None;
    set_commands(&mut h, when);
    h.get_by_label("Paste Set").click();
    h.step();
    h.get_by_label_contains("Go away.").click();
    h.step();
    h.event(egui::Event::Paste(text.clone()));
    settle(&mut h);
    assert_eq!(condition(&mut h, &key, 1), was, "not Paste Set's");
    // In another conversation, on a line's Actions Taken, with nothing
    // there to copy yet.
    let other = ResKey::parse("farewell", ResType::DLG).unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Dialog(other)));
    settle(&mut h);
    h.get_by_label_contains("Farewell.").click();
    settle(&mut h);
    let taken = "Actions Taken";
    set_commands(&mut h, taken);
    assert!(h.get_by_label("Copy Set").accesskit_node().is_disabled(), "nothing to copy");
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    paste_set(&mut h, taken, &text);
    assert_eq!(action(&mut h, &other, 0), ("ttc_c_skillcheck".into(), skill));
    set_commands(&mut h, taken);
    assert!(!h.get_by_label("Copy Set").accesskit_node().is_disabled());
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(action(&mut h, &other, 0), (String::new(), Vec::new()));
}

/// Add Set's menu manages the saved parameter sets as the Variables
/// window's does its own (the same window, under its own title): one that
/// isn't a set marked and not to be chosen, renamed, deleted and put
/// back, the folder opened (made where it isn't), and Escape closing the
/// window alone, the line still selected.
#[test]
fn parameter_sets_are_managed() {
    use mg_ui::param_sets::{self, ParamSet};
    let (mut h, key, sets) = parameter_sets_harness("ui-dialog-param-manage");
    let set = |p: &[(&str, &str)]| ParamSet { script: None, parameters: pairs(p) };
    param_sets::save(&sets, "Gold", &set(&[("GOLD", "50")])).unwrap();
    param_sets::save(&sets, "Check", &set(&[("DC", "15")])).unwrap();
    std::fs::write(sets.join("Broken.params.json"), "{ \"parameters\": [").unwrap();
    h.get_by_label_contains("Go away.").click();
    settle(&mut h);
    let when = "Text Appears When…";
    in_section(&h, when, "Add Set").click();
    settle(&mut h);
    for label in ["Check", "Gold", "Add from File…", "Manage Sets…", "Open Sets Folder"] {
        assert!(h.query_by_label(label).is_some(), "{label}");
    }
    assert!(h.get_by_label("Broken (not a set)").accesskit_node().is_disabled());
    h.get_by_label("Manage Sets…").click();
    settle(&mut h);
    assert!(h.query_by_label("Parameter Sets").is_some(), "the window");
    assert!(h.query_by_label_contains(&sets.display().to_string()).is_some(), "the folder");
    // (A set's own button, in its row: the editor's toolbar has a Delete.)
    let beside = |h: &mut Harness<'_, Moonglow>, name: &str, button: &str| {
        let y = h.get_by_label(name).rect().center().y;
        {
            let mut all = h.get_all_by_label(button);
            all.find(|n| (n.rect().center().y - y).abs() < 4.0).expect(button).click();
        }
        settle(h);
    };
    // Broken deleted (it is a file all the same), and forgotten.
    beside(&mut h, "Broken (not a set)", "Delete");
    assert_eq!(param_sets::list(Some(&sets)), ["Check", "Gold"]);
    h.get_by_label("Dismiss").click();
    settle(&mut h);
    // Gold renamed: not over Check's name, then to Treasure.
    beside(&mut h, "Gold", "Rename…");
    let renaming = |h: &mut Harness<'_, Moonglow>, to: &str| {
        let view = h.state_mut().dialog_views.get_mut(&key).unwrap();
        let w = view.param_sets.as_mut().unwrap();
        assert_eq!(w.renaming.as_ref().map(|(n, _)| n.as_str()), Some("Gold"));
        w.renaming = Some(("Gold".into(), to.into()));
    };
    renaming(&mut h, "check");
    settle(&mut h);
    assert!(h.query_by_label("Another set has that name").is_some());
    assert!(h.get_by_label("Rename").accesskit_node().is_disabled());
    renaming(&mut h, "Treasure");
    settle(&mut h);
    h.get_by_label("Rename").click();
    settle(&mut h);
    assert_eq!(param_sets::list(Some(&sets)), ["Check", "Treasure"]);
    // Deleted and put back.
    beside(&mut h, "Check", "Delete");
    assert_eq!(param_sets::list(Some(&sets)), ["Treasure"]);
    h.get_by_label("Undo Delete").click();
    settle(&mut h);
    assert_eq!(param_sets::load(&sets, "Check").unwrap().parameters, pairs(&[("DC", "15")]));
    // Escape closes the window alone: the editor and its line stay.
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    assert!(h.query_by_label("Parameter Sets").is_none(), "closed");
    let view = &h.state().dialog_views[&key];
    assert!(view.param_sets.is_none() && view.selected.is_some(), "the line still selected");
    assert!(h.query_all_by_label("Add Set").next().is_some());
    // Open Sets Folder makes the folder where it isn't.
    let fresh = sets.with_file_name("fresh");
    h.state_mut().param_set_dir = Some(fresh.clone());
    in_section(&h, when, "Add Set").click();
    settle(&mut h);
    assert!(h.query_by_label("No parameter sets saved yet").is_some());
    h.get_by_label("Open Sets Folder").click();
    settle(&mut h);
    assert!(fresh.is_dir());
    // With no data folder, sets can't be kept: Save Set… can't be pressed
    // and the menu says why.
    h.state_mut().param_set_dir = None;
    settle(&mut h);
    set_commands(&mut h, when);
    assert!(h.get_by_label("Save Set…").accesskit_node().is_disabled());
    assert!(!h.get_by_label("Save to File…").accesskit_node().is_disabled());
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    in_section(&h, when, "Add Set").click();
    settle(&mut h);
    assert!(h.query_by_label("Moonglow has no data folder to keep sets in").is_some());
}

/// Next Bookmark (Ctrl+F2) and Previous Bookmark (Ctrl+Shift+F2) go from
/// bookmark to bookmark in their order (the Outliner's), from the line
/// chosen where it is one, else from the first or the last; round from
/// either end (the script's and the 2DA editor's keys too).
#[test]
fn next_and_previous_bookmark_go_round_the_conversation() {
    let (mut h, key) = dialog_from_tree("ui-dialog-bookmark-steps", &branching_dialog());
    let selected = |h: &Harness<'_, Moonglow>| h.state().dialog_views[&key].selected;
    let lines = ["[OWNER] - Go away.", "Farewell. [END DIALOGUE]", "Bye. [END DIALOGUE]"];
    let mut at = Vec::new();
    for label in lines {
        h.get_by_label(label).click();
        h.run();
        h.get_by_label("Bookmark").click();
        h.run();
        at.push(selected(&h));
    }
    h.get_by_label("[OWNER] - Hello there.").click();
    h.run();
    let step = |h: &mut Harness<'_, Moonglow>, shift: bool| {
        let shift = if shift { egui::Modifiers::SHIFT } else { egui::Modifiers::NONE };
        h.key_press_modifiers(egui::Modifiers::COMMAND | shift, egui::Key::F2);
        h.run();
        h.run();
        let now = selected(h);
        at.iter().position(|s| *s == now)
    };
    let went: Vec<Option<usize>> =
        [false, false, false, false, true].into_iter().map(|s| step(&mut h, s)).collect();
    assert_eq!(went, [Some(0), Some(1), Some(2), Some(0), Some(2)], "next, round, previous");
    h.get_by_label("[OWNER] - Hello there.").click();
    h.run();
    assert_eq!(step(&mut h, true), Some(2), "Previous from a line not bookmarked: the last");
}

/// A frame of the window drawn by hand, as kittest's steps wrap it
/// (`egui_kittest`'s `AppKind::run_ui`: the same ids), with `events`: for
/// a frame without AccessKit, which kittest's own steps refuse.
fn frame_without_accesskit(
    h: &mut Harness<'_, Moonglow>,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    let ctx = h.ctx.clone();
    let size = ctx.content_rect().size();
    let time = ctx.input(|i| i.time) + 1.0 / 60.0;
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
        time: Some(time),
        events,
        ..Default::default()
    };
    let app = h.state_mut();
    let out = ctx.run_ui(input, |ui| {
        ui.scope_builder(egui::UiBuilder::new(), |ui| {
            egui::Frame::central_panel(ui.style())
                .outer_margin(8.0)
                .inner_margin(0.0)
                .show(ui, |ui| app.ui(ui));
        });
    });
    assert!(out.platform_output.accesskit_update.is_none(), "drawn without AccessKit");
    // (Nothing draws them: the window is not rendered.)
    let mut out = out;
    out.textures_delta.clear();
    out
}

/// Frames drawn by hand without AccessKit until the window comes to rest
/// (no frame asked for at once, nothing under way), within ten seconds;
/// the last frame's output.
fn rest_without_accesskit(
    h: &mut Harness<'_, Moonglow>,
    mut events: Vec<egui::Event>,
) -> egui::FullOutput {
    let started = std::time::Instant::now();
    let mut n = 0;
    loop {
        let out = frame_without_accesskit(h, std::mem::take(&mut events));
        n += 1;
        let again = (out.viewport_output.get(&egui::ViewportId::ROOT))
            .is_some_and(|v| v.repaint_delay == std::time::Duration::ZERO);
        if n >= 3 && !again && h.state().under_way().is_none() {
            return out;
        }
        assert!(started.elapsed().as_secs() < 10, "the window never came to rest");
    }
}

/// The words of each line painted in `out`, where, and the clip they
/// were painted in.
fn lines_painted(out: &egui::FullOutput) -> Vec<(String, egui::Rect, egui::Rect)> {
    (out.shapes.iter())
        .filter_map(|c| match &c.shape {
            egui::Shape::Text(t) if t.galley.text().contains("Line ") => {
                let rect = egui::Rect::from_min_size(t.pos, t.galley.size());
                Some((t.galley.text().to_string(), rect, c.clip_rect))
            }
            _ => None,
        })
        .collect()
}

/// The conversation tree as drawn without a screen reader (the rows out
/// of sight passed over by their height, not drawn: AccessKit off, as a
/// builder without one has it; every app test runs with it on otherwise):
/// in a conversation of 2,000 lines, a line far down chosen (Go To's
/// reveal) is scrolled into the tree and drawn there, a few rows alone
/// drawn; a click on a row in sight chooses that row; a line far up
/// chosen again is revealed as well (review 5.16's ED3).
#[test]
fn the_tree_without_a_screen_reader_reveals_and_chooses_its_rows() {
    use mg_module::dialog::{Parent, add_node, new_dialog};
    use mg_ui::dialog_view::Row;
    let mut g = new_dialog();
    for i in 0..2_000 {
        add_node(&mut g, Parent::Root, &format!("Line {i:04}."));
    }
    let (mut h, keys) = crate::conversation_outliner::window_with(
        Mode::Tabs,
        "ui-dialog-culled",
        &["talk"],
        &g,
        egui::vec2(1600.0, 900.0),
        Vec::new(),
    );
    let key = keys[0];
    let tab = Tab::Dialog(key);
    let tree = (h.state().dock.iter_leaves())
        .find(|(_, l)| l.tabs.contains(&tab))
        .expect("the conversation's group")
        .1
        .rect;
    h.ctx.disable_accesskit();
    let reveal = |h: &mut Harness<'_, Moonglow>, pos: usize| {
        let view = h.state_mut().dialog_views.get_mut(&key).unwrap();
        view.selected = Some(Row { parent: Parent::Root, pos });
        view.reveal = true;
        let out = rest_without_accesskit(h, Vec::new());
        // (The tree's own: the Node panel beside it says the chosen line.)
        let painted: Vec<(String, egui::Rect, egui::Rect)> = (lines_painted(&out).into_iter())
            .filter(|(_, r, _)| tree.x_range().contains(r.center().x))
            .collect();
        let words = format!("Line {pos:04}.");
        let found = (painted.iter()).find(|(t, _, _)| t.contains(&words));
        let (_, at, clip) = *found.unwrap_or_else(|| panic!("{words} drawn: {painted:?}"));
        assert!(tree.contains_rect(at), "{words} at {at:?}, in the tree {tree:?}");
        // (Within the scroll's clip too: not under the tree's header.)
        assert!(clip.contains_rect(at), "{words} at {at:?}, in the tree's clip {clip:?}");
        assert!(painted.len() < 100, "the rows in sight alone drawn: {}", painted.len());
        assert!(!h.state().dialog_views[&key].reveal, "{words} revealed");
        (painted, at)
    };
    let (painted, _) = reveal(&mut h, 1_500);
    // A click on another row in sight, above the chosen one.
    let (words, rect, _) = (painted.iter())
        .find(|(t, r, clip)| t.contains("Line 1495.") && clip.contains_rect(*r))
        .cloned()
        .expect("Line 1495 in sight");
    let at = rect.center();
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    rest_without_accesskit(
        &mut h,
        vec![egui::Event::PointerMoved(at), button(true), button(false)],
    );
    assert_eq!(
        h.state().dialog_views[&key].selected,
        Some(Row { parent: Parent::Root, pos: 1_495 }),
        "a click on {words:?} chooses it"
    );
    // Back up the tree: a line above the rows in sight revealed too.
    reveal(&mut h, 20);
    h.ctx.enable_accesskit();
}

/// The conversation tree with the keys: the context menu's key opens the
/// selected line's menu, the rows a right click gives, its first row with
/// the keyboard; Escape closes it and the arrows are the tree's again.
#[test]
fn the_context_menu_s_key_opens_the_selected_line_s_menu() {
    use crate::menu_groups::{focused_label, press_menu_key};
    use mg_module::dialog::{Kind, Parent, add_node, new_dialog};
    let dir = mg_testkit::scratch_dir("ui-dialog-menu-key");
    let path = sample_module(&dir);
    let key = ResKey::parse("talk", ResType::DLG).unwrap();
    let mut g = new_dialog();
    let hello = add_node(&mut g, Parent::Root, "Hello there.");
    add_node(&mut g, Parent::Node(Kind::Entry, hello), "Who are you?");
    add_node(&mut g, Parent::Root, "Go away.");
    let mut m = Module::open(&path).unwrap();
    m.set_gff(key, &g).unwrap();
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Dialog(key)));
    let mut h = harness(app, 1200.0, 800.0);
    settle(&mut h);
    let at = h.get_by_label("[OWNER] - Hello there.").rect().center();
    crate::menu_groups::right_click_at(&mut h, at);
    let clicked = menu_items(&h, "Delete Delete");
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    let selected = |h: &Harness<'_, Moonglow>| h.state().dialog_views[&key].selected;
    let first = mg_ui::dialog_view::Row { parent: Parent::Root, pos: 0 };
    for menu in [false, true] {
        h.get_by_label("[OWNER] - Hello there.").click();
        settle(&mut h);
        assert_eq!(selected(&h), Some(first));
        press_menu_key(&mut h, menu);
        assert_eq!(menu_items(&h, "Delete Delete"), clicked, "menu key {menu}");
        assert_eq!(focused_label(&h).as_deref(), Some(clicked[0].as_str()), "its first row");
        h.key_press(egui::Key::ArrowDown);
        settle(&mut h);
        assert_eq!(selected(&h), Some(first), "Down in the menu is the menu's");
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        assert!(h.query_all_by_label("Delete Delete").next().is_none(), "closed");
        h.key_press(egui::Key::ArrowDown);
        settle(&mut h);
        assert_ne!(selected(&h), Some(first), "the tree's keys again");
    }
}
