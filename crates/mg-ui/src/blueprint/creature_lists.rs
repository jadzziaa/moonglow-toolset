//! The creature editor's list pages: Feats, Spells (per class, known or
//! prepared by level), Special Abilities, and the inventory (Aurora's
//! Inventory… dialog: equipment slots and the backpack).

use mg_uikit::Controls as _;
use mg_uikit::PopupMenu as _;
use mg_uikit::scrolling::NestedScroll as _;
use std::sync::Arc;

use egui::Ui;
use mg_core::ResRef;
use mg_edit::{Command, Edit, GffPath, lists};
use mg_gff::{Struct, Value};
use mg_module::palette::BlueprintKind;
use mg_module::script_set::ListedSpell;
use mg_resman::ResKey;
use mg_rules::{Choice, ChoiceColumns, GameData};

use super::{Form, inventory};
use crate::Action;
use crate::dialogs::FileKind;
use crate::menu::{self, MenuGroup};
use crate::widgets::{commit_number, spin_number};

/// Struct ids of the creature's list entries (as the toolset writes them).
const FEAT_ID: u32 = 1;
const SPELL_ID: u32 = 3;
const SPECIAL_ID: u32 = 4;

fn apply(f: &mut Form<'_>, what: &str, edits: Vec<Edit>) {
    if !edits.is_empty() {
        f.app.actions.push(Action::Apply(Command::new(what, edits)));
    }
}

fn insert(key: ResKey, path: GffPath, list: &str, index: usize, item: Struct) -> Edit {
    Edit::insert_item(key, path, list, index, item)
}

fn remove(key: ResKey, path: GffPath, list: &str, index: usize) -> Edit {
    Edit::remove_item(key, path, list, index)
}

/// A text filter kept per page.
fn filter(ui: &mut Ui, id: egui::Id) -> mg_core::text::Needle {
    let mut text: String = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    crate::widgets::SearchField::new(id.with("field"), &mut text)
        .hint("Find")
        .width(200.0)
        .show(ui);
    ui.data_mut(|d| d.insert_temp(id, text.clone()));
    mg_core::text::Needle::new(&text)
}

/// Whether a feat's or spell's row is one to offer: it has a name in the
/// talk table, and isn't one the game's tables mark as gone by its label
/// (`DELETED`, `DELETED_PRO_Cold`, `Padding`). The game's feat.2da and
/// spells.2da keep such rows so the rows after them keep their numbers; a
/// creature that has one still shows it.
pub(crate) fn offered(table: &mg_2da::TwoDa, row: usize, name: &str, label: &str) -> bool {
    let gone = table.get(row, label).is_some_and(|l| {
        let l = l.to_ascii_lowercase();
        l.starts_with("deleted") || l.starts_with("padding")
    });
    !gone && table.get_int(row, name).is_some()
}

/// Whether a spells.2da row is one Special Abilities offers, as Aurora's
/// list does (captured, `docs/log.md` 2026-10-29): an [`offered`] spell
/// (`UserType` 1) or creature ability (2), not a subradial choice of
/// another (a `Master`: Greater Shadow Conjuration's five, Holy Aura). A
/// feat's, an item's power and the rest are not.
pub(crate) fn special_ability(spells: &mg_2da::TwoDa, row: usize) -> bool {
    offered(spells, row, "Name", "Label")
        && matches!(spells.get_int(row, "UserType"), Some(1 | 2))
        && spells.get_int(row, "Master").is_none()
}

/// feat.2da `TOOLSCATEGORIES`: the toolset's categories of feats.
const FEAT_CATEGORIES: [(i32, &str); 6] = [
    (1, "Combat"),
    (2, "Active Combat"),
    (3, "Defensive"),
    (4, "Magical"),
    (5, "Class / Racial"),
    (6, "Other"),
];

/// A talent category's name as a list shows it: categories.2da's
/// `Harmful_AOE_Discriminant` and `TALENT_CATEGORY_BENEFICIAL_SUMMON` are
/// "Harmful AOE Discriminant" and "Beneficial Summon".
pub(crate) fn category_name(label: &str) -> String {
    let label = label.trim();
    let label =
        label.strip_prefix("TALENT_CATEGORY_").or(label.strip_prefix("TALENT_")).unwrap_or(label);
    label
        .split('_')
        .filter(|w| !w.is_empty())
        .map(|w| {
            // (Acronyms stay as they are: AOE.)
            if w.len() <= 3 && w.chars().all(|c| c.is_ascii_uppercase()) {
                return w.to_string();
            }
            let mut c = w.chars();
            let first = c.next().map(|f| f.to_ascii_uppercase()).unwrap_or_default();
            format!("{first}{}", c.as_str().to_ascii_lowercase())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The talent categories spells have (categories.2da), by name.
fn spell_categories(game: &GameData) -> Vec<(i32, String)> {
    let Ok(t) = game.table("categories") else { return Vec::new() };
    let mut out: Vec<(i32, String)> = (0..t.len())
        .filter_map(|r| {
            let label =
                t.get(r, "Category").map(str::trim).filter(|l| !l.is_empty() && *l != "****")?;
            Some((r as i32, category_name(label)))
        })
        .collect();
    out.sort_by_key(|(_, name)| name.to_lowercase());
    out
}

fn spell_categories_kept(
    ctx: &egui::Context,
    load_order: u64,
    game: &GameData,
) -> Arc<Vec<(i32, String)>> {
    super::kept_for_key(ctx, egui::Id::unique("utc-spell-categories"), &load_order, || {
        Arc::new(spell_categories(game))
    })
}

/// A list's category filter, kept per page: any, or one of `categories`.
fn category_filter(ui: &mut Ui, id: egui::Id, categories: &[(i32, String)]) -> Option<i32> {
    let mut chosen: Option<i32> = ui.data(|d| d.get_temp(id)).unwrap_or(None);
    let name = |c: Option<i32>| match c {
        None => "Any category".to_string(),
        Some(c) => categories
            .iter()
            .find(|(n, _)| *n == c)
            .map_or_else(|| c.to_string(), |(_, name)| name.clone()),
    };
    let options: Vec<Option<i32>> =
        std::iter::once(None).chain(categories.iter().map(|(c, _)| Some(*c))).collect();
    let list = crate::widgets::dropdown(id).name("Category");
    list.selected_text(name(chosen)).width(200.0).show(ui, &mut chosen, &options, |c| name(*c));
    ui.data_mut(|d| d.insert_temp(id, chosen));
    chosen
}

/// What the game says of row `row` of `table` (the talk-table string its
/// `column` names: a feat's, a spell's or a skill's description), shown
/// when `r` is hovered, as Aurora shows it with F1.
pub(super) fn described(
    r: egui::Response,
    game: Option<&GameData>,
    table: &str,
    column: &str,
    row: usize,
) -> egui::Response {
    r.on_hover_ui(|ui| {
        let text = game.and_then(|g| {
            let strref = g.table(table).ok()?.get_int(row, column)?;
            g.string(mg_core::StrRef(u32::try_from(strref).ok()?))
        });
        ui.set_max_width(440.0);
        // Which row it is: several feats and spells share a name.
        if let Some(t) = game.and_then(|g| g.table(table).ok()) {
            ui.weak(row_line(&t, table, row));
        }
        match text.filter(|t| !t.trim().is_empty()) {
            Some(text) => ui.label(text),
            None => ui.weak("The game has no description of it."),
        };
    })
}

/// A row's number and label, and a spell's innate level:
/// "spells.2da row 52: Elemental_Shield, innate level 4".
fn row_line(t: &mg_2da::TwoDa, table: &str, row: usize) -> String {
    let label = t.get(row, "Label").or_else(|| t.get(row, "LABEL"));
    let mut line = format!("{table}.2da row {row}");
    if let Some(l) = label {
        line += &format!(": {l}");
    }
    if let Some(level) = t.get_int(row, "Innate").filter(|_| table == "spells") {
        line += &format!(", innate level {level}");
    }
    line
}

/// The Feats page: the feats to choose from beside those the creature
/// has. Several creatures edited together: a feat all have is ticked, one
/// some have half-ticked and marked ≠ with how many; ticking gives it to
/// those that lack it, unticking takes it from all.
pub(super) fn feats(f: &mut Form<'_>, ui: &mut Ui) {
    let described_by = f.app.game.clone();
    let key = f.key;
    // (The page is the list, titled by the project's name for it.)
    f.known("FeatList");
    // (By name, sorted once for the table: a server's feat.2da has tens of
    // thousands of rows.)
    let all = f.choices("feat", Some("FEAT"), Some("LABEL"));
    let all = super::by_name_kept(ui.ctx(), "feats", &all);
    let targets = f.list_targets();
    let total = targets.len();
    // Each feat any of them has, and how many have it (kept while the
    // targets are: merged each frame, 100 creatures' took 25 µs).
    let merged = super::kept_for(
        ui.ctx(),
        egui::Id::unique(("utc-feats-merged", key)),
        &targets,
        &(),
        || Arc::new(lists::merged(&targets, "FeatList", lists::feat)),
    );
    let have: std::collections::HashMap<i64, usize> =
        merged.iter().map(|m| (m.key, m.having.len())).collect();
    let having = |row: usize| have.get(&(row as i64)).copied().unwrap_or(0);
    let id = f.id("utc-feats");
    let mut assigned_only: bool = ui.data(|d| d.get_temp(id.with("only"))).unwrap_or(false);
    let feat_table = f.app.game.as_ref().and_then(|g| g.table("feat").ok());
    let categories: Vec<(i32, String)> =
        FEAT_CATEGORIES.iter().map(|(c, n)| (*c, n.to_string())).collect();
    // (In a narrow room, the Properties panel's, Find on a row of its own:
    // a combo box beside it is not wrapped under it.)
    let narrow = super::narrow(ui);
    let found = narrow.then(|| filter(ui, id));
    let (needle, category) = ui
        .horizontal_wrapped(|ui| {
            let t = found.unwrap_or_else(|| filter(ui, id));
            let c = category_filter(ui, id.with("category"), &categories);
            ui.check_box(&mut assigned_only, "Assigned only");
            if total > 1 {
                ui.label(format!("{} feats among them", merged.len()));
            } else {
                ui.label(format!("{} feats assigned", merged.len()));
            }
            (t, c)
        })
        .inner;
    let in_category = |row: usize| {
        category.is_none_or(|c| {
            feat_table.as_ref().and_then(|t| t.get_int(row, "TOOLSCATEGORIES")) == Some(c)
        })
    };
    ui.data_mut(|d| d.insert_temp(id.with("only"), assigned_only));
    let toggle = std::cell::Cell::new(None);
    // The feats to choose from, and beside them those the creature has
    // (as the Special Abilities page lists its own): a click on one there
    // takes it away.
    #[derive(Clone)]
    struct FeatIndex {
        offer: std::collections::HashSet<usize>,
        by_row: std::collections::HashMap<usize, usize>,
    }
    let feat_index = super::kept_for(ui.ctx(), id.with("index"), &all, &f.app.load_order, || {
        let rows = all.iter().map(|c| c.row).filter(|r| u16::try_from(*r).is_ok());
        let offer: std::collections::HashSet<usize> = match &feat_table {
            Some(t) => rows.filter(|&r| offered(t, r, "FEAT", "LABEL")).collect(),
            None => rows.collect(),
        };
        let mut by_row = std::collections::HashMap::with_capacity(all.len());
        for (i, c) in all.iter().enumerate() {
            by_row.entry(c.row).or_insert(i);
        }
        Arc::new(FeatIndex { offer, by_row })
    });
    let base_shown = super::kept_for(
        ui.ctx(),
        id.with("shown"),
        &all,
        &(f.app.load_order, needle.as_str().to_owned(), category),
        || {
            let out: Vec<usize> = all
                .iter()
                .enumerate()
                .filter(|(_, c)| {
                    feat_index.offer.contains(&c.row) && needle.finds(&c.text) && in_category(c.row)
                })
                .map(|(i, _)| i)
                .collect();
            Arc::new(out)
        },
    );
    let shown_owned: Vec<usize>;
    let shown_indices: &[usize] = if assigned_only {
        let mut out: Vec<usize> = have
            .keys()
            .filter_map(|&row| usize::try_from(row).ok())
            .filter_map(|row| feat_index.by_row.get(&row).copied())
            .filter(|&i| needle.finds(&all[i].text) && in_category(all[i].row))
            .collect();
        out.sort_unstable();
        shown_owned = out;
        &shown_owned
    } else if have
        .keys()
        .any(|&r| usize::try_from(r).ok().is_some_and(|r| !feat_index.offer.contains(&r)))
    {
        shown_owned = all
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                let n = having(c.row);
                (n > 0 || feat_index.offer.contains(&c.row))
                    && needle.finds(&c.text)
                    && in_category(c.row)
            })
            .map(|(i, _)| i)
            .collect();
        &shown_owned
    } else {
        &base_shown
    };
    // (Side by side; in a narrow room, the list over those assigned, each
    // its own height.)
    let in_panel_scroll = super::panel_scroll(ui);
    let list_part = |ui: &mut Ui| {
        let area = egui::ScrollArea::vertical()
            .id_salt(("utc-feat-list", key))
            .auto_shrink([false, in_panel_scroll]);
        let area = if narrow {
            area.max_height(if in_panel_scroll { 240.0 } else { 320.0 })
        } else {
            area
        };
        // (One Tab stop: the arrows move along the feats, Space ticks the
        // one at the cursor, as a click does.)
        let names: Vec<&str> = shown_indices.iter().map(|&i| all[i].text.as_str()).collect();
        let keys_id = egui::Id::unique(("utc-feat-keys", key));
        let mut keys = crate::list_keys::CheckKeys::begin(ui, keys_id, "Feats", &names);
        if let Some(c) = keys.space().and_then(|k| shown_indices.get(k)).map(|&i| &all[i]) {
            let n = having(c.row);
            toggle.set(Some((c.row, n != total || (n > 0 && n < total))));
        }
        let out = mg_uikit::show_rows_nested(area, ui, shown_indices.len(), |ui, rows| {
            keys.scroll(ui, &rows);
            for (k, &idx) in rows.clone().zip(&shown_indices[rows]) {
                let c = &all[idx];
                let n = having(c.row);
                // (Half-ticked where some have it: ticked, it is given
                // to the others.)
                let mut v = n == total;
                let some = n > 0 && n < total;
                let b =
                    mg_uikit::Checkbox::new(&mut v, &c.text).indeterminate(some).tab_stop(false);
                let r = ui.add(b);
                keys.row(ui, k, &r);
                if described(r, described_by.as_deref(), "feat", "DESCRIPTION", c.row).changed() {
                    toggle.set(Some((c.row, v || some)));
                }
            }
        });
        keys.end(ui, out.inner_rect);
    };
    let assigned_part = |ui: &mut Ui| {
        ui.strong("Assigned");
        let area = egui::ScrollArea::vertical().id_salt(("utc-feat-assigned", key));
        let area = if narrow { area.max_height(240.0) } else { area };
        area.auto_shrink([false, in_panel_scroll]).show_nested(ui, |ui| {
            mg_uikit::list_rows(ui);
            // By name, as the list beside it; one the table has no
            // name for by its row.
            let mut assigned: Vec<(std::borrow::Cow<'_, str>, usize, usize)> = merged
                .iter()
                .filter_map(|m| Some((usize::try_from(m.key).ok()?, m.having.len())))
                .map(|(row, n)| {
                    let name = feat_index.by_row.get(&row).map_or_else(
                        || std::borrow::Cow::Owned(format!("Feat {row}")),
                        |&i| std::borrow::Cow::Borrowed(all[i].text.as_str()),
                    );
                    (name, row, n)
                })
                .collect();
            assigned.sort_by_key(|(name, _, _)| name.to_lowercase());
            if assigned.is_empty() {
                ui.weak("None: check a feat to give it to the creature.");
            }
            for (name, row, n) in assigned {
                super::row(ui, |ui| {
                    let tip = "Take this feat away";
                    let named = format!("Remove {name}");
                    if crate::widgets::icon_button(ui, mg_uikit::Icon::Close, &named, tip).clicked()
                    {
                        toggle.set(Some((row, false)));
                    }
                    let r = ui.label(name.as_ref());
                    described(r, described_by.as_deref(), "feat", "DESCRIPTION", row);
                    super::entry_mark(ui, n, total);
                    if n < total && ui.small_button("Give to All").on_hover_text(GIVE_TIP).clicked()
                    {
                        toggle.set(Some((row, true)));
                    }
                });
            }
        });
    };
    if narrow {
        list_part(ui);
        assigned_part(ui);
    } else {
        ui.columns(2, |columns| {
            list_part(&mut columns[0]);
            assigned_part(&mut columns[1]);
        });
    }
    match toggle.get() {
        Some((row, true)) => {
            let out = lists::add_feat(&targets, row as u16);
            f.apply_each("Add feat", out, "Added to");
        }
        Some((row, false)) => {
            let out = lists::remove_feat(&targets, row as u16);
            f.apply_each("Remove feat", out, "Taken from");
        }
        None => {}
    }
}

/// The tip of Give to All, beside an entry some of the objects edited
/// together have.
pub(super) const GIVE_TIP: &str = "Add it to those of them that lack it";

/// A spells.2da row's name: its talk-table string, else its label.
const SPELL_NAMES: ChoiceColumns<'static> =
    ChoiceColumns { name: Some("Name"), label: Some("Label") };

/// A class's spells: (spell row, name, level), from its spells.2da column,
/// by name. Made once for the spells' names and the class, and kept: the
/// whole table was copied and sorted twice a frame.
fn class_spells(
    ctx: &egui::Context,
    game: &GameData,
    class: usize,
) -> Arc<Vec<(usize, String, usize)>> {
    let Ok(names) = game.choice_list("spells", SPELL_NAMES) else { return Arc::default() };
    super::kept_for(ctx, egui::Id::unique("class-spells"), &names, &class, || {
        Arc::new(class_spells_of(game, &names, class))
    })
}

fn class_spells_of(game: &GameData, names: &[Choice], class: usize) -> Vec<(usize, String, usize)> {
    let Ok(classes) = game.table("classes") else { return Vec::new() };
    let Some(column) = classes.get(class, "SpellTableColumn").map(str::to_string) else {
        return Vec::new();
    };
    let Ok(spells) = game.table("spells") else { return Vec::new() };
    mg_rules::by_name(names.to_vec())
        .into_iter()
        // (A spell is stored by its row in a WORD: one past what it holds
        // is not offered, where it was cut to another spell's row.)
        .filter(|c| u16::try_from(c.row).is_ok())
        .filter(|c| offered(&spells, c.row, "Name", "Label"))
        .filter_map(|c| {
            let level = spells.get_int(c.row, &column)?;
            Some((c.row, c.text, level.clamp(0, 9) as usize))
        })
        .collect()
}

/// A warning without Aurora's closing question ("Do you wish to
/// proceed?"): Moonglow's pages state it instead.
fn statement(text: &str) -> &str {
    let t = text.trim_end();
    match t.strip_suffix('?').and_then(|q| q.rfind(['.', '!'])) {
        Some(i) => &t[..=i],
        None => t,
    }
}

/// `SpellMetaMagic`'s bits and what a spell so cast is called.
/// `SpellMetaMagic`'s bits, the feat (feat.2da) that gives each and its
/// English name.
const METAMAGIC: [(u8, usize, &str); 6] = [
    (1, 11, "Empower Spell"),
    (2, 12, "Extend Spell"),
    (4, 25, "Maximize Spell"),
    (8, 29, "Quicken Spell"),
    (16, 33, "Silent Spell"),
    (32, 37, "Still Spell"),
];

/// A metamagic's name, as Aurora names it: its feat's.
fn metamagic_name(game: &GameData, bit: u8) -> String {
    let Some(&(_, feat, english)) = METAMAGIC.iter().find(|(b, _, _)| *b == bit) else {
        return format!("Metamagic {bit}");
    };
    let name = game.table("feat").ok().and_then(|t| t.get_int(feat, "FEAT"));
    name.and_then(|s| game.string(mg_core::StrRef(u32::try_from(s).ok()?)))
        .unwrap_or_else(|| english.to_string())
}

/// A spell's name with its metamagic, as Aurora's summary has it: "Bless
/// (Empower Spell)".
fn with_metamagic(game: &GameData, name: &str, metamagic: u8) -> String {
    let how: Vec<String> = METAMAGIC
        .iter()
        .filter(|(bit, _, _)| metamagic & bit != 0)
        .map(|(bit, _, _)| metamagic_name(game, *bit))
        .collect();
    if how.is_empty() { name.to_string() } else { format!("{name} ({})", how.join(", ")) }
}

/// The entries of a class's spell list grouped as the page shows them:
/// those of one spell and metamagic are one row, so many prepared (or
/// known). Each row has its entries' places in the list, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SpellGroup {
    pub spell: i64,
    pub metamagic: u8,
    pub entries: Vec<usize>,
}

pub(crate) fn spell_groups(list: &[Struct]) -> Vec<SpellGroup> {
    let mut groups: Vec<SpellGroup> = Vec::new();
    for (i, s) in list.iter().enumerate() {
        let spell = s.integer("Spell").unwrap_or(0);
        let metamagic = s.integer("SpellMetaMagic").unwrap_or(0).clamp(0, 255) as u8;
        match groups.iter_mut().find(|g| (g.spell, g.metamagic) == (spell, metamagic)) {
            Some(g) => g.entries.push(i),
            None => groups.push(SpellGroup { spell, metamagic, entries: vec![i] }),
        }
    }
    groups
}

/// A new entry of a class's spell list, as the toolset writes one.
fn spell_entry(spell: usize, metamagic: u8) -> Struct {
    let mut s = Struct::new(SPELL_ID);
    s.set("Spell", Value::Word(spell as u16));
    s.set("SpellFlags", Value::Byte(1));
    s.set("SpellMetaMagic", Value::Byte(metamagic));
    s
}

/// The Spells page, laid out as the Feats page: the spells of the chosen
/// class to choose from (by level, name and category) beside those it
/// knows or has prepared, by level, with how many it may have of each.
/// A class's name as the Spells page shows it: its talk-table string, else
/// its label (the page of one creature and of several alike).
fn class_name(game: &GameData, classes: &mg_2da::TwoDa, row: usize) -> String {
    classes
        .get_int(row, "Name")
        .and_then(|s| game.string(mg_core::StrRef(s as u32)))
        .unwrap_or_else(|| classes.get(row, "Label").unwrap_or_default().to_string())
}

/// The Spells page's Spell Level row: all, or one of 0 to 9.
fn level_row(ui: &mut Ui, level: &mut Option<usize>) {
    ui.horizontal_wrapped(|ui| {
        crate::widgets::field_label(ui, "Spell level");
        ui.selectable_value(level, None, "All");
        for l in 0..=9 {
            ui.selectable_value(level, Some(l), l.to_string());
        }
    });
}

const SPELL_LEVEL_COL_W: f32 = 44.0;
const SPELL_CAST_COL_W: f32 = 54.0;

struct SpellFilter<'a> {
    cache_id: egui::Id,
    load_order: u64,
    game: &'a GameData,
    spells: &'a Arc<Vec<(usize, String, usize)>>,
    level: Option<usize>,
    needle: &'a mg_core::text::Needle,
    category: Option<i32>,
}

