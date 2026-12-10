---
type: Decision
title: "Open in Moonglow Viewer: scratch folder, test-safe search, what the Viewer reads"
description: "How Open in Moonglow Viewer (ruling T6) writes its scratch folder, why the Viewer search never sees the real machine in tests, and what the Viewer was found to read beside the item."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-07T06:40:22Z }
touches: [crates/mg-ui/src/open_in_viewer.rs, apps/moonglow/src/main.rs, crates/mg-ui/tests/app/open_in_viewer.rs]
asks:
  - Why do tests never find the Moonglow Viewer installed on this machine?
  - Does Moonglow Viewer read 2DA files beside the opened file?
  - What does Open in Moonglow Viewer write into its scratch folder?
  - Where are the old open-in-viewer scratch folders deleted?
fingerprint: v2-3136d155948e45f9
created: 2026-12-07
author: augustaugur
---
- `Moonglow::viewer` (`open_in_viewer::ViewerLink`) starts with `Environment::options_only()`
  (no PATH, no home, no Flatpak) and `scratch: None`. Only `apps/moonglow/src/main.rs` gives it
  `Environment::system()`, the cache folder's `open-in-viewer/`, runs `clean_scratch` and
  `find_viewer()`. So every test window finds only `settings.moonglow_viewer` (a stand-in script),
  and the real Viewer on this machine (`~/.local/bin/moonglow-viewer`) is never started by a test.
  Do not move the system search into `Moonglow::new`/`with_settings`, or tests start the real window.
- `find` is pure: platform, PATH, home, LOCALAPPDATA, ProgramFiles, `files` (Some list = injected),
  `flatpak` bool (read from Flatpak's app folders, no process). An Options path that is no file finds
  nothing (no fallback to the search): the builder chose that program.
- The Viewer (moonglow-viewer, `mgv-library` `Library::set_opened_folder`) makes the opened file's
  folder a directory layer at priority 99 above the game for every type, 2DAs included. Checked with
  `mgv render` on a Toolset-written folder: without `placeables.2da` it draws the game's row 0, without
  the model nothing, without the texture an untextured model. Nothing is filed as waiting on the Viewer.
- The folder (`plan`): the item (bytes from `Source::data`, after `ws.flush()`, so unsaved edits are in),
  the Gatherer's non-stock files, and for objects only (`wears: Some`) the worn `.uti`s and
  `LOOK_TABLES` where non-stock. A hak being edited gathers over `hak_view::resources`. A placed object
  goes through `mg_module::palette_add::add_to_palette` with the real `taken`, written to the folder only.
- Gotcha in tests: `app.open_module` rebuilds the load order, so an authored hak layer must be added
  to `Arc::get_mut(app.game)` after it (tests/app/open_in_viewer.rs `viewer_app`).
