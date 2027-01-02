//! Creature Properties (`TdlgCreatureEdit`): Basic, Statistics, Appearance,
//! Classes, Skills, Feats, Spells, Special Abilities, Inventory, Scripts,
//! Advanced, Variables, Visuals, Comments.
//!
//! Every change also stores the creature's recomputed `MaxHitPoints` and
//! `ChallengeRating` (in the same undoable command), as Aurora does on OK.

use std::sync::Arc;

use egui::Ui;
use mg_core::{ResRef, ResType};
use mg_edit::{Command, Edit, GffPath, lists};
use mg_gff::{FieldType, Struct, Value};
use mg_module::palette::BlueprintKind;
use mg_resman::ResKey;
use mg_rules::combat::HandKind;
use mg_rules::creatures::{ABILITIES, modifier};
use mg_rules::items::part_number;
use mg_rules::{Challenge, Choice, Combat, CreatureSheet, GameData};
use mg_uikit::Controls as _;
use mg_uikit::scrolling::NestedScroll as _;

use super::{Form, creature_lists, situated};
use crate::project_fields::FieldShown;
use crate::widgets::{commit_number, spin_number};
use crate::{Action, Moonglow, Tab};

pub(super) const PAGES: [&str; 14] = [
    "Basic",
    "Statistics",
    "Appearance",
    "Classes",
    "Skills",
    "Feats",
    "Spells",
    "Special Abilities",
    "Inventory",
    "Scripts",
    "Advanced",
    "Variables",
    "Visuals",
    "Comments",
];

pub(super) fn page(f: &mut Form<'_>, ui: &mut Ui, page: &str) {
    match page {
        "Basic" => basic(f, ui),
        "Statistics" => statistics(f, ui),
        "Appearance" => appearance(f, ui),
        "Classes" => classes(f, ui),
        "Skills" => skills(f, ui),
        "Feats" => creature_lists::feats(f, ui),
        "Spells" => creature_lists::spells(f, ui),
        "Special Abilities" => creature_lists::special_abilities(f, ui),
        "Inventory" => creature_lists::inventory(f, ui),
        "Scripts" => situated::scripts(
            f,
            ui,
            &[
                ("OnBlocked", "ScriptOnBlocked"),
                ("OnCombatRoundEnd", "ScriptEndRound"),
                ("OnConversation", "ScriptDialogue"),
                ("OnDamaged", "ScriptDamaged"),
                ("OnDeath", "ScriptDeath"),
                ("OnDisturbed", "ScriptDisturbed"),
                ("OnHeartbeat", "ScriptHeartbeat"),
                ("OnPerception", "ScriptOnNotice"),
                ("OnPhysicalAttacked", "ScriptAttacked"),
                ("OnRested", "ScriptRested"),
                ("OnSpawn", "ScriptSpawn"),
                ("OnSpellCastAt", "ScriptSpellAt"),
                ("OnUserDefined", "ScriptUserDefine"),
            ],
        ),
        "Advanced" => advanced(f, ui),
        "Visuals" => super::visuals::page(f, ui, true),
        _ => {
            if let Some(shown) = f.field("Comments", "Comment") {
                f.memo(ui, &shown.name, "Comment");
            }
        }
    }
}

/// After a command: the `MaxHitPoints` and `ChallengeRating` of each
/// creature it changed, recomputed, as part of the same command.
pub(crate) fn refresh_hit_points(
    app: &mut Moonglow,
    objects: Vec<(mg_resman::ResKey, mg_edit::GffPath)>,
) {
    let (Some(ws), Some(game)) = (app.ws.as_mut(), app.game.as_deref()) else { return };
    let mut edits = Vec::new();
    for (key, path) in objects {
        let Ok(g) = ws.doc(&key) else { continue };
        let Some(creature) = path.get(&g.root).cloned() else { continue };
        let creature = &creature;
        let stats = game.creature_stats(&CreatureSheet::from_gff(creature));
        let max = stats.max_hit_points;
        // The current hit points with the Great Constitution feats', which
        // the game leaves out of those it starts the creature with, where
        // it has them. A creature with fewer than its base is left
        // wounded, and one without them as it is (a stock creature has
        // more than its base without them: `tm_cr_dragblksml`).
        let base = creature.integer("HitPoints").unwrap_or(0);
        let current = creature.integer("CurrentHitPoints");
        if stats.great_hit_points != 0
            && current.is_some_and(|c| c >= base)
            && current != Some(i64::from(stats.current_hit_points))
        {
            edits.push(Edit::SetField {
                key,
                path: path.clone(),
                label: "CurrentHitPoints".into(),
                value: Some(super::integer(
                    creature.get("CurrentHitPoints"),
                    stats.current_hit_points.into(),
                    FieldType::Short,
                )),
            });
        }
        if creature.integer("MaxHitPoints") != Some(i64::from(max)) {
            let old = creature.get("MaxHitPoints");
            edits.push(Edit::SetField {
                key,
                path: path.clone(),
                label: "MaxHitPoints".into(),
                value: Some(super::integer(old, max.into(), FieldType::Short)),
            });
        }
        let rating = challenge(game, ws, creature).rating;
        if creature.float("ChallengeRating") != Some(rating) {
            edits.push(Edit::SetField {
                key,
                path,
                label: "ChallengeRating".into(),
                value: Some(Value::Float(rating)),
            });
        }
    }
    if !edits.is_empty()
        && let Err(e) = ws.amend(edits)
    {
        app.log.error(e.to_string());
    }
}

/// An item blueprint as it is now: the workspace's document where it has
/// one (edited and not yet saved), else the module's copy, else the
/// game's. What a creature wears is read through it for its challenge
/// rating, as its Inventory page shows the item.
pub(crate) fn item_blueprint(
    ws: Option<&mg_edit::Workspace>,
    game: &GameData,
    r: ResRef,
) -> Option<Struct> {
    let key = ResKey::new(r, ResType::UTI);
    if let Some(g) = ws.and_then(|ws| ws.loaded(&key)) {
        return Some(g.root.clone());
    }
    mg_module::gff_root(ws.map(|ws| &ws.module), game, &key)
}

/// A creature's challenge rating, its gear read as it is now
/// ([`item_blueprint`]).
fn challenge(game: &GameData, ws: &mg_edit::Workspace, creature: &Struct) -> Challenge {
    let item = |r: ResRef| item_blueprint(Some(ws), game, r);
    let mut sheet = CreatureSheet::from_gff(creature);
    sheet.gear_value = game.gear_value(creature, &item);
    game.challenge(&sheet)
}

/// The challenge rating of a form's creature as it is now, worked out once
/// for each state of the module and the game's data and kept in `ui`'s
/// context for the last few forms: it reads and parses every item the
/// creature wears (and a template's INI), which Advanced's Calculated
/// would otherwise do on every frame it is drawn.
fn form_challenge(f: &Form<'_>, ui: &Ui) -> Option<Challenge> {
    type Kept = Vec<((ResKey, GffPath), (u64, u64, (u64, u64)), Challenge)>;
    let (game, ws) = (f.app.game.as_deref()?, f.app.ws.as_ref()?);
    let at = (f.key, f.path.clone());
    let state = (ws.identity(), ws.revision(), game.generation());
    let id = egui::Id::unique("creature-challenge-of-form");
    let mut kept: Kept = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    if let Some((.., c)) = kept.iter().find(|(a, s, _)| *a == at && *s == state) {
        return Some(*c);
    }
    let c = challenge(game, ws, &f.root);
    kept.retain(|(a, ..)| *a != at);
    kept.push((at, state, c));
    if kept.len() > 4 {
        kept.remove(0);
    }
    ui.data_mut(|d| d.insert_temp(id, kept));
    Some(c)
}

/// A creature's combat numbers, its gear read as it is now
/// ([`item_blueprint`]).
fn combat(game: &GameData, ws: &mg_edit::Workspace, creature: &Struct) -> Combat {
    let item = |r: ResRef| item_blueprint(Some(ws), game, r);
    game.combat(creature, &item)
}

/// The combat numbers of a form's creature as it is now, worked out once
/// for each state of the module and the game's data (as
/// [`form_challenge`]): they read and parse every item it wears, which
/// the Statistics page would otherwise do on every frame it is drawn.
fn form_combat(f: &Form<'_>, ui: &Ui) -> Option<Arc<Combat>> {
    type Kept = Vec<((ResKey, GffPath), (u64, u64, (u64, u64)), Arc<Combat>)>;
    let (game, ws) = (f.app.game.as_deref()?, f.app.ws.as_ref()?);
    let at = (f.key, f.path.clone());
    let state = (ws.identity(), ws.revision(), game.generation());
    let id = egui::Id::unique("creature-combat-of-form");
    let mut kept: Kept = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    if let Some((.., c)) = kept.iter().find(|(a, s, _)| *a == at && *s == state) {
        return Some(c.clone());
    }
    let c = Arc::new(combat(game, ws, &f.root));
    kept.retain(|(a, ..)| *a != at);
    kept.push((at, state, c.clone()));
    if kept.len() > 4 {
        kept.remove(0);
    }
    ui.data_mut(|d| d.insert_temp(id, kept));
    Some(c)
}

