//! Visual transforms (Adjust Location's Scale, Rotation and Translation)
//! in the engine: what it reads from a module's GIT, read back by script
//! (`GetObjectVisualTransform`), and how its own save writes one a script
//! set. Placed objects are given theirs by Moonglow's own edits
//! (`mg_area::edit::visual_transform_edits`, what Adjust Location
//! applies), so the test holds what Moonglow writes to what the engine
//! reads: a builder's mirror (scaled 0.46, tilted -50.8° about X) as a
//! dynamic placeable, Useable or not, and as a static one; a creature, a
//! door and an item; and the older `VisualTransform` struct. The server
//! reads every one of them, the static placeable's too (what the client
//! draws is another matter: a static placeable without it, settled by
//! `visual_transforms_look` in `client_render.rs`).

use std::time::Duration;

use glam::Vec3;
use mg_area::{AreaObject, ObjectKind, VisualTransform};
use mg_core::{ResRef, ResType};
use mg_edit::{Command, Workspace};
use mg_gff::{Gff, Struct, Value};
use mg_module::ModuleLocation;
use mg_module::instances::{Placement, Placing, git_list, instance};
use mg_module::new::{AreaSpec, add_area, new_module};
use mg_resman::{GameInstall, ResKey};
use mg_rules::GameData;
use mg_schema::{StructExt, ifo};
use mg_testkit::engine::{run_server, save_game, server_binary};
use mg_testkit::{corpus, oracle_tool, scratch_dir};

use crate::common::compile;

fn r(s: &str) -> ResRef {
    ResRef::from_str(s).unwrap()
}

/// The builder's mirror: Scale 0.46, X Rotation -50.8.
const MIRROR: VisualTransform = VisualTransform {
    scale: Vec3::splat(0.46),
    rotate: Vec3::new(-50.8, 0.0, 0.0),
    translate: Vec3::ZERO,
};

/// Logs, for each tag, whether it was found and its scale, rotations
/// about X, Y and Z and Z translation as the engine holds them; then sets
/// one on `MG_SCRIPTED` by script, for the save to show how the engine
/// writes one.
const PROBE: &str = r#"
void Log(string s) { WriteTimestampedLogEntry(s); }

string F(float f) { return FloatToString(f, 0, 2); }

void Seen(string sTag)
{
    object o = GetObjectByTag(sTag);
    Log("MG_VT " + sTag + "|" + IntToString(GetIsObjectValid(o)) + "|"
        + F(GetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_SCALE)) + "|"
        + F(GetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_ROTATE_X)) + "|"
        + F(GetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_ROTATE_Y)) + "|"
        + F(GetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_ROTATE_Z)) + "|"
        + F(GetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_TRANSLATE_Z)));
}

void main()
{
    Seen("MG_DYNAMIC");
    Seen("MG_USEABLE");
    Seen("MG_STATIC");
    Seen("MG_LEGACY");
    Seen("MG_PLAIN");
    Seen("MG_CREATURE");
    Seen("MG_DOOR");
    Seen("MG_ITEM");
    object o = GetObjectByTag("MG_SCRIPTED");
    SetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_SCALE, 0.46);
    SetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_ROTATE_X, -50.8);
    Log("MG_DONE");
    Log("MG_READY");
}
"#;

