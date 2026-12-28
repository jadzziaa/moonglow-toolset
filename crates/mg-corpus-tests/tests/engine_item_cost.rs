//! Compare `GameData::item_cost` with `GetGoldPieceValue` in a private
//! `nwserver`. Sweep stock blueprints and always include the charge and
//! property order probes in the same module.

use std::collections::HashMap;
use std::time::Duration;

use mg_core::{ResRef, ResType};
use mg_gff::{Gff, Struct, Value};
use mg_resman::{GameInstall, ResKey};
use mg_testkit::engine::{run_server, server_binary};
use mg_testkit::{corpus, oracle_tool, scratch_dir};

use crate::common;
use common::probe_module;

/// Items per delayed chunk, each its own script run (the instruction limit).
const CHUNK: usize = 150;

/// The engine's value of each item: (as created, after re-identifying,
/// stack size, charges), by resref.
fn engine_values(
    root: &std::path::Path,
    resrefs: &[String],
    extra: &[(ResKey, Vec<u8>)],
) -> HashMap<String, [i64; 4]> {
    let dir = scratch_dir("engine_item_cost");
    let mut script = String::from(
        "void Probe(string r)\n{\n\
         \x20   object o = CreateObject(OBJECT_TYPE_ITEM, r, GetStartingLocation());\n\
         \x20   if (!GetIsObjectValid(o)) { WriteTimestampedLogEntry(\"MG_COST \" + r + \" invalid\"); return; }\n\
         \x20   int v0 = GetGoldPieceValue(o);\n\
         \x20   SetIdentified(o, FALSE);\n\
         \x20   SetIdentified(o, TRUE);\n\
         \x20   int v1 = GetGoldPieceValue(o);\n\
         \x20   WriteTimestampedLogEntry(\"MG_COST \" + r + \" \" + IntToString(v0) + \" \" + IntToString(v1)\n\
         \x20       + \" \" + IntToString(GetItemStackSize(o)) + \" \" + IntToString(GetItemCharges(o)));\n\
         \x20   DestroyObject(o);\n}\n",
    );
    let chunks: Vec<_> = resrefs.chunks(CHUNK).collect();
    for (i, chunk) in chunks.iter().enumerate() {
        script += &format!("void Chunk{i}()\n{{\n");
        for r in *chunk {
            script += &format!("    Probe(\"{r}\");\n");
        }
        script += "}\n";
    }
    script += "void Done() { WriteTimestampedLogEntry(\"MG_DONE\"); }\n";
    script += "void main()\n{\n";
    for i in 0..chunks.len() {
        script += &format!("    DelayCommand({}.0, Chunk{i}());\n", i + 1);
    }
    script += &format!("    DelayCommand({}.0, Done());\n}}\n", chunks.len() + 2);
    probe_module(root, &dir, "mg_cost", &script, &[], extra);
    let timeout = Duration::from_secs(60 + chunks.len() as u64 * 2);
    let run = run_server(root, &dir, "mg_cost", "MG_DONE", timeout).unwrap();
    assert!(
        run.finished,
        "server did not finish; log tail:\n{}",
        &run.log[run.log.len().saturating_sub(3000)..]
    );
    run.values("MG_COST")
        .into_iter()
        .filter_map(|v| {
            let mut it = v.split_whitespace();
            let r = it.next()?.to_string();
            let n: Vec<i64> = it.filter_map(|x| x.parse().ok()).collect();
            Some((r, n.try_into().ok()?))
        })
        .collect()
}

/// Set Charges in the blueprint before creation. A stale Cost makes a
/// cached value distinguishable from the engine's calculation.
fn spell_item(name: &str, base: i32, charges: u8, row: u16, spells: &[u16]) -> (String, Gff) {
    let mut g = Gff::new(*b"UTI ");
    g.root.set("TemplateResRef", Value::resref(ResRef::from_str(name).unwrap()));
    g.root.set("BaseItem", Value::Int(base));
    g.root.set("Charges", Value::Byte(charges));
    g.root.set("StackSize", Value::Word(1));
    g.root.set("Identified", Value::Byte(1));
    g.root.set("AddCost", Value::Dword(0));
    g.root.set("Cost", Value::Dword(1234));
    let mut properties = Vec::new();
    for &spell in spells {
        let mut p = Struct::new(0);
        p.set("PropertyName", Value::Word(15));
        p.set("Subtype", Value::Word(spell));
        p.set("CostTable", Value::Byte(3));
        p.set("CostValue", Value::Word(row));
        p.set("Param1", Value::Byte(255));
        p.set("Param1Value", Value::Byte(0));
        p.set("ChanceAppear", Value::Byte(100));
        properties.push(p);
    }
    g.root.set("PropertiesList", Value::List(properties));
    (name.to_owned(), g)
}

