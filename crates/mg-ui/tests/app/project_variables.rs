//! Properties › Project Variables (issue 63, part 3): the variables the
//! project describes with `form = true` as fields of their own, each
//! editor by its description, what shows where one is not set, set and
//! Clear each one step of Undo, objects edited together, and the page
//! left out where nothing goes on the object.

use crate::common::*;
use mg_edit::{Command, Edit, GffPath};
use mg_gff::{Struct, Value};

/// A placeable's variables as a project describes them, in an order that
/// is not the alphabet's (the fields follow the file).
const VARIABLES: &str = r#"
[breakable]
type = "bool"
on = ["placeable"]
form = true
label = "Breakable"
help = "Whether a blow breaks it"
default = 1

[material]
type = "string"
on = ["placeable"]
form = true
values = { wood = "Wooden", stone = "Stone", iron = "Iron" }
default = "wood"

[respawn_minutes]
type = "int"
on = ["placeable"]
form = true
min = 1
max = 60
default = 15

[return_point]
type = "string"
on = ["placeable"]
form = true
tag = "waypoint"

[open_dialog]
type = "string"
on = ["placeable"]
form = true
resref = "dlg"

[inscription]
type = "string"
on = ["placeable", "creature"]
form = true

[counter]
type = "int"
on = ["placeable"]

["rent_*"]
type = "string"
on = ["placeable"]
"#;

/// The fields' names, in the file's order.
const FIELDS: [&str; 6] =
    ["Breakable", "material", "respawn_minutes", "return_point", "open_dialog", "inscription"];

fn text(s: &str) -> Value {
    Value::String(s.as_bytes().to_vec())
}

fn var(name: &str, kind: u32, value: Value) -> Struct {
    let mut s = Struct::new(0);
    s.set("Name", text(name));
    s.set("Type", Value::Dword(kind));
    s.set("Value", value);
    s
}

/// A placeable blueprint of the test's own (no game needed), its tag
/// `tag`, its variables `vars`.
fn placeable(tag: &str, vars: Vec<Struct>) -> Gff {
    let mut g = Gff::new(*b"UTP ");
    g.root.set("Tag", text(tag));
    g.root.set("TemplateResRef", Value::resref(ResRef::from_str(tag).unwrap()));
    g.root.set("VarTable", Value::List(vars));
    g
}

/// The sample module with `variables` beside it (`sample.variables.toml`),
/// an area whose GIT has two waypoints and a placeable (tags of other
/// kinds), the placeable blueprints `blueprints`, and `tab` open.
fn vars_app(
    name: &str,
    variables: Option<&str>,
    blueprints: &[(&str, Gff)],
    tab: impl FnOnce(&[ResKey]) -> Tab,
) -> (Harness<'static, Moonglow>, Vec<ResKey>) {
    let dir = mg_testkit::scratch_dir(&crate::dialog_pattern::scratch(&format!("ui-pv-{name}")));
    let path = sample_module(&dir);
    if let Some(v) = variables {
        std::fs::write(dir.join("sample.variables.toml"), v).unwrap();
    }
    let mut app = app_with(Vec::new());
    put_in(&mut app, Mode::Floating);
    app.open_module(&path);
    let said = &app.ws.as_ref().unwrap().module.project_file.warnings;
    assert!(said.is_empty(), "{said:?}");
    let tagged = |id: u32, tag: &str| {
        let mut s = Struct::new(id);
        s.set("Tag", text(tag));
        s
    };
    let mut git = Gff::new(*b"GIT ");
    git.root.set("WaypointList", Value::List(vec![tagged(5, "WP_HOME"), tagged(5, "WP_GATE")]));
    git.root.set("Placeable List", Value::List(vec![tagged(9, "CHEST")]));
    let mut edits = vec![Edit::SetResource {
        key: ResKey::parse("start", ResType::GIT).unwrap(),
        data: Some(git.to_bytes().unwrap()),
    }];
    let mut keys = Vec::new();
    for (name, g) in blueprints {
        let key = ResKey::parse(name, ResType::UTP).unwrap();
        edits.push(Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) });
        keys.push(key);
    }
    app.ws.as_mut().unwrap().apply(Command::new("setup", edits)).unwrap();
    let tab = tab(&keys);
    for k in &keys {
        app.blueprint_pages.insert((*k, GffPath::root()), "Project Variables");
    }
    app.actions.push(mg_ui::Action::OpenTab(tab));
    close_tab(&mut app, &Tab::ModuleProperties);
    app.palette_dock = false;
    (harness(app, 1000.0, 900.0), keys)
}

