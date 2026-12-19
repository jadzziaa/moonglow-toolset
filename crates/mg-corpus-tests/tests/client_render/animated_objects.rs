//! Readings of the game client for the animated objects proposal
//! (`docs/animated-objects-proposal.md`, milestone M0): the door and
//! placeable states with a replaced idle (open question 4) and whether
//! effect models cast the sun's shadows (open question 7). Like
//! `readings.rs`, they check little themselves: the client's pictures and
//! log are looked at, and what was seen is in each test's comment.
//!
//! Needs the game and the off-screen display; run by hand:
//! `DISPLAY=$D cargo test -p mg-corpus-tests --release --test client_render reading_door_states -- --ignored --nocapture`
//! (and `reading_effect_models`). Milestone M4's client comparison is the
//! six effect readings after them (`reading_visual_effects_on_hooks` to
//! `reading_effects_fired_at_places`).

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
pub(super) fn entry(
    helpers: &str,
    body: &str,
    (facing, distance, pitch): (f32, f32, f32),
) -> String {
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

/// A stock creature blueprint `resref` placed at `at` facing `facing`
/// (degrees), its scripts cleared and tagged `tag`.
pub(super) fn creature_at(
    r: &Reading,
    resref: &str,
    at: [f32; 3],
    facing: f32,
    tag: &str,
) -> Struct {
    let bp = Gff::read(&r.game.resman.get_named(resref, ResType::UTC).unwrap()).unwrap();
    let none = |_: ResRef| None;
    let placing = Placing { game: &r.game, item: &none };
    let at = Placement { position: at, rotation: facing.to_radians() };
    let mut c = instance(&placing, ResType::UTC, &bp.root, at, &[]).unwrap();
    let scripts: Vec<String> = (c.fields.iter().map(|f| f.label.to_string_lossy()))
        .filter(|l| l.starts_with("Script"))
        .collect();
    for label in scripts {
        c.set(&label, Value::resref(ResRef::EMPTY));
    }
    c.set("Tag", Value::String(tag.as_bytes().to_vec()));
    c
}

// Unlike readings::enter, entry always delays the command. That gives
// the effect scenes their 12 m camera even at the usual entry facing.
const EFFECT_VIEW: (f32, f32, f32) =
    (FACING, Camera::GAME_SCRIPTED_12_45.0, Camera::GAME_SCRIPTED_12_45.1);

fn effect_camera(pc: Vec3) -> Camera {
    let (facing, distance, pitch) = EFFECT_VIEW;
    client_view(pc, facing, (distance, pitch))
}

#[test]
fn the_effect_view_takes_the_delayed_command() {
    let command = entry("", "", EFFECT_VIEW);
    assert!(
        command.contains("DelayCommand(1.0, AssignCommand(pc, SetCameraFacing(90.0, 12.0, 45.0,")
    );
    let pc = Vec3::new(20.0, 20.0, 0.0);
    assert_eq!(effect_camera(pc).eye, Camera::game(pc, 90.0, 12.0, 45.0, 1.25, 45.0).eye);
}

/// Moonglow's picture of a reading's scene with the effects the entry
/// script applies applied through `mg_area::Live` (`on`: an object's tag,
/// a row and how long it lasts; `at`: a location and a row), stepped
/// `seconds` in frames of a
/// 30th (its particles too), from the delayed 12 m view
/// (`{name}.png`, `{name}_on.png`).
#[allow(clippy::too_many_arguments)]
fn moonglow_effects(
    dir: &Path,
    are: &Gff,
    git: &Gff,
    client: &Rgba,
    on: &[(&str, u32, mg_area::EffectDuration)],
    at: &[(Vec3, u32)],
    seconds: f32,
    name: &str,
) {
    use mg_area::{AreaScene, EffectKey, Live, ObjectKey, View};
    crate::common::gpu_after_display();
    let Some(gpu) = Gpu::headless() else {
        eprintln!("Moonglow's side skipped: no GPU");
        return;
    };
    let root = mg_testkit::nwn_root().unwrap();
    let game = GameData::open(&GameInstall::new(&root, Some(dir.join("user")), "en")).unwrap();
    let tileset = mg_area::tileset(&game, are.root.resref("Tileset").unwrap()).ok();
    let mut model = mg_area::AreaModel::read(&game, &are.root, &git.root, tileset.as_ref());
    for (i, o) in model.objects.iter_mut().enumerate() {
        o.key = o.tag.starts_with("MG_").then_some(ObjectKey(i as u64));
    }
    let mut scene = AreaScene::new(&gpu, &game, &model);
    let mut live = Live::default();
    for k in model.objects.iter().filter_map(|o| o.key) {
        live.add(k);
    }
    let mut n = 0;
    for (tag, row, duration) in on {
        let o = model.objects.iter().find(|o| o.tag == *tag).unwrap_or_else(|| panic!("no {tag}"));
        n += 1;
        let missing = scene.apply_effect(
            &gpu,
            &game,
            &model,
            &mut live,
            o.key.unwrap(),
            EffectKey(n),
            *row,
            *duration,
        );
        let size = o.preview.as_ref().and_then(|p| p.size);
        let drawn = live.effect_models(o.key, EffectKey(n));
        eprintln!(
            "Moonglow: row {row} on {tag} (size {size:?}): {drawn} models, missing {missing:?}"
        );
    }
    for (p, row) in at {
        n += 1;
        let missing = scene.apply_effect_at(
            &gpu,
            &game,
            &mut live,
            EffectKey(n),
            *row,
            Mat4::from_translation(*p),
        );
        eprintln!("Moonglow: row {row} at {p}: missing {missing:?}");
    }
    let pc = player_stood(dir, &game, &model, glam::Vec2::new(20.0, 20.0));
    let camera = effect_camera(pc);
    let v = View { fog: false, ..View::of(&model) };
    let mut sims = HashMap::new();
    let step = 1.0 / 30.0;
    let mut t = 0.0;
    while t < seconds {
        scene.step(&model, &mut live, step);
        scene.particles_live(&model, &v, &live, &mut sims, step, camera.view());
        t += step;
    }
    let mut frame = scene.scene_live(&model, &v, &live);
    let (particles, chunks) =
        scene.particles_live(&model, &v, &live, &mut sims, 0.0, camera.view());
    frame.particles = particles;
    frame.instances.extend(chunks);
    off_and_on(
        &gpu,
        &game,
        &frame,
        &camera,
        (client.width, client.height),
        Some(client),
        dir,
        name,
    );
}

/// `on` of [`moonglow_effects`], each kept on its object (applied as
/// `DURATION_TYPE_PERMANENT`).
fn kept<'a>(on: &[(&'a str, u32)]) -> Vec<(&'a str, u32, mg_area::EffectDuration)> {
    on.iter().map(|&(t, r)| (t, r, mg_area::EffectDuration::Lasting)).collect()
}

/// The effects of [`reading_visual_effects_on_hooks`]: elemental shield
/// (a ground model for medium, large and huge targets, none for small:
/// `vdr_eleshield`), mind affecting positive (`vdr_mindhelp` on the
/// head), the red flag (`vfx_flagred` on the impact point, turning with
/// it), and a red light of 20 m (progfx.2da 315, type 4).
const SHIELD: u32 = 147;
const MIND: u32 = 8;
const FLAG: u32 = 303;
const RED_LIGHT: u32 = 168;

/// Duration effects on their hooks (milestone M4's client comparison), on
/// a rural field (ttr01) in a dim light, the sun's shadows on, from the
/// 12 m camera (looking north from the invisible player at
/// (20, 20)). The front row (y = 23), west to east: A, a bandit
/// (`nw_bandit001`, medium) with the shield and the mind effect; B, a
/// halfling (`nw_halfling001`, small) with both; C, the invisible
/// placeable (`PLC_U02`, its ground hook `U02_ground`) with the shield;
/// D, E, F, white pillars 1 m a side and 2 m high as placeables, each with
/// the shield: D `mgp_aaa` with a node `aaa_ground` (its name less its
/// first four letters, as `PLC_U02`'s), E `mgp_bbb` with `mgp_bbb_ground`
/// (M0's pillar's naming), F `mgp_ccc` with none. The back row (y = 27):
/// G, a bandit facing east with the red flag; H, the shield at a location
/// (20, 27); I, the invisible placeable with the red light; J, a bandit
/// with the red light.
///
/// Predicted before the run (2026-11-28): "A: the shield's ring at its
/// feet and the mind effect over its head. B: the mind effect only, the
/// shield having no small model. C: the shield at the placeable. D: the
/// shield at the pillar's foot; E and F: none (the engine looks for the
/// placeable's hook by `<name less its first four>_ground` alone, which E
/// and F lack, as M0's pillar lacked it). G: the flag at the bandit's
/// middle, turned east with it. H: the shield at the location. I and J: a
/// red light on the ground about each, J's above its head."
///
/// Seen (2026-11-28, 89.8193.37; `eng-logs` m4/hooks and m4/after): A as
/// predicted. B: the shield's ring at the halfling's feet as well as the
/// mind effect: the small target took the M column (the prediction was
/// wrong; [`reading_effect_sizes`] settled the rule). C and D: the ring
/// at the placeable; E and F: none, as predicted. G as predicted. H: no
/// ring at the location (fired there, it had played and gone before the
/// pictures: [`reading_effects_fired_at_places`]). I and J: red light about
/// each. The ring's fire trails all round the circle in the client;
/// Moonglow had drawn it as two blobs that turned with the ring's dummy,
/// and draws the full ring since `inherit_local` particles stay in the
/// model's space ([`reading_kept_particle_flags`]). Moonglow, before
/// the fixes, had drawn the ring on E and F and none on B; after them its
/// picture holds the client's models.
#[test]
#[ignore]
fn reading_visual_effects_on_hooks() {
    let _ = mg_testkit::oracle_tool!("nwn_script_comp");
    let root = mg_testkit::nwn_root().expect("the game");
    let base = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let (table, first) = placeables_with(&base, &[("mgp_aaa", 0), ("mgp_bbb", 0), ("mgp_ccc", 0)]);
    let hooked = |name: &str, hook: Option<&str>| {
        let text = pillar(name, 1.0, 2.0);
        match hook {
            Some(h) => text.replacen(
                "endnode\n",
                &format!("endnode\nnode dummy {h}\n  parent {name}\n  position 0 0 0\nendnode\n"),
                1,
            ),
            None => text,
        }
    };
    let overrides = [
        ("mgp_aaa.mdl", hooked("mgp_aaa", Some("aaa_ground")).into_bytes()),
        ("mgp_bbb.mdl", hooked("mgp_bbb", Some("mgp_bbb_ground")).into_bytes()),
        ("mgp_ccc.mdl", hooked("mgp_ccc", None).into_bytes()),
        ("mgwhite.tga", white_tga()),
        ("placeables.2da", table.into_bytes()),
    ];
    let light = Lighting { ambient: 0x404040, diffuse: 0x707070, main_light: 0, only_tile: None };
    let mut r = Reading::new("effects_on_hooks", "ttr01", light, &overrides);
    r.are.root.set("SunShadows", Value::Byte(1));
    let tag = |t: &str| ("Tag", Value::String(t.as_bytes().to_vec()));
    let dynamic = || ("Static", Value::Byte(0));
    r.place(157, [20.0, 23.0, 0.0], 0.0, &[dynamic(), tag("MG_C")]);
    for (i, t) in ["MG_D", "MG_E", "MG_F"].iter().enumerate() {
        r.place(first + i as u32, [22.5 + 2.5 * i as f32, 23.0, 0.0], 0.0, &[dynamic(), tag(t)]);
    }
    r.place(157, [22.5, 27.0, 0.0], 0.0, &[dynamic(), tag("MG_I")]);
    let creatures = vec![
        creature_at(&r, "nw_bandit001", [15.0, 23.0, 0.0], 90.0, "MG_A"),
        creature_at(&r, "nw_halfling001", [17.5, 23.0, 0.0], 90.0, "MG_B"),
        creature_at(&r, "nw_bandit001", [15.0, 27.0, 0.0], 0.0, "MG_G"),
        creature_at(&r, "nw_bandit001", [25.0, 27.0, 0.0], 90.0, "MG_J"),
    ];
    r.git.root.set("Creature List", Value::List(creatures));
    let on: [(&str, u32); 11] = [
        ("MG_A", SHIELD),
        ("MG_A", MIND),
        ("MG_B", SHIELD),
        ("MG_B", MIND),
        ("MG_C", SHIELD),
        ("MG_D", SHIELD),
        ("MG_E", SHIELD),
        ("MG_F", SHIELD),
        ("MG_G", FLAG),
        ("MG_I", RED_LIGHT),
        ("MG_J", RED_LIGHT),
    ];
    let at = [(Vec3::new(20.0, 27.0, 0.0), SHIELD)];
    let mut body = format!("{INVISIBLE}\n");
    for (t, row) in on {
        body += &format!("    On(\"{t}\", {row});\n");
    }
    for (p, row) in at {
        body += &format!(
            "    ApplyEffectAtLocation(DURATION_TYPE_PERMANENT, EffectVisualEffect({row}), \
             Location(area, Vector({:.1}, {:.1}, 0.0), 0.0));\n",
            p.x, p.y
        );
    }
    body += "    DelayCommand(1.0, Log(\"MG_EFFECTS \" + Counts()));";
    let tags = ["MG_A", "MG_B", "MG_C", "MG_D", "MG_E", "MG_F", "MG_G", "MG_I", "MG_J"];
    let counts = tags.map(|t| format!("\"{t} \" + Effects(\"{t}\")")).join(" + \", \" + ");
    let helpers = format!(
        r#"
void On(string tag, int row)
{{
    ApplyEffectToObject(DURATION_TYPE_PERMANENT, EffectVisualEffect(row), GetObjectByTag(tag));
}}
string Effects(string tag)
{{
    object o = GetObjectByTag(tag);
    int k = 0;
    effect x = GetFirstEffect(o);
    while (GetIsEffectValid(x)) {{ k++; x = GetNextEffect(o); }}
    return IntToString(GetIsObjectValid(o)) + "/" + IntToString(k);
}}
string Counts() {{ return {counts}; }}
"#
    );
    let (are, git) = (r.are.clone(), r.git.clone());
    r.save(
        &entry(&helpers, &super::readings::logged(&body), EFFECT_VIEW),
        &super::shadows::settings(),
    );
    let shots = common::client_screenshots(&r.dir, "MgScene", 4, Duration::from_secs(3));
    print_log(&r.dir);
    let shots =
        shots.unwrap_or_else(|| panic!("no pictures of the client (see {})", r.dir.display()));
    for (i, (t, _)) in shots.iter().enumerate() {
        eprintln!("client_{i}.png at {t:.1} s after the first");
    }
    let last = &shots.last().unwrap().1;
    moonglow_effects(&r.dir, &are, &git, last, &kept(&on), &at, 8.0, "moonglow_effects");
}

