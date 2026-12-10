//! Select Resource's Name Filter for scripts (`rrf_nss.2da`) over the
//! game's scripts, held to what Aurora listed under All Resources on
//! 2026-12-02 (the captures `aurora-scriptfield/28-filter-module.png`:
//! Module, "14 resource(s)"; `45-creature-ai.png`: Creature_AI, "583
//! resource(s)", and `46-ai-end.png`, its list's last row
//! `x2_con_ws_unl3ok`, no `x3_c*` after it).

use mg_core::ResType;
use mg_resman::{GameInstall, ResKey, name_filter_takes};
use mg_testkit::corpus;

#[test]
fn the_name_filter_takes_what_aurora_lists() {
    let root = corpus!();
    let rm = mg_testkit::shared_resman(&GameInstall::new(&root, None, "en")).unwrap();
    let table = rm.get(&ResKey::parse("rrf_nss", ResType::TWODA).unwrap()).unwrap();
    let table = mg_2da::TwoDa::parse(&table, mg_core::Codepage::default()).unwrap();
    let filter = |label: &str| {
        let row = (0..table.len())
            .find(|&r| table.get(r, "Label") == Some(label))
            .unwrap_or_else(|| panic!("rrf_nss.2da has no {label}"));
        table.get(row, "Filter").unwrap().to_string()
    };
    let scripts: Vec<String> = rm.list(ResType::NSS).iter().map(|r| r.to_string()).collect();
    let taken = |f: &str| scripts.iter().filter(|s| name_filter_takes(s, f)).count();
    assert_eq!(filter("Module"), "nw_o0_");
    assert_eq!(taken(&filter("Module")), 14, "Module, as Aurora lists it");
    assert_eq!(filter("Creature_AI"), "nw_c");
    assert_eq!(taken(&filter("Creature_AI")), 583, "Creature_AI, as Aurora lists it");
    // (A plain prefix would take 6 and 276.)
    assert_eq!(scripts.iter().filter(|s| s.starts_with("nw_o0_")).count(), 6);
}