fn filtered_spell_indices(ctx: &egui::Context, f: &SpellFilter<'_>) -> Arc<Vec<usize>> {
    super::kept_for(
        ctx,
        f.cache_id,
        f.spells,
        &(f.load_order, f.level, f.needle.as_str().to_owned(), f.category),
        || {
            let innate = f.game.table("spells").ok();
            let in_category = |row: usize| {
                f.category.is_none_or(|c| {
                    innate.as_ref().and_then(|t| t.get_int(row, "Category")) == Some(c)
                })
            };
            let out: Vec<usize> = f
                .spells
                .iter()
                .enumerate()
                .filter(|(_, (row, name, l))| {
                    f.level.is_none_or(|x| x == *l) && f.needle.finds(name) && in_category(*row)
                })
                .map(|(i, _)| i)
                .collect();
            Arc::new(out)
        },
    )
}

fn spell_list_header(ui: &mut Ui, prepares: bool, raised: usize) {
    let h = mg_uikit::controls::row_height(ui);
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), h), egui::Sense::hover());
    let mut row_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    if raised > 0 {
        row_ui.allocate_ui_with_layout(
            egui::vec2(SPELL_CAST_COL_W, h),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.strong("Casting").on_hover_text("The spell level, raised by the metamagic");
            },
        );
    }
    row_ui.allocate_ui_with_layout(
        egui::vec2(SPELL_LEVEL_COL_W, h),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.strong("Level");
        },
    );
    row_ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.strong(if prepares { "Spell" } else { "Known Spell" });
    });
}

/// What the two columns of a class's spell lists (the spells to choose
/// from, and what is chosen) take of their page.
struct SpellColumns<'a> {
    game: &'a GameData,
    key: ResKey,
    which: usize,
    in_panel_scroll: bool,
    prepares: bool,
    raised: usize,
}

/// One spell of the column to choose from: its `spells` row, its level and
/// the level it is cast at, and the position `Space` acts on (if it is
/// this one).
struct SpellRow {
    pos: usize,
    row: usize,
    l: usize,
    cast: usize,
    space: Option<usize>,
}

/// The column of the class's spells, to choose from: a click on one gives
/// it to the creature (prepares one more of it). `cell` draws a spell's
/// name and what it does, and gives its response.
fn spell_choose_column(
    ui: &mut Ui,
    c: &SpellColumns<'_>,
    shown: &[usize],
    spells: &[(usize, String, usize)],
    mut cell: impl FnMut(&mut Ui, &SpellRow, &str) -> egui::Response,
) {
    let (key, which, in_panel_scroll) = (c.key, c.which, c.in_panel_scroll);
    let (prepares, raised) = (c.prepares, c.raised);
    spell_list_header(ui, prepares, raised);
    let area = egui::ScrollArea::vertical()
        .id_salt(("utc-spell-list", key, which))
        .auto_shrink([false, in_panel_scroll]);
    let area = if in_panel_scroll { area.max_height(260.0) } else { area };
    let h = mg_uikit::controls::row_height(ui);
    // (One Tab stop: the arrows move along the spells, Space acts on
    // the one at the cursor as a click does.)
    let rows: Vec<&str> = shown.iter().map(|&i| spells[i].1.as_str()).collect();
    let keys_id = egui::Id::unique(("utc-spell-keys", key, which));
    let mut keys = crate::list_keys::CheckKeys::begin(ui, keys_id, "Spells", &rows);
    let space = keys.space();
    let mut drawn = 0..0;
    let out = mg_uikit::show_rows_nested(area, ui, shown.len(), |ui, range| {
        keys.scroll(ui, &range);
        drawn = range.clone();
        for pos in range {
            let &(row, ref name, l) = &spells[shown[pos]];
            let (rect, _) =
                ui.allocate_exact_size(egui::vec2(ui.available_width(), h), egui::Sense::hover());
            if pos % 2 == 1 {
                ui.painter().rect_filled(rect, 0.0, ui.visuals().faint_bg_color);
            }
            // (Prepared with metamagic: at its casting level.)
            let cast = if prepares { l + raised } else { l };
            let mut row_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(rect)
                    .layout(egui::Layout::right_to_left(egui::Align::Center)),
            );
            if raised > 0 {
                row_ui.allocate_ui_with_layout(
                    egui::vec2(SPELL_CAST_COL_W, h),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.label(cast.to_string());
                    },
                );
            }
            row_ui.allocate_ui_with_layout(
                egui::vec2(SPELL_LEVEL_COL_W, h),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.label(l.to_string());
                },
            );
            row_ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let r = cell(ui, &SpellRow { pos, row, l, cast, space }, name);
                keys.row(ui, pos, &r);
                described(r, Some(c.game), "spells", "SpellDesc", row);
            });
        }
    });
    // Space on the cursor's row scrolled out of view (by the wheel): the
    // row's cell run unseen, so that it acts as it does where it is drawn.
    if let Some(pos) = space.filter(|p| !drawn.contains(p) && *p < shown.len()) {
        let &(row, ref name, l) = &spells[shown[pos]];
        let cast = if prepares { l + raised } else { l };
        let mut unseen = ui.new_child(egui::UiBuilder::new().invisible());
        cell(&mut unseen, &SpellRow { pos, row, l, cast, space }, name);
    }
    keys.end(ui, out.inner_rect);
}

/// The column of what the class has: its heading, and `add` in a scroll
/// area under it.
fn assigned_spells(ui: &mut Ui, c: &SpellColumns<'_>, add: impl FnOnce(&mut Ui)) {
    ui.strong(if c.prepares { "Prepared" } else { "Known" });
    let area = egui::ScrollArea::vertical()
        .id_salt(("utc-spell-assigned", c.key, c.which))
        .auto_shrink([false, c.in_panel_scroll]);
    let area = if c.in_panel_scroll { area.max_height(260.0) } else { area };
    area.show_nested(ui, add);
}

/// A spell to prepare: its name and how many are prepared (`count`, of
/// the first where several), marked where any are. (Aurora lists one cast
/// above level 9 too, as a level no list keeps: off.)
fn prepare_button(
    ui: &mut Ui,
    name: &str,
    count: usize,
    chosen: bool,
    cast: usize,
    tip: &str,
) -> egui::Response {
    let text = match count {
        0 => name.to_string(),
        n => format!("{name}  ×{n}"),
    };
    // (Not a Tab stop: the list is one, its keys in CheckKeys.)
    ui.add_enabled(cast <= 9, egui::Button::selectable(chosen, text).sense(egui::Sense::CLICK))
        .on_hover_text(tip)
        .on_disabled_hover_text("Cast above level 9")
}

