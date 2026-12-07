//! What `apply` does to a context, and the form helpers with and without
//! a theme.

use egui::TextStyle;
use egui_kittest::Harness;
use mg_uikit::{Theme, Tokens, TokensExt as _, fonts, metrics};

use crate::common::text_color;

/// What it sets, in both of egui's styles, and the tokens following it.
#[test]
fn apply_sets_both_styles_and_the_tokens_follow() {
    let ctx = egui::Context::default();
    assert_eq!(mg_uikit::applied(&ctx), None);
    assert_eq!(mg_uikit::tokens(&ctx), Tokens::DARK);
    mg_uikit::apply(&ctx, Theme::Light);
    assert_eq!(ctx.theme(), egui::Theme::Light);
    assert_eq!(mg_uikit::applied(&ctx), Some(Theme::Light));
    assert_eq!(ctx.tokens(), Tokens::LIGHT);
    for theme in Theme::ALL {
        let t = theme.tokens();
        let style = ctx.style_of(theme.egui());
        let v = &style.visuals;
        assert_eq!(v.dark_mode, theme == Theme::Dark);
        assert_eq!(v.panel_fill, t.panel);
        assert_eq!(v.window_fill, t.panel);
        assert_eq!(v.window_stroke.color, t.line_soft);
        // (The boards' `--shadow` under windows as under popovers.)
        assert_eq!(v.window_shadow, v.popup_shadow);
        assert_eq!(v.popup_shadow.color, t.shadow);
        assert_eq!(v.extreme_bg_color, t.inset);
        assert_eq!(v.text_edit_bg_color(), t.inset);
        assert_eq!(v.selection.bg_fill, t.accent_fill);
        assert_eq!(v.selection.stroke.color, t.on_fill);
        assert_eq!(v.hyperlink_color, t.accent);
        assert_eq!(v.error_fg_color, t.error);
        assert_eq!(v.warn_fg_color, t.warn);
        assert_eq!(v.weak_text_color(), t.text_3);
        assert_eq!(v.text_color(), t.text);
        assert_eq!(v.strong_text_color(), t.text);
        assert_eq!(v.widgets.noninteractive.bg_stroke.color, t.line_soft);
        assert_eq!(v.widgets.inactive.weak_bg_fill, t.raised);
        assert_eq!(v.widgets.hovered.weak_bg_fill, t.raised_hover);
        assert_eq!(v.widgets.active.bg_stroke.color, t.accent);
        assert_eq!(v.widgets.open.bg_stroke.color, t.accent);
        assert_eq!(v.widgets.open.weak_bg_fill, t.bar, "the top window's title bar");
        for w in [&v.widgets.noninteractive, &v.widgets.inactive, &v.widgets.hovered] {
            assert_eq!(w.corner_radius, egui::CornerRadius::same(metrics::RADIUS));
        }
        assert_eq!(v.menu_corner_radius, egui::CornerRadius::same(metrics::POPOVER_RADIUS));
        let s = &style.spacing;
        assert_eq!(s.interact_size.y, metrics::CONTROL_HEIGHT);
        assert_eq!(s.item_spacing, egui::vec2(4.0, 4.0));
        assert_eq!(s.indent, metrics::INDENT);
        assert_eq!(s.button_padding.x, metrics::CONTROL_PADDING_X);
        let size = |ts: TextStyle| style.text_styles[&ts].size;
        assert_eq!(size(TextStyle::Body), metrics::BODY_SIZE);
        assert_eq!(size(TextStyle::Button), metrics::BODY_SIZE);
        assert_eq!(size(TextStyle::Small), metrics::SMALL_SIZE);
        assert_eq!(size(TextStyle::Heading), metrics::HEADING_SIZE);
        assert_eq!(size(TextStyle::Monospace), metrics::MONO_SIZE);
    }
    // egui switched to its other style: the tokens follow it.
    ctx.set_theme(egui::Theme::Dark);
    assert_eq!(mg_uikit::applied(&ctx), Some(Theme::Dark));
    assert_eq!(ctx.tokens(), Tokens::DARK);
    mg_uikit::apply(&ctx, Theme::Light);
    assert_eq!(ctx.tokens(), Tokens::LIGHT);
}

