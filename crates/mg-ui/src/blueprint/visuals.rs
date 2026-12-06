//! The Visuals page: what EE's scripting can change about how an object
//! looks, saved on the object and read back by the game when it loads the
//! object (`mg-corpus-tests/tests/engine_ee_fields.rs`). Aurora has no
//! fields for them.
//!
//! - Texture and animation replacements (`ReplaceObjectTexture`,
//!   `ReplaceObjectAnimation`: `TextureReplace`, `AnimationReplace`).
//! - Shader parameters (`SetMaterialShaderUniformInt` and `…Vec4`:
//!   `Material`).
//! - `MiscVisuals`: the highlight color, the mouse cursor, the text bubble,
//!   what shows on mouse-over and Tab, and how far away the object is seen.
//!
//! The game reads them on placeables, doors, creatures and items; on
//! triggers, only `MiscVisuals`.

use egui::Ui;
use mg_edit::{Command, Edit, GffPath};
use mg_gff::{Struct, Value};
use mg_resman::ResKey;
use mg_uikit::Controls as _;

use super::Form;
use crate::Action;
use crate::text::{decode, encode};
use crate::widgets::{commit_number, commit_text};

/// The struct ids the game writes.
pub(super) const TEXTURE_REPLACE_ID: u32 = 9;
pub(super) const ANIMATION_REPLACE_ID: u32 = 11;
const MATERIAL_ID: u32 = 7;
const MISC_VISUALS_ID: u32 = 8;

/// `MiscVisuals`' defaults, as the game writes them for an object nothing
/// changed.
const DEFAULT_DISTANCE: f32 = 45.0;
const DEFAULT_DISCOVERY: i64 = 15;

/// `OBJECT_UI_DISCOVERY_*`.
const DISCOVERY: [(i64, &str); 4] = [
    (1, "Highlight on mouse-over"),
    (2, "Highlight with Tab"),
    (4, "Name on mouse-over"),
    (8, "Name with Tab"),
];

/// `OBJECT_UI_TEXT_BUBBLE_OVERRIDE_*`.
const BUBBLE_MODES: [&str; 4] = ["Name", "Replace the name", "Before the name", "After the name"];

/// `MOUSECURSOR_*` (each has a pressed form one higher, not listed).
const CURSORS: [(i64, &str); 32] = [
    (1, "Default"),
    (3, "Walk"),
    (5, "No walk"),
    (7, "Attack"),
    (9, "No attack"),
    (11, "Talk"),
    (13, "No talk"),
    (15, "Follow"),
    (17, "Examine"),
    (19, "No examine"),
    (21, "Transition"),
    (23, "Door"),
    (25, "Use"),
    (27, "No use"),
    (29, "Magic"),
    (31, "No magic"),
    (33, "Disarm"),
    (35, "No disarm"),
    (37, "Action"),
    (39, "No action"),
    (41, "Lock"),
    (43, "No lock"),
    (45, "Pushpin"),
    (47, "Create"),
    (49, "No create"),
    (51, "Kill"),
    (53, "No kill"),
    (55, "Heal"),
    (57, "No heal"),
    (59, "Run arrow"),
    (75, "Walk arrow"),
    (91, "Pick up"),
];

/// A cursor's name: a listed one, its pressed form, or a custom cursor
/// (`MOUSECURSOR_CUSTOM_00` … `_99`: `gui_mp_customNNu`).
fn cursor_name(v: i64) -> String {
    if v < 0 {
        return "Default for the object".into();
    }
    if let Some((_, n)) = CURSORS.iter().find(|(c, _)| *c == v) {
        return (*n).into();
    }
    if let Some((_, n)) = CURSORS.iter().find(|(c, _)| *c + 1 == v) {
        return format!("{n} (pressed)");
    }
    if (93..=292).contains(&v) {
        let n = (v - 93) / 2;
        return if (v - 93) % 2 == 0 {
            format!("Custom {n:02}")
        } else {
            format!("Custom {n:02} (pressed)")
        };
    }
    format!("({v})")
}

