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

/// A worn item edited and not saved counts as it is now: the creature's
/// stored rating (brought up to date by its next edit) and Advanced's
/// Calculated are worked out from the edited item, as its Inventory page
/// shows it, not from the module's saved copy.
#[test]
fn the_rating_counts_a_worn_item_as_edited() {
    use mg_gff::{Struct, Value};
    let Some((mut h, key)) = blueprint_harness("nw_bandit001", "cr_worn", ResType::UTC) else {
        return;
    };
    settle(&mut h);
    let creature = field(&mut h, &key);
    let worn = creature.list("Equip_ItemList").unwrap_or(&[]);
    let resref = worn.iter().find_map(|e| e.resref("EquippedRes")).expect("the bandit's gear");
    let uti = ResKey::new(resref, ResType::UTI);
    // The worn item as the module's own, then given a +20 enhancement
    // and Haste (an edit of the document alone: the module's bytes are
    // written at a save).
    let data = h.state().game.as_deref().unwrap().resman.get(&uti).unwrap().into_owned();
    let copy = vec![mg_edit::Edit::SetResource { key: uti, data: Some(data) }];
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("copy", copy)));
    settle(&mut h);
    page(&mut h, "Advanced");
    settle(&mut h);
    let property = |name: u16, table: u8, cost: u16| {
        let mut p = Struct::new(0);
        for (label, value) in [
            ("PropertyName", Value::Word(name)),
            ("Subtype", Value::Word(0)),
            ("CostTable", Value::Byte(table)),
            ("CostValue", Value::Word(cost)),
            ("Param1", Value::Byte(255)),
            ("Param1Value", Value::Byte(0)),
            ("ChanceAppear", Value::Byte(100)),
        ] {
            p.set(label, value);
        }
        p
    };
    let path = mg_edit::GffPath::root();
    let enhance = [property(6, 2, 20), property(35, 0, 0)]
        .into_iter()
        .map(|p| mg_edit::Edit::insert_item(uti, path.clone(), "PropertiesList", 0, p))
        .collect();
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("enhance", enhance)));
    settle(&mut h);
    // (The rating from the edited item, or from the game's.)
    let rated = |h: &mut Harness<'_, Moonglow>, edited: bool| {
        let s = field(h, &key);
        let item = field(h, &uti);
        let game = h.state().game.as_deref().unwrap();
        let read = |r: ResRef| {
            (edited && r == resref).then(|| item.clone()).or_else(|| {
                let data = game.resman.get(&ResKey::new(r, ResType::UTI)).ok()?;
                Gff::read(&data).ok().map(|g| g.root)
            })
        };
        let mut sheet = mg_rules::CreatureSheet::from_gff(&s);
        sheet.gear_value = game.gear_value(&s, &read);
        game.challenge(&sheet)
    };
    let now = rated(&mut h, true);
    let calculated = now.calculated_text();
    assert_ne!(calculated, rated(&mut h, false).calculated_text(), "the edit counts");
    assert!(
        in_page(&h, "Advanced").query_by_label(&calculated).is_some(),
        "Calculated is {calculated}, from the edited item"
    );
    // The creature's next edit stores the rating from the edited item too.
    let adjust = vec![mg_edit::Edit::SetField {
        key,
        path,
        label: "CRAdjust".into(),
        value: Some(Value::Int(1)),
    }];
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("adjust", adjust)));
    settle(&mut h);
    let now = rated(&mut h, true);
    assert_ne!(now.rating, rated(&mut h, false).rating, "the edit counts");
    assert_eq!(field(&mut h, &key).float("ChallengeRating"), Some(now.rating));
}
