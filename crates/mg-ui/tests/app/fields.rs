//! Fields and lists: line ends, typing, undo, Cancel, number arrows,
//! dropdowns and the arrow keys through lists.

use crate::common::*;

/// The classic clipboard keys, Aurora's and every Windows program's, in a
/// text field: Ctrl+Insert copies, Shift+Delete cuts and Shift+Insert
/// pastes, as Ctrl+C, Ctrl+X and Ctrl+V do (a builder's report).
#[test]
fn insert_and_delete_keys_copy_cut_and_paste_text() {
    let dir = mg_testkit::scratch_dir("ui-cua-text");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = window_harness(app);
    h.run();
    let is_input =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::TextInput;
    let field =
        |h: &Harness<'_, Moonglow>, text: &str| h.query_all_by_value(text).any(|n| is_input(&n));
    h.get_all_by_value("SAMPLE").find(is_input).expect("the tag's text field").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    use egui::{Key, Modifiers};
    // Ctrl+Insert: copied, the text as it was.
    assert_eq!(press_now(&mut h, Modifiers::COMMAND, Key::Insert), (vec!["SAMPLE".into()], false));
    assert!(field(&h, "SAMPLE"));
    // Shift+Delete: cut (copied, and taken out), not a character deleted.
    assert_eq!(press_now(&mut h, Modifiers::SHIFT, Key::Delete), (vec!["SAMPLE".into()], false));
    assert!(!field(&h, "SAMPLE") && !field(&h, "SAMPL") && !field(&h, "AMPLE"));
    // Shift+Insert: the clipboard's text asked for (the Insert key itself
    // goes nowhere); the backend sends it as a paste.
    assert_eq!(press_now(&mut h, Modifiers::SHIFT, Key::Insert), (vec![], true));
    h.event(egui::Event::Paste("PASTED".into()));
    h.run();
    assert!(field(&h, "PASTED"));
    h.key_press(Key::Tab);
    h.run();
    let ws = h.state_mut().ws.as_mut().unwrap();
    let g = ws.doc(&ResKey::parse("module", ResType::IFO).unwrap()).unwrap();
    assert_eq!(g.root.read(&ifo::MOD_TAG).as_bytes(), b"PASTED");
}

/// A color pasted into a color button (a builder's report: the picker's
/// copy button copies "158, 151, 211", and nothing pasted one back): with the
/// picker open, the paste its Paste button asks for, or Ctrl+V; with the
/// pointer on the swatch, Ctrl+V; text that isn't a color changes nothing.
#[test]
fn a_color_is_pasted_into_a_color_button() {
    let swatch = |h: &Harness<'_, [u8; 3]>| {
        h.get_by(|n| n.role() == egui::accesskit::Role::ColorWell).rect().center()
    };
    let mut h = Harness::new_ui_state(
        |ui, rgb: &mut [u8; 3]| {
            mg_ui::color_button::edit_srgb(ui, rgb).accessible_name("Color");
        },
        [10, 20, 30],
    );
    h.run();
    // Pointed at, Ctrl+V.
    h.hover_at(swatch(&h));
    h.run();
    h.event(egui::Event::Paste("158, 151, 211".into()));
    h.run();
    assert_eq!(*h.state(), [158, 151, 211]);
    // Not a color: nothing.
    h.event(egui::Event::Paste("hello".into()));
    h.run();
    assert_eq!(*h.state(), [158, 151, 211]);
    // Open: its Paste button, and the clipboard as the next frame's paste.
    h.get_by(|n| n.role() == egui::accesskit::Role::ColorWell).click();
    h.run();
    h.get_by_label("Paste Color").click();
    h.run();
    h.event(egui::Event::Paste("#204060".into()));
    h.run();
    assert_eq!(*h.state(), [0x20, 0x40, 0x60]);
    // Its right-click menu (which never opened: it had the picker's id),
    // the picker closed: Copy Color, and Paste Color's paste, wherever the
    // pointer is when it comes.
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.query_by_label("Paste Color").is_none(), "the picker closed");
    h.get_by(|n| n.role() == egui::accesskit::Role::ColorWell).click_secondary();
    h.run();
    h.get_by_label("Copy Color").click();
    h.step();
    let copied = h.output().platform_output.commands.iter().find_map(|c| match c {
        egui::OutputCommand::CopyText(t) => Some(t.clone()),
        _ => None,
    });
    assert_eq!(copied.as_deref(), Some("32, 64, 96"));
    h.run();
    h.get_by(|n| n.role() == egui::accesskit::Role::ColorWell).click_secondary();
    h.run();
    h.get_by_label("Paste Color").click();
    h.step();
    h.hover_at(egui::pos2(1.0, 1.0));
    h.event(egui::Event::Paste("16, 32, 48".into()));
    h.run();
    assert_eq!(*h.state(), [16, 32, 48]);
    assert!(h.query_by_label("Paste Color").is_none(), "the menu closed, the picker not opened");
}

#[test]
fn multi_line_text_keeps_its_line_ends() {
    let dir = mg_testkit::scratch_dir("ui-crlf");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    // (The module opens on its Properties, not on an area.)
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = window_harness(app);
    h.run();
    page(&mut h, "Description");
    h.run();
    // Shown with plain line breaks in a multi-line box.
    let is_input = |n: &egui_kittest::Node<'_>| {
        n.accesskit_node().role() == egui::accesskit::Role::MultilineTextInput
    };
    h.get_all_by_value("Line one\nLine two")
        .find(is_input)
        .expect("the description's text box")
        .click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_all_by_value("Line one\nLine two")
        .find(is_input)
        .unwrap()
        .type_text("First\nSecond\nThird");
    h.run();
    leave_field(&mut h);
    h.run();
    let ws = h.state_mut().ws.as_mut().unwrap();
    let g = ws.doc(&ResKey::parse("module", ResType::IFO).unwrap()).unwrap();
    let desc: LocString = g.root.read(&ifo::MOD_DESCRIPTION);
    assert_eq!(desc.get(Language::ENGLISH, Gender::Male), Some(&b"First\r\nSecond\r\nThird"[..]));
}

/// The sample module with `description` for its description, open on its
/// Description page in a harness `size` big; and the description's box.
/// Leaves the field that has the keyboard, what it holds set, by a click
/// on the Left Dock below the module tree's rows. (Escape there is Module
/// Properties' Cancel, docked as floating: ruling R1.)
fn leave_field(h: &mut Harness<'_, Moonglow>) {
    let area = h.state().editor_area_rect().unwrap();
    click_away(h, egui::pos2(area.left() - 100.0, area.bottom() - 60.0));
}

fn module_description_harness(
    name: &str,
    description: &str,
    size: egui::Vec2,
) -> Harness<'static, Moonglow> {
    let dir = mg_testkit::scratch_dir(name);
    let path = sample_module(&dir);
    let mut m = Module::open(&path).unwrap();
    let mut info = m.info().unwrap();
    info.root.write(
        &ifo::MOD_DESCRIPTION,
        LocString::from_text(Language::ENGLISH, Gender::Male, description),
    );
    m.set_info(&info).unwrap();
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = harness(app, size.x, size.y);
    h.run();
    page(&mut h, "Description");
    h.run();
    h
}

/// The module's description as stored.
fn module_description(h: &mut Harness<'_, Moonglow>) -> String {
    let ws = h.state_mut().ws.as_mut().unwrap();
    let g = ws.doc(&ResKey::parse("module", ResType::IFO).unwrap()).unwrap();
    let desc: LocString = g.root.read(&ifo::MOD_DESCRIPTION);
    String::from_utf8(desc.get(Language::ENGLISH, Gender::Male).unwrap().to_vec()).unwrap()
}

fn multiline_input<'a>(h: &'a Harness<'_, Moonglow>, value: &'a str) -> egui_kittest::Node<'a> {
    h.get_all_by_value(value)
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::MultilineTextInput)
        .unwrap_or_else(|| panic!("a text box of {value:?}"))
}

#[test]
fn page_keys_move_through_a_description() {
    // Sacha's report: Page Up and Page Down did nothing in the text fields
    // of several lines (egui's own field has none).
    let text: String = (0..120).map(|n| format!("Line {n}\r\n")).collect();
    let shown = text.replace('\r', "");
    let mut h = module_description_harness("ui-page-desc", &text, egui::vec2(1000.0, 600.0));
    // (A click on its first lines: the box is taller than the window.)
    let at = multiline_input(&h, &shown).rect().left_top() + egui::vec2(40.0, 8.0);
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run();
    h.key_press_modifiers(egui::Modifiers::CTRL, egui::Key::Home);
    h.run();
    let heading = |h: &Harness<'_, Moonglow>| h.get_by_label_contains("Description (").rect().top();
    let top = heading(&h);
    let typed = |h: &mut Harness<'_, Moonglow>, c: &str| {
        h.event(egui::Event::Text(c.into()));
        h.run();
        let n = h.get_all_by_role(egui::accesskit::Role::MultilineTextInput).find(|n| {
            n.accesskit_node().value().is_some_and(|v| v.contains(c) && v.contains("Line 119"))
        });
        let Some(n) = n else {
            let all: Vec<String> = (h.get_all_by_role(egui::accesskit::Role::MultilineTextInput))
                .map(|n| format!("{:.80?}", n.accesskit_node().value()))
                .collect();
            panic!("no box with {c}: {all:?}");
        };
        let v = n.accesskit_node().value().unwrap().to_string();
        v.lines().position(|l| l.contains(c)).unwrap()
    };
    // Two pages down: as many lines on, the box scrolled with the caret.
    h.key_press(egui::Key::PageDown);
    h.run();
    h.key_press(egui::Key::PageDown);
    h.run();
    let down = typed(&mut h, "X");
    assert!(down >= 10 && down % 2 == 0 && down < 100, "two pages down: line {down}");
    assert!(heading(&h) < top - 100.0, "scrolled: {} from {top}", heading(&h));
    // A page up, from before the X: a page back (the lines in sight now,
    // the box filling the page).
    h.key_press(egui::Key::ArrowLeft);
    h.key_press(egui::Key::PageUp);
    h.run();
    let up = typed(&mut h, "Y");
    assert!(up + 10 <= down, "a page up: line {up}");
    // With Shift, the selection: typed over, the lines go with it.
    h.key_press(egui::Key::ArrowLeft);
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::PageDown);
    h.run();
    assert_eq!(typed(&mut h, "Z"), up);
    leave_field(&mut h);
    h.run();
    let stored = module_description(&mut h);
    assert!(!stored.contains('Y') && stored.lines().count() <= 110, "{stored:.300}");
    // The lines kept keep their CRLF.
    assert!(stored.split_terminator('\n').all(|l| l.ends_with('\r')), "{stored:?}");
}

#[test]
fn a_description_with_both_line_ends_keeps_each_line_s() {
    // Jasperre's report: a text of several lines from a file with CRLF
    // line ends, or both kinds, keeps them where it isn't changed.
    let mixed = "One\r\nTwo\nThree\r\nFour";
    let mut h = module_description_harness("ui-crlf-mixed", mixed, egui::vec2(1000.0, 700.0));
    let shown = "One\nTwo\nThree\nFour";
    multiline_input(&h, shown).click();
    h.run();
    // A line added at the end: the others keep theirs, the new one takes
    // the text's (CRLF: most of its lines').
    h.key_press_modifiers(egui::Modifiers::CTRL, egui::Key::End);
    h.key_press(egui::Key::Enter);
    h.event(egui::Event::Text("Five".into()));
    // Text pasted with CRLF comes with plain line ends.
    h.event(egui::Event::Paste("\r\nSix".into()));
    h.run();
    multiline_input(&h, "One\nTwo\nThree\nFour\nFive\nSix");
    leave_field(&mut h);
    h.run();
    assert_eq!(module_description(&mut h), "One\r\nTwo\nThree\r\nFour\r\nFive\r\nSix");
}

#[test]
fn a_description_of_one_line_gets_a_plain_line_end() {
    // As Aurora writes one typed in a localized string's text (the module's
    // description, a blueprint's, a conversation line's: docs/findings.md,
    // "Line ends"); its comments get CRLF.
    let mut h = module_description_harness("ui-crlf-new", "One", egui::vec2(1000.0, 700.0));
    multiline_input(&h, "One").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::CTRL, egui::Key::End);
    h.key_press(egui::Key::Enter);
    h.event(egui::Event::Text("Two".into()));
    h.run();
    leave_field(&mut h);
    h.run();
    assert_eq!(module_description(&mut h), "One\nTwo");
}

/// A blueprint's fields take Aurora's line ends: a line typed into a
/// comment of one line gets CRLF, into a description of one line a plain
/// one; and a one-line field whose stored text has a CRLF (its Tag) keeps
/// it once typed in, as the fields of several lines keep theirs.
#[test]
fn a_blueprint_s_fields_take_aurora_s_line_ends() {
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "chest_ends", ResType::UTP) else {
        return;
    };
    let set = |label: &str, value: mg_gff::Value| mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: label.into(),
        value: Some(value),
    };
    let desc = LocString::from_text(Language::ENGLISH, Gender::Male, "Desc");
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "fields",
        vec![
            set("Tag", mg_gff::Value::String(b"AB\r\nCD".to_vec())),
            set("Comment", mg_gff::Value::String(b"One".to_vec())),
            set("Description", mg_gff::Value::LocString(desc)),
        ],
    )));
    h.run();
    let click = |h: &mut Harness<'_, Moonglow>, role: egui::accesskit::Role, value: &str| {
        let is = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
            n.role() == role && n.value().as_deref() == Some(value)
        };
        let at = h.get(egui_kittest::kittest::by().predicate(is)).rect().center();
        h.hover_at(at);
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        h.run_steps(2);
    };
    let typed = |h: &mut Harness<'_, Moonglow>, text: &str| {
        h.key_press_modifiers(egui::Modifiers::CTRL, egui::Key::End);
        for (k, line) in text.split('\n').enumerate() {
            if k > 0 {
                h.key_press(egui::Key::Enter);
            }
            h.event(egui::Event::Text(line.into()));
        }
        h.run_steps(2);
    };
    // The Tag, shown with a plain line end, typed in: its CRLF kept.
    click(&mut h, egui::accesskit::Role::TextInput, "AB\nCD");
    typed(&mut h, "X");
    page(&mut h, "Comments");
    h.run_steps(3);
    assert_eq!(field(&mut h, &key).string("Tag"), Some(&b"AB\r\nCDX"[..]));
    // The comment: CRLF.
    click(&mut h, egui::accesskit::Role::MultilineTextInput, "One");
    typed(&mut h, "\nTwo");
    page(&mut h, "Description");
    h.run_steps(3);
    assert_eq!(field(&mut h, &key).string("Comment"), Some(&b"One\r\nTwo"[..]));
    // The description: plain.
    click(&mut h, egui::accesskit::Role::MultilineTextInput, "Desc");
    typed(&mut h, "\nTwo");
    page(&mut h, "Comments");
    h.run_steps(3);
    let desc = field(&mut h, &key).locstring("Description").cloned().unwrap();
    assert_eq!(desc.get(Language::ENGLISH, Gender::Male), Some(&b"Desc\nTwo"[..]));
}

/// A creature's statistics have Aurora's arrows after their numbers: a
/// click is one more or one less, one change each, within the range.
#[test]
fn a_creature_s_statistics_have_arrows_to_step_by_one() {
    let Some((mut h, key)) = blueprint_harness("nw_chicken", "stat_arrows", ResType::UTC) else {
        return;
    };
    h.run();
    page(&mut h, "Statistics");
    h.run();
    let strength = |h: &mut Harness<'_, Moonglow>| field(h, &key).integer("Str").unwrap();
    let was = strength(&mut h);
    // (Strength's, named with its label.)
    let up = h.get_by_label("Strength: One More").rect().center();
    let down = h.get_by_label("Strength: One Less").rect().center();
    let click = |h: &mut Harness<'_, Moonglow>, at: egui::Pos2| {
        h.hover_at(at);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        h.run();
    };
    click(&mut h, up);
    click(&mut h, up);
    assert_eq!(strength(&mut h), was + 2);
    click(&mut h, down);
    assert_eq!(strength(&mut h), was + 1);
    // One change each.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(strength(&mut h), was + 2);
}

