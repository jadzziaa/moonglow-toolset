//! The theme: the [tokens](mod@crate::tokens) and the metrics
//! ([`crate::metrics`]) made into egui's [`egui::Style`], for the dark and the light theme.
//!
//! [`apply`] installs the fonts, writes both of egui's style slots (its
//! dark one from [`Theme::Dark`], its light one from [`Theme::Light`]) and
//! selects the chosen theme; [`tokens`] (or `ui.tokens()`, [`TokensExt`])
//! gives the applied theme's tokens to widgets that paint their own.
//!
//! A user theme ([`crate::user_theme`]) is tokens of its own on one of the
//! two: [`apply_user`] (or [`apply_tokens`]) writes its base's slot from
//! them, and [`tokens`] gives them. The tokens a window wears are the
//! context's, not a [`Theme`]'s: a widget reads them with [`tokens`] (or
//! [`applied_tokens`] where it draws egui's own look without a theme),
//! never with [`Theme::tokens`], which are the built-in ones.
//!
//! Which rule of the mockups (`moonglow.css`, the spec's sections 3 to 5)
//! each egui value answers:
//!
//! | egui | value | mock |
//! |---|---|---|
//! | `panel_fill` | `panel` | `.panel`: dock and editor bodies |
//! | `window_fill`, `window_stroke` | `panel`, 1 px `line-soft` | `.popover`: panel, a `line-soft` border (windows and popups share them) |
//! | `window_corner_radius`, `menu_corner_radius` | 4 | popover radius 4 |
//! | `window_shadow` | 6 down, 18 blur, `shadow` | the boards' `.dlg` and `.fwin`: `--shadow` (rule 7 said no shadows but under popovers: the dialog and floating window boards draw one) |
//! | `popup_shadow` | 6 down, 18 blur, `shadow` | `--shadow`'s drop shadow (its rim: the border) |
//! | `widgets.noninteractive` | text `text`, lines `line-soft` | body text; rules inside a panel (separators, the heading's rule) |
//! | `widgets.inactive` | fill `raised`, border `raised`, text `text` | `.btn`, `.combo`, `.toggle` at rest, no border; the border is also a text field's (`.field`'s is `line-soft`, a shade lighter) |
//! | `widgets.hovered` | fill `raised-hover` | `.btn:hover` |
//! | `widgets.active` (pressed, or focused) | fill `raised-hover`, border `accent` | `.btn.open`: an accent ring |
//! | `widgets.open` (an open combo box or menu; the top window's title bar) | fill `bar`, border `accent` | `.combo.open`'s ring; the dialogs' title row, `bar` |
//! | `bg_fill` of those (check box, slider rail and thumb, scroll thumb) | `scroll-thumb`, `scroll-thumb-hover` | `.vbar .thumb` |
//! | corner radius of every state | 3 | radius 3 |
//! | `expansion` of every interactive state | 1, the border's width | (none: a row at rest as wide as hovered; a list's, tree's or table's rows have neither, [`crate::controls::row_style`], so that their fills meet) |
//! | `selection` | fill `accent-fill`, text `on-fill` | `.toggle.on`, `.tree-row.sel`, selected text |
//! | `extreme_bg_color`, `text_edit_bg_color` | `inset` | `.field`, `.memo`, list wells |
//! | `code_bg_color` | `inset` | `.code` |
//! | `faint_bg_color` (striped rows) | `current-line` | (a faint step from `panel`) |
//! | `hyperlink_color` | `accent` | `a` |
//! | `warn_fg_color`, `error_fg_color` | `warn`, `error` | `.warn-text`, `.err-text` |
//! | `weak_text_color` | `text-3` | `.t3`, `.note`: counts, hints, placeholders |
//! | `disabled_alpha` | 0.35 dark, 0.47 light | `--text-off`: text at that opacity on `panel` comes out as `text-off` |
//! | `text_cursor` | 2 px `text` | `.code .caret` |
//! | (the pass after each frame, [`crate::controls`]) | the focused field's border `accent`; a tooltip's fill `tooltip-bg` | `.field.focus`, `.tooltip` |
//! | `slider_trailing_fill`, `handle_shape` | on, 10 by 14 | `.slider .fill`, `.slider .thumb` |
//! | `indent_has_left_vline` | off | `.tree-row`: no guide lines |
//! | `spacing.interact_size.y` | 22 | controls and rows 22 |
//! | `spacing.button_padding` | 8 by 3 | `padding: 0 8px` |
//! | `spacing.item_spacing` | 4 by 4 | `.row` gap 4; gaps on a 4 px step |
//! | `spacing.indent` | 14 | `--indent` |
//! | `spacing.window_margin` | 8 | panel padding 8 |
//! | `spacing.menu_margin` | 4 | `.popover`, `.menu-pop`: padding 4 |
//! | `spacing.icon_width`, `icon_spacing` | 14, 6 | `.check .box` 14, gap 6 |
//! | `spacing.slider_rail_height` | 4 | `.slider .track` 4 |
//! | `spacing.tooltip_width` | 300 | `.tooltip` max 300 |
//! | `spacing.scroll` | solid, a 4 px thumb in 8 | `.vbar`: 8 wide, 2 padding, a 4 px thumb |
//! | text styles | Body, Button 13; Small 11; Heading 15, not bold; Monospace 13 | the spec's type (bold only in section headings, which set it) |

