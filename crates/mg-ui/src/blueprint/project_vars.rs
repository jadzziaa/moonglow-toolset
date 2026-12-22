//! Properties › Project Variables (issue 63, part 3): the variables the
//! project describes with `form = true` (`variables.toml`), each a field
//! of its own as the description says: a check box for a bool, a list for
//! its values, a number in its range, a tag of the module's objects of a
//! kind, a resource of a type, or text. A variable not set shows what the
//! scripts take (its `default`) in gray; setting it adds it, with its
//! described type, and Clear removes it. Each is one step of Undo, named
//! after the field. The Variables page lists every variable as before.

use std::collections::HashMap;
use std::sync::Arc;

use egui::Ui;
use mg_core::{ResRef, ResType};
use mg_edit::{Command, Edit, GffPath};
use mg_gff::{Struct, Value};
use mg_module::var_desc::{Choices, Described, ModuleLookup, Owner, Variables};
use mg_module::vars::VarType;
use mg_resman::ResKey;

use super::Form;
use crate::project_fields::FieldShown;
use crate::text::decode;
use crate::widgets::{FieldTarget, Offered};
use crate::{Action, Moonglow};

/// The page's name, on the rail after Variables.
pub(crate) const PAGE: &str = "Project Variables";

/// What a field shows where its variable is not set.
pub(crate) const NOT_SET: &str = "Not set";

/// The Clear button's tip.
pub(crate) const CLEAR_TIP: &str = "Remove the variable from the object";

/// The described variables that are fields on `owner`'s page, in the
/// file's order.
fn fields_for(variables: &Variables, owner: Owner) -> impl Iterator<Item = &Described> {
    variables.described.iter().filter(move |d| d.form && d.belongs_on(owner))
}

/// Whether the open module's project gives `owner` the page: a variable
/// with `form = true` goes on it (a description with no `on` goes on
/// everything, as the Variables window offers it everywhere).
pub(crate) fn applies(app: &Moonglow, owner: Owner) -> bool {
    let Some(ws) = app.ws.as_ref() else { return false };
    fields_for(&ws.module.project_file.variables, owner).next().is_some()
}

/// `pages` with the Project Variables page after Variables, where the
/// project gives `owner` one.
pub(crate) fn with_page(
    app: &Moonglow,
    mut pages: Vec<&'static str>,
    owner: Option<Owner>,
) -> Vec<&'static str> {
    if owner.is_some_and(|o| applies(app, o))
        && let Some(at) = pages.iter().position(|p| *p == "Variables")
    {
        pages.insert(at + 1, PAGE);
    }
    pages
}

/// What the variables of a blueprint type (or an object placed from one)
/// are on.
pub(crate) fn owner_of(restype: ResType) -> Option<Owner> {
    mg_rules::ObjectKind::from_restype(restype).map(Owner::of_kind)
}

/// A variable as a VarTable has it: its type's code and its value as text.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Held {
    pub kind: u32,
    pub value: String,
}

/// The variable named `name` in a VarTable (the first of that name, of
/// any type).
pub(crate) fn held(list: &[Struct], name: &str) -> Option<Held> {
    let s = list.iter().find(|s| s.string("Name").is_some_and(|n| n == name.as_bytes()))?;
    let value = match s.get("Value") {
        Some(Value::Int(v)) => v.to_string(),
        Some(Value::Float(v)) => v.to_string(),
        Some(Value::String(b)) => decode(b),
        Some(Value::Dword(v)) => v.to_string(),
        _ => String::new(),
    };
    Some(Held { kind: s.dword("Type").unwrap_or(1), value })
}

