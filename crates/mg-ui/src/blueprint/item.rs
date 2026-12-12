//! Item Properties (`TdlgItemEdit`): General (name, costs, the base item's
//! statistics), Appearance (by the base item's model type: one model,
//! three weapon parts, or armor parts and colors), Properties (the item
//! properties its base item offers, with their parameters: Aurora's
//! `TdlgPropEdit` inline), Variables, Visuals, Description, Comments.
//!
//! Every change also stores the item's recomputed `Cost` (in the same
//! undoable command), as Aurora does on OK.

use mg_uikit::scrolling::NestedScroll as _;
use std::sync::Arc;

use egui::Ui;
use mg_core::ResType;
use mg_edit::{Command, Edit, lists};
use mg_gff::{FieldType, Struct, Value};
use mg_module::palette::BlueprintKind;
use mg_rules::items::{ItemProperty, ItemValue, PropertyType, part_number, wide_label};
use mg_rules::{Choice, GameData};

use super::Form;
use crate::widgets::spin_number;
use crate::{Action, Moonglow};

pub(super) const PAGES: [&str; 7] =
    ["General", "Appearance", "Properties", "Variables", "Visuals", "Description", "Comments"];

/// The width of a part's choice: a number, "Model 12", "7 (AC 5)".
const PART_WIDTH: f32 = 110.0;

pub(super) fn page(f: &mut Form<'_>, ui: &mut Ui, page: &str) {
    match page {
        "General" => general(f, ui),
        "Appearance" => with_game(f, |f, game| appearance(f, ui, game)),
        "Properties" => with_game(f, |f, game| properties(f, ui, game)),
        "Visuals" => super::visuals::page(f, ui, true),
        "Description" => description(f, ui),
        _ => f.memo(ui, "Comments", "Comment"),
    }
}

/// After a command: the `Cost` of each item it changed, recomputed, as part
/// of the same command.
pub(crate) fn refresh_costs(
    app: &mut Moonglow,
    objects: Vec<(mg_resman::ResKey, mg_edit::GffPath)>,
) {
    let (Some(ws), Some(game)) = (app.ws.as_mut(), app.game.as_deref()) else { return };
    let mut edits = Vec::new();
    for (key, path) in objects {
        let Ok(g) = ws.doc(&key) else { continue };
        let Some(item) = path.get(&g.root) else { continue };
        let cost = game.item_cost(&ItemValue::from_gff(item));
        if item.integer("Cost") != Some(i64::from(cost)) {
            edits.push(Edit::SetField {
                key,
                path,
                label: "Cost".into(),
                value: Some(super::integer(item.get("Cost"), cost.into(), FieldType::Dword)),
            });
        }
    }
    if !edits.is_empty()
        && let Err(e) = ws.amend(edits)
    {
        app.log.error(e.to_string());
    }
}

/// Runs `body` with the game data beside the form (the pages that use it
/// throughout change the item through the form, which needs the app). The
/// app keeps its own hold on it: the model shown in the page reads it.
fn with_game(f: &mut Form<'_>, body: impl FnOnce(&mut Form<'_>, &GameData)) {
    let Some(game) = f.app.game.clone() else { return };
    body(f, &game);
}

fn base_row(f: &Form<'_>) -> usize {
    f.int("BaseItem").max(0) as usize
}

/// Whether an item of base item `row` looks different on a woman: armor,
/// cloaks and the items the game has an icon of for each.
fn worn_by_either(game: &GameData, row: usize) -> bool {
    let Ok(t) = game.table("baseitems") else { return false };
    t.get_int(row, "ModelType") == Some(3)
        || t.get(row, "ItemClass").is_some_and(|c| c.eq_ignore_ascii_case("cloak"))
        || t.get_int(row, "GenderSpecific") == Some(1)
}

/// Whether an item of base item `row` is drawn on a body: armor and
/// cloaks, which the race and the phenotype change too.
fn worn_on_a_body(game: &GameData, row: usize) -> bool {
    game.table("baseitems").is_ok_and(|t| {
        t.get_int(row, "ModelType") == Some(3)
            || t.get(row, "ItemClass").is_some_and(|c| c.eq_ignore_ascii_case("cloak"))
    })
}

/// Whose body the item is shown on: armor and cloaks on the one chosen,
/// another item on a human's, a woman's where it looks different on one.
fn wearer(f: &Form<'_>) -> mg_preview::Wearer {
    match f.app.game.as_deref().is_some_and(|g| worn_on_a_body(g, base_row(f))) {
        true => f.app.wearer(),
        false => mg_preview::Wearer::human(on_woman(f)),
    }
}

/// What the Appearance page says under Shown on where the item names
/// models the game has not for the body shown: which, and nothing of what
/// the game draws in their place.
fn missing_said(game: &GameData, item: &Struct, wearer: &mg_preview::Wearer) -> Option<String> {
    let mut named: Vec<String> = Vec::new();
    for m in mg_preview::missing_models(game, item, wearer) {
        if m.as_a_man_s {
            return Some(format!("No model of cloak {} made for a woman: a man's shown", m.number));
        }
        let part = PART_PIECES.iter().position(|pieces| pieces.contains(&m.piece));
        // (A part's right and left of one list are said once.)
        let name = part.map_or("cloak".into(), |i| ARMOR_TITLES[i].to_lowercase());
        let name = format!("{name} {}", m.number);
        if !named.contains(&name) {
            named.push(name);
        }
    }
    (!named.is_empty()).then(|| format!("No model made for this body: {}", named.join(", ")))
}

/// Whether the item is shown on a woman (Options › General, or the
/// Appearance page's Shown on): where it looks different on one.
fn on_woman(f: &Form<'_>) -> bool {
    f.app.settings.armor_on_woman
        && f.app.game.as_deref().is_some_and(|g| worn_by_either(g, base_row(f)))
}

/// The base item's statistics as Aurora shows them: (label, value).
pub(super) fn statistics(game: &GameData, item: &Struct) -> Vec<(&'static str, String)> {
    let Ok(t) = game.table("baseitems") else { return Vec::new() };
    let row = item.integer("BaseItem").unwrap_or(0).max(0) as usize;
    let value = ItemValue::from_gff(item);
    let cost = game.item_cost(&value);
    let mut out = vec![("Total cost", cost.to_string())];
    let armor = game.is_armor(value.base_item);
    let ac = armor.then(|| game.armor_class(value.torso));
    let armor_table = game.table("armor").ok();
    let armor_cell = |col: &str| {
        let t = armor_table.as_ref()?;
        t.get_int(ac? as usize, col)
    };
    let tenths = if armor { armor_cell("WEIGHT") } else { t.get_int(row, "TenthLBS") };
    if let Some(w) = tenths {
        out.push(("Base Weight", format!("{:.1} lbs", w as f32 / 10.0)));
    }
    if let (Some(n), Some(d)) = (t.get_int(row, "NumDice"), t.get_int(row, "DieToRoll"))
        && n > 0
    {
        out.push(("Damage", format!("{n}d{d}")));
        let threat = t.get_int(row, "CritThreat").unwrap_or(1).max(1);
        let range = if threat == 1 { "20".to_string() } else { format!("{}-20", 21 - threat) };
        let mult = t.get_int(row, "CritHitMult").unwrap_or(2);
        out.push(("Critical", format!("{range} / x{mult}")));
        let kind = match t.get_int(row, "WeaponType") {
            Some(1) => "Piercing",
            Some(2) => "Bludgeoning",
            Some(3) => "Slashing",
            Some(4) => "Piercing and Slashing",
            Some(5) => "Bludgeoning and Piercing",
            _ => "",
        };
        if !kind.is_empty() {
            out.push(("Damage type", kind.to_string()));
        }
    }
    if let Some(ac) = ac {
        out.push(("Armor Class", ac.to_string()));
        if let Some(v) = armor_cell("ACCHECK") {
            out.push(("Armor Check Penalty", v.to_string()));
        }
        if let Some(v) = armor_cell("ARCANEFAILURE%") {
            out.push(("Arcane Spell Failure", format!("{v}%")));
        }
        if let Some(v) = armor_cell("DEXBONUS") {
            out.push(("Max dex bonus", if ac == 0 { "-".to_string() } else { v.to_string() }));
        }
    } else if let Some(ac) = t.get_int(row, "BaseAC").filter(|&ac| ac > 0) {
        out.push(("Armor Class", ac.to_string()));
    }
    // The level (itemvalue.2da) and Lore (skillvsitemcost.2da) its value asks
    // for: the first row whose limit it fits.
    let first_fit = |table: &str, col: &str| {
        let t = game.table(table).ok()?;
        (0..t.len())
            .find(|&r| t.get_int(r, col).is_some_and(|max| i64::from(max) >= i64::from(cost)))
    };
    if let Some(r) = first_fit("itemvalue", "MAXSINGLEITEMVALUE") {
        out.push(("Required level", (r + 1).to_string()));
    }
    if let Some(r) = first_fit("skillvsitemcost", "DeviceCostMax") {
        out.push(("Required lore", r.to_string()));
    }
    out
}