/// Instant effects (milestone M4's client comparison), on the same field
/// and from the same camera as [`reading_visual_effects_on_hooks`], played
/// over and over so that the pictures catch them: on a bandit at (16, 24)
/// the fire hit (`VFX_COM_HIT_FIRE`, 280: `vcm_hitfire` on the impact
/// point) every 2 s; on a bandit at (24, 24) the medium flame
/// (`VFX_IMP_FLAME_M`, 60: `vim_exp2flame` on the ground, with particles)
/// every 2 s, a second after the hit; and a fireball (`VFX_FNF_FIREBALL`,
/// 22: `vff_explfire`, a ground model with particles and a light) at a
/// location (20, 28) every 3 s. Ten pictures 1.5 s apart; Moonglow's of
/// the three applied at once and stepped 0.4 s.
///
/// Predicted before the run (2026-11-28): "The hit's flash at the first
/// bandit's chest, the flame at the second's feet with its sparks rising,
/// the fireball's burst at the location, lit; each gone within a few
/// seconds and seen again."
///
/// Seen (2026-11-28): the hit's flash at the first bandit's chest, the
/// flame about the second, the fireball's burst at the location lighting
/// the ground about it (`client_8`), each gone and seen again, as
/// predicted. Of the ten pictures, two repeat the one before (eight
/// distinct; three, seven distinct, in the run after the fixes). Moonglow's at 0.4, 0.8 and 1.2 s hold the same three, the
/// burst growing from a white puff to a ball.
#[test]
#[ignore]
fn reading_instant_effects() {
    let _ = mg_testkit::oracle_tool!("nwn_script_comp");
    let light = Lighting { ambient: 0x404040, diffuse: 0x707070, main_light: 0, only_tile: None };
    let mut r = Reading::new("instant_effects", "ttr01", light, &[]);
    r.are.root.set("SunShadows", Value::Byte(1));
    let creatures = vec![
        creature_at(&r, "nw_bandit001", [16.0, 24.0, 0.0], 270.0, "MG_K"),
        creature_at(&r, "nw_bandit001", [24.0, 24.0, 0.0], 270.0, "MG_L"),
    ];
    r.git.root.set("Creature List", Value::List(creatures));
    let body = format!(
        "{INVISIBLE}\n    DelayCommand(4.0, Hit());\n    DelayCommand(5.0, Flame());\n    \
         DelayCommand(4.5, Ball(area));"
    );
    let helpers = r#"
void Hit()
{
    ApplyEffectToObject(DURATION_TYPE_INSTANT, EffectVisualEffect(280), GetObjectByTag("MG_K"));
    Log("MG_HIT");
    DelayCommand(2.0, Hit());
}
void Flame()
{
    ApplyEffectToObject(DURATION_TYPE_INSTANT, EffectVisualEffect(60), GetObjectByTag("MG_L"));
    Log("MG_FLAME");
    DelayCommand(2.0, Flame());
}
void Ball(object area)
{
    ApplyEffectAtLocation(DURATION_TYPE_INSTANT, EffectVisualEffect(22), Location(area, Vector(20.0, 28.0, 0.0), 0.0));
    Log("MG_BALL");
    DelayCommand(3.0, Ball(area));
}
"#;
    let (are, git) = (r.are.clone(), r.git.clone());
    r.save(
        &entry(helpers, &super::readings::logged(&body), EFFECT_VIEW),
        &super::shadows::settings(),
    );
    let shots = common::client_screenshots(&r.dir, "MgScene", 10, Duration::from_millis(1500));
    print_log(&r.dir);
    let shots =
        shots.unwrap_or_else(|| panic!("no pictures of the client (see {})", r.dir.display()));
    for (i, (t, img)) in shots.iter().enumerate() {
        let again = i > 0 && shots[i - 1].1.data == img.data;
        eprintln!(
            "client_{i}.png at {t:.1} s after the first{}",
            if again { " (again)" } else { "" }
        );
    }
    let instant = mg_area::EffectDuration::Instant;
    let on = [("MG_K", 280, instant), ("MG_L", 60, instant)];
    let at = [(Vec3::new(20.0, 28.0, 0.0), 22)];
    for (seconds, name) in
        [(0.4, "moonglow_instant"), (0.8, "moonglow_instant_08"), (1.2, "moonglow_instant_12")]
    {
        moonglow_effects(&r.dir, &are, &git, &shots[0].1, &on, &at, seconds, name);
    }
}

/// A stick for the effect readings: a pillar ([`pillar`]) 0.2 m a side
/// and `height` high, `dx` east of the model's origin, of the texture
/// `texture`, classified as an effect and given a looping `duration`
/// animation of a second that moves nothing.
fn stick(name: &str, texture: &str, dx: f32, height: f32) -> String {
    stick_playing(name, texture, dx, height, &[("duration", 1.0)])
}

/// [`stick`] with the animations `anims` (name, length), which move
/// nothing.
fn stick_playing(name: &str, texture: &str, dx: f32, height: f32, anims: &[(&str, f32)]) -> String {
    let anims: String = anims
        .iter()
        .map(|(a, length)| {
            format!(
                "newanim {a} {name}\n  length {length}\n  transtime 0\n  animroot {name}\n\
                 node dummy {name}\n  parent NULL\nendnode\ndoneanim {a} {name}\n"
            )
        })
        .collect();
    pillar(name, 0.2, height)
        .replacen("classification character", "classification effect", 1)
        .replacen("bitmap mgwhite", &format!("bitmap {texture}"), 1)
        .replacen("  position 0 0 0\n", &format!("  position {dx} 0 0\n"), 1)
        .replacen(&format!("donemodel {name}\n"), &format!("{anims}donemodel {name}\n"), 1)
}

/// An 8×8 texture of one color (`[r, g, b]`).
fn solid_tga([r, g, b]: [u8; 3]) -> Vec<u8> {
    let mut t = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 8, 0, 8, 0, 32, 8];
    for _ in 0..64 {
        t.extend([b, g, r, 255]);
    }
    t
}

/// visualeffects.2da with `rows` after the game's, each a label and its
/// cells by column (the rest `****`, `OrientWithGround` 0), and the first
/// new row's number.
pub(super) fn effects_with(game: &GameData, rows: &[(&str, &[(&str, &str)])]) -> (String, u32) {
    let table = game.resman.get_named("visualeffects", ResType::TWODA).unwrap();
    let mut table = String::from_utf8_lossy(&table).into_owned();
    let header: Vec<String> =
        table.lines().nth(2).unwrap().split_whitespace().map(str::to_owned).collect();
    let first = table.lines().filter(|l| !l.trim().is_empty()).count() - 2;
    if !table.ends_with('\n') {
        table.push('\n');
    }
    for (i, (label, cells)) in rows.iter().enumerate() {
        let mut row = vec!["****".to_owned(); header.len() + 1];
        row[0] = (first + i).to_string();
        row[1] = (*label).to_owned();
        for (column, v) in cells.iter().chain(&[("OrientWithGround", "0")]) {
            let c = header.iter().position(|h| h == column).unwrap_or_else(|| panic!("{column}"));
            row[c + 1] = (*v).to_owned();
        }
        table += &(row.join(" ") + "\n");
    }
    (table, first as u32)
}

/// An effect row's cells by column, or a stick's animations and lengths.
type Cells = &'static [(&'static str, &'static str)];
type Anims = &'static [(&'static str, f32)];

/// The size readings' effect rows: (label, models by column, texture,
/// east offset). Heights tell the size column a stick was named in: S
/// 2.5 m, M 4, L 5.5, H 7.
const SIZE_ROWS: [(&str, Cells, &str, f32); 5] = [
    (
        "MG_SIZES",
        &[
            ("Imp_Root_S_Node", "mgx_s0"),
            ("Imp_Root_M_Node", "mgx_m0"),
            ("Imp_Root_L_Node", "mgx_l0"),
            ("Imp_Root_H_Node", "mgx_h0"),
        ],
        "mgwhite",
        -0.8,
    ),
    ("MG_ONLY_M", &[("Imp_Root_M_Node", "mgx_m1")], "mgred", -0.4),
    ("MG_ONLY_LH", &[("Imp_Root_L_Node", "mgx_l2"), ("Imp_Root_H_Node", "mgx_h2")], "mggreen", 0.0),
    ("MG_ONLY_S", &[("Imp_Root_S_Node", "mgx_s3")], "mgblue", 0.4),
    ("MG_S_AS_M", &[("Imp_Root_M_Node", "mgx_s4")], "mgyellow", 0.8),
];

