use std::fs;
use std::path::{Path, PathBuf};

use super::stage::prepare_in;
use crate::Plugin;
use crate::project::{Answers, Trust};

const ID: &str = "test.one";
const CFG: &str = r#"[plugin]
id = "test.one"
name = "Test"
version = "1.0.0"
api = "0.17"
license = "GPL-3.0-or-later"
runtime = "external"
program = "files/tool.exe"

[command]
id = "run"
title = "Run"
"#;

fn write_plugin(parent: &Path) -> PathBuf {
    let path = parent.join("test.one");
    fs::create_dir_all(path.join("files")).unwrap();
    fs::write(path.join("plugin.cfg"), CFG).unwrap();
    fs::write(path.join("files/tool.exe"), "program at the time of approval").unwrap();
    fs::write(path.join("files/data"), "data at the time of approval").unwrap();
    path
}

#[test]
fn grants_never_cross_locations_or_runtimes() {
    let dir = mg_testkit::scratch_dir("program_approval");
    let file = dir.join("answers.toml");
    let a = dir.join("first");
    let b = dir.join("second");
    let path = write_plugin(&a);
    let mut p = Plugin::load_project(&path).unwrap();
    let mut elsewhere = Plugin::load_project(&write_plugin(&b)).unwrap();
    assert_eq!(p.digest(), elsewhere.digest());
    let mut script = Answers::default();
    script.decide(&a, &p, true);
    assert!(!script.trust(&a, &p).runs());
    assert!(!script.trust(&b, &elsewhere).runs());
    assert!(p.approved_program().is_err());
    p.answer_program(&file, Some(&a), true).unwrap();
    assert!(p.approved_program().is_ok());
    let mut reopened = Plugin::load_project(&path).unwrap();
    reopened.read_program_answer(&file, Some(&a.join("."))).unwrap();
    assert!(reopened.approved_program().is_ok());
    elsewhere.read_program_answer(&file, Some(&b)).unwrap();
    assert_eq!(elsewhere.program_trust(), Some(&Trust::Unasked));
    assert!(elsewhere.approved_program().is_err());
    let mut installed = Plugin::load(&path).unwrap();
    assert!(!installed.is_project());
    installed.read_program_answer(&file, None).unwrap();
    assert!(installed.approved_program().is_err());
    installed.answer_program(&file, None, true).unwrap();
    assert!(installed.approved_program().is_ok());
    p.answer_program(&file, Some(&a), false).unwrap();
    assert_eq!(p.program_trust(), Some(&Trust::Denied));
    assert!(p.approved_program().is_err());
    installed.read_program_answer(&file, None).unwrap();
    assert!(installed.approved_program().is_ok());
    assert!(installed.read_program_answer(&file, Some(&a)).is_err());
    assert!(installed.approved_program().is_err());
    p.read_program_answer(&file, Some(&a)).unwrap();
    assert_eq!(p.program_trust(), Some(&Trust::Denied));
    // A malformed or removed decision must not leave an earlier yes active.
    fs::write(&file, "invalid").unwrap();
    assert!(reopened.read_program_answer(&file, Some(&a)).is_err());
    assert!(reopened.approved_program().is_err());
    fs::remove_file(&file).unwrap();
    reopened.read_program_answer(&file, Some(&a)).unwrap();
    assert_eq!(reopened.program_trust(), Some(&Trust::Unasked));
}

#[test]
fn one_run_names_both_plugin_and_digest() {
    let dir = mg_testkit::scratch_dir("program_pin");
    let path = write_plugin(&dir);
    let mut p = Plugin::load(&path).unwrap();
    let pin = format!("{ID}={}", p.code_digest().unwrap());
    assert!(p.pin_program("*").is_err());
    assert!(p.pin_program(ID).is_err());
    assert!(p.pin_program(&pin.replace(ID, "test.other")).is_err());
    assert!(p.pin_program(&format!("{pin}0")).is_err());
    assert!(p.approved_program().is_err());
    p.pin_program(&pin).unwrap();
    assert!(p.approved_program().is_ok());
    p.manifest.entry = "files/data".into();
    assert!(p.approved_program().is_err());
    fs::write(path.join("files/data"), "replacement data").unwrap();
    let mut p = Plugin::load(&path).unwrap();
    assert!(p.pin_program(&pin).is_err());
    assert!(p.approved_program().is_err());
}

