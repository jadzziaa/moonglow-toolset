//! Store Properties (`TdlgStoreEdit`): Basic (name, pricing, stolen
//! goods, gold), Inventory (Aurora's Inventory… dialog), Advanced,
//! Variables, Restrictions (base items the store will not, or will only,
//! buy), Comments.

use egui::Ui;
use mg_edit::{Command, Edit, lists};
use mg_gff::{FieldType, Struct, Value};
use mg_module::palette::BlueprintKind;
use mg_rules::Choice;
use mg_uikit::Controls as _;
use mg_uikit::scrolling::NestedScroll as _;

use super::inventory::{self, Added, Bin, NewPage};
use super::{Form, situated};
use crate::Action;
use crate::widgets::commit_number;

pub(super) const PAGES: [&str; 6] =
    ["Basic", "Inventory", "Advanced", "Variables", "Restrictions", "Comments"];

/// The store's inventory pages as Aurora writes them: (`StoreList` struct
/// id, name).
pub(crate) use mg_rules::rows::STORE_PAGES;

/// The `StoreList` struct id of each baseitems.2da `StorePanel`.
pub(super) const PANEL_PAGE: [u32; 5] = mg_edit::lists::STORE_PANEL_PAGE;

/// The struct id of `WillNotBuy` and `WillOnlyBuy` items.
const BASE_ITEM_ID: u32 = mg_schema::utm::WILL_NOT_BUY.item_id;

pub(super) fn page(f: &mut Form<'_>, ui: &mut Ui, page: &str) {
    match page {
        "Basic" => basic(f, ui),
        "Inventory" => inventory(f, ui),
        "Advanced" => advanced(f, ui),
        "Restrictions" => restrictions(f, ui),
        _ => f.memo(ui, "Comments", "Comment"),
    }
}

/// A price that −1 turns off: a checkbox and the amount. `default` is the
/// value when the field is missing, `on` the amount a check sets.
fn optional_price(
    f: &mut Form<'_>,
    ui: &mut Ui,
    check: &str,
    label: &str,
    what: &str,
    default: i64,
    on: i64,
) {
    let current = f.root.integer(label).unwrap_or(default);
    let mut enabled = current != -1;
    super::row(ui, |ui| {
        f.mark_mixed_inline(ui, &[label]);
        if ui.check_box(&mut enabled, check).changed() {
            f.set_int(check, label, if enabled { on } else { -1 }, FieldType::Int);
        }
        // (The amount under the box where the row has no room beside it.)
        crate::widgets::wrap_for(ui, 64.0);
        ui.add_enabled_ui(current != -1, |ui| {
            if let Some(v) = commit_number(ui, current.max(0), 0..=999_999_999) {
                f.set_int(what, label, v, FieldType::Int);
            }
        });
    });
}

fn basic(f: &mut Form<'_>, ui: &mut Ui) {
    super::form_grid(ui, ("utm-basic", f.key)).spacing([12.0, 6.0]).show(ui, |ui| {
        f.name_and_tag(ui, "LocName");
        crate::widgets::field_label(ui, "Category");
        f.category(ui, BlueprintKind::Store);
        ui.end_row();
        crate::widgets::field_label(ui, "");
        if ui.button("Inventory…").on_hover_text("Edit inventory contents").clicked() {
            f.app.blueprint_pages.insert((f.key, f.path.clone()), "Inventory");
        }
        ui.end_row();
    });
    ui.add_space(crate::widgets::SECTION_GAP);
    crate::widgets::section_heading(ui, "Pricing");
    super::form_grid(ui, ("utm-pricing", f.key)).spacing([12.0, 6.0]).show(ui, |ui| {
        crate::widgets::field_label(ui, "Sell mark up (%)");
        f.spin(ui, "Sell mark up", "MarkUp", 1..=1000);
        ui.end_row();
        crate::widgets::field_label(ui, "Buy mark down (%)");
        f.spin(ui, "Buy mark down", "MarkDown", 0..=100);
        ui.end_row();
        crate::widgets::field_label(ui, "Identify price");
        optional_price(f, ui, "Will identify items", "IdentifyPrice", "Identify price", 100, 100);
        ui.end_row();
    });
    ui.add_space(crate::widgets::SECTION_GAP);
    crate::widgets::section_heading(ui, "Stolen Goods");
    let black_market = f.check(ui, "Buy stolen goods", "BlackMarket");
    super::row(ui, |ui| {
        ui.add_enabled_ui(black_market, |ui| {
            crate::widgets::field_label(ui, "Buy mark down (%)");
            f.spin(ui, "Stolen goods mark down", "BM_MarkDown", 0..=100);
        });
    });
    ui.add_space(crate::widgets::SECTION_GAP);
    crate::widgets::section_heading(ui, "Restrictions");
    super::form_grid(ui, ("utm-limits", f.key)).spacing([12.0, 6.0]).show(ui, |ui| {
        crate::widgets::field_label(ui, "Max buy price");
        optional_price(f, ui, "Has maximum buy price", "MaxBuyPrice", "Max buy price", -1, 100);
        ui.end_row();
        crate::widgets::field_label(ui, "Gold amount");
        optional_price(f, ui, "Has limited gold", "StoreGold", "Store gold", -1, 1000);
        ui.end_row();
    });
}

