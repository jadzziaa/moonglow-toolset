//! Two columns of dense grass. The eastern tiles turn a quarter, with a
//! mover on the seam. The grass is the only visible geometry.

use std::ops::Range;
use std::time::{Duration, Instant};

use glam::Vec3;
use mg_area::grass::GrassLook;
use mg_area::values::{Area, Tile};
use mg_area::{AreaModel, AreaScene, GrassMover, GrassOptions, Live, Sight, View};
use mg_core::ResType;
use mg_render::{Camera, Instance, Renderer, Scene};
use mg_resman::{LayerClass, MemContainer, ResKey, ResMan, priority};
use mg_rules::GameData;

fn field() -> (GameData, AreaModel) {
    let mut files = MemContainer::new();
    let model = b"newmodel lawn
setsupermodel lawn NULL
classification tile
beginmodelgeom lawn
node dummy lawn
  parent NULL
endnode
node aabb ground
  parent lawn
  verts 4
    -5 -5 0
     5 -5 0
     5  5 0
    -5  5 0
  faces 2
    0 1 2 1 0 0 0 3
    0 2 3 1 0 0 0 3
endnode
endmodelgeom lawn
donemodel lawn
";
    files.insert(ResKey::parse("lawn", ResType::MDL).unwrap(), model.to_vec());
    // A 32 by 32 TGA, four tufts of blades growing lighter at the tips.
    let mut blades = vec![0_u8, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 32, 0, 32, 0, 32, 8];
    for y in 0..32 {
        for x in 0..32 {
            let v = y % 16;
            let alpha = if (x % 4) * 4 < v { 0 } else { 255 };
            blades.extend([26, 76 + 11 * v, 38 + 4 * v, alpha]);
        }
    }
    files.insert(ResKey::parse("blades", ResType::TGA).unwrap(), blades);
    let mut rm = ResMan::new();
    rm.add(priority::KEY, "field", LayerClass::Key, files);
    let game = GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH));
    let mut area = AreaModel::from_values(
        &game,
        Area { width: 2, height: 5, tiles: vec![Tile::new(0); 10], ..Default::default() },
        None,
    );
    for tile in &mut area.tiles {
        tile.model = Some("lawn".into());
        tile.orientation = tile.column as u8;
    }
    area.lighting.wind_power = 2;
    area.grass.push((
        3,
        GrassLook {
            texture: "blades".into(),
            density: 18.0,
            height: 0.9,
            ambient: [1.0; 3],
            diffuse: [1.0; 3],
        },
    ));
    (game, area)
}

fn grass(scene: &Scene) -> impl Iterator<Item = &Instance> {
    scene.instances.iter().filter(|i| i.grass)
}

fn same_grass(a: &Scene, b: &Scene) {
    assert_eq!(grass(a).count(), grass(b).count());
    for (left, right) in grass(a).zip(grass(b)) {
        assert_eq!(left.model.id, right.model.id);
        assert_eq!(left.transform, right.transform);
        assert_eq!(left.pose, right.pose);
        assert!(left.state == right.state, "the grass vertices or visibility changed");
    }
}

fn view(area: &AreaModel, camera: &Camera) -> View {
    View {
        grass: Some(Sight::of(camera, 1.5)),
        lit: false,
        sky: false,
        time: 1.0,
        ..View::of(area)
    }
}

/// Check both orientations in world space. The two feet of every card
/// stay anchored and each changed top leans away from the same point.
fn check_seam(base: &Scene, pressed: &Scene, actor: GrassMover) {
    let mut changed = [0, 0];
    for (before, after) in grass(base).zip(grass(pressed)) {
        assert_eq!(before.model.id, after.model.id);
        assert_eq!(before.pose, after.pose);
        if after.transform.w_axis.y > 10.0 {
            assert!(after.state.is_none(), "an untouched tile got new vertices");
            continue;
        }
        let mesh = before.model.mesh_data(0).unwrap();
        let vertices = after.state.as_ref().unwrap().meshes[0].vertices.as_ref().unwrap();
        let world = after.transform;
        for (card, drawn) in
            mesh.vertices.as_chunks::<4>().0.iter().zip(vertices.as_chunks::<4>().0)
        {
            assert_eq!(card[0], drawn[0].pos);
            assert_eq!(card[1], drawn[1].pos);
            if card[2] == drawn[2].pos {
                continue;
            }
            let foot = (Vec3::from(card[0]) + Vec3::from(card[1])) * 0.5;
            let away = world.transform_point3(foot).truncate() - actor.position.truncate();
            let lean = world.transform_vector3(Vec3::from(drawn[2].pos) - Vec3::from(card[2]));
            assert!(away.length() <= actor.radius + 1e-4);
            assert!(lean.z <= 0.0 && lean.truncate().dot(away) >= -1e-5);
            changed[usize::from(world.w_axis.x > 10.0)] += 1;
        }
    }
    assert!(changed.iter().all(|&n| n > 0), "tufts changed on either side {changed:?}");
}

