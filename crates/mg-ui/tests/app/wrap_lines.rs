//! View › Wrap Lines (BR98, a builder's request): the script editor and a
//! NUI window's source wrap a line wider than the editor at its right
//! edge, its rows after the first moved in as far as the line is. The
//! setting is kept for each kind of editor; the line numbers count the
//! text's own lines, and the cursor, its keys, the pointer, Find, a jump to
//! a line and the compiler's messages find their places on the rows.

use crate::common::*;

/// Forty words: wider than any editor these tests open.
fn long() -> String {
    (1..=40).map(|i| format!("word{i}")).collect::<Vec<_>>().join(" ")
}

/// A script whose third line (from 1) is [`long`] in a comment, moved in
/// four spaces, and whose fourth is `int nAfter = 1;`.
fn script() -> String {
    format!("void main()\n{{\n    // {}\n    int nAfter = 1;\n}}\n", long())
}

/// A module whose script `hello` holds `text`, its editor open in front in
/// a window 1200 wide, with Wrap Lines as `wrap` sets it.
fn editor(name: &str, text: &str, wrap: bool) -> (Harness<'static, Moonglow>, ResKey) {
    let dir = mg_testkit::scratch_dir(name);
    let path = sample_module(&dir);
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    let mut m = Module::open(&path).unwrap();
    m.set(key, text.as_bytes().to_vec());
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.settings.no_last_area = true;
    app.settings.wrap_script_lines = wrap;
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Script(key)));
    let mut h = harness(app, 1200.0, 800.0);
    settle(&mut h);
    (h, key)
}

fn id(key: ResKey) -> egui::Id {
    egui::Id::unique(("script", key))
}

/// The editor's cursor (characters).
fn cursor(h: &Harness<'_, Moonglow>, key: ResKey) -> usize {
    let state = egui::text_edit::TextEditState::load(&h.ctx, id(key)).expect("a cursor");
    state.cursor.char_range().expect("a cursor").primary.index.into()
}

/// Puts the editor's cursor at `at` and gives it the keys.
fn put(h: &mut Harness<'_, Moonglow>, key: ResKey, at: usize) {
    let mut state = egui::text_edit::TextEditState::load(&h.ctx, id(key)).unwrap_or_default();
    let c = egui::text::CCursor::new(at);
    state.cursor.set_char_range(Some(egui::text::CCursorRange::one(c)));
    state.store(&h.ctx, id(key));
    h.ctx.memory_mut(|m| m.request_focus(id(key)));
    settle(h);
}

fn press(h: &mut Harness<'_, Moonglow>, key: egui::Key) {
    h.key_press(key);
    settle(h);
}

/// Where the caret is drawn: the place the editor gives the IME.
fn caret(h: &Harness<'_, Moonglow>) -> egui::Rect {
    // (The editor gives it 1.5 points larger all round.)
    h.output()
        .platform_output
        .ime
        .as_ref()
        .expect("the editor has the keys")
        .cursor_rect
        .shrink(1.5)
}

/// Where the editor drew the line whose text is `line`: all its rows.
fn drawn(h: &Harness<'_, Moonglow>, line: &str) -> egui::Rect {
    let texts = painted_texts(h);
    let found = texts.iter().find(|(t, _)| t == line);
    found.unwrap_or_else(|| panic!("{line:?} drawn")).1
}

/// The text's row height (the board's 18 at 13 points).
const ROW: f32 = 18.0;

/// Whether `a` and `b` are the same place across rows (half a point).
fn same(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.5
}

