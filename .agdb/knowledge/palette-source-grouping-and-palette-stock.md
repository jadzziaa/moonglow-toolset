---
type: Decision
title: "Palette Source grouping and [palette] stock"
description: "How the built-in Source grouping, the [palette] stock key, the hidden palette and Verify's stock-blueprint are built, and the traps met (shared target dir, a held GameData Arc, kittest clicks)."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-06T13:36:05Z }
touches: ["crates/mg-module/src/palette.rs:Source", "crates/mg-module/src/palette_groups.rs:Groupings::every", "crates/mg-ui/src/palette_view.rs:shown_palette", "crates/mg-module/src/doctor.rs:stock_blueprints", "crates/mg-resman/src/lib.rs:Layer::is_stock"]
asks:
  - "Where does a palette blueprint's Source (Game, Haks, Module, Override) come from?"
  - "Why is [palette] stock read in palette_groups and not in project_file.rs?"
  - "Why do encounter and store pickers still show the game's blueprints with stock = hide?"
  - "Why did my screens test or build use develop's code after a before-picture run?"
fingerprint: v2-06fc19d01cff10e7
created: 2026-12-06
author: augustaugur
---
## Decided
- Source is the winning layer of the blueprint's own file (resref + kind's restype), not the palette that lists it: `Source::of` checks the module being edited first (`Module::contains`), then `resman.find`; `Source::of_layer` classifies by priority (stock rule `Layer::is_stock`, the one copy; `priority::is_hak` + NWSYNC = Haks; MODULE/SAVE/CURRENT/RIM or MODULE_LABEL = Module; everything else, override/workshop/development, = Override). A blueprint nowhere is `None` and falls in Other.
- `PaletteBlueprint.source` is `None` from `Palette::read` (palette equality tests hold); filled by `Palette::find_sources` in the pane's `palette()` (standard: module None, the resman's module layer; custom: Some(ws.module)), in `mg find`.
- Source is an ordinary `Grouping` (`by_source: true`) appended by `Groupings::every()` (static LazyLock), so `filter`, `group_palette`, `members`, `Chosen` and `mg find` work unchanged. It is NOT in `Groupings::list`, so Verify's `palette_groups` (palette-group-empty) never checks it. A project grouping with id `source` or title Source takes its place. `sort` entries are `Keyed = (ResRef, &str, Option<Source>)`.
- `[palette] stock` is intercepted inside `Groupings::read` (key `stock` with a non-table value), stored on `Groupings::stock`: project_file.rs untouched, so the br75 `[fields]` branch merges cleanly. Its warnings land in `problems` → Verify's palette-rules prints them once.
- Hide prunes once per palette Arc (`shown_palette`, cache `without_game`), used only by the pane (and Find in Palette's check). The blueprint pickers (`blueprint/picker.rs`) take `palette()` whole on purpose: they edit references to existing blueprints.
- `mg find --palette-group Source:Game`: mg find splits at the first `/` or `:`; `Chosen::parse` (settings) still uses `/` only.

## Watch out
- Building a develop worktree with the same CARGO_TARGET_DIR (for before pictures) left develop's mg-module artifacts in place: the next build in the branch used them (errors "no Source in palette"). `touch` the changed .rs files, or use a separate target dir.
- A screens/UI test that keeps `app.game.clone()` alive blocks the window from stacking the module's haks ("game data still in use"): `drop(game)` before building the harness.
- Kittest: clicking two Filter checkboxes without `settle` between hit the wrong one (the popover reflows); the main toolbar also has a "More", pick the rightmost.
