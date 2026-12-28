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
const EXEMPT: &[(&str, &str)] = &[];

/// The lines around an opener its menu's rows are shown in: from two
/// lines above it to 40 below.
const ABOVE: usize = 2;
const BELOW: usize = 40;

/// Each menu opener in the editor, its shared crates and the kit has the
/// kit's scroll (`show_menu`, `menu_scroll` or `keyed_menu`) within the
/// lines that show its rows.
#[test]
fn every_menu_goes_through_the_kit_s_scroll() {
    let mut missing = Vec::new();
    for (name, text) in crate::editor_sources::files(true) {
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let code = line.split("//").next().unwrap_or_default();
            let Some(opener) = OPENERS.iter().find(|o| code.contains(*o)) else { continue };
            if EXEMPT.iter().any(|(f, needle)| name == *f && code.contains(needle)) {
                continue;
            }
            let around = &lines[i.saturating_sub(ABOVE)..(i + BELOW).min(lines.len())];
            let kit =
                |l: &&str| ["show_menu", "menu_scroll", "keyed_menu"].iter().any(|k| l.contains(k));
            if !around.iter().any(kit) {
                missing.push(format!("{name}:{}: {opener}", i + 1));
            }
        }
    }
    assert!(missing.is_empty(), "menus without the kit's scroll:\n{}", missing.join("\n"));
}
