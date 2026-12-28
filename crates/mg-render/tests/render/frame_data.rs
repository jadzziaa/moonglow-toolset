//! Read the views as a post-processing shader does, in the same command buffer.
use super::*;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

fn inspect(
    gpu: &Gpu,
    mut encoder: wgpu::CommandEncoder,
    targets: &Targets,
    views: &[&wgpu::TextureView],
    body: &str,
) -> mg_image::Rgba {
    let device = &gpu.device;
    let out = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("sampled depths"),
        size: targets.color.size(),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let mut source = format!(
        "@group(0) @binding(0) var out_image: texture_storage_2d<rgba8unorm, write>;
         const samples = {}i;\n",
        targets.samples
    );
    let image = out.create_view(&Default::default());
    let mut bindings = vec![wgpu::BindGroupEntry {
        binding: 0,
        resource: wgpu::BindingResource::TextureView(&image),
    }];
    for (i, view) in views.iter().enumerate() {
        let binding = i as u32 + 1;
        let ms = if view.texture().sample_count() > 1 { "multisampled_" } else { "" };
        source += &format!("@group(0) @binding({binding}) var t{i}: texture_{ms}2d<f32>;\n");
        bindings.push(wgpu::BindGroupEntry {
            binding,
            resource: wgpu::BindingResource::TextureView(view),
        });
    }
    source += &format!(
        "@compute @workgroup_size(8, 8) fn read(@builtin(global_invocation_id) p: vec3u) {{
            if any(p.xy >= textureDimensions(out_image)) {{ return; }}
            let at = vec2i(p.xy);
            {body}
        }}"
    );
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: None,
        layout: None,
        module: &module,
        entry_point: None,
        compilation_options: Default::default(),
        cache: None,
    });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &bindings,
    });
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(targets.size.0.div_ceil(8), targets.size.1.div_ceil(8), 1);
    }
    gpu.submit([encoder.finish()]);
    gpu.read_rgba(&out)
}