/// The Statistics page's Combat section: what the game works out of the
/// creature's abilities, classes, feats, skills and the items it wears,
/// each number with its terms under the pointer.
fn combat_section(f: &Form<'_>, ui: &mut Ui) {
    let Some(c) = form_combat(f, ui) else { return };
    // (Apart from the board's sections as they are from each other.)
    ui.add_space(mg_uikit::form::SECTIONS_GAP);
    crate::widgets::section_heading(ui, "Combat");
    let row = |ui: &mut Ui, label: &str, value: String, tip: String| {
        // (The terms under the pointer on the label as on the number.)
        let l = crate::widgets::field_label(ui, label);
        let r = ui.label(value);
        if !tip.is_empty() {
            l.on_hover_text(&tip);
            r.on_hover_text(tip);
        }
        ui.end_row();
    };
    super::form_grid(ui, ("utc-combat", f.key)).labels().spacing([16.0, 4.0]).show(ui, |ui| {
        row(ui, "Armor class", c.armor_class.value.to_string(), c.armor_class.breakdown());
        row(ui, "Base attack bonus", signed(c.base_attack), String::new());
        for h in &c.hands {
            let kind = match h.kind {
                HandKind::MainHand => "Main hand",
                HandKind::OffHand => "Off hand",
                HandKind::Ranged => "Ranged",
                HandKind::Unarmed => "Unarmed",
                HandKind::CreatureWeapon => "Creature weapon",
            };
            let label = if h.kind == HandKind::Unarmed {
                kind.to_string()
            } else {
                format!("{kind}: {}", h.weapon)
            };
            // (A creature weapon's row has its bonus: the round's attacks
            // are shared among them, a row of their own below.)
            let attacks: Vec<String> = if h.kind == HandKind::CreatureWeapon {
                vec![signed(h.attack.value)]
            } else {
                h.attacks.iter().map(|a| signed(*a)).collect()
            };
            row(ui, &label, attacks.join("/"), h.attack.breakdown());
            let d = &h.damage;
            let tip = [d.bonus.breakdown(), format!("Critical hit {}", d.critical_text())];
            let tip = tip.into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n");
            row(ui, "Damage", format!("{}, {}", d.text(), d.critical_text()), tip);
        }
        if let Some(h) = c.hands.iter().find(|h| h.kind == HandKind::CreatureWeapon) {
            let tip = "Each attack is made with one of the creature weapons.".to_string();
            row(ui, "Attacks in a round", h.attacks.len().to_string(), tip);
        }
        for (t, name) in c.saves.iter().zip(["Fortitude", "Reflex", "Will"]) {
            row(ui, name, signed(t.value), t.breakdown());
        }
        if c.spell_resistance.value > 0 {
            let sr = &c.spell_resistance;
            row(ui, "Spell resistance", sr.value.to_string(), sr.breakdown());
        }
        row(ui, "Hit points", c.hit_points.value.to_string(), c.hit_points.breakdown());
    });
    if !c.taken_off.is_empty() {
        ui.label(format!("Taken off in the game: {}", c.taken_off.join(", ")))
            .on_hover_text("Combat statistics exclude items the creature cannot wear");
    }
    ui.weak(
        "Calculated from the creature and its items. A server's scripts, hooks and NWNX may \
         change these numbers in the game.",
    );
}

/// The stored rating as Aurora shows it (fractions below 1); under the
/// pointer, the calculation behind it.
fn rating_label(f: &Form<'_>, ui: &mut Ui) {
    let stored = f.root.float("ChallengeRating").unwrap_or(0.0);
    let r = ui.label(Challenge { calculated: stored, rating: stored }.text());
    if f.app.game.is_some() && f.app.ws.is_some() {
        r.on_hover_ui(|ui| {
            if let Some(c) = form_challenge(f, ui) {
                ui.set_max_width(ui.spacing().tooltip_width);
                ui.label(format!("Calculated {}, rated {}", c.calculated_text(), c.text()));
            }
        });
    }
}

/// The rating before it is rounded and adjusted, to two places, as
/// Aurora's Creature Properties shows it on Advanced (worked out from the
/// creature as it is: a builder balancing a creature on the edge of the
/// next rating sees how near it is).
fn calculated_label(f: &Form<'_>, ui: &mut Ui) {
    let Some(c) = form_challenge(f, ui) else {
        ui.label("");
        return;
    };
    ui.label(c.calculated_text()).on_hover_text("Challenge rating before rounding and adjustment");
}

/// The Basic page's sections, in order (the Creature board's): down the
/// first column and on down the next where the page has two.
const BASIC_SECTIONS: [&str; 5] =
    ["Identity", "Race and Appearance", "Palette", "Portrait", "Conversation"];

/// The fields of each of [`BASIC_SECTIONS`] (Moonglow's name, GFF label).
const BASIC_FIELDS: [&[(&str, &str)]; 5] = [
    &[("First name", "FirstName"), ("Last name", "LastName"), ("Tag", "Tag")],
    &[
        ("Race", "Race"),
        ("Appearance", "Appearance_Type"),
        ("Phenotype", "Phenotype"),
        ("Gender", "Gender"),
        ("Sound set", "SoundSetFile"),
    ],
    &[("Challenge rating", "ChallengeRating"), ("Category", "PaletteID"), ("Faction", "FactionID")],
    &[("Portrait", "PortraitId")],
    &[("Conversation", "Conversation"), ("No interrupt", "Interruptable")],
];

fn basic(f: &mut Form<'_>, ui: &mut Ui) {
    // (Those with a name, as Aurora and the Creature Wizard list them: a
    // row without one is `DELETED`, `INVALID_RACE`, CEP's `CEP_RESERVED`.)
    let races = f.choices("racialtypes", Some("Name"), None);
    let appearances = f.choices("appearance", Some("STRING_REF"), Some("LABEL"));
    let appearances = f.appearance_rows(ui.ctx(), mg_rules::ObjectKind::Creature, &appearances);
    let phenotypes = f.choices("phenotype", Some("Name"), Some("Label"));
    let genders = f.choices("gender", Some("NAME"), Some("GENDER"));
    let key = f.key;
    // (A section whose fields the project hides is left out, its heading
    // too; Race and Appearance keeps Preview.)
    let sections: Vec<usize> =
        (0..BASIC_SECTIONS.len()).filter(|s| *s == 1 || f.any_shown(BASIC_FIELDS[*s])).collect();
    mg_uikit::form::FormColumns::new(f.id("utc-basic")).show(ui, sections.len(), |ui, i| {
        let s = sections[i];
        super::section(ui, BASIC_SECTIONS[s], ("utc-basic", key, s), |ui| match s {
            0 => {
                for (text, label, last) in
                    [("First name", "FirstName", false), ("Last name", "LastName", true)]
                {
                    f.row(ui, text, label, |f, ui, name| {
                        f.locstring_then(ui, name, label, |f, ui| {
                            random_name_button(f, ui, name, label, last);
                        });
                    });
                }
                f.row(ui, "Tag", "Tag", |f, ui, name| f.tag(ui, name, "Tag"));
            }
            1 => {
                f.row(ui, "Race", "Race", |f, ui, name| {
                    f.choice(ui, name, "Race", &races, FieldType::Byte);
                });
                f.row(ui, "Appearance", "Appearance_Type", |f, ui, _| {
                    super::row(ui, |ui| {
                        let before = f.app.actions.len();
                        let what = "Appearance_Type";
                        f.appearance_choice(ui, what, &appearances, FieldType::Word, true);
                        if f.app.actions.len() > before
                            && let Some(Action::Apply(mut set)) = f.app.actions.pop()
                        {
                            with_a_body(f.app, &mut set.edits);
                            with_its_portrait(f.app, &mut set.edits);
                            f.app.actions.push(Action::Apply(set));
                        }
                        f.gallery_button(ui, crate::appearance_gallery::Kind::Creature);
                    });
                });
                f.model_warning(ui, mg_rules::ObjectKind::Creature);
                f.row(ui, "Phenotype", "Phenotype", |f, ui, name| {
                    f.choice(ui, name, "Phenotype", &phenotypes, FieldType::Int);
                });
                f.row(ui, "Gender", "Gender", |f, ui, name| {
                    f.choice(ui, name, "Gender", &genders, FieldType::Byte);
                });
                // (Aurora has it on Advanced: here with the gender, as
                // builders asked.)
                f.row(ui, "Sound set", "SoundSetFile", |f, ui, _| sound_set(f, ui));
                crate::widgets::field_label(ui, "");
                situated::preview_button(f, ui);
                ui.end_row();
            }
            2 => {
                f.row(ui, "Challenge rating", "ChallengeRating", |f, ui, _| rating_label(f, ui));
                f.row(ui, "Category", "PaletteID", |f, ui, _| {
                    f.category(ui, BlueprintKind::Creature);
                });
                // (Aurora has it on Advanced: here, as builders asked.)
                f.row(ui, "Faction", "FactionID", |f, ui, name| {
                    super::row(ui, |ui| {
                        situated::faction(f, ui, name, "FactionID");
                        if ui.small_button("Edit Factions").clicked() {
                            f.app.actions.push(Action::OpenTab(Tab::Factions));
                        }
                    });
                });
            }
            3 => f.row(ui, "Portrait", "PortraitId", |f, ui, _| situated::portrait(f, ui)),
            _ => {
                f.row(ui, "Conversation", "Conversation", |f, ui, _| f.conversation(ui));
                if let Some(shown) = f.field("No interrupt", "Interruptable") {
                    crate::widgets::field_label(ui, "");
                    f.mark_mixed(ui, "Interruptable");
                    let mut no_interrupt = f.root.integer("Interruptable").unwrap_or(1) == 0;
                    if shown.tipped(ui.check_box(&mut no_interrupt, shown.name.as_str())).changed()
                    {
                        let v = i64::from(!no_interrupt);
                        f.set_int(&shown.name, "Interruptable", v, FieldType::Byte);
                    }
                    ui.end_row();
                }
            }
        });
    });
    // (The description across the page, under the columns.)
    if let Some(shown) = f.field("Description", "Description") {
        ui.add_space(mg_uikit::form::SECTIONS_GAP);
        f.locstring_memo(ui, &shown.name, "Description");
    }
}

/// The dice after a name: a random name from the race's letter tables.
fn random_name_button(f: &mut Form<'_>, ui: &mut Ui, what: &str, label: &str, last: bool) {
    if !crate::widgets::icon_button(ui, mg_uikit::Icon::Dice, "Random Name", "Random name")
        .clicked()
    {
        return;
    }
    let race = f.root.integer("Race").unwrap_or(6).max(0) as u32;
    let gender = f.root.integer("Gender").unwrap_or(0).clamp(0, 255) as u8;
    let name = f
        .app
        .game
        .as_deref()
        .and_then(|g| g.random_name(race, gender, last, &mut fastrand::Rng::new()));
    if let Some(n) = name {
        let current = f.root.locstring(label).cloned().unwrap_or_default();
        f.set_typed(what, label, Value::LocString(crate::text::with_edited_text(current, &n)));
    }
}

