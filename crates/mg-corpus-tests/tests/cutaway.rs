//! One opaque foreground wall as a tile or a static placeable. The
//! camera looks to the side, past a figure standing behind the wall.
use glam::{Vec2, Vec3};
use mg_area::pick::{Ray, project};
use mg_area::values::{Area, Look, Object, Tile};
use mg_area::{AreaModel, AreaScene, ObjectKind, View};
use mg_core::ResType;
use mg_image::Rgba;
use mg_preview::Preview;
use mg_render::{Camera, Cutaway, MeshState, Renderer, SunShadows, Targets};
use mg_resman::{LayerClass, MemContainer, ResKey};
use mg_testkit::corpus;

fn room() -> MemContainer {
    let mut files = MemContainer::new();
    for (name, rgb) in [
        ("test_front", [210, 65, 40]),
        ("test_back", [32, 88, 222]),
        ("test_ground", [50, 170, 50]),
        ("test_figure", [242, 200, 60]),
    ] {
        let img = Rgba { width: 2, height: 2, data: [rgb[0], rgb[1], rgb[2], 255].repeat(4) };
        files.insert(ResKey::parse(name, ResType::TGA).unwrap(), mg_image::tga::write(&img, false));
    }
    let mut add = |name: &str, class: &str, parts: &[(&str, &str)]| {
        let mut text = format!(
            "newmodel {name}\nsetsupermodel {name} NULL\nclassification {class}\nbeginmodelgeom {name}\nnode dummy {name}\n parent NULL\nendnode\n"
        );
        let hint = if name == "test_panel" { "renderhint NormalAndSpecMapped" } else { "" };
        for &(label, vertices) in parts {
            text.push_str(&format!("node trimesh {label}\n parent {name}\n bitmap {label}\n {hint}\n shadow 1\n ambient 1 1 1\n diffuse 1 1 1\n verts 4\n{vertices}\n tverts 4\n0 0 0\n1 0 0\n1 1 0\n0 1 0\n faces 2\n0 1 2 1 0 1 2 1\n0 2 3 1 0 2 3 1\nendnode\n"));
        }
        text.push_str(&format!("endmodelgeom {name}\ndonemodel {name}\n"));
        files.insert(ResKey::parse(name, ResType::MDL).unwrap(), text.into_bytes());
    };
    let floor = ("test_ground", "-10 -7 0\n10 -7 0\n10 6 0\n-10 6 0");
    let back = ("test_back", "-10 4 0\n10 4 0\n10 4 9\n-10 4 9");
    let wall = ("test_front", "-2.5 -3 0\n2.5 -3 0\n2.5 -3 4.5\n-2.5 -3 4.5");
    add("test_hall", "tile", &[floor, back]);
    add("test_wall", "tile", &[floor, back, wall]);
    add("test_panel", "character", &[wall]);
    add("test_actor", "character", &[("test_figure", "-0.35 0 0\n0.35 0 0\n0.35 0 2\n-0.35 0 2")]);
    files
}

fn save(img: &Rgba, name: &str) {
    let bytes = mg_image::png::write_rgba(img.width, img.height, &img.data).unwrap();
    std::fs::write(mg_testkit::output_dir("cutaway").join(format!("{name}.png")), bytes).unwrap();
}

const FEET: Vec3 = Vec3::new(5., 6., 0.);
const CAMERA: Camera = Camera {
    eye: Vec3::new(5., -3.5, 3.8),
    target: Vec3::new(7.1, 6., 1.0),
    fov_y: 0.85,
    near: 0.1,
    far: 100.,
};
const CUT: Cutaway =
    Cutaway { player: FEET, min_diameter: 0.4, max_diameter: 0.9, min_height: 1.0 };