/// An arrow held down goes on stepping, after a pause, and the whole run
/// is one change, made when it is let go; Up and Down in the field step
/// too; the field's limits hold.
#[test]
fn a_held_arrow_repeats_and_the_keys_step_in_the_field() {
    let Some((mut h, key)) = blueprint_harness("nw_chicken", "stat_held", ResType::UTC) else {
        return;
    };
    h.run();
    page(&mut h, "Statistics");
    h.run();
    let int = |h: &mut Harness<'_, Moonglow>, label: &str| field(h, &key).integer(label).unwrap();
    let was = int(&mut h, "Str");
    let up = h.get_by_label("Strength: One More").rect().center();
    let button = |pressed| egui::Event::PointerButton {
        pos: up,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    h.hover_at(up);
    h.event(button(true));
    h.run_steps(5); // (A quarter of a second each.)
    assert_eq!(int(&mut h, "Str"), was, "nothing changed while it is held");
    h.event(button(false));
    h.run();
    let after = int(&mut h, "Str");
    assert!(after > was + 2, "it went on stepping: {was} to {after}");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(int(&mut h, "Str"), was, "the run was one change");
    // The keys, in the field.
    let shown = was.to_string();
    h.get_all_by_value(&shown).next().expect("Strength's field").click();
    h.run();
    h.key_press(egui::Key::ArrowUp);
    h.key_press(egui::Key::ArrowUp);
    h.key_press(egui::Key::ArrowDown);
    h.run();
    assert_eq!(int(&mut h, "Str"), was + 1);
    // Natural AC is 0 at the least: its arrow down is off.
    assert_eq!(int(&mut h, "NaturalAC"), 0, "the chicken has no natural armor");
    assert!(h.get_by_label("Natural AC: One Less").accesskit_node().is_disabled());
    assert!(!h.get_by_label("Natural AC: One More").accesskit_node().is_disabled());
}

/// Aurora's arrows are on the other editors' number fields too: a
/// placeable's hardness, saves and hit points, a lock's DCs.
#[test]
fn a_placeable_s_numbers_have_arrows() {
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "plc_arrows", ResType::UTP) else {
        return;
    };
    h.run();
    let int = |h: &mut Harness<'_, Moonglow>, label: &str| field(h, &key).integer(label).unwrap();
    let hardness = int(&mut h, "Hardness");
    let up = h.get_by_label("Hardness: One More").rect().center();
    h.hover_at(up);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: up,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run();
    assert_eq!(int(&mut h, "Hardness"), hardness + 1);
    page(&mut h, "Lock");
    h.run();
    // (Each of the lock's DCs, on its row: Open and Close.)
    for dc in ["Open lock DC", "Close lock DC"] {
        let row = h.get_by_label(dc).rect();
        let on_row =
            |n: &egui_kittest::Node<'_>| (n.rect().center().y - row.center().y).abs() < 8.0;
        // (One over the other at the field's end, as high as it: M4's U10.)
        assert!(on_row(&h.get_by_label(&format!("{dc}: One More"))), "{dc} has its arrows");
        assert!(on_row(&h.get_by_label(&format!("{dc}: One Less"))), "{dc} has its arrows");
    }
}

/// A number typed past a field's end is kept at Aurora's limit (measured
/// in Aurora 89.8193.37 by typing past them, `docs/log.md` 2026-10-29): an
/// encounter's creatures are 1 to 8, and a minimum typed above the
/// maximum raises the maximum to it, as Aurora's does.
#[test]
fn a_number_typed_past_aurora_s_limit_is_kept_at_it() {
    let Some((mut h, key)) = blueprint_harness("x2_golem001", "enc_limits", ResType::UTE) else {
        return;
    };
    h.run();
    let int = |h: &mut Harness<'_, Moonglow>, label: &str| field(h, &key).integer(label).unwrap();
    assert_eq!(int(&mut h, "MaxCreatures"), 4, "the golems' encounter, as the game has it");
    assert_eq!(int(&mut h, "RecCreatures"), 2);
    // A minimum of 6 raises the maximum of 4 to it, in one command; one
    // of 3 leaves it.
    let type_into = |h: &mut Harness<'_, Moonglow>, was: &str, typed: &str| {
        h.get_all_by_value(was).next().expect("the field").click();
        h.run();
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        h.get_all_by_value(was).next().expect("the field in hand").type_text(typed);
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
    };
    type_into(&mut h, "2", "6");
    assert_eq!((int(&mut h, "RecCreatures"), int(&mut h, "MaxCreatures")), (6, 6));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert_eq!((int(&mut h, "RecCreatures"), int(&mut h, "MaxCreatures")), (2, 4));
    type_into(&mut h, "2", "3");
    assert_eq!((int(&mut h, "RecCreatures"), int(&mut h, "MaxCreatures")), (3, 4));
    h.get_all_by_value("4").next().expect("Maximum Creatures' field").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_all_by_value("4").next().expect("the field in hand").type_text("99");
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(int(&mut h, "MaxCreatures"), 8);
}

/// GitHub issue 18: Ctrl+Z while a text field has the keyboard is the
/// field's (its typing is taken back), not the module's Undo, which undid
/// an earlier change somewhere else; with no field in hand it is the
/// module's again.
#[test]
fn undo_in_a_text_field_is_the_field_s() {
    let dir = mg_testkit::scratch_dir("ui-undo-in-text");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = harness(app, 1200.0, 800.0);
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    h.run();
    let key = ResKey::parse("mg_note", ResType::NSS).unwrap();
    let edit = mg_edit::Edit::SetResource { key, data: Some(b"void main() {}\n".to_vec()) };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Earlier", vec![edit])));
    h.run();
    let undoable =
        |h: &Harness<'_, Moonglow>| h.state().ws.as_ref().unwrap().can_undo().map(str::to_owned);
    assert_eq!(undoable(&h).as_deref(), Some("Earlier"));
    // Typing in a field (the module tree's Filter), then Ctrl+Z and
    // Ctrl+Y: the module's history is as it was.
    h.get_all_by_role(egui::accesskit::Role::TextInput)
        .find(|n| n.accesskit_node().label().as_deref() != Some("Quick Open"))
        .unwrap()
        .focus();
    h.run();
    filter_type(&mut h, "ab");
    assert!(h.ctx.egui_wants_keyboard_input());
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert_eq!(undoable(&h).as_deref(), Some("Earlier"), "not the module's Undo");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Y);
    h.run_steps(2);
    assert_eq!(undoable(&h).as_deref(), Some("Earlier"));
    // With no field in hand, Ctrl+Z is the module's. (Escape clears the
    // Filter; again, it leaves it.)
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert!(!h.ctx.egui_wants_keyboard_input());
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert_eq!(undoable(&h), None, "the module's Undo");
}

/// Text typed in a Properties field is kept when the field is left by a
/// click on another page, or by closing the window: the field is gone
/// before the keyboard leaves it, and what was typed was lost.
/// A resref takes letters, digits and `_` alone, in lower case, as in
/// Aurora: what else is typed in a script's field, or in Copy As's name,
/// is left out (a builder's report: `<>!@#$%^&*` went in, and broke
/// things after).
#[test]
fn a_resref_field_takes_letters_digits_and_underscores_alone() {
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "chest_chars", ResType::UTP) else {
        return;
    };
    h.run();
    let input = |value: &str| {
        let value = value.to_string();
        egui_kittest::kittest::by().predicate(
            move |n: &egui_kittest::kittest::AccessKitNode<'_>| {
                n.role() == egui::accesskit::Role::TextInput
                    && n.value().as_deref() == Some(&*value)
            },
        )
    };
    // (The first of the fields that hold it: the chest's OnOpen and
    // OnDeath name one script.)
    let click = |h: &mut Harness<'_, Moonglow>, value: &str| {
        let at = h.get_all(input(value)).next().unwrap().rect().center();
        h.hover_at(at);
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        h.run_steps(2);
        h.key_press(egui::Key::End);
    };
    page(&mut h, "Scripts");
    h.run_steps(3);
    click(&mut h, "nw_o2_classlow");
    h.event(egui::Event::Text("<>!@#$%^&*".into()));
    h.event(egui::Event::Text("X-1 ".into()));
    h.run_steps(2);
    assert!(h.query_all(input("nw_o2_classlowx1")).next().is_some(), "as typed");
    page(&mut h, "Lock");
    h.run_steps(4);
    let scripts = ["OnOpen", "OnDeath"].map(|l| field(&mut h, &key).resref(l).unwrap().to_string());
    assert!(scripts.contains(&"nw_o2_classlowx1".to_string()), "set: {scripts:?}");
    // Pasted into Copy As's ResRef: the same.
    h.state_mut().actions.push(mg_ui::Action::CopyDialog(key));
    h.run_steps(3);
    h.state_mut().copy_as.as_mut().unwrap().resref = "copy".into();
    h.run_steps(2);
    click(&mut h, "copy");
    h.event(egui::Event::Paste("Of My Chest! <2>".into()));
    h.run_steps(2);
    assert_eq!(h.state().copy_as.as_ref().unwrap().resref, "copyofmychest2");
}

#[test]
fn text_typed_in_a_properties_field_is_kept_when_its_page_is_left() {
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "chest_typed", ResType::UTP) else {
        return;
    };
    h.run();
    let input = |h: &Harness<'_, Moonglow>, value: &str| {
        let is = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
            n.role() == egui::accesskit::Role::TextInput && n.value().as_deref() == Some(value)
        };
        h.get(egui_kittest::kittest::by().predicate(is)).rect().center()
    };
    let tag = field(&mut h, &key).string("Tag").map(|t| String::from_utf8_lossy(t).into_owned());
    let tag = tag.unwrap_or_default();
    // The Tag, typed in, and another page clicked.
    let at = input(&h, &tag);
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(2);
    h.key_press(egui::Key::End);
    h.event(egui::Event::Text("_X".into()));
    h.run_steps(2);
    assert_eq!(field(&mut h, &key).string("Tag"), Some(tag.as_bytes()), "not set while typed");
    page(&mut h, "Lock");
    h.run_steps(4);
    let now = format!("{tag}_X");
    assert_eq!(field(&mut h, &key).string("Tag"), Some(now.as_bytes()), "kept");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Tag"));
    // A script's name, typed in, and another page clicked: it was lost
    // (the script fields kept no part of the fix above).
    page(&mut h, "Scripts");
    h.run_steps(3);
    let is = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
        n.role() == egui::accesskit::Role::TextInput
            && n.value().as_deref() == Some("nw_o2_classlow")
    };
    let at = h.get_all(egui_kittest::kittest::by().predicate(is)).next().unwrap().rect().center();
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(2);
    h.key_press(egui::Key::End);
    h.event(egui::Event::Text("_x".into()));
    h.run_steps(2);
    page(&mut h, "Lock");
    h.run_steps(4);
    let scripts = ["OnOpen", "OnDeath"].map(|l| field(&mut h, &key).resref(l).unwrap().to_string());
    assert!(scripts.contains(&"nw_o2_classlow_x".to_string()), "kept: {scripts:?}");
    // The description, typed in, and the window closed.
    page(&mut h, "Description");
    h.run_steps(3);
    let memo = egui_kittest::kittest::by().role(egui::accesskit::Role::MultilineTextInput);
    let at = in_page(&h, "Description").get(memo).rect().center();
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(2);
    h.event(egui::Event::Text("Sturdy. ".into()));
    h.run_steps(2);
    close_tab(h.state_mut(), &Tab::Blueprint(key));
    h.run_steps(4);
    let description = field(&mut h, &key).locstring("Description").cloned().unwrap();
    let text: Vec<String> =
        description.strings.iter().map(|(_, t)| String::from_utf8_lossy(t).into_owned()).collect();
    assert!(text.iter().any(|t| t.contains("Sturdy. ")), "{text:?}");
    // A field left with nothing typed sets nothing.
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Description"));
}

/// Text typed in a field is kept while another program has the keyboard
/// (Alt + Tab away and back): the field took its window's loss of the
/// keyboard for its own, and showed what was stored again.
#[test]
fn text_typed_is_kept_while_another_program_has_the_keyboard() {
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "chest_away", ResType::UTP) else {
        return;
    };
    h.run();
    let tag = field(&mut h, &key).string("Tag").map(|t| String::from_utf8_lossy(t).into_owned());
    let tag = tag.unwrap_or_default();
    let is = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
        n.role() == egui::accesskit::Role::TextInput && n.value().as_deref() == Some(&*tag)
    };
    let at = h.get(egui_kittest::kittest::by().predicate(is)).rect().center();
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(2);
    h.key_press(egui::Key::End);
    h.event(egui::Event::Text("_X".into()));
    h.run_steps(2);
    for focused in [false, true] {
        h.input_mut().focused = focused;
        h.event(egui::Event::WindowFocused(focused));
        h.run_steps(3);
    }
    page(&mut h, "Lock");
    h.run_steps(4);
    let now = format!("{tag}_X");
    assert_eq!(field(&mut h, &key).string("Tag"), Some(now.as_bytes()), "kept");
}

/// A Properties window has OK and Cancel, as Aurora's: Cancel sets back
/// what the window changed since it was opened, as one step, and closes
/// it; what was changed elsewhere meanwhile stays; OK keeps it all.
#[test]
fn a_properties_window_s_cancel_sets_back_what_it_changed() {
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "chest_cancel", ResType::UTP) else {
        return;
    };
    h.run();
    let tab = Tab::Blueprint(key);
    let tag = |h: &mut Harness<'_, Moonglow>| {
        String::from_utf8_lossy(field(h, &key).string("Tag").unwrap_or_default()).into_owned()
    };
    let type_tag = |h: &mut Harness<'_, Moonglow>, more: &str| {
        let was = tag(h);
        let is = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
            n.role() == egui::accesskit::Role::TextInput && n.value().as_deref() == Some(&*was)
        };
        let at = h.get(egui_kittest::kittest::by().predicate(is)).rect().center();
        h.hover_at(at);
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        h.run_steps(2);
        h.key_press(egui::Key::End);
        h.event(egui::Event::Text(more.into()));
        h.run_steps(2);
    };
    let before = field(&mut h, &key);
    let original = tag(&mut h);
    // Two changes in the window, and one made elsewhere.
    type_tag(&mut h, "_X");
    h.get_by_label("Plot").click();
    h.run_steps(3);
    assert_eq!(tag(&mut h), format!("{original}_X"));
    assert_ne!(field(&mut h, &key).integer("Plot"), before.integer("Plot"));
    let elsewhere = mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: "Hardness".into(),
        value: Some(mg_gff::Value::Byte(77)),
    };
    let elsewhere = mg_edit::Command::new("Elsewhere", vec![elsewhere]);
    h.state_mut().actions.push(mg_ui::Action::Apply(elsewhere));
    h.run_steps(3);
    h.get_by_label("Cancel").click();
    h.run_steps(4);
    let now = field(&mut h, &key);
    assert_eq!(tag(&mut h), original, "the tag is set back");
    assert_eq!(now.integer("Plot"), before.integer("Plot"), "and Plot");
    assert_eq!(now.integer("Hardness"), Some(77), "what was changed elsewhere stays");
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Cancel Changes"));
    assert!(h.state().dock.find_tab(&tab).is_none(), "closed");
    // Opened again: nothing of the last time is its to set back; OK keeps
    // what is changed.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
    h.run_steps(4);
    type_tag(&mut h, "_Y");
    h.get_by_label("OK").click();
    h.run_steps(4);
    assert_eq!(tag(&mut h), format!("{original}_Y"), "kept");
    assert!(h.state().dock.find_tab(&tab).is_none(), "closed");
    // Cancel with text typed and its field not left yet: the press sets
    // the text, and Cancel sets it back.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
    h.run_steps(4);
    type_tag(&mut h, "_Z");
    h.get_by_label("Cancel").click();
    h.run_steps(4);
    assert_eq!(tag(&mut h), format!("{original}_Y"), "what was typed is not kept");
    assert!(h.state().dock.find_tab(&tab).is_none(), "closed");
    // And Cancel with nothing changed closes, no more.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
    h.run_steps(4);
    h.get_by_label("Cancel").click();
    h.run_steps(4);
    assert_eq!(tag(&mut h), format!("{original}_Y"));
}

