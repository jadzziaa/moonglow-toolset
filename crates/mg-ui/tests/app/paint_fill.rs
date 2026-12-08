//! Paint's Fill (a builder's report, BR86: "it does not fill the selected
//! rectangle, but seems to fill one row with stacks of the PLC instead").
//! Small pieces (dominoes, candles, coins) took more than the fill's most
//! pieces, and the fill stopped where it had laid that many: a strip of
//! its first rows, 5 cm apart. A fill now covers the rectangle dragged,
//! in rows and columns, its pieces spread apart where it would take too
//! many.

use crate::common::*;
use glam::{Vec2, Vec3};

/// Rural's water (`ttr01` tile 20), at column 1, row 1 (10 to 20 m both
/// ways): its drawn water 1 m down.
const WATER: i32 = 20;

/// Tile 72 of Medieval City 2 (`tcm02_b32_01`), at column 1, row 1: the
/// street at 5 m beside a building's block.
const BUILDING: i32 = 72;

/// The area's placeables' positions.
fn placeables(h: &mut Harness<'_, Moonglow>, area: ResRef) -> Vec<Vec3> {
    let ws = h.state_mut().ws.as_mut().unwrap();
    let git = ws.doc(&ResKey::new(area, ResType::GIT)).unwrap();
    let at = |p: &mg_gff::Struct| {
        Vec3::new(p.float("X").unwrap(), p.float("Y").unwrap(), p.float("Z").unwrap())
    };
    git.root.list("Placeable List").unwrap_or(&[]).iter().map(at).collect()
}

/// Fill with `blueprint` chosen, the view looking down on `look`, snapping
/// off.
fn brush(h: &mut Harness<'_, Moonglow>, area: ResRef, blueprint: &str, look: Vec3) {
    let key = ResKey::parse(blueprint, ResType::UTP).unwrap();
    let app = h.state_mut();
    app.palette.tiles = false;
    app.palette.kind = mg_module::palette::BlueprintKind::Placeable;
    app.palette.selected = Some(key);
    app.palette.chosen = Vec::new();
    app.paint = true;
    app.settings.snapping.set_grid(None);
    app.settings.snapping.set_angle(None);
    app.settings.paint = mg_ui::settings::PaintSettings { fill: true, ..Default::default() };
    app.area_views.get_mut(&area).unwrap().orbit =
        Some(mg_ui::area_view::Orbit { target: look, yaw: -2.2, pitch: 1.2, distance: 24.0 });
    settle(h);
}

/// The ground point under `p`'s place on the screen.
fn ground_under(h: &mut Harness<'_, Moonglow>, area: ResRef, p: Vec3) -> Vec3 {
    let at = screen(h, area, p);
    h.hover_at(at);
    h.run_steps(2);
    h.state().area_views[&area].pointer.expect("on the ground")
}

/// A Fill dragged from `from` to `to` (on the ground under them), what it
/// laid, and the picture after it as `name` with `MG_SHOT`.
fn fill(
    h: &mut Harness<'_, Moonglow>,
    area: ResRef,
    from: Vec3,
    to: Vec3,
    name: &str,
) -> Vec<Vec3> {
    let (a, b) = (ground_under(h, area, from), ground_under(h, area, to));
    let before = placeables(h, area).len();
    let (a, b) = (screen(h, area, a), screen(h, area, b));
    drag(h, a, b);
    settle(h);
    if let Some(dir) = shot_dir(&format!("paint-fill-{name}")) {
        h.render().expect("render").save(dir.join(format!("{name}.png"))).unwrap();
    }
    placeables(h, area).split_off(before)
}