/// Match the CPU pick rule against the actual hole. The wall is red,
/// the figure gold, the floor green and the back wall blue.
fn check_hits(off: &Rgba, on: &Rgba, clear: &Rgba) {
    let size = Vec2::new(off.width as f32, off.height as f32);
    let aspect = size.x / size.y;
    let opening = CUT.project(&CAMERA, aspect).unwrap();
    let mut seen = [0usize; 3];
    let mut disagreements = 0;
    let mut total = 0;
    let red = |p: [u8; 4]| u16::from(p[0]) > 2 * u16::from(p[1]) && p[0] > p[2];
    for y in 1..off.height - 1 {
        for x in 1..off.width - 1 {
            if !red(off.pixel(x, y)) {
                continue;
            }
            let ray =
                Ray::from_screen(&CAMERA, aspect, (Vec2::new(x as f32, y as f32) + 0.5) / size);
            let wall = ray.at((2.0 - ray.origin.y) / ray.dir.y);
            let hit = on.pixel(x, y);
            let cut = !red(hit);
            total += 1;
            disagreements += usize::from(cut != opening.cuts(wall));
            if cut {
                assert!(wall.z > 1.0);
                let behind = clear.pixel(x, y);
                assert_eq!(hit, behind, "unexpected surface at ({x},{y})");
                let [r, g, b, _] = hit;
                seen[if b > r && b > g {
                    0
                } else if g > r {
                    1
                } else {
                    2
                }] += 1;
            }
        }
    }
    eprintln!("opening: {seen:?} back, ground, figure; {disagreements} of {total} picks differ");
    assert!(seen.iter().all(|&n| n > 300), "{seen:?}");
    // The pick ray reconstructs the world point from two unprojections.
    // A few samples can round to the other side of the noisy edge.
    assert!(disagreements <= 10, "{disagreements} of {total}");
}