/// The pictures go to `grass-controls/` in the test output.
#[test]
fn grass_at_a_seam() {
    let Some(gpu) = crate::gpu() else { return };
    let (game, area) = field();
    let mut loaded = AreaScene::new(&gpu, &game, &area);
    let camera = Camera {
        eye: Vec3::new(10.0, -4.0, 12.0),
        target: Vec3::new(10.0, 11.0, 0.0),
        fov_y: 1.04,
        near: 0.1,
        far: 500.0,
    };
    let front = view(&area, &camera);
    let back =
        Camera { eye: Vec3::new(10.0, 54.0, 12.0), target: Vec3::new(10.0, 39.0, 0.0), ..camera };
    let live = Live::default();
    let actor = GrassMover { position: Vec3::new(10.0, 5.0, 0.0), radius: 3.5 };
    let east = GrassMover { position: Vec3::new(15.0, 5.0, 0.0), ..actor };
    let still = GrassOptions { movers: &[actor], ..Default::default() };
    let moved = GrassOptions { movers: &[east], ..Default::default() };
    let hard = GrassOptions { distance: Some(30.0), ..Default::default() };
    let soft = GrassOptions { soft_edge: 6.0, ..hard };
    let dir = mg_testkit::scratch_dir("grass-controls");
    let mut renderer = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    renderer.game_shaders = false;
    let (w, h) = (720, 480);
    let mut picture = |name: &str, scene: &Scene, camera: &Camera| {
        let image = renderer.render_image(&gpu, &game.resman, scene, camera, w, h);
        let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
        for p in image.data.as_chunks::<4>().0 {
            ppm.extend_from_slice(&p[..3]);
        }
        std::fs::write(dir.join(format!("{name}.ppm")), ppm).unwrap();
        image.data
    };
    let ordinary = loaded.scene(&area, &front);
    let base = picture("ordinary", &ordinary, &camera);
    let show = |options| loaded.scene_with_grass(&area, &front, Some(&live), options);
    let elsewhere = GrassOptions {
        movers: &[
            GrassMover { position: actor.position + 6.0 * Vec3::Z, ..actor },
            GrassMover { radius: f32::INFINITY, ..actor },
            GrassMover { position: Vec3::NAN, ..actor },
        ],
        soft_edge: 5.0,
        ..Default::default()
    };
    let unaffected = show(elsewhere);
    same_grass(&ordinary, &unaffected);
    let pressed = show(still);
    check_seam(&ordinary, &pressed, actor);
    let seam = picture("seam", &pressed, &camera);
    let gust = loaded.scene_with_grass(&area, &View { time: 3.0, ..front }, None, still);
    let wind = picture("wind", &gust, &camera);
    let shifted = picture("east", &show(moved), &camera);
    let both = GrassOptions { movers: &[actor, east], ..soft };
    let together = picture("both", &show(both), &camera);
    let cut = picture("hard", &show(hard), &camera);
    let faded = picture("soft", &show(soft), &camera);
    let facing_back = loaded.scene_with_grass(&area, &view(&area, &back), None, soft);
    let reversed = picture("back", &facing_back, &back);

    // Metal can round a few samples differently even on a repeat draw
    // of the same scene. Sum each pixel's largest channel change.
    // Repeats varied by less than two full channel swings. The smallest
    // intended change exceeded 1,500 on both shader paths.
    const NOISE: usize = 4 * 255;
    const VISIBLE: usize = 500 * 255;
    let (w, h) = (w as usize, h as usize);
    let difference = |a: &[u8], b: &[u8], xs: Range<usize>, ys: Range<usize>| {
        a.as_chunks::<4>()
            .0
            .iter()
            .zip(b.as_chunks::<4>().0)
            .enumerate()
            .filter(|(i, _)| xs.contains(&(i % w)) && ys.contains(&(i / w)))
            .map(|(_, (p, q))| (0..4).map(|c| p[c].abs_diff(q[c])).max().unwrap() as usize)
            .sum::<usize>()
    };
    let same_picture = |name: &str, a: &[u8], b: &[u8]| {
        let diff = difference(a, b, 0..w, 0..h);
        assert!(diff <= NOISE, "{name} changed by {diff}");
    };
    for (name, expected, image, actual) in [
        ("still", &pressed, &seam, show(still)),
        ("withdrawn", &ordinary, &base, show(GrassOptions::default())),
        ("ordinary-again", &ordinary, &base, loaded.scene_live(&area, &front, &live)),
    ] {
        same_grass(expected, &actual);
        same_picture(name, image, &picture(name, &actual, &camera));
    }

    // The seam is in the foreground. The 30 m boundary runs through
    // the upper half. The far end of the field fills the top sixth.
    assert!(difference(&wind, &seam, 0..w, 0..h) > VISIBLE);
    for half in [0..w / 2, w / 2..w] {
        assert!(difference(&base, &seam, half, h / 2..h) > VISIBLE);
    }
    assert!(difference(&base, &shifted, 0..w / 2, 0..h) <= NOISE);
    assert!(difference(&base, &shifted, w / 2..w, h / 2..h) > VISIBLE);
    assert!(difference(&together, &shifted, 0..w / 2, h / 2..h) > VISIBLE);
    assert!(difference(&base, &faded, 0..w, h / 2..h) <= NOISE);
    assert!(difference(&cut, &faded, 0..w, h / 6..h / 2) > VISIBLE);
    assert!(difference(&base, &cut, 0..w, 0..h / 6) > VISIBLE);
    for image in [&cut, &faded, &reversed, &together] {
        assert!(image[..w * 4 * (h / 6)].as_chunks::<4>().0.iter().all(|p| p[..3] == [0; 3]));
        assert!(image[w * 4 * (h / 2)..].as_chunks::<4>().0.iter().any(|p| p[1] > 30));
    }
    assert!(grass(&facing_back).all(|i| i.transform.w_axis.y > 20.0));
    let disabled = View { grass: None, ..front };
    assert_eq!(grass(&loaded.scene_with_grass(&area, &disabled, None, both)).count(), 0);

    let mut other = area.clone();
    other.grass.clear();
    loaded.update(&gpu, &game, &other);
    assert_eq!(grass(&loaded.scene_with_grass(&other, &front, None, still)).count(), 0);
    loaded.update(&gpu, &game, &area);
    let restored = loaded.scene(&area, &front);
    assert!(grass(&restored).all(|i| i.state.is_none()));
    same_picture("restored", &base, &picture("restored", &restored, &camera));
}

