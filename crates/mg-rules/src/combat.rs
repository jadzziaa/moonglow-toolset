//! A creature's combat numbers as the game works them out from what its
//! file holds: its armor class with its armor, shield and items, its base
//! attack bonus, each hand's attack bonus, attacks and damage, its saves
//! and spell resistance with its items, and its hit points. The Statistics
//! page's Combat section shows them, each with what it adds up.
//!
//! Every term is the game's own table where there is one (baseitems.2da,
//! armor.2da and parts_chest.2da, the item property cost tables,
//! ruleset.2da's constants, creaturesize.2da, the classes' attack and
//! saving throw tables), so that a module's own tables count; what the
//! engine hard-codes was measured in it (`engine_combat.rs`). What a server
//! changes as it runs (spells, scripts' effects, a module's own combat
//! rules, NWNX) is not the file's to know.

use mg_core::{ResRef, StrRef};
use mg_gff::Struct;

use crate::GameData;
use crate::creatures::{CreatureSheet, modifier};
use crate::items::{ItemProperty, ItemValue};

/// Equipment slots (`Equip_ItemList` struct ids).
pub mod slot {
    pub const CHEST: u32 = 0x2;
    pub const RIGHT_HAND: u32 = 0x10;
    pub const LEFT_HAND: u32 = 0x20;
    pub const ARROWS: u32 = 0x800;
    pub const BULLETS: u32 = 0x1000;
    pub const BOLTS: u32 = 0x2000;
    /// The creature weapons (left, right, bite) and the hide.
    pub const CREATURE_WEAPONS: [u32; 3] = [0x4000, 0x8000, 0x10000];
    pub const HIDE: u32 = 0x20000;
}

/// Feats the engine gives combat effects (nwscript `FEAT_*`).
pub mod feat {
    pub const AMBIDEXTERITY: u16 = 1;
    pub const DODGE: u16 = 10;
    pub const IMPROVED_TWO_WEAPON_FIGHTING: u16 = 20;
    pub const TWO_WEAPON_FIGHTING: u16 = 41;
    pub const WEAPON_FINESSE: u16 = 42;
    pub const DIAMOND_SOUL: u16 = 215;
    pub const GOOD_AIM: u16 = 250;
    pub const RAPID_RELOAD: u16 = 411;
    pub const ZEN_ARCHERY: u16 = 412;
    pub const EPIC_ARMOR_SKIN: u16 = 490;
    pub const EPIC_PROWESS: u16 = 584;
    /// The first of ten: Epic Improved Spell Resistance 1 to 10.
    pub const EPIC_SPELL_RESISTANCE_1: u16 = 699;
    /// The first of ten: Epic Toughness 1 to 10.
    pub const EPIC_TOUGHNESS_1: u16 = 754;
    pub const DEATHLESS_VIGOR: u16 = 891;
    pub const MONK_AC_BONUS: u16 = 260;
    /// The first of five: Sacred Defense 1 to 5 (a Champion of Torm's).
    pub const SACRED_DEFENSE_1: u16 = 904;
}

/// Item property types (itempropdef.2da rows) the numbers read.
mod prop {
    pub(super) const ABILITY: u16 = 0;
    pub(super) const ARMOR: u16 = 1;
    pub(super) const ENHANCEMENT: u16 = 6;
    pub(super) const ATTACK_PENALTY: u16 = 10;
    pub(super) const DAMAGE: u16 = 16;
    pub(super) const DAMAGE_PENALTY: u16 = 21;
    pub(super) const DECREASE_ABILITY: u16 = 27;
    pub(super) const DECREASE_AC: u16 = 28;
    pub(super) const HASTE: u16 = 35;
    pub(super) const SPELL_RESISTANCE: u16 = 39;
    pub(super) const SAVES: u16 = 40;
    pub(super) const SAVES_SPECIFIC: u16 = 41;
    pub(super) const KEEN: u16 = 43;
    pub(super) const MIGHTY: u16 = 45;
    pub(super) const REDUCED_SAVES: u16 = 49;
    pub(super) const REDUCED_SAVES_SPECIFIC: u16 = 50;
    pub(super) const ATTACK_BONUS: u16 = 56;
    pub(super) const TO_HIT_PENALTY: u16 = 60;
    pub(super) const MONSTER_DAMAGE: u16 = 77;
}

/// The armor class types (nwscript `AC_*`, baseitems.2da `AC_Enchant`,
/// iprp_acmodtype.2da).
const AC_DODGE: usize = 0;
const AC_NATURAL: usize = 1;
const AC_ARMOR: usize = 2;
const AC_SHIELD: usize = 3;
const AC_DEFLECTION: usize = 4;

/// What a number adds up: each term, named, with its value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Total {
    pub value: i32,
    pub parts: Vec<(String, i32)>,
    /// What the value leaves out, said under its terms.
    pub notes: Vec<String>,
}

impl Total {
    fn add(&mut self, label: impl Into<String>, v: i32) {
        if v != 0 {
            self.value = self.value.saturating_add(v);
            self.parts.push((label.into(), v));
        }
    }

    /// The term of that name's value (0 without it).
    pub fn part(&self, label: &str) -> i32 {
        self.parts.iter().filter(|(l, _)| l == label).map(|(_, v)| v).sum()
    }

    /// The terms, one to a line ("Dexterity +2"), for a tooltip.
    pub fn breakdown(&self) -> String {
        let lines = self.parts.iter().map(|(l, v)| format!("{l} {}", signed(*v)));
        lines.chain(self.notes.iter().cloned()).collect::<Vec<_>>().join("\n")
    }
}

/// A number with its sign: "+2", "-1", "0".
pub fn signed(v: i32) -> String {
    if v > 0 { format!("+{v}") } else { v.to_string() }
}

/// Dice and a bonus: `count`d`sides`+`bonus`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Dice {
    pub count: u32,
    pub sides: u32,
    pub bonus: i32,
}

impl Dice {
    /// The average roll.
    pub fn average(&self) -> f32 {
        self.count as f32 * (self.sides as f32 + 1.0) / 2.0 + self.bonus as f32
    }

    /// "1d8+4", "2d6", "+3".
    pub fn text(&self) -> String {
        let dice = if self.count > 0 && self.sides > 0 {
            format!("{}d{}", self.count, self.sides)
        } else {
            String::new()
        };
        match (dice.is_empty(), self.bonus) {
            (true, b) => signed(b),
            (false, 0) => dice,
            (false, b) => format!("{dice}{}", signed(b)),
        }
    }
}

/// A hand's damage: its weapon's (with the bonuses of its kind) and the
/// other kinds its properties add, each named.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Damage {
    pub base: Dice,
    /// The bonus's terms (Strength, enhancement, specialization...).
    pub bonus: Total,
    /// Other damage: (its kind, its dice).
    pub extra: Vec<(String, Dice)>,
    /// The lowest roll that threatens a critical hit (19 for 19-20).
    pub threat: u32,
    pub multiplier: u32,
}

impl Damage {
    /// The average of a hit that is not a critical one.
    pub fn average(&self) -> f32 {
        self.base.average() + self.extra.iter().map(|(_, d)| d.average()).sum::<f32>()
    }

    /// "1d8+4 (avg 8.5)", with the other kinds: "1d8+4, 1d6 Fire (avg 12.0)".
    pub fn text(&self) -> String {
        let mut parts = vec![self.base.text()];
        parts.extend(self.extra.iter().map(|(kind, d)| format!("{} {kind}", d.text())));
        format!("{} (avg {:.1})", parts.join(", "), self.average())
    }

    /// "19-20/x2", "20/x3".
    pub fn critical_text(&self) -> String {
        if self.threat >= 20 {
            format!("20/x{}", self.multiplier)
        } else {
            format!("{}-20/x{}", self.threat, self.multiplier)
        }
    }
}

/// What a hand fights with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandKind {
    MainHand,
    OffHand,
    Ranged,
    Unarmed,
    CreatureWeapon,
}

/// One hand's (or creature weapon's) attacks.
#[derive(Debug, Clone, PartialEq)]
pub struct Hand {
    pub kind: HandKind,
    /// The weapon's name, or "Unarmed".
    pub weapon: String,
    /// Its highest attack bonus, and what it adds up.
    pub attack: Total,
    /// The attack bonus of each attack of a round.
    pub attacks: Vec<i32>,
    /// How many of `attacks`, first, the round adds as it is fought
    /// (Haste's): not in the creature's count of attacks (NWNX's
    /// `GetAttacksPerRound`).
    pub extra: usize,
    pub damage: Damage,
}