fn general(f: &mut Form<'_>, ui: &mut Ui) {
    let (base_name, stacking) = f
        .app
        .game
        .as_ref()
        .and_then(|g| {
            let t = g.table("baseitems").ok()?;
            let row = base_row(f);
            let rows = mg_rules::rows::RowTable {
                table: "baseitems",
                name: Some("Name"),
                label: Some("label"),
            };
            let name = g.row_name(&rows, row as i64)?;
            Some((name, t.get_int(row, "Stacking").unwrap_or(1).max(1)))
        })
        .unwrap_or_else(|| (format!("({})", f.int("BaseItem")), 1));
    mg_uikit::form::FormColumns::new(f.id("uti-general")).show(ui, 2, |ui, col| {
        if col == 0 {
            super::form_grid(ui, ("uti-general", f.key)).spacing([12.0, 6.0]).show(ui, |ui| {
                crate::widgets::field_label(ui, "Item name");
                f.locstring(ui, "Name", "LocalizedName");
                ui.end_row();
                crate::widgets::field_label(ui, "Tag");
                f.tag(ui, "Tag", "Tag");
                ui.end_row();
                crate::widgets::field_label(ui, "Blueprint ResRef");
                f.blueprint_resref(ui);
                ui.end_row();
                crate::widgets::field_label(ui, "Base type name");
                ui.label(&base_name);
                ui.end_row();
                f.model_warning(ui, mg_rules::ObjectKind::Item);
                crate::widgets::field_label(ui, "Category");
                f.category(ui, BlueprintKind::Item);
                ui.end_row();
                // Past the base item's stack size, as Aurora doesn't
                // allow: the game keeps the stack whole
                // (engine_ee_fields.rs).
                crate::widgets::field_label(ui, "Stack size");
                super::row(ui, |ui| {
                    f.spin(ui, "Stack size", "StackSize", 1..=65_535);
                    if f.int("StackSize") > i64::from(stacking) {
                        ui.weak(format!("more than the base item's {stacking}"));
                    }
                });
                ui.end_row();
                // The game reads at most 250 (engine_ee_fields.rs).
                crate::widgets::field_label(ui, "Charges");
                f.spin(ui, "Charges", "Charges", 0..=250);
                ui.end_row();
                crate::widgets::field_label(ui, "Additional cost");
                f.spin(ui, "Additional cost", "AddCost", 0..=999_999_999);
                ui.end_row();
                crate::widgets::field_label(ui, "");
                super::row(ui, |ui| {
                    f.check(ui, "Plot item", "Plot");
                    f.check(ui, "Stolen", "Stolen");
                });
                ui.end_row();
                crate::widgets::field_label(ui, "");
                super::situated::preview_button(f, ui);
                ui.end_row();
            });
        } else {
            super::form_grid(ui, ("uti-stats", f.key)).spacing([12.0, 4.0]).show(ui, |ui| {
                for (label, value) in
                    f.app.game.as_deref().map(|g| statistics(g, &f.root)).unwrap_or_default()
                {
                    crate::widgets::field_label(ui, label);
                    ui.strong(value);
                    ui.end_row();
                }
            });
        }
    });
}

/// The number a model or icon `name` is numbered with after `prefix`, as
/// the game names them (`{prefix}{n:03}`): three digits, and from 1000 on
/// four or five (EE's part numbers past 255, in the WORD twins).
fn number_after(name: &str, prefix: &str) -> Option<u16> {
    let rest = name.strip_prefix(prefix)?;
    let named = rest.len() == 3 || (rest.len() > 3 && !rest.starts_with('0'));
    if !named || !rest.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    rest.parse().ok()
}

/// The numbers `nnn` for which a model `{prefix}{nnn:03}` exists, kept
/// for the load order `load_order` ([`crate::Moonglow::load_order`]: a
/// part added to a hak or the override is listed once the resources are
/// read again): an item's parts, and a part-based creature's body parts
/// (`pmh0_chest`).
pub(super) fn model_numbers(
    ui: &Ui,
    game: &GameData,
    load_order: u64,
    prefix: &str,
) -> Arc<Vec<u16>> {
    let id = egui::Id::unique(("model-numbers", prefix));
    super::kept_for_load_order(ui, load_order, id, || {
        Arc::new(numbered(game, &[ResType::MDL], prefix))
    })
}

/// The numbers `nnn` for which the game data has a resource
/// `{prefix}{nnn:03}` of one of `types`, in order, each once.
///
/// (The layers' names looked through once, for all of `types`, those of
/// another start passed over unread: listed whole, type by type, the
/// install's and a world's haks' 135,000 textures took 45 ms.)
fn numbered(game: &GameData, types: &[ResType], prefix: &str) -> Vec<u16> {
    let start = prefix.as_bytes();
    let mut v: Vec<u16> = (game.resman.layers().iter())
        .flat_map(|l| l.container.keys())
        .filter(|k| types.contains(&k.restype))
        .filter(|k| k.resref.as_bytes().starts_with(start))
        .filter_map(|k| number_after(&k.resref.to_string(), prefix))
        .collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// The numbers a composite item's part can have: those it has a model
/// for, and those it has an icon for (a potion has one model whatever its
/// parts, and its icons alone tell them apart: with models only, its
/// lists were empty).
fn part_numbers(ui: &Ui, game: &GameData, load_order: u64, prefix: &str) -> Arc<Vec<u16>> {
    let models = model_numbers(ui, game, load_order, prefix);
    let icons = icon_numbers(ui, game, load_order, prefix);
    if icons.is_empty() {
        return models;
    }
    let mut all: Vec<u16> = models.iter().chain(icons.iter()).copied().collect();
    all.sort_unstable();
    all.dedup();
    Arc::new(all)
}

/// The numbers `nnn` for which an inventory icon `i{prefix}{nnn:03}` exists
/// (TGA, DDS or PLT), kept as [`model_numbers`] are: what Aurora offers
/// simple and layered items ("the icon determines availability",
/// nwn.wiki's baseitems.2da).
fn icon_numbers(ui: &Ui, game: &GameData, load_order: u64, prefix: &str) -> Arc<Vec<u16>> {
    let id = egui::Id::unique(("icon-numbers", prefix));
    super::kept_for_load_order(ui, load_order, id, || {
        let types = [ResType::TGA, ResType::DDS, ResType::PLT];
        Arc::new(numbered(game, &types, &format!("i{prefix}")))
    })
}

/// Sets a model or body part number: the BYTE field and its EE twin (an
/// item's, a creature's body part's).
pub(super) fn set_part(f: &mut Form<'_>, what: &str, labels: &[&str], v: i64) {
    let mut fields = Vec::new();
    for label in labels {
        fields.push((label.to_string(), v.min(255), FieldType::Byte));
        fields.push((wide_label(label), v, FieldType::Word));
    }
    let fields: Vec<(&str, i64, FieldType)> =
        fields.iter().map(|(l, v, t)| (l.as_str(), *v, *t)).collect();
    f.set_many(what, &fields);
}

/// A part number chosen among `numbers` (shown as `text(n)`), the
/// choices made once for them (a base item's thousand icons were each
/// given a name every frame).
fn part_choice(
    f: &mut Form<'_>,
    ui: &mut Ui,
    what: &str,
    labels: &[&str],
    numbers: &Arc<Vec<u16>>,
    text: impl Fn(u16) -> String,
) {
    let id = egui::Id::unique(("uti-part-choices", f.key, labels[0]));
    let choices = super::kept_for(ui.ctx(), id, numbers, &(), || {
        Arc::new(
            numbers.iter().map(|&n| Choice { row: n as usize, text: text(n) }).collect::<Vec<_>>(),
        )
    });
    pick_part(f, ui, what, labels, &choices);
}

/// A part number chosen among `choices`, set in `labels` (and their EE
/// twins); beside the row the pointer rests on, the item with that part.
/// The mouse wheel over the list, closed, steps through them too.
fn pick_part(f: &mut Form<'_>, ui: &mut Ui, what: &str, labels: &[&str], choices: &[Choice]) {
    let current = part_number(&f.root, labels[0]).unwrap_or(0);
    f.mark_mixed(ui, labels[0]);
    if let Some(v) = pictured(f, ui, (what, choices, current), (labels, &|row| row), (true, None)) {
        set_part(f, what, labels, v);
    }
}

/// A list (named `name`, of `choices`, at `current`) of an item's model or
/// part, set in `labels`, in its numbers' order, the mouse wheel stepping
/// through it where `wheel`; the item's picture as it would be with the
/// part `part(row)` beside the row the pointer rests on (on a woman where
/// the page shows it on one), made as the palette's are and kept. The row
/// chosen.
fn pictured<'c>(
    f: &mut Form<'_>,
    ui: &mut Ui,
    (name, choices, current): (&str, &'c [Choice], i64),
    (labels, part): (&[&str], &dyn Fn(i64) -> i64),
    (wheel, spoken): (bool, Option<&'c str>),
) -> Option<i64> {
    let wearer = wearer(f);
    let picks = f.picks();
    let (app, root) = (&mut *f.app, &f.root);
    // (An armor's part: that part alone too.)
    let pieces = (ARMOR_PARTS.iter().chain(&LOWER_PARTS))
        .position(|(_, fields, _)| fields[0] == labels[0])
        .map(|i| PART_PIECES[i]);
    let mut shown = move |ui: &mut Ui, row: usize| {
        let n = part(row as i64).clamp(0, i64::from(u16::MAX)) as u16;
        let item = labels.iter().fold(root.clone(), |item, label| with_model(&item, label, n));
        super::item_part_picture(app, ui, &item, wearer, pieces);
    };
    let list = super::situated::pick_list(picks, name, choices, current, PART_WIDTH).ordered();
    let list = if wheel { list.wheel() } else { list };
    // (Named where the label beside it names the field before it: a
    // composite part's color, beside its model.)
    let list = match spoken {
        Some(spoken) => list.name(spoken),
        None => list,
    };
    list.about(&mut shown).show(ui)
}

/// A composite item's parts: (name, field, the letter in its models' names).
const COMPOSITE_PARTS: [(&str, &str, &str); 3] =
    [("Top", "ModelPart3", "t"), ("Middle", "ModelPart2", "m"), ("Bottom", "ModelPart1", "b")];

/// The armor's parts: (label, fields, parts table).
const ARMOR_PARTS: [(&str, &[&str], &str); 13] = [
    ("Neck", &["ArmorPart_Neck"], "parts_neck"),
    ("Torso", &["ArmorPart_Torso"], "parts_chest"),
    ("Belt", &["ArmorPart_Belt"], "parts_belt"),
    ("Pelvis", &["ArmorPart_Pelvis"], "parts_pelvis"),
    ("Right shoulder", &["ArmorPart_RShoul"], "parts_shoulder"),
    ("Left shoulder", &["ArmorPart_LShoul"], "parts_shoulder"),
    ("Right bicep", &["ArmorPart_RBicep"], "parts_bicep"),
    ("Left bicep", &["ArmorPart_LBicep"], "parts_bicep"),
    ("Right forearm", &["ArmorPart_RFArm"], "parts_forearm"),
    ("Left forearm", &["ArmorPart_LFArm"], "parts_forearm"),
    ("Right hand", &["ArmorPart_RHand"], "parts_hand"),
    ("Left hand", &["ArmorPart_LHand"], "parts_hand"),
    ("Thighs", &["ArmorPart_LThigh", "ArmorPart_RThigh"], "parts_legs"),
];

/// Parts both legs share below the knee, and the robe.
const LOWER_PARTS: [(&str, &[&str], &str); 3] = [
    ("Shins", &["ArmorPart_LShin", "ArmorPart_RShin"], "parts_shin"),
    ("Feet", &["ArmorPart_LFoot", "ArmorPart_RFoot"], "parts_foot"),
    ("Robe", &["ArmorPart_Robe"], "parts_robe"),
];

const ARMOR_TITLES: [&str; 16] = [
    "Neck",
    "Torso",
    "Belt",
    "Pelvis",
    "Right Shoulder",
    "Left Shoulder",
    "Right Bicep",
    "Left Bicep",
    "Right Forearm",
    "Left Forearm",
    "Right Hand",
    "Left Hand",
    "Thighs",
    "Shins",
    "Feet",
    "Robe",
];

fn colors(f: &mut Form<'_>, ui: &mut Ui, game: &GameData) {
    egui::Grid::new(("uti-colors", f.key)).num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
        // The colors of layered items and armor, and their palettes.
        for (i, channel) in mg_rules::items::ArmorChannel::ALL.into_iter().enumerate() {
            let (text, label, palette) = (channel.name(), channel.field(), channel.palette());
            crate::widgets::field_label(ui, text);
            f.palette_color(ui, game, text, label, palette);
            if i % 2 == 1 {
                ui.end_row();
            }
        }
    });
}

