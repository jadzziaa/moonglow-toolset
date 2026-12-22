//! Encounter Properties (`TdlgEncounterEdit`): Basic, Creature List,
//! Scripts, Advanced, Variables, Comments.

use egui::Ui;
use mg_core::ResRef;
use mg_edit::{Command, Edit, lists};
use mg_gff::{FieldType, Struct, Value};
use mg_module::palette::BlueprintKind;
use mg_rules::Choice;
use mg_uikit::Controls as _;

use super::{Form, situated};
use crate::Action;

pub(super) const PAGES: [&str; 6] =
    ["Basic", "Creature List", "Scripts", "Advanced", "Variables", "Comments"];

pub(super) fn page(f: &mut Form<'_>, ui: &mut Ui, page: &str) {
    match page {
        "Basic" => basic(f, ui),
        "Creature List" => creatures(f, ui),
        "Scripts" => situated::scripts(
            f,
            ui,
            &[
                ("OnEnter", "OnEntered"),
                ("OnExhausted", "OnExhausted"),
                ("OnExit", "OnExit"),
                ("OnHeartbeat", "OnHeartbeat"),
                ("OnUserDefined", "OnUserDefined"),
            ],
        ),
        "Advanced" => advanced(f, ui),
        _ => f.memo(ui, "Comments", "Comment"),
    }
}

fn basic(f: &mut Form<'_>, ui: &mut Ui) {
    let game = f.app.game.as_deref();
    let difficulties = f.choices("encdifficulty", Some("STRREF"), Some("LABEL"));
    let values: Vec<i64> = game
        .and_then(|g| g.table("encdifficulty").ok())
        .map(|t| (0..t.len()).map(|r| t.get_int(r, "VALUE").map_or(0, i64::from)).collect())
        .unwrap_or_default();
    let spawn = [
        Choice { row: 0, text: "Continuous".into() },
        Choice { row: 1, text: "Single shot".into() },
    ];
    super::form_grid(ui, ("ute-basic", f.key)).spacing([12.0, 6.0]).show(ui, |ui| {
        f.name_and_tag(ui, "LocalizedName");
        crate::widgets::field_label(ui, "Difficulty");
        // The index, and the difficulty value it stands for.
        f.mark_mixed(ui, "DifficultyIndex");
        let current = f.int("DifficultyIndex");
        let id = f.id("ute-diff");
        if let Some(row) = crate::widgets::row_choice(id, &difficulties, current).show(ui) {
            let value = usize::try_from(row).ok().and_then(|r| values.get(r)).copied();
            f.set_many(
                "Difficulty",
                &[
                    ("DifficultyIndex", row, FieldType::Int),
                    ("Difficulty", value.unwrap_or(0), FieldType::Int),
                ],
            );
        }
        ui.end_row();
        crate::widgets::field_label(ui, "Spawn option");
        f.choice(ui, "Spawn option", "SpawnOption", &spawn, FieldType::Int);
        ui.end_row();
        crate::widgets::field_label(ui, "Minimum creatures");
        minimum_creatures(f, ui);
        ui.end_row();
        crate::widgets::field_label(ui, "Maximum creatures");
        f.spin(ui, "Maximum creatures", "MaxCreatures", 1..=8);
        ui.end_row();
        crate::widgets::field_label(ui, "Category");
        f.category(ui, BlueprintKind::Encounter);
        ui.end_row();
        // (Placed encounters only: Moonglow's own, which no blueprint has.)
        if f.is_instance() {
            crate::widgets::field_label(ui, super::OUTLINE_COLOR_LABEL);
            f.outline_color(ui, super::ENCOUNTER_OUTLINE, &super::OUTLINE_SWATCHES);
            ui.end_row();
        }
    });
}

