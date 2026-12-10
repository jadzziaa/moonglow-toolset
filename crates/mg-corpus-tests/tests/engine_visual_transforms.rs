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
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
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
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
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
/// placed and those it creates from each blueprint.
const BLUEPRINTS: &str = r#"
void Log(string s) { WriteTimestampedLogEntry(s); }

string F(float f) { return FloatToString(f, 0, 2); }

void Seen(string sWhat, object o)
{
    Log("MG_BP " + sWhat + "|" + IntToString(GetIsObjectValid(o)) + "|"
        + F(GetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_SCALE)) + "|"
        + F(GetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_ROTATE_Z)));
}

void Blueprint(int n, string sName)
{
    object oArea = GetArea(GetObjectByTag("P_git"));
    float x = 6.0 + 9.0 * IntToFloat(n);
    Seen("P_" + sName, GetObjectByTag("P_" + sName));
    location l = Location(oArea, Vector(x, 36.0, 0.0), 0.0);
    object o = CreateObject(OBJECT_TYPE_CREATURE, "mgs_" + sName, l, FALSE, "C_" + sName);
    Seen("C_" + sName, o);
}

void main()
{
    Seen("P_git", GetObjectByTag("P_git"));
    BLUEPRINT_CALLS
}
"#;

/// A module of badger blueprints, `made` each (a name and its fields), one
/// of each placed, and a placed badger of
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
        m.set_gff(ResKey::new(resref, ResType::UTC), &utc).unwrap();
        calls += &format!("Blueprint({n}, \"{name}\");\n    ");
    }
    calls += "Log(\"MG_DONE\");";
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
/// script creates and one placed as Moonglow
/// places it (the blueprint's fields copied), with EE's list and with the
/// older struct; and what a save has of it.
#[test]
fn the_engine_and_a_blueprint_s_visual_transform() {
    let root = corpus!();
    if server_binary(&root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return;
    }
    let _ = oracle_tool!("nwn_script_comp");
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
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
        eprintln!("{name}: {seen:#?}");
        (user, seen)
    };
    let made = [("none", vec![]), ("new", vec![scaled(2.0)]), ("old", vec![older(2.0)])];
    // (The placed one's as a creature's Properties write it.)
    let set = mg_area::edit::scale_fields(&Struct::new(4), 2.0).remove(0).1;
    let (user, seen) = run("engine_visual_blueprints", &made, set);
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

/// The kinds a visual transform is for: a letter, the script's object type
/// and resource type, the blueprint's type and the blueprint made from.
const KINDS: [(&str, &str, &str, ResType, &str); 4] = [
    ("c", "OBJECT_TYPE_CREATURE", "RESTYPE_UTC", ResType::UTC, "nw_badger"),
    ("p", "OBJECT_TYPE_PLACEABLE", "RESTYPE_UTP", ResType::UTP, "plc_barrel"),
    ("d", "OBJECT_TYPE_DOOR", "RESTYPE_UTD", ResType::UTD, "nw_door_ttr_01"),
    ("i", "OBJECT_TYPE_ITEM", "RESTYPE_UTI", ResType::UTI, "nw_wswss001"),
];

/// What both probes below log with: an object's scale with its Z rotation and lift,
/// and a text in pieces (the log's lines are short).
const CARRY_LOG: &str = r#"
void Log(string s) { WriteTimestampedLogEntry(s); }

string F(float f) { return FloatToString(f, 0, 2); }

void Seen(string sWhat, object o)
{
    Log("MG_BP " + sWhat + "|" + IntToString(GetIsObjectValid(o)) + "|"
        + F(GetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_SCALE)) + "|"
        + F(GetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_ROTATE_Z)) + "|"
        + F(GetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_TRANSLATE_Z)));
}

// Read at once, and again a while after.
void SeenTwice(string sWhat, object o)
{
    Seen(sWhat, o);
    DelayCommand(2.0, Seen(sWhat + "_later", o));
}

void Text(string sWhat, string s)
{
    int n;
    for (n = 0; n * 200 < GetStringLength(s); n++)
        Log("MG_JS " + sWhat + "|" + IntToString(n) + "|[" + GetSubString(s, n * 200, 200) + "]");
}
"#;