/// A module with the objects the probe asks about, given their visual
/// transforms as Adjust Location writes them, saved where the server
/// finds it.
fn module(game: &GameData, dir: &std::path::Path) -> std::path::PathBuf {
    let mut rng = fastrand::Rng::with_seed(9);
    let mut m = new_module(game, "Visual Transforms", &mut rng).unwrap();
    let spec = AreaSpec { name: "Transforms".into(), tileset: r("ttr01"), width: 4, height: 4 };
    let area = add_area(&mut m, game, &spec, &mut rng).unwrap();
    let get = |name: &str, t: ResType| -> Struct {
        Gff::read(&game.resman.get(&ResKey::new(r(name), t)).unwrap()).unwrap().root
    };
    let items = |_: ResRef| -> Option<Struct> { None };
    let placing = Placing { game, item: &items };
    let git_key = ResKey::new(area, ResType::GIT);
    let mut git = m.gff(&git_key).unwrap().unwrap();
    // (tag, blueprint, Static, Useable)
    let placeables = [
        ("MG_DYNAMIC", 0, 0),
        ("MG_USEABLE", 0, 1),
        ("MG_STATIC", 1, 0),
        ("MG_LEGACY", 0, 0),
        ("MG_PLAIN", 0, 0),
        ("MG_SCRIPTED", 0, 0),
    ];
    let mut add = |t: ResType, s: Struct| {
        let (list, _) = git_list(t).unwrap();
        let mut objects = git.root.list(list).unwrap_or(&[]).to_vec();
        objects.push(s);
        git.root.set(list, Value::List(objects));
    };
    for (i, (tag, is_static, useable)) in placeables.into_iter().enumerate() {
        let mut s = get("plc_barrel", ResType::UTP);
        s.set("Tag", Value::String(tag.as_bytes().to_vec()));
        // placeables.2da 447: Mirror.
        s.set("Appearance", Value::Dword(447));
        s.set("Static", Value::Byte(is_static));
        s.set("Useable", Value::Byte(useable));
        let at = Placement { position: [4.0 + 4.0 * i as f32, 20.0, 0.0], rotation: 0.0 };
        add(ResType::UTP, instance(&placing, ResType::UTP, &s, at, &[]).unwrap());
    }
    for (name, t, tag, x) in [
        ("nw_badger", ResType::UTC, "MG_CREATURE", 8.0),
        ("nw_door_ttr_01", ResType::UTD, "MG_DOOR", 16.0),
        ("nw_wswss001", ResType::UTI, "MG_ITEM", 24.0),
    ] {
        let mut s = get(name, t);
        s.set("Tag", Value::String(tag.as_bytes().to_vec()));
        let at = Placement { position: [x, 30.0, 0.0], rotation: 0.0 };
        add(t, instance(&placing, t, &s, at, &[]).unwrap());
    }
    m.set_gff(git_key, &git).unwrap();
    let probe = compile(dir, "mg_probe", PROBE);
    let mut info = m.info().unwrap();
    info.root.write(&ifo::MOD_ON_MOD_LOAD, r("mg_probe"));
    m.set_info(&info).unwrap();
    m.set(ResKey::new(r("mg_probe"), ResType::NCS), probe);

    // Adjust Location's edits, as the window applies them.
    let mut ws = Workspace::new(m);
    let wanted = ["MG_DYNAMIC", "MG_USEABLE", "MG_CREATURE", "MG_DOOR", "MG_ITEM"];
    for kind in [ObjectKind::Placeable, ObjectKind::Creature, ObjectKind::Door, ObjectKind::Item] {
        let root = ws.doc(&git_key).unwrap().root.clone();
        for (index, s) in root.list(kind.list()).unwrap_or(&[]).iter().enumerate() {
            let o = AreaObject::placed(kind, index, s);
            if !wanted.contains(&o.tag.as_str()) {
                continue;
            }
            assert!(o.takes_visual_transform(), "{} takes one", o.tag);
            let edits = mg_area::edit::visual_transform_edits(git_key, &o, s, MIRROR);
            assert!(!edits.is_empty(), "{}: an edit", o.tag);
            ws.apply(Command::new("Adjust Location", edits)).unwrap();
        }
    }
    // A static placeable's file may still have one (set before it was
    // made static elsewhere, or by hand); and the older struct.
    let root = ws.doc(&git_key).unwrap().root.clone();
    let mut edits = Vec::new();
    for (index, s) in root.list("Placeable List").unwrap().iter().enumerate() {
        let (label, value) = match s.string("Tag").unwrap_or_default() {
            b"MG_STATIC" => ("VisTransformList", mg_area::edit::visual_transform_list(MIRROR)),
            b"MG_LEGACY" => {
                let mut v = Struct::new(6);
                for a in ["X", "Y", "Z"] {
                    v.set(&format!("Scale{a}"), Value::Float(0.46));
                }
                v.set("RotateX", Value::Float(-50.8));
                ("VisualTransform", Value::Struct(v))
            }
            _ => continue,
        };
        edits.push(mg_edit::Edit::SetField {
            key: git_key,
            path: mg_edit::GffPath::root().item("Placeable List", index),
            label: label.into(),
            value: Some(value),
        });
    }
    ws.apply(Command::new("By hand", edits)).unwrap();
    let user = dir.join("user");
    ws.save_as(&ModuleLocation::Archive(user.join("modules/mg_vt.mod"))).unwrap();
    // And as a folder: the same GIT, field for field.
    let folder = dir.join("folder");
    ws.save_as(&ModuleLocation::Folder(folder.clone())).unwrap();
    let saved = mg_module::Module::open(&user.join("modules/mg_vt.mod")).unwrap();
    let in_folder = mg_module::Module::open(&folder).unwrap();
    assert_eq!(
        saved.gff(&git_key).unwrap().unwrap().root,
        in_folder.gff(&git_key).unwrap().unwrap().root
    );
    user
}