/// Minimum Creatures, which raises Maximum Creatures to a minimum typed
/// above it, as Aurora's does, in one command (each encounter edited
/// together by its own: one whose maximum is higher keeps it).
fn minimum_creatures(f: &mut Form<'_>, ui: &mut Ui) {
    f.mark_mixed(ui, "RecCreatures");
    let Some(v) = crate::widgets::spin_number(ui, f.int("RecCreatures"), 1..=8) else { return };
    let restype = f.restype();
    let ty = |label| mg_schema::root_field_type(restype, label).unwrap_or(FieldType::Int);
    let (rec_type, max_type) = (ty("RecCreatures"), ty("MaxCreatures"));
    let targets: Vec<_> = f.targets().map(|(k, p)| (k, p.clone())).collect();
    let mut edits = Vec::new();
    for (key, path) in targets {
        let fields = f.app.ws.as_mut().and_then(|ws| {
            let s = path.get(&ws.doc(&key).ok()?.root)?;
            Some((s.get("RecCreatures").cloned(), s.get("MaxCreatures").cloned()))
        });
        let (rec, max) = fields.unwrap_or_default();
        let set = |label: &str, old: Option<Value>, t| Edit::SetField {
            key,
            path: path.clone(),
            label: label.to_string(),
            value: Some(super::integer(old.as_ref(), v, t)),
        };
        if max.as_ref().and_then(Value::as_integer).is_none_or(|m| m < v) {
            edits.push(set("MaxCreatures", max, max_type));
        }
        edits.push(set("RecCreatures", rec, rec_type));
    }
    f.app.actions.push(Action::Apply(Command::new("Minimum creatures", edits)));
}

/// An encounter's entry for a creature blueprint: its appearance and
/// challenge rating.
pub(crate) fn creature_entry(app: &mut crate::Moonglow, resref: ResRef) -> Struct {
    let utc = super::picker::blueprint(app, BlueprintKind::Creature, resref);
    let mut s = Struct::new(0);
    s.set(
        "Appearance",
        Value::Int(utc.as_ref().and_then(|u| u.integer("Appearance_Type")).unwrap_or(0) as i32),
    );
    s.set("CR", Value::Float(utc.as_ref().and_then(|u| u.float("ChallengeRating")).unwrap_or(0.0)));
    s.set("ResRef", Value::resref(resref));
    s.set("SingleSpawn", Value::Byte(0));
    s
}

fn creature_tag(f: &mut Form<'_>, r: ResRef) -> String {
    f.kept_blueprint(BlueprintKind::Creature, r)
        .and_then(|u| u.string("Tag").map(crate::text::decode))
        .unwrap_or_default()
}

fn creature_grid(ui: &mut Ui, key: mg_resman::ResKey, narrow: bool, rows: impl FnOnce(&mut Ui)) {
    mg_uikit::with_rows(ui, |ui| {
        let columns = if narrow { 3 } else { 5 };
        egui::Grid::new(("ute-list", key)).num_columns(columns).striped(true).show(ui, |ui| {
            for h in ["CR", "Creature", "Tag", "Blueprint ResRef", "Unique"] {
                if !(narrow && matches!(h, "Tag" | "Blueprint ResRef")) {
                    ui.strong(h);
                }
            }
            ui.end_row();
            rows(ui);
        });
    });
}

fn store_selected<T: Clone + Send + Sync + 'static>(
    ui: &mut Ui,
    sel_id: egui::Id,
    selected: Option<T>,
) {
    ui.data_mut(|d| match selected {
        Some(v) => {
            d.insert_temp(sel_id, v);
        }
        None => d.remove::<T>(sel_id),
    });
}

