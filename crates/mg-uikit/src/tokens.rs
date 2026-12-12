//! The color tokens of the redesign: one [`Color32`] for each custom
//! property of the mockups' stylesheet (`moonglow.css`, the `.mg` block,
//! dark) and its light theme (the `.mg.light` block), plus the colors the
//! stylesheet had fixed that need a token of their own for the light
//! theme (the mockup spec, section 12).
//!
//! Three surface levels ([`Tokens::base`] behind, [`Tokens::panel`] the
//! bodies, [`Tokens::bar`] the bars), [`Tokens::title_bar`] for windows'
//! title bars, [`Tokens::raised`] for controls,
//! [`Tokens::inset`] for wells, 1 px lines, one accent. Every text token
//! meets 4.5:1 on the surfaces it is used on in both themes but
//! [`Tokens::text_off`] (disabled); the exceptions the mockups document are
//! in this module's tests.

use egui::Color32;

/// An opaque color from its hex value (`0x15171a`).
const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

/// A color with the stylesheet's alpha (`rgba(21, 23, 26, 0.86)`).
const fn rgba(r: u8, g: u8, b: u8, alpha: f32) -> Color32 {
    Color32::from_rgba_unmultiplied_const(r, g, b, (alpha * 255.0 + 0.5) as u8)
}

/// `raised`'s two values (dark, light), which [`Tokens::title_bar`] shares.
const RAISED: (Color32, Color32) = (hex(0x30353c), hex(0xe5e8ec));

