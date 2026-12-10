//! Closing the hak editor after a file was added to its hak, by every
//! route the window has (the tab's ×, its window's ×, Close Tab, the
//! foot's OK and Cancel, Escape, the window's X, File › Exit and File ›
//! Close), answering every question each asks: a builder's report against
//! 4.0 said the editor would not close. The window's X asked of "the new
//! module" with none open; once the hak's question was answered, Exit and
//! Close were dropped with nothing on screen; a save that failed (the
//! added file gone from disk by then) said why only in the log, and its
//! question came back for ever; Don't Save on the module's question
//! dropped the hak's changes unasked; and a changed hak outlived its tab.
//!
//! One test runs the matrix of cells, each on a window of its own, holds
//! each to what the fixed window does, and writes what each ended in to
//! `target/test-output/hak-closing/matrix.md`; it fails once, at the end,
//! naming the cells that deviate. Everyday runs use an orthogonal covering
//! matrix (`compact_cells`) that exercises every route, variant, kind,
//! setting, answer sequence, and a background-job sample; set
//! `HAK_CLOSING_FULL=1` or `MOONGLOW_FULL_CORPUS=1` for the full Cartesian
//! matrix (`full_cells`). `HAK_CLOSING_ONLY=<text>` filters `full_cells` to
//! the cells whose name has that text. The tests after it are the cases the
//! matrix leaves out: several changed documents at once, a failed save put
//! right, the documents following their tabs, and the 2DA and tileset editors.
//!
//! (Jobs as the app runs them, in the background, everywhere; at once
//! (`bg0`) for a sample: they gave the same end in every cell. A module
//! listing the hak in its hak list was a setting of its own; without the
//! game installed nothing reads the list, and it ended as the module that
//! does not, so it is left out.)

use std::path::{Path, PathBuf};

use crate::common::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Setting {
    /// No module open.
    NoModule,
    /// A saved module that does not list the hak.
    Module,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A hak opened from its file, a new file added by Add Files….
    Opened,
    /// The same, the file added one the hak has, Replace answered.
    Replaced,
    /// A new hak, a file added; its Save asks where and is given a path.
    NewSaved,
    /// The same, the save dialog canceled.
    NewCanceled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route {
    /// egui_dock's × on the hak's tab.
    TabX,
    /// The × of the window the tab is in (egui_dock's close-all).
    DockWindowX,
    /// `Action::CloseTabs` (middle click, Close Others / All).
    CloseTabs,
    /// Ctrl+W, the close-tab command.
    CtrlW,
    /// The foot's OK.
    FootOk,
    /// The foot's Cancel.
    FootCancel,
    /// Escape over the tab: nothing, by design (Escape cancels the
    /// windows `tabs.rs` lists, Properties windows, not an editor).
    Escape,
    /// The OS window's X (`Action::CloseWindow`, as `apps/moonglow` pushes).
    WindowX,
    /// File › Exit.
    FileExit,
    /// File › Close.
    FileClose,
}

impl Route {
    fn closes_tab(self) -> bool {
        !matches!(self, Route::WindowX | Route::FileExit | Route::FileClose)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answer {
    Save,
    DontSave,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    Plain,
    /// The editor's own Save pressed before the route.
    EditorSaveFirst,
    /// The route pressed while the Save Hak job runs (window routes): it
    /// is refused with a line in the log, by design (nothing replaces the
    /// module or closes the window under a job, whose window is on
    /// screen); the route again once it is done. (The route is taken in
    /// the frame the Save is, so that it runs under the job every time.)
    WhileSaving,
    /// The added file deleted from disk before the route.
    FileDeleted,
    /// The hak's target can't be written (under a plain file).
    Unwritable,
    /// The module changed too (a table added to it), so that its own
    /// question comes first.
    ModuleChanged,
}

#[derive(Clone, Debug)]
struct Cell {
    variant: Variant,
    setting: Setting,
    kind: Kind,
    route: Route,
    answers: Vec<Answer>,
    background: bool,
}

impl Cell {
    fn name(&self) -> String {
        let answers: Vec<String> = self.answers.iter().map(|a| format!("{a:?}")).collect();
        format!(
            "{:?}/{:?}/{:?}/{:?}/{}/bg{}",
            self.variant,
            self.setting,
            self.kind,
            self.route,
            answers.join("+"),
            u8::from(self.background)
        )
    }

    fn failing(&self) -> bool {
        matches!(self.variant, Variant::FileDeleted | Variant::Unwritable)
    }
}

/// A question as asked.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Q {
    /// "Save changes to" the hak, by its name.
    Hak,
    /// "Save changes to sample.mod?"
    Module,
    /// The window's X with nothing unsaved.
    CloseMoonglow,
    /// Anything else ("the new module").
    Other(String),
}

fn q_of(text: &str) -> Q {
    match text {
        "Close Moonglow?" => Q::CloseMoonglow,
        "Save changes to sample.mod?" => Q::Module,
        t if ["mine.hak?", "new.hak?", "New hak?"].iter().any(|n| t.ends_with(n)) => Q::Hak,
        t => Q::Other(t.to_string()),
    }
}

/// What a cell ended in.
#[derive(Debug, Default)]
struct Obs {
    clean_before: bool,
    route_note: String,
    asked: Vec<Q>,
    answered: Vec<Answer>,
    on_screen: Vec<String>,
    quit_requested: bool,
    tab_open: bool,
    haks: usize,
    /// Side documents left without a tab.
    orphans: usize,
    dirty: Option<bool>,
    confirm_discard: Option<String>,
    side_then: Option<String>,
    busy: bool,
    module_open: bool,
    on_disk: String,
    goal: bool,
    /// Why a save failed, seen outside the log panel (the question, the
    /// editor's foot) at some point.
    reason_seen: bool,
    retry: Option<String>,
    during_job: Option<String>,
    log_tail: Vec<String>,
}

/// What the fixed window does in a cell.
#[derive(Debug, PartialEq)]
struct Want {
    asked: Vec<Q>,
    goal: bool,
    /// A question still on screen at the end (a Save that can't be done,
    /// answered five times).
    asking: bool,
    on_disk: &'static str,
    reason_seen: bool,
    /// The route done a second time (after a job refused it).
    retried: bool,
}

const ADDED: &str = "mg_new.2da";
const REPLACED: &str = "mg_a.2da";
const NEW_TABLE: &str = "2DA V2.0\n\n   Label\n0  added\n";
/// The questions answered in a cell at most.
const MOST: usize = 5;

/// The hak a test opens: two tables, written by Moonglow's own hak code.
fn author_hak(path: &Path, src: &Path) {
    let a = src.join("orig_a").join("mg_a.2da");
    let b = src.join("orig_b").join("mg_b.2da");
    for (f, t) in [(&a, "a"), (&b, "b")] {
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, format!("2DA V2.0\n\n   Label\n0  {t}\n")).unwrap();
    }
    let mut hak = mg_module::hak_edit::Hak::new();
    hak.add_files(&[a, b]);
    hak.save(Some(path)).unwrap();
}

/// A saved module.
fn module(dir: &Path) -> PathBuf {
    let mut m = Module::new();
    let mut info = Gff::new(*b"IFO ");
    info.root.write(&ifo::MOD_TAG, ExoString::from("SAMPLE"));
    m.set_info(&info).unwrap();
    m.set(ResKey::parse("hello", ResType::NSS).unwrap(), b"void main() { }\n".to_vec());
    let path = dir.join("sample.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    path
}

/// The rect of the dock leaf `tab` is in, and of its body.
fn leaf_rects(h: &Harness<'_, Moonglow>, tab: &Tab) -> Option<(egui::Rect, egui::Rect)> {
    h.state()
        .dock
        .iter_leaves()
        .find(|(_, l)| l.tabs.contains(tab))
        .map(|(_, l)| (l.rect, l.viewport))
}

/// Clicks the last button `label` inside the hak's leaf (its header's
/// since M4's U21: Add Files…, Save, OK, Cancel; a command in its More
/// opened for it): whether one was. Undo and Redo are the Top Bar's since
/// U21: the command's keys with the pointer over the editor.
fn click_in_tab(h: &mut Harness<'_, Moonglow>, tab: &Tab, label: &str) -> bool {
    let Some((rect, _)) = leaf_rects(h, tab) else { return false };
    if matches!(label, "Undo" | "Redo") {
        h.hover_at(rect.center());
        h.run_steps(1);
        let shift = if label == "Redo" { egui::Modifiers::SHIFT } else { egui::Modifiers::NONE };
        h.key_press_modifiers(egui::Modifiers::COMMAND | shift, egui::Key::Z);
        return true;
    }
    let in_leaf = |h: &Harness<'_, Moonglow>| {
        h.query_all_by_label(label)
            .filter(|n| n.accesskit_node().bounding_box().is_some())
            .rfind(|n| rect.contains_rect(n.rect()))
            .map(|n| n.rect())
    };
    if in_leaf(h).is_none() {
        // (In the header's More at this width: opened for it.)
        let more = h
            .query_all_by_label(mg_uikit::header::MORE)
            .filter(|n| n.accesskit_node().bounding_box().is_some())
            .rfind(|n| rect.contains_rect(n.rect()));
        let Some(more) = more else { return false };
        more.click();
        h.run_steps(2);
    }
    // (In the leaf, or in its header's More: never the Top Bar's.)
    let more = h
        .query_by_label(&mg_uikit::header::more_name(mg_ui::hak_view::HAK_HEADER))
        .and_then(|m| m.query_all_by_label(label).next().map(|n| n.rect()));
    let node = h
        .query_all_by_label(label)
        .filter(|n| n.accesskit_node().bounding_box().is_some())
        .rfind(|n| rect.contains_rect(n.rect()) || Some(n.rect()) == more);
    match node {
        Some(n) => {
            n.click();
            true
        }
        None => false,
    }
}

/// The pointer's first button pressed or let go at `pos`: one input
/// event, so a frame of its own at the next step (`press` adds two for
/// the modifiers).
fn pointer(h: &Harness<'_, Moonglow>, pos: egui::Pos2, pressed: bool) {
    let (button, modifiers) = (egui::PointerButton::Primary, egui::Modifiers::NONE);
    h.event(egui::Event::PointerButton { pos, button, pressed, modifiers });
}

/// Where the last button `label` inside the hak's leaf is.
fn button_in_tab(h: &Harness<'_, Moonglow>, tab: &Tab, label: &str) -> Option<egui::Rect> {
    let (rect, _) = leaf_rects(h, tab)?;
    h.query_all_by_label(label).rfind(|n| rect.contains_rect(n.rect())).map(|n| n.rect())
}

/// A node's text: a label's is its value (AccessKit's way).
fn text_of(n: &egui_kittest::Node<'_>) -> Option<String> {
    let a = n.accesskit_node();
    a.label().or_else(|| a.value())
}

/// The questions on screen.
fn questions(h: &Harness<'_, Moonglow>) -> Vec<String> {
    let mut out: Vec<String> =
        h.query_all_by_label_contains("Save changes to").filter_map(|n| text_of(&n)).collect();
    if h.query_all_by_label("Close Moonglow?").next().is_some() {
        out.push("Close Moonglow?".into());
    }
    out
}

/// What is on screen of the windows a close can show.
fn on_screen(h: &Harness<'_, Moonglow>) -> Vec<String> {
    let mut out = questions(h);
    for probe in ["Unsaved Changes", "more tab", "Save Hak", "still running", "could not be saved"]
    {
        let found: Vec<String> = h
            .query_all_by_label_contains(probe)
            .filter_map(|n| text_of(&n))
            .filter(|l| !out.contains(l))
            .collect();
        out.extend(found);
    }
    out
}

/// Whether why a save failed is on screen outside the log panel (whose
/// lines begin with their time): in a question, under an editor.
fn reason_shown(h: &Harness<'_, Moonglow>) -> usize {
    let in_log = |t: &str| {
        let b = t.as_bytes();
        b.len() > 9 && b[2] == b':' && b[5] == b':' && b[8] == b' '
    };
    h.query_all_by_label_contains("could not be saved")
        .filter_map(|n| text_of(&n))
        .filter(|t| !in_log(t))
        .count()
}

/// Settles, without a panic hiding the rest of a cell (said in `note`).
fn settle_noting(h: &mut Harness<'_, Moonglow>, note: &mut String) {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| settle(h)));
    if let Err(e) = r {
        note.push_str(&format!(" [settle: {}]", panic_text(&e)));
    }
}

/// Settles until `done` holds (`what` names what is waited for), at most
/// [`SETTLE_TIME`]: for what comes a frame or more after the window's
/// own work is over (tabs put back after a module is opened).
fn wait_for(
    h: &mut Harness<'_, Moonglow>,
    what: &str,
    done: impl Fn(&Harness<'_, Moonglow>) -> bool,
) {
    let started = std::time::Instant::now();
    loop {
        settle(h);
        if done(h) {
            return;
        }
        assert!(started.elapsed() < SETTLE_TIME, "{what} never came");
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

fn panic_text(e: &Box<dyn std::any::Any + Send>) -> String {
    e.downcast_ref::<String>()
        .cloned()
        .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_else(|| "panic".into())
}

/// Answers the questions that come, in turn, `answers` (the last for the
/// rest), at most [`MOST`] in all: what was asked and answered.
fn answer_all(h: &mut Harness<'_, Moonglow>, answers: &[Answer], obs: &mut Obs, note: &mut String) {
    loop {
        settle_noting(h, note);
        obs.reason_seen |= reason_shown(h) > 0;
        let q = questions(h);
        if q.is_empty() || obs.answered.len() >= MOST {
            return;
        }
        let n = obs.answered.len();
        let answer = answers[n.min(answers.len() - 1)];
        obs.asked.push(match q.as_slice() {
            [one] => q_of(one),
            more => Q::Other(more.join(" & ")),
        });
        obs.answered.push(answer);
        let label = match (answer, q.iter().any(|q| q == "Close Moonglow?")) {
            (Answer::Cancel, _) => "Cancel",
            (_, true) => "Close Moonglow",
            (Answer::Save, _) => "Save",
            (Answer::DontSave, _) => "Don't Save",
        };
        let Some(node) = h.query_all_by_label(label).last() else {
            note.push_str(&format!(" [no {label} button]"));
            return;
        };
        node.click();
    }
}

/// The menu item `item` on screen (by its label, or the text it begins),
/// not one of `before` (what was named so before the menu opened: a
/// window's Close, where the item is File › Close).
fn menu_item<'t>(
    h: &'t Harness<'_, Moonglow>,
    item: &'t str,
    before: &[egui::Rect],
) -> Option<egui_kittest::Node<'t>> {
    let new = |n: &egui_kittest::Node<'_>| !before.contains(&n.rect());
    h.query_all_by_label(item).rfind(new).or_else(|| {
        h.query_all_by_label_contains(item)
            .filter(new)
            .rfind(|n| text_of(n).is_some_and(|t| t.starts_with(item)))
    })
}

/// Opens a menu of the menu bar and clicks its item: whether it was there
/// (what was found instead goes into `note`).
fn menu(h: &mut Harness<'_, Moonglow>, name: &str, item: &str, note: &mut String) -> bool {
    let Some(m) = h.query_all_by_label(name).next() else {
        note.push_str(&format!(" [no {name} menu]"));
        return false;
    };
    let before: Vec<egui::Rect> = h.query_all_by_label(item).map(|n| n.rect()).collect();
    m.click();
    // (Until the menu is open and its item laid out, at most
    // `SETTLE_TIME`.)
    let started = std::time::Instant::now();
    loop {
        settle_noting(h, note);
        if menu_item(h, item, &before).is_some() || started.elapsed() > SETTLE_TIME {
            break;
        }
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let Some(i) = menu_item(h, item, &before) else {
        let prefix: String = item.chars().take(2).collect();
        let seen: Vec<String> =
            h.query_all_by_label_contains(&prefix).filter_map(|n| text_of(&n)).collect();
        note.push_str(&format!(" [{name} › {item} not found; seen {seen:?}]"));
        return false;
    };
    i.click();
    settle_noting(h, note);
    true
}

/// Does the route once.
fn do_route(h: &mut Harness<'_, Moonglow>, route: Route, tab: &Tab, note: &mut String) {
    match route {
        Route::TabX => {
            if leaf_rects(h, tab).is_some() {
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    click_tab_close(h, tab);
                }));
                if let Err(e) = r {
                    note.push_str(&format!(" [tab ×: {}]", panic_text(&e)));
                }
            }
        }
        Route::DockWindowX => {
            if leaf_rects(h, tab).is_some() {
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    click_window_close(h, tab);
                }));
                if let Err(e) = r {
                    note.push_str(&format!(" [window ×: {}]", panic_text(&e)));
                }
            }
        }
        Route::CloseTabs => {
            h.state_mut().actions.push(mg_ui::Action::CloseTabs(vec![tab.clone()]));
            settle_noting(h, note);
        }
        Route::CtrlW => {
            if let Some((_, body)) = leaf_rects(h, tab) {
                click_pos(h, body.center());
                settle_noting(h, note);
            }
            h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::W);
            settle_noting(h, note);
        }
        Route::FootOk | Route::FootCancel => {
            let label = if route == Route::FootOk { "OK" } else { "Cancel" };
            if !click_in_tab(h, tab, label) {
                note.push_str(&format!(" [no {label} in the tab]"));
            }
            settle_noting(h, note);
        }
        Route::Escape => {
            if let Some((_, body)) = leaf_rects(h, tab) {
                h.hover_at(body.center());
                settle_noting(h, note);
            }
            h.key_press(egui::Key::Escape);
            settle_noting(h, note);
        }
        Route::WindowX => {
            h.state_mut().actions.push(mg_ui::Action::CloseWindow);
            settle_noting(h, note);
        }
        Route::FileExit => {
            if !menu(h, "File", "Exit", note) {
                h.state_mut().actions.push(mg_ui::Action::Quit);
                settle_noting(h, note);
            }
        }
        Route::FileClose => {
            if !menu(h, "File", "Close", note) {
                h.state_mut().actions.push(mg_ui::Action::Close);
                settle_noting(h, note);
            }
        }
    }
}