fn creatures(f: &mut Form<'_>, ui: &mut Ui) {
    if f.several() {
        creatures_together(f, ui);
        return;
    }
    let base = f.path.clone();
    let key = f.key;
    let list: Vec<Struct> = f.root.list("CreatureList").unwrap_or(&[]).to_vec();
    let names = f.blueprint_names(BlueprintKind::Creature);
    let tags: Vec<String> =
        list.iter().map(|c| creature_tag(f, c.resref("ResRef").unwrap_or(ResRef::EMPTY))).collect();
    let mut add = None;
    let mut remove = None;
    let mut unique = None;
    let selected_id = f.id("ute-selected");
    // Palette beside the list; in narrow panels or tight widths, stack them
    // vertically and hide Tag/Blueprint ResRef columns.
    let narrow = super::narrow(ui);
    // (As an inventory's: each column the view's height with its own
    // scroll, the tree held to its column, or stacked over the list.)
    let columns = f.id("ute-columns");
    super::inventory::palette_columns(ui, columns, (PALETTE, LIST_LEAST), true, |ui, col| {
        if col == 0 {
            add = f.palette_picker_over(ui, BlueprintKind::Creature, "Add Creature", |_, _| {});
            return;
        }
        let sel_id = selected_id;
        let mut selected: Option<usize> =
            ui.data(|d| d.get_temp(sel_id)).filter(|&i: &usize| i < list.len());
        ui.vertical(|ui| {
            // (One Tab stop: the arrows, Home and End and the letters
            // typed choose a creature while the list has the keyboard.)
            let texts: Vec<String> = (list.iter())
                .map(|c| {
                    let resref = c.resref("ResRef").unwrap_or(ResRef::EMPTY);
                    names.get(&resref).cloned().unwrap_or_else(|| resref.to_string())
                })
                .collect();
            let shown: Vec<&str> = texts.iter().map(String::as_str).collect();
            let list_id = sel_id.with("keys");
            let mut keys = crate::list_keys::ListKeys::begin(
                ui,
                list_id,
                "Creature list",
                &shown,
                selected,
                None,
            );
            if keys.to().is_some() {
                selected = keys.to();
            }
            let top = ui.cursor().min;
            creature_grid(ui, key, narrow, |ui| {
                for (i, c) in list.iter().enumerate() {
                    let resref = c.resref("ResRef").unwrap_or(ResRef::EMPTY);
                    let name = texts[i].clone();
                    ui.label(format!("{}", c.float("CR").unwrap_or(0.0)));
                    let tag = tags.get(i).cloned().unwrap_or_default();
                    let row = crate::list_keys::grid_row(ui, selected == Some(i), name);
                    keys.row(ui, &row, selected == Some(i));
                    if row.on_hover_text(format!("{tag} ({resref})")).clicked() {
                        selected = Some(i);
                    }
                    if !narrow {
                        ui.label(tag);
                        ui.label(resref.to_string());
                    }
                    let mut single = c.integer("SingleSpawn").unwrap_or(0) != 0;
                    if ui.check_box(&mut single, "").changed() {
                        unique = Some((i, single));
                    }
                    ui.end_row();
                }
            });
            let shown_rect =
                egui::Rect::from_min_max(top, egui::pos2(ui.min_rect().right(), ui.cursor().min.y));
            keys.end(ui, shown_rect);
            if ui.add_enabled(selected.is_some(), egui::Button::new("Remove Creature")).clicked() {
                remove = selected.take();
            }
        });
        store_selected(ui, sel_id, selected);
    });
    let path = base;
    if let Some(r) = add {
        let item = creature_entry(f.app, r);
        f.app.actions.push(Action::Apply(Command::new(
            "Add creature",
            vec![Edit::insert_item(key, path.clone(), "CreatureList", list.len(), item)],
        )));
    }
    if let Some(i) = remove {
        f.app.actions.push(Action::Apply(Command::new(
            "Remove creature",
            vec![Edit::remove_item(key, path.clone(), "CreatureList", i)],
        )));
    }
    if let Some((i, v)) = unique {
        // (The field's type kept, as for several encounters at once.)
        let old = list.get(i).and_then(|c| c.get("SingleSpawn"));
        f.app.actions.push(Action::Apply(Command::new(
            "Unique creature",
            vec![Edit::SetField {
                key,
                path: path.item("CreatureList", i),
                label: "SingleSpawn".into(),
                value: Some(lists::like(old, i64::from(v), Value::Byte(0))),
            }],
        )));
    }
}

