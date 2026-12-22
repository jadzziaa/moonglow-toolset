//! Which texture a replacement reaches on an object with materials.
//! The first seventeen cards are the cases in issue 59. A replacement
//! comes from the placed object's field, or the same change made on entry
//! by ReplaceObjectTexture. Each run uses the same camera as the order
//! cards. Nothing in the picture is used to position the samples.

use super::super::{
    batch8d::{project, solid},
    batch10::slot,
    uv_sets::UV_VS,
};
use super::*;

/// Model bitmap, separate material, old and new names, expected color.
/// Empty names in the last two places mean no replacement.
type Row = (&'static str, &'static str, &'static str, &'static str, char);

const ROWS: &[Row] = &[
    ("red", "", "", "", 'R'),
    ("same", "", "", "", 'R'),
    ("own", "", "", "", 'B'),
    ("red", "blue", "", "", 'B'),
    ("red", "", "red", "green", 'G'),
    ("same", "", "same", "green", 'R'),
    ("own", "", "own", "green", 'B'),
    ("own", "", "azure", "green", 'B'),
    ("red", "blue", "red", "green", 'G'),
    ("red", "blue", "azure", "green", 'R'),
    ("red", "blue", "blue", "green", 'R'),
    ("red", "", "red", "yellow", 'Y'),
    ("same", "", "same", "yellow", 'Y'),
    ("red", "blue", "blue", "yellow", 'R'),
    ("red", "blue", "red", "yellow", 'Y'),
    ("red", "blue", "none", "green", 'R'),
    ("own", "", "none", "green", 'B'),
    // Even a replacement without a diffuse picture drops materialname. Only 'empty' has its own image.
    ("red", "blue", "red", "missing", 'R'),
    ("red", "blue", "red", "empty", 'R'),
    // An MTR by each name. Does the bitmap's take over?
    ("own", "yellow", "", "", 'Y'),
    ("own", "yellow", "none", "green", 'B'),
    // Two meshes on one placeable, only the first bitmap replaced.
    ("red", "blue", "red", "green", 'G'),
    ("second", "blue", "", "", 'R'),
    // The map reader and three controls that change just one input.
    ("slots", "", "", "", 'M'),
    ("xnormal", "", "", "", 'B'),
    ("xspec", "", "", "", 'W'),
    ("xrough", "", "", "", 'R'),
    ("slots", "", "normal", "green", 'M'),
    ("slots", "", "spec", "green", 'M'),
    ("slots", "", "rough", "green", 'M'),
    // A new MTR carries its three maps and its parameter.
    ("red", "blue", "red", "slots", 'M'),
    ("red", "", "red", "param", 'C'),
    // Invalid names, including a replacement of a bitmap not on the mesh.
    ("red", "blue", "red", "absent", 'R'),
    ("red", "blue", "none", "absent", 'R'),
    ("red", "blue", "none", "empty", 'R'),
    ("own", "yellow", "own", "empty", 'R'),
    // The same changes on static placeables as on cards 4, 8, 11 and 14.
    ("red", "", "red", "green", 'R'),
    ("red", "blue", "red", "green", 'B'),
    ("red", "", "red", "yellow", 'R'),
    ("red", "blue", "red", "yellow", 'B'),
];

/// Read the red of the normal, specular and roughness maps. An MTR
/// parameter of 9 flips the first two channels, magenta to cyan.
const FRAGMENT: &str = r#"
#define SHADER_TYPE 2
uniform sampler2D texUnit1;
uniform sampler2D texUnit2;
uniform sampler2D texUnit3;
uniform int nCheck;
void main() {
    vec3 maps = vec3(texture2D(texUnit1,vec2(0.5)).r,
                     texture2D(texUnit2,vec2(0.5)).r,
                     texture2D(texUnit3,vec2(0.5)).r);
    if (nCheck == 9) maps.xy = vec2(1.0) - maps.xy;
    gl_FragColor = vec4(maps, 1.0);
}
"#;

