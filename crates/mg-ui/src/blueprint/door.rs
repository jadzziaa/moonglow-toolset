//! Door Properties (`TdlgDoorEdit`): Basic, Lock, Trap, Area Transition,
//! Scripts, Advanced, Variables, Visuals, Description, Comments.

use egui::Ui;
use mg_gff::FieldType;
use mg_module::palette::BlueprintKind;
use mg_rules::{Choice, ChoiceColumns};

use super::{Form, situated};

pub(super) const PAGES: [&str; 10] = [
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

/// A door's initial states (`AnimationState`).
const STATES: [(i64, &str); 2] = [(0, "Closed"), (1, "Open")];

pub(super) fn page(f: &mut Form<'_>, ui: &mut Ui, page: &str) {
    match page {
        "Basic" => basic(f, ui),
        "Lock" => situated::lock(f, ui),
        "Trap" => situated::trap(f, ui),
        "Area Transition" => situated::transition(f, ui),
        "Scripts" => situated::scripts(
            f,
            ui,
            &[
                ("OnAreaTransitionClick", "OnClick"),
                ("OnClose", "OnClosed"),
                ("OnDamaged", "OnDamaged"),
                ("OnDeath", "OnDeath"),
                ("OnFailToOpen", "OnFailToOpen"),
                ("OnHeartbeat", "OnHeartbeat"),
                ("OnLock", "OnLock"),
                ("OnOpen", "OnOpen"),
                ("OnPhysicalAttacked", "OnMeleeAttacked"),
                ("OnSpellCastAt", "OnSpellCastAt"),
                ("OnUnLock", "OnUnlock"),
                ("OnUserDefined", "OnUserDefined"),
            ],
        ),
        "Advanced" => situated::advanced(f, ui, &STATES, |_, _| {}),
        "Visuals" => super::visuals::page(f, ui, true),
        "Description" => {
            if let Some(shown) = f.field("Description", "Description") {
                f.locstring_memo(ui, &shown.name, "Description");
            }
        }
        _ => {
            if let Some(shown) = f.field("Comments", "Comment") {
                f.memo(ui, &shown.name, "Comment");
            }
        }
    }
}

/// Tileset doors (doortypes.2da; row 0 is the generic door): the name and
/// the tileset.
/// (Made once for the table's rows, and kept: not every frame.)
fn door_types(f: &Form<'_>, ui: &Ui) -> std::sync::Arc<Vec<Choice>> {
    let Some(game) = f.app.game.as_deref() else { return Default::default() };
    let Ok(table) = game.table("doortypes") else { return Default::default() };
    let columns = ChoiceColumns { name: Some("StringRefGame"), label: Some("Label") };
    let Ok(names) = game.choice_list("doortypes", columns) else { return Default::default() };
    super::kept_for(ui.ctx(), egui::Id::unique("door-types"), &names, &(), || {
        let named = names.iter().map(|c| {
            let tileset = table.get(c.row, "TileSet").filter(|t| *t != "****");
            match tileset {
                Some(t) => Choice { row: c.row, text: format!("{} ({t})", c.text) },
                None => c.clone(),
            }
        });
        std::sync::Arc::new(named.collect())
    })
}

/// The Generic Appearance list's rows (genericdoors.2da's), those with no
/// model left out while the Appearance Gallery's Hide rows with no model is
/// on, the door's own kept ([`crate::appearance_gallery::shown_rows`]).
fn generic_doors(f: &Form<'_>, ui: &Ui) -> std::sync::Arc<Vec<Choice>> {
    let all = f.choices("genericdoors", Some("Name"), Some("Label"));
    let current = f.int(mg_rules::rows::generic_door_field(&f.root));
    let object = |row: usize| {
        let mut object = mg_gff::Struct::new(0);
        object.set("Appearance", mg_gff::Value::Int(0));
        object.set("GenericType_New", mg_gff::Value::Int(row as i32));
        Some((mg_rules::ObjectKind::Door, object))
    };
    let ids = (egui::Id::unique("generic-doors-without"), f.id("generic-doors-shown"));
    crate::appearance_gallery::shown_rows(f.app, ui.ctx(), ids, &all, [Some(current), None], object)
        .0
}

fn basic(f: &mut Form<'_>, ui: &mut Ui) {
    let types = door_types(f, ui);
    let types = f.appearance_rows(ui.ctx(), mg_rules::ObjectKind::Door, &types);
    let generic = generic_doors(f, ui);
    super::form_grid(ui, ("utd-basic", f.key)).spacing([12.0, 6.0]).show(ui, |ui| {
        f.name_and_tag(ui, "LocName");
        // (Each door's picture beside the row the pointer rests on; the
        // generic door's, the generic appearance chosen below.)
        let current = f.int(mg_rules::rows::generic_door_field(&f.root));
        f.row(ui, "Appearance type", "Appearance", |f, ui, name| {
            let mut shown =
                |app: &mut _, ui: &mut Ui, row| super::door_type_picture(app, ui, row, current);
            f.pictured_choice(
                ui,
                (name, "Appearance"),
                &types,
                (FieldType::Dword, false),
                &mut shown,
            );
        });
        // The generic door's model (EE: GenericType_New; the old byte field
        // follows it where the blueprint has one, and is hidden or named
        // with it).
        f.row(ui, "Generic appearance", "GenericType_New", |f, ui, name| {
            // (Gallery… under the list where the row is short of both: a
            // narrow form, a column of pages side by side, M4's U10.)
            let under = super::narrow(ui) || super::room_right(ui) < GENERIC_ROW;
            f.mark_mixed(ui, mg_rules::rows::generic_door_field(&f.root));
            ui.add_enabled_ui(f.int("Appearance") == 0, |ui| {
                let picks = f.picks();
                let app = &mut *f.app;
                let mut shown = |ui: &mut Ui, row| super::generic_door_picture(app, ui, row);
                let list = situated::pick_list(picks, "generic", &generic, current, 220.0);
                if let Some(v) = list.about(&mut shown).show(ui) {
                    let mut fields = vec![("GenericType_New", v, FieldType::Dword)];
                    if f.root.get("GenericType").is_some() && v <= 255 {
                        fields.push(("GenericType", v, FieldType::Byte));
                    }
                    f.set_many(name, &fields);
                }
            });
            // (Under the list in a narrow room: beside it, it was past the
            // Properties panel's edge.)
            if under {
                ui.end_row();
                ui.label("");
            }
            f.gallery_button(ui, crate::appearance_gallery::Kind::Door);
        });
        f.model_warning(ui, mg_rules::ObjectKind::Door);
        f.row(ui, "Category", "PaletteID", |f, ui, _| f.category(ui, BlueprintKind::Door));
        situated::durability(f, ui);
        ui.label("");
        situated::preview_button(f, ui);
        ui.end_row();
    });
}

/// The width of the generic appearance's list and Gallery… beside it.
const GENERIC_ROW: f32 = 450.0;
