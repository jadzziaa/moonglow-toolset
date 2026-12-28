//! The editor and the code it shares with other programs. Source checks
//! that enforce a kit rule on its callers leave out the kit itself.

use std::path::Path;
use std::sync::OnceLock;

pub(crate) fn files(include_kit: bool) -> impl Iterator<Item = (&'static str, &'static str)> {
    static FILES: OnceLock<Vec<(String, String)>> = OnceLock::new();
    let files = FILES.get_or_init(|| {
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let mut files = Vec::new();
        let mut dirs = Vec::new();
        // Include each new UI crate automatically. The resource index is
        // shared editor code too, but deliberately has no UI dependency.
        for entry in std::fs::read_dir(crates).unwrap() {
            let root = entry.unwrap().path();
            let manifest = root.join("Cargo.toml");
            if !manifest.is_file() {
                continue;
            }
            let package: toml::Table = std::fs::read_to_string(manifest).unwrap().parse().unwrap();
            if root.ends_with("mg-search")
                || package.get("dependencies").is_some_and(|deps| {
                    deps.get("egui").is_some() || deps.get("mg-uikit").is_some()
                })
            {
                dirs.push(root.join("src"));
            }
        }
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|ext| ext == "rs") {
                    let file =
                        path.strip_prefix(crates).unwrap().to_string_lossy().replace('\\', "/");
                    files.push((file, std::fs::read_to_string(path).unwrap()));
                }
            }
        }
        files.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        files
    });
    files
        .iter()
        .filter(move |(name, _)| include_kit || !name.starts_with("mg-uikit/"))
        .map(|(name, text)| (name.as_str(), text.as_str()))
}