/// The page: everything (`full`), or only `MiscVisuals` (triggers).
pub(super) fn page(f: &mut Form<'_>, ui: &mut Ui, full: bool) {
    if full {
        if f.list_heading(ui, "Texture Replacements", "TextureReplace") {
            f.mixed_line(ui, "TextureReplace");
            ui.weak("A texture of the object's models drawn with another (not PLT textures).");
            super::replacements::textures(f, ui);
            ui.add_space(crate::widgets::SECTION_GAP);
        }
        if f.list_heading(ui, "Animation Replacements", "AnimationReplace") {
            f.mixed_line(ui, "AnimationReplace");
            ui.weak("An animation of the object's model played as another.");
            super::replacements::animations(f, ui);
            ui.add_space(crate::widgets::SECTION_GAP);
        }
        if f.list_heading(ui, "Shader Parameters", "Material") {
            f.mixed_line(ui, "Material");
            ui.weak(
                "Values a material's shader reads (uniforms): only an MTR that names its own \
                 shaders (customshadervs, customshaderfs) gets them.",
            );
            shader_params(f, ui);
            ui.separator();
        }
    }
    misc(f, ui);
}

impl Form<'_> {
    /// The items of a list inside a struct field (`TextureReplace` ›
    /// `TextureReplaceLi`).
    pub(super) fn nested_list(&self, field: &str, list: &str) -> Vec<Struct> {
        self.root
            .child(field)
            .and_then(|s| s.list(list))
            .map(<[Struct]>::to_vec)
            .unwrap_or_default()
    }

    /// Builds a command that sets the list inside a struct field, keeping
    /// the struct's other fields; an empty list removes the field.
    pub(super) fn nested_list_command(
        &self,
        what: &str,
        field: &str,
        id: u32,
        list: &str,
        items: Vec<Struct>,
    ) -> Command {
        let value = (!items.is_empty()).then(|| {
            let mut s = self.root.child(field).cloned().unwrap_or_else(|| Struct::new(id));
            s.set(list, Value::List(items));
            Value::Struct(s)
        });
        self.setting(what, field, value)
    }

    /// Sets the list inside a struct field, keeping the struct's other
    /// fields; an empty list removes the field.
    pub(super) fn set_nested_list(
        &mut self,
        what: &str,
        field: &str,
        id: u32,
        list: &str,
        items: Vec<Struct>,
    ) {
        let cmd = self.nested_list_command(what, field, id, list, items);
        self.app.actions.push(Action::Apply(cmd));
    }

    /// Builds a command setting fields of `MiscVisuals` on each target while
    /// preserving each object's other fields.
    fn misc_command(&mut self, what: &str, fields: &[(&str, Value)]) -> Command {
        let targets: Vec<(ResKey, GffPath)> = self.targets().map(|(k, p)| (k, p.clone())).collect();
        let mut edits = Vec::new();
        for (key, path) in targets {
            let theirs = if key == self.key && path == self.path {
                Some(self.root.clone())
            } else {
                let ws = self.app.ws.as_mut();
                ws.and_then(|ws| ws.doc(&key).ok().and_then(|d| path.get(&d.root).cloned()))
            };
            let mut s = (theirs.as_ref().and_then(|o| o.child("MiscVisuals").cloned()))
                .unwrap_or_else(|| Struct::new(MISC_VISUALS_ID));
            for (label, v) in fields {
                s.set(label, v.clone());
            }
            let value = Some(Value::Struct(s));
            edits.push(Edit::SetField { key, path, label: "MiscVisuals".into(), value });
        }
        Command::new(what, edits)
    }

    /// Sets fields of `MiscVisuals`, keeping the others: each object's
    /// own, where several are edited together (the first one's were set
    /// on all of them).
    fn set_misc(&mut self, what: &str, fields: &[(&str, Value)]) {
        let cmd = self.misc_command(what, fields);
        self.app.actions.push(Action::Apply(cmd));
    }

    /// [`mark_mixed`](Form::mark_mixed) for fields of the struct `field`
    /// (`MiscVisuals`' highlight color).
    fn mark_mixed_in(&mut self, ui: &Ui, field: &str, labels: &[&str]) {
        if self.also.is_empty() || self.also.len() > super::MIXED_LIMIT {
            return;
        }
        let Some(ws) = self.app.ws.as_mut() else { return };
        let mine = match self.root.get(field) {
            Some(Value::Struct(s)) => Some(s),
            _ => None,
        };
        let differs = self.also.iter().any(|(key, path)| {
            let theirs =
                match ws.doc(key).ok().and_then(|d| path.get(&d.root)).and_then(|s| s.get(field)) {
                    Some(Value::Struct(s)) => Some(s),
                    _ => None,
                };
            labels.iter().any(|l| theirs.and_then(|s| s.get(l)) != mine.and_then(|s| s.get(l)))
        });
        if differs {
            self.paint_mixed(ui, &format!("{field}#{}", labels.join("#")));
        }
    }
}

