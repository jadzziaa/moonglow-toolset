//! Problems' filter (a builder's question: "Is there a way to filter
//! Verify Module error messages, or should I save to a file and grep?"):
//! a search box over the rows that finds a finding's message, its check
//! id and its place, and the Errors and Warnings toggles, over every
//! source's findings; "N of M shown" while it is in force; Copy All,
//! Copy Shown Findings and Save Shown Findings As… of what it shows; Ctrl+F
//! with Problems' keys goes to the box, Escape clears it; and its keys
//! against the editors' own Ctrl+F.

use crate::common::*;
use mg_module::doctor::Severity;
use mg_ui::Panel;
use mg_ui::problems::{
    CLEAR_FILTER, COPY_SHOWN, COPY_THESE, ERRORS, FILTER, FILTER_LINE, MORE, NONE_SHOWN, Problem,
    SAVE_AS, SAVE_SHOWN, Source, WARNINGS, shown_words,
};

type H = Harness<'static, Moonglow>;

/// A finding with a check id.
fn finding(severity: Severity, at: &str, message: &str, check: &str) -> Problem {
    let mut p = Problem::new(severity, at.into(), message.into(), None);
    p.check = check.into();
    p
}

/// Verify's three findings (an error, two warnings, each with a check
/// id) and Build's error (none): four in all.
fn findings() -> (Vec<Problem>, Vec<Problem>) {
    let verify = vec![
        finding(Severity::Error, "chest_01.utp", "names a model that is missing", "set-model"),
        finding(Severity::Warning, "area_02.are", "a tile has no walkmesh", "tile-walkmesh"),
        finding(Severity::Warning, "door_03.utd", "its portrait is missing", "portrait"),
    ];
    let build = vec![finding(Severity::Error, "hello.nss", "bad", "")];
    (verify, build)
}

/// The sample module open in a window `width` wide, Problems in front with
/// [`findings`], its saves going to `found.txt` in the test's folder
/// (returned).
fn problems_window(name: &str, width: f32) -> (H, std::path::PathBuf) {
    let dir = mg_testkit::scratch_dir(name);
    let saved = dir.join("found.txt");
    let mut app = app_with(Vec::new());
    app.open_module(&sample_module(&dir));
    app.dialogs = Box::new(NoDialogs { save: vec![saved.clone(); 4], ..Default::default() });
    let mut h = harness(app, width, 720.0);
    settle(&mut h);
    let (verify, build) = findings();
    let now = h.state().ws.as_ref().map(|ws| ws.revision());
    h.state_mut().problems.replace(Source::Verify, verify, now);
    h.state_mut().problems.replace(Source::Build, build, now);
    h.state_mut().settings.hide_log = false;
    h.get_by_label("Status Bar").get_by_label("Problems").click();
    settle(&mut h);
    // (Room for the bar, both headings and every finding.)
    dock_high(&mut h, 320);
    settle(&mut h);
    (h, saved)
}

/// The findings' rows drawn in the Bottom Dock, top to bottom, by their
/// accessible names ("Error: chest_01.utp, names a model…").
fn shown_rows(h: &H) -> Vec<String> {
    let dock = h.state().bottom_dock_rect().expect("the Bottom Dock open");
    let mut rows: Vec<(f32, String)> = h
        .query_all_by(|n| {
            n.label().is_some_and(|l| l.starts_with("Error: ") || l.starts_with("Warning: "))
        })
        .filter(|n| n.accesskit_node().bounding_box().is_some() && dock.contains_rect(n.rect()))
        .map(|n| (n.rect().top(), n.accesskit_node().label().unwrap_or_default()))
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.into_iter().map(|r| r.1).collect()
}

/// `text` typed into the filter's box (clicked first).
fn filter_by(h: &mut H, text: &str) {
    in_dock(h, FILTER).click();
    h.run();
    h.event(egui::Event::Text(text.into()));
    settle(h);
}

/// The filter's box emptied by its clear button.
fn clear(h: &mut H) {
    in_dock(h, CLEAR_FILTER).click();
    settle(h);
}

