//! BR97 (a builder's request): a 2DA opened for editing from a hak says
//! which hak it belongs to, so that two tables of one name, from two haks,
//! can be told apart on the tab bar. The tab's title names the hak the way
//! a read-only copy names its layer (`appearance.2da from hak:alpha`), and
//! its tip says where the table is saved. A module's table keeps its plain
//! name.

use crate::common::*;
use mg_module::hak_edit::{Hak, Source};
use mg_ui::hak_view::{self as hv};

const TABLE_NAME: &str = "appearance.2da";

/// A hak of our own with one `appearance.2da` in it, in `dir`.
fn hak_with_table(dir: &std::path::Path, file: &str, label: &str) -> std::path::PathBuf {
    let path = dir.join(file);
    let mut hak = Hak::new();
    let table = format!("2DA V2.0\n\n   LABEL\n0  {label}\n");
    let key = ResKey::parse("appearance", ResType::TWODA).unwrap();
    hak.add_sources(vec![(key, Source::Bytes(table.into_bytes().into()))]).unwrap();
    hak.save(Some(&path)).unwrap();
    path
}

/// The hak at `path` opened in the hak editor, and its `appearance.2da`
/// opened in the 2DA editor by the row's Edit Table: the table's tab.
fn edit_table_of(h: &mut Harness<'_, Moonglow>, path: &std::path::Path) -> Tab {
    let hak = hv::open_at(h.state_mut(), path).expect("the hak opens");
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Hak(hak)));
    settle(h);
    let before = h.state().tables.len();
    h.get_by_label(hv::HAK_TABLE).get_all_by_label(TABLE_NAME).next().unwrap().click_secondary();
    settle(h);
    h.get_by_label(hv::EDIT_TABLE).click();
    settle(h);
    assert_eq!(h.state().tables.len(), before + 1, "the 2DA editor opened");
    Tab::Table(h.state().tables.last().unwrap().id)
}

/// The tab's name, as the tab bar says it.
fn name_of(h: &Harness<'_, Moonglow>, tab: &Tab) -> String {
    let rect = h.state().tab_rect(tab).expect("the tab is drawn");
    h.get_all_by_role(egui::accesskit::Role::Tab)
        .find(|n| n.rect().center().distance(rect.center()) < 2.0)
        .and_then(|n| n.accesskit_node().label().map(|l| l.to_string()))
        .expect("its name")
}

/// The tip `tip` shown with the pointer on the tab, waited for (a tip
/// shows once the pointer has rested).
#[track_caller]
fn tab_tip(h: &mut Harness<'_, Moonglow>, tab: &Tab, tip: &str) {
    let rect = h.state().tab_rect(tab).expect("the tab is drawn");
    h.hover_at(rect.center());
    let started = std::time::Instant::now();
    while h.query_by_label(tip).is_none() && started.elapsed().as_secs() < 10 {
        h.step();
    }
    h.get_by_label(tip);
}

/// Two haks have an `appearance.2da` each, both opened for editing: the two
/// tabs have different names and different tips, each saying its hak.
#[test]
fn two_tables_of_one_name_from_two_haks_are_told_apart() {
    let dir = mg_testkit::scratch_dir("ui-br97-two");
    let alpha = hak_with_table(&dir, "alpha.hak", "from_alpha");
    let beta = hak_with_table(&dir, "beta.hak", "from_beta");
    let mut app = app_with(Vec::new());
    app.settings = Mode::Tabs.settings();
    let mut h = harness(app, 1800.0, 900.0);
    settle(&mut h);
    let first = edit_table_of(&mut h, &alpha);
    let second = edit_table_of(&mut h, &beta);

    let (one, two) = (name_of(&h, &first), name_of(&h, &second));
    assert_ne!(one, two, "the two tabs have one name: {one}");
    assert!(one.contains(TABLE_NAME) && one.contains("alpha"), "{one}");
    assert!(two.contains(TABLE_NAME) && two.contains("beta"), "{two}");

    tab_tip(&mut h, &first, "appearance.2da in the hak alpha.hak");
    tab_tip(&mut h, &second, "appearance.2da in the hak beta.hak");
}