/// What the style had that is not the look's is kept (the script
/// editor halves the font texture's size).
#[test]
fn apply_keeps_what_is_not_the_look() {
    let ctx = egui::Context::default();
    ctx.all_styles_mut(|s| {
        s.visuals.text_options.max_texture_side = 1234;
        s.animation_time = 0.5;
    });
    mg_uikit::apply(&ctx, Theme::Dark);
    for theme in Theme::ALL {
        let style = ctx.style_of(theme.egui());
        assert_eq!(style.visuals.text_options.max_texture_side, 1234);
        assert_eq!(style.animation_time, 0.5);
    }
}

/// Applied before the context's first frame or in it: the heading text
/// style (window titles, `ui.heading`) is the body's face, not bold; the
/// bold family is in the fonts for the section headings, which are the
/// one bold.
#[test]
fn the_heading_style_is_not_bold_and_the_bold_is_there_for_sections() {
    for before in [true, false] {
        let ctx_before = std::cell::Cell::new(before);
        let mut h = Harness::builder().with_size(egui::vec2(300.0, 100.0)).build_ui(|ui| {
            if !ctx_before.get() {
                mg_uikit::apply(ui.ctx(), Theme::Dark);
            }
            ui.heading("Lighting Scheme");
            mg_uikit::section_heading(ui, "Basic");
        });
        if before {
            mg_uikit::apply(&h.ctx, Theme::Dark);
            ctx_before.set(false);
        }
        h.run();
        for theme in Theme::ALL {
            let style = h.ctx.style_of(theme.egui());
            let heading = &style.text_styles[&TextStyle::Heading];
            assert_eq!(heading.family, egui::FontFamily::Proportional);
            assert_eq!(heading.size, metrics::HEADING_SIZE);
        }
        assert!(fonts::has_bold(&h.ctx));
        let bold = h.output().shapes.iter().any(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text() == "Basic" => {
                t.galley.job.sections[0].format.font_id.family == fonts::bold()
            }
            _ => false,
        });
        assert!(bold, "the section heading is bold");
    }
}

/// Unapplied, the form helpers are as before the redesign (egui's strong
/// text, in either of its themes); applied, the tokens'.
#[test]
fn the_form_helpers_follow_the_theme_only_once_applied() {
    for egui_theme in [egui::Theme::Dark, egui::Theme::Light] {
        let mut h = Harness::builder().with_theme(egui_theme).build_ui(|ui| {
            mg_uikit::field_label(ui, "Tag");
        });
        h.run();
        let strong = h.ctx.style_of(egui_theme).visuals.strong_text_color();
        assert_eq!(text_color(&h, "Tag"), Some(strong), "{egui_theme:?}");
    }
    for theme in Theme::ALL {
        let mut h = Harness::new_ui(|ui| {
            mg_uikit::apply(ui.ctx(), theme);
            mg_uikit::field_label(ui, "Tag");
            mg_uikit::section_heading(ui, "Basic");
        });
        h.run();
        assert_eq!(text_color(&h, "Tag"), Some(theme.tokens().text), "{theme:?}");
        assert_eq!(text_color(&h, "Basic"), Some(theme.tokens().text), "{theme:?}");
    }
}

/// Calling it every frame costs nothing once done: it asks for no more
/// frames, so the harness settles.
#[test]
fn apply_every_frame_settles() {
    let mut h = Harness::new_ui(|ui| {
        mg_uikit::apply(ui.ctx(), Theme::Light);
        ui.label("Aribeth");
    });
    let steps = h.run();
    assert!(steps < 6, "{steps} frames");
    assert_eq!(h.ctx.theme(), egui::Theme::Light);
}