pub(super) fn spells(f: &mut Form<'_>, ui: &mut Ui) {
    if f.several() {
        spells_together(f, ui);
        return;
    }
    let base = f.path.clone();
    let key = f.key;
    let Some(game) = f.app.game.clone() else { return };
    let game = game.as_ref();
    let Ok(classes) = game.table("classes") else { return };
    let class_list = f.root.list("ClassList").unwrap_or(&[]);
    // The creature's spellcasting classes: (index in ClassList, class row,
    // name, what it may have).
    let casters: Vec<(usize, usize, String, mg_rules::SpellSlots)> = class_list
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            let row = c.integer("Class")?.max(0) as usize;
            let slots = game.spell_slots(&f.root, c)?;
            Some((i, row, class_name(game, &classes, row), slots))
        })
        .collect();
    // (Before the warnings: a creature that casts nothing has none.)
    if casters.is_empty() {
        ui.weak("None of the creature's classes casts spells.");
        return;
    }
    // Aurora's warnings on closing the creature's properties (Options ›
    // General), here while the spells are edited.
    if !f.app.settings.no_spell_warning {
        let warnings = game.spell_warnings(&f.root);
        if !warnings.is_empty() {
            let color = ui.visuals().warn_fg_color;
            for w in &warnings {
                ui.colored_label(color, statement(&game.spell_warning_text(w)));
            }
            if ui
                .small_button("Never Warn Again")
                .on_hover_text("Options › General: Show invalid creature spell assignment warning")
                .clicked()
            {
                f.app.settings.no_spell_warning = true;
            }
        }
    }
    let id = f.id("utc-spells");
    let (mut which, mut level): (usize, Option<usize>) =
        ui.data(|d| d.get_temp(id)).unwrap_or_default();
    which = which.min(casters.len() - 1);
    ui.horizontal_wrapped(|ui| {
        crate::widgets::field_label(ui, "Class");
        for (n, (_, _, name, _)) in casters.iter().enumerate() {
            ui.radio_choice(&mut which, n, name);
        }
    });
    level_row(ui, &mut level);
    ui.data_mut(|d| d.insert_temp(id, (which, level)));
    // Aurora's Meta-Magic, for a class that prepares its spells: none, or
    // one of the metamagic feats the creature has. The spells to choose
    // from are then prepared with it, at their level raised by it (their
    // casting level), and a count is of those so prepared.
    let feats: Vec<i64> =
        f.root.list("FeatList").unwrap_or(&[]).iter().filter_map(|s| s.integer("Feat")).collect();
    let metamagics: Vec<u8> = std::iter::once(0)
        .chain(METAMAGIC.iter().filter(|m| feats.contains(&(m.1 as i64))).map(|m| m.0))
        .collect();
    let mut metamagic: u8 = ui.data(|d| d.get_temp(id.with("metamagic"))).unwrap_or(0);
    if !metamagics.contains(&metamagic) {
        metamagic = 0;
    }
    let meta_name = |m: &u8| if *m == 0 { "None".to_string() } else { metamagic_name(game, *m) };
    let prepares_spells = casters[which].3.prepares;
    ui.add_enabled_ui(prepares_spells, |ui| {
        super::row(ui, |ui| {
            crate::widgets::field_label(ui, "Meta-Magic");
            crate::widgets::dropdown(id.with("metamagic-list"))
                .selected_text(meta_name(&metamagic))
                .width(160.0)
                .show(ui, &mut metamagic, &metamagics, meta_name)
                .on_hover_text("The metamagic feats the creature has: spells are prepared with it");
        });
    });
    if !prepares_spells {
        metamagic = 0;
    }
    ui.data_mut(|d| d.insert_temp(id.with("metamagic"), metamagic));
    let raised = mg_module::script_set::metamagic_levels(metamagic) as usize;
    let (mut clear, mut save, mut load) = (false, false, false);
    ui.horizontal_wrapped(|ui| {
        clear = ui.button("Clear Class Spell List").clicked();
        save = ui.button("Save Class Spell List…").clicked();
        load = ui.button("Load Class Spell List…").clicked();
    });
    let (index, class, _, slots) = casters[which].clone();
    let prepares = slots.prepares;
    let spells = class_spells(ui.ctx(), game, class);
    // (To name a spell by its row: as the game data keeps them.)
    let names = game.choice_list("spells", SPELL_NAMES).unwrap_or_default();
    let lists: [&[Struct]; 10] =
        std::array::from_fn(|l| class_list[index].list(&slots.list(l)).unwrap_or(&[]));
    let groups: Vec<Vec<SpellGroup>> = lists.iter().map(|l| spell_groups(l)).collect();
    let categories = spell_categories_kept(ui.ctx(), f.app.load_order, game);
    let (needle, category) = ui
        .horizontal_wrapped(|ui| {
            let t = filter(ui, id.with("find"));
            (t, category_filter(ui, id.with("category"), &categories))
        })
        .inner;
    let shown = filtered_spell_indices(
        ui.ctx(),
        &SpellFilter {
            cache_id: id.with(("spells-shown", which)),
            load_order: f.app.load_order,
            game,
            spells: &spells,
            level,
            needle: &needle,
            category,
        },
    );
    let path = base.item("ClassList", index);
    // What the page changes: (what, edits), one command.
    let mut change: Option<(&str, Vec<Edit>)> = None;
    let mut present_map: std::collections::HashMap<(usize, usize), Vec<usize>> =
        std::collections::HashMap::new();
    for (l, list) in lists.iter().enumerate() {
        for (i, s) in list.iter().enumerate() {
            if (!prepares || s.integer("SpellMetaMagic").unwrap_or(0) == i64::from(metamagic))
                && let Some(spell) = s.integer("Spell").and_then(|v| usize::try_from(v).ok())
            {
                present_map.entry((l, spell)).or_default().push(i);
            }
        }
    }
    let in_panel_scroll = super::panel_scroll(ui);
    let col = SpellColumns { game, key, which, in_panel_scroll, prepares, raised };
    super::list_beside(ui, |columns| {
        // The class's spells, to choose from: a click on one gives it to the
        // creature (prepares one more of it).
        let ui = &mut columns[0];
        spell_choose_column(ui, &col, &shown, &spells, |ui, s, name| {
            let SpellRow { pos, row, l, cast, space } = *s;
            let present = present_map.get(&(cast, row)).map(Vec::as_slice).unwrap_or(&[]);
            if prepares {
                let (n, chosen) = (present.len(), !present.is_empty());
                let r = prepare_button(ui, name, n, chosen, cast, "Prepare one more");
                if r.clicked() || (space == Some(pos) && cast <= 9) {
                    let item = spell_entry(row, metamagic);
                    let at = lists[cast].len();
                    let edit = insert(key, path.clone(), &slots.list(cast), at, item);
                    change = Some(("Prepare spell", vec![edit]));
                }
                r
            } else {
                let mut known = !present.is_empty();
                let r = ui.add(mg_uikit::Checkbox::new(&mut known, name).tab_stop(false));
                if space == Some(pos) {
                    known = !known;
                }
                if r.changed() || space == Some(pos) {
                    let list = slots.list(l);
                    change = Some(if known {
                        let item = spell_entry(row, 0);
                        let at = lists[l].len();
                        ("Add known spell", vec![insert(key, path.clone(), &list, at, item)])
                    } else {
                        let edits = present.iter().rev();
                        let edits = edits.map(|&i| remove(key, path.clone(), &list, i));
                        ("Remove known spell", edits.collect())
                    });
                }
                r
            }
        });
        // Those the class has, by level: how many it may have of each
        // (as Aurora's warnings count them), and a row for each spell (a
        // count of a prepared one), × to take it away.
        let ui = &mut columns[1];
        assigned_spells(ui, &col, |ui| {
            mg_uikit::list_rows(ui);
            let warn = ui.visuals().warn_fg_color;
            for l in 0..=9 {
                let n = lists[l].len();
                if n == 0 && l >= slots.levels {
                    continue;
                }
                let text = if l < slots.levels {
                    format!("Level {l}: {n} of {}", slots.max[l])
                } else {
                    format!("Level {l}: {n}, a level the class doesn't cast yet")
                };
                let over = l >= slots.levels || n > slots.max[l];
                ui.add_space(4.0);
                if over {
                    ui.colored_label(warn, egui::RichText::new(text).strong());
                } else {
                    ui.label(egui::RichText::new(text).strong());
                }
                let list = slots.list(l);
                // By name, as the list beside it.
                let mut rows: Vec<(String, &SpellGroup)> = groups[l]
                    .iter()
                    .map(|g| {
                        let name = mg_rules::choice_text(&names, g.spell);
                        (with_metamagic(game, &name, g.metamagic), g)
                    })
                    .collect();
                rows.sort_by_key(|(name, _)| name.to_lowercase());
                for (name, g) in rows {
                    super::row(ui, |ui| {
                        let tip = if prepares { "Prepare none of it" } else { "Forget it" };
                        let named = format!("Remove {name}");
                        if crate::widgets::icon_button(ui, mg_uikit::Icon::Close, &named, tip)
                            .clicked()
                        {
                            let edits = g.entries.iter().rev();
                            let edits = edits.map(|&i| remove(key, path.clone(), &list, i));
                            change = Some(("Remove spell", edits.collect()));
                        }
                        if prepares {
                            let count = g.entries.len() as i64;
                            // (Its name after it: named for it.)
                            crate::widgets::name_number_field(ui, &format!("{name} prepared"));
                            if let Some(v) = spin_number(ui, count, 1..=99) {
                                let first = &lists[l][g.entries[0]];
                                let edits =
                                    set_count(key, &path, &list, first, &g.entries, v as usize);
                                change = Some(("Prepared spells", edits));
                            }
                        }
                        let row = usize::try_from(g.spell).unwrap_or(usize::MAX);
                        let r = ui.label(name);
                        described(r, Some(game), "spells", "SpellDesc", row);
                    });
                }
            }
        });
    });
    // Clear, Save and Load Class Spell List: the class's lists as a whole.
    let cleared = || -> Vec<Edit> {
        (0..=9)
            .flat_map(|l| {
                let list = slots.list(l);
                let n = lists[l].len();
                let path = path.clone();
                (0..n).rev().map(move |i| remove(key, path.clone(), &list, i))
            })
            .collect()
    };
    if clear {
        let edits = cleared();
        apply(f, "Clear class spell list", edits);
        return;
    }
    if save {
        let held: Vec<ListedSpell> = (0..=9)
            .flat_map(|l| {
                lists[l].iter().map(|s| {
                    let n = |label: &str| s.integer(label).unwrap_or(0).max(0);
                    ListedSpell {
                        spell: n("Spell").min(i64::from(u16::MAX)) as u16,
                        flags: n("SpellFlags").min(255) as u8,
                        metamagic: n("SpellMetaMagic").min(255) as u8,
                    }
                })
            })
            .collect();
        if let Some(file) =
            f.app.dialogs.save_file(FileKind::SpellList, Some(std::path::Path::new("spells.ini")))
        {
            let text = mg_module::script_set::write_spells(class as u32, &held);
            if let Err(e) = mg_module::write_replacing(&file, text.as_bytes()) {
                f.app.log.error(format!("{}: {e}", file.display()));
            }
        }
        return;
    }
    if load {
        let start = f.app.install.as_ref().map(|i| i.root.join("data").join("scr"));
        let Some(file) = f.app.dialogs.open_file(FileKind::SpellList, start.as_deref()) else {
            return;
        };
        let text = match std::fs::read(&file) {
            Ok(b) => crate::text::decode(&b),
            Err(e) => {
                f.app.log.error(format!("{}: {e}", file.display()));
                return;
            }
        };
        let Some(listed) = mg_module::script_set::read_spells(&text, class as u32) else {
            f.app.log.warn(format!("{}: no spell list for this class", file.display()));
            return;
        };
        // Each spell at its level for the class (a prepared one raised by
        // its metamagic), replacing the class's lists.
        let mut edits = cleared();
        let mut counts = [0usize; 10];
        for s in listed {
            let base = spells.iter().find(|(row, _, _)| *row == usize::from(s.spell)).map(|x| x.2);
            let base = base.or_else(|| {
                let t = game.table("spells").ok()?;
                t.get_int(usize::from(s.spell), "Innate").map(|l| l.clamp(0, 9) as usize)
            });
            let Some(base) = base else {
                f.app.log.warn(format!("{}: spell {} skipped", file.display(), s.spell));
                continue;
            };
            let extra =
                if prepares { mg_module::script_set::metamagic_levels(s.metamagic) } else { 0 };
            let l = (base + extra as usize).min(9);
            let mut item = Struct::new(SPELL_ID);
            item.set("Spell", Value::Word(s.spell));
            item.set("SpellFlags", Value::Byte(s.flags));
            item.set("SpellMetaMagic", Value::Byte(s.metamagic));
            edits.push(insert(key, path.clone(), &slots.list(l), counts[l], item));
            counts[l] += 1;
        }
        apply(f, "Load class spell list", edits);
        return;
    }
    if let Some((what, edits)) = change {
        apply(f, what, edits);
    }
}

/// The edits that make `entries` of `list` (copies of one thing)
/// `count`: more are copies of `first` after its last, fewer drop its
/// last ones (0 removes them all).
fn set_count(
    key: ResKey,
    base: &GffPath,
    list: &str,
    first: &Struct,
    entries: &[usize],
    count: usize,
) -> Vec<Edit> {
    if count >= entries.len() {
        let after = entries.last().map_or(0, |i| i + 1);
        (0..count - entries.len())
            .map(|k| insert(key, base.clone(), list, after + k, first.clone()))
            .collect()
    } else {
        // From the last, so the entries before keep their places.
        entries[count..].iter().rev().map(|&i| remove(key, base.clone(), list, i)).collect()
    }
}

/// One of several creatures edited together that has the class the
/// Spells page shows: the creature, its class's entry as the target of
/// that class's lists, and what it may have.
struct Caster {
    creature: lists::Target,
    class: lists::Target,
    slots: mg_rules::SpellSlots,
}

/// The [`SpellKey`] of an entry of a class's spell list: its spell and
/// metamagic.
type SpellKey = (i64, u8);

fn spell_key(s: &Struct) -> SpellKey {
    let metamagic = s.integer("SpellMetaMagic").unwrap_or(0).clamp(0, 255) as u8;
    (s.integer("Spell").unwrap_or(0), metamagic)
}