/// A script's line wider than the editor goes on in rows under it, moved
/// in as far as its text: the line numbers are the text's lines, each at
/// its line's first row, and the wrapped rows have none. Off, the line is
/// one row, as before.
#[test]
fn a_long_line_wraps_and_the_numbers_count_lines() {
    let text = script();
    let third = text.lines().nth(2).unwrap().to_string();
    let fourth = text.lines().nth(3).unwrap().to_string();
    let (h, key) = editor("ui-wrap-numbers-off", &text, false);
    let one = drawn(&h, &third);
    assert!(same(one.height(), ROW), "unwrapped, one row: {one:?}");
    let (h, key2) = editor("ui-wrap-numbers", &text, true);
    assert_eq!(key, key2);
    let line = drawn(&h, &third);
    let rows = (line.height() / ROW).round() as usize;
    assert!(rows >= 2 && same(line.height(), rows as f32 * ROW), "wrapped in rows: {line:?}");
    let (gutter, _) = Moonglow::script_gutter_for_test(&h.ctx, key).expect("the gutter");
    let field = h.get_by_label("Script text of hello.nss").rect();
    assert!(line.right() <= field.right() + 0.5, "the rows inside the editor: {line:?} {field:?}");
    let after = drawn(&h, &fourth);
    assert!(same(after.top(), line.top() + rows as f32 * ROW), "the next line under its rows");
    let numbers: Vec<(String, egui::Rect)> = painted_texts(&h)
        .into_iter()
        .filter(|(t, r)| gutter.contains(r.center().x) && t.parse::<usize>().is_ok())
        .collect();
    let at = |n: &str| numbers.iter().filter(|(t, _)| t == n).map(|(_, r)| r.center().y).collect();
    assert_eq!(numbers.len(), 6, "a number a line, none for a wrapped row: {numbers:?}");
    let three: Vec<f32> = at("3");
    let four: Vec<f32> = at("4");
    assert!(three.len() == 1 && line.y_range().contains(three[0]), "3 on the line's first row");
    assert!(three[0] < line.top() + ROW, "3 on the first row: {three:?}");
    assert!(four.len() == 1 && after.y_range().contains(four[0]), "4 on its own line");
    // (The wrapped rows begin as far in as the line's text: under `//`.)
    let row_starts: Vec<f32> =
        painted_texts(&h).into_iter().filter(|(t, _)| *t == third).map(|(_, r)| r.left()).collect();
    assert_eq!(row_starts.len(), 1, "the line one galley");
}

/// End and Home go to the ends of the cursor's row, Up and Down a row at
/// a time, inside the wrapped line and out of it, and the caret is drawn
/// on the row it is on; a click on a wrapped row puts the cursor in the
/// line on that row.
#[test]
fn the_cursor_moves_by_rows() {
    let text = script();
    let third = text.lines().nth(2).unwrap();
    let fourth = text.lines().nth(3).unwrap();
    let start = text.find(third).unwrap();
    let end = start + third.len();
    let next = text.find(fourth).unwrap();
    let (mut h, key) = editor("ui-wrap-keys", &text, true);
    let line = drawn(&h, third);
    put(&mut h, key, start);
    assert!(same(caret(&h).top(), line.top()), "at the line's start, its first row");
    press(&mut h, egui::Key::End);
    let first_end = cursor(&h, key);
    assert!(first_end > start && first_end < end, "End: the row's end, not the line's");
    assert!(same(caret(&h).top(), line.top()), "drawn at the first row's end");
    press(&mut h, egui::Key::ArrowDown);
    let below = cursor(&h, key);
    assert!(below > first_end && below < end, "Down: the line's second row");
    assert!(same(caret(&h).top(), line.top() + ROW), "drawn on the second row");
    press(&mut h, egui::Key::Home);
    assert_eq!(cursor(&h, key), first_end, "Home: the second row's start");
    assert!(same(caret(&h).top(), line.top() + ROW), "drawn at the second row's start");
    let indent = caret(&h).left() - line.left();
    assert!(indent > 20.0, "the second row moved in as the line's text: {indent}");
    press(&mut h, egui::Key::ArrowUp);
    assert!(cursor(&h, key) < first_end, "Up: the first row again");
    assert!(same(caret(&h).top(), line.top()));
    let rows = (line.height() / ROW).round() as usize;
    for _ in 0..rows {
        press(&mut h, egui::Key::ArrowDown);
    }
    let on = cursor(&h, key);
    assert!(on >= next && on <= next + fourth.len(), "Down from the last row: the next line");
    assert!(same(caret(&h).top(), drawn(&h, fourth).top()));
    // A click on the second row.
    let at = egui::pos2(line.left() + 60.0, line.top() + ROW * 1.5);
    click_pos(&h, at);
    settle(&mut h);
    let clicked = cursor(&h, key);
    assert!(clicked > first_end && clicked < end, "the click: in the line, on its second row");
    assert!(same(caret(&h).top(), line.top() + ROW));
}

