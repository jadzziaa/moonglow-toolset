//! The image used to order a card whose bitmap names a material.
//! The same fixed camera, controls, near/far and color exchanges, and
//! thresholds as the December 1 cards. Each row changes just the source
//! of A's mean. B is a static card with a DDS mean of 0.6, except that the
//! last row uses water. The visible texels have the same alpha throughout.

use super::super::part_textures::flat_plt;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Test {
    TxiLow,
    TxiHigh,
    Tga,
    Tga32,
    BitmapHigh,
    NamedHigh,
    BothHigh,
    TextureLow,
    Absent,
    Same,
    DxtLow,
    Plt,
    Separate,
    Renamed,
    Dynamic,
    DxtHigh,
    Water,
}

const ROWS: [(Test, bool); 10] = [
    (Test::TxiLow, false),
    (Test::TxiHigh, true),
    (Test::Tga, true),
    (Test::DxtLow, false),
    (Test::Plt, true),
    (Test::Separate, false),
    (Test::Renamed, false),
    (Test::Dynamic, false),
    (Test::DxtHigh, true),
    (Test::Water, true),
];

/// Vary the alphas of the bitmap and the material independently, keeping
/// the rendered red and blue pixels unchanged. The two water trials also
/// compare a mesh of alpha 1 with one below it.
const OTHER: [(Test, bool); 10] = [
    (Test::BitmapHigh, true),
    (Test::NamedHigh, false),
    (Test::BothHigh, true),
    (Test::TextureLow, true),
    (Test::Absent, true),
    (Test::Same, false),
    (Test::Tga32, false),
    (Test::Tga, true),
    (Test::Plt, true),
    (Test::Water, true),
];

/// The visible texture of A, never the image that shares the material's
/// name. For the TXIs choose the opposite order to their images.
fn own(files: &mut Vec<(String, Vec<u8>)>, name: &str, test: Test) {
    let mut put = |ext: &str, bytes| files.push((format!("{name}.{ext}"), bytes));
    match test {
        Test::TxiLow | Test::TxiHigh | Test::Tga | Test::Tga32 => {
            let a = if test == Test::TxiLow { 255 } else { 77 };
            let image = Rgba { width: 4, height: 4, data: [255, 255, 0, a].repeat(16) };
            let bytes = mg_image::tga::write(&image, test != Test::Tga);
            assert_eq!(bytes[16], if test == Test::Tga { 24 } else { 32 });
            put("tga", bytes);
            if matches!(test, Test::TxiLow | Test::TxiHigh) {
                let mean = if test == Test::TxiLow { 0.3 } else { 0.9 };
                put("txi", format!("alphamean {mean}\n").into_bytes());
            }
        }
        Test::DxtLow | Test::DxtHigh => {
            let img = Rgba { width: 8, height: 8, data: [255, 255, 0, 255].repeat(64) };
            let mut t = mg_image::encode::compress(&img, mg_image::Format::Bc1, true, false);
            t.alpha_mean = Some(if test == Test::DxtLow { 0.3 } else { 0.9 });
            put("dds", mg_image::dds::write_bioware(&t).unwrap());
        }
        Test::Plt => put("plt", flat_plt(0)),
        Test::Dynamic | Test::NamedHigh | Test::BothHigh | Test::TextureLow => {
            put("dds", dds(|_| 'Y', 255, 0.9))
        }
        Test::Separate
        | Test::Renamed
        | Test::BitmapHigh
        | Test::Absent
        | Test::Same
        | Test::Water => put("dds", dds(|_| 'Y', 255, 0.3)),
    }
}

