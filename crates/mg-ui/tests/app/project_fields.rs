//! A project's own names, tips, and hidden fields for the door, placeable,
//! and creature Properties (`[fields.<type>]` in its `moonglow.toml`):
//! the forms, Undo, the raw GFF view, saving, and the fields the forms
//! draw held to the lists `[fields]` can name.

use crate::common::*;
use mg_module::project_file::known_fields;

/// A door's fields as a team names them: Fortitude renamed with a tip,
/// Reflex renamed, Hardness and Will hidden, and Plot renamed.
const DOOR_FIELDS: &str = "[fields.door]\n\
    Fort = { label = \"Armor class\", tooltip = \"The door's armor class against attacks.\" }\n\
    Ref = { label = \"Damage class\" }\n\
    Hardness = { hidden = true }\n\
    Will = { hidden = true }\n\
    Plot = { label = \"Indestructible\" }\n";

/// `name` of the game's, copied into a sample module kept in one file as
/// `copy`, with `fields` in the module's project file beside it
/// (`sample.moonglow.toml`), and its Properties opened.
fn project_harness(
    name: &str,
    copy: &str,
    t: ResType,
    fields: &str,
    height: f32,
) -> Option<(Harness<'static, Moonglow>, ResKey, std::path::PathBuf)> {
    project_harness_with(name, &[copy], t, fields, height, |_| {})
        .map(|(h, keys, path)| (h, keys[0], path))
}

/// [`project_harness`] with each copy (`copies`, opened together where
/// there are several) changed by `change` first.
fn project_harness_with(
    name: &str,
    copies: &[&str],
    t: ResType,
    fields: &str,
    height: f32,
    change: impl Fn(&mut mg_gff::Struct),
) -> Option<(Harness<'static, Moonglow>, Vec<ResKey>, std::path::PathBuf)> {
    let copy = copies[0];
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return None;
    };
    let dir = mg_testkit::scratch_dir(&crate::dialog_pattern::scratch(&format!("ui-pf-{copy}")));
    let path = sample_module(&dir);
    std::fs::write(dir.join("sample.moonglow.toml"), fields).unwrap();
    let mut app = game_app(&root, None);
    put_in(&mut app, Mode::Floating);
    app.open_module(&path);
    let said = &app.ws.as_ref().unwrap().module.project_file.warnings;
    assert!(said.is_empty(), "{said:?}");
    let game = app.game.as_deref().unwrap();
    let mut gff = mg_gff::Gff::read(&game.resman.get_named(name, t).unwrap()).unwrap();
    change(&mut gff.root);
    let data = gff.to_bytes().unwrap();
    let keys: Vec<ResKey> = copies.iter().map(|c| ResKey::parse(c, t).unwrap()).collect();
    let edits = keys
        .iter()
        .map(|&key| mg_edit::Edit::SetResource { key, data: Some(data.clone()) })
        .collect();
    app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new("copy", edits)));
    let tab = match keys.len() {
        1 => Tab::Blueprint(keys[0]),
        _ => Tab::Blueprints(keys.clone()),
    };
    app.actions.push(mg_ui::Action::OpenTab(tab));
    close_tab(&mut app, &Tab::ModuleProperties);
    app.palette_dock = false;
    Some((harness(app, 1000.0, height), keys, path))
}