/// With Options › General's "Closing a window cancels its changes" on, a
/// Properties window closed other than by OK (its tab's close button, Ctrl+W, the
/// tab's Close or Close All) sets back what it changed as its Cancel does,
/// as Aurora's close button does (a builder's report, captured,
/// `edit-copy-cancel/`): one step, which Undo takes back; what was typed
/// in a field not left yet goes too; a window with nothing changed just
/// closes; OK still keeps. Off (the default), the close button keeps the changes.
#[test]
fn closing_a_window_cancels_its_changes_when_asked() {
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "chest_close", ResType::UTP) else {
        return;
    };
    h.run();
    let tab = Tab::Blueprint(key);
    let tag = |h: &mut Harness<'_, Moonglow>| {
        String::from_utf8_lossy(field(h, &key).string("Tag").unwrap_or_default()).into_owned()
    };
    let type_tag = |h: &mut Harness<'_, Moonglow>, more: &str| {
        let was = tag(h);
        let is = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
            n.role() == egui::accesskit::Role::TextInput && n.value().as_deref() == Some(&*was)
        };
        let at = h.get(egui_kittest::kittest::by().predicate(is)).rect().center();
        h.hover_at(at);
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        h.run_steps(2);
        h.key_press(egui::Key::End);
        h.event(egui::Event::Text(more.into()));
        h.run_steps(2);
    };
    let reopen = |h: &mut Harness<'_, Moonglow>| {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
        h.run_steps(4);
    };
    let undoable =
        |h: &Harness<'_, Moonglow>| h.state().ws.as_ref().unwrap().can_undo().map(str::to_owned);
    let before = field(&mut h, &key);
    let original = tag(&mut h);

    // Off: the close button keeps what was changed, as OK does.
    assert!(!h.state().settings.close_cancels, "off by default");
    type_tag(&mut h, "_K");
    h.key_press(egui::Key::Enter);
    h.run_steps(2);
    click_tab_close(&mut h, &tab);
    let started = std::time::Instant::now();
    while h.state().dock.find_tab(&tab).is_some() {
        assert!(started.elapsed().as_secs() < 10, "never closed");
        h.step();
    }
    assert_eq!(tag(&mut h), format!("{original}_K"), "kept");
    let kept = tag(&mut h);

    // On: the close button is its Cancel. Two changes, the tag's field left.
    h.state_mut().settings.close_cancels = true;
    reopen(&mut h);
    type_tag(&mut h, "_X");
    h.get_by_label("Plot").click();
    h.run_steps(3);
    assert_eq!(tag(&mut h), format!("{kept}_X"));
    assert_ne!(field(&mut h, &key).integer("Plot"), before.integer("Plot"));
    click_tab_close(&mut h, &tab);
    let started = std::time::Instant::now();
    while h.state().dock.find_tab(&tab).is_some() {
        assert!(started.elapsed().as_secs() < 10, "never closed");
        h.step();
    }
    assert_eq!(tag(&mut h), kept, "the tag is set back");
    assert_eq!(field(&mut h, &key).integer("Plot"), before.integer("Plot"), "and Plot");
    assert_eq!(undoable(&h).as_deref(), Some("Cancel Changes"), "as one step");
    // Undo brings them back.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(2);
    assert_eq!(tag(&mut h), format!("{kept}_X"), "Undo brings back the tag");
    assert_ne!(field(&mut h, &key).integer("Plot"), before.integer("Plot"), "and Plot");
    let undone = tag(&mut h);

    // Ctrl+W with text typed and its field not left yet: what was typed
    // is not kept.
    reopen(&mut h);
    type_tag(&mut h, "_W");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::W);
    h.run_steps(5);
    assert!(h.state().dock.find_tab(&tab).is_none(), "the tab is closed");
    assert_eq!(tag(&mut h), undone, "what was typed is not kept");

    // Close All (as the tab's menu has it) does the same.
    reopen(&mut h);
    h.get_by_label("Plot").click();
    h.run_steps(3);
    let plot = field(&mut h, &key).integer("Plot");
    h.state_mut().actions.push(mg_ui::Action::CloseTabs(vec![tab.clone()]));
    h.run_steps(4);
    assert!(h.state().dock.find_tab(&tab).is_none());
    assert_ne!(field(&mut h, &key).integer("Plot"), plot, "set back");

    // OK still keeps.
    reopen(&mut h);
    type_tag(&mut h, "_Y");
    h.get_by_label("OK").click();
    h.run_steps(4);
    assert_eq!(tag(&mut h), format!("{undone}_Y"), "OK keeps");
    assert!(h.state().dock.find_tab(&tab).is_none(), "closed");

    // Nothing changed: it just closes, no step of its own.
    let last = undoable(&h);
    reopen(&mut h);
    click_tab_close(&mut h, &tab);
    h.run_steps(3);
    assert!(h.state().dock.find_tab(&tab).is_none(), "closed");
    assert_eq!(undoable(&h), last, "nothing to set back");

    // The tab's close button with text typed and its field not left yet: the press
    // takes the keyboard from the field, which sets its text, and that is
    // set back too.
    reopen(&mut h);
    type_tag(&mut h, "_Z");
    click_tab_close(&mut h, &tab);
    h.run_steps(3);
    assert!(h.state().dock.find_tab(&tab).is_none(), "closed");
    assert_eq!(tag(&mut h), format!("{undone}_Y"), "what was typed is not kept");

    // The window's own close button, with a 2DA of unsaved changes among
    // its tabs: the 2DA asks, the window stays, and what was changed in
    // the Properties is still their Cancel's to set back.
    let table = ResKey::parse("mine", ResType::TWODA).unwrap();
    let data = Some(b"2DA V2.0\n\n  A\n0 one\n".to_vec());
    let made = mg_edit::Edit::SetResource { key: table, data };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("2DA", vec![made])));
    reopen(&mut h);
    h.get_by_label("Plot").click();
    h.run_steps(3);
    let tried = field(&mut h, &key).integer("Plot");
    let id = mg_ui::table_view::open_in_module(h.state_mut(), table).unwrap();
    h.run_steps(4);
    let dock = &mut h.state_mut().dock;
    let at = dock.find_tab(&Tab::Table(id)).unwrap();
    dock.remove_tab(at);
    let window = dock.find_tab(&tab).unwrap().node_path();
    dock.set_focused_node_and_surface(window);
    dock.push_to_focused_leaf(Tab::Table(id));
    h.run_steps(3);
    let doc = h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap();
    doc.edit.set(0, 0, Some("two".into())).unwrap();
    h.run_steps(2);
    click_window_close(&mut h, &tab);
    h.run_steps(4);
    assert!(h.state().dock.find_tab(&tab).is_some(), "the window stays");
    assert_eq!(field(&mut h, &key).integer("Plot"), tried, "nothing set back");
    h.get_by_label("Don't Save").click();
    h.run_steps(4);
    assert!(h.state().dock.find_tab(&Tab::Table(id)).is_none(), "the 2DA closed");
    h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
    h.run_steps(3);
    h.get_by_label("Cancel").click();
    h.run_steps(4);
    assert_ne!(field(&mut h, &key).integer("Plot"), tried, "its Cancel sets it back");
}

/// Properties tried on an item to see what it would cost (a builder,
/// 2026-11-04): Cancel sets back those added, changed and removed, with
/// the stored cost, and the cost and level shown are as they were, as
/// Aurora's Cancel does (captured, `edit-copy-cancel/`: Total Cost 30 to
/// 434 with Attack Bonus +1, back to 30).
#[test]
fn an_item_s_properties_tried_are_set_back_by_cancel() {
    let Some((mut h, key)) = blueprint_harness("nw_wswmls002", "sword_try", ResType::UTI) else {
        return;
    };
    let tab = Tab::Blueprint(key);
    let props =
        |h: &mut Harness<'_, Moonglow>| field(h, &key).list("PropertiesList").unwrap().to_vec();
    // What the General page shows (Total Cost, Required Level and Lore
    // among it).
    let shown = |h: &mut Harness<'_, Moonglow>| {
        page(h, "General");
        h.run();
        let label = egui_kittest::kittest::by().role(egui::accesskit::Role::Label);
        let values = h.query_all(label).filter_map(|n| n.accesskit_node().value());
        values.collect::<Vec<_>>()
    };
    let add = |h: &mut Harness<'_, Moonglow>, kind: &str| {
        h.get_all_by_label(kind).next().unwrap().scroll_to_me();
        h.run();
        h.get_all_by_label(kind).next().unwrap().click();
        h.run();
        // (Under the list, below the window's edge until scrolled to.)
        in_page(h, "Properties").get_by_label("Add").scroll_to_me();
        settle(h);
        in_page(h, "Properties").get_by_label("Add").click();
        h.run();
    };
    h.run();
    // Keen added and kept (OK): the item has two properties.
    page(&mut h, "Properties");
    h.run();
    add(&mut h, "Keen");
    h.get_by_label("OK").click();
    h.run_steps(3);
    assert!(h.state().dock.find_tab(&tab).is_none());
    h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
    h.run_steps(3);
    let before = field(&mut h, &key);
    assert_eq!(before.list("PropertiesList").map_or(0, <[_]>::len), 2, "Enhancement and Keen");
    let was_shown = shown(&mut h);
    // Tried: Keen removed, the Enhancement +1 made +3, Attack Bonus added.
    page(&mut h, "Properties");
    h.run();
    // (The item's properties are under the ones to add, below the
    // window's edge until it is scrolled: the page's part in sight ends
    // there. The wheel over their heading scrolls the window.)
    let assigned = |h: &mut Harness<'_, Moonglow>, name: &str| {
        let bottom = |h: &Harness<'_, Moonglow>| {
            h.get_all_by_label_contains(name).last().unwrap().rect().bottom()
        };
        let deadline = std::time::Instant::now() + SETTLE_TIME;
        while bottom(h) > in_page(h, "Properties").rect().bottom() - 8.0 {
            assert!(std::time::Instant::now() < deadline, "{name} comes into sight");
            h.hover_at(h.get_by_label("Assigned Properties").rect().center());
            h.event(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -40.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: egui::Modifiers::NONE,
            });
            h.run_steps(2);
        }
        h.get_all_by_label_contains(name).last().unwrap().click();
        h.run();
    };
    assigned(&mut h, "Keen");
    h.get_by_label("Remove").click();
    h.run();
    assigned(&mut h, "Enhancement Bonus");
    h.get_by_value("+1").scroll_to_me();
    h.run();
    h.get_by_value("+1").click();
    h.run();
    h.get_by_label("+3").click();
    h.run();
    // (The page brought back to its top, the properties to add.)
    page(&mut h, "Properties");
    settle(&mut h);
    add(&mut h, "Attack Bonus");
    let tried = props(&mut h);
    assert_eq!(tried.len(), 2);
    assert_eq!(tried[0].integer("CostValue"), Some(3), "{tried:?}");
    assert_ne!(field(&mut h, &key).integer("Cost"), before.integer("Cost"), "it costs more");
    assert_ne!(shown(&mut h), was_shown, "and shows it");
    // Cancel: as it was, stored and shown.
    h.get_by_label("Cancel").click();
    h.run_steps(3);
    assert!(h.state().dock.find_tab(&tab).is_none(), "closed");
    let now = field(&mut h, &key);
    assert_eq!(now.list("PropertiesList"), before.list("PropertiesList"), "the properties");
    assert_eq!(now.integer("Cost"), before.integer("Cost"), "the cost");
    assert_eq!(now, before, "the item as it was");
    h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
    h.run_steps(3);
    assert_eq!(shown(&mut h), was_shown, "shown as it was");
}

/// The same with "Closing a window cancels its changes" on and the tab's
/// The close button (Aurora's close button drops them too, captured): a property added,
/// with its cost, set back; Undo brings it back.
#[test]
fn an_item_s_properties_tried_are_set_back_by_its_close_when_asked() {
    let Some((mut h, key)) = blueprint_harness("nw_wswmls002", "sword_close", ResType::UTI) else {
        return;
    };
    h.state_mut().settings.close_cancels = true;
    let tab = Tab::Blueprint(key);
    h.run();
    let before = field(&mut h, &key);
    page(&mut h, "Properties");
    h.run();
    h.get_all_by_label("Attack Bonus").next().unwrap().scroll_to_me();
    h.run();
    h.get_all_by_label("Attack Bonus").next().unwrap().click();
    h.run();
    in_page(&h, "Properties").get_by_label("Add").click();
    h.run();
    let tried = field(&mut h, &key);
    assert_ne!(tried.list("PropertiesList"), before.list("PropertiesList"), "added");
    assert_ne!(tried.integer("Cost"), before.integer("Cost"), "it costs more");
    click_tab_close(&mut h, &tab);
    h.run_steps(3);
    assert!(h.state().dock.find_tab(&tab).is_none(), "closed");
    assert_eq!(field(&mut h, &key), before, "the item as it was, its cost too");
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.run_steps(2);
    assert_eq!(field(&mut h, &key), tried, "Undo brings it back");
}

/// A text field typed in whose page is left other than by a press of
/// the pointer (a page asked for from elsewhere) keeps the keyboard and
/// what is typed: on the window's one scroll (M4's U9) the page with the
/// keyboard stays drawn wherever the scroll goes, so nothing typed is
/// lost (one page at a time, the page went away and set its text as it
/// went). The window's Cancel drops what was typed and closes it.
#[test]
fn cancel_sets_back_text_set_as_its_page_went() {
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "chest_held", ResType::UTP) else {
        return;
    };
    h.run();
    let tag = |h: &mut Harness<'_, Moonglow>| {
        String::from_utf8_lossy(field(h, &key).string("Tag").unwrap_or_default()).into_owned()
    };
    let original = tag(&mut h);
    let is = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
        n.role() == egui::accesskit::Role::TextInput && n.value().as_deref() == Some(&*original)
    };
    let at = h.get(egui_kittest::kittest::by().predicate(is)).rect().center();
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(2);
    h.key_press(egui::Key::End);
    h.event(egui::Event::Text("_K".into()));
    h.run_steps(2);
    // The page changes with the field still holding the keyboard.
    h.state_mut().blueprint_pages.insert((key, mg_edit::GffPath::root()), "Lock");
    h.run_steps(3);
    let lock = page_row(&h, "Lock").unwrap().accesskit_node().toggled();
    assert_eq!(lock, Some(egui::accesskit::Toggled::True), "the Lock page at the top");
    let typed = format!("{original}_K");
    let field_now = (h.get_all_by_value(&typed))
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::TextInput)
        .expect("the field, what is typed in it");
    assert!(field_now.accesskit_node().is_focused(), "the field keeps the keyboard");
    assert_eq!(tag(&mut h), original, "and what is typed, not yet set");
    h.get_by_label("Cancel").click();
    h.run_steps(4);
    assert_eq!(tag(&mut h), original, "and set back by Cancel");
    assert!(h.state().dock.find_tab(&Tab::Blueprint(key)).is_none(), "closed");
}

/// The faction editor's Cancel after a removal: the factions are as they
/// were, and the objects the removal renumbered are numbered back, as
/// they are now: what was changed in them meanwhile stays (they were set
/// back whole, and took it back with them).
#[test]
fn a_faction_s_removal_cancelled_numbers_its_objects_back() {
    use mg_module::factions::Factions;
    let dir = mg_testkit::scratch_dir("ui-faction-cancel");
    let path = sample_module(&dir);
    let mut m = Module::open(&path).unwrap();
    let mut f = Factions::of_module(&m);
    let guards = f.add("Guards", true, 1);
    let thieves = f.add("Thieves", true, 1);
    m.set_gff(ResKey::parse("repute", ResType::FAC).unwrap(), &f.to_gff()).unwrap();
    let thief = ResKey::parse("thief", ResType::UTC).unwrap();
    let mut g = mg_gff::Gff::new(*b"UTC ");
    g.root.set("Tag", mg_gff::Value::String(b"THIEF".to_vec()));
    g.root.set("FactionID", mg_gff::Value::Word(thieves as u16));
    m.set_gff(thief, &g).unwrap();
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    close_tab(&mut app, &Tab::ModuleProperties);
    let mut h = harness(app, 1200.0, 900.0);
    h.run();
    let thief_now = |h: &mut Harness<'_, Moonglow>| {
        let root = h.state_mut().ws.as_mut().unwrap().doc(&thief).unwrap().root.clone();
        (root.integer("FactionID"), root.string("Tag").map(<[u8]>::to_vec))
    };
    let factions =
        |app: &Moonglow| Factions::of_module(&app.ws.as_ref().unwrap().module).factions.len();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Factions));
    settle(&mut h);
    // (The factions are the Outliner's, M4's U22: in the editor's window,
    // folded to its strip at this width; its button opens it, Guards'
    // row clicked.)
    h.get_by_label(mg_ui::OUTLINER).click();
    settle(&mut h);
    crate::conversation_outliner::outliner_row(&h, "Guards").expect("Guards' row").click();
    settle(&mut h);
    assert_eq!(h.state().faction_view.selected, guards, "Guards chosen");
    h.get_by_label("Remove Faction").click();
    h.run_steps(3);
    assert_eq!(factions(h.state()), 6, "Guards removed");
    assert_eq!(thief_now(&mut h).0, Some(i64::from(guards)), "the thieves renumbered");
    // The thief changed elsewhere meanwhile.
    let elsewhere = mg_edit::Edit::SetField {
        key: thief,
        path: mg_edit::GffPath::root(),
        label: "Tag".into(),
        value: Some(mg_gff::Value::String(b"THIEF_2".to_vec())),
    };
    let elsewhere = mg_edit::Command::new("Elsewhere", vec![elsewhere]);
    h.state_mut().actions.push(mg_ui::Action::Apply(elsewhere));
    h.run_steps(3);
    h.get_by_label("Cancel").click();
    h.run_steps(4);
    assert!(h.state().dock.find_tab(&Tab::Factions).is_none(), "closed");
    assert_eq!(factions(h.state()), 7, "Guards are back");
    assert_eq!(
        thief_now(&mut h),
        (Some(i64::from(thieves)), Some(b"THIEF_2".to_vec())),
        "the thief numbered back, its change kept"
    );
}

/// A faction an object was given a moment ago, the object not yet written
/// into the module (open, its change in its document), is in use and is
/// not removed (the review's V19: its users were asked of the module
/// before the open documents were written into it, none was found, and
/// the object was left with the number of the faction that moved into the
/// removed one's place).
#[test]
fn a_faction_an_open_object_was_just_given_is_not_removed() {
    use mg_module::factions::Factions;
    let dir = mg_testkit::scratch_dir("ui-faction-in-use-unsaved");
    let path = sample_module(&dir);
    let mut m = Module::open(&path).unwrap();
    let mut f = Factions::of_module(&m);
    let guards = f.add("Guards", true, 1);
    f.add("Thieves", true, 1);
    m.set_gff(ResKey::parse("repute", ResType::FAC).unwrap(), &f.to_gff()).unwrap();
    let thief = ResKey::parse("thief", ResType::UTC).unwrap();
    let mut g = mg_gff::Gff::new(*b"UTC ");
    g.root.set("FactionID", mg_gff::Value::Word(1));
    m.set_gff(thief, &g).unwrap();
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    close_tab(&mut app, &Tab::ModuleProperties);
    let mut h = harness(app, 1200.0, 900.0);
    h.run();
    let joins = mg_edit::Edit::SetField {
        key: thief,
        path: mg_edit::GffPath::root(),
        label: "FactionID".into(),
        value: Some(mg_gff::Value::Word(guards as u16)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Joins", vec![joins])));
    h.run_steps(3);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Factions));
    settle(&mut h);
    // (The factions are the Outliner's, M4's U22: in the editor's window,
    // folded to its strip at this width; its button opens it, Guards'
    // row clicked.)
    h.get_by_label(mg_ui::OUTLINER).click();
    settle(&mut h);
    crate::conversation_outliner::outliner_row(&h, "Guards").expect("Guards' row").click();
    settle(&mut h);
    assert_eq!(h.state().faction_view.selected, guards, "Guards chosen");
    h.get_by_label("Remove Faction").click();
    h.run_steps(3);
    let module = &h.state().ws.as_ref().unwrap().module;
    assert_eq!(Factions::of_module(module).factions.len(), 7, "Guards are not removed");
    let said = h.state().log.entries.iter().any(|e| e.1.contains("Guards is used by thief.utc"));
    assert!(said, "{:?}", h.state().log.entries);
    let root = h.state_mut().ws.as_mut().unwrap().doc(&thief).unwrap().root.clone();
    assert_eq!(root.integer("FactionID"), Some(i64::from(guards)));
}

