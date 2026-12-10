//! The shipped modules as the area tests walk them: each opened over its
//! haks and the game.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use mg_module::Module;
use mg_render::Gpu;
use mg_resman::GameInstall;
use mg_rules::GameData;
use mg_testkit::{bundled_modules, sweep};

/// A fresh GPU handle sharing one headless device and its cached built-in
/// pipelines across the `areas` group, for callers that already hold the GPU
/// lock (such as `mg_testkit::gpu::alone()`).
pub(crate) fn shared_gpu() -> Option<Gpu> {
    static BASE: OnceLock<Option<Gpu>> = OnceLock::new();
    let base = BASE.get_or_init(|| {
        let g = Gpu::headless();
        if g.is_none() {
            eprintln!("skipped: no GPU adapter");
        }
        g
    });
    base.as_ref().map(Gpu::fresh)
}

/// Acquires the shared GPU lock and returns a fresh GPU handle backed by the
/// group's single headless device and cached built-in pipelines.
pub(crate) fn gpu() -> Option<Gpu> {
    mg_testkit::gpu::hold();
    shared_gpu()
}

/// One shipped module and the game's data with it and its haks on top.
pub(crate) struct Opened {
    /// The module's file name without its extension.
    pub name: String,
    pub path: PathBuf,
    pub module: Module,
    pub game: GameData,
    /// The module's haks, as it names them.
    pub haks: Vec<String>,
    /// Those of them the install doesn't have.
    pub missing_haks: Vec<String>,
}

/// Calls `each` with every shipped module (every sixth unless the run is
/// full), opened.
pub(crate) fn shared_game(root: &Path) -> GameData {
    crate::shared_game::open(root)
}

/// Calls each with every shipped module (every sixth unless the run is
/// full), opened.
pub(crate) fn each_module(root: &Path, mut each: impl FnMut(&Opened)) {
    let install = GameInstall::new(root, None, "en");
    for path in sweep(bundled_modules(root), 6) {
        let module = Module::open(&path).unwrap();
        let mut game = shared_game(root);
        let haks = module.haks().unwrap();
        let (missing_haks, wrong) = module.stack_onto(&mut game.resman, &install);
        assert!(wrong.is_none(), "{}: {wrong:?}", path.display());
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        each(&Opened { name, path, module, game, haks, missing_haks });
    }
}