/// Gives one of two objects alike (A_, the other B_) a scale of 2 and a
/// turn of 30 degrees and a lift of 0.5 m, and logs it as JSON before and after, with its state and without.
const CARRY_WRITE: &str = r#"
void Kind(string k)
{
    object o = GetObjectByTag("A_" + k);
    Seen("A_" + k + "_before", o);
    Text(k + "_before", JsonDump(ObjectToJson(o, TRUE)));
    Text(k + "_before_stateless", JsonDump(ObjectToJson(o, FALSE)));
    SetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_SCALE, 2.0);
    SetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_ROTATE_Z, 30.0);
    SetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_TRANSLATE_Z, 0.5);
    Text(k + "_after", JsonDump(ObjectToJson(o, TRUE)));
    Text(k + "_after_stateless", JsonDump(ObjectToJson(o, FALSE)));
    SeenTwice("A_" + k, o);
    SeenTwice("B_" + k, GetObjectByTag("B_" + k));
}

void main()
{
    DelayCommand(0.5, Kind("c"));
    DelayCommand(1.0, Kind("p"));
    DelayCommand(1.5, Kind("d"));
    DelayCommand(2.0, Kind("i"));
    DelayCommand(6.0, Log("MG_DONE"));
}
"#;

/// What carries it: the blueprints made (`CreateObject`, and their JSON
/// made objects of), and for a placed object that has it and for one a
/// script scaled (and for one with none) its JSON, a campaign's database
/// and `CopyObject`.
const CARRY_READ: &str = r#"
location At(int n)
{
    object oArea = GetArea(GetObjectByTag("P_c_none"));
    return Location(oArea, Vector(4.0 + IntToFloat(n % 8) * 4.0, 30.0, 0.0), 0.0);
}

string TF(int b) { return b ? "T" : "F"; }

void Blueprint(string k, int nType, int nRes, string sName)
{
    string s = k + "_" + sName;
    SeenTwice("P_" + s, GetObjectByTag("P_" + s));
    SeenTwice("C_" + s, CreateObject(nType, "mgs_" + s, At(0)));
    json j = TemplateToJson("mgs_" + s, nRes);
    Log("MG_HAS T_" + s + "|" + IntToString(JsonGetType(j)) + "|"
        + IntToString(JsonGetType(JsonObjectGet(j, "VisTransformList"))));
    SeenTwice("TF_" + s, JsonToObject(j, At(1), OBJECT_INVALID, FALSE));
    SeenTwice("TT_" + s, JsonToObject(j, At(2), OBJECT_INVALID, TRUE));
}

void Carry(string k, string sName, object o)
{
    string s = k + "_" + sName;
    SeenTwice("O_" + s, o);
    int bSave;
    int bLoad;
    for (bSave = 0; bSave < 2; bSave++)
    {
        SeenTwice("Y" + TF(bSave) + "_" + s,
            CopyObject(o, At(3), OBJECT_INVALID, "Y" + TF(bSave) + "_" + s, bSave));
        json j = ObjectToJson(o, bSave);
        string sDb = "V" + TF(bSave) + "_" + s;
        int bStored = StoreCampaignObject("mgvt", sDb, o, OBJECT_INVALID, bSave);
        Log("MG_HAS " + sDb + "|" + IntToString(JsonGetType(j)) + "|"
            + IntToString(JsonGetType(JsonObjectGet(j, "VisTransformList"))) + "|stored "
            + IntToString(bStored));
        for (bLoad = 0; bLoad < 2; bLoad++)
        {
            string sBoth = TF(bSave) + TF(bLoad) + "_" + s;
            SeenTwice("J" + sBoth, JsonToObject(j, At(4), OBJECT_INVALID, bLoad));
            SeenTwice("D" + sBoth,
                RetrieveCampaignObject("mgvt", sDb, At(5), OBJECT_INVALID, OBJECT_INVALID, bLoad));
        }
    }
}

void Scaled(string k)
{
    object o = GetObjectByTag("S_" + k);
    SetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_SCALE, 2.0);
    SetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_ROTATE_Z, 30.0);
    SetObjectVisualTransform(o, OBJECT_VISUAL_TRANSFORM_TRANSLATE_Z, 0.5);
    Carry(k, "script", o);
}

void main()
{
    CARRY_CALLS
}
"#;

