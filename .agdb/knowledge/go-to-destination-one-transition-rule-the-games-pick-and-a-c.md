---
type: Decision
title: "Go to Destination, the game's pick and cached module reads"
description: "Which object a transition selects, how the menus handle duplicate tags and which edits refresh links and resource rows."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T09:23:50Z }
touches: [crates/mg-edit/src/transition.rs, crates/mg-ui/src/destination.rs, "crates/mg-ui/src/blueprint/situated.rs:now_leads_to", "crates/mg-ui/src/tree.rs:WorkspaceStamp"]
asks:
  - "Which object does a door's or trigger's LinkedTo lead to?"
  - Which of several objects with the same tag does the game take?
  - When do Go to Destination and the resource tree read changed GITs?
  - "Why can't TagIndex::places supply the game's order?"
fingerprint: v3-d2c601be53239bc9.c74b85b3c4569b28/43ee0c3341d7cf96/d02ce0067d3d65c0.2b41f900f1ed2f66.180923d579814e51/cd7ddaa7126011fb/a1d3c5d1a1bbb95c.12cc1ad17ac6abc3
created: 2026-12-06
author: augustaugur
---
## Transition rules

* `mg_edit::transition::leads_to` reads `LinkedToFlags`. A value of 1 means a door. Other values mean a waypoint. Compare the raw tag bytes. A trigger is reached by its `WP_` plus tag waypoint. Setup Area Transition's `now_leads_to` maps it back to the trigger for display.
* `destinations` orders matches by game load order, last first. The later area in `Mod_Area_list` wins, then the higher index in its GIT list. Unlisted areas sort last and are ineligible. With no list, use ResRef order. `game_pick` takes the winner from an ordered list. `destination` combines the two operations. `TagIndex::places` sorts alphabetically by resource key and cannot give the game's pick.
* `leading_to` ranks the matching targets once for all incoming links. Each source skips itself. A door linked to its own tag may therefore take the second door. Preserve this when optimizing for many links to one object.

## Refreshing the menus

* Tree and Outliner menus ask for links when the transition items are drawn. A right-click can show them immediately. An unrelated popup needs no module scan.
* `destination::links_in` reads the transition lists from loaded GITs or module bytes. Refresh changed lists and positions, the area order from the open IFO and labels as needed. A first read or a large or untracked change uses the parallel reader.
* The resource tree and the link cache share `WorkspaceStamp`. Use `Workspace::touched_since` to handle edits, Undo and Redo, and fall back to a full read on a new workspace, unknown history or unexplained resource name changes. A script body edit need not reorder or refilter a tree row.