fn goal(h: &Harness<'_, Moonglow>, route: Route, tab: &Tab) -> bool {
    match route {
        Route::WindowX | Route::FileExit => h.state().quit_requested,
        Route::FileClose => h.state().ws.is_none(),
        _ => h.state().dock.find_tab(tab).is_none(),
    }
}

/// Side documents whose tab is not in the dock.
fn orphans(app: &Moonglow) -> usize {
    let tabs = (app.haks.iter().map(|d| Tab::Hak(d.id)))
        .chain(app.tables.iter().map(|d| Tab::Table(d.id)))
        .chain(app.tilesets.iter().map(|d| Tab::Tileset(d.id)));
    tabs.filter(|t| app.dock.find_tab(t).is_none()).count()
}

fn run_cell(cell: &Cell, dir: &Path) -> Obs {
    let mut obs = Obs::default();
    let mut note = String::new();
    std::fs::create_dir_all(dir).unwrap();
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    let hak_path = dir.join("mine.hak");
    let new_path = dir.join("new.hak");
    std::fs::write(dir.join("a_file"), "x").unwrap();
    let (added, key_name) = match cell.kind {
        Kind::Replaced => (src.join(REPLACED), "mg_a"),
        _ => (src.join(ADDED), "mg_new"),
    };
    std::fs::write(&added, NEW_TABLE).unwrap();
    if matches!(cell.kind, Kind::Opened | Kind::Replaced) {
        author_hak(&hak_path, &src);
    }
    let save = match (cell.kind, cell.variant) {
        (Kind::NewSaved, Variant::Unwritable) => vec![dir.join("a_file").join("new.hak")],
        (Kind::NewSaved, _) => vec![new_path.clone()],
        _ => Vec::new(),
    };
    let dialogs = NoDialogs { open_many: vec![vec![added.clone()]], save, ..Default::default() };
    let mut app = Moonglow::new(None, Box::new(dialogs));
    app.settings.no_last_area = true;
    if cell.setting == Setting::Module {
        app.open_module(&module(dir));
    }
    app.background_jobs = cell.background;
    let mut h = harness(app, 1600.0, 1000.0);
    settle_noting(&mut h, &mut note);
    obs.clean_before = !h.state().has_unsaved_work();
    let id = match cell.kind {
        Kind::Opened | Kind::Replaced => mg_ui::hak_view::open_at(h.state_mut(), &hak_path),
        Kind::NewSaved | Kind::NewCanceled => {
            mg_ui::hak_view::new_hak(h.state_mut());
            h.state().haks.last().map(|d| d.id)
        }
    }
    .expect("the hak opened");
    let tab = Tab::Hak(id);
    settle_noting(&mut h, &mut note);
    // Add Files…, through the editor's button.
    assert!(click_in_tab(&mut h, &tab, "Add Files…"), "the editor's Add Files… button");
    settle_noting(&mut h, &mut note);
    if cell.kind == Kind::Replaced {
        let replace = h.query_all_by_label("Replace 1").last();
        assert!(replace.is_some(), "the Replace question: {:?}", on_screen(&h));
        replace.unwrap().click();
        settle_noting(&mut h, &mut note);
    }
    let dirty = |h: &Harness<'_, Moonglow>| {
        h.state().haks.iter().find(|d| d.id == id).map(|d| d.hak.is_dirty())
    };
    assert_eq!(dirty(&h), Some(true), "the file added: {:?}", h.state().log.entries);
    match cell.variant {
        Variant::EditorSaveFirst => {
            assert!(click_in_tab(&mut h, &tab, "Save"), "the editor's Save");
            settle_noting(&mut h, &mut note);
        }
        Variant::FileDeleted => std::fs::remove_file(&added).unwrap(),
        Variant::Unwritable if cell.kind != Kind::NewSaved => {
            let d = h.state_mut().haks.iter_mut().find(|d| d.id == id).unwrap();
            d.hak.path = Some(dir.join("a_file").join("mine.hak"));
        }
        Variant::ModuleChanged => {
            let key = ResKey::parse("mystore", ResType::TWODA).unwrap();
            h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
                "A table",
                vec![mg_edit::Edit::SetResource { key, data: Some(SMALL_TABLE.to_vec()) }],
            )));
            settle_noting(&mut h, &mut note);
            let modified = h.state().ws.as_ref().is_some_and(|ws| ws.is_modified());
            assert!(modified, "the module changed: {:?}", h.state().log.entries);
        }
        _ => {}
    }
    if cell.variant == Variant::WhileSaving {
        // The editor's Save as a job, and the route in the frame it is
        // taken in: the Save is taken as the editor is drawn, which starts
        // the job, and the route runs with the frame's actions, after the
        // editors; the job is over only at a later frame's start
        // (`poll_job`), however soon its thread is done. (Pushed at the
        // next frame, the route raced the thread: done before that frame
        // began, the job was over and the route not refused.) The button
        // pressed, then the route pushed and the button let go, alone: a
        // harness step is a frame for each input event queued, and a
        // click's three (the pointer there, pressed, let go) ran the route
        // in the first, before the Save.
        let at = button_in_tab(&h, &tab, "Save").expect("the editor's Save").center();
        h.hover_at(at);
        pointer(&h, at, true);
        h.step();
        assert!(!h.state().busy(), "nothing under way before the Save");
        let action = match cell.route {
            Route::WindowX => mg_ui::Action::CloseWindow,
            _ => mg_ui::Action::Quit,
        };
        h.state_mut().actions.push(action);
        pointer(&h, at, false);
        h.step();
        let busy = h.state().busy();
        let refused = h.state().log.entries.iter().any(|(_, m)| m.contains("is still running"));
        obs.during_job = Some(format!(
            "busy {busy}, refused {refused}, quit {}, confirm {:?}",
            h.state().quit_requested,
            h.state().confirm_discard,
        ));
    } else {
        do_route(&mut h, cell.route, &tab, &mut note);
    }
    answer_all(&mut h, &cell.answers, &mut obs, &mut note);
    obs.goal = goal(&h, cell.route, &tab);
    // (Refused under the job: the route again, once it is done.)
    if cell.variant == Variant::WhileSaving && !obs.goal {
        let before = obs.answered.len();
        do_route(&mut h, cell.route, &tab, &mut note);
        answer_all(&mut h, &cell.answers, &mut obs, &mut note);
        obs.goal = goal(&h, cell.route, &tab);
        obs.retry = Some(format!("again: {} more questions", obs.answered.len() - before));
    }
    let s = h.state();
    obs.on_screen = on_screen(&h);
    obs.quit_requested = s.quit_requested;
    obs.tab_open = s.dock.find_tab(&tab).is_some();
    obs.haks = s.haks.len();
    obs.orphans = orphans(s);
    obs.dirty = dirty(&h);
    obs.confirm_discard = s.confirm_discard.as_ref().map(|a| format!("{a:?}"));
    obs.side_then = s.side_then.as_ref().map(|a| format!("{a:?}"));
    obs.busy = s.busy();
    obs.module_open = s.ws.is_some();
    obs.log_tail = s.log.entries.iter().rev().take(4).rev().map(|(_, m)| m.clone()).collect();
    let file = match cell.kind {
        Kind::Opened | Kind::Replaced => hak_path.clone(),
        _ => new_path.clone(),
    };
    let key = ResKey::parse(key_name, ResType::TWODA).unwrap();
    obs.on_disk = match mg_module::hak_edit::Hak::open(&file) {
        Err(_) if !file.exists() => "no file".into(),
        Err(e) => format!("unreadable: {e}"),
        Ok(hak) => match hak.data(key) {
            Ok(d) if d == NEW_TABLE.as_bytes() => "has the added file".into(),
            Ok(_) => "old copy only".into(),
            Err(_) => "without it".into(),
        },
    };
    obs.route_note = note.trim().to_string();
    obs
}