/// Whether the dock says `words` (a label of its own).
fn says(h: &H, words: &str) -> bool {
    let dock = h.state().bottom_dock_rect().expect("the Bottom Dock open");
    h.query_all_by_label(words).any(|n| dock.contains_rect(n.rect()))
}

/// What the clipboard was given this frame.
fn copies(h: &H) -> Vec<String> {
    (h.output().platform_output.commands.iter())
        .filter_map(|c| match c {
            egui::OutputCommand::CopyText(t) => Some(t.clone()),
            _ => None,
        })
        .collect()
}

/// The open menu's `item` clicked: what it copied.
fn menu_copies(h: &mut H, item: &str) -> Vec<String> {
    h.get_all_by_label(item).last().unwrap_or_else(|| panic!("{item} in the menu")).click();
    h.step();
    let out = copies(h);
    h.run();
    out
}

/// The `source`'s heading's Problems Actions menu opened (its `…`).
fn heading_menu(h: &mut H, source: &str) {
    let heading = in_dock(h, source).rect().center().y;
    (h.get_all_by_label(MORE))
        .min_by_key(|m| (m.rect().center().y - heading).abs() as i32)
        .expect("the heading's Problems Actions")
        .click();
    h.run();
}

fn press(h: &mut H, key: egui::Key) {
    h.key_press(key);
    settle(h);
}

fn ctrl_f(h: &mut H) {
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F);
    settle(h);
}

/// Whether the filter's box has the keyboard.
fn box_focused(h: &H) -> bool {
    in_dock(h, FILTER).accesskit_node().is_focused()
}

/// The words typed find a finding's message, its check id or its place
/// (case aside, every word in one of them), across every source; while
/// it is in force the bar says how many are shown of how many; a filter
/// that hides a source's every finding leaves its heading, saying so.
#[test]
fn the_filter_finds_the_message_the_check_and_the_place() {
    let (mut h, _) = problems_window("br57-filter-text", 1100.0);
    assert_eq!(shown_rows(&h).len(), 4, "every finding with no filter");
    assert!(!says(&h, &shown_words(4, 4)), "no count with no filter");
    // The message.
    filter_by(&mut h, "WALKMESH");
    assert_eq!(shown_rows(&h), ["Warning: area_02.are, a tile has no walkmesh"]);
    assert!(says(&h, &shown_words(1, 4)), "1 of 4 shown");
    clear(&mut h);
    // The check id, which the row does not show.
    filter_by(&mut h, "set-model");
    assert_eq!(shown_rows(&h), ["Error: chest_01.utp, names a model that is missing"]);
    clear(&mut h);
    // The place, and a word of the message with it.
    filter_by(&mut h, "door_03 portrait");
    assert_eq!(shown_rows(&h), ["Warning: door_03.utd, its portrait is missing"]);
    clear(&mut h);
    // Every source's: Build's too.
    filter_by(&mut h, "hello");
    assert_eq!(shown_rows(&h), ["Error: hello.nss, bad"]);
    assert!(says(&h, NONE_SHOWN), "Verify's heading says the filter hides its findings");
    assert!(in_dock(&h, "Verify Module").rect().is_positive(), "and stays");
    clear(&mut h);
    // A filter that hides everything.
    filter_by(&mut h, "zzz");
    assert!(shown_rows(&h).is_empty());
    assert!(says(&h, &shown_words(0, 4)), "0 of 4 shown");
    let headings = h.query_all_by_label(NONE_SHOWN).count();
    assert_eq!(headings, 2, "both headings say so");
    assert_eq!(h.state().problems.counts(), (2, 2), "the badge's count stays unfiltered");
    clear(&mut h);
    assert_eq!(shown_rows(&h).len(), 4, "the clear button shows them all again");
    assert!(!says(&h, &shown_words(4, 4)));
}

