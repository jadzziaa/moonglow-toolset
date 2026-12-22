//! Script fields as Aurora has them (builders' request, 5.13.0): the drop
//! list (the module's and its haks' scripts, 8 rows, narrowed as typed),
//! Select Resource (Resources to Show, Resource Name, Name Filter), Edit
//! on an empty field (an untitled script whose Save fills it) and the
//! warning before a game's script is edited; every kind of host draws it.

use crate::common::*;
use egui_kittest::Node;
use mg_ui::script_field::SHOW_LIST;

/// The rows a drop list of more names draws: Aurora's 8 in sight, and the
/// one under them that egui's `show_rows` draws past the foot.
const SIGHT_DRAWN: usize = 8 + 1;

/// The module's scripts the tests add (nine: past the drop list's 8).
const MODULE_SCRIPTS: [&str; 9] =
    ["mg_m01", "mg_m02", "mg_m03", "mg_m04", "mg_m05", "mg_m06", "mg_m07", "mg_m08", "mg_m09"];

/// An area's module with [`MODULE_SCRIPTS`], its own `rrf_nss.2da` (rows
/// Mine, `mg_m0`, and Campaign, `nw_o0_`) and the hak `mg_sf_hak` (two
/// scripts, a compiled script alone, and an `rrf_nss.2da` of its own,
/// row HakRow), its OnAcquireItem empty, Module Properties' Events in
/// front.
fn script_harness(name: &str) -> Option<Harness<'static, Moonglow>> {
    let dir = mg_testkit::scratch_dir(&format!("ui-sf-{name}"));
    let user = dir.join("user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    let mut w = mg_erf::ErfWriter::new(*b"HAK ");
    for n in ["mg_hak_one", "mg_hak_two"] {
        w.add(ResRef::from_str(n).unwrap(), ResType::NSS, b"void main() { }\n".to_vec()).unwrap();
    }
    w.add(ResRef::from_str("mg_hak_only").unwrap(), ResType::NCS, b"NCS V1.0B".to_vec()).unwrap();
    let hak_rrf = b"2DA V2.0\n\n   Label   Filter\n0  HakRow  mg_hak\n".to_vec();
    w.add(ResRef::from_str("rrf_nss").unwrap(), ResType::TWODA, hak_rrf).unwrap();
    std::fs::write(user.join("hak/mg_sf_hak.hak"), w.to_bytes().unwrap()).unwrap();
    let (mut h, _) = area_ui_harness_with(name, "ttr01", None, 4, Some(user), &|m, _, _| {
        for n in MODULE_SCRIPTS {
            m.set(ResKey::parse(n, ResType::NSS).unwrap(), b"void main() { }\n".to_vec());
        }
        let own = b"2DA V2.0\n\n   Label     Filter\n0  Mine      mg_m0\n1  Campaign  nw_o0_\n";
        m.set(ResKey::parse("rrf_nss", ResType::TWODA).unwrap(), own.to_vec());
        let mut info = m.info().unwrap();
        let mut s = ifo::MOD_HAK_LIST.new_item();
        s.write(&ifo::mod_hak_list::MOD_HAK, ExoString::from("mg_sf_hak"));
        info.root.items_mut(&ifo::MOD_HAK_LIST).push(s);
        info.root.set("Mod_OnAcquirItem", mg_gff::Value::resref(ResRef::EMPTY));
        m.set_info(&info).unwrap();
    })?;
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::ModuleProperties));
    settle(&mut h);
    page(&mut h, "Events");
    Some(h)
}

fn ifo_key() -> ResKey {
    ResKey::parse("module", ResType::IFO).unwrap()
}

/// The module's event field `label` as it is stored.
fn event(h: &mut Harness<'_, Moonglow>, label: &str) -> String {
    field(h, &ifo_key()).resref(label).unwrap_or(ResRef::EMPTY).to_string()
}