/// A VarTable with the variable `name` set to `value` (a value of its
/// type), in place of any of that name whatever its type, its entry's
/// other fields kept; added at the end where it has none. `None` removes
/// every one of that name.
pub(crate) fn with_variable(list: &[Struct], name: &str, value: Option<Value>) -> Vec<Struct> {
    let named = |s: &Struct| s.string("Name").is_some_and(|n| n == name.as_bytes());
    let Some(value) = value else {
        return list.iter().filter(|s| !named(s)).cloned().collect();
    };
    let kind = match &value {
        Value::Float(_) => VarType::Float,
        Value::String(_) => VarType::String,
        _ => VarType::Int,
    };
    let set = |s: &mut Struct| {
        s.set("Name", Value::String(name.as_bytes().to_vec()));
        s.set("Type", Value::Dword(kind.code()));
        s.set("Value", value.clone());
    };
    let mut out: Vec<Struct> = Vec::with_capacity(list.len() + 1);
    let mut done = false;
    for s in list {
        if !named(s) {
            out.push(s.clone());
        } else if !done {
            let mut s = s.clone();
            set(&mut s);
            out.push(s);
            done = true;
        }
    }
    if !done {
        let mut s = Struct::new(0);
        set(&mut s);
        out.push(s);
    }
    out
}

/// One described variable's values as the fields list them: kept shared
/// across frames and handed to `RowChoice` via `ChoiceRows::Shared`.
struct VarList {
    choices: Choices,
    rows: Arc<Vec<mg_rules::Choice>>,
    at: HashMap<String, usize>,
}

/// The described variables' values, read once for the module, its load
/// order and its descriptions (a table's rows, a script's constants), as
/// the fields list them.
#[derive(Default)]
struct Lists {
    of: Option<(u64, u64, u64)>,
    by_name: HashMap<String, Arc<VarList>>,
}

/// The fields' values as kept in egui's memory ([`Lists`]).
type KeptLists = Arc<std::sync::Mutex<Lists>>;

/// The values of `d` ([`Lists`]).
fn lists_of(app: &Moonglow, ui: &Ui, d: &Described) -> Option<Arc<VarList>> {
    let ws = app.ws.as_ref()?;
    let id = egui::Id::unique("project-variables-lists");
    let kept: KeptLists = ui.data_mut(|m| m.get_temp_mut_or_default::<KeptLists>(id).clone());
    let mut lists = kept.lock().ok()?;
    let now = (ws.identity(), app.load_order, ws.module.project_reads());
    if lists.of != Some(now) {
        lists.of = Some(now);
        lists.by_name.clear();
    }
    if let Some(found) = lists.by_name.get(&d.name) {
        return Some(Arc::clone(found));
    }
    let rm = app.game.as_deref().map(|g| &g.resman);
    let c = d.choices(&ModuleLookup::new(&ws.module, rm));
    let offered = Offered::of(&c);
    let found = Arc::new(VarList { choices: c, rows: Arc::new(offered.rows), at: offered.at });
    lists.by_name.insert(d.name.clone(), Arc::clone(&found));
    Some(found)
}

/// The VarTable of `(key, path)` left by commands queued so far this frame
/// (the Variables page's, set as its field is let go, is not lost to a
/// field set here in the same frame), if any.
fn pending_var_list<'a>(
    actions: &'a [Action],
    key: ResKey,
    path: &GffPath,
    label: &str,
) -> Option<&'a [Struct]> {
    actions.iter().rev().find_map(|a| match a {
        Action::Apply(cmd) | Action::ApplyTyped(cmd) => {
            cmd.edits.iter().rev().find_map(|e| match e {
                Edit::SetField { key: k, path: p, label: l, value }
                    if *k == key && p == path && l == label =>
                {
                    Some(match value {
                        Some(Value::List(list)) => list.as_slice(),
                        _ => &[][..],
                    })
                }
                _ => None,
            })
        }
        _ => None,
    })
}

/// The tags of the module's objects of `kind` (its areas' own, for an
/// area), as they are now.
fn tags_of(app: &mut Moonglow, kind: Owner) -> Vec<String> {
    let Some(ws) = app.ws.as_ref() else { return Vec::new() };
    let view = crate::tag_clash::view(&mut app.tag_cache, ws);
    (view.tags_where(|t| kind.is_of(t)).into_iter())
        .map(|t| String::from_utf8_lossy(t).into_owned())
        .collect()
}