/// One placeable blueprint, with `vars`, its Properties open at the page.
fn one(name: &str, vars: Vec<Struct>) -> (Harness<'static, Moonglow>, ResKey) {
    let (h, keys) =
        vars_app(name, Some(VARIABLES), &[("mg_crate", placeable("mg_crate", vars))], |k| {
            Tab::Blueprint(k[0])
        });
    (h, keys[0])
}

/// The variable `name` of the blueprint `key`: its type's code and value.
fn held(h: &mut Harness<'_, Moonglow>, key: &ResKey, name: &str) -> Option<(u32, Value)> {
    let root = field(h, key);
    let list = root.list("VarTable").unwrap_or(&[]);
    let s = list.iter().find(|s| s.string("Name") == Some(name.as_bytes()))?;
    Some((s.dword("Type")?, s.get("Value")?.clone()))
}

/// The window's pages, as its list shows them from the top.
fn rail(h: &Harness<'_, Moonglow>) -> Vec<String> {
    let list = h.get_by_label(mg_uikit::pages::PAGES);
    let names = [
        "Basic",
        "Inventory",
        "Lock",
        "Trap",
        "Scripts",
        "Advanced",
        "Variables",
        "Project Variables",
        "Visuals",
        "Description",
        "Comments",
    ];
    let mut shown: Vec<(f32, String)> = names
        .iter()
        .filter_map(|n| list.query_by_label(n).map(|node| (node.rect().top(), n.to_string())))
        .collect();
    shown.sort_by(|a, b| a.0.total_cmp(&b.0));
    shown.into_iter().map(|(_, n)| n).collect()
}

/// Whether a node shows `text` (a label's words, a field's or a list's).
fn shows(h: &Harness<'_, Moonglow>, text: &str) -> bool {
    h.query_all_by_label(text).count() + h.query_all_by_value(text).count() > 0
}

/// The fields that say Not set (each said once: its label, not its text run).
fn not_set(h: &Harness<'_, Moonglow>) -> usize {
    let label =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::Label;
    h.query_all_by_value("Not set").filter(label).count()
}

/// The field named `name` (not its name's label).
fn input<'t>(h: &'t Harness<'_, Moonglow>, name: &'t str) -> egui_kittest::Node<'t> {
    let label =
        |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::Label;
    h.get_all_by_label(name).find(|n| !label(n)).unwrap_or_else(|| panic!("the field {name}"))
}

fn undo_name(h: &Harness<'_, Moonglow>) -> Option<String> {
    h.state().ws.as_ref().unwrap().can_undo().map(str::to_string)
}

/// The page lists the described fields in the file's order, after the
/// Variables page on the rail; a variable with no `form`, and a pattern,
/// are not on it. None is set: each shows what the scripts take in gray,
/// and says Not set.
#[test]
fn the_page_shows_the_described_fields_in_the_file_s_order() {
    let (mut h, _) = one("order", Vec::new());
    settle(&mut h);
    // (On the window's list of pages, after Variables.)
    let rail = rail(&h);
    let at = |p: &str| rail.iter().position(|r| r == p);
    assert!(at("Variables").is_some(), "{rail:?}");
    assert_eq!(at("Project Variables"), at("Variables").map(|v| v + 1), "{rail:?}");
    let top = |name: &str| {
        let is_label =
            |n: &egui_kittest::Node<'_>| n.accesskit_node().role() == egui::accesskit::Role::Label;
        h.query_all_by_value(name).find(is_label).map(|n| n.rect().top())
    };
    let tops: Vec<f32> = FIELDS.iter().map(|f| top(f).unwrap_or_else(|| panic!("{f}"))).collect();
    assert!(tops.windows(2).all(|w| w[0] < w[1]), "in the file's order: {tops:?}");
    for gone in ["counter", "rent_*", "breakable"] {
        assert!(top(gone).is_none(), "{gone} not a field");
    }
    assert_eq!(not_set(&h), FIELDS.len());
    // The default, in gray: the material's own words, the number.
    assert!(shows(&h, "wood — Wooden"), "the default material");
    assert!(shows(&h, "15"), "the default minutes");
    // The help is the name's tip.
    let rect = h
        .get_all_by_value("Breakable")
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Label)
        .unwrap()
        .rect();
    let tip = tip_at(&mut h, rect).unwrap_or_default();
    assert!(tip.contains("Whether a blow breaks it"), "{tip}");
}

