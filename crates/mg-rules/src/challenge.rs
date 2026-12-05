//! Challenge rating, as Aurora calculates it (when a creature's properties
//! open, and in Build › Compile › Creature CR): a sum of terms, most of them
//! scaled by the creature's level L, then the race's `CRModifier`, rounding,
//! `CRAdjust`, and fractions (fractionalcr.2da) below 1. The terms, with
//! their weights as Aurora has them:
//!
//! | term | value |
//! |---|---|
//! | level | 0.15 L |
//! | natural AC | 0.1 × NaturalAC |
//! | gear | 0.2 L × value / (20000 L + 100000) |
//! | hit points | 0.2 L × HitPoints / expected × walk rate / the PC's walk rate |
//! | abilities | 0.1 L × (sum of the six) / (L + 50) |
//! | special abilities | 0.15 L × (sum of spell levels) / (L² + 6 L) |
//! | spells | 0.15 L × (sum of spell levels) / (L² + L) |
//! | saves | 0.15 L × (base + bonuses) / base |
//! | feats | 0.1 L × (sum of feat.2da CRValue) / (L/2 + 7) |
//!
//! "Expected" hit points are the average of the classes' hit dice
//! (level × (HitDie + 1) / 2 per class, truncated as it adds up); the walk
//! rate is creaturespeed.2da's for the appearance's `MOVERATE` (whatever the
//! creature's `MovementRate`). Spell levels are spells.2da `Innate` (0
//! counts nothing); the spells are those a class casts from (`MemorizedList`
//! for classes that memorize, else `KnownList`) and the special abilities
//! again; only equipped gear counts; saves are the classes' saving throw tables
//! at their levels (1 if they add up to 0) plus `fortbonus`, `refbonus`
//! and `willbonus`; CRValue is read as an integer (so 0.5 counts 0) and a
//! feat without one counts 1. Aurora keeps the running sum in single
//! precision, as here. The full derivation is in
//! `docs/research/notes_creature_cr.md`.

use crate::{CreatureSheet, GameData};

/// A creature's challenge rating.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Challenge {
    /// The rating before rounding and `CRAdjust` (shifted down a little
    /// below 1.5, as Aurora does before it rounds).
    pub calculated: f32,
    /// What Aurora stores as `ChallengeRating`: the rounded rating plus
    /// `CRAdjust`, or below 1 a fraction (1/2, 1/3, 1/4, 1/6, 1/8).
    pub rating: f32,
}

impl Challenge {
    /// The rating before rounding as Aurora's Creature Properties shows it
    /// (Advanced › Challenge Rating › Calculated): two places, the
    /// single-precision value rounded (18.125 is 18.12, 23.375 23.38).
    pub fn calculated_text(&self) -> String {
        format!("{:.2}", self.calculated)
    }

    /// The rating as the toolset writes it: a whole number or "1/2" etc.
    pub fn text(&self) -> String {
        if self.rating >= 1.0 || self.rating <= 0.0 {
            format!("{}", self.rating.round() as i64)
        } else {
            format!("1/{}", (1.0 / self.rating).round() as i64)
        }
    }
}

/// Single-precision weights, as Aurora stores them.
const W15: f64 = 0.15f32 as f64;
const W10: f64 = 0.1f32 as f64;
const W20: f64 = 0.2f32 as f64;