/// Module Properties' and the journal's fields are a blueprint's
/// (`blueprint::Form`): the module's tag and a category's take 32
/// characters as typed; the XP slider dragged back to where it began
/// changes nothing (it added an empty step); the module's tag typed and
/// its page gone with the field holding the keyboard is set, and
/// Cancel sets it back.
#[test]
fn module_properties_and_the_journal_fields_are_a_form_s() {
    let dir = mg_testkit::scratch_dir("ui-ifo-form");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = harness(app, 1200.0, 900.0);
    h.run_steps(3);
    let info = ResKey::parse("module", ResType::IFO).unwrap();
    let root = |h: &mut Harness<'_, Moonglow>| {
        h.state_mut().ws.as_mut().unwrap().doc(&info).unwrap().root.clone()
    };
    let tag = |h: &mut Harness<'_, Moonglow>| {
        String::from_utf8_lossy(root(h).string("Mod_Tag").unwrap_or_default()).into_owned()
    };
    // (The field on the row of the label "Tag": the module's name may
    // read the same.)
    let click_field = |h: &mut Harness<'_, Moonglow>, value: &str| {
        let row = h.get_all_by_label("Tag").last().unwrap().rect().center().y;
        let is = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
            n.role() == egui::accesskit::Role::TextInput && n.value().as_deref() == Some(value)
        };
        let at = (h.query_all(egui_kittest::kittest::by().predicate(is)))
            .map(|n| n.rect().center())
            .find(|c| (c.y - row).abs() < 8.0)
            .expect("the tag's field");
        h.hover_at(at);
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        h.run_steps(2);
        h.key_press(egui::Key::End);
    };
    // The tag: 32 characters at most, as typed.
    click_field(&mut h, "SAMPLE");
    h.event(egui::Event::Text("_".repeat(40)));
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert_eq!(tag(&mut h).chars().count(), 32, "{}", tag(&mut h));
    // Typed, and another page brought to the top with the field holding
    // the keyboard: the field's page stays drawn on the one scroll (M4's
    // U9), the keyboard and what is typed with it; Cancel drops what is
    // typed and sets back the rest.
    let long = tag(&mut h);
    click_field(&mut h, &long);
    h.key_press(egui::Key::Home);
    h.key_press(egui::Key::Delete);
    h.run_steps(2);
    h.state_mut().module_page = mg_ui::module_props::Page::Description;
    h.run_steps(3);
    assert_eq!(h.state().module_page, mg_ui::module_props::Page::Description, "at the top");
    assert!(h.ctx.memory(|m| m.focused().is_some()), "the field keeps the keyboard");
    assert_eq!(tag(&mut h).chars().count(), 32, "what is typed not yet set");
    h.get_by_label("Cancel").click();
    h.run_steps(4);
    assert_eq!(tag(&mut h), "SAMPLE", "set back");

    // The XP slider dragged away and back: no change, no step. (First
    // set by a press where the drag is to begin and end: the value there.)
    h.state_mut().module_page = mg_ui::module_props::Page::Advanced;
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::ModuleProperties));
    h.run_steps(4);
    let steps =
        |h: &Harness<'_, Moonglow>| h.state().ws.as_ref().unwrap().can_undo().map(str::to_owned);
    let slider = h.get_by_role(egui::accesskit::Role::Slider).rect();
    let along = |x: f32| egui::pos2(slider.left() + slider.width() * x, slider.center().y);
    let at = along(0.3);
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    h.run_steps(1);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(3);
    let before = (steps(&h), root(&mut h).integer("Mod_XPScale"));
    assert_eq!(before.0.as_deref(), Some("Experience scale"), "set by the press");
    press(&h, at, true, egui::Modifiers::NONE);
    h.run_steps(1);
    for x in [0.5, 0.9, 0.3] {
        h.hover_at(along(x));
        h.run_steps(1);
    }
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(3);
    assert_eq!(root(&mut h).integer("Mod_XPScale"), before.1, "where it began");
    assert_eq!(steps(&h), before.0);
    h.state_mut().ws.as_mut().unwrap().undo().unwrap();
    assert_ne!(root(&mut h).integer("Mod_XPScale"), before.1, "one Undo takes the press back");

    // A journal category's tag: 32 characters too.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Journal));
    h.run_steps(4);
    h.get_all_by_label("Add").last().unwrap().click();
    h.run_steps(4);
    let jrl = ResKey::parse("module", ResType::JRL).unwrap();
    let cat_tag = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let cats = ws.doc(&jrl).unwrap().root.list("Categories").unwrap_or(&[]).to_vec();
        String::from_utf8_lossy(cats[0].string("Tag").unwrap_or_default()).into_owned()
    };
    let was = cat_tag(&mut h);
    click_field(&mut h, &was);
    h.event(egui::Event::Text("x".repeat(40)));
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert_eq!(cat_tag(&mut h).chars().count(), 32, "{}", cat_tag(&mut h));
}

/// The editors of files saved when asked have OK and Cancel as the 2DA
/// editor's: OK saves and closes; Cancel asks about what is unsaved and,
/// with Don't Save, closes with it dropped. A script (its text into the
/// module), the talk table, a hak (saved where it is asked) and a
/// tileset; the raw fields view's Cancel is a Properties window's.
#[test]
fn the_file_editors_ok_saves_and_cancel_drops() {
    use mg_module::talk::{Source, Table};
    let dir = mg_testkit::scratch_dir("ui-file-editors-ok-cancel");
    let path = sample_module(&dir);
    let script = ResKey::parse("hello", ResType::NSS).unwrap();
    let mut m = Module::open(&path).unwrap();
    m.set(script, b"void main()\n{\n}\n".to_vec());
    m.save().unwrap();
    let (hak, set) = (dir.join("mine.hak"), dir.join("zzz01.set"));
    let dialogs = NoDialogs { save: vec![set.clone(), hak.clone()], ..Default::default() };
    let mut app = Moonglow::new(None, Box::new(dialogs));
    app.settings.no_last_area = true;
    app.open_module(&path);
    close_tab(&mut app, &Tab::ModuleProperties);
    let mut h = harness(app, 1200.0, 900.0);
    h.run();
    let open = |h: &mut Harness<'_, Moonglow>, tab: Tab| {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(tab));
        h.run_steps(4);
    };
    let press = |h: &mut Harness<'_, Moonglow>, label: &str| {
        h.get_all_by_label(label).last().unwrap().click();
        h.run_steps(4);
    };
    let type_code = |h: &mut Harness<'_, Moonglow>, text: &str| {
        let code = egui_kittest::kittest::by().role(egui::accesskit::Role::MultilineTextInput);
        h.get(code).click();
        h.run_steps(2);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::End);
        h.event(egui::Event::Text(text.into()));
        h.run_steps(2);
    };
    let text = |h: &mut Harness<'_, Moonglow>| {
        let data = h.state().ws.as_ref().unwrap().module.get(&script).unwrap().to_vec();
        String::from_utf8_lossy(&data).into_owned()
    };

    // A script: OK puts its text into the module and closes it.
    open(&mut h, Tab::Script(script));
    type_code(&mut h, "// kept\n");
    press(&mut h, "OK");
    assert!(h.state().dock.find_tab(&Tab::Script(script)).is_none(), "closed by OK");
    assert!(text(&mut h).contains("// kept"), "saved into the module: {}", text(&mut h));
    // Cancel asks; Don't Save drops what was typed.
    open(&mut h, Tab::Script(script));
    type_code(&mut h, "// dropped\n");
    press(&mut h, "Cancel");
    assert!(h.query_by_label("Save changes to hello.nss?").is_some(), "asked");
    press(&mut h, "Don't Save");
    assert!(h.state().dock.find_tab(&Tab::Script(script)).is_none(), "closed by Cancel");
    assert!(!text(&mut h).contains("// dropped"));
    open(&mut h, Tab::Script(script));
    let code = egui_kittest::kittest::by().role(egui::accesskit::Role::MultilineTextInput);
    let shown = h.get(code).accesskit_node().value().unwrap_or_default();
    assert!(!shown.contains("// dropped"), "opened again, as the module has it: {shown}");
    press(&mut h, "Cancel");
    assert!(h.state().dock.find_tab(&Tab::Script(script)).is_none(), "nothing to ask: closed");

    // The talk table: a line added; Cancel, Don't Save: not written.
    let file = dir.join("words.tlk");
    let mut table = Table::create("words", &dir, mg_core::Language::ENGLISH, false);
    table.source = Source::File(file.clone());
    table.save().unwrap();
    let written = std::fs::read(&file).unwrap();
    h.state_mut().talk = Some(table);
    h.state_mut().talk_view.outside = true;
    open(&mut h, Tab::TalkTable);
    press(&mut h, "Add Line");
    assert!(h.state().talk.as_ref().unwrap().is_dirty());
    press(&mut h, "Cancel");
    press(&mut h, "Don't Save");
    assert!(h.state().dock.find_tab(&Tab::TalkTable).is_none());
    assert!(h.state().talk.as_ref().is_none_or(|t| !t.is_dirty()), "dropped");
    assert_eq!(std::fs::read(&file).unwrap(), written, "the file as it was");

    // A new hak: OK asks where, saves it there and closes.
    mg_ui::hak_view::new_hak(h.state_mut());
    h.run_steps(4);
    let tab = Tab::Hak(h.state().haks[0].id);
    press(&mut h, "OK");
    assert!(hak.is_file(), "saved where it was asked");
    assert!(h.state().dock.find_tab(&tab).is_none() && h.state().haks.is_empty(), "closed");

    // A tileset: a terrain added; Cancel, Don't Save: the file as it was.
    mg_ui::tileset_view::new_tileset(h.state_mut());
    h.run_steps(4);
    let made = std::fs::read(&set).unwrap();
    let tab = Tab::Tileset(h.state().tilesets[0].id);
    h.get_by_label("Terrains and Crossers").click();
    h.run_steps(2);
    h.state_mut().tilesets[0].new_type = "Grass".into();
    h.run_steps(2);
    press(&mut h, "Add Terrain");
    press(&mut h, "Cancel");
    press(&mut h, "Don't Save");
    assert!(h.state().dock.find_tab(&tab).is_none() && h.state().tilesets.is_empty(), "closed");
    assert_eq!(std::fs::read(&set).unwrap(), made, "not saved");
}

/// The raw fields view's OK and Cancel are a Properties window's: Cancel
/// sets back what was typed in it.
#[test]
fn the_raw_fields_view_s_cancel_sets_back_its_change() {
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "chest_raw", ResType::UTP) else {
        return;
    };
    h.state_mut().actions.push(mg_ui::Action::CloseTab(Tab::Blueprint(key)));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Gff(key)));
    h.run_steps(4);
    let tag = |h: &mut Harness<'_, Moonglow>| {
        String::from_utf8_lossy(field(h, &key).string("Tag").unwrap_or_default()).into_owned()
    };
    let original = tag(&mut h);
    let is = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
        n.role() == egui::accesskit::Role::TextInput && n.value().as_deref() == Some(&*original)
    };
    let at = h.get(egui_kittest::kittest::by().predicate(is)).rect().center();
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(2);
    h.key_press(egui::Key::End);
    h.event(egui::Event::Text("_R".into()));
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert_eq!(tag(&mut h), format!("{original}_R"), "set");
    h.get_by_label("Cancel").click();
    h.run_steps(4);
    assert_eq!(tag(&mut h), original, "set back");
    assert!(h.state().dock.find_tab(&Tab::Gff(key)).is_none(), "closed");
    // Its tab's close button, with "Closing a window cancels its changes": the same.
    h.state_mut().settings.close_cancels = true;
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Gff(key)));
    h.run_steps(4);
    let at = h.get(egui_kittest::kittest::by().predicate(is)).rect().center();
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(2);
    h.key_press(egui::Key::End);
    h.event(egui::Event::Text("_S".into()));
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert_eq!(tag(&mut h), format!("{original}_S"), "set");
    click_tab_close(&mut h, &Tab::Gff(key));
    h.run_steps(4);
    assert_eq!(tag(&mut h), original, "set back by its close button");
    assert!(h.state().dock.find_tab(&Tab::Gff(key)).is_none(), "closed");
}

/// The other editors have OK and Cancel too: Cancel sets back what the
/// window changed (a file it made is gone again), and closes it.
#[test]
fn the_editors_cancel_sets_back_what_they_changed() {
    editors_set_back(false);
}

/// With Options' "Closing a window cancels its changes" on, each editor's
/// tab's close button does as its Cancel (Aurora's close button does): the journal,
/// a conversation, the factions, Area and Module Properties. A 2DA's close button
/// asks about its unsaved changes, as without it.
#[test]
fn the_editors_closed_set_back_what_they_changed_when_asked() {
    editors_set_back(true);
}