fn build(soft_water: bool) -> Reading {
    let mut s = CardScene::default();
    let mut changes = BTreeMap::new();
    for i in 0..PAIRS {
        let test = (if soft_water { OTHER } else { ROWS })[i / 4].0;
        let near = a_near(i % 4);
        let (front, back) = pair_colors(i);
        let (a, b) = if near { (front, back) } else { (back, front) };
        let (name_a, name_b) = (format!("mgm{i}a"), format!("mgm{i}b"));
        let (at_a, at_b) = if near {
            (GRID.place(i), GRID.far_place(i))
        } else {
            (GRID.far_place(i), GRID.place(i))
        };
        let mut material = None;
        let (bitmap, card_a) = if test == Test::Water {
            let c = alpha_card(a, 1.0);
            (s.texture(&name_a, &c), c)
        } else {
            let c = Card {
                named: Named::Redirect,
                ..card(a, 128, if test == Test::TextureLow { 0.3 } else { 0.9 }, 1.0, 0)
            };
            let mtr = s.texture(&name_a, &c);
            own(&mut s.files, &mtr, test);
            if test == Test::Same {
                material = Some(mtr.clone());
                (mtr, c)
            } else if matches!(
                test,
                Test::Separate
                    | Test::Renamed
                    | Test::NamedHigh
                    | Test::BitmapHigh
                    | Test::TextureLow
                    | Test::Absent
                    | Test::BothHigh
            ) {
                let old = format!("{name_a}old");
                if test != Test::Absent {
                    let mean =
                        if matches!(test, Test::BitmapHigh | Test::BothHigh | Test::TextureLow) {
                            0.9
                        } else {
                            0.3
                        };
                    s.files.push((format!("{old}.dds"), dds(|_| a, 128, mean)));
                }
                if test != Test::Renamed {
                    material = Some(mtr);
                } else {
                    let mut pair = mg_gff::Struct::new(0);
                    for (label, name) in [("OldTexture", &old), ("NewTexture", &mtr)] {
                        pair.set(label, Value::resref(ResRef::from_str(name).unwrap()));
                    }
                    let mut list = mg_gff::Struct::new(9);
                    list.set("TextureReplaceLi", Value::List(vec![pair]));
                    changes.insert(name_a.clone(), Value::Struct(list));
                }
                (old, c)
            } else {
                (mtr, c)
            }
        };
        let mut node = node_text(&name_a, &("a".into(), [0.0; 3], bitmap, card_a));
        if let Some(m) = material {
            node = node.replace("  bitmap", &format!("  materialname {m}\n  bitmap"));
        }
        let ma = CardModel {
            text: model_text(&name_a, &node),
            name: name_a,
            at: at_a,
            statics: test != Test::Dynamic,
        };
        let c = if test == Test::Water {
            Card {
                named: Named::Water,
                alpha: if soft_water { 0.7 } else { 1.0 },
                ..hint_card(b, 1)
            }
        } else {
            alpha_card(b, 0.6)
        };
        let bitmap = s.texture(&name_b, &c);
        let node = node_text(&name_b, &("b".into(), [0.0; 3], bitmap, c));
        let mb =
            CardModel { text: model_text(&name_b, &node), name: name_b, at: at_b, statics: true };
        s.models.extend(if near { [ma, mb] } else { [mb, ma] });
    }
    GRID.add_controls(&mut s, false);
    let r = placed(if soft_water { "means_soft" } else { "means" }, s, Change::No, |name| {
        changes.get(name).cloned()
    });
    // Beyond thirty meters even an area with its fog amount at zero
    // loses the nearer card's color. Use the same no-fog control as
    // see_through_fresh_fog.
    let fog = r.game.resman.get_named("inc_fog", ResType::SHD).unwrap();
    let fog = String::from_utf8_lossy(&fog);
    let from = "return (fogEnabled == 0.0) ? 0.0 : (fDistance - fogStart) * fogInvEndMinusStart;";
    assert_eq!(fog.matches(from).count(), 1);
    std::fs::write(r.dir.join("user/override/inc_fog.shd"), fog.replace(from, "return 0.0;"))
        .unwrap();
    r
}

fn check(side: Side, camera: &Camera, img: &Rgba, water: bool, soft: bool) -> Vec<String> {
    let j = judge(side, img, camera);
    eprintln!("{}", j.said());
    assert!(j.void.is_none(), "{:?}", j.void);
    let mut faults = Vec::new();
    for (i, &(test, a_first)) in (if soft { OTHER } else { ROWS }).iter().enumerate() {
        if !water && test == Test::Water {
            continue;
        }
        for k in 0..4 {
            let want = if a_near(k) == a_first { Order::Near } else { Order::Far };
            let got = &j.pairs[4 * i + k];
            if !holds(got, want) {
                faults.push(format!("{test:?} {k}: {got:?} expected {want:?}"));
            }
        }
    }
    faults
}

#[test]
#[ignore]
fn means_moonglow() {
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    mg_testkit::gpu::hold();
    let gpu = &Gpu::headless().unwrap();
    let mut faults = Vec::new();
    for soft in [false, true] {
        let r = build(soft);
        let camera = camera(focus_of(player_height(&r.game).1));
        for (n, img) in draw(gpu, &r, &camera, 0.0, "order").iter().enumerate() {
            let failed = check(Side::Moonglow, &camera, img, n != 0, soft);
            eprintln!("soft {soft} path {n} {failed:?}");
            faults.extend(failed);
        }
    }
    assert!(faults.is_empty(), "{faults:?}");
}

#[test]
#[ignore]
fn means_client() {
    let _ = corpus!();
    let camera = camera(focus_of(player_height(&base_game()).1));
    let images = std::env::var_os("MG_MEANS_PICTURES").expect("captured client PNGs");
    let mut n = 0;
    for path in std::env::split_paths(&images) {
        let img = common::read_png(&path);
        let faults =
            check(Side::Client, &camera, &img, true, std::env::var_os("MG_MEANS_SOFT").is_some());
        assert!(faults.is_empty(), "{}: {faults:?}", path.display());
        n += 1;
    }
    assert!(n > 0);
}