/// The renamed fields show the project's names, a tip on the name where
/// it gives one, Moonglow's own names nowhere; the hidden fields are not
/// drawn, and the page's note names them.
#[test]
fn a_door_s_fields_show_the_project_s_names_and_tips_and_hide_its_hidden() {
    let Some((mut h, _, _)) =
        project_harness("nw_door_ttr_01", "door_named", ResType::UTD, DOOR_FIELDS, 800.0)
    else {
        return;
    };
    settle(&mut h);
    // (A label's words are its node's value; the field it names, and a
    // checkbox, have them as their label.)
    let shown = |h: &Harness<'_, Moonglow>, text: &str| {
        h.query_all_by_label(text).count() + h.query_all_by_value(text).count() > 0
    };
    for name in ["Armor class", "Damage class", "Indestructible"] {
        assert!(shown(&h, name), "{name} shown");
    }
    for gone in ["Fortitude save", "Reflex save", "Will save", "Hardness", "Plot"] {
        assert!(!shown(&h, gone), "{gone} not shown");
    }
    let note = "2 fields hidden by the project: Hardness and Will save";
    // (Found twice: the label and its text run, in one place.)
    assert!(h.query_all_by_value(note).next().is_some(), "the note");
    // The project's tip on the name.
    let label = |h: &Harness<'_, Moonglow>, text: &str| {
        let is_label =
            |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::Label;
        h.get_all_by_value(text).find(is_label).expect("the name's label").rect()
    };
    let rect = label(&h, "Armor class");
    let tip = tip_at(&mut h, rect);
    assert_eq!(tip.as_deref(), Some("The door's armor class against attacks."));
    // (A name the project gives no tip has none.)
    let rect = label(&h, "Damage class");
    assert_eq!(tip_at(&mut h, rect), None);
}

/// A change to a renamed field is named by the project's name in Undo, a
/// checkbox's too; a hidden field's value is kept in the file as it was,
/// and saved.
#[test]
fn undo_names_a_change_by_the_project_s_name_and_a_hidden_value_is_kept() {
    let Some((mut h, key, path)) =
        project_harness("nw_door_ttr_01", "door_undo", ResType::UTD, DOOR_FIELDS, 800.0)
    else {
        return;
    };
    settle(&mut h);
    let before = field(&mut h, &key);
    let (hardness, will) = (before.integer("Hardness"), before.integer("Will"));
    assert!(hardness.is_some() && will.is_some());
    h.get_by_label("Armor class: One More").click();
    settle(&mut h);
    let fort = field(&mut h, &key).integer("Fort");
    assert_eq!(fort, before.integer("Fort").map(|f| f + 1));
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Armor class"));
    h.get_by_label("Indestructible").click();
    settle(&mut h);
    assert_eq!(field(&mut h, &key).integer("Plot"), Some(1));
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Indestructible"));
    // Saved: the hidden fields as they were.
    h.state_mut().actions.push(mg_ui::Action::Save);
    settle(&mut h);
    let module = mg_module::Module::open(&path).unwrap();
    let saved = mg_gff::Gff::read(module.get(&key).unwrap()).unwrap().root;
    assert_eq!((saved.integer("Hardness"), saved.integer("Will")), (hardness, will));
    assert_eq!(saved.integer("Fort"), fort);
    assert_eq!(saved.integer("Plot"), Some(1));
}

/// Advanced › Edit GFF keeps every field, the project's name beside a
/// renamed one's GFF label, and "hidden in Properties" beside a hidden one's.
#[test]
fn the_gff_view_shows_the_project_s_names_beside_the_gff_labels() {
    let Some((mut h, key, _)) =
        project_harness("nw_door_ttr_01", "door_gff", ResType::UTD, DOOR_FIELDS, 800.0)
    else {
        return;
    };
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Gff(key)));
    settle(&mut h);
    // (In the GFF view's tab: the Properties window shows the renamed
    // fields too.)
    let shown = |h: &Harness<'_, Moonglow>, text: &str| {
        h.query_all_by_label(text).count() + h.query_all_by_value(text).count() > 0
    };
    for (gff, project) in [
        ("Fort", "Armor class"),
        ("Ref", "Damage class"),
        ("Hardness", "hidden in Properties"),
        ("Plot", "Indestructible"),
    ] {
        assert!(shown(&h, gff), "{gff} kept");
        assert!(shown(&h, project), "{project} beside {gff}");
    }
    assert!(shown(&h, "Will"), "Will kept");
}