/// A module `name` of one area, with `placed` objects (a tag, its type and
/// its struct) and `made` blueprints, whose load runs `script`.
fn carry_module(
    game: &GameData,
    dir: &std::path::Path,
    name: &str,
    placed: &[(String, ResType, Struct)],
    made: &[(String, ResType, Struct)],
    script: &str,
) -> std::path::PathBuf {
    let mut rng = fastrand::Rng::with_seed(9);
    let mut m = new_module(game, "Visual Carry", &mut rng).unwrap();
    let spec = AreaSpec { name: "Carry".into(), tileset: r("ttr01"), width: 4, height: 4 };
    let area = add_area(&mut m, game, &spec, &mut rng).unwrap();
    let items = |_: ResRef| -> Option<Struct> { None };
    let placing = Placing { game, item: &items };
    let git_key = ResKey::new(area, ResType::GIT);
    let mut git = m.gff(&git_key).unwrap().unwrap();
    for (n, (tag, t, s)) in placed.iter().enumerate() {
        let x = 3.0 + (n % 12) as f32 * 3.0;
        let at = Placement { position: [x, 8.0 + (n / 12) as f32 * 4.0, 0.0], rotation: 0.0 };
        let mut s = instance(&placing, *t, s, at, &[]).unwrap();
        s.set("Tag", Value::String(tag.clone().into_bytes()));
        let (list, _) = git_list(*t).unwrap();
        let mut objects = git.root.list(list).unwrap_or(&[]).to_vec();
        objects.push(s);
        git.root.set(list, Value::List(objects));
    }
    m.set_gff(git_key, &git).unwrap();
    for (resref, t, s) in made {
        let kind = t.extension().unwrap().to_ascii_uppercase();
        let mut gff = Gff::new(format!("{kind} ").as_bytes().try_into().unwrap());
        gff.root.fields = s.fields.clone();
        gff.root.set("TemplateResRef", Value::resref(r(resref)));
        m.set_gff(ResKey::new(r(resref), *t), &gff).unwrap();
    }
    let probe = compile(dir, name, script);
    let mut info = m.info().unwrap();
    info.root.write(&ifo::MOD_ON_MOD_LOAD, r(name));
    m.set_info(&info).unwrap();
    m.set(ResKey::new(r(name), ResType::NCS), probe);
    let user = dir.join("user");
    m.save_as(&ModuleLocation::Archive(user.join(format!("modules/{name}.mod")))).unwrap();
    user
}

/// The JSON object a run logged in pieces as `what`, as a struct.
fn logged_struct(run: &mg_testkit::engine::ServerRun, what: &str) -> Struct {
    let start = format!("{what}|");
    let mut pieces: Vec<(usize, String)> = run
        .values("MG_JS ")
        .into_iter()
        .filter_map(|l| {
            let (n, piece) = l.strip_prefix(&start)?.split_once('|')?;
            let piece = piece.strip_prefix('[')?.strip_suffix(']')?;
            Some((n.parse().ok()?, piece.to_string()))
        })
        .collect();
    pieces.sort();
    assert!(pieces.iter().enumerate().all(|(i, (n, _))| i == *n), "{what}: pieces missing");
    let text: String = pieces.into_iter().map(|(_, p)| p).collect();
    let json: serde_json::Value =
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{what}: {e}\n{text}"));
    mg_gff::struct_from_json(&json, mg_core::Codepage::WINDOWS_1252)
        .unwrap_or_else(|e| panic!("{what}: {e:?}"))
}

/// Every field that is in one of two structs or differs between them: its
/// label, and its values.
fn differing<'a>(
    a: &'a Struct,
    b: &'a Struct,
) -> Vec<(String, Option<&'a Value>, Option<&'a Value>)> {
    let mut labels: Vec<String> =
        a.fields.iter().chain(&b.fields).map(|f| f.label.to_string_lossy()).collect();
    labels.sort();
    labels.dedup();
    let pairs = labels.into_iter().map(|l| {
        let (x, y) = (a.get(&l), b.get(&l));
        (l, x, y)
    });
    pairs.filter(|(_, x, y)| x != y).collect()
}