/// The GIT through a nasher project's JSON and back as nasher packs it
/// (neverwinter.nim's `nwn_gff`): the visual transforms are as Moonglow
/// wrote them.
fn through_nasher(dir: &std::path::Path, user: &std::path::Path) {
    let m = mg_module::Module::open(&user.join("modules/mg_vt.mod")).unwrap();
    let key = *m.keys_of(ResType::GIT).next().unwrap();
    let git = m.gff(&key).unwrap().unwrap();
    let conv = mg_module::nasher::Conversion::default();
    let json = conv.to_source(ResType::GIT, &git).unwrap();
    let source = dir.join(format!("{}.git.json", key.resref));
    std::fs::write(&source, &json).unwrap();
    let packed = dir.join(format!("{}.git", key.resref));
    let nwn_gff = mg_testkit::nwn_tool("nwn_gff").expect("nwn_gff");
    let out = std::process::Command::new(nwn_gff)
        .args(["-i", source.to_str().unwrap(), "-o", packed.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success(), "nwn_gff: {}", String::from_utf8_lossy(&out.stderr));
    let back = Gff::read(&std::fs::read(&packed).unwrap()).unwrap();
    // (`nwn_gff` keeps fields in hash order, a known divergence: compared
    // with each struct's fields sorted.)
    fn sorted(v: &Value) -> Value {
        let in_order = |s: &Struct| {
            let mut s = s.clone();
            for f in &mut s.fields {
                f.value = sorted(&f.value);
            }
            s.fields.sort_by(|a, b| a.label.as_bytes().cmp(b.label.as_bytes()));
            s
        };
        match v {
            Value::Struct(s) => Value::Struct(in_order(s)),
            Value::List(items) => Value::List(items.iter().map(in_order).collect()),
            v => v.clone(),
        }
    }
    let transforms = |g: &Gff| -> Vec<(Option<Value>, Option<Value>)> {
        let field = |p: &Struct, label: &str| p.get(label).map(sorted);
        g.root
            .list("Placeable List")
            .unwrap()
            .iter()
            .map(|p| (field(p, "VisTransformList"), field(p, "VisualTransform")))
            .collect()
    };
    assert_eq!(transforms(&back), transforms(&git));
    // (Moonglow reads its own JSON back the same, too.)
    let ours = conv.from_source(&format!("{}.git.json", key.resref), json.as_bytes()).unwrap();
    assert_eq!(transforms(&ours), transforms(&git));
}

#[test]
fn the_engine_reads_visual_transforms_as_adjust_location_writes_them() {
    let root = corpus!();
    if server_binary(&root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return;
    }
    let _ = oracle_tool!("nwn_script_comp");
    let dir = scratch_dir("engine_visual_transforms");
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let user = module(&game, &dir);
    let _ = oracle_tool!("nwn_gff");
    through_nasher(&dir, &user);
    let run = run_server(&root, &user, "mg_vt", "MG_DONE", Duration::from_secs(120)).unwrap();
    assert!(run.finished, "the server did not finish:\n{}", run.log);
    // tag | found | scale | rotate X, Y, Z | translate Z
    let seen = run.values("MG_VT");
    let mirror = |tag: &str| format!("{tag}|1|0.46|-50.80|0.00|0.00|0.00");
    let plain = |tag: &str| format!("{tag}|1|1.00|0.00|0.00|0.00|0.00");
    assert_eq!(
        seen,
        [
            mirror("MG_DYNAMIC"),
            mirror("MG_USEABLE"),
            mirror("MG_STATIC"),
            mirror("MG_LEGACY"),
            plain("MG_PLAIN"),
            mirror("MG_CREATURE"),
            mirror("MG_DOOR"),
            mirror("MG_ITEM"),
        ],
        "{}",
        run.log
    );

    // The engine's own save of one a script set: the fields Moonglow
    // writes (scope 0 and each axis's `ValueTo`), read back the same.
    let sav = save_game(&root, &user, "mg_vt", "MG_READY", Duration::from_secs(120))
        .unwrap_or_else(|e| panic!("the server did not save the game: {e}"));
    let data = std::fs::read(&sav).unwrap();
    let erf = mg_erf::Erf::read(&data).unwrap();
    let area = erf
        .entries
        .iter()
        .find(|e| e.restype == ResType::GIT)
        .map(|e| e.resref)
        .expect("the save has the area's GIT");
    let entry = erf.find(&area, ResType::GIT).unwrap();
    let saved = Gff::read(&erf.data(entry).unwrap()).unwrap().root;
    let placeables = saved.list("Placeable List").unwrap();
    let tagged = |tag: &[u8]| placeables.iter().find(|p| p.string("Tag") == Some(tag));
    let scripted = tagged(b"MG_SCRIPTED").expect("the scripted placeable is saved");
    let list = scripted.list("VisTransformList").expect("saved as a VisTransformList");
    // The script's one scale is `ScaleX`: the engine writes Y and Z as 1
    // (and the client scales by X alone: `VisualTransform::matrix`).
    let read = VisualTransform::read(scripted).unwrap();
    assert_eq!(read.scale, Vec3::new(0.46, 1.0, 1.0), "{list:#?}");
    assert_eq!(read.rotate, MIRROR.rotate);
    assert_eq!(read.matrix(), MIRROR.matrix());
    let entry = list.iter().find(|e| e.integer("Scope") == Some(0)).expect("scope 0");
    for label in ["ScaleX", "ScaleY", "ScaleZ", "RotateX"] {
        let axis = entry.child(label).unwrap_or_else(|| panic!("{label}"));
        assert!(axis.float("ValueTo").is_some(), "{label}: ValueTo");
    }
    // What Adjust Location gave the dynamic mirror, the engine kept.
    let dynamic = tagged(b"MG_DYNAMIC").unwrap();
    assert_eq!(VisualTransform::read(dynamic), Some(MIRROR));
}

/// Logs, for each tag, the scale of scope 0 (the base) and of a
/// creature's head, tail, wings and cloak (254, 253, 252, 243), the base's
/// animation speed, and the base's scale as its lerp stands now; then
/// starts a lerp by script on `MG_LERPER` and gives `MG_SCRIPTED_HEAD`'s
/// head a scale, for the save to show how the engine writes both.
const SCOPES: &str = r#"
void Log(string s) { WriteTimestampedLogEntry(s); }

string F(float f) { return FloatToString(f, 0, 2); }

string Scale(object o, int nScope)
{
    return F(GetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_SCALE, FALSE, nScope));
}