/// Every field the door, placeable, and creature forms draw is one of the
/// fields `[fields.<type>]` can name (`known_fields`, which a project's
/// file is checked against), and every one of those is drawn: each page
/// of each form drawn, with the conditions its rows need.
#[test]
fn the_forms_draw_the_fields_the_project_can_name() {
    if mg_testkit::nwn_root().is_none() {
        eprintln!("skipped: no game install");
        return;
    }
    mg_ui::project_fields::record();
    let door = [
        "Basic",
        "Lock",
        "Trap",
        "Area Transition",
        "Scripts",
        "Advanced",
        "Variables",
        "Visuals",
        "Description",
        "Comments",
    ];
    let placeable = [
        "Basic",
        "Inventory",
        "Lock",
        "Trap",
        "Scripts",
        "Advanced",
        "Variables",
        "Visuals",
        "Description",
        "Comments",
    ];
    let creature = [
        "Basic",
        "Statistics",
        "Appearance",
        "Classes",
        "Skills",
        "Feats",
        "Special Abilities",
        "Inventory",
        "Scripts",
        "Advanced",
        "Variables",
        "Visuals",
        "Comments",
    ];
    for (name, t, pages) in [
        ("nw_door_ttr_01", ResType::UTD, &door[..]),
        ("plc_chest1", ResType::UTP, &placeable[..]),
        ("nw_bandit001", ResType::UTC, &creature[..]),
    ] {
        let Some((mut h, key, _)) =
            project_harness(name, &format!("all_{}", t.extension().unwrap_or("x")), t, "", 2400.0)
        else {
            return;
        };
        // (A creature of a body of parts: human, its Body Parts drawn.)
        if t == ResType::UTC {
            let set = mg_edit::Edit::SetField {
                key,
                path: mg_edit::GffPath::root(),
                label: "Appearance_Type".into(),
                value: Some(mg_gff::Value::Word(6)),
            };
            let human = mg_edit::Command::new("human", vec![set]);
            h.state_mut().actions.push(mg_ui::Action::Apply(human));
            settle(&mut h);
        }
        h.state_mut().blueprint_pages.insert((key, mg_edit::GffPath::root()), pages[0]);
        for page_name in pages {
            page(&mut h, page_name);
        }
        let drawn = mg_ui::project_fields::recorded(t);
        let known: std::collections::BTreeSet<String> =
            known_fields(t).iter().map(|l| l.to_string()).collect();
        let not_drawn: Vec<_> = known.difference(&drawn).collect();
        assert!(not_drawn.is_empty(), "{t}: named but not drawn: {not_drawn:?}");
        let not_named: Vec<_> = drawn.difference(&known).collect();
        assert!(not_named.is_empty(), "{t}: drawn but not named: {not_named:?}");
    }
}

/// A preset that sets several fields at once is named by its own name in
/// Undo, not by the project's name for the first of them: Alignment's
/// presets set Good–Evil (renamed here) and Lawful–Chaotic.
#[test]
fn a_preset_is_named_by_its_own_name() {
    let fields = "[fields.creature]\nGoodEvil = { label = \"Morality\" }\n";
    let Some((mut h, key, _)) =
        project_harness("nw_bandit001", "align_preset", ResType::UTC, fields, 1200.0)
    else {
        return;
    };
    settle(&mut h);
    page(&mut h, "Classes");
    let shown = h.query_all_by_label("Morality").count() + h.query_all_by_value("Morality").count();
    assert!(shown > 0, "the project's name");
    let before = field(&mut h, &key);
    let pick = if before.integer("GoodEvil") == Some(0) { "Lawful Good" } else { "Chaotic Evil" };
    let combo =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::ComboBox;
    h.get_all_by_label("Alignment").find(combo).expect("the presets").click();
    h.run();
    h.get_by_label(pick).click();
    settle(&mut h);
    assert_ne!(field(&mut h, &key).integer("GoodEvil"), before.integer("GoodEvil"));
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Alignment"));
}

/// A creature's Classes as a team names them: the section's title and tip,
/// the class column in each row's name, the level column's heading with
/// its tip; Special Abilities hidden, its page off the list and said in
/// the note under the first page; Undo by the level column's name.
const CLASS_FIELDS: &str = "[fields.creature]\n\
    ClassList = { label = \"Paths\", tooltip = \"The paths the creature walks.\" }\n\
    \"ClassList/Class\" = { label = \"Path\" }\n\
    \"ClassList/ClassLevel\" = { label = \"Steps\", tooltip = \"How far along the path.\" }\n\
    SpecAbilityList = { hidden = true }\n";