/// A creature's combat numbers ([`GameData::combat`]).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Combat {
    /// The ability scores with its items' bonuses, in
    /// [`ABILITIES`](crate::creatures::ABILITIES) order.
    pub abilities: [i32; 6],
    pub armor_class: Total,
    pub base_attack: i32,
    pub hands: Vec<Hand>,
    /// Fortitude, Reflex, Will.
    pub saves: [Total; 3],
    pub spell_resistance: Total,
    pub hit_points: Total,
    /// The items it wears that the game takes off (it may not wear them):
    /// their names.
    pub taken_off: Vec<String>,
}

/// An equipped item the creature keeps on.
struct Worn {
    slot: u32,
    item: Struct,
    value: ItemValue,
}

/// Highest increase and highest decrease of a kind of bonus (most do not
/// add up: the best of each applies).
#[derive(Debug, Clone, Copy, Default)]
struct Best {
    up: i32,
    down: i32,
}

impl Best {
    fn raise(&mut self, v: i32) {
        self.up = self.up.max(v);
    }
    fn lower(&mut self, v: i32) {
        self.down = self.down.max(v);
    }
    fn net(self) -> i32 {
        self.up - self.down
    }
}

impl GameData {
    /// A ruleset.2da constant by its label, or `default` where the table
    /// or the row is missing.
    pub fn ruleset(&self, label: &str, default: f32) -> f32 {
        let Ok(t) = self.table("ruleset") else { return default };
        (0..t.len())
            .find(|&r| t.get(r, "Label").is_some_and(|l| l.eq_ignore_ascii_case(label)))
            .and_then(|r| t.get_float(r, "Value"))
            .unwrap_or(default)
    }

    fn ruleset_int(&self, label: &str, default: i32) -> i32 {
        self.ruleset(label, default as f32) as i32
    }

    fn base_int(&self, base_item: u32, column: &str) -> Option<i32> {
        self.table("baseitems").ok()?.get_int(base_item as usize, column)
    }

    /// A creature's size category (appearance.2da `SIZECATEGORY`; 3,
    /// medium, where it has none).
    pub fn creature_size(&self, appearance: u32) -> i32 {
        let t = self.table("appearance").ok();
        t.and_then(|t| t.get_int(appearance as usize, "SIZECATEGORY")).unwrap_or(3)
    }

    /// The value of a property's cost (its cost table's `Value`, as a
    /// size: the penalty tables hold it negative).
    fn property_value(&self, p: &ItemProperty) -> i32 {
        self.property_table(p)
            .and_then(|t| self.table(&t).ok()?.get_int(p.cost_value as usize, "Value"))
            .map_or(0, i32::abs)
    }

    /// The dice of a damage property's cost (iprp_damagecost.2da or
    /// iprp_monstcost.2da: `NumDice`, `Die`; a constant bonus is 0 dice of
    /// its value).
    fn property_dice(&self, p: &ItemProperty) -> Dice {
        let Some(t) = self.property_table(p).and_then(|t| self.table(&t).ok()) else {
            return Dice::default();
        };
        let row = p.cost_value as usize;
        let n = t.get_int(row, "NumDice").unwrap_or(0);
        let die = t.get_int(row, "Die").unwrap_or(0);
        if n > 0 {
            Dice { count: crate::row(n.into()), sides: crate::row(die.into()), bonus: 0 }
        } else {
            Dice { count: 0, sides: 0, bonus: die }
        }
    }

    /// The cost table a property's value is read from (itempropdef.2da's
    /// for its type; the property's own where its type has none).
    fn property_table(&self, p: &ItemProperty) -> Option<String> {
        let own = i32::from(p.cost_table);
        let of_type =
            self.table("itempropdef").ok()?.get_int(p.property as usize, "CostTableResRef");
        let row = of_type.filter(|&t| t > 0).unwrap_or(own);
        let name = self.table("iprp_costtable").ok()?.get(row as usize, "Name")?.to_lowercase();
        Some(name)
    }

    /// An item's name: its own, or its base item's.
    fn item_name(&self, item: &Struct) -> String {
        let own = item.locstring("LocalizedName").and_then(|s| self.locstring(s));
        own.filter(|n| !n.trim().is_empty()).unwrap_or_else(|| {
            let base = crate::row(item.integer("BaseItem").unwrap_or(0));
            self.base_int(base, "Name")
                .and_then(|s| self.string(StrRef(s as u32)))
                .unwrap_or_else(|| format!("Base item {base}"))
        })
    }

    /// The base attack bonus of `classes` (class, level), as the game has
    /// it: the classes' attack tables for the first 20 levels, in the
    /// classes' order; past them a point every two levels, whatever the
    /// classes (as the saves: [`base_saves`](Self::base_saves)).
    pub fn base_attack_bonus(&self, classes: &[(u32, u32)]) -> i32 {
        let Ok(t) = self.table("classes") else { return 0 };
        let mut bab = 0i32;
        let mut left = 20u32;
        for &(class, level) in classes {
            let counted = level.min(left);
            left -= counted;
            if counted == 0 {
                continue;
            }
            let table = t.get(class as usize, "AttackBonusTable").map(str::to_lowercase);
            let at = table.and_then(|n| self.table(&n).ok()?.get_int(counted as usize - 1, "BAB"));
            bab = bab.saturating_add(at.unwrap_or(0));
        }
        let level = classes.iter().fold(0u32, |all, &(_, l)| all.saturating_add(l));
        // (A point at levels 21, 23, 25...: measured, `engine_combat.rs`.)
        bab.saturating_add(i32::try_from(level.saturating_sub(19) / 2).unwrap_or(i32::MAX))
    }

    /// The items a creature wears and keeps on (a blueprint names its
    /// items, read with `item`; a placed creature carries them), and the
    /// names of those the game takes off ([`wear_problem`](Self::wear_problem)).
    fn worn(
        &self,
        creature: &Struct,
        item: &dyn Fn(ResRef) -> Option<Struct>,
    ) -> (Vec<Worn>, Vec<String>) {
        let (mut worn, mut off) = (Vec::new(), Vec::new());
        for entry in creature.list("Equip_ItemList").unwrap_or(&[]) {
            let it = if entry.get("BaseItem").is_some() {
                Some(entry.clone())
            } else {
                entry.resref("EquippedRes").and_then(item)
            };
            let Some(it) = it else { continue };
            // (A creature weapon too: without Creature Weapon Proficiency
            // the creature fights unarmed, measured.)
            if self.wear_problem(creature, &it).is_some() {
                off.push(self.item_name(&it));
                continue;
            }
            let value = ItemValue::from_gff(&it);
            worn.push(Worn { slot: entry.id, item: it, value });
        }
        (worn, off)
    }

