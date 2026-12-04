---
type: Decision
title: "Alignment guides in the area view: frame, tolerance, mover, switch, color"
description: "How the area view's alignment guides (area_view::guides) decide what lines up, which object is the mover, where the switch lives and why the guide color is fixed."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-04T03:12:42Z }
touches: [crates/mg-ui/src/area_view/guides.rs, "crates/mg-ui/src/area_view.rs:alignment_guides", "crates/mg-ui/src/area_view.rs:guide_lines", crates/mg-ui/tests/app/alignment_guides.rs]
asks:
  - how do the alignment guides decide two objects line up
  - "why are alignment guides measured in the object's own frame"
  - which object do the guides follow when several are dragged
  - why is the guide color the same in the light theme
fingerprint: v2-8eb5a1d30e9c4aa8
created: 2026-12-04
author: augustaugur
---
## Decided (3 Dec 2026, owner's request "a hint line when a dragged placeable is level with another")
- Pure matcher `area_view::guides::find` on `GuideBox { transform, bounds }` (model_transform + AreaScene::bounds; ghost_box and paste_boxes already have that shape), so drag, palette ghost and paste share one path and unit tests need no scene.
- Frame: the mover's heading from its matrix X axis (not `o.rotation`: model_transform includes the visual transform). A box whose Z axis is tilted more than 1 degree gets no guides. Candidates line up only when facing equal modulo 90 degrees within 1 degree; extents are the 8 corners projected on the frame's axes.
- Tolerance: 4 points at the mover's depth (screen distance of one meter along the camera's right, which is not foreshortened), clamped to 5 mm..10 cm so zoomed out does not call decimeters aligned.
- Edges first: per candidate and axis, Min/Max pairs; middles only when no edge matched (else a middle a hair closer pushed out an edge under PER_AXIS = 2; the unit test with bounds -0.49 shows it).
- Level marks only during Lift / Slide axis 2: on flat ground every object would be "level".
- Mover: first selected (the one snapping moves) for Move/Slide/Lift drags; else ghost; else first placeable/door pasted. Turn/Spin and Q/E show none. No arrow-key object move exists (arrow keys move the camera).
- Candidates: placeables and doors, shown kind, not selected, position within 20 m (squared distance before bounds), middle on screen. Scan only while something moves; 5,000-placeable drag measured no difference (area_editor_at_scale, FRAME_NO_GUIDES=1).
- Drawn in overlays() through handles::Canvas (Lay::Back, under the handles), not in the picture's BoxCopy list: stays out of BoxesKey and the kept boxes.
- Color: Tokens::DARK.accent in both themes, like the handles' one value: the light theme's #175896 was lost over dark ground (pictures, both themes and night).
- Switch: Overlays popover row "Alignment guides" (AREA_TOOLS "Alignment Guides", icon align-guides), per view with the setting `no_alignment_guides` for new views, gated by `view.overlay()`.
## Watch out
- Guides are computed into Marks before overlays and stored in view.guides after `view.posed = copy` (shown borrows the view; no early return between take and put-back).