void Seen(string sTag)
{
    object o = GetObjectByTag(sTag);
    Log("MG_SCOPE " + sTag + "|" + IntToString(GetIsObjectValid(o)) + "|"
        + Scale(o, 0) + "|" + Scale(o, 254) + "|" + Scale(o, 253) + "|" + Scale(o, 252) + "|"
        + Scale(o, 243) + "|"
        + F(GetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_ANIMATION_SPEED)) + "|"
        + F(GetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_SCALE, TRUE)));
}

void main()
{
    Seen("MG_HEAD");
    Seen("MG_SPEED");
    Seen("MG_LERPING");
    object o = GetObjectByTag("MG_LERPER");
    SetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_SCALE, 3.0,
        OBJECT_VISUAL_TRANSFORM_LERP_LINEAR, 600.0);
    object h = GetObjectByTag("MG_SCRIPTED_HEAD");
    SetObjectVisualTransform(h, OBJECT_VISUAL_TRANSFORM_SCALE, 1.5,
        OBJECT_VISUAL_TRANSFORM_LERP_NONE, 0.0, TRUE, OBJECT_VISUAL_TRANSFORM_DATA_SCOPE_CREATURE_HEAD);
    Log("MG_DONE");
    Log("MG_READY");
}
"#;

/// A module of the objects [`SCOPES`] asks about: a badger whose head
/// alone is scaled (no base entry), one whose base plays its animations
/// at 2.5 times the speed, a barrel given `lerping` as its list (none:
/// none), and the two the script changes.
fn scopes_module(
    game: &GameData,
    dir: &std::path::Path,
    lerping: Option<Value>,
) -> std::path::PathBuf {
    let mut rng = fastrand::Rng::with_seed(9);
    let mut m = new_module(game, "Visual Scopes", &mut rng).unwrap();
    let spec = AreaSpec { name: "Scopes".into(), tileset: r("ttr01"), width: 4, height: 4 };
    let area = add_area(&mut m, game, &spec, &mut rng).unwrap();
    let get = |name: &str, t: ResType| -> Struct {
        Gff::read(&game.resman.get(&ResKey::new(r(name), t)).unwrap()).unwrap().root
    };
    let items = |_: ResRef| -> Option<Struct> { None };
    let placing = Placing { game, item: &items };
    let git_key = ResKey::new(area, ResType::GIT);
    let mut git = m.gff(&git_key).unwrap().unwrap();
    let mut add = |t: ResType, s: Struct| {
        let (list, _) = git_list(t).unwrap();
        let mut objects = git.root.list(list).unwrap_or(&[]).to_vec();
        objects.push(s);
        git.root.set(list, Value::List(objects));
    };
    // Adjust Location's entry, of another scope.
    let entry_of = |v: VisualTransform, scope: i32| -> Struct {
        let Value::List(mut list) = mg_area::edit::visual_transform_list(v) else { unreachable!() };
        let mut e = list.remove(0);
        e.set("Scope", Value::Int(scope));
        e
    };
    let twice = VisualTransform { scale: Vec3::splat(2.0), ..Default::default() };
    let mut speed = entry_of(VisualTransform::default(), 0);
    speed.child_mut("AnimationSpeed").unwrap().set("ValueTo", Value::Float(2.5));
    let objects = [
        ("nw_badger", ResType::UTC, "MG_HEAD", Some(vec![entry_of(twice, 254)])),
        ("nw_badger", ResType::UTC, "MG_SPEED", Some(vec![speed])),
        ("nw_badger", ResType::UTC, "MG_SCRIPTED_HEAD", None),
        ("plc_barrel", ResType::UTP, "MG_LERPER", None),
        ("plc_barrel", ResType::UTP, "MG_LERPING", None),
    ];
    for (i, (name, t, tag, list)) in objects.into_iter().enumerate() {
        let mut s = get(name, t);
        s.set("Tag", Value::String(tag.as_bytes().to_vec()));
        let at = Placement { position: [4.0 + 4.0 * i as f32, 20.0, 0.0], rotation: 0.0 };
        let mut placed = instance(&placing, t, &s, at, &[]).unwrap();
        if let Some(list) = list {
            placed.set("VisTransformList", Value::List(list));
        }
        if tag == "MG_LERPING"
            && let Some(list) = &lerping
        {
            placed.set("VisTransformList", list.clone());
        }
        add(t, placed);
    }
    m.set_gff(git_key, &git).unwrap();
    let probe = compile(dir, "mg_scopes", SCOPES);
    let mut info = m.info().unwrap();
    info.root.write(&ifo::MOD_ON_MOD_LOAD, r("mg_scopes"));
    m.set_info(&info).unwrap();
    m.set(ResKey::new(r("mg_scopes"), ResType::NCS), probe);
    let user = dir.join("user");
    m.save_as(&ModuleLocation::Archive(user.join("modules/mg_scopes.mod"))).unwrap();
    user
}

