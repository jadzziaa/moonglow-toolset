//! A creature's challenge rating on its Advanced page: the value before
//! rounding, as Aurora's Creature Properties shows it there (Challenge
//! Rating › Calculated), above the adjustment and the rating.

use crate::common::*;

/// The demilich (`x2_demilich001`, a lich-templated wizard 21): Calculated
/// 24.12, as Aurora shows it, above Adjustment and Challenge rating, in
/// that order; the adjustment leaves it as it is. With `MG_SHOT` set, the
/// page is written to `target/test-output/creature-calculated/advanced.png`.
#[test]
fn advanced_shows_the_calculated_rating_as_aurora_does() {
    let Some((mut h, key)) = blueprint_harness("x2_demilich001", "calc_cr", ResType::UTC) else {
        return;
    };
    settle(&mut h);
    page(&mut h, "Advanced");
    let top = |h: &Harness<'_, Moonglow>, name: &str| {
        let page = in_page(h, "Advanced");
        let r = page.get_all_by_label(name).map(|n| n.rect()).next_back();
        r.unwrap_or_else(|| panic!("no {name} on Advanced"))
    };
    let (calculated, adjustment, rating) =
        (top(&h, "Calculated"), top(&h, "Adjustment"), top(&h, "Challenge rating"));
    assert!(calculated.top() < adjustment.top() && adjustment.top() < rating.top(), "in order");
    let value = top(&h, "24.12");
    assert!((value.center().y - calculated.center().y).abs() < 4.0, "on its row");
    assert!(value.left() > calculated.right(), "beside its label");
    if let Some(dir) = shot_dir("creature-calculated") {
        mg_testkit::gpu::hold();
        h.render().expect("render").save(dir.join("advanced.png")).unwrap();
    }
    // (An adjustment changes the rating, not what it is made from.)
    let adjust = vec![mg_edit::Edit::SetField {
        key,
        path: mg_edit::GffPath::root(),
        label: "CRAdjust".into(),
        value: Some(mg_gff::Value::Int(3)),
    }];
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("adjust", adjust)));
    settle(&mut h);
    top(&h, "24.12");
}
