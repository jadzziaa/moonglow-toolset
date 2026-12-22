//! Go to Destination and Go to What Leads Here (the owner's request,
//! rulings FT-1 and FT-2): from the area view's right-click menu, the
//! Outliner's, and a placed object's Area Transition page.

use crate::common::*;
use glam::Vec3;
use mg_area::ObjectKind;

/// Where the doors of the first area stand, and what each leads to:
/// `DOOR_A` to the second area's one `WP_GATE`, `DOOR_B` to the first
/// area's own `WP_HERE` (its second waypoint), `DOOR_C` to two
/// `WP_TWICE` of the second area, `DOOR_D` to no `WP_NONE`.
const DOORS: [(&str, &str, [f32; 2]); 4] = [
    ("DOOR_A", "WP_GATE", [12.0, 30.0]),
    ("DOOR_B", "WP_HERE", [36.0, 30.0]),
    ("DOOR_C", "WP_TWICE", [12.0, 10.0]),
    ("DOOR_D", "WP_NONE", [36.0, 10.0]),
];

fn text(s: &str) -> mg_gff::Value {
    mg_gff::Value::String(s.as_bytes().to_vec())
}

/// The doors, the first area's second waypoint tagged `WP_HERE`, and a
/// second area, `yard`, after it in the module's list of areas, with
/// waypoints `WP_GATE`, `WP_TWICE` and `WP_TWICE`; and a door blueprint
/// of the module's own (`mg_dest_door`).
fn prepare(m: &mut Module, game: &mg_rules::GameData, area: ResRef) {
    use mg_module::instances::{Placement, Placing, instance};
    use mg_module::new::{AreaSpec, add_area};
    let none = |_: ResRef| None;
    let placing = Placing { game, item: &none };
    let blueprint = |name: &str, t| {
        Gff::read(&game.resman.get(&ResKey::parse(name, t).unwrap()).unwrap()).unwrap()
    };
    let door = blueprint("nw_door_ttr_01", ResType::UTD);
    m.set_gff(ResKey::parse("mg_dest_door", ResType::UTD).unwrap(), &door).unwrap();
    let key = ResKey::new(area, ResType::GIT);
    let mut git = m.gff(&key).unwrap().unwrap();
    let doors = DOORS
        .iter()
        .map(|(tag, to, at)| {
            let at = Placement { position: [at[0], at[1], 0.0], rotation: 0.0 };
            let mut d = instance(&placing, ResType::UTD, &door.root, at, &[]).unwrap();
            d.set("Tag", text(tag));
            d.set("LinkedTo", text(to));
            d.set("LinkedToFlags", mg_gff::Value::Byte(2));
            d
        })
        .collect();
    git.root.set("Door List", mg_gff::Value::List(doors));
    git.root.list_mut("WaypointList").unwrap()[1].set("Tag", text("WP_HERE"));
    m.set_gff(key, &git).unwrap();
    let mut rng = fastrand::Rng::with_seed(9);
    let spec = AreaSpec {
        name: "Yard".into(),
        tileset: ResRef::from_str("ttr01").unwrap(),
        width: 4,
        height: 4,
    };
    let yard = add_area(m, game, &spec, &mut rng).unwrap();
    assert_eq!(yard, yard_ref());
    let bp = blueprint("nw_waypoint001", ResType::UTW);
    let key = ResKey::new(yard, ResType::GIT);
    let mut git = m.gff(&key).unwrap().unwrap();
    let waypoints = [("WP_GATE", 10.0), ("WP_TWICE", 20.0), ("WP_TWICE", 30.0)]
        .iter()
        .map(|(tag, x)| {
            let at = Placement { position: [*x, 20.0, 0.0], rotation: 0.0 };
            let mut w = instance(&placing, ResType::UTW, &bp.root, at, &[]).unwrap();
            w.set("Tag", text(tag));
            w
        })
        .collect();
    git.root.set("WaypointList", mg_gff::Value::List(waypoints));
    m.set_gff(key, &git).unwrap();
}

fn yard_ref() -> ResRef {
    ResRef::from_str("yard").unwrap()
}

/// The menu's items under the pointer: a right click at `p` in `area`'s
/// view, until its menu is open.
fn right_click(h: &mut Harness<'_, Moonglow>, area: ResRef, p: Vec3) {
    let at = screen(h, area, p);
    h.hover_at(at);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    let started = std::time::Instant::now();
    while !h.query_all_by_label("Properties").any(|n| in_menu(&n)) {
        if started.elapsed().as_secs() > 10 {
            let v = &h.state().area_views[&area];
            panic!("no menu at {at:?} ({p}): selection {:?}", v.selection);
        }
        h.step();
    }
    // (The transitions are read once a menu is open: a frame for them.)
    settle(h);
}