/// Whether `text` is shown: a label's words are its node's value, and the
/// field it names has them as its label.
fn shown(h: &Harness<'_, Moonglow>, text: &str) -> bool {
    h.query_all_by_label(text).count() + h.query_all_by_value(text).count() > 0
}

/// The rectangle of the label (a node of role Label) that reads `text`.
fn label_rect(h: &Harness<'_, Moonglow>, text: &str) -> egui::Rect {
    let is_label =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::Label;
    h.get_all_by_value(text).find(is_label).unwrap_or_else(|| panic!("the label {text}")).rect()
}

#[test]
fn a_list_s_section_and_columns_take_the_project_s_names_and_a_hidden_page_goes() {
    let Some((mut h, key, _)) =
        project_harness("nw_bandit001", "classes_named", ResType::UTC, CLASS_FIELDS, 1200.0)
    else {
        return;
    };
    settle(&mut h);
    // The page is off the list, and the note under the first page says so.
    assert!(page_row(&h, "Special Abilities").is_none(), "the hidden page listed");
    let note = "1 page hidden by the project: Special Abilities";
    assert!(h.query_all_by_value(note).next().is_some(), "the note");
    page(&mut h, "Classes");
    assert!(shown(&h, "Paths"), "the section's title");
    assert!(shown(&h, "Path 1"), "the class column's name");
    assert!(shown(&h, "Steps"), "the level column's heading");
    assert!(!shown(&h, "Class 1"), "Moonglow's name for the column");
    let rect = label_rect(&h, "Paths");
    assert_eq!(tip_at(&mut h, rect).as_deref(), Some("The paths the creature walks."));
    let rect = label_rect(&h, "Steps");
    assert_eq!(tip_at(&mut h, rect).as_deref(), Some("How far along the path."));
    // A change to the level is named by the column's name.
    let before = field(&mut h, &key);
    let level = |s: &mg_gff::Struct| s.list("ClassList").unwrap()[0].integer("ClassLevel");
    h.get_by_label("Path 1 steps: One More").click();
    settle(&mut h);
    assert_eq!(level(&field(&mut h, &key)), level(&before).map(|l| l + 1));
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Steps"));
}

/// Two creatures edited together show the list's names as one does.
#[test]
fn objects_edited_together_show_the_list_s_names() {
    let Some((mut h, keys, _)) = project_harness_with(
        "nw_bandit001",
        &["classes_a", "classes_b"],
        ResType::UTC,
        CLASS_FIELDS,
        1200.0,
        |_| {},
    ) else {
        return;
    };
    settle(&mut h);
    assert_eq!(keys.len(), 2);
    assert!(page_row(&h, "Special Abilities").is_none(), "the hidden page listed");
    page(&mut h, "Classes");
    for name in ["Paths", "Path 1", "Steps"] {
        assert!(shown(&h, name), "{name} shown");
    }
    assert!(!shown(&h, "Class 1"), "Moonglow's name for the column");
}

/// A placeable's fields in a struct and its rows of several fields as a
/// team names them: the cursor (in MiscVisuals) renamed with a tip, the
/// texture replacements' section renamed, Scale explained, and Tint
/// hidden (said in the page's note).
const VISUAL_FIELDS: &str = "[fields.placeable]\n\
    \"MiscVisuals/MouseCursor\" = { label = \"Pointer\", tooltip = \"The cursor over it.\" }\n\
    TextureReplace = { label = \"Swapped textures\" }\n\
    \"row:Scale\" = { tooltip = \"Its size as the game draws it.\" }\n\
    \"row:Tint\" = { hidden = true }\n";

