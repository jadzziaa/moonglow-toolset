---
type: Decision
title: The Start Location row in the Outliner and the module tree (5.13.0)
description: "How the start location's row is built (TreeAt::Start, StartRow, act_on_start), why it comes first, and the selection-follow and pending-pick traps."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-02T12:57:03Z }
touches: ["crates/mg-ui/src/tree.rs:act_on_start", "crates/mg-ui/src/tree.rs:StartRow", "crates/mg-ui/src/tree.rs:follow_selection", "crates/mg-ui/src/outliner.rs:panel", "crates/mg-ui/src/area_view.rs:start_area"]
asks:
  - "Where does the Outliner's Start Location row come from?"
  - "How does a click on the module tree's Start Location row select it with the area's tab closed?"
  - "Why does the keys' cursor move between the start row and an object's?"
  - Why is the start row first among the kinds?
fingerprint: v2-9d863c7fd2c756c7
created: 2026-12-02
author: augustaugur
---
## Decided
- One row, first above the kinds (always in sight above kinds opened to hundreds of rows), only in the module's entry area (`area_view::start_area` / `start_location`). Drawn by `tree::start_row` inside `contents_ui` (param `start: Option<StartRow>`), so the module tree under an area opened out has it too; under the tree's Filter it is left out (contents_ui has no filter text, and the Filter lists objects found). The tree's row has no eye and no reveal.
- Keys: `TreeAt::Start(area)` and `Step::GoStart`; `area_key_rows` takes a `start` flag, the tree's `Outs` is `(start_listed, kinds)`. Results come back in `ContentKeys.start_asked / start_eye / start_listed`; both callers act through `tree::act_on_start(app, area, Asked, in_tree)` (Select / Go / Adjust).
- The Outliner's row is named "Start Location, where players start" (apart from the tree's "Start Location", as kinds and objects are); its eye is named "Show Start" like the header toggle and goes through `area_view::show_start_marker` -> `share` (one state). Hiding it does not unselect the start (share() never did, for the header toggle either).
- Menu: Go To and Adjust Location… (the ring's menu has Adjust Location… and Focus Selection, no "Go to Start Location"); Adjust left out when read-only. Ctrl/Shift+click on the row selects nothing, as on the marker.

## Watch out
- Marking is `view.start_is_selected() || cursor == Start`: a test of the view's mark must have the keys' cursor elsewhere, or it passes with the view's part removed.
- The Outliner's `seen` holds (area, selection, start_selected): with the start toggled the selection stays `[]`, so comparing the selection alone never notices. The cursor follows both ways between `TreeAt::Start` and `TreeAt::Object`. In `tree::follow_selection` the start is worked out before the object block: selecting the start empties the selection, and that block would set the cursor to None before the start block could move it.
- With the area's tab closed (module tree), selection goes through `app.start_pick: Option<(area, adjust)>`, consumed in the view's draw beside `start_focus`; setting `app.adjust` before the view exists lets adjust_window see `(false, [])` on the first frame and swap to an empty dialog.
- act_on_start drops pending `area_select`/`area_focus`/`area_adjust` of the area, else an object picked before the tab opened wins.
- The extra row pushed the Outliner's last eye under the Status Bar in icon_tips' 800-high window: that test now passes over a button cut by the bar.
