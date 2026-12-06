//! The area view's grid: its pictures from the angles builders use it at.

use crate::common::*;

/// The views the grid's pictures are taken from: name, yaw, pitch and
/// distance (as builders tilt it, from above, low enough to turn it red,
/// and far).
const VIEWS: [(&str, f32, f32, f32); 4] = [
    ("tilted", -2.2, 0.85, 45.0),
    ("above", -std::f32::consts::FRAC_PI_2, 1.5695, 45.0),
    ("low", -2.2, 0.3, 45.0),
    ("far", -2.2, 0.85, 140.0),
];

/// The area view of `area` from `view` (yaw, pitch, distance) over
/// `target`, with `squares` across each tile of its grid, at a fixed
/// clock with the objects still, so that two runs give the same picture.
fn grid_picture(
    h: &mut Harness<'_, Moonglow>,
    area: ResRef,
    target: glam::Vec3,
    (yaw, pitch, distance): (f32, f32, f32),
    squares: u8,
) -> image::RgbaImage {
    {
        let v = h.state_mut().area_views.get_mut(&area).unwrap();
        v.grid_squares = squares;
        v.set_clock(10.0);
        let o = v.orbit.as_mut().unwrap();
        (o.target, o.yaw, o.pitch, o.distance) = (target, yaw, pitch, distance);
    }
    h.hover_at(egui::pos2(5.0, 5.0));
    h.run_steps(4);
    let r = h.state().area_views[&area].rect;
    let ppp = h.ctx.pixels_per_point();
    let img = h.render().expect("render");
    crop_rect(&img, r, ppp, 2.0)
}

/// Saves the area view of `area` from each of [`VIEWS`] under `dir`, as
/// `PREFIX-VIEW-SIDE.png`, at each of `$MG_GRID_SQUARES` (squares across
/// a tile, `1,2,4,5,10` unless given).
fn grid_pictures(
    h: &mut Harness<'_, Moonglow>,
    area: ResRef,
    target: glam::Vec3,
    dir: &std::path::Path,
    prefix: &str,
) {
    let squares: Vec<u8> = std::env::var("MG_GRID_SQUARES")
        .unwrap_or_else(|_| "1,2,4,5,10".into())
        .split(',')
        .map(|n| n.trim().parse().expect("MG_GRID_SQUARES: numbers"))
        .collect();
    for n in squares {
        let side = mg_ui::area_view::grid_square_side(n);
        for (name, yaw, pitch, distance) in VIEWS {
            let img = grid_picture(h, area, target, (yaw, pitch, distance), n);
            img.save(dir.join(format!("{prefix}-{name}-{side}m.png"))).unwrap();
        }
    }
}

/// Overlays › Subdivide draws its squares: from above, the 2.5 m grid
/// adds lines to the 5 m one (each tile's lines as strong in both); far
/// away, where its squares would run together, the two look alike.
#[test]
fn subdivisions_show_close_and_fade_far() {
    let Some((mut h, area)) = area_harness("grid-subdivisions") else { return };
    h.state_mut().settings.still_objects = true;
    let target = h.state().area_views[&area].orbit.unwrap().target;
    let above = (-std::f32::consts::FRAC_PI_2, 1.5695, 40.0);
    let (five, two_and_a_half) = (
        grid_picture(&mut h, area, target, above, 2),
        grid_picture(&mut h, area, target, above, 4),
    );
    let changed = five.pixels().zip(two_and_a_half.pixels()).filter(|(a, b)| a != b).count();
    assert!(changed > 500, "the 2.5 m squares' lines drawn: {changed} pixels");
    let far = (-std::f32::consts::FRAC_PI_2, 1.5695, 900.0);
    let (five, two_and_a_half) =
        (grid_picture(&mut h, area, target, far, 2), grid_picture(&mut h, area, target, far, 4));
    assert!(five == two_and_a_half, "far away, neither grid's squares drawn");
}