/// How a described variable is edited.
enum Editor {
    Check,
    Choice(Arc<VarList>),
    Number { int: bool },
    Text,
    Tag(Owner),
    Resource(ResType),
}

impl Form<'_> {
    /// The Project Variables page of `owner`'s VarTable at `target` (the
    /// object's own: for an area, its GIT's root, where the game reads
    /// it), each field set on every object edited together, each keeping
    /// its other variables.
    pub(crate) fn project_variables(&mut self, ui: &mut Ui, target: FieldTarget, owner: Owner) {
        let Some(ws) = self.app.ws.as_ref() else { return };
        let fields: Vec<Described> =
            fields_for(&ws.module.project_file.variables, owner).cloned().collect();
        let file = ws.module.project_file.variables.file().to_string();
        let locked =
            crate::claims::area_of(&self.key).and_then(|a| crate::claims::read_only(self.app, a));
        if let Some(why) = &locked {
            ui.colored_label(ui.visuals().warn_fg_color, format!("{why}: read-only here"));
        }
        ui.add_enabled_ui(locked.is_none(), |ui| {
            super::form_grid(ui, ("project-variables", self.key, &self.path))
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    for d in &fields {
                        self.var_field(ui, d, &target, &file);
                    }
                });
        });
    }

    /// The VarTable of `(key, path)` as pending commands this frame leave
    /// it, else borrowed in place from the workspace document.
    fn var_list_at(&mut self, key: ResKey, path: &GffPath, label: &str) -> &[Struct] {
        let Moonglow { actions, ws, .. } = &mut *self.app;
        if let Some(pending) = pending_var_list(actions, key, path, label) {
            return pending;
        }
        ws.as_mut()
            .and_then(|ws| ws.doc(&key).ok())
            .and_then(|doc| path.get(&doc.root))
            .and_then(|s| s.list(label))
            .unwrap_or(&[])
    }

    /// The variable named `name` in `(key, path)`'s VarTable (`label`).
    fn held_at(&mut self, key: ResKey, path: &GffPath, label: &str, name: &str) -> Option<Held> {
        held(self.var_list_at(key, path, label), name)
    }

    /// One variable's row: its name (the description's label, else its
    /// own) with its help, its field, and Clear (or Not set).
    fn var_field(&mut self, ui: &mut Ui, d: &Described, target: &FieldTarget, file: &str) {
        let Some(want) = d.var_type else { return };
        let mine = self.held_at(target.key, &target.path, &target.label, &d.name);
        // (Of another type: the scripts read the described type's empty
        // value. Shown as not set, and set as the described type.)
        let typed = mine.as_ref().filter(|h| h.kind == want.code());
        let other = mine.as_ref().filter(|h| h.kind != want.code());
        let differs = !target.also.is_empty()
            && target.also.len() <= super::MIXED_LIMIT
            && target.also.iter().any(|(key, path)| {
                self.held_at(*key, path, &target.label, &d.name)
                    .filter(|h| h.kind == want.code())
                    .as_ref()
                    != typed
            });
        let tip = crate::widgets::description_tip(d);
        let shown = FieldShown {
            name: d.field_name().to_string(),
            tip: Some(format!("{tip}\n({file}:{})", d.line)),
            renamed: d.label.is_some(),
        };
        shown.label(ui);
        self.mark_if(ui, &format!("var:{}", d.name), differs);
        let editor = if d.boolean {
            Editor::Check
        } else if d.has_list()
            && let Some(list) = lists_of(self.app, ui, d).filter(|l| !l.rows.is_empty())
        {
            Editor::Choice(list)
        } else if let Some(kind) = d.tag {
            Editor::Tag(kind)
        } else if let Some(t) = d.resref {
            Editor::Resource(t)
        } else if want == VarType::String {
            Editor::Text
        } else {
            Editor::Number { int: want == VarType::Int }
        };
        let value = typed.map(|h| h.value.clone());
        let fallback = d.default.clone().unwrap_or_default();
        let id = self.id(&format!("var:{}", d.name));
        let mut set: Option<Option<String>> = None;
        // (Wrapping in a narrow form, the Properties panel's: Clear or Not
        // set under the field where they don't fit beside it.)
        ui.horizontal_wrapped(|ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            // (The room the field leaves for Clear, or Not set, beside it.)
            let trail = 64.0;
            let room = |ui: &Ui, most: f32| (ui.available_width() - trail).clamp(60.0, most);
            match editor {
                Editor::Check => {
                    let now = value.as_deref().unwrap_or(&fallback);
                    let mut on = whole(now) == Some(1);
                    let name = d.field_name().to_string();
                    let r = ui.checkbox(&mut on, "");
                    r.widget_info(|| {
                        egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, &name)
                    });
                    let r = if value.is_some() { r } else { r.on_hover_text(NOT_SET) };
                    if r.changed() {
                        set = Some(Some(if on { "1" } else { "0" }.into()));
                    }
                }
                Editor::Choice(list) => {
                    let at = value.as_deref().and_then(|v| list.at.get(v).copied());
                    let text = match (&value, at) {
                        (Some(_), Some(a)) => egui::RichText::new(&list.rows[a].text),
                        (Some(v), None) => {
                            egui::RichText::new(format!("{v} (not one of its values)"))
                                .color(ui.visuals().warn_fg_color)
                        }
                        (None, _) => {
                            let d =
                                list.at.get(fallback.as_str()).map(|a| list.rows[*a].text.clone());
                            egui::RichText::new(d.unwrap_or(fallback.clone())).weak()
                        }
                    };
                    let width = room(ui, 240.0);
                    let picked = crate::widgets::row_choice(id, &list.rows, at.map(|a| a as i64))
                        .shown(text)
                        .width(width)
                        .ordered()
                        .name(d.field_name())
                        .show(ui);
                    let picked = picked.and_then(|p| usize::try_from(p).ok());
                    if let Some(x) = picked.and_then(|p| list.choices.list.get(p)) {
                        set = Some(Some(x.value.clone()));
                    }
                }
                Editor::Number { int } => {
                    let now = value.as_deref().unwrap_or(&fallback);
                    // (Not set: the default in gray.)
                    if value.is_none() {
                        ui.visuals_mut().override_text_color = Some(ui.visuals().weak_text_color());
                    }
                    let changed = match int {
                        true => {
                            let lo = d.min.map_or(i32::MIN as i64, |m| m.ceil() as i64);
                            let hi = d.max.map_or(i32::MAX as i64, |m| m.floor() as i64);
                            let current = whole(now).unwrap_or(0);
                            crate::widgets::commit_number(ui, current, lo..=hi)
                                .map(|v| v.to_string())
                        }
                        false => {
                            let lo = d.min.unwrap_or(f32::MIN as f64);
                            let hi = d.max.unwrap_or(f32::MAX as f64);
                            let current = now.trim().parse::<f64>().unwrap_or(0.0);
                            crate::widgets::commit_number(ui, current, lo..=hi)
                                .map(|v| v.to_string())
                        }
                    };
                    ui.visuals_mut().override_text_color = None;
                    if let Some(range) = range_words(d) {
                        ui.weak(range);
                    }
                    if changed.is_some() {
                        set = Some(changed);
                    }
                }
                Editor::Text => {
                    let current = value.clone().unwrap_or_default();
                    let width = room(ui, 240.0);
                    let buffers = &mut self.app.buffers;
                    if let Some(text) = crate::widgets::commit_text_hinted(
                        buffers, ui, id, &current, None, width, None, &fallback,
                    ) {
                        set = Some((!text.is_empty()).then_some(text));
                    }
                }
                Editor::Tag(kind) => {
                    let current = value.clone().unwrap_or_default();
                    let width = room(ui, 240.0) - 30.0;
                    let buffers = &mut self.app.buffers;
                    let limit = Some(mg_module::tags::MAX_TAG);
                    if let Some(text) = crate::widgets::commit_text_hinted(
                        buffers, ui, id, &current, None, width, limit, &fallback,
                    ) {
                        set = Some((!text.is_empty()).then_some(text));
                    }
                    // (Its kind's tags in the module, read when the list is
                    // looked at.)
                    let list_id = id.with("tags");
                    let tags = match crate::widgets::RowChoice::in_use(ui, list_id) {
                        true => tags_of(self.app, kind),
                        false => value.iter().cloned().collect(),
                    };
                    let rows: Vec<mg_rules::Choice> = (tags.iter().enumerate())
                        .map(|(row, t)| mg_rules::Choice { row, text: t.clone() })
                        .collect();
                    let at = tags.iter().position(|t| Some(t) == value.as_ref());
                    let tip = format!("The tags of the module's {}s", kind.name());
                    let picked = crate::widgets::row_choice(list_id, &rows, at.map(|a| a as i64))
                        .shown("")
                        .width(24.0)
                        .hover_text(tip)
                        .show(ui);
                    if let Some(t) = picked.and_then(|p| tags.get(p as usize)) {
                        set = Some(Some(t.clone()));
                    }
                }
                Editor::Resource(t) => {
                    let current = value.as_deref().and_then(|v| ResRef::from_str(v).ok());
                    let ext = t.extension().unwrap_or("?");
                    let title = format!("Select a Resource ({})", ext.to_uppercase());
                    let current = current.unwrap_or_default();
                    // (The box narrower in a narrow form, its … kept beside it.)
                    let width = room(ui, 240.0) - 34.0;
                    let app = &mut *self.app;
                    let picked = crate::widgets::with_resref_width(ui, width.min(160.0), |ui| {
                        super::resref_field(app, ui, id, current, &title, &[t])
                    });
                    if let Some(r) = picked {
                        set = Some((!r.is_empty()).then(|| r.to_string()));
                    }
                }
            }
            match &value {
                Some(_) => {
                    if ui.small_button("Clear").on_hover_text(CLEAR_TIP).clicked() {
                        set = Some(None);
                    }
                }
                None => {
                    ui.weak(NOT_SET);
                }
            }
        });
        ui.end_row();
        if let Some(h) = other {
            crate::widgets::field_label(ui, "");
            let had = VarType::of(h.kind.into()).map_or("value", mg_module::var_desc::type_label);
            let word = d.type_word().unwrap_or_default();
            ui.colored_label(
                ui.visuals().warn_fg_color,
                format!(
                    "It is set as {} {had} here: the scripts read nothing. Setting it makes it {} \
                     {word}.",
                    mg_module::var_desc::article_of(&had.to_ascii_lowercase()),
                    mg_module::var_desc::article_of(&word),
                ),
            );
            ui.end_row();
        }
        if let Some(value) = set {
            self.set_variable(d, want, value, target);
        }
    }

    /// Sets the variable `d` (of type `want`) to `value` on each object, or
    /// removes it (`None`): one command, named after the field.
    fn set_variable(
        &mut self,
        d: &Described,
        want: VarType,
        value: Option<String>,
        target: &FieldTarget,
    ) {
        let value = match value {
            Some(text) => match want.value(text.trim_end(), crate::text::game_codepage()) {
                Ok(v) => Some(v),
                Err(e) => {
                    self.app.log.error(format!("{}: {e}", d.field_name()));
                    return;
                }
            },
            None => None,
        };
        let what = match value {
            Some(_) => d.field_name().to_string(),
            None => format!("Clear {}", d.field_name()),
        };
        let mut edits = Vec::new();
        for (key, path) in std::iter::once((target.key, &target.path))
            .chain(target.also.iter().map(|(k, p)| (*k, p)))
        {
            let list = self.var_list_at(key, path, &target.label);
            let new = with_variable(list, &d.name, value.clone());
            if new != list {
                edits.push(Edit::SetField {
                    key,
                    path: path.clone(),
                    label: target.label.clone(),
                    value: Some(Value::List(new)),
                });
            }
        }
        if edits.is_empty() {
            return;
        }
        // (Set on those it changes: let through where several are edited
        // together, as a list page's command is.)
        self.together.each.push(self.app.actions.len());
        self.app.actions.push(Action::Apply(Command::new(&what, edits)));
    }
}