    /// A creature's combat numbers, its items read with `item` (a
    /// blueprint's `EquippedRes`).
    pub fn combat(&self, creature: &Struct, item: &dyn Fn(ResRef) -> Option<Struct>) -> Combat {
        let sheet = CreatureSheet::from_gff(creature);
        let stats = self.creature_stats(&sheet);
        let (worn, taken_off) = self.worn(creature, item);
        let has = |f: u16| sheet.feats.contains(&f);
        let size = self.creature_size(sheet.appearance);
        let size_mod = self.size_modifier(sheet.appearance);
        let levels = |class: u32| -> i32 {
            sheet.classes.iter().filter(|(c, _)| *c == class).map(|(_, l)| *l as i32).sum()
        };
        let in_slot = |s: u32| worn.iter().find(|w| w.slot == s);

        // A plot creature's items lower nothing (measured: armor class,
        // abilities, saves, attack bonus and damage).
        let plot = creature.integer("Plot").is_some_and(|p| p != 0);
        // Abilities, with the items' bonuses (they add up, to the limit).
        let limit = 12;
        let mut ability_items = [0i32; 6];
        for w in &worn {
            for p in &w.value.properties {
                let i = p.subtype as usize;
                if i < 6 && p.property == prop::ABILITY {
                    ability_items[i] += self.property_value(p);
                } else if i < 6 && p.property == prop::DECREASE_ABILITY && !plot {
                    ability_items[i] -= self.property_value(p);
                }
            }
        }
        // (No lower than 3: an elf's Constitution of 3, 1 with its race's
        // -2, counts as 3, measured.) An immobile creature (creaturespeed
        // row 1) wearing anything has the Dexterity of 3 (measured: its
        // armor class and Reflex, whatever its Dexterity, and none without
        // items).
        let stuck = sheet.walk_rate == Some(1) && !worn.is_empty();
        let abilities: [i32; 6] = std::array::from_fn(|i| {
            let v = stats.totals[i].saturating_add(ability_items[i].clamp(-limit, limit)).max(3);
            if i == 1 && stuck { 3 } else { v }
        });
        let mods = abilities.map(modifier);

        let chest = in_slot(slot::CHEST);
        let armor_row = chest
            .filter(|w| self.is_armor(w.value.base_item))
            .map_or(0, |w| self.armor_class(w.value.torso));
        let left = in_slot(slot::LEFT_HAND);
        let shield = left.filter(|w| self.base_int(w.value.base_item, "WeaponWield") == Some(7));
        let hasted =
            worn.iter().any(|w| w.value.properties.iter().any(|p| p.property == prop::HASTE));

        let mut armor_class = self.armor_class_total(&ArmorInputs {
            sheet: &sheet,
            worn: &worn,
            dex: mods[1],
            wis: mods[4],
            armor_row,
            shield: shield.map(|w| w.value.base_item),
            size_mod,
            hasted,
            plot,
            monk_levels: levels(MONK),
            pale_master_levels: levels(PALE_MASTER),
            dragon_disciple_levels: levels(DRAGON_DISCIPLE),
        });

        let stuck_note = "Immobile and wearing items: the game counts its Dexterity as 3";
        if stuck {
            armor_class.notes.push(stuck_note.into());
        }
        let base_attack = self.base_attack_bonus(&sheet.classes);
        // (The attacks in a round count the first 20 levels' alone:
        // measured.)
        let level = sheet.classes.iter().fold(0u32, |all, &(_, l)| all.saturating_add(l));
        let epic = i32::try_from(level.saturating_sub(19) / 2).unwrap_or(i32::MAX);
        let mut hands = self.hands(&HandInputs {
            sheet: &sheet,
            worn: &worn,
            mods,
            size,
            size_mod,
            base_attack,
            attacks_base: base_attack.saturating_sub(epic),
            unarmored: armor_row == 0 && shield.is_none(),
            hasted,
            plot,
            monk_levels: levels(MONK),
        });

        // Saves: the sheet's, its ability changes, and the items' bonuses.
        let names = ["Fortitude", "Reflex", "Will"];
        let ability_of = [2usize, 1, 4];
        // (They add up, to the limit: measured.)
        let mut save_items = [0i32; 3];
        let mut ignored: [Vec<String>; 3] = Default::default();
        for w in &worn {
            for p in &w.value.properties {
                let v = self.property_value(p);
                // (Universal saves: subtype 0; each save: 1 Fortitude, 2
                // Will, 3 Reflex; 0 all.)
                let to: &[usize] = match (p.property, p.subtype) {
                    (prop::SAVES | prop::REDUCED_SAVES, 0) => &[0, 1, 2],
                    (prop::SAVES_SPECIFIC | prop::REDUCED_SAVES_SPECIFIC, 0) => &[0, 1, 2],
                    (prop::SAVES_SPECIFIC | prop::REDUCED_SAVES_SPECIFIC, 1) => &[0],
                    (prop::SAVES_SPECIFIC | prop::REDUCED_SAVES_SPECIFIC, 2) => &[2],
                    (prop::SAVES_SPECIFIC | prop::REDUCED_SAVES_SPECIFIC, 3) => &[1],
                    _ => &[],
                };
                let down = matches!(p.property, prop::REDUCED_SAVES | prop::REDUCED_SAVES_SPECIFIC);
                if down && plot {
                    continue;
                }
                // (A bonus over 12 counts nothing: measured, +12 counts and
                // +13 to +20 do not, on each kind of item.)
                if !down && v > ITEM_SAVE_MOST {
                    for &i in to {
                        let name = self.item_name(&w.item);
                        ignored[i].push(format!("{name}'s +{v} does not count (over +12)"));
                    }
                    continue;
                }
                for &i in to {
                    save_items[i] += if down { -v } else { v };
                }
            }
        }
        // A Champion of Torm with Sacred Defense: a point on each save
        // every two of its levels (measured).
        let sacred = if (0..5).any(|r| has(feat::SACRED_DEFENSE_1 + r)) {
            levels(CHAMPION_OF_TORM) / 2
        } else {
            0
        };
        let mut saves: [Total; 3] = std::array::from_fn(|i| {
            let mut t = Total::default();
            t.add("Base", stats.saves_base[i]);
            t.add("Sacred Defense", sacred);
            let from_ability = mods[ability_of[i]] - stats.modifiers[ability_of[i]];
            t.add("Abilities and feats", stats.saves_modifier[i] + from_ability);
            t.add(format!("{} bonus", names[i]), sheet.save_bonus[i]);
            t.add("Items", save_items[i].clamp(-SAVE_LIMIT, SAVE_LIMIT));
            t.notes.extend(ignored[i].iter().cloned());
            if stuck && i == 1 {
                t.notes.push(stuck_note.into());
            }
            t
        });

        let mut spell_resistance = Total::default();
        let mut sr_items = Best::default();
        for w in &worn {
            for p in w.value.properties.iter().filter(|p| p.property == prop::SPELL_RESISTANCE) {
                sr_items.raise(self.property_value(p));
            }
        }
        // The best of the items', Diamond Soul's and the epic feats'.
        let monk = levels(MONK);
        let diamond = if has(feat::DIAMOND_SOUL) {
            self.ruleset_int("DIAMOND_SOUL_SPELL_RESISTANCE_BASE", 10) + monk
        } else {
            0
        };
        let epic = highest_rank(&sheet.feats, feat::EPIC_SPELL_RESISTANCE_1, 10)
            .map_or(0, |n| self.ruleset_int(&format!("EPIC_SPELL_RESISTANCE_{n}"), 2 * n));
        // (The feats' add up; the items' and theirs do not: measured.)
        if sr_items.net() >= diamond + epic {
            spell_resistance.add("Items", sr_items.net());
        } else {
            spell_resistance.add("Diamond Soul", diamond);
            spell_resistance.add("Epic Spell Resistance", epic);
        }

        let mut hit_points = Total::default();
        hit_points.add("Base", sheet.hit_points);
        hit_points.add("Bonuses", stats.hp_bonus + stats.great_hit_points);
        let con_items = (mods[2] - stats.modifiers[2]).saturating_mul(stats.level as i32);
        hit_points.add("Constitution from items", con_items);
        let toughness = highest_rank(&sheet.feats, feat::EPIC_TOUGHNESS_1, 10)
            .map_or(0, |n| self.ruleset_int(&format!("FEAT_EPIC_TOUGHNESS_HP_BONUS_{n}"), 20 * n));
        hit_points.add("Epic Toughness", toughness);
        // Deathless Vigor's: 30, and past a Pale Master's tenth level 3 a
        // level and 5 more every fifth (measured to level 30; a fighter's
        // levels add none).
        let past = (levels(PALE_MASTER) - 10).max(0);
        let vigor = 30 + 3 * past + 5 * (past / 5);
        hit_points.add("Deathless Vigor", if has(feat::DEATHLESS_VIGOR) { vigor } else { 0 });
        if hit_points.value < 1 {
            hit_points.value = 1;
        }

        // Where a plot creature's items would have lowered a number, it
        // says so.
        let lowers = |props: &[u16]| {
            plot && worn
                .iter()
                .any(|w| w.value.properties.iter().any(|p| props.contains(&p.property)))
        };
        let plot_note = || "Plot: its items' penalties count nothing".to_string();
        if lowers(&[prop::DECREASE_AC, prop::DECREASE_ABILITY]) {
            armor_class.notes.push(plot_note());
        }
        if lowers(&[prop::REDUCED_SAVES, prop::REDUCED_SAVES_SPECIFIC, prop::DECREASE_ABILITY]) {
            saves.iter_mut().for_each(|t| t.notes.push(plot_note()));
        }
        let attack = [prop::ATTACK_PENALTY, prop::TO_HIT_PENALTY, prop::DAMAGE_PENALTY];
        if lowers(&attack) || lowers(&[prop::DECREASE_ABILITY]) {
            hands.iter_mut().for_each(|h| h.attack.notes.push(plot_note()));
        }

        Combat {
            abilities,
            armor_class,
            base_attack,
            hands,
            saves,
            spell_resistance,
            hit_points,
            taken_off,
        }
    }

