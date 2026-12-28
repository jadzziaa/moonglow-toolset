//! The colors written into the code (`Color32::from_rgb` and its kin,
//! and the named ones, `Color32::WHITE`), held to a list, exactly: the interface's own colors (fills, borders, text,
//! selection, hover) are the theme's tokens (`mg_uikit::tokens`,
//! `ui.tokens()`), which follow Options › Appearance › Theme. What may
//! keep colors of its own is a view's picture (the 3D views' handles,
//! outlines and overlays), the game's look (NUI windows, Aurora's faction
//! colors), data (a color typed, read or picked) and the tests. A file
//! that adds one says why here, or takes a token.

/// Each file that writes colors of its own, how many, and why.
const KEPT: &[(&str, usize, &str)] = &[
    ("area_grass.rs", 1, "the light ground behind a grass texture's tufts (a picture)"),
    (
        "area_view.rs",
        48,
        "outlines (an encounter's own color too, a trap's the game's red), kind colors, labels and the pale waypoint guide over the 3D view, plus the guide test's black edge",
    ),
    (
        "area_view/bar.rs",
        6,
        "the handles' own colors in the Status Bar hints' glyphs (the 3D view's, as in both themes)",
    ),
    (
        "area_view/walk_overlay.rs",
        4,
        "walkable and blocked ground over the 3D view and the two colors in the projection test",
    ),
    ("bake_view.rs", 2, "the walkmeshes before and after, drawn over the 3D view"),
    ("icons.rs", 1, "its tests"),
    (
        "color_button.rs",
        15,
        "colors typed, parsed and picked (data, the picker's swatches too), the hex field's measure, and its tests",
    ),
    ("dialog_view.rs", 1, "the speakers' colors of Options › Conversation (data)"),
    ("faction_view.rs", 3, "Aurora's hostile, neutral and friendly colors (the game's look)"),
    ("minimap.rs", 2, "the minimap's frame over the 3D view"),
    ("browser.rs", 2, "its tests"),
    ("options.rs", 4, "its tests"),
    ("script_layout.rs", 5, "its tests"),
    ("paint_mode.rs", 2, "the brush's circle and eraser over the 3D view"),
    ("plugins.rs", 1, "a plugin choice's color swatch (data)"),
    ("terrain_mode.rs", 5, "the tile cursors over the 3D view"),
    (
        "tile_select.rs",
        7,
        "the tileset's own toolset color, tile cursors over the view, and a swatch's dark outline",
    ),
    ("widgets.rs", 1, "a PLT palette's tones (data)"),
    ("script_view.rs", 7, "the script colors of Options › Script Editor (data), and its tests"),
    ("blueprint/situated.rs", 5, "transition destinations marked on the area's map (a picture)"),
    ("mg-nui-preview/src/draw.rs", 2, "NUI draw lists as the game draws them"),
    ("mg-nui-preview/src/preview.rs", 2, "NUI windows as the game draws them"),
    ("mg-nui-preview/src/preview/chart.rs", 3, "NUI windows as the game draws them"),
    ("mg-nui-preview/src/preview/color_picker.rs", 5, "NUI windows as the game draws them"),
    ("mg-nui-preview/src/preview/combo.rs", 1, "NUI windows as the game draws them"),
    ("mg-nui-preview/src/preview/picture.rs", 1, "NUI windows as the game draws them"),
    ("mg-nui-preview/src/preview/typeset.rs", 3, "NUI windows as the game draws them"),
    ("mg-nui-preview/src/skin.rs", 18, "NUI windows as the game draws them, and its tests"),
    ("mg-nui-preview/src/preview/node.rs", 11, "NUI windows as the game draws them"),
    ("mg-nui-preview/src/preview/sliders.rs", 1, "NUI windows as the game draws them"),
    ("mg-nui-preview/src/preview/stage.rs", 10, "the game's screen behind a NUI window"),
    ("mg-nui-preview/src/preview/tests/canvas.rs", 3, "tests"),
    ("mg-nui-preview/src/preview/tests/native.rs", 1, "tests"),
];

