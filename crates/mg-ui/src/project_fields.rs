//! A project's own names, tips, and hidden fields for the door, placeable,
//! and creature Properties (`[fields.<type>]` in its `moonglow.toml`,
//! `mg_module::project_file::FieldRules`): what a form's row is given to
//! draw ([`FieldShown`]), the page's note of the hidden fields, and the
//! record of the fields the forms draw, which the UI tests hold to
//! `mg_module::project_file::known_fields`.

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

/// The note under a page of the fields the project hides on it, by
/// Moonglow's names ([`hidden_text`]).
pub(crate) fn hidden_note(ui: &mut Ui, hidden: &[String]) {
    let Some(text) = hidden_text(hidden) else { return };
    ui.add_space(6.0);
    ui.add(egui::Label::new(egui::RichText::new(text).small().weak()))
        .on_hover_text("The project's moonglow.toml hides them. Their values are kept.");
}

/// "2 fields hidden by the project: Hardness and Will save"; none for none.
pub(crate) fn hidden_text(hidden: &[String]) -> Option<String> {
    let names = match hidden {
        [] => return None,
        [one] => one.clone(),
        [a, b] => format!("{a} and {b}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    };
    let count = match hidden.len() {
        1 => "1 field".to_string(),
        n => format!("{n} fields"),
    };
    Some(format!("{count} hidden by the project: {names}"))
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
        let said =
            |n: &[&str]| super::hidden_text(&n.iter().map(|s| s.to_string()).collect::<Vec<_>>());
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
}