/// An armor's parts' own colors (EE; Aurora has no such page): a part to
/// choose, and for each channel its color or the armor's.
fn part_colors(f: &mut Form<'_>, ui: &mut Ui, game: &GameData) {
    use mg_rules::items::{
        ARMOR_PARTS as PARTS, ArmorChannel, armor_part_color, armor_part_color_label,
    };
    let own = |f: &Form<'_>, part: usize| {
        ArmorChannel::ALL.iter().any(|&c| armor_part_color(&f.root, part, c).is_some())
    };
    let id = f.id("uti-part-colors");
    let mut part: usize = ui.data(|d| d.get_temp(id)).unwrap_or(7);
    super::row(ui, |ui| {
        crate::widgets::field_label(ui, "Part colors");
        // (A part with colors of its own is marked.)
        let name = |f: &Form<'_>, p: usize| {
            if own(f, p) { format!("{} *", PARTS[p].1) } else { PARTS[p].1.to_string() }
        };
        let parts: Vec<usize> = (0..PARTS.len()).collect();
        crate::widgets::dropdown(id).selected_text(name(f, part)).show(
            ui,
            &mut part,
            &parts,
            |p| name(f, *p),
        );
    })
    .response
    .on_hover_text("Parts without a color of their own take the armor's (*: has its own)");
    ui.data_mut(|d| d.insert_temp(id, part));
    super::form_grid(ui, ("uti-part-colors", f.key)).spacing([12.0, 6.0]).show(ui, |ui| {
        for channel in ArmorChannel::ALL {
            let palette = channel.palette();
            let what = format!("{} {}", PARTS[part].1, channel.name());
            let label = armor_part_color_label(part, channel);
            let color = armor_part_color(&f.root, part, channel);
            ui.label(channel.name());
            super::row(ui, |ui| {
                f.mark_mixed(ui, &label);
                // Without one of its own: the armor's, as it shows.
                let shown = color.unwrap_or(f.int(channel.field()).clamp(0, 255) as u8);
                let text = color.is_none().then_some("Default");
                // (Not 255: that is none of its own.)
                let palette = (palette, 254);
                if let Some(v) = f.palette_pick(ui, game, &what, &label, palette, shown, text)
                    && Some(v) != color
                {
                    f.set(&what, &label, Value::Byte(v));
                }
                let reset = ui
                    .add_enabled(color.is_some(), egui::Button::new("Reset").small())
                    .on_hover_text("Use the armor's color");
                reset.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Reset {what}"))
                });
                if reset.clicked() {
                    f.set_opt(&what, &label, None);
                }
            });
            ui.end_row();
        }
    });
}

/// The item with another model number (and its EE twin, where it has one
/// or the number needs one).
fn with_model(item: &Struct, label: &str, n: u16) -> Struct {
    let mut s = item.clone();
    let keep_wide = s.get(&wide_label(label)).is_some();
    set_model_in_place(&mut s, label, n, keep_wide);
    s
}

fn set_model_in_place(s: &mut Struct, label: &str, n: u16, keep_wide: bool) {
    s.set(label, Value::Byte(n.min(255) as u8));
    let wide = wide_label(label);
    if n > 255 || keep_wide {
        s.set(&wide, Value::Word(n));
    } else {
        s.remove(&wide);
    }
}

/// An item's icon layers (the game lent to the page).
fn icon(f: &mut Form<'_>, ui: &Ui, game: &GameData, item: &Struct) -> Vec<crate::images::Picture> {
    // (As a woman's inventory shows it, where the page shows it on one.)
    let female = f.app.settings.armor_on_woman;
    let mut loader = crate::images::Loader {
        pictures: &mut f.app.pictures,
        palettes: &mut f.app.palettes,
        ws: f.app.ws.as_ref(),
        game,
    };
    loader.item_icon_on(ui.ctx(), item, female)
}

/// One part of a composite item's icon alone (see
/// [`crate::images::Loader::item_icon_part`]).
fn part_icon(
    f: &mut Form<'_>,
    ui: &Ui,
    game: &GameData,
    item: &Struct,
    part: (&str, &str),
) -> Option<crate::images::Picture> {
    let mut loader = crate::images::Loader {
        pictures: &mut f.app.pictures,
        palettes: &mut f.app.palettes,
        ws: f.app.ws.as_ref(),
        game,
    };
    loader.item_icon_part(ui.ctx(), item, part)
}

/// Aurora's icon grid: the icon of each model number, a click chooses it.
/// Every icon stands in a cell of the largest one's size drawn yet (the
/// owner's ruling of 26 November), at most `ICON_GRID_TALL` of whole lines
/// in sight: a line out of sight is skipped whole, nothing of it made (a
/// base item with a thousand icons had them all read and drawn at once,
/// then each given its room one by one every frame).
/// A picture grid's cell `at`: a Tab stop only if it is the one chosen
/// (`on`), the one the arrows went to, or the first where none is shown.
fn pick_sense(on: bool, at: usize, any_on: bool, refocus: Option<usize>) -> egui::Sense {
    if on || refocus == Some(at) || (at == 0 && !any_on) {
        egui::Sense::click()
    } else {
        egui::Sense::CLICK
    }
}

