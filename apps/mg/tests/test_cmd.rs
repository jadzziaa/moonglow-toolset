//! `mg test`: a module's test scripts run in the game's server, in a copy
//! of the module; what they assert comes back as results.

use std::path::Path;

use serde_json::Value;

const MATH: &str = r#"#include "mg_test"
void main()
{
    Describe("math");
    AssertEqualInt(1 + 1, 2, "adds");
    AssertEqualInt(2 * 2, 5, "multiplies");
    AssertEqualFloat(0.5 + 0.25, 0.75, "halves");
    Describe("");
    AssertEqualString(GetStringUpperCase("mg"), "MG", "upper case");
    AssertValid(GetModule(), "the module");
    Assert(GetIsObjectValid(GetFirstArea()), "an area", "the module has none");
}
"#;
const OK: &str = "#include \"mg_test\"\nvoid main() { Pass(\"fine\"); }\n";
/// A test that stops inside its main(), at a division by nothing: what
/// ran it goes on, and it asserted nothing before.
const STOPS: &str = "#include \"mg_test\"\nvoid main()\n{\n    int nNone = \
                     GetLocalInt(GetModule(), \"mg_none\");\n    int nBad = 10 / nNone;\n    \
                     Pass(\"after\");\n}\n";
const ENDLESS: &str = "void main() { int n = 0; while (TRUE) { n++; } }\n";

fn mg(root: &Path, user: &Path, args: &[&str]) -> (bool, Value) {
    crate::json_out(crate::mg_on(root, Some(user)).args(["--json", "test"]).args(args))
}

#[test]
fn tests_run_in_the_server_and_report() {
    let root = mg_testkit::corpus!();
    if mg_serve::server_binary(&root).is_none() {
        return;
    }
    let _alone = mg_testkit::engine::timed_turn();
    let dir = mg_testkit::scratch_dir("mg-test");
    let user = dir.join("user");
    let tests = dir.join("tests");
    std::fs::create_dir_all(&user).unwrap();
    std::fs::create_dir_all(&tests).unwrap();
    std::fs::write(tests.join("test_math.nss"), MATH).unwrap();
    std::fs::write(tests.join("test_ok.nss"), OK).unwrap();
    std::fs::write(tests.join("test_endless.nss"), ENDLESS).unwrap();
    std::fs::write(tests.join("test_stops.nss"), STOPS).unwrap();
    let chess = dir.join("chess.mod");
    std::fs::copy(root.join("data/mod/Neverwinter Chess.mod"), &chess).unwrap();
    let before = std::fs::read(&chess).unwrap();
    let (c, t) = (chess.to_str().unwrap(), tests.to_str().unwrap());
    let (served, junit) = (dir.join("served"), dir.join("results.xml"));
    let common = ["--tests", t, "--dir", served.to_str().unwrap()];

    let all = [&[c, "--junit", junit.to_str().unwrap()][..], &common[..]].concat();
    let (ok, r) = mg(&root, &user, &all);
    assert!(!ok && r["ok"] == false && r["done"] == true, "{r}");
    assert_eq!(
        (&r["passed"], &r["failed"], &r["errors"]),
        (&6.into(), &1.into(), &2.into()),
        "{r}"
    );
    let of = |name: &str| {
        r["tests"].as_array().unwrap().iter().find(|t| t["script"] == name).unwrap().clone()
    };
    let math = of("test_math");
    let failed: Vec<&Value> =
        math["cases"].as_array().unwrap().iter().filter(|c| c["ok"] == false).collect();
    assert_eq!(failed[0]["name"], "math: multiplies");
    assert_eq!(failed[0]["detail"], "got 4, expected 5");
    assert_eq!(math["cases"][3]["name"], "upper case");
    let endless = of("test_endless");
    let why = endless["error"].as_str().unwrap();
    assert!(why.contains("TOO MANY INSTRUCTIONS"), "{why}");
    assert_eq!(of("test_ok")["passed"], 1);
    // One that stopped inside is an error, not a test that passed with
    // nothing asserted.
    let stops = of("test_stops");
    let why = stops["error"].as_str().unwrap_or_default();
    assert!(why.starts_with("did not run to its end"), "{stops}");
    assert_eq!(stops["passed"], 0);
    let xml = std::fs::read_to_string(&junit).unwrap();
    assert!(xml.contains("<failure message=\"got 4, expected 5\"/>"), "{xml}");
    // The module is as it was, and the player's folder got nothing.
    assert!(std::fs::read(&chess).unwrap() == before);
    assert_eq!(std::fs::read_dir(&user).unwrap().count(), 0);

    // Those asked for alone: all pass.
    let (ok, r) = mg(&root, &user, &[&[c, "--filter", "test_ok"][..], &common[..]].concat());
    assert!(ok && r["ok"] == true && r["passed"] == 1 && r["tests"].as_array().unwrap().len() == 1);

    // A test that does not compile: nothing is run.
    std::fs::write(tests.join("test_broken.nss"), "void main() { nothing here }\n").unwrap();
    let (ok, r) = mg(&root, &user, &[&[c][..], &common[..]].concat());
    assert!(!ok && r["compile_errors"].as_array().unwrap().len() == 1, "{r}");
    assert!(r["tests"].as_array().unwrap().is_empty());
}