/// A door's place in the first area's view, a little above the ground.
fn door(i: usize) -> Vec3 {
    let at = DOORS[i].2;
    Vec3::new(at[0], at[1], 1.0)
}

/// Whether `area`'s view is in front, with `object` alone selected and
/// the camera at it.
fn gone_to(h: &Harness<'_, Moonglow>, area: ResRef, object: (ObjectKind, usize), at: Vec3) -> bool {
    let Some(view) = h.state().area_views.get(&area) else { return false };
    h.state().front_tab() == Some(Tab::Area(area))
        && view.selection == [object]
        && view.orbit.as_ref().is_some_and(|o| o.target.truncate().distance(at.truncate()) < 2.0)
}

fn closed(h: &mut Harness<'_, Moonglow>) {
    until(h, "the menu closed", |h| !h.query_all_by_label("Properties").any(|n| in_menu(&n)));
}

/// Go to Destination on a door that leads to another area opens that
/// area's view at the waypoint, selected and framed; with the view open
/// already, it is brought to the front. One to the same area selects and
/// frames the waypoint there. It follows Find in Palette.
#[test]
fn go_to_destination_opens_or_focuses_the_area_and_frames_it() {
    let Some((mut h, area)) = area_harness_with("destination-go", "ttr01", None, 4, None, &prepare)
    else {
        return;
    };
    settle(&mut h);
    let yard = yard_ref();
    right_click(&mut h, area, door(0));
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Door, 0)]);
    let items = menu_items(&h, "Properties");
    let at = items.iter().position(|i| i == "Find in Palette").unwrap();
    assert_eq!(items[at + 1..at + 3], ["Go to Destination", "Go to What Leads Here"], "{items:?}");
    popup_item(&h, "Go to Destination").click();
    let gate = Vec3::new(10.0, 20.0, 0.0);
    until(&mut h, "the yard's view at WP_GATE", |h| {
        gone_to(h, yard, (ObjectKind::Waypoint, 0), gate)
    });
    // Back to the first area; the yard's view stays open, and is brought
    // forward.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Area(area)));
    until(&mut h, "the first area in front", |h| h.state().front_tab() == Some(Tab::Area(area)));
    settle(&mut h);
    h.state_mut().area_views.get_mut(&yard).unwrap().selection.clear();
    right_click(&mut h, area, door(0));
    popup_item(&h, "Go to Destination").click();
    until(&mut h, "the yard's view brought forward", |h| {
        gone_to(h, yard, (ObjectKind::Waypoint, 0), gate)
    });
    // The same area: its waypoint WP_HERE.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Area(area)));
    until(&mut h, "the first area in front", |h| h.state().front_tab() == Some(Tab::Area(area)));
    settle(&mut h);
    right_click(&mut h, area, door(1));
    popup_item(&h, "Go to Destination").click();
    let here = Vec3::new(30.0, 20.0, 0.0);
    until(&mut h, "WP_HERE in the same view", |h| {
        gone_to(h, area, (ObjectKind::Waypoint, 1), here)
    });
}

/// Several of the tag: a submenu with a note of how many, the one the
/// game takes (the later placed) first and marked; each goes to its own.
/// None: the item is off, and says why.
#[test]
fn go_to_destination_lists_duplicates_and_is_off_with_none() {
    let Some((mut h, area)) =
        area_harness_with("destination-several", "ttr01", None, 4, None, &prepare)
    else {
        return;
    };
    settle(&mut h);
    right_click(&mut h, area, door(2));
    let lines = submenu_items(&mut h, "Go to Destination", "Waypoint in yard at 20, 20");
    assert_eq!(
        lines,
        ["Waypoint in yard at 30, 20 (the game's)", "Waypoint in yard at 20, 20"],
        "{lines:?}"
    );
    assert!(h.query_by_label("2 waypoints have the tag WP_TWICE").is_some());
    popup_item(&h, "Waypoint in yard at 20, 20").click();
    until(&mut h, "the earlier WP_TWICE", |h| {
        gone_to(h, yard_ref(), (ObjectKind::Waypoint, 1), Vec3::new(20.0, 20.0, 0.0))
    });
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Area(area)));
    until(&mut h, "the first area in front", |h| h.state().front_tab() == Some(Tab::Area(area)));
    settle(&mut h);
    right_click(&mut h, area, door(3));
    let item = popup_item(&h, "Go to Destination");
    assert!(item.accesskit_node().is_disabled(), "no WP_NONE: off");
    let at = item.rect().center();
    h.hover_at(at);
    until(&mut h, "its tooltip", |h| h.query_by_label("No waypoint has the tag WP_NONE").is_some());
    h.key_press(egui::Key::Escape);
    closed(&mut h);
}

