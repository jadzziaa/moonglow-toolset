//! A creature's combat numbers as the game has them, against the ones the
//! Statistics page's Combat section works out (`mg_rules::combat`): its
//! armor class, base attack bonus, saves, spell resistance and hit points
//! read back from the headless server (`GetAC`, `GetBaseAttackBonus`,
//! `Get*SavingThrow`, `GetSpellResistance`, `GetMaxHitPoints`) for a sweep
//! of the install's creature blueprints and for probes made to measure
//! what the engine hard-codes (each feat on a fighter, Tumble's ranks, a
//! monk's Wisdom and levels, items' armor class of each kind, the armor's
//! hold on Dexterity). Stock NWScript reads no attack bonus but the base:
//! with NWNX (the local build, as `engine_nwnx.rs` finds it) each hand's
//! attack bonus and the attacks in a round are read with
//! `NWNX_Creature_GetAttackBonus` and `NWNX_Creature_GetAttacksPerRound`.
//!
//! Each creature's scripts are taken out first, so that what its spawn
//! script does is not counted: the numbers are its file's.

use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use mg_core::{ResRef, ResType};
use mg_gff::{Gff, Struct, Value};
use mg_module::blueprints::{CreatureSpec, creature};
use mg_resman::{GameInstall, ResKey};
use mg_rules::GameData;
use mg_rules::combat::{Combat, Hand, HandKind};
use mg_testkit::engine::{run_server, server_binary};
use mg_testkit::{corpus, oracle_tool, scratch_dir};

use crate::common::probe_module;

fn r(s: &str) -> ResRef {
    ResRef::from_str(s).unwrap()
}

/// An item property (itempropdef.2da row, subtype, cost table, its row).
fn property(name: u16, subtype: u16, table: u8, value: u16) -> Struct {
    let mut p = Struct::new(0);
    p.set("PropertyName", Value::Word(name));
    p.set("Subtype", Value::Word(subtype));
    p.set("CostTable", Value::Byte(table));
    p.set("CostValue", Value::Word(value));
    p.set("Param1", Value::Byte(255));
    p.set("Param1Value", Value::Byte(0));
    p.set("ChanceAppear", Value::Byte(100));
    p
}

/// Armor class `+v` (iprp_meleecost.2da row `v`).
fn ac(v: u16) -> Struct {
    property(1, 0, 2, v)
}

/// An item a probe wears: its base item, the torso of an armor, its
/// properties.
#[derive(Clone)]
struct Item {
    base: u32,
    torso_ac: Option<u32>,
    /// parts_robe.2da's row, if any.
    robe: Option<u8>,
    props: Vec<Struct>,
}

fn item(base: u32, props: Vec<Struct>) -> Item {
    Item { base, torso_ac: None, robe: None, props }
}

fn armor(ac_of_torso: u32, props: Vec<Struct>) -> Item {
    Item { base: 16, torso_ac: Some(ac_of_torso), robe: None, props }
}

/// Slots (`Equip_ItemList` struct ids).
const HEAD: u32 = 0x1;
const CHEST: u32 = 0x2;
const BOOTS: u32 = 0x4;
const ARMS: u32 = 0x8;
#[cfg(target_os = "linux")]
const RIGHT: u32 = 0x10;
const LEFT: u32 = 0x20;
const CLOAK: u32 = 0x40;
const RING_L: u32 = 0x80;
const RING_R: u32 = 0x100;
const NECK: u32 = 0x200;
const BELT: u32 = 0x400;
const HIDE: u32 = 0x20000;

/// A creature made to measure one thing.
#[derive(Clone)]
struct Probe {
    name: String,
    /// (class, level): fighter 4, monk 5 of classes.2da.
    classes: Vec<(u32, u32)>,
    /// (race, appearance): human's 6, 6.
    race: (u32, u16),
    /// Str, Dex, Con, Int, Wis, Cha.
    abilities: [u8; 6],
    feats: Vec<u16>,
    no_feats: Vec<u16>,
    natural: u8,
    tumble: u8,
    /// creaturespeed.2da's row (`WalkRate`; 1 immobile), if not the
    /// default.
    walk_rate: Option<i32>,
    plot: bool,
    items: Vec<(u32, Item)>,
}

fn fighter(name: &str) -> Probe {
    Probe {
        name: name.into(),
        classes: vec![(4, 10)],
        race: (6, 6),
        abilities: [16, 14, 14, 10, 14, 10],
        feats: Vec::new(),
        no_feats: Vec::new(),
        natural: 0,
        tumble: 0,
        walk_rate: None,
        plot: false,
        items: Vec::new(),
    }
}

fn monk(name: &str, level: u32, wis: u8) -> Probe {
    let mut p = fighter(name);
    p.classes = vec![(5, level)];
    p.abilities[4] = wis;
    p
}

fn with(mut p: Probe, items: Vec<(u32, Item)>) -> Probe {
    p.items = items;
    p
}