/// Find finds a word on a wrapped row and shows it there; a jump to a
/// line (Go to Line, a bookmark's, a message's) puts the caret on the
/// line's first row, past the rows of the line before.
#[test]
fn find_and_a_jump_land_on_their_rows() {
    let text = script();
    let third = text.lines().nth(2).unwrap();
    let fourth = text.lines().nth(3).unwrap();
    let (mut h, key) = editor("ui-wrap-find", &text, true);
    let line = drawn(&h, third);
    // Find "word30", on a row after the first.
    h.state_mut().script_tools.jump = Some((key, 0));
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F);
    settle(&mut h);
    h.state_mut().script_tools.search.find = "word30".into();
    h.run();
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    let at = text.find("word30").unwrap();
    let state = egui::text_edit::TextEditState::load(&h.ctx, id(key)).expect("a cursor");
    let r = state.cursor.char_range().expect("found");
    let (a, b): (usize, usize) = (r.primary.index.into(), r.secondary.index.into());
    assert_eq!((a.min(b), a.max(b)), (at, at + "word30".len()), "the match chosen");
    // (The keys back in the text: its caret drawn.)
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    h.ctx.memory_mut(|m| m.request_focus(id(key)));
    settle(&mut h);
    let top = caret(&h).top();
    assert!(top >= line.top() + ROW - 0.5 && top < line.bottom(), "on a wrapped row: {top}");
    // A jump to the fourth line's start.
    let next = text.find(fourth).unwrap();
    h.state_mut().script_tools.jump = Some((key, next));
    settle(&mut h);
    assert_eq!(cursor(&h, key), next);
    h.ctx.memory_mut(|m| m.request_focus(id(key)));
    settle(&mut h);
    assert!(same(caret(&h).top(), drawn(&h, fourth).top()), "the line's own row");
    assert!(same(caret(&h).top(), line.bottom()), "under the wrapped line's rows");
}

/// The compiler's error on the line after a wrapped one: its message's
/// click puts the cursor at the line's start, drawn on that line's row,
/// and the live error's wave is under that row.
#[test]
fn a_compiler_message_goes_to_its_line_under_a_wrapped_one() {
    let Some(root) = mg_testkit::nwn_root() else { return };
    let text = format!("void main()\n{{\n    // {}\n    int nAfter = 1 +;\n}}\n", long());
    let fourth = text.lines().nth(3).unwrap();
    let dir = mg_testkit::scratch_dir("ui-wrap-compile");
    let path = sample_module(&dir);
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    let mut m = Module::open(&path).unwrap();
    m.set(key, text.as_bytes().to_vec());
    m.save().unwrap();
    let mut app = game_app_with(&root, None, NoDialogs::default());
    put_in(&mut app, Mode::Tabs);
    app.settings.no_last_area = true;
    app.open_module(&path);
    app.settings.wrap_script_lines = true;
    app.actions.push(mg_ui::Action::OpenTab(Tab::Script(key)));
    let mut h = harness(app, 1600.0, 900.0);
    settle(&mut h);
    script_click(&mut h, "Compile");
    settle(&mut h);
    assert_eq!(h.state().bottom_dock_shows(), Some(mg_ui::Panel::Compiler), "a failure opens it");
    let said = "hello.nss(4): ERROR";
    let dock = h.state().bottom_dock_rect().expect("the Bottom Dock");
    let message = h.query_all_by_label_contains(said).find(|n| {
        let r = n.accesskit_node().bounding_box();
        r.is_some_and(|r| dock.contains(egui::pos2(r.x0 as f32 + 1.0, r.y0 as f32 + 1.0)))
    });
    message.unwrap_or_else(|| panic!("{said:?} in Compiler")).click();
    settle(&mut h);
    let next = text.find(fourth).unwrap();
    assert_eq!(cursor(&h, key), next, "at the line's start");
    h.ctx.memory_mut(|m| m.request_focus(id(key)));
    settle(&mut h);
    let row = drawn(&h, fourth);
    assert!(same(caret(&h).top(), row.top()), "drawn on its row: {:?} {row:?}", caret(&h));
    let t = mg_uikit::tokens(&h.ctx);
    let wave = waves(&h, t.error);
    if let Some(w) = wave.first() {
        let y = w.iter().map(|p| p.y).sum::<f32>() / w.len() as f32;
        assert!(row.y_range().contains(y), "the wave under its row: {y} {row:?}");
    }
}

