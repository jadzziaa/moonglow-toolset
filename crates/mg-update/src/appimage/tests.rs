use super::*;
use crate::{Ready, Restart, Staged, install, tests::scratch};
use std::os::unix::fs::PermissionsExt;

fn installed(dir: &Path, path: &Path, version: &str) -> Kind {
    let mut kind = Kind::appimage(path.to_owned(), "x86_64");
    let Kind::AppImage(image) = &mut kind else { unreachable!() };
    image.installed.version = Version::parse(version).unwrap();
    image.installed.launchers =
        Some(Launchers::new(dir, &dir.join("XDG data"), &dir.join(".config")));
    kind
}

fn download(kind: Kind, version: &str) -> Staged {
    let file = kind.folder().unwrap().join(format!(".moonglow-update-{version}.AppImage"));
    fs::write(&file, version).unwrap();
    let hash = verify::hash_file(&file).unwrap();
    Staged { version: Version::parse(version).unwrap(), kind, ready: Ready::Image { file, hash } }
}

#[test]
fn a_stale_name_two_updates_and_only_this_images_launchers() {
    let dir = scratch("appimage with spaces").canonicalize().unwrap();
    let folder = dir.join("My Applications");
    let bin = dir.join(".local/bin");
    let apps = dir.join("XDG data/applications");
    let desktop = dir.join("Mon bureau");
    for p in [&folder, &bin, &apps, &desktop, &dir.join(".config")] {
        fs::create_dir_all(p).unwrap();
    }
    fs::write(dir.join(".config/user-dirs.dirs"), "XDG_DESKTOP_DIR=\"$HOME/Mon bureau\"\n")
        .unwrap();
    let old = folder.join("Moonglow-5.34.0-x86_64.AppImage");
    let active = folder.join(ACTIVE);
    let other = dir.join(old.file_name().unwrap());
    fs::write(&old, "5.37.0").unwrap();
    fs::write(&other, "another installation").unwrap();
    symlink(&old, bin.join("moonglow")).unwrap();
    symlink("../../My Applications/Moonglow-5.34.0-x86_64.AppImage", bin.join("mg")).unwrap();
    symlink(&other, folder.join("mg")).unwrap();
    let entry = apps.join("My customized Toolset.desktop");
    let contents = |exe: &Path| {
        format!(
            "[Desktop Entry]\r\nName=My toolset\r\nExec=\"{}\" --no-plugins %F\r\nTryExec={}\r\nComment={}\r\n[Desktop Action Other]\r\nExec=\"{}\" \"{}\"\r\n",
            exe.display(),
            exe.display(),
            old.display(),
            other.display(),
            old.display()
        )
    };
    fs::write(&entry, contents(&old)).unwrap();
    let shortcut = desktop.join("Moonglow.desktop");
    fs::copy(&entry, &shortcut).unwrap();
    fs::set_permissions(&entry, fs::Permissions::from_mode(0o751)).unwrap();

    let mut first = download(installed(&dir, &old, "5.37.0"), "5.38.0");
    first.install_image(&dir).unwrap();
    assert_eq!(first.kind.image(), Some(active.as_path()));
    assert_eq!(install::install(&first, true, &dir).unwrap(), Restart::Exe(active.clone()));
    assert_eq!(
        fs::read_to_string(folder.join("Moonglow-5.37.0-x86_64.AppImage.rollback")).unwrap(),
        "5.37.0"
    );
    assert_eq!(fs::read_to_string(&entry).unwrap(), contents(&active));
    assert_eq!(fs::read_to_string(&shortcut).unwrap(), contents(&active));
    assert_eq!(entry.metadata().unwrap().mode() & 0o777, 0o751);
    assert_eq!(
        bin.join("mg").read_link().unwrap(),
        Path::new("../../My Applications/Moonglow.AppImage")
    );
    assert_eq!(bin.join("moonglow").read_link().unwrap(), active);
    assert_eq!(folder.join("mg").read_link().unwrap(), other);
    assert_eq!(fs::read_to_string(&other).unwrap(), "another installation");

    // A new release came out while Restart Now was postponed.
    let mut second = download(first.kind, "5.39.0");
    second.install_image(&dir).unwrap();
    for file in [&active, &old, &bin.join("mg"), &bin.join("moonglow")] {
        assert_eq!(file.canonicalize().unwrap(), active);
        assert_eq!(fs::read_to_string(file).unwrap(), "5.39.0");
    }
    assert_eq!(
        fs::read_to_string(folder.join("Moonglow-5.38.0-x86_64.AppImage.rollback")).unwrap(),
        "5.38.0"
    );
}