/// Go to What Leads Here on the waypoint `WP_HERE` goes to `DOOR_B`; on
/// a waypoint nothing leads to, it is off.
#[test]
fn go_to_what_leads_here() {
    let Some((mut h, area)) =
        area_harness_with("destination-back", "ttr01", None, 4, None, &prepare)
    else {
        return;
    };
    settle(&mut h);
    right_click(&mut h, area, Vec3::new(30.0, 20.0, 0.0));
    assert_eq!(h.state().area_views[&area].selection, [(ObjectKind::Waypoint, 1)]);
    let items = menu_items(&h, "Properties");
    assert!(!items.contains(&"Go to Destination".to_string()), "a waypoint leads nowhere");
    popup_item(&h, "Go to What Leads Here").click();
    let b = Vec3::new(36.0, 30.0, 0.0);
    until(&mut h, "DOOR_B", |h| gone_to(h, area, (ObjectKind::Door, 1), b));
    // (The first waypoint brought into sight: the camera is at the door.)
    h.state_mut().area_focus = Some((area, ObjectKind::Waypoint, 0));
    settle(&mut h);
    right_click(&mut h, area, Vec3::new(20.0, 20.0, 0.0));
    let item = popup_item(&h, "Go to What Leads Here");
    assert!(item.accesskit_node().is_disabled(), "nothing leads to it: off");
    h.key_press(egui::Key::Escape);
    closed(&mut h);
}

/// The Outliner's (and module tree's) row menu on `DOOR_A`: Go to
/// Destination goes to the yard's view, at `WP_GATE`.
#[test]
fn go_to_destination_from_the_outliner() {
    let Some((app, area)) = area_ui_app("destination-outliner", "ttr01", None, 4, None, &prepare)
    else {
        return;
    };
    let mut h = harness(app, AREA_HARNESS_WIDTH, 1000.0);
    until(&mut h, "the area in front", |h| h.state().area_views.contains_key(&area));
    unfold_left_dock(&mut h);
    // (Selected: its row shown.)
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Door, 0)];
    until(&mut h, "DOOR_A's row", |h| {
        h.query_by_label(mg_ui::OUTLINER)
            .is_some_and(|o| o.query_by_label_contains("tag DOOR_A").is_some())
    });
    settle(&mut h);
    let row = |h: &Harness<'_, Moonglow>| {
        h.get_by_label(mg_ui::OUTLINER).get_by_label_contains("tag DOOR_A").rect().center()
    };
    h.hover_at(row(&h));
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: row(&h),
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    until(&mut h, "Go to Destination in the row's menu", |h| {
        h.query_all_by_label("Go to Destination").any(|n| in_menu(&n))
    });
    let items = menu_items(&h, "Properties");
    let at = items.iter().position(|i| i == "Find in Palette").unwrap();
    assert_eq!(items[at + 1..at + 3], ["Go to Destination", "Go to What Leads Here"], "{items:?}");
    popup_item(&h, "Go to Destination").click();
    let yard = yard_ref();
    until(&mut h, "the yard's view, WP_GATE selected", |h| {
        h.state().front_tab() == Some(Tab::Area(yard))
            && h.state()
                .area_views
                .get(&yard)
                .is_some_and(|v| v.selection == [(ObjectKind::Waypoint, 0)])
    });
}

