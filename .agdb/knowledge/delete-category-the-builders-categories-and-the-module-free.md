---
type: Decision
title: "Delete Category: the builder's categories, and the module-free game skeleton"
description: "Palette Delete Category is offered only for categories of the module's own skeleton that the game's and haks' skeleton lacks; that base skeleton must skip the module layer of the resman; blueprints go to a chosen category since a group holds none; Aurora has no category editor."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T21:40:21Z }
touches: [crates/mg-ui/src/palette_categories.rs, crates/mg-module/src/palette.rs]
asks:
  - Why does Delete Category not show on a category the builder added?
  - "How does Moonglow tell the builder's palette categories from the game's?"
  - "Where do blueprints go when a custom palette category is deleted, and what does Aurora do?"
  - "Why does the custom palette keep an empty LIST after delete, save, undo, save?"
fingerprint: v2-dafb5d498e03ad81
created: 2026-12-05
author: augustaugur
---
- Builder's = `palette::builders_categories(own, game_skeleton)`. `game.resman.get(skeleton_key)` is WRONG for the base: the open module is a resman layer, so it returns the module's own skeleton and nothing counts as the builder's. `palette::game_skeleton` skips the MODULE layer (`elsewhere_gff`).
- A category's parent is always a group (no ID+LIST nodes in skeletons), which holds no blueprints, so "move to parent" is impossible. Aurora has no category add/rename/delete (only TdlgPaletteChooser); an orphaned blueprint leaves Refresh Palette and goes to the first category at Edit+OK. Moonglow asks, preselecting the first other category of the group, else the first of the list (owner ruled "as recommended", builder RulesOfOverwatch, 2026-12-05).
- The question re-runs `palette_categories::delete` at its Delete click against the module as it is then, so it never applies stale counts. An open Palette Categories window with changes refuses (its OK would overwrite); one without changes is closed.
- Delete, save, undo, save leaves the emptied category with an empty LIST in the palcus (`drop_empty_lists` only drops lists the file never had). The same code path serves any blueprint moved out of a category across a save (reasoned, not tested); left as is. Undo before a save leaves the palcus byte-identical (skeleton equals saved: palcus not rewritten).
