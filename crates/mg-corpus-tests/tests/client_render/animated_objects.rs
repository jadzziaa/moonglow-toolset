//! Readings of the game client for the animated objects proposal
//! (`docs/animated-objects-proposal.md`, milestone M0): the door and
//! placeable states with a replaced idle (open question 4) and whether
//! effect models cast the sun's shadows (open question 7). Like
//! `readings.rs`, they check little themselves: the client's pictures and
//! log are looked at, and what was seen is in each test's comment.
//!
//! Needs the game and the off-screen display; run by hand:
//! `DISPLAY=$D cargo test -p mg-corpus-tests --release --test client_render reading_door_states -- --ignored --nocapture`
//! (and `reading_effect_models`).

use super::readings::{INVISIBLE, Reading, pillar, placeables_with, print_log};
use super::*;
use mg_gff::Struct;
use mg_module::instances::{Placement, Placing, instance};

/// An `AnimationReplace` (struct 11) of `pairs` (old, new), as
/// `ReplaceObjectAnimation` keeps it (`docs/research/notes_ee_fields.md`).
fn replaced(pairs: &[(&str, &str)]) -> Value {
    let list = pairs
        .iter()
        .map(|(old, new)| {
            let mut e = Struct::new(0);
            e.set("OldAnimation", Value::resref(ResRef::from_str(old).unwrap()));
            e.set("NewAnimation", Value::resref(ResRef::from_str(new).unwrap()));
            e
        })
        .collect();
    let mut a = Struct::new(11);
    a.set("AnimationReplace", Value::List(list));
    Value::Struct(a)
}

/// An entry script: `helpers` before `main`, `body` run as the player
/// enters (with `pc`, `area` and `p` in scope), the camera held at
/// `(facing, distance, pitch)`, `MG_READY` written four seconds after
/// (as `readings::enter`, with room for functions of its own).
fn entry(helpers: &str, body: &str, (facing, distance, pitch): (f32, f32, f32)) -> String {
    format!(
        r#"
void Log(string s) {{ WriteTimestampedLogEntry(s); }}
{helpers}
void main()
{{
    object pc = GetEnteringObject();
    if (!GetIsPC(pc)) return;
    location start = GetStartingLocation();
    object area = GetAreaFromLocation(start);
    vector p = GetPositionFromLocation(start);
    {body}
    DelayCommand(1.0, AssignCommand(pc, SetCameraFacing({facing:.1}, {distance:.1}, {pitch:.1}, CAMERA_TRANSITION_TYPE_SNAP)));
    LockCameraDirection(pc, TRUE);
    LockCameraPitch(pc, TRUE);
    LockCameraDistance(pc, TRUE);
    DelayCommand(2.0, Log("MG_VERSION " + IntToString(GetPlayerBuildVersionMajor(pc)) + "."
        + IntToString(GetPlayerBuildVersionMinor(pc)) + "-"
        + IntToString(GetPlayerBuildVersionPostfix(pc))));
    DelayCommand(4.0, Log("MG_READY"));
}}
"#
    )
}

/// The doors' and chests' tags, west to east.
const DOORS: [&str; 6] = ["MG_D0", "MG_D1A", "MG_D1B", "MG_D1C", "MG_D2", "MG_D3"];
const CHESTS: [&str; 6] = ["MG_C0", "MG_C1", "MG_C2", "MG_C3", "MG_C4", "MG_C5"];

