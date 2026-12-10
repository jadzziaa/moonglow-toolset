---
type: Decision
title: "User themes: how run-time tokens reach widgets"
description: "How a user theme's tokens (mg_uikit::user_theme) flow through apply, the context and the style slots to every widget, and the traps: Theme::tokens() is built-in only, tokens_of(style) needs a registry, settings keep light_theme as the base."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-07T09:51:13Z }
touches: [crates/mg-uikit/src/theme.rs, crates/mg-uikit/src/user_theme.rs, "crates/mg-uikit/src/controls.rs:tokens_of", "crates/mg-ui/src/lib.rs:follow_theme_file", "crates/mg-ui/src/options.rs:theme_choice", "crates/mg-ui/src/script_view.rs:tokens_for_ground"]
asks:
  - Why does a widget still show the built-in dark colors with a user theme applied?
  - How do run-time tokens reach widgets in mg-uikit?
  - Where is the user theme file read and reloaded?
  - Why is light_theme still in the settings next to theme_file?
fingerprint: v2-f442e62edadec2d1
created: 2026-12-07
author: augustaugur
---
## Decided (2026-12-07, ruling T4 "Themes: 1A 2A 3A 4A 5A")
- `Theme` stays a Copy enum (Dark, Light) and means the *base* (lightness). `Theme::tokens()` gives the built-in tokens only. The tokens a window wears live in the context: `theme::Applied { theme, tokens, editors, revision }`, written by `apply_tokens` (`apply` and `apply_user` call it).
- Widgets read `mg_uikit::tokens(ctx)` or `applied_tokens(ctx)` (Option, None where no theme was applied, for egui's own look). Never `theme::applied(ctx).map(|t| t.tokens())`: that pattern was in form.rs, controls.rs, and menu.rs and silently gave the built-in colors.
- `apply_tokens` writes an egui style slot only when the tokens it was written from change (`Slots`), so the per-frame call stays one `PartialEq` on `Applied`. The chosen base's slot gets the user tokens; the other slot gets its built-in tokens back.
- `controls::tokens_of(&Style)` has no context (egui calls `menu_style` and `row_style` with a style alone). It first takes the tokens that the latest `apply_tokens` on the same thread wrote for that slot (`theme::LAST_APPLIED`, a thread-local), if the style's `window_fill == panel` and `selection.bg_fill == accent_fill` match them. Then it takes the built-in set, then a process-wide registry (`theme::USER_TOKENS`, the last 8 user token sets) matched by the same two fills. The thread-local is necessary: a file that keeps the built-in panel and accent-fill and changes only `accent` or `hover-row` has the same two fills as the built-in set, so a match on the fills alone gave the built-in tokens to menus and rows. The registry cannot come first, because test threads share it and an old entry with the same fills would win. Without any of these, `themed(style)` is false and menus lose the kit's look.
- The `[script]` and `[conversation]` colors travel in the context too (`editor_colors(ctx)`). `script_view::Palette::for_ui` and `dialog_view::theme_colors` slot them between Options' choice and the theme's default. `tokens_for_ground` keeps a user theme's tokens on a custom script background of the same lightness.
- mg-ui: `Moonglow::follow_theme_file` (each frame, before apply) runs `user_theme::Watch::follow`, which compares folder and file name without allocating and stats the file once a second; it also asks for a repaint in a second, only while a file is in use. Settings: `theme_file: Option<String>` plus `light_theme`, kept as the file's base (older settings and older Moonglows read the right lightness; a missing file falls back to it).
- The mg-ui test binaries set `MOONGLOW_DATA_DIR` before `main` (tests/support/own_cache.rs), so the themes folder and other data never touch the owner's real data folder.

## Watch out
- egui's `Color32` is premultiplied: `"#1c222c38"` reads back as `"#1b202e38"`. Color → text → color is exact; text → color → text is not for faint alphas.
- A change of tokens on the same base rebuilds no fonts. Caches of laid-out text that bake colors must key on colors (script_layout keys on the palette) or on `theme::revision(ctx)`.
