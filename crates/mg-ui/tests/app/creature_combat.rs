//! A creature's Combat section on its Statistics page (BR101, requested by
//! a builder): the numbers the game works out of the creature and its
//! items, each with its terms under the pointer, worked out again when
//! the creature changes.

use crate::common::*;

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