/// The node named `name` in the row of `page`'s field labeled `row`.
fn in_row<'t>(h: &'t Harness<'_, Moonglow>, page: &str, row: &str, name: &'t str) -> Node<'t> {
    let y = in_page(h, page).get_all_by_label(row).next().expect("the row").rect().center().y;
    let near = |n: &Node<'_>| (n.rect().center().y - y).abs();
    in_page(h, page)
        .get_all_by_label(name)
        .min_by(|a, b| near(a).total_cmp(&near(b)))
        .unwrap_or_else(|| panic!("no {name} in {row}'s row"))
}

/// The text box in the row of `page`'s field labeled `row`.
fn row_box(h: &Harness<'_, Moonglow>, page: &str, row: &str) -> egui::Rect {
    let y = in_page(h, page).get_all_by_label(row).next().expect("the row").rect().center().y;
    let near = |r: &egui::Rect| (r.center().y - y).abs();
    in_page(h, page)
        .get_all_by_role(egui::accesskit::Role::TextInput)
        .map(|n| n.rect())
        .min_by(|a, b| near(a).total_cmp(&near(b)))
        .expect("its box")
}

/// The drop list's rows drawn under the box `at`, in their order: those
/// in sight and the one under them egui's scroll draws besides
/// ([`SIGHT_DRAWN`]).
fn drop_rows(h: &Harness<'_, Moonglow>, at: egui::Rect) -> Vec<String> {
    let mut rows: Vec<(f32, String)> = h
        .get_all_by_role(egui::accesskit::Role::Button)
        .filter(|n| {
            let r = n.rect();
            r.top() >= at.bottom() - 1.0 && (r.left() - at.left()).abs() < 24.0
        })
        .filter_map(|n| Some((n.rect().top(), n.accesskit_node().label()?.to_string())))
        .filter(|(_, l)| ResRef::from_str(l).is_ok() && !l.is_empty() && !l.contains(' '))
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.into_iter().map(|(_, l)| l).collect()
}

/// Clicks into a box and types `text` over what it holds.
fn type_into(h: &mut Harness<'_, Moonglow>, at: egui::Rect, text: &str) {
    h.hover_at(at.center());
    h.step();
    press(h, at.center(), true, egui::Modifiers::NONE);
    h.step();
    press(h, at.center(), false, egui::Modifiers::NONE);
    settle(h);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.event(egui::Event::Text(text.into()));
    h.run_steps(3);
}

/// The drop list lists the module's and its hak's scripts (`.nss`: not a
/// compiled script alone, nor the game's), 8 rows at a time, and narrows
/// as a name is typed; Down and Enter take a row; a name typed that is no
/// script's, a game script's among them, is kept as typed.
#[test]
fn the_drop_list_offers_the_module_s_and_its_haks_scripts_narrowed_as_typed() {
    let Some(mut h) = script_harness("script-fields-drop") else { return };
    let at = row_box(&h, "Events", "OnAcquireItem");
    in_row(&h, "Events", "OnAcquireItem", SHOW_LIST).click();
    settle(&mut h);
    let rows = drop_rows(&h, at);
    assert_eq!(rows.len(), SIGHT_DRAWN, "{rows:?}");
    assert_eq!(rows[..3], ["mg_hak_one", "mg_hak_two", "mg_m01"], "the game's not among them");
    // Narrowed as typed.
    type_into(&mut h, at, "mg_m0");
    let rows = drop_rows(&h, at);
    assert_eq!(rows.len(), SIGHT_DRAWN, "nine take it: {rows:?}");
    assert!(rows.iter().all(|r| r.starts_with("mg_m0")), "{rows:?}");
    type_into(&mut h, at, "mg_hak");
    assert_eq!(drop_rows(&h, at), ["mg_hak_one", "mg_hak_two"], "no compiled script alone");
    // Down to the second, Enter takes it.
    h.key_press(egui::Key::ArrowDown);
    h.key_press(egui::Key::ArrowDown);
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert_eq!(event(&mut h, "Mod_OnAcquirItem"), "mg_hak_two");
    // Enter with no row moved to keeps the name typed, though rows take it.
    type_into(&mut h, at, "mg_hak_o");
    h.key_press(egui::Key::Enter);
    h.key_press(egui::Key::Tab);
    settle(&mut h);
    assert_eq!(event(&mut h, "Mod_OnAcquirItem"), "mg_hak_o", "kept as typed");
    // A game script's name typed by hand is kept, and shown as it is.
    type_into(&mut h, at, "nw_c2_default1");
    h.key_press(egui::Key::Tab);
    settle(&mut h);
    assert_eq!(event(&mut h, "Mod_OnAcquirItem"), "nw_c2_default1");
    assert!(drop_rows(&h, at).is_empty(), "closed");
}