/// The probes of the armor class's terms, saves, spell resistance and hit
/// points (and, with NWNX, the attack bonus's).
fn probes() -> Vec<Probe> {
    let f = fighter;
    let dex = |name: &str, d: u8| {
        let mut p = f(name);
        p.abilities[1] = d;
        p
    };
    let mut v = vec![f("plain")];
    // The armor's hold on Dexterity, of each armor class.
    for a in 0..=8 {
        v.push(with(dex(&format!("armor{a}_dex20"), 20), vec![(CHEST, armor(a, vec![]))]));
    }
    for (name, base) in [("small", 14), ("large", 56), ("tower", 57)] {
        v.push(with(dex(&format!("{name}_shield"), 20), vec![(LEFT, item(base, vec![]))]));
    }
    v.extend([
        with(
            f("rings_1_3"),
            vec![(RING_L, item(52, vec![ac(1)])), (RING_R, item(52, vec![ac(3)]))],
        ),
        with(
            f("helm2_cloak3"),
            vec![(HEAD, item(17, vec![ac(2)])), (CLOAK, item(80, vec![ac(3)]))],
        ),
        with(f("boots2"), vec![(BOOTS, item(26, vec![ac(2)]))]),
        with(Probe { feats: vec![10], ..f("boots2_dodge") }, vec![(BOOTS, item(26, vec![ac(2)]))]),
        with(Probe { natural: 5, ..f("natural5_amulet3") }, vec![(NECK, item(19, vec![ac(3)]))]),
        with(f("armor4_enh2"), vec![(CHEST, armor(4, vec![ac(2)]))]),
        with(f("large_shield_enh2"), vec![(LEFT, item(56, vec![ac(2)]))]),
        with(
            f("cloak3_less2"),
            vec![(CLOAK, item(80, vec![ac(3)])), (RING_L, item(52, vec![property(28, 4, 20, 2)]))],
        ),
        with(f("ring_less_dodge2"), vec![(RING_L, item(52, vec![property(28, 0, 20, 2)]))]),
        with(f("gloves_dex4"), vec![(ARMS, item(36, vec![property(0, 1, 1, 4)]))]),
        with(
            f("gloves_belt_dex4"),
            vec![
                (ARMS, item(36, vec![property(0, 1, 1, 4)])),
                (BELT, item(21, vec![property(0, 1, 1, 4)])),
            ],
        ),
        with(f("ring_less_dex4"), vec![(RING_L, item(52, vec![property(27, 1, 21, 4)]))]),
        with(f("belt_con4"), vec![(BELT, item(21, vec![property(0, 2, 1, 4)]))]),
        with(
            f("hide_ac3_ring2"),
            vec![(HIDE, item(73, vec![ac(3)])), (RING_L, item(52, vec![ac(2)]))],
        ),
        with(
            f("saves"),
            vec![
                (CLOAK, item(80, vec![property(40, 0, 2, 2)])),
                (RING_L, item(52, vec![property(41, 1, 2, 3)])),
                (NECK, item(19, vec![property(41, 1, 2, 1)])),
            ],
        ),
        with(
            f("saves_less"),
            vec![
                (CLOAK, item(80, vec![property(41, 3, 2, 2)])),
                (RING_L, item(52, vec![property(50, 3, 20, 3)])),
            ],
        ),
        with(
            f("sr_12_16"),
            vec![
                (RING_L, item(52, vec![property(39, 0, 11, 1)])),
                (NECK, item(19, vec![property(39, 0, 11, 3)])),
            ],
        ),
    ]);
    // Tumble: its ranks with a Dexterity that would round them over (or
    // under) the next five.
    for ranks in [4, 5, 9, 10, 15, 20, 40] {
        for d in [8, 18] {
            v.push(Probe { tumble: ranks, ..dex(&format!("tumble{ranks}_dex{d}"), d) });
        }
    }
    // A monk's Wisdom and levels.
    for level in [1, 4, 5, 9, 10, 14, 15, 19, 20, 25, 30] {
        for wis in [8, 10, 14, 18] {
            v.push(monk(&format!("monk{level}_wis{wis}"), level, wis));
        }
    }
    // The classes whose levels give armor class, saves and hit points
    // through a feat of theirs: each level, and at 10 without the feat.
    for (class, feat) in [(32u32, 904u16), (34, 886), (37, 961)] {
        for level in 1..=20 {
            let p = Probe { classes: vec![(class, level)], ..f("x") };
            v.push(Probe { name: format!("level{class}_{level}"), ..p });
        }
        let p = Probe { classes: vec![(class, 10)], no_feats: vec![feat], ..f("x") };
        v.push(Probe { name: format!("level{class}_10_no_feat"), ..p });
    }
    for (no, feat) in [("epic", 984u16), ("tough", 894), ("vigor", 891), ("mastery", 896)] {
        for level in [15, 20] {
            let p = Probe { classes: vec![(34, level)], no_feats: vec![feat], ..f("x") };
            v.push(Probe { name: format!("level34_{level}_no_{no}"), ..p });
        }
    }
    for level in [25, 30] {
        let p = Probe { classes: vec![(34, level)], ..f("x") };
        v.push(Probe { name: format!("level34_{level}"), ..p });
    }
    let fort = |v: u16| property(41, 1, 2, v);
    v.extend([
        with(f("hide_fort20"), vec![(HIDE, item(73, vec![property(41, 1, 2, 20)]))]),
        with(f("hide_fort3"), vec![(HIDE, item(73, vec![property(41, 1, 2, 3)]))]),
        with(f("ring_fort20"), vec![(RING_L, item(52, vec![property(41, 1, 2, 20)]))]),
        with(f("ring_fort15"), vec![(RING_L, item(52, vec![fort(15)]))]),
        with(f("ring_fort19"), vec![(RING_L, item(52, vec![fort(19)]))]),
        with(f("ring_fort12"), vec![(RING_L, item(52, vec![fort(12)]))]),
        with(f("ring_fort13"), vec![(RING_L, item(52, vec![fort(13)]))]),
        with(f("ring_fort14"), vec![(RING_L, item(52, vec![fort(14)]))]),
        with(
            f("rings_fort10_5"),
            vec![(RING_L, item(52, vec![fort(10)])), (RING_R, item(52, vec![fort(5)]))],
        ),
        with(f("cloak_saves12"), vec![(CLOAK, item(80, vec![property(40, 0, 2, 12)]))]),
        with(f("cloak_saves13"), vec![(CLOAK, item(80, vec![property(40, 0, 2, 13)]))]),
        with(
            f("rings_fort10_10"),
            vec![(RING_L, item(52, vec![fort(10)])), (RING_R, item(52, vec![fort(10)]))],
        ),
        with(
            f("rings_fort19_1"),
            vec![(RING_L, item(52, vec![fort(19)])), (RING_R, item(52, vec![fort(1)]))],
        ),
        with(f("ring_will20"), vec![(RING_L, item(52, vec![property(41, 2, 2, 20)]))]),
        with(f("cloak_saves20"), vec![(CLOAK, item(80, vec![property(40, 0, 2, 20)]))]),
        with(f("ring_ac20"), vec![(RING_L, item(52, vec![ac(20)]))]),
        // An immobile creature's Dexterity; a low one with its race's
        // adjustment; decreases of a kind with no bonus of it.
        Probe { walk_rate: Some(1), ..f("immobile") },
        with(
            Probe { walk_rate: Some(1), ..f("immobile_hide") },
            vec![(HIDE, item(73, vec![fort(3)]))],
        ),
        with(
            Probe { walk_rate: Some(1), ..f("immobile_hide_bare") },
            vec![(HIDE, item(73, vec![]))],
        ),
        with(
            Probe { walk_rate: Some(1), ..f("immobile_boots") },
            vec![(BOOTS, item(26, vec![ac(2)]))],
        ),
        with(
            Probe {
                walk_rate: Some(1),
                abilities: [16, 20, 14, 10, 14, 10],
                ..f("immobile_dex20_hide")
            },
            vec![(HIDE, item(73, vec![fort(3)]))],
        ),
        with(
            Probe { walk_rate: Some(2), ..f("very_slow_hide") },
            vec![(HIDE, item(73, vec![fort(3)]))],
        ),
        // A plot creature's items' decreases.
        with(
            Probe { plot: true, ..f("plot_less_dodge1") },
            vec![(RING_L, item(52, vec![property(28, 0, 20, 1)]))],
        ),
        with(
            Probe { plot: true, ..f("plot_less_fort2") },
            vec![(RING_L, item(52, vec![property(50, 1, 20, 2)]))],
        ),
        with(
            Probe { plot: true, ..f("plot_less_saves2") },
            vec![(RING_L, item(52, vec![property(49, 0, 20, 2)]))],
        ),
        with(
            Probe { plot: true, ..f("plot_less_con4") },
            vec![(RING_L, item(52, vec![property(27, 2, 21, 4)]))],
        ),
        with(Probe { plot: true, ..f("plot_ring_ac2") }, vec![(RING_L, item(52, vec![ac(2)]))]),
        with(f("less_fort2"), vec![(RING_L, item(52, vec![property(50, 1, 20, 2)]))]),
        with(f("less_con4"), vec![(RING_L, item(52, vec![property(27, 2, 21, 4)]))]),
        Probe { walk_rate: Some(1), abilities: [16, 3, 14, 10, 14, 10], ..f("immobile_dex3") },
        Probe { race: (1, 1), abilities: [16, 3, 3, 10, 14, 10], ..f("elf_dex3_con3") },
        Probe { abilities: [16, 2, 2, 10, 14, 10], ..f("dex2_con2") },
        with(f("ring_less_dodge1"), vec![(RING_L, item(52, vec![property(28, 0, 20, 1)]))]),
        with(f("ring_less_deflection2"), vec![(RING_L, item(52, vec![property(28, 4, 20, 2)]))]),
        with(f("ring_less_armor2"), vec![(RING_L, item(52, vec![property(28, 2, 20, 2)]))]),
        with(f("robe_less_dodge1"), vec![(CHEST, armor(0, vec![property(28, 0, 20, 1)]))]),
        // A robe's armor class (parts_robe.2da's `ACBONUS`): 5's 1, 6's 2.
        with(f("cloth_robe5"), vec![(CHEST, Item { robe: Some(5), ..armor(0, vec![]) })]),
        with(f("cloth_robe6"), vec![(CHEST, Item { robe: Some(6), ..armor(0, vec![]) })]),
        with(f("chain4_robe6"), vec![(CHEST, Item { robe: Some(6), ..armor(4, vec![]) })]),
        with(f("plate8_robe5"), vec![(CHEST, Item { robe: Some(5), ..armor(8, vec![]) })]),
        with(f("cloth_robe3"), vec![(CHEST, Item { robe: Some(3), ..armor(0, vec![]) })]),
        with(
            f("boots_dodge2_ring_less_dodge1"),
            vec![(BOOTS, item(26, vec![ac(2)])), (RING_L, item(52, vec![property(28, 0, 20, 1)]))],
        ),
        with(
            f("rings_fort12_12"),
            vec![
                (RING_L, item(52, vec![property(41, 1, 2, 12)])),
                (RING_R, item(52, vec![property(41, 1, 2, 12)])),
            ],
        ),
        with(f("cloak_haste"), vec![(CLOAK, item(80, vec![property(35, 0, 0, 0)]))]),
    ]);
    v.push(Probe { no_feats: vec![260], ..monk("monk10_wis18_no_feat", 10, 18) });
    v.push(Probe { no_feats: vec![260], ..monk("monk20_wis18_no_feat", 20, 18) });
    v.push(Probe { classes: vec![(34, 10)], no_feats: vec![891], ..f("level34_10_no_vigor") });
    // Deathless Vigor by level; the spell resistances, which do not add up.
    for level in [1, 5, 10, 20, 30] {
        let p = Probe { classes: vec![(4, level)], feats: vec![891], ..f("x") };
        v.push(Probe { name: format!("vigor_fighter{level}"), ..p });
    }
    v.extend([
        with(
            Probe { feats: vec![703], ..f("epic_sr5_ring12") },
            vec![(RING_L, item(52, vec![property(39, 0, 11, 1)]))],
        ),
        with(
            Probe { feats: vec![708], ..f("epic_sr10_ring12") },
            vec![(RING_L, item(52, vec![property(39, 0, 11, 1)]))],
        ),
        Probe { feats: vec![215, 708], ..monk("monk15_diamond_epic_sr10", 15, 14) },
    ]);
    v.extend([
        with(
            Probe { feats: vec![3], ..monk("monk10_armor1", 10, 14) },
            vec![(CHEST, armor(1, vec![]))],
        ),
        with(monk("monk10_cloth", 10, 14), vec![(CHEST, armor(0, vec![]))]),
        with(
            Probe { feats: vec![32], ..monk("monk10_shield", 10, 14) },
            vec![(LEFT, item(14, vec![]))],
        ),
        Probe { no_feats: vec![260], ..monk("monk10_no_feat", 10, 14) },
        Probe { feats: vec![260], ..f("fighter10_monk_feat") },
        Probe { classes: vec![(5, 5), (4, 10)], ..monk("monk5_fighter10", 5, 14) },
        Probe { classes: vec![(4, 10), (5, 5)], ..monk("fighter10_monk5", 5, 14) },
        with(
            monk("monk15_diamond_sr10", 15, 14),
            vec![(RING_L, item(52, vec![property(39, 0, 11, 0)]))],
        ),
        with(
            monk("monk15_diamond_sr32", 15, 14),
            vec![(RING_L, item(52, vec![property(39, 0, 11, 11)]))],
        ),
        with(
            monk("monk10_wis_ring4", 10, 14),
            vec![(RING_L, item(52, vec![property(0, 4, 1, 4)]))],
        ),
    ]);
    v
}

