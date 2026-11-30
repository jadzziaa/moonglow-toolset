//! Counts the base game's tile models that hold see-through meshes of
//! textures whose alpha means differ, as the client's static order takes
//! them (`docs/findings.md`, "Static placeables' see-through meshes go by
//! their textures' alpha means"): the models alone, no client.
//!
//! `cargo run -p mg-corpus-tests --release --example stock_tile_see_through -- OUT.tsv`
//! (the table lists the game's own names: never committed). `-- --differ
//! OUT.tsv LIST` draws the models LIST names, a name a line, from four
//! corners with the game's shaders on, in the static order and in a dynamic
//! object's (the model's), and writes how many pixels differ by more than 2
//! of 255 and the most by which; the last column is the control, two draws
//! both in the static order (a tile's and a placeable's). A list of up to
//! 8 is drawn to OUT.tsv.png too, a row a view, the static order left. What
//! differs only where two meshes meet from no other corner is not seen.
//!
//! A tile model is one a tileset's `.set` names for a tile, counted once.
//! A see-through mesh is one the renderer draws (`GpuModel::meshes`), of
//! a blending neither additive nor a cut-out, that is: of mesh `alpha` over
//! 0 and under 1 (`alpha`); of `transparencyhint` over 0 (`hint`); or of a
//! texture whose alpha means something and is not its reflectivity (its TXI
//! names no environment map; `texture`, or `mtr` through an MTR of
//! `transparency`). Meshes of shiny water are marked: they are drawn
//! apart, after the framebuffer's copy.
//! The mean is the rule's (`client_alpha_mean`, 1 where the bitmap names an
//! MTR) and so is the key (`see_through_order`, 15 bits of it).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::sync::Arc;

use mg_core::{ResRef, ResType};
use mg_image::txi::Blending;
use mg_render::{Assets, Gpu, GpuModel};
use mg_resman::GameInstall;
use mg_rules::GameData;

struct Seen {
    kinds: Vec<&'static str>,
    texture: String,
    mean: f32,
    key: u16,
    water: bool,
}

/// How the mesh of `mat` is see-through, if it is.
fn see_through(assets: &dyn Assets, mat: &mg_render::model::Material) -> Option<Seen> {
    let bitmap = mat.texture.clone().unwrap_or_default();
    let (mtr_name, mtr) = [mat.mtr.as_deref(), mat.texture.as_deref()]
        .into_iter()
        .flatten()
        .find_map(|n| assets.material(n).map(|m| (n.to_ascii_lowercase(), m)))
        .unzip();
    let mut name = bitmap.clone();
    if let Some(t) = mtr.as_ref().filter(|_| mat.mtr.is_some()).and_then(|m| m.textures[0].clone())
    {
        name = t;
    }
    let bitmap_names_mtr = mtr_name.as_ref().is_some_and(|m| {
        mat.mtr.as_ref().is_none_or(|n| n.eq_ignore_ascii_case(m))
            && bitmap.eq_ignore_ascii_case(m)
            && name.eq_ignore_ascii_case(m)
    });
    let read = assets.texture(&name.to_ascii_lowercase());
    let mtr_cut = mtr_name.as_deref().and_then(|m| assets.txi(m));
    let mtr_cut = mtr_cut.is_some_and(|t| t.blending() == Blending::Punchthrough);
    let blending = read.as_ref().map(|t| t.txi.blending()).unwrap_or_default();
    let blending =
        match () {
            () if bitmap_names_mtr && read.is_some() && blending != Blending::Additive => {
                if mtr_cut { Blending::Punchthrough } else { Blending::Default }
            }
            () => blending,
        };
    if blending != Blending::Default {
        return None;
    }
    let transparency = mtr.as_ref().is_some_and(|m| m.transparency);
    let reflects = read.as_ref().is_some_and(|t| t.txi.envmap().is_some());
    let alpha = read.as_ref().is_some_and(|t| mg_render::alpha_in(&t.texture));
    let mut kinds = Vec::new();
    if mat.alpha > 0.0 && mat.alpha < 1.0 {
        kinds.push("alpha");
    }
    if mat.transparency_hint > 0 {
        kinds.push("hint");
    }
    if alpha && !reflects {
        kinds.push(if transparency { "mtr" } else { "texture" });
    }
    if kinds.is_empty() || mat.alpha <= 0.0 {
        return None;
    }
    let mean = if bitmap_names_mtr {
        1.0
    } else {
        read.as_ref().map_or(1.0, |t| mg_render::client_alpha_mean(&t.texture, &t.txi, false))
    };
    let key = mg_render::see_through_order(true, Some(mean));
    let water = read.as_ref().is_some_and(|t| t.txi.water());
    Some(Seen { kinds, texture: name.to_ascii_lowercase(), mean, key, water })
}

