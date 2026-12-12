//! Windows with a list over a foot (the Blueprint Wizard's item types and
//! categories, the Store Setup Wizard's stores): the list takes the room
//! a taller window gives it, and the foot stays at the window's own.

use crate::common::*;
use egui::accesskit::Role;

fn is_window(n: &egui_kittest::Node<'_>) -> bool {
    n.accesskit_node().role() == Role::Window
}

fn window(h: &Harness<'_, Moonglow>, title: &str) -> egui::Rect {
    h.get_all_by_label(title).find(is_window).expect("the window").rect()
}

/// The window's bottom right corner dragged by `by`.
fn drag_corner(h: &mut Harness<'_, Moonglow>, title: &str, by: egui::Vec2) {
    let corner = window(h, title).right_bottom() - egui::vec2(3.0, 3.0);
    h.hover_at(corner);
    h.run_steps(2);
    press(h, corner, true, egui::Modifiers::NONE);
    for k in 1..=6 {
        h.hover_at(corner + by * k as f32 / 6.0);
        h.run_steps(1);
    }
    press(h, corner + by, false, egui::Modifiers::NONE);
    settle(h);
}

/// What a window with a list over its foot is held to: at its own size the
/// list ends above the foot; dragged taller, the list ends as much lower,
/// the foot's button as much lower and in the window, and the window does
/// not move on by itself. `list_bottom` is where the list's rows end.
fn lists_take_the_room(
    h: &mut Harness<'_, Moonglow>,
    title: &str,
    foot: &str,
    list_bottom: &dyn Fn(&Harness<'_, Moonglow>) -> f32,
    picture: &str,
) {
    let by = egui::vec2(60.0, 250.0);
    settle(h);
    let (was, foot_was, list_was) = (window(h, title), h.get_by_label(foot).rect(), list_bottom(h));
    assert!(
        list_was <= foot_was.top(),
        "{title}: the list above its foot: {list_was} {foot_was:?}"
    );
    let dir = shot_dir(picture);
    let shot = |h: &mut Harness<'_, Moonglow>, name: &str| {
        if let Some(dir) = &dir
            && adapter()
        {
            mg_testkit::gpu::hold();
            h.render().expect("render").save(dir.join(name)).unwrap();
        }
    };
    shot(h, "default.png");
    drag_corner(h, title, by);
    shot(h, "resized.png");
    let (now, foot_now, list_now) = (window(h, title), h.get_by_label(foot).rect(), list_bottom(h));
    assert!(now.height() > was.height() + by.y - 10.0, "{title} resized: {now:?} from {was:?}");
    let grew = now.bottom() - was.bottom();
    assert!(
        (foot_now.top() - foot_was.top() - grew).abs() < 4.0,
        "{title}: {foot} at {foot_now:?}, was {foot_was:?}, the window grew {grew}"
    );
    assert!(now.contains_rect(foot_now), "{title}: {foot} in the window: {foot_now:?} {now:?}");
    assert!(
        list_now > list_was + grew - 24.0,
        "{title}: the list takes the room: ends at {list_now}, was {list_was}; {foot_now:?}"
    );
    assert!(
        list_now <= foot_now.top(),
        "{title}: the list above its foot: {list_now} {foot_now:?}"
    );
    // Not growing by itself: the same size over more frames.
    for _ in 0..4 {
        h.run_steps(5);
        settle(h);
        assert_eq!(window(h, title), now, "{title} moves on by itself");
        assert_eq!(list_bottom(h), list_now, "{title}'s list moves on by itself");
    }
}

/// Where the list named `name` (a keyed list: its rows' scroll area) ends.
fn keyed_list_bottom(h: &Harness<'_, Moonglow>, name: &str) -> f32 {
    h.query_all_by_role(Role::List)
        .find(|n| n.accesskit_node().label().as_deref() == Some(name))
        .unwrap_or_else(|| panic!("the list {name}"))
        .rect()
        .bottom()
}

fn wizard_harness(
    name: &str,
    kind: mg_module::palette::BlueprintKind,
) -> Option<Harness<'static, Moonglow>> {
    let root = mg_testkit::nwn_root()?;
    let dir = mg_testkit::scratch_dir(&format!("ui-dialog-lists-{name}"));
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    app.blueprint_wizard = Some(mg_ui::blueprint_wizard::BlueprintWizard::new(kind));
    Some(harness(app, 1100.0, 1000.0))
}

