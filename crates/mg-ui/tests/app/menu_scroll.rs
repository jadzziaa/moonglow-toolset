//! Every menu scrolls where it is taller than the window (ruling EM-2 A):
//! the kit's [`mg_uikit::menu_scroll`] holds each menu's rows, so the
//! code of the app and the kit builds no egui menu without it.

/// What opens an egui menu: a popup menu, a context menu, a menu bar's
/// menu, a submenu, a response's own context menu.
const OPENERS: &[&str] = &[
    "Popup::menu(",
    "Popup::context_menu(",
    "Popup::from_response(",
    "MenuButton::new(",
    "SubMenu::new(",
    "SubMenu::default(",
    ".context_menu(|",
    ".menu_button(",
];

/// Openers that need no scroll of their own, with why.
const EXEMPT: &[(&str, &str)] = &[
    // The kit's header menu, which shows its rows through `menu_scroll`.
    ("mg-ui/src/area_view/header.rs", "out.context_menu(|"),
];

/// The lines around an opener its menu's rows are shown in: from two
/// lines above it to 40 below.
const ABOVE: usize = 2;
const BELOW: usize = 40;

/// Each opener of a menu in the source of `mg-ui` and `mg-uikit` has the
/// kit's scroll (`show_menu` or `menu_scroll`) within the lines that show
/// its rows.
#[test]
fn every_menu_goes_through_the_kit_s_scroll() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for krate in ["mg-ui/src", "mg-uikit/src"] {
        let mut dirs = vec![root.join(krate)];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    files.push(path);
                }
            }
        }
    }
    let mut missing = Vec::new();
    for path in &files {
        let text = std::fs::read_to_string(path).unwrap();
        let name = path.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let code = line.split("//").next().unwrap_or_default();
            let Some(opener) = OPENERS.iter().find(|o| code.contains(*o)) else { continue };
            if EXEMPT.iter().any(|(f, needle)| name == *f && code.contains(needle)) {
                continue;
            }
            let around = &lines[i.saturating_sub(ABOVE)..(i + BELOW).min(lines.len())];
            if !around.iter().any(|l| l.contains("show_menu") || l.contains("menu_scroll")) {
                missing.push(format!("{name}:{}: {opener}", i + 1));
            }
        }
    }
    assert!(files.len() > 100, "the sources found: {}", files.len());
    assert!(missing.is_empty(), "menus without the kit's scroll:\n{}", missing.join("\n"));
}
