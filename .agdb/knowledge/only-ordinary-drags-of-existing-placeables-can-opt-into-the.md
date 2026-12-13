---
type: Decision
title: Only ordinary drags of existing placeables can opt into the tile border
description: BR103 allows scenery past the area edge while protecting drags from extreme ground projections and keeping each placeable at its own height.
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-13T04:06:38Z }
touches: [crates/mg-ui/src/area_view.rs, crates/mg-ui/src/options.rs, crates/mg-ui/tests/app/drag_outside.rs]
asks:
  - How can I drag a placeable outside the area boundary?
  - Why does a drag stop following the pointer near the horizon?
  - What happens to Stick to Ground beyond the last tile?
  - Why does a mixed selection still stop at the area edge?
fingerprint: v2-4744255707a2c8bd
created: 2026-12-13
author: August
---
BR103 A, December 12, 2026. Tools › Options › Area › Allow dragging outside area defaults to off. Capture eligibility after the press resolves the selection. Only an ordinary Move of existing placeables can opt in. A mixed selection still uses kept_in_area. Leave area_point alone so placement, paste and the start location stay on the tiles. Axis handles have their own path.

The pointer ray can miss the walkmesh and hit the fallback plane kilometers away (ui-area review A11). Check the press as well as later samples, since the offset subtracts the press. Use the picked object as the anchor for a distant press. In the enabled case, accept finite points through the full five-tile border even if hidden. Ignore farther samples so the last good offset holds until the pointer returns. Otherwise the usual pointer clamp applies. Keep this upstream of snapping so the whole group takes one offset.

The border is scenery. Ground looks up real tiles only. With no floor under its destination, moved_by keeps each original Z and stuck has no floor for Onto Objects. A group straddling the edge can therefore have one chest on its floor and another still raised. The drag_outside app tests exercise the real area view and the edited GIT.
