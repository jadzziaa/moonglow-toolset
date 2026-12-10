//! Area Properties' Sky Box list and Select Sky Box under a hak's
//! skyboxes.2da with blank, reserved and padding rows (BR95): the rows
//! Aurora lists, in Aurora's order (by name), and an area's sky box on a
//! row left out kept.

use crate::common::*;

/// A skyboxes.2da as a builder's hak may have it: padding rows (2, 5),
/// a row with a sky and an empty label (3), a reserved row with a label
/// and no sky (4), a sky last in the table and first by name (6). Aurora
/// lists (None), Alpha_Sky, Grass_Clear and Reserved, in that order.
const TABLE: &str = "2DA V2.0

    LABEL           STRING_REF  CYCLICAL    DAWN        DAY         DUSK        NIGHT
0   (None)          ****        ****        ****        ****        ****        ****
1   Grass_Clear     ****        1           Skyda_001   Sky_001     Skyd_001    Skyn_001
2   ****            ****        ****        ****        ****        ****        ****
3   \"\"              ****        1           Sky_001     Sky_001     Sky_001     Sky_001
4   Reserved        ****        ****        ****        ****        ****        ****
5   ****            ****        ****        ****        ****        ****        ****
6   Alpha_Sky       ****        1           WSkyda_001  WSky_001    WSkyd_001   WSkyn_001
";

/// The area's `SkyBox`.
fn sky_box(h: &mut Harness<'_, Moonglow>, area: ResRef) -> Option<i64> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    ws.doc(&ResKey::new(area, ResType::ARE)).unwrap().root.integer("SkyBox")
}

/// The Sky Box list's box (beside its label).
fn sky_list<'a>(h: &'a Harness<'_, Moonglow>) -> egui_kittest::Node<'a> {
    let y = h.get_by_label("Sky Box").rect().center().y;
    h.get_all_by_role(egui::accesskit::Role::ComboBox)
        .find(|n| (n.rect().center().y - y).abs() < 12.0)
        .expect("the Sky Box list")
}

/// An area whose sky box is row 2, a padding row the list leaves out,
/// under [`TABLE`]: the list shows the rows Aurora lists, by name (the
/// owner's ruling SB-1 A), the box the
/// area's row by its number, `(2)`; Select Sky Box the same rows in the
/// same order, the
/// area's named so beside them; Cancel and OK leave it as it was. Writes
/// `sky-box-list.png` and `sky-box-list-gallery.png` to
/// `target/test-output/screens/`.
#[test]
fn the_sky_box_list_shows_the_rows_aurora_lists_and_keeps_one_left_out() {
    let dir = mg_testkit::test_output().join("sky-box-list-user");
    let user = user_folder(&dir, &["override"]);
    std::fs::write(user.join("override/skyboxes.2da"), TABLE).unwrap();
    let padded = |m: &mut mg_module::Module, _: &mg_rules::GameData, area: ResRef| {
        let key = ResKey::new(area, ResType::ARE);
        let mut are = m.gff(&key).unwrap().unwrap();
        are.root.set("SkyBox", mg_gff::Value::Byte(2));
        m.set_gff(key, &are).unwrap();
    };
    let made = area_ui_harness_with("sky-box-list", "ttr01", None, 4, Some(user), &padded);
    let Some((mut h, area)) = made else { return };
    h.set_size(egui::vec2(1400.0, 900.0));
    settle(&mut h);
    area_click(&mut h, "Area Properties");
    h.get_by_label("Visual").click();
    settle(&mut h);
    bring_in_sight(&mut h, "Sky Box");
    settle(&mut h);
    assert_eq!(sky_list(&h).value().as_deref(), Some("(2)"), "the area's row by its number");
    sky_list(&h).click();
    settle(&mut h);
    // (The open list's rows: below its box, in its width.)
    let under = sky_list(&h).rect();
    let rows: Vec<String> = h
        .get_all_by(|n| {
            n.role() == egui::accesskit::Role::Button
                && n.bounding_box().is_some_and(|b| {
                    b.y0 > f64::from(under.bottom())
                        && (b.x0 - f64::from(under.left())).abs() < 12.0
                })
        })
        .map(|n| n.accesskit_node().label().unwrap_or_default())
        .collect();
    assert_eq!(rows, ["(None)", "Alpha_Sky", "Grass_Clear", "Reserved"], "Aurora's rows, by name");
    let out = mg_testkit::test_output().join("screens");
    std::fs::create_dir_all(&out).unwrap();
    h.render().expect("render").save(out.join("sky-box-list.png")).unwrap();
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    assert_eq!(sky_box(&mut h, area), Some(2));
    // Select Sky Box: the same rows; the area's, left out, named by its
    // number beside them.
    click_in_sight(&mut h, "Gallery…");
    settle(&mut h);
    h.get_by_label("4 sky boxes");
    let place = |h: &Harness<'_, Moonglow>, name: &str| {
        let cell = h
            .get_by(|n| n.label().as_deref() == Some(name) && n.data().position_in_set().is_some());
        cell.accesskit_node().data().position_in_set().unwrap()
    };
    let places = ["(None)", "Alpha_Sky", "Grass_Clear", "Reserved"].map(|n| place(&h, n));
    assert!(places.is_sorted(), "the window in the list's order: {places:?}");
    h.get_by_label("(2)");
    h.render().expect("render").save(out.join("sky-box-list-gallery.png")).unwrap();
    h.get_all_by_label("Cancel").last().unwrap().click();
    settle(&mut h);
    assert_eq!(sky_box(&mut h, area), Some(2), "Cancel leaves it");
    click_in_sight(&mut h, "Gallery…");
    settle(&mut h);
    h.get_all_by_label("OK").last().unwrap().click();
    settle(&mut h);
    assert_eq!(sky_box(&mut h, area), Some(2), "OK on it leaves it");
    assert!(h.state().ws.as_ref().unwrap().can_undo().is_none(), "no edit");
}