/// The sticks of [`SIZE_ROWS`] and their textures, as override files.
fn size_sticks() -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    for (_, cells, texture, dx) in SIZE_ROWS {
        for (_, model) in cells {
            let height = match &model[4..5] {
                "s" => 2.5,
                "m" => 4.0,
                "l" => 5.5,
                _ => 7.0,
            };
            files.push((format!("{model}.mdl"), stick(model, texture, dx, height).into_bytes()));
        }
    }
    for (name, color) in [
        ("mgwhite", [255, 255, 255]),
        ("mgred", [230, 40, 40]),
        ("mggreen", [40, 210, 40]),
        ("mgblue", [50, 80, 255]),
        ("mgyellow", [240, 220, 30]),
        ("mgmagenta", [230, 40, 230]),
    ] {
        files.push((format!("{name}.tga"), solid_tga(color)));
    }
    files
}

/// Which size column an effect takes (milestone M4's client comparison):
/// the five effects of [`SIZE_ROWS`], each naming sticks in some of the
/// size columns (S 2.5 m high, M 4, L 5.5, H 7; each row its color and
/// place east of the origin: SIZES white 0.8 m west, ONLY_M red 0.4 m
/// west, ONLY_LH green at the origin, ONLY_S blue 0.4 m east, S_AS_M
/// yellow, an S-high stick named in the M column, 0.8 m east), all applied
/// to each of five creatures (the bandit's blueprint, its appearance
/// changed) in a row at y = 26, west to east: a badger (8, tiny), a
/// goblin (86, small), the bandit (medium), an ogre (127, large), a fire
/// giant (80, huge); the engine's `GetCreatureSize` logged for each.
///
/// Predicted before the run (2026-11-28), from batch 1's halfling (size
/// 2, the elemental shield's M model drawn with its S column empty) and
/// the stock table's stoneskin (L and H only, no model on medium people):
/// "Each size takes its own column; tiny and small fall back to M where S
/// is empty, and no other size falls back. Tiny and small: white S, red
/// M, no green, blue S, yellow. Medium: white M, red M, yellow. Large:
/// white L, green L. Huge: white H, green H."
///
/// Seen (2026-11-28; the engine's sizes logged 1 to 5 as set): the sticks'
/// tops were out of the picture, so heights did not tell; colors and
/// places did. Tiny and small: white and red (both the M stick's height,
/// taller than yellow), yellow; no blue and no green. Medium: white, red,
/// yellow. Large and huge: white, red, green, yellow. So the S column is
/// never read (tiny and small take M), and an empty L or H falls back to
/// M; whether a large target with both draws both was settled by
/// [`reading_effect_columns_and_places`].
#[test]
#[ignore]
fn reading_effect_sizes() {
    let _ = mg_testkit::oracle_tool!("nwn_script_comp");
    let root = mg_testkit::nwn_root().expect("the game");
    let base = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let rows: Vec<(&str, &[(&str, &str)])> = SIZE_ROWS.iter().map(|(l, c, ..)| (*l, *c)).collect();
    let (table, first) = effects_with(&base, &rows);
    let mut overrides: Vec<(String, Vec<u8>)> = size_sticks();
    overrides.push(("visualeffects.2da".to_owned(), table.into_bytes()));
    let overrides: Vec<(&str, Vec<u8>)> =
        overrides.iter().map(|(n, d)| (n.as_str(), d.clone())).collect();
    let light = Lighting { ambient: 0x404040, diffuse: 0x707070, main_light: 0, only_tile: None };
    let mut r = Reading::new("effect_sizes", "ttr01", light, &overrides);
    let sizes =
        [("MG_TINY", 8), ("MG_SMALL", 86), ("MG_MEDIUM", 0), ("MG_LARGE", 127), ("MG_HUGE", 80)];
    let creatures = sizes
        .iter()
        .enumerate()
        .map(|(i, (tag, appearance))| {
            let mut c =
                creature_at(&r, "nw_bandit001", [12.0 + 4.0 * i as f32, 26.0, 0.0], 270.0, tag);
            if *appearance != 0 {
                c.set("Appearance_Type", Value::Word(*appearance));
            }
            c
        })
        .collect();
    r.git.root.set("Creature List", Value::List(creatures));
    let mut on = Vec::new();
    let mut body = format!("{INVISIBLE}\n");
    for (tag, _) in sizes {
        for k in 0..SIZE_ROWS.len() as u32 {
            on.push((tag, first + k));
            body += &format!("    On(\"{tag}\", {});\n", first + k);
        }
        body += &format!(
            "    DelayCommand(1.0, Log(\"MG_SIZE {tag} \" + IntToString(GetCreatureSize(GetObjectByTag(\"{tag}\")))));\n"
        );
    }
    let helpers = r#"
void On(string tag, int row)
{
    ApplyEffectToObject(DURATION_TYPE_PERMANENT, EffectVisualEffect(row), GetObjectByTag(tag));
}
"#;
    let (are, git) = (r.are.clone(), r.git.clone());
    r.save(
        &entry(helpers, &super::readings::logged(&body), EFFECT_VIEW),
        &super::shadows::settings(),
    );
    let shots = common::client_screenshots(&r.dir, "MgScene", 2, Duration::from_secs(2));
    print_log(&r.dir);
    let shots =
        shots.unwrap_or_else(|| panic!("no pictures of the client (see {})", r.dir.display()));
    for (i, (t, _)) in shots.iter().enumerate() {
        eprintln!("client_{i}.png at {t:.1} s after the first");
    }
    let on = kept(&on);
    moonglow_effects(&r.dir, &are, &git, &shots.last().unwrap().1, &on, &[], 2.0, "moonglow_sizes");
}

/// The elemental shield's model renamed `name`, its ring emitters
/// (`Ring01`, `Ring02`: `inherit 0`, `inherit_local 1` as shipped) given
/// `inherit` and `inherit_local`.
fn shield_variant(game: &GameData, name: &str, inherit: u8, local: u8) -> String {
    let data = game.resman.get_named("vdr_eleshield", ResType::MDL).unwrap();
    let text = mg_mdl::decompile(&data).unwrap().replace("vdr_eleshield", name);
    let at = text.find("newanim ").unwrap_or(text.len());
    let (geometry, anims) = text.split_at(at);
    let geometry = geometry
        .replace("  inherit_local 1\n", &format!("  inherit_local {local}\n"))
        .replace("  inherit 0\n", &format!("  inherit {inherit}\n"));
    geometry + anims
}

/// Hooks, locations and particles (milestone M4's client comparison), on
/// the same field and from the same camera as [`reading_effect_sizes`].
/// The front row (y = 23.5), west to east: P, a white pillar placeable
/// (`mgp_aaa` with `aaa_ground`) with SIZES, ONLY_M and ONLY_LH; Q, a
/// rural door (`nw_door_ttr_01`) with the same three; R, a parrot (7,
/// tiny, whose model has a `headconjure` and no `impact`) with IMPACT (a
/// magenta stick 1 m high on the impact hook); S, the bandit with IMPACT.
/// The back row (y = 26.5): T, U, V, bandits with the elemental shield's
/// model as shipped (`Ring01`, `Ring02`: `inherit_local` 1), with
/// `inherit` 1 and `inherit_local` 0, and with both 0. At locations
/// (y = 29): the shield's row (147, a D) at (17, 29) applied as
/// `DURATION_TYPE_INSTANT` every 3 s, the fireball's (22, an F) at
/// (23, 29) as `DURATION_TYPE_TEMPORARY` for 2 s every 3 s. Six pictures
/// 1.5 s apart.
///
/// Predicted before the run (2026-11-28): "P and Q: white and red M sticks
/// (size 3), P's at its `aaa_ground`, Q's at its ground hook. R: the
/// magenta stick at the parrot's feet (the hook missing, the origin). S:
/// the magenta stick at the bandit's chest. T: the fire trails about the
/// ring (batch 1); U: the fire at two points, turning with the ring (as
/// Moonglow draws T now); V: like T. At locations: the fireball's burst
/// each time, the shield's impact each time (the duration type, not
/// Type_FD, decides)."
///
/// Seen (2026-11-28): P and Q: white and red at the pillar's
/// `aaa_ground` and the door's ground hook, as predicted. R: no stick
/// (the hook missing, nothing is drawn: the prediction was wrong). S: the
/// stick from the bandit's chest, as predicted. T, U and V: each ring's
/// flames (the model's mesh, `Cylinder02`); U's particles in two bright
/// spots, V's an even glow all round, T's half behind the door. First
/// read as all three alike, wrongly: the spots are `inherit`'s, which
/// turn with the dummy, and `inherit_local`'s glow evenly
/// ([`reading_kept_particle_flags`]). Moonglow had drawn T and U as
/// spots, V as the client does; since that reading, U alone. At the
/// locations: the shield's impact (blue) then
/// its ring each time, and the fireball's burst each time.
#[test]
#[ignore]
fn reading_effect_hooks_and_particles() {
    let _ = mg_testkit::oracle_tool!("nwn_script_comp");
    let root = mg_testkit::nwn_root().expect("the game");
    let base = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let mut rows: Vec<(&str, &[(&str, &str)])> =
        SIZE_ROWS[..3].iter().map(|(l, c, ..)| (*l, *c)).collect();
    rows.extend([
        ("MG_IMPACT", &[("Imp_Impact_Node", "mgx_i")][..]),
        ("MG_RING_A", &[("Imp_Root_M_Node", "mgx_ring_a")][..]),
        ("MG_RING_B", &[("Imp_Root_M_Node", "mgx_ring_b")][..]),
        ("MG_RING_C", &[("Imp_Root_M_Node", "mgx_ring_c")][..]),
    ]);
    let (table, first) = effects_with(&base, &rows);
    let (placeables, plc) = placeables_with(&base, &[("mgp_aaa", 0)]);
    let mut overrides: Vec<(String, Vec<u8>)> = size_sticks();
    overrides.extend([
        ("mgx_i.mdl".to_owned(), stick("mgx_i", "mgmagenta", 0.0, 1.0).into_bytes()),
        ("mgx_ring_a.mdl".to_owned(), shield_variant(&base, "mgx_ring_a", 0, 1).into_bytes()),
        ("mgx_ring_b.mdl".to_owned(), shield_variant(&base, "mgx_ring_b", 1, 0).into_bytes()),
        ("mgx_ring_c.mdl".to_owned(), shield_variant(&base, "mgx_ring_c", 0, 0).into_bytes()),
        (
            "mgp_aaa.mdl".to_owned(),
            pillar("mgp_aaa", 1.0, 2.0)
                .replacen(
                    "endnode\n",
                    "endnode\nnode dummy aaa_ground\n  parent mgp_aaa\n  position 0 0 0\nendnode\n",
                    1,
                )
                .into_bytes(),
        ),
        ("placeables.2da".to_owned(), placeables.into_bytes()),
        ("visualeffects.2da".to_owned(), table.into_bytes()),
    ]);
    let overrides: Vec<(&str, Vec<u8>)> =
        overrides.iter().map(|(n, d)| (n.as_str(), d.clone())).collect();
    let light = Lighting { ambient: 0x404040, diffuse: 0x707070, main_light: 0, only_tile: None };
    let mut r = Reading::new("effect_hooks", "ttr01", light, &overrides);
    let tag = |t: &str| ("Tag", Value::String(t.as_bytes().to_vec()));
    r.place(plc, [13.0, 23.5, 0.0], 0.0, &[("Static", Value::Byte(0)), tag("MG_P")]);
    let door =
        Gff::read(&r.game.resman.get_named("nw_door_ttr_01", ResType::UTD).unwrap()).unwrap();
    let none = |_: ResRef| None;
    let placing = Placing { game: &r.game, item: &none };
    let at = Placement { position: [16.5, 23.5, 0.0], rotation: 0.0 };
    let mut d = instance(&placing, ResType::UTD, &door.root, at, &[]).unwrap();
    d.set("Tag", Value::String(b"MG_Q".to_vec()));
    d.set("Plot", Value::Byte(1));
    r.git.root.set("Door List", Value::List(vec![d]));
    let mut parrot = creature_at(&r, "nw_bandit001", [20.0, 23.5, 0.0], 270.0, "MG_R");
    parrot.set("Appearance_Type", Value::Word(7));
    let creatures = vec![
        parrot,
        creature_at(&r, "nw_bandit001", [22.5, 23.5, 0.0], 270.0, "MG_S"),
        creature_at(&r, "nw_bandit001", [15.0, 26.5, 0.0], 270.0, "MG_T"),
        creature_at(&r, "nw_bandit001", [20.0, 26.5, 0.0], 270.0, "MG_U"),
        creature_at(&r, "nw_bandit001", [25.0, 26.5, 0.0], 270.0, "MG_V"),
    ];
    r.git.root.set("Creature List", Value::List(creatures));
    let on: Vec<(&str, u32)> = vec![
        ("MG_P", first),
        ("MG_P", first + 1),
        ("MG_P", first + 2),
        ("MG_Q", first),
        ("MG_Q", first + 1),
        ("MG_Q", first + 2),
        ("MG_R", first + 3),
        ("MG_S", first + 3),
        ("MG_T", first + 4),
        ("MG_U", first + 5),
        ("MG_V", first + 6),
    ];
    let mut body = format!("{INVISIBLE}\n");
    for (t, row) in &on {
        body += &format!("    On(\"{t}\", {row});\n");
    }
    body += "    DelayCommand(4.0, Places(area));\n    \
             DelayCommand(1.0, Log(\"MG_SIZE MG_R \" + IntToString(GetCreatureSize(GetObjectByTag(\"MG_R\")))));";
    let helpers = r#"
void On(string tag, int row)
{
    ApplyEffectToObject(DURATION_TYPE_PERMANENT, EffectVisualEffect(row), GetObjectByTag(tag));
}
void Places(object area)
{
    ApplyEffectAtLocation(DURATION_TYPE_INSTANT, EffectVisualEffect(147), Location(area, Vector(17.0, 29.0, 0.0), 0.0));
    ApplyEffectAtLocation(DURATION_TYPE_TEMPORARY, EffectVisualEffect(22), Location(area, Vector(23.0, 29.0, 0.0), 0.0), 2.0);
    Log("MG_PLACES");
    DelayCommand(3.0, Places(area));
}
"#;
    let (are, git) = (r.are.clone(), r.git.clone());
    r.save(
        &entry(helpers, &super::readings::logged(&body), EFFECT_VIEW),
        &super::shadows::settings(),
    );
    let shots = common::client_screenshots(&r.dir, "MgScene", 6, Duration::from_millis(1500));
    print_log(&r.dir);
    let shots =
        shots.unwrap_or_else(|| panic!("no pictures of the client (see {})", r.dir.display()));
    for (i, (t, img)) in shots.iter().enumerate() {
        let again = i > 0 && shots[i - 1].1.data == img.data;
        eprintln!(
            "client_{i}.png at {t:.1} s after the first{}",
            if again { " (again)" } else { "" }
        );
    }
    let at = [(Vec3::new(17.0, 29.0, 0.0), 147), (Vec3::new(23.0, 29.0, 0.0), 22)];
    for (seconds, name) in [(0.8, "moonglow_hooks"), (2.0, "moonglow_hooks_2")] {
        moonglow_effects(
            &r.dir,
            &are,
            &git,
            &shots.last().unwrap().1,
            &kept(&on),
            &at,
            seconds,
            name,
        );
    }
}