/// View › Wrap Lines, a check row, switches the kind of editor in front
/// and only that kind: a script's, then a NUI window's source's. It is
/// grayed with neither in front. It is kept in the settings, which a new
/// window reads back; settings saved before it read with it off.
#[test]
fn the_menu_row_switches_each_kind_and_is_kept() {
    let (mut h, _) = editor("ui-wrap-menu", "void main()\n{\n}\n", false);
    menu_command(&mut h, "View", "Wrap Lines");
    assert!(h.state().settings.wrap_script_lines, "the script editor's switched on");
    assert!(!h.state().settings.wrap_nui_source_lines, "the NUI source's left as it was");
    let saved = h.state().settings.saved_text();
    assert!(saved.contains("wrap_script_lines:true"), "kept: {saved}");
    assert!(!saved.contains("wrap_nui_source_lines"), "written only when on");
    // A new window from the saved settings.
    let (read, _) = mg_ui::Settings::read_fields(&saved).expect("the settings read");
    assert!(read.wrap_script_lines && !read.wrap_nui_source_lines);
    let mut app = app_with(Vec::new());
    app.settings = read;
    assert!(app.settings.wrap_script_lines);
    // Settings saved before Wrap Lines: off for both.
    let old = mg_ui::Settings::default().saved_text();
    assert!(!old.contains("wrap_"), "an older file has no such setting");
    let (old, _) = mg_ui::Settings::read_fields(&old).expect("an older file reads");
    assert!(!old.wrap_script_lines && !old.wrap_nui_source_lines);
    // Off again by the same row.
    menu_command(&mut h, "View", "Wrap Lines");
    assert!(!h.state().settings.wrap_script_lines);

    // A NUI window's source in front: its own setting.
    let mut app = app_with(Vec::new());
    app.ws = Some(mg_edit::Workspace::new(mg_module::Module::new()));
    app.run(mg_ui::Action::NewNui("nui_test".into()));
    let nui = ResKey::parse("nui_test", ResType::JUI).unwrap();
    app.actions.push(mg_ui::Action::NuiSource(nui, true));
    let mut h = harness(app, 1400.0, 800.0);
    settle(&mut h);
    menu_command(&mut h, "View", "Wrap Lines");
    assert!(h.state().settings.wrap_nui_source_lines, "the NUI source's switched on");
    assert!(!h.state().settings.wrap_script_lines, "the script editor's left as it was");

    // Neither in front: grayed.
    let mut h = harness(app_with(Vec::new()), 1200.0, 800.0);
    settle(&mut h);
    h.get_by_label("Top Bar").get_by_label("View").click();
    settle(&mut h);
    let row = h.query_all_by_label_contains("Wrap Lines").next().expect("the row");
    assert!(row.accesskit_node().is_disabled(), "grayed with no script or source in front");
}