/// What the window does in `cell` once fixed.
fn want(cell: &Cell) -> Want {
    use Answer::*;
    let failing = cell.failing();
    // (A Save of the hak that is done: not where its file or its target
    // fails, nor where the save dialog is canceled.)
    let saves = !failing && cell.kind != Kind::NewCanceled;
    let answer = |n: usize| cell.answers[n.min(cell.answers.len() - 1)];
    let mut w = Want {
        asked: Vec::new(),
        goal: false,
        asking: false,
        on_disk: "",
        reason_seen: false,
        retried: false,
    };
    let mut saved = false;
    // The hak's question, from the `n`th answer on: Save again and again
    // where it can't be done, at most [`MOST`] questions in all.
    let hak_question = |w: &mut Want, saved: &mut bool| loop {
        if w.asked.len() >= MOST {
            w.asking = true;
            return;
        }
        let a = answer(w.asked.len());
        w.asked.push(Q::Hak);
        match a {
            Save if saves => {
                *saved = true;
                w.goal = true;
                return;
            }
            Save => w.reason_seen |= failing,
            DontSave => {
                w.goal = true;
                return;
            }
            Cancel => return,
        }
    };
    let clean = cell.variant == Variant::EditorSaveFirst && cell.kind != Kind::NewCanceled;
    if clean || cell.variant == Variant::WhileSaving {
        // Saved before the route: nothing of the hak's is asked.
        saved = true;
        match cell.route {
            Route::Escape => {}
            Route::WindowX => {
                w.asked.push(Q::CloseMoonglow);
                w.goal = answer(0) != Cancel;
            }
            _ => w.goal = true,
        }
        w.retried = cell.variant == Variant::WhileSaving;
    } else {
        match cell.route {
            Route::Escape => {}
            // OK saves without a question: one that fails asks it, saying
            // why; a canceled save dialog leaves the editor as it was.
            Route::FootOk if saves => {
                saved = true;
                w.goal = true;
            }
            Route::FootOk if failing => {
                w.reason_seen = true;
                hak_question(&mut w, &mut saved);
            }
            Route::FootOk => {}
            route if !route.closes_tab() && cell.variant == Variant::ModuleChanged => {
                w.asked.push(Q::Module);
                match answer(0) {
                    Cancel => {}
                    // (The module's Save saves a hak that has its file;
                    // a new one asks where, by its own question.)
                    Save if cell.kind == Kind::Opened => {
                        saved = true;
                        w.goal = true;
                    }
                    Save | DontSave => hak_question(&mut w, &mut saved),
                }
            }
            _ => hak_question(&mut w, &mut saved),
        }
    }
    w.on_disk = match (saved, cell.kind) {
        (true, _) => "has the added file",
        (false, Kind::Opened) => "without it",
        (false, Kind::Replaced) => "old copy only",
        (false, _) => "no file",
    };
    w
}

/// How `o` deviates from what the window does in `cell`.
fn deviations(cell: &Cell, o: &Obs) -> Vec<String> {
    let w = want(cell);
    let mut out = Vec::new();
    if o.asked != w.asked {
        out.push(format!("asked {:?}, not {:?}", o.asked, w.asked));
    }
    if o.goal != w.goal {
        out.push(format!("done {}, not {}", o.goal, w.goal));
    }
    let asking = !questions_in(&o.on_screen).is_empty();
    if asking != w.asking {
        out.push(format!("still asking {asking}, not {}", w.asking));
    }
    if o.on_disk != w.on_disk {
        out.push(format!("the hak's file {}, not {}", o.on_disk, w.on_disk));
    }
    if w.reason_seen && !o.reason_seen {
        out.push("the save failed and why was said only in the log".into());
    }
    if !w.reason_seen && o.reason_seen {
        out.push("a reason shown where no save failed".into());
    }
    // (Under the job the route is refused, with the job's window up and
    // nothing quit; then done again once the job is over.)
    if w.retried != o.retry.is_some() {
        out.push(format!("the route again {:?}", o.retry));
    }
    if let Some(during) = &o.during_job
        && !during.starts_with("busy true, refused true, quit false,")
    {
        out.push(format!("under the job: {during}"));
    }
    if o.orphans > 0 {
        out.push(format!("{} side documents without a tab", o.orphans));
    }
    if o.confirm_discard.is_some() {
        out.push(format!("the module's question left up: {:?}", o.confirm_discard));
    }
    if !asking && o.side_then.is_some() {
        out.push(format!("something still waits for an answer: {:?}", o.side_then));
    }
    if !o.route_note.is_empty() && o.route_note.contains('[') {
        out.push(format!("note {}", o.route_note));
    }
    out
}

