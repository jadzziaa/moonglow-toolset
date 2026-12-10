---
type: Decision
title: "New Palette: one plan for the count and Make; Aurora reads a skeleton from nothing; DM Creator needs a CD key"
description: "How New Palette (T5) computes its moves, what a skeleton from nothing holds and Aurora's reading of it, why the DM Creator question is unsettled, and test gotchas."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-07T06:33:53Z }
touches: ["crates/mg-module/src/palette.rs:new_palette", "crates/mg-ui/src/palette_categories.rs:new_window", crates/mg-corpus-tests/tests/aurora_new_palette.rs, crates/mg-corpus-tests/examples/new_palette_probe_module.rs, crates/mg-corpus-tests/tests/client_render/joined.rs]
asks:
  - "Which blueprints does New Palette move, and why not hidden or hak ones?"
  - What fields does a palette skeleton made from nothing need for Aurora to read it?
  - "Does the DM Creator read placeablepalcus.itp or placeablepal.itp, and how do I check?"
  - How do I drive Aurora for a capture session under the display lock across many commands?
fingerprint: v2-7f92a78858694bab
created: 2026-12-07
author: augustaugur
---
- `palette::new_palette(module, game, kind, &NewStart)` is the one plan: the window shows its count, Make runs it again (after `ws.flush()`) and applies skeleton + `SetField` moves as one Command. Moves = module blueprints whose `category_of` (not 255) the new skeleton's ids lack; hidden (255) stays hidden, haks' blueprints are not the module's (their entries drop on save via `restructured`). Game start uses `game_skeleton` (skips the MODULE layer) sorted by name, moves none, reports `leaving`.
- Skeleton from nothing: ITP, MAIN [one category NAME+DELETE_ME, ID 0], NEXT_USEABLE_ID 1, RESTYPE word = restype id; no TYPE 0 placeholder. Aurora 89.8193.37 reads it (captures `newpal/`): Custom tab by name, save writes the skeleton byte for byte, Refresh Palette gives the same entries. A file start keeps the file's bytes (lossless); `checked_skeleton` refuses wrong RESTYPE, RESREF leaves (palstd/palcus), no category.
- DM Creator question: needs a joined DM client, which needs the owner's CD key (`MG_CLIENT_CDKEY`); unset here, so `joined_dm_creator_reads_the_custom_palette` (ignored) only skips. Never hunt for or copy the key.
- Aurora session by hand: one background `tools/locks.sh hold display -- bash -c 'export DISPLAY=$(tools/aurora/headless.sh start); echo $DISPLAY > F; run-aurora.sh & ; until [ -e STOP ]; do sleep 2; done; run-aurora.sh kill'`, then xdrive calls with DISPLAY from F and MOONGLOW_LOCKS_HELD=display; touch STOP to end. Aurora's startup Welcome list takes typed names; menus open on a click after a pointer move; right-click a palette row (not the empty space) for Refresh Palette.
- A screens test started in the background compiles whatever sources exist when rustc reaches the crate: take "before" pictures before editing mg-ui.
