//! One rollback per installation. A name alone is never evidence that a
//! file belongs to us. The cache remembers the identity of the copy we
//! made. Losing that record just means we keep an extra backup.

use super::{ACTIVE, AppImage, Changes, Stamp, copy_new};
use crate::{Version, stage, verify};
use rustix::fs::{CWD, RenameFlags, renameat_with};
use rustix::io::Errno;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

struct Copy<'a> {
    image: &'a AppImage,
    active: &'a Path,
    record: PathBuf,
}

impl Copy<'_> {
    fn path(&self, version: &Version, number: u32) -> PathBuf {
        let name = if self.active.ends_with(ACTIVE)
            || self.image.named_version(self.active).is_some()
        {
            self.active.with_file_name(format!("Moonglow-{version}-{}.AppImage", self.image.arch))
        } else {
            self.active.with_added_extension(version.file_part())
        };
        if number == 0 {
            name.with_added_extension("rollback")
        } else {
            name.with_added_extension(format!("{number}.rollback"))
        }
    }

    fn receipt(&self, version: &Version, number: u32, linked: bool) -> io::Result<String> {
        let path = self.path(version, number);
        let m = Stamp::file(&path)?;
        // Device numbers can change after a reboot. On filesystems without
        // hard links (e.g. FAT) even the inode can change on a remount.
        let id = if linked {
            serde_json::json!(m.ino)
        } else {
            let hash = verify::hash_file(&path).map_err(io::Error::other)?;
            m.check(&path)?;
            serde_json::json!(verify::to_hex(&hash))
        };
        Ok(serde_json::json!({
            "version": version.file_part(), "number": number, "id": id,
            "length": m.len, "modified": m.modified, "mode": m.mode
        })
        .to_string())
    }

    fn previous(&self) -> Option<(PathBuf, Stamp)> {
        let saved = fs::read_to_string(&self.record).ok()?;
        let data: serde_json::Value = serde_json::from_str(&saved).ok()?;
        let version = Version::parse(data["version"].as_str()?)?;
        let number = u32::try_from(data["number"].as_u64()?).ok()?;
        let path = self.path(&version, number);
        let stamp = Stamp::file(&path).ok()?;
        if stamp.len != data["length"].as_u64()? {
            return None;
        }
        (self.receipt(&version, number, data["id"].is_u64()).ok()? == saved)
            .then_some((path, stamp))
    }
}

/// A stop during a slow copy must leave a disposable part, never an
/// apparently complete rollback. Publish it only when it is on disk.
fn copy_backup(from: &Path, to: &Path) -> io::Result<()> {
    let tmp = to.with_file_name(format!("{}rollback-{}.part", stage::PREFIX, std::process::id()));
    copy_new(from, &tmp).map_err(io::Error::other)?;
    let result = match renameat_with(CWD, &tmp, CWD, to, RenameFlags::NOREPLACE) {
        // On volumes without NOREPLACE reserve the name after the copy,
        // and only replace our own, still empty file.
        Err(Errno::INVAL | Errno::NOSYS | Errno::OPNOTSUPP) => reserve_and_rename(&tmp, to),
        r => r.map_err(Into::into),
    };
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

fn reserve_and_rename(tmp: &Path, to: &Path) -> io::Result<()> {
    let reservation = File::create_new(to)?;
    let stamp = Stamp::of(&reservation.metadata()?);
    stamp.check(to)?;
    let result = fs::rename(tmp, to);
    if result.is_err() && stamp.check(to).is_ok() {
        let _ = fs::remove_file(to);
    }
    result
}

pub(super) struct Backup<'a> {
    copy: Copy<'a>,
    number: u32,
    linked: bool,
}

impl<'a> Backup<'a> {
    pub(super) fn make(
        image: &'a AppImage,
        active: &'a Path,
        cache: &Path,
        changes: &mut Changes,
    ) -> io::Result<Self> {
        let key = verify::to_hex(&mg_core::sha256::sha256(active.as_os_str().as_encoded_bytes()));
        let copy = Copy { image, active, record: cache.join(stage::ROLLBACKS).join(key) };
        let version = &image.installed.version;
        // A previous restore by copy can leave the preferred name occupied.
        // Never overwrite it or assume that it still holds the old bytes.
        for number in 0..1000 {
            let path = copy.path(version, number);
            let linked = fs::hard_link(active, &path);
            let result = match linked {
                Err(e) if e.kind() != io::ErrorKind::AlreadyExists => {
                    if path.symlink_metadata().is_ok() {
                        continue;
                    }
                    copy_backup(active, &path).map(|()| false)
                }
                r => r.map(|()| true),
            };
            match result {
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => {
                    return Err(io::Error::new(
                        e.kind(),
                        format!("cannot keep {}: {e}", path.display()),
                    ));
                }
                Ok(linked) => {
                    changes.created(path)?;
                    return Ok(Self { copy, number, linked });
                }
            }
        }
        Err(io::Error::other("no free rollback name"))
    }

    /// The update has committed. A cache failure must not undo it.
    pub(super) fn remember(self) -> io::Result<()> {
        let copy = self.copy;
        let old = copy.previous();
        let entry = copy.receipt(&copy.image.installed.version, self.number, self.linked)?;
        fs::create_dir_all(copy.record.parent().unwrap())?;
        let tmp = copy.record.with_added_extension(format!("{}.part", std::process::id()));
        let mut out = File::create_new(&tmp)?;
        let result = out.write_all(entry.as_bytes()).and_then(|()| fs::rename(&tmp, &copy.record));
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result?;
        if let Some((old, stamp)) = old
            && old != copy.path(&copy.image.installed.version, self.number)
            && stamp.check(&old).is_ok()
        {
            fs::remove_file(old)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publishing_a_copied_rollback_never_replaces_another_file() {
        let dir = crate::tests::scratch("appimage-no-links");
        let from = dir.join(ACTIVE);
        let to = dir.join("previous.rollback");
        fs::write(&from, "complete").unwrap();
        fs::write(&to, "mine").unwrap();
        for publish in [copy_backup, reserve_and_rename] {
            assert_eq!(publish(&from, &to).unwrap_err().kind(), io::ErrorKind::AlreadyExists);
            assert_eq!(fs::read_to_string(&to).unwrap(), "mine");
            assert_eq!(fs::read_to_string(&from).unwrap(), "complete");
            assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
        }
        fs::remove_file(&to).unwrap();
        copy_backup(&from, &to).unwrap();
        assert_eq!(fs::read_to_string(&to).unwrap(), "complete");
        fs::remove_file(&to).unwrap();
        reserve_and_rename(&from, &to).unwrap();
        assert_eq!(fs::read_to_string(&to).unwrap(), "complete");
    }
}