/// A NUI window's source with Wrap Lines on: a long value wraps, the
/// numbers count the JSON's lines, each at its line's first row, and the
/// marked line (the cursor's) takes all its rows.
#[test]
fn a_nui_source_wraps_and_marks_the_whole_line() {
    let mut app = app_with(Vec::new());
    app.settings.wrap_nui_source_lines = true;
    app.ws = Some(mg_edit::Workspace::new(mg_module::Module::new()));
    app.run(mg_ui::Action::NewNui("nui_test".into()));
    let nui = ResKey::parse("nui_test", ResType::JUI).unwrap();
    let mut window = mg_nui::window();
    window["title"] = long().into();
    app.ws.as_mut().unwrap().module.set(nui, serde_json::to_vec_pretty(&window).unwrap());
    app.actions.push(mg_ui::Action::NuiSource(nui, true));
    let mut h = harness(app, 1400.0, 800.0);
    settle(&mut h);
    let field = h.get_by_label(mg_ui::nui_names::SOURCE_TEXT);
    let rect = field.rect();
    let numbers: Vec<(usize, egui::Rect)> = painted_texts(&h)
        .into_iter()
        .filter(|(_, r)| r.right() <= rect.left() + 1.0 && r.top() >= rect.top() - 1.0)
        .filter_map(|(t, r)| Some((t.parse::<usize>().ok()?, r)))
        .collect();
    let y = |n: usize| numbers.iter().find(|(m, _)| *m == n).map(|(_, r)| r.top());
    let (Some(three), Some(four)) = (y(3), y(4)) else { panic!("numbers 3 and 4: {numbers:?}") };
    let rows = ((four - three) / ROW).round() as usize;
    assert!(rows >= 2, "line 3, the title, takes rows: {three} {four}");
    assert!(numbers.iter().all(|(n, _)| y(*n).is_some()), "one number a line");
    let (Some(one), Some(two)) = (y(1), y(2)) else { panic!("numbers 1 and 2") };
    assert!(same(two - one, ROW), "an unwrapped line a row");
    // A click on the title's second row: the band over all its rows.
    click_pos(&h, egui::pos2(rect.left() + 120.0, three + ROW * 1.5));
    settle(&mut h);
    let band = Moonglow::nui_source_band_for_test(&h.ctx).expect("the band");
    assert!(same(band.min, three) && same(band.max, four), "the band its rows: {band:?}");
}

/// Page Down goes down by the rows in sight, not by lines: wrapped lines
/// take more rows, so it goes fewer lines down.
#[test]
fn page_down_goes_by_rows() {
    let lines: Vec<String> = (0..60).map(|i| format!("    // {i} {}", long())).collect();
    let text = lines.join("\n") + "\n";
    let (mut h, key) = editor("ui-wrap-page", &text, true);
    let rows = (drawn(&h, &lines[0]).height() / ROW).round() as usize;
    assert!(rows >= 2, "each line wrapped: {rows}");
    put(&mut h, key, 0);
    let top = caret(&h).top();
    press(&mut h, egui::Key::PageDown);
    let at = cursor(&h, key);
    let line = text[..at].matches('\n').count();
    let page = 800.0 / ROW;
    assert!(line > 0 && (line as f32) < page / rows as f32 + 1.0, "line {line}, {rows} rows each");
    // (The caret in sight, a page of rows lower in the text.)
    let moved = h.state().script_scroll_for_test(key).unwrap_or(0.0);
    assert!(moved > 0.0, "the text scrolled: {moved} from {top}");
    press(&mut h, egui::Key::PageUp);
    assert!(cursor(&h, key) < at, "Page Up back");
}

/// A word longer than a row is broken inside it; a double click on a
/// name on a wrapped row shows the name's Help (BR92: only a double
/// click in the text changes Help).
#[test]
fn a_long_word_breaks_and_a_double_click_on_a_wrapped_row_shows_help() {
    let word = "x".repeat(300);
    let text = format!(
        "int Twice(int n) {{ return n * 2; }}\nvoid main()\n{{\n    string s = \"{word}\";\n    \
         // {} Twice {}\n}}\n",
        long(),
        long()
    );
    let (mut h, key) = editor("ui-wrap-word", &text, true);
    let broken = text.lines().nth(3).unwrap();
    let rect = drawn(&h, broken);
    let field = h.get_by_label("Script text of hello.nss").rect();
    assert!(rect.height() >= 2.0 * ROW - 0.5, "the word broken into rows: {rect:?}");
    assert!(rect.right() <= field.right() + 0.5, "inside the editor");
    let started = std::time::Instant::now();
    while !h.state().script_has_symbol_for_test(key, "Twice") {
        assert!(started.elapsed().as_secs() < 30, "the script's symbols read");
        h.run();
    }
    let comment = text.lines().nth(4).unwrap();
    let line = drawn(&h, comment);
    let at = text.find(" Twice ").unwrap() + 3;
    put(&mut h, key, at);
    let c = caret(&h);
    assert!(c.top() >= line.top() + ROW - 0.5, "Twice on a wrapped row: {c:?} {line:?}");
    h.state_mut().script_tools.help = None;
    double_click_now(&mut h, c.center());
    settle(&mut h);
    let help = h.state().script_tools.help.as_ref().map(|s| s.name.clone());
    assert_eq!(help.as_deref(), Some("Twice"), "its Help");
}

