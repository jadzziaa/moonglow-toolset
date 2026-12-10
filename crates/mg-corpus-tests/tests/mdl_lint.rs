//! Diagnostics against real models: the decompiler's output is clean, and
//! the game's own ASCII models raise only what is really there.

use std::collections::BTreeMap;

use mg_core::ResType;
use mg_mdl::lint::Severity;
use mg_resman::{GameInstall, ResKey, ResMan};
use rayon::prelude::*;

fn game() -> Option<ResMan> {
    let root = mg_testkit::nwn_root()?;
    mg_testkit::shared_resman(&GameInstall::new(root, None, "en")).ok()
}

/// What the decompiler writes draws no warnings or errors (linted in
/// `mdl_decompile.rs`'s sweep, where each model is decompiled).
#[test]
fn decompiled_models_are_clean() {
    let root = mg_testkit::corpus!();
    let noisy = &crate::mdl_decompile::swept(&root).noisy;
    for n in noisy.iter().take(20) {
        eprintln!("{n}");
    }
    assert!(noisy.is_empty(), "{} decompiled models draw diagnostics", noisy.len());
}

/// The game's `c_quiver` has an exporter's `node pos=[…]` inside each of its
/// 15 meshes: it is read and compiled with all the faces its text counts, and
/// each such line has the linter's one warning for it.
#[test]
fn the_games_quiver_has_its_meshes() {
    let _ = mg_testkit::corpus!();
    let rm = game().unwrap();
    let data = rm.get(&ResKey::new("c_quiver".parse().unwrap(), ResType::MDL)).unwrap();
    let text = String::from_utf8_lossy(&data);
    let words = || text.lines().map(|l| l.split_whitespace().collect::<Vec<_>>());
    let counted: usize = words()
        .filter(|w| w.len() == 2 && w[0].eq_ignore_ascii_case("faces"))
        .map(|w| w[1].parse::<usize>().unwrap())
        .sum();
    let compiled = mg_mdl::compile::compile(&data, &Default::default()).unwrap();
    for model in
        [mg_mdl::Model::read(&data).unwrap(), mg_mdl::Model::read(&compiled.binary).unwrap()]
    {
        let faces: Vec<usize> =
            model.nodes.iter().filter_map(|n| n.mesh()).map(|m| m.triangles().count()).collect();
        println!("{} nodes, faces {faces:?}, text counts {counted}", model.nodes.len());
        assert_eq!((model.nodes.len(), faces.len()), (16, 15));
        assert!(faces.iter().all(|&f| f > 0));
        assert_eq!(faces.iter().sum::<usize>(), counted);
    }
    let found = mg_mdl::lint::lint(&text);
    let of = |what: &str| found.iter().filter(|d| d.message.contains(what)).count();
    assert_eq!(of("a node line inside node"), 15);
    assert_eq!(of("has no endnode") + of("a node needs") + of("unknown node type"), 0);
}

/// A census of what the game's own ASCII models draw (printed; it asserts
/// nothing).
#[test]
#[ignore = "a census, printed: run by hand"]
fn game_ascii_census() {
    let _ = mg_testkit::corpus!();
    let rm = game().unwrap();
    let names = rm.list(ResType::MDL);
    let found: Vec<(String, Severity, String)> = names
        .par_iter()
        .flat_map_iter(|name| {
            let data = rm.get(&ResKey::new(*name, ResType::MDL)).ok();
            let out: Vec<(String, Severity, String)> = match data {
                Some(d) if !mg_mdl::is_binary(&d) => {
                    let text = String::from_utf8_lossy(&d);
                    mg_mdl::lint::check(&text)
                        .into_iter()
                        .map(|x| (name.to_string(), x.severity, x.message))
                        .collect()
                }
                _ => Vec::new(),
            };
            out
        })
        .collect();
    let mut by_kind: BTreeMap<(Severity, String), (usize, String)> = BTreeMap::new();
    for (name, sev, msg) in &found {
        // Group messages by their wording without names and numbers.
        let shape: String = msg
            .split_whitespace()
            .map(|w| if w.chars().any(|c| c.is_ascii_digit() || c == '_') { "#" } else { w })
            .collect::<Vec<_>>()
            .join(" ");
        let e = by_kind.entry((*sev, shape)).or_insert((0, name.clone()));
        e.0 += 1;
    }
    for ((sev, shape), (count, example)) in &by_kind {
        eprintln!("{sev:?} {count:6} {shape}   (e.g. {example})");
    }
}