/// Named colors that are no color of the interface, by what is on their
/// line: not counted.
const NOT_COLORS: &[(&str, &str)] = &[
    (
        "layout_no_wrap(",
        "a text laid out only to be measured (its width): the color is never drawn",
    ),
    (".image(", "an image's tint: white draws the picture as it is"),
];

/// Named colors that are never a color: egui's `PLACEHOLDER` (the
/// widget's own text color takes its place) and `TRANSPARENT` (nothing).
const NOT_A_COLOR: &[&str] = &["PLACEHOLDER", "TRANSPARENT"];

/// How many colors `text` writes of its own: each of `Color32`'s
/// constructors named (called or not: `let rgb = Color32::from_rgb;`
/// would hide every color made with `rgb(..)`, [`aliased`]), and each of
/// its named colors (`Color32::WHITE`), but those [`NOT_A_COLOR`] and those
/// on a line [`NOT_COLORS`] says is no color of the interface.
fn written(text: &str) -> usize {
    text.lines()
        .map(|line| {
            let constructors = line.matches("Color32::from_").count();
            let measured = NOT_COLORS.iter().any(|(on, _)| line.contains(on));
            let named = named_colors(line).filter(|c| !NOT_A_COLOR.contains(c)).count();
            constructors + if measured { 0 } else { named }
        })
        .sum()
}

/// The named colors on `line` (`WHITE` of `Color32::WHITE`).
fn named_colors(line: &str) -> impl Iterator<Item = &str> {
    line.match_indices("Color32::").filter_map(|(at, m)| {
        let rest = &line[at + m.len()..];
        let end = rest.find(|c: char| !(c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit()));
        let name = &rest[..end.unwrap_or(rest.len())];
        (!name.is_empty() && name.starts_with(|c: char| c.is_ascii_uppercase())).then_some(name)
    })
}

/// A constructor named and not called (an alias), whose colors would not
/// be counted: `Color32::from_rgb` not followed by `(`.
fn aliased(text: &str) -> bool {
    text.match_indices("Color32::from_").any(|(at, m)| {
        let rest = &text[at + m.len()..];
        let name = rest.trim_start_matches(|c: char| c.is_ascii_lowercase() || c == '_');
        !name.starts_with('(')
    })
}

#[test]
fn no_interface_color_is_written_into_the_code() {
    let mut kept: std::collections::BTreeMap<_, _> =
        KEPT.iter().map(|&(file, count, _)| (file, count)).collect();
    assert_eq!(kept.len(), KEPT.len(), "duplicate color allowance");
    let mut wrong = Vec::new();
    for (file, text) in crate::editor_sources::files(false) {
        let name = file.strip_prefix("mg-ui/src/").unwrap_or(file);
        if name == "chrome_colors.rs" {
            continue;
        }
        if aliased(text) {
            wrong.push(format!("{name}: a color constructor named without a call (an alias)"));
        }
        let n = written(text);
        let kept = kept.remove(name).unwrap_or_default();
        // (Exactly: one taken out lowers the count kept, so that none
        // goes back in unseen.)
        if n != kept {
            wrong.push(format!(
                "{name}: {n} colors written, {kept} kept (a token of the theme, or a reason here)"
            ));
        }
    }
    for name in kept.keys() {
        wrong.push(format!("{name}: missing file with a color allowance"));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn constructors_named_colors_and_aliases_are_counted() {
    assert_eq!(written("Color32::from_rgb(1, 2, 3)"), 1);
    assert_eq!(written("let rgb = Color32::from_rgb;"), 1);
    assert!(aliased("let rgb = Color32::from_rgb;"));
    assert!(!aliased("Color32::from_rgb(1, 2, 3)"));
    assert_eq!(written("(egui::Color32::YELLOW, egui::Color32::BLACK)"), 2);
    assert_eq!(written("Color32::TRANSPARENT; Color32::PLACEHOLDER"), 0);
    assert_eq!(written("f.layout_no_wrap(t, font, egui::Color32::WHITE)"), 0);
    assert_eq!(written("painter.image(id, rect, uv, egui::Color32::WHITE);"), 0);
    assert_eq!(written("Stroke::new(1.0, egui::Color32::WHITE)"), 1);
}
