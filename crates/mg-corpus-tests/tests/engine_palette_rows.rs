//! Colors past 175 (the last row of the game's `pal_*`) as the engine
//! reads, keeps and writes them: a blueprint's, a script's
//! (`CopyItemAndModify`, `SetColor`) and those of an object taken through
//! JSON. What is drawn, the server can't say (findings.md: the client).

use std::time::Duration;

use mg_core::ResType;
use mg_gff::{Gff, Value};
use mg_resman::{GameInstall, ResKey};
use mg_rules::GameData;
use mg_testkit::engine::{run_server, server_binary};
use mg_testkit::{corpus, oracle_tool, scratch_dir};

use crate::common;
use common::probe_module;

/// The armor's colors, in the order of their indices.
const CHANNELS: [&str; 6] =
    ["Leather1Color", "Leather2Color", "Cloth1Color", "Cloth2Color", "Metal1Color", "Metal2Color"];

/// A creature's, in the order of `COLOR_CHANNEL_*`.
const BODY: [&str; 4] = ["Color_Skin", "Color_Hair", "Color_Tattoo1", "Color_Tattoo2"];

/// The blueprints' values: the list's last, the next, between, and both
/// ends of the byte's last three.
const VALUES: [u8; 6] = [0, 175, 176, 200, 254, 255];

const PROBE: &str = r#"
void Log(string s) { WriteTimestampedLogEntry(s); }
string Field(json j, string s) { return JsonDump(JsonObjectGet(JsonObjectGet(j, s), "value")); }

// The armor's six colors, then the torso's own cloth 1.
int TorsoCloth1()
{
    return ITEM_APPR_ARMOR_NUM_COLORS + ITEM_APPR_ARMOR_MODEL_TORSO * ITEM_APPR_ARMOR_NUM_COLORS
        + ITEM_APPR_ARMOR_COLOR_CLOTH1;
}
string Armor(object o)
{
    string s = IntToString(GetIsObjectValid(o));
    int k;
    for (k = 0; k < 6; k++) s += " " + IntToString(GetItemAppearance(o, ITEM_APPR_TYPE_ARMOR_COLOR, k));
    return s + " " + IntToString(GetItemAppearance(o, ITEM_APPR_TYPE_ARMOR_COLOR, TorsoCloth1()));
}
string Body(object o)
{
    string s = IntToString(GetIsObjectValid(o));
    int k;
    for (k = 0; k < 4; k++) s += " " + IntToString(GetColor(o, k));
    return s;
}
string ArmorJson(json j)
{
    return Field(j, "Leather1Color") + " " + Field(j, "Leather2Color") + " " + Field(j, "Cloth1Color")
        + " " + Field(j, "Cloth2Color") + " " + Field(j, "Metal1Color") + " " + Field(j, "Metal2Color")
        + " " + Field(j, "APart_7_Col_2");
}
string BodyJson(json j)
{
    return Field(j, "Color_Skin") + " " + Field(j, "Color_Hair") + " " + Field(j, "Color_Tattoo1")
        + " " + Field(j, "Color_Tattoo2");
}

// A script's color, the armor's leather 1 or the torso's own cloth 1: the
// copy, and what it writes.
void Modify(object o, string sWhat, int nIndex, int nColor)
{
    object c = CopyItemAndModify(o, ITEM_APPR_TYPE_ARMOR_COLOR, nIndex, nColor, TRUE);
    Log("MG_MODIFY " + sWhat + " " + IntToString(nColor) + ": " + Armor(c) + " | "
        + ArmorJson(ObjectToJson(c)));
}
void Set(object o, int nChannel, int nColor)
{
    SetColor(o, nChannel, nColor);
    Log("MG_SET " + IntToString(nChannel) + " " + IntToString(nColor) + ": "
        + IntToString(GetColor(o, nChannel)));
}

void main()
{
    location l = GetStartingLocation();
    string sValues = "0 175 176 200 254 255 -1 256 ";
    int n;
    for (n = 0; n < 6; n++)
    {
        object o = CreateObject(OBJECT_TYPE_ITEM, "mg_rows" + IntToString(n), l);
        json j = ObjectToJson(o);
        Log("MG_ITEM " + IntToString(n) + ": " + Armor(o) + " | " + ArmorJson(j));
        Log("MG_ITEMBACK " + IntToString(n) + ": " + Armor(JsonToObject(j, l)));
        object c = CreateObject(OBJECT_TYPE_CREATURE, "mg_body" + IntToString(n), l);
        j = ObjectToJson(c);
        Log("MG_BODY " + IntToString(n) + ": " + Body(c) + " | " + BodyJson(j));
        Log("MG_BODYBACK " + IntToString(n) + ": " + Body(JsonToObject(j, l)));
    }
    // (From 0, so that a color refused shows; SetColor from 200.)
    object o = CreateObject(OBJECT_TYPE_ITEM, "mg_rows0", l);
    object c = CreateObject(OBJECT_TYPE_CREATURE, "mg_body3", l);
    int nAt = FindSubString(sValues, " ");
    while (nAt > 0)
    {
        int nColor = StringToInt(GetStringLeft(sValues, nAt));
        sValues = GetSubString(sValues, nAt + 1, 99);
        Modify(o, "armor", ITEM_APPR_ARMOR_COLOR_LEATHER1, nColor);
        Modify(o, "part", TorsoCloth1(), nColor);
        for (n = 0; n < 4; n++) Set(c, n, nColor);
        nAt = FindSubString(sValues, " ");
    }
    Log("MG_DONE");
}
"#;

