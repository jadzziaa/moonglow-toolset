//! `mg haks --usage`: a module of our own, with two haks of our own in a
//! scratch user directory, over the game's install: which hak resources
//! its area's tile, its placeable and its area's script reach, which none
//! does, which a higher hak shadows, and which aren't judged.

use mg_core::{ResRef, ResType};
use mg_gff::{Gff, Struct, Value};
use mg_module::{Module, ModuleLocation};
use mg_resman::{GameInstall, ResKey};
use mg_schema::{ExoString, StructExt, ifo};
use serde_json::Value as Json;

const MODEL: &str = "newmodel NAME\nsetsupermodel NAME NULL\nclassification Tile\n\
    setanimationscale 1\nbeginmodelgeom NAME\nnode dummy NAME\n  parent NULL\nendnode\n\
    node trimesh box\n  parent NAME\n  bitmap TEX\n  verts 3\n    0 0 0\n    1 0 0\n    \
    0 1 0\n  faces 1\n    0 1 2 1 0 0 0 0\nendnode\nendmodelgeom NAME\ndonemodel NAME\n";

fn model(name: &str, texture: &str) -> Vec<u8> {
    MODEL.replace("NAME", name).replace("TEX", texture).into_bytes()
}

fn hak(path: &std::path::Path, files: &[(&str, Vec<u8>)]) {
    let mut w = mg_erf::ErfWriter::new(*b"HAK ");
    for (name, data) in files {
        let k = ResKey::from_filename(name).unwrap();
        w.add(k.resref, k.restype, data.clone()).unwrap();
    }
    std::fs::write(path, w.to_bytes().unwrap()).unwrap();
}