/// That `laid` covers the rectangle from `from` to `to` (to within
/// `slack` of each side) in rows and columns, none on another.
fn covers(laid: &[Vec3], from: Vec2, to: Vec2, slack: f32) {
    assert!(laid.len() > 1, "{laid:?}");
    let cm = |v: f32| (v * 100.0).round() as i32;
    let mut xs: Vec<i32> = laid.iter().map(|p| cm(p.x)).collect();
    let mut ys: Vec<i32> = laid.iter().map(|p| cm(p.y)).collect();
    let mut at: Vec<(i32, i32)> = xs.iter().copied().zip(ys.iter().copied()).collect();
    xs.sort();
    ys.sort();
    at.sort();
    xs.dedup();
    ys.dedup();
    at.dedup();
    assert_eq!(at.len(), laid.len(), "none on another");
    assert_eq!(xs.len() * ys.len(), laid.len(), "rows and columns: {} by {}", xs.len(), ys.len());
    let (lo, hi) = (from.min(to), from.max(to));
    let near = |a: i32, b: f32| (a as f32 / 100.0 - b).abs() <= slack;
    assert!(near(xs[0], lo.x) && near(*xs.last().unwrap(), hi.x), "east to west: {xs:?}");
    assert!(near(ys[0], lo.y) && near(*ys.last().unwrap(), hi.y), "south to north: {ys:?}");
}

/// Dominoes over 6 m by 4 m on grass: as many as a fill lays at most,
/// spread over the whole rectangle, not a strip of rows 5 cm apart; and
/// barrels, a step their size apart, as before.
#[test]
fn a_fill_covers_the_rectangle_dragged_with_small_pieces_too() {
    let Some((mut h, area)) = area_harness("paint-fill") else { return };
    brush(&mut h, area, "tm_pl_domino01", Vec3::new(20.0, 20.0, 0.0));
    let (from, to) = (Vec3::new(16.0, 16.0, 0.0), Vec3::new(22.0, 20.0, 0.0));
    let laid = fill(&mut h, area, from, to, "dominoes");
    assert!((1000..=2500).contains(&laid.len()), "{}", laid.len());
    covers(&laid, from.truncate(), to.truncate(), 0.3);
    assert!(laid.iter().all(|p| p.z.abs() < 0.01), "on the grass");
    // Barrels, 0.8 m across: 8 by 5 of them.
    brush(&mut h, area, "plc_barrel", Vec3::new(27.0, 26.0, 0.0));
    let (from, to) = (Vec3::new(24.0, 24.0, 0.0), Vec3::new(30.0, 28.0, 0.0));
    let laid = fill(&mut h, area, from, to, "barrels");
    assert_eq!(laid.len(), 8 * 5);
    covers(&laid, from.truncate(), to.truncate(), 0.9);
}

/// On Rural's water (not walked on) the fill covers the rectangle on its
/// drawn surface (BR81's ruling), and on a street beside a building's
/// block, on the street.
#[test]
fn a_fill_on_water_and_on_a_street_covers_the_rectangle() {
    if let Some((mut h, area)) = area_harness_on("paint-fill-water", "ttr01", Some(WATER)) {
        brush(&mut h, area, "plc_barrel", Vec3::new(15.0, 15.0, -1.0));
        let (from, to) = (Vec3::new(11.0, 11.0, -1.0), Vec3::new(17.0, 15.0, -1.0));
        let laid = fill(&mut h, area, from, to, "water");
        assert_eq!(laid.len(), 8 * 5, "{laid:?}");
        covers(&laid, from.truncate(), to.truncate(), 0.9);
        assert!(laid.iter().all(|p| (p.z + 1.0).abs() < 0.01), "on the drawn water: {laid:?}");
    }
    let Some((mut h, area)) = area_harness_on("paint-fill-street", "tcm02", Some(BUILDING)) else {
        return;
    };
    brush(&mut h, area, "tm_pl_domino01", Vec3::new(17.0, 11.0, 5.0));
    let (from, to) = (Vec3::new(15.0, 10.2, 5.0), Vec3::new(19.0, 10.9, 5.0));
    let laid = fill(&mut h, area, from, to, "street");
    covers(&laid, from.truncate(), to.truncate(), 0.3);
    assert!(laid.iter().all(|p| (p.z - 5.0).abs() < 0.01), "on the street: {laid:?}");
}