#[test]
fn first_start_after_an_older_updater_and_an_interrupted_move() {
    let dir = scratch("appimage-adopt").canonicalize().unwrap();
    let old = dir.join("Moonglow-5.34.0-x86_64.AppImage");
    let active = dir.join(ACTIVE);
    fs::write(&old, "5.39.0").unwrap();
    symlink(&old, dir.join("mg")).unwrap();
    let Kind::AppImage(mut image) = installed(&dir, &old, "5.34.0") else { unreachable!() };
    image.adopt().unwrap();
    assert!(!active.exists(), "an ordinary download keeps its name");
    image.installed.version = Version::parse("5.39.0").unwrap();
    // The stable name was claimed just before the process stopped.
    fs::hard_link(&old, &active).unwrap();
    let saved = dir.join(format!("{SAVED}Moonglow-5.34.0-x86_64.AppImage"));
    fs::hard_link(&old, &saved).unwrap();
    // Start from the old name but fail to change the CLI launcher. The
    // stable name must still be able to finish the repair on the next start.
    let busy = dir.join(format!(".moonglow-{}-1.tmp", std::process::id()));
    fs::write(&busy, "reserved").unwrap();
    assert!(image.adopt().is_err());
    assert_eq!(fs::read_to_string(&busy).unwrap(), "reserved");
    fs::remove_file(busy).unwrap();
    assert!(saved.is_file() && !old.is_symlink());
    assert_eq!(dir.join("mg").read_link().unwrap(), old);
    let Kind::AppImage(mut image) = installed(&dir, &active, "5.39.0") else { unreachable!() };
    image.adopt().unwrap();
    assert_eq!(old.read_link().unwrap(), Path::new(ACTIVE));
    assert!(!saved.exists());
    // A second interruption point, after the name switch and before
    // the CLI link was changed. Starting via either name finishes it.
    fs::remove_file(dir.join("mg")).unwrap();
    symlink(&old, dir.join("mg")).unwrap();
    fs::hard_link(&active, &saved).unwrap();
    let Kind::AppImage(mut image) = installed(&dir, &old, "5.39.0") else { unreachable!() };
    // An error in a launcher must not discard the outstanding repair.
    let busy = dir.join(format!(".moonglow-{}-0.tmp", std::process::id()));
    fs::write(&busy, "reserved").unwrap();
    assert!(image.adopt().is_err());
    crate::stage::clean(&Kind::AppImage(image.clone()), &dir.join("cache"));
    assert!(saved.exists());
    fs::remove_file(busy).unwrap();
    image.adopt().unwrap();
    crate::stage::clean(&Kind::AppImage(image.clone()), &dir.join("cache"));
    assert!(!saved.exists());
    image.adopt().unwrap();
    assert_eq!(image.path, active);
    assert_eq!(dir.join("mg").read_link().unwrap(), active);
    assert_eq!(old.read_link().unwrap(), Path::new(ACTIVE));
    assert_eq!(fs::read_to_string(active).unwrap(), "5.39.0");
}

#[test]
fn portable_images_keep_the_profile_across_startup_and_updates() {
    let dir = scratch("appimage-portable").canonicalize().unwrap();
    let old = dir.join("Moonglow-5.34.0-x86_64.AppImage");
    let active = dir.join(ACTIVE);
    for (path, suffix) in [(&old, "home"), (&old, "config"), (&active, "home")] {
        fs::write(&old, "5.37.0").unwrap();
        let profile = path.with_added_extension(suffix);
        fs::create_dir(&profile).unwrap();
        fs::write(profile.join("settings"), "my settings").unwrap();
        let Kind::AppImage(mut image) = installed(&dir, &old, "5.37.0") else { unreachable!() };
        image.adopt().unwrap();
        assert_eq!(image.path, old);
        let mut update = download(Kind::AppImage(image), "5.38.0");
        update.install_image(&dir.join("cache")).unwrap();
        assert_eq!(install::install(&update, true, &dir).unwrap(), Restart::Exe(old.clone()));
        assert_eq!(fs::read_to_string(&old).unwrap(), "5.38.0");
        assert!(!active.exists());
        assert_eq!(fs::read_to_string(profile.join("settings")).unwrap(), "my settings");
        fs::remove_dir_all(profile).unwrap();
    }
}