/// Door states and a replaced idle (open question 4): six stock doors
/// (`nw_door_ttr_01`, generic door 0, `t_door01`: `closed`, `opened1`,
/// `opened2`, `opening1/2`, `closing1/2`) 2.5 m apart in a row 5 m north
/// of the invisible player on a rural field (ttr01), and six stock chests
/// (the armoire's blueprint made appearance 7, `plc_a08`: `default`,
/// `open`, `close`, `close2open`, `open2close`; dynamic, no scripts) in a
/// row in front of them, west to east:
///
/// - D0, closed, never touched; D1A opened by itself
///   (`AssignCommand(d, ActionOpenDoor(d))`); D1B opened by a commoner
///   standing south of it (the player's side), D1C by one north of it
///   (both made cutscene-invisible);
/// - D2, `AnimationReplace` opened1 and opened2 to closed (both, so that the
///   side it opens to does not matter), then opened by itself;
/// - D3, `AnimationReplace` closed to opened1, opened by itself, then
///   closed again by itself;
/// - C0 never touched; C1 opened (`ActionPlayAnimation`
///   `ANIMATION_PLACEABLE_OPEN`); C2, open replaced by close, then opened;
///   C3, close replaced by open, opened then closed
///   (`ANIMATION_PLACEABLE_CLOSE`); C4, default (a chest's idle at
///   state 0) replaced by open, never touched; C5, the GIT's
///   `AnimationState` 1, never touched.
///
/// The replacements are the GIT's field (struct 11), as a builder sets it.
/// The openings are 12 s after entering, the closings 24 s after; each
/// object's state fields as the engine saves them (`ObjectToJson`: every
/// field with "nim" or "State" in its name), `GetIsOpen` and
/// `AnimationReplace` are logged at 1, 16 and 28 s (`MG_STATE`). Fourteen
/// pictures 2 s apart (`client_<i>.png`), the first about 7.5 s after
/// entering, so before the changes, after the openings and after the
/// closings: the client's window on the off-screen display is not drawn
/// anew every frame (a picture can be the one before it again for 12 s
/// and more; the test says which), so each picture is told by its time
/// and the log's.
///
/// Predicted before the run (2026-11-28): "Door states: AnimationState 0
/// closed; opened by an opener on the door's front side 1 (opened1), from
/// its back 2 (opened2); closed again 0; the picture follows the state.
/// The replacement is a name map the engine consults whenever the object
/// plays an animation, so it survives state changes: a door whose opened1
/// is replaced by closed looks shut once it has opened, and a door whose
/// closed is replaced by opened1 looks open again after it is closed;
/// chests alike with open and close."
///
/// Seen (2026-11-28, client version 8193.37-17 as the log's
/// `GetPlayerBuildVersion*` gave it, 89.8193.37 in the other readings;
/// pictures and log):
///
/// - Doors' `AnimationState`: 0 at load and while closed. The commoner
///   south of D1B (the door's −y side at bearing 0, the player's) opened
///   it to 2 (opened2), the panel swung north, away from it; the one north
///   of D1C to 1 (opened1), swung south. A door opened by itself (D1A, D2,
///   D3) went to 2, as from the south. D3 closed again went back to 0.
///   `GetIsOpen` followed (1 open). The picture followed the state for the
///   controls; D0 never changed.
/// - D2 (opened1 and opened2 shown as closed): state 2 and `GetIsOpen` 1
///   once opened, and it looked shut in every picture.
/// - D3 (closed shown as opened1): open (the opened1 pose) at load, at
///   state 0. Once opened it showed opened2 (state 2). Closed again
///   (state 0), it showed the opened1 pose again, as at load.
/// - Chests: `ObjectToJson` has no `AnimationState` for a placeable. It
///   saves `Animation`: 0 at load (the GIT's `AnimationState` 0), 75 once
///   opened, 76 once closed. C5, the GIT's `AnimationState` 1, read
///   `Animation` 75 and `GetIsOpen` 1 at load and looked open.
/// - C1 opened and looked open. C2 (open shown as close) was opened
///   (`Animation` 75, `GetIsOpen` 1) and looked shut throughout. C3 (close
///   shown as open) opened, then was closed (`Animation` 76, `GetIsOpen`
///   0) and looked open after it. C4 (default shown as open) looked open
///   from load and was never touched (`Animation` 0).
/// - The replacement survives every state change, as predicted. (D2
///   opened by itself, so to 2: only its opened2 pair was used.) Which
///   side is a door's "front" was not settled. An opener on the +y side
///   gave 1 and on the −y side gave 2 (`MG_OPENERS`: both commoners
///   stood where they were made), the panel swinging away from the
///   opener. A door opened by itself took 2, which the prediction did
///   not cover.
#[test]
#[ignore]
fn reading_door_states_and_a_replaced_idle() {
    let _ = mg_testkit::oracle_tool!("nwn_script_comp");
    let light = Lighting { ambient: 0x909090, diffuse: 0xC0C0C0, main_light: 0, only_tile: None };
    let mut r = Reading::new("door_states", "ttr01", light, &[]);
    let door =
        Gff::read(&r.game.resman.get_named("nw_door_ttr_01", ResType::UTD).unwrap()).unwrap();
    let none = |_: ResRef| None;
    let placing = Placing { game: &r.game, item: &none };
    let mut doors = Vec::new();
    for (i, tag) in DOORS.iter().enumerate() {
        let at = Placement { position: [13.75 + 2.5 * i as f32, 25.0, 0.0], rotation: 0.0 };
        let mut d = instance(&placing, ResType::UTD, &door.root, at, &[]).unwrap();
        d.set("Tag", Value::String(tag.as_bytes().to_vec()));
        d.set("Plot", Value::Byte(1));
        match *tag {
            "MG_D2" => {
                d.set("AnimationReplace", replaced(&[("opened1", "closed"), ("opened2", "closed")]))
            }
            "MG_D3" => d.set("AnimationReplace", replaced(&[("closed", "opened1")])),
            _ => {}
        }
        doors.push(d);
    }
    r.git.root.set("Door List", Value::List(doors));
    for (i, tag) in CHESTS.iter().enumerate() {
        let mut fields = vec![
            ("Tag", Value::String(tag.as_bytes().to_vec())),
            ("Static", Value::Byte(0)),
            ("Plot", Value::Byte(1)),
            ("OnOpen", Value::resref(ResRef::EMPTY)),
            ("OnClosed", Value::resref(ResRef::EMPTY)),
            ("OnUsed", Value::resref(ResRef::EMPTY)),
            ("OnHeartbeat", Value::resref(ResRef::EMPTY)),
        ];
        match *tag {
            "MG_C2" => fields.push(("AnimationReplace", replaced(&[("open", "close")]))),
            "MG_C3" => fields.push(("AnimationReplace", replaced(&[("close", "open")]))),
            "MG_C4" => fields.push(("AnimationReplace", replaced(&[("default", "open")]))),
            "MG_C5" => fields.push(("AnimationState", Value::Byte(1))),
            _ => {}
        }
        r.place(7, [15.0 + 2.5 * i as f32, 22.0, 0.0], 270.0, &fields);
    }
    let tags: String = DOORS
        .iter()
        .chain(&CHESTS)
        .map(|t| {
            format!("    Log(\"MG_STATE \" + when + \" \" + State(GetObjectByTag(\"{t}\")));\n")
        })
        .collect();
    let helpers = format!(
        r#"
string State(object o)
{{
    json j = ObjectToJson(o);
    // (Every field whose name has "nim" or "State" in it: a door's
    // AnimationState, a placeable's Animation.)
    json keys = JsonObjectKeys(j);
    string fields = "";
    int i;
    for (i = 0; i < JsonGetLength(keys); i++) {{
        string k = JsonGetString(JsonArrayGet(keys, i));
        if ((FindSubString(k, "nim") >= 0 || FindSubString(k, "State") >= 0) && k != "AnimationReplace")
            fields += k + "=" + JsonDump(JsonPointer(j, "/" + k + "/value")) + " ";
    }}
    return GetTag(o) + " " + fields + "open " + IntToString(GetIsOpen(o))
        + " replace " + JsonDump(JsonPointer(j, "/AnimationReplace/value/AnimationReplace/value"));
}}
void LogAll(string when)
{{
{}
}}
void Open(object o)
{{
    if (GetObjectType(o) == OBJECT_TYPE_DOOR) AssignCommand(o, ActionOpenDoor(o));
    else AssignCommand(o, ActionPlayAnimation(ANIMATION_PLACEABLE_OPEN));
}}
void Close(object o)
{{
    if (GetObjectType(o) == OBJECT_TYPE_DOOR) AssignCommand(o, ActionCloseDoor(o));
    else AssignCommand(o, ActionPlayAnimation(ANIMATION_PLACEABLE_CLOSE));
}}
void Changes(string when)
{{
    Log("MG_CHANGE " + when);
    if (when == "open") {{
        Open(GetObjectByTag("MG_D1A"));
        AssignCommand(GetObjectByTag("MG_OPENER_S"), ActionOpenDoor(GetObjectByTag("MG_D1B")));
        AssignCommand(GetObjectByTag("MG_OPENER_N"), ActionOpenDoor(GetObjectByTag("MG_D1C")));
        Open(GetObjectByTag("MG_D2"));
        Open(GetObjectByTag("MG_D3"));
        Open(GetObjectByTag("MG_C1"));
        Open(GetObjectByTag("MG_C2"));
        Open(GetObjectByTag("MG_C3"));
    }} else {{
        Close(GetObjectByTag("MG_D3"));
        Close(GetObjectByTag("MG_C3"));
    }}
}}
"#,
        tags
    );
    let body = format!(
        r#"{INVISIBLE}
    object s = CreateObject(OBJECT_TYPE_CREATURE, "nw_commale", Location(area, Vector(18.75, 23.4, 0.0), 90.0), FALSE, "MG_OPENER_S");
    object n = CreateObject(OBJECT_TYPE_CREATURE, "nw_commale", Location(area, Vector(21.25, 26.6, 0.0), 270.0), FALSE, "MG_OPENER_N");
    ApplyEffectToObject(DURATION_TYPE_PERMANENT, EffectVisualEffect(VFX_DUR_CUTSCENE_INVISIBILITY), s);
    ApplyEffectToObject(DURATION_TYPE_PERMANENT, EffectVisualEffect(VFX_DUR_CUTSCENE_INVISIBILITY), n);
    DelayCommand(1.0, LogAll("load"));
    DelayCommand(12.0, Changes("open"));
    DelayCommand(16.0, LogAll("opened"));
    DelayCommand(16.0, Log("MG_OPENERS S " + FloatToString(GetPosition(s).y, 0, 2) + " N " + FloatToString(GetPosition(n).y, 0, 2)));
    DelayCommand(24.0, Changes("close"));
    DelayCommand(28.0, LogAll("closed"));"#
    );
    r.save(&entry(&helpers, &body, (90.0, 16.0, 45.0)), SETTINGS);
    let shots = common::client_screenshots(&r.dir, "MgScene", 14, Duration::from_secs(2));
    print_log(&r.dir);
    let shots =
        shots.unwrap_or_else(|| panic!("no pictures of the client (see {})", r.dir.display()));
    // (A picture of a window the client had not drawn anew is the one
    // before it again.)
    for (i, (at, img)) in shots.iter().enumerate() {
        let again = i > 0 && shots[i - 1].1.data == img.data;
        let again = if again { " (the one before again: not drawn anew)" } else { "" };
        eprintln!("client_{i}.png at {at:.1} s after the first{again}");
    }
}