#[test]
fn only_the_files_that_were_approved_go_to_the_program() {
    let dir = mg_testkit::scratch_dir("program_stage");
    let file = dir.join("answers");
    let path = write_plugin(&dir);
    fs::create_dir_all(path.join("tests")).unwrap();
    fs::write(path.join("tests/script.py"), "not in plugin").unwrap();
    fs::write(path.join(".hidden"), "not in plugin").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&file, path.join("link")).unwrap();
    let mut p = Plugin::load(&path).unwrap();
    assert!(prepare_in(&p, &dir).is_err());
    p.answer_program(&file, None, true).unwrap();
    fs::write(path.join("files/tool.exe"), "new code").unwrap();
    fs::write(path.join("files/data"), "new data").unwrap();
    fs::write(path.join("files/extra"), "new file").unwrap();
    let job = prepare_in(&p, &dir).unwrap();
    let binary = PathBuf::from(job.command.get_program());
    assert!(binary.is_absolute());
    let folder = job.command.get_current_dir().unwrap().to_owned();
    assert!(binary.starts_with(&folder));
    assert_eq!(fs::read(&binary).unwrap(), b"program at the time of approval");
    assert_eq!(fs::read(folder.join("files/data")).unwrap(), b"data at the time of approval");
    for file in ["link", ".hidden", "tests", "files/extra"] {
        assert!(!folder.join(file).exists());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(folder.metadata().unwrap().permissions().mode() & 0o777, 0o700);
        assert_eq!(binary.metadata().unwrap().permissions().mode() & 0o777, 0o700);
    }
    let other = prepare_in(&p, &dir).unwrap();
    assert_ne!(job.command.get_current_dir(), other.command.get_current_dir());
    drop(job);
    assert!(!folder.exists());
    let mut changed = Plugin::load(&path).unwrap();
    changed.read_program_answer(&file, None).unwrap();
    assert!(matches!(changed.program_trust(), Some(Trust::Changed { .. })));
    assert!(prepare_in(&changed, &dir).is_err());
}

#[test]
fn a_script_must_name_its_interpreter() {
    let dir = mg_testkit::scratch_dir("program-shebang");
    let folder = write_plugin(&dir);
    fs::write(folder.join("files/tool.exe"), b"#!/usr/bin/env python3\n").unwrap();
    assert!(Plugin::load(&folder).unwrap_err().to_string().contains("name an interpreter"));
}

#[test]
fn concurrent_program_answers_do_not_erase_a_no() {
    let dir = mg_testkit::scratch_dir("program-concurrent");
    let file = dir.join("answers.toml");
    let n = 10;
    let folders: Vec<_> = (0..n).map(|i| write_plugin(&dir.join(i.to_string()))).collect();
    Plugin::load(&folders[0]).unwrap().answer_program(&file, None, true).unwrap();
    let start = std::sync::Barrier::new(n);
    std::thread::scope(|jobs| {
        for (i, path) in folders.iter().enumerate() {
            let (file, start) = (&file, &start);
            jobs.spawn(move || {
                let mut p = Plugin::load(path).unwrap();
                start.wait();
                p.answer_program(file, None, i != 0).unwrap();
            });
        }
    });
    for (i, path) in folders.iter().enumerate() {
        let mut p = Plugin::load(path).unwrap();
        p.read_program_answer(&file, None).unwrap();
        assert_eq!(p.program_trust(), Some(if i == 0 { &Trust::Denied } else { &Trust::Allowed }));
    }
}