/// The Errors and Warnings toggles: on at first, each with how many it
/// has; off, its kind hidden (every source's), the count saying so; with
/// both off, nothing shown.
#[test]
fn the_errors_and_warnings_toggles_hide_their_kind() {
    use egui::accesskit::Toggled;
    let (mut h, _) = problems_window("br57-filter-kinds", 1100.0);
    let toggled = |h: &H, name: &str| in_dock(h, name).accesskit_node().toggled();
    assert_eq!(toggled(&h, ERRORS), Some(Toggled::True), "Errors on at first");
    assert_eq!(toggled(&h, WARNINGS), Some(Toggled::True), "Warnings on at first");
    in_dock(&h, ERRORS).click();
    settle(&mut h);
    assert_eq!(toggled(&h, ERRORS), Some(Toggled::False));
    assert_eq!(
        shown_rows(&h),
        [
            "Warning: area_02.are, a tile has no walkmesh",
            "Warning: door_03.utd, its portrait is missing"
        ]
    );
    assert!(says(&h, &shown_words(2, 4)));
    assert!(says(&h, NONE_SHOWN), "Build's only finding is an error");
    // With words too: both must hold.
    filter_by(&mut h, "portrait");
    assert_eq!(shown_rows(&h), ["Warning: door_03.utd, its portrait is missing"]);
    clear(&mut h);
    in_dock(&h, WARNINGS).click();
    settle(&mut h);
    assert!(shown_rows(&h).is_empty(), "both off: nothing");
    assert!(says(&h, &shown_words(0, 4)));
    in_dock(&h, ERRORS).click();
    settle(&mut h);
    assert_eq!(
        shown_rows(&h),
        ["Error: chest_01.utp, names a model that is missing", "Error: hello.nss, bad"]
    );
    in_dock(&h, WARNINGS).click();
    settle(&mut h);
    assert_eq!(shown_rows(&h).len(), 4);
    assert!(!h.state().problems.filter.is_on());
}

/// While a filter is in force, a finding's Copy All copies what it shows;
/// a heading's menu says Copy Shown Findings and Save Shown Findings As…,
/// which take that source's shown findings, the file's first line saying
/// the filter (a line no grep for "Error:" or "Warning:" finds). With no
/// filter, the menu and the file are as they were.
#[test]
fn copy_and_save_take_what_the_filter_shows() {
    use mg_ui::row_copy::COPY_ALL;
    let (mut h, saved) = problems_window("br57-filter-copy", 1100.0);
    let walkmesh = "Warning: area_02.are, a tile has no walkmesh (Verify Module)";
    let portrait = "Warning: door_03.utd, its portrait is missing (Verify Module)";
    in_dock(&h, ERRORS).click();
    settle(&mut h);
    // Copy All from a finding's menu: the two warnings, Build's error not.
    in_dock(&h, "Warning: area_02.are, a tile has no walkmesh").click_secondary();
    h.run();
    let both = format!("{walkmesh}\n{portrait}");
    assert_eq!(menu_copies(&mut h, COPY_ALL), [both.as_str()], "Copy All: what is shown");
    // The heading's menu says what its items take.
    heading_menu(&mut h, "Verify Module");
    assert!(h.query_by_label(COPY_THESE).is_none() && h.query_by_label(SAVE_AS).is_none());
    assert_eq!(menu_copies(&mut h, COPY_SHOWN), [both.as_str()], "no line of the filter");
    filter_by(&mut h, "portrait");
    heading_menu(&mut h, "Verify Module");
    h.get_by_label(SAVE_SHOWN).click();
    settle(&mut h);
    let text = std::fs::read_to_string(&saved).unwrap();
    let first = format!("{FILTER_LINE}\"portrait\", errors hidden. 1 of 3 findings shown.");
    assert_eq!(text, format!("{first}\n{portrait}"), "the filter said first");
    assert_eq!(text.lines().filter(|l| l.starts_with("Warning: ")).count(), 1);
    // A heading whose findings it hides all: the file says the filter
    // alone; the clipboard gets nothing.
    heading_menu(&mut h, "Build Module");
    assert_eq!(menu_copies(&mut h, COPY_SHOWN), [""], "Build's error hidden");
    heading_menu(&mut h, "Build Module");
    h.get_by_label(SAVE_SHOWN).click();
    settle(&mut h);
    let line = format!("{FILTER_LINE}\"portrait\", errors hidden. 0 of 1 finding shown.");
    assert_eq!(std::fs::read_to_string(&saved).unwrap(), line);
    // No filter: the menu's own words, the file the lines alone.
    clear(&mut h);
    in_dock(&h, ERRORS).click();
    settle(&mut h);
    heading_menu(&mut h, "Verify Module");
    assert!(h.query_by_label(COPY_SHOWN).is_none());
    h.get_by_label(SAVE_AS).click();
    settle(&mut h);
    let text = std::fs::read_to_string(&saved).unwrap();
    assert!(text.starts_with("Error: chest_01.utp") && text.lines().count() == 3, "{text}");
}