fn statistics(f: &mut Form<'_>, ui: &mut Ui) {
    let Some(stats) =
        f.app.game.as_deref().map(|g| g.creature_stats(&CreatureSheet::from_gff(&f.root)))
    else {
        return;
    };
    let speeds = f.choices("creaturespeed", Some("Name"), Some("Label"));
    // (Ability Scores and Saves, then Armor Class and Hit Points, where
    // the page has two columns, as the Creature board; in one, Ability
    // Scores, Armor Class, Hit Points, Saves, as WideCreature.)
    let columns = mg_uikit::form::form_columns(ui.available_width());
    let order: [usize; 4] = if columns > 1 { [0, 3, 1, 2] } else { [0, 1, 2, 3] };
    mg_uikit::form::FormColumns::new(f.id("utc-statistics")).columns(columns).keys(order).show(
        ui,
        4,
        |ui, s| {
            match order[s] {
                0 => {
                    let names = [
                        "Strength",
                        "Dexterity",
                        "Constitution",
                        "Intelligence",
                        "Wisdom",
                        "Charisma",
                    ];
                    let fields: Vec<(&str, &str)> = names.into_iter().zip(ABILITIES).collect();
                    // (Each hidden by the project: the section left out.)
                    if !f.any_shown(&fields) {
                        return;
                    }
                    crate::widgets::section_heading(ui, "Ability Scores");
                    // (In a narrow room, the Properties panel's: the total and its bonus
                    // in one column, "12 (+1)", the racial modifier in its tip.)
                    let narrow = super::narrow(ui);
                    egui::Grid::new(("utc-abilities", f.key, narrow))
                        .num_columns(if narrow { 3 } else { 5 })
                        .spacing([if narrow { 8.0 } else { 16.0 }, 4.0])
                        .striped(true)
                        .show(ui, |ui| {
                            let heads: &[&str] = match narrow {
                                true => &["", "Base", "Total"],
                                false => &["", "Base", "Racial modifier", "Total", "Bonus"],
                            };
                            for h in heads {
                                ui.strong(*h);
                            }
                            ui.end_row();
                            for (i, (text, label)) in fields.iter().enumerate() {
                                f.row(ui, text, label, |f, ui, name| {
                                    f.spin(ui, name, label, 3..=100);
                                    let (racial, total) =
                                        (signed(stats.racial[i]), stats.totals[i]);
                                    let bonus = signed(modifier(total));
                                    if narrow {
                                        ui.label(format!("{total} ({bonus})")).on_hover_text(
                                            format!("Racial modifier {racial}, bonus {bonus}"),
                                        );
                                    } else {
                                        ui.label(racial);
                                        ui.label(total.to_string());
                                        ui.label(bonus);
                                    }
                                });
                            }
                        });
                }
                1 => {
                    crate::widgets::section_heading(ui, "Armor Class");
                    super::form_grid(ui, ("utc-ac", f.key)).labels().spacing([16.0, 4.0]).show(
                        ui,
                        |ui| {
                            // (Aurora takes up to 1000 here, more than the byte the file
                            // keeps; a byte is the most that is kept.)
                            f.row(ui, "Natural AC", "NaturalAC", |f, ui, name| {
                                f.spin(ui, name, "NaturalAC", 0..=255);
                            });
                            for (label, v) in [
                                ("Base", "10".to_string()),
                                ("Dexterity bonus", signed(stats.ac_dex)),
                                ("Size modifier", signed(stats.ac_size)),
                                ("Total armor class", stats.ac.to_string()),
                            ] {
                                crate::widgets::field_label(ui, label);
                                ui.label(v);
                                ui.end_row();
                            }
                        },
                    );
                }
                2 => {
                    crate::widgets::section_heading(ui, "Hit Points");
                    super::form_grid(ui, ("utc-hp", f.key)).labels().spacing([16.0, 4.0]).show(
                        ui,
                        |ui| {
                            // The current hit points follow the base (and are
                            // hidden or named with it).
                            f.row(ui, "Base hit points", "HitPoints", |f, ui, name| {
                                f.mark_mixed(ui, "HitPoints");
                                if let Some(v) = spin_number(ui, f.int("HitPoints"), 1..=10_000) {
                                    f.set_many(
                                        name,
                                        &[
                                            ("HitPoints", v, FieldType::Short),
                                            ("CurrentHitPoints", v, FieldType::Short),
                                        ],
                                    );
                                }
                            });
                            crate::widgets::field_label(ui, "Hit point bonuses");
                            ui.label(signed(stats.hp_bonus));
                            ui.end_row();
                            crate::widgets::field_label(ui, "Total hit points");
                            ui.label(stats.max_hit_points.to_string());
                            ui.end_row();
                            f.row(ui, "Movement rate", "WalkRate", |f, ui, name| {
                                f.choice(ui, name, "WalkRate", &speeds, FieldType::Int);
                            });
                        },
                    );
                }
                _ => {
                    let saves =
                        [("Fortitude", "fortbonus"), ("Reflex", "refbonus"), ("Will", "willbonus")];
                    if !f.any_shown(&saves) {
                        return;
                    }
                    crate::widgets::section_heading(ui, "Saves");
                    // (Narrow: the base and the modifier in the total's tip.)
                    let narrow = super::narrow(ui);
                    let grid = egui::Grid::new(("utc-saves", f.key, narrow));
                    let grid = grid.num_columns(if narrow { 3 } else { 5 });
                    grid.spacing([if narrow { 8.0 } else { 16.0 }, 4.0]).show(ui, |ui| {
                        let heads: &[&str] = match narrow {
                            true => &["", "Bonus", "Total"],
                            false => &["", "Base", "Modifier", "Bonus", "Total"],
                        };
                        for h in heads {
                            ui.strong(*h);
                        }
                        ui.end_row();
                        for (i, (text, label)) in saves.into_iter().enumerate() {
                            f.row(ui, text, label, |f, ui, name| {
                                if !narrow {
                                    ui.label(stats.saves_base[i].to_string());
                                    ui.label(signed(stats.saves_modifier[i]));
                                }
                                // (To 250, as Aurora; below 0, which Aurora's field doesn't
                                // go, for the penalties files have.)
                                f.mark_mixed(ui, label);
                                if let Some(v) = spin_number(ui, f.int(label), -100..=250) {
                                    f.set_int(name, label, v, FieldType::Short);
                                }
                                let base = (stats.saves_base[i], signed(stats.saves_modifier[i]));
                                let total = ui.label(stats.saves[i].to_string());
                                if narrow {
                                    total.on_hover_text(format!(
                                        "Base {}, modifier {}",
                                        base.0, base.1
                                    ));
                                }
                            });
                        }
                    });
                }
            }
        },
    );
    // (Combat, what the game works out of them all, last, across the
    // columns: the board's sections keep their places.)
    combat_section(f, ui);
}

fn signed(v: i32) -> String {
    if v > 0 { format!("+{v}") } else { v.to_string() }
}

/// Body parts: (label, field, capart.2da model name).
const BODY_PARTS: [(&str, &str, &str); 19] = [
    ("Head", "Appearance_Head", "head"),
    ("Neck", "BodyPart_Neck", "neck"),
    ("Torso", "BodyPart_Torso", "chest"),
    ("Pelvis", "BodyPart_Pelvis", "pelvis"),
    ("Belt", "BodyPart_Belt", "belt"),
    ("Right shoulder", "BodyPart_RShoul", "shor"),
    ("Left shoulder", "BodyPart_LShoul", "shol"),
    ("Right bicep", "BodyPart_RBicep", "bicepr"),
    ("Left bicep", "BodyPart_LBicep", "bicepl"),
    ("Right forearm", "BodyPart_RFArm", "forer"),
    ("Left forearm", "BodyPart_LFArm", "forel"),
    ("Right hand", "BodyPart_RHand", "handr"),
    ("Left hand", "BodyPart_LHand", "handl"),
    ("Right thigh", "BodyPart_RThigh", "legr"),
    ("Left thigh", "BodyPart_LThigh", "legl"),
    ("Right shin", "BodyPart_RShin", "shinr"),
    ("Left shin", "BodyPart_LShin", "shinl"),
    // The creature's right foot really is `ArmorPart_RFoot`.
    ("Right foot", "ArmorPart_RFoot", "footr"),
    ("Left foot", "BodyPart_LFoot", "footl"),
];

/// Whether choosing a part-based appearance will add a body. A part
/// explicitly set to zero already describes a body.
pub(crate) fn needs_body(creature: &Struct) -> bool {
    BODY_PARTS.iter().all(|(_, field, _)| part_number(creature, field).is_none())
}

pub(crate) fn part_based(appearance: &mg_2da::TwoDa, row: i64) -> bool {
    usize::try_from(row)
        .ok()
        .and_then(|r| appearance.get(r, "MODELTYPE"))
        .is_some_and(|t| t.starts_with(['P', 'p']))
}

