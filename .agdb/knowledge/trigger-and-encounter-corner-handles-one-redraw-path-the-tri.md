---
type: Decision
title: "Trigger and encounter corner handles: one redraw path, the trigger stays put, crossing refused"
description: "How the area view's corner handles reshape triggers and encounters (5.17.0), why the trigger's position does not move to its first corner, why a crossing outline is refused rather than warned of, and the traps met testing them."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T05:54:59Z }
touches: ["crates/mg-ui/src/area_view.rs:redraw_outline", "crates/mg-ui/src/area_view.rs:Refused", "crates/mg-ui/src/area_view.rs:corner_at", "crates/mg-ui/src/area_view.rs:edge_at", "crates/mg-module/src/instances.rs:outline_crosses", crates/mg-ui/tests/app/trigger_corners.rs]
asks:
  - Can I reshape a trigger by dragging its corners in Moonglow?
  - "Why does a trigger's XPosition not follow its first corner after a corner edit?"
  - Why is a corner drop refused when the outline would cross itself instead of a warning?
  - "My trigger order test fails on the first corner even though the square is drawn from the west: why?"
fingerprint: v2-4d15488a36411814
created: 2026-12-05
author: augustaugur
---
## Decided
- Every corner edit (Move Corner, Add Corner, Remove Corner) goes through `redraw_outline`, Redraw Polygon's own writer, which now takes the step's name. So a trigger is saved in Aurora's order (`outline_order`: counterclockwise from the smallest X then Y), every corner re-grounded (not only the moved one), ZPosition 0. A corner moved west of the first becomes the first.
- The trigger's XPosition/YPosition stay where they were; the points are relative to them. That is what `redraw_outline` (Moonglow's Redraw Polygon) does, and the brief was to do the same; only a new drawing puts the trigger at its first click. Aurora's Redraw Polygon does move the trigger: in `~/.local/share/moonglow-oracle/captures/transition-triggers/36-r2-e-redraw.mod` (against 35), area gamma's last trigger went from (24.54, 31.77, Z 5.53) to (2.00, 19.98, Z 0), (0, 0) among the new points (the new first click). Moonglow's Redraw keeps the position: a divergence older than the corner handles (the existing redraw test redraws on the same square, so it never showed), filed in docs/deferred.md as beyond the request. A corner edit has no first click; keeping the position also keeps the trigger's location for scripts while a corner is nudged. So after an edit the trigger can stand away from every corner; tests must not assert a point at (0, 0).
- Encounters keep their corner order (Aurora's not measured) and their points are written against the encounter's own ZPosition (mg-area reads them as position + point); before this, Redraw Polygon wrote them as if ZPosition were 0.
- A crossing outline is refused (`Refused::of`, `mg_module::instances::outline_crosses`), not allowed with a warning: the client shows and clicks a transition by the way its points run, and a crossing outline runs both ways (`outline_order` decides by signed area, meaningless then). An outline that already crosses takes every edit, so it can be untangled. A corner within 5 cm of its neighbor is refused too (drawing skips such clicks). The refusal is a red chip during the drag and a timed Status Bar note (`corner_refused`, four seconds, as `wheel_refused`).
- Corners come first in `handle_under` (before spawn handles and rings, no Shift). An edge (`edge_at`, away from corners, and only where `press_target` picks nothing or that outline: a door or waypoint on the edge is clicked as itself, `an_object_on_an_edge_is_clicked_as_itself`) is not a Handle: a click there skips the selection logic, a double click adds a corner before Properties opens, and a right click on a corner keeps the selection (`menu_corner` stored at the click, as `menu_at`).

## Watch out
- Corners drawn by clicks in a UI test land a few hundredths off, and Aurora's order compares exactly: a square's two western corners tie on X only nominally, so the first corner flips. Set the Geometry exactly with an edit (trigger_corners.rs `chosen_square`).
- `shot_dir` empties its folder on every call: take it once for several pictures.
- `ground_at` follows the pointer's ray to the first ground it meets: a point on low ground seen past a raised tile lands on the raised tile. Pick test targets the camera sees directly.