/// Ctrl+F with Problems' keys (a click in it) gives its filter's box the
/// keyboard; in it, Escape clears what is typed and stays, Escape again
/// leaves it, and Down goes to the first finding shown, choosing it. The
/// Status Bar says Ctrl+F filters. A finding the filter hides is chosen
/// no longer (Ctrl+C would copy a row not seen).
#[test]
fn ctrl_f_goes_to_the_filter_and_escape_clears_it() {
    let (mut h, _) = problems_window("br57-filter-keys", 1100.0);
    let said = |h: &H| h.state().status_said();
    // (A click on a finding: Problems has the keys.)
    in_dock(&h, "Error: hello.nss, bad").click();
    settle(&mut h);
    assert!(said(&h).iter().any(|s| s == "Ctrl, F: Filter"), "{:?}", said(&h));
    assert!(!box_focused(&h));
    ctrl_f(&mut h);
    assert!(box_focused(&h), "Ctrl+F: the box has the keyboard");
    assert!(said(&h).iter().any(|s| s == "Esc: Clear the filter"), "{:?}", said(&h));
    h.event(egui::Event::Text("walkmesh".into()));
    settle(&mut h);
    assert_eq!(h.state().problems.filter.text, "walkmesh");
    assert!(h.state().problems.selected().is_none(), "the finding hidden is chosen no longer");
    press(&mut h, egui::Key::Escape);
    assert_eq!(h.state().problems.filter.text, "", "Escape clears it");
    assert!(box_focused(&h), "and stays in the box");
    assert_eq!(shown_rows(&h).len(), 4);
    press(&mut h, egui::Key::Escape);
    assert!(!box_focused(&h), "Escape again leaves it");
    // Down from the box: the first finding shown chosen.
    ctrl_f(&mut h);
    h.event(egui::Event::Text("tile".into()));
    settle(&mut h);
    press(&mut h, egui::Key::ArrowDown);
    assert!(!box_focused(&h), "Down leaves it");
    let chosen = h.state().problems.selected().map(|p| p.at.clone());
    assert_eq!(chosen.as_deref(), Some("area_02.are"), "the first finding shown");
    // (The keys are the rows' again: Ctrl+F once more goes to the box.)
    ctrl_f(&mut h);
    assert!(box_focused(&h));
}

/// The filter stays as the sources find again: a new Verify's findings
/// are filtered as they come; with no findings at all, Problems' empty
/// state and no filter bar, the filter kept for the next.
#[test]
fn the_filter_holds_for_new_findings_and_none() {
    let (mut h, _) = problems_window("br57-filter-again", 1100.0);
    filter_by(&mut h, "missing");
    assert_eq!(shown_rows(&h).len(), 2, "the model and the portrait");
    // Verify again (its findings replaced, as its job's end does).
    let now = h.state().ws.as_ref().map(|ws| ws.revision());
    let again = vec![
        finding(Severity::Error, "gone.utc", "its model is missing", "set-model"),
        finding(Severity::Warning, "inn.are", "its music is not found", "music"),
    ];
    h.state_mut().problems.replace(Source::Verify, again, now);
    settle(&mut h);
    assert_eq!(shown_rows(&h), ["Error: gone.utc, its model is missing"]);
    assert!(says(&h, &shown_words(1, 3)), "of the new findings and Build's");
    assert_eq!(in_dock(&h, FILTER).value().as_deref(), Some("missing"), "kept in the box");
    // No findings at all: the empty state, no bar.
    h.state_mut().problems.remove(&Source::Verify);
    h.state_mut().problems.remove(&Source::Build);
    settle(&mut h);
    assert!(says(&h, mg_ui::problems::NOTHING));
    assert!(h.query_by_label(FILTER).is_none(), "no filter with nothing to filter");
    // A source finding nothing: its heading says so, as without a filter.
    h.state_mut().problems.replace(Source::Verify, Vec::new(), now);
    settle(&mut h);
    assert!(says(&h, mg_ui::problems::NOTHING) && !says(&h, NONE_SHOWN));
    assert_eq!(h.state().problems.filter.text, "missing");
}