/// A body for a creature given a part-based appearance that has none: to
/// each edit that sets `Appearance_Type` to a body of parts, on a creature
/// that keeps no body part at all (one made with a single model: the
/// game's bandit), the parts are added as a creature new in Aurora has
/// them: 1, and no belt or shoulders. The game draws no body for such a
/// creature without them (`client_render.rs`, `MG_NO_BODY`), which an
/// armor hides until it is taken off, and no head without its
/// `Appearance_Head` (`heads_look`).
pub(crate) fn with_a_body(app: &mut Moonglow, edits: &mut Vec<Edit>) {
    let Some(game) = app.game.clone() else { return };
    let Ok(appearance) = game.table("appearance") else { return };
    let Some(ws) = app.ws.as_mut() else { return };
    let mut more = Vec::new();
    for e in edits.iter() {
        let Edit::SetField { key, path, label, value: Some(value) } = e else { continue };
        let mut set = Struct::new(0);
        set.set(label, value.clone());
        if !set.integer("Appearance_Type").is_some_and(|r| part_based(&appearance, r)) {
            continue;
        }
        let Ok(doc) = ws.doc(key) else { continue };
        let Some(creature) = path.get(&doc.root) else { continue };
        if !needs_body(creature) {
            continue;
        }
        for (_, field, mdlname) in BODY_PARTS {
            let bare = matches!(mdlname, "belt" | "shor" | "shol");
            more.push(Edit::SetField {
                key: *key,
                path: path.clone(),
                label: field.to_string(),
                value: Some(Value::Byte(u8::from(!bare))),
            });
        }
    }
    edits.extend(more);
}

/// The portrait of a creature's new appearance, with Options › General ›
/// Set a creature's portrait with its appearance (off by default): to
/// each edit that sets `Appearance_Type`,
/// the portraits.2da row its appearance.2da row names
/// ([`mg_rules::appearance::appearance_portrait`]), in `PortraitId` and,
/// where the creature keeps one (older files), `Portrait`, as Select
/// Portrait sets them. A row that names none, or none portraits.2da has,
/// leaves the portrait as it is.
pub(crate) fn with_its_portrait(app: &mut Moonglow, edits: &mut Vec<Edit>) {
    if !app.settings.appearance_portrait {
        return;
    }
    let Some(game) = app.game.clone() else { return };
    let (Ok(appearance), Ok(portraits)) = (game.table("appearance"), game.table("portraits"))
    else {
        return;
    };
    let Some(ws) = app.ws.as_mut() else { return };
    let mut more = Vec::new();
    for e in edits.iter() {
        let Edit::SetField { key, path, label, value: Some(value) } = e else { continue };
        let mut set = Struct::new(0);
        set.set(label, value.clone());
        let Some(row) = set.integer("Appearance_Type").and_then(|r| usize::try_from(r).ok()) else {
            continue;
        };
        let Some(portrait) =
            mg_rules::appearance::appearance_portrait(&appearance, &portraits, row)
        else {
            continue;
        };
        let Ok(doc) = ws.doc(key) else { continue };
        let Some(creature) = path.get(&doc.root) else { continue };
        let field = |label: &str, value| Edit::SetField {
            key: *key,
            path: path.clone(),
            label: label.to_string(),
            value: Some(value),
        };
        let id = super::integer(creature.get("PortraitId"), portrait as i64, FieldType::Word);
        more.push(field("PortraitId", id));
        let base = portraits.get(portrait, "BaseResRef").unwrap_or_default().to_lowercase();
        if creature.get("Portrait").is_some()
            && let Ok(r) = ResRef::from_str(&format!("po_{base}"))
        {
            more.push(field("Portrait", Value::resref(r)));
        }
    }
    edits.extend(more);
}

/// The model prefixes of a part-based creature's body, if it is one: its
/// phenotype's skeleton (`pmh7`), then the phenotype's `DefaultPhenoType`'s
/// (`pmh0`), where the game and the preview look for a part the first
/// lacks ([`mg_rules::models::skeletons`]).
fn body_prefix(f: &Form<'_>, game: &GameData) -> Option<[String; 2]> {
    let appearance = game.table("appearance").ok()?;
    let (gender, phenotype) = (game.table("gender").ok(), game.table("phenotype").ok());
    mg_rules::models::skeletons(&f.root, &appearance, gender.as_deref(), phenotype.as_deref())
}

/// The Appearance page: the wings, tail and colors, and the body parts
/// where the appearance has them; what there is to say about the
/// appearance over them. (The creature as it looks now is the Preview
/// panel's, M4's U11: the Creature board's Right Dock.)
fn appearance(f: &mut Form<'_>, ui: &mut Ui) {
    let Some(game) = f.app.game.clone() else { return };
    let prefix = body_prefix(f, &game);
    if prefix.is_none() {
        ui.weak("This appearance is a single model: it has no body parts.");
    }
    appearance_fields(f, ui, &game, prefix.as_ref());
}

/// Compare the effective number, since two EE parts can have the same
/// byte (255), and a missing wide field can still mean the same number.
fn mixed_part(f: &mut Form<'_>, field: &str, current: i64) -> bool {
    if f.also.is_empty() || f.also.len() > super::MIXED_LIMIT {
        return false;
    }
    let Some(ws) = f.app.ws.as_mut() else { return false };
    let wide = mg_rules::items::wide_label(field);
    f.also.iter().any(|(key, path)| {
        let other = ws.doc(key).ok().and_then(|d| path.get(&d.root));
        other.and_then(|c| c.integer(&wide).or_else(|| c.integer(field))).unwrap_or(0) != current
    })
}

/// The Appearance page's fields: wings, tail and colors, then the body
/// parts of an appearance that has them (`prefix`: its parts' models',
/// [`body_prefix`]).
fn appearance_fields(f: &mut Form<'_>, ui: &mut Ui, game: &GameData, prefix: Option<&[String; 2]>) {
    let wings = f.choices("wingmodel", None, Some("LABEL"));
    let tails = f.choices("tailmodel", None, Some("LABEL"));
    super::form_grid(ui, ("utc-extras", f.key)).spacing([12.0, 6.0]).show(ui, |ui| {
        for (text, label, list) in [("Wings", "Wings_New", &wings), ("Tail", "Tail_New", &tails)] {
            f.row(ui, text, label, |f, ui, name| f.choice(ui, name, label, list, FieldType::Dword));
        }
        for (text, label, palette) in [
            ("Skin color", "Color_Skin", "pal_skin01"),
            ("Hair color", "Color_Hair", "pal_hair01"),
            ("Tattoo 1 color", "Color_Tattoo1", "pal_tattoo01"),
            ("Tattoo 2 color", "Color_Tattoo2", "pal_tattoo01"),
        ] {
            f.row(ui, text, label, |f, ui, name| f.palette_color(ui, game, name, label, palette));
        }
        if super::scale::row(f, ui) {
            ui.end_row();
        }
    });
    super::scale::note(f, ui);
    let Some(prefix) = prefix else { return };
    let parts: Vec<_> = BODY_PARTS
        .iter()
        .enumerate()
        .filter_map(|(i, &(text, field, _))| Some((i, f.field(text, field)?)))
        .collect();
    if parts.is_empty() {
        return;
    }
    ui.add_space(crate::widgets::SECTION_GAP);
    crate::widgets::section_heading(ui, "Body Parts");
    let parts_choices: std::sync::Arc<Vec<Vec<mg_rules::Choice>>> = super::kept_for_key(
        ui.ctx(),
        egui::Id::unique(("utc-body-parts", prefix)),
        &f.app.load_order,
        || {
            let single = prefix[0] == prefix[1];
            let load_order = f.app.load_order;
            let built: Vec<Vec<mg_rules::Choice>> = BODY_PARTS
                .iter()
                .map(|(_, _, part)| {
                    let mut numbers: Vec<u16> = Vec::new();
                    for skeleton in prefix.iter().take(if single { 1 } else { 2 }) {
                        let models = format!("{skeleton}_{part}");
                        numbers.extend(
                            super::item::model_numbers(ui, game, load_order, &models).iter(),
                        );
                    }
                    numbers.sort_unstable();
                    numbers.dedup();
                    situated::part_choices(&numbers, |n| n.to_string())
                })
                .collect();
            std::sync::Arc::new(built)
        },
    );
    let mut numbers = [(0, false); BODY_PARTS.len()];
    for &(i, _) in &parts {
        let label = BODY_PARTS[i].1;
        let current = part_number(&f.root, label).unwrap_or(0);
        numbers[i] = (current, mixed_part(f, label, current));
    }
    // Above the mixed marker limit an explicit pick still applies to all.
    let large_group = f.also.len() > super::MIXED_LIMIT;
    // One list of visible fields and one list of numbers for both ways
    // of choosing. A project can hide a slot or give it another name.
    let lists = |f: &mut Form<'_>, ui: &mut Ui| {
        super::form_grid(ui, ("utc-parts", f.key)).spacing([12.0, 4.0]).show(ui, |ui| {
            for (i, shown) in &parts {
                let label = BODY_PARTS[*i].1;
                let (current, mixed) = numbers[*i];
                shown.label(ui);
                if mixed {
                    f.paint_mixed(ui, label);
                }
                if let Some(v) = situated::pick_part(
                    ui,
                    f.picks(),
                    label,
                    &parts_choices[*i],
                    current,
                    mixed || large_group,
                ) {
                    super::item::set_part(f, &shown.name, &[label], v);
                }
                ui.end_row();
            }
        });
    };
    let pictures = |f: &mut Form<'_>, ui: &mut Ui, list_bottom| {
        use crate::model_view::{Body, Pictured};
        let id = f.id("utc-part-gallery");
        let titles: Vec<_> = parts.iter().map(|(i, shown)| (*i, shown.name.as_str())).collect();
        let (at, text) = super::part_gallery::tabs(ui, id, &titles, 0);
        let field = BODY_PARTS[at].1;
        let (current, mixed) = numbers[at];
        if mixed {
            ui.horizontal_wrapped(|ui| {
                super::mixed_mark(ui, super::MIXED_TIP);
                ui.weak(format!("{text} differs. The pictures show the first creature."));
            });
        }
        let body = Body::of(&f.root);
        let gallery = super::part_gallery::Pictures {
            id: id.with((at, prefix)),
            text,
            choices: &parts_choices[at],
            current,
            list_bottom,
            kind: mg_uikit::Icon::Creature,
            detailed: false,
        };
        if let Some(n) = gallery.pick(ui, &mut f.app.thumbnails, |_, n| {
            (n != 0).then_some(Pictured::BodyPart(body, field, n))
        }) && (n != current || mixed || large_group)
        {
            super::item::set_part(f, text, &[field], n);
        }
    };
    // Beside the lists where both fit. In a narrow window keep the
    // pictures in reach without scrolling past nineteen lists.
    if !super::narrow(ui) && ui.available_width() >= 800.0 {
        ui.horizontal_top(|ui| {
            let column = ui.vertical(|ui| lists(f, ui));
            ui.add_space(12.0);
            ui.vertical(|ui| pictures(f, ui, Some(column.response.rect.bottom())));
        });
    } else {
        pictures(f, ui, None);
        lists(f, ui);
    }
}