fn advanced(f: &mut Form<'_>, ui: &mut Ui) {
    super::form_grid(ui, ("utm-advanced", f.key)).spacing([12.0, 6.0]).show(ui, |ui| {
        crate::widgets::field_label(ui, "Blueprint ResRef");
        f.blueprint_resref(ui);
        ui.end_row();
        crate::widgets::field_label(ui, "Variables");
        f.variables(ui);
        ui.end_row();
    });
    f.update_instances(ui);
    ui.separator();
    situated::scripts(f, ui, &[("OnOpenStore", "OnOpenStore"), ("OnStoreClosed", "OnStoreClosed")]);
}

/// Adds items, each to the page its base item belongs on (made where the
/// store has none of that page yet), at the first free place, with
/// `taken` (what took a moved one from where it was) as one step; the
/// struct id of the last one's page.
fn add_items(f: &mut Form<'_>, incoming: inventory::Incoming) -> Option<u32> {
    let inventory::Incoming { adds, taken, pasted } = incoming;
    let base = f.path.clone();
    let pages = f.root.list("StoreList").unwrap_or(&[]).to_vec();
    let mut last = None;
    let bin = |f: &mut Form<'_>, added: &Added| {
        let fit = f.added_fit(added);
        let page = fit.panel.and_then(|p| PANEL_PAGE.get(p as usize).copied()).unwrap_or(1);
        last = Some(page);
        match pages.iter().position(|p| p.id == page) {
            Some(i) => Bin {
                path: base.item("StoreList", i),
                items: pages[i].list("ItemList").unwrap_or(&[]).to_vec(),
                page: None,
            },
            None => Bin {
                path: base.clone(),
                items: Vec::new(),
                page: Some(NewPage {
                    at: base.clone(),
                    list: "StoreList",
                    index: pages.len(),
                    page: Struct::new(page),
                }),
            },
        }
    };
    // (A store's item moved from another keeps its own.)
    let infinite = |item: &mut Struct| {
        if !item.contains("Infinite") {
            item.set("Infinite", Value::Byte(0));
        }
    };
    let what = inventory::adding_name("Add store item", adds.len(), !taken.is_empty(), pasted);
    f.add_items(&what, &adds, taken, bin, infinite);
    last
}

