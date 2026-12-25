//! Waypoint Properties (`TdlgWaypointEdit`): Basic, Advanced, Variables,
//! Description, Comments.

use egui::Ui;
use mg_module::palette::BlueprintKind;

use super::Form;
use crate::Moonglow;
use crate::appearance_gallery::Kind;

pub(super) const PAGES: [&str; 5] = ["Basic", "Advanced", "Variables", "Description", "Comments"];

pub(super) fn page(f: &mut Form<'_>, ui: &mut Ui, page: &str) {
    match page {
        "Basic" => basic(f, ui),
        "Advanced" => advanced(f, ui),
        "Description" => f.locstring_memo(ui, "Description", "Description"),
        _ => f.memo(ui, "Comments", "Comment"),
    }
}

fn basic(f: &mut Form<'_>, ui: &mut Ui) {
    super::form_grid(ui, ("utw-basic", f.key)).spacing([12.0, 6.0]).show(ui, |ui| {
        f.name_and_tag(ui, "LocalizedName");
        crate::widgets::field_label(ui, "Category");
        f.category(ui, BlueprintKind::Waypoint);
        ui.end_row();
        f.row(ui, "Appearance type", "Appearance", |f, ui, _| {
            let current = f.int("Appearance");
            let id = f.id("Appearance");
            let mixed = f.differs("Appearance");
            if mixed {
                f.paint_mixed(ui, "Appearance");
            }
            super::row(ui, |ui| {
                if let Some(row) = waypoint_appearance(f.app, ui, id, current, mixed) {
                    f.set("Appearance", "Appearance", mg_gff::Value::Byte(row));
                }
                f.gallery_button(ui, Kind::Waypoint);
            });
        });
        f.model_warning(ui, mg_rules::ObjectKind::Waypoint);
    });
}

/// Properties and the Waypoint Wizard share the same flags and filter.
pub(crate) fn waypoint_appearance(
    app: &mut Moonglow,
    ui: &mut Ui,
    id: egui::Id,
    current: i64,
    mixed: bool,
) -> Option<u8> {
    let kind = Kind::Waypoint;
    let all = app.game.as_deref().and_then(|g| kind.choices(ui.ctx(), g)).unwrap_or_default();
    let choices =
        super::appearance_list(app, ui.ctx(), id.with("shown"), kind.object(), &all, current);
    let mut show = |ui: &mut Ui, row| {
        super::model_picture(app, ui, ("waypoint", "RESREF"), row, super::Pictured::Resource);
    };
    let row = crate::widgets::row_choice(id, &choices, current)
        .name("Appearance")
        .filterable()
        .width(super::fit(ui, 220.0))
        .about(&mut show)
        .show_group(ui, mixed)?;
    u8::try_from(row).ok()
}

fn advanced(f: &mut Form<'_>, ui: &mut Ui) {
    let has_note = f.check(ui, "Waypoint contains a map note", "HasMapNote");
    ui.add_enabled_ui(has_note, |ui| {
        f.check(ui, "Map note enabled", "MapNoteEnabled");
        super::row(ui, |ui| {
            crate::widgets::field_label(ui, "Map note text");
            f.locstring(ui, "Map note", "MapNote");
        });
    });
    ui.separator();
    super::form_grid(ui, ("utw-advanced", f.key)).spacing([12.0, 6.0]).show(ui, |ui| {
        crate::widgets::field_label(ui, "Blueprint ResRef");
        f.blueprint_resref(ui);
        ui.end_row();
        crate::widgets::field_label(ui, "Variables");
        f.variables(ui);
        ui.end_row();
    });
}