/// The probes of each feat.2da row: a fighter 10 with it.
fn feat_probes(game: &GameData) -> Vec<Probe> {
    let rows = game.table("feat").map_or(0, |t| t.len());
    (0..rows)
        .filter(|&row| game.table("feat").unwrap().get(row, "LABEL").is_some())
        .map(|row| Probe { feats: vec![row as u16], ..fighter(&format!("feat{row}")) })
        .collect()
}

/// The probes of each class (classes.2da rows with a label) alone at 1,
/// 5, 10 and 20 levels: what the game gives of a class's levels.
fn class_probes(game: &GameData) -> Vec<Probe> {
    let t = game.table("classes").unwrap();
    let mut v = Vec::new();
    for row in (0..t.len()).filter(|&r| t.get(r, "Label").is_some()) {
        for level in [1, 5, 10, 20] {
            let p = Probe { classes: vec![(row as u32, level)], ..fighter("x") };
            v.push(Probe { name: format!("class{row}_{level}"), ..p });
        }
    }
    v
}

/// The probes of the attack bonus and attacks (NWNX's).
#[cfg(target_os = "linux")]
fn attack_probes(game: &GameData) -> Vec<Probe> {
    let focus = game.table("baseitems").unwrap().get_int(1, "WeaponFocusFeat").unwrap() as u16;
    let f = |name: &str| {
        let mut p = fighter(name);
        p.abilities = [16, 18, 14, 10, 14, 10];
        p
    };
    let feats = |name: &str, feats: Vec<u16>| Probe { feats, ..f(name) };
    let enh = |v: u16| property(6, 0, 2, v);
    let atk = |v: u16| property(56, 0, 2, v);
    let haste = || item(80, vec![property(35, 0, 0, 0)]);
    vec![
        // (The one the armor class is asked against: first.)
        fighter("versus"),
        f("unarmed"),
        feats("unarmed_finesse", vec![42]),
        with(f("longsword"), vec![(RIGHT, item(1, vec![]))]),
        with(f("longsword_enh2"), vec![(RIGHT, item(1, vec![enh(2)]))]),
        with(f("longsword_enh2_atk4"), vec![(RIGHT, item(1, vec![enh(2), atk(4)]))]),
        with(f("greatsword"), vec![(RIGHT, item(13, vec![]))]),
        with(feats("dagger_finesse", vec![42]), vec![(RIGHT, item(22, vec![]))]),
        with(feats("rapier_finesse", vec![42]), vec![(RIGHT, item(51, vec![]))]),
        with(feats("longsword_finesse", vec![42]), vec![(RIGHT, item(1, vec![]))]),
        with(f("two_light"), vec![(RIGHT, item(1, vec![])), (LEFT, item(0, vec![]))]),
        with(
            feats("two_light_twf", vec![41]),
            vec![(RIGHT, item(1, vec![])), (LEFT, item(0, vec![]))],
        ),
        with(
            feats("two_light_twf_ambi_itwf", vec![41, 1, 20]),
            vec![(RIGHT, item(1, vec![])), (LEFT, item(0, vec![]))],
        ),
        with(f("two_longswords"), vec![(RIGHT, item(1, vec![])), (LEFT, item(1, vec![]))]),
        with(feats("doubleaxe_twf", vec![41, 1]), vec![(RIGHT, item(33, vec![]))]),
        with(f("doubleaxe_enh2"), vec![(RIGHT, item(33, vec![enh(2)]))]),
        with(f("longsword_penalty2"), vec![(RIGHT, item(1, vec![property(10, 0, 20, 2)]))]),
        with(
            Probe { plot: true, ..f("plot_longsword_penalty2") },
            vec![(RIGHT, item(1, vec![property(10, 0, 20, 2)]))],
        ),
        with(f("longsword_damage_penalty5"), vec![(RIGHT, item(1, vec![property(21, 0, 20, 5)]))]),
        with(
            Probe { plot: true, ..f("plot_longsword_damage_penalty5") },
            vec![(RIGHT, item(1, vec![property(21, 0, 20, 5)]))],
        ),
        with(f("longsword_haste"), vec![(RIGHT, item(1, vec![])), (CLOAK, haste())]),
        with(f("longbow_haste"), vec![(RIGHT, item(8, vec![])), (CLOAK, haste())]),
        with(Probe { race: (3, 3), ..f("halfling_dagger") }, vec![(RIGHT, item(22, vec![]))]),
        with(
            Probe { race: (3, 3), ..f("halfling_armor") },
            vec![(CHEST, armor(4, vec![])), (LEFT, item(14, vec![]))],
        ),
        with(f("longbow"), vec![(RIGHT, item(8, vec![]))]),
        with(
            Probe { abilities: [16, 12, 14, 10, 20, 10], ..feats("longbow_zen", vec![412]) },
            vec![(RIGHT, item(8, vec![]))],
        ),
        with(f("heavycrossbow"), vec![(RIGHT, item(6, vec![]))]),
        with(feats("heavycrossbow_rapid", vec![411]), vec![(RIGHT, item(6, vec![]))]),
        with(f("throwingaxe"), vec![(RIGHT, item(63, vec![]))]),
        with(f("sling"), vec![(RIGHT, item(61, vec![]))]),
        with(feats("longsword_focus", vec![focus]), vec![(RIGHT, item(1, vec![]))]),
        feats("epic_prowess", vec![584]),
        Probe { race: (3, 3), ..f("halfling") },
        Probe { classes: vec![(4, 20)], ..f("fighter20") },
        Probe { classes: vec![(4, 30)], ..f("fighter30") },
        monk("monk10_unarmed", 10, 14),
        with(monk("monk10_kama", 10, 14), vec![(RIGHT, item(40, vec![]))]),
        monk("monk20_unarmed", 20, 14),
        Probe { classes: vec![(5, 25)], ..monk("monk25_unarmed", 25, 14) },
        with(monk("monk25_kama", 25, 14), vec![(RIGHT, item(40, vec![]))]),
        Probe { classes: vec![(5, 20), (4, 5)], ..monk("monk20_fighter5", 25, 14) },
        monk("monk21_unarmed", 21, 14),
        monk("monk22_unarmed", 22, 14),
        monk("monk23_unarmed", 23, 14),
        monk("monk30_unarmed", 30, 14),
        Probe { classes: vec![(5, 22), (4, 3)], ..monk("monk22_fighter3", 25, 14) },
        Probe { classes: vec![(4, 5), (5, 20)], ..monk("fighter5_monk20", 25, 14) },
        with(
            Probe { classes: vec![(4, 16)], feats: vec![289], ..f("claws16") },
            vec![(0x4000, item(69, vec![property(77, 0, 19, 3)]))],
        ),
        with(
            Probe { classes: vec![(4, 16)], feats: vec![289], ..f("claws16_enh2") },
            vec![(0x4000, item(69, vec![property(77, 0, 19, 3), enh(2)]))],
        ),
        with(
            Probe { classes: vec![(4, 16)], feats: vec![289], ..f("claws16_atk2") },
            vec![(0x4000, item(69, vec![property(77, 0, 19, 3), atk(2)]))],
        ),
        with(
            Probe { classes: vec![(4, 16)], feats: vec![289, 291], ..f("claws16_focus") },
            vec![(0x4000, item(69, vec![property(77, 0, 19, 3)]))],
        ),
        with(
            Probe { classes: vec![(4, 24)], feats: vec![289], ..f("claws24") },
            vec![(0x4000, item(69, vec![property(77, 0, 19, 3)]))],
        ),
        // (Without Creature Weapon Proficiency.)
        with(
            Probe { classes: vec![(4, 16)], ..f("claws16_unskilled") },
            vec![(0x4000, item(69, vec![property(77, 0, 19, 3)]))],
        ),
        with(
            feats("claws_bite", vec![289]),
            vec![
                (0x4000, item(69, vec![property(77, 0, 19, 3)])),
                (0x8000, item(69, vec![property(77, 0, 19, 3)])),
                (0x10000, item(70, vec![property(77, 0, 19, 4)])),
            ],
        ),
    ]
}