/// Which size columns a large and a huge creature take, and how long a
/// duration effect at a location lasts (milestone M4's client comparison,
/// after [`reading_effect_sizes`], whose sticks' tops were out of the
/// picture): COLUMNS (a duration row) names a stick 3 m high in each size
/// column, each its color and place east of the origin (S blue 1.2 m
/// west, M white 0.6 m west, L green 0.6 m east, H yellow 1.2 m east);
/// ONLY_M a red stick 1.8 m east in the M column alone. Both applied to a
/// bandit (medium) at (13, 24.5), an ogre (127, large) at (19, 24.5) and a
/// fire giant (80, huge) at (25.5, 24.5). At locations every 6 s: the
/// elemental shield (147, a D) at (16, 29) and COLUMNS at (22, 29), each
/// `DURATION_TYPE_PERMANENT`; thirteen pictures half a second apart.
///
/// Predicted before the run (2026-11-28): "Medium: white and red. Large:
/// green and red (its own column, else M). Huge: yellow and red. At the
/// locations, each application plays once for about 2 s and is gone (the
/// Lexicon: an effect at a location fires as an instant one whatever its
/// duration type): the shield's impact then its ring, and COLUMNS' white
/// stick."
///
/// Seen (2026-11-28): medium white and red; large green and red, no
/// white; huge yellow and red, no white, as predicted: a size's own
/// column, else M. At the locations: the shield's impact (blue) then its
/// ring, gone 3.5 to 4.7 s after it came (read then as its 1 s impact
/// and its particles living out their 2 s; it is the model, standing
/// held 3 s after its impact: [`reading_fired_effect_clock`]); COLUMNS' white stick stayed through
/// every picture, never going (the prediction was wrong for it:
/// [`reading_effects_fired_at_places`]).
#[test]
#[ignore]
fn reading_effect_columns_and_places() {
    let _ = mg_testkit::oracle_tool!("nwn_script_comp");
    let root = mg_testkit::nwn_root().expect("the game");
    let base = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let columns: [(&str, &str, &str, f32); 5] = [
        ("Imp_Root_S_Node", "mgc_s", "mgblue", -1.2),
        ("Imp_Root_M_Node", "mgc_m", "mgwhite", -0.6),
        ("Imp_Root_L_Node", "mgc_l", "mggreen", 0.6),
        ("Imp_Root_H_Node", "mgc_h", "mgyellow", 1.2),
        ("Imp_Root_M_Node", "mgc_red", "mgred", 1.8),
    ];
    let cells: Vec<(&str, &str)> =
        columns[..4].iter().map(|(c, m, ..)| (*c, *m)).chain([("Type_FD", "D")]).collect();
    let red = [(columns[4].0, columns[4].1), ("Type_FD", "D")];
    let (table, first) = effects_with(&base, &[("MG_COLUMNS", &cells), ("MG_ONLY_M", &red)]);
    let mut overrides: Vec<(String, Vec<u8>)> =
        size_sticks().into_iter().filter(|(n, _)| n.ends_with(".tga")).collect();
    for (_, model, texture, dx) in columns {
        overrides.push((format!("{model}.mdl"), stick(model, texture, dx, 3.0).into_bytes()));
    }
    overrides.push(("visualeffects.2da".to_owned(), table.into_bytes()));
    let overrides: Vec<(&str, Vec<u8>)> =
        overrides.iter().map(|(n, d)| (n.as_str(), d.clone())).collect();
    let light = Lighting { ambient: 0x404040, diffuse: 0x707070, main_light: 0, only_tile: None };
    let mut r = Reading::new("effect_columns", "ttr01", light, &overrides);
    let sizes = [("MG_MEDIUM", 0u16, 13.0f32), ("MG_LARGE", 127, 19.0), ("MG_HUGE", 80, 25.5)];
    let creatures = sizes
        .iter()
        .map(|(tag, appearance, x)| {
            let mut c = creature_at(&r, "nw_bandit001", [*x, 24.5, 0.0], 270.0, tag);
            if *appearance != 0 {
                c.set("Appearance_Type", Value::Word(*appearance));
            }
            c
        })
        .collect();
    r.git.root.set("Creature List", Value::List(creatures));
    let mut on = Vec::new();
    let mut body = format!("{INVISIBLE}\n");
    for (tag, ..) in sizes {
        for row in [first, first + 1] {
            on.push((tag, row));
            body += &format!("    On(\"{tag}\", {row});\n");
        }
        body += &format!(
            "    DelayCommand(1.0, Log(\"MG_SIZE {tag} \" + IntToString(GetCreatureSize(GetObjectByTag(\"{tag}\")))));\n"
        );
    }
    body += "    DelayCommand(4.0, Places(area));";
    let helpers = format!(
        r#"
void On(string tag, int row)
{{
    ApplyEffectToObject(DURATION_TYPE_PERMANENT, EffectVisualEffect(row), GetObjectByTag(tag));
}}
void Places(object area)
{{
    ApplyEffectAtLocation(DURATION_TYPE_PERMANENT, EffectVisualEffect(147), Location(area, Vector(16.0, 29.0, 0.0), 0.0));
    ApplyEffectAtLocation(DURATION_TYPE_PERMANENT, EffectVisualEffect({first}), Location(area, Vector(22.0, 29.0, 0.0), 0.0));
    Log("MG_PLACES");
    DelayCommand(6.0, Places(area));
}}
"#
    );
    let (are, git) = (r.are.clone(), r.git.clone());
    r.save(
        &entry(&helpers, &super::readings::logged(&body), EFFECT_VIEW),
        &super::shadows::settings(),
    );
    let shots = common::client_screenshots(&r.dir, "MgScene", 13, Duration::from_millis(500));
    print_log(&r.dir);
    let shots =
        shots.unwrap_or_else(|| panic!("no pictures of the client (see {})", r.dir.display()));
    for (i, (t, img)) in shots.iter().enumerate() {
        let again = i > 0 && shots[i - 1].1.data == img.data;
        eprintln!(
            "client_{i}.png at {t:.1} s after the first{}",
            if again { " (again)" } else { "" }
        );
    }
    let at = [(Vec3::new(16.0, 29.0, 0.0), 147), (Vec3::new(22.0, 29.0, 0.0), first)];
    moonglow_effects(
        &r.dir,
        &are,
        &git,
        &shots.last().unwrap().1,
        &kept(&on),
        &at,
        1.0,
        "moonglow_columns",
    );
}

