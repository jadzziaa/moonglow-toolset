//! A creature's Combat section on its Statistics page (BR101, requested by
//! a builder): the numbers the game works out of the creature and its
//! items, each with its terms under the pointer, worked out again when
//! the creature changes.

use crate::common::*;

/// Aurora raises the base hit points to one per level as the form opens.
/// Just looking at this wizard's statistics must leave the blueprint alone.
#[test]
fn reading_statistics_keeps_fewer_hit_points_than_levels() {
    use mg_gff::{Struct, Value};
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("ui-low-hit-points");
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    let game = app.game.as_ref().unwrap();
    let mut creature =
        Gff::read(&game.resman.get_named("nw_bandit001", ResType::UTC).unwrap()).unwrap();
    let mut wizard = Struct::new(2);
    wizard.set("Class", Value::Int(10));
    wizard.set("ClassLevel", Value::Short(30));
    creature.root.set("ClassList", Value::List(vec![wizard]));
    for field in ["HitPoints", "MaxHitPoints", "CurrentHitPoints"] {
        creature.root.set(field, Value::Short(20));
    }
    let key = ResKey::parse("frail_wizard", ResType::UTC).unwrap();
    let mut module = Module::open(&path).unwrap();
    module.set(key, creature.to_bytes().unwrap());
    module.save().unwrap();
    app.open_module(&path);
    app.actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
    let mut h = harness(app, 1200.0, 900.0);
    settle(&mut h);
    page(&mut h, "Statistics");
    settle(&mut h);
    in_page(&h, "Statistics").get_by_label("Base hit points");
    assert_eq!(field(&mut h, &key), creature.root);
    let ws = h.state().ws.as_ref().unwrap();
    assert!(!ws.is_modified());
    assert!(ws.can_undo().is_none());
}

/// The bandit (`nw_bandit001`, a fighter 1 with Strength 15 and a
/// longsword): its main hand +3 and 1d8+2; with Strength 17 (an edit, as
/// a field makes one) +4 and 1d8+3, and back with Undo.
#[test]
fn the_combat_section_follows_the_creature() {
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "combat_section", ResType::UTC)
    else {
        return;
    };
    settle(&mut h);
    page(&mut h, "Statistics");
    let shows = |h: &Harness<'_, Moonglow>, text: &str| {
        in_page(h, "Statistics").query_all_by_label(text).next().is_some()
    };
    assert!(shows(&h, "Combat"), "the section");
    assert!(shows(&h, "Main hand: Longsword"));
    assert!(shows(&h, "1d8+2 (avg 6.5), 19-20/x2"), "its damage");
    let strength = vec![mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: "Str".into(),
        value: Some(mg_gff::Value::Byte(17)),
    }];
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("str", strength)));
    settle(&mut h);
    assert!(shows(&h, "1d8+3 (avg 7.5), 19-20/x2"), "worked out again after the edit");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    settle(&mut h);
    assert!(shows(&h, "1d8+2 (avg 6.5), 19-20/x2"), "and after Undo");
}