/// The Scale row renamed by the project: its name on the row and in Undo,
/// with an axis set alone too. Hidden: none of it drawn, the note says so,
/// and the file's scales are kept.
#[test]
fn the_scale_row_takes_the_project_s_name_and_is_hidden_by_it() {
    let uneven = |root: &mut mg_gff::Struct| {
        let v = mg_area::VisualTransform {
            scale: glam::Vec3::new(1.0, 2.0, 3.0),
            ..Default::default()
        };
        root.set("VisTransformList", mg_area::edit::visual_transform_list(v));
    };
    let named = "[fields.placeable]\n\"row:Scale\" = { label = \"Size\" }\n";
    let Some((mut h, keys, _)) =
        project_harness_with("plc_chest1", &["scale_named"], ResType::UTP, named, 900.0, uneven)
    else {
        return;
    };
    settle(&mut h);
    assert!(shown(&h, "Size") && !shown(&h, "Scale"), "the project's name");
    h.get_by_label("ScaleY: One More").click();
    settle(&mut h);
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Size Y"));
    h.get_by_label("Lock Scale").click();
    settle(&mut h);
    h.get_by_label("ScaleY: One More").click();
    settle(&mut h);
    assert_eq!(h.state().ws.as_ref().unwrap().can_undo(), Some("Size"));
    let [x, y, z] = mg_area::edit::scale_axes_of(&field(&mut h, &keys[0])).to_array();
    assert!(x == y && y == z, "{x} {y} {z}");

    let hidden = "[fields.placeable]\n\"row:Scale\" = { hidden = true }\n";
    let Some((mut h, keys, _)) =
        project_harness_with("plc_chest1", &["scale_hidden"], ResType::UTP, hidden, 900.0, uneven)
    else {
        return;
    };
    settle(&mut h);
    for gone in ["ScaleX", "ScaleY", "ScaleZ", "Lock Scale"] {
        assert!(!shown(&h, gone), "{gone} not shown");
    }
    assert!(h.query_by_label_contains("The game draws ScaleX").is_none(), "no note of it");
    let note = "1 field hidden by the project: Scale";
    assert!(h.query_all_by_value(note).next().is_some(), "the note");
    let kept = mg_area::edit::scale_axes_of(&field(&mut h, &keys[0]));
    assert_eq!(kept.to_array(), [1.0, 2.0, 3.0]);
}

/// The placeable given a tint's local (the Tint section shows for it,
/// where the project does not hide it) and a cursor (its MiscVisuals).
fn tinted(root: &mut mg_gff::Struct) {
    use mg_gff::{Struct, Value};
    let mut var = Struct::new(0);
    var.set("Name", Value::String(b"tdod_tint".to_vec()));
    var.set("Type", Value::Dword(3));
    var.set("Value", Value::String(b"#808080".to_vec()));
    root.set("VarTable", Value::List(vec![var]));
    let mut misc = Struct::new(8);
    misc.set("MouseCursor", Value::Int(25));
    root.set("MiscVisuals", Value::Struct(misc));
}

#[test]
fn a_struct_s_field_and_rows_of_several_fields_take_the_project_s_names() {
    let Some((mut h, keys, _)) = project_harness_with(
        "plc_chest1",
        &["visuals_named"],
        ResType::UTP,
        VISUAL_FIELDS,
        1200.0,
        tinted,
    ) else {
        return;
    };
    let key = keys[0];
    settle(&mut h);
    // Scale, on Basic: the project's tip on Moonglow's name.
    let rect = label_rect(&h, "Scale");
    assert_eq!(tip_at(&mut h, rect).as_deref(), Some("Its size as the game draws it."));
    page(&mut h, "Visuals");
    assert!(shown(&h, "Pointer"), "the cursor's name");
    assert!(!shown(&h, "Mouse cursor"), "Moonglow's name for the cursor");
    assert!(shown(&h, "Swapped textures"), "the section's title");
    assert!(!shown(&h, "Texture Replacements"), "Moonglow's title");
    let rect = label_rect(&h, "Pointer");
    assert_eq!(tip_at(&mut h, rect).as_deref(), Some("The cursor over it."));
    // Tint hidden: its rows not drawn, the note under the page.
    assert!(!shown(&h, "Whole object"), "the Tint section");
    let note = "1 section hidden by the project: Tint";
    assert!(h.query_all_by_value(note).next().is_some(), "the note");
    // The local the section sets is kept.
    let vars = field(&mut h, &key);
    assert_eq!(vars.list("VarTable").map(<[_]>::len), Some(1));
}