/// A user theme: its tokens on its base, read through the context (and
/// by a style function, which has a style alone); the other slot keeps
/// its built-in theme; a built-in theme chosen again puts its own back.
#[test]
fn a_user_theme_s_tokens_reach_the_context_and_its_styles() {
    use mg_uikit::user_theme::{EditorColors, UserTheme};
    let ctx = egui::Context::default();
    let mut user = UserTheme::built_in(Theme::Light);
    user.tokens.panel = egui::Color32::from_rgb(0xf3, 0xec, 0xdc);
    user.tokens.accent_fill = egui::Color32::from_rgb(0x9e, 0x33, 0x24);
    user.tokens.text = egui::Color32::from_rgb(0x2a, 0x1f, 0x14);
    user.editors.npc = Some(egui::Color32::RED);
    mg_uikit::apply(&ctx, Theme::Dark);
    let first = mg_uikit::theme::revision(&ctx);
    mg_uikit::apply_user(&ctx, &user);
    assert_eq!(mg_uikit::applied(&ctx), Some(Theme::Light), "its base");
    assert_eq!(mg_uikit::tokens(&ctx), user.tokens);
    assert_eq!(mg_uikit::applied_tokens(&ctx), Some(user.tokens));
    assert_eq!(mg_uikit::editor_colors(&ctx).npc, Some(egui::Color32::RED));
    assert_ne!(mg_uikit::theme::revision(&ctx), first);
    let light = ctx.style_of(egui::Theme::Light);
    assert_eq!(light.visuals.panel_fill, user.tokens.panel);
    assert_eq!(light.visuals.selection.bg_fill, user.tokens.accent_fill);
    assert_eq!(light.visuals.text_color(), user.tokens.text);
    assert_eq!(ctx.style_of(egui::Theme::Dark).visuals.panel_fill, Tokens::DARK.panel);
    // A style function sees the style as the theme's (a menu's rows).
    assert_eq!(mg_uikit::controls::tokens_of(&light), user.tokens);
    let mut menu = (*light).clone();
    mg_uikit::menu_style(&mut menu);
    assert_ne!(menu.spacing.item_spacing, light.spacing.item_spacing, "themed: {menu:?}");
    // Applied again unchanged: nothing written, the same revision.
    let again = mg_uikit::theme::revision(&ctx);
    mg_uikit::apply_user(&ctx, &user);
    assert_eq!(mg_uikit::theme::revision(&ctx), again);
    // egui switched to its other style: the built-in tokens of it.
    ctx.set_theme(egui::Theme::Dark);
    assert_eq!(mg_uikit::tokens(&ctx), Tokens::DARK);
    // The built-in Light again: its own tokens back in its slot.
    mg_uikit::apply(&ctx, Theme::Light);
    assert_eq!(mg_uikit::tokens(&ctx), Tokens::LIGHT);
    assert_eq!(ctx.style_of(egui::Theme::Light).visuals.panel_fill, Tokens::LIGHT.panel);
    assert_eq!(mg_uikit::editor_colors(&ctx), EditorColors::default());
}

/// A user theme that keeps the built-in panel and selection fills (Save
/// Theme As, then only the accent and the hovered row changed): a style
/// function still sees its tokens, and the built-in theme's once that is
/// applied again.
#[test]
fn a_user_theme_with_the_built_in_fills_is_its_own_in_a_style_function() {
    use mg_uikit::user_theme::UserTheme;
    let ctx = egui::Context::default();
    let mut user = UserTheme::built_in(Theme::Dark);
    user.tokens.accent = egui::Color32::from_rgb(0xff, 0x40, 0x80);
    user.tokens.hover_row = egui::Color32::from_rgb(0x40, 0x10, 0x20);
    mg_uikit::apply_user(&ctx, &user);
    let dark = ctx.style_of(egui::Theme::Dark);
    assert_eq!(mg_uikit::controls::tokens_of(&dark), user.tokens);
    mg_uikit::apply(&ctx, Theme::Dark);
    let dark = ctx.style_of(egui::Theme::Dark);
    assert_eq!(mg_uikit::controls::tokens_of(&dark), Tokens::DARK);
}