fn icon_grid(f: &mut Form<'_>, ui: &mut Ui, game: &GameData, numbers: &[u16]) {
    let label = "ModelPart1";
    let current = part_number(&f.root, label).unwrap_or(0);
    f.mark_mixed_inline(ui, &[label]);
    let id = egui::Id::unique(("uti-icons", f.key, label));
    // (The cell kept for these numbers: another base item's icons start
    // anew.)
    let numbers_key = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        numbers.hash(&mut h);
        h.finish()
    };
    let cell_id = id.with("cell");
    let kept = ui.data(|d| d.get_temp::<(u64, egui::Vec2)>(cell_id));
    let cell = kept.filter(|(k, _)| *k == numbers_key).map_or(ICON_CELL_FIRST, |(_, c)| c);
    let gap = ui.spacing().item_spacing;
    let step = cell + gap;
    let lines_tall = ((ICON_GRID_TALL + gap.y) / step.y).floor().max(1.0);
    let mut largest = cell;
    let mut chosen = None;
    // (One Tab stop, the icon chosen: the arrows go through the others.)
    let focus_id = id.with("focus");
    let refocus: Option<usize> = ui.data_mut(|d| d.remove_temp(focus_id));
    let current_shown = numbers.iter().any(|&n| i64::from(n) == current);
    let mut stepped = None;
    let scroll = egui::ScrollArea::vertical().max_height(lines_tall * step.y - gap.y).id_salt(id);
    scroll.show_nested(ui, |ui| {
        let per = (((ui.available_width() + gap.x) / step.x).floor() as usize).max(1);
        let lines = numbers.len().div_ceil(per);
        let size = egui::vec2(ui.available_width(), (lines as f32 * step.y - gap.y).max(0.0));
        let (grid, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let clip = ui.clip_rect();
        let first = ((clip.top() - grid.top()) / step.y).floor().max(0.0) as usize;
        let last = (((clip.bottom() - grid.top()) / step.y).ceil().max(0.0) as usize).min(lines);
        // (The icon chosen and the one the arrows went to are drawn out of
        // sight too: the grid's Tab stop, and the one to scroll to; where
        // the icon chosen is none of these numbers, the first, the Tab
        // stop then.)
        let chosen_at = numbers.iter().position(|&n| i64::from(n) == current);
        let shown = first * per..(last * per).min(numbers.len());
        let stop = chosen_at.or(Some(0));
        let extra = [stop, refocus].into_iter().flatten();
        let extra: Vec<usize> =
            extra.filter(|i| *i < numbers.len() && !shown.contains(i)).collect();
        for i in shown.chain(extra) {
            let n = numbers[i];
            let (line, column) = (i / per, i % per);
            let at = grid.min + egui::vec2(column as f32 * step.x, line as f32 * step.y);
            let rect = egui::Rect::from_min_size(at, cell);
            let layout = egui::Layout::centered_and_justified(egui::Direction::TopDown);
            let mut ui =
                ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(layout).id_salt(n));
            let item = with_model(&f.root, label, n);
            let alt = format!("Appearance {n}");
            let layers = icon(f, &ui, game, &item);
            let sense = pick_sense(i64::from(n) == current, i, current_shown, refocus);
            let r =
                crate::images::stacked_drawn(&mut ui, &layers, (1.0, CHOICE_TALLEST), &alt, sense)
                    .on_hover_text(alt);
            if refocus == Some(i) {
                r.request_focus();
                r.scroll_to_me(None);
            }
            // (The arrows step one icon either way, along the lines.)
            stepped = stepped.or(crate::widgets::grid_arrow_pick(&ui, &r, i, numbers.len(), 1));
            largest = largest.max(r.rect.size());
            if i64::from(n) == current {
                let stroke = egui::Stroke::new(1.0, mg_uikit::tokens(ui.ctx()).accent);
                ui.painter().rect_stroke(rect, 2.0, stroke, egui::StrokeKind::Inside);
            }
            if r.clicked() {
                chosen = Some(n);
            }
        }
    });
    if let Some(i) = stepped {
        chosen = Some(numbers[i]);
        ui.data_mut(|d| d.insert_temp(focus_id, i));
    }
    if kept != Some((numbers_key, largest)) {
        ui.data_mut(|d| d.insert_temp(cell_id, (numbers_key, largest)));
        ui.ctx().request_repaint();
    }
    if let Some(n) = chosen.filter(|&n| i64::from(n) != current) {
        set_part(f, "Appearance", &[label], i64::from(n));
    }
}

/// The most room a whole item's icon grid takes, in whole lines of its
/// cells.
const ICON_GRID_TALL: f32 = 220.0;

/// A whole item's icon cell before any icon is drawn: one inventory slot.
const ICON_CELL_FIRST: egui::Vec2 = egui::vec2(32.0, 32.0);

/// The largest a composite item's part is drawn among its choices: a
/// great sword's blade is 190 points in its icon, and three lists of those
/// are more than a window.
const PART_TALLEST: f32 = 96.0;

/// The tallest the page's icon is drawn (half as large again as it is, a
/// great sword's 285 points), and a model's among its choices: a hak's
/// icon may be any size.
const ICON_TALLEST: f32 = 300.0;
const CHOICE_TALLEST: f32 = 128.0;

/// A composite item's part `label` (named `what`, `letter` in its icons'
/// names) as each of `numbers`, in a grid at most `height` tall: that part
/// alone and no more room than it fills (the icon is the whole item's
/// size, most of it empty). A click chooses the part.
fn part_grid(
    f: &mut Form<'_>,
    ui: &mut Ui,
    game: &GameData,
    numbers: &[u16],
    (what, label): (&str, &str),
    letter: &str,
    height: f32,
) {
    let current = part_number(&f.root, label).unwrap_or(0);
    f.mark_mixed_inline(ui, &[label]);
    let mut chosen = None;
    let id = ("uti-icons", f.key, label);
    // As tall as whole rows of icons (their height as last drawn), so the
    // tips of the next row don't show under the last one in view.
    let row_id = egui::Id::unique(id).with("row");
    let gap = ui.spacing().item_spacing.y;
    let height = match ui.data(|d| d.get_temp::<f32>(row_id)).filter(|h| *h > 0.0) {
        Some(row) => {
            let rows = ((height + gap) / (row + gap)).floor().max(1.0);
            rows * (row + gap) - gap
        }
        None => height,
    };
    let mut tallest: f32 = 0.0;
    // (A choice out of sight takes its room, and nothing of it is made:
    // the item was copied for each every frame. A part alone is as large
    // as it was when last drawn.)
    let sizes_id = egui::Id::unique(id).with("sizes");
    type Sizes = std::collections::HashMap<u16, egui::Vec2>;
    let mut sizes: Sizes = ui.data(|d| d.get_temp(sizes_id)).unwrap_or_default();
    let mut learned = false;
    // (One Tab stop, the part chosen: the arrows go through the others.)
    let focus_id = egui::Id::unique(id).with("focus");
    let refocus: Option<usize> = ui.data_mut(|d| d.remove_temp(focus_id));
    let current_shown = numbers.iter().any(|&n| i64::from(n) == current);
    let mut stepped = None;
    egui::ScrollArea::vertical().max_height(height).id_salt(id).show_nested(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            for (i, &n) in numbers.iter().enumerate() {
                if let Some(size) = sizes.get(&n).copied() {
                    // (In this line of them or, this one full, the next.)
                    let top = ui.cursor().min.y;
                    let lines = egui::Rect::from_x_y_ranges(
                        ui.max_rect().x_range(),
                        top..=top + tallest.max(size.y) + gap + size.y,
                    );
                    if !ui.is_rect_visible(lines) && refocus != Some(i) {
                        // (The part chosen keeps the grid's Tab stop out of
                        // sight too.)
                        let sense = pick_sense(i64::from(n) == current, i, current_shown, None);
                        let stop = if sense == egui::Sense::click() {
                            sense
                        } else {
                            egui::Sense::hover()
                        };
                        let (_, r) = ui.allocate_exact_size(size, stop);
                        if r.gained_focus() {
                            r.scroll_to_me(None);
                        }
                        tallest = tallest.max(size.y);
                        continue;
                    }
                }
                let item = with_model(&f.root, label, n);
                let alt = format!("{what} {n}");
                let sense = pick_sense(i64::from(n) == current, i, current_shown, refocus);
                let r = match part_icon(f, ui, game, &item, (label, letter)) {
                    Some(p) => crate::images::cropped(ui, &p, PART_TALLEST, &alt, sense),
                    // A part with a model and no icon: its number.
                    None => {
                        let text = egui::RichText::new(n.to_string()).weak();
                        let r = ui.add(egui::Label::new(text).sense(sense));
                        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &alt));
                        r
                    }
                }
                .on_hover_text(alt);
                tallest = tallest.max(r.rect.height());
                if sizes.insert(n, r.rect.size()) != Some(r.rect.size()) {
                    learned = true;
                }
                if i64::from(n) == current {
                    let stroke = egui::Stroke::new(1.0, mg_uikit::tokens(ui.ctx()).accent);
                    // (Within the icon's own room: outside it, the grid's
                    // edge cut the top of the first row's off.)
                    ui.painter().rect_stroke(r.rect, 2.0, stroke, egui::StrokeKind::Inside);
                }
                if r.clicked() {
                    chosen = Some(n);
                }
                if refocus == Some(i) {
                    r.request_focus();
                    r.scroll_to_me(None);
                }
                // (In a wrapped row: the arrows step one part either way.)
                stepped = stepped.or(crate::widgets::grid_arrow_pick(ui, &r, i, numbers.len(), 1));
            }
        });
    });
    if let Some(i) = stepped {
        chosen = Some(numbers[i]);
        ui.data_mut(|d| d.insert_temp(focus_id, i));
    }
    if learned {
        ui.data_mut(|d| d.insert_temp(sizes_id, sizes));
    }
    if ui.data(|d| d.get_temp::<f32>(row_id)) != Some(tallest) {
        ui.data_mut(|d| d.insert_temp(row_id, tallest));
        ui.ctx().request_repaint();
    }
    if let Some(n) = chosen.filter(|&n| i64::from(n) != current) {
        set_part(f, what, &[label], i64::from(n));
    }
}

/// `beside`: the model is shown beside these fields (a wide window). In a
/// narrower one it is shown here, to the right of the icon.
/// Each armor part's models' names (its pieces: [`mg_preview::armor_part`]),
/// in the order of [`ARMOR_PARTS`] and [`LOWER_PARTS`].
const PART_PIECES: [&[&str]; 16] = [
    &["neck"],
    &["chest"],
    &["belt"],
    &["pelvis"],
    &["shor"],
    &["shol"],
    &["bicepr"],
    &["bicepl"],
    &["forer"],
    &["forel"],
    &["handr"],
    &["handl"],
    &["legl", "legr"],
    &["shinl", "shinr"],
    &["footl", "footr"],
    &["robe"],
];