    fn armor_class_total(&self, a: &ArmorInputs<'_>) -> Total {
        let mut t = Total::default();
        t.add("Base", 10);
        // Dexterity, held to the armor's most (armor.2da `DEXBONUS`; row 0,
        // clothing, holds none).
        let cap = (a.armor_row > 0)
            .then(|| self.table("armor").ok()?.get_int(a.armor_row as usize, "DEXBONUS"))
            .flatten();
        let dex = cap.map_or(a.dex, |c| a.dex.min(c));
        t.add(if dex < a.dex { "Dexterity (held by the armor)" } else { "Dexterity" }, dex);
        t.add("Armor", a.armor_row as i32);
        t.add("Shield", a.shield.and_then(|s| self.base_int(s, "BaseAC")).unwrap_or(0));
        t.add("Natural", a.sheet.natural_ac);
        // The natural armor of a Pale Master's and a Red Dragon Disciple's
        // levels (theirs, not their feats': measured).
        let pm = a.pale_master_levels;
        t.add("Pale Master", if pm > 0 { 2 + 2 * (pm / 4) } else { 0 });
        let rdd = a.dragon_disciple_levels;
        let rdd_ac = match rdd {
            0 => 0,
            1..5 => 1,
            5..8 => 2,
            8..10 => 3,
            _ => 4 + (rdd - 10) / 5,
        };
        t.add("Dragon Disciple", rdd_ac);
        t.add("Size", a.size_mod);
        if a.size_mod != 0 {
            // (Measured: GetAC's number is without it.)
            t.notes.push("Scripts' GetAC leaves the size out".into());
        }

        // The items' armor class, of their base items' kind (`AC_Enchant`):
        // the best of each kind, but dodge bonuses add up.
        let mut kinds = [Best::default(); 5];
        let mut dodge = 0i32;
        for w in a.worn {
            let kind =
                self.base_int(w.value.base_item, "AC_Enchant").unwrap_or(AC_DEFLECTION as i32);
            for p in &w.value.properties {
                let v = self.property_value(p);
                match p.property {
                    prop::ARMOR if kind as usize == AC_DODGE => dodge += v,
                    prop::ARMOR => {
                        if let Some(k) = kinds.get_mut(kind.max(0) as usize) {
                            k.raise(v);
                        }
                    }
                    prop::DECREASE_AC if !a.plot => {
                        if let Some(k) = kinds.get_mut(p.subtype as usize) {
                            k.lower(v);
                        }
                    }
                    _ => {}
                }
            }
        }
        // Feats.
        let has = |f: u16| a.sheet.feats.contains(&f);
        // (The Dodge feat's bonus is against one opponent: the game's
        // armor class leaves it out, measured.)
        if has(feat::DODGE) {
            let v = self.ruleset_int("DODGE_AC_BONUS", 1);
            t.notes.push(format!("Dodge feat {} against one opponent, not counted", signed(v)));
        }
        let skin = if has(feat::EPIC_ARMOR_SKIN) {
            self.ruleset_int("EPIC_ARMOR_SKIN_NATURAL_AC_BONUS", 2)
        } else {
            0
        };
        // Tumble: a point every five ranks (its ranks alone: measured).
        let per = self.ruleset_int("TUMBLE_NUM_RANKS_PER_AC_BONUS", 5).max(1);
        let tumble = skill_rank(a.sheet, TUMBLE) / per;
        let haste =
            if a.hasted { self.ruleset_int("HASTE_DODGE_AC_INCREASE_AMOUNT", 4) } else { 0 };
        // (Dodge bonuses add up, to the most.)
        let dodge_cap = self.ruleset_int("MAX_AC_DODGE_MOD", 20);
        let over = (dodge + tumble + haste - dodge_cap).max(0);

        t.add("Armor enhancement", kinds[AC_ARMOR].net());
        t.add("Shield enhancement", kinds[AC_SHIELD].net());
        t.add("Natural (items)", kinds[AC_NATURAL].net());
        t.add("Epic Armor Skin", skin);
        t.add("Deflection", kinds[AC_DEFLECTION].net());
        t.add("Dodge", dodge);
        t.add("Tumble", tumble);
        t.add("Haste", haste);
        t.add("Dodge (held to the most)", -over);
        t.add("Dodge (decreased)", -kinds[AC_DODGE].down);

        // A monk out of armor and without a shield: Wisdom (with the Monk
        // AC Bonus feat) and a point every five monk levels (without it
        // too: measured).
        if a.monk_levels > 0 && a.armor_row == 0 && a.shield.is_none() {
            if has(feat::MONK_AC_BONUS) {
                t.add("Monk (Wisdom)", a.wis.max(0));
            }
            t.add("Monk (levels)", a.monk_levels / 5);
        }
        t
    }

    fn hands(&self, h: &HandInputs<'_>) -> Vec<Hand> {
        let in_slot = |s: u32| h.worn.iter().find(|w| w.slot == s);
        let right = in_slot(slot::RIGHT_HAND);
        let left = in_slot(slot::LEFT_HAND).filter(|w| self.is_weapon(w.value.base_item));
        let mut hands = Vec::new();
        match right {
            Some(r)
                if self.base_int(r.value.base_item, "RangedWeapon").is_some()
                    && self.base_int(r.value.base_item, "WeaponWield") != Some(11) =>
            {
                hands.push(self.hand(h, HandKind::Ranged, Some(r), false));
            }
            Some(r) => {
                let double = self.base_int(r.value.base_item, "WeaponWield") == Some(8);
                let dual = left.is_some() || double;
                hands.push(self.hand(h, HandKind::MainHand, Some(r), dual));
                if let Some(l) = left {
                    hands.push(self.hand(h, HandKind::OffHand, Some(l), true));
                } else if double {
                    hands.push(self.hand(h, HandKind::OffHand, Some(r), true));
                }
            }
            None => {
                let claws: Vec<&Worn> = slot::CREATURE_WEAPONS
                    .iter()
                    .filter_map(|&s| in_slot(s))
                    .filter(|w| self.is_weapon(w.value.base_item))
                    .collect();
                if claws.is_empty() {
                    hands.push(self.hand(h, HandKind::Unarmed, None, false));
                } else {
                    for c in claws {
                        hands.push(self.hand(h, HandKind::CreatureWeapon, Some(c), false));
                    }
                }
            }
        }
        hands
    }

    fn is_weapon(&self, base_item: u32) -> bool {
        self.base_int(base_item, "WeaponType").is_some_and(|t| t > 0)
    }