/// The Spells page of several creatures edited together: the spellcasting
/// classes any of them has (≠ with how many where some do), and for the
/// one chosen, its lists on each creature that has it, merged: a spell
/// known by some is half-ticked, a count of a prepared spell is the
/// first's (≠ where they differ). A spell given, a count typed, a spell
/// taken, Clear and Load Class Spell List are made on each that has the
/// class.
fn spells_together(f: &mut Form<'_>, ui: &mut Ui) {
    let key = f.key;
    let Some(game) = f.app.game.clone() else { return };
    let game = game.as_ref();
    let Ok(classes) = game.table("classes") else { return };
    let targets = f.list_targets();
    // The spellcasting classes any of them has, in the first one's order,
    // then the others', with how many have each.
    // (Kept while the targets and the load order are: read each frame,
    // 100 creatures' classes took 35 µs.)
    let id = egui::Id::unique(("utc-caster-classes", key));
    let load_order = f.app.load_order;
    let caster_classes = super::kept_for(ui.ctx(), id, &targets, &load_order, || {
        let mut caster_classes: Vec<(i64, usize)> = Vec::new();
        for t in targets.iter() {
            for c in t.list("ClassList") {
                let Some(row) = lists::class(c) else { continue };
                if game.spell_slots(&t.at, c).is_none() {
                    continue;
                }
                match caster_classes.iter_mut().find(|(r, _)| *r == row) {
                    Some((_, n)) => *n += 1,
                    None => caster_classes.push((row, 1)),
                }
            }
        }
        Arc::new(caster_classes)
    });
    if caster_classes.is_empty() {
        ui.weak("None of the creatures' classes casts spells.");
        return;
    }
    let class_name = |row: i64| class_name(game, &classes, row.max(0) as usize);
    // Each creature's spell warnings, named.
    if !f.app.settings.no_spell_warning {
        let color = ui.visuals().warn_fg_color;
        let mut any = false;
        for t in targets.iter() {
            for w in game.spell_warnings(&t.at) {
                let text = statement(&game.spell_warning_text(&w)).to_string();
                ui.colored_label(color, format!("{}: {text}", t.name));
                any = true;
            }
        }
        if any
            && ui
                .small_button("Never Warn Again")
                .on_hover_text("Options › General: Show invalid creature spell assignment warning")
                .clicked()
        {
            f.app.settings.no_spell_warning = true;
        }
    }
    let total = targets.len();
    let id = f.id("utc-spells");
    let (mut which, mut level): (usize, Option<usize>) =
        ui.data(|d| d.get_temp(id)).unwrap_or_default();
    which = which.min(caster_classes.len() - 1);
    ui.horizontal_wrapped(|ui| {
        crate::widgets::field_label(ui, "Class");
        for (n, (row, having)) in caster_classes.iter().enumerate() {
            ui.radio_choice(&mut which, n, class_name(*row));
            super::entry_mark(ui, *having, total);
        }
    });
    level_row(ui, &mut level);
    ui.data_mut(|d| d.insert_temp(id, (which, level)));
    let class = caster_classes[which].0;
    // Those that have the class, each with its lists.
    let casters: Vec<Caster> = targets
        .iter()
        .filter_map(|t| {
            let (i, c) = t
                .list("ClassList")
                .iter()
                .enumerate()
                .find(|(_, c)| lists::class(c) == Some(class))?;
            let slots = game.spell_slots(&t.at, c)?;
            let target = lists::Target {
                key: t.key,
                path: t.path.clone().item("ClassList", i),
                at: c.clone(),
                name: t.name.clone(),
            };
            Some(Caster { creature: t.clone(), class: target, slots })
        })
        .collect();
    let class_targets: Vec<lists::Target> = casters.iter().map(|c| c.class.clone()).collect();
    let n = casters.len();
    let prepares = casters[0].slots.prepares;
    // Meta-Magic: the metamagic feats every one of them has.
    let metamagics: Vec<u8> = std::iter::once(0)
        .chain(
            METAMAGIC
                .iter()
                .filter(|m| {
                    casters.iter().all(|c| {
                        let feats = c.creature.list("FeatList");
                        feats.iter().any(|s| s.integer("Feat") == Some(m.1 as i64))
                    })
                })
                .map(|m| m.0),
        )
        .collect();
    let mut metamagic: u8 = ui.data(|d| d.get_temp(id.with("metamagic"))).unwrap_or(0);
    if !metamagics.contains(&metamagic) || !prepares {
        metamagic = 0;
    }
    let meta_name = |m: &u8| if *m == 0 { "None".to_string() } else { metamagic_name(game, *m) };
    ui.add_enabled_ui(prepares, |ui| {
        super::row(ui, |ui| {
            crate::widgets::field_label(ui, "Meta-Magic");
            crate::widgets::dropdown(id.with("metamagic-list"))
                .selected_text(meta_name(&metamagic))
                .width(160.0)
                .show(ui, &mut metamagic, &metamagics, meta_name)
                .on_hover_text("The metamagic feats all of them have: spells are prepared with it");
        });
    });
    ui.data_mut(|d| d.insert_temp(id.with("metamagic"), metamagic));
    let raised = mg_module::script_set::metamagic_levels(metamagic) as usize;
    let (mut clear, mut load) = (false, false);
    ui.horizontal_wrapped(|ui| {
        clear = ui.button("Clear Class Spell List").clicked();
        ui.add_enabled(false, egui::Button::new("Save Class Spell List…"))
            .on_disabled_hover_text("It saves one creature's list: open one to save it");
        load = ui.button("Load Class Spell List…").clicked();
    });
    let spells = class_spells(ui.ctx(), game, class.max(0) as usize);
    let names = game.choice_list("spells", SPELL_NAMES).unwrap_or_default();
    let categories = spell_categories_kept(ui.ctx(), f.app.load_order, game);
    let (needle, category) = ui
        .horizontal_wrapped(|ui| {
            let t = filter(ui, id.with("find"));
            (t, category_filter(ui, id.with("category"), &categories))
        })
        .inner;
    let shown = filtered_spell_indices(
        ui.ctx(),
        &SpellFilter {
            cache_id: id.with(("spells-together-shown", which)),
            load_order: f.app.load_order,
            game,
            spells: &spells,
            level,
            needle: &needle,
            category,
        },
    );
    let list_of = |l: usize| casters[0].slots.list(l);
    // How many entries of `k` a creature's list of level `l` has.
    let count = |c: &lists::Target, l: usize, k: SpellKey| {
        c.list(&list_of(l)).iter().filter(|e| spell_key(e) == k).count()
    };
    let mut counts_map: std::collections::HashMap<(usize, SpellKey), (usize, usize)> =
        std::collections::HashMap::new();
    let mut per_target: std::collections::HashMap<SpellKey, usize> =
        std::collections::HashMap::new();
    for l in 0..=9 {
        let list_name = list_of(l);
        for (ti, c) in class_targets.iter().enumerate() {
            per_target.clear();
            for e in c.list(&list_name) {
                *per_target.entry(spell_key(e)).or_default() += 1;
            }
            for (&k, &cnt) in &per_target {
                let entry = counts_map.entry((l, k)).or_default();
                if ti == 0 {
                    entry.0 = cnt;
                }
                entry.1 += 1;
            }
        }
    }
    let mut change: Option<(&str, lists::Outcome, &str)> = None;
    let in_panel_scroll = super::panel_scroll(ui);
    let col = SpellColumns { game, key, which, in_panel_scroll, prepares, raised };
    super::list_beside(ui, |columns| {
        let ui = &mut columns[0];
        spell_choose_column(ui, &col, &shown, &spells, |ui, s, name| {
            let SpellRow { pos, row, l, cast, space } = *s;
            let k = (row as i64, if prepares { metamagic } else { 0 });
            let (first_count, having) =
                counts_map.get(&(cast.min(9), k)).copied().unwrap_or((0, 0));
            if prepares {
                let tip = "Prepare one more, on each";
                let r = prepare_button(ui, name, first_count, having > 0, cast, tip);
                if r.clicked() || (space == Some(pos) && cast <= 9) {
                    let mut out = lists::Outcome::default();
                    for c in &class_targets {
                        let list = list_of(cast);
                        let at = c.list(&list).len();
                        let item = spell_entry(row, metamagic);
                        out.edits.push(insert(c.key, c.path.clone(), &list, at, item));
                        out.changed += 1;
                    }
                    change = Some(("Prepare spell", out, "Prepared on"));
                }
                r
            } else {
                let mut known = having == n;
                let some = having > 0 && having < n;
                let b = mg_uikit::Checkbox::new(&mut known, name).indeterminate(some);
                let r = ui.add(b.tab_stop(false));
                if space == Some(pos) {
                    known = !known;
                }
                if r.changed() || space == Some(pos) {
                    let list = list_of(l);
                    let is = move |e: &Struct| spell_key(e).0 == k.0;
                    change = Some(if known || some {
                        let out =
                            lists::add(&class_targets, &list, is, |_| Ok(spell_entry(row, 0)));
                        ("Add known spell", out, "Added to")
                    } else {
                        let out = lists::remove(&class_targets, &list, is, |_| None);
                        ("Remove known spell", out, "Taken from")
                    });
                }
                r
            }
        });
        let ui = &mut columns[1];
        assigned_spells(ui, &col, |ui| {
            mg_uikit::list_rows(ui);
            let warn = ui.visuals().warn_fg_color;
            for l in 0..=9 {
                let list = list_of(l);
                let lens: Vec<usize> = class_targets.iter().map(|c| c.list(&list).len()).collect();
                let first = &casters[0].slots;
                if lens.iter().all(|x| *x == 0) && casters.iter().all(|c| l >= c.slots.levels) {
                    continue;
                }
                let text = if l < first.levels {
                    format!("Level {l}: {} of {}", lens[0], first.max[l])
                } else {
                    format!("Level {l}: {}, a level the class doesn't cast yet", lens[0])
                };
                let over = casters
                    .iter()
                    .zip(&lens)
                    .any(|(c, len)| l >= c.slots.levels || *len > c.slots.max[l]);
                let differ = lens.iter().any(|x| *x != lens[0])
                    || casters.iter().any(|c| c.slots.max[l] != first.max[l]);
                ui.add_space(4.0);
                super::row(ui, |ui| {
                    if over {
                        ui.colored_label(warn, egui::RichText::new(text).strong());
                    } else {
                        ui.label(egui::RichText::new(text).strong());
                    }
                    if differ {
                        super::mixed_mark(
                            ui,
                            "The creatures differ here. This shows the first one's.",
                        );
                    }
                });
                let merged = lists::merged(&class_targets, &list, |e| Some(spell_key(e)));
                let mut rows: Vec<(String, &lists::Merged<SpellKey>)> = merged
                    .iter()
                    .map(|m| {
                        let name = mg_rules::choice_text(&names, m.key.0);
                        (with_metamagic(game, &name, m.key.1), m)
                    })
                    .collect();
                rows.sort_by_key(|(name, _)| name.to_lowercase());
                for (name, m) in rows {
                    let k = m.key;
                    let is = move |e: &Struct| spell_key(e) == k;
                    super::row(ui, |ui| {
                        let tip = if prepares {
                            "Prepare none of it, on each"
                        } else {
                            "Forget it, on each"
                        };
                        let named = format!("Remove {name}");
                        if crate::widgets::icon_button(ui, mg_uikit::Icon::Close, &named, tip)
                            .clicked()
                        {
                            let out = lists::remove(&class_targets, &list, is, |_| None);
                            change = Some(("Remove spell", out, "Taken from"));
                        }
                        if prepares {
                            let counts: Vec<usize> =
                                class_targets.iter().map(|c| count(c, l, k)).collect();
                            let shown = counts[m.having[0]] as i64;
                            if counts.iter().any(|c| *c as i64 != shown) {
                                super::mixed_mark(
                                    ui,
                                    "Counts differ: this shows the first one's. A count typed \
                                         is set on each.",
                                );
                            }
                            crate::widgets::name_number_field(ui, &format!("{name} prepared"));
                            if let Some(v) = spin_number(ui, shown, 1..=99) {
                                let entry = m.entry.clone();
                                let out =
                                    lists::set_count(&class_targets, &list, is, v as usize, |_| {
                                        entry.clone()
                                    });
                                change = Some(("Prepared spells", out, "Set on"));
                            }
                        }
                        let row = usize::try_from(k.0).unwrap_or(usize::MAX);
                        let r = ui.label(name);
                        described(r, Some(game), "spells", "SpellDesc", row);
                        super::entry_mark(ui, m.having.len(), n);
                        if m.having.len() < n
                            && ui.small_button("Give to All").on_hover_text(GIVE_TIP).clicked()
                        {
                            let entry = m.entry.clone();
                            let out = lists::add(&class_targets, &list, is, |_| Ok(entry.clone()));
                            change = Some(("Add spell", out, "Added to"));
                        }
                    });
                }
            }
        });
    });
    // Each one's class's lists emptied.
    let cleared = |out: &mut lists::Outcome| {
        for c in &class_targets {
            for l in 0..=9 {
                let list = list_of(l);
                let len = c.list(&list).len();
                for i in (0..len).rev() {
                    out.edits.push(remove(c.key, c.path.clone(), &list, i));
                }
            }
        }
    };
    if clear {
        let mut out = lists::Outcome { changed: class_targets.len(), ..Default::default() };
        cleared(&mut out);
        change = Some(("Clear class spell list", out, "Cleared on"));
    }
    if load {
        let start = f.app.install.as_ref().map(|i| i.root.join("data").join("scr"));
        if let Some(file) = f.app.dialogs.open_file(FileKind::SpellList, start.as_deref()) {
            let listed = std::fs::read(&file).map_err(|e| e.to_string()).map(|b| {
                mg_module::script_set::read_spells(&crate::text::decode(&b), class as u32)
            });
            match listed {
                Err(e) => f.app.log.error(format!("{}: {e}", file.display())),
                Ok(None) => {
                    f.app.log.warn(format!("{}: no spell list for this class", file.display()))
                }
                Ok(Some(listed)) => {
                    // Each one's lists replaced by the file's, each spell at
                    // its level for the class (raised by its metamagic).
                    let mut out =
                        lists::Outcome { changed: class_targets.len(), ..Default::default() };
                    cleared(&mut out);
                    for c in &class_targets {
                        let mut counts = [0usize; 10];
                        for s in &listed {
                            let base = spells
                                .iter()
                                .find(|(row, _, _)| *row == usize::from(s.spell))
                                .map(|x| x.2);
                            let base = base.or_else(|| {
                                let t = game.table("spells").ok()?;
                                t.get_int(usize::from(s.spell), "Innate")
                                    .map(|l| l.clamp(0, 9) as usize)
                            });
                            let Some(base) = base else { continue };
                            let extra = if prepares {
                                mg_module::script_set::metamagic_levels(s.metamagic)
                            } else {
                                0
                            };
                            let l = (base + extra as usize).min(9);
                            let mut item = Struct::new(SPELL_ID);
                            item.set("Spell", Value::Word(s.spell));
                            item.set("SpellFlags", Value::Byte(s.flags));
                            item.set("SpellMetaMagic", Value::Byte(s.metamagic));
                            out.edits.push(insert(
                                c.key,
                                c.path.clone(),
                                &list_of(l),
                                counts[l],
                                item,
                            ));
                            counts[l] += 1;
                        }
                    }
                    change = Some(("Load class spell list", out, "Loaded on"));
                }
            }
        }
    }
    if let Some((what, out, done)) = change {
        f.apply_each(what, out, done);
    }
}

/// A special ability's `SpellFlags` for a use the creature has: BioWare's
/// creature format names the byte's bits Ready (1), Spontaneous (2) and
/// Unlimited (4), but the game reads it as yes or no (any bit: a use it
/// has; none: a use spent; `engine_special_abilities.rs`), so the editor
/// has the one switch, and writes Ready.
const ABILITY_READY: i64 = 0x1;

/// Special abilities as the game has them: a spell used so many times at
/// a caster level, the file keeping an entry for each use. An ability's
/// key: its spell, caster level and whether its uses are ready. Entries
/// of one key are uses of one ability. (The game reads the flags as yes
/// or no: entries flagged 1 and 5 are the same to it.)
type AbilityKey = (i64, i64, bool);

/// The [`AbilityKey`] of a `SpecAbilityList` entry.
fn ability_key(s: &Struct) -> AbilityKey {
    let n = |label: &str, default: i64| s.integer(label).unwrap_or(default);
    (n("Spell", 0), n("SpellCasterLevel", 1), n("SpellFlags", 1) != 0)
}

/// A creature's level: its classes' levels (1 at the least), the caster
/// level of an ability added to it.
fn creature_level(c: &Struct) -> i64 {
    let classes = c.list("ClassList").unwrap_or(&[]);
    classes.iter().filter_map(|c| c.integer("ClassLevel")).sum::<i64>().max(1)
}

