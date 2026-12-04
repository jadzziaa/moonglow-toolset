---
type: Decision
title: "Snapping: on/off buttons, Ctrl flips it mid-drag; old settings migrated in the readers"
description: "How the area view's Snap/Turn on flags, the Ctrl flip during a drag, and the old snap_grid/snap_angle settings work, and why the migration sits in the settings readers."
tags: []
status: deprecated
generated: { by: agdb/0.2.0, at: 2026-12-04T00:10:16Z }
touches: ["crates/mg-ui/src/area_view.rs:snapping", "crates/mg-ui/src/settings.rs:Snapping", "crates/mg-ui/src/area_view/header.rs:snap_combo", crates/mg-ui/src/area_view/bar.rs]
asks:
  - where does the area view decide whether a drag snaps
  - how does Ctrl flip snapping during a drag
  - why does Ctrl during a drag not pan the camera
  - how are old snap_grid settings read
fingerprint: v2-9d245c972e16fb25
created: 2026-12-04
author: augustaugur
---
## Decided (owner's ruling "snap: as recommended", 2026-12-03, a builder's request)
- `Settings::snapping` (`Snapping { grid, grid_on, angle, angle_on }`, defaults 100 cm / 15°, off). The header's magnet and turning arrow are `icon_toggle`s (accessible names "Snap"/"Turn", toggled state); the lists are "Snap grid"/"Turn angle" and hold values only.
- `area_view::snapping()` runs each frame before input and writes `AreaView::snap` (the effective values, `None` = off) and `turn_step` (Q/E always turn by the chosen angle). Every reader of `snap_grid()`/`snap_angle()`/`view.snap` therefore follows the on flags and the Ctrl flip with no change of its own.
- Ctrl flip: `ctrl_at_drag` records whether Ctrl was down when an object drag (any `Drag` but `Box`) or a palette drag-and-drop with a ghost began; `snap_flipped` = dragging && Ctrl now && not at start. Ctrl at the start stays the camera's (`camera_press`).

## Watch out
- `camera_input` used to pan on `command && held.by(Primary)` even mid-object-drag: pressing Ctrl during a move moved the camera too. It is now gated on `view.ctrl_at_drag.is_none()`.
- The old `snap_grid`/`snap_angle` (`Option<u16>`, `None` = off) are kept as `Option<Option<u16>>` fields with `deserialize_with = "kept"` (absent = None, saved None = Some(None)) and `skip_serializing`. `Settings::old_snapping` takes them in `read_fields` and `read_eframe_file`, NOT in `shell_migrate`: settings compared right after reading (the old-file and JSON tests) must not carry the old fields.
- The Status Bar's Ctrl hint is pushed before Esc/Middle Drag: at the end of the row it is cut for room during a move with a long readout.