use egui::{Color32, CornerRadius, Margin, Shadow, Stroke, Style, TextStyle, Visuals, vec2};

use crate::fonts;
use crate::metrics;
use crate::tokens::Tokens;
use crate::user_theme::EditorColors;

/// The suite's two themes.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum Theme {
    /// The dark theme (the default).
    #[default]
    Dark,
    /// The light theme.
    Light,
}

impl Theme {
    /// Both themes, dark first.
    pub const ALL: [Theme; 2] = [Theme::Dark, Theme::Light];

    /// Its name, as a setting shows it.
    pub const fn name(self) -> &'static str {
        match self {
            Theme::Dark => "Dark",
            Theme::Light => "Light",
        }
    }

    /// Its tokens.
    pub const fn tokens(self) -> Tokens {
        match self {
            Theme::Dark => Tokens::DARK,
            Theme::Light => Tokens::LIGHT,
        }
    }

    /// egui's theme of the same lightness.
    pub const fn egui(self) -> egui::Theme {
        match self {
            Theme::Dark => egui::Theme::Dark,
            Theme::Light => egui::Theme::Light,
        }
    }

    /// The theme of egui's `theme`'s lightness.
    pub const fn from_egui(theme: egui::Theme) -> Self {
        match theme {
            egui::Theme::Dark => Theme::Dark,
            egui::Theme::Light => Theme::Light,
        }
    }
}

/// What [`apply`] last did to a context: the theme chosen (the base of a
/// user theme), its tokens, and the editors' colors it sets.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Applied {
    theme: Theme,
    tokens: Tokens,
    editors: EditorColors,
    /// Counts the changes of `tokens` and `editors` ([`revision`]).
    revision: u64,
}

/// The tokens each of egui's two style slots was last written from (dark,
/// light).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Slots([Option<Tokens>; 2]);

fn applied_id() -> egui::Id {
    egui::Id::unique("mg-uikit-theme")
}

/// Gives `ctx` the suite's look in `theme`: installs the fonts (once a
/// context), writes egui's dark style from [`Theme::Dark`] and its light
/// style from [`Theme::Light`] (each from the tokens and metrics, keeping
/// what the style had that is not the look's: the font texture's size,
/// debug options), and selects `theme`.
///
/// Cheap once done (it returns at once while nothing changed), so it is
/// called every frame. What it changes shows from the next frame, which
/// it asks for. The first time, it also installs the pass that paints
/// what the style cannot say ([`crate::controls`]: the focused text
/// field's border, the tooltip's fill).
pub fn apply(ctx: &egui::Context, theme: Theme) {
    apply_tokens(ctx, theme, &theme.tokens(), EditorColors::default());
}