#[test]
fn a_conflict_or_a_failed_launcher_rewrite_keeps_the_installation() {
    let dir = scratch("appimage-keep").canonicalize().unwrap();
    let old = dir.join("Moonglow-5.37.0-x86_64.AppImage");
    let active = dir.join(ACTIVE);
    let bin = dir.join(".local/bin");
    fs::create_dir_all(&bin).unwrap();
    fs::write(&old, "5.37.0").unwrap();
    symlink(&old, bin.join("mg")).unwrap();
    symlink(&old, bin.join("moonglow")).unwrap();
    let mut staged = download(installed(&dir, &old, "5.37.0"), "5.38.0");

    fs::write(&active, "other").unwrap();
    assert!(staged.install_image(&dir).unwrap_err().contains("own folder"));
    assert_eq!(fs::read_to_string(&active).unwrap(), "other");
    fs::remove_file(&active).unwrap();

    // Reserve the second link's scratch name, after the first was changed.
    let busy = bin.join(format!(".moonglow-{}-4.tmp", std::process::id()));
    fs::write(&busy, "leave this file").unwrap();
    assert!(staged.install_image(&dir).is_err());
    assert_eq!(fs::read_to_string(&busy).unwrap(), "leave this file");
    assert!(!active.exists() && !old.is_symlink());
    for name in ["moonglow", "mg"] {
        let link = bin.join(name);
        assert_eq!(link.read_link().unwrap(), old);
        assert_eq!(fs::read_to_string(link).unwrap(), "5.37.0");
    }
    fs::remove_file(busy).unwrap();
    let entries = dir.join("XDG data/applications");
    fs::create_dir_all(&entries).unwrap();
    let desktop = entries.join("custom.desktop");
    let line = format!("Exec=\"{}\" --user-dir test %f\n", old.display());
    fs::write(&desktop, &line).unwrap();
    let busy = entries.join(format!(".moonglow-{}-5.tmp", std::process::id()));
    fs::write(&busy, "existing").unwrap();
    assert!(staged.install_image(&dir).unwrap_err().contains("custom.desktop"));
    assert_eq!(fs::read_to_string(&desktop).unwrap(), line);
    assert_eq!(bin.join("mg").read_link().unwrap(), old);
    assert_eq!(bin.join("moonglow").read_link().unwrap(), old);
    assert_eq!(fs::read_to_string(&old).unwrap(), "5.37.0");
    fs::remove_file(busy).unwrap();
    symlink(&old, &active).unwrap();
    staged.install_image(&dir).unwrap();
    assert!(!active.is_symlink());
    assert_eq!(fs::read_to_string(old).unwrap(), "5.38.0");
}

#[test]
fn a_custom_path_stays_and_a_stale_process_cannot_overwrite_it() {
    let dir = scratch("appimage-custom");
    let path = dir.join("Moonglow-custom-x86_64.AppImage");
    fs::write(&path, "5.37.0").unwrap();
    let a = installed(&dir, &path, "5.37.0");
    let mut other = download(a.clone(), "5.38.0");
    let mut first = download(a, "5.39.0");
    first.install_image(&dir).unwrap();
    assert!(other.install_image(&dir).is_err());
    assert!(!dir.join(ACTIVE).exists());
    assert_eq!(fs::read_to_string(path).unwrap(), "5.39.0");
}

#[test]
fn an_update_after_restoring_a_copy_keeps_one_backup_and_respects_other_files() {
    let dir = scratch("appimage-copy-back").canonicalize().unwrap();
    let path = dir.join(ACTIVE);
    let cache = dir.join("cache");
    let prior = dir.join("Moonglow-5.39.0-x86_64.AppImage.rollback");
    fs::write(&path, "5.39.0").unwrap();
    download(installed(&dir, &path, "5.39.0"), "5.40.0").install_image(&cache).unwrap();
    assert_eq!(fs::read_to_string(&prior).unwrap(), "5.39.0");
    fs::copy(&prior, &path).unwrap();
    let mut retry = download(installed(&dir, &path, "5.39.0"), "5.40.0");
    retry.install_image(&cache).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "5.40.0");
    crate::stage::clean(&retry.kind, &cache);
    let occupied = dir.join("Moonglow-5.40.0-x86_64.AppImage.rollback");
    fs::write(&occupied, "unrelated").unwrap();
    download(retry.kind, "5.41.0").install_image(&cache).unwrap();
    assert_eq!(fs::read_to_string(&occupied).unwrap(), "unrelated");
    let backups: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "rollback") && p != &occupied)
        .collect();
    assert_eq!(backups.len(), 1, "{backups:?}");
    assert_eq!(fs::read_to_string(&backups[0]).unwrap(), "5.40.0");
    // A user edit ends our ownership of the previous backup.
    fs::write(&backups[0], "my edits").unwrap();
    download(installed(&dir, &path, "5.41.0"), "5.42.0").install_image(&cache).unwrap();
    assert_eq!(fs::read_to_string(&backups[0]).unwrap(), "my edits");
}

#[test]
fn a_test_build_is_not_a_release_with_an_old_name() {
    let dir = scratch("appimage-test-build");
    let path = dir.join("Moonglow-5.34.0-83918a435-x86_64.AppImage");
    fs::write(&path, "test build").unwrap();
    let Kind::AppImage(mut image) = installed(&dir, &path, "5.34.0") else { unreachable!() };
    image.adopt().unwrap();
    assert_eq!(image.path, path.canonicalize().unwrap());
    assert!(!dir.join(ACTIVE).exists());
}