/// The creature blueprint an encounter's entry spawns.
fn spawned(e: &Struct) -> Option<ResRef> {
    e.resref("ResRef").filter(|r| !r.is_empty())
}

/// The Creature List of several encounters edited together: every
/// creature any of them spawns, ≠ with how many where some do. A creature
/// added is added to those that lack it, one removed is taken from those
/// that have it, and Unique is set on each that has it.
fn creatures_together(f: &mut Form<'_>, ui: &mut Ui) {
    let key = f.key;
    let targets = f.list_targets();
    let total = targets.len();
    let merged = lists::merged(&targets, "CreatureList", spawned);
    let names = f.blueprint_names(BlueprintKind::Creature);
    let tags: Vec<String> = merged.iter().map(|m| creature_tag(f, m.key)).collect();
    let mut add = None;
    let mut change: Option<(&str, lists::Outcome, &str)> = None;
    let narrow = super::narrow(ui);
    // (As an inventory's: each column the view's height with its own
    // scroll, the tree held to its column, or stacked over the list.)
    let columns = f.id("ute-columns");
    super::inventory::palette_columns(ui, columns, (PALETTE, LIST_LEAST), true, |ui, col| {
        if col == 0 {
            add = f.palette_picker_over(ui, BlueprintKind::Creature, "Add Creature", |_, _| {});
            return;
        }
        let sel_id = f.id("ute-selected-together");
        let mut selected: Option<ResRef> =
            ui.data(|d| d.get_temp(sel_id)).filter(|r: &ResRef| merged.iter().any(|m| m.key == *r));
        ui.vertical(|ui| {
            // (One Tab stop, the arrows inside.)
            let texts: Vec<String> = (merged.iter())
                .map(|m| names.get(&m.key).cloned().unwrap_or_else(|| m.key.to_string()))
                .collect();
            let shown: Vec<&str> = texts.iter().map(String::as_str).collect();
            let at = merged.iter().position(|m| selected == Some(m.key));
            let mut keys = crate::list_keys::ListKeys::begin(
                ui,
                sel_id.with("keys"),
                "Creature list",
                &shown,
                at,
                None,
            );
            if let Some(m) = keys.to().and_then(|p| merged.get(p)) {
                selected = Some(m.key);
            }
            let top = ui.cursor().min;
            creature_grid(ui, key, narrow, |ui| {
                for (i, (m, tag)) in merged.iter().zip(&tags).enumerate() {
                    let resref = m.key;
                    let is = move |e: &Struct| spawned(e) == Some(resref);
                    let name = texts[i].clone();
                    ui.label(format!("{}", m.entry.float("CR").unwrap_or(0.0)));
                    super::row(ui, |ui| {
                        let on = selected == Some(resref);
                        let r = crate::list_keys::grid_row(ui, on, name);
                        keys.row(ui, &r, on);
                        if r.clicked() {
                            selected = Some(resref);
                        }
                        super::entry_mark(ui, m.having.len(), total);
                    });
                    if !narrow {
                        ui.label(tag);
                        ui.label(resref.to_string());
                    }
                    let single = |e: &Struct| e.integer("SingleSpawn").unwrap_or(0) != 0;
                    let differs = lists::differs(&targets, "CreatureList", is, single);
                    f.mark_if(ui, &format!("SingleSpawn#{resref}"), differs);
                    let mut on = single(&m.entry);
                    if ui.check_box(&mut on, "").changed() {
                        let out =
                            lists::set(&targets, "CreatureList", is, &["SingleSpawn"], |e, l| {
                                Some(lists::like(e.get(l), i64::from(on), Value::Byte(0)))
                            });
                        change = Some(("Unique creature", out, "Set on"));
                    }
                    ui.end_row();
                }
            });
            let rows =
                egui::Rect::from_min_max(top, egui::pos2(ui.min_rect().right(), ui.cursor().min.y));
            keys.end(ui, rows);
            // (Under the list, for the creature chosen: beside each row,
            // they left a narrow window's edge.)
            let chosen = selected.and_then(|r| merged.iter().find(|m| m.key == r));
            super::row(ui, |ui| {
                if ui.add_enabled(chosen.is_some(), egui::Button::new("Remove Creature")).clicked()
                    && let Some(r) = selected.take()
                {
                    let is = |e: &Struct| spawned(e) == Some(r);
                    let out = lists::remove(&targets, "CreatureList", is, |_| None);
                    change = Some(("Remove creature", out, "Taken from"));
                }
                let some = chosen.filter(|m| m.having.len() < total);
                let give = ui
                    .add_enabled(some.is_some(), egui::Button::new("Give to All"))
                    .on_hover_text(super::creature_lists::GIVE_TIP)
                    .on_disabled_hover_text("Choose a creature missing from some encounters");
                if give.clicked()
                    && let Some(m) = some
                {
                    let r = m.key;
                    let entry = m.entry.clone();
                    let is = |e: &Struct| spawned(e) == Some(r);
                    let out = lists::add(&targets, "CreatureList", is, |_| Ok(entry.clone()));
                    change = Some(("Add creature", out, "Added to"));
                }
            });
        });
        store_selected(ui, sel_id, selected);
    });
    if let Some(r) = add {
        let entry = creature_entry(f.app, r);
        let out =
            lists::add(&targets, "CreatureList", |e| spawned(e) == Some(r), |_| Ok(entry.clone()));
        change = Some(("Add creature", out, "Added to"));
    }
    if let Some((what, out, done)) = change {
        f.apply_each(what, out, done);
    }
}

