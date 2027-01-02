//! One persistent ID per object. Areas use their GIT root even though
//! their other Advanced fields are in the ARE.

use egui::Ui;
use mg_core::ResType;
use mg_edit::{Command, Edit};
use mg_gff::Value;
use mg_module::uuids;
use mg_resman::ResKey;
use mg_uikit::Icon;

use super::Form;
use crate::{Action, widgets};

const INVALID: &str = "Use 32 hex digits in groups of 8-4-4-4-12.";

fn normalized(text: &str) -> Option<String> {
    let id = text.trim().to_ascii_lowercase();
    (text.is_empty() || uuids::valid(id.as_bytes())).then_some(id)
}

impl Form<'_> {
    /// The two identity rows of the blueprint and instance editors.
    pub(super) fn identity_rows(&mut self, ui: &mut Ui) {
        self.row(ui, "Blueprint ResRef", "TemplateResRef", |f, ui, _| f.blueprint_resref(ui));
        self.uuid(ui);
    }

    pub(crate) fn uuid(&mut self, ui: &mut Ui) {
        if self.several() {
            return;
        }
        let module = self.key.restype == ResType::IFO;
        let label = if module { "Mod_UUID" } else { "UUID" };
        let Some(shown) = self.field("UUID", label) else { return };
        let tip = match self.key.restype {
            ResType::IFO => "NWSync uses this ID when you publish the module",
            ResType::ARE => "Look up this area by its ID with GetObjectByUUID",
            ResType::GIT => "Look up this object by its ID with GetObjectByUUID",
            _ => "Only one loaded object can keep this UUID",
        };
        shown.label(ui).on_hover_text(tip);
        let key = if self.key.restype == ResType::ARE {
            ResKey::new(self.key.resref, ResType::GIT)
        } else {
            self.key
        };
        let root = if key == self.key {
            &self.root
        } else if let Some(doc) = self.app.ws.as_mut().and_then(|ws| ws.doc(&key).ok()) {
            &doc.root
        } else {
            ui.weak("Area objects unavailable");
            ui.end_row();
            return;
        };
        // A SetField cannot undo the loss of a second field with the same label.
        let mut fields = root.fields.iter().filter(|f| f.label.as_bytes() == label.as_bytes());
        let current = match fields.next().map(|f| &f.value) {
            None => String::new(),
            Some(Value::String(v)) if fields.next().is_none() => {
                String::from_utf8_lossy(v).into_owned()
            }
            _ => {
                ui.colored_label(ui.visuals().warn_fg_color, "Check the UUID in Fields.");
                ui.end_row();
                return;
            }
        };

        let id = self.field_id(label);
        let editable = ui.is_enabled() && !mg_uikit::controls::is_read_only(ui);
        let has_id = !current.is_empty();
        let mut changed = None;
        ui.vertical(|ui| {
            ui.horizontal_wrapped(|ui| {
                let width = ui.available_width().min(284.);
                changed = widgets::commit_text_hinted(
                    &mut self.app.buffers,
                    ui,
                    id,
                    &current,
                    None,
                    width,
                    None,
                    "Unassigned",
                );
                ui.add_enabled_ui(editable, |ui| {
                    let tip = if has_id {
                        "Replace this UUID with a new one"
                    } else {
                        "Generate a unique ID"
                    };
                    if widgets::icon_button(ui, Icon::Dice, "Generate UUID", tip).clicked() {
                        changed = Some(mg_module::nwsync::new_uuid());
                    }
                });
                ui.add_enabled_ui(has_id, |ui| {
                    if widgets::icon_button(ui, Icon::Copy, "Copy UUID", "Copy the UUID").clicked()
                    {
                        ui.ctx().copy_text(current.clone());
                    }
                    if editable
                        && widgets::icon_button(ui, Icon::Delete, "Clear UUID", "Remove this UUID")
                            .clicked()
                    {
                        changed = Some(String::new());
                    }
                });
            });
            let text = self.app.buffers.get(&id).map_or(current.as_str(), String::as_str);
            if text == current && has_id && !uuids::valid(text.as_bytes()) {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    "Check this UUID. Use lowercase 8-4-4-4-12 hex digits.",
                );
            } else if text != current && normalized(text).is_none() {
                ui.colored_label(ui.visuals().warn_fg_color, INVALID);
            }
        });
        ui.end_row();
        if !editable {
            return;
        }
        let make = |f: &Self, buf: &str| {
            let text = normalized(buf)?;
            if buf == current || text == current {
                return None;
            }
            let value = (module || !text.is_empty()).then(|| Value::String(text.into_bytes()));
            Some(Command::new(
                &shown.name,
                vec![Edit::SetField { key, path: f.path.clone(), label: label.into(), value }],
            ))
        };
        if let Some(buf) = changed {
            if let Some(command) = make(self, &buf) {
                self.app.actions.push(Action::Apply(command));
            } else if normalized(&buf).is_none() {
                self.app.log.warn(format!("UUID unchanged. {INVALID}"));
            }
        }
        self.hold_command(ui, id, false, |f, buf| make(f, buf));
    }
}

/// A cut is a move on the first paste, and a copy when pasted again.
/// Consult the live documents, including unsaved cuts and Undo. Most
/// clipboards have no IDs and never need to look at the other areas.
#[derive(Default)]
pub(crate) struct PastedIds(Option<std::collections::HashSet<Vec<u8>>>);

impl PastedIds {
    pub(crate) fn reserve(
        &mut self,
        ws: &mg_edit::Workspace,
        t: ResType,
        root: &mut mg_gff::Struct,
    ) {
        for path in uuids::paths(t, root) {
            let object = path.get_mut(root).expect("walked object");
            let Some(id) = object.string("UUID").filter(|id| uuids::valid(id)) else { continue };
            let used = self.0.get_or_insert_with(|| {
                let mut used = std::collections::HashSet::new();
                for key in ws.module.keys().filter(|k| k.restype == ResType::GIT) {
                    let parsed;
                    let git = if let Some(git) = ws.loaded(key) {
                        git
                    } else {
                        let Some(data) = ws.module.get(key) else { continue };
                        if !data.windows(5).any(|w| w == b"UUID\0") {
                            continue;
                        }
                        let Ok(doc) = mg_gff::Gff::read(data) else { continue };
                        parsed = doc;
                        &parsed
                    };
                    for path in uuids::paths(ResType::GIT, &git.root) {
                        if let Some(id) = path.get(&git.root).and_then(|s| s.string("UUID")) {
                            used.insert(id.to_vec());
                        }
                    }
                }
                used
            });
            if !used.insert(id.to_vec()) {
                object.remove("UUID");
            }
        }
    }
}