/// How long a duration effect fired at a location stays, by what its
/// model plays (milestone M4's client comparison, after
/// [`reading_effect_columns_and_places`]: the elemental shield's ring
/// went after about 4 s, a stick with only a `duration` stayed). Four
/// duration rows, each a stick 3 m high in the M column, applied once at
/// locations (y = 28) four seconds after the player enters
/// (`DURATION_TYPE_PERMANENT`), west to east: white at x = 14 with
/// `duration` (1 s) alone; red at 18 with `impact` (1.5 s) and `duration`
/// (1 s); green at 22 with `impact` (1.5 s) alone; yellow at 26 with no
/// animation. Eighteen pictures half a second apart.
///
/// Predicted before the run (2026-11-28): "White stays. Red goes about
/// 2.5 s after it comes (its impact, then its duration once). Green goes
/// after 1.5 s. Yellow stays."
///
/// Seen (2026-11-28): white and yellow stayed through all eighteen
/// pictures; red and green were in the first two and gone from the third
/// (1.2 s) on. So a model with an `impact` plays it once and goes (red's
/// `duration` never played), and one without stays. Red's prediction was
/// wrong; the others held. (Corrected by [`reading_fired_effect_clock`]:
/// the pictures' times are from the first, not from the effects; red and
/// green stood their impact and 3 s more, held, and went together.)
#[test]
#[ignore]
fn reading_effects_fired_at_places() {
    let _ = mg_testkit::oracle_tool!("nwn_script_comp");
    let root = mg_testkit::nwn_root().expect("the game");
    let base = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let sticks: [(&str, &str, Anims, f32); 4] = [
        ("mgl_dur", "mgwhite", &[("duration", 1.0)], 14.0),
        ("mgl_impdur", "mgred", &[("impact", 1.5), ("duration", 1.0)], 18.0),
        ("mgl_imp", "mggreen", &[("impact", 1.5)], 22.0),
        ("mgl_none", "mgyellow", &[], 26.0),
    ];
    let cells: Vec<[(&str, &str); 2]> =
        sticks.iter().map(|(m, ..)| [("Imp_Root_M_Node", *m), ("Type_FD", "D")]).collect();
    let rows: Vec<(&str, &[(&str, &str)])> =
        sticks.iter().zip(&cells).map(|((m, ..), c)| (*m, &c[..])).collect();
    let (table, first) = effects_with(&base, &rows);
    let mut overrides: Vec<(String, Vec<u8>)> =
        size_sticks().into_iter().filter(|(n, _)| n.ends_with(".tga")).collect();
    for (model, texture, anims, _) in &sticks {
        overrides.push((
            format!("{model}.mdl"),
            stick_playing(model, texture, 0.0, 3.0, anims).into_bytes(),
        ));
    }
    overrides.push(("visualeffects.2da".to_owned(), table.into_bytes()));
    let overrides: Vec<(&str, Vec<u8>)> =
        overrides.iter().map(|(n, d)| (n.as_str(), d.clone())).collect();
    let light = Lighting { ambient: 0x404040, diffuse: 0x707070, main_light: 0, only_tile: None };
    let mut r = Reading::new("effects_fired_at_places", "ttr01", light, &overrides);
    let mut fire = String::new();
    let mut at = Vec::new();
    for (k, (.., x)) in sticks.iter().enumerate() {
        let row = first + k as u32;
        fire += &format!(
            "    ApplyEffectAtLocation(DURATION_TYPE_PERMANENT, EffectVisualEffect({row}), \
             Location(area, Vector({x:.1}, 28.0, 0.0), 0.0));\n"
        );
        at.push((Vec3::new(*x, 28.0, 0.0), row));
    }
    let helpers = format!("void Fire(object area)\n{{\n{fire}    Log(\"MG_FIRED\");\n}}\n");
    let body = format!("{INVISIBLE}\n    DelayCommand(4.0, Fire(area));");
    let (are, git) = (r.are.clone(), r.git.clone());
    r.save(
        &entry(&helpers, &super::readings::logged(&body), EFFECT_VIEW),
        &super::shadows::settings(),
    );
    let shots = common::client_screenshots(&r.dir, "MgScene", 18, Duration::from_millis(500));
    print_log(&r.dir);
    let shots =
        shots.unwrap_or_else(|| panic!("no pictures of the client (see {})", r.dir.display()));
    for (i, (t, img)) in shots.iter().enumerate() {
        let again = i > 0 && shots[i - 1].1.data == img.data;
        eprintln!(
            "client_{i}.png at {t:.1} s after the first{}",
            if again { " (again)" } else { "" }
        );
    }
    moonglow_effects(&r.dir, &are, &git, &shots.last().unwrap().1, &[], &at, 1.0, "moonglow_fired");
}

/// Kept particles on an object that moves, a gone model's particles, and
/// duration rows applied to an object as instant (after
/// [`reading_effect_hooks_and_particles`]). Three bandits running back and
/// forth between y = 23 and y = 28 (one leg every 3 s): W1 at x = 13 with
/// the elemental shield's model with `inherit` 1 (RING_B), W2 at x = 17
/// with both flags 0 (RING_C), W3 at x = 21 with the shield as shipped
/// (147, `inherit_local` 1). Two bandits standing, each given once, four
/// seconds after the player enters, a duration row as
/// `DURATION_TYPE_INSTANT`: I1 at (25, 24) a red stick with `impact`
/// (1.5 s) and `duration`, I2 at (28, 24) a white stick with only a
/// `duration`. The shield fired once at a location (24, 30) at the same
/// time. Eighteen pictures half a second apart.
///
/// Predicted before the run (2026-11-28): "W1 and W3: their ring stays a
/// ring about them as they run (kept particles go with the object), W2:
/// its fire left behind along its path. I1: the red stick goes after its
/// impact, I2: the white stick stays (as fired at a location). The
/// location's ring lives on about 2 s after the shield's impact."
///
/// Seen (2026-11-28, 89.8193.37; `eng-logs` m4/b6): W1 and W3: the ring
/// stayed a ring about each bandit as it ran, as predicted; W1's
/// particles in two bright spots that go round, W3's an even glow (the
/// flag decides: [`reading_kept_particle_flags`]). W2: the fire left
/// behind along its path, as predicted. So kept particles go with the
/// object. I1 and I2: the sticks were there in the first pictures and
/// gone by 3.5 s after the first, the location's ring by 1.2 s; the
/// pictures' times are from the first, not from the effects, so how long
/// each stood is read in [`reading_fired_effect_lifetimes`]. Moonglow
/// (`moonglow_particles`, the bandits standing): W1's particles in two
/// spots that go round, W2's and W3's even; that kept particles go with a
/// moving object and others stay behind is mg-render's
/// `particles_stay_in_the_model_as_its_animation_turns_their_emitter`.
#[test]
#[ignore]
fn reading_effect_particles_and_instants() {
    let _ = mg_testkit::oracle_tool!("nwn_script_comp");
    let root = mg_testkit::nwn_root().expect("the game");
    let base = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let rows: [(&str, Cells); 4] = [
        ("MG_RING_B", &[("Imp_Root_M_Node", "mgx_ring_b"), ("Type_FD", "D")]),
        ("MG_RING_C", &[("Imp_Root_M_Node", "mgx_ring_c"), ("Type_FD", "D")]),
        ("MG_IMPDUR", &[("Imp_Root_M_Node", "mgl_impdur"), ("Type_FD", "D")]),
        ("MG_DUR", &[("Imp_Root_M_Node", "mgl_dur"), ("Type_FD", "D")]),
    ];
    let (table, first) = effects_with(&base, &rows);
    let mut overrides: Vec<(String, Vec<u8>)> =
        size_sticks().into_iter().filter(|(n, _)| n.ends_with(".tga")).collect();
    overrides.extend([
        ("mgx_ring_b.mdl".to_owned(), shield_variant(&base, "mgx_ring_b", 1, 0).into_bytes()),
        ("mgx_ring_c.mdl".to_owned(), shield_variant(&base, "mgx_ring_c", 0, 0).into_bytes()),
        (
            "mgl_impdur.mdl".to_owned(),
            stick_playing("mgl_impdur", "mgred", 0.0, 3.0, &[("impact", 1.5), ("duration", 1.0)])
                .into_bytes(),
        ),
        (
            "mgl_dur.mdl".to_owned(),
            stick_playing("mgl_dur", "mgwhite", 0.0, 3.0, &[("duration", 1.0)]).into_bytes(),
        ),
        ("visualeffects.2da".to_owned(), table.into_bytes()),
    ]);
    let overrides: Vec<(&str, Vec<u8>)> =
        overrides.iter().map(|(n, d)| (n.as_str(), d.clone())).collect();
    let light = Lighting { ambient: 0x404040, diffuse: 0x707070, main_light: 0, only_tile: None };
    let mut r = Reading::new("effect_particles_and_instants", "ttr01", light, &overrides);
    let creatures = vec![
        creature_at(&r, "nw_bandit001", [13.0, 23.0, 0.0], 90.0, "MG_W1"),
        creature_at(&r, "nw_bandit001", [17.0, 23.0, 0.0], 90.0, "MG_W2"),
        creature_at(&r, "nw_bandit001", [21.0, 23.0, 0.0], 90.0, "MG_W3"),
        creature_at(&r, "nw_bandit001", [25.0, 24.0, 0.0], 270.0, "MG_I1"),
        creature_at(&r, "nw_bandit001", [28.0, 24.0, 0.0], 270.0, "MG_I2"),
    ];
    r.git.root.set("Creature List", Value::List(creatures));
    let body = format!(
        "{INVISIBLE}\n    On(\"MG_W1\", {}, DURATION_TYPE_PERMANENT);\n    \
         On(\"MG_W2\", {}, DURATION_TYPE_PERMANENT);\n    On(\"MG_W3\", 147, DURATION_TYPE_PERMANENT);\n    \
         DelayCommand(1.0, Run(area, 28.0));\n    DelayCommand(4.0, Once(area));",
        first,
        first + 1
    );
    let helpers = format!(
        r#"
void On(string tag, int row, int how)
{{
    ApplyEffectToObject(how, EffectVisualEffect(row), GetObjectByTag(tag));
}}
void Run(object area, float y)
{{
    int i;
    for (i = 1; i <= 3; i++) {{
        object o = GetObjectByTag("MG_W" + IntToString(i));
        AssignCommand(o, ClearAllActions());
        AssignCommand(o, ActionMoveToLocation(Location(area, Vector(9.0 + 4.0 * IntToFloat(i), y, 0.0), 0.0), TRUE));
    }}
    Log("MG_RUN " + FloatToString(y));
    float next = 28.0;
    if (y > 25.0) next = 23.0;
    DelayCommand(3.0, Run(area, next));
}}
void Once(object area)
{{
    On("MG_I1", {impdur}, DURATION_TYPE_INSTANT);
    On("MG_I2", {dur}, DURATION_TYPE_INSTANT);
    ApplyEffectAtLocation(DURATION_TYPE_INSTANT, EffectVisualEffect(147), Location(area, Vector(24.0, 30.0, 0.0), 0.0));
    Log("MG_ONCE");
}}
"#,
        impdur = first + 2,
        dur = first + 3
    );
    let (are, git) = (r.are.clone(), r.git.clone());
    r.save(
        &entry(&helpers, &super::readings::logged(&body), EFFECT_VIEW),
        &super::shadows::settings(),
    );
    let shots = common::client_screenshots(&r.dir, "MgScene", 18, Duration::from_millis(500));
    print_log(&r.dir);
    let shots =
        shots.unwrap_or_else(|| panic!("no pictures of the client (see {})", r.dir.display()));
    for (i, (t, img)) in shots.iter().enumerate() {
        let again = i > 0 && shots[i - 1].1.data == img.data;
        eprintln!(
            "client_{i}.png at {t:.1} s after the first{}",
            if again { " (again)" } else { "" }
        );
    }
    let on = [("MG_W1", first), ("MG_W2", first + 1), ("MG_W3", 147)];
    let at = [(Vec3::new(24.0, 30.0, 0.0), 147)];
    moonglow_effects(
        &r.dir,
        &are,
        &git,
        &shots.last().unwrap().1,
        &kept(&on),
        &at,
        2.5,
        "moonglow_particles",
    );
}

/// The elemental shield's model compiled by Moonglow (`mg_mdl::compile`)
/// from [`shield_variant`]'s text: a binary copy, as the game ships its
/// models, with the flags given.
fn shield_binary(game: &GameData, name: &str, inherit: u8, local: u8) -> Vec<u8> {
    let text = shield_variant(game, name, inherit, local);
    mg_mdl::compile::compile(text.as_bytes(), &Default::default()).unwrap().binary
}

