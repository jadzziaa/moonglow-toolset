//! The script editor's Find Text and Replace Text windows (a builder's
//! reports on 5.5.0): Enter finds on and keeps the keys in the window, a
//! search that finds nothing says so in its footer, and Ctrl+F opens it
//! from the script's tab whether or not its text has the keys.

use crate::common::*;

const TEXT: &str = "void main()\n{\n    int main_count = 1;\n    main_count = 2;\n}\n";

fn script_cursor(h: &Harness<'_, Moonglow>, key: ResKey) -> Option<(usize, usize)> {
    let state = egui::text_edit::TextEditState::load(&h.ctx, egui::Id::unique(("script", key)))?;
    let r = state.cursor.char_range()?;
    let (a, b): (usize, usize) = (r.primary.index.into(), r.secondary.index.into());
    Some((a.min(b), a.max(b)))
}

/// The sample module's `hello` with [`TEXT`], its tab open.
fn opened(name: &str) -> (Harness<'static, Moonglow>, ResKey) {
    opened_in(Mode::Floating, name)
}

fn opened_in(mode: Mode, name: &str) -> (Harness<'static, Moonglow>, ResKey) {
    let dir = mg_testkit::scratch_dir(name);
    let path = sample_module(&dir);
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    let mut m = Module::open(&path).unwrap();
    m.set(key, TEXT.as_bytes().to_vec());
    m.save().unwrap();
    let mut app = app_in(mode, Vec::new());
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Script(key)));
    let mut h = harness(app, 1200.0, 800.0);
    settle(&mut h);
    (h, key)
}

/// Opens the window with `keys` (Ctrl+F, Ctrl+R) from the script's text.
fn open_window(h: &mut Harness<'_, Moonglow>, key: ResKey, keys: egui::Key) {
    h.state_mut().script_tools.jump = Some((key, 0));
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, keys);
    settle(h);
}

fn focused(h: &Harness<'_, Moonglow>, label: &str) -> bool {
    h.get_by_label(label).is_focused()
}

/// The matches of `needle` in [`TEXT`], in order.
fn matches(needle: &str) -> Vec<(usize, usize)> {
    TEXT.match_indices(needle).map(|(at, m)| (at, at + m.len())).collect()
}

/// Enter in Find What finds the next match and leaves the keys in the
/// field, so the next Enter finds the one after (it typed a line break over
/// the match in the editor: the keys had gone there).
#[test]
fn enter_in_find_finds_on_and_keeps_the_keys() {
    let (mut h, key) = opened("ui-script-find-enter");
    open_window(&mut h, key, egui::Key::F);
    assert!(focused(&h, "Find What"), "the field has the keys as it opens");
    h.state_mut().script_tools.search.find = "main".into();
    h.run();
    let found = matches("main");
    for (i, want) in found.iter().enumerate() {
        h.key_press(egui::Key::Enter);
        settle(&mut h);
        assert_eq!(script_cursor(&h, key), Some(*want), "match {i}");
        assert!(focused(&h, "Find What"), "the keys still in the field after match {i}");
    }
    assert_eq!(h.state().script_text(key).as_deref(), Some(TEXT), "nothing typed over");
    // Round to the first again.
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert_eq!(script_cursor(&h, key), Some(found[0]));
}

/// The same in Replace Text: Enter in either field is Find Next, and the
/// keys stay in the field it was pressed in.
#[test]
fn enter_in_replace_finds_on_and_keeps_the_keys() {
    let (mut h, key) = opened("ui-script-replace-enter");
    open_window(&mut h, key, egui::Key::R);
    h.get_by_label("Replace Text");
    h.state_mut().script_tools.search.find = "main".into();
    h.state_mut().script_tools.search.replace = "x".into();
    h.run();
    let found = matches("main");
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert_eq!(script_cursor(&h, key), Some(found[0]));
    assert!(focused(&h, "Find What"));
    // Into Replace With (Tab), then Enter there.
    h.key_press(egui::Key::Tab);
    h.run();
    let with = h.get_all_by_role(egui::accesskit::Role::TextInput).find(|n| n.is_focused());
    assert!(with.is_some_and(|n| n.value().as_deref() == Some("x")), "Replace With has the keys");
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert_eq!(script_cursor(&h, key), Some(found[1]));
    let with = h.get_all_by_role(egui::accesskit::Role::TextInput).find(|n| n.is_focused());
    assert!(with.is_some_and(|n| n.value().as_deref() == Some("x")), "and keeps them");
    assert_eq!(h.state().script_text(key).as_deref(), Some(TEXT), "nothing replaced by Enter");
}

