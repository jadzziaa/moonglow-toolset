---
type: Decision
title: "Snapping: on/off buttons, F flips it mid-drag (Ctrl is the camera's); old settings migrated in the readers"
description: "How the area view's Snap/Turn on flags and the F flip during a drag work, why it moved from Ctrl, how F shares its key with Focus Selection, and where old snap settings are migrated"
tags: []
status: deprecated
generated: { by: agdb/0.2.0, at: 2026-12-04T12:48:05Z }
touches: ["crates/mg-ui/src/area_view.rs:snapping", "crates/mg-ui/src/settings.rs:Snapping", crates/mg-ui/src/area_view/bar.rs]
asks:
  - where does the area view decide whether a drag snaps
  - how does F flip snapping during a drag
  - why does Ctrl during a drag pan the camera
  - why does F not focus the selection during a drag
  - how are old snap_grid settings read
supersedes: [snapping-on-off-buttons-ctrl-flips-it-mid-drag-old-settings]
fingerprint: v2-1c9e01960c56e856
created: 2026-12-04
author: augustaugur
---
Settings::snapping (Snapping { grid, grid_on, angle, angle_on }, defaults 100 cm / 15 deg, off); the header's magnet and turning arrow are icon_toggles ("Snap"/"Turn"), the lists hold values only. area_view::snapping() runs each frame before input and writes AreaView::snap (effective values, None = off), turn_step (Q/E always turn by the chosen angle), snap_dragging (a drag that snaps is under way: any Drag but Box, a paint stroke, or a palette drag-and-drop with a ghost) and snap_flipped (snap_dragging && SNAP_FLIP held && no text field focused). Every reader of view.snap follows the flags and the flip with no change of its own.
5.15.0 flipped with Ctrl held after the drag began (ctrl_at_drag) and stopped camera_input's Ctrl+Primary pan during an object drag. 5.15.1 (owner's decision, 2026-12-04): the builder pointed out Ctrl moves the camera and Shift is the handles', so the flip is F (const SNAP_FLIP, a fixed key, not a key command, as Ctrl was) and the Ctrl pan during a drag is back. F is Focus Selection's default key (with .): Focus Selection is skipped while view.snap_dragging, so F held before a drag focuses first, then flips; snapping.rs f_during_a_drag_flips_the_snapping fails if F focuses mid-drag. The Status Bar says F: Snap / Move freely, and while held F: Snapping / F: Free; the hint for a no-handle drag (paint, palette) is inserted after the first hint, the handle drag's before Esc so it survives a long readout.
Old settings: snap_grid/snap_angle (Option<u16>) kept as Option<Option<u16>> fields with deserialize_with = kept and skip_serializing; Settings::old_snapping takes them in read_fields and read_eframe_file, NOT in shell_migrate (settings compared right after reading must not carry them).