/// Shader parameters: material, parameter, and an integer or four floats.
fn shader_params(f: &mut Form<'_>, ui: &mut Ui) {
    let items = f.nested_list("Material", "ShaderParams");
    let mut changed: Option<Vec<Struct>> = None;
    let text = |s: &Struct, l: &str| decode(s.string(l).unwrap_or_default());
    // (In a narrow room, the Properties panel's: the material and the
    // parameter on a line, their type and value on the line under.)
    let narrow = super::narrow(ui);
    let field = if narrow { 100.0 } else { 120.0 };
    mg_uikit::with_table_rows(ui, |ui| {
        egui::Grid::new(f.id("ShaderParams").with(narrow))
            .num_columns(if narrow { 2 } else { 5 })
            .spacing([12.0, mg_uikit::metrics::TABLE_RULE])
            .show(ui, |ui| {
                if !items.is_empty() && !narrow {
                    for l in ["Material", "Parameter", "Type", "Value"] {
                        ui.strong(l);
                    }
                    ui.end_row();
                }
                for (i, e) in items.iter().enumerate() {
                    for label in ["Material", "Param"] {
                        let id = f.id(&format!("ShaderParams#{i}#{label}"));
                        let current = text(e, label);
                        if let Some(v) = commit_text(f.app, ui, id, &current, false, field) {
                            let mut all = items.clone();
                            all[i].set(label, Value::String(encode(v.trim())));
                            changed = Some(all);
                        }
                        let cur_shown = crate::text::to_editor(&current).0;
                        f.hold_command(ui, id, false, |form, buf| {
                            if buf == cur_shown {
                                return None;
                            }
                            let v = crate::text::with_line_ends(buf, &current);
                            let mut all = items.clone();
                            all[i].set(label, Value::String(encode(v.trim())));
                            Some(form.nested_list_command(
                                "Shader parameter",
                                "Material",
                                MATERIAL_ID,
                                "ShaderParams",
                                all,
                            ))
                        });
                    }
                    if narrow {
                        ui.end_row();
                    }
                    let kind = e.integer("Type").unwrap_or(0);
                    let mut pick = kind;
                    let name = |k: &i64| match k {
                        1 => "Integer".to_string(),
                        2 => "Vector".to_string(),
                        k => format!("({k})"),
                    };
                    crate::widgets::dropdown(f.id(&format!("ShaderParams#{i}#Type")))
                        .selected_text(name(&kind))
                        .show(ui, &mut pick, &[1, 2], name);
                    if pick != kind {
                        let mut all = items.clone();
                        all[i].set("Type", Value::Byte(pick as u8));
                        changed = Some(all);
                    }
                    super::row(ui, |ui| match kind {
                        1 => {
                            let v = e.integer("Int").unwrap_or(0);
                            if let Some(n) =
                                commit_number(ui, v, i64::from(i32::MIN)..=i64::from(i32::MAX))
                            {
                                let mut all = items.clone();
                                all[i].set("Int", Value::Int(n as i32));
                                changed = Some(all);
                            }
                        }
                        2 => {
                            for k in 1..=4 {
                                let label = format!("Float{k}");
                                let v = e.float(&label).unwrap_or(0.0);
                                // (Named: the Value heading is over the first.)
                                let id = ui.next_auto_id();
                                if let Some(n) = crate::widgets::drag_number(ui, v, |d| {
                                    d.speed(0.01).max_decimals(3)
                                }) {
                                    let mut all = items.clone();
                                    all[i].set(&label, Value::Float(n));
                                    changed = Some(all);
                                }
                                crate::widgets::name_node(ui, id, &format!("Value {k}"));
                            }
                        }
                        _ => {}
                    });
                    if ui.small_button("Remove").clicked() {
                        let mut all = items.clone();
                        all.remove(i);
                        changed = Some(all);
                    }
                    ui.end_row();
                }
            })
    });
    // (The Domains of Dread's tint is its locals', which its script sets
    // over a stored one: `mg_rules::tint`, Verify's `tint-stored`.)
    let tint = |e: &Struct| text(e, "Param").trim().eq_ignore_ascii_case(mg_rules::tint::PARAMETER);
    if items.iter().any(tint) {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            "tdodTint is The Domains of Dread's tint, which its scripts set from the tdod_tint \
             variables (the Tint section) as the module loads, over what is stored here: set it \
             there instead.",
        );
    }
    let ids = ["Material", "Param"].map(|l| f.id(&format!("ShaderParams#new#{l}")));
    super::row(ui, |ui| {
        for (id, hint) in ids.iter().zip(["material", "parameter"]) {
            let buf = f.app.buffers.entry(*id).or_default();
            ui.add(mg_uikit::text_field(buf).desired_width(super::fit(ui, 120.0)).hint_text(hint));
        }
        let text = |id| f.app.buffers.get(&id).map(|s| s.trim().to_string()).unwrap_or_default();
        let (material, param) = (text(ids[0]), text(ids[1]));
        let valid = !material.is_empty() && !param.is_empty();
        if ui.add_enabled(valid, egui::Button::new("Add").small()).clicked() {
            let mut e = Struct::new(0);
            e.set("Material", Value::String(encode(&material)));
            e.set("Param", Value::String(encode(&param)));
            e.set("Type", Value::Byte(1));
            e.set("Int", Value::Int(0));
            let mut all = items.clone();
            all.push(e);
            changed = Some(all);
        }
    });
    if changed.as_ref().is_some_and(|all| all.len() > items.len()) {
        for id in ids {
            f.app.buffers.remove(&id);
        }
    }
    if let Some(all) = changed {
        f.set_nested_list("Shader parameter", "Material", MATERIAL_ID, "ShaderParams", all);
    }
}

