---
type: Proposal
title: 'User themes: a design'
description: How a builder makes their own theme for Moonglow (ruling T4, ruled as Themes 1A 2A 3A 4A 5A and built on 2026-12-07) - a TOML file that changes the suite's color tokens on top of the dark or the light theme, where the files are kept, which tokens a file can change, the script and conversation editors' colors, a contrast check, the picker in Options and the reload, what the Viewer gets, and the questions for the owner with a recommendation each.
tags: [proposal, themes, mg-uikit, options]
status: stable
generated: { by: claude-code/claude-opus-5-5, at: 2026-12-07T10:11:00Z }
sources:
  - id: owner
    resource: human:august
    title: 'The owner''s triage of 7 December 2026: T4, user themes, after Viewer 0.8 (triage page https://claude.ai/artifact/9C7ax6ChmNxJ1PvXMjYrFq)'
  - id: tokens
    resource: crates/mg-uikit/src/tokens.rs, theme.rs (read 2026-12-07, at 4b7c3cfff)
    title: 'The 89 color tokens (Tokens::DARK, Tokens::LIGHT, Tokens::all with each stylesheet name) and Theme, a choice of two built-in sets'
  - id: options
    resource: crates/mg-ui/src/settings.rs (ScriptStyle, dialog_npc_color), manual/10-options.md
    title: The Light theme switch, the script editor's eight colors and background, and the conversation editor's two colors in Options
  - id: ruling
    resource: human:august
    title: 'The owner''s ruling of 7 December 2026: "Themes: 1A 2A 3A 4A 5A"'
  - id: viewer
    resource: moonglow-viewer origin/develop (0.8.0), Cargo.toml (mg-uikit at tag v5.19.0) and crates/mgv-ui/src/settings.rs (data_dir) (read 2026-12-07)
    title: The Viewer takes mg-uikit from a Toolset release and keeps its own data folder
---

# User themes: a design

The owner wants a builder to make their own theme.[^owner] Today the suite
has two built-in sets of **89 color tokens**, dark and light, and each
token has the stylesheet's name (`panel`, `accent-fill`).[^tokens]
Options has a **Light theme** switch, and its own colors for the script
editor and the conversation editor.[^options] This proposal adds a theme
file. The owner ruled every question A (below), and it is built.

## What is the same in every option

- **A theme file is TOML**, as `moonglow.toml` is. A token is named as the
  stylesheet names it, and a color is `"#rrggbb"` or `"#rrggbbaa"`:

  ```toml
  name = "Moonlit"
  base = "dark"          # the theme it changes: "dark" or "light"

  [colors]
  panel = "#1b1f2a"
  accent = "#8fb8ff"
  accent-fill = "#2b4f8c"
  ```

- **Options › Appearance › Theme** becomes a list: Dark, Light, then each
  theme file by its `name`. It replaces the Light theme switch. As now,
  the theme changes when OK closes Options.
- **Save Theme As…** writes the theme in use, with all its tokens, as a
  file to start from. **Open Themes Folder** shows the folder.
- **Reload:** when the file in use changes on disk, the window takes it
  at once. A file with an error keeps its base theme, and the log names
  the line.
- The code is in **mg-uikit** (the file, its check, and the tokens at
  run time), so the Viewer can use it when it takes a newer mg-uikit.
  Moonglow's settings keep the name of the file in use.

## Questions

### 1. Where the files are kept

- **A (recommended):** in a `themes` folder in Moonglow's data folder.
  The Viewer, when it has themes, gets a folder of its own. A file works
  in both programs, but you copy it.
- **B:** one folder that both programs read. This needs a change in the
  Viewer, and the Viewer reads it only after it takes the new mg-uikit.

### 2. One base, or a dark and a light part

- **A (recommended):** a file changes one base (`base = "dark"`). The list
  shows it as a theme of its own, beside Dark and Light.
- **B:** a file has a `[dark]` and a `[light]` part. It follows a separate
  dark and light switch, as the two built-in themes do now.

### 3. Which tokens a file can change

- **A (recommended):** all 89, by name. A token that the file does not
  name keeps its base's color. An unknown name is a warning in the log.
- **B:** a short list (the surfaces, the text, and the accent). Moonglow
  works out the others, such as the hover colors, from them.

### 4. The editors' colors

The script editor has eight colors and a background, and the conversation
editor has two. Options keeps them apart from the theme now.

- **A (recommended):** a theme file can also set them, in `[script]` and
  `[conversation]`. A color that you choose in Options wins over the
  theme's.
- **B:** they stay in Options only.

### 5. A contrast check

Every text token of the built-in themes has a contrast of 4.5:1 or more
on its surfaces, except disabled text. Tests check this.[^tokens]

- **A (recommended):** under the list, Options says which text tokens of
  the chosen file are under 4.5:1, and on which surface. It does not
  refuse the file.
- **B:** no check.

Answer line: `Themes: 1A 2A 3A 4A 5A`

## The owner's ruling (2026-12-07)

"Themes: 1A 2A 3A 4A 5A".[^ruling] What was built:

- **1A.** The files are in `themes` in Moonglow's data folder
  (`Moonglow::themes_dir`, from `mg_module::build::data_dir`). mg-uikit
  takes the folder as a parameter (`user_theme::list`, `read`,
  `Watch::follow`), so the Viewer gives its own.
- **2A.** One base a file: `base = "dark"` or `"light"`. Moonglow's
  settings keep the file's name (`theme_file`) and its base in the
  old `light_theme` field, so a settings file of an earlier version
  reads as before, and an earlier version shows the file's base.
- **3A.** All 89 tokens, by the stylesheet's name (`Tokens::set`,
  `Tokens::NAMES`). A token left out keeps its base's color. An unknown
  name is a warning in the log, with its line. A bad TOML line, color,
  or base is an error with its line, and the window keeps the base.
- **4A.** `[script]` (the eight colors and `background`) and
  `[conversation]` (`npc`, `pc`). Each script color is the first of:
  Options' own, the file's `[script]` color, the theme's `syn-*` token,
  the built-in theme's.
- **5A.** Under the list, Options names the chosen file's text tokens
  under 4.5:1 and the surface of each (`Tokens::text_pairs`, the pairs
  the built-in themes are tested on; `text-off` exempt). The file is
  used all the same.

The run-time tokens reach the widgets through the context:
`mg_uikit::apply_user` writes the base's egui style from them, and
`mg_uikit::tokens(ctx)` gives them. Two samples, Deep Sea (dark) and
Parchment (light), are in `docs/themes`; the manual's
[Theme Files](manual/10-options.md#theme-files) gives the format.

[^ruling]: The owner's ruling, 7 December 2026, in this session's brief.
[^owner]: The owner's triage, 7 December 2026; T4 was ruled for after Viewer 0.8, which has shipped.
[^tokens]: `crates/mg-uikit/src/tokens.rs` and its tests.
[^options]: [Options](manual/10-options.md), Appearance, Script Editor, and Conversation Editor.
