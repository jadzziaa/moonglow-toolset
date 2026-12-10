//! New Palette (the owner's T5) as Aurora reads it. The captures in
//! `newpal/` were made by `examples/new_palette_probe_module.rs` (it says
//! how): `nothing.mod`, a placeable palette from nothing (one category,
//! "Unsorted", 0, the module's chest and barrel moved into it), and
//! `file.mod`, a palette from a skeleton file (`village.itp`: "Village
//! Props", 40, and the game's Containers & Switches, 6; the barrel moved
//! to Village Props), both made and saved by Moonglow, with a hak
//! placeable in 6 (`mgnewpal.hak`) and a hidden one (255). Aurora opened
//! each and showed the Custom tab (`<name>-tree.png`), saved it as it is
//! (`<name>-saveas.mod`), then did Refresh Palette and saved
//! (`<name>-refresh.png`, `<name>-refresh.mod`).
//!
//! Seen (89.8193.37, 2026-12-07): both trees as Moonglow made them, the
//! skeleton written back byte for byte, every entry kept by a plain save
//! and the same entries made by Refresh Palette (the hak's crate in 6 of
//! the file's palette, nothing of the hak in the palette from nothing,
//! the hidden one in neither). Aurora orders the categories by name and
//! writes a category's `NAME` before its `ID`; Moonglow keeps the order
//! the module's skeleton has (`custom_palette_in`), as for any skeleton
//! of the module's.

use std::collections::BTreeMap;

use mg_core::ResType;
use mg_gff::{Gff, Struct};
use mg_module::Module;
use mg_module::palette::{BlueprintKind, rebuild_custom_palette};
use mg_resman::{ErfContainer, GameInstall, LayerClass, priority};
use mg_rules::GameData;
use mg_testkit::{aurora_capture, corpus};

const KIND: BlueprintKind = BlueprintKind::Placeable;

/// The game, with the probe's hak.
fn game(root: &std::path::Path, hak: &std::path::Path) -> GameData {
    let mut game = crate::shared_game::open_install(&GameInstall::new(root, None, "en"));
    let hak = ErfContainer::open(hak).unwrap();
    game.resman.add(priority::HAK_USER, "mgnewpal", LayerClass::Erf, hak);
    game
}

/// A custom palette's categories by id, each with its name's fields and
/// its entries (each with its fields, in order): what Aurora and Moonglow
/// must agree on, whatever order the categories and fields are in.
fn by_category(g: &Gff) -> BTreeMap<u8, (Vec<String>, Vec<Vec<String>>)> {
    fn fields(s: &Struct) -> Vec<String> {
        let mut out: Vec<String> = s
            .fields
            .iter()
            .filter(|f| f.label.as_bytes() != b"LIST")
            .map(|f| format!("{} {:?}", f.label.to_string_lossy(), f.value))
            .collect();
        out.sort();
        out
    }
    fn walk(list: &[Struct], out: &mut BTreeMap<u8, (Vec<String>, Vec<Vec<String>>)>) {
        for n in list.iter().filter(|n| n.resref("RESREF").is_none()) {
            let children = n.list("LIST").unwrap_or(&[]);
            if let Some(id) = n.integer("ID").and_then(|i| u8::try_from(i).ok()) {
                let entries = children.iter().filter(|c| c.resref("RESREF").is_some());
                out.insert(id, (fields(n), entries.map(fields).collect()));
            }
            walk(children, out);
        }
    }
    let mut out = BTreeMap::new();
    walk(g.root.list("MAIN").unwrap_or(&[]), &mut out);
    out
}

fn palcus(m: &Module) -> Gff {
    m.gff(&KIND.custom_key()).unwrap().unwrap()
}

fn check(name: &str, ours: &str, saveas: &str, refresh: &str) {
    let root = corpus!();
    let ours = Module::open(&aurora_capture!(ours)).unwrap();
    let saveas = Module::open(&aurora_capture!(saveas)).unwrap();
    let refresh = Module::open(&aurora_capture!(refresh)).unwrap();
    let game = game(&root, &aurora_capture!("newpal/mgnewpal.hak"));
    for (what, aurora) in [("saved", &saveas), ("refreshed", &refresh)] {
        // The skeleton, written back as Moonglow made it.
        let key = KIND.skeleton_key();
        assert_eq!(aurora.get(&key), ours.get(&key), "{name} {what}: the skeleton, byte for byte");
        // The blueprints, in the categories Moonglow moved them to.
        for k in ours.keys_of(ResType::UTP) {
            let id = |m: &Module| m.gff(k).unwrap().unwrap().root.integer("PaletteID");
            assert_eq!(id(aurora), id(&ours), "{name} {what}: {k}'s category");
        }
    }
    // A plain save keeps every entry Moonglow wrote.
    assert_eq!(by_category(&palcus(&saveas)), by_category(&palcus(&ours)), "{name}: saved");
    // Refresh Palette makes what Moonglow's save made, and Build makes.
    assert_eq!(by_category(&palcus(&refresh)), by_category(&palcus(&ours)), "{name}: refreshed");
    let built = rebuild_custom_palette(&ours, &game, KIND).unwrap();
    assert_eq!(by_category(&palcus(&refresh)), by_category(&built), "{name}: built");
}

/// From nothing: one category, Unsorted, with the module's chest and
/// barrel; nothing of the hak (its crate is in 6, which it lacks); the
/// hidden one in none.
#[test]
fn a_palette_from_nothing_reads_in_aurora_as_moonglow_made_it() {
    check(
        "nothing",
        "newpal/nothing.mod",
        "newpal/nothing-saveas.mod",
        "newpal/nothing-refresh.mod",
    );
    let ours = Module::open(&aurora_capture!("newpal/nothing.mod")).unwrap();
    let cats = by_category(&palcus(&ours));
    assert_eq!(cats.keys().copied().collect::<Vec<_>>(), vec![0]);
    let main = palcus(&ours).root.list("MAIN").unwrap().to_vec();
    let listed: Vec<String> = (main[0].list("LIST").unwrap().iter())
        .filter_map(|e| e.resref("RESREF").map(|r| r.to_string()))
        .collect();
    assert_eq!(listed, ["np_barrel", "np_chest"]);
}

/// From a file: its two categories, the barrel moved to Village Props,
/// the chest left in Containers & Switches beside the hak's crate.
#[test]
fn a_palette_from_a_file_reads_in_aurora_as_moonglow_made_it() {
    check("file", "newpal/file.mod", "newpal/file-saveas.mod", "newpal/file-refresh.mod");
    let ours = Module::open(&aurora_capture!("newpal/file.mod")).unwrap();
    let village = std::fs::read(aurora_capture!("newpal/village.itp")).unwrap();
    assert_eq!(ours.get(&KIND.skeleton_key()), Some(&village[..]), "the file, as it is");
    let cats = by_category(&palcus(&ours));
    assert_eq!(cats.keys().copied().collect::<Vec<_>>(), vec![6, 40]);
    assert_eq!((cats[&6].1.len(), cats[&40].1.len()), (2, 1));
}
