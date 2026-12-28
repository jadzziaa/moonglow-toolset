//! The editor and the code it shares with other programs. Source checks
//! that enforce a kit rule on its callers leave out the kit itself.

use std::path::Path;
use std::sync::OnceLock;

pub(crate) fn files(include_kit: bool) -> impl Iterator<Item = (&'static str, &'static str)> {
    static FILES: OnceLock<Vec<(String, String)>> = OnceLock::new();
    let files = FILES.get_or_init(|| {
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let mut files = Vec::new();
        for name in ["mg-ui", "mg-nui-preview", "mg-search", "mg-uikit"] {
            let mut dirs = vec![crates.join(name).join("src")];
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
        }
        files.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        files
    });
    files
        .iter()
        .filter(move |(name, _)| include_kit || !name.starts_with("mg-uikit/"))
        .map(|(name, text)| (name.as_str(), text.as_str()))
}