/// Alignment presets: (name, `GoodEvil`, `LawfulChaotic`).
const ALIGNMENTS: [(&str, i64, i64); 9] = [
    ("Lawful Good", 100, 100),
    ("Neutral Good", 100, 50),
    ("Chaotic Good", 100, 0),
    ("Lawful Neutral", 50, 100),
    ("True Neutral", 50, 50),
    ("Chaotic Neutral", 50, 0),
    ("Lawful Evil", 0, 100),
    ("Neutral Evil", 0, 50),
    ("Chaotic Evil", 0, 0),
];

fn classes(f: &mut Form<'_>, ui: &mut Ui) {
    let base = f.path.clone();
    let key = f.key;
    let all = f.choices("classes", Some("Name"), Some("Label"));
    let packages = f.choices("packages", Some("Name"), Some("Label"));
    let list: Vec<Struct> = f.root.list("ClassList").unwrap_or(&[]).to_vec();
    let domains = f.choices("domains", Some("Name"), Some("Label"));
    let schools = f.choices("spellschools", Some("StringRef"), Some("Label"));
    // What classes.2da says a class picks or has.
    let classes_2da = f.app.game.as_deref().and_then(|g| g.table("classes").ok());
    let class_int = |class: i64, column: &str| {
        let t = classes_2da.as_ref()?;
        t.get_int(usize::try_from(class).ok()?, column).map(i64::from)
    };
    // Alignment: a preset, and the two axes (WideCreature's sections:
    // Alignment, Classes, Associates).
    let (ge, lc) = (f.int("GoodEvil"), f.int("LawfulChaotic"));
    let axes = [("Good–Evil", "GoodEvil"), ("Lawful–Chaotic", "LawfulChaotic")];
    // (The presets set both axes: the section shown while either is.)
    let axes_shown = f.any_shown(&axes);
    if axes_shown {
        super::section(ui, "Alignment", ("utc-alignment", key), |ui| {
            crate::widgets::field_label(ui, "Alignment");
            let shown = ALIGNMENTS
                .iter()
                .find(|(_, g, l)| *g == ge && *l == lc)
                .map_or_else(|| "(custom)".to_string(), |(n, _, _)| (*n).to_string());
            // (A custom alignment is none of them: the arrows go to the first.)
            let mut pick = (ge, lc);
            let presets = ALIGNMENTS.map(|(_, g, l)| (g, l));
            crate::widgets::dropdown(("utc-align", key)).selected_text(shown).show(
                ui,
                &mut pick,
                &presets,
                |p| ALIGNMENTS.iter().find(|a| (a.1, a.2) == *p).map_or("", |a| a.0),
            );
            if pick != (ge, lc) {
                let (g, l) = pick;
                f.set_many(
                    "Alignment",
                    &[("GoodEvil", g, FieldType::Byte), ("LawfulChaotic", l, FieldType::Byte)],
                );
            }
            ui.end_row();
            for (text, label) in axes {
                f.row(ui, text, label, |f, ui, name| f.number(ui, name, label, 0..=100));
            }
        });
        ui.add_space(mg_uikit::form::SECTIONS_GAP);
    }
    if f.list_heading(ui, "Classes", "ClassList") {
        let cols = ClassColumns::of(f);
        if f.several() {
            classes_together(f, ui, &cols, &all, &domains, &schools, &class_int);
        } else {
            class_list(f, ui, &cols, &list, &all, &domains, &schools, &class_int);
        }
        if ui
            .add_enabled(!f.several(), egui::Button::new("Levelup Wizard…"))
            .on_hover_text("Level up using the packages for this creature's classes")
            .on_disabled_hover_text("It levels one creature up at a time")
            .clicked()
        {
            crate::levelup_view::open(f.app, key, base);
        }
        ui.add_space(mg_uikit::form::SECTIONS_GAP);
    }
    crate::widgets::section_heading(ui, "Associates");
    associates(f, ui, &list, &class_int);
    if let Some(shown) = f.field("Default package for autolevelup", "StartingPackage") {
        super::row(ui, |ui| {
            shown.label(ui);
            f.choice(ui, &shown.name, "StartingPackage", &packages, FieldType::Byte);
        });
    }
}

/// The Classes list's columns as the project shows them: the class (its
/// rows' "Class 1", which the project cannot hide), the level, a cleric's
/// domains (`row:Domains`: Domain1 and Domain2), and a wizard's school.
struct ClassColumns {
    class: FieldShown,
    level: Option<FieldShown>,
    domains: Option<FieldShown>,
    school: Option<FieldShown>,
}

impl ClassColumns {
    fn of(f: &mut Form<'_>) -> ClassColumns {
        ClassColumns {
            class: f.column_kept("Class", "ClassList/Class"),
            level: f.column("Level", "ClassList/ClassLevel"),
            domains: f.field("Domains", "row:Domains"),
            school: f.column("School", "ClassList/School"),
        }
    }

    /// Row `i`'s label: "Class 1", with the project's tip.
    fn row_label(&self, ui: &mut Ui, i: usize) {
        let r = ui.label(format!("{} {}", self.class.name, i + 1));
        self.class.tipped(r);
    }

    /// The name of row `i`'s level: "Class 1 level".
    fn level_name(&self, i: usize) -> String {
        let level = self.level.as_ref().map_or("level".into(), |l| l.name.to_lowercase());
        format!("{} {} {level}", self.class.name, i + 1)
    }

    /// The name of a change to a column, `own` where the project gives it
    /// none ("Class level"; Undo's).
    fn what<'a>(shown: Option<&'a FieldShown>, own: &'a str) -> &'a str {
        shown.filter(|s| s.renamed).map_or(own, |s| s.name.as_str())
    }

    /// The header over the level column, in a wide grid of rows: where a
    /// project renames or explains it, else none (the rows' names say it).
    fn header(&self, ui: &mut Ui, rows: usize) {
        let Some(level) = self.level.as_ref().filter(|l| l.renamed || l.tip.is_some()) else {
            return;
        };
        if rows == 0 {
            return;
        }
        ui.label("");
        ui.label("");
        level.column(ui);
        ui.end_row();
    }
}

/// One creature's classes: each with its level, a cleric's domains, a
/// wizard's school; Add Class.
#[allow(clippy::too_many_arguments)]
fn class_list(
    f: &mut Form<'_>,
    ui: &mut Ui,
    cols: &ClassColumns,
    list: &[Struct],
    all: &[Choice],
    domains: &[Choice],
    schools: &[Choice],
    class_int: &dyn Fn(i64, &str) -> Option<i64>,
) {
    let base = f.path.clone();
    let key = f.key;
    let picks = f.picks();
    // (This one alone, as the rule for several takes them.)
    let this = f.list_targets();
    let mut refused = None;
    let mut edits: Vec<(&str, Vec<Edit>)> = Vec::new();
    // (In a narrow room, the Properties panel's: the level and Remove on a
    // row under the class.)
    let narrow = super::narrow(ui);
    let grid =
        egui::Grid::new(("utc-classes", key, narrow)).num_columns(if narrow { 2 } else { 4 });
    grid.spacing([12.0, 6.0]).show(ui, |ui| {
        if !narrow {
            cols.header(ui, list.len());
        }
        for (i, c) in list.iter().enumerate() {
            let path = base.clone().item("ClassList", i);
            cols.row_label(ui, i);
            let class = c.integer("Class").unwrap_or(0);
            if let Some(v) = situated::pick(ui, picks, &format!("class{i}"), all, class) {
                // By the rule several creatures' classes are changed by
                // (`lists::change_class`): not to a class it has already,
                // which this let through, and in the field's own type.
                match i32::try_from(v) {
                    Ok(to) => {
                        let out = lists::change_class(&this, class, to);
                        refused = out.left.first().map(|why| format!("Class not changed: {why}"));
                        if !out.edits.is_empty() {
                            edits.push((ClassColumns::what(Some(&cols.class), "Class"), out.edits));
                        }
                    }
                    Err(_) => refused = Some(format!("Class not changed: row {v} is no class")),
                }
            }
            let level = c.integer("ClassLevel").unwrap_or(1);
            let mut row_edits: Vec<(&str, Vec<Edit>)> = Vec::new();
            let mut level_and_remove = |ui: &mut Ui| {
                if let Some(shown) = &cols.level {
                    crate::widgets::name_number_field(ui, &cols.level_name(i));
                    let r = ui.scope(|ui| spin_number(ui, level, 1..=60));
                    shown.tipped(r.response);
                    if let Some(v) = r.inner {
                        row_edits.push((
                            ClassColumns::what(Some(shown), "Class level"),
                            vec![set(key, &path, "ClassLevel", Value::Short(v as i16))],
                        ));
                    }
                }
                if ui.add_enabled(list.len() > 1, egui::Button::new("Remove").small()).clicked() {
                    row_edits.push((
                        "Remove class",
                        vec![Edit::remove_item(key, base.clone(), "ClassList", i)],
                    ));
                }
            };
            if narrow {
                ui.end_row();
                ui.label("");
                ui.horizontal(|ui| level_and_remove(ui));
            } else {
                level_and_remove(ui);
            }
            edits.extend(row_edits);
            ui.end_row();
            // A cleric's domains, a wizard's school (classes.2da PickDomains,
            // PickSchool); the game reads them (engine_ee_fields.rs). On a
            // row of their own, under the class: beside it, the second
            // domain was at a narrow window's edge.
            if class_int(class, "PickDomains") == Some(1)
                && let Some(shown) = &cols.domains
            {
                shown.label(ui);
                super::row(ui, |ui| {
                    for (n, label) in ["Domain1", "Domain2"].into_iter().enumerate() {
                        let name = format!("class{i}-domain{n}");
                        if let Some(v) = optional_pick(ui, picks, &name, domains, c.integer(label))
                        {
                            match byte_row(v, "domains.2da") {
                                Ok(row) => edits.push((
                                    ClassColumns::what(Some(shown), "Domain"),
                                    vec![set(key, &path, label, row)],
                                )),
                                Err(why) => refused = Some(why),
                            }
                        }
                    }
                });
                ui.end_row();
            } else if class_int(class, "PickSchool") == Some(1)
                && let Some(shown) = &cols.school
            {
                shown.label(ui);
                let current = c.integer("School");
                if let Some(v) =
                    optional_pick(ui, picks, &format!("class{i}-school"), schools, current)
                {
                    match byte_row(v, "spellschools.2da") {
                        Ok(row) => edits.push((
                            ClassColumns::what(Some(shown), "School"),
                            vec![set(key, &path, "School", row)],
                        )),
                        Err(why) => refused = Some(why),
                    }
                }
                ui.end_row();
            }
        }
    });
    // EE creatures take up to 8 classes.
    if ui.add_enabled(list.len() < 8, egui::Button::new("Add Class")).clicked() {
        let taken: Vec<i64> = list.iter().filter_map(|c| c.integer("Class")).collect();
        let class = all.iter().map(|c| c.row as i64).find(|r| !taken.contains(r)).unwrap_or(0);
        let mut s = Struct::new(mg_schema::utc::CLASS_LIST.item_id);
        s.set("Class", Value::Int(class as i32));
        s.set("ClassLevel", Value::Short(1));
        edits.push((
            "Add class",
            vec![Edit::insert_item(key, base.clone(), "ClassList", list.len(), s)],
        ));
    }
    if let Some(why) = refused {
        f.app.log.warn(why);
    }
    for (what, e) in edits {
        f.app.actions.push(Action::Apply(Command::new(what, e)));
    }
}

