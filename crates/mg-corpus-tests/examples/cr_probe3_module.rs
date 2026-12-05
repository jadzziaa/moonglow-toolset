//! Writes a module of creature blueprints for Aurora's Build (Compile ›
//! Creature CR) to rate, for the terms the plain probes of
//! `cr_probe2_module.rs` leave out: epic levels, undead, many feats, special
//! abilities with several classes, a level list's hit dice, gear, and every
//! stock creature blueprint of the game:
//! `cargo run -p mg-corpus-tests --example cr_probe3_module OUT.mod > probes.tsv`
//! (`compare BUILT.mod` prints Aurora's rating of each and Moonglow's;
//! `survey` instead prints every stock blueprint's stored rating and
//! Moonglow's). The TSV on stdout says what each probe is (name, factor,
//! value); the stock blueprints keep their names. A second argument, stock
//! blueprints' names separated by commas, adds each of them with its hit
//! points swept (a tenth to three times its own); `ablate=NAMES`, each
//! with one term taken out at a time instead.
use mg_core::{Gender, Language, LocString, ResRef, ResType};
use mg_gff::{Gff, Struct, Value};
use mg_module::ModuleLocation;
use mg_module::new::{AreaSpec, add_area, new_module};
use mg_resman::{GameInstall, ResKey};
use mg_rules::{CreatureSheet, GameData};
use std::rc::Rc;

type Edit = Rc<dyn Fn(&mut Struct)>;

fn classes(r: &mut Struct, list: &[(i32, i16)]) {
    let list: Vec<Struct> = list
        .iter()
        .map(|(c, l)| {
            let mut s = Struct::new(2);
            s.set("Class", Value::Int(*c));
            s.set("ClassLevel", Value::Short(*l));
            s
        })
        .collect();
    r.set("ClassList", Value::List(list));
}

fn hp(r: &mut Struct, hp: i16) {
    r.set("HitPoints", Value::Short(hp));
    r.set("CurrentHitPoints", Value::Short(hp));
    r.set("MaxHitPoints", Value::Short(hp));
}

fn feats(r: &mut Struct, list: &[u16]) {
    let list = list
        .iter()
        .map(|&f| {
            let mut s = Struct::new(1);
            s.set("Feat", Value::Word(f));
            s
        })
        .collect();
    r.set("FeatList", Value::List(list));
}

fn specials(r: &mut Struct, n: usize) {
    let list = (0..n)
        .map(|i| {
            let mut s = Struct::new(4);
            s.set("Spell", Value::Word([58, 25, 88, 100, 22, 31, 59, 130, 150, 11][i % 10]));
            s.set("SpellCasterLevel", Value::Byte(5));
            s.set("SpellFlags", Value::Byte(1));
            s
        })
        .collect();
    r.set("SpecAbilityList", Value::List(list));
}