/// The Item Wizard's item types.
#[test]
fn blueprint_wizard_item_types_take_the_room_of_a_taller_window() {
    use mg_module::palette::BlueprintKind;
    let Some(mut h) = wizard_harness("items", BlueprintKind::Item) else {
        eprintln!("skipped: no game install");
        return;
    };
    let list = |h: &Harness<'_, Moonglow>| keyed_list_bottom(h, "Item types");
    lists_take_the_room(&mut h, "Item Wizard", "Next >", &list, "ui-wizard-items");
}

/// The Blueprint Wizard's category tree, with its branches open.
#[test]
fn blueprint_wizard_categories_take_the_room_of_a_taller_window() {
    use mg_module::palette::BlueprintKind;
    let Some(mut h) = wizard_harness("categories", BlueprintKind::Item) else {
        eprintln!("skipped: no game install");
        return;
    };
    settle(&mut h);
    h.get_by_label("Bastard Sword").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Bastard Sword").click();
    settle(&mut h);
    h.get_by_label("Next >").click();
    settle(&mut h);
    type_into_hint(&mut h, "Name", "Wizard Sword");
    h.get_by_label("Next >").click();
    settle(&mut h);
    // (Every branch open, by the keys: Right opens one, Down goes on. The
    // rows then run past the taller window too; the list's outline is its
    // rows', no more the room's.)
    h.query_all_by_role(Role::List)
        .find(|n| n.accesskit_node().label().as_deref() == Some("Categories"))
        .unwrap()
        .focus();
    h.run_steps(2);
    for _ in 0..60 {
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(2);
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(2);
    }
    h.key_press(egui::Key::Home);
    settle(&mut h);
    let list = |h: &Harness<'_, Moonglow>| keyed_list_bottom(h, "Categories");
    lists_take_the_room(&mut h, "Item Wizard", "Finish", &list, "ui-wizard-categories");
}

/// A module with an area holding a hostile bandit, opened with the game.
fn shop_app(name: &str) -> Option<Moonglow> {
    use mg_module::instances::{Placement, Placing, instance};
    use mg_module::new::{AreaSpec, add_area, new_module};
    let root = mg_testkit::nwn_root()?;
    let game = game_data(&root);
    let mut rng = fastrand::Rng::with_seed(5);
    let mut m = new_module(&game, "Shop", &mut rng).unwrap();
    let spec = AreaSpec {
        name: "Field".into(),
        tileset: ResRef::from_str("ttr01").unwrap(),
        width: 2,
        height: 2,
    };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let bp =
        Gff::read(&game.resman.get(&ResKey::parse("nw_bandit001", ResType::UTC).unwrap()).unwrap())
            .unwrap();
    let none = |_: ResRef| None;
    let placing = Placing { game: &game, item: &none };
    let at = Placement { position: [5.0, 5.0, 0.0], rotation: 0.0 };
    let bandit = instance(&placing, ResType::UTC, &bp.root, at, &[]).unwrap();
    let git = ResKey::new(area, ResType::GIT);
    let mut g = m.gff(&git).unwrap().unwrap();
    g.root.set("Creature List", mg_gff::Value::List(vec![bandit]));
    m.set_gff(git, &g).unwrap();
    let path = mg_testkit::scratch_dir(&format!("ui-dialog-lists-{name}")).join("shop.mod");
    m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    let mut app = game_app(&root, None);
    app.open_module(&path);
    app.palette_dock = false;
    Some(app)
}

/// The Store Setup Wizard's stores.
#[test]
fn store_wizard_stores_take_the_room_of_a_taller_window() {
    let Some(mut app) = shop_app("store") else {
        eprintln!("skipped: no game install");
        return;
    };
    let area = app.ws.as_ref().unwrap().module.areas().unwrap()[0];
    mg_ui::store_wizard::open(&mut app, ResKey::new(area, ResType::ARE).resref, "Creature List", 0);
    let mut h = harness(app, 1100.0, 1000.0);
    settle(&mut h);
    h.get_by_label("Next >").click();
    settle(&mut h);
    let list = |h: &Harness<'_, Moonglow>| keyed_list_bottom(h, "Stores");
    lists_take_the_room(&mut h, "Store Setup Wizard", "Next >", &list, "ui-wizard-stores");
}