/// The game's stock items, a plain one of each base item, as templates.
fn templates(game: &GameData) -> HashMap<u32, Struct> {
    let mut by_base = HashMap::new();
    for resref in game.resman.list(ResType::UTI) {
        let Ok(d) = game.resman.get(&ResKey::new(resref, ResType::UTI)) else { continue };
        let Ok(g) = Gff::read(&d) else { continue };
        let Some(base) = g.root.integer("BaseItem") else { continue };
        let plain = g.root.list("PropertiesList").is_none_or(<[Struct]>::is_empty);
        let entry = by_base.entry(base as u32).or_insert((plain, g.root.clone()));
        if plain && !entry.0 {
            *entry = (plain, g.root);
        }
    }
    by_base.into_iter().map(|(k, (_, s))| (k, s)).collect()
}

/// The creatures and items of `probes` as files: (name, UTC) and the UTIs.
/// Creatures by their names and the items they wear by their resrefs.
type Built = (Vec<(String, Struct)>, Vec<(ResRef, Struct)>);

fn build(game: &GameData, probes: &[Probe], prefix: &str) -> Built {
    let templates = templates(game);
    let chest = game.table("parts_chest").unwrap();
    let torso = |ac: u32| -> u8 {
        (0..chest.len().min(256))
            .find(|&r| chest.get_float(r, "ACBONUS").is_some_and(|a| a.round() as u32 == ac))
            .unwrap_or_else(|| panic!("no torso of armor class {ac}")) as u8
    };
    let mut creatures = Vec::new();
    let mut items = Vec::new();
    for (i, p) in probes.iter().enumerate() {
        let spec = CreatureSpec {
            resref: r(&format!("{prefix}{i}")),
            first_name: p.name.clone(),
            last_name: String::new(),
            race: p.race.0,
            gender: 0,
            appearance: p.race.1,
            portrait: 1,
            faction: 1,
            classes: p.classes.clone(),
            category: 0,
        };
        let mut utc = creature(game, &spec, &|_| None).root;
        for (label, v) in ["Str", "Dex", "Con", "Int", "Wis", "Cha"].iter().zip(p.abilities) {
            utc.set(label, Value::Byte(v));
        }
        utc.set("NaturalAC", Value::Byte(p.natural));
        utc.set("Plot", Value::Byte(p.plot.into()));
        if let Some(rate) = p.walk_rate {
            utc.set("WalkRate", Value::Int(rate));
        }
        if let Some(Value::List(feats)) = utc.get_mut("FeatList") {
            feats.retain(|f| !f.integer("Feat").is_some_and(|f| p.no_feats.contains(&(f as u16))));
            for &feat in &p.feats {
                let mut s = Struct::new(1);
                s.set("Feat", Value::Word(feat));
                feats.push(s);
            }
        }
        if let Some(Value::List(skills)) = utc.get_mut("SkillList") {
            while skills.len() <= 21 {
                let mut s = Struct::new(0);
                s.set("Rank", Value::Byte(0));
                skills.push(s);
            }
            skills[21].set("Rank", Value::Byte(p.tumble));
        }
        let mut equipped = Vec::new();
        for (j, (slot, it)) in p.items.iter().enumerate() {
            let mut uti = templates.get(&it.base).cloned().unwrap_or_else(|| {
                let mut s = Struct::new(u32::MAX);
                s.set("BaseItem", Value::Int(it.base as i32));
                s
            });
            let resref = r(&format!("{prefix}{i}_{j}"));
            uti.set("TemplateResRef", Value::resref(resref));
            uti.set("Tag", Value::String(format!("I_{}_{j}", p.name).into_bytes()));
            uti.set("Identified", Value::Byte(1));
            uti.set("PropertiesList", Value::List(it.props.clone()));
            if let Some(a) = it.torso_ac {
                uti.set("ArmorPart_Torso", Value::Byte(torso(a)));
            }
            if let Some(robe) = it.robe {
                uti.set("ArmorPart_Robe", Value::Byte(robe));
            }
            let mut e = Struct::new(*slot);
            e.set("EquippedRes", Value::resref(resref));
            equipped.push(e);
            items.push((resref, uti));
        }
        utc.set("Equip_ItemList", Value::List(equipped));
        utc.set("ItemList", Value::List(Vec::new()));
        creatures.push((p.name.clone(), utc));
    }
    (creatures, items)
}