fn inventory(f: &mut Form<'_>, ui: &mut Ui) {
    if f.several() {
        super::inventory_together::page(f, ui, super::inventory_together::Holder::Store);
        return;
    }
    let base = f.path.clone();
    let key = f.key;
    let root = std::mem::replace(&mut f.root, Struct::new(0));
    let pages = root.list("StoreList").unwrap_or(&[]);
    let names = f.blueprint_names(BlueprintKind::Item);
    let shown_id = f.id("utm-page");
    let first = STORE_PAGES
        .iter()
        .map(|(id, _)| *id)
        .find(|id| {
            pages.iter().any(|p| p.id == *id && p.list("ItemList").is_some_and(|l| !l.is_empty()))
        })
        .unwrap_or(0);
    let mut shown: u32 = ui.data(|d| d.get_temp(shown_id)).unwrap_or(first);
    let mut add = None;
    let mut incoming = inventory::Incoming::default();
    let mut edits = Vec::new();
    let mark_up = root.integer("MarkUp").unwrap_or(100).max(0) as u64;
    let mark_down = root.integer("MarkDown").unwrap_or(0).max(0) as u64;
    let columns = f.id("inventory-columns");
    super::inventory::inventory_columns(ui, columns, false, |ui, col| {
        if col == 0 {
            add = f.item_picker(ui, "Add Item");
            return;
        }
        ui.horizontal_wrapped(|ui| {
            for (id, name) in STORE_PAGES {
                let count = pages
                    .iter()
                    .find(|p| p.id == id)
                    .and_then(|p| p.list("ItemList"))
                    .map_or(0, <[Struct]>::len);
                ui.selectable_value(&mut shown, id, format!("{name} ({count})"));
            }
        });
        let Some(index) = pages.iter().position(|p| p.id == shown) else {
            ui.weak("No items on this page.");
            return;
        };
        let path = base.clone().item("StoreList", index);
        let items = pages[index].list("ItemList").unwrap_or(&[]);
        // (Ctrl and Shift select several, to drag, copy or cut together.)
        let chosen_id = egui::Id::unique(("item-rows-selected", key, path.to_string()));
        let selected = inventory::selected_rows(ui, chosen_id, items.len());
        // What the store sells each for and buys it for: its cost at the
        // store's mark up and mark down, as Aurora shows them (a buyer's
        // Appraise is the game's to add).
        let copied = f.app.item_clip.len();
        let game = f.app.game.clone();
        let ctx = ui.ctx().clone();
        let mut row = |_: usize, it: &Struct| {
            let icon = f.entry_icon(&ctx, it);
            let name = f.entry_name(it, &names);
            let name = match f.entry_cost(it) {
                Some(cost) => {
                    let (sells, buys) = (price(cost, mark_up), price(cost, mark_down));
                    format!("{name}  ·  {sells} gp, buys at {buys} gp")
                }
                None => name,
            };
            (icon, name)
        };
        let look = inventory::ItemLook {
            row: &mut row,
            infinite: true,
            selected: &selected,
            also: &[],
            equip: false,
            copied,
            palette: &names,
            game: game.as_deref(),
        };
        let mut out = inventory::item_list(ui, key, &path, items, look);
        // (A move within the page keeps its length: the places selected
        // then hold other items.)
        inventory::select_rows(
            ui,
            chosen_id,
            items.len(),
            (out.clicked, out.plain),
            !out.moved.is_empty(),
        );
        // Pasted, dragged from the palette, or dragged out of another
        // object's inventory: added (to the page its kind goes on).
        let whose = inventory::owner(key, &path);
        incoming = f.list_events(ui, items, &mut out, whose, &path);
        edits = out.edits;
    });
    f.root = root;
    // (A moved item's removal goes with it, as one step; the page shown,
    // the last one's.)
    incoming.adds.extend(add.map(Added::Blueprint));
    if let Some(page) = add_items(f, incoming) {
        shown = page;
    }
    // (One step for each action: edits of one frame under one name, as
    // Space's Infinite on several rows, undo together.)
    let mut steps: Vec<(&str, Vec<Edit>)> = Vec::new();
    for (what, edit) in edits {
        match steps.last_mut() {
            Some((last, step)) if *last == what => step.push(edit),
            _ => steps.push((what, vec![edit])),
        }
    }
    for (what, step) in steps {
        f.app.actions.push(Action::Apply(Command::new(what, step)));
    }
    ui.data_mut(|d| d.insert_temp(shown_id, shown));
}