/// The check box: not set, it shows the default (checked); a click sets
/// the variable, an Int, one step of Undo named after the field; Clear
/// removes it, one step too; Undo takes each back.
#[test]
fn a_bool_is_set_and_cleared_one_step_each() {
    let (mut h, key) = one("bool", Vec::new());
    settle(&mut h);
    let check = h
        .get_all_by_label("Breakable")
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::CheckBox)
        .expect("the check box");
    assert_eq!(check.accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
    check.click();
    settle(&mut h);
    assert_eq!(held(&mut h, &key, "breakable"), Some((1, Value::Int(0))));
    assert_eq!(undo_name(&h).as_deref(), Some("Breakable"));
    assert_eq!(not_set(&h), FIELDS.len() - 1);
    input(&h, "Breakable").click();
    settle(&mut h);
    assert_eq!(held(&mut h, &key, "breakable"), Some((1, Value::Int(1))));
    h.get_by_label("Clear").click();
    settle(&mut h);
    assert_eq!(held(&mut h, &key, "breakable"), None);
    assert_eq!(undo_name(&h).as_deref(), Some("Clear Breakable"));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(held(&mut h, &key, "breakable"), Some((1, Value::Int(1))));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    assert_eq!(held(&mut h, &key, "breakable"), Some((1, Value::Int(0))));
    // The other variables are kept as they were.
    assert_eq!(field(&mut h, &key).list("VarTable").map(<[_]>::len), Some(1));
}

/// The list of values: chosen, the variable takes the value (a String),
/// named after the field in Undo.
#[test]
fn a_value_is_chosen_from_its_list() {
    let (mut h, key) = one("values", vec![var("counter", 1, Value::Int(4))]);
    settle(&mut h);
    input(&h, "material").click();
    settle(&mut h);
    h.get_by_label("iron — Iron").click();
    settle(&mut h);
    assert_eq!(held(&mut h, &key, "material"), Some((3, text("iron"))));
    assert_eq!(undo_name(&h).as_deref(), Some("material"));
    // (The variable that has no field is kept.)
    assert_eq!(held(&mut h, &key, "counter"), Some((1, Value::Int(4))));
    assert!(shows(&h, "iron — Iron"));
}

/// The number: typed, within its range (`1 to 60` beside it), set as an
/// Int; one past the range is held to it.
#[test]
fn a_number_is_set_within_its_range() {
    let (mut h, key) = one("number", Vec::new());
    settle(&mut h);
    assert!(shows(&h, "1 to 60"), "the range beside it");
    let number = h.get_by_label("respawn_minutes");
    number.click();
    settle(&mut h);
    h.get_by_label("respawn_minutes").type_text("99");
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert_eq!(held(&mut h, &key, "respawn_minutes"), Some((1, Value::Int(60))));
    assert_eq!(undo_name(&h).as_deref(), Some("respawn_minutes"));
}

/// The tag picker lists the module's waypoints' tags alone (no other
/// kind's), and sets the one chosen; a tag typed is set as it is let go.
#[test]
fn a_tag_is_picked_from_the_module_s_objects_of_its_kind() {
    let (mut h, key) = one("tag", Vec::new());
    settle(&mut h);
    h.get_by_label("The tags of the module's waypoints").click();
    settle(&mut h);
    assert!(h.query_by_label("WP_GATE").is_some() && h.query_by_label("WP_HOME").is_some());
    assert!(h.query_by_label("CHEST").is_none(), "a placeable's tag is not a waypoint's");
    h.get_by_label("WP_HOME").click();
    settle(&mut h);
    assert_eq!(held(&mut h, &key, "return_point"), Some((3, text("WP_HOME"))));
    assert_eq!(undo_name(&h).as_deref(), Some("return_point"));
    // Typed.
    let field = h.get_by_label("return_point");
    field.click();
    settle(&mut h);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_by_label("return_point").type_text("WP_GATE");
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert_eq!(held(&mut h, &key, "return_point"), Some((3, text("WP_GATE"))));
}

