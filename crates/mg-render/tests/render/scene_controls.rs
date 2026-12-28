//! Views that share one renderer, including their models and materials.
use super::*;

/// A plate of armor and a piece of scenery use one material. The plate's
/// alpha is a reflection mask, the pane on the right really is transparent.
/// The two instances share the same GPU model, including its slot cache.
#[test]
fn turning_off_a_reflection_leaves_the_plate_solid() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    assets.solid("metal", [128, 128, 128, 0]);
    assets.solid("clear", [128, 128, 128, 0]);
    assets.txis.insert("metal".into(), mg_image::txi::Txi::parse(b"envmaptexture red\n"));
    assets.materials.insert("armor".into(), mg_image::mtr::Mtr::parse(b"texture0 metal\n"));
    assets.materials.insert(
        "custom".into(),
        mg_image::mtr::Mtr::parse(b"texture0 metal\ncustomshaderVS vslit\ncustomshaderFS fscoat\n"),
    );
    // Use the same alpha both ways in the stock pairs. A non-reflective
    // program that samples the mask as opacity would cut the whole plate.
    assets.shaders.insert("vslit_sm".into(), assets.shaders["vslit"].clone());
    for (fs, color) in [
        ("fslit_sm", "vec4(mix(texture2D(texUnitEnv, vUv).rgb, base.rgb, base.a), 1.0)"),
        ("fslit", "base"),
        // A custom shader can read the map even without checking texEnvBound.
        ("fscoat", "vec4(base.rgb * base.a + texture2D(texUnitEnv, vUv).rgb, 1.0)"),
    ] {
        assets.shaders.insert(
            fs.into(),
            format!(
                r#"
#define SHADER_TYPE 2
uniform sampler2D texUnit0;
uniform sampler2D texUnitEnv;
varying vec2 vUv;
void main() {{
    vec4 base = texture2D(texUnit0, vUv);
    gl_FragColor = {color};
    if (gl_FragColor.a < 0.2) discard;
}}"#
            ),
        );
    }
    let (_, camera) = clip_space_scene(&gpu);
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let dir = mg_testkit::output_dir("scene-controls");
    let at = |x| Vec3::new(x, 0.0, 1.0);
    for (source, material) in [("txi", Some("armor")), ("object", None), ("custom", Some("custom"))]
    {
        let mut plate = standing_quad_with_material(&gpu, "clear", material, at(-2.5), 1.);
        if material.is_none() {
            plate.env_map = Some("red".into());
        }
        let mut scenery = plate.clone();
        scenery.transform.w_axis.x = 0.;
        let mut scene = Scene {
            instances: vec![plate, scenery, standing_quad(&gpu, "clear", at(2.5), 1.)],
            area: AreaLight { ambient: Vec3::splat(0.25), diffuse: Vec3::ZERO, direction: Vec3::Z },
            background: [0., 1., 0.],
            ..Default::default()
        };
        for game in [false, true] {
            r.game_shaders = game;
            let mut shot = |off: bool| {
                scene.instances[0].suppress_reflections = off;
                scene.instances[2].suppress_reflections = off;
                let image = r.render_image(&gpu, &assets, &scene, &camera, 192, 128);
                save(&image, &dir.join(format!("{source}-{game}-{off}.png")));
                if game {
                    assert!(r.game_shader_failures().is_empty(), "{:?}", r.game_shader_failures());
                    assert!(r.drawn.game >= 3, "{:?}", r.drawn);
                }
                image
            };
            let normal = shot(false);
            let no_map = shot(true);
            assert_eq!(normal.data, shot(false).data);
            let [armor, other, glass] = [58, 96, 134].map(|x| no_map.pixel(x, 64));
            assert!(normal.pixel(58, 64)[0] > normal.pixel(58, 64)[1] + 8);
            assert_eq!(other, normal.pixel(96, 64));
            assert_eq!(glass[..3], [0, 255, 0]);
            assert!(armor[0] > 32 && armor[0].abs_diff(armor[1]) < 4, "{armor:?}");
        }
    }
}