/// Escape closes the drop list and leaves the window it is in open, the
/// name typed still in the box (Area Properties, whose Escape is its
/// Cancel).
#[test]
fn escape_closes_the_drop_list_alone() {
    let Some(mut h) = script_harness("script-fields-escape") else { return };
    let area = h.state().ws.as_ref().unwrap().module.keys_of(ResType::ARE).next().unwrap().resref;
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::AreaProperties(area)));
    settle(&mut h);
    page(&mut h, "Events");
    let at = row_box(&h, "Events", "OnEnter");
    type_into(&mut h, at, "mg_m");
    assert!(!drop_rows(&h, at).is_empty(), "open as typed");
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    let rows = drop_rows(&h, at);
    assert!(rows.is_empty(), "closed: {rows:?}");
    assert!(h.state().dock.find_tab(&Tab::AreaProperties(area)).is_some(), "the window stays");
    let typed = in_page(&h, "Events")
        .get_all_by_role(egui::accesskit::Role::TextInput)
        .find(|n| n.rect() == at)
        .and_then(|n| n.accesskit_node().value().map(|v| v.to_string()));
    assert_eq!(typed.as_deref(), Some("mg_m"), "the name typed stays");
}

/// "…" opens Select Resource on the module's scripts every time, the
/// field's name typed in it; the three Resources to Show and their
/// counts; the Name Filter's rows are the module's own rrf_nss.2da's (not
/// its hak's), and choosing one empties the name and lists what it takes
/// (Campaign, `nw_o0_`: 14 of the game's, as Aurora lists them); Open
/// sets the field.
#[test]
fn select_resource_lists_by_where_the_scripts_are_from_and_by_name_filter() {
    let Some(mut h) = script_harness("script-fields-picker") else { return };
    let at = row_box(&h, "Events", "OnAcquireItem");
    type_into(&mut h, at, "mg_m03");
    h.key_press(egui::Key::Tab);
    settle(&mut h);
    in_row(&h, "Events", "OnAcquireItem", "…").click();
    settle(&mut h);
    let own = h.state().ws.as_ref().unwrap().module.keys_of(ResType::NSS).count();
    {
        let p = h.state_mut().script_picker.as_mut().expect("Select Resource");
        assert_eq!(p.shown, mg_ui::script_tools::ScriptsShown::Module);
        assert_eq!(p.name, "mg_m03", "the field's name");
        assert_eq!(p.listed().len(), 1);
    }
    assert!(h.query_by_label("1 resource").is_some(), "its count");
    h.state_mut().script_picker.as_mut().unwrap().name.clear();
    h.run_steps(2);
    assert_eq!(h.state_mut().script_picker.as_mut().unwrap().listed().len(), own);
    h.get_by_label("Haks only").click();
    h.run_steps(2);
    let p = h.state_mut().script_picker.as_mut().unwrap();
    assert_eq!(
        p.listed(),
        [ResRef::from_str("mg_hak_one").unwrap(), ResRef::from_str("mg_hak_two").unwrap()]
    );
    h.get_by_label("All resources").click();
    h.run_steps(2);
    let all = h.state_mut().script_picker.as_mut().unwrap().listed().len();
    assert!(all > 4000, "the game's too: {all}");
    assert!(h.query_by_label(&format!("{all} resources")).is_some());
    // The Name Filter: the module's own table's rows.
    let p = h.state().script_picker.as_ref().unwrap();
    let labels: Vec<&str> = p.filters.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(labels, ["Mine", "Campaign"], "the module's rrf_nss.2da, not the hak's");
    h.state_mut().script_picker.as_mut().unwrap().name = "mg".into();
    h.run_steps(2);
    h.get_all_by_label("Name filter").last().unwrap().click();
    h.run_steps(2);
    h.get_by_label("Campaign").click();
    settle(&mut h);
    let p = h.state_mut().script_picker.as_mut().unwrap();
    assert_eq!(p.name, "", "the name typed goes");
    assert_eq!(p.listed().len(), 14, "nw_o0_, x0_o0_ and x2_o0_, as Aurora's Module");
    h.get_all_by_label("Cancel").last().unwrap().click();
    settle(&mut h);
    assert!(h.state().script_picker.is_none());
    // Opened again: on the module's alone (All is not remembered); a row
    // chosen and Open set the field.
    in_row(&h, "Events", "OnAcquireItem", "…").click();
    settle(&mut h);
    let p = h.state_mut().script_picker.as_mut().unwrap();
    assert_eq!(p.shown, mg_ui::script_tools::ScriptsShown::Module);
    p.name.clear();
    h.run_steps(2);
    h.get_by_label("mg_m05").click();
    h.run_steps(2);
    h.get_all_by_label("Open").last().unwrap().click();
    settle(&mut h);
    assert_eq!(event(&mut h, "Mod_OnAcquirItem"), "mg_m05");
}