/// The classes of several creatures edited together: every class any of
/// them has, ≠ with how many where some do. A level, domain or school is
/// set on each that has the class; the class changed is changed on each
/// (not where it has the new one already); Remove takes it from each
/// (but a creature's only class); Add Class and Give to All add it where
/// it lacks and there is room.
fn classes_together(
    f: &mut Form<'_>,
    ui: &mut Ui,
    cols: &ClassColumns,
    all: &[Choice],
    domains: &[Choice],
    schools: &[Choice],
    class_int: &dyn Fn(i64, &str) -> Option<i64>,
) {
    let key = f.key;
    let picks = f.picks();
    let targets = f.list_targets();
    let total = targets.len();
    let merged = lists::merged(&targets, "ClassList", lists::class);
    let mut change: Option<(&str, lists::Outcome, &str)> = None;
    // (In a narrow room: the level and the buttons on a row under the
    // class.)
    let narrow = super::narrow(ui);
    let grid =
        egui::Grid::new(("utc-classes", key, narrow)).num_columns(if narrow { 2 } else { 4 });
    grid.spacing([12.0, 6.0]).show(ui, |ui| {
        if !narrow {
            cols.header(ui, merged.len());
        }
        for (i, m) in merged.iter().enumerate() {
            let class = m.key;
            let is = move |e: &Struct| lists::class(e) == Some(class);
            let c = &m.entry;
            cols.row_label(ui, i);
            if let Some(v) = situated::pick(ui, picks, &format!("class{i}"), all, class) {
                let what = ClassColumns::what(Some(&cols.class), "Class");
                change = Some((what, lists::change_class(&targets, class, v as i32), "Set on"));
            }
            let level = c.integer("ClassLevel").unwrap_or(1);
            let level_of = |e: &Struct| e.integer("ClassLevel");
            let differs = lists::differs(&targets, "ClassList", is, level_of);
            if narrow {
                ui.end_row();
                ui.label("");
            }
            super::row(ui, |ui| {
                let Some(shown) = &cols.level else { return };
                f.mark_if(ui, &format!("ClassLevel#{class}"), differs);
                crate::widgets::name_number_field(ui, &cols.level_name(i));
                let r = ui.scope(|ui| spin_number(ui, level, 1..=60));
                shown.tipped(r.response);
                if let Some(v) = r.inner {
                    let out = lists::set(&targets, "ClassList", is, &["ClassLevel"], |e, l| {
                        Some(lists::like(e.get(l), v, Value::Short(0)))
                    });
                    change = Some((ClassColumns::what(Some(shown), "Class level"), out, "Set on"));
                }
            });
            if narrow {
                ui.end_row();
                ui.label("");
            }
            super::row(ui, |ui| {
                if ui.small_button("Remove").clicked() {
                    change = Some((
                        "Remove class",
                        lists::remove_class(&targets, class as i32),
                        "Taken from",
                    ));
                }
                super::entry_mark(ui, m.having.len(), total);
                if !m.all(total)
                    && ui
                        .small_button("Give to All")
                        .on_hover_text(super::creature_lists::GIVE_TIP)
                        .clicked()
                {
                    let out = lists::add_class(&targets, class as i32, level as i16);
                    change = Some(("Add class", out, "Added to"));
                }
            });
            ui.end_row();
            // A cleric's domains, a wizard's school, set on each that has
            // the class.
            let mut picked = |ui: &mut Ui, name: &str, label: &str, choices: &[Choice]| {
                let differs = lists::differs(&targets, "ClassList", is, |e| e.integer(label));
                f.mark_if(ui, &format!("{label}#{class}"), differs);
                if let Some(v) = optional_pick(ui, picks, name, choices, c.integer(label)) {
                    let (what, table) = match label {
                        "School" => {
                            (ClassColumns::what(cols.school.as_ref(), "School"), "spellschools.2da")
                        }
                        _ => (ClassColumns::what(cols.domains.as_ref(), "Domain"), "domains.2da"),
                    };
                    match byte_row(v, table) {
                        Ok(row) => {
                            let out = lists::set(&targets, "ClassList", is, &[label], |_, _| {
                                Some(row.clone())
                            });
                            change = Some((what, out, "Set on"));
                        }
                        Err(why) => f.app.log.warn(why),
                    }
                }
            };
            if class_int(class, "PickDomains") == Some(1)
                && let Some(shown) = &cols.domains
            {
                shown.label(ui);
                super::row(ui, |ui| {
                    for (n, label) in ["Domain1", "Domain2"].into_iter().enumerate() {
                        picked(ui, &format!("class{i}-domain{n}"), label, domains);
                    }
                });
                ui.end_row();
            } else if class_int(class, "PickSchool") == Some(1)
                && let Some(shown) = &cols.school
            {
                shown.label(ui);
                picked(ui, &format!("class{i}-school"), "School", schools);
                ui.end_row();
            }
        }
    });
    // A class none of them has, added to each with room.
    if ui.button("Add Class").clicked() {
        let class = all.iter().map(|c| c.row as i64).find(|r| !merged.iter().any(|m| m.key == *r));
        let out = lists::add_class(&targets, class.unwrap_or(0) as i32, 1);
        change = Some(("Add class", out, "Added to"));
    }
    if let Some((what, out, done)) = change {
        f.apply_each(what, out, done);
    }
}

/// Row `row` of `table` as a class's domain or school is stored, a BYTE;
/// or why it can't be: a row past 255 (a server's domains.2da) was cut
/// to the field's width, and another domain written than the one picked
/// (row 300 as 44).
fn byte_row(row: i64, table: &str) -> Result<Value, String> {
    match u8::try_from(row) {
        Ok(row) => Ok(Value::Byte(row)),
        Err(_) => Err(format!(
            "{table}'s row {row} is not set: the field holds a row up to 255, as the game reads it"
        )),
    }
}

/// A 2DA row picked for a field that may be left out (`None`: the game
/// decides, as it does for a cleric without domains); the row picked.
fn optional_pick(
    ui: &mut Ui,
    of: egui::Id,
    name: &str,
    choices: &[Choice],
    current: Option<i64>,
) -> Option<i64> {
    let id = of.with(name);
    crate::widgets::row_choice(id, choices, current).unset("Not set").width(100.0).show(ui)
}