/// The engine keeps what Adjust Location shows but does not draw or set
/// (`mg_module::placement::visual_scopes`): a creature's head scaled
/// alone leaves its base as it is (scope 0 reads 1: an object without a
/// base entry is drawn untransformed), an animation speed is read, and a
/// lerp in progress is saved by the engine with its start, goal,
/// duration and progress (a fraction), and read back from a module as it
/// stood (its goal the scale, the scale now where it was).
#[test]
fn the_engine_keeps_part_scopes_animation_speed_and_lerps() {
    let root = corpus!();
    if server_binary(&root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return;
    }
    let _ = oracle_tool!("nwn_script_comp");
    let dir = scratch_dir("engine_visual_scopes");
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let user = scopes_module(&game, &dir, None);
    let run = run_server(&root, &user, "mg_scopes", "MG_DONE", Duration::from_secs(120)).unwrap();
    assert!(run.finished, "the server did not finish:\n{}", run.log);
    // tag | found | scale of base, head, tail, wings, cloak | speed | now
    let seen = run.values("MG_SCOPE");
    assert_eq!(
        seen[..2],
        [
            "MG_HEAD|1|1.00|2.00|1.00|1.00|1.00|1.00|1.00".to_string(),
            "MG_SPEED|1|1.00|1.00|1.00|1.00|1.00|2.50|1.00".to_string(),
        ],
        "{}",
        run.log
    );

    // The engine's save: the head's scale as an entry of scope 254, and a
    // lerp in progress with what it adds to the axis.
    let sav = save_game(&root, &user, "mg_scopes", "MG_READY", Duration::from_secs(120))
        .unwrap_or_else(|e| panic!("the server did not save the game: {e}"));
    let data = std::fs::read(&sav).unwrap();
    let erf = mg_erf::Erf::read(&data).unwrap();
    let area = erf.entries.iter().find(|e| e.restype == ResType::GIT).map(|e| e.resref).unwrap();
    let saved = Gff::read(&erf.data(erf.find(&area, ResType::GIT).unwrap()).unwrap()).unwrap().root;
    let tagged = |list: &str, tag: &[u8]| -> Struct {
        let objects = saved.list(list).unwrap();
        objects.iter().find(|p| p.string("Tag") == Some(tag)).unwrap().clone()
    };
    let head = tagged("Creature List", b"MG_SCRIPTED_HEAD");
    let scopes = mg_module::placement::visual_scopes(&head);
    let of_head = scopes.iter().find(|s| s.scope == 254).expect("a head's entry");
    assert_eq!(of_head.transform.scale[0], 1.5, "{scopes:#?}");
    assert!(scopes.iter().all(|s| s.scope != 0 || s.transform.is_identity()), "{scopes:#?}");
    let lerper = tagged("Placeable List", b"MG_LERPER");
    let list = lerper.list("VisTransformList").expect("a list");
    let base = list.iter().find(|e| e.integer("Scope") == Some(0)).expect("scope 0");
    let scale = base.child("ScaleX").expect("ScaleX");
    eprintln!("a lerp in progress, as the engine saves it: {scale:#?}");
    let lerp = mg_module::placement::visual_scopes(&lerper)[0].lerps.clone();
    let x = lerp.iter().find(|l| l.axis == "ScaleX").expect("ScaleX's lerp");
    assert_eq!((x.from, x.to, x.duration), (1.0, 3.0, 600.0), "{scale:#?}");
    assert!((0.0..0.01).contains(&x.progress), "a fraction, barely begun: {scale:#?}");

    // That list in a module: read as the lerp stood.
    let dir = scratch_dir("engine_visual_scopes_lerping");
    let user = scopes_module(&game, &dir, lerper.get("VisTransformList").cloned());
    let run = run_server(&root, &user, "mg_scopes", "MG_DONE", Duration::from_secs(120)).unwrap();
    assert!(run.finished, "the server did not finish:\n{}", run.log);
    let seen = run.values("MG_SCOPE");
    let lerping = seen.iter().find(|l| l.starts_with("MG_LERPING")).unwrap();
    eprintln!("a lerp read from a module: {lerping}");
    let parts: Vec<&str> = lerping.split('|').collect();
    assert_eq!(parts[2], "3.00", "its goal: {lerping}");
    assert_eq!(parts[8], "1.00", "and now where it stood, about to go on: {lerping}");
}