/// An item's price at a store's mark up or mark down (a percentage of its
/// cost): Aurora's Inventory shows the cost so, rounded down and never
/// less than 1 gp (an item of no cost sells and buys at 1).
pub(crate) fn price(cost: u32, percent: u64) -> u64 {
    (u64::from(cost) * percent / 100).max(1)
}

/// The base items a store can list (those with a store panel), by name.
fn base_items(f: &Form<'_>, ctx: &egui::Context) -> std::sync::Arc<Vec<Choice>> {
    super::kept_for_key(ctx, egui::Id::unique("store-base-items"), &f.app.game_names(), || {
        let Some(game) = f.app.game.as_deref() else { return Default::default() };
        let Ok(table) = game.table("baseitems") else { return Default::default() };
        let named = f.choices("baseitems", Some("Name"), Some("label"));
        let items = (0..table.len())
            .filter(|&row| table.get_int(row, "StorePanel").is_some())
            .map(|row| Choice { row, text: mg_rules::choice_text(&named, row as i64) });
        std::sync::Arc::new(mg_rules::by_name(items.collect()))
    })
}

const RESTRICT_MODES: [(&str, bool); 2] = [
    ("Store will NOT buy the following items", false),
    ("Store will ONLY buy the following items", true),
];

fn restrict_fields(only_buy: bool) -> (&'static str, &'static str) {
    if only_buy { ("WillOnlyBuy", "WillNotBuy") } else { ("WillNotBuy", "WillOnlyBuy") }
}

struct BaseItemsPicker<'a> {
    state_id: egui::Id,
    key: mg_resman::ResKey,
    items: &'a [Choice],
    narrow: bool,
    in_panel_scroll: bool,
}

fn base_items_picker(
    ui: &mut Ui,
    spec: &BaseItemsPicker<'_>,
    filter: &mut String,
    left: &mut Option<i64>,
    skip: impl Fn(i64) -> bool,
) -> Option<i64> {
    let mut add = None;
    ui.vertical(|ui| {
        ui.set_width(super::part_width(spec.narrow, ui, 240.0));
        ui.label("Base items");
        let find = crate::widgets::SearchField::new(spec.state_id.with("bases-find"), filter)
            .hint("Find")
            .show(ui);
        let needle = mg_core::text::Needle::new(filter);
        let area = egui::ScrollArea::vertical()
            .id_salt(("utm-bases", spec.key))
            .max_height(if spec.in_panel_scroll { 220.0 } else { 360.0 })
            .auto_shrink([false, spec.in_panel_scroll]);
        let shown: Vec<_> =
            (spec.items.iter()).filter(|c| !skip(c.row as i64) && needle.finds(&c.text)).collect();
        let names: Vec<&str> = shown.iter().map(|c| c.text.as_str()).collect();
        let at = shown.iter().position(|c| *left == Some(c.row as i64));
        let id = spec.state_id.with(("bases-list", spec.key));
        let picked = crate::list_keys::choice_list(
            ui,
            id,
            "Base items",
            &names,
            at,
            Some(&find.response),
            Some((area, spec.in_panel_scroll)),
        );
        if let Some(c) = picked.to.and_then(|i| shown.get(i)) {
            *left = Some(c.row as i64);
        }
        if let Some(c) = picked.double.and_then(|i| shown.get(i)) {
            add = Some(c.row as i64);
        }
    });
    add
}

fn restrict_button(text: &str) -> egui::Button<'_> {
    egui::Button::new(text).min_size(egui::vec2(90.0, 0.0))
}

