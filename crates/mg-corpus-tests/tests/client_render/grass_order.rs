//! Which is drawn first, the grass or a translucent static mesh?
use super::*;
use crate::readings::{logged, with_grass};

/// A horizontal card over a black floor. Keep the original model's root
/// and change only the four vertices of the standard vertical card.
fn square(name: &str, bitmap: &str, z: f32, card: Card) -> String {
    let points = "-1.90 -2.80 0\n 1.90 -2.80 0\n 1.90 2.80 0\n -1.90 2.80 0";
    let model = cards_model(name, &[("plate".into(), [0., 0., z], bitmap.into(), card)]);
    let (head, rest) = model.split_once("verts 4\n").unwrap();
    let (_, tail) = rest.split_once("tverts 4\n").unwrap();
    format!("{head}verts 4\n {points}\n  tverts 4\n{tail}")
}

fn reading(kind: Kind, label: &str) -> Reading {
    let game = base_game();
    // The game still grows and places each tuft. Force every fragment
    // through the regular alpha test with the same intermediate opacity.
    let grass = program(&game, "fsgrass");
    let grass = patched(&grass, "SetupStandardShaderInputs();", "AlphaDiscard(0.5);");
    let grass =
        patched(&grass, "ApplyStandardShader();", "FragmentColor = vec4(0.0, 1.0, 0.0, 0.5);");
    let mut files = vec![("fsgrass.shd".into(), grass.into_bytes())];
    let card = Card { kind, color: 'R', mean: 0.5, shared: false };
    let red = card_files("grord", &card, &mut files);
    let black = Rgba { width: 8, height: 8, data: [0, 0, 0, 255].repeat(64) };
    let t = mg_image::encode::compress(&black, mg_image::Format::Bc1, true, false);
    files.push(("mgfloor.dds".into(), mg_image::dds::write_bioware(&t).unwrap()));
    let models = [("mgfloor", 0), ("mgrlow", 0), ("mgrhigh", 0)];
    let (rows, first) = placeables_with(&game, &models);
    files.push(("placeables.2da".into(), rows.into_bytes()));
    for (i, z) in [0.02, 0.06, 1.55].into_iter().enumerate() {
        let name = models[i].0;
        let (bitmap, c) = if i == 0 {
            ("mgfloor", Card { kind: Kind::Dxt5, ..card })
        } else {
            (red.as_str(), card)
        };
        files.push((format!("{name}.mdl"), square(name, bitmap, z, c).into_bytes()));
    }
    let light = Lighting { ambient: 0xffffff, diffuse: 0, main_light: 0, only_tile: None };
    let mut r = Reading::new(&format!("grass_order_{label}"), "ttr01", light, &as_refs(&files));
    r.are.root.set("WindPower", Value::Int(0));
    for (x, i) in [(17.75, 1), (22.25, 2)] {
        for n in [0, i] {
            r.place(first + n, [x, 20.0, 0.0], 0.0, &[("Static", Value::Byte(1))]);
        }
    }
    r
}

#[test]
#[ignore]
fn static_cards_and_grass() {
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    mg_testkit::gpu::hold();
    for (kind, name) in [(Kind::Alpha, "alpha"), (Kind::Dxt5, "texture"), (Kind::Hint, "hint")] {
        let mut r = reading(kind, name);
        r.save(&enter(&logged(INVISIBLE), (90., 12., 45.)), &with_grass());
        let (_, on) = crate::readings::moonglow_at(
            &r.dir,
            &r.game,
            &r.are,
            &r.git,
            &|_| reference_camera(),
            (1280, 800),
            None,
            &|_| {},
            "grass",
        )
        .unwrap();
        check(name, &on);
        // Reuse the same check for pictures of this module from a guarded
        // run of the client. Keep the live display out of this GPU test.
        if let Some(root) = std::env::var_os("MG_GRASS_ORDER") {
            let path =
                std::path::Path::new(&root).join(format!("client_reading_grass_order_{name}"));
            for i in 0..3 {
                check(name, &common::read_png(&path.join(format!("client_{i}.png"))));
            }
        }
    }
}

/// Above the low card one blade leaves half the red (about 63) and
/// 128 green, two about 32 and 192. Red drawn last would always leave
/// about 125 red. The high card hides the grass behind it.
fn check(label: &str, picture: &Rgba) {
    let mut through = 0;
    let mut reversed = 0;
    let mut clear = 0;
    for (x, z) in [(17.75, 0.06), (22.25, 1.55)] {
        let (cx, cy) =
            project(&reference_camera(), Vec3::new(x, 20., z), picture.width, picture.height);
        for y in cy as u32 - 36..cy as u32 + 36 {
            for x in cx as u32 - 45..cx as u32 + 45 {
                let [r, g, b, _] = picture.pixel(x, y);
                if z < 1.0 {
                    if (55..=70).contains(&r) && (120..=145).contains(&g) && b < 10 {
                        through += 1;
                    }
                    if (114..=139).contains(&r) && g >= 55 && b < 15 {
                        reversed += 1;
                    }
                } else if (114..=139).contains(&r) && g < 24 && b < 16 {
                    clear += 1;
                }
            }
        }
    }
    eprintln!("{label}: {through} grass over red, {reversed} red over grass, {clear} clear");
    assert!(through > 100 && reversed < 20 && clear > 4000);
}