fn questions_in(on_screen: &[String]) -> Vec<&String> {
    on_screen.iter().filter(|q| q.starts_with("Save changes") || *q == "Close Moonglow?").collect()
}

fn full_cells() -> Vec<Cell> {
    use Answer::*;
    let routes = [
        Route::TabX,
        Route::DockWindowX,
        Route::CloseTabs,
        Route::CtrlW,
        Route::FootOk,
        Route::FootCancel,
        Route::Escape,
        Route::WindowX,
        Route::FileExit,
        Route::FileClose,
    ];
    // (A failed save asks the same question whichever tab route asked
    // it: the ×, Close Tab and Cancel stand for the others.)
    let failing_routes = [
        Route::TabX,
        Route::CloseTabs,
        Route::FootOk,
        Route::FootCancel,
        Route::WindowX,
        Route::FileExit,
        Route::FileClose,
    ];
    let settings = [Setting::NoModule, Setting::Module];
    let kinds = [Kind::Opened, Kind::Replaced, Kind::NewSaved, Kind::NewCanceled];
    let mut out = Vec::new();
    let mut push = |variant, setting, kind, route, answers: Vec<Answer>, background| {
        if route == Route::FileClose && setting == Setting::NoModule {
            return;
        }
        out.push(Cell { variant, setting, kind, route, answers, background });
    };
    for setting in settings {
        for kind in kinds {
            // (A file replaced asks as one added: once, with no module.)
            if kind == Kind::Replaced && setting == Setting::Module {
                continue;
            }
            for route in routes {
                let mut answers = vec![vec![Save], vec![DontSave], vec![Cancel]];
                // (The window's × and Ctrl+W ask as the tab's × does.)
                if matches!(route, Route::DockWindowX | Route::CtrlW) {
                    answers = vec![vec![Save]];
                }
                if !route.closes_tab() {
                    answers.push(vec![Save, DontSave]);
                    answers.push(vec![DontSave, Save]);
                }
                for a in answers {
                    push(Variant::Plain, setting, kind, route, a, true);
                }
                push(Variant::EditorSaveFirst, setting, kind, route, vec![Save], true);
            }
        }
        for kind in [Kind::Opened, Kind::Replaced, Kind::NewSaved] {
            for route in failing_routes {
                for variant in [Variant::FileDeleted, Variant::Unwritable] {
                    if variant == Variant::Unwritable && kind == Kind::Replaced {
                        continue;
                    }
                    for a in [Save, DontSave, Cancel] {
                        push(variant, setting, kind, route, vec![a], true);
                    }
                }
            }
        }
        for kind in [Kind::Opened, Kind::NewSaved] {
            for route in [Route::WindowX, Route::FileExit] {
                for a in [Save, Cancel] {
                    push(Variant::WhileSaving, setting, kind, route, vec![a], true);
                }
            }
        }
    }
    for kind in [Kind::Opened, Kind::NewSaved, Kind::NewCanceled] {
        for route in [Route::TabX, Route::WindowX, Route::FileExit, Route::FileClose] {
            for a in [
                vec![Save],
                vec![DontSave],
                vec![Cancel],
                vec![Save, DontSave],
                vec![DontSave, Save],
            ] {
                push(Variant::ModuleChanged, Setting::Module, kind, route, a, true);
            }
        }
    }
    // Jobs run at once, a sample.
    for route in [Route::TabX, Route::FootOk, Route::WindowX, Route::FileExit] {
        for a in [vec![Save], vec![DontSave]] {
            push(Variant::Plain, Setting::NoModule, Kind::Opened, route, a.clone(), false);
            push(Variant::FileDeleted, Setting::NoModule, Kind::Opened, route, a, false);
        }
    }
    push(Variant::Plain, Setting::Module, Kind::NewSaved, Route::FileClose, vec![Save], false);
    push(
        Variant::ModuleChanged,
        Setting::Module,
        Kind::NewSaved,
        Route::WindowX,
        vec![Save],
        false,
    );
    out
}

/// Orthogonal covering matrix for everyday runs: exercises every `Route`,
/// `Variant`, `Kind`, `Setting`, `Answer` sequence, every branch of `want`,
/// and a dedicated `background = true` subset (including `WhileSaving`),
/// while running non-concurrent cells synchronously to avoid timer-tick
/// polling overhead.
fn compact_cells() -> Vec<Cell> {
    use Answer::*;
    let routes = [
        Route::TabX,
        Route::DockWindowX,
        Route::CloseTabs,
        Route::CtrlW,
        Route::FootOk,
        Route::FootCancel,
        Route::Escape,
        Route::WindowX,
        Route::FileExit,
        Route::FileClose,
    ];
    let failing_routes = [
        Route::TabX,
        Route::CloseTabs,
        Route::FootOk,
        Route::FootCancel,
        Route::WindowX,
        Route::FileExit,
        Route::FileClose,
    ];
    let mut out = Vec::new();
    let mut push = |variant, setting, kind, route, answers: Vec<Answer>, background| {
        if route == Route::FileClose && setting == Setting::NoModule {
            return;
        }
        out.push(Cell { variant, setting, kind, route, answers, background });
    };
    let setting_for = |route| {
        if route == Route::FileClose { Setting::Module } else { Setting::NoModule }
    };

    // 1. Plain across every Route (all answer paths), plus Setting::Module
    //    and every other Kind across representative tab and window routes.
    for route in routes {
        let setting = setting_for(route);
        let mut answers = vec![vec![Save], vec![DontSave], vec![Cancel]];
        if matches!(route, Route::DockWindowX | Route::CtrlW) {
            answers = vec![vec![Save]];
        }
        if !route.closes_tab() {
            answers.push(vec![Save, DontSave]);
            answers.push(vec![DontSave, Save]);
        }
        for a in answers {
            push(Variant::Plain, setting, Kind::Opened, route, a, false);
        }
    }
    for route in [Route::TabX, Route::FootOk, Route::WindowX, Route::FileExit] {
        for a in [vec![Save], vec![DontSave]] {
            push(Variant::Plain, Setting::Module, Kind::Opened, route, a, false);
        }
    }
    for kind in [Kind::Replaced, Kind::NewSaved, Kind::NewCanceled] {
        for route in [Route::TabX, Route::FootOk, Route::WindowX, Route::FileClose] {
            let setting =
                if kind == Kind::Replaced { Setting::NoModule } else { setting_for(route) };
            for a in [vec![Save], vec![DontSave], vec![Cancel]] {
                push(Variant::Plain, setting, kind, route, a, false);
            }
        }
    }

    // 2. EditorSaveFirst across every Route, plus Cancel on WindowX and
    //    NewCanceled (where the initial save dialog was canceled).
    for route in routes {
        push(Variant::EditorSaveFirst, setting_for(route), Kind::Opened, route, vec![Save], false);
    }
    push(
        Variant::EditorSaveFirst,
        Setting::NoModule,
        Kind::Opened,
        Route::WindowX,
        vec![Cancel],
        false,
    );
    for route in [Route::TabX, Route::WindowX] {
        push(
            Variant::EditorSaveFirst,
            Setting::NoModule,
            Kind::NewCanceled,
            route,
            vec![Save],
            false,
        );
    }

    // 3. Failing saves: FileDeleted across every failing route, plus
    //    Replaced, NewSaved, and Unwritable across key routes.
    for route in failing_routes {
        for a in [Save, DontSave, Cancel] {
            push(Variant::FileDeleted, setting_for(route), Kind::Opened, route, vec![a], false);
        }
    }
    for route in [Route::TabX, Route::FootOk, Route::WindowX] {
        for a in [Save, DontSave] {
            push(Variant::FileDeleted, Setting::NoModule, Kind::Replaced, route, vec![a], false);
            push(Variant::FileDeleted, Setting::Module, Kind::NewSaved, route, vec![a], false);
        }
    }
    for route in [Route::TabX, Route::FootOk, Route::WindowX, Route::FileClose] {
        for a in [Save, DontSave, Cancel] {
            push(Variant::Unwritable, setting_for(route), Kind::Opened, route, vec![a], false);
        }
    }
    for route in [Route::TabX, Route::WindowX] {
        for a in [Save, Cancel] {
            push(Variant::Unwritable, Setting::Module, Kind::NewSaved, route, vec![a], false);
        }
    }

    // 4. WhileSaving (always background = true): covers both settings, kinds,
    //    routes, and answers.
    for (setting, kind) in [(Setting::NoModule, Kind::Opened), (Setting::Module, Kind::NewSaved)] {
        for route in [Route::WindowX, Route::FileExit] {
            for a in [Save, Cancel] {
                push(Variant::WhileSaving, setting, kind, route, vec![a], true);
            }
        }
    }

    // 5. ModuleChanged: covers Opened (module Save saves hak directly),
    //    NewSaved and NewCanceled (hak asks its own question), and multi-step answers.
    for route in [Route::TabX, Route::WindowX, Route::FileExit, Route::FileClose] {
        let mut answers = vec![vec![Save], vec![DontSave], vec![Cancel]];
        if !route.closes_tab() {
            answers.push(vec![Save, DontSave]);
            answers.push(vec![DontSave, Save]);
        }
        for a in answers {
            push(Variant::ModuleChanged, Setting::Module, Kind::Opened, route, a, false);
        }
    }
    for route in [Route::WindowX, Route::FileClose] {
        for a in [vec![Save], vec![DontSave], vec![Cancel], vec![Save, DontSave]] {
            push(Variant::ModuleChanged, Setting::Module, Kind::NewSaved, route, a, false);
        }
        for a in [vec![Save], vec![DontSave], vec![Cancel]] {
            push(Variant::ModuleChanged, Setting::Module, Kind::NewCanceled, route, a, false);
        }
    }

    // 6. Background-job coverage across non-WhileSaving variants.
    for route in [Route::TabX, Route::FootOk, Route::WindowX, Route::FileExit] {
        for a in [vec![Save], vec![DontSave]] {
            push(Variant::Plain, Setting::NoModule, Kind::Opened, route, a.clone(), true);
        }
    }
    push(Variant::Plain, Setting::Module, Kind::NewSaved, Route::FileClose, vec![Save], true);
    for route in [Route::TabX, Route::WindowX] {
        push(Variant::EditorSaveFirst, Setting::NoModule, Kind::Opened, route, vec![Save], true);
        push(Variant::Unwritable, Setting::NoModule, Kind::Opened, route, vec![Save], true);
    }
    for route in [Route::TabX, Route::FootOk, Route::WindowX] {
        for a in [vec![Save], vec![DontSave]] {
            push(Variant::FileDeleted, Setting::NoModule, Kind::Opened, route, a, true);
        }
    }
    for kind in [Kind::Opened, Kind::NewSaved] {
        for route in [Route::WindowX, Route::FileClose] {
            push(Variant::ModuleChanged, Setting::Module, kind, route, vec![Save], true);
        }
    }
    out
}

