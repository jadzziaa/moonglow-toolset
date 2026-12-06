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
    let data = game.resman.get_named(name, t).unwrap().into_owned();
    let key = ResKey::parse(copy, t).unwrap();
    app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "copy",
        vec![mg_edit::Edit::SetResource { key, data: Some(data) }],
    )));
    app.actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
    close_tab(&mut app, &Tab::ModuleProperties);
    app.palette_dock = false;
    Some((harness(app, 1000.0, height), key, path))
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
        "Description",
        "Comments",
    ];
    let placeable = ["Basic", "Lock", "Trap", "Scripts", "Advanced", "Description", "Comments"];
    let creature =
        ["Basic", "Statistics", "Appearance", "Classes", "Scripts", "Advanced", "Comments"];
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