/// [`apply`] with a user theme: its tokens on its base, and the editors'
/// colors it sets ([`editor_colors`]).
pub fn apply_user(ctx: &egui::Context, user: &crate::user_theme::UserTheme) {
    apply_tokens(ctx, user.base, &user.tokens, user.editors);
}

/// [`apply`] with `tokens` in place of `base`'s own: egui's style of
/// `base`'s lightness is written from them (the other slot keeps its
/// built-in theme), and [`tokens`] gives them. Cheap while nothing
/// changed, as [`apply`] is: a slot is written again only when the
/// tokens it was written from change.
pub fn apply_tokens(ctx: &egui::Context, base: Theme, tokens: &Tokens, editors: EditorColors) {
    fonts::install_fonts(ctx);
    if before_any(ctx) {
        ctx.on_end_pass("mg-uikit", std::sync::Arc::new(crate::controls::end_pass));
        crate::labels::FieldLabels::install(ctx);
    }
    let before = ctx.data(|d| d.get_temp::<Applied>(applied_id()));
    let revision = match before {
        Some(b) if b.tokens == *tokens && b.editors == editors => b.revision,
        Some(b) => b.revision + 1,
        None => 0,
    };
    let now = Applied { theme: base, tokens: *tokens, editors, revision };
    let wanted = Theme::ALL.map(|t| if t == base { *tokens } else { t.tokens() });
    LAST_APPLIED.with(|l| l.set(Some(wanted)));
    if before == Some(now) && ctx.theme() == base.egui() {
        return;
    }
    // (Each slot written again only where its tokens changed: the chosen
    // theme's from these tokens, the other from its built-in ones.)
    let slots_id = applied_id().with("slots");
    let mut slots = ctx.data(|d| d.get_temp::<Slots>(slots_id)).unwrap_or(Slots([None; 2]));
    for (i, t) in Theme::ALL.into_iter().enumerate() {
        let want = wanted[i];
        if slots.0[i] != Some(want) {
            if want != t.tokens() {
                keep_user_tokens(t == Theme::Dark, want);
            }
            let old = ctx.style_of(t.egui());
            ctx.set_style_of(t.egui(), style_with(t, &want, &old));
            slots.0[i] = Some(want);
        }
    }
    ctx.set_theme(base.egui());
    ctx.data_mut(|d| {
        d.insert_temp(applied_id(), now);
        d.insert_temp(slots_id, slots);
    });
    ctx.request_repaint();
}

/// The user themes' tokens contexts were given ([`apply_tokens`]), the
/// latest first, a few: for [`crate::controls::tokens_of`], which has a
/// style and no context. Process-wide, as a style is: a style is matched
/// to its tokens by its panel and selection fills.
static USER_TOKENS: std::sync::Mutex<Vec<(bool, Tokens)>> = std::sync::Mutex::new(Vec::new());

thread_local! {
    /// The tokens of each slot (dark, light) that the latest [`apply_tokens`]
    /// on this thread wrote: the window drawn on this thread, whose menus
    /// [`crate::controls::tokens_of`] styles. Read before [`USER_TOKENS`],
    /// which another thread's window (a test's) changes.
    static LAST_APPLIED: std::cell::Cell<Option<[Tokens; 2]>> = const { std::cell::Cell::new(None) };
}

/// The tokens of the slot of that lightness that the latest [`apply_tokens`]
/// on this thread wrote.
pub(crate) fn last_applied(dark: bool) -> Option<Tokens> {
    LAST_APPLIED.with(|l| l.get()).map(|w| w[if dark { 0 } else { 1 }])
}

/// How many user themes' tokens [`USER_TOKENS`] keeps.
const USER_TOKENS_KEPT: usize = 8;