/// Which flag keeps the shield's particles turning with its dummy (after
/// [`reading_effect_particles_and_instants`], whose decompiled `inherit`
/// copy drew two spots where the shipped model glows evenly), and whether
/// a fired model's particles live on after it. Five bandits standing in
/// the open at y = 23, west to east: A (x = 13) the shield as shipped
/// (147, `inherit_local` 1), B (16.5) the decompiled text with the same
/// flags, C (20) the text with `inherit` 1 and `inherit_local` 0, D (23.5)
/// Moonglow's binary of B's text, E (27) Moonglow's binary of C's. The
/// shield fired at a location (20, 29) every 5 s. Twenty-four pictures a
/// quarter of a second apart.
///
/// Predicted before the run (2026-11-28): "The flag decides, not the
/// file's form: A, B and D glow evenly all round (`inherit_local`: the
/// particles stay in the model as the dummy turns), C and E show two
/// bright spots that go round (`inherit`: the particles turn with the
/// dummy). At the location: the flame mesh fades in and is gone about a
/// second later, and the yellow goes with it (batch 6's location ring was
/// gone 1.2 s after the first picture)."
///
/// Seen (2026-11-28, 89.8193.37; `eng-logs` m4/b7): A, B and D glow
/// evenly all round, C and E show two bright spots that go round, as
/// predicted: `inherit_local` keeps the particles in the model, `inherit`
/// in the emitter, the text or the binary alike. At the location: the
/// impact (blue), the ring glowing evenly just after it, then its
/// particles in two still spots, the mesh standing, for about 3 s more,
/// and then mesh and particles gone together (the prediction was wrong:
/// the model stood after its impact, held still, and its particles went
/// with it; [`reading_fired_effect_lifetimes`] times it). Moonglow
/// (`moonglow_kept`): A, B and D even, C and E in two spots.
#[test]
#[ignore]
fn reading_kept_particle_flags() {
    let _ = mg_testkit::oracle_tool!("nwn_script_comp");
    let root = mg_testkit::nwn_root().expect("the game");
    let base = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let rows: [(&str, Cells); 4] = [
        ("MG_RING_B", &[("Imp_Root_M_Node", "mgx_kept_b"), ("Type_FD", "D")]),
        ("MG_RING_C", &[("Imp_Root_M_Node", "mgx_kept_c"), ("Type_FD", "D")]),
        ("MG_RING_D", &[("Imp_Root_M_Node", "mgx_kept_d"), ("Type_FD", "D")]),
        ("MG_RING_E", &[("Imp_Root_M_Node", "mgx_kept_e"), ("Type_FD", "D")]),
    ];
    let (table, first) = effects_with(&base, &rows);
    let overrides: Vec<(String, Vec<u8>)> = vec![
        ("mgx_kept_b.mdl".to_owned(), shield_variant(&base, "mgx_kept_b", 0, 1).into_bytes()),
        ("mgx_kept_c.mdl".to_owned(), shield_variant(&base, "mgx_kept_c", 1, 0).into_bytes()),
        ("mgx_kept_d.mdl".to_owned(), shield_binary(&base, "mgx_kept_d", 0, 1)),
        ("mgx_kept_e.mdl".to_owned(), shield_binary(&base, "mgx_kept_e", 1, 0)),
        ("visualeffects.2da".to_owned(), table.into_bytes()),
    ];
    let overrides: Vec<(&str, Vec<u8>)> =
        overrides.iter().map(|(n, d)| (n.as_str(), d.clone())).collect();
    let light = Lighting { ambient: 0x404040, diffuse: 0x707070, main_light: 0, only_tile: None };
    let mut r = Reading::new("kept_particle_flags", "ttr01", light, &overrides);
    let tags = ["MG_A", "MG_B", "MG_C", "MG_D", "MG_E"];
    let creatures = tags
        .iter()
        .enumerate()
        .map(|(i, tag)| {
            creature_at(&r, "nw_bandit001", [13.0 + 3.5 * i as f32, 23.0, 0.0], 270.0, tag)
        })
        .collect();
    r.git.root.set("Creature List", Value::List(creatures));
    let body = format!(
        "{INVISIBLE}\n    On(\"MG_A\", 147);\n    On(\"MG_B\", {});\n    On(\"MG_C\", {});\n    \
         On(\"MG_D\", {});\n    On(\"MG_E\", {});\n    DelayCommand(2.0, Fire(area));",
        first,
        first + 1,
        first + 2,
        first + 3
    );
    let helpers = r#"
void On(string tag, int row)
{
    ApplyEffectToObject(DURATION_TYPE_PERMANENT, EffectVisualEffect(row), GetObjectByTag(tag));
}
void Fire(object area)
{
    ApplyEffectAtLocation(DURATION_TYPE_INSTANT, EffectVisualEffect(147), Location(area, Vector(20.0, 29.0, 0.0), 0.0));
    Log("MG_FIRE");
    DelayCommand(5.0, Fire(area));
}
"#;
    let (are, git) = (r.are.clone(), r.git.clone());
    r.save(
        &entry(helpers, &super::readings::logged(&body), EFFECT_VIEW),
        &super::shadows::settings(),
    );
    let shots = common::client_screenshots(&r.dir, "MgScene", 24, Duration::from_millis(250));
    print_log(&r.dir);
    let shots =
        shots.unwrap_or_else(|| panic!("no pictures of the client (see {})", r.dir.display()));
    for (i, (t, img)) in shots.iter().enumerate() {
        let again = i > 0 && shots[i - 1].1.data == img.data;
        eprintln!(
            "client_{i}.png at {t:.1} s after the first{}",
            if again { " (again)" } else { "" }
        );
    }
    let on = [
        ("MG_A", 147),
        ("MG_B", first),
        ("MG_C", first + 1),
        ("MG_D", first + 2),
        ("MG_E", first + 3),
    ];
    moonglow_effects(
        &r.dir,
        &are,
        &git,
        &shots.last().unwrap().1,
        &kept(&on),
        &[],
        2.5,
        "moonglow_kept",
    );
}

/// A stick ([`stick_playing`]) whose animations show which plays: its
/// `impact` (if `impact` gives a length) raises it from the ground to 1 m
/// up, its `duration` (a second, if `duration`) sinks it 0.5 m, and its
/// `cessation` (if given) raises it 2 m. Held after its impact, it stays
/// 1 m up.
fn stick_phased(
    name: &str,
    texture: &str,
    impact: Option<f32>,
    duration: bool,
    cessation: Option<f32>,
) -> String {
    let mut anims: Vec<(&str, f32, String)> = Vec::new();
    if let Some(t) = impact {
        anims.push(("impact", t, format!("  positionkey 2\n    0 0 0 0\n    {t} 0 0 1\n")));
    }
    if duration {
        anims.push(("duration", 1.0, "  positionkey 2\n    0 0 0 -0.5\n    1 0 0 -0.5\n".into()));
    }
    if let Some(t) = cessation {
        anims.push(("cessation", t, format!("  positionkey 2\n    0 0 0 2\n    {t} 0 0 2\n")));
    }
    stick_keyed(name, texture, 2.0, &anims)
}

/// A stick `height` high ([`stick_playing`]) with the animations `anims`
/// (name, length, and the keys of the stick's mesh).
fn stick_keyed(name: &str, texture: &str, height: f32, anims: &[(&str, f32, String)]) -> String {
    let anims: String = anims
        .iter()
        .map(|(a, length, keys)| {
            format!(
                "newanim {a} {name}\n  length {length}\n  transtime 0\n  animroot {name}\n\
                 node dummy {name}\n  parent NULL\nendnode\n\
                 node trimesh {name}_box\n  parent {name}\n{keys}endnode\ndoneanim {a} {name}\n"
            )
        })
        .collect();
    stick_playing(name, texture, 0.0, height, &[]).replacen(
        &format!("donemodel {name}\n"),
        &format!("{anims}donemodel {name}\n"),
        1,
    )
}

/// How long a fired effect's model stays, what it plays, and whether its
/// particles outlive it (after [`reading_kept_particle_flags`], where the
/// shield fired at a location stood about 4 s, its ring of particles
/// gathered in two still spots after its impact, and went with it). Every
/// 12 s from 2 s after the player enters: at locations (y = 29.5, west to
/// east, x = 12, 16, 20, 24, 28) L1 the shield (147), L2 a red stick with
/// a 1 s impact and a duration, L3 a green one with a 2.5 s impact and a
/// duration, L4 a white one with only a duration, L5 a yellow one with
/// only a 1 s impact; on bandits (y = 24, x = 12, 16, 20, 24) as
/// `DURATION_TYPE_INSTANT`, O1 to O4 the same as L1 to L4. Two more
/// bandits given the shield for good and, 5 s later, rid of it
/// (`RemoveEffect`): R1 (y = 26.5, x = 14) as shipped (a 1 s cessation),
/// R2 (x = 26) a copy with no cessation. A stick's impact raises it from
/// the ground to 1 m up, its duration sinks it 0.5 m, a cessation raises
/// it 2 m ([`stick_phased`]). Fifty pictures 0.4 s apart.
///
/// Predicted before the run (2026-11-28): "L1, L2, L3, L5: each plays its
/// impact and then holds its last frame (the sticks 1 m up, the shield's
/// spots still), all gone together about 4 s after they were fired,
/// whatever the impact's length. L4: its duration (sunk), staying (M4's
/// reading). O1 to O4: as at the locations but for O4, which goes with
/// the others. R1: its cessation, then gone, its particles with it; R2:
/// gone at once with its particles."
///
/// Seen (2026-11-28, 89.8193.37; `eng-logs` m4/b8, the second round,
/// fired between pictures 13 and 14, 0.48 s apart): L1, L2 and L5, and O1
/// and O2, rose (or played the shield's impact) and then stood still,
/// raised (held at the impact's end: the duration not played), and were
/// gone between pictures 21 and 22: 3.4 to 4.4 s after they were fired.
/// L3 and O3, whose impact is 2.5 s, between 24 and 25: 4.9 to 5.9 s. So
/// each stands its impact and 2.4 to 3.4 s more (3.3 to 4.0 for the shield
/// in [`reading_kept_particle_flags`]; 2.9 to 3.0 s by the clock of
/// [`reading_fired_effect_clock`]), whatever it has
/// after, at a location and on an object alike; the shield's particles
/// went with it, none after. L4 stayed (each round's still there at the
/// next), as predicted; O4 went with O2 (3.4 to 4.4 s). R1: its ring until
/// it was removed, then the mesh faded (the cessation) and its particles
/// were seen up to 1.4 to 2.4 s after, past the cessation's 1 s: they
/// live out (or the model stands on, unseen: the mesh faded, no more
/// born). R2: gone with its particles at the next picture after it was
/// removed. The prediction held but for the fired models' while (it
/// grows with the impact: not a fixed 4 s) and R1's particles, which
/// outlived its cessation.
#[test]
#[ignore]
fn reading_fired_effect_lifetimes() {
    let _ = mg_testkit::oracle_tool!("nwn_script_comp");
    let root = mg_testkit::nwn_root().expect("the game");
    let base = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let rows: [(&str, Cells); 5] = [
        ("MG_RED", &[("Imp_Root_M_Node", "mgf_red"), ("Type_FD", "D")]),
        ("MG_GREEN", &[("Imp_Root_M_Node", "mgf_green"), ("Type_FD", "D")]),
        ("MG_WHITE", &[("Imp_Root_M_Node", "mgf_white"), ("Type_FD", "D")]),
        ("MG_YELLOW", &[("Imp_Root_M_Node", "mgf_yellow"), ("Type_FD", "D")]),
        ("MG_NOCES", &[("Imp_Root_M_Node", "mgx_noces"), ("Type_FD", "D")]),
    ];
    let (table, first) = effects_with(&base, &rows);
    let shield = shield_variant(&base, "mgx_noces", 0, 1);
    let noces = match (shield.find("newanim cessation"), shield.find("doneanim cessation")) {
        (Some(a), Some(b)) => {
            let end = b + shield[b..].find('\n').unwrap() + 1;
            format!("{}{}", &shield[..a], &shield[end..])
        }
        _ => panic!("the shield has a cessation"),
    };
    let mut overrides: Vec<(String, Vec<u8>)> =
        size_sticks().into_iter().filter(|(n, _)| n.ends_with(".tga")).collect();
    overrides.extend([
        ("mgf_red.mdl".to_owned(), stick_phased("mgf_red", "mgred", Some(1.0), true, None).into()),
        (
            "mgf_green.mdl".to_owned(),
            stick_phased("mgf_green", "mggreen", Some(2.5), true, None).into(),
        ),
        ("mgf_white.mdl".to_owned(), stick_phased("mgf_white", "mgwhite", None, true, None).into()),
        (
            "mgf_yellow.mdl".to_owned(),
            stick_phased("mgf_yellow", "mgyellow", Some(1.0), false, None).into(),
        ),
        ("mgx_noces.mdl".to_owned(), noces.into_bytes()),
        ("visualeffects.2da".to_owned(), table.into_bytes()),
    ]);
    let overrides: Vec<(&str, Vec<u8>)> =
        overrides.iter().map(|(n, d)| (n.as_str(), d.clone())).collect();
    let light = Lighting { ambient: 0x404040, diffuse: 0x707070, main_light: 0, only_tile: None };
    let mut r = Reading::new("fired_effect_lifetimes", "ttr01", light, &overrides);
    let mut creatures: Vec<Struct> = ["MG_O1", "MG_O2", "MG_O3", "MG_O4"]
        .iter()
        .enumerate()
        .map(|(i, tag)| {
            creature_at(&r, "nw_bandit001", [12.0 + 4.0 * i as f32, 24.0, 0.0], 270.0, tag)
        })
        .collect();
    creatures.push(creature_at(&r, "nw_bandit001", [14.0, 26.5, 0.0], 270.0, "MG_R1"));
    creatures.push(creature_at(&r, "nw_bandit001", [26.0, 26.5, 0.0], 270.0, "MG_R2"));
    r.git.root.set("Creature List", Value::List(creatures));
    let body = format!("{INVISIBLE}\n    DelayCommand(2.0, Fire(area));");
    let helpers = format!(
        r#"
void At(object area, float x, int row)
{{
    ApplyEffectAtLocation(DURATION_TYPE_INSTANT, EffectVisualEffect(row), Location(area, Vector(x, 29.5, 0.0), 0.0));
}}
void On(string tag, int row, int how)
{{
    ApplyEffectToObject(how, EffectVisualEffect(row), GetObjectByTag(tag));
}}
void Rid(string tag)
{{
    object o = GetObjectByTag(tag);
    effect e = GetFirstEffect(o);
    while (GetIsEffectValid(e)) {{
        if (GetEffectType(e) == EFFECT_TYPE_VISUALEFFECT) RemoveEffect(o, e);
        e = GetNextEffect(o);
    }}
    Log("MG_RID " + tag);
}}
void Fire(object area)
{{
    At(area, 12.0, 147);
    At(area, 16.0, {red});
    At(area, 20.0, {green});
    At(area, 24.0, {white});
    At(area, 28.0, {yellow});
    On("MG_O1", 147, DURATION_TYPE_INSTANT);
    On("MG_O2", {red}, DURATION_TYPE_INSTANT);
    On("MG_O3", {green}, DURATION_TYPE_INSTANT);
    On("MG_O4", {white}, DURATION_TYPE_INSTANT);
    On("MG_R1", 147, DURATION_TYPE_PERMANENT);
    On("MG_R2", {noces}, DURATION_TYPE_PERMANENT);
    Log("MG_FIRE");
    DelayCommand(5.0, Rid("MG_R1"));
    DelayCommand(5.0, Rid("MG_R2"));
    DelayCommand(12.0, Fire(area));
}}
"#,
        red = first,
        green = first + 1,
        white = first + 2,
        yellow = first + 3,
        noces = first + 4,
    );
    r.save(
        &entry(&helpers, &super::readings::logged(&body), EFFECT_VIEW),
        &super::shadows::settings(),
    );
    let shots = common::client_screenshots(&r.dir, "MgScene", 50, Duration::from_millis(400));
    print_log(&r.dir);
    let shots =
        shots.unwrap_or_else(|| panic!("no pictures of the client (see {})", r.dir.display()));
    for (i, (t, img)) in shots.iter().enumerate() {
        let again = i > 0 && shots[i - 1].1.data == img.data;
        eprintln!(
            "client_{i}.png at {t:.1} s after the first{}",
            if again { " (again)" } else { "" }
        );
    }
}