/// The bar at the dock's least width: the toggles fold to their icons,
/// the box keeps room to type in, and nothing leaves the dock.
#[test]
fn the_filter_bar_fits_a_narrow_dock() {
    let (mut h, _) = problems_window("br57-filter-narrow", 420.0);
    filter_by(&mut h, "missing");
    let dock = h.state().bottom_dock_rect().unwrap();
    for name in [FILTER, ERRORS, WARNINGS, CLEAR_FILTER] {
        let r = in_dock(&h, name).rect();
        assert!(dock.contains_rect(r), "{name} {r:?} in {dock:?}");
    }
    assert!(in_dock(&h, FILTER).rect().width() >= 60.0, "room to type in");
    assert!(says(&h, &shown_words(2, 4)));
    assert_eq!(shown_rows(&h).len(), 2);
}

/// Ctrl+F against the editors' own: with Problems' keys (a click in it)
/// and a script in front whose text has not the keyboard, Ctrl+F is
/// Problems'; a click in the script's text and it is the script's Find
/// again. A conversation in front: with the pointer over its lines and
/// the keys the conversation's, Ctrl+F is its Search; after a click in
/// Problems, with the pointer back over its lines, still its Search (the
/// box takes Ctrl+F only with the pointer over Problems).
#[test]
fn ctrl_f_is_the_filter_s_only_while_problems_has_the_keys() {
    let (mut h, keys) = crate::conversation_panels::dialogs_window(
        Mode::Tabs,
        "br57-filter-clash",
        &["talk"],
        1280.0,
    );
    let key = keys[0];
    let (verify, build) = findings();
    let now = h.state().ws.as_ref().map(|ws| ws.revision());
    h.state_mut().problems.replace(Source::Verify, verify, now);
    h.state_mut().problems.replace(Source::Build, build, now);
    h.state_mut().settings.hide_log = false;
    h.get_by_label("Status Bar").get_by_label("Problems").click();
    settle(&mut h);
    dock_high(&mut h, 320);
    settle(&mut h);
    let line = crate::conversation_panels::at(&h, "[OWNER] - Go away.").center();
    // The conversation's keys: its Search.
    h.get_by_label("[OWNER] - Go away.").click();
    settle(&mut h);
    h.hover_at(line);
    h.run();
    ctrl_f(&mut h);
    assert!(h.query_by_label("Find What").is_some(), "the conversation's Search");
    assert!(!box_focused(&h));
    press(&mut h, egui::Key::Escape);
    // Problems' keys, the pointer over the conversation's lines: still
    // its Search (the box takes Ctrl+F only with the pointer over
    // Problems, the owner's choice, BR57).
    in_dock(&h, "Error: hello.nss, bad").click();
    settle(&mut h);
    h.hover_at(line);
    h.run();
    ctrl_f(&mut h);
    let find_what_focused =
        h.query_by_label("Find What").is_some_and(|n| n.accesskit_node().is_focused());
    assert!(!box_focused(&h), "the pointer not over Problems: not the box");
    assert!(find_what_focused, "the conversation's Search");
    assert_eq!(h.state().right_dock_shows(), Some(Panel::NodeSearch), "(as it was)");
    let _ = key;
}

