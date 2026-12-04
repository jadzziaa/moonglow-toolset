---
type: Decision
title: "Snapping on/off buttons; V flips it mid-drag (Shift allowed, not Ctrl); F is Focus Selection"
description: "Snapping flip during a drag is V held (5.15.2), with Shift allowed and Ctrl refused (Ctrl+V pastes); F is Focus Selection alone again"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-04T21:51:08Z }
touches: ["crates/mg-ui/src/area_view.rs:SNAP_FLIP", crates/mg-ui/src/area_view/bar.rs]
asks:
  - Which key flips snapping during a drag?
  - Why not F or Ctrl for the snap flip?
  - Does the snap flip work with Shift held on the gizmo handles?
  - Does Focus Selection work during a drag?
supersedes: [snapping-on-off-buttons-f-flips-it-mid-drag-ctrl-is-the-came]
fingerprint: v2-e2f7dd1828e044d4
created: 2026-12-04
author: augustaugur
---
Snap and Turn on/off are header buttons. Holding V during a snapping drag (move, turn, tilt, scale, arrow, start location, spawn point, blueprint drag-in, paint stroke) flips them for that drag: area_view.rs SNAP_FLIP = Key::V, read in snapping() as key_down(V) && !modifiers.command, while view.snap_dragging. Shift is allowed (the handles take Shift at the press); Ctrl is refused because Ctrl+V pastes. History: 5.15.0 used Ctrl (but Ctrl moves the camera), 5.15.1 used F (Focus Selection's key, so Focus Selection was gated off during a snapping drag), 5.15.2 moved it to V by the owner's decision and removed that gate. The Status Bar hint (bar.rs flip_hint) reads SNAP_FLIP.name(): 'V: Snap' / 'V: Move freely', and while held 'V: Snapping' / 'V: Free'. Tests: tests/app/snapping.rs, handles.rs a_turn_s_wedge_and_the_snap_s_ticks, status_hints.rs.