    /// One hand's attacks and damage.
    fn hand(&self, h: &HandInputs<'_>, kind: HandKind, w: Option<&Worn>, dual: bool) -> Hand {
        let has = |f: u16| h.sheet.feats.contains(&f);
        let base = w.map(|w| w.value.base_item);
        let int = |c: &str| base.and_then(|b| self.base_int(b, c));
        let wield = int("WeaponWield");
        let weapon_size = int("WeaponSize").unwrap_or(1);
        let ranged = kind == HandKind::Ranged;
        let thrown = wield == Some(11);
        // Unarmed is the gloves' (baseitems.2da row 36) for its feats.
        let feat_row = base.unwrap_or(GLOVES);
        let feat_of = |c: &str| self.base_int(feat_row, c).and_then(|f| u16::try_from(f).ok());
        let has_of = |c: &str| feat_of(c).is_some_and(has);

        let mut attack = Total::default();
        attack.add("Base attack bonus", h.base_attack);
        // The ability: Dexterity at range (Wisdom with Zen Archery if more),
        // Strength in melee (Dexterity with Weapon Finesse and a weapon light
        // enough for the creature's size, if more).
        let (str_mod, dex_mod, wis_mod) = (h.mods[0], h.mods[1], h.mods[4]);
        if ranged || thrown {
            if has(feat::ZEN_ARCHERY) && wis_mod > dex_mod && ranged {
                attack.add("Wisdom (Zen Archery)", wis_mod);
            } else {
                attack.add("Dexterity", dex_mod);
            }
        } else {
            let min_size = self.base_int(feat_row, "WeaponFinesseMinimumCreatureSize").unwrap_or(0);
            let finesse = has(feat::WEAPON_FINESSE) && min_size > 0 && h.size >= min_size;
            if finesse && dex_mod > str_mod {
                attack.add("Dexterity (Weapon Finesse)", dex_mod);
            } else {
                attack.add("Strength", str_mod);
            }
        }
        attack.add("Size", h.size_mod);
        if has_of("WeaponFocusFeat") {
            attack.add("Weapon Focus", self.ruleset_int("WEAPON_FOCUS_BONUS", 1));
        }
        if has_of("EpicWeaponFocusFeat") {
            attack.add("Epic Weapon Focus", self.ruleset_int("EPIC_WEAPON_FOCUS_BONUS", 2));
        }
        if has(feat::EPIC_PROWESS) {
            attack.add("Epic Prowess", self.ruleset_int("EPIC_PROWESS_ATTACK_BONUS", 1));
        }
        if thrown && has(feat::GOOD_AIM) {
            attack.add("Good Aim", self.ruleset_int("GOOD_AIM_MODIFIER", 1));
        }
        // The weapon's own: the best of its enhancement and attack bonus,
        // less its penalties.
        let mut magic = Best::default();
        let mut enhancement = 0;
        for p in w.map_or(&[][..], |w| &w.value.properties[..]) {
            let v = self.property_value(p);
            match p.property {
                prop::ENHANCEMENT => {
                    magic.raise(v);
                    enhancement = enhancement.max(v);
                }
                prop::ATTACK_BONUS => magic.raise(v),
                prop::ATTACK_PENALTY | prop::TO_HIT_PENALTY if !h.plot => magic.lower(v),
                _ => {}
            }
        }
        let limit = 20;
        attack.add("Weapon (enhancement, attack bonus)", magic.net().min(limit));
        // Two weapons.
        if dual {
            let off = kind == HandKind::OffHand;
            let mut penalty = if off {
                self.ruleset_int("OFFHAND_NORMAL_OFFHAND_ATTACK_PENALTY", -10)
            } else {
                self.ruleset_int("ONHAND_NORMAL_OFFHAND_ATTACK_PENALTY", -6)
            };
            if self.light_off_hand(h) {
                penalty += self.ruleset_int("LIGHT_OFFHAND_WEAPON_BONUS", 2);
            }
            if has(feat::TWO_WEAPON_FIGHTING) {
                penalty += self.ruleset_int("TWO_WEAPON_FIGHTING_BONUS", 2);
            }
            if off && has(feat::AMBIDEXTERITY) {
                penalty += self.ruleset_int("AMBIDEXTERITY_BONUS", 4);
            }
            attack.add("Two weapons", penalty);
        }

        // Attacks in a round.
        // (A monk's: unarmed or with a monk's weapon, out of armor.)
        let monk_weapon = base.is_none_or(|b| self.base_int(b, "IsMonkWeapon") == Some(1));
        let monk = !ranged && monk_weapon && h.monk_levels > 0 && h.unarmored;
        let step = if monk {
            self.ruleset_int("MULTIPLE_ATTACKS_BAB_PENALTY_MULTIPLIER_MONK", 3)
        } else {
            self.ruleset_int("MULTIPLE_ATTACKS_BAB_PENALTY_MULTIPLIER", 5)
        }
        .max(1);
        let most = if monk { 6 } else { 4 };
        // (A crossbow's too, without Rapid Reload, and a creature
        // weapon's, each attack with one of them: measured.)
        let count = match kind {
            HandKind::OffHand => 1 + i32::from(has(feat::IMPROVED_TWO_WEAPON_FIGHTING)),
            _ => (1 + (h.attacks_base - 1).max(0) / step).min(most),
        };
        let mut attacks: Vec<i32> = (0..count.max(1)).map(|i| attack.value - i * step).collect();
        // Haste: more at the first attack's bonus, in the hand that
        // leads.
        let mut extra = 0;
        if h.hasted && kind != HandKind::OffHand {
            let more = self.ruleset_int("HASTED_BONUS_ATTACKS", 1).max(0);
            extra += more as usize;
            attack.notes.push(format!("Haste: {more} more attack at the first one's bonus"));
        }
        for _ in 0..extra {
            attacks.insert(0, attack.value);
        }

        // Damage.
        let mut damage = Damage { threat: 20, multiplier: 2, ..Damage::default() };
        damage.base = match w {
            Some(w) if kind == HandKind::CreatureWeapon => w
                .value
                .properties
                .iter()
                .filter(|p| p.property == prop::MONSTER_DAMAGE)
                .map(|p| self.property_dice(p))
                .max_by(|a, b| a.average().total_cmp(&b.average()))
                .unwrap_or_default(),
            Some(_) => Dice {
                count: crate::row(int("NumDice").unwrap_or(0).into()),
                sides: crate::row(int("DieToRoll").unwrap_or(0).into()),
                bonus: 0,
            },
            None => self.unarmed_dice(h),
        };
        // Strength: in melee and thrown, half in the off hand, half again
        // more two-handed; at range only to a Mighty weapon's most.
        let mighty = w.map_or(0, |w| {
            w.value
                .properties
                .iter()
                .filter(|p| p.property == prop::MIGHTY)
                .map(|p| self.property_value(p))
                .max()
                .unwrap_or(0)
        });
        let strength = if ranged {
            str_mod.min(mighty).max(str_mod.min(0))
        } else if kind == HandKind::OffHand {
            let f = self.ruleset("OFFHAND_WEAPON_STRENGTH_MODIFIER", 0.5);
            if str_mod > 0 { (str_mod as f32 * f) as i32 } else { str_mod }
        } else if w.is_some() && weapon_size > h.size && !thrown {
            let f = self.ruleset("TWO_HANDED_WEAPON_STRENGTH_MODIFIER", 1.5);
            if str_mod > 0 { (str_mod as f32 * f) as i32 } else { str_mod }
        } else {
            str_mod
        };
        damage.bonus.add("Strength", strength);
        damage.bonus.add("Enhancement", enhancement);
        if has_of("WeaponSpecializationFeat") {
            damage
                .bonus
                .add("Weapon Specialization", self.ruleset_int("WEAPON_SPECIALIZATION_BONUS", 2));
        }
        if has_of("EpicWeaponSpecializationFeat") {
            damage.bonus.add(
                "Epic Weapon Specialization",
                self.ruleset_int("EPIC_WEAPON_SPECIALIZATION_BONUS", 4),
            );
        }
        // The weapon's (and its ammunition's) damage properties.
        let ammo = if ranged { self.ammunition(h, base) } else { None };
        let props = w.into_iter().chain(ammo).flat_map(|w| w.value.properties.iter());
        let mut penalty = 0;
        let mut keen = false;
        for p in props {
            match p.property {
                prop::DAMAGE => {
                    let d = self.property_dice(p);
                    damage.extra.push((self.damage_type_name(p.subtype), d));
                }
                prop::DAMAGE_PENALTY if !h.plot => penalty = penalty.max(self.property_value(p)),
                prop::KEEN => keen = true,
                _ => {}
            }
        }
        damage.bonus.add("Penalty", -penalty);
        damage.base.bonus = damage.bonus.value;
        // Critical hits: Keen and Improved Critical each add the weapon's
        // threat range again.
        let range = int("CritThreat").unwrap_or(1).max(1);
        let times = 1 + i32::from(keen) + i32::from(has_of("WeaponImprovedCriticalFeat"));
        damage.threat = (21 - range * times).clamp(2, 20) as u32;
        damage.multiplier = crate::row(int("CritHitMult").unwrap_or(2).into()).max(1);

        let weapon = w.map_or_else(|| "Unarmed".to_string(), |w| self.item_name(&w.item));
        Hand { kind, weapon, attack, attacks, extra, damage }
    }