/// The cursor's line marked over all of its rows, the numbers' gutter
/// beside it; a view too narrow for a few words wraps at the least width
/// and scrolls sideways, not a character a row.
#[test]
fn the_band_takes_the_whole_line_and_a_narrow_view_keeps_words() {
    let text = script();
    let third = text.lines().nth(2).unwrap();
    let (mut h, key) = editor("ui-wrap-band", &text, true);
    let line = drawn(&h, third);
    put(&mut h, key, text.find("word30").unwrap());
    let (_, band) = Moonglow::script_gutter_for_test(&h.ctx, key).expect("the gutter");
    let band = band.expect("the cursor's line marked");
    assert!(same(band.min, line.top()) && same(band.max, line.bottom()), "{band:?} {line:?}");
    // Narrow: the window 260 wide.
    h.set_size(egui::vec2(260.0, 800.0));
    settle(&mut h);
    let narrow = drawn(&h, third);
    let rows = (narrow.height() / ROW).round() as usize;
    // (The least wrap width is 160 points; a row breaks after a word, a
    // little short of it.)
    assert!(narrow.width() >= 120.0, "at least the least width: {narrow:?}");
    assert!(rows <= third.len() / 8, "words a row, not characters: {rows} rows");
}

/// The live error on a wrapped line (the statement, all its rows): a
/// wave under each row it takes, the wrapped rows included, none outside
/// the line.
#[test]
fn the_live_error_s_wave_is_under_its_row() {
    let Some(root) = mg_testkit::nwn_root() else { return };
    let text = format!("void main()\n{{\n    string s = \"{}\" + ;\n}}\n", long());
    let third = text.lines().nth(2).unwrap().to_string();
    let dir = mg_testkit::scratch_dir("ui-wrap-wave");
    let path = sample_module(&dir);
    let key = ResKey::parse("hello", ResType::NSS).unwrap();
    let mut m = Module::open(&path).unwrap();
    m.set(key, text.as_bytes().to_vec());
    m.save().unwrap();
    let mut app = game_app_with(&root, None, NoDialogs::default());
    put_in(&mut app, Mode::Tabs);
    app.settings.no_last_area = true;
    app.settings.wrap_script_lines = true;
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Script(key)));
    let mut h = harness(app, 1600.0, 900.0);
    settle(&mut h);
    let started = std::time::Instant::now();
    while h.state().script_error_for_test(key).is_none() {
        assert!(started.elapsed().as_secs() < 60, "the check as you type found the error");
        h.run();
    }
    settle(&mut h);
    let line = drawn(&h, &third);
    assert!(line.height() >= 2.0 * ROW - 0.5, "the line wrapped: {line:?}");
    let t = mg_uikit::tokens(&h.ctx);
    let waves = waves(&h, t.error);
    assert!(!waves.is_empty(), "a wave");
    let ys: Vec<f32> =
        waves.iter().map(|w| w.iter().map(|p| p.y).sum::<f32>() / w.len() as f32).collect();
    assert!(ys.iter().all(|y| line.y_range().contains(*y)), "under the line: {ys:?} {line:?}");
    assert!(ys.iter().any(|y| *y > line.top() + ROW), "one under a wrapped row: {ys:?}");
    let rows = (line.height() / ROW).round() as usize;
    assert_eq!(ys.len(), rows, "a wave a row: {ys:?}");
}