/// A module's own script changed since it was compiled runs as it is
/// now, not as its older compiled script: the tests test the code as it
/// is. The run says so (the builder's module keeps its older compiled
/// script); after `mg compile`, nothing is said, and the script is
/// passed over (remembered, as `mg compile` and the window remember it).
#[test]
fn a_script_changed_since_it_was_compiled_runs_as_it_is_now() {
    use mg_core::ResType;
    use mg_resman::ResKey;
    let root = mg_testkit::corpus!();
    if mg_serve::server_binary(&root).is_none() {
        return;
    }
    let _alone = mg_testkit::engine::timed_turn();
    let dir = mg_testkit::scratch_dir("mg-test-changed");
    let (user, tests) = (dir.join("user"), dir.join("tests"));
    std::fs::create_dir_all(&user).unwrap();
    std::fs::create_dir_all(&tests).unwrap();
    let test = "#include \"mg_test\"\nvoid main()\n{\n    ExecuteScript(\"mg_value\", \
                GetModule());\n    AssertEqualInt(GetLocalInt(GetModule(), \"value\"), 2, \
                \"the value\");\n}\n";
    std::fs::write(tests.join("test_value.nss"), test).unwrap();
    let chess = dir.join("chess.mod");
    std::fs::copy(root.join("data/mod/Neverwinter Chess.mod"), &chess).unwrap();
    let value = ResKey::parse("mg_value", ResType::NSS).unwrap();
    let ncs = ResKey::parse("mg_value", ResType::NCS).unwrap();
    let set_value = |n: u32| {
        format!("void main() {{ SetLocalInt(GetModule(), \"value\", {n}); }}\n").into_bytes()
    };
    // Compiled setting 1, then changed to set 2 and not compiled.
    let mut m = mg_module::Module::open(&chess).unwrap();
    m.set(value, set_value(1));
    m.save().unwrap();
    let compile = crate::mg_on(&root, Some(user.as_ref()))
        .args(["compile", chess.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(compile.status.success(), "{}", String::from_utf8_lossy(&compile.stderr));
    let mut m = mg_module::Module::open(&chess).unwrap();
    let old = m.get(&ncs).expect("compiled").to_vec();
    m.set(value, set_value(2));
    m.save().unwrap();

    let (c, t, served) = (chess.to_str().unwrap(), tests.to_str().unwrap(), dir.join("served"));
    let args = [c, "--tests", t, "--dir", served.to_str().unwrap()];
    let notes = |r: &Value| -> String {
        let notes = r["notes"].as_array().cloned().unwrap_or_default();
        notes.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("\n")
    };
    let (ok, r) = mg(&root, &user, &args);
    assert!(ok && r["passed"] == 1, "the new code ran: {r}");
    assert!(
        notes(&r).contains("other than their source compiles to now")
            && notes(&r).contains("mg_value")
    );
    let m = mg_module::Module::open(&chess).unwrap();
    assert_eq!(m.get(&ncs).unwrap(), &old[..], "the builder's module is only read");

    // Compiled in the module: nothing said, and the test still passes.
    let compile = crate::mg_on(&root, Some(user.as_ref()))
        .arg("--json")
        .args(["compile", c])
        .output()
        .unwrap();
    let compiled: Value = serde_json::from_slice(&compile.stdout).unwrap();
    assert_eq!(compiled["scripts"], 1, "mg_value alone: {compiled}");
    let (ok, r) = mg(&root, &user, &args);
    assert!(ok && r["passed"] == 1, "{r}");
    assert!(!notes(&r).contains("other than their source"), "{r}");

    // A script of the module's that no longer compiles, with its compiled
    // script: the run goes on with that, and says so.
    let mut m = mg_module::Module::open(&chess).unwrap();
    m.set(value, b"void main() { no such thing }\n".to_vec());
    m.save().unwrap();
    let (ok, r) = mg(&root, &user, &args);
    assert!(ok && r["passed"] == 1 && r["compile_errors"] == serde_json::json!([]), "{r}");
    assert!(notes(&r).contains("mg_value.nss does not compile now"), "{r}");
}

/// `--driver none`: a module that runs its tests itself (its own script
/// at its load, which says when they are done) is run as it is.
#[test]
fn a_module_s_own_driver_runs_its_tests() {
    use mg_core::ResType;
    use mg_gff::Value as Field;
    use mg_resman::ResKey;
    let root = mg_testkit::corpus!();
    if mg_serve::server_binary(&root).is_none() {
        return;
    }
    let _alone = mg_testkit::engine::timed_turn();
    let dir = mg_testkit::scratch_dir("mg-test-own");
    let user = dir.join("user");
    std::fs::create_dir_all(&user).unwrap();
    let chess = dir.join("chess.mod");
    std::fs::copy(root.join("data/mod/Neverwinter Chess.mod"), &chess).unwrap();
    let mut m = mg_module::Module::open(&chess).unwrap();
    let script = |name: &str| ResKey::parse(name, ResType::NSS).unwrap();
    m.set(script("mg_test"), mg_module::testing::INCLUDE.as_bytes().to_vec());
    let own = "#include \"mg_test\"\nvoid main()\n{\n    Pass(\"its own\");\n    \
               Fail(\"its other\", \"not so\");\n    TestsDone();\n}\n";
    m.set(script("own_tests"), own.as_bytes().to_vec());
    let ifo = ResKey::parse("module", ResType::IFO).unwrap();
    let mut gff = m.gff(&ifo).unwrap().unwrap();
    gff.root.set("Mod_OnModLoad", Field::resref("own_tests".parse().unwrap()));
    m.set_gff(ifo, &gff).unwrap();
    m.save().unwrap();

    let served = dir.join("served");
    let args = [chess.to_str().unwrap(), "--driver", "none", "--dir", served.to_str().unwrap()];
    let (ok, r) = mg(&root, &user, &args);
    assert!(!ok && r["done"] == true, "{r}");
    assert_eq!(
        (&r["passed"], &r["failed"], &r["errors"]),
        (&1.into(), &1.into(), &0.into()),
        "{r}"
    );
    let cases: Vec<&Value> = r["tests"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|t| t["cases"].as_array().unwrap())
        .collect();
    assert_eq!(cases.len(), 2, "{r}");
    assert_eq!((&cases[1]["name"], &cases[1]["detail"]), (&"its other".into(), &"not so".into()));
}

/// A test whose assertions come later (`DelayCommand`, an `AssignCommand`
/// inside one, a script run from one) has them reported under its own
/// name and group, after other tests have run and set groups of their
/// own; a script run from a test as it runs asserts for that test.
#[test]
fn a_delayed_assertion_is_reported_under_its_own_test() {
    let root = mg_testkit::corpus!();
    if mg_serve::server_binary(&root).is_none() {
        return;
    }
    let _alone = mg_testkit::engine::timed_turn();
    let dir = mg_testkit::scratch_dir("mg-test-delayed");
    let (user, tests) = (dir.join("user"), dir.join("tests"));
    std::fs::create_dir_all(&user).unwrap();
    std::fs::create_dir_all(&tests).unwrap();
    let later = r#"#include "mg_test"
void Later(int nGot) { AssertEqualInt(nGot, 2, "later"); }
void main()
{
    Describe("timing");
    Pass("now");
    DelayCommand(0.3, Later(1));
    DelayCommand(0.4, AssignCommand(GetFirstArea(), Pass("assigned")));
    AssignCommand(GetModule(), DelayCommand(1.0, Pass("assigned, then delayed")));
    DelayCommand(1.2, ExecuteScript("mg_helper", GetModule()));
    ExecuteScript("mg_helper", GetModule());
}
"#;
    let other = "#include \"mg_test\"\nvoid main() { Describe(\"other\"); Pass(\"first\"); }\n";
    let plain = "#include \"mg_test\"\nvoid main() { Pass(\"grouped by no one\"); }\n";
    std::fs::write(tests.join("test_later.nss"), later).unwrap();
    std::fs::write(tests.join("test_other.nss"), other).unwrap();
    std::fs::write(tests.join("test_plain.nss"), plain).unwrap();
    let chess = dir.join("chess.mod");
    std::fs::copy(root.join("data/mod/Neverwinter Chess.mod"), &chess).unwrap();
    // (A script of the module's, run from the test, as and after it runs.)
    let mut m = mg_module::Module::open(&chess).unwrap();
    let helper = mg_resman::ResKey::parse("mg_helper", mg_core::ResType::NSS).unwrap();
    m.set(helper, b"#include \"mg_test\"\nvoid main() { Pass(\"helped\"); }\n".to_vec());
    m.save().unwrap();

    let (c, t, served) = (chess.to_str().unwrap(), tests.to_str().unwrap(), dir.join("served"));
    let args = [c, "--tests", t, "--dir", served.to_str().unwrap(), "--settle", "2"];
    let (ok, r) = mg(&root, &user, &args);
    assert!(!ok && r["done"] == true && r["format"] == 3, "{r}");
    let scripts: Vec<&str> =
        r["tests"].as_array().unwrap().iter().map(|t| t["script"].as_str().unwrap()).collect();
    assert_eq!(scripts, ["test_later", "test_other", "test_plain"], "none outside a test: {r}");
    let cases = |i: usize| -> Vec<(String, bool, bool)> {
        let cases = r["tests"][i]["cases"].as_array().unwrap();
        let of = |c: &Value| {
            let name = c["name"].as_str().unwrap().to_string();
            (name, c["ok"] == true, c["delayed"] == true)
        };
        cases.iter().map(of).collect()
    };
    let named = |name: &str, ok, delayed| (name.to_string(), ok, delayed);
    assert_eq!(
        cases(0),
        [
            named("timing: now", true, false),
            named("timing: helped", true, false),
            named("timing: later", false, true),
            named("timing: assigned", true, true),
            named("timing: assigned, then delayed", true, true),
            named("timing: helped", true, true),
        ],
        "{r}"
    );
    assert_eq!(r["tests"][0]["cases"][2]["detail"], "got 1, expected 2");
    assert_eq!(cases(1), [named("other: first", true, false)]);
    assert_eq!(cases(2), [named("grouped by no one", true, false)], "no group of another test's");

    // The text names the test too.
    let out = crate::mg_on(&root, Some(&user)).arg("test").args(args).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(
        text.contains("FAIL  test_later (1 of 6)\n        timing: later: got 1, expected 2"),
        "{text}"
    );
}

/// Format 3: tests that say when they are finished (`TestFinished()`, one
/// for each `TestPending()`) end the run as soon as all have, well before
/// `--settle` runs out, and a part that asserts later (3 s on, in a
/// `DelayCommand`) is still waited for and counted. A part that never
/// says it is finished fails its test when `--settle` runs out.
#[test]
fn the_run_ends_when_every_test_has_said_it_is_finished() {
    const WALK: &str = r#"#include "mg_test"
void Arrive()
{
    Pass("arrives");
    TestFinished();
}
void main()
{
    Pass("sets off");
    TestPending();
    DelayCommand(3.0, Arrive());
    TestFinished();
}
"#;
    const QUICK: &str = "#include \"mg_test\"\nvoid main() { Pass(\"fine\"); TestFinished(); }\n";
    const NEVER: &str =
        "#include \"mg_test\"\nvoid main() { Pass(\"sets off\"); TestPending(); }\n";
    let root = mg_testkit::corpus!();
    if mg_serve::server_binary(&root).is_none() {
        return;
    }
    let _alone = mg_testkit::engine::timed_turn();
    let dir = mg_testkit::scratch_dir("mg-test-finished");
    let user = dir.join("user");
    std::fs::create_dir_all(&user).unwrap();
    let chess = dir.join("chess.mod");
    std::fs::copy(root.join("data/mod/Neverwinter Chess.mod"), &chess).unwrap();
    let c = chess.to_str().unwrap();
    let folder = |name: &str, files: &[(&str, &str)]| {
        let tests = dir.join(name);
        std::fs::create_dir_all(&tests).unwrap();
        for (file, text) in files {
            std::fs::write(tests.join(file), text).unwrap();
        }
        tests
    };

    // Through early: the late part counted, the run well short of 60 s.
    let tests = folder("finished", &[("test_walk.nss", WALK), ("test_quick.nss", QUICK)]);
    let served = dir.join("served");
    let args = [c, "--tests", tests.to_str().unwrap(), "--dir", served.to_str().unwrap()];
    let started = std::time::Instant::now();
    let (ok, r) = mg(&root, &user, &[&args[..], &["--settle", "60"]].concat());
    let took = started.elapsed().as_secs_f64();
    assert!(ok && r["done"] == true && r["passed"] == 3, "{r}");
    let walk = r["tests"].as_array().unwrap().iter().find(|t| t["script"] == "test_walk");
    let cases = walk.unwrap()["cases"].as_array().unwrap();
    assert!(cases.iter().any(|c| c["name"] == "arrives" && c["delayed"] == true), "{r}");
    assert!(took < 40.0, "over before --settle: {took:.1} s");
    let seconds = r["seconds"].as_f64().unwrap();
    assert!(seconds > 3.0, "the late part waited for: {seconds:.1} s");

    // Never finished: the run waits out --settle, and the test fails.
    let tests = folder("never", &[("test_never.nss", NEVER)]);
    let args = [c, "--tests", tests.to_str().unwrap(), "--dir", served.to_str().unwrap()];
    let (ok, r) = mg(&root, &user, &[&args[..], &["--settle", "3"]].concat());
    assert!(!ok && r["done"] == true && r["failed"] == 1, "{r}");
    let case = &r["tests"][0]["cases"][1];
    assert_eq!(case["name"], "TestFinished()", "{r}");
    assert!(case["detail"].as_str().unwrap().starts_with("2 of 2 parts"), "{r}");
    assert!(case["detail"].as_str().unwrap().contains("before --settle ran out"), "{r}");
}

/// Every file under a folder, with what it holds.
fn listing(dir: &Path) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    let mut all = Vec::new();
    let mut folders = vec![dir.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap().flatten() {
            let path = entry.path();
            match path.is_dir() {
                true => {
                    all.push((path.clone(), Vec::new()));
                    folders.push(path);
                }
                false => all.push((path.clone(), std::fs::read(&path).unwrap())),
            }
        }
    }
    all.sort();
    all
}

/// `--dir` naming the player's own NWN folder is refused before anything
/// is made, written or taken away there: a module of the same name and
/// its backup are as they were. (The player's folder here is a scratch
/// one, given as `--user-dir`.)
#[test]
fn the_player_s_own_folder_is_refused_before_anything_is_written() {
    let root = mg_testkit::corpus!();
    let dir = mg_testkit::scratch_dir("mg-test-own-folder");
    let user = dir.join("user");
    std::fs::create_dir_all(user.join("modules")).unwrap();
    std::fs::create_dir_all(user.join("development")).unwrap();
    std::fs::write(user.join("modules/chess.mod"), b"the player's module").unwrap();
    std::fs::write(user.join("modules/chess.mod.bak"), b"and its backup").unwrap();
    std::fs::write(user.join("development/.mg-watch"), b"theirs.ncs\n").unwrap();
    std::fs::write(user.join("development/theirs.ncs"), b"a script").unwrap();
    let before = listing(&user);
    let chess = dir.join("chess.mod");
    std::fs::copy(root.join("data/mod/Neverwinter Chess.mod"), &chess).unwrap();
    let (c, u) = (chess.to_str().unwrap(), user.to_str().unwrap());

    let (ok, r) = mg(&root, &user, &[c, "--dir", u]);
    let why = r["error"].as_str().unwrap_or_default();
    assert!(!ok && why.contains("is your own NWN folder"), "{r}");
    // (`mg test` has no option that allows it.)
    assert!(!why.contains("--real-user-dir"), "{r}");
    assert_eq!(listing(&user), before, "after mg test");

    let project = dir.join("chess");
    let p = project.to_str().unwrap();
    assert!(crate::mg_on(&root, None).args(["unpack", c, p]).status().unwrap().success());
    let watch = ["--json", "watch", p, "--serve", "--dir", u];
    let out = crate::mg_on(&root, Some(&user)).args(watch).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(!out.status.success() && text.contains("is your own NWN folder"), "{text}");
    assert_eq!(listing(&user), before, "after mg watch");
}

/// NWNX preloaded by hand, as The Domains of Dread runs it (`--env` with
/// its settings and `--preload` of the core, no `[nwnx]` in the project):
/// NWNX is on for the checks too, so scripts that call it are not said to
/// call an NWNX that is off, and the builds are compared. Without the
/// preload it is off, and said so. (Linux, with the local NWNX build.)
#[cfg(target_os = "linux")]
#[test]
fn a_preloaded_nwnx_core_is_nwnx_on() {
    let root = mg_testkit::corpus!();
    if mg_serve::server_binary(&root).is_none() {
        return;
    }
    let home = std::env::var_os("MOONGLOW_NWNX_HOME").map(std::path::PathBuf::from).or_else(|| {
        std::env::var_os("HOME").map(|h| Path::new(&h).join(".local/opt/nwnx/current"))
    });
    let Some(home) = home.filter(|h| h.join("Binaries/NWNX_Core.so").is_file()) else {
        assert!(!mg_testkit::corpus_required(), "MOONGLOW_REQUIRE_CORPUS: no NWNX build");
        eprintln!("skipped: no NWNX build (MOONGLOW_NWNX_HOME)");
        return;
    };
    let _alone = mg_testkit::engine::timed_turn();
    let dir = mg_testkit::scratch_dir("mg-test-preloaded-nwnx");
    let (user, tests) = (dir.join("user"), dir.join("tests"));
    std::fs::create_dir_all(&user).unwrap();
    std::fs::create_dir_all(&tests).unwrap();
    let calls = "#include \"mg_test\"\nvoid main()\n{\n    NWNXCall(\"NWNX_Util\", \
                 \"GetCurrentScriptName\");\n    Pass(\"called\");\n}\n";
    std::fs::write(tests.join("test_nwnx.nss"), calls).unwrap();
    let bin = home.join("Binaries");
    let env = dir.join("nwnx.env");
    let settings =
        format!("NWNX_CORE_SKIP_ALL=y\nNWNX_UTIL_SKIP=n\nNWNX_CORE_LOAD_PATH={}\n", bin.display());
    std::fs::write(&env, settings).unwrap();
    let chess = dir.join("chess.mod");
    std::fs::copy(root.join("data/mod/Neverwinter Chess.mod"), &chess).unwrap();
    let core = bin.join("NWNX_Core.so");
    let (c, t, e) = (chess.to_str().unwrap(), tests.to_str().unwrap(), env.to_str().unwrap());
    let served = dir.join("served");
    let common = [c, "--tests", t, "--dir", served.to_str().unwrap(), "--env", e];
    let preloaded = [&common[..], &["--preload", core.to_str().unwrap()][..]].concat();
    let (ok, r) = mg(&root, &user, &preloaded);
    let said = r.to_string();
    assert!(ok && r["passed"] == 1, "{r}");
    assert!(!said.contains("which is off"), "{said}");
    assert!(said.contains("NWNX 8193.") && said.contains("on server build"), "{said}");
    // No preload: NWNX is off, and the script that calls it is said.
    let (_, r) = mg(&root, &user, &common);
    let said = r.to_string();
    assert!(said.contains("1 script call NWNX, which is off"), "{said}");
}