fn cells(full: bool) -> Vec<Cell> {
    if full { full_cells() } else { compact_cells() }
}

fn row(name: &str, o: &Obs, off: &[String]) -> String {
    let answered: Vec<String> = o.answered.iter().map(|a| format!("{a:?}")).collect();
    format!(
        "| {name} | {} | done {} quit {} tab {} haks {} orphans {} dirty {:?} module {} busy {} | asked {:?} answered [{}] | on screen {:?} | {} | {} | log {:?} | clean before {}; {} |",
        if off.is_empty() { "ok".to_string() } else { format!("DEVIATES: {}", off.join("; ")) },
        o.goal,
        o.quit_requested,
        o.tab_open,
        o.haks,
        o.orphans,
        o.dirty,
        o.module_open,
        o.busy,
        o.asked,
        answered.join(", "),
        o.on_screen,
        o.on_disk,
        o.retry.as_deref().or(o.during_job.as_deref()).unwrap_or("-"),
        o.log_tail,
        o.clean_before,
        o.route_note,
    )
}

#[test]
fn every_way_of_closing_a_hak_with_a_file_added() {
    let only = std::env::var("HAK_CLOSING_ONLY").ok().filter(|s| !s.is_empty());
    let full = only.is_some()
        || mg_testkit::full_corpus()
        || std::env::var_os("HAK_CLOSING_FULL").is_some_and(|v| !v.is_empty() && v != "0");
    // (The cells' scratch beside the matrix, which is kept.)
    let root = mg_testkit::scratch_dir("hak-closing-cells");
    let mut rows = Vec::new();
    let mut off_rows = Vec::new();
    let mut panics = Vec::new();
    let cells: Vec<Cell> = cells(full)
        .into_iter()
        .filter(|c| only.as_deref().is_none_or(|o| c.name().contains(o)))
        .collect();
    let started = std::time::Instant::now();
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get().min(8));
    let next = std::sync::atomic::AtomicUsize::new(0);
    type CellResult = (usize, String, Option<String>, Option<String>);
    let results: std::sync::Mutex<Vec<CellResult>> =
        std::sync::Mutex::new(Vec::with_capacity(cells.len()));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(cell) = cells.get(n) else { break };
                    let name = cell.name();
                    let dir = root.join(format!("cell-{n:04}"));
                    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        run_cell(cell, &dir)
                    }));
                    let (line, off_line, panic_line) = match r {
                        Ok(o) => {
                            let off = deviations(cell, &o);
                            let line = row(&name, &o, &off);
                            let off_line = (!off.is_empty()).then(|| line.clone());
                            (line, off_line, None)
                        }
                        Err(e) => {
                            let line = format!("| {name} | PANIC: {} |", panic_text(&e));
                            (line.clone(), None, Some(line))
                        }
                    };
                    let _ = std::fs::remove_dir_all(&dir);
                    results.lock().unwrap().push((n, line, off_line, panic_line));
                }
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    results.sort_by_key(|r| r.0);
    for (_, line, off_line, panic_line) in results {
        if let Some(off) = off_line {
            off_rows.push(off);
        }
        if let Some(p) = panic_line {
            panics.push(p);
        }
        rows.push(line);
    }
    let _ = std::fs::remove_dir_all(&root);
    let header = "| cell | verdict | end state | questions | on screen | hak file | again / under the job | log | notes |\n|---|---|---|---|---|---|---|---|---|";
    let mut text = format!(
        "# Hak closing matrix\n\n{} cells in {:.0?}: {} deviate, {} panicked.\n\n## Deviating\n\n{header}\n{}\n\n## Panicked\n\n{}\n\n## All\n\n{header}\n{}\n",
        cells.len(),
        started.elapsed(),
        off_rows.len(),
        panics.len(),
        off_rows.join("\n"),
        panics.join("\n"),
        rows.join("\n")
    );
    text = text.replace("\n\n\n", "\n\n");
    if std::env::var_os("MG_SHOT").is_some() || !off_rows.is_empty() || !panics.is_empty() {
        let out = mg_testkit::output_dir("hak-closing").join("matrix.md");
        std::fs::write(&out, &text).unwrap();
    }
    assert!(
        off_rows.is_empty() && panics.is_empty(),
        "{} deviating and {} panicked cells of {}:\n{}\n{}",
        off_rows.len(),
        panics.len(),
        cells.len(),
        off_rows.join("\n"),
        panics.join("\n")
    );
}

// The cases the matrix leaves out.

/// A hak opened from `path` in `h`, `added` added to it: its tab.
fn changed_hak(h: &mut Harness<'_, Moonglow>, path: &Path, added: &Path) -> Tab {
    let id = mg_ui::hak_view::open_at(h.state_mut(), path).unwrap();
    settle(h);
    let d = h.state_mut().haks.iter_mut().find(|d| d.id == id).unwrap();
    d.hak.add_files(&[added.to_path_buf()]);
    assert!(d.hak.is_dirty());
    settle(h);
    Tab::Hak(id)
}

fn module_change(h: &mut Harness<'_, Moonglow>) {
    let key = ResKey::parse("mystore", ResType::TWODA).unwrap();
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "A table",
        vec![mg_edit::Edit::SetResource { key, data: Some(SMALL_TABLE.to_vec()) }],
    )));
    settle(h);
    assert!(h.state().ws.as_ref().is_some_and(|ws| ws.is_modified()));
}

/// Clicks the last button `label` (the question's, over the editors') and
/// settles.
fn answer(h: &mut Harness<'_, Moonglow>, label: &str) {
    h.get_all_by_label(label).last().unwrap().click();
    settle(h);
}

fn has_added(path: &Path) -> bool {
    let key = ResKey::parse("mg_new", ResType::TWODA).unwrap();
    mg_module::hak_edit::Hak::open(path).is_ok_and(|h| h.data(key).is_ok())
}

/// Closing the window with a changed module and two changed haks: the
/// module's question, then each hak's by its name, in turn, then the
/// window closes. Cancel at any of them closes nothing and keeps every
/// change; the module's Save saves the haks that have their files with it.
#[test]
fn quitting_asks_of_each_changed_document_in_turn() {
    for (way, answers) in [
        ("don't save the module, save both haks", ["Don't Save", "Save", "Save"]),
        ("cancel at the second hak", ["Don't Save", "Save", "Cancel"]),
        ("cancel at the first hak", ["Don't Save", "Cancel", ""]),
        ("save the module", ["Save", "", ""]),
    ] {
        let dir = mg_testkit::scratch_dir("ui-hak-closing-several");
        let src = dir.join("src");
        std::fs::create_dir_all(&src).unwrap();
        let added = src.join(ADDED);
        std::fs::write(&added, NEW_TABLE).unwrap();
        let (first, second) = (dir.join("first.hak"), dir.join("second.hak"));
        author_hak(&first, &src);
        author_hak(&second, &src);
        let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
        app.settings.no_last_area = true;
        app.open_module(&module(&dir));
        let mut h = harness(app, 1400.0, 900.0);
        settle(&mut h);
        let tabs = [changed_hak(&mut h, &first, &added), changed_hak(&mut h, &second, &added)];
        module_change(&mut h);
        h.state_mut().actions.push(mg_ui::Action::CloseWindow);
        settle(&mut h);
        let mut asked = Vec::new();
        for label in answers.iter().filter(|l| !l.is_empty()) {
            asked.extend(questions(&h));
            answer(&mut h, label);
        }
        asked.extend(questions(&h));
        let s = h.state();
        let open = |t: &Tab| s.dock.find_tab(t).is_some();
        match way {
            "don't save the module, save both haks" => {
                let want = [
                    "Save changes to sample.mod?",
                    "Save changes to first.hak?",
                    "Save changes to second.hak?",
                ];
                assert_eq!(asked, want, "{way}");
                assert!(s.quit_requested, "{way}: then the window closes");
                assert!(has_added(&first) && has_added(&second), "{way}");
                assert!(s.ws.as_ref().unwrap().is_modified(), "{way}: the module not saved");
            }
            "cancel at the second hak" | "cancel at the first hak" => {
                assert!(!s.quit_requested && s.side_then.is_none(), "{way}: nothing goes on");
                assert!(s.confirm_discard.is_none() && questions(&h).is_empty(), "{way}");
                let module = s.ws.as_ref().unwrap();
                assert!(module.is_modified(), "{way}: the module's change kept");
                assert!(open(&tabs[1]) && !has_added(&second), "{way}: the second as it was");
                assert!(s.haks.iter().all(|d| d.hak.is_dirty()), "{way}: changes kept");
                if way.contains("second") {
                    assert!(has_added(&first) && !open(&tabs[0]), "{way}: the first saved");
                } else {
                    assert!(open(&tabs[0]) && !has_added(&first), "{way}: the first as it was");
                    let want = ["Save changes to sample.mod?", "Save changes to first.hak?"];
                    assert_eq!(asked, want, "{way}");
                }
                assert_eq!(orphans(s), 0, "{way}");
            }
            _ => {
                assert_eq!(asked, ["Save changes to sample.mod?"], "{way}");
                assert!(s.quit_requested, "{way}");
                assert!(has_added(&first) && has_added(&second), "{way}: saved with the module");
            }
        }
    }
}