/// The familiar and animal companion (`FamiliarType`, `FamiliarName`,
/// `CompanionType`, `CompanionName`). The game reads a familiar only when a
/// class has one (classes.2da: arcane, MinAssociateLevel not 255) and a
/// companion likewise for a divine class, at any level
/// (`engine_ee_fields.rs`).
fn associates(
    f: &mut Form<'_>,
    ui: &mut Ui,
    list: &[Struct],
    class_int: &dyn Fn(i64, &str) -> Option<i64>,
) {
    let has = |arcane: i64| {
        list.iter().filter_map(|c| c.integer("Class")).any(|class| {
            class_int(class, "Arcane") == Some(arcane)
                && class_int(class, "MinAssociateLevel").is_some_and(|l| l != 255)
        })
    };
    let familiars = f.choices("hen_familiar", Some("STRREF"), Some("NAME"));
    let companions = f.choices("hen_companion", Some("STRREF"), Some("NAME"));
    let mut notes = Vec::new();
    // (In a narrow room, the name on a row of its own.)
    let narrow = super::narrow(ui);
    let grid = egui::Grid::new(("utc-associates", f.key, narrow));
    grid.num_columns(if narrow { 2 } else { 4 }).spacing([12.0, 6.0]).show(ui, |ui| {
        for (title, kinds, type_label, (name_text, name_label), arcane, who) in [
            (
                "Familiar",
                &familiars,
                "FamiliarType",
                ("Familiar name", "FamiliarName"),
                1,
                "a familiar only for a creature with an arcane class that has one (Wizard, Sorcerer)",
            ),
            (
                "Animal companion",
                &companions,
                "CompanionType",
                ("Animal companion name", "CompanionName"),
                0,
                "an animal companion only for a creature with a divine class that has one \
                 (Druid, Ranger)",
            ),
        ] {
            // (Each of the two the project may hide: the row goes with both.)
            let (kind, name) = (f.field(title, type_label), f.field(name_text, name_label));
            if kind.is_none() && name.is_none() {
                continue;
            }
            match &kind {
                Some(shown) => {
                    shown.label(ui);
                    f.mark_mixed(ui, type_label);
                    let current = f.root.integer(type_label);
                    if let Some(v) = optional_pick(ui, f.picks(), type_label, kinds, current) {
                        f.set_int(&shown.name, type_label, v, FieldType::Int);
                    }
                }
                None => {
                    ui.label("");
                    ui.label("");
                }
            }
            if narrow {
                ui.end_row();
            }
            if let Some(shown) = &name {
                // (Moonglow's own name for it, beside the kind: Name.)
                let label = match shown.name == name_text {
                    true => FieldShown { name: "Name".into(), ..shown.clone() },
                    false => shown.clone(),
                };
                label.label(ui);
                f.text(ui, &shown.name, name_label, 64);
            }
            ui.end_row();
            if !has(arcane) {
                notes.push(format!("The game reads {who}."));
            }
        }
    });
    for n in notes {
        ui.weak(n);
    }
}

fn set(key: ResKey, path: &GffPath, label: &str, value: Value) -> Edit {
    Edit::SetField { key, path: path.clone(), label: label.into(), value: Some(value) }
}

/// The Skills page: a rank for each skill. Several creatures edited
/// together show the first one's ranks, ≠ where the others have another,
/// and a rank typed is set on each.
fn skills(f: &mut Form<'_>, ui: &mut Ui) {
    let key = f.key;
    // (The page is the list, titled by the project's name for it.)
    f.known("SkillList");
    let rank_column = f.column_kept("Rank", "SkillList/Rank");
    let skills = f.choices("skills", Some("Name"), Some("Label"));
    let described_by = f.app.game.clone();
    let targets = f.list_targets();
    // Which skills' ranks the others have another of, by row: kept while
    // the targets are (the review's B20: 100 creatures' ranks compared
    // each frame took 0.1 ms).
    let rows = skills.iter().map(|s| s.row + 1).max().unwrap_or(0);
    let differ: std::sync::Arc<Vec<bool>> = super::kept_for(
        ui.ctx(),
        egui::Id::unique(("utc-skills-differ", key)),
        &targets,
        &rows,
        || std::sync::Arc::new(skills_differ(&targets, rows)),
    );
    let mut edit = None;
    // (Two lists side by side where the page has the room, as
    // WideCreature's; one in a narrow form or a narrow page.)
    let halves = if !super::narrow(ui) && ui.available_width() >= SKILLS_TWO { 2 } else { 1 };
    let per = skills.len().div_ceil(halves);
    egui::ScrollArea::vertical().id_salt(("utc-skills", key)).show_nested(ui, |ui| {
        let mut grid = |ui: &mut Ui, half: usize| {
            mg_uikit::with_table_rows(ui, |ui| {
                super::form_grid(ui, ("utc-skill-grid", key, half))
                    .striped(true)
                    .spacing([24.0, mg_uikit::metrics::TABLE_RULE])
                    .show(ui, |ui| {
                        ui.strong("Skill");
                        rank_column.column(ui);
                        ui.end_row();
                        for s in skills.iter().skip(half * per).take(per) {
                            let r = ui.label(&s.text);
                            let game = described_by.as_deref();
                            super::creature_lists::described(
                                r,
                                game,
                                "skills",
                                "Description",
                                s.row,
                            );
                            let rank = lists::skill_rank(&targets[0], s.row);
                            let differs = differ.get(s.row).copied().unwrap_or(false);
                            f.mark_if(ui, &format!("Skill#{}", s.row), differs);
                            if let Some(v) = commit_number(ui, rank, 0..=127) {
                                edit = Some((s.row, v));
                            }
                            ui.end_row();
                        }
                    })
            });
        };
        match halves {
            1 => grid(ui, 0),
            _ => {
                ui.columns(2, |cols| {
                    for (half, col) in cols.iter_mut().enumerate() {
                        grid(col, half);
                    }
                });
            }
        }
    });
    if let Some((row, v)) = edit {
        // (The list is indexed by skill: missing entries up to it are
        // added.)
        let out = lists::set_skill_rank(&targets, row, v as u8);
        let what = if rank_column.renamed { rank_column.name.as_str() } else { "Skill rank" };
        f.apply_each(what, out, "Set on");
    }
}

/// Of skill rows up to `rows`, whether each has a rank in any of
/// `targets` other than the first's.
fn skills_differ(targets: &[lists::Target], rows: usize) -> Vec<bool> {
    let Some((first, others)) = targets.split_first() else { return vec![false; rows] };
    (0..rows)
        .map(|row| {
            let rank = lists::skill_rank(first, row);
            others.iter().any(|t| lists::skill_rank(t, row) != rank)
        })
        .collect()
}

/// The width from which a creature's skills stand in two lists side by
/// side.
const SKILLS_TWO: f32 = 400.0;

fn advanced(f: &mut Form<'_>, ui: &mut Ui) {
    let bags = f.choices("bodybag", Some("Name"), Some("LABEL"));
    let ranges = f.choices("ranges", Some("Name"), Some("Label"));
    mg_uikit::form::FormColumns::new(f.id("utc-advanced")).show(ui, 2, |ui, col| {
        if col == 0 {
            super::form_grid(ui, ("utc-adv", f.key)).spacing([12.0, 6.0]).show(ui, |ui| {
                f.identity_rows(ui);
                f.row(ui, "Treasure model", "BodyBag", |f, ui, name| {
                    f.choice(ui, name, "BodyBag", &bags, FieldType::Byte);
                });
                f.row(ui, "Corpse decay time (s)", "DecayTime", |f, ui, name| {
                    f.millis(ui, name, "DecayTime", 0.0..=32767.0, 1.0);
                });
                f.row(ui, "Perception range", "PerceptionRange", |f, ui, name| {
                    f.choice(ui, name, "PerceptionRange", &ranges, FieldType::Byte);
                });
                for label in ["Subrace", "Deity"] {
                    f.row(ui, label, label, |f, ui, name| f.text(ui, name, label, 32));
                }
                f.row(ui, "Variables", "VarTable", |f, ui, _| f.variables(ui));
                crate::widgets::field_label(ui, "");
                f.update_instances(ui);
                ui.end_row();
            });
        } else {
            // (Two to a row, as WideCreature's; one under another in a
            // narrow form.)
            let checks = [
                ("Leaves lootable corpse", "Lootable"),
                ("Disarmable", "Disarmable"),
                ("Plot", "Plot"),
                ("No permanent death", "NoPermDeath"),
                ("Immortal", "IsImmortal"),
            ];
            let per_row = if super::narrow(ui) { 1 } else { 2 };
            egui::Grid::new(("utc-adv-checks", f.key, per_row)).num_columns(per_row).show(
                ui,
                |ui| {
                    // (Those the project hides left out: the rest close up.)
                    let checks: Vec<_> =
                        checks.into_iter().filter(|(t, l)| f.field(t, l).is_some()).collect();
                    for (n, (text, label)) in checks.into_iter().enumerate() {
                        f.check(ui, text, label);
                        if n % per_row == per_row - 1 {
                            ui.end_row();
                        }
                    }
                },
            );
            ui.add_space(crate::widgets::SECTION_GAP);
            crate::widgets::section_heading(ui, "Challenge Rating");
            super::form_grid(ui, ("utc-cr", f.key)).spacing([12.0, 4.0]).show(ui, |ui| {
                // (Aurora's order: what is calculated, the adjustment, and
                // the rating they make.)
                crate::widgets::field_label(ui, "Calculated");
                calculated_label(f, ui);
                ui.end_row();
                // The rating is recalculated with it (`refresh_hit_points`).
                f.row(ui, "Adjustment", "CRAdjust", |f, ui, name| {
                    let adjust = f.int("CRAdjust");
                    f.mark_mixed(ui, "CRAdjust");
                    if let Some(v) = spin_number(ui, adjust, -125..=125) {
                        let value = super::integer(f.root.get("CRAdjust"), v, FieldType::Int);
                        f.set_fields(name, vec![("CRAdjust", value)]);
                    }
                });
                f.row(ui, "Challenge rating", "ChallengeRating", |f, ui, _| rating_label(f, ui));
            });
        }
    });
}

/// The width of the Sound set row on one line: its two filters, the list
/// and the sample's button.
const SOUND_SET_ROW: f32 = 420.0;