macro_rules! tokens {
    ($( $(#[doc = $doc:literal])* $name:ident: $css:literal = $dark:expr, $light:expr; )*) => {
        /// The theme's colors, one field per token (the stylesheet's custom
        /// property, `--raised-hover` as `raised_hover`). [`Tokens::DARK`]
        /// and [`Tokens::LIGHT`] hold the mockups' values.
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct Tokens {
            $( $(#[doc = $doc])* pub $name: Color32, )*
        }

        impl Tokens {
            /// The dark theme (the default).
            pub const DARK: Tokens = Tokens { $( $name: $dark, )* };
            /// The light theme.
            pub const LIGHT: Tokens = Tokens { $( $name: $light, )* };

            /// Every token's name in the stylesheet (`raised-hover`), in
            /// the order of the fields: the names a theme file
            /// ([`crate::user_theme`]) sets them by.
            pub const NAMES: &'static [&'static str] = &[ $( $css, )* ];

            /// Every token: its custom property's name in the stylesheet
            /// (`raised-hover`) and its value in this theme, in the order
            /// of the fields.
            pub fn all(&self) -> Vec<(&'static str, Color32)> {
                vec![ $( ($css, self.$name), )* ]
            }

            /// The token of the stylesheet's name `name` (`raised-hover`);
            /// `None` for a name that is no token's.
            pub fn get(&self, name: &str) -> Option<Color32> {
                match name {
                    $( $css => Some(self.$name), )*
                    _ => None,
                }
            }

            /// Sets the token of the stylesheet's name `name` to `color`;
            /// false (and nothing set) for a name that is no token's.
            pub fn set(&mut self, name: &str, color: Color32) -> bool {
                match name {
                    $( $css => { self.$name = color; true } )*
                    _ => false,
                }
            }
        }
    };
}

tokens! {
    // --- surfaces
    /// Behind the docks; the 3D view's surround.
    base: "base" = hex(0x15171a), hex(0xdfe3e8);
    /// Dock and editor bodies; windows and popovers.
    panel: "panel" = hex(0x1e2125), hex(0xffffff);
    /// The top bar, tab bars, editor headers, the status bar; table headers.
    bar: "bar" = hex(0x262a2f), hex(0xf3f5f7);
    /// A window's title bar: dialogs' title rows, floating windows' tab
    /// bars and their tabs behind (`raised`'s values, a step above the
    /// body where `bar` is hardly one).
    title_bar: "title-bar" = RAISED.0, RAISED.1;
    /// Buttons, combo boxes, toggles that are off.
    raised: "raised" = RAISED.0, RAISED.1;
    /// The same, hovered.
    raised_hover: "raised-hover" = hex(0x3b414a), hex(0xd8dce1);
    /// Text fields, list wells, the code editor.
    inset: "inset" = hex(0x131518), hex(0xffffff);
    /// The 1 px separators between regions.
    line: "line" = hex(0x0c0d0f), hex(0xcdd3da);
    /// Control borders, rules inside a panel.
    line_soft: "line-soft" = hex(0x383d45), hex(0xdce1e6);
    /// A hovered tree, list or popover row.
    hover_row: "hover-row" = hex(0x2a2e34), hex(0xeef2f6);
    /// The code editor's current line.
    current_line: "current-line" = hex(0x1b1e22), hex(0xf4f8fd);
    /// Under a 3D view's overlays (buttons, labels, the compass ring).
    overlay: "overlay" = rgba(21, 23, 26, 0.86), rgba(255, 255, 255, 0.90);

    // --- text
    /// Primary text, field labels.
    text: "text" = hex(0xe6e8ec), hex(0x14171b);
    /// Secondary text: inactive tabs, read-only values, icons at rest.
    text_2: "text-2" = hex(0xaab0ba), hex(0x363c44);
    /// Weak text: counts, hints, notes, placeholders.
    text_3: "text-3" = hex(0x8a919e), hex(0x4c535b);
    /// Disabled (the one text token under 4.5:1).
    text_off: "text-off" = hex(0x5f6672), hex(0x838a95);

    // --- accent and state
    /// The accent as text, an icon or a line (a focused field's border,
    /// the active tab's top line).
    accent: "accent" = hex(0x62a8ea), hex(0x175896);
    /// Toggled on, the selected row, the main action.
    accent_fill: "accent-fill" = hex(0x1d5488), hex(0x2765a1);
    /// The same, hovered.
    accent_fill_hover: "accent-fill-hover" = hex(0x24629d), hex(0x1f598f);
    /// Text and icons on [`Tokens::accent_fill`].
    on_fill: "on-fill" = hex(0xffffff), hex(0xffffff);
    /// Selection in a 3D view; the modified dot.
    select: "select" = hex(0xffb02e), hex(0xf09000);
    /// Errors (as text: 4.5:1 on panel and bar).
    error: "error" = hex(0xf0666a), hex(0xb4232b);
    /// Warnings.
    warn: "warn" = hex(0xe8a33d), hex(0x8a5000);
    /// Success.
    ok: "ok" = hex(0x4cc35a), hex(0x1b6b2d);
    /// Information.
    info: "info" = hex(0x5b9bd5), hex(0x1f5a98);

    // --- drawn on a thumbnail (the renders keep their dark background in
    // both themes, so these keep one value)
    /// A thumbnail's own render background, (41, 46, 54).
    thumb_bg: "thumb-bg" = hex(0x292e36), hex(0x292e36);
    /// A favorite's bookmark on a tile.
    thumb_flag: "thumb-flag" = hex(0xe8a33d), hex(0xe8a33d);
    /// The "No model" badge on a tile.
    thumb_badge: "thumb-badge" = hex(0xf0666a), hex(0xf0666a);
    /// Its text.
    thumb_badge_text: "thumb-badge-text" = hex(0x15171a), hex(0x15171a);

    // --- shadow (the stylesheet's `--shadow`: a drop shadow and a rim)
    /// The drop shadow under popovers, menus and tooltips (6 px down, 18
    /// px blur), the only shadow there is.
    shadow: "shadow" = rgba(0, 0, 0, 0.55), rgba(28, 34, 44, 0.22);
    /// The 1 px rim of the same shadow, around the popover.
    shadow_rim: "shadow-rim" = rgba(0, 0, 0, 0.4), rgba(28, 34, 44, 0.10);

    // --- the stylesheet's fixed colors given tokens (the spec's section 12)
    /// A toggle or checkbox that is on but disabled (`#22364a`).
    accent_fill_off: "accent-fill-off" = hex(0x22364a), hex(0xc4d4e5);
    /// Its mark or text (dark: [`Tokens::text_off`]).
    on_fill_off: "on-fill-off" = hex(0x5f6672), hex(0x7189a3);
    /// A hovered document or dock tab (`#2b2f35`).
    tab_hover: "tab-hover" = hex(0x2b2f35), hex(0xeef1f4);
    /// The lines between a table's cells (`#25292e`).
    cell_line: "cell-line" = hex(0x25292e), hex(0xe5e9ee);
    /// A table's selected cell, under an accent outline (`#1a2a3a`).
    cell_select: "cell-select" = hex(0x1a2a3a), hex(0xd3e2f2);
    /// A table's cells chosen together (the Table board's `.c.rng`,
    /// `accent-fill` at 45% over the panel; light, as far from its panel).
    cell_range: "cell-range" = rgba(29, 84, 136, 0.45), rgba(39, 101, 161, 0.22);
    /// Text on a status badge (error, warn, ok, info fills; dark
    /// `#15171a`, light white).
    on_status: "on-status" = hex(0x15171a), hex(0xffffff);
    /// Text on [`Tokens::select`]: the 3D view's name tag.
    on_select: "on-select" = hex(0x15171a), hex(0x15171a);
    /// A scroll bar's thumb (dark: [`Tokens::raised_hover`]).
    scroll_thumb: "scroll-thumb" = hex(0x3b414a), hex(0xcdd3da);
    /// The same, hovered or dragged (`#555c67`).
    scroll_thumb_hover: "scroll-thumb-hover" = hex(0x555c67), hex(0xa3abb5);
    /// The hairlines above and below the code editor's current line
    /// (`#262a30`).
    current_line_edge: "current-line-edge" = hex(0x262a30), hex(0xe3e9f1);
    /// Selected text in the code editor (`#264f78`).
    code_select: "code-select" = hex(0x264f78), hex(0xadd6ff);
    /// The line inside a color swatch, around its color.
    swatch_line: "swatch-line" = rgba(0, 0, 0, 0.35), rgba(0, 0, 0, 0.25);
    /// A key cap's fill (dark: [`Tokens::raised`], light:
    /// [`Tokens::inset`]); its border is [`Tokens::line_soft`].
    key_bg: "key-bg" = hex(0x30353c), hex(0xffffff);
    /// A key cap's text (dark: [`Tokens::text`], light: [`Tokens::text_2`]).
    key_text: "key-text" = hex(0xe6e8ec), hex(0x363c44);
    /// A tooltip's fill (dark: [`Tokens::base`], light: [`Tokens::inset`]).
    tooltip_bg: "tooltip-bg" = hex(0x15171a), hex(0xffffff);
    /// A switch's track when off (dark: [`Tokens::raised_hover`]); on, it
    /// is [`Tokens::accent_fill`].
    switch_off: "switch-off" = hex(0x3b414a), hex(0xa9b0b9);
    /// A switch's knob when off (dark: [`Tokens::text_2`]); on, it is
    /// [`Tokens::on_fill`].
    switch_knob: "switch-knob" = hex(0xaab0ba), hex(0xffffff);
    /// A slider's thumb (dark: [`Tokens::text_2`]).
    slider_thumb: "slider-thumb" = hex(0xaab0ba), hex(0xffffff);
    /// A track: a slider's rail past its thumb, a progress bar's and a
    /// meter's ground (dark: [`Tokens::inset`]; light: [`Tokens::line`],
    /// since the light theme's wells are its white panel).
    track: "track" = hex(0x131518), hex(0xcdd3da);
    /// A tree's indent guides: the 1 px lines down the column of each
    /// level's arrow (the Conversation board's `--guide`, `#2c3036`; the
    /// light theme's not on a board, made as far from its panel).
    guide: "guide" = hex(0x2c3036), hex(0xe4e8ed);
    /// The same on a hovered row, over [`Tokens::hover_row`] (on no board:
    /// made as far from it as `guide` is from the panel, so a guide stays
    /// in sight under the pointer).
    guide_hover: "guide-hover" = hex(0x3a3f47), hex(0xccd3db);
    /// The same on the selected row, over [`Tokens::accent_fill`] (the
    /// Conversation board's `rgba(255, 255, 255, 0.18)`).
    guide_on_fill: "guide-on-fill" = rgba(255, 255, 255, 0.18), rgba(255, 255, 255, 0.18);
    /// The ring around a slider's thumb (none in the dark theme).
    slider_thumb_ring: "slider-thumb-ring" = Color32::TRANSPARENT, hex(0x8d949e);
    /// The ring that carries the modified dot ([`Tokens::select`]) on a
    /// light bar (none in the dark theme).
    select_ring: "select-ring" = Color32::TRANSPARENT, hex(0xa35c00);
    /// The compass's north half over a 3D view (the Main board's `#e5484d`;
    /// light: the light board's `cp-n`, [`Tokens::error`]).
    compass_north: "compass-north" = hex(0xe5484d), hex(0xb4232b);
    /// The compass's south half (the Main board's `#aab0ba`, dark
    /// [`Tokens::text_2`]; light: the light board's `cp-s`,
    /// [`Tokens::text_3`]).
    compass_south: "compass-south" = hex(0xaab0ba), hex(0x4c535b);

    // --- the area view's handles (the proposal's section 11.3; the 3D
    // picture is the same in both themes, so these keep one value)
    /// The X arrow and the red tilt ring (about the model's X).
    handle_x: "handle-x" = hex(0xf0566a), hex(0xf0566a);
    /// The same, lit (hovered or held).
    handle_x_lit: "handle-x-lit" = hex(0xff9aa6), hex(0xff9aa6);
    /// The Y arrow and the green tilt ring (about the model's Y).
    handle_y: "handle-y" = hex(0x86d13a), hex(0x86d13a);
    /// The same, lit.
    handle_y_lit: "handle-y-lit" = hex(0xc4f08c), hex(0xc4f08c);
    /// The up arrow.
    handle_z: "handle-z" = hex(0x4d9bff), hex(0x4d9bff);
    /// The same, lit.
    handle_z_lit: "handle-z-lit" = hex(0xa6ccff), hex(0xa6ccff);
    /// The turning ring and the selection's box: the dark theme's
    /// [`Tokens::select`] in both, as the 3D picture is.
    handle_turn: "handle-turn" = hex(0xffb02e), hex(0xffb02e);
    /// The same, lit.
    handle_turn_lit: "handle-turn-lit" = hex(0xffd48a), hex(0xffd48a);
    /// The scale square and its stalk; the pivot dot.
    handle_scale: "handle-scale" = hex(0xeef0f3), hex(0xeef0f3);
    /// The same, lit.
    handle_scale_lit: "handle-scale-lit" = hex(0xffffff), hex(0xffffff);
    /// The dark edge under every line, head and square of a handle.
    handle_edge: "handle-edge" = rgba(0, 0, 0, 0.55), rgba(0, 0, 0, 0.55);
    /// The start location's ring (Aurora's blue, (70, 130, 255)).
    handle_start_ring: "handle-start-ring" = hex(0x4682ff), hex(0x4682ff);
    /// The start location's ring lit (toward white, as the other handles'
    /// lit colors).
    handle_start_ring_lit: "handle-start-ring-lit" = hex(0xa6c2ff), hex(0xa6c2ff);
    /// The start location's arrow (Aurora's red, (235, 40, 40)).
    handle_start_arrow: "handle-start-arrow" = hex(0xeb2828), hex(0xeb2828);
    /// The same, lit.
    handle_start_arrow_lit: "handle-start-arrow-lit" = hex(0xff8f8f), hex(0xff8f8f);
    /// Under a handle's readout or name chip (section 11.5).
    chip: "chip" = rgba(12, 13, 15, 0.86), rgba(255, 255, 255, 0.92);
    /// The chip's 1 px rim (none in the dark theme).
    chip_rim: "chip-rim" = Color32::TRANSPARENT, rgba(20, 23, 27, 0.18);

    // --- the script editor's present colors (Options › Script Editor)
    /// Script text.
    syn_text: "syn-text" = hex(0xe6e8ec), hex(0x14171b);
    /// Comments.
    syn_comment: "syn-comment" = hex(0x6a9955), hex(0x008000);
    /// Preprocessor directives (`#include`).
    syn_directive: "syn-directive" = hex(0xc586c0), hex(0x800080);
    /// Keywords.
    syn_keyword: "syn-keyword" = hex(0x569cd6), hex(0x0000c8);
    /// Numbers.
    syn_number: "syn-number" = hex(0xce9178), hex(0xa31515);
    /// Strings.
    syn_string: "syn-string" = hex(0xce9178), hex(0xa31515);
    /// Constants.
    syn_constant: "syn-constant" = hex(0x4fc1ff), hex(0x0070c1);
    /// Errors.
    syn_error: "syn-error" = hex(0xff0000), hex(0xff0000);

    // --- the viewer's ASCII model colors
    /// Plain text.
    mdl_plain: "mdl-plain" = hex(0xd4d4d4), hex(0x202020);
    /// Structure (`node`, `endnode`).
    mdl_structure: "mdl-structure" = hex(0xc586c0), hex(0xaf00db);
    /// Keywords.
    mdl_keyword: "mdl-keyword" = hex(0x9cdcfe), hex(0x001080);
    /// A keyed value.
    mdl_keyed: "mdl-keyed" = hex(0x4ec9b0), hex(0x267f99);
    /// A node's type.
    mdl_node_type: "mdl-node-type" = hex(0xdcdcaa), hex(0x795e26);
    /// Numbers.
    mdl_number: "mdl-number" = hex(0xb5cea8), hex(0x098658);
    /// Comments.
    mdl_comment: "mdl-comment" = hex(0x6a9955), hex(0x008000);
}

impl Tokens {
    /// These tokens for the controls on a window's title bar
    /// ([`Tokens::title_bar`]): `raised` is the bar's own fill there, so a
    /// button hovered on it takes `raised-hover`.
    pub const fn on_title_bar(self) -> Tokens {
        Tokens { raised: self.raised_hover, ..self }
    }
}

impl Default for Tokens {
    fn default() -> Self {
        Self::DARK
    }
}

impl Tokens {
    /// The text tokens on the surfaces they are used on (the spec's
    /// section 5 and the light theme's ratios): (text, its color, surface,
    /// its color). Every pair meets 4.5:1 in both built-in themes, which
    /// this module's tests hold them to; a user theme's are reported where
    /// they do not ([`crate::user_theme::low_contrast`]). [`Tokens::text_off`]
    /// (disabled) is exempt and in none of them. The last is a selected
    /// row's count: `on-fill` at 85 % over `accent-fill`.
    pub fn text_pairs(&self) -> [(&'static str, Color32, &'static str, Color32); 39] {
        let t = self;
        [
            ("text", t.text, "panel", t.panel),
            ("text", t.text, "bar", t.bar),
            ("text", t.text, "raised", t.raised),
            ("text", t.text, "title-bar", t.title_bar),
            ("text", t.text, "raised-hover", t.raised_hover),
            ("text", t.text, "inset", t.inset),
            ("text", t.text, "base", t.base),
            ("text", t.text, "hover-row", t.hover_row),
            ("text", t.text, "tooltip-bg", t.tooltip_bg),
            ("text-2", t.text_2, "panel", t.panel),
            ("text-2", t.text_2, "bar", t.bar),
            ("text-2", t.text_2, "raised", t.raised),
            ("text-2", t.text_2, "title-bar", t.title_bar),
            ("text-2", t.text_2, "inset", t.inset),
            ("text-3", t.text_3, "panel", t.panel),
            ("text-3", t.text_3, "bar", t.bar),
            ("text-3", t.text_3, "base", t.base),
            ("text-3", t.text_3, "inset", t.inset),
            ("accent", t.accent, "panel", t.panel),
            ("accent", t.accent, "bar", t.bar),
            ("accent", t.accent, "title-bar", t.title_bar),
            ("error", t.error, "panel", t.panel),
            ("error", t.error, "bar", t.bar),
            ("warn", t.warn, "panel", t.panel),
            ("warn", t.warn, "bar", t.bar),
            ("ok", t.ok, "panel", t.panel),
            ("ok", t.ok, "bar", t.bar),
            ("info", t.info, "panel", t.panel),
            ("info", t.info, "bar", t.bar),
            ("on-fill", t.on_fill, "accent-fill", t.accent_fill),
            ("on-fill", t.on_fill, "accent-fill-hover", t.accent_fill_hover),
            ("on-status", t.on_status, "error", t.error),
            ("on-status", t.on_status, "warn", t.warn),
            ("on-status", t.on_status, "ok", t.ok),
            ("on-status", t.on_status, "info", t.info),
            ("on-select", t.on_select, "select", t.select),
            ("key-text", t.key_text, "key-bg", t.key_bg),
            ("thumb-badge-text", t.thumb_badge_text, "thumb-badge", t.thumb_badge),
            ("on-fill", over(t.on_fill, 0.85, t.accent_fill), "accent-fill", t.accent_fill),
        ]
    }
}

/// WCAG 2's contrast ratio of two opaque colors (1 to 21).
pub fn contrast(a: Color32, b: Color32) -> f32 {
    fn luminance(c: Color32) -> f32 {
        let channel = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
    }
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// `top` laid over `under` (`top`'s alpha, unmultiplied, as a browser
/// draws `opacity`), opaque.
pub fn over(top: Color32, alpha: f32, under: Color32) -> Color32 {
    let mix = |t: u8, u: u8| (f32::from(t) * alpha + f32::from(u) * (1.0 - alpha)).round() as u8;
    Color32::from_rgb(mix(top.r(), under.r()), mix(top.g(), under.g()), mix(top.b(), under.b()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The text tokens on the surfaces they are used on (the spec's
    /// section 5 and the light theme's ratios): 4.5:1 or more in both
    /// themes.
    #[test]
    fn text_meets_four_and_a_half_to_one() {
        for (theme, t) in [("dark", Tokens::DARK), ("light", Tokens::LIGHT)] {
            for (fg, a, bg, b) in t.text_pairs() {
                let r = contrast(a, b);
                assert!(r >= 4.5, "{theme}: {fg} on {bg} is {r:.2}:1");
            }
        }
    }

    /// The exceptions the mockups document, held to what they are.
    #[test]
    fn the_documented_exceptions() {
        for (theme, t) in [("dark", Tokens::DARK), ("light", Tokens::LIGHT)] {
            // Disabled text is exempt, and is under 4.5:1 (that is how it
            // reads as disabled).
            for (bg, b) in [
                ("panel", t.panel),
                ("raised", t.raised),
                ("bar", t.bar),
                ("title-bar", t.title_bar),
            ] {
                let r = contrast(t.text_off, b);
                assert!((2.0..4.5).contains(&r), "{theme}: text-off on {bg} is {r:.2}:1");
            }
            // A chevron or a key cap's plus on a control: 3:1, as a
            // graphic.
            let r = contrast(t.text_3, t.raised);
            assert!(r >= 3.0, "{theme}: text-3 on raised is {r:.2}:1");
            // The ring that carries the modified dot, as a graphic.
            if t.select_ring != Color32::TRANSPARENT {
                for b in [t.bar, t.title_bar, t.panel] {
                    assert!(contrast(t.select_ring, b) >= 3.0, "{theme}: the dot's ring");
                }
            }
        }
        // The dark theme's count on a hovered row: 4.3:1, documented
        // under 4.5 (a count is weak text, and the row is hovered).
        let r = contrast(Tokens::DARK.text_3, Tokens::DARK.hover_row);
        assert!((4.0..4.5).contains(&r), "dark: text-3 on hover-row is {r:.2}:1");
        assert!(contrast(Tokens::LIGHT.text_3, Tokens::LIGHT.hover_row) >= 4.5);
        // The modified dot on a light bar needs its ring (1.75:1 alone);
        // on the dark bar it stands alone.
        assert!(contrast(Tokens::LIGHT.select, Tokens::LIGHT.bar) < 3.0);
        assert!(contrast(Tokens::DARK.select, Tokens::DARK.bar) >= 4.5);
        // So too on a floating window's title bar, where its tabs behind
        // carry the dot.
        assert!(contrast(Tokens::LIGHT.select, Tokens::LIGHT.title_bar) < 3.0);
        assert!(contrast(Tokens::DARK.select, Tokens::DARK.title_bar) >= 4.5);
        assert_eq!(Tokens::DARK.select_ring, Color32::TRANSPARENT);
    }

    /// A window's title bar is `raised`'s color, a step further from the
    /// body than `bar` (which is hardly one: 1.1:1), and the buttons on
    /// it hover in `raised-hover`, a step above it again.
    #[test]
    fn the_title_bar_is_a_step_above_the_body() {
        for (theme, t) in [("dark", Tokens::DARK), ("light", Tokens::LIGHT)] {
            assert_eq!(t.title_bar, t.raised, "{theme}");
            let bar = contrast(t.bar, t.panel);
            let title = contrast(t.title_bar, t.panel);
            assert!(title > bar, "{theme}: title-bar {title:.2}:1, bar {bar:.2}:1 on panel");
            assert!(title >= 1.2, "{theme}: title-bar on panel is {title:.2}:1");
            let on = t.on_title_bar();
            assert_eq!(on.raised, t.raised_hover, "{theme}");
            assert_ne!(on.raised, t.title_bar, "{theme}: a hovered button would vanish");
            assert_eq!(Tokens { raised: t.raised, ..on }, t, "{theme}: only raised changes");
        }
    }

    /// The ratio itself, against known values.
    #[test]
    fn contrast_is_wcag_s() {
        assert!((contrast(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 0.01);
        assert!((contrast(Color32::WHITE, Color32::WHITE) - 1.0).abs() < 0.001);
        // The light theme's text on its white panel (Crisp, 2026-12-12).
        assert!((contrast(Tokens::LIGHT.text, Tokens::LIGHT.panel) - 17.98).abs() < 0.02);
        assert!((contrast(Tokens::DARK.text_3, Tokens::DARK.bar) - 4.55).abs() < 0.02);
    }
}