/// What a script's scale is written as by the engine itself (in a saved
/// game and in `ObjectToJson`), and what reads it: a blueprint with that
/// field (and with ours, the older struct, and the whole of the object's
/// JSON as its blueprint), its JSON made an object of, the object's own
/// JSON, a campaign's database and a copy.
#[test]
fn the_engine_s_own_visual_transform_and_what_carries_it() {
    let root = corpus!();
    if server_binary(&root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return;
    }
    let _ = oracle_tool!("nwn_script_comp");
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let base = |name: &str, t: ResType| -> Struct {
        let mut s = Gff::read(&game.resman.get(&ResKey::new(r(name), t)).unwrap()).unwrap().root;
        if t == ResType::UTP {
            s.set("Static", Value::Byte(0));
        }
        s
    };
    let wait = Duration::from_secs(180);

    // 1. What the engine writes.
    let mut placed = Vec::new();
    for (k, _, _, t, name) in KINDS {
        for which in ["A", "B"] {
            placed.push((format!("{which}_{k}"), t, base(name, t)));
        }
    }
    let dir = scratch_dir("engine_visual_written");
    let script = format!("{CARRY_LOG}{CARRY_WRITE}");
    let user = carry_module(&game, &dir, "mg_vtw", &placed, &[], &script);
    let wrote = run_server(&root, &user, "mg_vtw", "MG_DONE", wait).unwrap();
    assert!(wrote.finished, "the server did not finish:\n{}", wrote.log);
    eprintln!("written: {:#?}", wrote.values("MG_BP"));
    let sav = save_game(&root, &user, "mg_vtw", "MG_DONE", wait)
        .unwrap_or_else(|e| panic!("the server did not save the game: {e}"));
    let data = std::fs::read(&sav).unwrap();
    let erf = mg_erf::Erf::read(&data).unwrap();
    let area = erf.entries.iter().find(|e| e.restype == ResType::GIT).map(|e| e.resref).unwrap();
    let git = Gff::read(&erf.data(erf.find(&area, ResType::GIT).unwrap()).unwrap()).unwrap().root;
    let saved = |tag: &str, t: ResType| -> Struct {
        let objects = git.list(git_list(t).unwrap().0).unwrap_or(&[]);
        let found = objects.iter().find(|o| o.string("Tag") == Some(tag.as_bytes()));
        found.unwrap_or_else(|| panic!("{tag} isn't saved")).clone()
    };
    // By kind: the field as the save has it, and the object's whole JSON.
    let mut engine = Vec::new();
    for (k, _, _, t, _) in KINDS {
        let (a, b) = (saved(&format!("A_{k}"), t), saved(&format!("B_{k}"), t));
        eprintln!("{k}: the save, scaled against not: {:#?}", differing(&a, &b));
        for state in ["", "_stateless"] {
            let before = logged_struct(&wrote, &format!("{k}_before{state}"));
            let after = logged_struct(&wrote, &format!("{k}_after{state}"));
            let differ: Vec<String> =
                differing(&after, &before).iter().map(|d| d.0.to_string()).collect();
            assert_eq!(differ, ["VisTransformList"], "{k}{state}");
        }
        let place = a.fields.iter().position(|f| f.label.as_bytes() == b"VisTransformList");
        eprintln!("{k}: its place among {} fields of the save: {place:?}", a.fields.len());
        let whole = logged_struct(&wrote, &format!("{k}_after"));
        engine.push((a.get("VisTransformList").cloned(), whole));
    }

    // 2 to 5. What reads it.
    let turned =
        VisualTransform { rotate: Vec3::Z * 30.0, translate: Vec3::Z * 0.5, ..Default::default() };
    let mut turned_one = Struct::new(4);
    turned_one.set("VisTransformList", mg_area::edit::visual_transform_list(turned));
    let ours = mg_area::edit::scale_fields(&turned_one, 2.0).remove(0).1.unwrap();
    let mut older = Struct::new(6);
    for a in ["X", "Y", "Z"] {
        older.set(&format!("Scale{a}"), Value::Float(2.0));
    }
    older.set("RotateZ", Value::Float(30.0));
    older.set("TranslateZ", Value::Float(0.5));
    let (mut placed, mut made, mut calls) = (Vec::new(), Vec::new(), String::new());
    let mut at = 0.5;
    for ((k, object, res, t, name), (list, whole)) in KINDS.into_iter().zip(&engine) {
        let mut variants = vec![("none", base(name, t))];
        for (variant, label, value) in [
            ("ours", "VisTransformList", Some(ours.clone())),
            ("old", "VisualTransform", Some(Value::Struct(older.clone()))),
            ("eng", "VisTransformList", list.clone()),
        ] {
            let mut s = base(name, t);
            s.set(label, value.unwrap_or_else(|| panic!("{k}: the engine saved no list")));
            variants.push((variant, s));
        }
        variants.push(("full", whole.clone()));
        for (variant, s) in variants {
            placed.push((format!("P_{k}_{variant}"), t, s.clone()));
            made.push((format!("mgs_{k}_{variant}"), t, s));
            calls += &format!(
                "DelayCommand({at:.2}, Blueprint(\"{k}\", {object}, {res}, \"{variant}\"));\n    "
            );
            at += 0.25;
        }
        placed.push((format!("S_{k}"), t, base(name, t)));
        for variant in ["none", "eng"] {
            let o = format!("GetObjectByTag(\"P_{k}_{variant}\")");
            calls += &format!("DelayCommand({at:.2}, Carry(\"{k}\", \"{variant}\", {o}));\n    ");
            at += 0.25;
        }
        calls += &format!("DelayCommand({at:.2}, Scaled(\"{k}\"));\n    ");
        at += 0.25;
    }
    calls += &format!("DelayCommand({:.1}, Log(\"MG_DONE\"));", at + 4.0);
    let script = format!("{CARRY_LOG}{}", CARRY_READ.replace("CARRY_CALLS", &calls));
    let dir = scratch_dir("engine_visual_carried");
    let user = carry_module(&game, &dir, "mg_vtr", &placed, &made, &script);
    let run = run_server(&root, &user, "mg_vtr", "MG_DONE", wait).unwrap();
    assert!(run.finished, "the server did not finish:\n{}", run.log);
    let seen = run.values("MG_BP");
    eprintln!("read: {seen:#?}\n{:#?}", run.values("MG_HAS"));

    let read = |what: &str| -> String {
        let line = seen.iter().find_map(|l| l.strip_prefix(&format!("{what}|")));
        line.unwrap_or_else(|| panic!("no {what}: {seen:#?}")).to_string()
    };
    let (none, has) = ("1|1.00|0.00|0.00", "1|2.00|30.00|0.50");
    for (k, ..) in KINDS {
        // The controls: without them nothing is concluded.
        for what in ["P", "TF", "TT"] {
            assert_eq!(read(&format!("{what}_{k}_none")), none, "{what} {k}");
        }
        assert_eq!(read(&format!("O_{k}_script")), has, "{k}");
        for variant in ["ours", "old", "eng", "full"] {
            assert_eq!(read(&format!("P_{k}_{variant}")), has, "{k} {variant} placed");
            // JsonToObject reads it of every kind's blueprint. CreateObject
            // does of a placeable's and an item's, not of a creature's, and
            // makes no door at all.
            for what in ["TF", "TT"] {
                assert_eq!(read(&format!("{what}_{k}_{variant}")), has, "{what} {k} {variant}");
            }
            let created = match k {
                "c" => none,
                "d" => "0|0.00|0.00|0.00",
                _ => has,
            };
            assert_eq!(read(&format!("C_{k}_{variant}")), created, "{k} {variant} created");
        }
        assert_eq!(read(&format!("C_{k}_none")), if k == "d" { "0|0.00|0.00|0.00" } else { none });
        // What carries an object's: every way, with its state or without.
        for what in ["YF", "YT", "JFF", "JFT", "JTF", "JTT", "DFF", "DFT", "DTF", "DTT"] {
            for (from, want) in [("none", none), ("eng", has), ("script", has)] {
                assert_eq!(read(&format!("{what}_{k}_{from}")), want, "{what} {k} {from}");
            }
        }
    }
    for line in &seen {
        let (what, value) = line.split_once('|').unwrap();
        if !what.ends_with("_later") {
            assert_eq!(read(&format!("{what}_later")), value, "{what}");
        }
    }
}