/// Logs the scale (and the Z rotation, a control) of the badgers: those
/// placed, those it creates from each blueprint, and each the first of its
/// encounter's that a walker sent through it brings (within 30 s).
const BLUEPRINTS: &str = r#"
void Log(string s) { WriteTimestampedLogEntry(s); }

string F(float f) { return FloatToString(f, 0, 2); }

void Seen(string sWhat, object o)
{
    Log("MG_BP " + sWhat + "|" + IntToString(GetIsObjectValid(o)) + "|"
        + F(GetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_SCALE)) + "|"
        + F(GetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_ROTATE_Z)));
}

void Watch(int n, int nLeft)
{
    string sName = GetLocalString(GetModule(), "name" + IntToString(n));
    int i = 0;
    object o = GetObjectByTag("E_" + sName, i);
    while (GetIsObjectValid(o))
    {
        if (GetIsEncounterCreature(o))
        {
            Seen("E_" + sName, o);
            SetLocalInt(GetModule(), "done", GetLocalInt(GetModule(), "done") + 1);
            return;
        }
        o = GetObjectByTag("E_" + sName, ++i);
    }
    if (nLeft > 0) { DelayCommand(0.5, Watch(n, nLeft - 1)); return; }
    Log("MG_BP E_" + sName + "|no spawn");
    SetLocalInt(GetModule(), "done", GetLocalInt(GetModule(), "done") + 1);
}

void Finish(int nCount)
{
    if (GetLocalInt(GetModule(), "done") < nCount) { DelayCommand(0.5, Finish(nCount)); return; }
    Log("MG_DONE");
}

void Blueprint(int n, string sName)
{
    object oArea = GetArea(GetObjectByTag("P_git"));
    SetLocalString(GetModule(), "name" + IntToString(n), sName);
    float x = 6.0 + 9.0 * IntToFloat(n);
    Seen("P_" + sName, GetObjectByTag("P_" + sName));
    location l = Location(oArea, Vector(x, 36.0, 0.0), 0.0);
    object o = CreateObject(OBJECT_TYPE_CREATURE, "mgs_" + sName, l, FALSE, "C_" + sName);
    Seen("C_" + sName, o);
    location lFrom = Location(oArea, Vector(x, 6.0, 0.0), 90.0);
    object w = CreateObject(OBJECT_TYPE_CREATURE, "mgs_walker", lFrom);
    Log("MG_WALKER " + IntToString(GetIsObjectValid(w)));
    SetPlotFlag(w, TRUE);
    SetAILevel(w, AI_LEVEL_HIGH);
    AssignCommand(w, ActionMoveToLocation(Location(oArea, Vector(x, 22.0, 0.0), 90.0)));
    DelayCommand(0.5, Watch(n, 60));
}

