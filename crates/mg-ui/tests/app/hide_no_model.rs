//! Hide rows with no model (RulesOfOverwatch's request): the Appearance
//! Gallery's header check box, on by default, leaves out the rows whose
//! model is not there (none named, `USER`, or not in the load order), not
//! those named "reserved"; the current appearance stays; the count says
//! how many are hidden; the Properties' appearance lists follow it.

use crate::appearance_tab::gallery_in_tabs;
use crate::common::*;
use mg_ui::appearance_gallery::{HIDE, Kind};

/// A user folder whose override has a genericdoors.2da and a doortypes.2da
/// of our own: a row with a model the game has (`Wood`, `Real`), one named
/// reserved with that model (`OS_RESERVED`), one naming none (`Empty`),
/// one whose model no one has (`Gone`) and a reserved one (`USER`).
fn user_with_doors(name: &str) -> Option<std::path::PathBuf> {
    let root = mg_testkit::nwn_root()?;
    // (A door model the game has, from its own genericdoors.2da.)
    let model = {
        let app = game_app(&root, None);
        let game = app.game.as_deref().unwrap();
        let table = game.table("genericdoors").unwrap();
        (0..table.len())
            .filter_map(|r| table.get(r, "ModelName"))
            .map(str::to_ascii_lowercase)
            .find(|m| ResKey::parse(m, ResType::MDL).is_some_and(|k| game.resman.contains(&k)))
            .expect("a door model in the game")
    };
    let dir = mg_testkit::scratch_dir(name);
    let user = user_folder(&dir, &["override"]);
    let generic = format!(
        "2DA V2.0\n\n Label Name ModelName\n0 Wood **** {model}\n1 OS_RESERVED **** {model}\n\
         2 Empty **** ****\n3 Gone **** mg_none_door\n4 Mine **** USER\n"
    );
    let types = format!(
        "2DA V2.0\n\n Label StringRefGame Model TileSet\n0 Generic **** **** ****\n\
         1 Real **** {model} ****\n2 USER **** USER ****\n3 Gone **** mg_none_door ****\n"
    );
    std::fs::write(user.join("override/genericdoors.2da"), generic).unwrap();
    std::fs::write(user.join("override/doortypes.2da"), types).unwrap();
    Some(user)
}

/// The door blueprint's fields set: its door type and generic door.
fn set_door(h: &mut Harness<'_, Moonglow>, key: ResKey, appearance: u32, generic: u32) {
    let edits = [("Appearance", appearance), ("GenericType_New", generic)].map(|(label, v)| {
        mg_edit::Edit::SetField {
            key,
            path: mg_edit::GffPath::root(),
            label: label.into(),
            value: Some(mg_gff::Value::Dword(v)),
        }
    });
    let command = mg_edit::Command::new("door", edits.to_vec());
    h.state_mut().actions.push(mg_ui::Action::Apply(command));
    settle(h);
}

/// The gallery's pictures by name.
fn cells(h: &Harness<'_, Moonglow>) -> Vec<String> {
    let names = ["Wood", "OS_RESERVED", "Empty", "Gone", "Mine"];
    h.query_all_by(|n| {
        n.role() == egui::accesskit::Role::Button
            && n.label().is_some_and(|l| names.contains(&l.as_str()))
    })
    .filter_map(|n| n.accesskit_node().label())
    .collect()
}

/// The count, as the Status Bar says it (the header's, without the
/// table's name: the header puts it in More where the tab is narrow).
fn count(h: &Harness<'_, Moonglow>) -> String {
    let said = h.state().status_said().to_vec();
    said.iter().find(|s| s.contains(" appearances")).cloned().unwrap_or_else(|| panic!("{said:?}"))
}