/// What a creature's file is in the game without its scripts.
fn without_scripts(mut utc: Struct) -> Struct {
    for f in &mut utc.fields {
        if f.label.as_bytes().starts_with(b"Script") {
            f.value = Value::resref(ResRef::EMPTY);
        }
    }
    utc
}

/// The numbers read of each creature, in this order.
const READ: [&str; 7] =
    ["armor class", "base attack", "Fortitude", "Reflex", "Will", "spell resistance", "hit points"];
/// With NWNX, after them.
const READ_NWNX: [&str; 5] =
    ["attack", "off-hand attack", "attacks", "attacks (base)", "armor class flat-footed"];

/// Ours, in [`READ`]'s order (and [`READ_NWNX`]'s), as the engine's
/// readers count them (measured): `GetAC` and NWNX's attack bonus leave
/// out the creature's size, which its armor class against another
/// creature counts; that armor class is the flat-footed one, without
/// Dexterity (but with Uncanny Dodge) and dodge bonuses (NWNX's `GetArmorClassVersus` on a
/// creature just made); NWNX's attack bonus leaves out a creature
/// weapon's own (it reads the creature as unarmed), and its attacks in a
/// round those the round adds as it is fought (Haste's):
/// `attacks_in_a_fight_match_nwnx` counts them in a fight.
fn ours(c: &Combat, uncanny: bool) -> Vec<i32> {
    let main = c.hands.first();
    let off = c.hands.iter().find(|h| h.kind == HandKind::OffHand);
    let attack = |h: &Hand| {
        let mut v = h.attack.value - h.attack.part("Size");
        if h.kind == HandKind::CreatureWeapon {
            for own in ["Weapon (enhancement, attack bonus)", "Weapon Focus", "Epic Weapon Focus"] {
                v -= h.attack.part(own);
            }
        }
        v
    };
    let ac = &c.armor_class;
    let dex = ac.part("Dexterity") + ac.part("Dexterity (held by the armor)");
    let dodge: i32 =
        ["Dodge", "Tumble", "Haste", "Dodge (held to the most)"].iter().map(|l| ac.part(l)).sum();
    vec![
        c.armor_class.value - c.armor_class.part("Size"),
        c.base_attack,
        c.saves[0].value,
        c.saves[1].value,
        c.saves[2].value,
        c.spell_resistance.value,
        c.hit_points.value,
        main.map_or(0, attack),
        off.map_or(0, attack),
        main.map_or(0, |h| (h.attacks.len() - h.extra) as i32),
        main.map_or(0, |h| (h.attacks.len() - h.extra) as i32),
        ac.value - if uncanny { 0 } else { dex.max(0) } - dodge,
    ]
}

/// The script that makes each creature and logs its numbers.
fn script(names: &[(String, ResRef)], nwnx: bool) -> String {
    // (NWNX's attack bonus is asked of the hand there is: melee or ranged
    // by the right hand's weapon, the off hand only with a weapon in it;
    // the creature is named on a line first, should NWNX fail on it.)
    let more = if nwnx {
        "    WriteTimestampedLogEntry(\"MG_STEP \" + n);\n    \
         object r = GetItemInSlot(INVENTORY_SLOT_RIGHTHAND, o);\n    \
         object l = GetItemInSlot(INVENTORY_SLOT_LEFTHAND, o);\n    \
         int nL = GetBaseItemType(l);\n    \
         int bOff = GetIsObjectValid(l) && nL != BASE_ITEM_SMALLSHIELD && nL != BASE_ITEM_LARGESHIELD \
         && nL != BASE_ITEM_TOWERSHIELD && nL != BASE_ITEM_TORCH;\n    \
         if (!GetIsObjectValid(l) && Get2DAString(\"baseitems\", \"WeaponWield\", GetBaseItemType(r)) == \"8\") bOff = TRUE;\n    \
         s += \",\" + IntToString(NWNX_Creature_GetAttackBonus(o, !GetWeaponRanged(r)));\n    \
         s += \",\" + IntToString(bOff ? NWNX_Creature_GetAttackBonus(o, TRUE, FALSE, TRUE) : 0);\n    \
         s += \",\" + IntToString(NWNX_Creature_GetAttacksPerRound(o));\n    \
         s += \",\" + IntToString(NWNX_Creature_GetAttacksPerRound(o, TRUE));\n    \
         s += \",\" + IntToString(NWNX_Creature_GetArmorClassVersus(o, GetLocalObject(GetModule(), \"MG_V\")));\n"
    } else {
        ""
    };
    let include = if nwnx { "#include \"nwnx_creature\"\n" } else { "" };
    let mut s = format!(
        "{include}void R(object o, string n)\n{{\n    string s = IntToString(GetIsObjectValid(o)) + \",\" + \
         IntToString(GetAC(o)) + \",\" + IntToString(GetBaseAttackBonus(o)) + \",\" + \
         IntToString(GetFortitudeSavingThrow(o)) + \",\" + IntToString(GetReflexSavingThrow(o)) + \
         \",\" + IntToString(GetWillSavingThrow(o)) + \",\" + IntToString(GetSpellResistance(o)) + \
         \",\" + IntToString(GetMaxHitPoints(o));\n{more}    \
         WriteTimestampedLogEntry(\"MG_C \" + n + \"=\" + s);\n    DestroyObject(o);\n}}\n\
         void M(string r, string n)\n{{\n    object o = CreateObject(OBJECT_TYPE_CREATURE, r, GetStartingLocation());\n    \
         DelayCommand(3.0, R(o, n));\n}}\n\
         void main()\n{{\n"
    );
    // (With NWNX the first creature is the one the armor class is asked
    // against.)
    if let (true, Some((_, versus))) = (nwnx, names.first()) {
        s += &format!(
            "    SetLocalObject(GetModule(), \"MG_V\", CreateObject(OBJECT_TYPE_CREATURE, \"{versus}\", GetStartingLocation()));\n"
        );
    }
    for (name, resref) in names {
        s += &format!("    M(\"{resref}\", \"{name}\");\n");
    }
    s += "    DelayCommand(8.0, WriteTimestampedLogEntry(\"MG_DONE\"));\n}\n";
    s
}

