//! A hak's source: the nasher project that packs it, which the hak
//! editor's Save updates as the module's Save updates the module's
//! project (GitHub issue 60; `[haks]` in the project file,
//! [`crate::project_file::HakLink`]).
//!
//! A save takes only what it changed into the source
//! ([`crate::nasher::Project::unpack`] with a base): the resources new or
//! changed since the hak was opened or last saved, and those taken out.
//! Files changed in the source since (a pull, an edit by hand) stay as
//! they are.

use std::path::Path;

use mg_resman::ResKey;

use crate::nasher::{Project, Resources, SaveReport};

/// What saves of a hak changed: its resources new or changed (`saved`),
/// and each resource as it was before (`base`), for those changed or
/// taken out. A resource in `base` and not in `saved` was taken out.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Changes {
    pub saved: Resources,
    pub base: Resources,
}

impl Changes {
    /// Whether it changes nothing.
    pub fn is_empty(&self) -> bool {
        self.saved.is_empty() && self.base.is_empty()
    }

    /// The resources it takes out.
    pub fn removed(&self) -> impl Iterator<Item = &ResKey> {
        self.base.keys().filter(|k| !self.saved.contains_key(*k))
    }

    /// The changes of this save and of a later one (`newer`), as one:
    /// for a source that the first did not reach (its update failed).
    pub fn then(mut self, newer: Changes) -> Changes {
        let removed: Vec<ResKey> = newer.removed().copied().collect();
        for (key, was) in newer.base {
            // (As it was before the first; new in the first, it was not.)
            if !self.base.contains_key(&key) && !self.saved.contains_key(&key) {
                self.base.insert(key, was);
            }
        }
        for key in &removed {
            self.saved.shift_remove(key);
        }
        self.saved.extend(newer.saved);
        self
    }
}

/// What an update of a hak's source did.
#[derive(Debug)]
pub struct Updated {
    /// The target updated.
    pub target: String,
    pub report: SaveReport,
    /// How many of the hak's resources were taken.
    pub taken: usize,
    pub warnings: Vec<String>,
}

/// Takes `changes` into the source at `root`: into `target`, by default
/// the target that packs a file named `packed` (`cep_custom.hak`). Only
/// the files of the resources changed are written or removed.
pub fn update(
    root: &Path,
    target: Option<&str>,
    packed: &str,
    changes: &Changes,
) -> Result<Updated, String> {
    let shown = |e: crate::ModuleError| e.to_string();
    let (mut project, current) = Project::open_packing(root, target, packed).map_err(shown)?;
    let (report, taken) =
        project.unpack(&current, &changes.saved, Some(&changes.base)).map_err(shown)?;
    Ok(Updated { target: project.target.clone(), report, taken, warnings: project.warnings })
}