/// Two meshes with disjoint clusters bigger than the largest setting.
/// Read back the draw count, the compiled array bound and the last
/// selected light (including a test of the legacy arrays).
#[test]
fn alternating_views_keep_each_mesh_s_own_light_limit() {
    use mg_render::Lighting;
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    assets.opaque("white", [255; 3]);
    assets.shaders.insert(
        "fslit".into(),
        r#"
#define SHADER_TYPE 2
uniform int numLights;
uniform vec4 lightPosition[MAX_NUM_LIGHTS];
#if GAMMA_CORRECTION
uniform vec4 lightColor[MAX_NUM_LIGHTS];
#else
uniform vec4 lightAmbient[MAX_NUM_LIGHTS];
uniform vec4 lightDiffuse[MAX_NUM_LIGHTS];
uniform float lightQuadraticAtten[MAX_NUM_LIGHTS];
#endif
void main() {
    int i = numLights - 1;
    float side = lightPosition[i].x < 0.0 ? 0.25 : 0.5;
#if GAMMA_CORRECTION && FRAGMENT_LIGHTING
    if (lightColor[i].a != -4.0 || lightColor[i].b > 0.0) side = 0.0;
#elif !GAMMA_CORRECTION && !FRAGMENT_LIGHTING
    side += 0.25;
    if (lightAmbient[i].r + lightAmbient[i].g <= 0.0 || lightDiffuse[i].b != 0.0 ||
        abs(lightQuadraticAtten[i] - 6.5) > 0.001) side = 0.0;
#else
    side = 0.0;
#endif
    gl_FragColor = vec4(float(numLights) / 255.0, float(MAX_NUM_LIGHTS) / 255.0, side, 1.0);
}
"#
        .into(),
    );
    let (_, camera) = clip_space_scene(&gpu);
    let mut scene = Scene {
        area: AreaLight { ambient: Vec3::ZERO, diffuse: Vec3::ZERO, direction: -Vec3::Y },
        ..Default::default()
    };
    let points = [Vec3::new(-2.5, 0., 1.), Vec3::new(2.5, 0., 1.)];
    for (&at, channel) in points.iter().zip([Vec3::X, Vec3::Y]) {
        scene.instances.push(standing_quad(&gpu, "white", at, 0.65));
        // The nearest lamp comes first but has lower priority.
        scene.lights.push(PointLight::new(at, Vec3::Z, 1., false, 5));
        scene
            .lights
            .extend([PointLight::new(at - Vec3::Y * 0.1, channel * 0.05, 1., true, 1); 130]);
    }
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let dir = mg_testkit::output_dir("scene-controls");
    let sample = |image: &mg_image::Rgba| [26, 101].map(|x| image.pixel(x, 64));
    let mut first = None;
    let mut previous = 0;
    for n in [3, 8, 16, 32, 64, 128, 3] {
        if !Lighting::supports(&gpu, n) {
            assert!(Lighting::new(&gpu, true, n, 2., 1.5, 0.2).is_err());
            continue;
        }
        for enhanced in [true, false] {
            scene.lighting = Some(Lighting::new(&gpu, enhanced, n, 2., 1.5, 0.2).unwrap());
            r.game_shaders = true;
            let card = r.render_image(&gpu, &assets, &scene, &camera, 128, 128);
            assert_eq!(r.game_shader_failures(), &[]);
            assert_eq!(r.drawn.game, 2);
            let sides = if enhanced { [64, 128] } else { [128, 191] };
            assert_eq!(sample(&card), sides.map(|s| [n as u8, n as u8, s, 255]), "{n} {enhanced}");
            if !enhanced {
                continue;
            }
            r.game_shaders = false;
            let image = r.render_image(&gpu, &assets, &scene, &camera, 128, 128);
            save(&image, &dir.join(format!("lights-{n}.png")));
            let [left, right] = sample(&image);
            assert!(left[0] > 0 && left[1] == 0 && left[2] == 0, "{n}: {left:?}");
            assert_eq!(right, [0, left[0], 0, 255]);
            let tint = mg_render::tint_light(&scene, points[0]);
            let single = 0.05f32.powf(2.2) * 0.9975
                / (1.5f32.powf(-2.2) + 0.01 * (0.2f32.powf(-2.2) - 1.5f32.powf(-2.2)));
            assert!(
                tint.distance(Vec3::X * (single * n as f32).powf(1. / 2.2)) < 1e-5,
                "{n}: {tint}"
            );
            if n == 3 {
                if let Some(first) = first.replace(image.data.clone()) {
                    assert_eq!(image.data, first);
                }
            } else {
                assert!(left[0] > previous, "{n}: {left:?} after {previous}");
            }
            previous = left[0];
        }
    }
    assert!(first.is_some());
    let made = r.game_shader_stats().pipelines;
    scene.lighting = None;
    r.game_shaders = true;
    let ordinary = r.render_image(&gpu, &assets, &scene, &camera, 128, 128);
    assert_eq!(sample(&ordinary)[0], [32, 32, 64, 255]);
    assert_eq!(made, r.game_shader_stats().pipelines);
    assert!(!Lighting::supports(&gpu, usize::MAX));
    for (count, cutoff, max, at) in [
        (0, 2., 1.5, 0.2),
        (33, 2., 1.5, 0.2),
        (256, 2., 1.5, 0.2),
        (32, 0., 1.5, 0.2),
        (32, 10.1, 1.5, 0.2),
        (32, f32::NAN, 1.5, 0.2),
        (32, 2., 0.9, 0.2),
        (32, 2., 5.1, 0.2),
        (32, 2., 1.5, 0.009),
        (32, 2., 1.5, f32::INFINITY),
    ] {
        assert!(Lighting::new(&gpu, true, count, cutoff, max, at).is_err());
    }
}