/// Gallery… for a door whose generic door has a model no one has: that
/// row is shown, the other rows with no model hidden, the reserved row
/// with a model kept; given to the selection (none), it goes too; the
/// check box off shows every row; Options keep it.
#[test]
fn the_gallery_hides_the_rows_with_no_model() {
    let Some(user) = user_with_doors("hide-no-model-gallery") else { return };
    let Some((mut h, key)) =
        blueprint_harness_with("nw_door_strong", "hide_gallery", ResType::UTD, Some(user))
    else {
        return;
    };
    assert!(!h.state().settings.show_rows_without_model, "hidden by default");
    set_door(&mut h, key, 0, 3);
    // (A tab of the main window, wide: the check box in the header, not
    // in its More.)
    gallery_in_tabs(&mut h, key);
    assert_eq!(h.state().placeable_gallery.as_ref().map(|g| g.kind), Some(Kind::Door));
    let mut shown = cells(&h);
    shown.sort();
    assert_eq!(shown, ["Gone", "OS_RESERVED", "Wood"], "the current one kept, Gone");
    assert_eq!(count(&h), "5 appearances, 2 hidden");
    let header = |h: &Harness<'_, Moonglow>, said: &str| {
        h.query_all_by(|n| n.value().as_deref() == Some(said)).next().is_some()
    };
    assert!(header(&h, "5 appearances, 2 hidden (genericdoors.2da)"), "the header's count");
    // Given to the selection, none: no current one, so Gone goes too.
    h.get_by_label("Use the Selection").click();
    settle(&mut h);
    let mut shown = cells(&h);
    shown.sort();
    assert_eq!(shown, ["OS_RESERVED", "Wood"], "a reserved row with a model stays");
    assert_eq!(count(&h), "5 appearances, 3 hidden");
    // The check box off: every row, and Options keep it.
    h.get_by_label(HIDE).click();
    settle(&mut h);
    assert!(h.state().settings.show_rows_without_model, "kept in the settings");
    assert_eq!(cells(&h).len(), 5, "every row: {:?}", cells(&h));
    assert_eq!(count(&h), "5 appearances");
    h.get_by_label(HIDE).click();
    settle(&mut h);
    assert!(!h.state().settings.show_rows_without_model);
    assert_eq!(cells(&h).len(), 2);
}

/// The open dropdown's rows starting so.
fn rows_starting(h: &Harness<'_, Moonglow>, words: &[&str]) -> Vec<String> {
    let mut found: Vec<String> = h
        .query_all_by(|n| n.label().is_some_and(|l| words.iter().any(|w| l.starts_with(w))))
        .filter(|n| n.accesskit_node().role() != egui::accesskit::Role::ComboBox)
        .filter_map(|n| n.accesskit_node().label())
        .collect();
    found.sort();
    found.dedup();
    found
}

/// The dropdown whose value starts with `value` opened.
fn open_list(h: &mut Harness<'_, Moonglow>, value: &str) {
    let combo = egui_kittest::kittest::by().role(egui::accesskit::Role::ComboBox);
    let at = h
        .query_all(combo)
        .find(|n| n.accesskit_node().value().is_some_and(|v| v.starts_with(value)))
        .map(|n| n.rect().center())
        .unwrap_or_else(|| panic!("a dropdown showing {value}"));
    h.hover_at(at);
    press(h, at, true, egui::Modifiers::NONE);
    press(h, at, false, egui::Modifiers::NONE);
    h.run_steps(3);
}

/// A door's Appearance Type list (doortypes.2da) and Generic Appearance
/// list (genericdoors.2da, the gallery's rows) leave out the rows with no
/// model, as the gallery does, the door's own kept; the generic door type
/// stays; the check box off, they show every row.
#[test]
fn a_door_s_appearance_lists_hide_the_rows_with_no_model() {
    let Some(user) = user_with_doors("hide-no-model-lists") else { return };
    let Some((mut h, key)) =
        blueprint_harness_with("nw_door_strong", "hide_lists", ResType::UTD, Some(user))
    else {
        return;
    };
    let no_model = mg_rules::appearance::NO_MODEL;
    // The door type, Gone (no model): kept, marked; USER gone.
    set_door(&mut h, key, 3, 0);
    open_list(&mut h, "Gone");
    let types = ["Generic", "Real", "USER", "Gone"];
    assert_eq!(
        rows_starting(&h, &types),
        ["Generic".to_string(), format!("Gone{no_model}"), "Real".into()]
    );
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    // The generic door's list (the type 0): Wood's, the gallery's rows.
    set_door(&mut h, key, 0, 0);
    open_list(&mut h, "Wood");
    let generic = ["Wood", "OS_RESERVED", "Empty", "Gone", "Mine"];
    assert_eq!(rows_starting(&h, &generic), ["OS_RESERVED", "Wood"]);
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    // Shown again: every row.
    h.state_mut().settings.show_rows_without_model = true;
    settle(&mut h);
    open_list(&mut h, "Wood");
    assert_eq!(rows_starting(&h, &generic).len(), 5, "{:?}", rows_starting(&h, &generic));
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    set_door(&mut h, key, 3, 0);
    open_list(&mut h, "Gone");
    assert!(rows_starting(&h, &["USER"]).iter().any(|r| r.starts_with("USER")), "USER shown");
}