/// The choices of an armor part (`table`, its parts_*.2da): its rows with
/// an armor class, a torso's with it said, and 0 as well, which most of
/// the game's tables leave out: no part, so the wearer's own shows there,
/// as in the game (a builder's report).
fn armor_part_choices(
    ctx: &egui::Context,
    load_order: u64,
    game: &GameData,
    table: &'static str,
) -> Arc<Vec<Choice>> {
    super::kept_for_key(ctx, egui::Id::unique(("armor-part-choices", table)), &load_order, || {
        let t = game.table(table).ok();
        let numbers: Vec<u16> = t.as_ref().map_or_else(Vec::new, |t| {
            (0..t.len()).filter(|&r| t.get(r, "ACBONUS").is_some()).map(|r| r as u16).collect()
        });
        let ac_of =
            |n: u16| t.as_ref().and_then(|t| t.get_float(n as usize, "ACBONUS")).unwrap_or(0.0);
        let built = if table == "parts_chest" {
            super::situated::part_choices(&numbers, |n| format!("{n} (AC {})", ac_of(n).round()))
        } else {
            super::situated::part_choices(&numbers, |n| n.to_string())
        };
        Arc::new(built)
    })
}

/// The pictures of an armor's part, each of its models alone (as the body
/// the page shows wears it, in the armor's colors): the part chosen above
/// them, a click gives the armor that one. Only the rows in sight are
/// made.
fn armor_part_gallery(f: &mut Form<'_>, ui: &mut Ui, game: &GameData) {
    const SIDE: f32 = 96.0;
    let id = f.id("uti-part-gallery");
    let all: Vec<&(&str, &[&str], &str)> = ARMOR_PARTS.iter().chain(&LOWER_PARTS).collect();
    let mut at: usize = ui.data(|d| d.get_temp(id)).unwrap_or(1).min(all.len() - 1);
    // (The Pickers board's flat toggles, the one shown in the accent fill.)
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(4.0, 3.0);
        crate::widgets::field_label(ui, "Pictures of");
        for (i, title) in ARMOR_TITLES.iter().enumerate() {
            // (On, the kit's toggle in the accent fill; off, flat, still
            // said as a toggle that is off.)
            let look = match at == i {
                true => mg_uikit::ButtonLook::Toggle,
                false => mg_uikit::ButtonLook::Flat,
            };
            let r = ui.add(mg_uikit::KitButton::new(None, *title).toggle(at == i).look(look));
            let on = at == i;
            r.widget_info(move || egui::WidgetInfo::selected(egui::Role::Button, true, on, *title));
            if r.clicked() {
                at = i;
            }
        }
    });
    ui.data_mut(|d| d.insert_temp(id, at));
    let &(text, labels, table) = all[at];
    let choices = armor_part_choices(ui.ctx(), f.app.load_order, game, table);
    let current = part_number(&f.root, labels[0]).unwrap_or(0);
    let (wearer, pieces) = (wearer(f), PART_PIECES[at]);
    // (Its number as the name, a torso's armor class the detail under it:
    // the board's "23" over "AC 8".)
    let detailed = table == "parts_chest";
    let label = mg_uikit::gallery::label_height(false, 1, detailed);
    let tall = SIDE + label;
    let (mut keys, mut chosen) = (Vec::new(), None);
    let in_sight =
        ui.is_rect_visible(ui.available_rect_before_wrap().with_max_y(ui.cursor().top() + tall));
    let here = choices.iter().position(|c| c.row as i64 == current);
    let keys_allowed = !crate::shell::keys_blocked(ui.ctx());
    let grid = mg_uikit::gallery::GalleryGrid::new(id.with(("pictures", at)), choices.len(), SIDE)
        .label(label)
        .cursor(here)
        .keys_allowed(keys_allowed)
        .name(format!("Pictures of {text}"));
    // (Two rows high, from the grid's own layout in the room it gets: the
    // cells grow with the page, and a height from SIDE cut the second
    // row's "AC N" on a wide one. Two rows wherever it is on the page:
    // low on a long page, the room left in the page's view was all egui
    // gave it, 64 high.)
    // (The room the grid gets in the scroll: its width in sight, as
    // `GalleryGrid::show` takes it. Its bar decided by the count, not by
    // egui's state: a bar shown only where needed took the room that made
    // the cells smaller, two rows then fitted, the bar went, the cells grew
    // past the height, and it came back each frame. All in two rows at the
    // whole room: no bar; else the bar's room taken off, still more than
    // two rows with fewer columns.)
    let seen = ui.clip_rect().right() - ui.cursor().left();
    let whole = ui.available_width().min(seen).max(1.0);
    let full = grid.layout(whole);
    let fits = choices.len() <= 2 * full.columns;
    let layout = match fits {
        true => full,
        false => grid.layout((whole - ui.spacing().scroll.allocated_width()).max(1.0)),
    };
    // (And the room the grid takes above them for a selected ring.)
    let high = mg_uikit::gallery::RING_ROOM + 2.0 * layout.cell.y + layout.gap.y;
    // Opened at the part the armor has (once for each part, once it is in
    // sight: scrolled out of it, the offset was not kept; and again where
    // the page's width changes its columns, the offset being another row).
    let placed = id.with(("placed", at, layout.columns));
    let bar = match fits {
        true => egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
        false => egui::scroll_area::ScrollBarVisibility::AlwaysVisible,
    };
    let area = egui::ScrollArea::vertical()
        .id_salt(id.with(at))
        .scroll_bar_visibility(bar)
        .max_height(high)
        .min_scrolled_height(high)
        .auto_shrink([false, true]);
    let mut slim = mg_preview::ItemLook::from_uti(&f.root).to_uti(0);
    let had_wide: [bool; 2] = [
        labels.first().is_some_and(|l| slim.get(&wide_label(l)).is_some()),
        labels.get(1).is_some_and(|l| slim.get(&wide_label(l)).is_some()),
    ];
    let shown = area.show_nested(ui, |ui| {
        let mut key_of = |f: &mut Form<'_>, n: u16| {
            for (j, l) in labels.iter().enumerate() {
                set_model_in_place(&mut slim, l, n, had_wide[j]);
            }
            f.app.thumbnails.item_part(&slim, wearer, Some(pieces))
        };
        let out = grid.show(ui, |ui, i, rect, tile, r, cell| {
            let c = &choices[i];
            let n = c.row as u16;
            let key = key_of(f, n);
            let made = f.app.thumbnails.made(key);
            let number = n.to_string();
            let detail = (c.text.split_once(" (").map(|(_, d)| d.trim_end_matches(')')))
                .filter(|_| detailed);
            mg_uikit::gallery::GalleryCell::new(&number, crate::widgets::cell_picture(made))
                .said(&c.text)
                .detail(detail)
                .lines(1)
                .kind(mg_uikit::Icon::Item)
                .selected(i64::from(n) == current)
                .paint(ui, rect, tile, cell, r);
            if r.clone().on_hover_text(format!("{text} {}", c.text)).clicked() {
                chosen = Some(n);
            }
        });
        // (Enter or Space on the keys' picture: its click.)
        if let Some(i) = out.activated {
            chosen = Some(choices[i].row as u16);
        }
        keys.extend(out.ahead.clone().map(|i| key_of(f, choices[i].row as u16)));
        out
    });
    if in_sight && !ui.data(|d| d.get_temp::<bool>(placed).unwrap_or(false)) {
        let done = match here {
            Some(at) => crate::widgets::open_gallery_at(ui.ctx(), &shown, &shown.inner, at),
            None => true,
        };
        ui.data_mut(|d| d.insert_temp(placed, done));
    }
    f.app.thumbnails.show(keys);
    if let Some(n) = chosen.filter(|&n| i64::from(n) != current) {
        set_part(f, text, labels, i64::from(n));
    }
}

