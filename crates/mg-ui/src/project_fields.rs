//! A project's own names, tips, and hidden fields for the door, placeable,
//! and creature Properties (`[fields.<type>]` in its `moonglow.toml`,
//! `mg_module::project_file::FieldRules`): what a form's row is given to
//! draw ([`FieldShown`]), the page's note of the hidden fields, pages,
//! sections, and columns ([`Hidden`]), the lists a page is made of
//! ([`page_lists`]), and the record of the fields the forms draw, which
//! the UI tests hold to `mg_module::project_file::known_fields`.

use std::collections::BTreeSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use egui::Ui;
use mg_core::ResType;
use mg_module::project_file::FieldRules;

/// A field as the project shows it: its name, and the project's tip.
#[derive(Debug, Clone)]
pub(crate) struct FieldShown {
    pub name: String,
    pub tip: Option<String>,
    /// Whether the name is the project's.
    pub renamed: bool,
}

/// The widest a project's name for a field stands in a form's label
/// column before it wraps: a label column much wider than Moonglow's own
/// leaves a short label too far from its field to name it (the fields'
/// accessible names, `mg_uikit::FieldLabels`, and the tests that find a
/// field by its label).
const RENAMED_WIDTH: f32 = 160.0;

impl FieldShown {
    /// The field's name as a form grid's label, with the project's tip;
    /// the project's name wrapped where it is long.
    pub(crate) fn label(&self, ui: &mut Ui) -> egui::Response {
        let r = match self.renamed {
            true => {
                ui.scope(|ui| {
                    ui.set_max_width(RENAMED_WIDTH);
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                    crate::widgets::field_label(ui, self.name.as_str())
                })
                .inner
            }
            false => crate::widgets::field_label(ui, self.name.as_str()),
        };
        self.tipped(r)
    }

    /// `r` (the field's name, a checkbox's) with the project's tip.
    pub(crate) fn tipped(&self, r: egui::Response) -> egui::Response {
        match &self.tip {
            Some(tip) => r.on_hover_text(tip),
            None => r,
        }
    }

    /// The name as a section's heading, with the project's tip.
    pub(crate) fn heading(&self, ui: &mut Ui) -> egui::Response {
        let r = crate::widgets::section_heading(ui, self.name.as_str());
        self.tipped(r)
    }

    /// The name as a list's column heading, with the project's tip.
    pub(crate) fn column(&self, ui: &mut Ui) -> egui::Response {
        let r = ui.strong(self.name.as_str());
        self.tipped(r)
    }
}

/// What the project hides that a page asked for: a whole page, a section,
/// a list's column, or a field (a row).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum HiddenKind {
    Page,
    Section,
    Column,
    Field,
}

/// One thing the project hides, by Moonglow's name for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Hidden {
    pub kind: HiddenKind,
    pub name: String,
}

/// The lists a page of a door's, placeable's, or creature's Properties is
/// made of, by GFF label: the page's title is the list's name where it is
/// one list, and the page is left out where the project hides them all.
pub(crate) fn page_lists(restype: ResType, page: &str) -> &'static [&'static str] {
    match (restype, page) {
        (ResType::UTD | ResType::UTP | ResType::UTC, "Variables") => &["VarTable"],
        (ResType::UTP, "Inventory") => &["ItemList"],
        (ResType::UTC, "Skills") => &["SkillList"],
        (ResType::UTC, "Feats") => &["FeatList"],
        (ResType::UTC, "Special Abilities") => &["SpecAbilityList"],
        (ResType::UTC, "Inventory") => &["Equip_ItemList", "ItemList"],
        _ => &[],
    }
}