/// The models drawn (`--differ`): how much the static order changes.
fn differ(out: &str, names: &[String]) {
    const SIDE: u32 = 256;
    let root = mg_testkit::nwn_root().expect("no game install");
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    mg_testkit::gpu::hold();
    let gpu = Gpu::headless().expect("no GPU");
    let mut r = mg_render::Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    r.game_shaders = true;
    let apart = |a: &[u8], b: &[u8]| {
        a.chunks(4)
            .zip(b.chunks(4))
            .map(|(a, b)| (0..3).map(|c| a[c].abs_diff(b[c])).max().unwrap())
            .fold((0u32, 0u8), |(n, most), d| (n + u32::from(d > 2), most.max(d)))
    };
    let mut table = "model\tview\tpixels\tmost\tcontrol pixels\n".to_string();
    let mut rows: Vec<[Vec<u8>; 2]> = Vec::new();
    for name in names {
        let data = game.resman.get_named(name, ResType::MDL).unwrap();
        let Ok(model) = mg_mdl::Model::read(&data) else { continue };
        let model = Arc::new(GpuModel::new(&gpu, Arc::new(model)));
        for (view, yaw) in [0.6f32, 2.2, 3.7, 5.3].into_iter().enumerate() {
            let mut draw = |tile: bool, receives: bool| {
                let mut inst = mg_render::Instance::new(model.clone(), glam::Mat4::IDENTITY);
                inst.tile = tile;
                inst.receives_shadows = receives;
                let scene = mg_render::Scene {
                    instances: vec![inst],
                    area: mg_render::AreaLight::default(),
                    background: [0.2, 0.25, 0.3],
                    ..Default::default()
                };
                let camera = mg_render::Camera::orbit(glam::Vec3::Z * 2.0, 18.0, yaw, 0.6);
                r.render_image(&gpu, &game.resman, &scene, &camera, SIDE, SIDE).data
            };
            let (tile, fixed, moving) = (draw(true, true), draw(false, true), draw(false, false));
            let ((pixels, most), (control, _)) = (apart(&fixed, &moving), apart(&tile, &fixed));
            let _ = writeln!(table, "{name}\t{view}\t{pixels}\t{most}\t{control}");
            if names.len() <= 8 {
                rows.push([tile, moving]);
            }
        }
    }
    std::fs::write(out, table).unwrap();
    if rows.is_empty() {
        return;
    }
    let line = SIDE as usize * 4;
    let all: Vec<u8> = rows
        .iter()
        .flat_map(|[a, b]| {
            (0..SIDE as usize).flat_map(move |y| {
                [&a[y * line..][..line], &b[y * line..][..line]].into_iter().flatten().copied()
            })
        })
        .collect();
    let file = std::fs::File::create(format!("{out}.png")).unwrap();
    let height = SIDE * rows.len() as u32;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), 2 * SIDE, height);
    enc.set_color(png::ColorType::Rgba);
    enc.write_header().unwrap().write_image_data(&all).unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [flag, out, list] = args.as_slice()
        && flag == "--differ"
    {
        let list = std::fs::read_to_string(list).unwrap();
        return differ(out, &list.lines().map(str::to_string).collect::<Vec<_>>());
    }
    let out = std::env::args().nth(1).expect("usage: stock_tile_see_through OUT.tsv");
    let root = mg_testkit::nwn_root().expect("no game install");
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    mg_testkit::gpu::hold();
    let gpu = Gpu::headless().expect("no GPU");
    let mut models: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut unset = Vec::new();
    for set in game.resman.list(ResType::SET) {
        let Ok(tileset) = mg_area::tileset(&game, set) else {
            unset.push(set.to_string());
            continue;
        };
        for tile in tileset.tiles.iter().filter(|t| !t.model.is_empty()) {
            models
                .entry(tile.model.to_ascii_lowercase())
                .or_default()
                .insert(set.to_string().to_ascii_lowercase());
        }
    }
    let mut table =
        String::from("model\ttilesets\tnode\tkinds\tmesh alpha\thint\ttexture\tmean\tkey\twater\n");
    let mut unread = Vec::new();
    // (Models, meshes) of alpha in (0, 1) alone; of any kind; by tileset.
    let (mut alpha_models, mut alpha_meshes, mut any_models, mut any_meshes) = (0, 0, 0, 0);
    let mut alpha_textures: BTreeMap<String, usize> = BTreeMap::new();
    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    // (Two means, or one mean of two textures, by which meshes count.)
    let mut pairs: BTreeMap<(&str, &str), Vec<String>> = BTreeMap::new();
    for (name, sets) in &models {
        let data = ResRef::from_str(name)
            .ok()
            .and_then(|_| game.resman.get_named(name, ResType::MDL).ok());
        let Some(model) = data.and_then(|d| mg_mdl::Model::read(&d).ok()) else {
            unread.push(name.clone());
            continue;
        };
        let gpu_model = GpuModel::new(&gpu, Arc::new(model));
        let mut seen: Vec<Seen> = Vec::new();
        let mut alpha_here = 0;
        for mesh in &gpu_model.meshes {
            let Some(s) = see_through(&game.resman, &mesh.material) else { continue };
            if s.kinds.contains(&"alpha") {
                alpha_here += 1;
                *alpha_textures.entry(s.texture.clone()).or_default() += 1;
            }
            *kinds.entry(s.kinds.join("+")).or_default() += 1;
            writeln!(
                table,
                "{name}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.6}\t{}\t{}",
                sets.iter().cloned().collect::<Vec<_>>().join(","),
                gpu_model.model.nodes[mesh.node].name,
                s.kinds.join("+"),
                mesh.material.alpha,
                mesh.material.transparency_hint,
                s.texture,
                s.mean,
                s.key,
                u8::from(s.water),
            )
            .unwrap();
            seen.push(s);
        }
        alpha_models += usize::from(alpha_here > 0);
        alpha_meshes += alpha_here;
        any_models += usize::from(!seen.is_empty());
        any_meshes += seen.len();
        for (which, take) in [
            ("mesh alpha only", (|s: &Seen| s.kinds.contains(&"alpha")) as fn(&Seen) -> bool),
            ("every kind", |_| true),
            ("every kind but shiny water", |s| !s.water),
        ] {
            let of: Vec<&Seen> = seen.iter().filter(|s| take(s)).collect();
            let keys: BTreeSet<u16> = of.iter().map(|s| s.key).collect();
            if keys.len() > 1 {
                pairs.entry((which, "two keys")).or_default().push(name.clone());
            }
            let one = keys.iter().any(|k| {
                let textures: BTreeSet<&String> =
                    of.iter().filter(|s| s.key == *k).map(|s| &s.texture).collect();
                textures.len() > 1
            });
            if one {
                pairs.entry((which, "one key, two textures")).or_default().push(name.clone());
            }
        }
    }
    std::fs::write(&out, &table).unwrap();
    println!("tile models {}, unread {} {unread:?}", models.len(), unread.len());
    println!("tilesets unread: {unset:?}");
    println!("meshes of alpha in (0, 1): {alpha_meshes} in {alpha_models} models");
    println!("  by texture: {alpha_textures:?}");
    println!(
        "see-through meshes of every kind: {any_meshes} in {any_models} models; by kinds {kinds:?}"
    );
    for which in ["mesh alpha only", "every kind", "every kind but shiny water"] {
        for what in ["two keys", "one key, two textures"] {
            let found = pairs.get(&(which, what)).map_or(&[][..], |v| v);
            println!("{which}: {what}: {} models", found.len());
            for name in found.iter().take(12) {
                println!("    {name}");
            }
        }
    }
}