/// The resource field: a name typed is set (the … button opens the
/// picker of its type), and text is set as it is let go.
#[test]
fn a_resource_and_text_are_typed() {
    let (mut h, key) = one("resref", Vec::new());
    settle(&mut h);
    h.get_by_label("open_dialog").click();
    settle(&mut h);
    h.get_by_label("open_dialog").type_text("innkeeper");
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert_eq!(held(&mut h, &key, "open_dialog"), Some((3, text("innkeeper"))));
    assert_eq!(undo_name(&h).as_deref(), Some("open_dialog"));
    h.get_by_label("inscription").click();
    settle(&mut h);
    h.get_by_label("inscription").type_text("Here lies Bob");
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert_eq!(held(&mut h, &key, "inscription"), Some((3, text("Here lies Bob"))));
}

/// One of the name set as another type is said, shown as not set, and set
/// as the described type in its place (the scripts read that type).
#[test]
fn a_variable_of_another_type_is_said_and_replaced() {
    let (mut h, key) = one("other-type", vec![var("breakable", 3, text("yes"))]);
    settle(&mut h);
    let note = "It is set as a String here: the scripts read nothing. Setting it makes it a bool.";
    assert!(shows(&h, note), "the note");
    input(&h, "Breakable").click();
    settle(&mut h);
    assert_eq!(held(&mut h, &key, "breakable"), Some((1, Value::Int(0))));
    let list = field(&mut h, &key);
    assert_eq!(list.list("VarTable").map(<[_]>::len), Some(1), "in its place");
}

/// Two blueprints edited together: a field where they differ has "≠" and
/// shows the first one's; one set goes to each, each keeping its other
/// variables, one step of Undo.
#[test]
fn objects_edited_together_show_mixed_values_and_take_one_set() {
    let a = placeable("mg_box_a", vec![var("material", 3, text("stone"))]);
    let b = placeable("mg_box_b", vec![var("counter", 1, Value::Int(2))]);
    let (mut h, keys) =
        vars_app("together", Some(VARIABLES), &[("mg_box_a", a), ("mg_box_b", b)], |k| {
            Tab::Blueprints(k.to_vec())
        });
    settle(&mut h);
    assert_eq!(h.query_all_by_value("mixed").count(), 1, "the material alone");
    assert!(shows(&h, "stone — Stone"), "the first one's");
    input(&h, "Breakable").click();
    settle(&mut h);
    for k in &keys {
        assert_eq!(held(&mut h, k, "breakable"), Some((1, Value::Int(0))), "{k}");
    }
    assert_eq!(held(&mut h, &keys[0], "material"), Some((3, text("stone"))));
    assert_eq!(held(&mut h, &keys[1], "counter"), Some((1, Value::Int(2))));
    assert_eq!(undo_name(&h).as_deref(), Some("Breakable"));
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);
    for k in &keys {
        assert_eq!(held(&mut h, k, "breakable"), None, "{k}");
    }
}

/// No variable goes on the object: no page (a description of another
/// kind's, no `form`, or no file at all). The Variables page is there.
#[test]
fn the_page_is_absent_where_no_field_goes_on_the_object() {
    let others = "[guard_post]\ntype = \"string\"\non = [\"creature\"]\nform = true\n\
                  [counter]\ntype = \"int\"\n";
    for (name, variables) in [("other-kind", Some(others)), ("no-file", None)] {
        let (mut h, _) =
            vars_app(name, variables, &[("mg_crate", placeable("mg_crate", Vec::new()))], |k| {
                Tab::Blueprint(k[0])
            });
        settle(&mut h);
        let rail = rail(&h);
        assert!(rail.iter().any(|r| r == "Variables"), "{name}: {rail:?}");
        assert!(!rail.iter().any(|r| r == "Project Variables"), "{name}: {rail:?}");
    }
}