/// The Special Abilities page: the spells to choose from beside the
/// creature's abilities (so many uses of a spell at a caster level).
/// Several creatures edited together: the abilities any has, ≠ with how
/// many where some do; a spell clicked adds a use to each (at its own
/// level), and the uses, caster level and Ready set are set on each that
/// has the ability.
pub(super) fn special_abilities(f: &mut Form<'_>, ui: &mut Ui) {
    let described_by = f.app.game.clone();
    let key = f.key;
    // (The page is the list, titled by the project's name for it, as its
    // table is; its columns as the project shows them.)
    f.known("SpecAbilityList");
    let title = f.field_name("Special Abilities", "SpecAbilityList").into_owned();
    let ability_column = f.column_kept("Ability", "SpecAbilityList/Spell");
    let level_column = f.column("Caster Level", "SpecAbilityList/SpellCasterLevel");
    let ready_column = f.column("Ready", "SpecAbilityList/SpellFlags").map(|mut c| {
        c.tip = c.tip.or(Some(READY_TIP.into()));
        c
    });
    let what = |c: &Option<crate::project_fields::FieldShown>, own: &'static str| match c {
        Some(c) if c.renamed => c.name.clone(),
        _ => own.to_string(),
    };
    let (level_what, ready_what) =
        (what(&level_column, "Caster level"), what(&ready_column, "Ready"));
    let names = f.choices("spells", Some("Name"), Some("Label"));
    let names = super::by_name_kept(ui.ctx(), "special-abilities", &names);
    let name_of = |row: i64| mg_rules::choice_text(&names, row);
    let targets = f.list_targets();
    let total = targets.len();
    let categories = f
        .app
        .game
        .as_deref()
        .map(|g| spell_categories_kept(ui.ctx(), f.app.load_order, g))
        .unwrap_or_default();
    let spell_table = f.app.game.as_ref().and_then(|g| g.table("spells").ok());
    let load_order = f.app.load_order;
    // The abilities any of them has, in the first one's order.
    let merged = lists::merged(&targets, "SpecAbilityList", |e| Some(ability_key(e)));
    let uses_of = |t: &lists::Target, k: AbilityKey| {
        t.list("SpecAbilityList").iter().filter(|e| ability_key(e) == k).count()
    };
    let mut change: Option<(&str, lists::Outcome, &str)> = None;
    crate::widgets::two_columns(ui, 300.0, |ui, col| {
        if col == 0 {
            ui.strong("Spells");
            let id = f.id("utc-special-find");
            let needle = filter(ui, id);
            let category = category_filter(ui, id.with("category"), &categories);
            let special_offer =
                super::kept_for(ui.ctx(), id.with("offer"), &names, &load_order, || {
                    let out: Vec<usize> = names
                        .iter()
                        .enumerate()
                        .filter(|(_, c)| {
                            u16::try_from(c.row).is_ok()
                                && spell_table.as_ref().is_none_or(|t| special_ability(t, c.row))
                        })
                        .map(|(i, _)| i)
                        .collect();
                    Arc::new(out)
                });
            let shown = super::kept_for(
                ui.ctx(),
                id.with("shown"),
                &special_offer,
                &(load_order, needle.as_str().to_owned(), category),
                || {
                    let in_category = |row: usize| {
                        category.is_none_or(|c| {
                            spell_table.as_ref().and_then(|t| t.get_int(row, "Category")) == Some(c)
                        })
                    };
                    let out: Vec<usize> = special_offer
                        .iter()
                        .copied()
                        .filter(|&i| {
                            let c = &names[i];
                            needle.finds(&c.text) && in_category(c.row)
                        })
                        .collect();
                    Arc::new(out)
                },
            );
            let area =
                egui::ScrollArea::vertical().id_salt(("utc-special-all", key)).max_height(400.0);
            // (One Tab stop: the arrows move along the abilities, Space adds
            // a use of the one at the cursor, as a click does.)
            let texts: Vec<&str> = shown.iter().map(|&i| names[i].text.as_str()).collect();
            let keys_id = egui::Id::unique(("utc-special-keys", key));
            let mut keys = crate::list_keys::CheckKeys::begin(ui, keys_id, "Abilities", &texts);
            // A use more of the spell `row` on each, at its own level.
            let add_use = |row: usize| {
                let mut out = lists::Outcome::default();
                for t in targets.iter() {
                    let mut s = Struct::new(SPECIAL_ID);
                    s.set("Spell", Value::Word(row as u16));
                    let level = creature_level(&t.at).min(255) as u8;
                    s.set("SpellCasterLevel", Value::Byte(level));
                    s.set("SpellFlags", Value::Byte(1));
                    let at = t.list("SpecAbilityList").len();
                    let list = "SpecAbilityList";
                    out.edits.push(insert(t.key, t.path.clone(), list, at, s));
                    out.changed += 1;
                }
                ("Add special ability", out, "Added to")
            };
            // (Space acts on the cursor's row whether or not it is drawn:
            // the wheel may have scrolled it out of view.)
            if let Some(c) = keys.space().and_then(|p| shown.get(p)).map(|&i| &names[i]) {
                change = Some(add_use(c.row));
            }
            let out = mg_uikit::show_rows_nested(area, ui, shown.len(), |ui, range| {
                keys.scroll(ui, &range);
                for (pos, &idx) in range.clone().zip(&shown[range]) {
                    let c = &names[idx];
                    let r = crate::list_keys::grid_row(ui, false, &c.text);
                    let r = r.on_hover_text("Add a use of it");
                    keys.row(ui, pos, &r);
                    let game = described_by.as_deref();
                    if described(r, game, "spells", "SpellDesc", c.row).clicked() {
                        change = Some(add_use(c.row));
                    }
                }
            });
            keys.end(ui, out.inner_rect);
        } else {
            // As the game has them: so many uses of a spell at a caster
            // level (the file keeps an entry for each use).
            ui.strong(&title);
            mg_uikit::with_table_rows(ui, |ui| {
                egui::Grid::new(("utc-special", key)).num_columns(6).striped(true).show(ui, |ui| {
                    ability_column.column(ui);
                    ui.strong("Uses");
                    for c in [&level_column, &ready_column].into_iter().flatten() {
                        c.column(ui);
                    }
                    ui.label("");
                    ui.label("");
                    ui.end_row();
                    for m in &merged {
                        let k = m.key;
                        let is = move |e: &Struct| ability_key(e) == k;
                        let collect_having = || -> Vec<lists::Target> {
                            m.having.iter().map(|&i| targets[i].clone()).collect()
                        };
                        let first = &targets[m.having[0]];
                        super::row(ui, |ui| {
                            let r = ui.label(name_of(k.0));
                            let row = usize::try_from(k.0).unwrap_or(usize::MAX);
                            described(r, described_by.as_deref(), "spells", "SpellDesc", row);
                            super::entry_mark(ui, m.having.len(), total);
                        });
                        let uses = uses_of(first, k) as i64;
                        let differs =
                            m.having.iter().any(|&i| uses_of(&targets[i], k) as i64 != uses);
                        f.mark_if(ui, &format!("Uses#{k:?}"), differs);
                        if let Some(v) = commit_number(ui, uses, 1..=99) {
                            let entry = m.entry.clone();
                            let having = collect_having();
                            let out = lists::set_count(
                                &having,
                                "SpecAbilityList",
                                is,
                                v as usize,
                                |_| entry.clone(),
                            );
                            change = Some(("Uses", out, "Set on"));
                        }
                        if level_column.is_some()
                            && let Some(v) = commit_number(ui, k.1, 1..=60)
                        {
                            let having = collect_having();
                            let out = lists::set(
                                &having,
                                "SpecAbilityList",
                                is,
                                &["SpellCasterLevel"],
                                |e, l| Some(lists::like(e.get(l), v, Value::Byte(0))),
                            );
                            change = Some((&level_what, out, "Set on"));
                        }
                        // (Flags a file has besides stay as they are until
                        // the switch is turned.)
                        let mut on = k.2;
                        if ready_column.is_some() && ui.check_box(&mut on, "").changed() {
                            let flags = if on { ABILITY_READY } else { 0 };
                            let having = collect_having();
                            let out = lists::set(
                                &having,
                                "SpecAbilityList",
                                is,
                                &["SpellFlags"],
                                |e, l| Some(lists::like(e.get(l), flags, Value::Byte(0))),
                            );
                            change = Some((&ready_what, out, "Set on"));
                        }
                        if ui.small_button("Remove").clicked() {
                            let out = lists::remove(&targets, "SpecAbilityList", is, |_| None);
                            change = Some(("Remove special ability", out, "Taken from"));
                        }
                        // Given to those that lack it, with as many uses as
                        // the first that has it.
                        if m.having.len() < total {
                            if ui.small_button("Give to All").on_hover_text(GIVE_TIP).clicked() {
                                let lacking: Vec<lists::Target> = (0..total)
                                    .filter(|i| !m.having.contains(i))
                                    .map(|i| targets[i].clone())
                                    .collect();
                                let entry = m.entry.clone();
                                let out = lists::set_count(
                                    &lacking,
                                    "SpecAbilityList",
                                    is,
                                    uses as usize,
                                    |_| entry.clone(),
                                );
                                change = Some(("Add special ability", out, "Added to"));
                            }
                        } else {
                            ui.label("");
                        }
                        ui.end_row();
                    }
                })
            });
        }
    });
    if let Some((what, out, done)) = change {
        f.apply_each(what, out, done);
    }
}

/// The tip of the special abilities' Ready column.
const READY_TIP: &str = "Whether the creature has these uses, or starts with them spent";

/// The primary and the secondary weapon slots.
const PRIMARY: u32 = 0x10;
const SECONDARY: u32 = 0x20;

/// Equipment slots: (bit, name). The last four are the creature's natural
/// equipment.
pub(super) const SLOTS: [(u32, &str); 18] = [
    (0x1, "Helmet"),
    (0x2, "Armor"),
    (0x4, "Boots"),
    (0x8, "Gloves or Bracers"),
    (0x10, "Primary Weapon"),
    (0x20, "Secondary Weapon or Shield"),
    (0x40, "Cloak"),
    (0x80, "Left Ring"),
    (0x100, "Right Ring"),
    (0x200, "Amulet"),
    (0x400, "Belt"),
    (0x800, "Arrows"),
    (0x1000, "Bullets"),
    (0x2000, "Bolts"),
    (0x4000, "Creature Weapon (Left)"),
    (0x8000, "Creature Weapon (Right)"),
    (0x1_0000, "Creature Weapon (Bite)"),
    (0x2_0000, "Creature Hide"),
];

/// How the Equipment's slots are laid out in the width the page gives
/// them: a line each (the slot's name in a column, the item's icon and
/// name, Equip and Remove) where that has room, else (a window as
/// narrow as one opens beside the area) the slot's name over the item's
/// beside a smaller icon, Equip over Remove, so the item's name stays in
/// sight at any width.
struct SlotLayout {
    /// One line a slot, its names' column this wide; `None`: narrow.
    label: Option<f32>,
    /// The width of a row.
    width: f32,
    /// The width of Equip and Remove over each other.
    button: f32,
}

/// The icon beside a narrow slot's names.
const NARROW_ICON: egui::Vec2 = egui::vec2(40.0, 80.0);

impl SlotLayout {
    /// The least room for the item's name on a slot's line.
    const NAME: f32 = 120.0;

    fn new(ui: &Ui) -> SlotLayout {
        // (The side panel's margin keeps it clear of the scroll bar.)
        let width = ui.available_width();
        let measure = |text: &str, style: egui::TextStyle| {
            let font = style.resolve(ui.style());
            ui.painter().layout_no_wrap(text.into(), font, egui::Color32::WHITE).size().x
        };
        let body = egui::TextStyle::Body;
        let label = SLOTS.iter().map(|(_, s)| measure(s, body.clone())).fold(0.0, f32::max);
        let pad = 2.0 * ui.spacing().button_padding.x;
        let (equip, remove) = (measure("Equip", egui::TextStyle::Button) + pad, {
            measure("Remove", egui::TextStyle::Button) + pad
        });
        let gap = ui.spacing().item_spacing.x;
        let one_line = label + crate::images::ICON_MAX.x + Self::NAME + equip + remove + 4.0 * gap;
        SlotLayout { label: (width >= one_line).then_some(label), width, button: equip.max(remove) }
    }
}

/// What a slot's row reports: its item's name (clicked, dragged, its
/// menu), Equip clicked, Remove, and the row's place (a drop on it).
struct SlotRow {
    name: egui::Response,
    equip: bool,
    take: egui::Response,
    rect: egui::Rect,
}

/// What a slot's row shows: the slot, its item's icon, name (`shown`)
/// and tip, whether it is selected, and which buttons are on.
struct SlotLook<'a> {
    slot: &'a str,
    icon: &'a [crate::images::Picture],
    shown: &'a str,
    /// Marked with a warning (an item the game takes off).
    warned: bool,
    tip: Option<String>,
    selected: bool,
    striped: bool,
    can_equip: bool,
    can_take: bool,
}

/// A slot of the Equipment, laid out as `layout` says, across the whole
/// width.
fn slot_row(ui: &mut Ui, layout: &SlotLayout, look: SlotLook<'_>) -> SlotRow {
    let SlotLook { slot, icon, shown, warned, tip, selected, striped, can_equip, can_take } = look;
    let gap = ui.spacing().item_spacing.y;
    let line = ui.spacing().interact_size.y;
    let (max, lines) = match layout.label {
        Some(_) => (crate::images::ICON_MAX, line),
        None => (NARROW_ICON, 2.0 * line + gap),
    };
    let height = (crate::images::icon_size(icon, max).y + 4.0).max(lines);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(layout.width, height), egui::Sense::hover());
    if striped {
        ui.painter().rect_filled(rect, 0.0, ui.visuals().faint_bg_color);
    }
    let across = egui::Layout::left_to_right(egui::Align::Center);
    let mut row = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(across));
    if let Some(w) = layout.label {
        // (A column: the icons and names after it in line.)
        let used = crate::widgets::field_label(&mut row, slot).rect.width();
        row.add_space((w - used).max(0.0));
    }
    crate::images::icon_box(&mut row, icon, max, shown);
    let back = egui::Layout::right_to_left(egui::Align::Center);
    let (name, equip, take) = row
        .with_layout(back, |ui| {
            // (No Tab stops: the Equipment's keys reach them, Delete and
            // Shift+F10 on the slot.)
            let remove = || egui::Button::new("Remove").small().sense(egui::Sense::CLICK);
            let equip = || egui::Button::new("Equip").small().sense(egui::Sense::CLICK);
            let (equip, take) = if layout.label.is_some() {
                let take = ui.add_enabled(can_take, remove());
                (ui.add_enabled(can_equip, equip()), take)
            } else {
                let size = egui::vec2(layout.button, lines);
                let stacked = egui::Layout::top_down_justified(egui::Align::Center);
                ui.allocate_ui_with_layout(size, stacked, |ui| {
                    // (The theme's gap between the two: the slots' rows
                    // have none, and the buttons' frames, a point past
                    // each, overlapped.)
                    ui.spacing_mut().item_spacing.y = mg_uikit::metrics::GAP_S;
                    let equip = ui.add_enabled(can_equip, equip());
                    (equip, ui.add_enabled(can_take, remove()))
                })
                .inner
            };
            let equip = equip.on_hover_text("Equip the item chosen in the palette").clicked();
            let names = egui::vec2(ui.available_width(), lines);
            let down = egui::Layout::top_down(egui::Align::Min);
            let name = ui
                .allocate_ui_with_layout(names, down, |ui| {
                    if layout.label.is_none() {
                        // (A long one cut short: whole in its tip.)
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                        crate::widgets::field_label(ui, slot);
                    }
                    let width = ui.available_width();
                    // (An item worn off: a warning before its name.)
                    let mark = egui::IdSalt::new("worn-off");
                    let mut atoms = egui::Atoms::default();
                    if warned {
                        let side = egui::Vec2::splat(mg_uikit::metrics::ICON);
                        atoms.push_right(egui::Atom::custom(mark, side));
                    }
                    atoms.push_right(shown);
                    atoms.push_right(egui::Atom::grow());
                    let name = egui::Button::selectable(selected, atoms)
                        .min_size(egui::vec2(width, 0.0))
                        .truncate()
                        .sense(egui::Sense::CLICK | egui::Sense::DRAG);
                    let drawn = name.atom_ui(ui);
                    if let Some(rect) = drawn.rect(mark) {
                        let warn = ui.visuals().warn_fg_color;
                        mg_uikit::Icon::Warning.paint(ui.painter(), rect, warn);
                    }
                    let r = drawn.response;
                    match tip {
                        Some(tip) => r.on_hover_text(tip),
                        None => r,
                    }
                })
                .inner;
            (name, equip, take)
        })
        .inner;
    SlotRow { name, equip, take, rect }
}