/// [`the_editors_cancel_sets_back_what_they_changed`], by Cancel or, with
/// `close`, by the tab's close button with "Closing a window cancels its changes".
fn editors_set_back(close: bool) {
    use mg_module::dialog::{Parent, add_node, new_dialog};
    let dir = mg_testkit::scratch_dir(if close { "ui-editors-close" } else { "ui-editors-cancel" });
    let path = sample_module(&dir);
    let talk = ResKey::parse("talk", ResType::DLG).unwrap();
    let mut g = new_dialog();
    add_node(&mut g, Parent::Root, "Hello there.");
    let mut m = Module::open(&path).unwrap();
    m.set_gff(talk, &g).unwrap();
    m.set(ResKey::parse("mine", ResType::TWODA).unwrap(), b"2DA V2.0\n\n  A\n0 one\n".to_vec());
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.settings.close_cancels = close;
    app.open_module(&path);
    // (One window with OK and Cancel at a time.)
    close_tab(&mut app, &Tab::ModuleProperties);
    let mut h = harness(app, 1200.0, 900.0);
    h.run();
    let open = |h: &mut Harness<'_, Moonglow>, tab: Tab| {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(tab));
        h.run_steps(4);
    };
    let cancel = |h: &mut Harness<'_, Moonglow>, tab: &Tab| {
        if close {
            click_tab_close(h, tab);
        } else {
            h.get_by_label("Cancel").click();
        }
        h.run_steps(4);
        assert!(h.state().dock.find_tab(tab).is_none(), "{tab:?} closed");
    };
    let undoable =
        |h: &Harness<'_, Moonglow>| h.state().ws.as_ref().unwrap().can_undo().map(str::to_owned);

    // The journal: a category added makes module.jrl; Cancel takes the
    // file away again.
    let jrl = ResKey::parse("module", ResType::JRL).unwrap();
    let has = |h: &mut Harness<'_, Moonglow>, key: &ResKey| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.flush().unwrap();
        ws.module.contains(key)
    };
    let had_journal = has(&mut h, &jrl);
    open(&mut h, Tab::Journal);
    h.get_by_label("Add").click();
    h.run_steps(3);
    assert!(has(&mut h, &jrl));
    cancel(&mut h, &Tab::Journal);
    assert_eq!(has(&mut h, &jrl), had_journal, "as it was");
    assert_eq!(undoable(&h).as_deref(), Some("Cancel Changes"));

    // A conversation: a line deleted, and back.
    let lines = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let g = ws.doc(&talk).unwrap();
        (
            g.root.list("EntryList").map_or(0, <[_]>::len),
            g.root.list("StartingList").map_or(0, <[_]>::len),
        )
    };
    open(&mut h, Tab::Dialog(talk));
    assert_eq!(lines(&mut h), (1, 1));
    h.get_by_label_contains("Hello there.").click();
    h.run_steps(2);
    h.get_by_label("Delete").click();
    h.run_steps(3);
    assert_eq!(lines(&mut h).1, 0);
    cancel(&mut h, &Tab::Dialog(talk));
    assert_eq!(lines(&mut h), (1, 1), "the line is back");

    // Factions: one added (repute.fac made), and gone.
    let factions =
        |app: &Moonglow| mg_module::factions::Factions::of_module(&app.ws.as_ref().unwrap().module);
    open(&mut h, Tab::Factions);
    h.get_by_label("Add Faction…").click();
    h.run();
    h.state_mut().faction_view.adding.as_mut().unwrap().name = "Guards".into();
    h.run();
    h.get_all_by_label("OK").last().unwrap().click();
    h.run_steps(3);
    assert_eq!(factions(h.state()).factions.len(), 6);
    cancel(&mut h, &Tab::Factions);
    assert_eq!(factions(h.state()).factions.len(), 5, "the faction is gone");

    // Area Properties: a box ticked, and unticked; OK keeps it.
    let area = ResRef::from_str("start").unwrap();
    let are = ResKey::new(area, ResType::ARE);
    let night = |h: &mut Harness<'_, Moonglow>| {
        h.state_mut().ws.as_mut().unwrap().doc(&are).unwrap().root.integer("IsNight")
    };
    let was = night(&mut h);
    open(&mut h, Tab::AreaProperties(area));
    h.get_by_label("Visual").click();
    h.run_steps(2);
    h.get_by_label("Always Dark").click();
    h.run_steps(3);
    assert_ne!(night(&mut h), was);
    cancel(&mut h, &Tab::AreaProperties(area));
    assert_eq!(night(&mut h), was, "as it was");
    open(&mut h, Tab::AreaProperties(area));
    h.get_by_label("Visual").click();
    h.run_steps(2);
    h.get_by_label("Always Dark").click();
    h.run_steps(3);
    h.get_by_label("OK").click();
    h.run_steps(4);
    assert_ne!(night(&mut h), was, "kept");
    assert!(h.state().dock.find_tab(&Tab::AreaProperties(area)).is_none());

    // Module Properties: its tag typed in, and Cancel pressed with the
    // field not left yet.
    let info = ResKey::parse("module", ResType::IFO).unwrap();
    let module_tag = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let root = &ws.doc(&info).unwrap().root;
        String::from_utf8_lossy(root.string("Mod_Tag").unwrap_or_default()).into_owned()
    };
    open(&mut h, Tab::ModuleProperties);
    let is = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
        n.role() == egui::accesskit::Role::TextInput && n.value().as_deref() == Some("SAMPLE")
    };
    let at = h.get(egui_kittest::kittest::by().predicate(is)).rect().center();
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(2);
    h.key_press(egui::Key::End);
    h.event(egui::Event::Text("_X".into()));
    h.run_steps(2);
    page(&mut h, "Basic");
    h.run_steps(3);
    assert_eq!(module_tag(&mut h), "SAMPLE_X");
    cancel(&mut h, &Tab::ModuleProperties);
    assert_eq!(module_tag(&mut h), "SAMPLE", "as it was");
    assert_eq!(undoable(&h).as_deref(), Some("Cancel Changes"));

    // A 2DA is saved when asked: OK saves it; Cancel closes it as last
    // saved, after the question its window's close asks of unsaved work.
    let mine = ResKey::parse("mine", ResType::TWODA).unwrap();
    let cell = |h: &Harness<'_, Moonglow>| {
        let data = h.state().ws.as_ref().unwrap().module.get(&mine).unwrap().to_vec();
        mg_2da::TwoDa::parse(&data, mg_core::Codepage::default())
            .unwrap()
            .get(0, "A")
            .map(str::to_string)
    };
    for (press, kept) in [("Cancel", "one"), ("OK", "two")] {
        let id = mg_ui::table_view::open_in_module(h.state_mut(), mine).unwrap();
        h.run_steps(4);
        let doc = h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap();
        doc.edit.set(0, 0, Some("two".into())).unwrap();
        h.run_steps(2);
        if close && press == "Cancel" {
            click_tab_close(&mut h, &Tab::Table(id));
        } else {
            h.get_by_label(press).click();
        }
        h.run_steps(4);
        if press == "Cancel" {
            h.get_by_label("Don't Save").click();
            h.run_steps(4);
        }
        assert!(h.state().dock.find_tab(&Tab::Table(id)).is_none(), "closed by {press}");
        assert!(h.state().tables.is_empty());
        assert_eq!(cell(&h).as_deref(), Some(kept), "{press}");
    }
}

/// The same in the other windows: Module Properties' description, typed
/// in, is kept when another of its pages is clicked.
#[test]
fn text_typed_in_module_properties_is_kept_when_its_page_is_left() {
    let dir = mg_testkit::scratch_dir("ui-ifo-typed");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = harness(app, 1200.0, 800.0);
    h.run_steps(3);
    page(&mut h, "Description");
    h.run_steps(3);
    let memo = egui_kittest::kittest::by().role(egui::accesskit::Role::MultilineTextInput);
    let at = h.get(memo.clone()).rect().center();
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run_steps(2);
    h.event(egui::Event::Text("A quiet valley. ".into()));
    h.run_steps(2);
    let described = |h: &mut Harness<'_, Moonglow>| {
        let ifo = ResKey::parse("module", ResType::IFO).unwrap();
        let root = h.state_mut().ws.as_mut().unwrap().doc(&ifo).unwrap().root.clone();
        let text = root.locstring("Mod_Description").cloned().unwrap_or_default();
        text.strings.iter().any(|(_, t)| String::from_utf8_lossy(t).contains("A quiet valley. "))
    };
    assert!(!described(&mut h), "not set while it is typed");
    // (A click as the pointer makes one: pressed, then let go a frame on.)
    let basic = h.get_by_label("Basic").rect().center();
    h.hover_at(basic);
    press(&h, basic, true, egui::Modifiers::NONE);
    h.run_steps(1);
    press(&h, basic, false, egui::Modifiers::NONE);
    h.run_steps(4);
    assert!(h.query(memo.clone()).is_none(), "the other page is shown");
    assert!(described(&mut h), "what was typed is kept");

    // And when a key does it: Save, with more typed in and the field not
    // left, saves that too; then the key that closes the tab keeps it.
    let type_more = |h: &mut Harness<'_, Moonglow>, text: &str| {
        page(h, "Description");
        h.run_steps(3);
        let at = h.get(memo.clone()).rect().center();
        h.hover_at(at);
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        h.run_steps(2);
        h.event(egui::Event::Text(text.into()));
        h.run_steps(2);
    };
    let has = |h: &mut Harness<'_, Moonglow>, text: &str| {
        let ifo = ResKey::parse("module", ResType::IFO).unwrap();
        let root = h.state_mut().ws.as_mut().unwrap().doc(&ifo).unwrap().root.clone();
        let d = root.locstring("Mod_Description").cloned().unwrap_or_default();
        d.strings.iter().any(|(_, t)| String::from_utf8_lossy(t).contains(text))
    };
    type_more(&mut h, "Saved by a key. ");
    assert!(!has(&mut h, "Saved by a key. "));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::S);
    h.run_steps(5);
    assert!(has(&mut h, "Saved by a key. "));
    assert!(!h.state().ws.as_ref().unwrap().is_modified(), "and saved with it");
    type_more(&mut h, "Closed by a key. ");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::W);
    h.run_steps(5);
    assert!(h.state().dock.find_tab(&Tab::ModuleProperties).is_none(), "the tab is closed");
    assert!(has(&mut h, "Closed by a key. "));
}

/// A long dropdown opens at the one chosen, not at its top, and whole:
/// what was typed in its Filter field the last time is gone.
#[test]
fn a_dropdown_opens_at_what_is_chosen() {
    let Some((mut h, _)) = blueprint_harness("plc_chest1", "chest_opens_at", ResType::UTP) else {
        return;
    };
    h.run();
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let appearance = |h: &Harness<'_, Moonglow>| {
        h.query_all(combo.clone())
            .find(|n| n.accesskit_node().value().is_some_and(|v| v.starts_with("Chest")))
            .map(|n| (n.rect().center(), n.accesskit_node().value().unwrap()))
            .expect("the Appearance Type dropdown")
    };
    let (at, chosen) = appearance(&h);
    let open = |h: &mut Harness<'_, Moonglow>| {
        h.hover_at(at);
        press(h, at, true, egui::Modifiers::NONE);
        press(h, at, false, egui::Modifiers::NONE);
        h.run();
    };
    open(&mut h);
    // The chosen row is in the list's window, a little under its Filter
    // field (the list has hundreds of rows before "Chest").
    let hint = list_filter;
    let in_sight = |h: &Harness<'_, Moonglow>| {
        let top = h.get(egui_kittest::kittest::by().predicate(hint)).rect().bottom();
        let row = h
            .query_all_by_label(&chosen)
            .map(|n| n.rect().center().y)
            .find(|y| *y > top)
            .expect("the chosen row");
        assert!(row - top < 260.0, "the chosen row is {} under the Filter field", row - top);
    };
    in_sight(&h);
    // Filtered to something else and left; opened again, it is whole.
    type_into_hint(&mut h, "Filter", "Armoire");
    h.key_press(egui::Key::Escape);
    h.run();
    if h.query(egui_kittest::kittest::by().predicate(hint)).is_some() {
        // (Escape went to the field: a click outside closes the list.)
        let away = egui::pos2(5.0, 5.0);
        h.hover_at(away);
        press(&h, away, true, egui::Modifiers::NONE);
        press(&h, away, false, egui::Modifiers::NONE);
        h.run();
    }
    open(&mut h);
    in_sight(&h);
}

/// A long dropdown, left open, keeps its width from the first frame it
/// is drawn: its rows grew wider frame after frame until the list reached
/// the window's right edge (a builder's report, Area Properties › Audio ›
/// Ambient Sound, Day). Narrowing it with its Filter field leaves it so.
#[test]
fn an_open_dropdown_keeps_its_width() {
    let Some((mut h, _)) = blueprint_harness("plc_chest1", "chest_width", ResType::UTP) else {
        return;
    };
    h.run();
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let (at, chosen) = h
        .query_all(combo)
        .find(|n| n.accesskit_node().value().is_some_and(|v| v.starts_with("Chest")))
        .map(|n| (n.rect().center(), n.accesskit_node().value().unwrap()))
        .expect("the Appearance Type dropdown");
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    // (Measured from the first frame that draws it: `run` would step past
    // a frame that grew.)
    h.step();
    let hint = list_filter;
    // The Filter field's width, and a row's (its highlight) under it.
    let widths = |h: &Harness<'_, Moonglow>, row: &str| {
        let filter = h.get(egui_kittest::kittest::by().predicate(hint)).rect();
        let under = |r: &egui::Rect| r.top() > filter.bottom() && r.left() >= filter.left() - 1.0;
        let row = h.query_all_by_label(row).map(|n| n.rect()).find(under).expect("the row");
        (filter.width(), row.width())
    };
    let first = widths(&h, &chosen);
    let mut seen = vec![first];
    for i in 0..300 {
        // (The pointer moving over the list, as a builder's does.)
        h.hover_at(egui::pos2(at.x + (i % 7) as f32, at.y + 60.0));
        h.step();
        seen.push(widths(&h, &chosen));
    }
    assert!(seen.iter().all(|w| *w == first), "the list keeps its width: {seen:?}");
    // Narrowed to a few: as wide as before.
    type_into_hint(&mut h, "Filter", "Armoire");
    let input = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
        n.role() == egui::accesskit::Role::TextInput && n.value().as_deref() == Some("Armoire")
    };
    let filter = h.get(egui_kittest::kittest::by().predicate(input)).rect();
    // (The field and its clear button, now that something is typed.)
    let clear = h.get_by_label("Clear").rect();
    let across = clear.right() - filter.left();
    assert!(
        (across - first.0).abs() <= 2.0,
        "the list keeps its width, narrowed: {across} {first:?}"
    );
    // (Its rows still within it: with no scroll bar now, as wide as it.)
    let row = h.get_all_by_label_contains("Armoire").next().unwrap().rect();
    assert!(row.right() <= clear.right() + 1.0, "{row:?} within the list beside {clear:?}");
}

/// A dropdown with a Filter field stays open while the field is clicked
/// and typed in, and closes when a choice is made.
#[test]
fn a_dropdown_s_filter_field_can_be_typed_in() {
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "chest_filter", ResType::UTP) else {
        return;
    };
    h.run();
    let before = field(&mut h, &key).integer("Appearance").unwrap();
    // The Appearance Type dropdown: it shows "Chest".
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let appearance = |h: &Harness<'_, Moonglow>| {
        h.query_all(combo.clone())
            .find(|n| n.accesskit_node().value().is_some_and(|v| v.starts_with("Chest")))
            .map(|n| n.rect().center())
            .expect("the Appearance Type dropdown")
    };
    let at = appearance(&h);
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run();
    // Its Filter field, clicked and typed in: the list narrows, still open.
    type_into_hint(&mut h, "Filter", "Armoire");
    let found = h.query_all_by_label_contains("Armoire").count();
    assert!(found > 0, "the dropdown is still open, and filtered");
    assert!(h.query_by_label("Altar").is_none(), "what doesn't match is left out");
    // Escape clears what is typed, the list still open; Escape again
    // closes it, the appearance as it was.
    let hint = list_filter;
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.query(egui_kittest::kittest::by().predicate(hint)).is_some(), "open");
    assert!(h.query_all_by_label("Altar").next().is_some(), "every row again");
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.query(egui_kittest::kittest::by().predicate(hint)).is_none(), "closed");
    assert_eq!(field(&mut h, &key).integer("Appearance"), Some(before));
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    press(&h, at, false, egui::Modifiers::NONE);
    h.run();
    type_into_hint(&mut h, "Filter", "Armoire");
    // A choice closes it and sets the appearance.
    h.get_all_by_label_contains("Armoire").next().unwrap().click();
    h.run();
    assert_ne!(field(&mut h, &key).integer("Appearance"), Some(before));
    assert!(h.query(egui_kittest::kittest::by().predicate(hint)).is_none(), "closed");
    // A placeable still opens with the whole list.
    assert!(h.query_by_label("Clear Appearance Filter").is_none());
    click_pos(&h, at);
    settle(&mut h);
    h.get(egui_kittest::kittest::by().predicate(list_filter));
}

/// A list opened in the raw fields view lays out the items in sight and
/// those opened (an area's thousands of placeables were a header each,
/// every frame: the review of November 2026, D24): the first are there,
/// the last is not until the list is scrolled to it, and an item opened
/// stays as it is.
#[test]
fn a_list_in_the_raw_fields_view_lays_out_the_items_in_sight() {
    let dir = mg_testkit::scratch_dir("ui-raw-fields-list");
    let path = sample_module(&dir);
    let key = ResKey::parse("start", ResType::GIT).unwrap();
    let mut m = Module::open(&path).unwrap();
    let mut git = Gff::new(*b"GIT ");
    let items: Vec<mg_gff::Struct> = (0..800)
        .map(|i| {
            let mut p = mg_gff::Struct::new(9);
            p.set("Tag", mg_gff::Value::String(format!("CHEST_{i:03}").into_bytes()));
            p
        })
        .collect();
    git.root.set("Placeable List", mg_gff::Value::List(items));
    m.set_gff(key, &git).unwrap();
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = harness(app, 1100.0, 760.0);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Gff(key)));
    settle(&mut h);
    h.get_by_label("800 items").click();
    settle(&mut h);
    h.get_by_label("[0] struct 9");
    let laid_out = h.query_all_by_label_contains("] struct 9").count();
    assert!((1..300).contains(&laid_out), "{laid_out} of 800 laid out");
    assert!(h.query_by_label("[799] struct 9").is_none(), "out of sight");
    // One opened shows its fields, and the list goes on under it.
    h.get_by_label("[1] struct 9").click();
    settle(&mut h);
    let is =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::TextInput;
    assert!(h.query_all_by_value("CHEST_001").any(|n| is(&n)), "its Tag shown");
    h.get_by_label("[2] struct 9");
    // Scrolled to its end: the last item.
    let over = h.get_by_label("[2] struct 9").rect().center();
    h.hover_at(over);
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -1_000_000.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    let deadline = std::time::Instant::now() + SETTLE_TIME;
    while h.query_by_label("[799] struct 9").is_none() {
        assert!(std::time::Instant::now() < deadline, "the list scrolls to its end");
        h.step();
    }
    assert!(h.query_by_label("[0] struct 9").is_none());
}

/// The raw fields view showed a localized string's English text and
/// wrote what was typed into the language edited: with another language
/// chosen, the box went back to the English as if the edit were refused,
/// and clearing it took the other language's text away (the review of
/// November 2026, D14). It shows the text it writes.
#[test]
fn the_raw_fields_view_shows_the_language_it_writes() {
    use mg_core::{Gender, Language};
    let dir = mg_testkit::scratch_dir("ui-raw-fields-language");
    let path = sample_module(&dir);
    let key = ResKey::parse("guard", ResType::UTC).unwrap();
    let mut m = Module::open(&path).unwrap();
    let mut utc = Gff::new(*b"UTC ");
    let mut name = LocString::from_text(Language::ENGLISH, Gender::Male, "Guard");
    name.set(Language::FRENCH, Gender::Male, b"Garde".to_vec());
    utc.root.set("FirstName", mg_gff::Value::LocString(name));
    m.set_gff(key, &utc).unwrap();
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = harness(app, 1100.0, 760.0);
    mg_ui::set_edit_language(Language::FRENCH);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Gff(key)));
    settle(&mut h);
    let texts = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let name = ws.doc(&key).unwrap().root.locstring("FirstName").cloned().unwrap();
        let text = |l| name.text(l, Gender::Male).map(std::borrow::Cow::into_owned);
        (text(Language::ENGLISH), text(Language::FRENCH))
    };
    let field = |h: &Harness<'_, Moonglow>, value: &str| {
        let is = |n: &egui_kittest::Node<'_>| {
            n.accesskit_node().role() == egui::accesskit::Role::TextInput
        };
        h.query_all_by_value(value).find(is).map(|n| n.rect().center())
    };
    assert!(field(&h, "Guard").is_none(), "not the English text");
    let at = field(&h, "Garde").expect("the text in the language edited");
    click_pos(&h, at);
    h.run();
    h.key_press(egui::Key::End);
    h.event(egui::Event::Text("s".into()));
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    mg_ui::set_edit_language(Language::ENGLISH);
    assert_eq!(texts(&mut h), (Some("Guard".into()), Some("Gardes".into())));
}