/// The Basic page's Sound set row: Aurora's filters (gender, and
/// soundsettype.2da's type), the list, and Play Sample. The filters stand
/// on a line of their own, the list and its sample under them, where the
/// row is short of all four (a column of pages side by side, M4's U10).
fn sound_set(f: &mut Form<'_>, ui: &mut Ui) {
    let sounds = f.choices("soundset", Some("STRREF"), Some("LABEL"));
    let two = !super::narrow(ui) && super::room_right(ui) < SOUND_SET_ROW;
    ui.vertical(|ui| {
        let filters = super::row(ui, |ui| {
            // Aurora's filters: gender and soundsettype.2da type.
            let id = f.id("utc-soundset-filter");
            let (mut gender, mut kind): (Option<i64>, Option<i64>) =
                ui.data(|d| d.get_temp(id)).unwrap_or_default();
            let types = f.choices("soundsettype", Some("STRREF"), Some("LABEL"));
            let name = |v: Option<i64>, all: &str, names: &dyn Fn(i64) -> String| {
                v.map_or(all.to_string(), names)
            };
            let gender_name =
                |g: &Option<i64>| name(*g, "Both", &|g| ["Male", "Female"][g as usize].into());
            crate::widgets::dropdown(id.with("gender"))
                .name("Sound set gender")
                .selected_text(gender_name(&gender))
                .width(70.0)
                .show(ui, &mut gender, &[None, Some(0), Some(1)], gender_name);
            let list = crate::widgets::row_choice(id.with("type"), &types, kind);
            if let Some(k) = list.none("All").name("Sound set type").width(90.0).show_optional(ui) {
                kind = k;
            }
            ui.data_mut(|d| d.insert_temp(id, (gender, kind)));
            if !two {
                sound_set_choice(f, ui, &sounds, gender, kind);
            }
            (gender, kind)
        });
        if two {
            let (gender, kind) = filters.inner;
            super::row(ui, |ui| sound_set_choice(f, ui, &sounds, gender, kind));
        }
    });
}

/// The Sound set list, by the filters chosen, and its sample's button.
fn sound_set_choice(
    f: &mut Form<'_>,
    ui: &mut Ui,
    sounds: &std::sync::Arc<Vec<Choice>>,
    gender: Option<i64>,
    kind: Option<i64>,
) {
    if gender.is_none() && kind.is_none() {
        f.choice(ui, "Sound set", "SoundSetFile", sounds, FieldType::Word);
    } else {
        let current = f.root.integer("SoundSetFile").unwrap_or(-1);
        let shown: std::sync::Arc<Vec<Choice>> = super::kept_for(
            ui.ctx(),
            f.id("utc-soundset-shown"),
            sounds,
            &(f.app.load_order, gender, kind, current),
            || {
                let table = f.app.game.as_deref().and_then(|g| g.table("soundset").ok());
                std::sync::Arc::new(
                    sounds
                        .iter()
                        .filter(|c| {
                            let col = |l: &str| {
                                table.as_ref().and_then(|t| t.get_int(c.row, l)).map(i64::from)
                            };
                            c.row as i64 == current
                                || (gender.is_none_or(|g| col("GENDER") == Some(g))
                                    && kind.is_none_or(|k| col("TYPE") == Some(k)))
                        })
                        .cloned()
                        .collect(),
                )
            },
        );
        f.choice(ui, "Sound set", "SoundSetFile", &shown, FieldType::Word);
    }
    // Remember only the last sound, while this form shows the same voice
    // for the same selection. The form id includes the host and primary
    // object. Other creatures can join or leave a group without changing it.
    type Sample = (u64, i64, crate::widgets::Also, ResRef);
    let set = f.root.integer("SoundSetFile").unwrap_or(-1);
    let id = f.id("utc-sample").with(f.app.ws.as_ref().map(mg_edit::Workspace::identity));
    let now = ui.ctx().cumulative_frame_nr();
    let mut last = ui
        .data_mut(|d| d.remove_temp::<Sample>(id))
        .filter(|(seen, voice, also, _)| {
            now.saturating_sub(*seen) <= 1
                && *voice == set
                && (Arc::ptr_eq(also, &f.also) || *also == f.also)
        })
        .map(|(_, _, _, name)| name);
    let tip = "Play the next sample in this sound set";
    if crate::widgets::icon_button(ui, mg_uikit::Icon::Play, "Play Sample", tip).clicked() {
        last = sound_set_sample(f.app, set, last);
        if last.is_none() {
            f.app.log.warn("No playable sounds in this sound set.");
        }
    }
    if let Some(name) = last {
        ui.data_mut(|d| d.insert_temp(id, (now, set, f.also.clone(), name)));
    }
}

/// Read the SSF only on a click. Let Preview resolve and decode each candidate
/// once, stopping at the first one it can actually play.
fn sound_set_sample(app: &mut Moonglow, set: i64, last: Option<ResRef>) -> Option<ResRef> {
    let game = app.game.as_deref()?;
    let table = game.table("soundset").ok()?;
    let name = table.get(usize::try_from(set).ok()?, "RESREF")?;
    let data = game.resman.get_named(name, ResType::SSF).ok()?;
    let ssf = mg_ssf::Ssf::read(&data).ok()?;
    let channel = crate::audio::Channel::Preview;
    sample_of(&ssf, last, |sound| {
        app.try_play_sound(channel, channel.role(), sound, 1.0, false).is_ok()
    })
}

/// Start at Selected (slot 21), falling back to the first playable slot.
/// Then follow SSF order, wrapping once. Keep a repeated name at just one
/// slot (Selected if present), so the next click can always advance.
fn sample_of(
    ssf: &mg_ssf::Ssf,
    last: Option<ResRef>,
    mut play: impl FnMut(ResRef) -> bool,
) -> Option<ResRef> {
    const SELECTED: usize = 21;
    let sound =
        |e: &mg_ssf::SsfEntry| ResRef::from_bytes(e.sound_name()).ok().filter(|r| !r.is_empty());
    let selected = ssf.entries.get(SELECTED).and_then(sound);
    let mut seen = std::collections::HashSet::new();
    let mut names = Vec::new();
    for (slot, entry) in ssf.entries.iter().enumerate() {
        let Some(name) = sound(entry) else { continue };
        if (slot == SELECTED || Some(name) != selected) && seen.insert(name) {
            names.push(name);
        }
    }
    if let Some(i) = names.iter().position(|&name| Some(name) == last) {
        names.rotate_left(i + 1);
    } else if let Some(i) = names.iter().position(|&name| Some(name) == selected) {
        names[..=i].rotate_right(1);
    }
    names.into_iter().find(|&name| play(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The skills whose ranks the others have another of: a rank left out
    /// of a shorter list is 0, as the page reads it; one creature alone
    /// differs in none.
    #[test]
    fn skills_differ_where_another_has_another_rank() {
        let key = ResKey::parse("area", ResType::GIT).unwrap();
        let creature = |i: usize, ranks: &[u8]| {
            let list = ranks.iter().map(|&r| {
                let mut e = Struct::new(0);
                e.set("Rank", Value::Byte(r));
                e
            });
            let mut s = Struct::new(0);
            s.set("SkillList", Value::List(list.collect()));
            lists::Target::new(key, GffPath::root().item("Creature List", i), s)
        };
        let targets = [creature(0, &[4, 0, 2]), creature(1, &[4, 1]), creature(2, &[4, 0, 2])];
        assert_eq!(skills_differ(&targets, 4), [false, true, true, false]);
        assert_eq!(skills_differ(&targets[..1], 3), [false, false, false]);
        assert_eq!(skills_differ(&[], 2), [false, false]);
    }

    /// A sound set's sample is named by its field up to the first NUL:
    /// bytes a tool left after it are not part of the name (the field
    /// taken whole named no sound, so the button played nothing).
    #[test]
    fn a_sound_set_s_sample_is_its_field_up_to_the_first_nul() {
        let entry = |sound: &[u8]| mg_ssf::SsfEntry {
            sound: sound.to_vec(),
            strref: mg_core::StrRef::NONE,
        };
        let mut ssf = mg_ssf::Ssf { entries: vec![entry(b""), entry(b"vs_first\0junk")] };
        let first = |ssf: &mg_ssf::Ssf| sample_of(ssf, None, |_| true);
        assert_eq!(first(&ssf).unwrap().as_str(), Some("vs_first"));
        ssf.entries.resize(21, entry(b""));
        ssf.entries.push(entry(b"vs_sel\0\0\0\0\0\0xyz\0"));
        assert_eq!(first(&ssf).unwrap().as_str(), Some("vs_sel"), "Selected, not the first");
        assert_eq!(first(&mg_ssf::Ssf { entries: vec![entry(b"\0vs_x")] }), None);
    }

    #[test]
    fn a_sound_set_tries_each_name_once_and_repeats_a_lone_sample() {
        let mut entries =
            vec![mg_ssf::SsfEntry { sound: Vec::new(), strref: mg_core::StrRef::NONE }; 25];
        entries[0].sound = b"one".to_vec();
        entries[1].sound = b"two".to_vec();
        entries[2].sound = b"more_than_sixteen".to_vec();
        entries[21].sound = b"ONE".to_vec();
        entries[22].sound = b"three".to_vec();
        entries[23].sound = b"TWO\0suffix".to_vec();
        let set = mg_ssf::Ssf { entries };
        let one = ResRef::from_str("one").unwrap();
        let mut tried = Vec::new();
        let played = sample_of(&set, Some(one), |name| {
            tried.push(name.to_string());
            name == one
        });
        assert_eq!(played, Some(one));
        assert_eq!(tried, ["three", "two", "ONE"]);
    }

    /// A domain or a school is stored in a BYTE: a row past 255 is said,
    /// not cut to the field's width (the review's B30: row 300 was
    /// written as 44, another domain).
    #[test]
    fn a_domain_s_row_past_the_field_is_said_not_cut() {
        assert_eq!(byte_row(44, "domains.2da"), Ok(Value::Byte(44)));
        assert_eq!(byte_row(255, "domains.2da"), Ok(Value::Byte(255)));
        for row in [300, 256, -1] {
            let said = byte_row(row, "domains.2da").unwrap_err();
            assert!(said.starts_with(&format!("domains.2da's row {row} is not set")), "{said}");
        }
    }

    #[test]
    fn every_right_body_part_has_its_left() {
        // (Aurora's Appearance page: `cbFootRight` and `cbFootLeft`.)
        for (name, ..) in BODY_PARTS {
            if let Some(part) = name.strip_prefix("Right ") {
                let left = format!("Left {part}");
                assert!(BODY_PARTS.iter().any(|(n, ..)| *n == left), "{name} without {left}");
            }
        }
        let fields: Vec<&str> = BODY_PARTS.iter().map(|(_, field, _)| *field).collect();
        assert!(fields.contains(&"BodyPart_LFoot"));
    }
}
