---
type: Decision
title: "Trigger and encounter corner handles: one redraw path, the object on its first corner, crossing refused"
description: "How the area view's corner handles and Redraw Polygon save triggers and encounters (5.17.0): where the object stands, Aurora's order and its tie rule (measured), why a crossing outline is refused, and the traps met testing them."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T07:23:57Z }
touches: ["crates/mg-ui/src/area_view.rs:redraw_outline", "crates/mg-ui/src/area_view.rs:StandAt", "crates/mg-ui/src/area_view.rs:Refused", "crates/mg-ui/src/area_view.rs:edge_at", "crates/mg-module/src/instances.rs:outline_order", "crates/mg-module/src/instances.rs:outline_crosses", crates/mg-ui/tests/app/trigger_corners.rs, crates/mg-corpus-tests/tests/aurora_trigger_order.rs]
asks:
  - Can I reshape a trigger by dragging its corners in Moonglow?
  - Where does a trigger or encounter stand after Redraw Polygon or a corner edit?
  - Which corner does Aurora save first when two corners have the same X?
  - "Does Aurora order an encounter's outline the way it orders a trigger's?"
  - Why is a corner drop refused when the outline would cross itself instead of a warning?
fingerprint: v2-623e4c143cf0b284
created: 2026-12-05
author: augustaugur
---
## Decided
- Every corner edit (Move Corner, Add Corner, Remove Corner) and Redraw Polygon go through `redraw_outline`, for triggers and encounters alike: points in Aurora's order (`outline_order`), every corner re-grounded (ground + 0.025), ZPosition 0, XPosition/YPosition moved to the first corner and the points rewritten relative to it.
- Where the object stands (`StandAt`): Redraw Polygon puts it on the first click (Aurora's, measured); a corner edit has no click, so it goes to the first corner as saved (the owner's ruling, 2026-12-05). A corner moved west of the first becomes the first and the trigger follows it.
- Aurora's order, measured: counterclockwise from the smallest X; of points with exactly the same X, the one CLICKED FIRST, whatever its Y. The old rule "then smallest Y" came from one case both rules fit. Evidence: `~/.local/share/moonglow-oracle/captures/encounter-redraw/01-redrawn.mod` (ENC_TWO: tie of clicks 3 and 4, starts at click 3 of the greater Y) and `04-triggers-tied.mod` (TRG_TWO the same; TRG_ONE: clicks 1 and 2 tied, starts at click 1, of the greater Y). Implementation: pick the smallest-X index in the given order BEFORE reversing a clockwise outline, then rotate to it (dropping the Y term from a min over the reversed order picks the wrong one for clockwise input). With no clicks (corner edit, Verify) the stored order stands for them, so an Aurora-saved outline keeps its first corner.
- Encounters, measured (`encounter-redraw/00-raised` to `01-redrawn`): Redraw Polygon on encounters at ZPosition 0.5 and 2 put each at height 0 on its first click, points relative at ground + 0.025, in the triggers' order. Painted encounters are ordered too (placement-defaults). Moonglow now orders encounters in painting, Redraw, and the handles.
- A crossing outline is refused (`Refused::of`, `outline_crosses`), not warned of: the client shows and clicks a transition by the way its points run, which a crossing outline runs both ways. An outline that already crosses takes every edit. A corner within 5 cm of its neighbor is refused too.
- Corners come first in `handle_under`; an edge (`edge_at`) gives way where `press_target` picks another object (a waypoint on the edge is clicked as itself).

## Watch out
- Exact ties in X are rare in Aurora (its clicks pass through a perspective projection, so a column of the screen gives slightly different X at different rows); they came only on the view's center column. In Moonglow, grid snap makes them common, which is why the tie rule matters.
- Clicks in a UI test land a few hundredths off: set the Geometry exactly with an edit (`trigger_corners.rs` `exactly`) when a test depends on a tie.
- `shot_dir` empties its folder on every call: take it once for several pictures.
- `ground_at` follows the pointer's ray to the first ground it meets: a target on low ground seen past the raised tile lands on the raised tile. Pick targets the camera sees directly.
- Aurora probe: the start location must be repainted (Paint Start Location, palette button at 1253,97) or the save fails; Redraw Polygon is in the object's right-click menu in the view.
