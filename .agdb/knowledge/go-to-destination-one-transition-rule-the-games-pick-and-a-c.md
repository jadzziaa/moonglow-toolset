---
type: Decision
title: "Go to Destination: one transition rule, the game's pick, and a cached module read"
description: "Where the transition destination rule lives, how the game's pick among duplicate tags is ordered, and why the module's doors, triggers and waypoints are cached by revision for the menus."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-06T15:23:19Z }
touches: [crates/mg-edit/src/transition.rs, crates/mg-ui/src/destination.rs, "crates/mg-ui/src/blueprint/situated.rs:now_leads_to", "crates/mg-ui/src/tree.rs:menu_links"]
asks:
  - "Which object does a door's or trigger's LinkedTo lead to, and where is that rule in the code?"
  - "Which of several objects with the same tag does the game take, and does Moonglow have a function for it?"
  - "Why does the Outliner's Go to Destination item appear a frame after the menu opens?"
  - "Why not use TagIndex places() order for the game's tag pick?"
fingerprint: v2-2df37e06045b6132
created: 2026-12-06
author: augustaugur
---
## Decided
- The rule is `mg_edit::transition::leads_to` (flags 1 a door of the tag, any other a waypoint; a trigger is reached through its `WP_`+tag waypoint), with `destinations` (all matches, game's first), `destination` (the game's), and `leading_to` (the way back: objects whose *game's* destination is this one; a trigger counts what reaches its `WP_` waypoint). Setup Area Transition's `now_leads_to` calls it and then maps a `WP_X` waypoint back to trigger X, because its window lists triggers, not their waypoints.
- The game's pick (`game_order`): the object loaded last = the area later in `Mod_Area_list` (`Module::areas()`), then the higher index in its GIT list. An area the list leaves out sorts last and is never the pick; no list at all falls back to ResRef order.
- The module's doors/triggers/waypoints are read by `destination::read_gits` (also Setup Area Transition's reader now) and kept on `Moonglow::destination_links`, keyed by (workspace identity, revision, area-names setting). A context menu redraws every frame while open; reading every GIT per frame cost 20 ms on every core in a 300-area module.
- Tree/Outliner rows have no `app` in their menu closure: `tree::menu_links` reads the links only when `egui::Popup::is_any_open`, so the items appear on the frame after the right-click. UI tests `settle` after opening the menu.

## Watch out
- `TagIndex::places` (and `TagView::to_index`) order by sorted `ResKey`, i.e. area ResRef alphabetically, not by the module's area list: do not take `.last()` of it as the game's pick.
- Comparisons are byte-for-byte on the raw tag (`Linked::tag`), not decoded strings.
