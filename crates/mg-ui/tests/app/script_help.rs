//! What changes the script's Help (BR92): as in Aurora, only a double
//! click on a word in the text and a click on a name in Reference.
//! Typing a name, its "(" and its arguments, a completion (F2, which
//! Aurora has not), a click in the text and the cursor's keys leave Help
//! as it was.

use crate::common::*;

const TEXT: &str = "// Adds two numbers.\nint Add(int nA, int nB) { return nA + nB; }\n\
                    // Halves a number.\nint Half(int nA) { return nA / 2; }\n\
                    void main()\n{\n    \n}\n";

/// A module with one script, `hello`, of [`TEXT`], open in a docked tab.
fn script(name: &str) -> (Harness<'static, Moonglow>, ResKey) {
    let dir = mg_testkit::scratch_dir(name);
    let path = sample_module(&dir);
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    let mut m = Module::open(&path).unwrap();
    m.set(key, TEXT.as_bytes().to_vec());
    m.save().unwrap();
    let mut app = app_in(Mode::Tabs, Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Script(key)));
    let mut h = harness(app, 1200.0, 800.0);
    settle(&mut h);
    (h, key)
}

/// The name Help shows.
fn shown(h: &Harness<'_, Moonglow>) -> Option<String> {
    h.state().script_tools.help.as_ref().map(|s| s.name.clone())
}

/// The middle of the `nth` character of the editor's line that begins
/// with `line` (the editor's own row, not Help's copy of a declaration).
fn char_at(h: &Harness<'_, Moonglow>, key: ResKey, line: &str, nth: usize) -> egui::Pos2 {
    let editor = h.ctx.read_response(egui::Id::unique(("script", key))).unwrap().rect;
    let run = egui_kittest::kittest::by().role(egui::accesskit::Role::TextRun);
    let (rect, text) = h
        .query_all(run)
        .filter(|n| editor.contains_rect(n.rect()))
        .find_map(|n| {
            let v = n.accesskit_node().value()?.to_string();
            v.starts_with(line).then(|| (n.rect(), v))
        })
        .unwrap_or_else(|| panic!("the editor's line {line:?}"));
    let width = rect.width() / text.trim_end_matches('\n').chars().count() as f32;
    egui::pos2(rect.left() + (nth as f32 + 0.5) * width, rect.center().y)
}

/// The panel `panel` (Compiler or Help) brought to the Bottom Dock's
/// front by its Status Bar switch.
fn in_front(h: &mut Harness<'_, Moonglow>, panel: mg_ui::Panel, name: &str) {
    let switch = h.get_by_label("Status Bar").get_by_label(name);
    if switch.accesskit_node().toggled() != Some(egui::accesskit::Toggled::True) {
        switch.click();
        settle(h);
    }
    assert_eq!(h.state().bottom_dock_shows(), Some(panel));
}

fn compiler_in_front(h: &mut Harness<'_, Moonglow>) {
    in_front(h, mg_ui::Panel::Compiler, "Compiler");
}

/// A function chosen in Reference stays in Help while another function's
/// name, its "(" and its arguments are typed, a name is completed (F2),
/// the name is clicked and the cursor moves: Help neither changes nor
/// comes forward (BR92; Aurora changes it only at a double click).
#[test]
fn typing_a_call_leaves_help_as_it_was() {
    let (mut h, key) = script("ui-script-help-typing");
    reference_row(&h, "Half").click();
    settle(&mut h);
    assert_eq!(shown(&h).as_deref(), Some("Half"));
    compiler_in_front(&mut h);
    let body = TEXT.find("    \n}").unwrap() + 4;
    h.state_mut().script_tools.jump = Some((key, body));
    settle(&mut h);
    for typed in ["Add", "(", "1", ", ", "Ha"] {
        h.event(egui::Event::Text(typed.into()));
        h.run();
        assert_eq!(shown(&h).as_deref(), Some("Half"), "after {typed:?}");
    }
    // (Completed: "Half(" put in.)
    h.key_press(egui::Key::F2);
    h.run();
    let list = h.state().script_tools.completion.clone().expect("the completion list");
    assert_eq!(list.items[0].name, "Half");
    h.key_press(egui::Key::Enter);
    h.run();
    for typed in ["4", ")", ");"] {
        h.event(egui::Event::Text(typed.into()));
        h.run();
        assert_eq!(shown(&h).as_deref(), Some("Half"), "after {typed:?}");
    }
    settle(&mut h);
    let now = h.state().script_text(key).unwrap();
    assert!(now.contains("    Add(1, Half(4));\n"), "{now:?}");
    // A click on the name typed, and the cursor's keys.
    let add = char_at(&h, key, "    Add(1", 5);
    click_pos(&h, add);
    settle(&mut h);
    for k in [egui::Key::ArrowRight, egui::Key::ArrowLeft, egui::Key::End] {
        h.key_press(k);
        h.run();
    }
    settle(&mut h);
    assert_eq!(shown(&h).as_deref(), Some("Half"), "a click and the cursor's keys");
    assert_eq!(h.state().bottom_dock_shows(), Some(mg_ui::Panel::Compiler), "not forward");
    assert!(h.state().script_tools.help_forward_pending().is_none());
}

/// A double click on a name in the text shows its Help and brings Help to
/// the Bottom Dock's front; a double click on a word that names nothing
/// (a keyword) empties Help and leaves the dock's front as it was, as in
/// Aurora (BR92).
#[test]
fn a_double_click_in_the_text_changes_help() {
    let (mut h, key) = script("ui-script-help-double");
    compiler_in_front(&mut h);
    let add = char_at(&h, key, "int Add(", 5);
    double_click_now(&mut h, add);
    settle(&mut h);
    assert_eq!(shown(&h).as_deref(), Some("Add"));
    assert_eq!(h.state().bottom_dock_shows(), Some(mg_ui::Panel::Help), "Help forward");
    // (A keyword: `return`, in Half's line.)
    compiler_in_front(&mut h);
    let at = "int Half(int nA) { return".len() - 3;
    let keyword = char_at(&h, key, "int Half(", at);
    double_click_now(&mut h, keyword);
    settle(&mut h);
    assert_eq!(shown(&h), None, "a word that names nothing");
    assert_eq!(h.state().bottom_dock_shows(), Some(mg_ui::Panel::Compiler), "not forward");
    in_front(&mut h, mg_ui::Panel::Help, "Help");
    h.get_by_label("Double-click a function or constant in the text, or choose one in Reference.");
    let half = char_at(&h, key, "int Half(", 5);
    double_click_now(&mut h, half);
    settle(&mut h);
    assert_eq!(shown(&h).as_deref(), Some("Half"));
}