#[test]
fn usage_says_what_the_module_reaches_in_each_hak() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("mg-haks-usage");
    let user = dir.join("user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    // The first tile of the city tileset, which the area places.
    let game = mg_testkit::shared_resman(&GameInstall::new(&root, None, "en")).unwrap();
    let set = game.get(&ResKey::parse("tcn01", ResType::SET).unwrap()).unwrap();
    let set = mg_set::Tileset::parse(&set, mg_core::Codepage::WINDOWS_1252).unwrap();
    let tile = set.tiles[0].model.to_ascii_lowercase();

    hak(
        &user.join("hak/mg_usage.hak"),
        &[
            // The game's armoire and the tile, replaced, and what they use.
            ("plc_a01.mdl", model("plc_a01", "mg_usage_wood")),
            ("mg_usage_wood.tga", b"tga".to_vec()),
            (&format!("{tile}.mdl"), model(&tile, "mg_usage_tile")),
            ("mg_usage_tile.dds", b"dds".to_vec()),
            ("mg_usage_s.ncs", b"NCS V1.0".to_vec()),
            ("mg_usage_unused.mdl", model("mg_usage_unused", "mg_usage_wood")),
            ("mg_usage.2da", b"2DA V2.0\n".to_vec()),
        ],
    );
    hak(&user.join("hak/mg_usage_top.hak"), &[("mg_usage_wood.tga", b"tga2".to_vec())]);

    let mut m = Module::new();
    let mut info = Gff::new(*b"IFO ");
    for h in ["mg_usage_top", "mg_usage"] {
        let mut s = ifo::MOD_HAK_LIST.new_item();
        s.write(&ifo::mod_hak_list::MOD_HAK, ExoString::from(h));
        info.root.items_mut(&ifo::MOD_HAK_LIST).push(s);
    }
    let mut a = ifo::MOD_AREA_LIST.new_item();
    a.write(&ifo::mod_area_list::AREA_NAME, ResRef::from_str("a1").unwrap());
    info.root.items_mut(&ifo::MOD_AREA_LIST).push(a);
    m.set_info(&info).unwrap();
    let mut are = Gff::new(*b"ARE ");
    are.root.set("Tileset", Value::resref(ResRef::from_str("tcn01").unwrap()));
    are.root.set("OnEnter", Value::resref(ResRef::from_str("mg_usage_s").unwrap()));
    let mut t = Struct::new(1);
    t.set("Tile_ID", Value::Int(0));
    are.root.set("Tile_List", Value::List(vec![t]));
    m.set_gff(ResKey::parse("a1", ResType::ARE).unwrap(), &are).unwrap();
    let mut git = Gff::new(*b"GIT ");
    let mut p = Struct::new(9);
    p.set("Appearance", Value::Dword(0));
    git.root.set("Placeable List", Value::List(vec![p]));
    m.set_gff(ResKey::parse("a1", ResType::GIT).unwrap(), &git).unwrap();
    m.save_as(&ModuleLocation::Folder(dir.join("module"))).unwrap();

    let out = crate::mg_on(&root, Some(user.as_ref()))
        .arg("--json")
        .args(["haks", "--usage", dir.join("module").to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let v: Json = serde_json::from_slice(&out.stdout).unwrap();
    let usage = v["usage"].as_array().unwrap();
    let hak = |name: &str| usage.iter().find(|u| u["name"] == name).unwrap();
    let names = |u: &Json, list: &str| -> Vec<String> {
        u[list]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r.as_str().map_or_else(|| r["resource"].to_string(), str::to_string))
            .map(|s| s.trim_matches('"').to_string())
            .collect()
    };
    let content = hak("mg_usage");
    let mut used = names(content, "used_resources");
    used.sort();
    let mut expected = vec![
        "mg_usage_s.ncs".to_string(),
        "mg_usage_tile.dds".into(),
        "plc_a01.mdl".into(),
        format!("{tile}.mdl"),
    ];
    expected.sort();
    assert_eq!(used, expected, "{v}");
    let from = |r: &str| {
        content["used_resources"].as_array().unwrap().iter().find(|u| u["resource"] == r).unwrap()
            ["from"]
            .clone()
    };
    assert_eq!(from("plc_a01.mdl"), "a1.git");
    assert_eq!(from("mg_usage_s.ncs"), "a1.are");
    assert_eq!(names(content, "unused_resources"), ["mg_usage_unused.mdl"]);
    assert_eq!(names(content, "shadowed_resources"), ["mg_usage_wood.tga"]);
    assert_eq!(names(content, "not_judged_resources"), ["mg_usage.2da"]);
    assert_eq!(content["resources"], 7);
    assert_eq!(names(hak("mg_usage_top"), "used_resources"), ["mg_usage_wood.tga"]);

    // As text: a line a hak, and the whole.
    let out = crate::mg_on(&root, Some(user.as_ref()))
        .args(["haks", "--usage", dir.join("module").to_str().unwrap()])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("mg_usage\t4 of 7 used"), "{text}");
    assert!(text.contains("1 unused, 1 shadowed, 1 not judged"), "{text}");
    assert!(text.contains("All\t5 of 8 used"), "{text}");
    assert!(text.contains("nothing reaches 0 of 2 haks"), "{text}");
}