/// While distant tiles wait for a merged model they draw just a prefix
/// of each skin. The same tuft must respond after merging, on both faces.
#[test]
fn grass_before_and_after_the_far_chunks_are_ready() {
    let Some(gpu) = crate::gpu() else { return };
    let (game, area) = field();
    let mut loaded = AreaScene::new(&gpu, &game, &area);
    let camera = Camera {
        eye: Vec3::new(10.0, -300.0, 8.0),
        target: Vec3::new(10.0, 25.0, 0.0),
        fov_y: 0.9,
        near: 0.1,
        far: 500.0,
    };
    let far = view(&area, &camera);
    let plain = loaded.scene(&area, &far);
    assert_eq!(grass(&plain).count(), area.tiles.len());
    let tile = grass(&plain).next().unwrap();
    let corners = &tile.model.mesh_data(0).unwrap().vertices;
    let foot = (Vec3::from(corners[0]) + Vec3::from(corners[1])) * 0.5;
    let actor = GrassMover {
        position: tile.transform.transform_point3(foot) + 0.05 * Vec3::Z,
        radius: 1.0,
    };
    let opts = GrassOptions { movers: &[actor], ..Default::default() };
    let tiles = loaded.scene_with_grass(&area, &far, None, opts);
    let first = grass(&tiles).next().unwrap();
    let changed = first.state.as_ref().unwrap().meshes[0].vertices.as_ref().unwrap();
    assert!(changed.len() < corners.len());
    assert_eq!(changed.len() * 3, tile.model.meshes[0].index_count as usize);
    assert!(changed[2].pos[2] < corners[2][2]);

    let deadline = Instant::now() + Duration::from_secs(30);
    while loaded.grow_grass(&gpu, &area, &far.grass.unwrap()) {
        assert!(Instant::now() < deadline, "waiting for two grass chunks");
        std::thread::sleep(Duration::from_millis(5));
    }
    let chunks = loaded.scene_with_grass(&area, &far, None, opts);
    assert_eq!(grass(&chunks).count(), 2);
    let chunk = grass(&chunks).next().unwrap();
    assert!(chunk.model.meshes[0].skin.is_none());
    let mesh = chunk.model.mesh_data(0).unwrap();
    let vertices = chunk.state.as_ref().unwrap().meshes[0].vertices.as_ref().unwrap();
    let tip = first.transform.transform_point3(changed[2].pos.into());
    assert!(tip.distance(chunk.transform.transform_point3(vertices[2].pos.into())) < 1e-4);
    let split = mg_mdl::compile::handedness_split(mesh).unwrap();
    assert!(!split.copies.is_empty());
    for (i, &original) in split.copies.iter().enumerate() {
        assert_eq!(vertices[mesh.vertices.len() + i].pos, vertices[original as usize].pos);
    }
    assert!(grass(&chunks).last().unwrap().state.is_none());
    let limited = GrassOptions { distance: Some(30_000_f32.sqrt()), soft_edge: 5.0, ..opts };
    assert_eq!(grass(&loaded.scene_with_grass(&area, &far, None, limited)).count(), 0);
    let restored = loaded.scene(&area, &far);
    assert!(grass(&restored).all(|i| i.state.is_none()));
    assert_eq!(grass(&restored).next().unwrap().model.id, chunk.model.id);
}