fn main() {
    let out = std::env::args().nth(1).expect("output module or `survey`");
    let root = mg_testkit::nwn_root().expect("game");
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let item = |r: ResRef| {
        let data = game.resman.get(&ResKey::new(r, ResType::UTI)).ok()?;
        Gff::read(&data).ok().map(|g| g.root)
    };
    let stock: Vec<(ResRef, Gff)> = game
        .resman
        .list(ResType::UTC)
        .into_iter()
        .filter_map(|r| {
            let data = game.resman.get(&ResKey::new(r, ResType::UTC)).ok()?;
            Some((r, Gff::read(&data).ok()?))
        })
        .collect();
    let level =
        |g: &Gff| -> u32 { CreatureSheet::from_gff(&g.root).classes.iter().map(|c| c.1).sum() };
    if out == "tables" {
        // The 2DAs whose names begin with the given prefix.
        let prefix = std::env::args().nth(2).unwrap_or_default();
        for r in game.resman.list(ResType::TWODA) {
            if r.to_string().starts_with(&prefix) {
                println!("{r}");
            }
        }
        return;
    }
    if out == "compare" {
        // A module Aurora built: each blueprint's rating, Aurora's and
        // Moonglow's, and Moonglow's value before rounding.
        let path = std::env::args().nth(2).expect("built module");
        let capture = mg_module::Module::open(std::path::Path::new(&path)).unwrap();
        for key in capture.keys_of(ResType::UTC) {
            let g = capture.gff(key).unwrap().unwrap();
            let mut sheet = CreatureSheet::from_gff(&g.root);
            let item = |r: ResRef| {
                mg_module::gff_root(Some(&capture), &game, &ResKey::new(r, ResType::UTI))
            };
            sheet.gear_value = game.gear_value(&g.root, &item);
            let c = game.challenge(&sheet);
            let theirs = g.root.float("ChallengeRating").unwrap_or(-1.0);
            println!("{key}\t{theirs}\t{}\t{}", c.rating, c.calculated);
        }
        return;
    }
    if out == "survey" {
        for (r, g) in &stock {
            let mut sheet = CreatureSheet::from_gff(&g.root);
            sheet.gear_value = game.gear_value(&g.root, &item);
            let c = game.challenge(&sheet);
            println!(
                "{r}\t{}\t{}\t{:?}\t{}\t{}\t{}\t{}\t{}",
                sheet.race,
                level(g),
                sheet.classes,
                g.root.float("ChallengeRating").unwrap_or(-1.0),
                c.rating,
                c.calculated,
                sheet.gear_value,
                g.root.list("LvlStatList").map_or(0, <[Struct]>::len),
            );
        }
        return;
    }

    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "CR Probe 3", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "A".into(),
        tileset: ResRef::from_str("tic01").unwrap(),
        width: 2,
        height: 2,
    };
    add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let put = |m: &mut mg_module::Module, name: &str, g: &mut Gff| {
        let r = &mut g.root;
        r.set("TemplateResRef", Value::resref(ResRef::from_str(name).unwrap()));
        r.set("ChallengeRating", Value::Float(42.0));
        r.set("PaletteID", Value::Byte(45));
        m.set_gff(ResKey::parse(name, ResType::UTC).unwrap(), g).unwrap();
    };

    // (`MG_PROBES_ONLY` set: only the swept or ablated blueprints.)
    let only = std::env::var_os("MG_PROBES_ONLY").is_some();
    // Every stock blueprint as it is; with `pick=NAMES`, only those, and
    // no probes (a small module to open them in Creature Properties).
    let pick: Option<Vec<String>> = std::env::args()
        .nth(2)
        .and_then(|a| a.strip_prefix("pick=").map(|p| p.split(',').map(str::to_owned).collect()));
    for (r, g) in &stock {
        if only || pick.as_ref().is_some_and(|p| !p.contains(&r.to_string())) {
            continue;
        }
        let mut g = g.clone();
        put(&mut m, &r.to_string(), &mut g);
    }

    let base = Gff::read(
        &game
            .resman
            .get(&ResKey::new(ResRef::from_str("nw_bandit001").unwrap(), ResType::UTC))
            .unwrap(),
    )
    .unwrap();
    let feat_2da = game.table("feat").unwrap();
    let feat_cr = |cr: &str| -> Vec<u16> {
        (0..feat_2da.len())
            .filter(|&r| feat_2da.get(r, "CRValue").is_some_and(|v| v.trim() == cr))
            .map(|r| r as u16)
            .collect()
    };
    let f1 = feat_cr("1");
    let epic: Vec<u16> = (0..feat_2da.len())
        .filter(|&r| feat_2da.get(r, "LABEL").is_some_and(|l| l.starts_with("FEAT_EPIC")))
        .map(|r| r as u16)
        .collect();

    let mut probes: Vec<(String, Edit)> = Vec::new();
    macro_rules! add {
        ($what:expr, $e:expr $(,)?) => {
            probes.push(($what, $e))
        };
    }

    // Undead class (d12) as an undead, epic levels, hit points swept.
    for (race, label) in [(24u8, "undead"), (6, "human")] {
        for l in [1i16, 5, 10, 15, 20, 21, 25, 30, 35, 40] {
            let top = 13 * l + 10;
            let step = (top / 40).max(1);
            for h in (1..=top).step_by(step as usize) {
                add!(
                    format!("{label}_d12\t{l} {h}"),
                    Rc::new(move |r| {
                        r.set("Race", Value::Byte(race));
                        classes(r, &[(19, l)]);
                        hp(r, h);
                    }),
                );
            }
        }
    }
    // Fighter at epic levels as an undead, 10 hit points a level.
    for l in 21..=40i16 {
        add!(
            format!("undead_fighter\t{l}"),
            Rc::new(move |r| {
                r.set("Race", Value::Byte(24));
                classes(r, &[(4, l)]);
                hp(r, 10 * l);
            }),
        );
    }
    // A level list (LvlStatList) with larger hit dice than the class's.
    for die in [4u8, 10, 12, 20] {
        for h in (1..=90i16).step_by(2) {
            add!(
                format!("lvlstat_d{die}\t{h}"),
                Rc::new(move |r| {
                    hp(r, h);
                    let list = (0..5)
                        .map(|_| {
                            let mut s = Struct::new(0);
                            s.set("LvlStatClass", Value::Byte(4));
                            s.set("LvlStatHitDie", Value::Byte(die));
                            s.set("FeatList", Value::List(Vec::new()));
                            s.set("SkillList", Value::List(Vec::new()));
                            s.set("SkillPoints", Value::Short(0));
                            s
                        })
                        .collect();
                    r.set("LvlStatList", Value::List(list));
                }),
            );
        }
    }
    // Special abilities with one class and with several.
    for (label, list) in [
        ("u10", vec![(19, 10)]),
        ("u5w5", vec![(19, 5), (10, 5)]),
        ("w5u5", vec![(10, 5), (19, 5)]),
        ("f2r2b2", vec![(4, 2), (8, 2), (0, 2)]),
        ("u30", vec![(19, 30)]),
        ("u15w15", vec![(19, 15), (10, 15)]),
    ] {
        for n in [1usize, 2, 3, 5, 8, 12, 20, 30] {
            let list = list.clone();
            add!(
                format!("specials_{label}\t{n}"),
                Rc::new(move |r| {
                    classes(r, &list);
                    hp(r, 25);
                    specials(r, n);
                }),
            );
        }
    }
    // Many feats at epic levels: CRValue 1, and the epic feats.
    for l in [5i16, 30] {
        for n in [10usize, 20, 30, 40, 60, 80] {
            let f: Vec<u16> = f1.iter().cycle().take(n).copied().collect();
            add!(
                format!("feats1_l{l}\t{n}"),
                Rc::new(move |r| {
                    classes(r, &[(4, l)]);
                    hp(r, 10 * l);
                    feats(r, &f);
                }),
            );
        }
        for n in [5usize, 10, 20, 40, 80, epic.len()] {
            let f: Vec<u16> = epic.iter().take(n).copied().collect();
            add!(
                format!("feats_epic_l{l}\t{n}"),
                Rc::new(move |r| {
                    classes(r, &[(4, l)]);
                    hp(r, 10 * l);
                    feats(r, &f);
                }),
            );
        }
    }
    // Saves past level 20, single classes and two, bonuses.
    for (label, list) in [
        ("w25", vec![(10, 25)]),
        ("m30", vec![(5, 30)]),
        ("f15w15", vec![(4, 15), (10, 15)]),
        ("u20f20", vec![(19, 20), (4, 20)]),
    ] {
        for b in [0i16, 5, 20] {
            let list = list.clone();
            add!(
                format!("saves_{label}\t{b}"),
                Rc::new(move |r| {
                    classes(r, &list);
                    hp(r, 200);
                    r.set("fortbonus", Value::Short(b));
                    r.set("willbonus", Value::Short(b));
                }),
            );
        }
    }
    // Hit points of the stock undead and epic creatures, swept (where the
    // rating steps shows how far apart the rest of the terms are).
    // Creature templates (TemplateList, crtemplates.2da): a wizard with
    // each, two, and a fighter with the lich's.
    let template = |r: &mut Struct, ids: &[u16]| {
        let list = ids
            .iter()
            .map(|&t| {
                let mut s = Struct::new(5);
                s.set("TemplateID", Value::Word(t));
                s
            })
            .collect();
        r.set("TemplateList", Value::List(list));
    };
    for t in 0..=11u16 {
        add!(
            format!("focus_template\t{t}"),
            Rc::new(move |r| {
                classes(r, &[(10, 10)]);
                hp(r, 100);
                template(r, &[t]);
            })
        );
    }
    add!(
        "focus_template\tnone".into(),
        Rc::new(move |r| {
            classes(r, &[(10, 10)]);
            hp(r, 100);
        })
    );
    add!(
        "focus_template\t0,2".into(),
        Rc::new(move |r| {
            classes(r, &[(10, 10)]);
            hp(r, 100);
            template(r, &[0, 2]);
        })
    );
    add!(
        "focus_template\tfighter 2".into(),
        Rc::new(move |r| {
            classes(r, &[(4, 10)]);
            hp(r, 100);
            template(r, &[2]);
        })
    );
    // Templates at epic levels and with several classes, as an undead.
    for (label, list, t) in [
        ("w21_lich", vec![(10, 21)], vec![2u16]),
        ("w30_lich", vec![(10, 30)], vec![2]),
        ("w40_lich", vec![(10, 40)], vec![2]),
        ("w15u15_vampire", vec![(10, 15), (19, 15)], vec![3]),
        ("f20r10_paragon", vec![(4, 20), (8, 10)], vec![10]),
        ("s10f10_lich_fiend", vec![(9, 10), (4, 10)], vec![2, 4]),
    ] {
        for h in [20i16, 100, 250] {
            let (list, t) = (list.clone(), t.clone());
            add!(
                format!("template_epic_{label}\t{h}"),
                Rc::new(move |r| {
                    r.set("Race", Value::Byte(24));
                    classes(r, &list);
                    hp(r, h);
                    template(r, &t);
                })
            );
        }
    }
    // The alhoon (x2_mindflayer003): an aberration and sorcerer, with and
    // without its known spells, special abilities and template.
    if let Some((_, alhoon)) = stock.iter().find(|(r, _)| r.to_string() == "x2_mindflayer003") {
        let a = Rc::new(alhoon.root.clone());
        let known = |s: &mut Struct, keep: bool| {
            if let Some(list) = s.list_mut("ClassList") {
                for c in list {
                    for n in 0..10 {
                        let label = format!("KnownList{n}");
                        if !keep {
                            c.remove(&label);
                        }
                    }
                }
            }
        };
        type V = fn(&mut Struct, &dyn Fn(&mut Struct, bool));
        fn empty_lists(s: &mut Struct, memorized: bool) {
            if let Some(list) = s.list_mut("ClassList") {
                for c in list {
                    for n in 0..10 {
                        c.set(&format!("KnownList{n}"), Value::List(Vec::new()));
                        if memorized {
                            c.set(&format!("MemorizedList{n}"), Value::List(Vec::new()));
                        }
                    }
                }
            }
        }
        let variants: [(&str, V); 12] = [
            ("as_is", |_, _| {}),
            ("no_template", |s, _| s.set("TemplateList", Value::List(Vec::new()))),
            ("no_template_no_known", |s, k| {
                s.set("TemplateList", Value::List(Vec::new()));
                k(s, false);
            }),
            ("no_template_no_specials", |s, _| {
                s.set("TemplateList", Value::List(Vec::new()));
                s.set("SpecAbilityList", Value::List(Vec::new()));
            }),
            ("no_template_no_specials_no_known", |s, k| {
                s.set("TemplateList", Value::List(Vec::new()));
                s.set("SpecAbilityList", Value::List(Vec::new()));
                k(s, false);
            }),
            ("sorcerer_only", |s, _| {
                s.set("TemplateList", Value::List(Vec::new()));
                if let Some(list) = s.list_mut("ClassList") {
                    list.remove(0);
                }
            }),
            ("sorcerer_only_no_known", |s, k| {
                s.set("TemplateList", Value::List(Vec::new()));
                if let Some(list) = s.list_mut("ClassList") {
                    list.remove(0);
                }
                k(s, false);
            }),
            ("template_no_known", |s, k| k(s, false)),
            ("template_known_emptied", |s, _| empty_lists(s, false)),
            ("template_lists_emptied", |s, _| empty_lists(s, true)),
            ("lists_emptied", |s, _| {
                s.set("TemplateList", Value::List(Vec::new()));
                empty_lists(s, true);
            }),
            ("sorcerer_first", |s, _| {
                s.set("TemplateList", Value::List(Vec::new()));
                if let Some(list) = s.list_mut("ClassList") {
                    list.swap(0, 1);
                }
            }),
        ];
        for (label, f) in variants {
            let a = a.clone();
            add!(
                format!("focus_alhoon\t{label}"),
                Rc::new(move |s| {
                    *s = (*a).clone();
                    f(s, &known);
                })
            );
        }
    }
    // Walk rates: each creaturespeed.2da row, and none (no field), on an
    // appearance that walks fast (a deer).
    // (Hit points 120, 150 and 175, for the speed to tell in the rating.)
    for (rate, h) in
        (0..=8i32).map(Some).chain([None]).flat_map(|r| [(r, 120i16), (r, 150), (r, 175)])
    {
        add!(
            format!("focus_walkrate\t{rate:?} {h}"),
            Rc::new(move |r| {
                hp(r, h);
                r.set("Appearance_Type", Value::Word(37));
                match rate {
                    Some(v) => r.set("WalkRate", Value::Int(v)),
                    None => {
                        r.remove("WalkRate");
                    }
                }
            })
        );
    }
    // Gear: the Black Blade of Disaster, and copies of it in the module
    // whose stored `Cost` (or properties, or `AddCost`) differ.
    for res in ["x2_it_wpblkblade", "crbb_cost1", "crbb_cost1m", "crbb_noprops", "crbb_addcost"] {
        add!(
            format!("focus_gear\t{res}"),
            Rc::new(move |r| {
                let mut e = Struct::new(0x10);
                e.set("EquippedRes", Value::resref(ResRef::from_str(res).unwrap()));
                r.set("Equip_ItemList", Value::List(vec![e]));
            })
        );
    }
    // (`MG_FOCUS=1`: only the probes named `focus_`, for Creature
    // Properties; `MG_FOCUS=PREFIX`: those named so.)
    if let Ok(prefix) = std::env::var("MG_FOCUS") {
        let prefix = if prefix == "1" { "focus_".to_owned() } else { prefix };
        probes.retain(|(w, _)| w.starts_with(&prefix));
    }
    if only {
        probes.clear();
    }
    let arg = std::env::args().nth(2).unwrap_or_default();
    let (ablate, arg) = match arg.strip_prefix("ablate=") {
        Some(rest) => (true, rest.to_owned()),
        None => (false, arg),
    };
    let sweep: Vec<String> = arg.split(',').filter(|a| !a.is_empty()).map(str::to_owned).collect();
    // Each of the named stock blueprints with one thing taken out, to see
    // which term holds a difference.
    type Strip = (&'static str, fn(&mut Struct));
    let strip: [Strip; 12] = [
        ("as_is", |_| {}),
        ("no_gear", |s| s.set("Equip_ItemList", Value::List(Vec::new()))),
        ("no_feats", |s| s.set("FeatList", Value::List(Vec::new()))),
        ("no_specials", |s| s.set("SpecAbilityList", Value::List(Vec::new()))),
        ("no_spells", |s| {
            if let Some(list) = s.list_mut("ClassList") {
                for c in list {
                    for n in 0..10 {
                        c.set(&format!("KnownList{n}"), Value::List(Vec::new()));
                        c.set(&format!("MemorizedList{n}"), Value::List(Vec::new()));
                    }
                }
            }
        }),
        ("no_save_bonus", |s| {
            for b in ["fortbonus", "refbonus", "willbonus"] {
                s.set(b, Value::Short(0));
            }
        }),
        ("human", |s| s.set("Race", Value::Byte(6))),
        ("no_adjust", |s| s.set("CRAdjust", Value::Int(0))),
        ("no_nac", |s| s.set("NaturalAC", Value::Byte(0))),
        ("abilities10", |s| {
            for a in ["Str", "Dex", "Con", "Int", "Wis", "Cha"] {
                s.set(a, Value::Byte(10));
            }
        }),
        ("human_look", |s| s.set("Appearance_Type", Value::Word(6))),
        ("no_lvlstat", |s| s.set("LvlStatList", Value::List(Vec::new()))),
    ];
    for (r, g) in stock.iter().filter(|(r, _)| ablate && sweep.contains(&r.to_string())) {
        let g = Rc::new(g.clone());
        for (label, f) in strip {
            let g = g.clone();
            add!(
                format!("ablate_{label}\t{r}"),
                Rc::new(move |s| {
                    *s = g.root.clone();
                    f(s);
                }),
            );
        }
    }
    let sweep = if ablate { Vec::new() } else { sweep };
    for (r, g) in &stock {
        if !sweep.contains(&r.to_string()) {
            continue;
        }
        let own = g.root.integer("HitPoints").unwrap_or(1).max(1) as i16;
        let g = Rc::new(g.clone());
        for k in 1..=30i16 {
            let h = (i32::from(own) * i32::from(k) / 10).clamp(1, 32000) as i16;
            let g = g.clone();
            add!(
                format!("stock_hp\t{r} {h}"),
                Rc::new(move |s| {
                    *s = g.root.clone();
                    hp(s, h);
                }),
            );
        }
    }

    if pick.is_some() && std::env::var_os("MG_FOCUS").is_none() {
        probes.clear();
    }
    for (i, (what, edit)) in probes.iter().enumerate() {
        let name = format!("e{i:04}");
        println!("{name}\t{what}");
        let mut g = base.clone();
        let r = &mut g.root;
        r.set(
            "FirstName",
            Value::LocString(LocString::from_text(Language::ENGLISH, Gender::Male, name.as_str())),
        );
        r.set("LastName", Value::LocString(LocString::default()));
        r.set("CRAdjust", Value::Int(0));
        for a in ["Str", "Dex", "Con", "Int", "Wis", "Cha"] {
            r.set(a, Value::Byte(10));
        }
        r.set("NaturalAC", Value::Byte(0));
        r.set("FeatList", Value::List(Vec::new()));
        r.set("SpecAbilityList", Value::List(Vec::new()));
        r.set("Equip_ItemList", Value::List(Vec::new()));
        r.set("ItemList", Value::List(Vec::new()));
        if let Some(skills) = r.list_mut("SkillList") {
            for s in skills {
                s.set("Rank", Value::Byte(0));
            }
        }
        classes(r, &[(4, 5)]);
        hp(r, 25);
        edit(r);
        r.set("Tag", Value::String(name.to_uppercase().into_bytes()));
        put(&mut m, &name, &mut g);
    }
    // The blade's copies (`focus_gear`).
    let blade = Gff::read(
        &game
            .resman
            .get(&ResKey::new(ResRef::from_str("x2_it_wpblkblade").unwrap(), ResType::UTI))
            .unwrap(),
    )
    .unwrap();
    for (res, edit) in [
        ("crbb_cost1", (|i: &mut Struct| i.set("Cost", Value::Dword(1))) as fn(&mut Struct)),
        ("crbb_cost1m", |i| i.set("Cost", Value::Dword(1_000_000))),
        ("crbb_noprops", |i| i.set("PropertiesList", Value::List(Vec::new()))),
        ("crbb_addcost", |i| i.set("AddCost", Value::Dword(500_000))),
    ] {
        let mut g = blade.clone();
        g.root.set("TemplateResRef", Value::resref(ResRef::from_str(res).unwrap()));
        g.root.set("Tag", Value::String(res.to_uppercase().into_bytes()));
        edit(&mut g.root);
        m.set_gff(ResKey::parse(res, ResType::UTI).unwrap(), &g).unwrap();
    }
    mg_module::palette::rebuild_custom_palettes(&mut m, &game).unwrap();
    m.save_as(&ModuleLocation::Archive(out.into())).unwrap();
}