#[test]
fn text_is_edited_in_the_chosen_language() {
    use mg_core::{Gender, Language};
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_german", ResType::UTC)
    else {
        return;
    };
    // Options › Language: German (the UI thread's; this test's own).
    mg_ui::set_edit_language(Language::GERMAN);
    h.run();
    let english = |h: &mut Harness<'_, Moonglow>| {
        field(h, &key)
            .locstring("FirstName")
            .and_then(|l| l.text(Language::ENGLISH, Gender::Male).map(std::borrow::Cow::into_owned))
    };
    let before = english(&mut h);
    assert!(h.query_by_label_contains("(German)").is_some());
    h.get_all_by_label("Random Name").next().unwrap().click();
    h.run();
    mg_ui::set_edit_language(Language::ENGLISH);
    let name = field(&mut h, &key).locstring("FirstName").cloned().unwrap();
    assert!(name.text(Language::GERMAN, Gender::Male).is_some(), "{name:?}");
    assert_eq!(english(&mut h), before);
}

#[test]
fn enter_does_what_a_dialog_s_main_button_does() {
    let root = mg_testkit::corpus!();
    let app = game_app(&root, None);
    let mut h = window_harness(app);
    h.run();
    let is_input =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::TextInput;
    // Enter on Cancel presses Cancel, not Create.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::N);
    h.run();
    h.get_by_label("Cancel").focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(h.state().ws.is_none() && h.state().wizard.is_none(), "cancelled");
    // A name typed, then Enter: the module, as Create makes it.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::N);
    h.run();
    h.get_all_by_value("module000").find(is_input).expect("the name field").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_all_by_value("module000").find(is_input).unwrap().type_text("moonglowTEST");
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(h.state().ws.is_some(), "{:?}", h.state().log.entries);
    assert!(h.state().log.entries.iter().any(|(_, m)| m == "Created module moonglowTEST"));
}

#[test]
fn dialogs_open_with_their_main_field_ready_to_type_in() {
    let root = mg_testkit::corpus!();
    let app = game_app(&root, None);
    let mut h = window_harness(app);
    h.run();
    // New Module: typed straight away, no click, the name is replaced...
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::N);
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.event(egui::Event::Text("Typed".into()));
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(h.state().log.entries.iter().any(|(_, m)| m == "Created module Typed"));
    // ...and the Area Wizard that follows takes its name the same way.
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.event(egui::Event::Text("Glade".into()));
    h.run();
    let is_input =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::TextInput;
    assert!(h.get_all_by_value("Glade").any(|n| is_input(&n)), "the area's name typed in");
}

/// A number field dragged left and right changes its number (a builder
/// found the drag did nothing: the value was read again from the file each
/// frame of it).
#[test]
fn a_number_field_is_dragged_to_a_new_value() {
    let Some((mut h, key)) = blueprint_harness("nw_door_ttr_01", "door_drag", ResType::UTD) else {
        return;
    };
    h.run();
    page(&mut h, "Lock");
    h.run();
    let was = field(&mut h, &key).integer("OpenLockDC").unwrap();
    let spin =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::SpinButton;
    let at = h.get_all_by_value(&was.to_string()).find(spin).expect("the DC field").rect().center();
    h.hover_at(at);
    press(&h, at, true, egui::Modifiers::NONE);
    for k in 1..=8 {
        h.hover_at(at + egui::vec2(5.0 * k as f32, 0.0));
        h.run_steps(1);
    }
    press(&h, at + egui::vec2(40.0, 0.0), false, egui::Modifiers::NONE);
    h.run_steps(3);
    let now = field(&mut h, &key).integer("OpenLockDC").unwrap();
    assert!(now > was, "dragged from {was} to {now}");
    // One command for the whole drag.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert_eq!(field(&mut h, &key).integer("OpenLockDC"), Some(was));
}

/// The arrow keys step through a list of choices once it is clicked, as
/// in Aurora: here a placeable's Appearance.
#[test]
fn arrow_keys_step_through_a_list_of_choices() {
    let Some((mut h, key)) = blueprint_harness("plc_chest1", "arrow_copy", ResType::UTP) else {
        return;
    };
    h.run();
    let appearance = |h: &mut Harness<'_, Moonglow>| field(h, &key).integer("Appearance");
    let before = appearance(&mut h);
    let combo = egui::accesskit::Role::ComboBox;
    h.get_all_by_role(combo)
        .find(|n| n.accesskit_node().value().as_deref() == Some("Chest"))
        .expect("the Appearance list")
        .click();
    h.run();
    h.key_press(egui::Key::ArrowDown);
    h.run();
    let after = appearance(&mut h);
    assert_ne!(after, before, "the next appearance");
    h.key_press(egui::Key::ArrowUp);
    h.run();
    assert_eq!(appearance(&mut h), before, "and back");
    // The pointer resting on the list's box shows the chosen one's picture.
    h.key_press(egui::Key::Escape);
    h.run();
    let pictures = |h: &Harness<'_, Moonglow>| {
        h.query_all_by_role(egui::accesskit::Role::Image).count()
            + h.query_all_by_label("(no picture)").count()
    };
    let without = pictures(&h);
    let at = h
        .get_all_by_role(combo)
        .find(|n| n.accesskit_node().value().as_deref() == Some("Chest"))
        .unwrap()
        .rect()
        .center();
    h.hover_at(at);
    h.run_steps(90);
    assert_eq!(pictures(&h), without + 1, "the chosen appearance's picture");
}

/// The lists outside the blueprint editors take the arrow keys as theirs
/// do once clicked (GitHub issue 7): the area's toolbar (Fade Geometry,
/// Snap, Turn), without the camera moving, and Area Properties' (a
/// table's rows, and the grass's surface material).
/// Area Properties' Cancel sets back the sound or music it changed, not
/// the area's others with it (they are one struct of its GIT): the music
/// changed elsewhere meanwhile stays.
#[test]
fn area_properties_cancel_sets_back_its_sound_alone() {
    let Some((mut h, area)) = area_ui_harness("area-audio-cancel") else { return };
    h.run_steps(3);
    let git = ResKey::new(area, ResType::GIT);
    let props = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&git).unwrap().root.child("AreaProperties").unwrap().clone()
    };
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::AreaProperties(area)));
    h.run_steps(5);
    h.get_by_label("Area Properties pages").get_by_label("Audio").click();
    h.run_steps(3);
    let eax = |h: &mut Harness<'_, Moonglow>| props(h).integer("EnvAudio");
    let was = eax(&mut h);
    let line = h.get_by_label("Environmental Audio Effects").rect().center().y;
    let combo = egui::accesskit::Role::ComboBox;
    h.get_all_by_role(combo).find(|n| (n.rect().center().y - line).abs() < 6.0).unwrap().click();
    h.run_steps(2);
    h.key_press(egui::Key::ArrowDown);
    h.run_steps(2);
    if eax(&mut h) == was {
        h.key_press(egui::Key::ArrowUp);
        h.run_steps(2);
    }
    assert_ne!(eax(&mut h), was, "changed in the window");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    // The music, changed elsewhere.
    let music = props(&mut h).integer("MusicDay").unwrap_or(0) + 1;
    let elsewhere = mg_edit::Edit::SetField {
        key: git,
        path: mg_edit::GffPath::root().field("AreaProperties"),
        label: "MusicDay".into(),
        value: Some(mg_gff::Value::Int(music as i32)),
    };
    let elsewhere = mg_edit::Command::new("Elsewhere", vec![elsewhere]);
    h.state_mut().actions.push(mg_ui::Action::Apply(elsewhere));
    h.run_steps(3);
    h.get_by_label("Cancel").click();
    h.run_steps(4);
    assert!(h.state().dock.find_tab(&Tab::AreaProperties(area)).is_none(), "closed");
    assert_eq!(eax(&mut h), was, "the audio environment is set back");
    assert_eq!(props(&mut h).integer("MusicDay"), Some(music), "the music stays");
}

/// Area Properties' music delay is in seconds, as Aurora shows it, and the
/// GIT's MusicDelay in milliseconds, as the game reads it (El Grillo's
/// report): 90000 shows as 90, a step up stores 91000. Moonglow up to
/// 5.6.0 showed the milliseconds and stored what was typed.
#[test]
fn the_music_delay_is_shown_in_seconds_and_stored_in_milliseconds() {
    let Some((mut h, area)) = area_ui_harness("area-music-delay") else { return };
    h.run_steps(3);
    let git = ResKey::new(area, ResType::GIT);
    let delay = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&git).unwrap().root.child("AreaProperties").unwrap().integer("MusicDelay")
    };
    let set = mg_edit::Edit::SetField {
        key: git,
        path: mg_edit::GffPath::root().field("AreaProperties"),
        label: "MusicDelay".into(),
        value: Some(mg_gff::Value::Int(90000)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Set", vec![set])));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::AreaProperties(area)));
    h.run_steps(5);
    h.get_by_label("Area Properties pages").get_by_label("Audio").click();
    h.run_steps(3);
    assert!(h.query_by_value("90").is_some(), "90 s shown");
    assert!(h.query_by_value("90000").is_none());
    let up = h.get_by_label("Music, Playing Delay: One More").rect().center();
    h.hover_at(up);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: up,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    assert_eq!(delay(&mut h), Some(91000), "a second more, in milliseconds");
}

#[test]
fn arrow_keys_step_through_the_area_s_lists() {
    use mg_area::grass::{AreaGrass, GrassOverride};
    let Some((mut h, area)) = area_harness("area-list-arrows") else { return };
    h.run_steps(3);
    // (The area header's lists by their names, Fade Geometry's in its
    // Lighting popover, opened for it.)
    let click = |h: &mut Harness<'_, Moonglow>, name: &str| {
        let node = area_tool(h, name);
        assert_eq!(node.accesskit_node().role(), egui::accesskit::Role::ComboBox, "{name}");
        node.click();
        h.run_steps(2);
    };
    let key = |h: &mut Harness<'_, Moonglow>, key: egui::Key| {
        h.key_press(key);
        h.run_steps(2);
    };
    let camera = |h: &Harness<'_, Moonglow>| h.state().area_views[&area].orbit;
    let before = camera(&h);
    click(&mut h, "Fade Geometry");
    key(&mut h, egui::Key::ArrowDown);
    assert_eq!(h.state().settings.fade_geometry, 1, "the next, while working on objects");
    key(&mut h, egui::Key::Escape);
    close_area_popover(&mut h);
    click(&mut h, "Snap Grid");
    key(&mut h, egui::Key::ArrowDown);
    assert_eq!(h.state().settings.snapping.grid, 200, "the next after 1 m");
    key(&mut h, egui::Key::Escape);
    click(&mut h, "Snap Angle");
    key(&mut h, egui::Key::ArrowDown);
    key(&mut h, egui::Key::ArrowDown);
    assert_eq!(h.state().settings.snapping.angle, 90, "two after 15°");
    key(&mut h, egui::Key::ArrowUp);
    assert_eq!(h.state().settings.snapping.angle, 45);
    let s = h.state().settings.snapping;
    assert!(!s.grid_on && !s.angle_on, "a value chosen leaves snapping off");
    key(&mut h, egui::Key::Escape);
    assert_eq!(camera(&h), before, "the arrows were the lists', not the camera's");

    // Area Properties › Audio: a table's rows (soundeax.2da).
    let git = ResKey::new(area, ResType::GIT);
    let props = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&git).unwrap().root.child("AreaProperties").unwrap().clone()
    };
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::AreaProperties(area)));
    h.run_steps(5);
    h.get_by_label("Area Properties pages").get_by_label("Audio").click();
    h.run_steps(3);
    let eax = |h: &mut Harness<'_, Moonglow>| props(h).integer("EnvAudio");
    let was = eax(&mut h);
    let line = h.get_by_label("Environmental Audio Effects").rect().center().y;
    h.get_all_by_role(egui::accesskit::Role::ComboBox)
        .find(|n| (n.rect().center().y - line).abs() < 6.0)
        .unwrap()
        .click();
    h.run_steps(2);
    // (The area's may be the last row: then Up is the one to try.)
    key(&mut h, egui::Key::ArrowDown);
    if eax(&mut h) == was {
        key(&mut h, egui::Key::ArrowUp);
    }
    assert_ne!(eax(&mut h), was, "another audio environment");
    key(&mut h, egui::Key::Escape);

    // Area Properties › Grass: the surface material of the area's own.
    let root = h.state_mut().ws.as_mut().unwrap().doc(&git).unwrap().root.clone();
    let edits = mg_area::grass::set_override(git, &root, &GrassOverride::new(1, None));
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Grass", edits)));
    h.run_steps(2);
    h.get_all_by_label("Grass").last().unwrap().click();
    h.run_steps(3);
    let material = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        AreaGrass::read(&ws.doc(&git).unwrap().root).overrides[0].material
    };
    assert_eq!(material(&mut h), 1);
    h.get_all_by_role(egui::accesskit::Role::ComboBox)
        .find(|n| n.accesskit_node().value().as_deref() == Some("Dirt (1)"))
        .expect("the list showing \"Dirt (1)\"")
        .click();
    h.run_steps(2);
    key(&mut h, egui::Key::ArrowDown);
    if material(&mut h) == 1 {
        key(&mut h, egui::Key::ArrowUp);
    }
    assert_ne!(material(&mut h), 1, "another surface material");
}

/// A list of choices, shown in a combo box as `from`, clicked: then Down
/// (and `back`: Up) steps through it, and the box shows `to`.
fn arrow_step_list(h: &mut Harness<'_, Moonglow>, from: &str, to: &str) {
    let combo = egui::accesskit::Role::ComboBox;
    let value = |h: &Harness<'_, Moonglow>, v: &str| {
        h.query_all_by_role(combo).any(|n| n.accesskit_node().value().as_deref() == Some(v))
    };
    h.get_all_by_role(combo)
        .find(|n| n.accesskit_node().value().as_deref() == Some(from))
        .unwrap_or_else(|| panic!("the list showing {from:?}"))
        .click();
    h.run_steps(4);
    h.key_press(egui::Key::ArrowDown);
    h.run_steps(2);
    let shown: Vec<_> =
        h.query_all_by_role(combo).filter_map(|n| n.accesskit_node().value()).collect();
    assert!(value(h, to), "Down chose {to:?} after {from:?}: {shown:?}");
    h.key_press(egui::Key::ArrowUp);
    h.run_steps(2);
    assert!(value(h, from), "and Up {from:?} again");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
}

/// The area's dialogs' lists take the arrow keys once clicked: Resize
/// Area's edges, Find Instance's area, Edit Areas Together's tileset and
/// flags.
#[test]
fn arrow_keys_step_through_the_area_dialogs_lists() {
    let Some((mut h, area)) = area_ui_harness("area-dialog-arrows") else { return };
    h.run_steps(3);
    let menu = |h: &mut Harness<'_, Moonglow>, item: &str| {
        h.get_by_label("Edit").click();
        h.run_steps(2);
        h.get_by_label(item).click();
        h.run_steps(6);
    };
    menu(&mut h, "Resize Area…");
    arrow_step_list(&mut h, "North and east", "East and south");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    h.state_mut().resize_area = None;
    h.run_steps(2);

    menu(&mut h, "Find Instance…");
    let combo = egui::accesskit::Role::ComboBox;
    h.get_all_by_role(combo)
        .find(|n| n.accesskit_node().value().as_deref() == Some("(all areas)"))
        .expect("Find Instance's area")
        .click();
    h.run_steps(2);
    h.key_press(egui::Key::ArrowDown);
    h.run_steps(2);
    let found = |h: &Harness<'_, Moonglow>| h.state().find_instance.as_ref().unwrap().area;
    assert_eq!(found(&h), Some(area), "the area, after all areas");
    h.key_press(egui::Key::ArrowUp);
    h.run_steps(2);
    assert_eq!(found(&h), None);
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    h.state_mut().find_instance = None;
    h.run_steps(2);

    menu(&mut h, "Edit Areas Together…");
    arrow_step_list(&mut h, "Above or under ground", "Underground");
    let any = h
        .get_all_by_role(combo)
        .find(|n| n.accesskit_node().value().as_deref() == Some("Any"))
        .expect("the chooser's tileset");
    let tileset = any.rect().center();
    any.click();
    h.run_steps(2);
    h.key_press(egui::Key::ArrowDown);
    h.run_steps(2);
    let shown = h
        .get_all_by_role(combo)
        .find(|n| (n.rect().center().y - tileset.y).abs() < 4.0)
        .and_then(|n| n.accesskit_node().value());
    assert!(shown.as_deref().is_some_and(|v| v != "Any"), "a tileset, after any: {shown:?}");
}

