//! The example plugin `tile-magic`, in the engine: what its commands
//! write, compiled by Moonglow and run in the headless server, puts the
//! tile's effect on each carrier with a row and on none without, on the
//! area's first entry and not again on a second. (What a client draws of
//! it is not tested here.)

use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use mg_core::{Codepage, ResRef, ResType};
use mg_edit::{Command, Workspace};
use mg_module::ModuleLocation;
use mg_module::new::{AreaSpec, add_area, new_module};
use mg_plugin::{Answer, Input, Plugin, Question, Selected, Selection};
use mg_resman::{GameInstall, ResKey};
use mg_rules::GameData;
use mg_schema::{StructExt, ifo};
use mg_testkit::engine::{run_server, server_binary};
use mg_testkit::{corpus, scratch_dir};

/// Two entries of the area, its OnEnter `tm_spawn`; the effects counted
/// after each, on every carrier in turn and by their row.
const PROBE: &str = r#"
void Report(string when)
{
    int n = 0;
    object o = GetObjectByTag("tile_magic", n);
    while (GetIsObjectValid(o))
    {
        string s = "";
        effect e = GetFirstEffect(o);
        while (GetIsEffectValid(e))
        {
            if (GetEffectType(e) == EFFECT_TYPE_VISUALEFFECT)
                s += " " + IntToString(GetEffectInteger(e, 0))
                    + (GetEffectDurationType(e) == DURATION_TYPE_PERMANENT ? "p" : "t");
            e = GetNextEffect(o);
        }
        WriteTimestampedLogEntry("MG_TM " + when + " " + IntToString(FloatToInt(GetPosition(o).x)) + ":" + s);
        n++;
        o = GetObjectByTag("tile_magic", n);
    }
}

void Enter(string tag)
{
    object area = GetFirstArea();
    location l = Location(area, Vector(5.0, 5.0, 0.0), 0.0);
    object o = CreateObject(OBJECT_TYPE_CREATURE, "nw_commale", l, FALSE, tag);
    WriteTimestampedLogEntry("MG_TM made " + tag + " " + IntToString(GetIsObjectValid(o)));
}

void main()
{
    Report("before");
    DelayCommand(0.5, Enter("one"));
    DelayCommand(2.0, Report("first"));
    DelayCommand(2.5, Enter("two"));
    DelayCommand(4.0, Report("second"));
    DelayCommand(4.5, WriteTimestampedLogEntry("MG_DONE"));
}
"#;

struct Answers(std::collections::BTreeMap<String, serde_json::Value>);

impl mg_plugin::Host for Answers {
    fn log(&self, _: mg_plugin::Level, text: &str) {
        eprintln!("{text}");
    }

    fn ask(&self, question: &Question) -> Option<Answer> {
        match question {
            Question::Form { .. } => Some(Answer::Values(self.0.clone())),
            _ => None,
        }
    }
}

