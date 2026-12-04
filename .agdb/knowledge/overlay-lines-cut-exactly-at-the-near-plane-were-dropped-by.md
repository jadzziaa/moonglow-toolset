---
type: Fact
title: Overlay lines cut exactly at the near plane were dropped by project_by (ghost box uprights flickered)
description: "The area view's egui overlays (the placement ghost's box, paste boxes, outlines, walkmesh faces) cut lines and faces at camera.near with clip_segment/clip_polygon, then projected with project_by, which refuses w < near. The cut end's w fell either side of near by rounding, so whole edges came and went. Fix: cut_depth cuts a millimeter and a thousandth beyond least. The GPU Scene::boxes path was never at fault."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-04T02:04:27Z }
touches: [crates/mg-area/src/pick.rs, crates/mg-ui/src/area_view.rs, crates/mg-ui/tests/app/selection_boxes.rs]
asks:
  - "Why do a box's vertical edges flicker or vanish when the camera is low and close?"
  - Why does the ghost box of a blueprint being placed lose its uprights?
  - Is the selection-box flicker in the GPU box shader or the egui overlay?
  - Why does clip_segment cut slightly beyond the near plane?
fingerprint: v2-73309783eebbfb79
created: 2026-12-04
author: augustaugur
---
## Found (3 Dec 2026, owner's report 'the wireframe for selections flickers')
- The cyan (120,230,255) box in the report was the placement ghost's box (area_view.rs, marks.ghost_box), drawn by egui lines through the 'segment' closure: clip_segment(camera, a, b, camera.near) then Projector::at -> project_by, which returns None for clip.w < near. A cut end sits exactly on the near plane, and depth() and the matrix's w are computed apart, so about half of the cut ends were refused and the whole line dropped. The camera was still in the recording; the box moved with the pointer.
- Fix: pick::cut_depth(least) = least + |least|*1e-3 + 1e-3, used by clip_segment and clip_polygon (screen_polygon, face_on_screen, walkmesh overlays get it too).
## Ruled out
- Scene::boxes (line.wgsl box_corner): sweeps of thousands of cameras (tops behind the eye, cut points to 8e6 px, looking up and down, MSAA targets, the vine's own 10.5 m box in the real area view) drew every edge. The owner's adapter was the same RX 9070 XT/Vulkan as the tests.
## Watch out
- Find which path draws a line by its color first: egui overlay strokes vs Scene::boxes (selection color, handle_turn).
- The ghost box takes a blueprint's uniform scale only (scale.x): a chest scaled (0.6,0.6,10) got a 0.6 m box. Tests use the game's Pillar1 (placeables.2da 78) at 2 for a 7.5 m box.