fn appearance(f: &mut Form<'_>, ui: &mut Ui, game: &GameData) {
    let Ok(t) = game.table("baseitems") else { return };
    let row = base_row(f);
    let class = t.get(row, "ItemClass").unwrap_or_default().to_ascii_lowercase();
    // The item's inventory icon, as it is now. (Its model is the Preview
    // panel's, M4's U11.)
    let root = f.root.clone();
    let layers = icon(f, ui, game, &root);
    crate::images::stacked_drawn(ui, &layers, (1.5, ICON_TALLEST), "Icon", egui::Sense::click());
    // Who wears it in the model and the icon shown: armor, cloaks and the
    // items the game has an icon of for each have a man's and a woman's.
    // (Options › General has the choice too, kept: inventories and the
    // palette show the icons and models so.)
    let kind = t.get_int(row, "ModelType").unwrap_or(0);
    if worn_by_either(game, row) {
        super::row(ui, |ui| {
            crate::widgets::field_label(ui, "Shown on");
            let on = &mut f.app.settings.armor_on_woman;
            ui.selectable_value(on, false, "Male");
            ui.selectable_value(on, true, "Female");
        })
        .response
        .on_hover_text("The body the item is shown on, here, in inventories and in the palette");
    }
    if worn_on_a_body(game, row) {
        super::row(ui, |ui| {
            crate::widgets::field_label(ui, "Race");
            let s = &mut f.app.settings;
            let kept = (&mut s.armor_race, &mut s.armor_phenotype);
            crate::worn::body_lists(ui, game, s.armor_on_woman, kept);
        });
        if let Some(said) = missing_said(game, &f.root, &wearer(f)) {
            ui.add(egui::Label::new(egui::RichText::new(said).weak()).wrap());
        }
    }
    if super::scale::offered(f) {
        super::row(ui, |ui| _ = super::scale::row(f, ui));
        super::scale::note(f, ui);
    }
    let load_order = f.app.load_order;
    match kind {
        // Composite: bottom, middle, top, each a shape and a colour (the
        // number's tens and units).
        2 => {
            egui::Grid::new(("uti-parts", f.key)).num_columns(3).spacing([12.0, 6.0]).show(
                ui,
                |ui| {
                    for (text, label, part) in COMPOSITE_PARTS {
                        let numbers =
                            part_numbers(ui, game, load_order, &format!("{class}_{part}_"));
                        let current = part_number(&f.root, label).unwrap_or(0);
                        let (shape, color) = (current / 10, current % 10);
                        let mut shapes: Vec<u16> = numbers.iter().map(|n| n / 10).collect();
                        shapes.dedup();
                        let shape_numbers: Vec<u16> = shapes.iter().map(|s| s * 10).collect();
                        crate::widgets::field_label(ui, text);
                        f.mark_mixed(ui, label);
                        let shape_choices: Vec<Choice> = shape_numbers
                            .iter()
                            .map(|&n| Choice {
                                row: (n / 10) as usize,
                                text: format!("Model {}", n / 10),
                            })
                            .collect();
                        // Keep the colour where the new shape has it.
                        let with_shape = |s: i64| {
                            let v = s * 10 + color;
                            if numbers.contains(&(v as u16)) {
                                v
                            } else {
                                numbers
                                    .iter()
                                    .find(|&&n| i64::from(n / 10) == s)
                                    .map_or(v, |&n| n.into())
                            }
                        };
                        let list = (&*format!("{label}-shape"), &shape_choices[..], shape);
                        if let Some(s) =
                            pictured(f, ui, list, (&[label], &with_shape), (false, None))
                        {
                            set_part(f, text, &[label], with_shape(s));
                        }
                        let color_choices: Vec<Choice> = numbers
                            .iter()
                            .filter(|&&n| i64::from(n / 10) == shape)
                            .map(|&n| Choice {
                                row: (n % 10) as usize,
                                text: format!("Color {}", n % 10),
                            })
                            .collect();
                        let list = (&*format!("{label}-color"), &color_choices[..], color);
                        let with_color = |c: i64| shape * 10 + c;
                        let spoken = format!("{text} color");
                        let named = (false, Some(spoken.as_str()));
                        if let Some(c) = pictured(f, ui, list, (&[label], &with_color), named) {
                            set_part(f, text, &[label], with_color(c));
                        }
                        ui.end_row();
                    }
                },
            );
            // Each part's shapes and colors as pictures: the item as it
            // would be with each, a click chooses it.
            for (text, label, part) in COMPOSITE_PARTS {
                let numbers = part_numbers(ui, game, load_order, &format!("{class}_{part}_"));
                if numbers.len() < 2 {
                    continue;
                }
                ui.separator();
                crate::widgets::field_label(ui, text);
                part_grid(f, ui, game, &numbers, (text, label), part, 150.0);
            }
        }
        // Armor: a part per body part (parts_*.2da), the robe and colours.
        3 => {
            ui.columns(2, |cols| {
                for (col, parts) in [(0, &ARMOR_PARTS[..]), (1, &LOWER_PARTS[..])] {
                    let ui = &mut cols[col];
                    super::form_grid(ui, ("uti-armor", f.key, col)).spacing([12.0, 4.0]).show(
                        ui,
                        |ui| {
                            for (text, labels, table) in parts {
                                crate::widgets::field_label(ui, *text);
                                let choices =
                                    armor_part_choices(ui.ctx(), f.app.load_order, game, table);
                                pick_part(f, ui, text, labels, &choices);
                                ui.end_row();
                            }
                        },
                    );
                }
                colors(f, &mut cols[1], game);
                cols[1].separator();
                part_colors(f, &mut cols[1], game);
            });
            ui.separator();
            armor_part_gallery(f, ui, game);
        }
        // Simple and layered: one model (layered ones take colours).
        kind => {
            let prefix = if class == "cloak" { String::new() } else { format!("{class}_") };
            // The numbers to choose from: a cloak's are cloakmodel.2da's
            // rows, another item's those it has icons for.
            let numbers: Arc<Vec<u16>> = if prefix.is_empty() {
                Arc::new(
                    game.table("cloakmodel")
                        .map(|t| {
                            (0..t.len())
                                .filter(|&r| t.get(r, "LABEL").is_some())
                                .map(|r| r as u16)
                                .collect()
                        })
                        .unwrap_or_default(),
                )
            } else {
                icon_numbers(ui, game, load_order, &prefix)
            };
            super::row(ui, |ui| {
                crate::widgets::field_label(ui, "Appearance");
                part_choice(f, ui, "Appearance", &["ModelPart1"], &numbers, |n| n.to_string());
            });
            icon_grid(f, ui, game, &numbers);
            if kind == 1 {
                ui.separator();
                colors(f, ui, game);
            }
        }
    }
    ui.separator();
    super::situated::preview_button(f, ui);
}

/// An assigned property as the Properties page lists it: the property,
/// and how many of the items edited together have it so (its type,
/// subtype and value).
struct Assigned {
    p: ItemProperty,
    having: usize,
}