void main()
{
    Seen("P_git", GetObjectByTag("P_git"));
    BLUEPRINT_CALLS
}
"#;

/// A module of badger blueprints, `made` each (a name and its fields), one
/// of each placed and in an encounter of its own, and a placed badger of
/// none of them whose GIT entry has `git_list`.
fn blueprints_module(
    game: &GameData,
    dir: &std::path::Path,
    made: &[(&str, Vec<(&str, Value)>)],
    git_list: Option<Value>,
) -> std::path::PathBuf {
    let mut rng = fastrand::Rng::with_seed(9);
    let mut m = new_module(game, "Visual Blueprints", &mut rng).unwrap();
    let spec = AreaSpec { name: "Blueprints".into(), tileset: r("ttr01"), width: 4, height: 4 };
    let area = add_area(&mut m, game, &spec, &mut rng).unwrap();
    let get = |name: &str, t: ResType| {
        Gff::read(&game.resman.get(&ResKey::new(r(name), t)).unwrap()).unwrap()
    };
    let items = |_: ResRef| -> Option<Struct> { None };
    let placing = Placing { game, item: &items };
    let git_key = ResKey::new(area, ResType::GIT);
    let mut git = m.gff(&git_key).unwrap().unwrap();
    let mut add = |t: ResType, s: Struct| {
        let (list, _) = mg_module::instances::git_list(t).unwrap();
        let mut objects = git.root.list(list).unwrap_or(&[]).to_vec();
        objects.push(s);
        git.root.set(list, Value::List(objects));
    };
    let text = |s: String| Value::String(s.into_bytes());
    let mut calls = String::new();
    let mut walker = get("nw_commale", ResType::UTC);
    walker.root.set("TemplateResRef", Value::resref(r("mgs_walker")));
    // (The standard factions: Commoner, whose enemy Hostile is.)
    walker.root.set("FactionID", Value::Word(2));
    m.set_gff(ResKey::new(r("mgs_walker"), ResType::UTC), &walker).unwrap();
    for (n, (name, fields)) in made.iter().enumerate() {
        let resref = r(&format!("mgs_{name}"));
        let mut utc = get("nw_badger", ResType::UTC);
        utc.root.set("TemplateResRef", Value::resref(resref));
        utc.root.set("Tag", text(format!("E_{name}")));
        for (label, v) in fields {
            utc.root.set(label, v.clone());
        }
        let x = 6.0 + 9.0 * n as f32;
        let at = Placement { position: [x, 32.0, 0.0], rotation: 0.0 };
        let mut placed = instance(&placing, ResType::UTC, &utc.root, at, &[]).unwrap();
        placed.set("Tag", text(format!("P_{name}")));
        add(ResType::UTC, placed);
        let mut ute = get("nw_verminbeet", ResType::UTE).root;
        let mut creature = Struct::new(0);
        creature.set("Appearance", Value::Int(8));
        creature.set("CR", Value::Float(0.25));
        creature.set("ResRef", Value::resref(resref));
        creature.set("SingleSpawn", Value::Byte(0));
        for (label, v) in [
            ("Active", Value::Byte(1)),
            ("PlayerOnly", Value::Byte(0)),
            ("MaxCreatures", Value::Int(1)),
            ("RecCreatures", Value::Int(1)),
            ("SpawnOption", Value::Int(1)),
            ("Faction", Value::Dword(1)),
            ("CreatureList", Value::List(vec![creature])),
        ] {
            ute.set(label, v);
        }
        let at = Placement { position: [x, 18.0, 0.0], rotation: 0.0 };
        let square = [[-3.0, -3.0, 0.0], [3.0, -3.0, 0.0], [3.0, 3.0, 0.0], [-3.0, 3.0, 0.0]];
        add(ResType::UTE, instance(&placing, ResType::UTE, &ute, at, &square).unwrap());
        m.set_gff(ResKey::new(resref, ResType::UTC), &utc).unwrap();
        calls += &format!("Blueprint({n}, \"{name}\");\n    ");
    }
    calls += &format!("Finish({});", made.len());
    let mut control = get("nw_badger", ResType::UTC).root;
    control.set("Tag", text("P_git".into()));
    let at = Placement { position: [36.0, 38.0, 0.0], rotation: 0.0 };
    let mut placed = instance(&placing, ResType::UTC, &control, at, &[]).unwrap();
    if let Some(list) = git_list {
        placed.set("VisTransformList", list);
    }
    add(ResType::UTC, placed);
    m.set_gff(git_key, &git).unwrap();
    let probe = compile(dir, "mg_bps", &BLUEPRINTS.replace("BLUEPRINT_CALLS", &calls));
    let mut info = m.info().unwrap();
    info.root.write(&ifo::MOD_ON_MOD_LOAD, r("mg_bps"));
    m.set_info(&info).unwrap();
    m.set(ResKey::new(r("mg_bps"), ResType::NCS), probe);
    let user = dir.join("user");
    m.save_as(&ModuleLocation::Archive(user.join("modules/mg_bps.mod"))).unwrap();
    user
}