fn advanced(f: &mut Form<'_>, ui: &mut Ui) {
    super::form_grid(ui, ("ute-advanced", f.key)).spacing([12.0, 6.0]).show(ui, |ui| {
        crate::widgets::field_label(ui, "Blueprint ResRef");
        f.blueprint_resref(ui);
        ui.end_row();
        crate::widgets::field_label(ui, "");
        f.check(ui, "Active", "Active");
        ui.end_row();
        crate::widgets::field_label(ui, "");
        f.check(ui, "Player triggered only", "PlayerOnly");
        ui.end_row();
        crate::widgets::field_label(ui, "Faction");
        situated::faction(f, ui, "Faction", "Faction");
        ui.end_row();
        crate::widgets::field_label(ui, "");
        let respawns = f.check(ui, "Encounter respawns", "Reset");
        ui.end_row();
        ui.add_enabled_ui(respawns, |ui| ui.label("Respawn time (seconds)"));
        ui.add_enabled_ui(respawns, |ui| f.spin(ui, "Respawn time", "ResetTime", 1..=32_000));
        ui.end_row();
        let count = f.int("Respawns");
        let infinite = count == -1;
        ui.add_enabled_ui(respawns, |ui| ui.label("Number of times to respawn"));
        ui.add_enabled_ui(respawns, |ui| {
            super::row(ui, |ui| {
                ui.add_enabled_ui(!infinite, |ui| f.spin(ui, "Respawns", "Respawns", 0..=32_000));
                let mut inf = infinite;
                if ui.check_box(&mut inf, "Infinite respawn").changed() {
                    f.set_int(
                        "Infinite respawn",
                        "Respawns",
                        if inf { -1 } else { 1 },
                        FieldType::Int,
                    );
                }
            });
        });
        ui.end_row();
        crate::widgets::field_label(ui, "Variables");
        f.variables(ui);
        ui.end_row();
        crate::widgets::field_label(ui, "");
        f.update_instances(ui);
        ui.end_row();
    });
}

/// The width of the Creature List page's palette beside its list.
const PALETTE: f32 = 280.0;
/// The least room the list's five columns take beside the palette.
const LIST_LEAST: f32 = 440.0;