/// A whole number written as text (`1`, ` 1 `), as the game reads one.
pub(crate) fn whole(text: &str) -> Option<i64> {
    text.trim().parse::<i64>().ok()
}

/// A number's range as the field says it beside it: `1 to 60`.
fn range_words(d: &Described) -> Option<String> {
    let int = d.var_type == Some(VarType::Int);
    let words = |v: f64| if int { (v as i64).to_string() } else { v.to_string() };
    match (d.min, d.max) {
        (Some(a), Some(b)) => Some(format!("{} to {}", words(a), words(b))),
        (Some(a), None) => Some(format!("at least {}", words(a))),
        (None, Some(b)) => Some(format!("at most {}", words(b))),
        (None, None) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn var(name: &str, kind: u32, value: Value) -> Struct {
        let mut s = Struct::new(0);
        s.set("Name", Value::String(name.as_bytes().to_vec()));
        s.set("Type", Value::Dword(kind));
        s.set("Value", value);
        s
    }

    #[test]
    fn a_variable_is_set_in_place_added_and_removed() {
        let mut kept = var("breakable", 3, Value::String(b"yes".to_vec()));
        kept.set("Extra", Value::Int(7));
        let list = vec![var("a", 1, Value::Int(1)), kept, var("b", 1, Value::Int(2))];
        // In place, of any type, its other fields kept.
        let set = with_variable(&list, "breakable", Some(Value::Int(1)));
        assert_eq!(set.len(), 3);
        assert_eq!(held(&set, "breakable"), Some(Held { kind: 1, value: "1".into() }));
        assert_eq!(set[1].get("Extra"), Some(&Value::Int(7)));
        assert_eq!(set[0], list[0]);
        // Added at the end.
        let added = with_variable(&list, "material", Some(Value::String(b"wood".to_vec())));
        assert_eq!(added.len(), 4);
        assert_eq!(held(&added, "material"), Some(Held { kind: 3, value: "wood".into() }));
        // Removed.
        let gone = with_variable(&list, "breakable", None);
        assert_eq!(gone.len(), 2);
        assert_eq!(held(&gone, "breakable"), None);
        assert_eq!(with_variable(&list, "nothing", None), list);
    }

    #[test]
    fn choice_lists_are_shared_across_frames_and_invalidated_on_reload() {
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        let mut module = mg_module::Module::new();
        let mut vars = Variables::default();
        let mut warnings = Vec::new();
        vars.apply(
            "variables.toml",
            "[material]\ntype = \"string\"\nform = true\nvalues = { wood = \"Wooden\", iron = \"Iron\" }\n",
            &mut warnings,
        )
        .unwrap();
        assert!(warnings.is_empty(), "{warnings:?}");
        module.project_file.variables = vars;
        app.ws = Some(mg_edit::Workspace::new(module));
        let desc = app.ws.as_ref().unwrap().module.project_file.variables.described[0].clone();

        let ctx = egui::Context::default();
        let mut first = None;
        let mut second = None;
        let mut after_load = None;
        let mut after_reread = None;
        let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
            first = lists_of(&app, ui, &desc);
            second = lists_of(&app, ui, &desc);
            app.load_order += 1;
            after_load = lists_of(&app, ui, &desc);
            let updated = mg_module::project_file::ProjectFile::default();
            app.ws.as_mut().unwrap().module.reread_project_file_as(updated);
            after_reread = lists_of(&app, ui, &desc);
        });
        let (a, b) = (first.unwrap(), second.unwrap());
        assert!(Arc::ptr_eq(&a, &b), "same Arc reused across calls");
        assert!(Arc::ptr_eq(&a.rows, &b.rows), "shared rows Arc reused");
        let c = after_load.unwrap();
        assert!(!Arc::ptr_eq(&a, &c), "invalidated when load_order moves");
        let d = after_reread.unwrap();
        assert!(!Arc::ptr_eq(&c, &d), "invalidated when project_reads moves");
    }
}
