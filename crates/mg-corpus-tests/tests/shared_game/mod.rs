//! Shared `GameData` opener for `mg-corpus-tests` group binaries: reuses the
//! immutable base KEY/BIF archives (`mg_testkit::shared_resman`) and the
//! read-only `dialog.tlk` across every test in a group binary.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use mg_resman::GameInstall;
use mg_rules::GameData;
use mg_tlk::Tlk;

/// Opens [`GameData`] for `install`, sharing the base KEY/BIF archives and the
/// base `dialog.tlk` across tests in this binary.
#[allow(dead_code)]
pub(crate) fn open_install(install: &GameInstall) -> GameData {
    static TLK: mg_testkit::Shared<(PathBuf, String), Arc<Tlk>> = mg_testkit::Shared::new();
    let rm = mg_testkit::shared_resman(install).unwrap();
    let key = (install.root.clone(), install.language.clone());
    let tlk = TLK.get(&key, || Arc::new(GameData::open_tlk(install).unwrap()));
    GameData::with_shared_tlk(rm, tlk)
}

/// Opens [`GameData`] for the English base install at `root`, sharing its
/// immutable base resources and talk table across tests in this binary.
#[allow(dead_code)]
pub(crate) fn open(root: &Path) -> GameData {
    open_install(&GameInstall::new(root, None, "en"))
}