/// A creature's items' flags (Aurora's Options, under its palette): each
/// field, labeled as Aurora labels it, and Aurora's tip with what the game
/// does with it.
pub(super) const ITEM_FLAGS: [(&str, &str); 2] = [
    ("Dropable", "Left on the creature's remains when it is killed (GetDroppableFlag)"),
    ("Pickpocketable", "A player can steal it with Pick Pocket (GetPickpocketableFlag)"),
];

/// The creature's items selected on its Inventory page (each its list and
/// place in it), the one clicked last (for Shift's range), and how long
/// the two lists were then: when either changes, the places mean other
/// items, and the selection is let go.
#[derive(Clone, Default)]
struct Selected {
    items: std::collections::BTreeSet<(&'static str, usize)>,
    anchor: Option<(&'static str, usize)>,
    lens: (usize, usize),
}

/// What the Options under the palette asked for.
#[derive(Default)]
struct OptionsOut {
    /// The flag set or cleared on every item selected: its edits.
    flags: Option<(&'static str, Vec<Edit>)>,
    /// The one item selected: taken from the backpack and equipped
    /// (Equip), unequipped into the backpack (To Backpack), or its
    /// properties opened.
    wear: Option<(usize, ResRef)>,
    stow: Option<(usize, ResRef)>,
    open: Option<(&'static str, usize)>,
}

/// Aurora's Options for the items selected: the item selected, Dropable and
/// Pickpocketable (always there; grayed while nothing is selected, as in
/// Aurora; mixed where the items differ), and for one item Equip or To
/// Backpack, and Properties.
fn item_options(
    f: &Form<'_>,
    ui: &mut Ui,
    picked: &[(&'static str, usize, &Struct)],
    names: &std::collections::HashMap<ResRef, String>,
) -> OptionsOut {
    let mut out = OptionsOut::default();
    let (key, base) = (f.key, &f.path);
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        crate::widgets::section_heading(ui, "Options");
        let what = match picked {
            [] => "Selected item: none. Click an item. Ctrl+click adds one, Shift+click a range."
                .to_string(),
            [(_, _, e)] => format!("Selected item: {}", f.entry_name(e, names)),
            many => format!("Selected items: {}", many.len()),
        };
        ui.add(egui::Label::new(what).wrap());
        ui.horizontal_wrapped(|ui| {
            for (flag, tip) in ITEM_FLAGS {
                let (mut on, mixed) = inventory::flag_state(picked.iter().map(|p| p.2), flag);
                let boxed = mg_uikit::Checkbox::new(&mut on, flag).indeterminate(mixed);
                let r = ui.add_enabled(!picked.is_empty(), boxed).on_hover_text(tip);
                if r.changed() {
                    let edits: Vec<Edit> = picked
                        .iter()
                        .filter_map(|&(list, i, e)| {
                            inventory::flag_edit(key, base.clone().item(list, i), e, flag, on)
                        })
                        .collect();
                    out.flags = Some((flag, edits));
                }
            }
        });
        let [(list, i, e)] = picked else { return };
        let (list, i) = (*list, *i);
        ui.horizontal_wrapped(|ui| {
            let r = inventory::entry_resref(e);
            if list == "ItemList" {
                let hint = "Take it from the backpack and equip it in the first free slot";
                if ui.small_button("Equip").on_hover_text(hint).clicked() {
                    out.wear = Some((i, r));
                }
            } else if ui
                .small_button("To Backpack")
                .on_hover_text("Unequip it and put it in the backpack")
                .clicked()
            {
                out.stow = Some((i, r));
            }
            if ui
                .small_button("Properties")
                .on_hover_text(
                    "Open the item's properties (a blueprint's item opens its blueprint)",
                )
                .clicked()
            {
                out.open = Some((list, i));
            }
        });
    });
    out
}

/// The slots an item can go in (its base item's `EquipableSlots`): a
/// whole item's own base item (`item`, one moved), else its blueprint's.
pub(super) fn item_slots(f: &mut Form<'_>, resref: ResRef, item: Option<&Struct>) -> u32 {
    let base = match item.and_then(|s| s.integer("BaseItem")) {
        Some(b) => Some(b),
        None => f.blueprint(BlueprintKind::Item, resref).and_then(|u| u.integer("BaseItem")),
    };
    let table = f.app.game.as_deref().and_then(|g| g.table("baseitems").ok());
    match (table, base) {
        (Some(t), Some(b)) => t.get_int(b.max(0) as usize, "EquipableSlots").unwrap_or(0) as u32,
        _ => 0,
    }
}

/// Aurora's notice on opening a creature's inventory (dialog.tlk 67646).
const INVENTORY_NOTICE: (u32, &str) = (
    67646,
    "WARNING: The game may unequip items from this creature if they do not possess the \
     appropriate feats or are not of sufficient level. This only applies to the Standard \
     Equipment.",
);

/// Aurora's question when an item needs a feat the creature lacks
/// (dialog.tlk 9069; `%s`: the feats, a line each).
const MISSING_FEATS: (u32, &str) = (
    9069,
    "This creature cannot equip the selected item because the creature is missing one or more \
     of the following feats:\n%s\n\nDo you wish to add the first feat listed above to the \
     creature so that it can equip the item?",
);

/// What an equipped item's tip says when the creature may not wear it.
const WORN_OFF: &str = "The game moves this to the backpack as it loads the creature";

/// A talk table string, else its English text.
fn tlk(game: Option<&GameData>, (strref, english): (u32, &str)) -> String {
    game.and_then(|g| g.string(mg_core::StrRef(strref))).unwrap_or_else(|| english.to_string())
}

/// An item equipped from where it was (the backpack, another slot,
/// another object's inventory): itself, and the edits that take it from
/// there (none for a copy), made with the equipping as one step; `gone`:
/// the item each of those takes; `along`: the items dragged with it from
/// another object, which go to the backpack in the same step.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Moving {
    item: Struct,
    taken: Vec<Edit>,
    gone: Vec<Struct>,
    along: Vec<Struct>,
}

impl Moving {
    /// One item, taken by `taken` (none, or its one removal).
    fn one(item: Struct, taken: Vec<Edit>) -> Moving {
        let gone = vec![item.clone(); taken.len()];
        Moving { item, taken, gone, along: Vec::new() }
    }

    /// The step's name: Equip; with items carried along, a move of them
    /// all (copies of them: their adding).
    fn name(moving: Option<&Moving>) -> String {
        match moving.map(|m| (m.along.len(), m.taken.is_empty())) {
            None | Some((0, _)) => "Equip".into(),
            Some((n, false)) => format!("Move {} items", n + 1),
            Some((n, true)) => format!("Add {} items", n + 1),
        }
    }
}

/// The Missing Feats question kept while it is asked: the slot, the item's
/// blueprint, the feats, the item moved (if one is), and the pass it was
/// last drawn in.
type Asked = (u32, ResRef, Vec<u16>, Option<Moving>, u64);

/// Whether the items `moving` is to take from where they were are still
/// there: each of its removals finds its item at its place (as the
/// removals before it leave the list: several from one list go from the
/// last place to the first).
fn still_there(f: &mut Form<'_>, moving: &Moving) -> bool {
    moving.taken.iter().zip(&moving.gone).all(|(e, gone)| {
        let Edit::RemoveItem { key, path, list, index } = e else { return true };
        let Some(Ok(doc)) = f.app.ws.as_mut().map(|ws| ws.doc(key)) else { return false };
        let items = path.get(&doc.root).and_then(|s| s.list(list));
        items.and_then(|l| l.get(*index)) == Some(gone)
    })
}

/// The creature's `items` of its list `of` once `taken` has run: without
/// those it takes out of them (an item moved from one slot to another, or
/// from the backpack).
fn after_taken(f: &Form<'_>, items: &[Struct], of: &str, taken: &[Edit]) -> Vec<Struct> {
    let mut rest = items.to_vec();
    for e in taken {
        if let Edit::RemoveItem { key, path, list, index } = e
            && (*key, path, list.as_str()) == (f.key, &f.path, of)
            && *index < rest.len()
        {
            rest.remove(*index);
        }
    }
    rest
}

/// The edits that equip `r` in slot `bit`: `moving` taken from where it
/// was and put there as it is, else a new item of blueprint `r`. What
/// the slot held goes to the end of the backpack (`backpack`), as it is;
/// after it, the items carried along with `moving`.
pub(super) fn equip_edits(
    f: &mut Form<'_>,
    (equipped, backpack): (&[Struct], &[Struct]),
    bit: u32,
    r: ResRef,
    moving: Option<&Moving>,
) -> Vec<Edit> {
    let (key, base) = (f.key, f.path.clone());
    let mut e = Vec::new();
    let taken = moving.map_or(&[][..], |m| &m.taken[..]);
    e.extend(taken.iter().cloned());
    let equipped = after_taken(f, equipped, "Equip_ItemList", taken);
    let mut backpack = after_taken(f, backpack, "ItemList", taken);
    let s = match moving {
        Some(m) => mg_module::instances::equipped_item(&f.carried(&m.item, bit), bit),
        // A placed creature holds the whole item; a blueprint its resref.
        None if f.is_instance()
            && let Some(whole) = f.held_item(r, bit) =>
        {
            whole
        }
        None => {
            let mut s = Struct::new(bit);
            s.set("EquippedRes", Value::resref(r));
            s
        }
    };
    // One item per slot; the list is kept in slot order.
    let mut to_backpack = Vec::new();
    if let Some(i) = equipped.iter().position(|s| s.id == bit) {
        e.push(remove(key, base.clone(), "Equip_ItemList", i));
        to_backpack.push(equipped[i].clone());
    }
    to_backpack.extend(moving.map_or(&[][..], |m| &m.along[..]).iter().cloned());
    // (Each at the first free place among those before it.)
    for item in to_backpack {
        let held = f.inventory_item(&backpack, &inventory::Added::Item(item));
        e.push(insert(key, base.clone(), "ItemList", backpack.len(), held.clone()));
        backpack.push(held);
    }
    let at = equipped.iter().filter(|s| s.id < bit).count();
    e.push(insert(key, base, "Equip_ItemList", at, s));
    e
}

pub(super) fn inventory(f: &mut Form<'_>, ui: &mut Ui) {
    if f.several() {
        super::inventory_together::page(f, ui, super::inventory_together::Holder::Creature);
        return;
    }
    let base = f.path.clone();
    let key = f.key;
    if !f.app.settings.no_inventory_warning {
        let notice = tlk(f.app.game.as_deref(), INVENTORY_NOTICE);
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(ui.visuals().warn_fg_color, notice);
            if ui
                .small_button("Never Warn Again")
                .on_hover_text("Options › General: Show creature inventory warning")
                .clicked()
            {
                f.app.settings.no_inventory_warning = true;
            }
        });
    }
    let equipped: Vec<Struct> = f.root.list("Equip_ItemList").unwrap_or(&[]).to_vec();
    let backpack: Vec<Struct> = f.root.list("ItemList").unwrap_or(&[]).to_vec();
    // (The icons as the creature's own inventory shows them in the game:
    // a woman's armor with her icons, whatever Options › General says.)
    let female = f.root.integer("Gender") == Some(1);
    let names = f.blueprint_names(BlueprintKind::Item);
    let name_of = |r: ResRef| names.get(&r).cloned().unwrap_or_else(|| r.to_string());
    let (mut add, mut chosen, mut equip) = (None, None, None);
    // Equip the palette's item where it fits; a backpack item equipped; an
    // equipped one put back; an item's Properties opened.
    let (mut equip_chosen, mut wear, mut stow, mut open) = (false, None, None, None);
    // Dropped on a slot (the slot, and what was dropped); an equipped item
    // taken off by its menu.
    let mut slot_drop: Option<(u32, inventory::Dragged)> = None;
    let mut incoming = inventory::Incoming::default();
    // The blueprint of an equipped item to find in the palette; an equipped
    // item's Copy and Cut (with those selected, where it is one of them).
    let (mut unequip, mut copy, mut cut, mut find) = (None, None, None, None);
    // Equipped items dropped on the backpack together: taken off into it.
    let mut stow_all: Vec<usize> = Vec::new();
    let whose = inventory::owner(key, &base);
    // (The palette's rows offer Equip here, and a dragged one is equipped
    // where it is dropped.)
    ui.data_mut(|d| d.insert_temp(super::picker::can_equip_id(), true));
    let mut edits: Vec<(&str, Edit)> = Vec::new();
    // The items selected (Aurora selects one; here Ctrl and Shift add
    // more, to set their options together).
    let item_id = egui::Id::unique(("utc-selected-items", key, base.clone()));
    let lens = (equipped.len(), backpack.len());
    let mut selected: Selected =
        ui.data(|d| d.get_temp(item_id)).filter(|s: &Selected| s.lens == lens).unwrap_or_default();
    selected.lens = lens;
    let picked: Vec<(&'static str, usize, &Struct)> = selected
        .items
        .iter()
        .filter_map(|&(list, i)| {
            let items = if list == "ItemList" { &backpack } else { &equipped };
            items.get(i).map(|e| (list, i, e))
        })
        .collect();
    // (As a drag, Copy or Cut carries them.)
    let chosen_all: Vec<inventory::Carried> = picked
        .iter()
        .map(|&(list, index, item)| inventory::Carried { list, index, item: item.clone() })
        .collect();
    let worn_chosen: Vec<inventory::Carried> =
        chosen_all.iter().filter(|c| c.list == "Equip_ItemList").cloned().collect();
    let carry = |i: usize| {
        let row =
            inventory::Carried { list: "Equip_ItemList", index: i, item: equipped[i].clone() };
        inventory::carried_with(row, &chosen_all)
    };
    let mut options = OptionsOut::default();
    let mut pick_item = None;
    // (Side by side as the store's and the placeable's, each column the
    // view's height with its own scroll; in a room too narrow for both, the
    // Properties panel at the Right Dock's 280 to 400, the palette over
    // the slots, they in a scroll of their own: `inventory_columns`.)
    let side = inventory::side_by_side(ui);
    let stacked_height = inventory::columns_height(ui);
    let columns = egui::Id::unique(("utc-inventory-columns", key));
    // (Each list a section the project may rename or hide.)
    let equipment = f.section_shown("Equipment", "Equip_ItemList");
    let backpack_section = f.section_shown("Backpack", "ItemList");
    inventory::inventory_columns(ui, columns, side, |ui, col| {
        if col == 0 {
            // (The item chosen stays in sight under the tree, and Aurora's
            // Options under it, for the items selected on the right.)
            add = f.palette_picker_over(ui, BlueprintKind::Item, "Add to Backpack", |f, ui| {
                f.chosen_item(ui);
                let chosen = f.palette_chosen(ui, BlueprintKind::Item);
                equip_chosen |= ui
                    .add_enabled(chosen.is_some(), egui::Button::new("Equip"))
                    .on_hover_text("Equip the item chosen above in the first free slot it goes in")
                    .clicked();
                options = item_options(f, ui, &picked, &names);
            });
            chosen = f.palette_chosen(ui, BlueprintKind::Item);
            ui.data_mut(|d| d.remove::<bool>(super::picker::can_equip_id()));
            // Equip, from a palette row's menu: where it fits.
            let asked = super::picker::equip_asked_id();
            if let Some(r) = ui.data_mut(|d| d.remove_temp::<ResRef>(asked)) {
                chosen = Some(r);
                equip_chosen = true;
            }
            return;
        }
        // (Side by side, in the column's own scroll; stacked, in a scroll
        // of the view's height under the palette.)
        let body = |ui: &mut Ui| {
            if let Some(heading) = &equipment {
                heading.heading(ui);
                let icons: Vec<_> =
                    equipped.iter().map(|e| f.entry_icon_of(ui.ctx(), e, female)).collect();
                // What the game takes off as it loads the creature: the
                // item marked, and why in its tip.
                let off: Vec<Option<String>> = equipped.iter().map(|e| f.wear_problem(e)).collect();
                let layout = SlotLayout::new(ui);
                // The slots are one Tab stop: the arrows, Home and End and
                // the letters typed (a slot's name) move along them while
                // they have the keyboard, choosing the item in each (with
                // Shift or Ctrl, as clicks do); Delete takes the item off,
                // Shift+F10 opens its menu.
                let keys_id = egui::Id::unique(("utc-equipment-keys", key));
                let cursor_id = keys_id.with("cursor");
                let mut cursor = ui.data(|d| d.get_temp::<usize>(cursor_id));
                let slot_names: Vec<&str> = SLOTS.iter().map(|(_, s)| *s).collect();
                let mut keys = crate::list_keys::ListKeys::begin(
                    ui,
                    keys_id,
                    "Equipment",
                    &slot_names,
                    cursor,
                    None,
                )
                .many(ui);
                let owns = keys.owns(ui);
                let keyed = keys.to();
                if keyed.is_some() {
                    cursor = keyed;
                }
                let menu_keyed = owns && crate::row_copy::menu_key(ui);
                let deleted = owns
                    && ui.input_mut(|i| {
                        i.modifiers.is_none()
                            && i.consume_key(egui::Modifiers::NONE, egui::Key::Delete)
                    });
                let slots = ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (n, (bit, slot)) in SLOTS.into_iter().enumerate() {
                        let at = equipped.iter().position(|s| s.id == bit);
                        let name = at.map(|i| f.entry_name(&equipped[i], &names));
                        let tip = at.map(|i| {
                            let r = inventory::entry_resref(&equipped[i]);
                            let mut tip = format!("{} ({r})", name.as_deref().unwrap_or(""));
                            if let Some(why) = &off[i] {
                                tip += &format!(
                                    "\n\n{WORN_OFF}: {why}{}",
                                    if why.ends_with('.') { "" } else { "." }
                                );
                            }
                            tip
                        });
                        let warned = name.is_some() && at.and_then(|i| off[i].as_ref()).is_some();
                        let shown = name.unwrap_or_else(|| "—".to_string());
                        let look = SlotLook {
                            slot,
                            icon: at.map_or(&[][..], |i| &icons[i][..]),
                            shown: &shown,
                            warned,
                            tip,
                            selected: at
                                .is_some_and(|i| selected.items.contains(&("Equip_ItemList", i))),
                            striped: n % 2 == 1,
                            can_equip: chosen.is_some(),
                            can_take: at.is_some(),
                        };
                        let SlotRow { name: r, equip: equip_here, take, rect } =
                            slot_row(ui, &layout, look);
                        keys.row(ui, &r, cursor == Some(n));
                        if r.clicked() {
                            cursor = Some(n);
                        }
                        if (r.clicked() || keyed == Some(n))
                            && let Some(i) = at
                        {
                            pick_item = Some(("Equip_ItemList", i));
                        }
                        if deleted
                            && cursor == Some(n)
                            && let Some(i) = at
                        {
                            unequip = Some(i);
                        }
                        // What is equipped is dragged: to the backpack, or
                        // to another slot it goes in.
                        if let Some(i) = at {
                            let resref = inventory::entry_resref(&equipped[i]);
                            if r.drag_started() {
                                let mut more = carry(i);
                                more.retain(|c| (c.list, c.index) != ("Equip_ItemList", i));
                                r.dnd_set_drag_payload(inventory::Dragged::Equipped {
                                    owner: whose,
                                    source: (key, base.clone()),
                                    index: i,
                                    resref,
                                    item: equipped[i].clone(),
                                    more,
                                });
                            }
                            let keyed_open = (menu_keyed && cursor == Some(n))
                                .then_some(egui::SetOpenCommand::Bool(true));
                            // (egui's own opening, by a right click, kept
                            // where Shift+F10 was not pressed.)
                            // (Under the row while it stays open, with no
                            // pointer to hang from.)
                            let mut menu = egui::Popup::context_menu(&r);
                            let at_id = r.id.with("keyed-menu-at");
                            if keyed_open.is_some() {
                                ui.data_mut(|d| d.insert_temp(at_id, r.rect.left_bottom()));
                                menu = menu.open_memory(keyed_open);
                            } else if r.secondary_clicked() {
                                ui.data_mut(|d| d.remove::<egui::Pos2>(at_id));
                            }
                            if let Some(at) = ui.data(|d| d.get_temp::<egui::Pos2>(at_id)) {
                                menu = menu.at_position(at);
                            }
                            menu.style(mg_uikit::menu_style).show_menu(|ui| {
                                menu::menu_groups(ui, |ui, group| match group {
                                    MenuGroup::Open => {
                                        let found = names.contains_key(&resref);
                                        if inventory::find_in_palette_button(ui, found) {
                                            find = Some(resref);
                                            ui.close();
                                        }
                                    }
                                    MenuGroup::Edit => {
                                        if ui.button("To Backpack").clicked() {
                                            stow = Some((i, resref));
                                            ui.close();
                                        }
                                    }
                                    MenuGroup::Clipboard => {
                                        if ui.button(menu::labels::CUT).clicked() {
                                            cut = Some(i);
                                            ui.close();
                                        }
                                        if ui.button(menu::labels::COPY).clicked() {
                                            copy = Some(i);
                                            ui.close();
                                        }
                                    }
                                    MenuGroup::Delete => {
                                        // (The slots read Delete alone: no
                                        // Cut or Copy by key.)
                                        let delete = crate::keys::shown(
                                            &egui::KeyboardShortcut::new(
                                                egui::Modifiers::NONE,
                                                egui::Key::Delete,
                                            ),
                                            ui.ctx().os() == egui::os::OperatingSystem::Mac,
                                        );
                                        if menu::keyed(ui, "Remove", &delete).clicked() {
                                            unequip = Some(i);
                                            ui.close();
                                        }
                                    }
                                    // (Last, as in Aurora's menus.)
                                    MenuGroup::Properties
                                        if ui
                                            .button(menu::labels::PROPERTIES)
                                            .on_hover_text(inventory::PROPERTIES_TIP)
                                            .clicked() =>
                                    {
                                        open = Some(("Equip_ItemList", i));
                                        ui.close();
                                    }
                                    _ => {}
                                });
                            });
                        }
                        if equip_here {
                            equip = Some(bit);
                        }
                        if take.clicked()
                            && let Some(i) = at
                        {
                            edits.push(("Unequip", remove(key, base.clone(), "Equip_ItemList", i)));
                        }
                        // The slot's row (from its name to its buttons)
                        // takes what is dropped on it.
                        if let Some(d) = inventory::dropped_on(ui, rect) {
                            slot_drop = Some((bit, d));
                        }
                    }
                });
                keys.end(ui, slots.response.rect);
                if let Some(c) = cursor {
                    ui.data_mut(|d| d.insert_temp(cursor_id, c));
                }
                ui.add_space(crate::widgets::SECTION_GAP);
            }
            if let Some(heading) = &backpack_section {
                heading.heading(ui);
                let path = base.clone();
                let in_pack: Vec<usize> =
                    selected.items.iter().filter(|c| c.0 == "ItemList").map(|c| c.1).collect();
                let copied = f.app.item_clip.len();
                let ctx = ui.ctx().clone();
                let mut row = |_: usize, it: &Struct| {
                    (f.entry_icon_of(&ctx, it, female), f.entry_name(it, &names))
                };
                let look = inventory::ItemLook {
                    row: &mut row,
                    infinite: false,
                    selected: &in_pack,
                    also: &worn_chosen,
                    equip: true,
                    copied,
                    palette: &names,
                };
                let mut out = inventory::item_list(ui, key, &path, &backpack, look);
                edits.extend(std::mem::take(&mut out.edits));
                if let Some(i) = out.clicked {
                    pick_item = Some(("ItemList", i));
                }
                // The creature's own: an equipped item dropped on the
                // backpack comes off into it (those dragged with it too,
                // the backpack's own staying where they are); Equip from a
                // row's menu.
                match &out.dropped {
                    Some(inventory::Dragged::Equipped { owner, index, resref, more, .. })
                        if *owner == whose && more.is_empty() =>
                    {
                        stow = Some((*index, *resref));
                    }
                    Some(d) if d.owner() == Some(whose) => {
                        let worn = d.carried().into_iter().filter(|c| c.list == "Equip_ItemList");
                        stow_all = worn.map(|c| c.index).collect();
                    }
                    _ => {}
                }
                // (A move within the backpack keeps the lists' lengths:
                // the places selected then hold other items.)
                if !out.moved.is_empty() {
                    ui.data_mut(|d| d.remove::<Selected>(item_id));
                }
                if let Some((i, inventory::Ask::Equip)) = out.asked {
                    wear = backpack.get(i).map(|e| (i, inventory::entry_resref(e), None));
                }
                // And what every inventory does: pasted, dragged from the
                // palette or from another object's inventory, copied, moved.
                incoming = f.list_events(ui, &backpack, &mut out, whose, &path);
            }
        };
        let id = egui::Id::unique(("utc-inventory", key));
        match side {
            true => super::side_gutter(ui, body),
            false => super::side_panel(ui, id, Some(stacked_height), body),
        }
    });
    // A click selects the item alone; with Ctrl, adds it or takes it away;
    // with Shift, the items from the one clicked last to it (the slots in
    // their order, then the backpack).
    if let Some(p) = pick_item {
        let listed: Vec<(&'static str, usize)> = (0..equipped.len())
            .map(|i| ("Equip_ItemList", i))
            .chain((0..backpack.len()).map(|i| ("ItemList", i)))
            .collect();
        let m = ui.input(|i| i.modifiers);
        let s = &mut selected;
        crate::widgets::select_in_list(&mut s.items, &mut s.anchor, &listed, p, m.command, m.shift);
    }
    if let Some((flag, set)) = options.flags.take() {
        apply(f, flag, set);
    }
    if let Some((i, r)) = options.wear {
        wear = Some((i, r, None));
    }
    stow = stow.or(options.stow);
    open = open.or(options.open);
    ui.data_mut(|d| d.insert_temp(item_id, selected));
    // The first free slot an item goes in: for Equip without a slot named.
    let free_slot = |f: &mut Form<'_>, r: ResRef, item: Option<&Struct>| -> Result<u32, String> {
        let fits = item_slots(f, r, item);
        if fits == 0 {
            return Err(format!("{} can't be equipped", name_of(r)));
        }
        SLOTS
            .iter()
            .map(|(bit, _)| *bit)
            .filter(|bit| fits & bit != 0)
            .find(|bit| !equipped.iter().any(|s| s.id == *bit))
            .ok_or_else(|| format!("Every slot {} goes in is taken: remove one first", name_of(r)))
    };
    if let (true, Some(r)) = (equip_chosen, chosen) {
        match free_slot(f, r, None) {
            Ok(bit) => equip = Some(bit),
            Err(why) => f.app.log.warn(why),
        }
    }
    if let Some(i) = copy.filter(|&i: &usize| i < equipped.len()) {
        let _ = f.copy_items(ui, &carry(i));
    }
    if let Some(i) = cut.filter(|&i: &usize| i < equipped.len()) {
        f.cut_items(ui, &(key, base.clone()), &carry(i));
    }
    if let Some(i) = unequip {
        edits.push(("Unequip", remove(key, base.clone(), "Equip_ItemList", i)));
    }
    if let Some(r) = find {
        f.find_in_palette(ui, BlueprintKind::Item, r);
    }
    // An item equipped from where it was, as it is (not made again from
    // its blueprint), taken from there in the same step.
    let mut moving: Option<Moving> = None;
    // Dropped on a slot: the palette's item equipped there; a backpack item
    // taken out and equipped there; an equipped one moved to it; one from
    // another object's inventory equipped here, and taken from there unless
    // Ctrl is held, which copies it.
    // (Whether it was a drop, and of the creature's primary weapon.)
    let dropped = slot_drop.is_some();
    let mut from_primary = slot_drop.as_ref().is_some_and(|(_, d)| {
        matches!(d, inventory::Dragged::Equipped { owner, index, .. }
            if *owner == whose && equipped.get(*index).is_some_and(|s| s.id == PRIMARY))
    });
    // Several dropped on a slot: the one the drag began on goes in it
    // where it fits, else the first of them that does; the rest, from
    // another object, go to the backpack in the same step (the creature's
    // own stay where they are). None fitting: nothing changes.
    if let Some((bit, d)) = slot_drop.take_if(|(_, d)| d.count() > 1) {
        ui.data_mut(|d| d.remove::<Selected>(item_id));
        let carried = d.carried();
        let lead = d.lead();
        let mut order: Vec<&inventory::Carried> = carried.iter().collect();
        order.sort_by_key(|c| Some((c.list, c.index)) != lead);
        let fits = |f: &mut Form<'_>, c: &inventory::Carried| {
            item_slots(f, inventory::entry_resref(&c.item), Some(&c.item)) & bit != 0
        };
        let pick = order.into_iter().find(|c| fits(f, c)).cloned();
        let own = d.owner() == Some(whose);
        match pick {
            None => {
                f.app.log.error(format!("None of the {} items goes in that slot", carried.len()))
            }
            Some(c) if own => {
                let at = |s: &Struct| s.id;
                let worn = (c.list == "Equip_ItemList").then(|| equipped.get(c.index).map(at));
                from_primary = worn == Some(Some(PRIMARY));
                // (One of its own worn there already stays.)
                if worn != Some(Some(bit)) {
                    let r = inventory::entry_resref(&c.item);
                    let taken = vec![remove(key, base.clone(), c.list, c.index)];
                    moving = Some(Moving::one(c.item, taken));
                    (equip, chosen) = (Some(bit), Some(r));
                }
            }
            Some(c) => {
                let (taken, gone) = f.taking(ui, &d).into_iter().unzip();
                let is_c = |o: &&inventory::Carried| (o.list, o.index) == (c.list, c.index);
                let along = carried.iter().filter(|o| !is_c(o)).map(|o| o.item.clone()).collect();
                let r = inventory::entry_resref(&c.item);
                moving = Some(Moving { item: c.item, taken, gone, along });
                (equip, chosen) = (Some(bit), Some(r));
            }
        }
    }
    match slot_drop {
        Some((bit, inventory::Dragged::Palette(r))) => (equip, chosen) = (Some(bit), Some(r)),
        Some((bit, inventory::Dragged::Listed { owner, index, resref, .. })) if owner == whose => {
            wear = Some((index, resref, Some(bit)));
        }
        Some((bit, inventory::Dragged::Equipped { owner, index, resref, item, .. }))
            if owner == whose =>
        {
            if equipped.get(index).is_some_and(|s| s.id != bit) {
                let taken = vec![remove(key, base.clone(), "Equip_ItemList", index)];
                moving = Some(Moving::one(item, taken));
                (equip, chosen) = (Some(bit), Some(resref));
            }
        }
        Some((bit, d)) => {
            if let inventory::Dragged::Listed { resref, item, .. }
            | inventory::Dragged::Equipped { resref, item, .. } = &d
            {
                let (taken, gone) = f.taking(ui, &d).into_iter().unzip();
                moving = Some(Moving { item: item.clone(), taken, gone, along: Vec::new() });
                (equip, chosen) = (Some(bit), Some(*resref));
            }
        }
        None => {}
    }
    if let Some((i, r, slot)) = wear
        && let Some(item) = backpack.get(i)
    {
        let slot = match slot {
            Some(bit) if item_slots(f, r, Some(item)) & bit != 0 => Ok(bit),
            Some(_) => Err(format!("{} does not go in that slot", f.entry_name(item, &names))),
            None => free_slot(f, r, Some(item)),
        };
        match slot {
            Ok(bit) => {
                let taken = vec![remove(key, base.clone(), "ItemList", i)];
                moving = Some(Moving::one(item.clone(), taken));
                (equip, chosen) = (Some(bit), Some(r));
                ui.data_mut(|d| d.remove::<Selected>(item_id));
            }
            Err(why) => f.app.log.warn(why),
        }
    }
    // Put in the backpack as it is, at its end, in the same step.
    if let Some((i, _)) = stow
        && let Some(item) = equipped.get(i)
    {
        let item = f.inventory_item(&backpack, &inventory::Added::Item(item.clone()));
        let moved = vec![
            remove(key, base.clone(), "Equip_ItemList", i),
            insert(key, base.clone(), "ItemList", backpack.len(), item),
        ];
        apply(f, "Unequip to backpack", moved);
        ui.data_mut(|d| d.remove::<Selected>(item_id));
    }
    // Several taken off together: out of their slots and into the
    // backpack, in their order, as they are, in one step.
    if !stow_all.is_empty() {
        let worn: Vec<inventory::Carried> = (stow_all.iter())
            .filter_map(|&i| {
                let item = equipped.get(i)?.clone();
                Some(inventory::Carried { list: "Equip_ItemList", index: i, item })
            })
            .collect();
        let source = (key, base.clone());
        let mut moved: Vec<Edit> =
            inventory::removals(&source, &worn).into_iter().map(|(e, _)| e).collect();
        let mut pack = backpack.clone();
        for c in &worn {
            let item = f.inventory_item(&pack, &inventory::Added::Item(c.item.clone()));
            moved.push(insert(key, base.clone(), "ItemList", pack.len(), item.clone()));
            pack.push(item);
        }
        let what = match worn.len() {
            1 => "Unequip to backpack".to_string(),
            n => format!("Unequip {n} items to backpack"),
        };
        apply(f, &what, moved);
        ui.data_mut(|d| d.remove::<Selected>(item_id));
    }
    if let Some((list, i)) = open {
        let items = if list == "ItemList" { &backpack } else { &equipped };
        if let Some(entry) = items.get(i) {
            f.item_properties(&base, list, i, entry);
        }
    }
    // An item that needs a feat the creature lacks: Aurora asks whether to
    // add the first (and does not equip it otherwise; one moved stays where
    // it was).
    let ask = egui::Id::unique(("utc-equip-feat", key, base.clone()));
    if let (Some(mut bit), Some(r)) = (equip, chosen) {
        let whole = moving.as_ref().map(|m| &m.item).filter(|s| inventory::is_whole(s));
        // A weapon dropped on the secondary weapon slot while the primary
        // is free goes in the primary, as in Aurora (seen with a longsword,
        // a dagger and a hand axe; a torch, which goes in the secondary
        // alone, stays there); so one dragged there from the primary stays
        // in the primary (after the question about a missing feat, whose
        // Yes still adds it: Aurora, 2026-10-30).
        let taken = moving.as_ref().map_or(&[][..], |m| &m.taken[..]);
        if dropped
            && bit == SECONDARY
            && item_slots(f, r, whole) & PRIMARY != 0
            && !after_taken(f, &equipped, "Equip_ItemList", taken).iter().any(|s| s.id == PRIMARY)
        {
            bit = PRIMARY;
        }
        let stays = from_primary && bit == PRIMARY;
        if item_slots(f, r, whole) & bit == 0 {
            let name = whole.map_or_else(|| name_of(r), |s| f.entry_name(s, &names));
            f.app.log.error(format!("{name} does not go in that slot"));
        } else {
            let feats: Vec<u16> = f
                .root
                .list("FeatList")
                .unwrap_or(&[])
                .iter()
                .filter_map(|s| s.integer("Feat"))
                .map(|v| v as u16)
                .collect();
            // (A moved whole item's own properties, else its blueprint's.)
            let item = match whole {
                Some(s) => Some(s.clone()),
                None => f.blueprint(BlueprintKind::Item, r),
            };
            let missing = match (f.app.game.as_deref(), item) {
                (Some(g), Some(item)) => g.missing_feats(&item, &feats),
                _ => Vec::new(),
            };
            if missing.is_empty() {
                if !stays {
                    let e = equip_edits(f, (&equipped, &backpack), bit, r, moving.as_ref());
                    apply(f, &Moving::name(moving.as_ref()), e);
                }
            } else {
                let asked: Asked = (bit, r, missing, moving, ui.ctx().cumulative_pass_nr());
                ui.data_mut(|d| d.insert_temp(ask, asked));
            }
        }
    }
    // (The question's window doesn't block. One left unanswered when the
    // page was (not drawn in the pass before) is dropped, not asked again
    // of whatever creature is at this place later; so is one whose item is
    // no longer where it was to be taken from: its Yes took out whatever
    // stood there by then, and equipped the copy it kept.)
    let pass = ui.ctx().cumulative_pass_nr();
    let asked = ui.data(|d| d.get_temp::<Asked>(ask)).filter(|(.., moving, drawn)| {
        drawn + 1 >= pass && moving.as_ref().is_none_or(|m| still_there(f, m))
    });
    ui.data_mut(|d| match &asked {
        Some((bit, r, missing, moving, _)) => {
            let drawn: Asked = (*bit, *r, missing.clone(), moving.clone(), pass);
            d.insert_temp(ask, drawn);
        }
        None => d.remove::<Asked>(ask),
    });
    if let Some((bit, r, missing, moving, _)) = asked {
        let game = f.app.game.as_deref();
        let names: Vec<String> = missing
            .iter()
            .map(|&feat| {
                game.and_then(|g| {
                    let strref = g.table("feat").ok()?.get_int(usize::from(feat), "FEAT")?;
                    g.string(mg_core::StrRef(strref as u32))
                })
                .unwrap_or_else(|| format!("({feat})"))
            })
            .collect();
        let text = tlk(game, MISSING_FEATS).replacen("%s", &names.join("\n"), 1);
        let (mut yes, mut no) = (false, false);
        use crate::settings::MissingFeats;
        match f.app.settings.missing_feats {
            // (Options › General › Questions answers it.)
            MissingFeats::Add => yes = true,
            MissingFeats::Refuse => no = true,
            MissingFeats::Ask => {
                // (Escape is its No.)
                let always_id = ask.with("always");
                let (on, tip) = crate::widgets::always_now(
                    ui.ctx(),
                    always_id,
                    &format!("{} › Equipping without the feats", crate::widgets::QUESTIONS_AT),
                );
                let window = crate::widgets::modal(ui.ctx(), "Missing Feats").id(ask.with("modal"));
                let footed = window.show_foot(ui.ctx(), |ui| {
                    ui.set_max_width(360.0);
                    crate::widgets::field_label(ui, text);
                    (
                        (),
                        crate::widgets::Foot::new()
                            .check("Always do this", on, Some(tip))
                            .main("Yes", true)
                            .leave("No"),
                    )
                });
                let mut always = false;
                let mut said_no = false;
                if let Some(fd) = footed {
                    said_no = fd.pressed.clicked("No");
                    always = crate::widgets::always_kept(ui.ctx(), always_id, fd.pressed.checked);
                    yes = fd.pressed.main();
                    no = fd.pressed.cancelled();
                }
                // (Always so: Options' choice, from now on; not Escape's.)
                if always && (yes || said_no) {
                    f.app.settings.missing_feats =
                        if yes { MissingFeats::Add } else { MissingFeats::Refuse };
                }
            }
        }
        if yes {
            let count = f.root.list("FeatList").map_or(0, <[_]>::len);
            let mut feat = Struct::new(FEAT_ID);
            feat.set("Feat", Value::Word(missing[0]));
            let mut e = vec![insert(key, base.clone(), "FeatList", count, feat)];
            e.extend(equip_edits(f, (&equipped, &backpack), bit, r, moving.as_ref()));
            apply(f, &Moving::name(moving.as_ref()), e);
        }
        if yes || no {
            ui.data_mut(|d| d.remove::<Asked>(ask));
        }
    }
    incoming.adds.extend(add.map(inventory::Added::Blueprint));
    f.apply_list(&base, &backpack, incoming, edits);
}