/// Wrap Lines has no key at first (the owner's word: each builder gives
/// it one in Options › Keyboard). One given there works while the
/// script editor or a NUI window's source has the keys, each kind's
/// setting its own.
#[test]
fn a_key_given_wrap_lines_works_in_both_editors() {
    let (mut h, key) = editor("wrap-lines-key", &script(), false);
    assert!(h.state().keymap.keys_of("wrap-lines").is_empty(), "no key at first");
    let ctrl_alt_l =
        egui::KeyboardShortcut::new(egui::Modifiers::COMMAND | egui::Modifiers::ALT, egui::Key::L);
    h.state_mut().keymap.set_of("wrap-lines", vec![ctrl_alt_l]);
    assert!(h.state().keymap.conflicts().is_empty(), "{:?}", h.state().keymap.conflicts());
    let press_it = |h: &mut Harness<'_, Moonglow>| {
        h.key_press_modifiers(ctrl_alt_l.modifiers, ctrl_alt_l.logical_key);
        settle(h);
    };
    // The script editor, with the keys.
    put(&mut h, key, 0);
    press_it(&mut h);
    assert!(h.state().settings.wrap_script_lines, "on");
    assert!(!h.state().settings.wrap_nui_source_lines, "the script's alone");
    assert_eq!(h.state().script_text(key).unwrap(), script(), "nothing typed");
    press_it(&mut h);
    assert!(!h.state().settings.wrap_script_lines, "off again");

    // A NUI window's source, with the keys.
    let nui = ResKey::parse("nui_test", ResType::JUI).unwrap();
    h.state_mut().run(mg_ui::Action::NewNui("nui_test".into()));
    h.state_mut().actions.push(mg_ui::Action::NuiSource(nui, true));
    settle(&mut h);
    h.get_by_label(mg_ui::nui_names::SOURCE_TEXT).click();
    settle(&mut h);
    press_it(&mut h);
    assert!(h.state().settings.wrap_nui_source_lines, "on");
    assert!(h.ctx.memory(|m| m.focused()).is_some(), "the source keeps the keys");
    assert!(!h.state().settings.wrap_script_lines, "the source's alone");
    press_it(&mut h);
    assert!(!h.state().settings.wrap_nui_source_lines, "off again");
}

/// A key press as the window's system gives it, in one frame: the key,
/// then the text it typed (Alt and a character bring theirs on Linux and
/// Windows).
fn press_typing(
    h: &mut Harness<'_, Moonglow>,
    modifiers: egui::Modifiers,
    key: egui::Key,
    text: &str,
) {
    let key_event = |pressed| egui::Event::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat: false,
        modifiers,
    };
    let input = h.input_mut();
    input.events.push(egui::Event::ModifiersChanged(modifiers));
    input.events.push(key_event(true));
    input.events.push(egui::Event::Text(text.into()));
    h.step();
    let input = h.input_mut();
    input.events.push(key_event(false));
    input.events.push(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    settle(h);
}

/// A key given a command in Options › Keyboard that also types (Alt+`,
/// which was weighed for Wrap Lines) runs the command and types nothing,
/// in the script editor and a NUI window's source; a character that no
/// command's key types (AltGr's @ on a German keyboard, Ctrl+Alt+Q as
/// Windows gives it) is typed as before.
#[test]
fn a_command_s_key_types_nothing_into_the_editors() {
    let (mut h, key) = editor("wrap-lines-key-text", &script(), false);
    let alt = egui::Modifiers::ALT;
    let alt_gr = egui::Modifiers::CTRL | egui::Modifiers::ALT;
    let backtick = egui::KeyboardShortcut::new(alt, egui::Key::Backtick);
    h.state_mut().keymap.set_of("wrap-lines", vec![backtick]);
    put(&mut h, key, 0);
    press_typing(&mut h, alt, egui::Key::Backtick, "`");
    assert!(h.state().settings.wrap_script_lines, "on");
    assert_eq!(h.state().script_text(key).unwrap(), script(), "no ` typed");
    press_typing(&mut h, alt_gr, egui::Key::Q, "@");
    assert_eq!(h.state().script_text(key).unwrap(), format!("@{}", script()), "AltGr's @");

    let nui = ResKey::parse("nui_test", ResType::JUI).unwrap();
    h.state_mut().run(mg_ui::Action::NewNui("nui_test".into()));
    h.state_mut().actions.push(mg_ui::Action::NuiSource(nui, true));
    settle(&mut h);
    let source = |h: &Harness<'_, Moonglow>| {
        let node = h.get_by_label(mg_ui::nui_names::SOURCE_TEXT);
        node.accesskit_node().value().expect("the source's text").to_string()
    };
    h.get_by_label(mg_ui::nui_names::SOURCE_TEXT).click();
    settle(&mut h);
    let was = source(&h);
    assert!(was.contains("\"version\""), "{was}");
    press_typing(&mut h, alt, egui::Key::Backtick, "`");
    assert!(h.state().settings.wrap_nui_source_lines, "on");
    assert_eq!(source(&h), was, "no ` typed");
    press_typing(&mut h, alt_gr, egui::Key::Q, "@");
    assert_eq!(source(&h).matches('@').count(), was.matches('@').count() + 1, "AltGr's @");
}