impl GameData {
    /// The challenge rating of a creature, as Aurora calculates it.
    pub fn challenge(&self, c: &CreatureSheet) -> Challenge {
        let classes: Vec<(u32, u32)> =
            c.classes.iter().take(8).copied().filter(|&(_, l)| l > 0).collect();
        // (Sums of numbers a file or a table gives are taken without
        // wrapping: a sheet made by hand may hold any.)
        let level = classes.iter().fold(0u32, |sum, &(_, l)| sum.saturating_add(l));
        if level == 0 {
            let rating = self.fraction(0.0);
            return Challenge { calculated: 0.0, rating };
        }
        let l = f64::from(level);
        let table = |name: &str| self.table(name).ok();
        // The running sum, stored as a float after every term.
        let mut cr: f32 = 0.0;
        let mut add = |term: f64| cr = (f64::from(cr) + f64::from(term as f32)) as f32;

        add(l * W15);
        add(f64::from(c.natural_ac.clamp(0, 255)) * W10);
        add(f64::from(c.gear_value) / (l * 20000.0 + 100000.0) * W20 * l);

        // Hit points against the classes' average, times speed. Each class's
        // hit die is at least the largest of its templates' (a lich's d12).
        let classes_2da = table("classes");
        let template_die = c.templates.iter().map(|&t| self.template_hit_die(t)).fold(0, i32::max);
        let mut expected: i64 = 0;
        for &(class, lvl) in &classes {
            let die = classes_2da
                .as_ref()
                .and_then(|t| t.get_int(class as usize, "HitDie"))
                .unwrap_or(0)
                .max(template_die)
                .max(0);
            let dice = u64::from(lvl) * (u64::from(die.unsigned_abs()) + 1);
            let sum = expected as f64 + dice as f64 / 2.0;
            expected = sum.trunc() as i64;
        }
        // (Against the PC's walk rate, creaturespeed.2da row 0's: with
        // none there, or 0, there is nothing to hold the speed against and
        // the term is left out. The quotient was infinite or no number,
        // and Build's Creature CR wrote every creature 1/8 or 9.2e18.)
        let (walk, pc) = self.walk_rates(c);
        if expected > 0 && pc > 0.0 {
            let hp = f64::from(c.hit_points as i16);
            let term = (hp / expected as f64 * W20 * l) as f32;
            add(f64::from(term) * f64::from(walk) / f64::from(pc));
        }

        let abilities: i32 = c.abilities.iter().map(|&a| a.clamp(0, 255)).sum();
        add(f64::from(abilities) / (l + 50.0) * W10 * l);

        let spells_2da = table("spells");
        let innate = |s: u16| {
            spells_2da.as_ref().and_then(|t| t.get_int(usize::from(s), "Innate")).unwrap_or(0)
        };
        // (Each cell as it is here, and at least 0 in the spells' term
        // below: no table of the game's has a negative `Innate`, and which
        // of the two Aurora does with one was not captured.)
        let specials: i64 = c.special_abilities.iter().map(|&s| i64::from(innate(s))).sum();
        if specials > 0 {
            add(specials as f64 / (l * (l + 1.0) + l * 5.0) * W15 * l);
        }
        // The spells a class casts from (memorized for the classes that
        // memorize, known for the others), and the special abilities again.
        let memorizes = |class: u32| {
            classes_2da.as_ref().and_then(|t| t.get_int(class as usize, "MemorizesSpells"))
                == Some(1)
        };
        let cast = c
            .spells
            .iter()
            .flat_map(|s| if memorizes(s.class) { s.memorized.iter() } else { s.known.iter() });
        let spells: i64 =
            c.special_abilities.iter().chain(cast).map(|&s| i64::from(innate(s).max(0))).sum();
        if spells > 0 {
            add(spells as f64 / (l * (l + 1.0)) * W15 * l);
        }

        let saves = classes.iter().flat_map(|&(cl, lv)| self.class_saves(cl, lv));
        let mut base: i64 = saves.map(i64::from).sum();
        if base == 0 {
            base = 1;
        }
        let bonus: i64 = c.save_bonus.iter().map(|&b| i64::from(b as i16)).sum();
        add((base + bonus) as f64 / base as f64 * W15 * l);

        let feat_2da = table("feat");
        let feats: i64 = c
            .feats
            .iter()
            .map(|&f| {
                feat_2da.as_ref().and_then(|t| t.get_int(usize::from(f), "CRValue")).unwrap_or(1)
            })
            .map(i64::from)
            .sum();
        add(feats as f64 / (l * 0.5 + 7.0) * W10 * l);

        if let Some(m) =
            table("racialtypes").and_then(|t| t.get_float((c.race & 0xff) as usize, "CRModifier"))
        {
            cr = (f64::from(m) * f64::from(cr)) as f32;
        }

        // Rounding: above 0.75 to the nearest whole number (halves down),
        // a quarter less below 1.5; at most 0.75, 0.35 less, and fractions.
        let mut value = cr;
        if value > 0.75 {
            if value < 1.5 {
                value = (f64::from(value) - 0.25) as f32;
            }
        } else {
            value = (f64::from(value) - 0.35) as f32;
        }
        let whole = f64::from(value).trunc();
        let rounded = if f64::from(value) - whole > 0.5 { whole + 1.0 } else { whole } as i64;
        let calculated = value;
        let adjusted = (f64::from(value) + f64::from(c.cr_adjust)) as f32;
        let rating = if adjusted > 0.75 {
            rounded.saturating_add(i64::from(c.cr_adjust)) as f32
        } else {
            self.fraction(adjusted)
        };
        Challenge { calculated, rating }
    }