fn keep_user_tokens(dark: bool, tokens: Tokens) {
    let mut kept = USER_TOKENS.lock().unwrap_or_else(|e| e.into_inner());
    kept.retain(|k| *k != (dark, tokens));
    kept.insert(0, (dark, tokens));
    kept.truncate(USER_TOKENS_KEPT);
}

/// The latest user theme's tokens of that lightness that `made_from`
/// says a style was made from.
pub(crate) fn user_tokens_of(dark: bool, made_from: impl Fn(&Tokens) -> bool) -> Option<Tokens> {
    let kept = USER_TOKENS.lock().unwrap_or_else(|e| e.into_inner());
    kept.iter().find(|(d, t)| *d == dark && made_from(t)).map(|(_, t)| *t)
}

/// Whether `apply` is called on `ctx` for the first time (and marks it).
fn before_any(ctx: &egui::Context) -> bool {
    let id = applied_id().with("passes");
    let first = ctx.data(|d| d.get_temp::<bool>(id)).is_none();
    if first {
        ctx.data_mut(|d| d.insert_temp(id, true));
    }
    first
}

/// The theme [`apply`] gave `ctx`, as egui's theme now selects it (egui
/// can be switched to its other style afterwards, which [`apply`] wrote
/// too); `None` when it was never applied. For a user theme, its base:
/// the lightness. Its tokens are [`tokens`]'s, not this theme's own.
pub fn applied(ctx: &egui::Context) -> Option<Theme> {
    ctx.data(|d| d.get_temp::<Applied>(applied_id())).map(|_| Theme::from_egui(ctx.theme()))
}

/// The tokens [`apply`] gave `ctx` (a user theme's where one was
/// applied), as egui's theme now selects them: the other theme's built-in
/// tokens where egui was switched to its other style afterwards; `None`
/// when no theme was applied.
pub fn applied_tokens(ctx: &egui::Context) -> Option<Tokens> {
    let a = ctx.data(|d| d.get_temp::<Applied>(applied_id()))?;
    let now = Theme::from_egui(ctx.theme());
    Some(if now == a.theme { a.tokens } else { now.tokens() })
}

/// The applied theme's tokens; [`Tokens::DARK`] when no theme was applied.
pub fn tokens(ctx: &egui::Context) -> Tokens {
    applied_tokens(ctx).unwrap_or_default()
}

/// The script and conversation editors' colors the applied theme sets (a
/// user theme's `[script]` and `[conversation]`); none set where none
/// was applied, or a built-in theme was.
pub fn editor_colors(ctx: &egui::Context) -> EditorColors {
    ctx.data(|d| d.get_temp::<Applied>(applied_id())).map(|a| a.editors).unwrap_or_default()
}

/// A count that changes each time the applied tokens or editors' colors
/// change (a user theme chosen, or its file read again): for a cache that
/// keeps what it drew in the theme's colors, beside egui's font rebuilds
/// (which a change of theme on the same base does not make).
pub fn revision(ctx: &egui::Context) -> u64 {
    ctx.data(|d| d.get_temp::<Applied>(applied_id())).map_or(0, |a| a.revision)
}

/// `ui.tokens()` and `ctx.tokens()`: [`tokens`].
pub trait TokensExt {
    /// The applied theme's tokens ([`tokens`]).
    fn tokens(&self) -> Tokens;
}

impl TokensExt for egui::Context {
    fn tokens(&self) -> Tokens {
        tokens(self)
    }
}

impl TokensExt for egui::Ui {
    fn tokens(&self) -> Tokens {
        tokens(self.ctx())
    }
}

/// The opacity of a disabled widget in each theme: what makes `text` on
/// `panel` come out as `text-off`.
const fn disabled_alpha(theme: Theme) -> f32 {
    match theme {
        Theme::Dark => 0.35,
        Theme::Light => 0.47,
    }
}