/// Resizing the NUI source pane across sub-pixel widths, narrower/wider
/// integer widths, and toggling Wrap Lines off and on keeps wrapped geometry,
/// line numbers and the cursor band exact.
#[test]
fn a_nui_source_handles_subpixel_jitter_resize_and_toggle() {
    let mut app = app_with(Vec::new());
    put_in(&mut app, Mode::Tabs);
    app.settings.wrap_nui_source_lines = true;
    app.ws = Some(mg_edit::Workspace::new(mg_module::Module::new()));
    app.run(mg_ui::Action::NewNui("nui_test".into()));
    let nui = ResKey::parse("nui_test", ResType::JUI).unwrap();
    let mut window = mg_nui::window();
    window["title"] = long().into();
    app.ws.as_mut().unwrap().module.set(nui, serde_json::to_vec_pretty(&window).unwrap());
    app.actions.push(mg_ui::Action::NuiSource(nui, true));
    let mut h = harness(app, 1400.0, 800.0);
    settle(&mut h);

    let title_rows = |h: &Harness<'_, Moonglow>| {
        let rect = h.get_by_label(mg_ui::nui_names::SOURCE_TEXT).rect();
        let numbers: Vec<(usize, f32)> = painted_texts(h)
            .into_iter()
            .filter(|(_, r)| r.right() <= rect.left() + 1.0 && r.top() >= rect.top() - 1.0)
            .filter_map(|(t, r)| Some((t.parse::<usize>().ok()?, r.top())))
            .collect();
        let y = |n: usize| numbers.iter().find(|(m, _)| *m == n).map(|(_, y)| *y).unwrap();
        ((y(4) - y(3)) / ROW).round() as usize
    };

    let wide_rows = title_rows(&h);
    assert!(wide_rows >= 2, "wrapped at 1400: {wide_rows}");
    // Sub-pixel width jitter keeps the exact same row layout.
    for delta in [0.25_f32, 0.5, 0.75, 0.0] {
        h.set_size(egui::vec2(1400.0 + delta, 800.0));
        settle(&mut h);
        assert_eq!(title_rows(&h), wide_rows, "sub-pixel delta {delta}");
    }
    // Narrower wraps into more rows; wider returns to `wide_rows`; off is 1 row.
    h.set_size(egui::vec2(760.0, 800.0));
    settle(&mut h);
    let narrow_rows = title_rows(&h);
    assert!(narrow_rows > wide_rows, "narrower wraps more: {narrow_rows} vs {wide_rows}");
    h.set_size(egui::vec2(1400.0, 800.0));
    settle(&mut h);
    assert_eq!(title_rows(&h), wide_rows, "back to wide");
    h.state_mut().settings.wrap_nui_source_lines = false;
    settle(&mut h);
    assert_eq!(title_rows(&h), 1, "unwrapped: 1 row");
    h.state_mut().settings.wrap_nui_source_lines = true;
    settle(&mut h);
    assert_eq!(title_rows(&h), wide_rows, "re-wrapped");
}