/// Edit beside an empty field opens an untitled script, which the
/// module's Save leaves out; its Save asks its name (Save Resource), puts
/// it into the module and fills the field, two Undo steps.
#[test]
fn edit_on_an_empty_field_writes_a_new_script_and_fills_the_field() {
    let Some(mut h) = script_harness("script-fields-untitled") else { return };
    in_row(&h, "Events", "OnAcquireItem", "Edit").click();
    settle(&mut h);
    let untitled = ResKey::parse("untitled000", ResType::NSS).unwrap();
    assert_eq!(h.state().untitled_scripts(), [untitled]);
    assert!(h.state().dock.find_tab(&Tab::Script(untitled)).is_some(), "in the editor");
    assert_eq!(
        h.state().script_text(untitled).unwrap().replace("\r\n", "\n"),
        "void main()\n{\n\n}\n"
    );
    h.state_mut().scripts_mut_for_test(untitled, "void main()\n{\n    int x;\n}\n");
    // The module's Save: not this one, which has no name yet.
    h.state_mut().actions.push(mg_ui::Action::Save);
    settle(&mut h);
    let has =
        |h: &Harness<'_, Moonglow>, k: &ResKey| h.state().ws.as_ref().unwrap().module.contains(k);
    assert!(!has(&h, &untitled), "never the module's under its untitled name");
    // Its own Save: Save Resource asks the name.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Script(untitled)));
    settle(&mut h);
    script_click(&mut h, "Save");
    settle(&mut h);
    let p = h.state_mut().script_picker.as_mut().expect("Save Resource");
    assert_eq!(p.shown, mg_ui::script_tools::ScriptsShown::Module);
    p.name = "mg_new".into();
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    let key = ResKey::parse("mg_new", ResType::NSS).unwrap();
    assert!(has(&h, &key), "saved into the module");
    assert!(h.state().untitled_scripts().is_empty());
    assert!(h.state().dock.find_tab(&Tab::Script(key)).is_some(), "its tab took the name");
    assert_eq!(event(&mut h, "Mod_OnAcquirItem"), "mg_new", "the field filled");
    let undo =
        |h: &Harness<'_, Moonglow>| h.state().ws.as_ref().unwrap().can_undo().map(str::to_string);
    assert_eq!(undo(&h).as_deref(), Some("OnAcquireItem script"));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(event(&mut h, "Mod_OnAcquirItem"), "");
    assert!(has(&h, &key), "the script is a step of its own");
    // Another, typed in and closed: asked, as any script; Save asks its
    // name, and the tab closes once it is saved. (The first's window
    // closed: it stood over the field.)
    close_tab(h.state_mut(), &Tab::Script(key));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::ModuleProperties));
    settle(&mut h);
    page(&mut h, "Events");
    in_row(&h, "Events", "OnAcquireItem", "Edit").click();
    settle(&mut h);
    let untitled = h.state().untitled_scripts()[0];
    h.state_mut().scripts_mut_for_test(untitled, "void main() { }\n");
    h.state_mut().actions.push(mg_ui::Action::CloseTabs(vec![Tab::Script(untitled)]));
    settle(&mut h);
    assert!(h.query_by_label_contains(&format!("Save changes to {untitled}")).is_some(), "asked");
    h.get_all_by_label("Save").last().unwrap().click();
    settle(&mut h);
    assert!(h.state().dock.find_tab(&Tab::Script(untitled)).is_some(), "open until named");
    h.state_mut().script_picker.as_mut().expect("Save Resource").name = "mg_second".into();
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    let second = ResKey::parse("mg_second", ResType::NSS).unwrap();
    assert!(has(&h, &second));
    assert!(h.state().dock.find_tab(&Tab::Script(second)).is_none(), "closed once saved");
    assert_eq!(event(&mut h, "Mod_OnAcquirItem"), "mg_second");
}