fn synthetic() -> Vec<(String, Gff)> {
    // Aid on a short sword, a small miscellaneous item and a magic wand.
    // The three bases separate the multiplier, the 1 gp floor and base cost.
    let mut out = Vec::new();
    for base in [0, 24, 46] {
        for row in 1..=13 {
            for charges in [0, 1, 10, 50] {
                let name = format!("mg_aid{base}_{row}_{charges}");
                out.push(spell_item(&name, base, charges, row, &[1]));
            }
        }
    }
    // Acid Fog exposes single-precision rounding. A new high leaves the
    // second slot alone, even when Aid already holds it after Animate Dead.
    out.push(spell_item("mg_fog", 24, 20, 4, &[0]));
    out.push(spell_item("mg_three_fog", 24, 20, 4, &[0, 0, 0]));
    out.push(spell_item("mg_aid_fog", 24, 50, 6, &[1, 0]));
    out.push(spell_item("mg_fog_aid", 24, 50, 6, &[0, 1]));
    out.push(spell_item("mg_dead_aid_fog", 24, 50, 6, &[2, 1, 0]));
    out
}

#[test]
fn item_costs_match_the_engine() {
    let root = corpus!();
    if server_binary(&root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return;
    }
    let _ = oracle_tool!("nwn_script_comp");
    let gd = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let mut items: Vec<(String, Gff)> = gd
        .resman
        .list(ResType::UTI)
        .iter()
        .filter_map(|r| {
            let data = gd.resman.get(&ResKey::new(*r, ResType::UTI)).ok()?;
            Some((r.to_string(), Gff::read(&data).ok()?))
        })
        .collect();
    items.sort_by(|a, b| a.0.cmp(&b.0));
    let items = mg_testkit::sweep(items, 8);
    let synth = synthetic();
    let extra: Vec<_> = synth
        .iter()
        .map(|(name, g)| (ResKey::parse(name, ResType::UTI).unwrap(), g.to_bytes().unwrap()))
        .collect();
    let names: Vec<String> = items.iter().chain(&synth).map(|(r, _)| r.clone()).collect();
    let engine = engine_values(&root, &names, &extra);

    let base_items = gd.table("baseitems").unwrap();
    // Creature weapons and hides (equipped only in creature slots).
    let creature_item = |base: u32| {
        let slots = base_items.get_int(base as usize, "EquipableSlots").unwrap_or(0);
        slots != 0 && slots & !0x3_C000 == 0
    };
    let mut failures = Vec::new();
    for (r, g) in &synth {
        let value = mg_rules::ItemValue::from_gff(&g.root);
        let shown = i64::from(gd.item_cost(&value)).max(1);
        let expected = [shown, shown, 1, i64::from(value.charges)];
        if engine.get(r) != Some(&expected) {
            failures.push(format!("{r}: expected {expected:?}, engine {:?}", engine.get(r)));
        }
    }
    for (r, g) in &items {
        let Some(&[created, identified, _, _]) = engine.get(r) else {
            failures.push(format!("{r}: not logged by the engine"));
            continue;
        };
        let value = mg_rules::ItemValue::from_gff(&g.root);
        let ours = i64::from(gd.item_cost(&value));
        let plot = g.root.integer("Plot").unwrap_or(0) != 0;
        // The engine's gold value: 0 for plot and creature items, else at
        // least 1 (gold pieces themselves are worth nothing).
        let shown = if plot || creature_item(value.base_item) {
            0
        } else if ours == 0 && value.base_item != 76 {
            1
        } else {
            ours
        };
        if shown != identified || (g.root.integer("Identified") == Some(1) && shown != created) {
            failures
                .push(format!("{r}: expected {shown}, created {created}, identified {identified}"));
        }
    }
    eprintln!("compared {} stock items and {} spell probes", items.len(), synth.len());
    assert!(failures.is_empty(), "{} mismatches:\n{}", failures.len(), failures.join("\n"));
}
