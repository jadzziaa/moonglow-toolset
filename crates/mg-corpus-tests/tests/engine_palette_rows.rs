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

/// Two things are held, each known before: a part's color of 255 reads as
/// none (`engine_armor_colors`), and Moonglow's file is what the engine
/// reads, a color of 200 in it. The rest is written out to be read.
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
    let tags = ["MG_ITEM", "MG_ITEMBACK", "MG_BODY", "MG_BODYBACK", "MG_MODIFY", "MG_SET"];
    for tag in tags {
        for v in run.values(&format!("{tag} ")) {
            println!("{tag} {v}");
        }
    }
    let read = |tag: &str, n: usize| -> String {
        let all = run.values(&format!("{tag} {n}: "));
        assert_eq!(all.len(), 1, "{tag} {n}: {all:?}");
        all[0].split(" | ").next().unwrap().to_string()
    };
    // (VALUES[3] is 200, VALUES[5] 255.)
    assert_eq!(read("MG_ITEM", 3), "1 200 200 200 200 200 200 200");
    assert_eq!(read("MG_BODY", 3), "1 200 200 200 200");
    assert_eq!(read("MG_ITEM", 5).split(' ').next_back(), Some("255"));
}