    /// Whether the off hand's weapon is a light one: smaller than the
    /// creature, or a double weapon's other end (always light: measured).
    fn light_off_hand(&self, h: &HandInputs<'_>) -> bool {
        let wield = |w: &Worn| self.base_int(w.value.base_item, "WeaponWield");
        let left = h.worn.iter().find(|w| w.slot == slot::LEFT_HAND);
        match left.filter(|w| self.is_weapon(w.value.base_item)) {
            Some(w) => self.base_int(w.value.base_item, "WeaponSize").is_some_and(|s| s < h.size),
            None => h.worn.iter().any(|w| w.slot == slot::RIGHT_HAND && wield(w) == Some(8)),
        }
    }

    /// The ammunition a ranged weapon shoots, worn in its slot.
    fn ammunition<'w>(&self, h: &'w HandInputs<'_>, weapon: Option<u32>) -> Option<&'w Worn> {
        let kind = self.base_int(weapon?, "AmmunitionType")?;
        let s = match kind {
            1 => slot::ARROWS,
            2 => slot::BOLTS,
            3 => slot::BULLETS,
            _ => return None,
        };
        h.worn.iter().find(|w| w.slot == s)
    }

    /// An unarmed strike's dice: a monk's by its levels (ruleset.2da's
    /// tiers), else 1d3 (a small creature's 1d2).
    fn unarmed_dice(&self, h: &HandInputs<'_>) -> Dice {
        let small = h.size <= 2;
        let s = if small { "_SDAMAGE" } else { "_DAMAGE" };
        if h.monk_levels > 0 {
            let tiers = ["ONE", "TWO", "THREE", "FOUR"];
            let tier = tiers
                .iter()
                .take_while(|t| {
                    let at = self.ruleset_int(&format!("MONK_DAMAGE_TIER_{t}_THRESHHOLD"), 99);
                    h.monk_levels >= at
                })
                .count();
            let name = ["ZERO", "ONE", "TWO", "THREE", "FOUR"][tier];
            let die = self.ruleset_int(&format!("MONK_DAMAGE_TIER_{name}{s}_DIE"), 6);
            let dice = if small {
                self.ruleset_int(&format!("MONK_DAMAGE_TIER_{name}_SDAMAGE_DICE"), 1)
            } else {
                self.ruleset_int("MONK_DAMAGE_TIER_DICE", 1)
            };
            return Dice { count: dice.max(1) as u32, sides: die.max(1) as u32, bonus: 0 };
        }
        let die = self.ruleset_int(&format!("UNARMED{s}_DIE"), if small { 2 } else { 3 });
        let dice = self.ruleset_int("UNARMED_DAMAGE_DICE", 1);
        Dice { count: dice.max(1) as u32, sides: die.max(1) as u32, bonus: 0 }
    }

    /// A damage type's name (iprp_damagetype.2da).
    fn damage_type_name(&self, subtype: u16) -> String {
        let t = self.table("iprp_damagetype").ok();
        t.and_then(|t| t.get_int(subtype as usize, "Name"))
            .and_then(|s| self.string(StrRef(s as u32)))
            .unwrap_or_else(|| format!("Damage type {subtype}"))
    }
}

/// The most an item's (or effect's) saves bonus adds (nwscript
/// `GetSavingThrowBonusLimit`'s default).
const SAVE_LIMIT: i32 = 20;
/// The most one item property's saves bonus may be and count.
const ITEM_SAVE_MOST: i32 = 12;

/// The highest of ten ranked feats (`first`, `first + 1`...) a creature
/// has: its rank, 1 to `ranks`.
fn highest_rank(feats: &[u16], first: u16, ranks: u16) -> Option<i32> {
    (0..ranks).rev().find(|r| feats.contains(&(first + r))).map(|r| i32::from(r) + 1)
}

/// classes.2da's monk, Champion of Torm, Pale Master and Red Dragon
/// Disciple (nwscript `CLASS_TYPE_*`).
const MONK: u32 = 5;
const CHAMPION_OF_TORM: u32 = 32;
const PALE_MASTER: u32 = 34;
const DRAGON_DISCIPLE: u32 = 37;
/// skills.2da's Tumble.
const TUMBLE: usize = 21;
/// baseitems.2da's gloves: an unarmed strike's feats.
const GLOVES: u32 = 36;

/// A skill's ranks (`SkillList`, by skills.2da row).
fn skill_rank(sheet: &CreatureSheet, skill: usize) -> i32 {
    sheet.skills.get(skill).copied().unwrap_or(0)
}

struct ArmorInputs<'a> {
    sheet: &'a CreatureSheet,
    worn: &'a [Worn],
    dex: i32,
    wis: i32,
    /// armor.2da row of the armor worn (0: none or clothing).
    armor_row: u32,
    /// The shield's base item.
    shield: Option<u32>,
    size_mod: i32,
    hasted: bool,
    plot: bool,
    monk_levels: i32,
    pale_master_levels: i32,
    dragon_disciple_levels: i32,
}

struct HandInputs<'a> {
    sheet: &'a CreatureSheet,
    worn: &'a [Worn],
    mods: [i32; 6],
    size: i32,
    size_mod: i32,
    base_attack: i32,
    /// The base attack bonus the attacks in a round are counted by.
    attacks_base: i32,
    unarmored: bool,
    hasted: bool,
    plot: bool,
    monk_levels: i32,
}

#[cfg(test)]
mod tests {
    use mg_gff::Value;

    use super::*;

    /// A fighter's and a monk's tables, a medium and a small appearance,
    /// armor of class 0, 4 and 8, a longsword, a shortsword, a greatsword,
    /// a large shield, boots, rings, gloves (row 7), a double axe (8) and
    /// a claw (9, which needs Creature Weapon Proficiency), and the cost
    /// tables their properties name.
    const TABLES: [(&str, &str); 13] = [
        (
            "classes",
            "Label AttackBonusTable SavingThrowTable\n0 Fighter CLS_ATK_1 cls_savthr_a\n\
             1 Monk CLS_ATK_2 cls_savthr_a\n",
        ),
        ("cls_atk_1", CLS_ATK_1),
        ("cls_atk_2", CLS_ATK_2),
        ("cls_savthr_a", "FortSave RefSave WillSave\n0 2 0 0\n"),
        ("racialtypes", "Label StrAdjust\n0 Human 0\n"),
        ("appearance", "LABEL SIZECATEGORY\n0 Human 3\n1 Halfling 2\n"),
        ("creaturesize", "LABEL ACATTACKMOD\n0 INVALID ****\n1 TINY 2\n2 SMALL 1\n3 MEDIUM 0\n"),
        ("parts_chest", "ACBONUS\n0 0.00\n1 4.00\n2 8.00\n"),
        (
            "armor",
            "ACBONUS DEXBONUS\n0 0 100\n1 1 8\n2 2 6\n3 3 4\n4 4 4\n5 5 2\n6 6 1\n7 7 1\n8 8 1\n",
        ),
        (
            "baseitems",
            "label Name WeaponWield WeaponType WeaponSize RangedWeapon NumDice DieToRoll CritThreat \
             CritHitMult AC_Enchant BaseAC ModelType WeaponFocusFeat WeaponSpecializationFeat \
             WeaponImprovedCriticalFeat WeaponFinesseMinimumCreatureSize IsMonkWeapon AmmunitionType \
             ReqFeat0\n\
             0 shortsword **** **** 1 2 **** 1 6 2 2 4 0 2 90 **** **** 2 **** **** ****\n\
             1 longsword **** **** 3 3 **** 1 8 2 2 4 0 2 91 92 93 **** **** **** ****\n\
             2 greatsword **** **** 3 4 **** 2 6 2 2 4 0 2 **** **** **** **** **** **** ****\n\
             3 largeshield **** 7 0 **** **** **** **** **** **** 3 2 0 **** **** **** **** **** **** ****\n\
             4 armor **** **** 0 **** **** **** **** **** **** 2 0 3 **** **** **** **** **** **** ****\n\
             5 boots **** **** 0 **** **** **** **** **** **** 0 0 0 **** **** **** **** **** **** ****\n\
             6 ring **** **** 0 **** **** **** **** **** **** 4 0 0 **** **** **** **** **** **** ****\n\
             36 gloves **** **** 2 **** **** **** **** **** **** 4 0 0 **** **** **** 1 **** **** ****\n\
             8 doubleaxe **** 8 2 4 **** 1 8 1 3 4 0 3 **** **** **** **** **** **** ****\n\
             9 claw **** **** 2 1 **** 1 6 1 2 4 0 0 **** **** **** **** **** **** 289\n",
        ),
        (
            "itempropdef",
            "Label CostTableResRef\n0 Ability 1\n1 Armor 2\n2 x ****\n3 x ****\n4 x ****\n5 x ****\n\
             6 Enhancement 2\n",
        ),
        ("iprp_costtable", "Name\n0 IPRP_BASE1\n1 IPRP_BONUSCOST\n2 IPRP_MELEECOST\n"),
        ("iprp_meleecost", "Value\n0 0\n1 1\n2 2\n3 3\n4 4\n5 5\n"),
    ];