fn files() -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    for (name, color) in [
        ("red", 'R'),
        ("same", 'R'),
        ("own", 'R'),
        ("second", 'R'),
        ("azure", 'B'),
        ("green", 'G'),
        ("gold", 'Y'),
        ("empty", 'G'),
        ("normal", 'R'),
        ("spec", 'G'),
        ("rough", 'R'),
    ] {
        let [r, g, b] = rgb(color);
        files.push((format!("r59{name}.tga"), solid([r, g, b, 255])));
    }
    for (name, text) in [
        ("same", "texture0 r59same"),
        ("own", "texture0 r59azure"),
        ("blue", "texture0 r59azure"),
        ("yellow", "texture0 r59gold"),
        ("missing", "texture1 r59normal"),
        ("empty", "texture1 r59normal"),
    ] {
        files.push((format!("r59{name}.mtr"), format!("{text}\n").into_bytes()));
    }
    files.push(("r59vs.shd".into(), UV_VS.as_bytes().to_vec()));
    files.push(("r59fs.shd".into(), FRAGMENT.as_bytes().to_vec()));
    for (name, normal, spec, rough, check) in [
        ("slots", "normal", "spec", "rough", 0),
        ("xnormal", "green", "spec", "rough", 0),
        ("xspec", "normal", "red", "rough", 0),
        ("xrough", "normal", "spec", "green", 0),
        ("param", "normal", "spec", "rough", 9),
    ] {
        let text = format!(
            "texture0 r59red\nrenderhint NormalAndSpecMapped\ntexture1 r59{normal}\n\
             texture2 r59{spec}\ntexture3 r59{rough}\ncustomshadervs r59vs\n\
             customshaderfs r59fs\nparameter int nCheck {check}\n"
        );
        files.push((format!("r59{name}.mtr"), text.into_bytes()));
    }
    files
}

fn mesh(model: &str, i: usize, x: f32) -> String {
    let (bitmap, material, ..) = ROWS[i];
    let text = node_text(
        model,
        &(format!("square{i}"), [x, 0.0, 0.0], format!("r59{bitmap}"), card('R', 255, 1.0, 1.0, 0)),
    );
    let mtr =
        if material.is_empty() { String::new() } else { format!("  materialname r59{material}\n") };
    text.replace("  ambient", &format!("{mtr}  selfillumcolor 1 1 1\n  ambient"))
}

fn build(binary: bool, by_script: bool) -> Reading {
    let mut files = files();
    let mut names = Vec::new();
    for i in 0..ROWS.len() {
        if i == 22 {
            continue;
        }
        let name = format!("r59card{i}");
        let mut meshes = mesh(&name, i, 0.0);
        if i == 21 {
            meshes += &mesh(&name, 22, 2.0);
        }
        let text = model_text(&name, &meshes);
        let bytes = if binary {
            mg_mdl::compile::compile(text.as_bytes(), &Default::default()).unwrap().binary
        } else {
            text.into_bytes()
        };
        files.push((format!("{name}.mdl"), bytes));
        names.push((name, i));
    }
    let list: Vec<_> = names.iter().map(|(n, _)| (n.as_str(), 0)).collect();
    let (rows, first) = placeables_with(&base_game(), &list);
    files.push(("placeables.2da".into(), rows.into_bytes()));
    let mut r = cobbles(&format!("replaced_{}_{}", u8::from(binary), u8::from(by_script)), &files);
    let mut script = String::new();
    for (j, (name, i)) in names.iter().enumerate() {
        let (_, _, old, new, _) = ROWS[*i];
        let mut fields = vec![
            ("Static", Value::Byte(u8::from(*i >= 36))),
            ("Tag", Value::String(name.as_bytes().to_vec())),
        ];
        if !old.is_empty() {
            if by_script {
                script += &format!(
                    "ReplaceObjectTexture(GetObjectByTag(\"{name}\"), \"r59{old}\", \"r59{new}\");\n    "
                );
            } else {
                let mut pair = mg_gff::Struct::new(0);
                for (label, tex) in [("OldTexture", old), ("NewTexture", new)] {
                    pair.set(label, Value::resref(ResRef::from_str(&format!("r59{tex}")).unwrap()));
                }
                let mut changes = mg_gff::Struct::new(9);
                changes.set("TextureReplaceLi", Value::List(vec![pair]));
                fields.push(("TextureReplace", Value::Struct(changes)));
            }
        }
        let [x, y] = slot(*i);
        r.place(first + j as u32, [x, y, 0.0], 0.0, &fields);
    }
    save_cards(&mut r, &script);
    r
}

