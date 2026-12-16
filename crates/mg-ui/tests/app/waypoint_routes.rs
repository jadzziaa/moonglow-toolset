//! A placed creature and its numbered waypoints, deliberately out of list order.
use crate::common::*;
use glam::Vec3;
use mg_area::ObjectKind::{Creature, Waypoint};
use mg_gff::Value;
use mg_module::instances::{Placement, Placing, instance, walk_waypoint};

fn patrol(m: &mut Module, game: &mg_rules::GameData, area: ResRef) {
    let key = ResKey::new(area, ResType::GIT);
    let mut git = m.gff(&key).unwrap().unwrap();
    let source = ResKey::parse("nw_bandit001", ResType::UTC).unwrap();
    let bp = Gff::read(&game.resman.get(&source).unwrap()).unwrap().root;
    let placing = Placing { game, item: &|_| None };
    let at = Placement { position: [15.0, 16.0, 0.0], rotation: 0.0 };
    let mut guard = instance(&placing, ResType::UTC, &bp, at, &[]).unwrap();
    guard.set("Tag", Value::String(b"Gate_Guard".to_vec()));
    git.root.set(Creature.list(), Value::List(vec![guard]));
    git.root.set(
        Waypoint.list(),
        Value::List(vec![
            walk_waypoint(b"WP_Gate_Guard_03", [24.0, 16.0, 0.0]),
            walk_waypoint(b"WP_Gate_Guard_01", [17.0, 24.0, 0.0]),
            walk_waypoint(b"WP_Gate_Guard_02", [25.0, 22.0, 0.0]),
        ]),
    );
    m.set_gff(key, &git).unwrap();
}

fn picture(h: &mut Harness<'_, Moonglow>, name: &str) {
    settle(h);
    if std::env::var_os("MG_SHOT").is_some() {
        let dir = mg_testkit::test_output().join("waypoint-routes");
        std::fs::create_dir_all(&dir).unwrap();
        h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
    }
}

/// Check the lines actually painted between the projected object positions.
fn legs(h: &Harness<'_, Moonglow>, area: ResRef) -> [bool; 3] {
    let model = h.state().area_views[&area].model.as_ref().unwrap();
    let at = |k, i| screen(h, area, model.object(k, i).unwrap().position);
    let [start, one, two, three] =
        [at(Creature, 0), at(Waypoint, 1), at(Waypoint, 2), at(Waypoint, 0)];
    let drawn = |a: egui::Pos2, b: egui::Pos2| {
        h.output().shapes.iter().any(|s| {
            let points = match &s.shape {
                egui::Shape::LineSegment { points, .. } => points.as_slice(),
                egui::Shape::Path(path) => path.points.as_slice(),
                _ => return false,
            };
            points.windows(2).any(|p| p[0].distance(a) < 0.1 && p[1].distance(b) < 0.1)
        })
    };
    assert!(!drawn(three, start), "no closing leg");
    [drawn(start, one), drawn(one, two), drawn(two, three)]
}

fn edit(
    h: &mut Harness<'_, Moonglow>,
    area: ResRef,
    kind: mg_area::ObjectKind,
    i: usize,
    label: &str,
    value: Value,
) {
    let edit = mg_edit::Edit::SetField {
        key: ResKey::new(area, ResType::GIT),
        path: mg_edit::GffPath::root().item(kind.list(), i),
        label: label.into(),
        value: Some(value),
    };
    h.state_mut().actions.push(mg_ui::Action::Apply(mg_edit::Command::new(label, vec![edit])));
    h.run_steps(1);
    settle(h);
}

#[test]
fn selected_creatures_numbered_waypoints() {
    let Some((mut h, area)) = area_harness_with("route", "ttr01", None, 4, None, &patrol) else {
        return;
    };
    let rev = h.state().ws.as_ref().unwrap().revision();
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    let orbit = view.orbit.as_mut().unwrap();
    orbit.target = Vec3::new(20.0, 20.0, 0.0);
    orbit.distance = 22.0;
    orbit.pitch = 1.2;
    view.selection = vec![(Creature, 0)];
    picture(&mut h, "selected");
    let selected = legs(&h, area);
    let orbit = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
    orbit.pitch = 0.65;
    orbit.yaw += 0.8;
    picture(&mut h, "turned");
    let turned = legs(&h, area);
    h.state_mut().area_views.get_mut(&area).unwrap().show[Waypoint.index()] = false;
    picture(&mut h, "hidden");
    assert_eq!(legs(&h, area), [false; 3]);
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    view.show[Waypoint.index()] = true;
    view.selection = vec![(Waypoint, 0)];
    picture(&mut h, "waypoint");
    assert_eq!(legs(&h, area), [false; 3]);
    assert_eq!(selected, [true; 3], "a line in tag order");
    assert_eq!(turned, [true; 3], "line follows the camera");

    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    view.selection.push((Creature, 0));
    settle(&mut h);
    assert_eq!(legs(&h, area), [false; 3], "mixed selection");
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    view.selection = vec![(Creature, 0)];
    view.show[Creature.index()] = false;
    settle(&mut h);
    assert_eq!(legs(&h, area), [false; 3], "hidden creature");
    let view = h.state_mut().area_views.get_mut(&area).unwrap();
    view.show[Creature.index()] = true;
    view.selection = vec![(Creature, 0)];
    settle(&mut h);
    assert_eq!(legs(&h, area), [true; 3], "reselected");
    assert_eq!(h.state().ws.as_ref().unwrap().revision(), rev);

    edit(&mut h, area, Waypoint, 1, "XPosition", Value::Float(20.0));
    let model = h.state().area_views[&area].model.as_ref().unwrap();
    assert_eq!(model.object(Waypoint, 1).unwrap().position.x, 20.0);
    assert_eq!(legs(&h, area), [true; 3], "follows a move");
    edit(&mut h, area, Waypoint, 2, "Tag", Value::String(b"elsewhere".to_vec()));
    picture(&mut h, "gap");
    assert_eq!(legs(&h, area), [true, false, false], "stop before missing 02");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    settle(&mut h);
    assert_eq!(legs(&h, area), [true; 3], "Undo reconnects it");
    edit(&mut h, area, Creature, 0, "Tag", Value::String(b"Other".to_vec()));
    assert_eq!(legs(&h, area), [false; 3], "placed creature retagged");
}
