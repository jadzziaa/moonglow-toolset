---
type: Decision
title: The Start Location row in the Outliner and the module tree (5.13.0)
description: "How the start location's row is built (TreeAt::Start, StartRow, act_on_start), why it comes first, and the selection-follow and pending-pick traps."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-02T12:39:31Z }
touches: ["crates/mg-ui/src/tree.rs:act_on_start", "crates/mg-ui/src/tree.rs:StartRow", "crates/mg-ui/src/outliner.rs:panel", "crates/mg-ui/src/area_view.rs:start_area"]
asks:
  - "Where does the Outliner's Start Location row come from?"
  - "How does a click on the module tree's Start Location row select it with the area's tab closed?"
  - "Why does the Outliner's keys' cursor move between the start row and an object's?"
  - Why is the start row first among the kinds?
fingerprint: v2-bd590a08eee86c69
created: 2026-12-02
author: augustaugur
---
## Decided
- One row, first above the kinds (always in sight above kinds opened to hundreds of rows), only in the module's entry area (`area_view::start_area` / `start_location`). Drawn by `tree::start_row` inside `contents_ui` (param `start: Option<StartRow>`), so the module tree under an area opened out has it too; under the tree's Filter it is left out (contents_ui has no filter text, and the Filter lists objects found).
- Keys: `TreeAt::Start(area)` and `Step::GoStart`; `area_key_rows` takes a `start` flag, the tree's `Outs` is `(start_listed, kinds)`. Results come back in `ContentKeys.start_asked / start_eye / start_listed`; both callers act through `tree::act_on_start(app, area, Asked, in_tree)` (Select / Go / Adjust).
- The Outliner's row is named "Start Location, where players start" (apart from the tree's "Start Location", as kinds and objects are); its eye is named "Show Start" like the header toggle and goes through `area_view::show_start_marker` -> `share` (one state).
- Menu: Go To and Adjust Location… (the ring's menu has Adjust Location… and Focus Selection, no "Go to Start Location"); Adjust left out when read-only.

## Watch out
- The Outliner's `seen` holds (area, selection, start_selected): with the start toggled the selection stays `[]`, so comparing the selection alone never notices. The cursor-follow moves between `TreeAt::Start` and `TreeAt::Object` both ways (outliner.rs and `tree::follow_selection` with `tree_seen_start`); without it a row clicked keeps the cursor mark after an object is selected in the view.
- With the area's tab closed (module tree), selection goes through `app.start_pick: Option<(area, adjust)>`, consumed in the view's draw beside `start_focus`; setting `app.adjust` before the view exists lets adjust_window see `(false, [])` on the first frame and swap to an empty dialog.
- act_on_start drops pending `area_select`/`area_focus`/`area_adjust` of the area, else an object picked before the tab opened wins.