#[cfg(test)]
mod tests {
    use super::*;
    use mg_core::ResType;

    fn ability(spell: u16, level: u8) -> Struct {
        let mut s = Struct::new(SPECIAL_ID);
        s.set("Spell", Value::Word(spell));
        s.set("SpellCasterLevel", Value::Byte(level));
        s.set("SpellFlags", Value::Byte(1));
        s
    }

    #[test]
    fn deleted_and_unnamed_rows_are_not_offered() {
        let text =
            b"2DA V2.0\n\n  Label Name Innate\n0 Acid_Fog 2 6\n1 DELETED_PRO_Cold 5118 ****\n\
            2 Bless_Weapon **** ****\n3 Padding 7 ****\n4 **** **** ****\n";
        let t = mg_2da::TwoDa::parse(&text[..], mg_core::Codepage::default()).unwrap();
        let offer: Vec<bool> = (0..5).map(|r| offered(&t, r, "Name", "Label")).collect();
        assert_eq!(offer, [true, false, false, false, false]);
        assert_eq!(row_line(&t, "spells", 0), "spells.2da row 0: Acid_Fog, innate level 6");
        assert_eq!(row_line(&t, "feat", 4), "feat.2da row 4");
    }

    #[test]
    fn special_abilities_are_spells_and_creature_abilities_without_a_master() {
        let text = b"2DA V2.0\n\n  Label Name UserType Master\n0 Acid_Fog 2 1 ****\n\
            1 AURA_BLINDING 5226 2 ****\n2 BARBARIAN_RAGE 3 3 ****\n3 ACTIVATE_ITEM 4 4 ****\n\
            4 GR_SHADOW_CON_Acid_Arrow 6309 1 71\n5 ITEM_Teleport 83473 **** ****\n\
            6 DELETED 9 1 ****\n";
        let t = mg_2da::TwoDa::parse(&text[..], mg_core::Codepage::default()).unwrap();
        let offer: Vec<bool> = (0..7).map(|r| special_ability(&t, r)).collect();
        assert_eq!(offer, [true, true, false, false, false, false, false]);
    }