    const CLS_ATK_1: &str = "BAB\n0 1\n1 2\n2 3\n3 4\n4 5\n5 6\n6 7\n7 8\n8 9\n9 10\n10 11\n\
                             11 12\n12 13\n13 14\n14 15\n15 16\n16 17\n17 18\n18 19\n19 20\n";
    const CLS_ATK_2: &str = "BAB\n0 0\n1 1\n2 2\n3 3\n4 3\n5 4\n6 5\n7 6\n8 6\n9 7\n10 8\n\
                             11 9\n12 9\n13 10\n14 11\n15 12\n16 12\n17 13\n18 14\n19 15\n";

    fn game() -> GameData {
        crate::test_game(&TABLES)
    }

    fn property(name: u16, subtype: u16, value: u16) -> Struct {
        let mut p = Struct::new(0);
        p.set("PropertyName", Value::Word(name));
        p.set("Subtype", Value::Word(subtype));
        p.set("CostTable", Value::Byte(0));
        p.set("CostValue", Value::Word(value));
        p
    }

    /// An item worn in `slot` (a placed creature's: the whole item).
    fn worn(slot: u32, base: i32, torso: u8, props: Vec<Struct>) -> Struct {
        let mut s = Struct::new(slot);
        s.set("BaseItem", Value::Int(base));
        s.set("ArmorPart_Torso", Value::Byte(torso));
        s.set("PropertiesList", Value::List(props));
        s
    }

    /// A human fighter (Str 16, Dex 18, Wis 14) of `classes`, these feats
    /// and items.
    fn creature(classes: &[(i32, i16)], feats: &[u16], items: Vec<Struct>) -> Struct {
        let mut c = Struct::new(0);
        for (a, v) in ABILITY_LABELS.iter().zip([16u8, 18, 14, 10, 14, 10]) {
            c.set(a, Value::Byte(v));
        }
        let classes = classes
            .iter()
            .map(|&(class, level)| {
                let mut e = Struct::new(2);
                e.set("Class", Value::Int(class));
                e.set("ClassLevel", Value::Short(level));
                e
            })
            .collect();
        c.set("ClassList", Value::List(classes));
        let feats = feats
            .iter()
            .map(|&f| {
                let mut s = Struct::new(1);
                s.set("Feat", Value::Word(f));
                s
            })
            .collect();
        c.set("FeatList", Value::List(feats));
        c.set("Equip_ItemList", Value::List(items));
        c
    }

    const ABILITY_LABELS: [&str; 6] = ["Str", "Dex", "Con", "Int", "Wis", "Cha"];

    fn none(_: ResRef) -> Option<Struct> {
        None
    }

    /// The tables with the properties' values: every itempropdef.2da row
    /// to Saves (41) of the melee cost table (to +13) but Haste's (35),
    /// which has none, and the abilities' bonus table.
    fn valued_game() -> GameData {
        let props: String = (0..42)
            .map(|r| match r {
                0 => "0 Ability 1\n".to_string(),
                1 | 6 | 10 | 27 | 28 | 41 => format!("{r} x 2\n"),
                _ => format!("{r} x ****\n"),
            })
            .collect();
        let props = format!("Label CostTableResRef\n{props}");
        let melee: String = (0..14).map(|r| format!("{r} {r}\n")).collect();
        let melee = format!("Value\n{melee}");
        let mut tables: Vec<(&str, &str)> = TABLES
            .iter()
            .filter(|(n, _)| !matches!(*n, "itempropdef" | "iprp_meleecost"))
            .copied()
            .collect();
        tables.extend([("itempropdef", props.as_str()), ("iprp_meleecost", melee.as_str())]);
        crate::test_game(&tables)
    }

    /// Armor holds Dexterity to its armor.2da row's most; items' armor
    /// class is the best of each kind (two rings: the higher), dodge
    /// bonuses add up; the Dodge feat's is against one opponent, not counted.
    #[test]
    fn armor_class_adds_up_by_kind() {
        let g = game();
        let items = vec![
            worn(slot::CHEST, 4, 2, vec![property(prop::ARMOR, 0, 2)]),
            worn(0x80, 6, 0, vec![property(prop::ARMOR, 0, 1)]),
            worn(0x100, 6, 0, vec![property(prop::ARMOR, 0, 3)]),
            worn(0x4, 5, 0, vec![property(prop::ARMOR, 0, 2)]),
            worn(slot::LEFT_HAND, 3, 0, vec![]),
        ];
        // (Heavy Armor Proficiency, feat 2: else the game takes the armor off.)
        let c = g.combat(&creature(&[(0, 10)], &[feat::DODGE, 2], items), &none);
        let parts: Vec<(&str, i32)> =
            c.armor_class.parts.iter().map(|(l, v)| (l.as_str(), *v)).collect();
        assert_eq!(
            parts,
            [
                ("Base", 10),
                ("Dexterity (held by the armor)", 1),
                ("Armor", 8),
                ("Shield", 2),
                ("Armor enhancement", 2),
                ("Deflection", 3),
                ("Dodge", 2),
            ]
        );
        assert_eq!(c.armor_class.value, 28);
        assert_eq!(c.armor_class.notes, ["Dodge feat +1 against one opponent, not counted"]);
    }

    /// A fighter 10 with a longsword: two attacks a round, five apart;
    /// Weapon Focus and Specialization from the base item's columns; the
    /// weapon's dice, Strength and its threat range doubled by Improved
    /// Critical.
    #[test]
    fn a_longsword_s_attacks_and_damage() {
        let g = game();
        let sword = worn(slot::RIGHT_HAND, 1, 0, vec![property(prop::ENHANCEMENT, 0, 1)]);
        let c = g.combat(&creature(&[(0, 10)], &[91, 92, 93], vec![sword]), &none);
        assert_eq!(c.base_attack, 10);
        let h = &c.hands[0];
        assert_eq!(h.kind, HandKind::MainHand);
        // (10, Strength 3, Weapon Focus 1, enhancement 1.)
        assert_eq!(h.attacks, [15, 10]);
        // (Strength 3, enhancement 1, Weapon Specialization 2.)
        assert_eq!(h.damage.text(), "1d8+6 (avg 10.5)");
        assert_eq!(h.damage.critical_text(), "17-20/x2");
    }

    /// Two weapons: -6 and -10, 2 less each with a light off-hand weapon
    /// and with Two-Weapon Fighting, 4 less in the off hand with
    /// Ambidexterity; the off hand's Strength halved.
    #[test]
    fn two_weapons_penalties_and_off_hand_strength() {
        let g = game();
        let items = vec![worn(slot::RIGHT_HAND, 1, 0, vec![]), worn(slot::LEFT_HAND, 0, 0, vec![])];
        let plain = g.combat(&creature(&[(0, 10)], &[], items.clone()), &none);
        assert_eq!(plain.hands[0].attack.value, 10 + 3 - 4);
        assert_eq!(plain.hands[1].attack.value, 10 + 3 - 8);
        let feats = [feat::TWO_WEAPON_FIGHTING, feat::AMBIDEXTERITY];
        let trained = g.combat(&creature(&[(0, 10)], &feats, items), &none);
        assert_eq!(trained.hands[0].attack.value, 10 + 3 - 2);
        assert_eq!(trained.hands[1].attack.value, 10 + 3 - 2);
        assert_eq!(trained.hands[1].damage.base.bonus, 1);
        assert_eq!(trained.hands[1].attacks.len(), 1);
    }