/// An untitled script saved under the name of a script open in another
/// editor with unsaved changes: Save Resource asks first (its button says
/// Replace), and the open script keeps its text until the second press;
/// then one tab of it is left, the one saved (review 5.16 SC1).
#[test]
fn saving_over_a_script_open_with_unsaved_changes_asks_first() {
    let Some(mut h) = script_harness("script-fields-save-over-open") else { return };
    let save_as = |h: &mut Harness<'_, Moonglow>, name: &str| {
        script_click(h, "Save");
        settle(h);
        h.state_mut().script_picker.as_mut().expect("Save Resource").name = name.into();
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        settle(h);
    };
    // A script of the module's, open with changes not saved.
    in_row(&h, "Events", "OnAcquireItem", "Edit").click();
    settle(&mut h);
    let first = h.state().untitled_scripts()[0];
    h.state_mut().scripts_mut_for_test(first, "void main() { }\n");
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Script(first)));
    settle(&mut h);
    save_as(&mut h, "mg_open");
    let open = ResKey::parse("mg_open", ResType::NSS).unwrap();
    // Another untitled script (the first's window closed: it stood over
    // the field), then the first opened again and changed.
    // (The field emptied again: Undo of its filling.)
    close_tab(h.state_mut(), &Tab::Script(open));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::ModuleProperties));
    settle(&mut h);
    page(&mut h, "Events");
    in_row(&h, "Events", "OnAcquireItem", "Edit").click();
    settle(&mut h);
    let second = h.state().untitled_scripts()[0];
    h.state_mut().scripts_mut_for_test(second, "void main() { int theirs; }\n");
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Script(open)));
    settle(&mut h);
    h.state_mut().scripts_mut_for_test(open, "void main() { int mine; }\n");
    // The second saved under its name.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Script(second)));
    settle(&mut h);
    // The highlighted row is the target, even with just a prefix typed.
    script_click(&mut h, "Save");
    settle(&mut h);
    h.state_mut().script_picker.as_mut().unwrap().name = "mg_o".into();
    settle(&mut h);
    h.key_press(egui::Key::ArrowDown);
    settle(&mut h);
    assert_eq!(h.state().script_picker.as_ref().unwrap().selected, Some(open.resref));
    assert!(h.query_by_label_contains("Save replaces mg_open.nss").is_some());
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    let p = h.state().script_picker.as_ref().expect("asked, still open");
    assert_eq!(p.confirm.map(|r| r.to_string()).as_deref(), Some("mg_open"));
    assert!(h.query_by_label("Replace").is_some(), "the button says Replace");
    assert!(h.query_by_label_contains("mg_open.nss has unsaved changes").is_some());
    assert!(h.state().script_text(open).unwrap().contains("mine"), "kept until replaced");
    // Replace: one tab of it, the one saved.
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert!(h.state().script_picker.is_none());
    assert!(h.state().untitled_scripts().is_empty());
    assert!(h.state().script_text(open).unwrap().contains("theirs"), "replaced");
    let tabs = h.state().dock.iter_all_tabs().filter(|(_, t)| **t == Tab::Script(open)).count();
    assert_eq!(tabs, 1, "one tab of it");
}