    #[test]
    fn special_abilities_are_uses_of_a_spell_at_a_caster_level() {
        // Three entries of one spell at one level are three uses of it; the
        // same spell at another level is another ability.
        let list = [ability(10, 5), ability(20, 5), ability(10, 5), ability(10, 9), ability(10, 5)];
        let groups = lists::merge(&[&list], |e| Some(ability_key(e)));
        let shape: Vec<AbilityKey> = groups.iter().map(|g| g.key).collect();
        assert_eq!(shape, [(10, 5, true), (20, 5, true), (10, 9, true)]);

        let key = ResKey::parse("c", ResType::UTC).unwrap();
        let mut creature = Struct::new(0);
        creature.set("SpecAbilityList", Value::List(list.to_vec()));
        let t = [lists::Target::new(key, GffPath::root(), creature)];
        let is = |e: &Struct| ability_key(e) == (10, 5, true);
        let uses = |n: usize| lists::set_count(&t, "SpecAbilityList", is, n, |_| list[0].clone());
        // More uses: copies after its last entry.
        let inserted: Vec<usize> = uses(5)
            .edits
            .iter()
            .map(|e| match e {
                Edit::InsertItem { index, item, .. } if *item == list[0] => *index,
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(inserted, [5, 6]);
        // Fewer: its last entries go, the last first.
        let removed: Vec<usize> = uses(1)
            .edits
            .iter()
            .map(|e| match e {
                Edit::RemoveItem { index, .. } => *index,
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(removed, [4, 2]);
        // None: all of them; as many: nothing.
        assert_eq!(uses(0).edits.len(), 3);
        assert!(uses(3).edits.is_empty());

        // Uses flagged otherwise but ready all the same are one ability (the
        // game reads the flags as yes or no); spent ones are another.
        let flagged = |flags: u8| {
            let mut s = ability(10, 5);
            s.set("SpellFlags", Value::Byte(flags));
            s
        };
        let flags = [flagged(1), flagged(5), flagged(0), flagged(2)];
        let groups = lists::merge(&[&flags], |e| Some(ability_key(e)));
        let shape: Vec<(bool, usize)> = groups
            .iter()
            .map(|g| (g.key.2, flags.iter().filter(|e| ability_key(e) == g.key).count()))
            .collect();
        assert_eq!(shape, [(true, 3), (false, 1)]);
    }

    #[test]
    fn talent_categories_are_named_for_people() {
        assert_eq!(category_name("Harmful_AOE_Discriminant"), "Harmful AOE Discriminant");
        assert_eq!(category_name("TALENT_CATEGORY_BENEFICIAL_SUMMON"), "Beneficial Summon");
        assert_eq!(category_name("TALENT_CATEGORY_HARMFUL_MELEE "), "Harmful Melee");
        assert_eq!(category_name("TALENT_DISPEL"), "Dispel");
    }
}