    /// A two-handed weapon (bigger than its wielder) takes half again its
    /// Strength; Weapon Finesse takes Dexterity for a weapon light enough.
    #[test]
    fn two_handed_strength_and_finesse() {
        let g = game();
        let great =
            g.combat(&creature(&[(0, 1)], &[], vec![worn(slot::RIGHT_HAND, 2, 0, vec![])]), &none);
        assert_eq!(great.hands[0].damage.text(), "2d6+4 (avg 11.0)");
        let short = worn(slot::RIGHT_HAND, 0, 0, vec![]);
        let finesse = g.combat(&creature(&[(0, 1)], &[feat::WEAPON_FINESSE], vec![short]), &none);
        assert_eq!(finesse.hands[0].attack.parts[1], ("Dexterity (Weapon Finesse)".into(), 4));
    }

    /// What the engine was measured to do: Haste's dodge bonus and attack,
    /// an item's saves bonus over +12 counting nothing, and the attacks in a
    /// round counted by the first 20 levels' base attack bonus alone.
    #[test]
    fn measured_haste_saves_and_epic_attacks() {
        let g = valued_game();

        let sword = || worn(slot::RIGHT_HAND, 1, 0, vec![]);
        let fort = |v| property(prop::SAVES_SPECIFIC, 1, v);
        let items = vec![
            sword(),
            worn(0x4, 5, 0, vec![property(prop::HASTE, 0, 0)]),
            worn(0x80, 6, 0, vec![fort(12)]),
            worn(0x100, 6, 0, vec![fort(13)]),
        ];
        let c = g.combat(&creature(&[(0, 10)], &[], items), &none);
        assert_eq!(c.armor_class.part("Haste"), 4);
        assert_eq!(c.hands[0].attacks, [13, 13, 8]);
        assert_eq!(c.saves[0].part("Items"), 12);
        assert!(c.saves[0].notes[0].contains("+13 does not count"), "{:?}", c.saves[0].notes);

        // A 25th-level creature of the slower table: 15 + 3, three attacks
        // (the 20 levels' 15), not four.
        let c = g.combat(&creature(&[(1, 25)], &[], vec![sword()]), &none);
        assert_eq!(c.base_attack, 18);
        assert_eq!(c.hands[0].attacks.len(), 3);
    }

    /// A plot creature's items lower nothing, and its numbers say so
    /// (measured: armor class, abilities, saves, attack bonus).
    #[test]
    fn a_plot_creature_s_items_lower_nothing() {
        let g = valued_game();
        let sword = |props| worn(slot::RIGHT_HAND, 1, 0, props);
        let clean = g.combat(&creature(&[(0, 10)], &[], vec![sword(vec![])]), &none);
        let items = vec![
            sword(vec![property(prop::ATTACK_PENALTY, 0, 2)]),
            worn(0x80, 6, 0, vec![property(prop::DECREASE_AC, AC_DEFLECTION as u16, 2)]),
            worn(0x100, 6, 0, vec![property(prop::DECREASE_ABILITY, 1, 4)]),
        ];
        let mut c = creature(&[(0, 10)], &[], items);
        let lowered = g.combat(&c, &none);
        assert!(lowered.armor_class.value < clean.armor_class.value);
        assert!(lowered.hands[0].attack.value < clean.hands[0].attack.value);
        assert!(lowered.armor_class.notes.is_empty());
        c.set("Plot", Value::Byte(1));
        let plot = g.combat(&c, &none);
        assert_eq!(plot.abilities, clean.abilities);
        assert_eq!(plot.armor_class.value, clean.armor_class.value);
        assert_eq!(plot.hands[0].attack.value, clean.hands[0].attack.value);
        let note = "Plot: its items' penalties count nothing";
        assert_eq!(plot.armor_class.notes, [note]);
        assert_eq!(plot.hands[0].attack.notes, [note]);
        assert_eq!(plot.saves[1].notes, [note]);
    }

    /// Abilities count no lower than 3, and an immobile creature (walk
    /// rate 1) wearing anything has the Dexterity of 3 (measured).
    #[test]
    fn ability_floor_and_an_immobile_creature_s_dexterity() {
        let g = game();
        let mut c = creature(&[(0, 1)], &[], vec![]);
        c.set("Con", Value::Byte(1));
        c.set("WalkRate", Value::Int(1));
        let bare = g.combat(&c, &none);
        assert_eq!(bare.abilities[2], 3);
        assert_eq!(bare.abilities[1], 18);
        assert!(bare.armor_class.notes.is_empty());
        c.set("Equip_ItemList", Value::List(vec![worn(0x80, 6, 0, vec![])]));
        let stuck = g.combat(&c, &none);
        assert_eq!(stuck.abilities[1], 3);
        assert_eq!(stuck.armor_class.part("Dexterity"), -4);
        assert!(stuck.armor_class.notes[0].starts_with("Immobile"));
        assert!(stuck.saves[1].notes[0].starts_with("Immobile"));
    }

    /// Deathless Vigor: 30, and past a Pale Master's tenth level 3 a level
    /// and 5 more every fifth (measured).
    #[test]
    fn deathless_vigor_grows_past_a_pale_master_s_tenth_level() {
        let g = game();
        let vigor = |levels| {
            let c = creature(&[(PALE_MASTER as i32, levels)], &[feat::DEATHLESS_VIGOR], vec![]);
            g.combat(&c, &none).hit_points.part("Deathless Vigor")
        };
        assert_eq!(vigor(10), 30);
        assert_eq!(vigor(14), 30 + 12);
        assert_eq!(vigor(15), 30 + 15 + 5);
        assert_eq!(vigor(20), 30 + 30 + 10);
    }

    /// A double weapon fights with both ends, its other end light
    /// (measured: -4 and -8 without feats).
    #[test]
    fn a_double_weapon_s_other_end_is_light() {
        let g = game();
        let c =
            g.combat(&creature(&[(0, 10)], &[], vec![worn(slot::RIGHT_HAND, 8, 0, vec![])]), &none);
        let kinds: Vec<HandKind> = c.hands.iter().map(|h| h.kind).collect();
        assert_eq!(kinds, [HandKind::MainHand, HandKind::OffHand]);
        assert_eq!(c.hands[0].attack.value, 10 + 3 - 4);
        assert_eq!(c.hands[1].attack.value, 10 + 3 - 8);
    }

    /// Creature weapons fight with Creature Weapon Proficiency; without it
    /// the game takes them off and the creature fights unarmed, its
    /// attacks those of its base attack bonus, no more (measured).
    #[test]
    fn creature_weapons_need_their_proficiency() {
        let g = game();
        let claws = || vec![worn(0x4000, 9, 0, vec![]), worn(0x8000, 9, 0, vec![])];
        let armed = g.combat(&creature(&[(0, 10)], &[289], claws()), &none);
        let kinds: Vec<HandKind> = armed.hands.iter().map(|h| h.kind).collect();
        assert_eq!(kinds, [HandKind::CreatureWeapon, HandKind::CreatureWeapon]);
        assert!(armed.taken_off.is_empty());
        let unskilled = g.combat(&creature(&[(0, 10)], &[], claws()), &none);
        assert_eq!(unskilled.taken_off.len(), 2);
        assert_eq!(unskilled.hands.len(), 1);
        assert_eq!(unskilled.hands[0].kind, HandKind::Unarmed);
        assert_eq!(unskilled.hands[0].attacks.len(), 2);
        assert_eq!(unskilled.hands[0].extra, 0);
    }

    /// The base attack bonus: the tables for the first 20 levels, in the
    /// classes' order, then a point every two levels.
    #[test]
    fn base_attack_past_level_20() {
        let g = game();
        assert_eq!(g.base_attack_bonus(&[(0, 30)]), 25);
        assert_eq!(g.base_attack_bonus(&[(1, 15), (0, 15)]), 11 + 5 + 5);
        assert_eq!(g.base_attack_bonus(&[(0, 15), (1, 15)]), 15 + 3 + 5);
    }

    #[test]
    fn dice_text_and_average() {
        assert_eq!(Dice { count: 1, sides: 8, bonus: 4 }.text(), "1d8+4");
        assert_eq!(Dice { count: 2, sides: 6, bonus: -1 }.text(), "2d6-1");
        assert_eq!(Dice { count: 0, sides: 0, bonus: 3 }.text(), "+3");
        assert!((Dice { count: 1, sides: 8, bonus: 4 }.average() - 8.5).abs() < 1e-6);
    }
}