/// Edit beside a game script's name warns (Aurora's words), then opens
/// it to be edited, not the module's until saved; Never warn again turns
/// Options' setting off, and with it on again the warning is back. A
/// hak's script's warning names the hak.
#[test]
fn edit_on_a_game_script_warns_then_opens_it_to_be_edited() {
    let Some(mut h) = script_harness("script-fields-game") else { return };
    let edit = |h: &mut Harness<'_, Moonglow>, name: &str| {
        let name = ResRef::from_str(name).unwrap();
        h.state_mut().actions.push(mg_ui::Action::EditScript { name, condition: false });
        settle(h);
        ResKey::new(name, ResType::NSS)
    };
    let key = edit(&mut h, "nw_c2_default1");
    assert_eq!(h.state().game_script_ask, Some(key));
    assert!(h.query_by_label_contains("already exists as a standard game resource").is_some());
    h.get_all_by_label("OK").last().unwrap().click();
    settle(&mut h);
    assert!(h.state().dock.find_tab(&Tab::Script(key)).is_some(), "editable, in the editor");
    assert!(h.state().editing_game_script(&key));
    assert!(!h.state().ws.as_ref().unwrap().module.contains(&key), "not the module's yet");
    // Never warn again.
    let key = edit(&mut h, "nw_c2_default2");
    assert_eq!(h.state().game_script_ask, Some(key));
    h.get_by_label("Never warn again").click();
    h.run_steps(2);
    h.get_all_by_label("OK").last().unwrap().click();
    settle(&mut h);
    assert!(h.state().settings.no_game_script_warning, "Options' setting off");
    let key = edit(&mut h, "nw_c2_default3");
    assert_eq!(h.state().game_script_ask, None, "not asked");
    assert!(h.state().dock.find_tab(&Tab::Script(key)).is_some());
    // Turned back on in Options.
    h.state_mut().settings.no_game_script_warning = false;
    let key = edit(&mut h, "nw_c2_default4");
    assert_eq!(h.state().game_script_ask, Some(key), "asked again");
    // A hak's names the hak.
    let hak = ResKey::parse("mg_hak_one", ResType::NSS).unwrap();
    let words = mg_ui::script_field::game_script_warning(h.state(), &hak);
    assert!(words.contains("mg_sf_hak"), "{words}");
}

/// Every kind of host draws the script field: Module Properties' and
/// Area Properties' events, a blueprint's Scripts page and a
/// conversation's script fields (a line's condition and action, the
/// conversation's end scripts).
#[test]
fn every_kind_of_host_draws_the_script_field() {
    let Some(mut h) = script_harness("script-fields-hosts") else { return };
    let rows = in_page(&h, "Events").get_all_by_label(SHOW_LIST).count();
    assert!(rows >= 20, "Module Properties' events: {rows}");
    let area = h.state().ws.as_ref().unwrap().module.keys_of(ResType::ARE).next().unwrap().resref;
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::AreaProperties(area)));
    settle(&mut h);
    page(&mut h, "Events");
    assert_eq!(in_page(&h, "Events").get_all_by_label(SHOW_LIST).count(), 4, "Area Properties'");
    drop(h);

    let Some((mut h, _)) = blueprint_harness("nw_bandit001", "sf_bandit", ResType::UTC) else {
        return;
    };
    settle(&mut h);
    page(&mut h, "Scripts");
    assert_eq!(in_page(&h, "Scripts").get_all_by_label(SHOW_LIST).count(), 13, "a creature's");
    drop(h);

    let (mut h, _) = crate::conversation_panels::dialogs_window(
        Mode::Floating,
        "ui-sf-dialog",
        &["talk"],
        1600.0,
    );
    close_tab(h.state_mut(), &Tab::ModuleProperties);
    settle(&mut h);
    h.get_by_label("[OWNER] - Hello there.").click();
    settle(&mut h);
    let fields = h.get_all_by_label(SHOW_LIST).count();
    assert_eq!(fields, 4, "a line's condition and action, Normal end and Aborted");
    let edits = h.get_all_by_label("Edit").count();
    assert!(edits >= 4, "each with its Edit: {edits}");
}