/// A save that fails says why in the question and under the editor, the
/// Exit asked for waits; with the cause put right (the added file put
/// back), Save saves the hak and the window closes. Don't Save closes it
/// too, with the hak as it was on disk.
#[test]
fn a_failed_save_says_why_and_the_exit_waits_for_it() {
    for fix in [true, false] {
        let dir = mg_testkit::scratch_dir("ui-hak-closing-failed");
        let src = dir.join("src");
        std::fs::create_dir_all(&src).unwrap();
        let added = src.join(ADDED);
        std::fs::write(&added, NEW_TABLE).unwrap();
        let path = dir.join("mine.hak");
        author_hak(&path, &src);
        let mut h = harness(Moonglow::new(None, Box::new(NoDialogs::default())), 1400.0, 900.0);
        settle(&mut h);
        let tab = changed_hak(&mut h, &path, &added);
        std::fs::remove_file(&added).unwrap();
        h.state_mut().actions.push(mg_ui::Action::Quit);
        settle(&mut h);
        assert_eq!(questions(&h), ["Save changes to mine.hak?"]);
        answer(&mut h, "Save");
        assert_eq!(questions(&h), ["Save changes to mine.hak?"], "asked again");
        let why: Vec<String> = h
            .query_all_by_label_contains("could not be saved")
            .filter_map(|n| text_of(&n))
            .collect();
        assert!(why.iter().any(|t| t.contains(ADDED)), "why, with the file's name: {why:?}");
        assert_eq!(reason_shown(&h), 2, "in the question and under the editor: {why:?}");
        assert!(!h.state().quit_requested && h.state().side_then.is_some(), "Exit waits");
        assert!(h.state().dock.find_tab(&tab).is_some());
        if fix {
            std::fs::write(&added, NEW_TABLE).unwrap();
            answer(&mut h, "Save");
            assert!(has_added(&path), "{:?}", h.state().log.entries);
        } else {
            answer(&mut h, "Don't Save");
            assert!(!has_added(&path));
        }
        assert!(questions(&h).is_empty() && reason_shown(&h) == 0);
        assert!(h.state().quit_requested, "then Exit");
    }
}

/// The editor's own Save, and its OK, say why a save failed under the
/// editor; OK then asks the tab's question (with Save again, Don't Save,
/// Cancel) rather than doing nothing to be seen.
#[test]
fn the_editor_says_why_its_save_failed() {
    let dir = mg_testkit::scratch_dir("ui-hak-closing-foot");
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    let added = src.join(ADDED);
    std::fs::write(&added, NEW_TABLE).unwrap();
    let path = dir.join("mine.hak");
    author_hak(&path, &src);
    let mut h = harness(Moonglow::new(None, Box::new(NoDialogs::default())), 1400.0, 900.0);
    settle(&mut h);
    let tab = changed_hak(&mut h, &path, &added);
    std::fs::remove_file(&added).unwrap();
    assert!(click_in_tab(&mut h, &tab, "Save"));
    settle(&mut h);
    assert_eq!(reason_shown(&h), 1, "under the editor");
    assert!(questions(&h).is_empty(), "its own Save asks nothing");
    assert!(click_in_tab(&mut h, &tab, "OK"));
    settle(&mut h);
    assert_eq!(questions(&h), ["Save changes to mine.hak?"], "OK asks");
    assert_eq!(reason_shown(&h), 2);
    answer(&mut h, "Cancel");
    // (Cancel: the editor stays open and still says why, until the hak is
    // saved or let go.)
    assert!(questions(&h).is_empty(), "Cancel: nothing more asked");
    assert_eq!(reason_shown(&h), 1, "why, under the editor still");
    assert!(h.state().dock.find_tab(&tab).is_some());
    std::fs::write(&added, NEW_TABLE).unwrap();
    assert!(click_in_tab(&mut h, &tab, "OK"));
    settle(&mut h);
    assert!(has_added(&path) && h.state().dock.find_tab(&tab).is_none(), "put right: saved");
    assert_eq!(reason_shown(&h), 0, "saved: forgotten");
}

/// A side editor's document never outlives its tab: File › Close lets the
/// clean ones go with their tabs, a hak's tab kept with the module comes
/// back with its document when the module is opened again, a changed one
/// left by a way that does not ask (another module opened as the second
/// step of New Module) keeps its tab, and is asked of by name when the
/// module is closed.
#[test]
fn side_documents_follow_their_tabs() {
    let dir = mg_testkit::scratch_dir("ui-hak-closing-follow");
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    let added = src.join(ADDED);
    std::fs::write(&added, NEW_TABLE).unwrap();
    let path = dir.join("mine.hak");
    author_hak(&path, &src);
    let module = module(&dir);
    let other_dir = dir.join("other");
    std::fs::create_dir_all(&other_dir).unwrap();
    let other = self::module(&other_dir);
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_tabs_dir = Some(dir.join("open-tabs"));
    app.open_module(&module);
    let mut h = harness(app, 1400.0, 900.0);
    settle(&mut h);
    // A clean hak, File › Close: let go with its tab.
    mg_ui::hak_view::open_at(h.state_mut(), &path).unwrap();
    settle(&mut h);
    h.state_mut().actions.push(mg_ui::Action::Close);
    settle(&mut h);
    assert!(h.state().ws.is_none() && h.state().haks.is_empty(), "let go");
    // Opened again: the hak's tab kept with the module, and its document.
    h.state_mut().actions.push(mg_ui::Action::OpenModule(module.clone()));
    wait_for(&mut h, "the kept hak opened again, with its tab", |h| {
        h.state().haks.len() == 1 && orphans(h.state()) == 0
    });
    assert_eq!(h.state().haks.len(), 1, "the kept hak opened again");
    assert_eq!(orphans(h.state()), 0, "with its tab");
    // Changed, then another module opened by a way that does not ask:
    // kept, with its tab.
    let id = h.state().haks[0].id;
    let d = h.state_mut().haks.iter_mut().find(|d| d.id == id).unwrap();
    d.hak.add_files(std::slice::from_ref(&added));
    settle(&mut h);
    h.state_mut().open_module(&other);
    wait_for(&mut h, "the changed hak kept, with its tab", |h| {
        h.state().haks.iter().any(|d| d.id == id && d.hak.is_dirty()) && orphans(h.state()) == 0
    });
    assert!(h.state().haks.iter().any(|d| d.id == id && d.hak.is_dirty()), "kept");
    assert_eq!(orphans(h.state()), 0, "with its tab");
    // A clean one beside it, File › Close: the clean one let go, the
    // changed one asked of first.
    std::fs::copy(&path, dir.join("clean.hak")).unwrap();
    mg_ui::hak_view::open_at(h.state_mut(), &dir.join("clean.hak")).unwrap();
    settle(&mut h);
    h.state_mut().actions.push(mg_ui::Action::Close);
    settle(&mut h);
    assert_eq!(questions(&h), ["Save changes to mine.hak?"]);
    answer(&mut h, "Don't Save");
    assert!(h.state().ws.is_none(), "then closed");
    assert!(h.state().haks.is_empty() && orphans(h.state()) == 0);
}

/// The 2DA and tileset editors on the same path: the window's X and File ›
/// Exit ask of each by its name, then quit; a failed save says why in the
/// question, and Don't Save still quits.
#[test]
fn a_2da_and_a_tileset_ask_by_name_at_quit() {
    for (route, fail) in [
        (mg_ui::Action::CloseWindow, false),
        (mg_ui::Action::Quit, false),
        (mg_ui::Action::CloseWindow, true),
        (mg_ui::Action::Quit, true),
    ] {
        let dir = mg_testkit::scratch_dir("ui-hak-closing-siblings");
        std::fs::write(dir.join("a_file"), "x").unwrap();
        let table = dir.join("loose.2da");
        std::fs::write(&table, SMALL_TABLE).unwrap();
        let set = dir.join("zzz01.set");
        let dialogs = NoDialogs { save: vec![set.clone()], ..Default::default() };
        let mut h = harness(Moonglow::new(None, Box::new(dialogs)), 1400.0, 900.0);
        settle(&mut h);
        // A 2DA of its own file, a row added.
        let id = mg_ui::table_view::open_path(h.state_mut(), &table).unwrap();
        settle(&mut h);
        h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap().edit.add_rows(1);
        // A tileset, a terrain added.
        mg_ui::tileset_view::new_tileset(h.state_mut());
        settle(&mut h);
        let made = std::fs::read(&set).unwrap();
        h.get_by_label("Terrains and Crossers").click();
        settle(&mut h);
        h.state_mut().tilesets[0].new_type = "Grass".into();
        wait_for(&mut h, "Add Terrain", |h| h.query_by_label("Add Terrain").is_some());
        answer(&mut h, "Add Terrain");
        assert!(h.state().has_unsaved_work());
        if fail {
            let under = dir.join("a_file");
            let d = h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap();
            d.home = mg_ui::table_view::Home::File(under.join("loose.2da"));
            h.state_mut().tilesets[0].path = under.join("zzz01.set");
        }
        h.state_mut().actions.push(route.clone());
        settle(&mut h);
        let way = format!("{route:?}, failing {fail}");
        assert_eq!(questions(&h), ["Save changes to loose.2da?"], "{way}");
        answer(&mut h, "Save");
        if fail {
            assert_eq!(questions(&h), ["Save changes to loose.2da?"], "{way}: again");
            assert!(reason_shown(&h) >= 1, "{way}: why");
            answer(&mut h, "Don't Save");
        }
        assert_eq!(questions(&h), ["Save changes to zzz01.set?"], "{way}");
        assert!(!h.state().quit_requested, "{way}: not yet");
        answer(&mut h, "Save");
        if fail {
            assert_eq!(questions(&h), ["Save changes to zzz01.set?"], "{way}: again");
            assert!(reason_shown(&h) >= 1, "{way}: why");
            answer(&mut h, "Don't Save");
            assert_eq!(std::fs::read(&set).unwrap(), made, "{way}: as it was");
            assert_eq!(std::fs::read(&table).unwrap(), SMALL_TABLE, "{way}: as it was");
        } else {
            assert_ne!(std::fs::read(&set).unwrap(), made, "{way}: saved");
            assert_ne!(std::fs::read(&table).unwrap(), SMALL_TABLE, "{way}: saved");
        }
        assert!(questions(&h).is_empty(), "{way}");
        assert!(h.state().quit_requested, "{way}: then the window closes");
    }
}