/// A script in front: Ctrl+F is the filter's box after a click in
/// Problems (its text without the keyboard), and the script's Find again
/// once its text has the keyboard.
#[test]
fn ctrl_f_with_a_script_in_front() {
    let dir = mg_testkit::scratch_dir("br57-filter-script");
    let hello = ResKey::parse("hello", ResType::NSS).unwrap();
    let mut app = app_in(Mode::Tabs, Vec::new());
    app.open_module(&sample_module(&dir));
    app.actions.push(mg_ui::Action::OpenTab(Tab::Script(hello)));
    let mut h = harness(app, 1280.0, 800.0);
    settle(&mut h);
    let (verify, build) = findings();
    let now = h.state().ws.as_ref().map(|ws| ws.revision());
    h.state_mut().problems.replace(Source::Verify, verify, now);
    h.state_mut().problems.replace(Source::Build, build, now);
    h.state_mut().settings.hide_log = false;
    h.get_by_label("Status Bar").get_by_label("Problems").click();
    settle(&mut h);
    dock_high(&mut h, 320);
    settle(&mut h);
    let find_what = |h: &H| h.query_by_label("Find What").is_some_and(|n| n.is_focused());
    // Problems' keys: the box, not the script's Find.
    in_dock(&h, "Error: hello.nss, bad").click();
    settle(&mut h);
    ctrl_f(&mut h);
    assert!(box_focused(&h), "Problems has the keys: the box");
    assert!(!find_what(&h), "not the script's Find too");
    press(&mut h, egui::Key::Escape);
    // The script's text with the keyboard: its Find.
    h.state_mut().script_tools.jump = Some((hello, 0));
    settle(&mut h);
    ctrl_f(&mut h);
    assert!(find_what(&h), "the script's Find");
    assert!(!box_focused(&h));
}

/// The area's OnEnter and OnExit naming scripts the module does not have:
/// two findings of Verify's.
fn gone_scripts(m: &mut Module, _: &mg_rules::GameData, area: ResRef) {
    let key = ResKey::new(area, ResType::ARE);
    let mut are = m.gff(&key).unwrap().unwrap();
    for (field, script) in [("OnEnter", "gone_a"), ("OnExit", "gone_b")] {
        are.root.set(field, mg_gff::Value::ResRef(script.as_bytes().to_vec()));
    }
    m.set_gff(key, &are).unwrap();
}

/// Verify Module run (its job, on the game's data) while a filter is set:
/// its findings come filtered, the count of them, the filter kept.
#[test]
fn a_verify_run_while_a_filter_is_set_comes_filtered() {
    let Some((mut h, _)) =
        area_ui_harness_with("br57-filter-verify", "ttr01", None, 4, None, &gone_scripts)
    else {
        return;
    };
    settle(&mut h);
    h.state_mut().problems.filter.text = "gone_a".into();
    menu_command(&mut h, "Build", "Verify Module");
    settle(&mut h);
    assert_eq!(h.state().bottom_dock_shows(), Some(Panel::Problems));
    dock_high(&mut h, 320);
    settle(&mut h);
    let set = h.state().problems.of(&Source::Verify).expect("Verify's findings").clone();
    let all = set.problems.len();
    let rows = shown_rows(&h);
    assert!(all >= 2 && !rows.is_empty(), "{all} found, {rows:?} shown");
    assert!(rows.iter().all(|r| r.contains("gone_a")), "{rows:?}");
    assert!(set.problems.iter().any(|p| p.message.contains("gone_b")), "gone_b found, hidden");
    let (shown, total) = h.state().problems.shown_counts();
    assert_eq!(shown, rows.len());
    assert!(says(&h, &shown_words(shown, total)), "{shown} of {total} shown");
    assert_eq!(in_dock(&h, FILTER).value().as_deref(), Some("gone_a"));
}

/// [`gone_scripts`], with a script `mg_s` and a conversation `mg_talk`.
fn gone_scripts_and_editors(m: &mut Module, game: &mg_rules::GameData, area: ResRef) {
    gone_scripts(m, game, area);
    m.set(ResKey::parse("mg_s", ResType::NSS).unwrap(), b"void main() {}\n".to_vec());
    let talk = crate::conversation_panels::talk();
    m.set_gff(ResKey::parse("mg_talk", ResType::DLG).unwrap(), &talk).unwrap();
}