/// Edit GFF shows the project's name beside a field in a struct.
#[test]
fn the_gff_view_shows_the_project_s_name_beside_a_nested_field() {
    let Some((mut h, keys, _)) = project_harness_with(
        "plc_chest1",
        &["visuals_gff"],
        ResType::UTP,
        VISUAL_FIELDS,
        1000.0,
        tinted,
    ) else {
        return;
    };
    let key = keys[0];
    // (The GFF view's alone: the Properties window shows the name too.)
    close_tab(h.state_mut(), &Tab::Blueprint(key));
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Gff(key)));
    settle(&mut h);
    assert!(!shown(&h, "Pointer"), "folded");
    h.get_by_label("1 fields").scroll_to_me();
    settle(&mut h);
    h.get_by_label("1 fields").click();
    settle(&mut h);
    assert!(shown(&h, "MouseCursor"), "the field");
    assert!(shown(&h, "Pointer"), "the project's name beside it");
}

/// The gallery and the lists use the same project fields, phenotype
/// fallback and single change for a group of blueprints.
#[test]
fn creature_part_pictures_follow_the_project_and_edit_the_group() {
    use mg_gff::Value;
    let fields = "[fields.creature]\n\
        Appearance_Head = { hidden = true }\n\
        BodyPart_Torso = { label = \"Chest Model\" }\n";
    let Some((mut h, keys, _)) = project_harness_with(
        "nw_bandit001",
        &["body_group_a", "body_group_b"],
        ResType::UTC,
        fields,
        1200.0,
        |c| {
            c.set("Appearance_Type", Value::Word(6));
            c.set("Phenotype", Value::Int(1));
            c.set("BodyPart_Torso", Value::Byte(1));
            c.set("Appearance_Head", Value::Byte(5));
        },
    ) else {
        return;
    };
    settle(&mut h);
    page(&mut h, "Appearance");
    let button = |name: &'static str| {
        egui_kittest::kittest::by().role(egui::accesskit::Role::Button).label(name)
    };
    assert!(h.query(button("Head")).is_none());
    assert!(h.query(button("Torso")).is_none());
    h.get(button("Chest Model")).click();
    settle(&mut h);
    // Same narrow value on both, but the second has an EE override.
    let set = mg_edit::Edit::SetField {
        key: keys[1],
        path: mg_edit::GffPath::root(),
        label: "xBodyPart_Torso".into(),
        value: Some(Value::Word(520)),
    };
    h.state_mut()
        .actions
        .push(mg_ui::Action::Apply(mg_edit::Command::new("Second chest", vec![set])));
    settle(&mut h);
    h.get_by_label_contains("Chest Model differs");
    h.get(button("Chest Model 1")).click();
    settle(&mut h);
    let other = |h: &mut Harness<'_, Moonglow>| {
        mg_rules::items::part_number(&field(h, &keys[1]), "BodyPart_Torso")
    };
    assert_eq!(other(&mut h), Some(1));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(other(&mut h), Some(520));
    // Picking the highlighted row in the list also sets the group.
    label_node(&h, "Chest Model").scroll_to_me();
    settle(&mut h);
    let y = label_node(&h, "Chest Model").rect().center().y;
    h.get_all_by_role(egui::accesskit::Role::ComboBox)
        .find(|n| (n.rect().center().y - y).abs() < 6.0)
        .expect("the renamed torso list")
        .click();
    settle(&mut h);
    h.get_by_label("1").click();
    settle(&mut h);
    assert_eq!(other(&mut h), Some(1));
    h.get(button("Chest Model 2")).scroll_to_me();
    settle(&mut h);
    h.get(button("Chest Model 2")).click();
    settle(&mut h);
    let check = |h: &mut Harness<'_, Moonglow>, n| {
        for key in &keys {
            let c = field(h, key);
            assert_eq!(c.integer("BodyPart_Torso"), Some(n));
            assert_eq!(c.integer("Appearance_Head"), Some(5));
            if n == 2 {
                assert_eq!(c.integer("xBodyPart_Torso"), Some(n));
            }
        }
    };
    check(&mut h, 2);
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    check(&mut h, 1);
    h.state_mut().actions.push(mg_ui::Action::Redo);
    settle(&mut h);
    check(&mut h, 2);
    h.get(button("Cancel")).click();
    settle(&mut h);
    check(&mut h, 1);
}
