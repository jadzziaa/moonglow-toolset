//! Recording what is read from the install (`ResMan::record`): what
//! Moonglow Viewer keys its pictures by.

use mg_core::{Language, ResRef, ResType};
use mg_gff::Gff;
use mg_resman::{GameInstall, LayerClass, Read, ResKey, ResMan};
use mg_rules::{GameData, ObjectKind};
use mg_testkit::corpus;

/// A creature's preview made under a recording notes `appearance.2da`
/// from the base game's keys and the models it is made of; made again,
/// every table and list kept from the first, it notes the same.
#[test]
fn a_creatures_preview_notes_its_table_and_models_cold_or_warm() {
    let root = corpus!();
    let install = GameInstall::new(&root, None, "en");
    let rm = ResMan::for_game(&install).unwrap();
    let game = GameData::new(rm, mg_tlk::Tlk::new(Language::ENGLISH));
    let key = ResKey::parse("nw_bandit001", ResType::UTC).unwrap();
    let bandit = Gff::read(&game.resman.get(&key).unwrap()).unwrap().root;
    let items = |r: ResRef| Gff::read(&game.resman.get(&ResKey::new(r, ResType::UTI)).ok()?).ok();
    let preview = || {
        let recording = game.record();
        let shown = mg_preview::Shown::default();
        let made = mg_preview::of_object(&game, ObjectKind::Creature, &bandit, &items, shown);
        assert!(made.is_some_and(|p| p.is_ok()), "the bandit is drawn");
        recording.finish()
    };
    let cold = preview();
    let from_keys = |name: &str| {
        cold.iter().any(|r| {
            matches!(r, Read::Hit { key, class: LayerClass::Key, .. } if key.to_string() == name)
        })
    };
    assert!(from_keys("appearance.2da"), "{cold:#?}");
    let models =
        cold.iter().filter(|r| matches!(r, Read::Hit { key, .. } if key.restype == ResType::MDL));
    assert!(models.count() > 1, "the body and its parts: {cold:#?}");
    assert_eq!(preview(), cold, "the same with everything kept");
}