/// `MiscVisuals`.
fn misc(f: &mut Form<'_>, ui: &mut Ui) {
    let s = f.root.child("MiscVisuals").cloned().unwrap_or_default();
    let int = |l: &str, d: i64| s.integer(l).unwrap_or(d);
    let rgb = ["HiliteColorR", "HiliteColorG", "HiliteColorB"].map(|l| s.float(l).unwrap_or(-1.0));
    super::form_grid(ui, f.id("MiscVisuals")).spacing([12.0, 6.0]).show(ui, |ui| {
        // The highlight color: -1 each for the game's.
        if let Some(shown) = f.field("Highlight color", "row:Highlight color") {
            shown.label(ui);
            let what = shown.name.as_str();
            f.mark_mixed_in(ui, "MiscVisuals", &["HiliteColorR", "HiliteColorG", "HiliteColorB"]);
            super::row(ui, |ui| {
                let custom = rgb.iter().all(|c| *c >= 0.0);
                let mut on = custom;
                if ui.check_box(&mut on, "Own color").changed() {
                    let v = if on { [1.0, 1.0, 1.0] } else { [-1.0; 3] };
                    set_highlight(f, what, v);
                }
                if custom {
                    let pending_id = f.id("HiliteColor").with("pending");
                    let pending: Option<[f32; 3]> = ui.data(|d| d.get_temp(pending_id));
                    let mut c = pending.unwrap_or(rgb);
                    let (picked, open) = ui
                        .push_id(f.id("HiliteColor"), |ui| {
                            let popup = ui.auto_id_with("popup");
                            let changed = crate::color_button::edit_rgb(ui, &mut c).changed();
                            (changed, egui::Popup::is_id_open(ui.ctx(), popup))
                        })
                        .inner;
                    if picked {
                        ui.data_mut(|d| d.insert_temp(pending_id, c));
                    }
                    if !open && let Some(v) = ui.data(|d| d.get_temp::<[f32; 3]>(pending_id)) {
                        ui.data_mut(|d| d.remove::<[f32; 3]>(pending_id));
                        if v != rgb {
                            set_highlight(f, what, v);
                        }
                    }
                }
            });
            ui.end_row();
        }

        if let Some(shown) = f.field("Mouse cursor", "MiscVisuals/MouseCursor") {
            shown.label(ui);
            f.mark_mixed_in(ui, "MiscVisuals", &["MouseCursor"]);
            let current = int("MouseCursor", -1);
            let mut pick = current;
            let cursors = || {
                let custom = (0..100).map(|n| 93 + 2 * n);
                std::iter::once(-1).chain(CURSORS.iter().map(|c| c.0)).chain(custom).collect()
            };
            crate::widgets::dropdown(f.id("MouseCursor"))
                .selected_text(cursor_name(current))
                .show_with(ui, &mut pick, cursors, |ui, pick| {
                    ui.selectable_value(pick, -1, cursor_name(-1));
                    for (v, n) in CURSORS {
                        ui.selectable_value(pick, v, n);
                    }
                    for n in 0..100 {
                        ui.selectable_value(pick, 93 + 2 * n, format!("Custom {n:02}"));
                    }
                });
            if pick != current {
                f.set_misc(&shown.name, &[("MouseCursor", Value::Int(pick as i32))]);
            }
            ui.end_row();
        }

        if let Some(shown) = f.field("Text bubble", "row:Text bubble") {
            shown.label(ui);
            let what = shown.name.as_str();
            f.mark_mixed_in(ui, "MiscVisuals", &["TextBubbleType", "TextBubbleText"]);
            super::row(ui, |ui| {
                let mode = int("TextBubbleType", 0);
                let mut pick = mode;
                let modes: Vec<i64> = (0..BUBBLE_MODES.len() as i64).collect();
                crate::widgets::dropdown(f.id("TextBubbleType"))
                    .selected_text(BUBBLE_MODES.get(mode as usize).copied().unwrap_or("?"))
                    .show(ui, &mut pick, &modes, |m| BUBBLE_MODES[*m as usize]);
                if pick != mode {
                    f.set_misc(what, &[("TextBubbleType", Value::Int(pick as i32))]);
                }
                if mode != 0 {
                    let current = decode(s.string("TextBubbleText").unwrap_or_default());
                    let id = f.id("TextBubbleText");
                    if let Some(v) = commit_text(f.app, ui, id, &current, false, 200.0) {
                        f.set_misc(what, &[("TextBubbleText", Value::String(encode(&v)))]);
                    }
                    let cur_shown = crate::text::to_editor(&current).0;
                    f.hold_command(ui, id, false, |form, buf| {
                        if buf == cur_shown {
                            return None;
                        }
                        let v = crate::text::with_line_ends(buf, &current);
                        Some(
                            form.misc_command(
                                what,
                                &[("TextBubbleText", Value::String(encode(&v)))],
                            ),
                        )
                    });
                }
            });
            ui.end_row();
        }

        // What shows on mouse-over and Tab: -1 for the game's choice.
        if let Some(shown) = f.field("Shown", "MiscVisuals/UiDiscoverMask") {
            shown.label(ui);
            let what = shown.name.as_str();
            f.mark_mixed_in(ui, "MiscVisuals", &["UiDiscoverMask"]);
            ui.vertical(|ui| {
                let mask = int("UiDiscoverMask", -1);
                let mut default = mask < 0;
                if ui.check_box(&mut default, "As the game decides").changed() {
                    let v = if default { -1 } else { DEFAULT_DISCOVERY };
                    f.set_misc(what, &[("UiDiscoverMask", Value::Int(v as i32))]);
                }
                if !default {
                    ui.horizontal_wrapped(|ui| {
                        for (bit, n) in DISCOVERY {
                            let mut on = mask & bit != 0;
                            if ui.check_box(&mut on, n).changed() {
                                let v = if on { mask | bit } else { mask & !bit };
                                f.set_misc(what, &[("UiDiscoverMask", Value::Int(v as i32))]);
                            }
                        }
                    });
                }
            });
            ui.end_row();
        }

        let Some(shown) = f.field("Visible distance", "MiscVisuals/VisibleDistance") else {
            return;
        };
        shown.label(ui);
        f.mark_mixed_in(ui, "MiscVisuals", &["VisibleDistance"]);
        super::row(ui, |ui| {
            let v = s.float("VisibleDistance").unwrap_or(DEFAULT_DISTANCE);
            if let Some(n) = crate::widgets::drag_number(ui, v, |d| {
                d.range(0.0..=1000.0).speed(0.5).max_decimals(1).suffix(" m")
            }) {
                f.set_misc(&shown.name, &[("VisibleDistance", Value::Float(n))]);
            }
            ui.weak(format!("the game's default is {DEFAULT_DISTANCE} m"));
        });
        ui.end_row();
    });
}

fn set_highlight(f: &mut Form<'_>, what: &str, rgb: [f32; 3]) {
    f.set_misc(
        what,
        &[
            ("HiliteColorR", Value::Float(rgb[0])),
            ("HiliteColorG", Value::Float(rgb[1])),
            ("HiliteColorB", Value::Float(rgb[2])),
        ],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_names() {
        assert_eq!(cursor_name(-1), "Default for the object");
        assert_eq!(cursor_name(25), "Use");
        assert_eq!(cursor_name(26), "Use (pressed)");
        assert_eq!(cursor_name(93), "Custom 00");
        assert_eq!(cursor_name(292), "Custom 99 (pressed)");
        assert_eq!(cursor_name(500), "(500)");
    }
}