fn restrictions(f: &mut Form<'_>, ui: &mut Ui) {
    if f.several() {
        restrictions_together(f, ui);
        return;
    }
    let base = f.path.clone();
    let key = f.key;
    let list = |label: &str| -> Vec<i64> {
        f.root.list(label).unwrap_or(&[]).iter().filter_map(|s| s.integer("BaseItem")).collect()
    };
    let (not_buy, only_buy) = (list("WillNotBuy"), list("WillOnlyBuy"));
    // The mode is the list in use; with both empty, the one last chosen.
    let state_id = f.id("utm-restrict");
    let (mut only, mut filter, mut left, mut right): (bool, String, Option<i64>, Option<i64>) =
        ui.data(|d| d.get_temp(state_id)).unwrap_or_default();
    if !only_buy.is_empty() {
        only = true;
    } else if !not_buy.is_empty() {
        only = false;
    }
    let (label, current) = if only { ("WillOnlyBuy", only_buy) } else { ("WillNotBuy", not_buy) };
    let entries = |rows: &[i64]| -> Value {
        Value::List(
            rows.iter()
                .map(|&r| {
                    let mut s = Struct::new(BASE_ITEM_ID);
                    s.set("BaseItem", Value::Int(r as i32));
                    s
                })
                .collect(),
        )
    };
    let mut set: Option<(&str, Vec<(&str, Value)>)> = None;
    for (text, mode) in RESTRICT_MODES {
        if ui.radio_button(only == mode, text).clicked() && only != mode {
            only = mode;
            if !current.is_empty() {
                // The items move to the other list.
                let (to, from) = restrict_fields(mode);
                set =
                    Some(("Restriction mode", vec![(to, entries(&current)), (from, entries(&[]))]));
            }
        }
    }
    ui.separator();
    let items = base_items(f, ui.ctx());
    let name = |row: i64| mg_rules::choice_text(&items, row);
    let mut add = None;
    let mut remove = None;
    // (Side by side; in a narrow room, the Properties panel's, one over
    // the other, the buttons in a row between.)
    let narrow = super::narrow(ui);
    let in_panel_scroll = super::panel_scroll(ui);
    let picker = BaseItemsPicker { state_id, key, items: &items, narrow, in_panel_scroll };
    super::beside_or_over(ui, |ui| {
        add = base_items_picker(ui, &picker, &mut filter, &mut left, |row| current.contains(&row));
        super::down_or_row(narrow, ui, |ui| {
            if !narrow {
                ui.add_space(48.0);
            }
            if ui.add_enabled(left.is_some(), restrict_button("Add")).clicked() {
                add = left;
            }
            if ui.add_enabled(right.is_some(), restrict_button("Remove")).clicked() {
                remove = right;
            }
            if ui.add_enabled(!current.is_empty(), restrict_button("Remove All")).clicked() {
                set = Some(("Clear restricted items", vec![(label, entries(&[]))]));
            }
        });
        ui.vertical(|ui| {
            // (No wider than the room left: the list, one Tab stop, is
            // as wide as it is laid out.)
            ui.set_width(super::part_width(narrow, ui, 240.0).min(ui.available_width()));
            ui.label("Restricted items");
            let area = egui::ScrollArea::vertical()
                .id_salt(("utm-restricted", key))
                .max_height(if in_panel_scroll { 220.0 } else { 390.0 })
                .auto_shrink([false, in_panel_scroll]);
            let texts: Vec<String> = current.iter().map(|r| name(*r)).collect();
            let names: Vec<&str> = texts.iter().map(String::as_str).collect();
            let at = current.iter().position(|r| right == Some(*r));
            let id = egui::Id::unique(("utm-restricted-list", key));
            let picked = crate::list_keys::choice_list(
                ui,
                id,
                "Restricted items",
                &names,
                at,
                None,
                Some((area, in_panel_scroll)),
            );
            if let Some(r) = picked.to.and_then(|i| current.get(i)) {
                right = Some(*r);
            }
            if let Some(r) = picked.double.and_then(|i| current.get(i)) {
                remove = Some(*r);
            }
        });
    });
    if let Some(row) = add.filter(|r| !current.contains(r)) {
        let mut s = Struct::new(BASE_ITEM_ID);
        s.set("BaseItem", Value::Int(row as i32));
        f.app.actions.push(Action::Apply(Command::new(
            "Add restricted item",
            vec![Edit::insert_item(key, base.clone(), label, current.len(), s)],
        )));
        left = None;
    }
    if let Some(i) = remove.and_then(|row| current.iter().position(|&r| r == row)) {
        f.app.actions.push(Action::Apply(Command::new(
            "Remove restricted item",
            vec![Edit::remove_item(key, base, label, i)],
        )));
        right = None;
    }
    if let Some((what, fields)) = set {
        f.set_fields(what, fields);
    }
    ui.data_mut(|d| d.insert_temp(state_id, (only, filter, left, right)));
}