/// One hak alone: the table's tab names it, too (the form does not wait
/// for a second table), and its tip says the hak's file.
#[test]
fn a_table_from_one_hak_names_it() {
    let dir = mg_testkit::scratch_dir("ui-br97-one");
    let alpha = hak_with_table(&dir, "alpha.hak", "from_alpha");
    let mut app = app_with(Vec::new());
    app.settings = Mode::Tabs.settings();
    let mut h = harness(app, 1800.0, 900.0);
    settle(&mut h);
    let tab = edit_table_of(&mut h, &alpha);
    assert_eq!(name_of(&h, &tab), "appearance.2da from hak:alpha");
    tab_tip(&mut h, &tab, "appearance.2da in the hak alpha.hak");

    // A cell changed: the tab's dot says it, its name and tip do not.
    let Tab::Table(id) = tab else { unreachable!() };
    let doc = h.state_mut().tables.iter_mut().find(|d| d.id == id).unwrap();
    doc.edit.set(0, 0, Some("changed".into())).unwrap();
    settle(&mut h);
    assert_eq!(name_of(&h, &tab), "appearance.2da from hak:alpha", "no star in its name");
    tab_tip(&mut h, &tab, "appearance.2da in the hak alpha.hak");
}

/// A table of the module keeps its plain name, and a tip need not name a
/// hak: nothing of the module's tabs changed.
#[test]
fn a_table_of_the_module_keeps_its_plain_name() {
    let dir = mg_testkit::scratch_dir("ui-br97-module");
    let path = sample_module(&dir);
    let key = ResKey::parse("mytable", ResType::TWODA).unwrap();
    let mut m = Module::open(&path).unwrap();
    m.set(key, b"2DA V2.0\n\n   LABEL\n0  one\n".to_vec());
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.settings = Mode::Tabs.settings();
    app.settings.no_last_area = true;
    app.open_module(&path);
    let mut h = harness(app, 1800.0, 900.0);
    settle(&mut h);
    let id = mg_ui::table_view::open_in_module(h.state_mut(), key).expect("opens");
    settle(&mut h);
    assert_eq!(name_of(&h, &Tab::Table(id)), "mytable.2da");
}

/// Two haks of one file name from two folders: the titles are as they were
/// and the tips differ, each naming its hak's folder. A hak of that name
/// alone has no folder in its tip.
#[test]
fn two_haks_of_one_file_name_are_told_apart_by_their_folders() {
    let dir = mg_testkit::scratch_dir("ui-br97-folders");
    let (one, two) = (dir.join("first"), dir.join("second"));
    std::fs::create_dir_all(&one).unwrap();
    std::fs::create_dir_all(&two).unwrap();
    let a = hak_with_table(&one, "x.hak", "from_first");
    let b = hak_with_table(&two, "x.hak", "from_second");
    let mut app = app_with(Vec::new());
    app.settings = Mode::Tabs.settings();
    let mut h = harness(app, 1800.0, 900.0);
    settle(&mut h);
    let first = edit_table_of(&mut h, &a);
    tab_tip(&mut h, &first, "appearance.2da in the hak x.hak");
    let second = edit_table_of(&mut h, &b);
    assert_eq!(name_of(&h, &first), "appearance.2da from hak:x");
    assert_eq!(name_of(&h, &second), "appearance.2da from hak:x");
    let tip = |folder: &std::path::Path| {
        format!("appearance.2da in the hak x.hak, in the folder {}", folder.display())
    };
    tab_tip(&mut h, &first, &tip(&one));
    tab_tip(&mut h, &second, &tip(&two));
}

/// Two new haks, not saved yet, are both "New hak": the tips say so.
#[test]
fn two_new_haks_say_they_are_not_saved_yet() {
    let dir = mg_testkit::scratch_dir("ui-br97-new");
    let source = hak_with_table(&dir, "src.hak", "from_new");
    let mut app = app_with(Vec::new());
    app.settings = Mode::Tabs.settings();
    let mut h = harness(app, 1800.0, 900.0);
    settle(&mut h);
    let key = ResKey::parse("appearance", ResType::TWODA).unwrap();
    let mut ids = Vec::new();
    for _ in 0..2 {
        hv::new_hak(h.state_mut());
        let id = h.state().haks.last().unwrap().id;
        let data = Hak::open(&source).unwrap().data(key).unwrap();
        let add = vec![(key, Source::Bytes(data.into()))];
        h.state_mut().haks.iter_mut().find(|d| d.id == id).unwrap().hak.add_sources(add).unwrap();
        settle(&mut h);
        let table = mg_ui::table_view::open_in_hak(h.state_mut(), id, key).unwrap();
        settle(&mut h);
        ids.push(Tab::Table(table));
    }
    for tab in &ids {
        assert_eq!(name_of(&h, tab), "appearance.2da from New hak");
        tab_tip(&mut h, tab, "appearance.2da in the hak New hak, not saved yet");
    }
}