/// `mg --userpatch` reads the haks userpatch.ini names, as the window's
/// Options › General switch does (off unless asked for), and Verify warns
/// of a script only such a hak or the user's override has.
#[test]
fn userpatch_haks_are_read_when_asked_for() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("mg-userpatch");
    let user = dir.join("user");
    std::fs::create_dir_all(user.join("patch")).unwrap();
    std::fs::create_dir_all(user.join("override")).unwrap();
    std::fs::write(user.join("userpatch.ini"), "[Patch]\r\nPatchFile000=mg_up\r\n").unwrap();
    hak(&user.join("patch/mg_up.hak"), &[("mg_up_load.ncs", Vec::new())]);
    std::fs::write(user.join("override/mg_up_beat.ncs"), b"").unwrap();
    let mut m = Module::new();
    let mut info = Gff::new(*b"IFO ");
    info.root.write(&ifo::MOD_ON_MOD_LOAD, ResRef::from_str("mg_up_load").unwrap());
    info.root.write(&ifo::MOD_ON_HEARTBEAT, ResRef::from_str("mg_up_beat").unwrap());
    m.set_info(&info).unwrap();
    let module = dir.join("module");
    m.save_as(&ModuleLocation::Folder(module.clone())).unwrap();
    let run = |args: &[&str]| -> Json {
        let mut c = crate::mg_on(&root, Some(user.as_ref()));
        let out = c.arg("--json").args(args).output().unwrap();
        serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stdout)))
    };
    assert!(run(&["which", "mg_up_load.ncs"])["error"].is_string(), "off unless asked for");
    let found = run(&["--userpatch", "which", "mg_up_load.ncs"]);
    assert_eq!(found["layer"], "userpatch:mg_up", "{found}");
    let verified = run(&["--userpatch", "verify", module.to_str().unwrap()]);
    let mut said: Vec<(String, String, String)> = verified["missing"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| {
            let s = |k: &str| x[k].as_str().unwrap_or_default().to_string();
            (s("target"), s("only_in"), s("severity"))
        })
        .collect();
    said.sort();
    let s = |a: &str, b: &str| (a.to_string(), b.to_string(), "warning".to_string());
    assert_eq!(said, [s("mg_up_beat", "override"), s("mg_up_load", "userpatch")], "{verified}");
    // Left out by the kind of the player's own content (a builder who keeps
    // content in override): that one, then all of them.
    let targets = |skip: &str| -> Vec<String> {
        let v = run(&["--userpatch", "verify", module.to_str().unwrap(), "--skip", skip]);
        let missing = v["missing"].as_array().unwrap_or_else(|| panic!("{v}"));
        missing.iter().map(|x| x["target"].as_str().unwrap().to_string()).collect()
    };
    assert_eq!(targets("references:override"), ["mg_up_load"]);
    assert!(targets("references:local").is_empty());
}

/// `mg verify --skip` with a glob over a hak's models (GitHub issue 62,
/// the reporter's case: `ashto_*.mdl`): the models it matches are not
/// checked, and the JSON names them; the hak's other model still is. A hak
/// the module has gives no warning; one it does not have does.
#[test]
fn verify_skip_globs_leave_out_a_hak_s_models() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("mg-verify-skip-hak-globs");
    let user = dir.join("user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    // (A text model whose face names vertices it does not have: `mdl-text`.)
    let bad = |n: &str| {
        format!(
            "newmodel {n}\nsetsupermodel {n} NULL\nclassification character\n\
             beginmodelgeom {n}\nnode dummy {n}\n  parent NULL\nendnode\n\
             node trimesh mesh\n  parent {n}\n  verts 1\n    0 0 0\n  faces 1\n\
             0 1 2 1 0 0 0 1\nendnode\nendmodelgeom {n}\ndonemodel {n}\n"
        )
        .into_bytes()
    };
    let names = ["mg_ashto_256", "mg_ashto_257", "mg_keep_01"];
    let files: Vec<(String, Vec<u8>)> =
        names.iter().map(|n| (format!("{n}.mdl"), bad(n))).collect();
    let files: Vec<(&str, Vec<u8>)> = files.iter().map(|(n, d)| (n.as_str(), d.clone())).collect();
    hak(&user.join("hak/mg_glob.hak"), &files);
    let mut m = Module::new();
    let mut info = Gff::new(*b"IFO ");
    let mut s = ifo::MOD_HAK_LIST.new_item();
    s.write(&ifo::mod_hak_list::MOD_HAK, ExoString::from("mg_glob"));
    info.root.items_mut(&ifo::MOD_HAK_LIST).push(s);
    m.set_info(&info).unwrap();
    let module = dir.join("module");
    m.save_as(&ModuleLocation::Folder(module.clone())).unwrap();
    let run = |skip: &[&str]| -> Json {
        let mut c = crate::mg_on(&root, Some(user.as_ref()));
        let out = c.args(["--json", "verify"]).arg(&module).args(skip).output().unwrap();
        serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stdout)))
    };
    let models = |v: &Json| -> Vec<String> {
        let mut found: Vec<String> = (v["findings"].as_array().unwrap().iter())
            .map(|f| f["resource"].as_str().unwrap().to_ascii_lowercase())
            .collect();
        found.dedup();
        found
    };
    let all = run(&[]);
    assert_eq!(models(&all), ["mg_ashto_256.mdl", "mg_ashto_257.mdl", "mg_keep_01.mdl"], "{all}");
    let v = run(&["--skip", "MG_ASHTO_25[6-9].mdl", "--skip", "mg_glob.hak,hak:mg_none"]);
    assert_eq!(models(&v), Vec::<String>::new(), "{v}");
    let v = run(&["--skip", "MG_ASHTO_25[6-9].mdl", "--skip", "hak:mg_none"]);
    assert_eq!(models(&v), ["mg_keep_01.mdl"], "{v}");
    let matched = &v["skipped"]["mg_ashto_25[6-9].mdl"];
    let names: Vec<String> = (matched["matched"].as_array().unwrap().iter())
        .map(|n| n.as_str().unwrap().to_ascii_lowercase())
        .collect();
    assert_eq!(names, ["mg_ashto_256.mdl", "mg_ashto_257.mdl"], "{v}");
    let notes = v["notes"].to_string();
    assert!(
        notes.contains("hak:mg_none (from --skip) leaves nothing out: the module has no such hak"),
        "{notes}"
    );
    let v = run(&["--skip", "mg_glob.hak"]);
    assert!(!v["notes"].to_string().contains("leaves nothing out"), "{v}");
}