/// Unpacks the whole hak at `hak` into the source at `root` (into
/// `target`, by default the target that packs a file named `packed`): the
/// source becomes the hak, as `nasher unpack --removeDeleted` makes it.
/// For a save whose changes could not be read back, so [`update`] has
/// nothing to take (the owner's ruling on review 5.16's VW5).
pub fn unpack_whole(
    root: &Path,
    target: Option<&str>,
    packed: &str,
    hak: &Path,
) -> Result<Updated, String> {
    use mg_resman::Container as _;
    let shown = |e: crate::ModuleError| e.to_string();
    let archive =
        mg_resman::ErfContainer::open(hak).map_err(|e| format!("{}: {e}", hak.display()))?;
    let mut keys: Vec<ResKey> = archive.keys().collect();
    keys.sort();
    let mut saved = Resources::default();
    for key in keys {
        let bytes = archive.read_anywhere(&key).map_err(|e| format!("{key}: {e}"))?;
        saved.insert(key, bytes.into_owned().into());
    }
    let (mut project, current) = Project::open_packing(root, target, packed).map_err(shown)?;
    let (report, taken) = project.unpack(&current, &saved, None).map_err(shown)?;
    Ok(Updated { target: project.target.clone(), report, taken, warnings: project.warnings })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hak_edit::{Hak, Source};
    use std::sync::Arc;

    const CFG: &str = "[package]\n  [package.rules]\n  \"*\" = \"src\"\n\n\
        [target]\nname = \"default\"\nfile = \"m.mod\"\n  [target.sources]\n  \
        include = \"src/**/*\"\n\n\
        [target]\nname = \"cep\"\nfile = \"build/cep_custom.hak\"\n  [target.sources]\n  \
        include = \"hak/**/*\"\n  [target.rules]\n  \"*\" = \"hak\"\n";

    fn key(name: &str) -> ResKey {
        crate::hak_edit::key_for(name).unwrap()
    }

    fn bytes(text: &str) -> Source {
        Source::Bytes(Arc::from(text.as_bytes()))
    }

    /// A save takes into the source only what it changed: a resource
    /// changed is written, one taken out removed, one added put where
    /// the target's rules say; a file changed in the source since the
    /// hak was packed stays as it is. The target is the one whose file
    /// is the hak's.
    #[test]
    fn a_save_updates_the_hak_s_source_with_what_it_changed() {
        let root = mg_testkit::scratch_dir("hak-source-update");
        std::fs::write(root.join("nasher.cfg"), CFG).unwrap();
        std::fs::create_dir_all(root.join("hak")).unwrap();
        std::fs::create_dir_all(root.join("src")).unwrap();
        for name in ["a", "b", "c"] {
            std::fs::write(root.join(format!("hak/{name}.2da")), format!("{name} packed")).unwrap();
        }
        std::fs::write(root.join("src/m.nss"), "void main() {}").unwrap();
        // (The hak as packed.)
        let path = root.join("cep_custom.hak");
        let mut packed = Hak::new();
        packed
            .add_sources(
                ["a", "b", "c"]
                    .map(|n| (key(&format!("{n}.2da")), bytes(&format!("{n} packed"))))
                    .to_vec(),
            )
            .unwrap();
        packed.save(Some(&path)).unwrap();
        // The source changed since (a pull); the editor changes a, takes
        // out b, and adds d.
        std::fs::write(root.join("hak/c.2da"), "c pulled").unwrap();
        let mut hak = Hak::open(&path).unwrap();
        hak.add_sources(vec![(key("a.2da"), bytes("a edited")), (key("d.2da"), bytes("d new"))])
            .unwrap();
        hak.remove(&[key("b.2da")]);
        let saving = hak.saving(None).unwrap();
        let changes = saving.changes().unwrap();
        let names = |r: &Resources| r.keys().map(ToString::to_string).collect::<Vec<_>>();
        assert_eq!(names(&changes.saved), ["a.2da", "d.2da"]);
        assert_eq!(names(&changes.base), ["a.2da", "b.2da"], "only those changed are read");
        assert_eq!(changes.removed().map(ToString::to_string).collect::<Vec<_>>(), ["b.2da"]);
        hak.saved(saving.write(&mut |_| true).unwrap().unwrap()).unwrap();
        let updated = update(&root, None, "cep_custom.hak", &changes).unwrap();
        assert_eq!(updated.target, "cep");
        assert_eq!(updated.taken, 2);
        let read = |p: &str| std::fs::read_to_string(root.join(p)).ok();
        assert_eq!(read("hak/a.2da").as_deref(), Some("a edited"));
        assert_eq!(read("hak/b.2da"), None, "taken out");
        assert_eq!(read("hak/d.2da").as_deref(), Some("d new"), "where the rules put it");
        assert_eq!(read("hak/c.2da").as_deref(), Some("c pulled"), "the pull kept");
        assert_eq!(read("src/m.nss").as_deref(), Some("void main() {}"), "the module's left");
        assert_eq!(updated.report.written.len(), 2, "{:?}", updated.report);
        assert_eq!(updated.report.removed.len(), 1, "{:?}", updated.report);
        // A save that changed nothing reads nothing and changes nothing.
        let none = hak.saving(None).unwrap().changes().unwrap();
        assert!(none.is_empty());
        // A hak no target packs is an error that says so.
        let e = update(&root, None, "other.hak", &changes).unwrap_err();
        assert!(e.contains("no target packs other.hak"), "{e}");
        // A target named is taken as named.
        let e = update(&root, Some("nope"), "cep_custom.hak", &changes).unwrap_err();
        assert!(e.contains("no target \"nope\""), "{e}");
    }

    /// The whole hak unpacked into its source (a save whose changes could
    /// not be read back, review 5.16's VW5): the source becomes the hak,
    /// a file it has of no resource of the hak's taken away, the module's
    /// own files left.
    #[test]
    fn the_whole_hak_is_unpacked_into_its_source() {
        let root = mg_testkit::scratch_dir("hak-source-whole");
        std::fs::write(root.join("nasher.cfg"), CFG).unwrap();
        std::fs::create_dir_all(root.join("hak")).unwrap();
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("hak/a.2da"), "a old").unwrap();
        std::fs::write(root.join("hak/gone.2da"), "not the hak's").unwrap();
        std::fs::write(root.join("src/m.nss"), "void main() {}").unwrap();
        let path = root.join("cep_custom.hak");
        let mut hak = Hak::new();
        hak.add_sources(vec![(key("a.2da"), bytes("a saved")), (key("b.2da"), bytes("b saved"))])
            .unwrap();
        hak.save(Some(&path)).unwrap();
        let done = unpack_whole(&root, None, "cep_custom.hak", &path).unwrap();
        assert_eq!((done.target.as_str(), done.taken), ("cep", 2));
        let read = |p: &str| std::fs::read_to_string(root.join(p)).ok();
        assert_eq!(read("hak/a.2da").as_deref(), Some("a saved"));
        assert_eq!(read("hak/b.2da").as_deref(), Some("b saved"));
        assert_eq!(read("hak/gone.2da"), None, "the source is the hak");
        assert_eq!(read("src/m.nss").as_deref(), Some("void main() {}"), "the module's left");
        let e = unpack_whole(&root, None, "cep_custom.hak", &root.join("none.hak")).unwrap_err();
        assert!(e.contains("none.hak"), "{e}");
    }

    /// The changes of two saves as one, for a source the first did not
    /// reach: each resource's base is what it was before the first; one
    /// new in the first and taken out in the second is not in the source.
    #[test]
    fn two_saves_changes_are_one() {
        let res = |pairs: &[(&str, &str)]| -> Resources {
            pairs.iter().map(|(k, v)| (key(k), Arc::from(v.as_bytes()))).collect()
        };
        let first = Changes {
            saved: res(&[("a.2da", "a1"), ("n.2da", "n1"), ("x.2da", "x1")]),
            base: res(&[("a.2da", "a0"), ("b.2da", "b0"), ("x.2da", "x0")]),
        };
        let second = Changes {
            saved: res(&[("a.2da", "a2"), ("c.2da", "c2")]),
            base: res(&[("a.2da", "a1"), ("n.2da", "n1"), ("c.2da", "c0"), ("x.2da", "x1")]),
        };
        let both = first.then(second);
        let text = |r: &Resources| {
            r.iter().map(|(k, v)| format!("{k}={}", String::from_utf8_lossy(v))).collect::<Vec<_>>()
        };
        assert_eq!(text(&both.saved), ["a.2da=a2", "c.2da=c2"]);
        assert_eq!(text(&both.base), ["a.2da=a0", "b.2da=b0", "x.2da=x0", "c.2da=c0"]);
        let removed: Vec<String> = both.removed().map(ToString::to_string).collect();
        assert_eq!(removed, ["b.2da", "x.2da"]);
    }
}