#[test]
fn post_depth_tracks_the_current_view_even_without_water() {
    let Some(gpu) = gpu() else { return };
    let mut assets = clip_space_assets();
    assets.opaque("pool", [0, 0, 255]);
    assets.txis.insert("pool".into(), mg_image::txi::Txi::parse(b"bumpmaptexture shinywater\n"));
    assets.shaders.insert("vswater".into(), assets.shaders["vslit"].clone());
    assets.shaders.insert(
        "fswater".into(),
        "#define SHADER_TYPE 2
        uniform sampler2D texFBColor;
        void main() { gl_FragColor = texture2D(texFBColor, vec2(0.5)); }"
            .into(),
    );
    let mut slope = standing_quad(&gpu, "red", Vec3::ZERO, 4.0);
    slope.transform = Mat4::from_rotation_x(-0.32) * slope.transform;
    let card = standing_quad(&gpu, "green", Vec3::new(0., -2., 0.7), 0.53);
    let pool = standing_quad(&gpu, "pool", Vec3::new(-1., -1., -0.8), 0.4);
    let mut scene = Scene { instances: vec![slope, card], ..Default::default() };
    let dir = mg_testkit::scratch_dir("render-post-depth");
    for samples in sample_counts(&gpu).into_iter().filter(|n| matches!(n, 1 | 4)) {
        let mut renderer = Renderer::new(&gpu, FORMAT, samples);
        renderer.game_shaders = true;
        renderer.game_water = true;
        for (w, h) in [(96, 80), (67, 73)] {
            let targets = Targets::new(&gpu, FORMAT, samples, w, h);
            let mut central = vec![];
            for (frame, wet) in [true, false, true].into_iter().enumerate() {
                let camera = Camera {
                    eye: Vec3::new(0., if wet { -6. } else { -8. }, 0.),
                    target: Vec3::ZERO,
                    fov_y: 0.8,
                    near: 1.,
                    far: 50.,
                };
                if wet {
                    scene.instances.push(pool.clone());
                }
                let mut encoder = gpu.device.create_command_encoder(&Default::default());
                renderer.render_targets_encoded(
                    &gpu,
                    &assets,
                    &scene,
                    &camera,
                    &targets,
                    &mut encoder,
                );
                assert_eq!(renderer.game_shader_failures(), &[]);
                assert_eq!(renderer.drawn.game, scene.instances.len());
                if wet {
                    scene.instances.pop();
                }
                let post = targets.post_depth(&gpu, &mut encoder);
                assert_eq!(post.texture().format(), DEPTH_FORMAT);
                assert_eq!(post.texture().sample_count(), 1);
                assert_eq!(targets.depth.texture().sample_count(), samples);
                assert_eq!(post == &targets.depth, samples == 1);
                let seen = inspect(&gpu, encoder, &targets, &[&targets.depth, post], "
                    var lo = 1.; var hi = 0.;
                    for (var i = 0; i < samples; i++) {
                        let z = textureLoad(t0, at, i).x;
                        lo = min(lo, z); hi = max(hi, z);
                    }
                    let z = textureLoad(t1, at, 0).x;
                    textureStore(out_image, at, vec4f((1. - z) * 3., select(0., 1., abs(z - lo) > 1e-6),
                                                      select(0., 1., hi - lo > 0.01), 1.));");
                save(&seen, &dir.join(format!("{w}-{samples}x-{frame}.png")));
                assert!(
                    seen.data.as_chunks::<4>().0.iter().all(|p| p[1] == 0),
                    "wrong nearest depth"
                );
                if samples > 1 {
                    assert!(
                        seen.data.as_chunks::<4>().0.iter().any(|p| p[2] == 255),
                        "no partial edge"
                    );
                }
                assert_ne!(seen.pixel(w / 4, h / 3)[0], seen.pixel(w / 4, 2 * h / 3)[0], "slope");
                central.push(seen.pixel(w / 2, h / 2)[0]);
            }
            assert!(central[0] > central[1], "moved camera: {central:?}");
            assert_eq!(central[0], central[2]);
        }
    }
}

/// Compare the original picture with the marked one and read each pixel's sample bits.
fn coverage(
    gpu: &Gpu,
    renderer: &mut Renderer,
    assets: &TestAssets,
    targets: &Targets,
    scene: &Scene,
    selected: u32,
    out: &std::path::Path,
) -> mg_image::Rgba {
    let camera = Camera {
        eye: Vec3::new(0.0, -0.01, 6.0),
        target: Vec3::ZERO,
        fov_y: 0.8,
        near: 0.1,
        far: 100.0,
    };
    renderer.render_targets(gpu, assets, scene, &camera, targets);
    let image = gpu.read_rgba(&targets.color);
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    let mask = renderer.render_targets_with_mask(
        gpu,
        assets,
        scene,
        &camera,
        targets,
        &mut encoder,
        |i| i.object == Some(selected),
    );
    gpu.submit([encoder.finish()]);
    assert!(renderer.game_shader_failures().is_empty());
    assert_eq!(renderer.drawn.game > 0, renderer.game_shaders);
    assert_eq!(image.data, gpu.read_rgba(&targets.color).data);
    let mut covered = gpu.read_rgba(mask.texture());
    for p in covered.data.as_chunks_mut::<4>().0 {
        let bits = u32::from_le_bytes(*p);
        assert_eq!(bits >> targets.samples, 0);
        let gray = ((255 * bits.count_ones() + targets.samples / 2) / targets.samples) as u8;
        *p = [gray, gray, gray, 255];
    }
    save(&image, &out.with_extension("png"));
    save(&covered, &out.with_extension("mask.png"));
    covered
}

#[test]
fn visible_samples_follow_the_marked_pose_and_the_nearer_edge() {
    let Some(gpu) = gpu() else { return };
    let dir = mg_testkit::scratch_dir("render-selection");
    let assets = two_bone_programs();
    let body = Arc::new(GpuModel::new(&gpu, Arc::new(two_bone_quad([1., 0., 0.]))));
    let wall = Arc::new(GpuModel::new(&gpu, Arc::new(two_bone_quad([0., 0., 1.]))));
    let pose = |o, model, x, z| Instance {
        object: Some(o),
        pose: Some(Arc::new(two_bone_pose(Vec3::new(x, 0., z)))),
        ..Instance::new(model, Mat4::IDENTITY)
    };
    for samples in sample_counts(&gpu).into_iter().filter(|n| matches!(n, 1 | 4)) {
        let targets = Targets::new(&gpu, FORMAT, samples, 128, 96);
        let mut r = Renderer::new(&gpu, FORMAT, samples);
        for game in [false, true] {
            r.game_shaders = game;
            // The same model is visible on the left but belongs to another object.
            for (n, (x, selected)) in [(0., 7), (1., 7), (1., 99), (0., 7)].into_iter().enumerate()
            {
                let scene = Scene {
                    instances: vec![
                        pose(7, body.clone(), x, 0.),
                        pose(8, body.clone(), -2.1, 0.),
                        pose(9, wall.clone(), 0., 1.),
                    ],
                    area: AreaLight { ambient: Vec3::ONE, ..Default::default() },
                    ..Default::default()
                };
                let path = dir.join(format!("pose-{game}-{samples}x-{n}"));
                let mask = coverage(&gpu, &mut r, &assets, &targets, &scene, selected, &path);
                let visible = mask.data.as_chunks::<4>().0.iter().filter(|p| p[0] > 0).count();
                if n == 1 {
                    assert!(visible > 200, "no moving mesh");
                    assert!((0..96).all(|y| (0..86).all(|x| mask.pixel(x, y)[0] == 0)));
                    assert_eq!(mask.pixel(94, 48)[0], 255);
                    if samples > 1 {
                        // The foreground ends across the moving mesh. Inspect
                        // that edge, not just the outside of the silhouette.
                        assert!((85..90).any(|x| matches!(mask.pixel(x, 48)[0], 1..=254)));
                    }
                } else {
                    assert_eq!(visible, 0, "hidden, unmarked or stale");
                }
            }
        }
    }
}

#[test]
fn selection_honors_texture_holes_and_separates_batched_instances() {
    let Some(gpu) = gpu() else { return };
    let dir = mg_testkit::scratch_dir("render-selection-cards");
    let mut assets = clip_space_assets();
    assets.txis.insert("card".into(), mg_image::txi::Txi::parse(b"blending punchthrough\n"));
    let mut data = [255u8; 4].repeat(32 * 32);
    for y in 8..24 {
        for x in 8..24 {
            data[4 * (32 * y + x) + 3] = 0;
        }
    }
    assets
        .textures
        .insert("card".into(), mg_image::Rgba { width: 32, height: 32, data }.into_texture(true));
    assets.shaders.insert("fslit".into(), "#define SHADER_TYPE 2
        varying vec2 vUv;
        uniform sampler2D texUnit0;
        void main() { vec4 t = texture2D(texUnit0, vUv); if (t.a <= 0.2) discard; gl_FragColor = t; }".into());
    let mut model = quad();
    let NodeKind::Mesh(m) = &mut model.nodes[1].kind else { unreachable!() };
    m.textures[0] = Some("card".into());
    m.uvs[0] = vec![[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
    let model = Arc::new(GpuModel::new(&gpu, Arc::new(model)));
    let scene = Scene {
        instances: [(-1.25, 3), (1.25, 4)]
            .into_iter()
            .map(|(x, id)| Instance {
                object: Some(id),
                ..Instance::new(model.clone(), Mat4::from_translation(Vec3::X * x))
            })
            .collect(),
        area: AreaLight { ambient: Vec3::ONE, ..Default::default() },
        ..Default::default()
    };
    for samples in sample_counts(&gpu).into_iter().filter(|n| matches!(n, 1 | 4)) {
        let targets = Targets::new(&gpu, FORMAT, samples, 128, 96);
        let mut r = Renderer::new(&gpu, FORMAT, samples);
        for game in [false, true] {
            r.game_shaders = game;
            let path = dir.join(format!("card-{game}-{samples}x"));
            let mask = coverage(&gpu, &mut r, &assets, &targets, &scene, 4, &path);
            assert_eq!(mask.pixel(88, 48)[0], 0, "transparent hole");
            assert_eq!(mask.pixel(102, 48)[0], 255, "opaque edge");
            assert!((0..96).all(|y| (0..64).all(|x| mask.pixel(x, y)[0] == 0)), "unmarked twin");
        }
    }
}

/// The caster can be outside the view even when its shadow is visible.
/// Maps without a screen square must be refreshed when the view widens.
#[test]
fn light_maps_follow_the_receivers_back_on_screen() {
    let Some(gpu) = gpu() else { return };
    let ground = Arc::new(GpuModel::new(&gpu, Arc::new(quad())));
    let plate = Arc::new(GpuModel::new(&gpu, Arc::new(shadow_plate())));
    let (mut scene, falls) = ring_of_casters(&ground, &plate, 24, 0.0, true);
    let (lit, _) = ring_of_casters(&ground, &plate, 24, 0.0, false);
    let camera = |target: Vec3, fov_y| Camera {
        eye: target + Vec3::new(0., -0.01, 18.),
        target,
        fov_y,
        near: 0.1,
        far: 100.,
    };
    let near = camera(falls[0], 0.1);
    let wide = camera(Vec3::ZERO, 0.8);
    let make = || Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    let mut renderer = make();
    let mut control = make();
    let draw =
        |r: &mut Renderer, s: &Scene, c: &Camera| r.render_image(&gpu, &NoAssets, s, c, 128, 128);
    // No screen square can sample these maps. Their atlas layout and
    // keys still need to survive the camera turn.
    let away = camera(Vec3::new(32., 0., 0.), 0.1);
    let empty = draw(&mut renderer, &scene, &away);
    assert_eq!(renderer.drawn.light_shadows, 24);
    assert_eq!(renderer.drawn.light_maps_drawn, 0);
    // The ring is just over four meters from the light. The picture's
    // shading range must neither evict nor add casters in the shadow atlas.
    let mut altered = scene.clone();
    for (cutoff, multiplier, expected) in [(6.0, 1.0, 24), (2.0, 10.0, 0)] {
        altered.lights[0].cutoff = cutoff;
        altered.lighting =
            Some(mg_render::Lighting::new(&gpu, true, 3, multiplier, 1.5, 0.2).unwrap());
        draw(&mut renderer, &altered, &away);
        assert_eq!(renderer.drawn.light_shadows, expected);
    }
    assert_eq!(empty.data, draw(&mut control, &lit, &away).data);
    let close = draw(&mut renderer, &scene, &near);
    let drawn = renderer.drawn.light_maps_drawn;
    let full = draw(&mut renderer, &scene, &wide);
    let added = renderer.drawn.light_maps_drawn;
    assert_eq!(draw(&mut control, &scene, &wide).data, full.data);
    assert_eq!(draw(&mut control, &scene, &near).data, close.data);
    let plain = draw(&mut control, &lit, &near);
    let dir = mg_testkit::scratch_dir("render-shadows-visible");
    for (name, img) in [("close", &close), ("plain", &plain), ("wide", &full)] {
        save(img, &dir.join(format!("{name}.png")));
    }
    assert!(close.pixel(64, 64)[0] < plain.pixel(64, 64)[0], "shadow from beyond the edge");
    // Change a caster on the opposite side while it has no receiver in view.
    scene.instances[13].transform *= Mat4::from_translation(Vec3::new(0., 0., -0.5));
    let moved = draw(&mut renderer, &scene, &near);
    assert_eq!(close.data, moved.data);
    let hidden = renderer.drawn.light_maps_drawn;
    let back = draw(&mut renderer, &scene, &wide);
    let returned = renderer.drawn.light_maps_drawn;
    assert_eq!(back.data, draw(&mut control, &scene, &wide).data);
    assert_ne!(back.data, full.data);
    save(&back, &dir.join("returned.png"));
    eprintln!(
        "Maps in close view {drawn}, added on widening {added}, changed outside {hidden}, on return {returned}"
    );
    assert!((1..24).contains(&drawn));
    assert_eq!(drawn + added, 24);
    assert_eq!((hidden, returned), (0, 1));
}

/// A soft emitter behind the camera or beyond an edge cannot need a
/// framebuffer copy. A batch straddling the edge still does, as can a
/// replacement shader that moves its vertices.
#[test]
fn a_soft_emitter_only_needs_the_copy_when_it_may_be_seen() {
    let Some(gpu) = gpu() else { return };
    let (original, camera) = soft_foot_scene(&gpu, false);
    let dir = mg_testkit::scratch_dir("render-particle-view");
    let trial = |tag: &str, assets: &dyn mg_render::Assets, game: bool, moved: bool| {
        let mut r = Renderer::new(&gpu, FORMAT, 4);
        r.game_shaders = game;
        r.soft_particles = true;
        let mut copied = vec![];
        for (i, x) in [40., 2.4, 0., 40.].into_iter().enumerate() {
            let mut scene = original.clone();
            for v in &mut scene.particles[0].vertices {
                v.pos[0] += x;
                v.color = [1., 0., 0., 1.];
            }
            // Fresh targets make it clear which frames asked for the copy.
            let t = Targets::new(&gpu, FORMAT, 4, 96, 96);
            r.render_targets(&gpu, assets, &scene, &camera, &t);
            assert_eq!(r.game_shader_failures(), &[]);
            let pic = gpu.read_rgba(&t.color);
            save(&pic, &dir.join(format!("{tag}-{i}.png")));
            copied.push(r.kept_for(&t).is_some_and(|v| v.copies));
            let red = pic.data.as_chunks::<4>().0.iter().any(|p| p[0] > 128 && p[1] < 100);
            assert_eq!(red, (x == 40.) == moved, "{tag}, x={x}");
        }
        eprintln!("{tag} copies: {copied:?}");
        copied
    };
    let own = trial("own", &NoAssets, false, false);
    let stock = mg_testkit::nwn_root().map(|root| {
        let rm =
            mg_testkit::shared_resman(&mg_resman::GameInstall::new(&root, None, "en")).unwrap();
        trial("stock", &rm, true, false)
    });
    let mut custom = clip_space_assets();
    authored_particle_pair(&mut custom);
    let vertex = custom.shaders.get_mut("vsparticle").unwrap();
    *vertex = vertex.replace("m_mv * vPos", "m_mv * (vPos - vec4(40., 0., 0., 0.))");
    assert_eq!(trial("shifted", &custom, true, true), [true; 4]);
    assert_eq!(own, [false, true, true, false]);
    if let Some(stock) = stock {
        assert_eq!(stock, own);
    }
}