    /// The creature's walk rate and the PC's (creaturespeed.2da row 0).
    fn walk_rates(&self, c: &CreatureSheet) -> (f32, f32) {
        let Ok(speed) = self.table("creaturespeed") else { return (0.0, 1.0) };
        let walk = |row: usize| speed.get_float(row, "WALKRATE");
        let pc = walk(0).unwrap_or(0.0);
        // The creaturespeed.2da row of its `WalkRate`; for the row labeled
        // `Default` (or none given), the appearance's `MOVERATE` row.
        let own = c.walk_rate.map(|r| r as usize);
        if let Some(row) = own.filter(|&r| speed.get(r, "Label") != Some("Default")) {
            return (walk(row).unwrap_or(0.0), pc);
        }
        let moverate = self
            .table("appearance")
            .ok()
            .and_then(|t| t.get(c.appearance as usize, "MOVERATE").map(str::to_owned));
        let rate = (1..speed.len())
            .find(|&r| moverate.is_some() && speed.get(r, "2DAName") == moverate.as_deref())
            .and_then(walk);
        (rate.unwrap_or(0.0), pc)
    }

    /// A creature template's hit die (crtemplates.2da row `template`):
    /// `NEWHD` in its `tmlt_<NAME>.ini`, under `[NAME]`; 0 where it has
    /// none (the half-fiend's is empty).
    pub fn template_hit_die(&self, template: u16) -> i32 {
        let Some(name) = self
            .table("crtemplates")
            .ok()
            .and_then(|t| t.get(usize::from(template), "NAME").map(str::to_owned))
        else {
            return 0;
        };
        let Ok(resref) = mg_core::ResRef::from_str(&format!("tmlt_{name}")) else { return 0 };
        let key = mg_resman::ResKey::new(resref, mg_core::ResType::INI);
        let Ok(bytes) = self.resman.get(&key) else { return 0 };
        let text = String::from_utf8_lossy(&bytes);
        let mut section = false;
        for line in text.lines().map(str::trim) {
            if let Some(head) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                section = head.eq_ignore_ascii_case(&name);
            } else if section
                && let Some((key, value)) = line.split_once('=')
                && key.trim().eq_ignore_ascii_case("NEWHD")
            {
                return value.trim().parse().unwrap_or(0);
            }
        }
        0
    }

    /// A rating below 1 as a fraction: the first fractionalcr.2da row whose
    /// `Min` it reaches gives 1 / `Denominator`.
    fn fraction(&self, value: f32) -> f32 {
        if value >= 1.0 {
            return value;
        }
        let Ok(t) = self.table("fractionalcr") else { return 0.125 };
        let mut denominator = 8;
        for row in 0..t.len() {
            let min = t.get_float(row, "Min").unwrap_or(f32::MAX);
            denominator = t.get_int(row, "Denominator").unwrap_or(denominator);
            if value >= min {
                break;
            }
        }
        (1.0 / f64::from(denominator.max(1))) as f32
    }
}

impl GameData {
    /// What a creature's equipped items are worth, in gold (the challenge
    /// rating's gear term), creature weapons and hides aside. A blueprint names its items (`EquippedRes`,
    /// read with `item`); a placed creature carries them.
    pub fn gear_value(
        &self,
        creature: &mg_gff::Struct,
        item: &dyn Fn(mg_core::ResRef) -> Option<mg_gff::Struct>,
    ) -> u32 {
        let mut total: u32 = 0;
        for entry in creature.list("Equip_ItemList").unwrap_or(&[]) {
            // Creature weapons and hides are worth nothing (a dragon's
            // hide does not raise its rating: Creature Wizard captures).
            if entry.id >= 0x4000 {
                continue;
            }
            let value = if entry.get("BaseItem").is_some() {
                Some(self.item_cost_in_aurora(&crate::ItemValue::from_gff(entry)))
            } else {
                entry
                    .resref("EquippedRes")
                    .and_then(item)
                    .map(|i| self.item_cost_in_aurora(&crate::ItemValue::from_gff(&i)))
            };
            total = total.saturating_add(value.unwrap_or(0));
        }
        total
    }
}

#[cfg(test)]
mod tests {
    use mg_core::{Language, ResType};
    use mg_gff::{Struct, Value};
    use mg_resman::{LayerClass, MemContainer, ResKey, ResMan, priority};

    use super::*;