/// The lists of the rest of the program take the arrow keys as the
/// blueprint editors' do (GitHub issue 7): here Options' Interface size and
/// Advanced Search's kinds and variable types.
#[test]
fn arrow_keys_step_through_every_window_s_lists() {
    let dir = mg_testkit::scratch_dir("ui-every-list-arrows");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.open_module(&path);
    let mut h = harness(app, 1200.0, 900.0);
    h.run();
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    h.run_steps(2);
    h.get_by_label("General").click();
    h.run_steps(2);
    let scale = h.state().options.as_ref().unwrap().ui_scale;
    let combo = egui::accesskit::Role::ComboBox;
    h.get_all_by_role(combo)
        .find(|n| n.accesskit_node().value().is_some_and(|v| v == format!("{scale}%")))
        .expect("Interface size")
        .click();
    h.run_steps(2);
    h.key_press(egui::Key::ArrowDown);
    h.run_steps(2);
    let now = h.state().options.as_ref().unwrap().ui_scale;
    assert!(now > scale, "a larger interface: {scale}% then {now}%");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    h.state_mut().options = None;
    h.run_steps(2);

    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::AdvancedSearch));
    h.run_steps(2);
    let kinds = mg_ui::search::Kind::ALL;
    arrow_step_list(&mut h, kinds[0].label(), kinds[1].label());
    h.state_mut().advanced_search.first.kind = mg_ui::search::Kind::Variable;
    h.run_steps(2);
    arrow_step_list(&mut h, "Any", mg_module::vars::VarType::ALL[0].name());
}

/// A creature's Alignment, a list of presets that is not a table's rows,
/// takes the arrow keys as the editor's other lists do.
#[test]
fn arrow_keys_step_through_a_creature_s_alignments() {
    let Some((mut h, key)) = blueprint_harness("nw_chicken", "align_arrows", ResType::UTC) else {
        return;
    };
    h.run();
    page(&mut h, "Classes");
    h.run_steps(2);
    let axes = |h: &mut Harness<'_, Moonglow>| {
        let s = field(h, &key);
        (s.integer("GoodEvil").unwrap(), s.integer("LawfulChaotic").unwrap())
    };
    // (Made a preset, so that the arrows step from it.)
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "Alignment",
        vec![
            mg_edit::Edit::SetField {
                key,
                path: mg_edit::GffPath::root(),
                label: "GoodEvil".into(),
                value: Some(mg_gff::Value::Byte(50)),
            },
            mg_edit::Edit::SetField {
                key,
                path: mg_edit::GffPath::root(),
                label: "LawfulChaotic".into(),
                value: Some(mg_gff::Value::Byte(50)),
            },
        ],
    )));
    h.run_steps(2);
    arrow_step_list(&mut h, "True Neutral", "Chaotic Neutral");
    assert_eq!(axes(&mut h), (50, 50), "True Neutral again");
}

/// Area Properties' Lighting Scheme, a grid of the schemes filled a column
/// at a time, takes the arrow keys once a scheme is clicked: Up and Down
/// down the columns, Left and Right to the column beside.
#[test]
fn arrow_keys_move_through_the_lighting_schemes() {
    let Some((mut h, area)) = area_ui_harness("scheme-arrows") else { return };
    h.run_steps(3);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::AreaProperties(area)));
    h.run_steps(5);
    h.get_all_by_label("Visual").last().unwrap().click();
    h.run_steps(3);
    let are = ResKey::new(area, ResType::ARE);
    let scheme = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&are).unwrap().root.integer("LightingScheme").unwrap_or(0)
    };
    let schemes = h
        .state()
        .game
        .as_ref()
        .unwrap()
        .choices(
            "environment",
            mg_rules::ChoiceColumns { name: Some("STRREF"), label: Some("LABEL") },
        )
        .unwrap();
    assert!(schemes.len() > 8, "the game's schemes");
    let key = |h: &mut Harness<'_, Moonglow>, key: egui::Key| {
        h.key_press(key);
        h.run_steps(3);
    };
    h.get_all_by_label(&schemes[0].text).last().unwrap().click();
    h.run_steps(3);
    assert_eq!(scheme(&mut h), schemes[0].row as i64);
    key(&mut h, egui::Key::ArrowDown);
    assert_eq!(scheme(&mut h), schemes[1].row as i64, "the next, below");
    key(&mut h, egui::Key::ArrowDown);
    assert_eq!(scheme(&mut h), schemes[2].row as i64, "and the next");
    key(&mut h, egui::Key::ArrowUp);
    assert_eq!(scheme(&mut h), schemes[1].row as i64);
    // To the column beside: as many on as a column holds.
    let column = |h: &Harness<'_, Moonglow>, text: &str| {
        h.get_all_by_label(text).last().unwrap().rect().left()
    };
    key(&mut h, egui::Key::ArrowRight);
    let beside = schemes.iter().position(|c| c.row as i64 == scheme(&mut h)).unwrap();
    assert!(beside > 1, "further on");
    assert!(
        column(&h, &schemes[beside].text) > column(&h, &schemes[1].text),
        "in the column to the right"
    );
    key(&mut h, egui::Key::ArrowLeft);
    assert_eq!(scheme(&mut h), schemes[1].row as i64, "and back");
}

/// The Filter fields find names case and accents aside, as the lists are
/// put in order (Sacha's report, October 2026): `arbol` finds `Árbol
/// viejo` in the module tree and the palette, and `ÁRMOIRE` a list's
/// Armoire.
#[test]
fn filters_find_names_case_and_accents_aside() {
    use mg_edit::{Command, Edit};
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let app = |name: &str| {
        let dir = mg_testkit::scratch_dir(name);
        let path = sample_module(&dir);
        let mut app = game_app(&root, None);
        app.open_module(&path);
        let game = app.game.as_deref().unwrap();
        let base =
            Gff::read(&game.resman.get_named("nw_waypoint001", ResType::UTW).unwrap()).unwrap();
        let edits = [("mg_wp_one", "Árbol viejo"), ("mg_wp_two", "Roble")]
            .map(|(resref, name)| {
                let key = ResKey::parse(resref, ResType::UTW).unwrap();
                let mut g = base.clone();
                g.root.set("TemplateResRef", mg_gff::Value::resref(key.resref));
                // (In the game's codepage.)
                let mut ls = LocString::default();
                ls.set_text(Language::ENGLISH, Gender::Male, name).unwrap();
                g.root.set("LocalizedName", mg_gff::Value::LocString(ls));
                g.root.set("PaletteID", mg_gff::Value::Byte(5));
                Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) }
            })
            .to_vec();
        app.ws.as_mut().unwrap().apply(Command::new("setup", edits)).unwrap();
        close_tab(&mut app, &Tab::ModuleProperties);
        app.palette_dock = false;
        // (The tree by name, Options › General.)
        app.settings.area_names = true;
        harness(app, 900.0, 700.0)
    };

    // The module tree's filter, its first text field.
    let mut h = app("ui-filter-accents-tree");
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    h.run();
    let field = egui::accesskit::Role::TextInput;
    h.get_all_by_role(field).next().unwrap().click();
    h.run();
    h.get_all_by_role(field).next().unwrap().type_text("arbol");
    h.run_steps(2);
    // Every row the filter leaves, from the tree's top to its foot (it
    // lays out only the rows in sight, so a row out of sight is not there
    // to be found or missed): Árbol among them, Roble not.
    let tree = tree_row(&h, "Module Properties").rect().center();
    let top = |h: &Harness<'_, Moonglow>| tree_row(h, "Module Properties").rect().top();
    let (mut found, mut was) = (false, f32::NAN);
    let deadline = std::time::Instant::now() + SETTLE_TIME;
    while top(&h) != was {
        assert!(std::time::Instant::now() < deadline, "the tree's foot is reached");
        assert!(h.query_by_label_contains("Roble").is_none(), "the filter leaves Roble out");
        found |= h.query_by_label_contains("Árbol viejo").is_some();
        was = top(&h);
        h.hover_at(tree);
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -40.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        settle(&mut h);
    }
    assert!(found, "the tree finds Árbol");

    // The palette's search.
    let mut h = app("ui-filter-accents-palette");
    show_palette(h.state_mut());
    h.state_mut().palette.kind = mg_module::palette::BlueprintKind::Waypoint;
    h.state_mut().palette.tiles = false;
    h.state_mut().palette.custom = true;
    h.run();
    h.state_mut().palette.filter = "ARBOL".into();
    h.run_steps(2);
    assert!(h.query_by_label_contains("Árbol viejo").is_some(), "the palette finds Árbol");
    assert!(h.query_by_label_contains("Roble").is_none());

    // A list of a table's rows (a placeable's Appearance).
    let Some((mut h, _)) = blueprint_harness("plc_chest1", "filter_accents", ResType::UTP) else {
        return;
    };
    h.run();
    h.get_all_by_role(egui::accesskit::Role::ComboBox)
        .find(|n| n.accesskit_node().value().as_deref() == Some("Chest"))
        .expect("the Appearance list")
        .click();
    h.run_steps(2);
    type_into_hint(&mut h, "Filter", "ÁRMOIRE");
    h.run_steps(2);
    assert!(h.query_by_label_contains("Armoire").is_some(), "the list finds Armoire");
}

/// Where a text has none in the language edited, its text in another
/// shows in its field, with the language named: in Module Properties and
/// in a blueprint's fields alike.
#[test]
fn text_in_another_language_shows_where_the_one_edited_has_none() {
    use mg_core::{Gender, Language, LocString};
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "bandit_text", ResType::UTC) else {
        return;
    };
    // The module's name and the bandit's first name, in English alone.
    let mut name = LocString::default();
    name.set(Language::ENGLISH, Gender::Male, b"Only English".to_vec());
    let ifo = ResKey::parse("module", ResType::IFO).unwrap();
    let edits = vec![
        mg_edit::Edit::SetField {
            key: ifo,
            path: mg_edit::GffPath::root(),
            label: "Mod_Name".into(),
            value: Some(mg_gff::Value::LocString(name.clone())),
        },
        mg_edit::Edit::SetField {
            key,
            path: mg_edit::GffPath::root(),
            label: "FirstName".into(),
            value: Some(mg_gff::Value::LocString(name)),
        },
    ];
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Setup", edits)));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::ModuleProperties));
    h.run_steps(4);
    // Edited in English: its own text, unmarked.
    let own = h.get_all_by_value("Only English").count();
    assert!(own >= 2, "both fields have it");
    assert_eq!(h.query_all_by_label("English").count(), 0);
    // Edited in German: the English text still shows, named as English.
    mg_ui::set_edit_language(Language::GERMAN);
    h.run_steps(3);
    let shown = h.get_all_by_value("Only English").count();
    let named = h.query_all_by_label("English").count();
    mg_ui::set_edit_language(Language::ENGLISH);
    assert_eq!((shown, named), (own, 2));
}

/// Escape in a text or number field of a Properties window is the
/// window's Cancel at once, as Aurora's is (watched in Creature
/// Properties): it closes, and what was typed is set back with the rest.
/// In a search field there (the Inventory page's Find) Escape is the
/// field's: it clears what is typed and the window stays; again, it
/// leaves the field; again, it is the window's Cancel.
#[test]
fn escape_in_a_field_is_the_window_s_cancel_but_in_a_search_field() {
    escape_in_a_field(Mode::Floating);
}

/// [`escape_in_a_field_is_the_window_s_cancel_but_in_a_search_field`]
/// where editors open as tabs (a new installation's): the Properties a
/// docked tab, Escape its Cancel as a window's (ruling R1), and a search
/// field's in it first.
#[test]
fn escape_in_a_field_is_the_tab_s_cancel_but_in_a_search_field_as_tabs() {
    escape_in_a_field(Mode::Tabs);
}

fn escape_in_a_field(mode: Mode) {
    let copy = if mode.tabs() { "esc_field_tabs" } else { "esc_field" };
    let Some((mut h, key)) = blueprint_harness_in(mode, "nw_chicken", copy, ResType::UTC, None)
    else {
        return;
    };
    let is_input =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::TextInput;
    let open = |h: &Harness<'_, Moonglow>| h.state().dock.find_tab(&Tab::Blueprint(key)).is_some();
    h.run();
    let main = h.state().dock.find_tab(&Tab::Blueprint(key)).unwrap().surface.is_main();
    assert_eq!(main, mode.tabs(), "a tab or a window");
    // A tag typed into: Escape closes the window, the tag set back.
    let tag = String::from_utf8_lossy(field(&mut h, &key).string("Tag").unwrap()).into_owned();
    h.get_all_by_value(&tag).find(is_input).expect("the tag's field").click();
    h.run();
    h.key_press(egui::Key::End);
    h.get_all_by_value(&tag).find(is_input).unwrap().type_text("X");
    h.run();
    h.key_press(egui::Key::Escape);
    h.run();
    h.run();
    assert!(!open(&h), "closed by the first Escape");
    let now = String::from_utf8_lossy(field(&mut h, &key).string("Tag").unwrap()).into_owned();
    assert_eq!(now, tag, "the tag set back");
    // A number typed into, on the Statistics page: the same.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
    h.run_steps(3);
    page(&mut h, "Statistics");
    h.run();
    let was = field(&mut h, &key).integer("Str").unwrap();
    h.get_all_by_value(&was.to_string()).next().expect("Strength's field").click();
    h.run();
    h.get_all_by_value(&was.to_string()).next().unwrap().type_text("12");
    h.run();
    h.key_press(egui::Key::Escape);
    h.run();
    h.run();
    assert!(!open(&h), "closed by the first Escape");
    assert_eq!(field(&mut h, &key).integer("Str"), Some(was), "Strength set back");
    // The Inventory page's Find: Escape clears it, and the window stays.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
    h.run_steps(3);
    page(&mut h, "Inventory");
    h.run();
    type_into_hint(&mut h, "Find", "torch");
    assert!(h.query_all_by_value("torch").next().is_some());
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(open(&h), "the window stays");
    assert!(h.query_all_by_value("torch").next().is_none(), "what was typed cleared");
    assert!(h.ctx.egui_wants_keyboard_input(), "still in the field");
    // Again: out of the field, the window still there; again, Cancel.
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(open(&h), "the window stays");
    assert!(!h.ctx.egui_wants_keyboard_input(), "out of the field");
    h.key_press(egui::Key::Escape);
    h.run();
    h.run();
    assert!(!open(&h));
}

/// The form widgets are the crate's to share (Moonglow Viewer's forms
/// held copies of them): a field label, a section heading and the PLT
/// color chooser, used from outside the crate, a color chosen by its
/// swatch's name.
#[test]
fn the_form_widgets_and_the_color_chooser_are_exported() {
    // A palette of 176 rows, each its own grey.
    let mut data = Vec::new();
    for row in 0..176u32 {
        for _ in 0..256 {
            data.extend_from_slice(&[row as u8, row as u8, row as u8, 255]);
        }
    }
    let palette = mg_image::Rgba { width: 256, height: 176, data };
    let mut h =
        Harness::builder().with_context_setup(mg_uikit::FieldLabels::install).build_ui_state(
            |ui, color: &mut u8| {
                mg_ui::widgets::install_fonts(ui.ctx());
                mg_ui::widgets::section_heading(ui, "Colors");
                // (A form's row: the label names the box beside it.)
                ui.horizontal(|ui| {
                    mg_ui::widgets::field_label(ui, "Cloth 1");
                    let pal = Some(&palette);
                    let picked =
                        mg_ui::widgets::palette_color(ui, "cloth1", pal, "Cloth 1", *color, None);
                    if let Some(c) = picked {
                        *color = c;
                    }
                });
            },
            3u8,
        );
    h.run();
    h.get_by_label("Colors");
    let combo = egui::accesskit::Role::ComboBox;
    (h.get_all_by_value("3").find(|n| n.accesskit_node().role() == combo)).unwrap().click();
    h.run();
    h.get_by_label("Cloth 1 175");
    h.get_by_label("Cloth 1 42").click();
    h.run();
    assert_eq!(*h.state(), 42);
}

/// The swatches alone, as Moonglow Viewer's own list draws them: the
/// game's 176, the one clicked handed back.
#[test]
fn the_palette_swatches_are_the_games_176() {
    let mut h = Harness::new_ui_state(
        |ui, picked: &mut Option<u8>| {
            let tones = |i: u8| [egui::Color32::from_gray(i); 4];
            *picked = mg_uikit::palette_swatches(ui, tones, "Cloth 1", 3, true).or(*picked);
        },
        None,
    );
    h.run();
    let listed: Vec<String> = (h.query_all_by(|n| n.role() == egui::accesskit::Role::Button))
        .filter_map(|n| n.accesskit_node().label())
        .collect();
    assert_eq!(listed, (0..176).map(|i| format!("Cloth 1 {i}")).collect::<Vec<_>>());
    h.get_by_label("Cloth 1 42").click();
    h.run();
    assert_eq!(*h.state(), Some(42));
}