fn colors_of(img: &Rgba, camera: &Camera, maps: bool) -> String {
    assert_eq!((img.width, img.height), SIZE);
    let mut colors = String::new();
    for (i, &(_, _, _, _, color)) in ROWS.iter().enumerate() {
        let (x, y) = project(camera, Vec3::new(slot(i)[0], slot(i)[1], 0.5), SIZE.0, SIZE.1);
        let mut sum = [0u32; 3];
        let (x, y) = (x.round() as u32, y.round() as u32);
        for v in y - 4..=y + 4 {
            for u in x - 4..=x + 4 {
                let p = img.pixel(u, v);
                for k in 0..3 {
                    sum[k] += u32::from(p[k]);
                }
            }
        }
        let seen = sum.map(|n| (n / 81) as u8);
        let hi = *seen.iter().max().unwrap();
        let lo = *seen.iter().min().unwrap();
        let [red, green, blue] = seen.map(|c| u32::from(c) * 2 > u32::from(hi));
        let observed = if hi < 64 || (hi - lo < 45 && lo < 170) {
            '?'
        } else {
            match (red, green, blue) {
                (true, false, false) => 'R',
                (false, true, false) => 'G',
                (false, false, true) => 'B',
                (true, true, false) => 'Y',
                (true, false, true) => 'M',
                (false, true, true) => 'C',
                (true, true, true) => 'W',
                _ => '?',
            }
        };
        let expected = if !maps && (23..32).contains(&i) { 'R' } else { color };
        eprintln!("{i:02} ({x},{y}) {seen:?} expected {expected} saw {observed}");
        colors.push(observed);
    }
    colors
}

fn check(camera: &Camera, img: &Rgba, maps: bool) -> String {
    let expected: String = ROWS
        .iter()
        .enumerate()
        .map(|(i, r)| if !maps && (23..32).contains(&i) { 'R' } else { r.4 })
        .collect();
    let actual = colors_of(img, camera, maps);
    if actual == expected { String::new() } else { format!("expected {expected}, saw {actual}") }
}

/// Prepare four scratch modules and check Moonglow with both shader
/// choices. Capture each separately on the isolated display, then give
/// the pictures to `replaced_client` in MG_REPLACED_PICTURES.
#[test]
#[ignore]
fn replaced_moonglow() {
    let _ = corpus!();
    let _ = oracle_tool!("nwn_script_comp");
    mg_testkit::gpu::hold();
    let gpu = &Gpu::headless().expect("a GPU");
    let mut faults = Vec::new();
    for binary in [false, true] {
        let r = build(binary, false);
        let camera = camera(focus_of(player_height(&r.game).1));
        for (on, img) in draw(gpu, &r, &camera, 0.0, "replaced").iter().enumerate() {
            let message = check(&camera, img, on != 0);
            if !message.is_empty() {
                faults.push(format!("binary {binary} shaders {on}: {message}"));
            }
        }
        build(binary, true);
    }
    assert!(faults.is_empty(), "{faults:?}");
}

#[test]
#[ignore]
fn replaced_client() {
    let _ = corpus!();
    let camera = camera(focus_of(player_height(&base_game()).1));
    let images = std::env::var_os("MG_REPLACED_PICTURES").expect("captured client PNGs");
    let mut n = 0;
    for path in std::env::split_paths(&images) {
        let img = common::read_png(&path);
        let message = check(&camera, &img, true);
        assert!(message.is_empty(), "{}: {message}", path.display());
        n += 1;
    }
    assert!(n > 0);
}