#[test]
fn tile_magic_s_script_puts_each_tile_on_once() {
    let root = corpus!();
    if server_binary(&root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return;
    }
    let game = Arc::new(GameData::open(&GameInstall::new(&root, None, "en")).unwrap());
    let plugin = Path::new(env!("CARGO_MANIFEST_DIR"));
    let plugin = Plugin::load(&plugin.join("../../docs/plugins/examples/tile-magic")).unwrap();
    // A tile with a row, and one of its tileset without.
    let fx = mg_preview::vfx::table(&game);
    let of = |model: &str| {
        let mut rows = fx.iter();
        rows.position(|e| e.root_for(2).is_some_and(|m| m.eq_ignore_ascii_case(model)))
    };
    let (set, with, row) = (fx.iter())
        .find_map(|e| {
            let model = e.root_for(2)?.to_ascii_lowercase();
            let set = model.split_once('_')?.0.to_string();
            let key = ResKey::parse(&set, ResType::SET)?;
            let text = game.resman.get(&key).ok()?.into_owned();
            let tiles = mg_set::Tileset::parse(&text, Codepage::WINDOWS_1252).ok()?.tiles;
            let tile = tiles.iter().position(|t| t.model.eq_ignore_ascii_case(&model))?;
            Some((set, tile, e.row))
        })
        .expect("a tile with a row");
    let text = game.resman.get(&ResKey::parse(&set, ResType::SET).unwrap()).unwrap().into_owned();
    let tiles = mg_set::Tileset::parse(&text, Codepage::WINDOWS_1252).unwrap().tiles;
    let without = tiles.iter().position(|t| of(&t.model).is_none()).expect("a tile with no row");
    eprintln!("{set}: tile {with} is row {row}, tile {without} has none");

    let dir = scratch_dir("engine_tile_magic");
    let mut rng = fastrand::Rng::with_seed(7);
    let mut m = new_module(&game, "Tile Magic", &mut rng).unwrap();
    let r = |s: &str| ResRef::from_str(s).unwrap();
    let spec = AreaSpec { name: "Glade".into(), tileset: r("ttr01"), width: 3, height: 3 };
    let area = add_area(&mut m, &game, &spec, &mut rng).unwrap();
    let mut ws = Workspace::new(m);
    let mut run = |id: &str, cells: &[usize], tile: usize| {
        let selected = cells.iter().map(|&index| Selected::Tile { area, index }).collect();
        let selection = Selection { selected, ..Selection::default() };
        let input = Input { selection, ..Input::new(ws.snapshot().unwrap(), Some(game.clone())) };
        let given: [(&str, serde_json::Value); 4] = [
            ("tileset", set.as_str().into()),
            ("tile", tile.into()),
            ("scale", 2.into()),
            ("height", 1.into()),
        ];
        let host = Answers(given.map(|(id, v)| (id.to_string(), v)).into());
        let outcome = mg_plugin::run_command(&plugin, id, input, Rc::new(host)).unwrap();
        ws.apply(Command::new(outcome.label, outcome.edits)).unwrap();
    };
    run("add", &[0, 4], with);
    run("add", &[8], without);
    run("write-script", &[], 0);
    ws.flush().unwrap();
    let mut m = ws.snapshot().unwrap();
    // The OnEnter, which the plugin leaves to the builder.
    let are = ResKey::new(area, ResType::ARE);
    let mut g = m.gff(&are).unwrap().unwrap();
    assert!(g.root.resref("OnEnter").is_none_or(|r| r.is_empty()), "the plugin set it");
    g.root.set("OnEnter", mg_gff::Value::ResRef(b"tm_spawn".to_vec()));
    m.set_gff(are, &g).unwrap();
    let spawn = m.get(&ResKey::parse("tm_spawn", ResType::NSS).unwrap()).unwrap().to_vec();
    for (name, source) in [("tm_spawn", spawn), ("mg_probe", PROBE.as_bytes().to_vec())] {
        let mut c = mg_script::Compiler::new(|n: &str, t: ResType| {
            if t == ResType::NSS && n == name {
                return Some(source.clone());
            }
            ResKey::parse(n, t).and_then(|k| game.resman.get(&k).ok()).map(|d| d.into_owned())
        });
        let out = c.compile(name).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(out.warnings.is_empty(), "{name}: {:?}", out.warnings);
        m.set(ResKey::parse(name, ResType::NCS).unwrap(), out.ncs);
    }
    let mut info = m.info().unwrap();
    info.root.write(&ifo::MOD_ON_MOD_LOAD, r("mg_probe"));
    m.set_info(&info).unwrap();
    let user = dir.join("user");
    m.save_as(&ModuleLocation::Archive(user.join("modules/mg_tilemagic.mod"))).unwrap();
    let run =
        run_server(&root, &user, "mg_tilemagic", "MG_DONE", Duration::from_secs(120)).unwrap();
    assert!(run.finished, "the server did not finish:\n{}", run.log);
    let got = run.values("MG_TM");
    let on = format!(" {row}p");
    let each = |when: &str| {
        let (a, b) = if when == "before" { ("", "") } else { (on.as_str(), on.as_str()) };
        [format!("{when} 15:{b}"), format!("{when} 25:"), format!("{when} 5:{a}")]
    };
    let mut want = each("before").to_vec();
    want.push("made one 1".into());
    want.extend(each("first"));
    want.push("made two 1".into());
    want.extend(each("second"));
    // (By where each carrier is: the order of a tag's objects is the engine's.)
    let mut got: Vec<&str> = got.iter().map(|s| s.trim_end()).collect();
    [0..3, 4..7, 8..11].into_iter().for_each(|r| got[r].sort_unstable());
    assert_eq!(got, want, "the engine reported:\n{}", got.join("\n"));
}
