//! The same control for explicit identities in different resources.
use crate::common::*;
use mg_ui::Action;

fn click(h: &mut Harness<'_, Moonglow>, label: &str) {
    h.get_by_label(label).click();
    settle(h);
}

#[test]
fn uuid_area_is_in_its_git_and_module_in_its_ifo() {
    let Some((mut h, area)) = area_ui_harness("ui-uuid-area") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let are = ResKey::new(area, ResType::ARE);
    let saved = field(&mut h, &git);
    h.state_mut().actions.push(Action::OpenTab(Tab::AreaProperties(area)));
    settle(&mut h);
    page(&mut h, "Advanced");
    click(&mut h, "Generate UUID");
    let placed = field(&mut h, &git);
    let id = placed.string("UUID").unwrap();
    assert_eq!(id.len(), 36);
    assert_eq!(id[14], b'4');
    assert!(!field(&mut h, &are).contains("UUID"));
    click(&mut h, "Clear UUID");
    assert_eq!(field(&mut h, &git), saved);
    h.state_mut().actions.push(Action::Undo);
    settle(&mut h);
    assert_eq!(field(&mut h, &git), placed);
    click(&mut h, "Cancel");
    assert_eq!(field(&mut h, &git), saved);

    h.state_mut().actions.push(Action::OpenTab(Tab::ModuleProperties));
    settle(&mut h);
    page(&mut h, "Advanced");
    let ifo = Module::info_key();
    let mut info = field(&mut h, &ifo);
    click(&mut h, "Generate UUID");
    let now = field(&mut h, &ifo);
    let module = now.string("Mod_UUID").unwrap();
    assert_eq!(module.len(), 36);
    assert_ne!(module, id);
    info.set("Mod_UUID", mg_gff::Value::String(module.to_vec()));
    assert_eq!(now, info);
}

#[test]
fn uuid_on_an_item_changes_only_its_id() {
    let Some((mut h, key)) = blueprint_harness("nw_wamar001", "uuid_item", ResType::UTI) else {
        return;
    };
    settle(&mut h);
    let old = field(&mut h, &key);
    click(&mut h, "Generate UUID");
    let mut changed = field(&mut h, &key);
    let id = changed.string("UUID").unwrap().to_vec();
    assert_eq!(id.len(), 36);
    changed.remove("UUID");
    assert_eq!(changed, old);
    let typed = "BACDB882-BFF9-4F62-83DA-F57F0A091CC1";
    let lower = typed.to_ascii_lowercase();
    retype(&mut h, std::str::from_utf8(&id).unwrap(), typed);
    assert_eq!(field(&mut h, &key).string("UUID"), Some(lower.as_bytes()));
    let depth = h.state().ws.as_ref().unwrap().undo_depth();
    for bad in ["1234", "   ", &format!("{typed}0")] {
        retype(&mut h, &lower, bad);
        assert_eq!(field(&mut h, &key).string("UUID"), Some(lower.as_bytes()));
        assert_eq!(h.state().ws.as_ref().unwrap().undo_depth(), depth);
    }
    click(&mut h, "Generate UUID");
    assert_ne!(field(&mut h, &key).string("UUID"), Some(lower.as_bytes()));
    click(&mut h, "Cancel");
    assert_eq!(field(&mut h, &key), old);
}

#[test]
fn copying_an_area_leaves_the_area_and_waypoint_ids_with_the_original() {
    let Some((mut h, area)) = area_ui_harness("ui-uuid-copy") else { return };
    let git = ResKey::new(area, ResType::GIT);
    let path = mg_edit::GffPath::root().item("WaypointList", 0);
    for tab in [Tab::AreaProperties(area), Tab::Instance { area, path: path.clone() }] {
        h.state_mut().actions.push(Action::OpenTab(tab));
        settle(&mut h);
        page(&mut h, "Advanced");
        click(&mut h, "Generate UUID");
        click(&mut h, "OK");
    }
    let original = field(&mut h, &git);
    let path_on_disk = mg_testkit::scratch_dir("ui-uuid-reopen").join("ids.mod");
    let ws = h.state_mut().ws.as_mut().unwrap();
    ws.save_as(&ModuleLocation::Archive(path_on_disk.clone())).unwrap();
    let saved = Module::open(&path_on_disk).unwrap();
    assert_eq!(saved.gff(&git).unwrap().unwrap().root, original);
    let id = original.string("UUID").unwrap();
    assert_ne!(path.get(&original).unwrap().string("UUID").unwrap(), id);
    h.state_mut().actions.push(Action::CopyDialog(ResKey::new(area, ResType::ARE)));
    settle(&mut h);
    h.state_mut().copy_as.as_mut().unwrap().resref = "second".into();
    settle(&mut h);
    click(&mut h, "Create Copy");
    let mut expected = original.clone();
    expected.remove("UUID");
    path.get_mut(&mut expected).unwrap().remove("UUID");
    assert_eq!(field(&mut h, &ResKey::parse("second", ResType::GIT).unwrap()), expected);
    assert_eq!(field(&mut h, &git), original);
}
