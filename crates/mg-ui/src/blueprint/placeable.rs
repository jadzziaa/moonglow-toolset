//! Placeable Object Properties (`TdlgPlaceableEdit`): Basic, Inventory
//! (Aurora's Inventory… dialog), Lock, Trap, Scripts, Advanced, Variables,
//! Visuals, Description, Comments.

use egui::Ui;
use mg_gff::{FieldType, Struct};
use mg_module::palette::BlueprintKind;
use mg_uikit::Controls as _;

use super::{Form, inventory, situated};

pub(super) const PAGES: [&str; 10] = [
    "Basic",
    "Inventory",
    "Lock",
    "Trap",
    "Scripts",
    "Advanced",
    "Variables",
    "Visuals",
    "Description",
    "Comments",
];

/// A placeable's initial states (`AnimationState`).
const STATES: [(i64, &str); 6] = [
    (0, "Default"),
    (1, "Open"),
    (2, "Closed"),
    (3, "Destroyed"),
    (4, "Activated"),
    (5, "Deactivated"),
];

pub(super) fn page(f: &mut Form<'_>, ui: &mut Ui, page: &str) {
    match page {
        "Basic" => basic(f, ui),
        "Inventory" => contents(f, ui),
        "Lock" => situated::lock(f, ui),
        "Trap" => situated::trap(f, ui),
        "Scripts" => situated::scripts(
            f,
            ui,
            &[
                ("OnClick", "OnClick"),
                ("OnClose", "OnClosed"),
                ("OnDamaged", "OnDamaged"),
                ("OnDeath", "OnDeath"),
                ("OnDisturbed", "OnInvDisturbed"),
                ("OnHeartbeat", "OnHeartbeat"),
                ("OnLock", "OnLock"),
                ("OnOpen", "OnOpen"),
                ("OnPhysicalAttacked", "OnMeleeAttacked"),
                ("OnSpellCastAt", "OnSpellCastAt"),
                ("OnUnLock", "OnUnlock"),
                ("OnUsed", "OnUsed"),
                ("OnUserDefined", "OnUserDefined"),
            ],
        ),
        "Advanced" => situated::advanced(f, ui, &STATES, advanced),
        "Visuals" => {
            super::tint::section(f, ui);
            super::visuals::page(f, ui, true);
        }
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

fn basic(f: &mut Form<'_>, ui: &mut Ui) {
    let appearances = f.choices("placeables", Some("StrRef"), Some("Label"));
    let appearances = f.appearance_rows(ui.ctx(), mg_rules::ObjectKind::Placeable, &appearances);
    super::form_grid(ui, ("utp-basic", f.key)).spacing([12.0, 6.0]).show(ui, |ui| {
        f.name_and_tag(ui, "LocName");
        f.row(ui, "Appearance type", "Appearance", |f, ui, _| {
            super::row(ui, |ui| {
                f.appearance_choice(ui, "Appearance", &appearances, FieldType::Dword, false);
                f.gallery_button(ui, crate::appearance_gallery::Kind::Placeable);
            });
        });
        f.model_warning(ui, mg_rules::ObjectKind::Placeable);
        if super::scale::row(f, ui) {
            ui.end_row();
        }
        f.row(ui, "Category", "PaletteID", |f, ui, _| f.category(ui, BlueprintKind::Placeable));
        // A static placeable is scenery: it cannot be used or hold items.
        // Ticked, its visual transform goes too, as in Aurora: the game
        // draws a static placeable without one.
        let fixed = match f.field("Static", "Static") {
            Some(_) => {
                crate::widgets::field_label(ui, "");
                let gone = &mg_module::areas::VISUAL_TRANSFORM_FIELDS;
                let fixed = f.check_taking(ui, "Static", "Static", gone);
                ui.end_row();
                fixed
            }
            None => f.int("Static") != 0,
        };
        f.check_row_if(ui, !fixed, "Useable", "Useable");
        let has = f.check_row_if(ui, !fixed, "Has inventory", "HasInventory");
        // (Inventory… on a row of its own, as the boards draw it.)
        crate::widgets::field_label(ui, "");
        ui.vertical(|ui| {
            let button = ui
                .add_enabled(has, egui::Button::new("Inventory…"))
                .on_hover_text("Edit inventory contents");
            if button.clicked() {
                f.app.blueprint_pages.insert((f.key, f.path.clone()), "Inventory");
            }
            // The game keeps an inventory on a placeable players can't use
            // (engine_ee_fields.rs): scripts reach it, players don't.
            if has && !fixed && f.int("Useable") == 0 {
                ui.weak("not Useable: only scripts reach it");
            }
        });
        ui.end_row();
        situated::durability(f, ui);
        ui.label("");
        situated::preview_button(f, ui);
        ui.end_row();
    });
    super::scale::note(f, ui);
}

/// The Advanced page's own rows: Treasure Model (the body bag left when
/// it is destroyed), with an inventory; and Illumination.
fn advanced(f: &mut Form<'_>, ui: &mut Ui) {
    let bags = f.choices("bodybag", Some("Name"), Some("LABEL"));
    let has = f.int("HasInventory") != 0;
    if let Some(shown) = f.field("Treasure model", "BodyBag") {
        ui.add_enabled_ui(has, |ui| shown.label(ui));
        ui.add_enabled_ui(has, |ui| f.choice(ui, &shown.name, "BodyBag", &bags, FieldType::Byte));
        ui.end_row();
    }
    illumination(f, ui);
}

/// Whether its light is on (`LightState`, read by the game and not shown
/// by Aurora: `mg_rules::placeables`). Without the field it is on, and
/// the field is written only when the builder changes it. It can be set
/// whatever the appearance (Jasperre's report): one without a light
/// (placeables.2da `LightColor`) isn't lit by the game, but its row may
/// gain one later, and a placeable unlit on purpose stays so. It turns off
/// the appearance's light only; the model's own light nodes stay on, as
/// they do in the game (`model_light_uniforms` in `client_render.rs`).
fn illumination(f: &mut Form<'_>, ui: &mut Ui) {
    use mg_rules::placeables::{LIGHT_STATE, has_light, illuminated};
    let appearance = f.int("Appearance");
    let lit = f.app.game.as_deref().is_some_and(|g| has_light(g, appearance));
    let Some(shown) = f.field("Illuminated", LIGHT_STATE) else { return };
    crate::widgets::field_label(ui, "");
    f.mark_mixed(ui, LIGHT_STATE);
    let mut on = illuminated(&f.root);
    let r = ui.check_box(&mut on, shown.name.as_str());
    let r = if let Some(tip) = &shown.tip {
        r.on_hover_text(tip)
    } else if lit {
        r.on_hover_text(
            "Whether the placeable's light (placeables.2da LightColor) is on when the game loads it",
        )
    } else {
        r.on_hover_text("Its appearance has no light, so this is kept for when its row gains one")
    };
    if r.changed() {
        f.set_int(&shown.name, LIGHT_STATE, i64::from(on), FieldType::Byte);
    }
    ui.end_row();
}

/// The items the placeable holds.
fn contents(f: &mut Form<'_>, ui: &mut Ui) {
    let base = f.path.clone();
    // (The page is the list, titled by the project's name for it.)
    f.known("ItemList");
    // (Several: those without an inventory are left, and said.)
    if f.several() {
        super::inventory_together::page(f, ui, super::inventory_together::Holder::Placeable);
        return;
    }
    if f.int("HasInventory") == 0 {
        ui.weak("The placeable has no inventory (Basic › Has inventory).");
        return;
    }
    let key = f.key;
    let root = std::mem::replace(&mut f.root, mg_gff::Struct::new(0));
    let items = root.list("ItemList").unwrap_or(&[]);
    let names = f.blueprint_names(BlueprintKind::Item);
    let mut add = None;
    let mut incoming = inventory::Incoming::default();
    let mut edits = Vec::new();
    // (Ctrl and Shift select several, to drag, copy or cut together.)
    let chosen_id = egui::Id::unique(("item-rows-selected", key, base.to_string()));
    let selected = inventory::selected_rows(ui, chosen_id, items.len());
    let columns = f.id("inventory-columns");
    super::inventory::inventory_columns(ui, columns, false, |ui, col| {
        if col == 0 {
            add = f.item_picker(ui, "Add Item");
            return;
        }
        let ctx = ui.ctx().clone();
        let copied = f.app.item_clip.len();
        let game = f.app.game.clone();
        let mut row = |_: usize, it: &Struct| (f.entry_icon(&ctx, it), f.entry_name(it, &names));
        let look = inventory::ItemLook {
            row: &mut row,
            infinite: false,
            selected: &selected,
            also: &[],
            equip: false,
            copied,
            palette: &names,
            game: game.as_deref(),
        };
        let mut out = inventory::item_list(ui, key, &base, items, look);
        // Pasted, dragged from the palette, or dragged out of another
        // object's inventory: added here.
        let whose = inventory::owner(key, &base);
        // (A move within the list keeps its length: the places selected
        // then hold other items.)
        inventory::select_rows(
            ui,
            chosen_id,
            items.len(),
            (out.clicked, out.plain),
            !out.moved.is_empty(),
        );
        incoming = f.list_events(ui, items, &mut out, whose, &base);
        edits = out.edits;
    });
    f.root = root;
    incoming.adds.extend(add.map(inventory::Added::Blueprint));
    let items = match incoming.adds.is_empty() {
        true => Vec::new(),
        false => f.root.list("ItemList").unwrap_or(&[]).to_vec(),
    };
    f.apply_list(&base, &items, incoming, edits);
}