/// A placed door's Area Transition page has Go To beside its destination
/// tag: to the one waypoint, or a list of several to pick from; a
/// blueprint's page has none (a blueprint is in no area).
#[test]
fn the_area_transition_page_s_go_to() {
    let Some((app, area)) = area_ui_app("destination-page", "ttr01", None, 4, None, &prepare)
    else {
        return;
    };
    let mut h = harness(app, AREA_HARNESS_WIDTH, 1000.0);
    until(&mut h, "the area in front", |h| h.state().area_views.contains_key(&area));
    let git = ResKey::new(area, ResType::GIT);
    let open = |h: &mut Harness<'_, Moonglow>, tab: Tab, page: (ResKey, mg_edit::GffPath)| {
        h.state_mut().blueprint_pages.insert(page, "Area Transition");
        h.state_mut().actions.push(mg_ui::Action::OpenTab(tab));
        until(h, "the Area Transition page", |h| {
            h.query_by_label("Setup Area Transition…").is_some()
        });
        settle(h);
    };
    let door_path = |i| mg_edit::GffPath::root().item("Door List", i);
    open(&mut h, Tab::Instance { area, path: door_path(0) }, (git, door_path(0)));
    h.get_by_label("Go To").click();
    let yard = yard_ref();
    until(&mut h, "the yard's view, WP_GATE selected", |h| {
        h.state().area_views.get(&yard).is_some_and(|v| v.selection == [(ObjectKind::Waypoint, 0)])
    });
    // Two of the tag: a list, the game's first.
    open(&mut h, Tab::Instance { area, path: door_path(2) }, (git, door_path(2)));
    h.get_all_by_label("Go To").last().unwrap().click();
    until(&mut h, "the list", |h| h.query_by_label("2 waypoints have the tag WP_TWICE").is_some());
    popup_item(&h, "Waypoint in yard at 30, 20 (the game's)").click();
    until(&mut h, "the later WP_TWICE selected", |h| {
        h.state().area_views.get(&yard).is_some_and(|v| v.selection == [(ObjectKind::Waypoint, 2)])
    });
    // None of the tag: off.
    open(&mut h, Tab::Instance { area, path: door_path(3) }, (git, door_path(3)));
    let off = h.get_all_by_label("Go To").last().unwrap().accesskit_node().is_disabled();
    assert!(off, "no WP_NONE");
    // A blueprint's page: none.
    let utd = ResKey::parse("mg_dest_door", ResType::UTD).unwrap();
    for i in [0, 2, 3] {
        let tab = Tab::Instance { area, path: door_path(i) };
        h.state_mut().actions.push(mg_ui::Action::CloseTab(tab));
    }
    settle(&mut h);
    open(&mut h, Tab::Blueprint(utd), (utd, mg_edit::GffPath::root()));
    assert!(h.query_by_label("Go To").is_none(), "a blueprint is in no area");
}

/// Editing a door's destination tag (and undoing it) updates the Outliner's
/// Go to Destination menu cleanly without needing a full module reopen.
#[test]
fn outliner_destination_menu_updates_after_edit_and_undo() {
    let Some((app, area)) = area_ui_app("destination-edit-undo", "ttr01", None, 4, None, &prepare)
    else {
        return;
    };
    let mut h = harness(app, AREA_HARNESS_WIDTH, 1000.0);
    until(&mut h, "the area in front", |h| h.state().area_views.contains_key(&area));
    unfold_left_dock(&mut h);
    h.state_mut().area_views.get_mut(&area).unwrap().selection = vec![(ObjectKind::Door, 0)];
    until(&mut h, "DOOR_A's row", |h| {
        h.query_by_label(mg_ui::OUTLINER)
            .is_some_and(|o| o.query_by_label_contains("tag DOOR_A").is_some())
    });
    settle(&mut h);

    let open_door_menu = |h: &mut Harness<'_, Moonglow>| {
        let pos =
            h.get_by_label(mg_ui::OUTLINER).get_by_label_contains("tag DOOR_A").rect().center();
        h.hover_at(pos);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        until(h, "Go to Destination in the row's menu", |h| {
            h.query_all_by_label("Go to Destination").any(|n| in_menu(&n))
        });
    };

    // Change DOOR_A's destination to WP_NONE: Go to Destination becomes disabled.
    let git = ResKey::new(area, ResType::GIT);
    let edit = mg_edit::Edit::SetField {
        key: git,
        path: mg_edit::GffPath::root().item("Door List", 0),
        label: "LinkedTo".into(),
        value: Some(text("WP_NONE")),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new("Retarget", vec![edit])));
    settle(&mut h);

    open_door_menu(&mut h);
    assert!(popup_item(&h, "Go to Destination").accesskit_node().is_disabled());
    h.key_press(egui::Key::Escape);
    closed(&mut h);

    // Undo restores WP_GATE: Go to Destination is enabled and navigates to yard.
    h.state_mut().actions.push(mg_ui::Action::Undo);
    settle(&mut h);

    open_door_menu(&mut h);
    assert!(!popup_item(&h, "Go to Destination").accesskit_node().is_disabled());
    popup_item(&h, "Go to Destination").click();
    let yard = yard_ref();
    until(&mut h, "the yard's view, WP_GATE selected", |h| {
        h.state().front_tab() == Some(Tab::Area(yard))
            && h.state()
                .area_views
                .get(&yard)
                .is_some_and(|v| v.selection == [(ObjectKind::Waypoint, 0)])
    });
}