/// Each creature's numbers as the engine has them, by its name.
fn measure(
    root: &Path,
    dir: &Path,
    creatures: &[(String, Struct)],
    items: &[(ResRef, Struct)],
    nwnx: Option<&Path>,
) -> HashMap<String, Vec<i32>> {
    let mut extra = Vec::new();
    let mut names = Vec::new();
    for (i, (name, utc)) in creatures.iter().enumerate() {
        let resref = r(&format!("mgc_{i}"));
        let mut utc = without_scripts(utc.clone());
        utc.set("TemplateResRef", Value::resref(resref));
        let mut g = Gff::new(*b"UTC ");
        g.root = utc;
        extra.push((ResKey::new(resref, ResType::UTC), g.to_bytes().unwrap()));
        names.push((name.clone(), resref));
    }
    for (resref, uti) in items {
        let mut g = Gff::new(*b"UTI ");
        g.root = uti.clone();
        extra.push((ResKey::new(*resref, ResType::UTI), g.to_bytes().unwrap()));
    }
    let user = dir.join("server");
    std::fs::create_dir_all(&user).unwrap();
    if let Some(home) = nwnx {
        let include = std::fs::read(home.join("NWScript/nwnx_creature.nss")).unwrap();
        std::fs::write(user.join("nwnx_creature.nss"), include).unwrap();
    }
    let module = "mg_combat";
    probe_module(root, &user, module, &script(&names, nwnx.is_some()), &[], &extra);
    let timeout = Duration::from_secs(300);
    let log = match nwnx {
        None => {
            let run = run_server(root, &user, module, "MG_DONE", timeout).unwrap();
            assert!(run.finished, "{}", &run.log[run.log.len().saturating_sub(2000)..]);
            run.log
        }
        Some(home) => run_with_nwnx(root, &user, module, home, timeout),
    };
    log.lines()
        .filter_map(|l| {
            let rest = &l[l.find("MG_C ")? + 5..];
            let (name, values) = rest.trim().split_once('=')?;
            let v: Vec<i32> = values.split(',').filter_map(|n| n.trim().parse().ok()).collect();
            Some((name.to_string(), v))
        })
        .collect()
}

#[cfg(target_os = "linux")]
fn run_with_nwnx(root: &Path, user: &Path, module: &str, home: &Path, timeout: Duration) -> String {
    use std::sync::atomic::AtomicBool;
    use std::time::Instant;
    let project = user.join("project");
    std::fs::create_dir_all(&project).unwrap();
    let team = format!(
        "[nwnx]\nuse = true\nhome = \"{}\"\nenv = \"nwnx.env\"\n",
        home.display().to_string().replace('\\', "/")
    );
    std::fs::write(project.join("moonglow.toml"), team).unwrap();
    std::fs::write(
        project.join("nwnx.env"),
        "NWNX_CORE_SKIP_ALL=y\nNWNX_CREATURE_SKIP=n\nNWNX_DAMAGE_SKIP=n\n",
    )
    .unwrap();
    let p = mg_module::project_file::ProjectFile::read(&project);
    let resolved = mg_module::nwnx::resolve(&p, &Default::default());
    assert!(!resolved.failed(), "{:?}", resolved.notes);
    let n = resolved.nwnx.expect("NWNX on");
    let mut s = mg_serve::Server::start(&mg_serve::Options {
        server: server_binary(root).unwrap(),
        user_dir: user.to_path_buf(),
        module: module.into(),
        name: "moonglow-test".into(),
        console: true,
        env: n.server_env(),
        clean_env: true,
        ..Default::default()
    })
    .unwrap();
    let ready = s.wait_ready(Duration::from_secs(120), &AtomicBool::new(false));
    assert!(ready.is_ok(), "{ready:?}");
    let start = Instant::now();
    while !s.log().contains("MG_DONE") && start.elapsed() < timeout {
        std::thread::sleep(Duration::from_millis(200));
    }
    let log = s.log();
    let lines: Vec<String> = s.lines().into_iter().map(|l| l.text).collect();
    s.stop(Duration::from_secs(10));
    let tail = &lines[lines.len().saturating_sub(60)..];
    let last = log.lines().rfind(|l| l.contains("MG_STEP"));
    assert!(log.contains("MG_DONE"), "the server did not finish after {last:?}:\n{tail:#?}");
    log
}

#[cfg(not(target_os = "linux"))]
fn run_with_nwnx(_: &Path, _: &Path, _: &str, _: &Path, _: Duration) -> String {
    unreachable!("NWNX runs on Linux alone")
}

/// What differs between ours and the engine's, a line each: the creature,
/// the number, both values, and ours's terms.
fn compare(
    game: &GameData,
    creatures: &[(String, Struct)],
    items: &[(ResRef, Struct)],
    engine: &HashMap<String, Vec<i32>>,
    columns: usize,
) -> (usize, Vec<String>) {
    let read = |resref: ResRef| -> Option<Struct> {
        if let Some((_, s)) = items.iter().find(|(r, _)| *r == resref) {
            return Some(s.clone());
        }
        Some(Gff::read(&game.resman.get(&ResKey::new(resref, ResType::UTI)).ok()?).ok()?.root)
    };
    let labels: Vec<&str> = READ.iter().chain(&READ_NWNX).copied().collect();
    let mut wrong = Vec::new();
    let mut compared = 0;
    for (name, utc) in creatures {
        let Some(theirs) = engine.get(name) else {
            wrong.push(format!("{name}: not reported"));
            continue;
        };
        if theirs.first() != Some(&1) {
            wrong.push(format!("{name}: not made"));
            continue;
        }
        let c = game.combat(utc, &read);
        // (Uncanny Dodge keeps Dexterity flat-footed: measured.)
        let uncanny = mg_rules::CreatureSheet::from_gff(utc).feats.contains(&195);
        let mine = ours(&c, uncanny);
        compared += 1;
        for i in 0..columns {
            let (a, b) = (mine[i], theirs.get(i + 1).copied().unwrap_or(i32::MIN));
            if a != b {
                let terms = match i {
                    0 => c.armor_class.breakdown().replace('\n', ", "),
                    7 => c
                        .hands
                        .first()
                        .map(|h| h.attack.breakdown().replace('\n', ", "))
                        .unwrap_or_default(),
                    _ => String::new(),
                };
                wrong.push(format!("{name}: {} ours {a}, the engine's {b} ({terms})", labels[i]));
            }
        }
    }
    (compared, wrong)
}

/// The Combat section's numbers, against the engine's, for a sweep of the
/// install's creature blueprints (every one with `MOONGLOW_FULL_CORPUS`).
#[test]
fn the_install_s_creatures_numbers_match_the_engine() {
    let root = corpus!();
    if server_binary(&root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return;
    }
    let _ = oracle_tool!("nwn_script_comp");
    let dir = scratch_dir("engine_combat_install");
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let creatures = install_creatures(&game);
    let engine = measure(&root, &dir, &creatures, &[], None);
    let (compared, wrong) = compare(&game, &creatures, &[], &engine, READ.len());
    eprintln!("{compared} creatures compared, {} numbers differ", wrong.len());
    assert!(compared >= mg_testkit::at_least(1500, 6), "{compared} compared");
    assert!(wrong.is_empty(), "{} differ:\n{}", wrong.len(), wrong.join("\n"));
}

/// The install's creature blueprints, a sweep of them, by resref.
fn install_creatures(game: &GameData) -> Vec<(String, Struct)> {
    let mut all: Vec<ResRef> = game.resman.list(ResType::UTC).into_iter().collect();
    all.sort();
    mg_testkit::sweep(all, 6)
        .into_iter()
        .filter_map(|resref| {
            let d = game.resman.get(&ResKey::new(resref, ResType::UTC)).ok()?;
            Some((resref.to_string(), Gff::read(&d).ok()?.root))
        })
        .collect()
}

/// The probes' numbers against the engine's: each feat on a fighter,
/// Tumble's ranks, a monk's Wisdom and levels, items' armor class and the
/// armor's hold on Dexterity, items' saves, spell resistance and
/// Constitution.
#[test]
fn the_probes_numbers_match_the_engine() {
    let root = corpus!();
    if server_binary(&root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return;
    }
    let _ = oracle_tool!("nwn_script_comp");
    let dir = scratch_dir("engine_combat_probes");
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let mut all = probes();
    all.extend(feat_probes(&game));
    all.extend(class_probes(&game));
    let (creatures, items) = build(&game, &all, "mgp_");
    let engine = measure(&root, &dir, &creatures, &items, None);
    let (compared, wrong) = compare(&game, &creatures, &items, &engine, READ.len());
    eprintln!("{compared} probes compared, {} numbers differ", wrong.len());
    assert_eq!(compared, creatures.len());
    assert!(wrong.is_empty(), "{} differ:\n{}", wrong.len(), wrong.join("\n"));
}