/// `mg which --module`: a table in two of the module's haks and the game
/// (a builder's report: only the highest was found). Every copy, the one
/// the game reads first, the others as overridden by it.
#[test]
fn which_names_every_copy_of_a_resource() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("mg-which-copies");
    let user = dir.join("user");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    let table = |n: &str| format!("2DA V2.0\n\n LABEL\n0 {n}\n").into_bytes();
    hak(&user.join("hak/mg_which_top.hak"), &[("portraits.2da", table("top"))]);
    hak(&user.join("hak/mg_which_low.hak"), &[("portraits.2da", table("low"))]);
    let mut m = Module::new();
    let mut info = Gff::new(*b"IFO ");
    for h in ["mg_which_top", "mg_which_low"] {
        let mut s = ifo::MOD_HAK_LIST.new_item();
        s.write(&ifo::mod_hak_list::MOD_HAK, ExoString::from(h));
        info.root.items_mut(&ifo::MOD_HAK_LIST).push(s);
    }
    m.set_info(&info).unwrap();
    m.save_as(&ModuleLocation::Folder(dir.join("module"))).unwrap();
    let which = |json: bool| {
        let mut c = crate::mg_on(&root, Some(user.as_ref()));
        if json {
            c.arg("--json");
        }
        let out = c
            .args(["which", "portraits.2da", "--module", dir.join("module").to_str().unwrap()])
            .output()
            .unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        out.stdout
    };
    let v: Json = serde_json::from_slice(&which(true)).unwrap();
    assert_eq!(v["layer"], "hak:mg_which_top", "{v}");
    let copies = v["copies"].as_array().unwrap();
    let layers: Vec<&str> = copies.iter().map(|c| c["layer"].as_str().unwrap()).collect();
    assert_eq!(layers[..2], ["hak:mg_which_top", "hak:mg_which_low"], "{v}");
    assert!(layers[2..].iter().any(|l| l.starts_with("key:")), "the game's own: {v}");
    assert!(copies[0]["overridden_by"].is_null());
    assert!(copies[1..].iter().all(|c| c["overridden_by"] == "hak:mg_which_top"), "{v}");
    let text = String::from_utf8(which(false)).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines[..2],
        ["hak:mg_which_top", "hak:mg_which_low (overridden by hak:mg_which_top)"]
    );
    // Without the module: the game's alone.
    let out = crate::mg_on(&root, Some(user.as_ref()))
        .args(["--json", "which", "portraits.2da"])
        .output()
        .unwrap();
    let v: Json = serde_json::from_slice(&out.stdout).unwrap();
    assert!(v["layer"].as_str().unwrap().starts_with("key:"), "{v}");
}