/// A visual transform in a creature's blueprint (a UTC), which the
/// engine's readers of placed objects say nothing of: on a creature a
/// script creates, one an encounter brings and one placed as Moonglow
/// places it (the blueprint's fields copied), with EE's list and with the
/// older struct; and what a save has of it. (The encounters brought
/// nothing: what they do with it isn't settled.)
#[test]
fn the_engine_and_a_blueprint_s_visual_transform() {
    let root = corpus!();
    if server_binary(&root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return;
    }
    let _ = oracle_tool!("nwn_script_comp");
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let scaled = |by: f32| {
        let v = VisualTransform { scale: Vec3::splat(by), ..Default::default() };
        ("VisTransformList", mg_area::edit::visual_transform_list(v))
    };
    let older = |by: f32| {
        let mut v = Struct::new(6);
        for a in ["X", "Y", "Z"] {
            v.set(&format!("Scale{a}"), Value::Float(by));
        }
        ("VisualTransform", Value::Struct(v))
    };
    let run = |name: &str, made: &[(&str, Vec<(&str, Value)>)], list: Option<Value>| {
        let dir = scratch_dir(name);
        let user = blueprints_module(&game, &dir, made, list);
        let run = run_server(&root, &user, "mg_bps", "MG_DONE", Duration::from_secs(180)).unwrap();
        assert!(run.finished, "the server did not finish:\n{}", run.log);
        let seen = run.values("MG_BP");
        eprintln!("{name}: {seen:#?} walkers {:?}", run.values("MG_WALKER"));
        (user, seen)
    };
    let made = [("none", vec![]), ("new", vec![scaled(2.0)]), ("old", vec![older(2.0)])];
    let (user, seen) = run("engine_visual_blueprints", &made, Some(scaled(2.0).1));
    let at = |seen: &[String], what: &str| -> String {
        let line = seen.iter().find(|l| l.starts_with(&format!("{what}|")));
        line.unwrap_or_else(|| panic!("no {what}: {seen:#?}")).clone()
    };
    // The controls: without them nothing is concluded.
    assert_eq!(at(&seen, "P_git"), "P_git|1|2.00|0.00");
    for what in ["P_none", "C_none"] {
        assert_eq!(at(&seen, what), format!("{what}|1|1.00|0.00"));
    }
    // Placed, the fields copied are read, the older struct too; created from
    // the blueprint, neither is.
    for what in ["P_new", "P_old"] {
        assert_eq!(at(&seen, what), format!("{what}|1|2.00|0.00"));
    }
    for what in ["C_new", "C_old"] {
        assert_eq!(at(&seen, what), format!("{what}|1|1.00|0.00"));
    }

    // What a save has of it, and what is read of that again.
    let sav = save_game(&root, &user, "mg_bps", "MG_DONE", Duration::from_secs(180))
        .unwrap_or_else(|e| panic!("the server did not save the game: {e}"));
    let data = std::fs::read(&sav).unwrap();
    let erf = mg_erf::Erf::read(&data).unwrap();
    let area = erf.entries.iter().find(|e| e.restype == ResType::GIT).map(|e| e.resref).unwrap();
    let saved = Gff::read(&erf.data(erf.find(&area, ResType::GIT).unwrap()).unwrap()).unwrap().root;
    let creatures = saved.list("Creature List").unwrap();
    let scale = |tag: &str| {
        let c = creatures.iter().find(|c| c.string("Tag") == Some(tag.as_bytes()));
        VisualTransform::read(c.unwrap_or_else(|| panic!("{tag} isn't saved"))).map(|v| v.scale)
    };
    for (tag, saved) in [("P_git", true), ("P_new", true), ("P_old", true), ("C_new", false)] {
        assert_eq!(scale(tag), saved.then_some(Vec3::splat(2.0)), "{tag} as saved");
    }
}