#[test]
fn foreground_walls_in_alternating_views() {
    let root = corpus!();
    let Some(gpu) = crate::area_common::gpu() else { return };
    let mut game = crate::area_common::shared_game(&root);
    game.resman.add(mg_resman::priority::MODULE, "room", LayerClass::Directory, room());
    for (samples, shaders) in [(1, true), (4, true), (1, false)] {
        let mut renderer = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, samples);
        renderer.game_shaders = shaders;
        renderer.game_programs = Some(Vec::new());
        let target = || Targets::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, samples, 480, 320);
        let (a, b) = (target(), target());
        for kind in ["tile", "static", "dynamic", "door", "creature"] {
            let fixed = matches!(kind, "tile" | "static");
            if !fixed && samples != 1 {
                continue;
            }
            let placed = |name: &str, position| {
                Object::new(ObjectKind::Placeable, position, 0., Look::Model(Preview::model(name)))
            };
            let mut objects = vec![placed("test_actor", FEET)];
            if kind != "tile" {
                objects.push(Object {
                    kind: match kind {
                        "door" => ObjectKind::Door,
                        "creature" => ObjectKind::Creature,
                        _ => ObjectKind::Placeable,
                    },
                    is_static: kind == "static",
                    ..placed("test_panel", Vec3::new(5., 5., 0.))
                });
            }
            let values =
                Area { width: 1, height: 1, tiles: vec![Tile::new(0)], objects, ..Area::default() };
            let mut area = AreaModel::from_values(&game, values, None);
            area.tiles[0].model =
                Some(if kind == "tile" { "test_wall" } else { "test_hall" }.into());
            let loaded = AreaScene::new(&gpu, &game, &area);
            let scene = |cutaway| {
                let view = View { lit: false, cutaway, ..View::of(&area) };
                let mut scene = loaded.scene(&area, &view);
                if !fixed {
                    // A caller can let moving objects receive shadows too.
                    for inst in &mut scene.instances {
                        inst.receives_shadows = true;
                    }
                }
                scene.area.ambient = Vec3::splat(0.75);
                scene.area.diffuse = Vec3::splat(0.25);
                scene.area.direction = Vec3::new(0.8, -0.3, 1.0).normalize();
                scene.shadows = Some(SunShadows { opacity: 0.7, fade_limit: 60. });
                scene
            };
            let closed = scene(None);
            let active = scene(Some(CUT));
            let shot = |renderer: &mut Renderer, scene: &mg_render::Scene, targets: &Targets| {
                renderer.render_targets(&gpu, &game.resman, scene, &CAMERA, targets);
                assert!(
                    renderer.game_shader_failures().is_empty(),
                    "{:?}",
                    renderer.game_shader_failures()
                );
                assert_eq!(renderer.drawn.game, if shaders { renderer.drawn.meshes } else { 0 });
                gpu.read_rgba(&targets.color)
            };
            let off = shot(&mut renderer, &closed, &b);
            if !fixed {
                let on = shot(&mut renderer, &active, &a);
                save(&on, &format!("{kind}-{samples}-{shaders}-on"));
                assert!(on == off, "{kind} receiving shadows must not dissolve");
                let at = project(&CAMERA, 1.5, FEET + Vec3::Z).unwrap();
                let ray = Ray::from_screen(&CAMERA, 1.5, at);
                let hole = CUT.project(&CAMERA, 1.5);
                assert!(
                    loaded.ray_hit_visible(&area, 1, &ray, None, hole.as_ref()).flatten().is_some()
                );
                continue;
            }
            let mut clear = closed.clone();
            for inst in &mut clear.instances {
                let mut state = MeshState::new(&inst.model);
                for (mesh, change) in inst.model.meshes.iter().zip(&mut state.meshes) {
                    change.hidden = inst.model.model.nodes[mesh.node].name == "test_front";
                }
                inst.state = Some(state.into());
            }
            // Keep the wall's cast shadow even in the unobstructed control.
            let unobstructed = shot(&mut renderer, &clear, &a);
            clear.cutaway = Some(CUT);
            assert!(unobstructed == shot(&mut renderer, &clear, &b));
            let on = shot(&mut renderer, &active, &a);
            let casters = renderer.drawn.sun_casters;
            if shaders {
                let programs = renderer.game_programs.as_ref().unwrap();
                let front = programs.iter().find(|p| p.node == "test_front").unwrap();
                let pair =
                    if kind == "tile" { ("vslit", "fslit") } else { ("vslit_nm", "fslit_nm") };
                assert_eq!((front.vs.as_str(), front.fs.as_str()), pair);
                assert!(front.no_discard, "the opening must leave the material opaque");
                assert!(programs.iter().any(|p| p.node == "test_figure" && p.no_discard));
            }
            assert!(off == shot(&mut renderer, &closed, &b));
            assert_ne!(casters, 0);
            assert_eq!(casters, renderer.drawn.sun_casters);
            if shaders {
                assert!(
                    renderer
                        .game_programs
                        .as_ref()
                        .unwrap()
                        .iter()
                        .any(|p| p.node == "test_front" && p.no_discard)
                );
            }
            let label = format!("{kind}-{samples}-{shaders}");
            save(&on, &format!("{label}-on"));
            save(&off, &format!("{label}-off"));
            save(&unobstructed, &format!("{label}-clear"));
            assert!(on != off, "{label}");
            let mark = renderer.game_pipelines_mark();
            // The same ray sees either the wall or the figure. The
            // selection pass must make precisely the same switch.
            let at = project(&CAMERA, 1.5, FEET + Vec3::Z).unwrap();
            let pixel = (at * Vec2::new(480., 320.)).as_uvec2();
            let full = (1u32 << a.samples) - 1;
            for (scene, picture, visible) in [(&active, &on, true), (&closed, &off, false)] {
                for actor in [false, true] {
                    let mut encoder = gpu.device.create_command_encoder(&Default::default());
                    let mask = renderer.render_targets_with_mask(
                        &gpu,
                        &game.resman,
                        scene,
                        &CAMERA,
                        &a,
                        &mut encoder,
                        |part| if actor { part.object == Some(0) } else { part.can_cut_away() },
                    );
                    let post = a.post_depth(&gpu, &mut encoder);
                    assert_eq!(post.texture().sample_count(), 1);
                    gpu.submit([encoder.finish()]);
                    assert!(*picture == gpu.read_rgba(&a.color), "{label}: picture changed");
                    let bits = gpu.read_rgba(mask.texture()).pixel(pixel.x, pixel.y);
                    assert_eq!(
                        u32::from_le_bytes(bits),
                        if visible == actor { full } else { 0 },
                        "{label}: cut {visible}, marked actor {actor}"
                    );
                }
            }
            if samples == 1 {
                check_hits(&off, &on, &unobstructed);
                let changed = |cut| scene(Some(cut));
                let raised = changed(Cutaway { min_height: 5., ..CUT });
                assert!(off == shot(&mut renderer, &raised, &a));
                let narrow = changed(Cutaway { min_diameter: 0.2, max_diameter: 0.35, ..CUT });
                let small = shot(&mut renderer, &narrow, &a);
                assert!(small != on && small != off);
                let moved = changed(Cutaway { player: FEET + 2.0 * Vec3::X, ..CUT });
                let other = shot(&mut renderer, &moved, &b);
                assert!(other != on && other != off);
                save(&other, &format!("{label}-moved"));
            }
            for i in 0..8 {
                let (first, second) = if i % 2 == 0 { (&a, &b) } else { (&b, &a) };
                assert!(on == shot(&mut renderer, &active, first));
                assert!(off == shot(&mut renderer, &closed, second));
            }
            assert!(renderer.game_pipelines_made_after(mark).is_empty());
            assert!(renderer.views_kept() <= 2);
            if shaders && samples == 1 && kind == "static" {
                let mut warm = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, samples);
                warm.game_shaders = true;
                let keys = renderer.game_pipelines_made();
                assert!(keys.iter().any(|k| k.ends_with('k')));
                assert_eq!(warm.prepare_game_pipelines(&gpu, &game.resman, &keys), keys.len());
                warm.wait_for_game_programs();
                let mark = warm.game_pipelines_mark();
                assert!(on == shot(&mut warm, &active, &a));
                assert!(off == shot(&mut warm, &closed, &b));
                assert_eq!(mark, warm.game_pipelines_mark());
            }
            if kind == "static" {
                let ray = Ray::from_screen(&CAMERA, 1.5, at);
                let hole = CUT.project(&CAMERA, 1.5);
                let live = mg_area::Live::default();
                let panel = loaded.prepare_pick_live(&area, 1, &live).unwrap();
                assert!(panel.ray_hit_visible(&ray, hole.as_ref()).is_none());
                assert_eq!(panel.ray_hit(&ray), loaded.ray_hit(&area, 1, &ray).unwrap());
                assert!(
                    loaded.ray_hit_visible(&area, 0, &ray, None, hole.as_ref()).flatten().is_some()
                );
                assert_eq!(loaded.ray_hit_visible(&area, 1, &ray, None, hole.as_ref()), Some(None));
                assert!(loaded.ray_hit_visible(&area, 1, &ray, None, None).flatten().is_some());
            }
        }
    }
}