/// The Properties page: the properties the item's base item takes, beside
/// those it has. Several items edited together: the properties any has
/// (matched by type, subtype and value), ≠ with how many where some do;
/// one added is given to each that lacks it and whose base item takes it,
/// one removed is taken from each, its parameters are set on each.
fn properties(f: &mut Form<'_>, ui: &mut Ui, game: &GameData) {
    let here = f.path.clone();
    let key = f.key;
    let base = f.int("BaseItem").max(0) as u32;
    let several = f.several();
    let targets = f.list_targets();
    let total = targets.len();
    // One item's, each as it is listed; several items' merged.
    let assigned: Vec<Assigned> = if several {
        let key_of = |e: &Struct| Some(lists::property_key(&ItemProperty::from_gff(e)));
        lists::merged(&targets, "PropertiesList", key_of)
            .into_iter()
            .map(|m| Assigned { p: ItemProperty::from_gff(&m.entry), having: m.having.len() })
            .collect()
    } else {
        let list = f.root.list("PropertiesList").unwrap_or(&[]);
        list.iter().map(|e| Assigned { p: ItemProperty::from_gff(e), having: 1 }).collect()
    };
    let state_id = f.id("uti-props");
    // (available type chosen, its subtype chosen, assigned index chosen)
    let (mut chosen, mut chosen_sub, mut selected): (Option<u16>, Option<u16>, Option<usize>) =
        ui.data(|d| d.get_temp(state_id)).unwrap_or_default();
    selected = selected.filter(|&i| i < assigned.len());
    let available = game.available_property_list(base);
    let mut add: Option<(PropertyType, Option<u16>)> = None;
    let (mut remove, mut give) = (None, None);
    crate::widgets::two_columns(ui, 340.0, |ui, col| {
        if col == 0 {
            crate::widgets::section_heading(ui, "Available Properties");
            // Search: the properties and their choices (a spell of Cast
            // Spell, a skill of Skill Bonus) that have every word typed,
            // their kinds opened out.
            let search_id = f.id("uti-search");
            let mut search: String = ui.data(|d| d.get_temp(search_id)).unwrap_or_default();
            crate::widgets::SearchField::new(search_id.with("field"), &mut search)
                .hint("Search properties")
                .clear_tip("Clear")
                .find_over()
                .show(ui);
            ui.data_mut(|d| d.insert_temp(search_id, search.clone()));
            let needle = mg_core::text::Needle::new(&search);
            let has = |text: &str| needle.finds(text);
            // (A change of what is typed opens the kinds it finds, once:
            // they fold again after, as the module tree's do. Held open,
            // a click on a kind's arrow was undone the next frame, a
            // builder's report.)
            let typed = crate::widgets::text_changed(ui, search_id, &search) && !needle.is_empty();
            // The kinds found, each with the choices shown under it.
            let mut kinds = Vec::new();
            for t in &*available {
                // A kind's choices by name, as Aurora's tree has
                // them (Specific Alignment's Chaotic Evil first,
                // where its table begins with Lawful Good).
                // (The list the game's data keeps, sorted once:
                // not named and sorted again each frame.)
                let mut subtypes = game.property_subtypes_by_name(t, base);
                // (A kind found by its own name shows all of its
                // choices; else those found.)
                if !needle.is_empty() && !has(&t.name) {
                    let found: Vec<mg_rules::Choice> = (subtypes.iter())
                        .filter(|s| has(&format!("{} {}", t.name, s.text)))
                        .cloned()
                        .collect();
                    if found.is_empty() {
                        continue;
                    }
                    subtypes = std::sync::Arc::new(found);
                }
                kinds.push((t, subtypes));
            }
            // (One Tab stop: the arrows go along the rows shown, Right
            // and Left open and fold a kind, Enter adds.)
            use crate::list_keys::TreeRow;
            let tree_id = egui::Id::unique(("uti-available-keys", key));
            let cursor_id = tree_id.with("cursor");
            // (A kind's fold while a search is there is its own: cleared,
            // the list is folded as it was before, as the palette's is.)
            let searching = !needle.is_empty();
            let fold_id = |path: &[usize]| tree_id.with(("branch", searching, path));
            let mut cursor: Option<Vec<usize>> = ui.data(|d| d.get_temp(cursor_id)).flatten();
            let mut rows: Vec<TreeRow<(u16, Option<u16>)>> = Vec::new();
            let mut names: Vec<&str> = Vec::new();
            for (t, subtypes) in &kinds {
                // (A kind's path is its row, not its place among those
                // found: a search's openings stay with their kinds.)
                let i = usize::from(t.row);
                names.push(&t.name);
                if subtypes.is_empty() {
                    rows.push(TreeRow::Leaf(Vec::new(), (t.row, None)));
                    continue;
                }
                let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
                    ui.ctx(),
                    fold_id(&[i]),
                    false,
                );
                // (A search opens out the kinds it finds.)
                if typed && !state.is_open() {
                    state.set_open(true);
                    state.store(ui.ctx());
                }
                rows.push(TreeRow::Branch(vec![i], state.is_open()));
                if state.is_open() {
                    for s in subtypes.iter() {
                        rows.push(TreeRow::Leaf(vec![i], (t.row, Some(s.row as u16))));
                        names.push(&s.text);
                    }
                }
            }
            let picked = chosen.map(|c| (c, chosen_sub));
            let at = crate::list_keys::tree_at(&rows, cursor.as_deref(), picked.as_ref());
            let mut keys = crate::list_keys::ListKeys::begin(
                ui,
                tree_id,
                "Available properties",
                &names,
                at,
                None,
            )
            .tree(ui);
            let owns = keys.owns(ui);
            match crate::list_keys::tree_keys(ui, &keys, &rows, at, fold_id)
                .and_then(|i| rows.get(i))
            {
                Some(TreeRow::Branch(p, _)) => cursor = Some(p.clone()),
                Some(TreeRow::Leaf(_, (t, s))) => {
                    (chosen, chosen_sub, cursor) = (Some(*t), *s, None);
                }
                None => {}
            }
            let enter = owns
                && cursor.is_none()
                && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
            if enter && let Some(t) = chosen.and_then(|c| kinds.iter().find(|k| k.0.row == c)) {
                add = Some((t.0.clone(), chosen_sub));
            }
            let out = egui::ScrollArea::vertical()
                .id_salt(("uti-available", key))
                .max_height(380.0)
                .show_nested(ui, |ui| {
                    mg_uikit::list_rows(ui);
                    for (t, subtypes) in &kinds {
                        let i = usize::from(t.row);
                        if subtypes.is_empty() {
                            let on = chosen == Some(t.row) && chosen_sub.is_none();
                            let r = mg_uikit::list_row(ui, on, &t.name);
                            keys.row(ui, &r, on);
                            if r.clicked() {
                                (chosen, chosen_sub, cursor) = (Some(t.row), None, None);
                            }
                            if r.double_clicked() {
                                add = Some(((*t).clone(), None));
                            }
                        } else {
                            let mut state =
                                egui::collapsing_header::CollapsingState::load_with_default_open(
                                    ui.ctx(),
                                    fold_id(&[i]),
                                    false,
                                );
                            let lit = owns && cursor.as_deref() == Some(&[i][..]);
                            let r = crate::list_keys::branch_row(ui, &mut state, lit, &t.name);
                            keys.row(ui, &r, lit);
                            if r.clicked() {
                                cursor = Some(vec![i]);
                            }
                            state.show_body_indented(&r, ui, |ui| {
                                for s in subtypes.iter() {
                                    let sub = s.row as u16;
                                    let on = chosen == Some(t.row) && chosen_sub == Some(sub);
                                    let on = on && !(owns && cursor.is_some());
                                    let r = mg_uikit::list_row(ui, on, &s.text);
                                    keys.row(ui, &r, on);
                                    if r.clicked() {
                                        (chosen, chosen_sub, cursor) =
                                            (Some(t.row), Some(sub), None);
                                    }
                                    if r.double_clicked() {
                                        add = Some(((*t).clone(), Some(sub)));
                                    }
                                }
                            });
                        }
                    }
                    if kinds.is_empty() {
                        ui.weak("No property has that.");
                    }
                });
            keys.end(ui, crate::list_keys::taken(&out));
            ui.data_mut(|d| d.insert_temp(cursor_id, cursor));
        } else {
            crate::widgets::section_heading(ui, "Assigned Properties");
            // (One Tab stop, the arrows inside.)
            let texts: Vec<String> = assigned.iter().map(|a| game.property_text(&a.p)).collect();
            let names: Vec<&str> = texts.iter().map(String::as_str).collect();
            let list_id = egui::Id::unique(("uti-assigned-keys", key));
            let mut keys = crate::list_keys::ListKeys::begin(
                ui,
                list_id,
                "Assigned properties",
                &names,
                selected,
                None,
            );
            if keys.to().is_some() {
                selected = keys.to();
            }
            let out = egui::ScrollArea::vertical()
                .id_salt(("uti-assigned", key))
                .max_height(200.0)
                .show_nested(ui, |ui| {
                    mg_uikit::list_rows(ui);
                    for (i, a) in assigned.iter().enumerate() {
                        super::row(ui, |ui| {
                            let on = selected == Some(i);
                            let r = crate::list_keys::grid_row(ui, on, texts[i].as_str());
                            keys.row(ui, &r, on);
                            if r.clicked() {
                                selected = Some(i);
                            }
                            super::entry_mark(ui, a.having, total);
                        });
                    }
                });
            keys.end(ui, crate::list_keys::taken(&out));
            super::row(ui, |ui| {
                let can_add = chosen.is_some();
                if ui.add_enabled(can_add, egui::Button::new("Add")).clicked()
                    && let Some(t) = chosen.and_then(|c| available.iter().find(|t| t.row == c))
                {
                    add = Some((t.clone(), chosen_sub));
                }
                if ui.add_enabled(selected.is_some(), egui::Button::new("Remove")).clicked() {
                    remove = selected;
                }
                let some = selected.filter(|&i| assigned[i].having < total);
                if several
                    && ui
                        .add_enabled(some.is_some(), egui::Button::new("Give to All"))
                        .on_hover_text(super::creature_lists::GIVE_TIP)
                        .clicked()
                {
                    give = some;
                }
            });
            if let Some(i) = selected {
                ui.separator();
                property_editor(f, ui, game, base, i, &assigned[i].p, &targets);
            }
        }
    });
    ui.separator();
    super::row(ui, |ui| {
        f.check(ui, "Identified", "Identified");
        f.check(ui, "Undroppable", "Cursed");
        let cost = game.item_cost(&ItemValue::from_gff(&f.root));
        crate::widgets::wrap_for(ui, 100.0);
        ui.label(format!("Total cost: {cost}"));
    });
    if let Some((t, sub)) = add {
        let mut p = game.new_property(&t, base);
        if let Some(sub) = sub {
            p.subtype = sub;
            p.param1 = game.property_param_table(&t, sub).unwrap_or(255);
            p.param1_value = match p.param1 {
                255 => 0,
                table => game.property_params(table).first().map_or(0, |c| c.row as u8),
            };
        }
        if several {
            let out = lists::add_property(&targets, &p, |t| takes(game, t, p.property));
            f.apply_each("Add property", out, "Added to");
            let k = lists::property_key(&p);
            selected = assigned.iter().position(|a| lists::property_key(&a.p) == k);
            selected = selected.or(Some(assigned.len()));
        } else {
            f.app.actions.push(Action::Apply(Command::new(
                "Add property",
                vec![Edit::insert_item(
                    key,
                    here.clone(),
                    "PropertiesList",
                    assigned.len(),
                    p.to_gff(),
                )],
            )));
            selected = Some(assigned.len());
        }
    }
    if let Some(i) = give {
        let p = assigned[i].p;
        let out = lists::add_property(&targets, &p, |t| takes(game, t, p.property));
        f.apply_each("Add property", out, "Added to");
    }
    if let Some(i) = remove {
        if several {
            let out = lists::remove_property(&targets, lists::property_key(&assigned[i].p));
            f.apply_each("Remove Property", out, "Taken from");
        } else {
            f.app.actions.push(Action::Apply(Command::new(
                "Remove Property",
                vec![Edit::remove_item(key, here, "PropertiesList", i)],
            )));
        }
        selected = None;
    }
    ui.data_mut(|d| d.insert_temp(state_id, (chosen, chosen_sub, selected)));
}

/// Whether the base item of an item edited together takes property type
/// `property`.
fn takes(game: &GameData, t: &lists::Target, property: u16) -> bool {
    let base = t.at.integer("BaseItem").unwrap_or(0).max(0) as u32;
    game.available_property_list(base).iter().any(|a| a.row == property)
}

