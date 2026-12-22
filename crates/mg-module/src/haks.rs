//! Hak conflict analysis (Module Properties › Custom Content › Check for
//! Conflicts): every resource the module's haks provide, the ones several
//! haks provide, and the base-game resources they override.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

use mg_resman::{Container, ErfContainer, GameInstall, LayerClass, ResKey, ResMan};

use crate::ModuleError;

/// Where each hak resource comes from, in hak priority order.
#[derive(Debug, Clone, Default)]
pub struct HakReport {
    /// The haks in `Mod_HakList` order with the file found for each
    /// (`None`: not found where the game looks, [`GameInstall::hak_dirs`]).
    pub haks: Vec<(String, Option<PathBuf>)>,
    /// What is said of each hak not found ([`GameInstall::hak_not_found`]:
    /// a file of its name in another case, which the game doesn't open on
    /// Linux, where there is one).
    pub not_found: BTreeMap<String, String>,
    /// Every resource in any hak, with the haks that contain it (highest
    /// priority first; the first one wins in the game).
    pub resources: BTreeMap<ResKey, Vec<String>>,
    /// Hak resources that also exist in the base game.
    pub overrides: BTreeMap<ResKey, Vec<String>>,
}

impl HakReport {
    /// Resources provided by more than one hak.
    pub fn conflicts(&self) -> impl Iterator<Item = (&ResKey, &Vec<String>)> {
        self.resources.iter().filter(|(_, haks)| haks.len() > 1)
    }

    /// The text report Aurora's "Report Resources and Conflicts..." saves.
    pub fn to_text(&self) -> String {
        let mut s = String::new();
        let _ = writeln!(s, "Hak paks (highest priority first):");
        for (name, path) in &self.haks {
            match path {
                Some(p) => _ = writeln!(s, "  {name}  ({})", p.display()),
                None => _ = writeln!(s, "  {name}  (NOT FOUND)"),
            }
            // (A file of its name in another case: what to do.)
            let plain = format!("hak {name} not found");
            if let Some(said) = self.not_found.get(name).filter(|s| **s != plain) {
                _ = writeln!(s, "    {said}");
            }
        }
        let section =
            |s: &mut String,
             title: &str,
             rows: &mut dyn Iterator<Item = (&ResKey, &Vec<String>)>| {
                let _ = writeln!(s, "\n{title}:");
                let mut n = 0;
                for (k, haks) in rows {
                    let _ = writeln!(s, "  {k}\t{}", haks.join(", "));
                    n += 1;
                }
                if n == 0 {
                    let _ = writeln!(s, "  (none)");
                }
            };
        section(&mut s, "Conflicting resources", &mut self.conflicts());
        section(&mut s, "Overridden standard resources", &mut self.overrides.iter());
        section(&mut s, "Complete resource list", &mut self.resources.iter());
        s
    }
}

/// Analyses the given haks (in `Mod_HakList` order) against the base game.
pub fn hak_report(install: &GameInstall, names: &[String]) -> Result<HakReport, ModuleError> {
    Ok(hak_report_with(install, names, &mut |_, _| true)?.unwrap_or_default())
}

/// [`hak_report`], saying how far it is: `step(done, total)` before each
/// hak is read (and once at the end, `total` of `total`), the report
/// called off (`Ok(None)`) where it says `false`, the haks after it not
/// read.
pub fn hak_report_with(
    install: &GameInstall,
    names: &[String],
    step: &mut dyn FnMut(usize, usize) -> bool,
) -> Result<Option<HakReport>, ModuleError> {
    let total = names.len();
    if !step(0, total) {
        return Ok(None);
    }
    let base = ResMan::for_game(&install.as_player())
        .map_err(|e| ModuleError::Archive { path: install.root.clone(), message: e.to_string() })?;
    let mut report = HakReport::default();
    for (n, name) in names.iter().enumerate() {
        if !step(n, total) {
            return Ok(None);
        }
        let path = install.find_hak(name);
        report.haks.push((name.clone(), path.clone()));
        let Some(path) = path else {
            report.not_found.insert(name.clone(), install.hak_not_found(name));
            continue;
        };
        let hak = ErfContainer::open(&path)
            .map_err(|e| ModuleError::Archive { path: path.clone(), message: e.to_string() })?;
        for k in hak.keys() {
            report.resources.entry(k).or_default().push(name.clone());
        }
    }
    let in_base = |k: &ResKey| base.find_where(k, |l| l.class == LayerClass::Key).is_some();
    report.overrides =
        report.resources.iter().filter(|(k, _)| in_base(k)).map(|(k, v)| (*k, v.clone())).collect();
    step(total, total);
    Ok(Some(report))
}

#[cfg(test)]
mod tests {
    use mg_core::ResType;

    use super::*;