/// The style of `theme`: `old` with the look replaced.
pub fn style(theme: Theme, old: &Style) -> Style {
    style_with(theme, &theme.tokens(), old)
}

/// The style of `tokens` on `base` (a user theme's): `old` with the
/// look replaced.
pub fn style_with(base: Theme, tokens: &Tokens, old: &Style) -> Style {
    let mut style = old.clone();
    style.visuals = visuals_with(base, tokens, &old.visuals);
    let s = &mut style.spacing;
    s.item_spacing = vec2(metrics::GAP_S, metrics::GAP_S);
    s.window_margin = Margin::same(metrics::PANEL_PADDING as i8);
    s.menu_margin = Margin::same(metrics::GAP_S as i8);
    s.button_padding = vec2(metrics::CONTROL_PADDING_X, 3.0);
    s.indent = metrics::INDENT;
    s.interact_size.y = metrics::CONTROL_HEIGHT;
    s.icon_width = 14.0;
    s.icon_width_inner = 8.0;
    s.icon_spacing = 6.0;
    s.slider_rail_height = 4.0;
    s.tooltip_width = 300.0;
    s.scroll = egui::style::ScrollStyle {
        bar_width: 4.0,
        bar_inner_margin: 2.0,
        bar_outer_margin: 2.0,
        handle_min_length: 16.0,
        // (No rubber band past a scroll's ends, egui 0.37's on a touch
        // drag and a trackpad: the suite's views put a scroll where it
        // may not reach (a page chosen, a gallery's cell, a table's kept
        // place), which egui held to its end at once and with the band
        // springs back from over a few frames.)
        kinetic: egui::style::KineticScrollStyle { rubber_band: false, ..Default::default() },
        ..egui::style::ScrollStyle::solid()
    };
    style.text_styles = text_styles();
    style
}

/// The kit's text styles (the body's 13 points, small 11, headings 15,
/// Hack 13).
fn text_styles() -> std::collections::BTreeMap<TextStyle, egui::FontId> {
    [
        (TextStyle::Small, egui::FontId::proportional(metrics::SMALL_SIZE)),
        (TextStyle::Body, egui::FontId::proportional(metrics::BODY_SIZE)),
        (TextStyle::Button, egui::FontId::proportional(metrics::BODY_SIZE)),
        // (Not bold: section headings, the one bold, set their own face,
        // `form::section_heading`; a window's title is in the body's size,
        // set where it is made.)
        (TextStyle::Heading, egui::FontId::proportional(metrics::HEADING_SIZE)),
        (TextStyle::Monospace, egui::FontId::monospace(metrics::MONO_SIZE)),
    ]
    .into()
}

/// Sets back in `style` the kit's own text sizes and the sizes that
/// follow them (a control's height, a check box's), whatever a window
/// made larger (the conversation editor's own text size): the kit's
/// chrome (an editor's header, its popovers) keeps the body's 13 points.
pub(crate) fn kit_sizes(style: &mut Style) {
    style.text_styles = text_styles();
    style.spacing.interact_size.y = metrics::CONTROL_HEIGHT;
    style.spacing.icon_width = 14.0;
}

/// The visuals of `theme`: egui's own of the same lightness (their text
/// rendering), the font texture's size kept from `old`, the rest from
/// the tokens.
pub fn visuals(theme: Theme, old: &Visuals) -> Visuals {
    visuals_with(theme, &theme.tokens(), old)
}