/// Do effect models cast the sun's shadows (open question 7)? The low
/// sun's scene (`readings::reading_low_sun_shadow_length`: a rural field,
/// ttr01, Sun Shadows on at Shadow Opacity 100, the GIT's sun from the
/// west at (−1, 0, 0.5), so that a shadow is twice as long as its caster
/// is high and falls east), with white pillars 1 m a side and 2 m high
/// ([`pillar`], `shadow 1`):
///
/// - west column (x = 9), south to north: A, `mg_pillar` on the ground
///   as a dynamic placeable (the control: it casts; with a ground hook,
///   `mg_pillar_ground`), the effect applied to it; B, an invisible
///   placeable (`PLC_U02`, appearance 157, dynamic)
///   with the effect; C, a badger (`nw_badger`, its scripts cleared) with
///   the effect;
/// - east column (x = 19): D, `mg_hipillar` (the pillar raised 2.5 m,
///   classification character) as a dynamic placeable; E, `mg_fxplc`
///   (the same raised pillar, classification effect, a copy of its own so
///   that `mg_fxpillar` is named by the effect alone) as a dynamic
///   placeable; F, the effect applied at a location, permanent; G, the
///   effect at a location, temporary (600 s).
///
/// The effect is a new row of `visualeffects.2da` (written over its last
/// row, 10099, `OS_RESERVED`, in the scratch override): Type D, its
/// `Imp_Root_S/M/L/H_Node` `mg_fxpillar`, which floats from 2.5 to 4.5 m
/// above its hook, so that its shadow on the ground (5 to 9 m east of
/// it) is told apart from its host's (0 to 4 m). The scene is taken twice,
/// with the effect (`client_reading_effect_shadows`) and without it
/// (`client_reading_effect_shadows_none`), from a camera high above the
/// player (`SetCameraFacing(90, 30, 25)`, the limits widened).
///
/// Predicted before the run (2026-11-28): "Effect models do not cast the
/// sun's shadows, even an opaque mesh of shadow 1; the placeable of the
/// same geometry does."
///
/// Seen (2026-11-28, client version 8193.37-17 as the log's
/// `GetPlayerBuildVersion*` gave it; the two pictures):
///
/// - **The prediction was wrong: effect models cast the sun's shadows.**
///   The effect on B (the invisible placeable) and on C (the badger) is
///   drawn as a raised white box above each, and each casts a full dark
///   shadow on the ground 5 to 9 m east of it. The shadow is as dark as
///   the placeables' and lies on its host's row. Without the effect, both
///   boxes and both shadows are gone, and the rest of the picture is
///   unchanged. (Run again with E on a copy of its own, so that the
///   effect's model is loaded as an effect alone: the same.)
/// - D (raised, classification character) and E (raised, classification
///   effect), as placeables, both cast, as A does. The model's
///   classification does not stop a placeable casting.
/// - The effect on A (the pillar placeable, `mg_pillar_ground` hook or not:
///   the first run had none) is not drawn at all, though the log counts
///   one effect on A. So it says nothing of shadows.
/// - The effects at a location (F permanent, G temporary) are not drawn:
///   no box and no shadow at x = 19 north of E.
#[test]
#[ignore]
fn reading_effect_models_and_the_sun_s_shadows() {
    let _ = mg_testkit::oracle_tool!("nwn_script_comp");
    let root = mg_testkit::nwn_root().expect("the game");
    let base = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let (table, first) =
        placeables_with(&base, &[("mg_pillar", 0), ("mg_hipillar", 0), ("mg_fxplc", 0)]);
    let raised = |name: &str, classification: &str| {
        let anims = format!(
            "newanim impact {name}\n  length 0.1\n  transtime 0\n  animroot {name}\n\
             node dummy {name}\n  parent NULL\nendnode\ndoneanim impact {name}\n\
             newanim duration {name}\n  length 1\n  transtime 0\n  animroot {name}\n\
             node dummy {name}\n  parent NULL\nendnode\ndoneanim duration {name}\n"
        );
        let text = pillar(name, 1.0, 2.0)
            .replace("classification character", &format!("classification {classification}"))
            .replace("  position 0 0 0\n", "  position 0 0 2.5\n");
        assert!(text.contains("position 0 0 2.5"));
        text.replace(&format!("donemodel {name}"), &format!("{anims}donemodel {name}"))
    };
    // visualeffects.2da with its last row (an `OS_RESERVED` one) made the
    // raised pillar's duration effect.
    let vfx = base.resman.get_named("visualeffects", ResType::TWODA).unwrap();
    let vfx = String::from_utf8_lossy(&vfx).into_owned();
    let lines: Vec<&str> = vfx.lines().collect();
    let header: Vec<&str> = lines[2].split_whitespace().collect();
    let last = lines.iter().rposition(|l| !l.trim().is_empty()).unwrap();
    let row: u32 = lines[last].split_whitespace().next().unwrap().parse().unwrap();
    let mut cells = vec!["****".to_string(); header.len() + 1];
    cells[0] = row.to_string();
    let set = |cells: &mut Vec<String>, column: &str, v: &str| {
        let at = header.iter().position(|c| *c == column).unwrap() + 1;
        cells[at] = v.to_string();
    };
    set(&mut cells, "Label", "MG_FXPILLAR");
    set(&mut cells, "Type_FD", "D");
    set(&mut cells, "OrientWithGround", "0");
    set(&mut cells, "OrientWithObject", "0");
    for size in ["S", "M", "L", "H"] {
        set(&mut cells, &format!("Imp_Root_{size}_Node"), "mg_fxpillar");
    }
    let mut vfx_table: Vec<String> = lines[..last].iter().map(|l| l.to_string()).collect();
    vfx_table.push(cells.join(" "));
    let vfx_table = vfx_table.join("\n") + "\n";
    // (The ground pillar with a placeable's ground hook, `<model>_ground`
    // as `PLC_U02`'s `U02_ground`, for the effect to hang on.)
    let grounded = pillar("mg_pillar", 1.0, 2.0).replacen(
        "endnode\n",
        "endnode\nnode dummy mg_pillar_ground\n  parent mg_pillar\n  position 0 0 0\nendnode\n",
        1,
    );
    let overrides = [
        ("mg_pillar.mdl", grounded.into_bytes()),
        ("mg_hipillar.mdl", raised("mg_hipillar", "character").into_bytes()),
        ("mg_fxpillar.mdl", raised("mg_fxpillar", "effect").into_bytes()),
        ("mg_fxplc.mdl", raised("mg_fxplc", "effect").into_bytes()),
        ("mgwhite.tga", white_tga()),
        ("placeables.2da", table.into_bytes()),
        ("visualeffects.2da", vfx_table.into_bytes()),
    ];
    for with in [true, false] {
        effect_scene(&overrides, first, row, with);
    }
}