    /// A hak is found where the game finds it: in the user's folder, in a
    /// Steam Workshop item (when those are read), in the install.
    #[test]
    fn a_hak_is_found_in_a_workshop_item() {
        let lib = mg_testkit::scratch_dir("haks-workshop");
        let root = lib.join("steamapps/common/Neverwinter Nights");
        let item = lib.join("steamapps/workshop/content/704450/123");
        let user = lib.join("user");
        for d in [root.join("data/hk"), item.join("hak"), user.join("hak")] {
            std::fs::create_dir_all(d).unwrap();
        }
        let hak = |path: PathBuf, resource: &str| {
            let key = ResKey::parse(resource, ResType::TWODA).unwrap();
            let mut w = mg_erf::ErfWriter::new(*b"HAK ");
            w.add(key.resref, key.restype, b"2DA V2.0\n".to_vec()).unwrap();
            std::fs::write(path, w.to_bytes().unwrap()).unwrap();
        };
        hak(user.join("hak/mine.hak"), "mine");
        hak(item.join("hak/shared.hak"), "shared");
        hak(root.join("data/hk/stock.hak"), "stock");
        let names = ["mine", "shared", "stock", "nowhere"].map(String::from);
        let mut install = GameInstall::new(&root, Some(user.clone()), "en");
        let found = |install: &GameInstall| -> Vec<bool> {
            hak_report(install, &names).unwrap().haks.iter().map(|(_, p)| p.is_some()).collect()
        };
        assert_eq!(found(&install), [true, false, true, false]);
        install.workshop = true;
        assert_eq!(found(&install), [true, true, true, false]);
        // One place finds a hak's file, the user's own first.
        assert_eq!(install.find_hak("mine"), Some(user.join("hak/mine.hak")));
        assert_eq!(install.find_hak("stock"), Some(root.join("data/hk/stock.hak")));
        assert_eq!(install.find_hak("nowhere"), None);
        assert_eq!(install.user_hak_dir(), Some(user.join("hak")));
        hak(user.join("hak/stock.hak"), "stock");
        assert_eq!(install.find_hak("stock"), Some(user.join("hak/stock.hak")));
        // Layered as the game has them: the user's and a Workshop item's
        // over the install's own.
        let mut rm = mg_resman::ResMan::new();
        std::fs::write(user.join("hak/broken.hak"), b"broken").unwrap();
        let (missing, error) = rm.mount_haks(&install, &["shared", "broken", "mine", "nowhere"]);
        assert!(error.unwrap().to_string().contains("broken.hak"));
        assert_eq!(missing, ["nowhere"]);
        std::fs::remove_file(user.join("hak/stock.hak")).unwrap();
        rm.add_haks(&install, &["stock"]).unwrap();
        let priority =
            |label: &str| rm.layers().iter().find(|l| l.label == label).map(|l| l.priority);
        assert_eq!(priority("hak:shared"), Some(mg_resman::priority::HAK_USER));
        assert_eq!(priority("hak:mine"), Some(mg_resman::priority::HAK_USER));
        assert_eq!(priority("hak:stock"), Some(mg_resman::priority::HAK));
    }

    /// The report says how far it is, a hak at a time, and stops where it
    /// is called off: the haks after it are not read (one that could not
    /// be opened stops it with an error where it is read).
    #[test]
    fn the_report_says_how_far_it_is_and_stops_when_called_off() {
        let lib = mg_testkit::scratch_dir("haks-called-off");
        let root = lib.join("nwn");
        let user = lib.join("user");
        std::fs::create_dir_all(root.join("data/hk")).unwrap();
        std::fs::create_dir_all(user.join("hak")).unwrap();
        for name in ["a", "b"] {
            let key = ResKey::parse(name, ResType::TWODA).unwrap();
            let mut w = mg_erf::ErfWriter::new(*b"HAK ");
            w.add(key.resref, key.restype, b"2DA V2.0\n".to_vec()).unwrap();
            std::fs::write(user.join(format!("hak/{name}.hak")), w.to_bytes().unwrap()).unwrap();
        }
        // (Not a hak: reading it fails.)
        std::fs::write(user.join("hak/c.hak"), b"not an erf").unwrap();
        let install = GameInstall::new(&root, Some(user), "en");
        let names = ["a", "b", "c"].map(String::from);
        let mut said = Vec::new();
        let mut stop_at = |n: usize, total: usize| {
            said.push((n, total));
            n < 2
        };
        let r = hak_report_with(&install, &names, &mut stop_at).expect("called off before c");
        assert!(r.is_none(), "called off");
        assert_eq!(said, [(0, 3), (0, 3), (1, 3), (2, 3)], "a hak at a time, c not read");
        assert!(hak_report(&install, &names).is_err(), "c read, whole: an error");
        let two = hak_report_with(&install, &names[..2], &mut |_, _| true).unwrap().unwrap();
        assert_eq!(two.resources.len(), 2);
    }
}