/// The visuals of `tokens` on `theme` (a user theme's base): as
/// [`visuals`], from these tokens.
pub fn visuals_with(theme: Theme, t: &Tokens, old: &Visuals) -> Visuals {
    let t = *t;
    let mut v = match theme {
        Theme::Dark => Visuals::dark(),
        Theme::Light => Visuals::light(),
    };
    v.text_options.max_texture_side = old.text_options.max_texture_side;
    v.text_options.font_hinting = old.text_options.font_hinting;
    // (Whether the caret blinks is the application's, or a test's: kept.)
    v.text_cursor.blink = old.text_cursor.blink;
    let radius = CornerRadius::same(metrics::RADIUS);
    let line = |c: Color32| Stroke::new(1.0, c);
    let state =
        |fill: Color32, weak: Color32, border: Color32, text: Color32| egui::style::WidgetVisuals {
            bg_fill: fill,
            weak_bg_fill: weak,
            bg_stroke: line(border),
            corner_radius: radius,
            fg_stroke: Stroke::new(1.5, text),
            // (As wide as the border, in every state: egui takes the
            // border from a button's padding and gives the expansion
            // back, also where it draws no frame (a selectable row at
            // rest), so that a row keeps its width as it is hovered.)
            expansion: 1.0,
        };
    let w = &mut v.widgets;
    w.noninteractive = state(t.panel, t.panel, t.line_soft, t.text);
    w.noninteractive.fg_stroke.width = 1.0;
    w.noninteractive.expansion = 0.0;
    w.inactive = state(t.scroll_thumb, t.raised, t.raised, t.text);
    w.hovered = state(t.scroll_thumb_hover, t.raised_hover, t.raised_hover, t.text);
    w.active = state(t.scroll_thumb_hover, t.raised_hover, t.accent, t.text);
    // (An open combo box, an open menu's title; and egui fills the title
    // bar of the window on top with it: `bar`, the mock's title row.)
    w.open = state(t.scroll_thumb_hover, t.bar, t.accent, t.text);
    v.selection.bg_fill = t.accent_fill;
    v.selection.stroke = line(t.on_fill);
    v.ime_composition.active_underline_stroke = Stroke::new(2.0, t.accent);
    v.ime_composition.inactive_underline_stroke = Stroke::new(2.0, t.text_3);
    v.weak_text_color = Some(t.text_3);
    v.hyperlink_color = t.accent;
    v.faint_bg_color = t.current_line;
    v.extreme_bg_color = t.inset;
    v.text_edit_bg_color = Some(t.inset);
    v.code_bg_color = t.inset;
    v.warn_fg_color = t.warn;
    v.error_fg_color = t.error;
    v.window_corner_radius = CornerRadius::same(metrics::POPOVER_RADIUS);
    // (Windows, dialogs and floating editors, have the popovers' shadow:
    // the Dialogs and Floating boards.)
    v.window_shadow = Shadow { offset: [0, 6], blur: 18, spread: 0, color: t.shadow };
    v.window_fill = t.panel;
    v.window_stroke = line(t.line_soft);
    v.window_highlight_topmost = false;
    v.menu_corner_radius = CornerRadius::same(metrics::POPOVER_RADIUS);
    v.panel_fill = t.panel;
    v.popup_shadow = Shadow { offset: [0, 6], blur: 18, spread: 0, color: t.shadow };
    v.text_cursor.stroke = Stroke::new(2.0, t.text);
    v.button_frame = true;
    v.collapsing_header_frame = false;
    v.indent_has_left_vline = false;
    v.striped = false;
    v.slider_trailing_fill = true;
    v.handle_shape = egui::style::HandleShape::Rect { aspect_ratio: 10.0 / 14.0 };
    v.disabled_alpha = disabled_alpha(theme);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_default() {
        assert_eq!(Theme::default(), Theme::Dark);
        assert_eq!(Theme::Dark.name(), "Dark");
        assert_eq!(Theme::Light.name(), "Light");
        for t in Theme::ALL {
            assert_eq!(Theme::from_egui(t.egui()), t);
        }
    }

    /// The setting's value as it is kept (a settings file).
    #[test]
    fn the_setting_round_trips() {
        for t in Theme::ALL {
            let text = serde_json::to_string(&t).unwrap();
            assert_eq!(text, format!("\"{}\"", t.name()));
            assert_eq!(serde_json::from_str::<Theme>(&text).unwrap(), t);
        }
    }
}