/// An assigned property's parameters (Aurora's Select Property
/// Parameters): subtype, value, parameter, chance of appearing. Several
/// items edited together: set on each one's property of its type,
/// subtype and value.
#[allow(clippy::too_many_arguments)]
fn property_editor(
    f: &mut Form<'_>,
    ui: &mut Ui,
    game: &GameData,
    base: u32,
    index: usize,
    p: &ItemProperty,
    targets: &[lists::Target],
) {
    let here = f.path.clone();
    let Some(t) = game.property_type(p.property) else { return };
    let path = here.item("PropertiesList", index);
    let mut changes: Vec<(&str, Value)> = Vec::new();
    super::form_grid(ui, ("uti-prop", f.key, index)).spacing([12.0, 6.0]).show(ui, |ui| {
        crate::widgets::field_label(ui, "Item property");
        ui.strong(&t.name);
        ui.end_row();
        let subtypes = game.property_subtype_list(&t, base);
        if !subtypes.is_empty() {
            crate::widgets::field_label(ui, "Sub-Property");
            if let Some(v) =
                super::situated::pick(ui, f.picks(), "prop-sub", &subtypes, i64::from(p.subtype))
            {
                changes.push(("Subtype", Value::Word(v as u16)));
                // The parameter follows the subtype's table.
                let table = game.property_param_table(&t, v as u16);
                if table.unwrap_or(255) != p.param1 {
                    let first =
                        table.and_then(|tb| game.property_params(tb).first().map(|c| c.row as u8));
                    changes.push(("Param1", Value::Byte(table.unwrap_or(255))));
                    changes.push(("Param1Value", Value::Byte(first.unwrap_or(0))));
                }
            }
            ui.end_row();
        }
        let costs = game.property_cost_list(p.cost_table, base);
        if !costs.is_empty() {
            crate::widgets::field_label(ui, "Cost parameter");
            if let Some(v) = super::situated::pick_ordered(
                ui,
                f.picks(),
                "prop-cost",
                &costs,
                i64::from(p.cost_value),
            ) {
                changes.push(("CostValue", Value::Word(v as u16)));
            }
            ui.end_row();
        }
        if p.param1 != 255 {
            // In the table's order, as Aurora lists them (iprp_damagetype's
            // Bludgeoning to Sonic: captured 2026-10-30).
            let params = game.property_param_list(p.param1);
            crate::widgets::field_label(ui, "Parameter 1");
            if let Some(v) = super::situated::pick_ordered(
                ui,
                f.picks(),
                "prop-param",
                &params,
                i64::from(p.param1_value),
            ) {
                changes.push(("Param1Value", Value::Byte(v as u8)));
            }
            ui.end_row();
        }
        crate::widgets::field_label(ui, "Chance of appearing (%)");
        if let Some(v) = spin_number(ui, i64::from(p.chance), 0..=100) {
            changes.push(("ChanceAppear", Value::Byte(v as u8)));
        }
        ui.end_row();
    });
    if !changes.is_empty() && f.several() {
        let k = lists::property_key(p);
        let labels: Vec<&str> = changes.iter().map(|(l, _)| *l).collect();
        let out = lists::set(
            targets,
            "PropertiesList",
            |e| lists::is_property(e, k),
            &labels,
            |_, l| changes.iter().find(|(c, _)| *c == l).map(|(_, v)| v.clone()),
        );
        f.apply_each("Property parameters", out, "Set on");
        return;
    }
    if !changes.is_empty() {
        let edits = changes
            .into_iter()
            .map(|(label, value)| Edit::SetField {
                key: f.key,
                path: path.clone(),
                label: label.into(),
                value: Some(value),
            })
            .collect();
        f.app.actions.push(Action::Apply(Command::new("Property parameters", edits)));
    }
}

fn description(f: &mut Form<'_>, ui: &mut Ui) {
    f.locstring_memo(ui, "Unidentified description", "Description");
    ui.separator();
    f.locstring_memo(ui, "Identified description", "DescIdentified");
    ui.separator();
    if let Some(game) = f.app.game.as_deref() {
        let row = base_row(f);
        let text = game
            .table("baseitems")
            .ok()
            .and_then(|t| game.cell_string(&t, row, t.column("Description")?))
            .unwrap_or_default();
        crate::widgets::field_label(ui, "Item type description");
        ui.weak(text);
        ui.separator();
        crate::widgets::field_label(ui, "Item statistics");
        for s in f.root.list("PropertiesList").unwrap_or(&[]) {
            ui.weak(game.property_text(&ItemProperty::from_gff(s)));
        }
    }
    ui.separator();
    f.variables(ui);
    f.update_instances(ui);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the Appearance page says of a body's missing models, from
    /// tables and names of our own: a part's right and left of one number
    /// once, a cloak, the human woman's shown as a man's; and which items
    /// are on a body at all.
    #[test]
    fn a_body_s_missing_models_are_said() {
        use mg_preview::Wearer;
        let mut c = mg_resman::MemContainer::new();
        let mut put = |name: &str, t: ResType, text: &str| {
            c.insert(mg_resman::ResKey::parse(name, t).unwrap(), text.as_bytes().to_vec());
        };
        for (name, rows) in [
            (
                "baseitems",
                "  label ItemClass ModelType DefaultModel\n0 cloak Cloak 1 ****\n\
                 1 armor AArCl 3 ****\n2 helm helm 1 ****\n",
            ),
            (
                "appearance",
                "  LABEL RACE MODELTYPE\n0 Dwarf D P\n1 a A S\n2 a A S\n3 a A S\n4 a A S\n\
                 5 a A S\n6 Human H P\n",
            ),
            ("gender", "  NAME GENDER\n0 Male M\n1 Female F\n"),
            ("phenotype", "  Label DefaultPhenoType\n0 Normal 0\n"),
            ("cloakmodel", "  LABEL MODEL TEXTURE\n0 a 1 1\n1 b 2 1\n"),
            (
                "capart",
                "  NAME MDLNAME NODENAME\n0 Torso chest torso_g\n1 RFoot footr rfoot_g\n\
                 2 LFoot footl lfoot_g\n",
            ),
        ] {
            put(name, ResType::TWODA, &format!("2DA V2.0\n\n{rows}"));
        }
        for model in ["pmh0", "pmd0", "pfh0", "pmh0_chest005", "pmh0_cloak_002"] {
            put(model, ResType::MDL, "");
        }
        let mut rm = mg_resman::ResMan::new();
        rm.add(mg_resman::priority::KEY, "mem", mg_resman::LayerClass::Key, c);
        let game = GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH));
        let item = |base: i32, fields: &[(&str, u8)]| {
            let mut s = Struct::new(0);
            s.set("BaseItem", Value::Int(base));
            for (label, n) in fields {
                s.set(label, Value::Byte(*n));
            }
            s
        };
        let (man, woman, dwarf) =
            (Wearer::human(false), Wearer::human(true), Wearer::new(0, false, 0));
        let chest = item(1, &[("ArmorPart_Torso", 5)]);
        assert_eq!(missing_said(&game, &chest, &man), None);
        let said = missing_said(&game, &chest, &dwarf).unwrap();
        assert_eq!(said, "No model made for this body: torso 5");
        let feet = item(1, &[("ArmorPart_RFoot", 7), ("ArmorPart_LFoot", 7)]);
        let said = missing_said(&game, &feet, &dwarf).unwrap();
        assert_eq!(said.matches('7').count(), 1, "right and left once: {said}");
        let cloak = item(0, &[("ModelPart1", 1)]);
        assert_eq!(missing_said(&game, &cloak, &man), None);
        let said = missing_said(&game, &cloak, &dwarf).unwrap();
        assert_eq!(said, "No model made for this body: cloak 2");
        let said = missing_said(&game, &cloak, &woman).unwrap();
        assert_eq!(said, "No model of cloak 2 made for a woman: a man's shown");
        assert_eq!([0, 1, 2].map(|row| worn_on_a_body(&game, row)), [true, true, false]);
    }

    /// The numbers a part has models and icons of were listed once a
    /// session (the review's B13): a part added to a hak or the override
    /// was not offered until Moonglow was started again. They are listed
    /// again when the load order has changed, and kept while it has not.
    #[test]
    fn part_numbers_are_listed_again_when_the_load_order_changes() {
        let game = |models: &[&str], icons: &[&str]| {
            let mut c = mg_resman::MemContainer::new();
            for (names, t) in [(models, ResType::MDL), (icons, ResType::TGA)] {
                for n in names {
                    c.insert(mg_resman::ResKey::parse(n, t).unwrap(), Vec::new());
                }
            }
            let mut rm = mg_resman::ResMan::new();
            rm.add(mg_resman::priority::HAK, "hak:parts", mg_resman::LayerClass::Erf, c);
            GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH))
        };
        let before = game(&["pmh0_chest001", "pmh0_chest003"], &["iit_midmisc_001"]);
        let after = game(
            &["pmh0_chest001", "pmh0_chest003", "pmh0_chest180"],
            &["iit_midmisc_001", "iit_midmisc_250"],
        );
        egui::__run_test_ui(|ui| {
            assert_eq!(*model_numbers(ui, &before, 1, "pmh0_chest"), [1, 3]);
            assert_eq!(*icon_numbers(ui, &before, 1, "it_midmisc_"), [1]);
            // (Kept while the load order is the same: not read again.)
            assert_eq!(*model_numbers(ui, &after, 1, "pmh0_chest"), [1, 3]);
            assert_eq!(*model_numbers(ui, &after, 2, "pmh0_chest"), [1, 3, 180]);
            assert_eq!(*icon_numbers(ui, &after, 2, "it_midmisc_"), [1, 250]);
            assert_eq!(*part_numbers(ui, &after, 2, "it_midmisc_"), [1, 250]);
        });
    }

    /// Three digits, and past 999 the number as it is (a hak's it_gem_1000):
    /// nwn-issues 658's appearances of 100 and more are listed.
    #[test]
    fn models_are_numbered_by_three_digits_and_more() {
        assert_eq!(number_after("it_gem_007", "it_gem_"), Some(7));
        assert_eq!(number_after("it_gem_150", "it_gem_"), Some(150));
        assert_eq!(number_after("it_gem_1000", "it_gem_"), Some(1000));
        assert_eq!(number_after("it_gem_65535", "it_gem_"), Some(65535));
        for not in
            ["it_gem_07", "it_gem_0150", "it_gem_15a", "it_gem_+15", "it_gem_99999", "it_ge_150"]
        {
            assert_eq!(number_after(not, "it_gem_"), None, "{not}");
        }
    }
}