/// Ctrl+F after Verify Module brings Problems forward by its menu, with
/// the pointer not over Problems: the script's Find, and over a
/// conversation's lines its Search, not the filter's box (the owner's
/// choice, BR57: the box takes Ctrl+F only with the pointer over
/// Problems). With the pointer over Problems, the box.
#[test]
fn ctrl_f_after_verify_by_its_menu() {
    let prepare = &gone_scripts_and_editors;
    let Some((mut h, _)) =
        area_ui_harness_with("br57-filter-held", "ttr01", None, 4, None, prepare)
    else {
        return;
    };
    settle(&mut h);
    let find_what = |h: &H| h.query_by_label("Find What").is_some_and(|n| n.is_focused());
    let script = ResKey::parse("mg_s", ResType::NSS).unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Script(script)));
    // (The script's text with the keyboard, as after typing in it.)
    h.state_mut().script_tools.jump = Some((script, 0));
    settle(&mut h);
    menu_command(&mut h, "Build", "Verify Module");
    settle(&mut h);
    assert_eq!(h.state().bottom_dock_shows(), Some(Panel::Problems));
    // (The pointer over the script's text, not over Problems.)
    let text = h.get_by_label("mg_s.nss").rect().center() + egui::vec2(0.0, 120.0);
    h.hover_at(text);
    h.run();
    ctrl_f(&mut h);
    assert!(find_what(&h) && !box_focused(&h), "the script's Find, not the box");
    press(&mut h, egui::Key::Escape);
    let talk = ResKey::parse("mg_talk", ResType::DLG).unwrap();
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Dialog(talk)));
    settle(&mut h);
    menu_command(&mut h, "Build", "Verify Module");
    settle(&mut h);
    let line = crate::conversation_panels::at(&h, "[OWNER] - Go away.").center();
    h.hover_at(line);
    h.run();
    ctrl_f(&mut h);
    assert!(find_what(&h) && !box_focused(&h), "the conversation's Search, not the box");
    press(&mut h, egui::Key::Escape);
    // Verify again, the pointer over Problems: the box.
    menu_command(&mut h, "Build", "Verify Module");
    settle(&mut h);
    let over = in_dock(&h, FILTER).rect().center();
    h.hover_at(over);
    h.run();
    ctrl_f(&mut h);
    assert!(box_focused(&h), "the box, with the pointer over Problems");
}

/// A finding chosen while Problems has the keys is ringed as the kit's
/// controls on `accent-fill` are: one ring, 1.5 `on-fill` 1.5 inside its
/// row, corners of 2, stroked inside (`mg_uikit::paint_focus_ring`).
#[test]
fn a_chosen_finding_with_the_keys_is_ringed_on_its_fill() {
    let (mut h, _) = problems_window("ar516-problem-ring", 1100.0);
    let name = "Error: hello.nss, bad";
    in_dock(&h, name).click();
    settle(&mut h);
    let t = mg_uikit::tokens(&h.ctx);
    let row = in_dock(&h, name).rect();
    let rings: Vec<egui::epaint::RectShape> = drawn(&h)
        .into_iter()
        .filter_map(|s| match s {
            egui::Shape::Rect(r) => Some(r),
            _ => None,
        })
        .filter(|r| r.stroke.width > 0.0 && r.stroke.color.a() > 0)
        .filter(|r| row.expand(0.6).contains_rect(r.rect))
        .filter(|r| r.stroke.color == t.on_fill || r.stroke.color == t.accent)
        .collect();
    assert_eq!(rings.len(), 1, "one ring, not {rings:?}");
    let ring = &rings[0];
    assert_eq!(ring.stroke, egui::Stroke::new(1.5, t.on_fill));
    assert_eq!(ring.rect, row.shrink(1.5), "1.5 inside its row");
    assert_eq!(ring.corner_radius, egui::CornerRadius::same(2));
    assert_eq!(ring.stroke_kind, egui::StrokeKind::Inside);
}