/// Enabling the opening must preserve the material's treatment of alpha
/// elsewhere. An unlit decal on the same plane must open with the wall.
#[test]
fn opening_a_wall_preserves_solid_texels_and_cuts_decals() {
    use mg_render::Assets;
    let root = corpus!();
    let Some(gpu) = crate::area_common::gpu() else { return };
    for (kind, txi, fragment) in [
        ("reflect", "envmaptexture default", "fslit_nm"),
        ("cutout", "blending punchthrough", "fslit_nm"),
        ("decal", "decal 1", "fst"),
        ("decal-reflect", "decal 1\nenvmaptexture default", "fst_sm"),
        ("mixed", "decal 1", "fst"),
        ("custom", "", "test_cut"),
    ] {
        let mut game = crate::area_common::shared_game(&root);
        let mut files = room();
        let key = |ty| ResKey::parse("test_front", ty).unwrap();
        if kind == "mixed" {
            // This override, like the original, emits no keyhole factors.
            let vs = game.resman.shader("vsvt").unwrap();
            files.insert(ResKey::parse("vsvt", ResType::SHD).unwrap(), vs.into_bytes());
        } else if kind == "custom" {
            files.insert(
                key(ResType::MTR),
                b"customshaderVS vsvt\ncustomshaderFS test_cut\n".to_vec(),
            );
            let fs = br#"#define SHADER_TYPE 2
#define FORCE_ALLOW_DISCARD 1
#include "inc_common"
#if NO_DISCARD == 1
uniform lowp float fAlphaDiscardValue;
#endif
void main() {
    if (fAlphaDiscardValue > 0.1) discard;
    gl_FragColor = vec4(1.0, 0.0, 0.0, 1.0);
}"#;
            files.insert(ResKey::parse(fragment, ResType::SHD).unwrap(), fs.to_vec());
        } else if fragment == "fslit_nm" {
            // Same low alpha, different meaning. With an environment
            // map it is reflectivity, even when the program ignores the
            // map. Without one, the texture is a cutout.
            files.insert(
                key(ResType::MTR),
                b"customshaderVS vslit_nm\ncustomshaderFS fslit_nm\n".to_vec(),
            );
            let img = Rgba { width: 2, height: 2, data: [220, 60, 30, 16].repeat(4) };
            files.insert(key(ResType::TGA), mg_image::tga::write(&img, true));
        }
        files.insert(key(ResType::TXI), txi.as_bytes().to_vec());
        game.resman.add(mg_resman::priority::MODULE, "room", LayerClass::Directory, files);
        let values = Area { width: 1, height: 1, tiles: vec![Tile::new(0)], ..Default::default() };
        let mut area = AreaModel::from_values(&game, values, None);
        area.tiles[0].model = Some("test_wall".into());
        let loaded = AreaScene::new(&gpu, &game, &area);
        let mut scene = loaded.scene(&area, &View { lit: false, ..View::of(&area) });
        scene.area.ambient = Vec3::ONE;
        let mut renderer = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        renderer.game_shaders = true;
        renderer.game_programs = Some(Vec::new());
        let mut shot = |which, cutaway| {
            scene.cutaway = cutaway;
            let img = renderer.render_image(&gpu, &game.resman, &scene, &CAMERA, 480, 320);
            save(&img, &format!("material-{kind}-{which}"));
            let failures = renderer.game_shader_failures();
            assert!(failures.is_empty(), "{failures:?}");
            assert_eq!(renderer.drawn.game, renderer.drawn.meshes);
            let programs = renderer.game_programs.as_ref().unwrap();
            let front = programs.iter().find(|p| p.node == "test_front").unwrap();
            assert_eq!(front.fs, fragment);
            img
        };
        let closed = shot("closed", None);
        let opened = shot("open", Some(CUT));
        assert!(closed == shot("again", None), "{kind} did not close");
        if kind == "mixed" {
            assert!(closed.pixel(160, 165)[0] > 180);
            assert!(closed == opened, "a partial override must keep both stages compatible");
            continue;
        }
        if matches!(kind, "cutout" | "custom") {
            assert!(closed.pixel(35, 80)[2] > 180);
            assert!(opened == closed, "a discarded texel became visible");
            continue;
        }
        // Away from the opening, the wall stays solid. The opening
        // itself shows the blue rear wall.
        let edge = closed.pixel(35, 80);
        assert!(edge[0] > edge[2]);
        assert_eq!(opened.pixel(35, 80), edge, "{kind}");
        assert!(closed.pixel(160, 165)[0] > 180);
        assert!(opened.pixel(160, 165)[2] > 180, "{kind}");
    }
}