/// With the game's own palettes, of 176 rows: a game update that changes
/// what a script's colors go to shows here.
#[test]
fn colors_past_175_in_the_engine() {
    let root = corpus!();
    if server_binary(&root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return;
    }
    let _ = oracle_tool!("nwn_script_comp");
    let gd = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let mut extra = Vec::new();
    for (n, v) in VALUES.into_iter().enumerate() {
        for (from, to, t, labels) in [
            ("nw_aarcl001", "mg_rows", ResType::UTI, &CHANNELS[..]),
            ("nw_bandit001", "mg_body", ResType::UTC, &BODY[..]),
        ] {
            let data = gd.resman.get(&ResKey::parse(from, t).unwrap()).unwrap();
            let mut gff = Gff::read(&data).unwrap();
            let name = format!("{to}{n}");
            gff.root.set("TemplateResRef", Value::ResRef(name.as_bytes().to_vec()));
            for label in labels {
                gff.root.set(label, Value::Byte(v));
            }
            if t == ResType::UTI {
                gff.root.set("APart_7_Col_2", Value::Byte(v));
            }
            extra.push((ResKey::parse(&name, t).unwrap(), gff.to_bytes().unwrap()));
        }
    }
    let dir = scratch_dir("engine_palette_rows");
    probe_module(&root, &dir, "mg_rows_probe", PROBE, &[], &extra);
    let run = run_server(&root, &dir, "mg_rows_probe", "MG_DONE", Duration::from_secs(60)).unwrap();
    assert!(
        run.finished,
        "server did not finish; log tail:\n{}",
        &run.log[run.log.len().saturating_sub(3000)..]
    );
    // The game's own palettes.
    for name in mg_image::plt::PALETTES {
        let data = gd.resman.get(&ResKey::parse(name, ResType::TGA).unwrap()).unwrap();
        let rows = mg_image::read(ResType::TGA, &data).unwrap().to_rgba().height;
        assert_eq!(rows, 176, "the game's {name} has another number of rows");
    }
    let stock = "with the game's own palettes (176 rows)";
    let all = |n: u8| vec![n.to_string(); 6].join(" ");
    let body = |n: u8| vec![n.to_string(); 4].join(" ");
    // Blueprints: read, written and read back as they are, but that a
    // part's 255 is none and written as no field.
    for (n, v) in VALUES.into_iter().enumerate() {
        let part = if v == 255 { "null".into() } else { v.to_string() };
        for (tag, want) in [
            ("MG_ITEM", format!("1 {} {v} | {} {part}", all(v), all(v))),
            ("MG_ITEMBACK", format!("1 {} {v}", all(v))),
            ("MG_BODY", format!("1 {} | {}", body(v), body(v))),
            ("MG_BODYBACK", format!("1 {}", body(v))),
        ] {
            assert_eq!(run.values(&format!("{tag} {n}: ")), [want], "{tag} of {v} {stock}");
        }
    }
    // Scripts, on an armor of 0: the colors to 175 are taken, 176 and up
    // leave the copy as it was; 255 and -1 take a part's away, and -1 is 255
    // for the armor's.
    for (n, armor, part) in [
        (0, "0", "0"),
        (175, "175", "175"),
        (176, "0", "0"),
        (200, "0", "0"),
        (254, "0", "0"),
        (255, "0", "255"),
        (-1, "255", "255"),
        (256, "0", "0"),
    ] {
        let field = if part == "255" { "null" } else { part };
        for (what, want) in [
            ("armor", format!("1 {armor} 0 0 0 0 0 0 | {armor} 0 0 0 0 0 0")),
            ("part", format!("1 0 0 0 0 0 0 {part} | 0 0 0 0 0 0 {field}")),
        ] {
            let got = run.values(&format!("MG_MODIFY {what} {n}: "));
            assert_eq!(got, [want], "CopyItemAndModify, {what}, {n} {stock}");
        }
        // A creature's, one after another: 176 and up and -1 leave it.
        let set = if (0..=175).contains(&n) { n } else { 175 };
        for channel in 0..4 {
            let got = run.values(&format!("MG_SET {channel} {n}: "));
            assert_eq!(got, [set.to_string()], "SetColor, {channel}, {n} {stock}");
        }
    }
}