/// What the test below logs: each placed object, and its copies.
const REST: &str = r#"
void Object(string k, string sName)
{
    string s = k + "_" + sName;
    object o = GetObjectByTag(s);
    SeenTwice(s, o);
    SeenTwice("Y_" + s, CopyObject(o, GetLocation(o)));
    SeenTwice("J_" + s, JsonToObject(ObjectToJson(o, TRUE), GetLocation(o)));
}

void main()
{
    REST_CALLS
}
"#;

/// An entry at rest (every axis at 1 or 0) on a placed object, as Scale at
/// 1 leaves it where its blueprint has a scale, is read as 1 and carried
/// as 1, and Update Instances keeps it; and which of the list and the older
/// struct is read of an object that has both.
#[test]
fn the_engine_reads_an_entry_at_rest_as_1() {
    let root = corpus!();
    if server_binary(&root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return;
    }
    let _ = oracle_tool!("nwn_script_comp");
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let items = |_: ResRef| -> Option<Struct> { None };
    let placing = Placing { game: &game, item: &items };
    let at = Placement { position: [0.0; 3], rotation: 0.0 };
    let list = |by: f32| {
        let v = VisualTransform { scale: Vec3::splat(by), ..Default::default() };
        mg_area::edit::visual_transform_list(v)
    };
    let older = |by: f32| {
        let mut v = Struct::new(6);
        for a in ["X", "Y", "Z"] {
            v.set(&format!("Scale{a}"), Value::Float(by));
        }
        Value::Struct(v)
    };
    let (mut placed, mut calls, mut at_s) = (Vec::new(), String::new(), 0.5);
    for (k, _, _, t, name) in KINDS {
        let mut base = Gff::read(&game.resman.get(&ResKey::new(r(name), t)).unwrap()).unwrap().root;
        if t == ResType::UTP {
            base.set("Static", Value::Byte(0));
        }
        let mut two = base.clone();
        two.set("VisTransformList", list(2.0));
        let with = |set: &[(&str, Value)]| {
            let mut s = base.clone();
            for (label, v) in set {
                s.set(label, v.clone());
            }
            instance(&placing, t, &s, at, &[]).unwrap()
        };
        let updated =
            |old: &Struct| mg_module::instances::remade(&placing, t, old, &two).expect("remade");
        let rest = with(&[("VisTransformList", list(1.0))]);
        assert!(rest.list("VisTransformList").is_some_and(|l| l.len() == 1), "the entry stays");
        for (what, s) in [
            ("none", with(&[])),
            ("rest", rest.clone()),
            ("uprest", updated(&rest)),
            ("upnone", updated(&with(&[]))),
            ("upthree", updated(&with(&[("VisTransformList", list(3.0))]))),
            ("both", with(&[("VisTransformList", list(2.0)), ("VisualTransform", older(3.0))])),
            ("rboth", with(&[("VisualTransform", older(3.0)), ("VisTransformList", list(2.0))])),
            ("restold", with(&[("VisTransformList", list(1.0)), ("VisualTransform", older(3.0))])),
        ] {
            placed.push((format!("{k}_{what}"), t, s));
            calls += &format!("DelayCommand({at_s:.2}, Object(\"{k}\", \"{what}\"));\n    ");
            at_s += 0.2;
        }
    }
    calls += &format!("DelayCommand({:.1}, Log(\"MG_DONE\"));", at_s + 4.0);
    let script = format!("{CARRY_LOG}{}", REST.replace("REST_CALLS", &calls));
    let dir = scratch_dir("engine_visual_rest");
    let user = carry_module(&game, &dir, "mg_vtn", &placed, &[], &script);
    let run = run_server(&root, &user, "mg_vtn", "MG_DONE", Duration::from_secs(180)).unwrap();
    assert!(run.finished, "the server did not finish:\n{}", run.log);
    let seen = run.values("MG_BP");
    eprintln!("rest: {seen:#?}");
    let read = |what: &str| -> String {
        let line = seen.iter().find_map(|l| l.strip_prefix(&format!("{what}|")));
        line.unwrap_or_else(|| panic!("no {what}: {seen:#?}")).to_string()
    };
    for (k, ..) in KINDS {
        for (what, scale) in [
            ("none", 1),
            ("rest", 1),
            ("uprest", 1),
            ("upnone", 2),
            ("upthree", 3),
            ("both", 2),
            ("rboth", 2),
            ("restold", 1),
        ] {
            for how in ["", "Y_", "J_"] {
                for later in ["", "_later"] {
                    let name = format!("{how}{k}_{what}{later}");
                    assert_eq!(read(&name), format!("1|{scale}.00|0.00|0.00"), "{name}");
                }
            }
        }
    }
}
