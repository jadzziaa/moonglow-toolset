//! One rollback per installation. A name alone is never evidence that a
//! file belongs to us. The cache remembers the identity of the copy we
//! made. Losing that record just means we keep an extra backup.

use super::{ACTIVE, AppImage, Changes, Stamp, copy_new};
use crate::{Version, stage, verify};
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
        let name = if self.active.ends_with(ACTIVE) {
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

    fn receipt(&self, version: &Version, number: u32) -> io::Result<String> {
        let m = Stamp::file(&self.path(version, number))?;
        Ok(serde_json::json!([
            version.file_part(),
            number,
            m.dev,
            m.ino,
            m.len,
            m.modified,
            m.mode
        ])
        .to_string())
    }

    fn previous(&self) -> Option<PathBuf> {
        let saved = fs::read_to_string(&self.record).ok()?;
        let data: serde_json::Value = serde_json::from_str(&saved).ok()?;
        let version = Version::parse(data[0].as_str()?)?;
        let number = u32::try_from(data[1].as_u64()?).ok()?;
        (self.receipt(&version, number).ok()? == saved).then(|| self.path(&version, number))
    }
}

pub(super) struct Backup<'a> {
    copy: Copy<'a>,
    number: u32,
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
            let result = match fs::hard_link(&image.path, &path) {
                Err(e) if e.kind() != io::ErrorKind::AlreadyExists => copy_new(&image.path, &path),
                r => r,
            };
            match result {
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => {
                    return Err(io::Error::new(
                        e.kind(),
                        format!("cannot keep {}: {e}", path.display()),
                    ));
                }
                Ok(()) => {
                    changes.created(path)?;
                    return Ok(Self { copy, number });
                }
            }
        }
        Err(io::Error::other("no free rollback name"))
    }

    /// The update has committed. A cache failure must not undo it.
    pub(super) fn remember(self) -> io::Result<()> {
        let copy = self.copy;
        let old = copy.previous();
        let entry = copy.receipt(&copy.image.installed.version, self.number)?;
        fs::create_dir_all(copy.record.parent().unwrap())?;
        let tmp = copy.record.with_added_extension(format!("{}.part", std::process::id()));
        let mut out = File::create_new(&tmp)?;
        let result = out.write_all(entry.as_bytes()).and_then(|()| fs::rename(&tmp, &copy.record));
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result?;
        if let Some(old) = old
            && old != copy.path(&copy.image.installed.version, self.number)
        {
            fs::remove_file(old)?;
        }
        Ok(())
    }
}
