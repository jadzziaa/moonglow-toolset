//! One persistent ID per object. Areas use their GIT root even though
//! their other Advanced fields are in the ARE.

use std::collections::{HashMap, HashSet};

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
            ResType::UTC => "JsonToObject can keep this ID, while CreateObject assigns a new one",
            ResType::UTD | ResType::UTT | ResType::UTE => {
                "JsonToObject can keep this ID when loading the template"
            }
            _ => "The first object a script creates from this blueprint can keep this ID",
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
        let changed =
            ui.vertical(|ui| editor(ui, &mut self.app.buffers, id, &current, editable)).inner;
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

fn actions(ui: &mut Ui, current: &str, editable: bool) -> Option<String> {
    let has_id = !current.is_empty();
    let mut button = |icon, name, tip: &str, enabled| {
        ui.add_enabled(enabled, widgets::icon_only(icon, name))
            .on_hover_text(tip)
            .on_disabled_hover_text(tip)
            .clicked()
    };
    let tip = if has_id { "Replace this UUID with a new one" } else { "Generate a unique ID" };
    let new = button(Icon::Dice, "Generate UUID", tip, editable);
    let copy = button(Icon::Copy, "Copy UUID", "Copy the UUID", has_id);
    let clear = button(Icon::Delete, "Clear UUID", "Remove this UUID", editable && has_id);
    if copy {
        ui.ctx().copy_text(current.to_owned());
    }
    if new { Some(mg_module::nwsync::new_uuid()) } else { clear.then(String::new) }
}

fn editor(
    ui: &mut Ui,
    buffers: &mut HashMap<egui::Id, String>,
    id: egui::Id,
    current: &str,
    editable: bool,
) -> Option<String> {
    let mut edit = |ui: &mut Ui, width| {
        widgets::commit_text_hinted(buffers, ui, id, current, None, width, None, "Unassigned")
    };
    let buttons = |ui: &mut Ui| actions(ui, current, editable);
    // Keep all three tools together. In a narrow dock give the text
    // the whole column and put the buttons on their own line.
    let room = ui.available_width();
    let tools = 3.0 * (mg_uikit::metrics::ICON_BUTTON + ui.spacing().item_spacing.x) + 4.;
    let changed = if room < 240. + tools {
        let typed = edit(ui, room.min(284.));
        ui.horizontal_wrapped(buttons).inner.or(typed)
    } else {
        ui.horizontal(|ui| {
            let typed = edit(ui, (room - tools).min(284.));
            buttons(ui).or(typed)
        })
        .inner
    };
    let text = buffers.get(&id).map_or(current, String::as_str);
    if text == current && !current.is_empty() && !uuids::valid(text.as_bytes()) {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            "Check this UUID. Use lowercase 8-4-4-4-12 hex digits.",
        );
    } else if text != current && normalized(text).is_none() {
        ui.colored_label(ui.visuals().warn_fg_color, INVALID);
    }
    changed
}

/// A cut is a move on the first paste, then a copy. A canceled cut or
/// Undo can put the originals back. Look at live documents first and
/// only parse other areas if their bytes contain one of the cut IDs.
pub(crate) fn retain_free_uuids<'a>(
    ws: &mg_edit::Workspace,
    items: impl Iterator<Item = (ResType, &'a mut mg_gff::Struct)>,
) {
    let mut free = HashSet::new();
    let mut assigned = Vec::new();
    for (kind, item) in items {
        let paths = uuids::paths(kind, item);
        if paths.is_empty() {
            continue;
        }
        for at in &paths {
            if let Some(id) =
                at.get(item).and_then(|s| s.string("UUID")).filter(|id| uuids::valid(id))
            {
                free.insert(id.to_vec());
            }
        }
        assigned.push((item, paths));
    }
    if free.is_empty() {
        return;
    }
    for key in ws.module.keys().filter(|k| k.restype == ResType::GIT) {
        let parsed;
        let git = if let Some(git) = ws.loaded(key) {
            git
        } else {
            let Some(data) = ws.module.get(key) else { continue };
            if !data.windows(36).any(|w| w[8] == b'-' && w[13] == b'-' && free.contains(w)) {
                continue;
            }
            let Ok(doc) = mg_gff::Gff::read(data) else { continue };
            parsed = doc;
            &parsed
        };
        for at in uuids::paths(ResType::GIT, &git.root) {
            if let Some(id) = at.get(&git.root).and_then(|s| s.string("UUID")) {
                free.remove(id);
            }
        }
        if free.is_empty() {
            break;
        }
    }
    for (item, paths) in assigned {
        for at in paths {
            let s = at.get_mut(item).expect("walked object");
            if let Some(id) = s.string("UUID").filter(|id| uuids::valid(id))
                && !free.remove(id)
            {
                s.remove("UUID");
            }
        }
    }
}