/// The base item a `WillNotBuy` or `WillOnlyBuy` entry names.
fn base_item(e: &Struct) -> Option<i64> {
    e.integer("BaseItem")
}

/// A `WillNotBuy` or `WillOnlyBuy` entry.
fn restricted(row: i64) -> Struct {
    let mut s = Struct::new(BASE_ITEM_ID);
    s.set("BaseItem", Value::Int(row as i32));
    s
}

/// Which list a store's restrictions are in: `Some(true)` will only buy
/// those, `Some(false)` will not buy them, `None` it has none.
fn mode_of(t: &lists::Target) -> Option<bool> {
    if !t.list("WillOnlyBuy").is_empty() {
        Some(true)
    } else if !t.list("WillNotBuy").is_empty() {
        Some(false)
    } else {
        None
    }
}

/// The Restrictions of several stores edited together: the first one's
/// mode (≠ where others are in the other), and the base items any of them
/// lists in that mode's list, ≠ with how many where some do. Added to
/// each that lacks it, removed from each that has it; a mode clicked
/// moves each store's items to it where they are in the other.
fn restrictions_together(f: &mut Form<'_>, ui: &mut Ui) {
    let key = f.key;
    let targets = f.list_targets();
    let total = targets.len();
    let state_id = f.id("utm-restrict-together");
    let (mut only, mut filter, mut left, mut right): (bool, String, Option<i64>, Option<i64>) =
        ui.data(|d| d.get_temp(state_id)).unwrap_or_default();
    let modes: Vec<Option<bool>> = targets.iter().map(mode_of).collect();
    if let Some(m) = modes[0] {
        only = m;
    }
    let mixed = modes.contains(&Some(true)) && modes.contains(&Some(false));
    let label = if only { "WillOnlyBuy" } else { "WillNotBuy" };
    let merged = lists::merged(&targets, label, base_item);
    let mut change: Option<(&str, lists::Outcome, &str)> = None;
    super::row(ui, |ui| {
        if mixed {
            super::mixed_mark(
                ui,
                "The stores differ here: this shows the first one's. A mode clicked applies to \
                 each.",
            );
        }
        ui.vertical(|ui| {
            for (text, mode) in RESTRICT_MODES {
                if ui.radio_button(only == mode, text).clicked() {
                    only = mode;
                    // Each store whose items are in the other list: moved.
                    let (to, from) = restrict_fields(mode);
                    let mut out = lists::Outcome::default();
                    for (t, m) in targets.iter().zip(&modes) {
                        if *m != Some(!mode) {
                            continue;
                        }
                        for (l, v) in [(to, t.list(from).to_vec()), (from, Vec::new())] {
                            out.edits.push(Edit::SetField {
                                key: t.key,
                                path: t.path.clone(),
                                label: l.into(),
                                value: Some(Value::List(v)),
                            });
                        }
                        out.changed += 1;
                    }
                    change = Some(("Restriction mode", out, "Moved on"));
                }
            }
        });
    });
    ui.separator();
    let items = base_items(f, ui.ctx());
    let name = |row: i64| mg_rules::choice_text(&items, row);
    let (mut add, mut remove, mut give) = (None, None, None);
    let mut clear = false;
    // (Side by side; in a narrow room, the Properties panel's, one over
    // the other, the buttons in a row between.)
    let narrow = super::narrow(ui);
    let in_panel_scroll = super::panel_scroll(ui);
    let picker = BaseItemsPicker { state_id, key, items: &items, narrow, in_panel_scroll };
    super::beside_or_over(ui, |ui| {
        add = base_items_picker(ui, &picker, &mut filter, &mut left, |row| {
            merged.iter().any(|m| m.key == row && m.all(total))
        });
        super::down_or_row(narrow, ui, |ui| {
            if !narrow {
                ui.add_space(48.0);
            }
            if ui.add_enabled(left.is_some(), restrict_button("Add")).clicked() {
                add = left;
            }
            if ui.add_enabled(right.is_some(), restrict_button("Remove")).clicked() {
                remove = right;
            }
            let some = right.filter(|r| merged.iter().any(|m| m.key == *r && !m.all(total)));
            if ui
                .add_enabled(some.is_some(), restrict_button("Give to All"))
                .on_hover_text(super::creature_lists::GIVE_TIP)
                .clicked()
            {
                give = some;
            }
            if ui.add_enabled(!merged.is_empty(), restrict_button("Remove All")).clicked() {
                clear = true;
            }
        });
        ui.vertical(|ui| {
            ui.set_width(super::part_width(narrow, ui, 260.0));
            ui.label("Restricted items");
            // (One Tab stop, the arrows inside.)
            let texts: Vec<String> = merged.iter().map(|m| name(m.key)).collect();
            let names: Vec<&str> = texts.iter().map(String::as_str).collect();
            let at = merged.iter().position(|m| right == Some(m.key));
            let list_id = egui::Id::unique(("utm-restricted-together", key));
            let mut keys = crate::list_keys::ListKeys::begin(
                ui,
                list_id,
                "Restricted items",
                &names,
                at,
                None,
            );
            if let Some(m) = keys.to().and_then(|p| merged.get(p)) {
                right = Some(m.key);
            }
            let out = egui::ScrollArea::vertical()
                .id_salt(("utm-restricted", key))
                .max_height(if in_panel_scroll { 220.0 } else { 390.0 })
                .auto_shrink([false, in_panel_scroll])
                .show_nested(ui, |ui| {
                    mg_uikit::list_rows(ui);
                    for (i, m) in merged.iter().enumerate() {
                        super::row(ui, |ui| {
                            let on = right == Some(m.key);
                            let r = crate::list_keys::grid_row(ui, on, texts[i].as_str());
                            keys.row(ui, &r, on);
                            if r.clicked() {
                                right = Some(m.key);
                            }
                            if r.double_clicked() {
                                remove = Some(m.key);
                            }
                            super::entry_mark(ui, m.having.len(), total);
                        });
                    }
                });
            keys.end(
                ui,
                if in_panel_scroll { crate::list_keys::taken(&out) } else { out.inner_rect },
            );
        });
    });
    if let Some(row) = add.or(give) {
        // (Not to a store in the other mode: its list would be the one
        // its own mode ignores. Its mode clicked brings it in line.)
        let out = lists::add(
            &targets,
            label,
            |e| base_item(e) == Some(row),
            |t| match mode_of(t) {
                Some(m) if m != only => Err(format!(
                    "it {} buy its list (click the mode for it to take this one)",
                    if m { "will only" } else { "will not" }
                )),
                _ => Ok(restricted(row)),
            },
        );
        change = Some(("Add restricted item", out, "Added to"));
        left = None;
    }
    if let Some(row) = remove {
        let out = lists::remove(&targets, label, |e| base_item(e) == Some(row), |_| None);
        change = Some(("Remove restricted item", out, "Taken from"));
        right = None;
    }
    if clear {
        let out = lists::remove(&targets, label, |_| true, |_| None);
        change = Some(("Clear restricted items", out, "Cleared on"));
    }
    if let Some((what, out, done)) = change {
        f.apply_each(what, out, done);
    }
    ui.data_mut(|d| d.insert_temp(state_id, (only, filter, left, right)));
}

#[cfg(test)]
mod tests {
    /// As Aurora's store Inventory showed them (captured 2026-10-29): a
    /// longsword of 30 gp at a mark up of 137 sells at 41, and buys at 10
    /// at a mark down of 35; 50 arrows of no cost, at 1 each way.
    #[test]
    fn prices_are_rounded_down_and_one_gold_at_the_least() {
        assert_eq!(super::price(30, 137), 41);
        assert_eq!(super::price(30, 35), 10);
        assert_eq!(super::price(0, 137), 1);
        assert_eq!(super::price(0, 35), 1);
    }
}