/// How long a fired model stands after its impact, timed by a clock in
/// the picture, beside Moonglow's (after [`reading_fired_effect_lifetimes`],
/// whose times were the pictures', 0.48 s apart, many repeated). Every
/// 12 s from 2 s after the player enters, at locations (y = 28, west to
/// east): L1 the shield (147, x = 12), L2 a red stick with a 1 s impact
/// and a duration (15.5), L3 a green one with a 2.5 s impact (19), L4 a
/// row of two models (22.5): a yellow stick with only a 1 s impact on
/// the ground and a white one with only a duration on the impact node;
/// and the clock (26): a blue stick 1 m high fired there too, whose 12 s
/// impact slides it from x = 24 to 28, 1/3 m a second, so a picture shows
/// how long since they were fired. Sixty pictures 0.3 s apart. Moonglow's
/// pictures of the same 2 and 4.5 s after they are fired (4 s when the
/// prediction was written).
///
/// Predicted before the run (2026-11-28): "L1, L2 and L4's yellow stand
/// about 3 s held after their impacts (between 2.6 and 3.4 s, from batches
/// 7 and 8) and go; L3 the same after its 2.5 s. L4's white stays (a
/// model with no impact at a location), and its yellow stands as L2 does,
/// the white not keeping it. Moonglow's at 2 s: the red and yellow
/// sticks raised and held, the green still rising, the shield's mesh with
/// its particles in two still spots; at 4 s: the same, the green raised."
///
/// Seen (2026-11-28, 89.8193.37; `eng-logs` m4/b9 and m4/b10, two runs of
/// two rounds): the clock slid 17.4 px a second, within a pixel of a
/// line, so each picture not repeated tells the time since firing to
/// about 0.05 s. The shield was last seen 3.1 to 3.8 s after it was fired
/// and gone by 4.1 to 4.3 s; the clock fired 12 s before, held at its
/// end, gone 2.3 to 3.3 s after its 12 s impact. Together: each stands
/// held 2.9 to 3.0 s after its impact, whatever the impact's length (the
/// prediction's 3 s held). The sticks rose above the picture's top, so
/// they time nothing here. L4: only its white stick was drawn, never the
/// yellow one on the ground (the prediction was wrong: a row of two
/// models at a location drew the impact node's alone, one model a
/// location: [`reading_effect_model_pairs`]).
/// Moonglow (its hold set to 3 s from this reading): at 2 s the shield's
/// mesh with its particles in two still spots, red and yellow raised,
/// green rising, as the client's; at 4.5 s the shield, red and yellow
/// gone, green held, white and the clock on. It drew L4's yellow too
/// until [`reading_effect_model_pairs`].
#[test]
#[ignore]
fn reading_fired_effect_clock() {
    let _ = mg_testkit::oracle_tool!("nwn_script_comp");
    let root = mg_testkit::nwn_root().expect("the game");
    let base = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let rows: [(&str, Cells); 4] = [
        ("MG_RED", &[("Imp_Root_M_Node", "mgf_red"), ("Type_FD", "D")]),
        ("MG_GREEN", &[("Imp_Root_M_Node", "mgf_green"), ("Type_FD", "D")]),
        (
            "MG_TWO",
            &[
                ("Imp_Root_M_Node", "mgf_yellow"),
                ("Imp_Impact_Node", "mgf_white"),
                ("Type_FD", "D"),
            ],
        ),
        ("MG_CLOCK", &[("Imp_Root_M_Node", "mgf_clock"), ("Type_FD", "D")]),
    ];
    let (table, first) = effects_with(&base, &rows);
    let clock = stick_keyed(
        "mgf_clock",
        "mgblue",
        1.0,
        &[("impact", 12.0, "  positionkey 2\n    0 -2 0 0\n    12 2 0 0\n".into())],
    );
    let mut overrides: Vec<(String, Vec<u8>)> =
        size_sticks().into_iter().filter(|(n, _)| n.ends_with(".tga")).collect();
    overrides.extend([
        ("mgf_red.mdl".to_owned(), stick_phased("mgf_red", "mgred", Some(1.0), true, None).into()),
        (
            "mgf_green.mdl".to_owned(),
            stick_phased("mgf_green", "mggreen", Some(2.5), true, None).into(),
        ),
        ("mgf_white.mdl".to_owned(), stick_phased("mgf_white", "mgwhite", None, true, None).into()),
        (
            "mgf_yellow.mdl".to_owned(),
            stick_phased("mgf_yellow", "mgyellow", Some(1.0), false, None).into(),
        ),
        ("mgf_clock.mdl".to_owned(), clock.into_bytes()),
        ("visualeffects.2da".to_owned(), table.into_bytes()),
    ]);
    let overrides: Vec<(&str, Vec<u8>)> =
        overrides.iter().map(|(n, d)| (n.as_str(), d.clone())).collect();
    let light = Lighting { ambient: 0x404040, diffuse: 0x707070, main_light: 0, only_tile: None };
    let mut r = Reading::new("fired_effect_clock", "ttr01", light, &overrides);
    let body = format!("{INVISIBLE}\n    DelayCommand(2.0, Fire(area));");
    let helpers = format!(
        r#"
void At(object area, float x, int row)
{{
    ApplyEffectAtLocation(DURATION_TYPE_INSTANT, EffectVisualEffect(row), Location(area, Vector(x, 28.0, 0.0), 0.0));
}}
void Fire(object area)
{{
    At(area, 12.0, 147);
    At(area, 15.5, {red});
    At(area, 19.0, {green});
    At(area, 22.5, {two});
    At(area, 26.0, {clock});
    Log("MG_FIRE");
    DelayCommand(12.0, Fire(area));
}}
"#,
        red = first,
        green = first + 1,
        two = first + 2,
        clock = first + 3,
    );
    let (are, git) = (r.are.clone(), r.git.clone());
    r.save(
        &entry(&helpers, &super::readings::logged(&body), EFFECT_VIEW),
        &super::shadows::settings(),
    );
    let shots = common::client_screenshots(&r.dir, "MgScene", 60, Duration::from_millis(300));
    print_log(&r.dir);
    let shots =
        shots.unwrap_or_else(|| panic!("no pictures of the client (see {})", r.dir.display()));
    for (i, (t, img)) in shots.iter().enumerate() {
        let again = i > 0 && shots[i - 1].1.data == img.data;
        eprintln!(
            "client_{i}.png at {t:.2} s after the first{}",
            if again { " (again)" } else { "" }
        );
    }
    let at: Vec<(Vec3, u32)> = [(12.0, 147), (15.5, first), (19.0, first + 1), (22.5, first + 2)]
        .into_iter()
        .chain([(26.0, first + 3)])
        .map(|(x, row)| (Vec3::new(x, 28.0, 0.0), row))
        .collect();
    let last = &shots.last().unwrap().1;
    moonglow_effects(&r.dir, &are, &git, last, &[], &at, 2.0, "moonglow_fired_2s");
    moonglow_effects(&r.dir, &are, &git, last, &[], &at, 4.5, "moonglow_fired_4_5s");
}

/// A mesh's position keys: (time, east, up).
type Keys<'a> = &'a [(f32, f32, f32)];

/// A stick `height` high, `dx` east of its model's origin, of the texture
/// `texture`, with the animations `anims` (name, length, and its mesh's
/// keys as (time, east, up), east measured from `dx`): [`stick_keyed`]
/// with its place kept in the keys.
fn stick_moving(
    name: &str,
    texture: &str,
    dx: f32,
    height: f32,
    anims: &[(&str, f32, Keys)],
) -> String {
    let anims: String = anims
        .iter()
        .map(|(a, length, keys)| {
            let lines: String =
                keys.iter().map(|(t, x, z)| format!("    {t} {} 0 {z}\n", dx + x)).collect();
            format!(
                "newanim {a} {name}\n  length {length}\n  transtime 0\n  animroot {name}\n\
                 node dummy {name}\n  parent NULL\nendnode\n\
                 node trimesh {name}_box\n  parent {name}\n  positionkey {}\n{lines}endnode\n\
                 doneanim {a} {name}\n",
                keys.len()
            )
        })
        .collect();
    stick_playing(name, texture, dx, height, &[]).replacen(
        &format!("donemodel {name}\n"),
        &format!("{anims}donemodel {name}\n"),
        1,
    )
}