/// A reason goes once the hak is clean another way: a failed save,
/// Cancel, then Undo (the remedy for an added file gone from disk): the
/// foot is clear, a new change after it shows no old reason, and the tab
/// closes unasked once it is undone again.
#[test]
fn a_reason_goes_once_the_hak_is_clean() {
    let dir = mg_testkit::scratch_dir("ui-hak-closing-undo");
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    let added = src.join(ADDED);
    std::fs::write(&added, NEW_TABLE).unwrap();
    let path = dir.join("mine.hak");
    author_hak(&path, &src);
    let mut h = harness(Moonglow::new(None, Box::new(NoDialogs::default())), 1400.0, 900.0);
    settle(&mut h);
    let tab = changed_hak(&mut h, &path, &added);
    std::fs::remove_file(&added).unwrap();
    assert!(click_in_tab(&mut h, &tab, "OK"));
    settle(&mut h);
    assert_eq!(questions(&h), ["Save changes to mine.hak?"]);
    answer(&mut h, "Cancel");
    assert_eq!(reason_shown(&h), 1, "under the editor");
    let dirty = |h: &Harness<'_, Moonglow>| h.state().haks[0].hak.is_dirty();
    assert!(click_in_tab(&mut h, &tab, "Undo"));
    settle(&mut h);
    assert!(!dirty(&h), "undone: clean");
    assert_eq!(reason_shown(&h), 0, "clean: nothing to say");
    // A new change: no old reason.
    let other = src.join("mg_other.2da");
    std::fs::write(&other, NEW_TABLE).unwrap();
    h.state_mut().haks[0].hak.add_files(std::slice::from_ref(&other));
    settle(&mut h);
    assert!(dirty(&h));
    assert_eq!(reason_shown(&h), 0, "the reason was let go for good");
    assert!(click_in_tab(&mut h, &tab, "Undo"));
    settle(&mut h);
    assert!(!dirty(&h));
    h.state_mut().actions.push(mg_ui::Action::CloseTabs(vec![tab.clone()]));
    settle(&mut h);
    assert!(questions(&h).is_empty(), "nothing to ask");
    assert!(h.state().dock.find_tab(&tab).is_none() && h.state().haks.is_empty(), "closed");
}

/// The talk table shares the side editors' question and foot: its save
/// failing (a file that can't be written) says why in both, and Don't
/// Save closes it.
#[test]
fn the_talk_table_says_why_its_save_failed() {
    use mg_module::talk::{Source, Table};
    let dir = mg_testkit::scratch_dir("ui-hak-closing-talk");
    std::fs::write(dir.join("a_file"), "x").unwrap();
    let path = sample_module(&dir);
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = harness(app, 1400.0, 900.0);
    settle(&mut h);
    let file = dir.join("words.tlk");
    let mut table = Table::create("words", &dir, Language::ENGLISH, false);
    table.source = Source::File(file.clone());
    table.save().unwrap();
    let written = std::fs::read(&file).unwrap();
    h.state_mut().talk = Some(table);
    h.state_mut().talk_view.outside = true;
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::TalkTable));
    settle(&mut h);
    answer(&mut h, "Add Line");
    assert!(h.state().talk.as_ref().unwrap().is_dirty());
    h.state_mut().talk.as_mut().unwrap().source = Source::File(dir.join("a_file").join("w.tlk"));
    assert!(click_in_tab(&mut h, &Tab::TalkTable, "OK"));
    settle(&mut h);
    let asked = questions(&h);
    assert_eq!(asked, ["Save changes to the talk table words?"], "OK asks");
    assert_eq!(reason_shown(&h), 2, "in the question and under the editor");
    answer(&mut h, "Save");
    assert_eq!(questions(&h), asked, "asked again");
    assert_eq!(reason_shown(&h), 2, "saying why again");
    answer(&mut h, "Don't Save");
    assert!(questions(&h).is_empty() && reason_shown(&h) == 0);
    assert!(h.state().dock.find_tab(&Tab::TalkTable).is_none(), "closed");
    assert_eq!(std::fs::read(&file).unwrap(), written, "the file as it was");
}

/// The module's own question: its Save failing (a place that can't be
/// written) asks it again, saying why; Don't Save then quits; Cancel
/// quits nothing and lets the reason go.
#[test]
fn the_module_s_question_says_why_its_save_failed() {
    for last in ["Don't Save", "Cancel"] {
        let dir = mg_testkit::scratch_dir("ui-hak-closing-module");
        std::fs::write(dir.join("a_file"), "x").unwrap();
        let path = module(&dir);
        let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
        app.settings.no_last_area = true;
        app.open_module(&path);
        let mut h = harness(app, 1400.0, 900.0);
        settle(&mut h);
        module_change(&mut h);
        let under = ModuleLocation::Archive(dir.join("a_file").join("sample.mod"));
        h.state_mut().ws.as_mut().unwrap().module.location = Some(under);
        h.state_mut().actions.push(mg_ui::Action::Quit);
        settle(&mut h);
        assert_eq!(questions(&h), ["Save changes to sample.mod?"]);
        assert_eq!(reason_shown(&h), 0, "nothing failed yet");
        answer(&mut h, "Save");
        assert_eq!(questions(&h), ["Save changes to sample.mod?"], "{last}: asked again");
        assert_eq!(reason_shown(&h), 1, "{last}: saying why");
        assert!(!h.state().quit_requested);
        answer(&mut h, last);
        assert!(questions(&h).is_empty() && reason_shown(&h) == 0, "{last}");
        assert_eq!(h.state().quit_requested, last == "Don't Save", "{last}");
        if last == "Cancel" {
            // Asked anew: no old reason.
            h.state_mut().actions.push(mg_ui::Action::Quit);
            settle(&mut h);
            assert_eq!(questions(&h), ["Save changes to sample.mod?"]);
            assert_eq!(reason_shown(&h), 0, "asked anew");
        }
    }
}

/// A hak opened, then a module, in one frame (the dock made anew between
/// them, the hak's tab still to come): the hak's tab has its document,
/// whether or not the module has kept tabs of its own to put back.
#[test]
fn a_hak_opened_with_a_module_keeps_its_document() {
    for kept in [false, true] {
        let dir = mg_testkit::scratch_dir("ui-hak-closing-batch");
        let src = dir.join("src");
        std::fs::create_dir_all(&src).unwrap();
        let path = dir.join("mine.hak");
        author_hak(&path, &src);
        let module = module(&dir);
        let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
        app.settings.no_last_area = true;
        app.open_tabs_dir = Some(dir.join("open-tabs"));
        let mut h = harness(app, 1400.0, 900.0);
        settle(&mut h);
        if kept {
            // (A record of the module's tabs: Module Properties.)
            h.state_mut().actions.push(mg_ui::Action::OpenModule(module.clone()));
            settle(&mut h);
            h.state_mut().actions.push(mg_ui::Action::Close);
            settle(&mut h);
        }
        let id = mg_ui::hak_view::open_at(h.state_mut(), &path).unwrap();
        h.state_mut().actions.push(mg_ui::Action::OpenModule(module.clone()));
        wait_for(&mut h, "the module, the hak's tab and its document", |h| {
            let s = h.state();
            s.ws.is_some() && s.dock.find_tab(&Tab::Hak(id)).is_some() && orphans(s) == 0
        });
        let way = if kept { "with kept tabs" } else { "without" };
        assert!(h.state().ws.is_some(), "{way}");
        assert!(h.state().dock.find_tab(&Tab::Hak(id)).is_some(), "{way}: its tab");
        assert!(h.state().haks.iter().any(|d| d.id == id), "{way}: its document");
        assert!(h.query_by_label("This hak was closed.").is_none(), "{way}");
        assert_eq!(orphans(h.state()), 0, "{way}");
    }
}

// The module's Save with a changed hak open: the hak written as a job, and
// what the save was for once it is (the review's D19).

/// A hak's file its save waits on as it reads it: a FIFO standing in for
/// a file added to the hak, which gives the job nothing (the file's size
/// said 0) only once [`Held::release`] opens it for writing. While it is
/// held the hak's job is under way, for as long as a test looks.
#[cfg(unix)]
struct Held(Option<PathBuf>);

#[cfg(unix)]
impl Held {
    /// Lets the job read the file (empty), and go on.
    fn release(&mut self) {
        if let Some(path) = self.0.take() {
            // (Opening blocks until the job opens it to read: a thread of
            // its own, left behind where the job never comes to it.)
            std::thread::spawn(move || drop(std::fs::OpenOptions::new().write(true).open(path)));
        }
    }
}

#[cfg(unix)]
impl Drop for Held {
    fn drop(&mut self) {
        self.release();
    }
}

/// A hak opened from `path` in `h`, two files of `src` added to it, the
/// first held ([`Held`]), the second after it: its tab, the hold, and the
/// second's key, which the hak has on disk once it is written.
#[cfg(unix)]
fn held_hak(h: &mut Harness<'_, Moonglow>, path: &Path, src: &Path) -> (Tab, Held, ResKey) {
    let (fifo, after) = (src.join("mg_held.2da"), src.join("mg_zafter.2da"));
    std::fs::write(&fifo, "").unwrap();
    std::fs::write(&after, NEW_TABLE).unwrap();
    let id = mg_ui::hak_view::open_at(h.state_mut(), path).unwrap();
    settle(h);
    let d = h.state_mut().haks.iter_mut().find(|d| d.id == id).unwrap();
    d.hak.add_files(&[fifo.clone(), after]);
    assert!(d.hak.is_dirty());
    settle(h);
    std::fs::remove_file(&fifo).unwrap();
    let made = std::process::Command::new("mkfifo").arg(&fifo).status().unwrap();
    assert!(made.success());
    (Tab::Hak(id), Held(Some(fifo)), ResKey::parse("mg_zafter", ResType::TWODA).unwrap())
}

/// Whether the hak at `path` has `key` on disk.
#[cfg(unix)]
fn hak_has(path: &Path, key: ResKey) -> bool {
    mg_module::hak_edit::Hak::open(path).is_ok_and(|h| h.data(key).is_ok())
}