/// A search that finds nothing says "No results found" in the footer, in
/// the error color, until one finds something; so does Replace All of
/// nothing and Find In Files of nothing.
#[test]
fn a_search_that_finds_nothing_says_so() {
    let (mut h, key) = opened("ui-script-find-none");
    open_window(&mut h, key, egui::Key::F);
    let said = |h: &Harness<'_, Moonglow>| h.query_by_label("No results found").is_some();
    assert!(!said(&h));
    h.state_mut().script_tools.search.find = "nowhere".into();
    h.run();
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert!(said(&h), "nothing found");
    // Again: still said.
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert!(said(&h), "each failed search");
    h.state_mut().script_tools.search.find = "main".into();
    h.run();
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert!(!said(&h), "cleared by a search that finds one");
    // Find In Files of nothing.
    h.state_mut().script_tools.search.in_files = true;
    h.state_mut().script_tools.search.find = "nowhere".into();
    h.run();
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert!(said(&h), "Find All of nothing");
    // Closed and opened again: nothing said until it searches.
    h.state_mut().script_tools.search.open = false;
    settle(&mut h);
    open_window(&mut h, key, egui::Key::F);
    assert!(!said(&h), "opened afresh");
}

/// Ctrl+F opens Find Text from the script's window when its text does not
/// have the keys too: the pointer over the window just opened, or its
/// header pressed.
#[test]
fn ctrl_f_opens_find_from_the_script_s_window() {
    let (mut h, key) = opened("ui-script-ctrl-f");
    let window = h.state().dock.find_tab(&Tab::Script(key)).expect("open").surface;
    assert!(!window.is_main(), "the script floats");
    assert!(h.query_by_label("Find What").is_none());
    // Over the script's header, its text without the keys.
    let header = h.get_by_label(mg_ui::SCRIPT_HEADER).rect();
    h.hover_at(header.center() + egui::vec2(0.0, 40.0));
    settle(&mut h);
    assert!(!h.ctx.egui_wants_keyboard_input(), "nothing has the keys");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F);
    settle(&mut h);
    assert!(h.query_by_label("Find What").is_some(), "Ctrl+F over the script's window");
    // Its header pressed, the pointer then elsewhere: still the script's.
    h.state_mut().script_tools.search.open = false;
    settle(&mut h);
    h.get_by_label(mg_ui::SCRIPT_HEADER).click();
    settle(&mut h);
    h.hover_at(egui::pos2(5.0, 5.0));
    settle(&mut h);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F);
    settle(&mut h);
    assert!(h.query_by_label("Find What").is_some(), "Ctrl+F after a press in its header");
}

/// Docked (As Tabs), Ctrl+F opens Find from the script's header pressed,
/// its text without the keys.
#[test]
fn ctrl_f_opens_find_from_a_docked_script_s_header() {
    let (mut h, key) = opened_in(Mode::Tabs, "ui-script-ctrl-f-docked");
    assert!(h.state().dock.find_tab(&Tab::Script(key)).unwrap().surface.is_main());
    let header = h.get_by_label(mg_ui::SCRIPT_HEADER).rect();
    click_pos(&h, header.left_center() + egui::vec2(4.0, 0.0));
    settle(&mut h);
    assert!(!h.ctx.egui_wants_keyboard_input(), "nothing has the keys");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F);
    settle(&mut h);
    assert_eq!(h.state().script_tools.search.script, Some(key));
    assert!(h.query_by_label("Find What").is_some(), "Ctrl+F in the docked script");
}