    /// Tables for a wizard (d4) and an undead (d12), two walk rates and
    /// the Default row, two templates (one with a hit die, one with
    /// none) and a third whose file is missing.
    fn game() -> GameData {
        let mut mem = MemContainer::new();
        for (name, body) in [
            ("classes", "Label HitDie SavingThrowTable\n0 Wizard 4 ****\n1 Undead 12 ****\n"),
            ("appearance", "LABEL MOVERATE\n0 Human NORM\n"),
            (
                "creaturespeed",
                "Label 2DAName WALKRATE\n0 PC_Movement PLAYER 2.00\n1 Normal NORM 1.75\n\
                 2 Fast FAST 2.25\n3 Default DEFAULT 0.00\n",
            ),
            ("crtemplates", "NAME STRREF\n0 Lich 5571\n1 HalfFiend 5638\n2 Nothing 1\n"),
        ] {
            let text = format!("2DA V2.0\n\n{body}");
            mem.insert(ResKey::parse(name, ResType::TWODA).unwrap(), text.as_bytes());
        }
        let ini = |name: &str, text: &str| {
            (ResKey::parse(name, ResType::INI).unwrap(), text.replace('\n', "\r\n"))
        };
        for (key, text) in [
            ini("tmlt_lich", "[LICH]\nINT=2\nNEWHD=12\nBONUSAC=5\n"),
            ini("tmlt_halffiend", "[HALFFIEND]\nNEWHD=\n"),
        ] {
            mem.insert(key, text.as_bytes());
        }
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "mem", LayerClass::Key, mem);
        GameData::new(rm, mg_tlk::Tlk::new(Language::ENGLISH))
    }

    fn creature(class: i32, walk: Option<i32>, templates: &[u16]) -> CreatureSheet {
        let mut c = Struct::new(0);
        let mut entry = Struct::new(2);
        entry.set("Class", Value::Int(class));
        entry.set("ClassLevel", Value::Short(10));
        c.set("ClassList", Value::List(vec![entry]));
        c.set("HitPoints", Value::Short(100));
        if let Some(w) = walk {
            c.set("WalkRate", Value::Int(w));
        }
        let list = templates
            .iter()
            .map(|&t| {
                let mut s = Struct::new(5);
                s.set("TemplateID", Value::Word(t));
                s
            })
            .collect();
        c.set("TemplateList", Value::List(list));
        CreatureSheet::from_gff(&c)
    }

    /// A template's hit die is `NEWHD` in its `tmlt_<NAME>.ini`; empty, a
    /// missing file or a row past the table is 0.
    #[test]
    fn a_template_s_hit_die_is_its_ini_s_newhd() {
        let game = game();
        assert_eq!(game.template_hit_die(0), 12);
        assert_eq!(game.template_hit_die(1), 0);
        assert_eq!(game.template_hit_die(2), 0);
        assert_eq!(game.template_hit_die(40), 0);
    }

    /// A lich wizard's expected hit points are of a d12, as an undead's
    /// are (Aurora's demilich: 24.12, not 31.16); a template without a hit
    /// die changes nothing, and none raises a d12 class's.
    #[test]
    fn a_template_s_hit_die_raises_the_class_s() {
        let game = game();
        let calc = |class, t: &[u16]| game.challenge(&creature(class, None, t)).calculated;
        assert_ne!(calc(0, &[0]), calc(0, &[]));
        assert_eq!(calc(0, &[0]), calc(1, &[]));
        assert_eq!(calc(0, &[1]), calc(0, &[]));
        assert_eq!(calc(0, &[1, 0]), calc(1, &[]));
        assert_eq!(calc(1, &[0]), calc(1, &[]));
    }

    /// The walk rate is the `WalkRate` row's; the row labeled Default,
    /// and no field, take the appearance's (a golem with Very Fast walks
    /// so, whatever its appearance's `MOVERATE`).
    #[test]
    fn the_walk_rate_is_the_creature_s_unless_default() {
        let game = game();
        let calc = |walk| game.challenge(&creature(0, walk, &[])).calculated;
        assert_eq!(calc(Some(3)), calc(None));
        assert_eq!(calc(Some(3)), calc(Some(1)), "Default: the appearance's NORM");
        assert!(calc(Some(2)) > calc(Some(1)), "Fast walks faster than Normal");
    }

    /// Two places, the single-precision value rounded as Aurora shows it.
    #[test]
    fn the_calculated_value_shows_two_places() {
        let shown = |v: f32| Challenge { calculated: v, rating: 0.0 }.calculated_text();
        assert_eq!(shown(18.125), "18.12");
        assert_eq!(shown(23.375), "23.38");
        assert_eq!(shown(4.165), "4.16");
        assert_eq!(shown(28.268_496), "28.27");
        assert_eq!(shown(0.190_294_12), "0.19");
    }
}