/// Every row with no model, none current: the gallery says so, and its
/// Show Rows with No Model turns the check box off and shows them all.
#[test]
fn a_gallery_with_every_row_hidden_offers_to_show_them() {
    let dir = mg_testkit::scratch_dir("hide-no-model-every-row");
    let user = user_folder(&dir, &["override"]);
    let generic = "2DA V2.0\n\n Label Name ModelName\n0 Empty **** ****\n\
                   1 Gone **** mg_none_door\n2 Mine **** USER\n";
    std::fs::write(user.join("override/genericdoors.2da"), generic).unwrap();
    let Some((mut h, key)) =
        blueprint_harness_with("nw_door_strong", "hide_every_row", ResType::UTD, Some(user))
    else {
        return;
    };
    set_door(&mut h, key, 0, 1);
    gallery_in_tabs(&mut h, key);
    // Given to the selection (none): no current row, so every row goes.
    h.get_by_label("Use the Selection").click();
    settle(&mut h);
    assert!(cells(&h).is_empty(), "{:?}", cells(&h));
    h.get_by_label("No doors with a model in genericdoors.2da");
    h.get_by_label("Show Rows with No Model").click();
    settle(&mut h);
    assert!(h.state().settings.show_rows_without_model, "the check box off");
    let mut shown = cells(&h);
    shown.sort();
    assert_eq!(shown, ["Empty", "Gone", "Mine"]);
}

/// A custom flag list with gaps and rows on both sides of the byte limit.
/// Filtering never changes the stored row or hides a missing current flag.
#[test]
fn waypoint_choices_keep_the_current_flag_and_only_offer_byte_rows() {
    use crate::appearance_tab::grid_of;
    use mg_gff::Value;
    let Some(root) = mg_testkit::nwn_root() else { return };
    let app = game_app(&root, None);
    let table = app.game.as_ref().unwrap().table("waypoint").unwrap();
    let model = table.get(1, "RESREF").unwrap();
    let mut flags = format!(
        "2DA V2.0\n\n LABEL RESREF STRREF\n0 **** **** ****\n1 MissingFlag mg_gone ****\n2 OtherMissing **** ****\n3 NorthFlag {model} ****\n"
    );
    for i in 4..255 {
        flags.push_str(&format!("{i} **** **** ****\n"));
    }
    flags.push_str(&format!("255 LastFlag {model} ****\n256 HighFlag {model} ****\n"));
    let dir = mg_testkit::scratch_dir("waypoint-byte-rows");
    let user = user_folder(&dir, &["override"]);
    std::fs::write(user.join("override/waypoint.2da"), flags).unwrap();
    let (mut h, key) =
        blueprint_harness_with("nw_waypoint001", "kept_flag", ResType::UTW, Some(user)).unwrap();
    let edit = mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: "Appearance".into(),
        value: Some(Value::Byte(1)),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("flag", vec![edit])));
    settle(&mut h);
    open_list(&mut h, "MissingFlag");
    let names = ["MissingFlag", "OtherMissing", "NorthFlag", "LastFlag", "HighFlag"];
    assert_eq!(rows_starting(&h, &names), ["LastFlag", "MissingFlag  (no model)", "NorthFlag"]);
    h.get_by(list_filter).click();
    settle(&mut h);
    h.get_by(list_filter).type_text("255");
    settle(&mut h);
    assert_eq!(rows_starting(&h, &names), ["LastFlag"]);
    h.get_by_label("LastFlag").click();
    settle(&mut h);
    assert_eq!(field(&mut h, &key).get("Appearance"), Some(&Value::Byte(255)));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    let before = field(&mut h, &key);
    assert_eq!(before.get("Appearance"), Some(&Value::Byte(1)));
    gallery_in_tabs(&mut h, key);
    assert_eq!(grid_of(&h, "Waypoints").1, 3);
    h.get_by_label(HIDE).click();
    settle(&mut h);
    assert_eq!(grid_of(&h, "Waypoints").1, 4);
    assert!(h.query_by_label("HighFlag").is_none());
    h.get_by_label(HIDE).click();
    settle(&mut h);
    let find = |n: &egui_kittest::kittest::AccessKitNode<'_>| n.placeholder() == Some("Find");
    h.get_by(find).click();
    settle(&mut h);
    h.get_by(find).type_text("last");
    settle(&mut h);
    assert_eq!(grid_of(&h, "Waypoints").1, 1);
    h.key_press(egui::Key::ArrowDown);
    settle(&mut h);
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    let mut expected = before.clone();
    expected.set("Appearance", Value::Byte(255));
    assert_eq!(field(&mut h, &key), expected);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(field(&mut h, &key), before);
}