/// Feed stock shaders and the fallback the same lamp. Its radius is one
/// meter. Change one factor at a time and return to the unmodified scene.
#[test]
fn light_falloff_follows_the_view() {
    let root = mg_testkit::corpus!();
    let Some(gpu) = gpu() else { return };
    let rm = mg_testkit::shared_resman(&mg_resman::GameInstall::new(&root, None, "en")).unwrap();
    let mut own = TestAssets::default();
    own.opaque("swatch", [255; 3]);
    let assets = WithGameShaders { own, game: &rm };
    let (_, camera) = clip_space_scene(&gpu);
    let at = Vec3::Z;
    let light = PointLight::new(at - Vec3::Y, Vec3::splat(0.6), 1., true, 1);
    let mut scene = Scene {
        instances: vec![standing_quad(&gpu, "swatch", at, 0.5)],
        lights: vec![light],
        area: AreaLight { ambient: Vec3::ZERO, diffuse: Vec3::ZERO, direction: -Vec3::Y },
        ..Default::default()
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
    let mut reference = None;
    for game in [false, true] {
        r.game_shaders = game;
        let normal = r.render_image(&gpu, &assets, &scene, &camera, 127, 127);
        let mut shot = |enhanced, n, cutoff, max, range, distance| {
            let settings = mg_render::Lighting::new(&gpu, enhanced, n, cutoff, max, range).unwrap();
            scene.lights[0].position = at - Vec3::Y * distance;
            scene.lighting = Some(settings);
            let tint = mg_render::tint_light(&scene, at);
            let image = r.render_image(&gpu, &assets, &scene, &camera, 127, 127);
            let color = image.pixel(63, 63)[0];
            if enhanced {
                // Center pixel on a flat white swatch (4% specular).
                assert!((color as f32 - tint.x * 255.).abs() < 6.0);
            }
            assert_eq!(r.game_shader_failures(), &[]);
            assert_eq!(r.drawn.game, usize::from(game));
            color
        };
        let ordinary = shot(true, 32, 2., 1.5, 0.2, 1.);
        assert_eq!(ordinary, normal.pixel(63, 63)[0]);
        let far = shot(true, 32, 2., 1.5, 0.2, 2.5);
        let wide = shot(true, 32, 5., 1.5, 0.2, 2.5);
        let dim = shot(true, 32, 2., 1., 0.2, 0.01);
        let bright = shot(true, 32, 2., 1.5, 0.2, 0.01);
        let strong = shot(true, 32, 2., 1.5, 0.8, 1.);
        let old = shot(false, 3, 2., 1.5, 0.2, 1.);
        let old_strong = shot(false, 128, 2., 1.5, 0.8, 1.);
        assert!(wide > far && far == 0 && bright > dim && strong > ordinary);
        assert!(old_strong > old && old > 0);
        let colors = [ordinary, far, wide, dim, bright, strong, old, old_strong];
        if let Some(expected) = reference.replace(colors) {
            for (a, b) in colors.into_iter().zip(expected) {
                assert!(a.abs_diff(b) <= 2, "{colors:?} vs {expected:?}");
            }
        }
        scene.lighting = None;
        scene.lights[0] = light;
        assert_eq!(normal.data, r.render_image(&gpu, &assets, &scene, &camera, 127, 127).data);
    }
}