/// A journal from a tool that leaves out fields at zero: a category's XP
/// and an entry's End set in the Journal Editor are written in their own
/// types, a DWORD and a WORD. The form took a field its struct lacked for
/// a BYTE unless the file's root had it, which a list's entry's are not:
/// 500 XP was stored as 255 (the review's B27).
#[test]
fn a_journal_field_its_file_lacks_is_written_in_its_own_type() {
    use mg_gff::{Struct, Value};
    let dir = mg_testkit::scratch_dir("ui-journal-field-types");
    let path = sample_module(&dir);
    let jrl = ResKey::parse("module", ResType::JRL).unwrap();
    let mut m = Module::open(&path).unwrap();
    let mut entry = Struct::new(0);
    entry.set("ID", Value::Dword(1));
    let mut category = Struct::new(0);
    category.set("Tag", Value::String(b"quest".to_vec()));
    category.set("EntryList", Value::List(vec![entry]));
    let mut g = Gff::new(*b"JRL ");
    g.root.set("Categories", Value::List(vec![category]));
    m.set(jrl, g.to_bytes().unwrap());
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    close_tab(&mut app, &Tab::ModuleProperties);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Journal));
    let mut h = harness(app, 1200.0, 900.0);
    h.run_steps(4);
    let category = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&jrl).unwrap().root.list("Categories").unwrap()[0].clone()
    };
    use mg_ui::journal_view::Node;
    h.state_mut().journal_view.selected = Some(Node::Category(0));
    h.run_steps(3);
    assert_eq!(category(&mut h).get("XP"), None);
    set_number(&h, &number_beside(&h, "XP", 0), 500.0);
    h.run_steps(3);
    assert_eq!(category(&mut h).get("XP"), Some(&Value::Dword(500)));
    h.state_mut().journal_view.selected = Some(Node::Entry(0, 0));
    h.run_steps(3);
    h.get_by_label("Finish category").click();
    h.run_steps(3);
    let entry = category(&mut h).list("EntryList").unwrap()[0].clone();
    assert_eq!(entry.get("End"), Some(&Value::Word(1)));
}

/// A right click (press and release) at `at`, the window then come to
/// rest.
pub(crate) fn right_click_at(h: &mut Harness<'_, Moonglow>, at: egui::Pos2) {
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    settle(h);
}

/// The open text menu's row `name` (`keys` beside it, as the menus show
/// them; "" for none): whether it is on, and where.
pub(crate) fn text_menu_row(
    h: &Harness<'_, Moonglow>,
    name: &str,
    keys: &str,
) -> Option<(bool, egui::Rect)> {
    let label = if keys.is_empty() { name.to_string() } else { format!("{name} {keys}") };
    let row = h.query_all_by_role_and_label(egui::accesskit::Role::Button, &label).next()?;
    Some((!row.accesskit_node().is_disabled(), row.rect()))
}

/// The text menu's rows this test looks for, on or off (`None`: not
/// there): Cut, Copy, Paste and Select All.
pub(crate) fn text_menu_rows(h: &Harness<'_, Moonglow>) -> [Option<bool>; 4] {
    [("Cut", "Ctrl+X"), ("Copy", "Ctrl+C"), ("Paste", "Ctrl+V"), ("Select All", "Ctrl+A")]
        .map(|(name, keys)| text_menu_row(h, name, keys).map(|(on, _)| on))
}

/// Clicks the open text menu's row `name`; the text copied as the
/// window comes to rest after it (each frame's, until it does), and
/// whether the clipboard was asked for.
pub(crate) fn choose_text_row(
    h: &mut Harness<'_, Moonglow>,
    name: &str,
    keys: &str,
) -> (Vec<String>, bool) {
    let (on, rect) = text_menu_row(h, name, keys).unwrap_or_else(|| panic!("no row {name}"));
    assert!(on, "{name} is on");
    // (Its events in one frame: kittest gives each queued event a frame of
    // its own, and `output` is the last frame's, which would lose the
    // click's own asking for the clipboard.)
    let at = rect.center();
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let input = h.input_mut();
    input.events.extend([egui::Event::PointerMoved(at), button(true), button(false)]);
    copied_until_rest(h)
}

/// The text copied in each frame until the window comes to rest, and
/// whether the clipboard was asked for.
pub(crate) fn copied_until_rest(h: &mut Harness<'_, Moonglow>) -> (Vec<String>, bool) {
    let (mut copied, mut asked) = (Vec::new(), false);
    let started = std::time::Instant::now();
    // (Frame by frame, each one's output read: the click's own frame, which
    // asks for the clipboard, and the next, where the field copies. At
    // least the few the queued events take, kittest giving each its own.)
    for step in 0.. {
        h.step();
        let out = h.output();
        copied.extend(out.platform_output.commands.iter().filter_map(|c| match c {
            egui::OutputCommand::CopyText(t) => Some(t.clone()),
            _ => None,
        }));
        asked |= (out.viewport_output.get(&egui::ViewportId::ROOT))
            .is_some_and(|v| v.commands.contains(&egui::ViewportCommand::RequestPaste));
        // (At rest as kittest's `run` takes it: no frame asked for at once.)
        let rest = (out.viewport_output.get(&egui::ViewportId::ROOT))
            .is_none_or(|v| v.repaint_delay != std::time::Duration::ZERO);
        if step >= 4 && rest && h.state().under_way().is_none() {
            break;
        }
        assert!(started.elapsed() < SETTLE_TIME, "the window never came to rest");
    }
    (copied, asked)
}

/// A text field's right-click menu (a builder's report, 5.2: no text field
/// offered Cut, Copy or Paste on a right click): the module's Tag in
/// Module Properties has Cut, Copy, Paste and Select All, each doing what
/// its keys do (and the field keeping the keys: a field that sets its text
/// when they leave it sets nothing until then), Cut and Copy off with
/// nothing selected; a right click in the selection keeps it, outside it
/// puts the caret there; Shift+F10 opens it with the keys; the module
/// tree's Filter (a search field) has it too.
#[test]
fn a_text_field_s_right_click_menu_cuts_copies_and_pastes() {
    let dir = mg_testkit::scratch_dir("ui-text-menu");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = window_harness(app);
    settle(&mut h);
    let is_input =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::TextInput;
    let field = |h: &Harness<'_, Moonglow>, text: &str| {
        h.query_all_by_value(text).find(is_input).map(|n| (n.rect(), n.accesskit_node().id()))
    };
    let tag = || ResKey::parse("module", ResType::IFO).unwrap();
    let saved = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&tag()).unwrap().root.read(&ifo::MOD_TAG).as_bytes().to_vec()
    };
    let (rect, _) = field(&h, "SAMPLE").expect("the tag's text field");
    // At rest, nothing: no menu.
    assert_eq!(text_menu_rows(&h), [None; 4]);
    // A right click on it: the menu, with nothing selected Cut and Copy
    // off.
    right_click_at(&mut h, rect.left_center() + egui::vec2(12.0, 0.0));
    assert_eq!(text_menu_rows(&h), [Some(false), Some(false), Some(true), Some(true)]);
    let focused = h.ctx.memory(|m| m.focused()).expect("the field has the keys");
    // Select All, then Copy: its text copied.
    choose_text_row(&mut h, "Select All", "Ctrl+A");
    assert_eq!(text_menu_rows(&h), [None; 4], "closed by its row");
    right_click_at(&mut h, rect.left_center() + egui::vec2(12.0, 0.0));
    assert_eq!(text_menu_rows(&h), [Some(true); 4], "in the selection: kept");
    assert_eq!(choose_text_row(&mut h, "Copy", "Ctrl+C"), (vec!["SAMPLE".to_string()], false));
    assert!(field(&h, "SAMPLE").is_some());
    // Cut: copied and taken out, the keys still the field's, nothing set
    // in the module until they leave it.
    right_click_at(&mut h, rect.left_center() + egui::vec2(12.0, 0.0));
    assert_eq!(choose_text_row(&mut h, "Cut", "Ctrl+X"), (vec!["SAMPLE".to_string()], false));
    assert!(field(&h, "SAMPLE").is_none(), "taken out");
    assert_eq!(h.ctx.memory(|m| m.focused()), Some(focused), "the keys kept");
    assert_eq!(saved(&mut h), b"SAMPLE", "set when the keys leave it");
    // Paste: the clipboard asked for, its text put in at the caret.
    right_click_at(&mut h, rect.left_center() + egui::vec2(12.0, 0.0));
    assert_eq!(text_menu_rows(&h), [Some(false), Some(false), Some(true), Some(true)]);
    assert_eq!(choose_text_row(&mut h, "Paste", "Ctrl+V"), (vec![], true));
    h.event(egui::Event::Paste("PASTED".into()));
    settle(&mut h);
    assert!(field(&h, "PASTED").is_some(), "pasted");
    h.key_press(egui::Key::Tab);
    settle(&mut h);
    assert_eq!(saved(&mut h), b"PASTED");
    // A right click outside the selection: the caret goes there.
    let (rect, id) = field(&h, "PASTED").unwrap();
    h.get(egui_kittest::kittest::by().predicate(|n| n.id() == id)).click();
    settle(&mut h);
    press_now(&mut h, egui::Modifiers::NONE, egui::Key::Home);
    for _ in 0..3 {
        press_now(&mut h, egui::Modifiers::SHIFT, egui::Key::ArrowRight);
    }
    let selection = |h: &Harness<'_, Moonglow>| {
        let id = h.ctx.memory(|m| m.focused()).unwrap();
        let r = egui::text_edit::TextEditState::load(&h.ctx, id)?.cursor.char_range()?;
        Some((usize::from(r.primary.index), usize::from(r.secondary.index)))
    };
    assert_eq!(selection(&h), Some((3, 0)), "\"PAS\" selected");
    right_click_at(&mut h, rect.right_center() - egui::vec2(4.0, 0.0));
    assert_eq!(selection(&h), Some((6, 6)), "past the text: the caret at its end");
    assert_eq!(text_menu_rows(&h), [Some(false), Some(false), Some(true), Some(true)]);
    // Escape closes the menu alone: the field keeps the keys.
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    assert_eq!(text_menu_rows(&h), [None; 4]);
    assert!(h.ctx.memory(|m| m.focused()).is_some(), "the keys kept");
    // Shift+F10: the menu, by the keys alone; Down and Enter choose.
    press_now(&mut h, egui::Modifiers::COMMAND, egui::Key::A);
    press_now(&mut h, egui::Modifiers::SHIFT, egui::Key::F10);
    settle(&mut h);
    assert_eq!(text_menu_rows(&h), [Some(true); 4], "opened by Shift+F10");
    h.key_press(egui::Key::ArrowDown);
    h.key_press(egui::Key::Enter);
    let (copied, _) = copied_until_rest(&mut h);
    assert_eq!(copied, ["PASTED".to_string()], "Down to Copy, Enter");
    assert!(field(&h, "PASTED").is_some(), "Enter was the menu's");
    // The module tree's Filter (a search field).
    unfold_left_dock(&mut h);
    h.get(egui_kittest::kittest::by().predicate(tree_filter)).click();
    settle(&mut h);
    let filter = h.get(egui_kittest::kittest::by().predicate(tree_filter)).rect();
    right_click_at(&mut h, filter.center());
    assert_eq!(text_menu_rows(&h), [Some(false), Some(false), Some(true), Some(true)]);
    choose_text_row(&mut h, "Paste", "Ctrl+V");
    h.event(egui::Event::Paste("hello".into()));
    settle(&mut h);
    assert!(h.query_all_by_value("hello").any(|n| tree_filter(&n.accesskit_node())));
}

/// Enter pressed and let go in one frame (kittest gives each queued event
/// a frame of its own, and `output` is the last frame's, which would lose
/// the press's own asking for the clipboard).
fn enter_in_one_frame(h: &mut Harness<'_, Moonglow>) {
    let key = |pressed| egui::Event::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    h.input_mut().events.extend([key(true), key(false)]);
}

/// Shift+F10 lights the menu's first row that is on, so that Enter does
/// it: in the script editor with no history (its Undo and Redo off) and
/// a word selected, Cut; in the module's Tag with nothing selected (Cut
/// and Copy off), Paste (review 5.16's WG5).
#[test]
fn shift_f10_lights_the_menu_s_first_row_that_is_on() {
    let dir = mg_testkit::scratch_dir("ui-text-menu-first-on");
    let path = sample_module(&dir);
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    let text = "void main()\n{\n}\n";
    let mut m = Module::open(&path).unwrap();
    m.set(key, text.as_bytes().to_vec());
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Script(key)));
    let mut h = harness(app, 1200.0, 800.0);
    settle(&mut h);
    // "void" selected, the editor with the keys.
    let id = egui::Id::unique(("script", key));
    let mut state = egui::text_edit::TextEditState::load(&h.ctx, id).unwrap_or_default();
    let range =
        egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(4));
    state.cursor.set_char_range(Some(range));
    state.store(&h.ctx, id);
    h.ctx.memory_mut(|m| m.request_focus(id));
    h.run_steps(2);
    press_now(&mut h, egui::Modifiers::SHIFT, egui::Key::F10);
    settle(&mut h);
    assert_eq!(text_menu_rows(&h), [Some(true); 4], "opened by Shift+F10");
    enter_in_one_frame(&mut h);
    let (copied, _) = copied_until_rest(&mut h);
    assert_eq!(copied, ["void".to_string()], "Enter: Cut, the first row on");
    assert_eq!(h.state().script_text(key).unwrap(), " main()\n{\n}\n", "cut");

    // The module's Tag, the caret in it and nothing selected.
    let dir = mg_testkit::scratch_dir("ui-text-menu-first-on-tag");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = window_harness(app);
    settle(&mut h);
    let rect = (h.query_all_by_value("SAMPLE"))
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::TextInput)
        .expect("the tag's text field")
        .rect();
    click_pos(&h, rect.left_center() + egui::vec2(12.0, 0.0));
    settle(&mut h);
    press_now(&mut h, egui::Modifiers::SHIFT, egui::Key::F10);
    settle(&mut h);
    assert_eq!(text_menu_rows(&h), [Some(false), Some(false), Some(true), Some(true)]);
    enter_in_one_frame(&mut h);
    let (_, asked) = copied_until_rest(&mut h);
    assert!(asked, "Enter: Paste, the first row on, asks for the clipboard");
}

/// A click elsewhere while a field's menu is open closes the menu and
/// takes the keys from the field in the same click, as it would without
/// the menu: a field that sets its text when the keys leave it (the
/// module's Tag) sets it then. (On words that take no keys, the field's
/// own label: a field clicked takes them whatever.)
#[test]
fn a_click_elsewhere_with_the_menu_open_sets_the_field_s_text() {
    let dir = mg_testkit::scratch_dir("ui-text-menu-blur");
    let path = sample_module(&dir);
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = window_harness(app);
    settle(&mut h);
    let is_input =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::TextInput;
    let tag = ResKey::parse("module", ResType::IFO).unwrap();
    let saved = |h: &mut Harness<'_, Moonglow>| {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.doc(&tag).unwrap().root.read(&ifo::MOD_TAG).as_bytes().to_vec()
    };
    let field = h.query_all_by_value("SAMPLE").find(is_input).expect("the tag's field");
    let (rect, id) = (field.rect(), field.accesskit_node().id());
    // The words "Tag" before it, to click.
    let other = label_nodes(&h, "Tag").next().expect("the field's label").rect();
    h.get(egui_kittest::kittest::by().predicate(|n| n.id() == id)).click();
    settle(&mut h);
    press_now(&mut h, egui::Modifiers::COMMAND, egui::Key::A);
    h.event(egui::Event::Text("FRESH".into()));
    settle(&mut h);
    assert_eq!(saved(&mut h), b"SAMPLE", "not set while it has the keys");
    right_click_at(&mut h, rect.left_center() + egui::vec2(12.0, 0.0));
    assert!(text_menu_row(&h, "Paste", "Ctrl+V").is_some(), "the menu");
    let tag_field = h.ctx.memory(|m| m.focused()).expect("the tag has the keys");
    let at = other.center();
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    settle(&mut h);
    assert_eq!(text_menu_rows(&h), [None; 4], "closed by the click");
    assert_eq!(saved(&mut h), b"FRESH", "set as the keys left it, in the same click");
    assert_ne!(h.ctx.memory(|m| m.focused()), Some(tag_field), "the keys gone from it");
}

/// A field of a form only looked at (the game's own blueprint, opened by
/// View: its text can't be changed, though egui's field holds a text that
/// could): its right-click menu has Copy and Select All, and no Cut or
/// Paste.
#[test]
fn a_viewed_blueprint_s_field_menu_has_no_cut_or_paste() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let dir = mg_testkit::scratch_dir("ui-viewed-text-menu");
    let mut app = game_app(&root, None);
    app.open_module(&sample_module(&dir));
    let key = ResKey::parse("nw_waypoint001", ResType::UTW).unwrap();
    let data = app.game.as_ref().unwrap().resman.get(&key).unwrap().into_owned();
    let tag = {
        let g = Gff::read(&data).unwrap();
        String::from_utf8(g.root.string("Tag").unwrap().to_vec()).unwrap()
    };
    app.ws.as_mut().unwrap().view(key, Gff::read(&data).unwrap());
    app.actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
    close_tab(&mut app, &Tab::ModuleProperties);
    let mut h = harness(app, 1000.0, 800.0);
    settle(&mut h);
    let is_input =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::TextInput;
    let field = h.get_all_by_value(&tag).find(is_input).expect("the tag's field").rect();
    h.get_all_by_value(&tag).find(is_input).unwrap().click();
    settle(&mut h);
    press_now(&mut h, egui::Modifiers::COMMAND, egui::Key::A);
    right_click_at(&mut h, field.left_center() + egui::vec2(12.0, 0.0));
    assert_eq!(text_menu_rows(&h), [Some(false), Some(true), Some(false), Some(true)]);
    assert_eq!(choose_text_row(&mut h, "Copy", "Ctrl+C").0, [tag]);
}