/// Frames until `done` holds, at most [`SETTLE_TIME`], without waiting
/// for the window's work to end (a job held under way).
#[cfg(unix)]
fn until(h: &mut Harness<'_, Moonglow>, what: &str, done: impl Fn(&Harness<'_, Moonglow>) -> bool) {
    let started = std::time::Instant::now();
    while !done(h) {
        assert!(started.elapsed() < SETTLE_TIME, "{what} never came");
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// Where in the log the first line with `text` is.
fn logged_at(h: &Harness<'_, Moonglow>, text: &str) -> Option<usize> {
    h.state().log.entries.iter().position(|(_, m)| m.contains(text))
}

/// What Test Module says without the game: the sign it ran.
const TESTED: &str = "Test Module needs the game";

/// The module's Save with two changed haks open writes the module at
/// once and the haks as jobs, one after the other; what the save was for
/// (Test Module, with the project packed and the game started on what was
/// written; Exit) goes on once both are on disk, not before. A second save
/// asked for meanwhile is refused, said why. The haks' writes were inside
/// the frame: a hak of gigabytes stood the window still.
#[cfg(unix)]
#[test]
fn the_module_s_save_writes_its_haks_as_jobs_then_goes_on() {
    let dir = mg_testkit::scratch_dir("ui-hak-module-save-jobs");
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    let added = src.join(ADDED);
    std::fs::write(&added, NEW_TABLE).unwrap();
    let (first, second, third) =
        (dir.join("first.hak"), dir.join("second.hak"), dir.join("third.hak"));
    for hak in [&first, &second, &third] {
        author_hak(hak, &src);
    }
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&module(&dir));
    let mut h = harness(app, 1400.0, 900.0);
    h.state_mut().background_jobs = true;
    settle(&mut h);
    let (one, mut held, after) = held_hak(&mut h, &first, &src);
    let two = changed_hak(&mut h, &second, &added);
    module_change(&mut h);
    h.state_mut().actions.push(mg_ui::Action::SaveThen(Box::new(mg_ui::Action::TestModule)));
    until(&mut h, "the hak's job", |h| h.state().busy());
    let s = h.state();
    assert!(!s.ws.as_ref().unwrap().is_modified(), "the module written at once");
    assert!(logged_at(&h, TESTED).is_none(), "Test Module waits for the haks");
    assert!(!hak_has(&first, after) && !has_added(&second), "neither written yet");
    // A second save meanwhile: refused, said why.
    let saves = |h: &Harness<'_, Moonglow>| {
        h.state().log.entries.iter().filter(|(_, m)| m.contains("sample.mod")).count()
    };
    let before = saves(&h);
    h.state_mut().actions.push(mg_ui::Action::Save);
    h.state_mut().actions.push(mg_ui::Action::SaveThen(Box::new(mg_ui::Action::TestModule)));
    h.run_steps(3);
    assert!(logged_at(&h, "Save Hak is still running").is_some(), "{:?}", h.state().log.entries);
    assert_eq!(saves(&h), before, "no second save");
    held.release();
    settle(&mut h);
    assert!(hak_has(&first, after) && has_added(&second), "{:?}", h.state().log.entries);
    let (saved, tested) = (logged_at(&h, "second.hak ("), logged_at(&h, TESTED));
    assert!(
        saved.is_some() && saved < tested,
        "Test Module once both are written: {saved:?} {tested:?}"
    );
    let tests = h.state().log.entries.iter().filter(|(_, m)| m.contains(TESTED)).count();
    assert_eq!(tests, 1, "the refused one did not run");
    // (Nothing was asked of the haks, nor their tabs closed, on the way.)
    assert!(questions(&h).is_empty());
    let open = |t: &Tab| h.state().dock.find_tab(t).is_some();
    assert!(open(&one) && open(&two), "the haks' tabs stay open");

    // Exit with the module's Save: the window closes once the hak is
    // written.
    let src2 = dir.join("src2");
    std::fs::create_dir_all(&src2).unwrap();
    let (_, mut held, after) = held_hak(&mut h, &third, &src2);
    module_change(&mut h);
    h.state_mut().actions.push(mg_ui::Action::Quit);
    settle(&mut h);
    assert_eq!(questions(&h), ["Save changes to sample.mod?"]);
    h.get_all_by_label("Save").last().unwrap().click();
    until(&mut h, "the hak's job", |h| h.state().busy());
    assert!(!h.state().quit_requested, "Exit waits for the hak");
    held.release();
    settle(&mut h);
    assert!(hak_has(&third, after), "{:?}", h.state().log.entries);
    assert!(h.state().quit_requested, "then Exit");
}

/// The module's Save whose hak could not be written (a file added to it
/// gone from disk): what the save was for (Test Module) does not run; the
/// hak's question says why, and Don't Save lets it go on.
#[test]
fn a_hak_that_could_not_be_written_stops_what_the_save_was_for() {
    let dir = mg_testkit::scratch_dir("ui-hak-module-save-failed");
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    let added = src.join(ADDED);
    std::fs::write(&added, NEW_TABLE).unwrap();
    let path = dir.join("mine.hak");
    author_hak(&path, &src);
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&module(&dir));
    let mut h = harness(app, 1400.0, 900.0);
    h.state_mut().background_jobs = true;
    settle(&mut h);
    changed_hak(&mut h, &path, &added);
    module_change(&mut h);
    std::fs::remove_file(&added).unwrap();
    h.state_mut().actions.push(mg_ui::Action::SaveThen(Box::new(mg_ui::Action::TestModule)));
    settle(&mut h);
    assert!(!h.state().ws.as_ref().unwrap().is_modified(), "the module saved");
    assert!(logged_at(&h, "Could not save the hak").is_some(), "{:?}", h.state().log.entries);
    assert!(logged_at(&h, TESTED).is_none(), "Test Module did not run");
    assert_eq!(questions(&h), ["Save changes to mine.hak?"]);
    assert_eq!(reason_shown(&h), 2, "why, in the question and under the editor");
    answer(&mut h, "Don't Save");
    assert!(logged_at(&h, TESTED).is_some(), "then Test Module");
}

/// The module's Save whose hak's job is canceled: the hak is as it was on
/// disk and what the save was for (Exit) does not go on; the hak's
/// question is asked, as for a save that failed (its Cancel keeps all).
#[cfg(unix)]
#[test]
fn a_hak_s_job_canceled_stops_what_the_save_was_for() {
    let dir = mg_testkit::scratch_dir("ui-hak-module-save-canceled");
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    let path = dir.join("mine.hak");
    author_hak(&path, &src);
    let was = std::fs::read(&path).unwrap();
    let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
    app.settings.no_last_area = true;
    app.open_module(&module(&dir));
    let mut h = harness(app, 1400.0, 900.0);
    h.state_mut().background_jobs = true;
    settle(&mut h);
    let (_, mut held, _) = held_hak(&mut h, &path, &src);
    module_change(&mut h);
    h.state_mut().actions.push(mg_ui::Action::Quit);
    settle(&mut h);
    answer_now(&mut h, "Save");
    until(&mut h, "the hak's job", |h| h.state().busy());
    // (The job's window's Cancel, over the editor's.)
    h.run_steps(2);
    let cancel = h.get_all_by_label("Cancel").last().expect("the job's Cancel").rect().center();
    click_pos(&h, cancel);
    until(&mut h, "the job canceling", |h| h.query_by_label("Canceling…").is_some());
    held.release();
    settle(&mut h);
    assert!(logged_at(&h, "Save Hak: canceled").is_some(), "{:?}", h.state().log.entries);
    assert_eq!(std::fs::read(&path).unwrap(), was, "the file as it was");
    assert!(!h.state().quit_requested, "Exit does not go on");
    assert_eq!(questions(&h), ["Save changes to mine.hak?"]);
    answer(&mut h, "Cancel");
    assert!(!h.state().quit_requested && questions(&h).is_empty());
    assert!(h.state().haks[0].hak.is_dirty(), "its changes kept");
}

/// Clicks the last button `label` without settling (a job may follow).
#[cfg(unix)]
fn answer_now(h: &mut Harness<'_, Moonglow>, label: &str) {
    h.get_all_by_label(label).last().unwrap().click();
}

/// The plugins are told of the module's save once its hak is on disk: a
/// plugin that acts on a save (and may read the hak) is not run, nor its
/// event queued, while the hak is being written.
#[cfg(unix)]
#[test]
fn the_plugins_saved_event_comes_after_the_hak_is_written() {
    let Some((mut h, key)) = plugin_harness("ui-hak-plugin-saved", false) else { return };
    h.state_mut().background_jobs = true;
    settle(&mut h);
    // (Saved once, the plugin off: what follows is the change.)
    h.state_mut().actions.push(mg_ui::Action::Save);
    settle(&mut h);
    h.state_mut().enable_plugin("example.tag-conventions", true);
    let dir = mg_testkit::scratch_dir("ui-hak-plugin-saved-hak");
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    let path = dir.join("mine.hak");
    author_hak(&path, &src);
    let (_, mut held, after) = held_hak(&mut h, &path, &src);
    let mut guard = Gff::new(*b"UTC ");
    guard.root.set("Tag", mg_gff::Value::String(b"night_guard".to_vec()));
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "Another guard",
        vec![mg_edit::Edit::SetResource { key, data: Some(guard.to_bytes().unwrap()) }],
    )));
    settle(&mut h);
    let said = |h: &Harness<'_, Moonglow>| logged_at(h, "module-saved: guard.utc");
    h.state_mut().actions.push(mg_ui::Action::Save);
    until(&mut h, "the hak's job", |h| h.state().busy());
    assert!(!h.state().ws.as_ref().unwrap().is_modified(), "the module written");
    assert_eq!(h.state().plugins.events_waiting(), 0, "not told while the hak is written");
    assert!(said(&h).is_none());
    held.release();
    settle(&mut h);
    assert!(hak_has(&path, after), "{:?}", h.state().log.entries);
    let saved = logged_at(&h, "mine.hak (");
    assert!(said(&h).is_some() && saved < said(&h), "{:?}", h.state().log.entries);
}