/// [`reading_effect_models_and_the_sun_s_shadows`]'s scene, the effect
/// applied (`client_reading_effect_shadows`) or not (`..._none`, the
/// control: what casts without it), placeables.2da's rows from `first`
/// and the effect's row `row`.
fn effect_scene(overrides: &[(&str, Vec<u8>)], first: u32, row: u32, with: bool) {
    let light = Lighting { ambient: 0x606060, diffuse: 0xC0C0C0, main_light: 0, only_tile: None };
    let name = if with { "effect_shadows" } else { "effect_shadows_none" };
    let mut r = Reading::new(name, "ttr01", light, overrides);
    for (label, v) in [("SunShadows", 1u8), ("MoonShadows", 0), ("ShadowOpacity", 100)] {
        r.are.root.set(label, Value::Byte(v));
    }
    let tag = |t: &str| ("Tag", Value::String(t.as_bytes().to_vec()));
    let dynamic = || ("Static", Value::Byte(0));
    r.place(first, [9.0, 20.0, 0.0], 0.0, &[dynamic(), tag("MG_A")]);
    r.place(157, [9.0, 23.5, 0.0], 0.0, &[dynamic(), tag("MG_B")]);
    r.place(first + 1, [19.0, 20.0, 0.0], 0.0, &[dynamic(), tag("MG_D")]);
    r.place(first + 2, [19.0, 23.5, 0.0], 0.0, &[dynamic(), tag("MG_E")]);
    let bp = Gff::read(&r.game.resman.get_named("nw_badger", ResType::UTC).unwrap()).unwrap();
    let none = |_: ResRef| None;
    let placing = Placing { game: &r.game, item: &none };
    let at = Placement { position: [9.0, 27.0, 0.0], rotation: 0.0 };
    let mut c = instance(&placing, ResType::UTC, &bp.root, at, &[]).unwrap();
    let scripts: Vec<String> = c
        .fields
        .iter()
        .map(|f| f.label.to_string_lossy())
        .filter(|l| l.starts_with("Script"))
        .collect();
    for label in scripts {
        c.set(&label, Value::resref(ResRef::EMPTY));
    }
    c.set("Tag", Value::String(b"MG_C".to_vec()));
    r.git.root.set("Creature List", Value::List(vec![c]));
    let Some(Value::Struct(props)) = r.git.root.get_mut("AreaProperties") else {
        panic!("no AreaProperties")
    };
    for (axis, v) in [("X", -1.0f32), ("Y", 0.0), ("Z", 0.5)] {
        props.set(&format!("SunDirection{axis}"), Value::Float(v));
        props.set(&format!("MoonDirection{axis}"), Value::Float(v));
    }
    let apply = if with { "TRUE" } else { "FALSE" };
    let body = format!(
        r#"{INVISIBLE}
    SetCameraLimits(pc, 1.0, 89.0, 1.0, 200.0);
    if ({apply}) {{
        effect e = EffectVisualEffect({row});
        ApplyEffectToObject(DURATION_TYPE_PERMANENT, e, GetObjectByTag("MG_A"));
        ApplyEffectToObject(DURATION_TYPE_PERMANENT, e, GetObjectByTag("MG_B"));
        ApplyEffectToObject(DURATION_TYPE_PERMANENT, e, GetObjectByTag("MG_C"));
        ApplyEffectAtLocation(DURATION_TYPE_PERMANENT, e, Location(area, Vector(19.0, 27.0, 0.0), 0.0));
        ApplyEffectAtLocation(DURATION_TYPE_TEMPORARY, e, Location(area, Vector(19.0, 30.5, 0.0), 0.0), 600.0);
    }}
    DelayCommand(1.0, Log("MG_EFFECTS row {row}: valid/effects on A " + Effects("MG_A")
        + ", B " + Effects("MG_B") + ", C " + Effects("MG_C")));"#
    );
    let helpers = r#"
string Effects(string tag)
{
    object o = GetObjectByTag(tag);
    int k = 0;
    effect x = GetFirstEffect(o);
    while (GetIsEffectValid(x)) { k++; x = GetNextEffect(o); }
    return IntToString(GetIsObjectValid(o)) + "/" + IntToString(k);
}
"#;
    r.save(&entry(helpers, &body, (90.0, 30.0, 25.0)), &super::shadows::settings());
    let Some(_) = common::client_screenshot(&r.dir, "MgScene") else {
        print_log(&r.dir);
        panic!("the client did not reach the scene (see {})", r.dir.display());
    };
    print_log(&r.dir);
    eprintln!("the client's picture: {}", r.dir.join("client.png").display());
}