/// The two pages on one scroll: a value typed on the Variables page, then
/// a field set here, in the frame that page sets it: both are kept (each
/// sets the whole list).
#[test]
fn a_value_typed_on_the_variables_page_is_kept_by_a_field_set_here() {
    let (mut h, key) = one("both-pages", vec![var("counter", 1, Value::Int(4))]);
    h.state_mut().blueprint_pages.insert((key, GffPath::root()), "Variables");
    settle(&mut h);
    assert!(shows(&h, "Breakable"), "both pages in sight");
    let value = h
        .get_all_by_value("4")
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::TextInput)
        .expect("the counter's value");
    value.click();
    settle(&mut h);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.get_all_by_value("4")
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::TextInput)
        .unwrap()
        .type_text("9");
    h.run();
    input(&h, "Breakable").click();
    settle(&mut h);
    assert_eq!(held(&mut h, &key, "counter"), Some((1, Value::Int(9))));
    assert_eq!(held(&mut h, &key, "breakable"), Some((1, Value::Int(0))));
}

/// Module Properties and Area Properties have the page where a variable
/// goes on the module or an area; an area's is set in its GIT, where the
/// game reads it.
#[test]
fn the_module_and_an_area_have_the_page() {
    let variables = "[motd]\ntype = \"string\"\non = [\"module\"]\nform = true\n\
                     [lit]\ntype = \"bool\"\non = [\"area\"]\nform = true\nlabel = \"Lit\"\n";
    let (mut h, _) = vars_app("module-area", Some(variables), &[], |_| Tab::ModuleProperties);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::ModuleProperties));
    settle(&mut h);
    let list = h.get_by_label(mg_uikit::pages::PAGES);
    list.query_by_label("Project Variables").expect("the module's page").click();
    settle(&mut h);
    input(&h, "motd").click();
    settle(&mut h);
    input(&h, "motd").type_text("Welcome");
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    let ifo = ResKey::parse("module", ResType::IFO).unwrap();
    assert_eq!(held(&mut h, &ifo, "motd"), Some((3, text("Welcome"))));
    assert_eq!(undo_name(&h).as_deref(), Some("motd"));
    let start = ResRef::from_str("start").unwrap();
    close_tab(h.state_mut(), &Tab::ModuleProperties);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::AreaProperties(start)));
    settle(&mut h);
    let list = h.get_by_label("Area Properties pages");
    list.query_by_label("Project Variables").expect("the area's page").click();
    settle(&mut h);
    input(&h, "Lit").click();
    settle(&mut h);
    let git = ResKey::new(start, ResType::GIT);
    assert_eq!(held(&mut h, &git, "lit"), Some((1, Value::Int(1))));
    let are = ResKey::new(start, ResType::ARE);
    assert_eq!(held(&mut h, &are, "lit"), None, "not in the ARE");
}

/// Past MIXED_LIMIT (66 objects edited together): mixed markers are omitted,
/// as on every other page, and setting a field still updates every object.
#[test]
fn many_objects_edited_together_omit_mixed_marks_and_all_take_a_set() {
    let owned: Vec<(String, Gff)> = (0..66)
        .map(|i| {
            let name = format!("mg_many_{i:02}");
            let vars = if i == 0 { vec![var("material", 3, text("stone"))] } else { Vec::new() };
            let g = placeable(&name, vars);
            (name, g)
        })
        .collect();
    let refs: Vec<(&str, Gff)> = owned.iter().map(|(n, g)| (n.as_str(), g.clone())).collect();
    let (mut h, keys) = vars_app("many", Some(VARIABLES), &refs, |k| Tab::Blueprints(k.to_vec()));
    settle(&mut h);
    assert_eq!(h.query_all_by_value("mixed").count(), 0, "mixed markers omitted past 65");
    input(&h, "Breakable").click();
    settle(&mut h);
    for k in &keys {
        assert_eq!(held(&mut h, k, "breakable"), Some((1, Value::Int(0))), "{k}");
    }
    assert_eq!(undo_name(&h).as_deref(), Some("Breakable"));
}