/// Which models of a row of two or three the client draws when it is
/// fired at a location (after [`reading_fired_effect_clock`], whose row
/// of two drew one stick of two in one place, the other's top out of the
/// picture), and how long a duration row's model with no `impact` stands
/// on an object as `DURATION_TYPE_INSTANT`. Sticks 0.6 m high, each
/// column's in its own place: the ground's (`Imp_Root_M_Node`) 0.4 m
/// west, the impact node's (`Imp_Impact_Node`) at the origin, the head's
/// (`Imp_HeadCon_Node`) 0.4 m east. A stick with only a 1 s `impact`
/// rises 0.5 m in it (yellow on the ground, red on the impact node, blue
/// on the head); one with only a `duration` of 1 s stands still (white,
/// cyan on the head). Every 12 s from 2 s after the player enters, as
/// `DURATION_TYPE_INSTANT`, at locations (y = 21.5, x = 12.5 to 27.2,
/// 2.1 m apart, west to east): A1 ground fired, impact lasting (the clock
/// reading's row of two, set apart); A2 ground lasting, impact fired; A3
/// both fired; A4 both lasting; A5 head and ground fired; A6 head and
/// impact fired; A7 all three fired; A8 head lasting, ground fired; and
/// the clock (magenta, at (20, 23.5): its 12 s impact slides it 4 m east).
/// On bandits (y = 26, facing the camera): O1 A1's row as instant; O2 a
/// row whose ground stick (orange) has only a `duration` of 2.5 s that
/// slides it 1 m east, as instant; O3 the same with a `duration` of 0.5 s
/// (green), as instant; O4 A1's row as `DURATION_TYPE_PERMANENT`, given
/// once. Seventy pictures 0.3 s apart.
///
/// Predicted before the run (2026-11-28): "At the locations every fired
/// stick rises and stands 3 s held, and every lasting one stays, the
/// clock reading's one stick of two being one hidden in the other: A1 to
/// A8 draw all their sticks, the head's at the ground as the others are
/// (a location has no head). O1 both; O2 its orange stick slides once
/// over 2.5 s, stands 3 s at the end and goes (5.5 s); O3 its green one
/// 3.5 s; O4 both, kept, the white one still there a round later."
///
/// Seen (2026-11-28, 89.8193.37; `eng-logs` def-e/out, the second round,
/// fired between pictures 17 and 18, 0.4 s apart): each location drew one
/// stick of its row, whatever each plays: A1 the impact node's white
/// (lasting), A2 and A3 the impact node's red, A4 the impact node's white
/// (none on the ground), A5 to A7 the head's blue, A8 the head's cyan
/// (lasting); a head's stick stood at the location's ground as the others
/// do. So a location takes the head's model, else the impact node's,
/// else the ground's, and the clock reading's row of two was that, not
/// one stick hidden in the other. The fired ones stood their impact and
/// held, gone between pictures 26 and 27 (3.6 to 4.4 s), the lasting ones
/// stayed. O1 drew both sticks (an object takes every hook's model), gone
/// with the others; O4 both, kept. O2's and O3's sticks never slid: they
/// stood still where their `duration` starts and went with O1's, 3.6 to
/// 4.4 s, whatever the duration's length (2.5 or 0.5 s): a fired model
/// with no `impact` plays nothing and stands as long as one with a 1 s
/// impact. The prediction was wrong for the locations and for O2 and O3.
/// Moonglow (`moonglow_pairs_*`, since the reading): one stick a
/// location, O2 and O3 still at 2 s and gone with O1 by 4.5 s, as the
/// client's.
#[test]
#[ignore]
fn reading_effect_model_pairs() {
    let _ = mg_testkit::oracle_tool!("nwn_script_comp");
    let root = mg_testkit::nwn_root().expect("the game");
    let base = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    const ROOT: &str = "Imp_Root_M_Node";
    const IMPACT: &str = "Imp_Impact_Node";
    const HEAD: &str = "Imp_HeadCon_Node";
    let rows: [(&str, Cells); 12] = [
        ("MG_A1", &[(ROOT, "mgp_ri"), (IMPACT, "mgp_id"), ("Type_FD", "D")]),
        ("MG_A2", &[(ROOT, "mgp_rd"), (IMPACT, "mgp_ii"), ("Type_FD", "D")]),
        ("MG_A3", &[(ROOT, "mgp_ri"), (IMPACT, "mgp_ii"), ("Type_FD", "D")]),
        ("MG_A4", &[(ROOT, "mgp_rd"), (IMPACT, "mgp_id"), ("Type_FD", "D")]),
        ("MG_A5", &[(HEAD, "mgp_hi"), (ROOT, "mgp_ri"), ("Type_FD", "D")]),
        ("MG_A6", &[(HEAD, "mgp_hi"), (IMPACT, "mgp_ii"), ("Type_FD", "D")]),
        ("MG_A7", &[(HEAD, "mgp_hi"), (ROOT, "mgp_ri"), (IMPACT, "mgp_ii"), ("Type_FD", "D")]),
        ("MG_A8", &[(HEAD, "mgp_hd"), (ROOT, "mgp_ri"), ("Type_FD", "D")]),
        ("MG_CLOCK", &[(ROOT, "mgp_clock"), ("Type_FD", "D")]),
        ("MG_SLOW", &[(ROOT, "mgp_slow"), ("Type_FD", "D")]),
        ("MG_QUICK", &[(ROOT, "mgp_quick"), ("Type_FD", "D")]),
        ("MG_A1K", &[(ROOT, "mgp_ri"), (IMPACT, "mgp_id"), ("Type_FD", "D")]),
    ];
    let (table, first) = effects_with(&base, &rows);
    let rise: Keys = &[(0.0, 0.0, 0.0), (1.0, 0.0, 0.5)];
    let still: Keys = &[(0.0, 0.0, 0.0), (1.0, 0.0, 0.0)];
    // (Name, texture, east, the animation, its length and keys.)
    type Stick<'a> = (&'a str, &'a str, f32, &'a str, f32, Keys<'a>);
    let (h, sticks): (f32, [Stick; 9]) = (
        0.6,
        [
            ("mgp_ri", "mgyellow", -0.4, "impact", 1.0, rise),
            ("mgp_rd", "mgwhite", -0.4, "duration", 1.0, still),
            ("mgp_ii", "mgred", 0.0, "impact", 1.0, rise),
            ("mgp_id", "mgwhite", 0.0, "duration", 1.0, still),
            ("mgp_hi", "mgblue", 0.4, "impact", 1.0, rise),
            ("mgp_hd", "mgcyan", 0.4, "duration", 1.0, still),
            ("mgp_clock", "mgmagenta", -2.0, "impact", 12.0, &[(0.0, 0.0, 0.0), (12.0, 4.0, 0.0)]),
            ("mgp_slow", "mgorange", -0.5, "duration", 2.5, &[(0.0, 0.0, 0.0), (2.5, 1.0, 0.0)]),
            ("mgp_quick", "mggreen", -0.5, "duration", 0.5, &[(0.0, 0.0, 0.0), (0.5, 1.0, 0.0)]),
        ],
    );
    let mut overrides: Vec<(String, Vec<u8>)> =
        size_sticks().into_iter().filter(|(n, _)| n.ends_with(".tga")).collect();
    overrides.push(("mgcyan.tga".to_owned(), solid_tga([40, 220, 230])));
    overrides.push(("mgorange.tga".to_owned(), solid_tga([250, 140, 20])));
    for (name, texture, dx, anim, length, keys) in sticks {
        let model = stick_moving(name, texture, dx, h, &[(anim, length, keys)]);
        overrides.push((format!("{name}.mdl"), model.into_bytes()));
    }
    overrides.push(("visualeffects.2da".to_owned(), table.into_bytes()));
    let overrides: Vec<(&str, Vec<u8>)> =
        overrides.iter().map(|(n, d)| (n.as_str(), d.clone())).collect();
    let light = Lighting { ambient: 0x404040, diffuse: 0x707070, main_light: 0, only_tile: None };
    let mut r = Reading::new("effect_model_pairs", "ttr01", light, &overrides);
    let bandits: [(&str, f32); 4] =
        [("MG_O1", 13.0), ("MG_O2", 17.5), ("MG_O3", 22.0), ("MG_O4", 26.5)];
    let creatures: Vec<Struct> = bandits
        .iter()
        .map(|(tag, x)| creature_at(&r, "nw_bandit001", [*x, 26.0, 0.0], 270.0, tag))
        .collect();
    r.git.root.set("Creature List", Value::List(creatures));
    let body = format!(
        "{INVISIBLE}\n    DelayCommand(2.0, Fire(area));\n    \
         DelayCommand(2.0, On(\"MG_O4\", {kept}, DURATION_TYPE_PERMANENT));",
        kept = first + 11
    );
    let helpers = format!(
        r#"
void At(object area, float x, float y, int row)
{{
    ApplyEffectAtLocation(DURATION_TYPE_INSTANT, EffectVisualEffect(row), Location(area, Vector(x, y, 0.0), 0.0));
}}
void On(string tag, int row, int how)
{{
    ApplyEffectToObject(how, EffectVisualEffect(row), GetObjectByTag(tag));
}}
void Fire(object area)
{{
    int i;
    for (i = 0; i < 8; i++) At(area, 12.5 + 2.1 * IntToFloat(i), 21.5, {first} + i);
    At(area, 20.0, 23.5, {clock});
    On("MG_O1", {first}, DURATION_TYPE_INSTANT);
    On("MG_O2", {slow}, DURATION_TYPE_INSTANT);
    On("MG_O3", {quick}, DURATION_TYPE_INSTANT);
    Log("MG_FIRE");
    DelayCommand(12.0, Fire(area));
}}
"#,
        clock = first + 8,
        slow = first + 9,
        quick = first + 10,
    );
    let (are, git) = (r.are.clone(), r.git.clone());
    r.save(
        &entry(&helpers, &super::readings::logged(&body), EFFECT_VIEW),
        &super::shadows::settings(),
    );
    let shots = common::client_screenshots(&r.dir, "MgScene", 70, Duration::from_millis(300));
    print_log(&r.dir);
    let shots =
        shots.unwrap_or_else(|| panic!("no pictures of the client (see {})", r.dir.display()));
    for (i, (t, img)) in shots.iter().enumerate() {
        let again = i > 0 && shots[i - 1].1.data == img.data;
        eprintln!(
            "client_{i}.png at {t:.2} s after the first{}",
            if again { " (again)" } else { "" }
        );
    }
    let at: Vec<(Vec3, u32)> = (0..8)
        .map(|i| (Vec3::new(12.5 + 2.1 * i as f32, 21.5, 0.0), first + i))
        .chain([(Vec3::new(20.0, 23.5, 0.0), first + 8)])
        .collect();
    let (instant, lasting) = (mg_area::EffectDuration::Instant, mg_area::EffectDuration::Lasting);
    let on = [
        ("MG_O1", first, instant),
        ("MG_O2", first + 9, instant),
        ("MG_O3", first + 10, instant),
        ("MG_O4", first + 11, lasting),
    ];
    let last = &shots.last().unwrap().1;
    moonglow_effects(&r.dir, &are, &git, last, &on, &at, 2.0, "moonglow_pairs_2s");
    moonglow_effects(&r.dir, &are, &git, last, &on, &at, 4.5, "moonglow_pairs_4_5s");
}