/// With NWNX: each hand's attack bonus and the attacks in a round, for the
/// attack probes and a sweep of the install's creatures. Skipped without a
/// local NWNX build; where the corpus is required (`MOONGLOW_REQUIRE_CORPUS`)
/// NWNX is too, on Linux, as `engine_nwnx.rs` has it.
#[cfg(target_os = "linux")]
#[test]
fn attack_bonuses_match_nwnx() {
    let root = corpus!();
    if server_binary(&root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return;
    }
    let Some(home) = crate::common::nwnx_home() else { return };
    let _ = oracle_tool!("nwn_script_comp");
    let dir = scratch_dir("engine_combat_nwnx");
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let (mut creatures, items) = build(&game, &attack_probes(&game), "mga_");
    creatures.extend(install_creatures(&game));
    let engine = measure(&root, &dir, &creatures, &items, Some(&home));
    let columns = READ.len() + READ_NWNX.len();
    let (compared, wrong) = compare(&game, &creatures, &items, &engine, columns);
    eprintln!("{compared} creatures compared with NWNX, {} numbers differ", wrong.len());
    assert!(wrong.is_empty(), "{} differ:\n{}", wrong.len(), wrong.join("\n"));
}

/// With NWNX: the attacks each creature makes in a fight, read as they are
/// made (`NWNX_Damage`'s attack event: the attack's kind and its to-hit
/// modifier), against a plain fighter that cannot die: the size, a
/// creature weapon's own bonuses and Haste's attack, which the readers
/// above leave out, are counted here as they are in a fight.
#[cfg(target_os = "linux")]
#[test]
fn attacks_in_a_fight_match_nwnx() {
    // (The least and most damage of a hit, `multiplier` times on a
    // critical one; the game deals at least 1.)
    fn damage_range(d: &mg_rules::combat::Damage, multiplier: u32) -> (i32, i32) {
        let (m, b) = (multiplier as i32, &d.base);
        let extra = |most: bool| -> i32 {
            let n =
                |x: &mg_rules::combat::Dice| x.count as i32 * if most { x.sides as i32 } else { 1 };
            d.extra.iter().map(|(_, x)| n(x) + x.bonus).sum()
        };
        let lo = (b.count as i32 + b.bonus) * m + extra(false);
        let hi = (b.count as i32 * b.sides as i32 + b.bonus) * m + extra(true);
        (lo.max(0), hi.max(1))
    }
    let root = corpus!();
    if server_binary(&root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return;
    }
    let Some(home) = crate::common::nwnx_home() else { return };
    let compiler = oracle_tool!("nwn_script_comp");
    let dir = scratch_dir("engine_combat_fight");
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let fighting = [
        "versus",
        "longsword",
        "longsword_enh2",
        "halfling_dagger",
        "longsword_haste",
        "claws_bite",
        "claws16",
        "claws16_enh2",
        "claws16_atk2",
        "claws16_focus",
        "claws16_unskilled",
        "two_light_twf_ambi_itwf",
        "doubleaxe_twf",
        "fighter20",
        "monk10_unarmed",
        "halfling",
        "plot_longsword_penalty2",
        "longsword_damage_penalty5",
        "plot_longsword_damage_penalty5",
        "monk25_unarmed",
        "monk20_unarmed",
        "monk25_kama",
        "monk20_fighter5",
        "fighter30",
        "monk21_unarmed",
        "monk22_unarmed",
        "monk23_unarmed",
        "monk30_unarmed",
        "monk22_fighter3",
        "fighter5_monk20",
    ];
    let probes: Vec<Probe> =
        attack_probes(&game).into_iter().filter(|p| fighting.contains(&p.name.as_str())).collect();
    let (creatures, items) = build(&game, &probes, "mgf_");
    let user = dir.join("server");
    std::fs::create_dir_all(&user).unwrap();
    std::fs::write(
        user.join("nwnx_damage.nss"),
        std::fs::read(home.join("NWScript/nwnx_damage.nss")).unwrap(),
    )
    .unwrap();
    std::fs::write(
        user.join("nwnx_creature.nss"),
        std::fs::read(home.join("NWScript/nwnx_creature.nss")).unwrap(),
    )
    .unwrap();
    // The attack event's script: the attacker's name, the attack's
    // number in the round, its kind, its to-hit modifier, its result and
    // damage, whether the attacker sees its target and whether it flanks
    // it (NWNX's reader).
    let event = "#include \"nwnx_damage\"\n#include \"nwnx_creature\"\nvoid main()\n{\n    \
                 struct NWNX_Damage_AttackEventData d = NWNX_Damage_GetAttackEventData();\n    \
                 WriteTimestampedLogEntry(\"MG_A \" + GetLocalString(OBJECT_SELF, \"MG_N\") + \"=\" + \
                 IntToString(d.iAttackNumber) + \",\" + IntToString(d.iWeaponAttackType) + \",\" + \
                 IntToString(d.iToHitModifier) + \",\" + IntToString(d.iAttackType) + \",\" + \
                 IntToString(d.iAttackResult) + \",\" + IntToString(d.iToHitRoll) + \",\" + \
                 IntToString(d.iBase) + \",\" + IntToString(d.iSlash) + \",\" + IntToString(d.iPierce) + \",\" + \
                 IntToString(d.iBludgeoning) + \",\" + IntToString(d.iMagical) + \",\" + \
                 IntToString(GetObjectSeen(d.oTarget, OBJECT_SELF)) + \",\" + \
                 IntToString(NWNX_Creature_GetIsFlanking(OBJECT_SELF, d.oTarget)));\n}\n";
    std::fs::write(user.join("mg_atk.nss"), event).unwrap();
    let out = std::process::Command::new(&compiler)
        .current_dir(&user)
        .args(["-o", "mg_atk.ncs", "mg_atk.nss"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let mut extra = vec![(
        ResKey::new(r("mg_atk"), ResType::NCS),
        std::fs::read(user.join("mg_atk.ncs")).unwrap(),
    )];
    let mut names = Vec::new();
    for (i, (name, utc)) in creatures.iter().enumerate() {
        let resref = r(&format!("mgf_c{i}"));
        let mut utc = without_scripts(utc.clone());
        utc.set("TemplateResRef", Value::resref(resref));
        let mut g = Gff::new(*b"UTC ");
        g.root = utc;
        extra.push((ResKey::new(resref, ResType::UTC), g.to_bytes().unwrap()));
        names.push((name.clone(), resref));
    }
    for (resref, uti) in &items {
        let mut g = Gff::new(*b"UTI ");
        g.root = uti.clone();
        extra.push((ResKey::new(*resref, ResType::UTI), g.to_bytes().unwrap()));
    }
    // Each creature fights its own target, a few meters from the others.
    let versus = names[0].1;
    let mut script = format!(
        "#include \"nwnx_damage\"\n\
         void F(string r, string n, int i)\n{{\n    \
         location s = GetStartingLocation();\n    \
         vector v = GetPositionFromLocation(s) + Vector(IntToFloat(i % 4) * 5.0, IntToFloat(i / 4) * 5.0, 0.0);\n    \
         object a = GetAreaFromLocation(s);\n    \
         object t = CreateObject(OBJECT_TYPE_CREATURE, \"{versus}\", Location(a, v, 0.0));\n    \
         SetImmortal(t, TRUE);\n    \
         ChangeToStandardFaction(t, STANDARD_FACTION_COMMONER);\n    \
         object o = CreateObject(OBJECT_TYPE_CREATURE, r, Location(a, v + Vector(1.5, 0.0, 0.0), 180.0));\n    \
         SetLocalString(o, \"MG_N\", n);\n    \
         ChangeToStandardFaction(o, STANDARD_FACTION_HOSTILE);\n    \
         AssignCommand(o, ActionAttack(t));\n}}\n\
         void main()\n{{\n    NWNX_Damage_SetAttackEventScript(\"mg_atk\");\n"
    );
    for (i, (name, resref)) in names.iter().enumerate().skip(1) {
        script += &format!("    F(\"{resref}\", \"{name}\", {i});\n");
    }
    script += "    DelayCommand(25.0, WriteTimestampedLogEntry(\"MG_DONE\"));\n}\n";
    let module = "mg_fight";
    probe_module(&root, &user, module, &script, &[], &extra);
    let log = run_with_nwnx(&root, &user, module, &home, Duration::from_secs(300));
    std::fs::write(dir.join("fight.log"), &log).unwrap();

    // What each made: its attacks' modifiers by kind. Two are of the
    // moment, not the creature, measured: an attacker that does not see
    // its target yet (as it comes up to it) attacks 4 lower, and one that
    // flanks it (another attacker on its other side) 2 higher; each
    // attack's is taken back to the creature's. The round's attacks are
    // counted from its second (its first may begin on the way). An attack
    // of opportunity takes one of the round's places (its bonus aside).
    // An "unarmed extra" (type 8) was seen only in a round with an attack
    // of opportunity (not in every such round): the test holds it to
    // that. Each hit's damage is held to the hand's dice and bonus, times
    // its multiplier on a critical hit.
    let mut seen: HashMap<String, std::collections::BTreeSet<(&str, i32)>> = HashMap::new();
    let mut rounds: HashMap<String, usize> = HashMap::new();
    let mut raw: HashMap<String, Vec<Vec<i32>>> = HashMap::new();
    let mut most: HashMap<String, usize> = HashMap::new();
    // (Rounds with an attack of opportunity, with an unarmed extra; hits:
    // kind, result and damage.)
    let mut opportunity = std::collections::HashSet::new();
    let mut unarmed_extra = Vec::new();
    let mut hits: HashMap<String, Vec<(i32, i32, i32)>> = HashMap::new();
    let (mut unseen, mut flanking) = (0, 0);
    for l in log.lines() {
        let Some(at) = l.find("MG_A ") else { continue };
        let Some((name, v)) = l[at + 5..].trim().split_once('=') else { continue };
        // (Number in the round, kind, to-hit modifier, attack type.)
        let v: Vec<i32> = v.split(',').filter_map(|n| n.trim().parse().ok()).collect();
        raw.entry(name.to_string()).or_default().push(v.clone());
        let [number, kind, modifier, special, _, _, _, _, _, _, _, sees, flanks] = v[..] else {
            continue;
        };
        let round = rounds.entry(name.to_string()).or_default();
        *round += usize::from(number == 1);
        if special == 65002 {
            opportunity.insert((name.to_string(), *round));
        }
        if kind == 8 {
            unarmed_extra.push((name.to_string(), *round));
        }
        // (Hit, critical hit, automatic hit: the damage, its kinds added.)
        if let [_, _, _, _, result @ (1 | 3 | 7), _, ref rest @ ..] = v[..] {
            let damage = &rest[..rest.len().min(5)];
            hits.entry(name.to_string()).or_default().push((
                kind,
                result,
                damage.iter().filter(|&&d| d > 0).sum(),
            ));
        }
        if kind == 8 {
            continue;
        }
        // An attack of opportunity takes one of the round's places.
        if *round >= 2 {
            let m = most.entry(name.to_string()).or_default();
            *m = (*m).max(number as usize);
        }
        if special != 0 {
            continue;
        }
        unseen += usize::from(sees == 0);
        flanking += usize::from(flanks != 0);
        let modifier = modifier + if sees == 0 { 4 } else { 0 } - if flanks != 0 { 2 } else { 0 };
        let kind = match kind {
            1 => "main hand",
            2 => "off hand",
            3..=5 => "creature weapon",
            7 => "unarmed",
            6 => "extra",
            _ => "other",
        };
        seen.entry(name.to_string()).or_default().insert((kind, modifier));
    }
    let read = |resref: ResRef| -> Option<Struct> {
        if let Some((_, s)) = items.iter().find(|(r, _)| *r == resref) {
            return Some(s.clone());
        }
        Some(Gff::read(&game.resman.get(&ResKey::new(resref, ResType::UTI)).ok()?).ok()?.root)
    };
    let mut wrong = Vec::new();
    for (name, utc) in creatures.iter().skip(1) {
        let c = game.combat(utc, &read);
        let mut ours = std::collections::BTreeSet::new();
        for h in &c.hands {
            let kind = match h.kind {
                HandKind::MainHand | HandKind::Ranged => "main hand",
                HandKind::OffHand => "off hand",
                HandKind::CreatureWeapon => "creature weapon",
                HandKind::Unarmed => "unarmed",
            };
            for (i, &a) in h.attacks.iter().enumerate() {
                ours.insert((if i < h.extra { "extra" } else { kind }, a));
            }
        }
        let theirs = seen.remove(name).unwrap_or_default();
        // (An attack of opportunity takes the place of one of the round's,
        // so each of ours need not be seen; the round's attacks are
        // counted instead.)
        let count: usize = c
            .hands
            .iter()
            .filter(|h| h.kind != HandKind::CreatureWeapon)
            .chain(c.hands.iter().find(|h| h.kind == HandKind::CreatureWeapon))
            .map(|h| h.attacks.len())
            .sum();
        let most = most.get(name).copied().unwrap_or(0);
        let lone = unarmed_extra.iter().filter(|r| r.0 == *name && !opportunity.contains(*r));
        let lone = lone.count();
        // Each hit's damage, against the hands it may be of.
        let hands_of = |kind: i32| -> Vec<&Hand> {
            c.hands
                .iter()
                .filter(|h| match kind {
                    1 => matches!(h.kind, HandKind::MainHand | HandKind::Ranged),
                    2 => h.kind == HandKind::OffHand,
                    3..=5 => h.kind == HandKind::CreatureWeapon,
                    7 | 8 => h.kind == HandKind::Unarmed,
                    _ => true,
                })
                .take(if kind == 6 { 1 } else { usize::MAX })
                .collect()
        };
        let off: Vec<_> = hits
            .get(name)
            .into_iter()
            .flatten()
            .filter(|&&(kind, result, total)| {
                !hands_of(kind).iter().any(|h| {
                    let (lo, hi) =
                        damage_range(&h.damage, if result == 3 { h.damage.multiplier } else { 1 });
                    total >= lo && total <= hi
                })
            })
            .collect();
        if !theirs.is_subset(&ours) || most != count || lone > 0 || !off.is_empty() {
            let made = raw.get(name).map(|v| format!("{v:?}")).unwrap_or_default();
            let damage: Vec<String> = c.hands.iter().map(|h| h.damage.text()).collect();
            wrong.push(format!(
                "{name}: the engine's {theirs:?} ({most} a round), ours {ours:?} ({count}); \
                 {lone} unarmed extra without an attack of opportunity; hits off our damage \
                 {damage:?} (kind, result, damage): {off:?}; made {made}"
            ));
        }
    }
    let hit: usize = hits.values().map(Vec::len).sum();
    eprintln!(
        "{} creatures fought ({hit} hits; {unseen} attacks not seeing the target, {flanking} \
         flanking), {} differ",
        creatures.len() - 1,
        wrong.len()
    );
    assert!(wrong.is_empty(), "{} differ:\n{}", wrong.len(), wrong.join("\n"));
}