/// The pages of a door's, placeable's, or creature's Properties the
/// project shows, each with its title (the project's name for its list,
/// [`page_lists`]), and the titles of those it hides.
pub(crate) fn shown_pages(
    fields: &FieldRules,
    restype: ResType,
    pages: &[&'static str],
) -> (Vec<&'static str>, Vec<String>, Vec<String>) {
    let (mut shown, mut titles, mut hidden) = (Vec::new(), Vec::new(), Vec::new());
    for &page in pages {
        let lists = page_lists(restype, page);
        let title = match lists {
            [one] => fields.label(restype, one).unwrap_or(page),
            _ => page,
        };
        if !lists.is_empty() && lists.iter().all(|l| fields.is_hidden(restype, l)) {
            hidden.push(title.to_string());
        } else {
            shown.push(page);
            titles.push(title.to_string());
        }
    }
    // (Never none: a page to stand on, should a project hide them all.)
    if shown.is_empty() && !pages.is_empty() {
        shown.push(pages[0]);
        titles.push(hidden.remove(0));
    }
    (shown, titles, hidden)
}

/// Whether the fields drawn are recorded ([`record`]).
static RECORDING: AtomicBool = AtomicBool::new(false);
/// The fields drawn while recording, by type and GFF label.
static DRAWN: Mutex<BTreeSet<(ResType, String)>> = Mutex::new(BTreeSet::new());

/// A form asked for the field `label` of a `restype` (one of
/// `[fields.<type>]`'s): it is one the lists name, and is recorded while
/// a test records.
pub(crate) fn drawn(restype: ResType, label: &str) {
    debug_assert!(
        mg_module::project_file::known_fields(restype).contains(&label),
        "{label} of {restype}: a field the forms draw that known_fields leaves out"
    );
    if RECORDING.load(Ordering::Relaxed) {
        let mut drawn = DRAWN.lock().unwrap_or_else(|e| e.into_inner());
        drawn.insert((restype, label.to_string()));
    }
}

/// Starts recording the fields the forms draw (a test's).
#[doc(hidden)]
pub fn record() {
    RECORDING.store(true, Ordering::Relaxed);
}

/// The fields of a `restype` the forms drew since [`record`] (a test's).
#[doc(hidden)]
pub fn recorded(restype: ResType) -> BTreeSet<String> {
    let drawn = DRAWN.lock().unwrap_or_else(|e| e.into_inner());
    drawn.iter().filter(|(t, _)| *t == restype).map(|(_, l)| l.clone()).collect()
}

/// The Variables list's columns (Name, Type, Value) as the project names
/// them for the object whose VarTable `target` is: a door's, placeable's,
/// or creature's, a blueprint or placed (`VarTable/Name`...). The project
/// cannot hide them (`project_file::kept_shown`).
pub(crate) fn var_columns(
    app: &crate::Moonglow,
    target: &crate::widgets::FieldTarget,
) -> [FieldShown; 3] {
    let restype = crate::blueprint::instance_type(&target.path).unwrap_or(target.key.restype);
    let fields = app.ws.as_ref().map(|ws| ws.module.project_file.fields.clone());
    let named = !mg_module::project_file::known_fields(restype).is_empty();
    ["Name", "Type", "Value"].map(|text| {
        let path = format!("VarTable/{text}");
        if named {
            drawn(restype, &path);
        }
        let rule = fields.as_ref().filter(|_| named).and_then(|f| f.get(restype, &path).cloned());
        let rule = rule.unwrap_or_default();
        FieldShown {
            renamed: rule.label.is_some(),
            name: rule.label.unwrap_or_else(|| text.to_string()),
            tip: rule.tooltip,
        }
    })
}

/// The note under a page of what the project hides on it (and, under the
/// first page, of the pages it hides), by Moonglow's names
/// ([`hidden_text`]).
pub(crate) fn hidden_note(ui: &mut Ui, hidden: &[Hidden]) {
    let Some(text) = hidden_text(hidden) else { return };
    ui.add_space(6.0);
    ui.add(egui::Label::new(egui::RichText::new(text).small().weak())).on_hover_text(
        "The project's moonglow.toml hides these fields without changing their values",
    );
}

/// Items in a list with the serial comma: "a", "a and b", "a, b, and c".
fn listed(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [a, b] => format!("{a} and {b}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    }
}

/// "2 fields hidden by the project: Hardness and Will save", "1 page and 1
/// field hidden by the project: Feats and Hardness" (pages, sections,
/// columns, then fields); none for none.
pub(crate) fn hidden_text(hidden: &[Hidden]) -> Option<String> {
    if hidden.is_empty() {
        return None;
    }
    let mut sorted = hidden.to_vec();
    sorted.sort_by_key(|h| h.kind);
    let mut counts = Vec::new();
    for (kind, one) in [
        (HiddenKind::Page, "page"),
        (HiddenKind::Section, "section"),
        (HiddenKind::Column, "column"),
        (HiddenKind::Field, "field"),
    ] {
        match sorted.iter().filter(|h| h.kind == kind).count() {
            0 => {}
            1 => counts.push(format!("1 {one}")),
            n => counts.push(format!("{n} {one}s")),
        }
    }
    let names: Vec<String> = sorted.into_iter().map(|h| h.name).collect();
    Some(format!("{} hidden by the project: {}", listed(&counts), listed(&names)))
}

/// The type whose `[fields]` name the fields of a struct of a GFF file:
/// a door's, placeable's or creature's blueprint (its root), or an object
/// an area's GIT places (an item of its list, `list`); none for any
/// other struct (an item an object holds, a list's entry).
pub(crate) fn struct_type(file_type: &str, list: Option<&str>) -> Option<ResType> {
    let restype = match list {
        None => ResType::from_extension(file_type.trim())?,
        Some(list) if file_type.trim() == "GIT" => mg_rules::ObjectKind::from_list(list)?.restype(),
        Some(_) => return None,
    };
    let named = mg_module::project_file::FIELD_TYPES.iter().any(|(_, t)| *t == restype);
    named.then_some(restype)
}

/// The type and the key of `[fields.<type>]` that name the field `label`
/// of a GFF file of `file_type`, inside the fields and lists `labels`
/// (the path's labels, no entry numbers): a blueprint's field or a placed
/// object's (an item of a GIT list, `labels`' first), at its top level
/// (`Tag`), in a struct (`MiscVisuals/MouseCursor`), or a list's column
/// (`ClassList/Class`).
pub(crate) fn gff_key(file_type: &str, labels: &[&str], label: &str) -> Option<(ResType, String)> {
    let (restype, inner) = match labels.split_first() {
        Some((list, rest)) if file_type.trim() == "GIT" => {
            (struct_type(file_type, Some(list))?, rest)
        }
        _ => (struct_type(file_type, None)?, labels),
    };
    let mut key: String = inner.iter().map(|l| format!("{l}/")).collect();
    key.push_str(label);
    Some((restype, key))
}

/// What the GFF views show beside the field `label` inside `labels`
/// ([`gff_key`], [`beside_label`]).
pub(crate) fn gff_beside(
    fields: &FieldRules,
    file_type: &str,
    labels: &[&str],
    label: &str,
) -> Option<String> {
    let (restype, key) = gff_key(file_type, labels, label)?;
    beside_label(fields, Some(restype), &key)
}

/// What the GFF views show beside a field's GFF label: the project's name
/// for it, and that Properties hide it ("Armor class", "hidden in
/// Properties"); none where the project says nothing of it.
pub(crate) fn beside_label(
    fields: &FieldRules,
    restype: Option<ResType>,
    label: &str,
) -> Option<String> {
    let rule = fields.get(restype?, label)?;
    match (&rule.label, rule.hidden) {
        (Some(name), true) => Some(format!("{name}, hidden in Properties")),
        (Some(name), false) => Some(name.clone()),
        (None, true) => Some("hidden in Properties".into()),
        (None, false) => None,
    }
}

#[cfg(test)]
mod tests {
    use mg_core::ResType;
    use mg_module::project_file::{FieldRule, FieldRules};

    #[test]
    fn the_gff_views_name_a_blueprints_and_a_placed_objects_fields() {
        let t = super::struct_type;
        assert_eq!(t("UTD ", None), Some(ResType::UTD));
        assert_eq!(t("UTC ", None), Some(ResType::UTC));
        assert_eq!(t("UTI ", None), None);
        assert_eq!(t("GIT ", Some("Door List")), Some(ResType::UTD));
        assert_eq!(t("GIT ", Some("Placeable List")), Some(ResType::UTP));
        assert_eq!(t("GIT ", Some("WaypointList")), None);
        assert_eq!(t("GIT ", None), None);
        assert_eq!(t("UTP ", Some("ItemList")), None);
        let mut fields = FieldRules::default();
        let rule = |label: Option<&str>, hidden| FieldRule {
            label: label.map(String::from),
            tooltip: None,
            hidden,
        };
        fields.set(ResType::UTD, "Fort", rule(Some("Armor class"), false));
        fields.set(ResType::UTD, "Will", rule(None, true));
        fields.set(ResType::UTD, "Ref", rule(Some("Damage class"), true));
        fields.set(ResType::UTD, "Plot", rule(None, false));
        let said = |l: &str| super::beside_label(&fields, Some(ResType::UTD), l);
        assert_eq!(said("Fort").as_deref(), Some("Armor class"));
        assert_eq!(said("Will").as_deref(), Some("hidden in Properties"));
        assert_eq!(said("Ref").as_deref(), Some("Damage class, hidden in Properties"));
        assert_eq!(said("Plot"), None);
        assert_eq!(said("Hardness"), None);
        assert_eq!(super::beside_label(&fields, Some(ResType::UTP), "Fort"), None);
        assert_eq!(super::beside_label(&fields, None, "Fort"), None);
    }

    #[test]
    fn the_note_counts_and_names_the_fields_with_the_serial_comma() {
        let field =
            |s: &&str| super::Hidden { kind: super::HiddenKind::Field, name: s.to_string() };
        let said = |n: &[&str]| super::hidden_text(&n.iter().map(field).collect::<Vec<_>>());
        assert_eq!(said(&[]), None);
        assert_eq!(said(&["Hardness"]).unwrap(), "1 field hidden by the project: Hardness");
        assert_eq!(
            said(&["Hardness", "Will save"]).unwrap(),
            "2 fields hidden by the project: Hardness and Will save"
        );
        assert_eq!(
            said(&["Hardness", "Reflex save", "Will save"]).unwrap(),
            "3 fields hidden by the project: Hardness, Reflex save, and Will save"
        );
    }

    /// Pages, sections, and columns are counted as such, before the fields.
    #[test]
    fn the_note_counts_pages_sections_and_columns_first() {
        use super::{Hidden, HiddenKind};
        let h = |kind, name: &str| Hidden { kind, name: name.into() };
        let said = super::hidden_text(&[
            h(HiddenKind::Field, "Hardness"),
            h(HiddenKind::Page, "Special Abilities"),
        ]);
        assert_eq!(
            said.as_deref(),
            Some("1 page and 1 field hidden by the project: Special Abilities and Hardness")
        );
        let said = super::hidden_text(&[
            h(HiddenKind::Column, "Level"),
            h(HiddenKind::Section, "Classes"),
            h(HiddenKind::Section, "Backpack"),
            h(HiddenKind::Field, "Hardness"),
        ]);
        assert_eq!(
            said.as_deref(),
            Some(
                "2 sections, 1 column, and 1 field hidden by the project: Classes, Backpack, \
                 Level, and Hardness"
            )
        );
    }

    /// A page made of one list takes its name and goes where it is hidden;
    /// a page of two goes only where both are; one page always stays.
    #[test]
    fn pages_take_their_list_s_name_and_go_where_it_is_hidden() {
        let mut fields = FieldRules::default();
        let named = |label: &str| FieldRule { label: Some(label.into()), ..Default::default() };
        let hidden = FieldRule { hidden: true, ..Default::default() };
        fields.set(ResType::UTC, "FeatList", named("Talents"));
        fields.set(ResType::UTC, "SpecAbilityList", hidden.clone());
        fields.set(ResType::UTC, "ItemList", hidden.clone());
        let pages = ["Basic", "Feats", "Special Abilities", "Inventory"];
        let (shown, titles, gone) = super::shown_pages(&fields, ResType::UTC, &pages);
        assert_eq!(shown, ["Basic", "Feats", "Inventory"]);
        assert_eq!(titles, ["Basic", "Talents", "Inventory"]);
        assert_eq!(gone, ["Special Abilities"]);
        fields.set(ResType::UTC, "Equip_ItemList", hidden.clone());
        let (shown, _, gone) = super::shown_pages(&fields, ResType::UTC, &pages);
        assert_eq!(shown, ["Basic", "Feats"]);
        assert_eq!(gone, ["Special Abilities", "Inventory"]);
        // (A door's Variables page is its own.)
        let (shown, _, _) = super::shown_pages(&fields, ResType::UTD, &["Basic", "Variables"]);
        assert_eq!(shown, ["Basic", "Variables"]);
        fields.set(ResType::UTD, "VarTable", hidden);
        let (shown, _, gone) = super::shown_pages(&fields, ResType::UTD, &["Variables"]);
        assert_eq!((shown, gone), (vec!["Variables"], Vec::<String>::new()));
    }

    /// The GFF views' key of a field: a blueprint's or a placed object's,
    /// at its top level, in a struct, or a list's column; none in a GIT
    /// outside its objects or in a type the project does not name.
    #[test]
    fn the_gff_views_key_a_field_by_its_path() {
        let k = |t: &str, labels: &[&str], l: &str| super::gff_key(t, labels, l);
        assert_eq!(k("UTC ", &[], "Tag"), Some((ResType::UTC, "Tag".into())));
        assert_eq!(
            k("UTC ", &["ClassList"], "Class"),
            Some((ResType::UTC, "ClassList/Class".into()))
        );
        assert_eq!(
            k("UTP ", &["MiscVisuals"], "MouseCursor"),
            Some((ResType::UTP, "MiscVisuals/MouseCursor".into()))
        );
        assert_eq!(
            k("GIT ", &["Placeable List", "MiscVisuals"], "MouseCursor"),
            Some((ResType::UTP, "MiscVisuals/MouseCursor".into()))
        );
        assert_eq!(
            k("GIT ", &["Creature List"], "ClassList"),
            Some((ResType::UTC, "ClassList".into()))
        );
        assert_eq!(k("GIT ", &[], "Creature List"), None);
        assert_eq!(k("UTI ", &[], "Cost"), None);
    }
}