/// Pictures of the header's Subdivide: the Overlays popover (the Main
/// board's width) and, unfolded (WideArea), the Grid toggle's held menu,
/// in `target/test-output/grid-subdivide/ui/`.
#[test]
#[ignore = "pictures to look at: cargo test -p mg-ui --test app grid::subdivide_ui_looks -- --ignored"]
fn subdivide_ui_looks() {
    let Some((mut h, area)) = area_harness("grid-subdivide-ui") else { return };
    let dir = mg_testkit::test_output().join("grid-subdivide").join("ui");
    std::fs::create_dir_all(&dir).unwrap();
    h.state_mut().area_views.get_mut(&area).unwrap().grid_squares = 4;
    h.set_size(egui::vec2(1400.0, 800.0));
    h.run_steps(4);
    area_tool(&mut h, "Subdivide grid");
    h.run_steps(3);
    h.render().expect("render").save(dir.join("overlays-popover.png")).unwrap();
    area_tool(&mut h, "Subdivide grid").click();
    h.run_steps(3);
    h.render().expect("render").save(dir.join("overlays-subdivide-list.png")).unwrap();
    close_area_popover(&mut h);
    close_area_popover(&mut h);
    h.set_size(egui::vec2(3000.0, 800.0));
    h.run_steps(6);
    h.get_by_label(AREA_HEADER).get_by_label("Grid").click_secondary();
    h.run_steps(3);
    h.render().expect("render").save(dir.join("wide-grid-menu.png")).unwrap();
}

/// Pictures of the grid, on the flat test tileset and on a stock area
/// with raised ground and textures (Chapter1's `graveyard`, rural): in
/// `target/test-output/grid-subdivide/$MG_GRID_TAG/` (`now` unless
/// given), to compare by eye and file by file.
#[test]
#[ignore = "pictures to look at: MG_GRID_TAG=name cargo test -p mg-ui --test app grid -- --ignored"]
fn grid_looks() {
    let Some(root) = mg_testkit::nwn_root() else { return };
    let tag = std::env::var("MG_GRID_TAG").unwrap_or_else(|_| "now".into());
    let dir = mg_testkit::test_output().join("grid-subdivide").join(tag);
    std::fs::create_dir_all(&dir).unwrap();
    // The flat test tileset.
    {
        let Some((mut h, area)) = area_harness_sized("grid-looks-flat", "ttr01", None, 8) else {
            return;
        };
        h.state_mut().settings.still_objects = true;
        h.set_size(egui::vec2(1400.0, 900.0));
        game_shaders_ready(&mut h);
        grid_pictures(&mut h, area, glam::Vec3::new(40.0, 40.0, 0.0), &dir, "flat");
    }
    // The stock area, its scripts and creatures left out.
    let source = mg_module::Module::open(&root.join("data/nwm/Chapter1.nwm")).unwrap();
    let from = ResRef::from_str("graveyard").unwrap();
    let are = source.gff(&ResKey::new(from, ResType::ARE)).unwrap().unwrap();
    let tileset = are.root.resref("Tileset").unwrap().to_string();
    let (w, d) = (are.root.int("Width").unwrap(), are.root.int("Height").unwrap());
    let prepare = |m: &mut mg_module::Module, _: &mg_rules::GameData, area: ResRef| {
        let read = |t| source.gff(&ResKey::new(from, t)).unwrap().unwrap();
        let (mut are, mut git) = (read(ResType::ARE), read(ResType::GIT));
        are.root.set("ResRef", mg_gff::Value::resref(area));
        for label in ["OnEnter", "OnExit", "OnHeartbeat", "OnUserDefined"] {
            are.root.set(label, mg_gff::Value::resref(ResRef::EMPTY));
        }
        git.root.set("Creature List", mg_gff::Value::List(Vec::new()));
        m.set_gff(ResKey::new(area, ResType::ARE), &are).unwrap();
        m.set_gff(ResKey::new(area, ResType::GIT), &git).unwrap();
    };
    let side = w.max(d) as u32;
    let Some((mut h, area)) =
        area_harness_with("grid-looks-stock", &tileset, None, side, None, &prepare)
    else {
        return;
    };
    h.state_mut().settings.still_objects = true;
    h.set_size(egui::vec2(1400.0, 900.0));
    game_shaders_ready(&mut h);
    let middle = glam::Vec3::new(w as f32 * 5.0, d as f32 * 5.0, 0.0);
    grid_pictures(&mut h, area, middle, &dir, "stock");
}
