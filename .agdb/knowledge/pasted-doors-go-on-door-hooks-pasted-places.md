---
type: Decision
title: Pasted doors go on door hooks (pasted_places)
description: "How a paste or prefab places doors: each pasted door on the hook in reach of where it lands, one hook per door, Alt keeps them off; and where the hooks are lit."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-04T03:25:18Z }
touches: [crates/mg-ui/src/area_view.rs, crates/mg-area/src/lib.rs, crates/mg-ui/tests/app/paste_doors.rs]
asks:
  - Why does a pasted door go on a door hook?
  - How does paste decide where doors go?
  - Why did the paste test not start pasting?
fingerprint: v2-daab1c35db018dd7
created: 2026-12-04
author: augustaugur
---
pasted_places (area_view.rs) is the one place a paste's ghost, boxes and click read. Each door in the clip goes on AreaModel::hooks_near(p, DOOR_REACH) (the order hook_near prefers: the tile's own hooks first, then the nearest) not already taken by an earlier door of the same paste, facing as the hook does; view.hooks_off (Alt, read each frame in input) keeps them all free. The other objects keep their places around the first. Before, a paste had no door case and a door floated like a placeable (the owner's report, 2026-12-03).

The overlays light the hooks the pasted doors take (pasted_doors, position and bearing) and show all hooks while a paste holds a door; the Status Bar adds 'Doors go on the door hooks in reach' and 'Alt + Click: Place doors freely'. Prefabs go through the same paste (object_clip + pasting).

Watch out (tests): Ctrl+C/Ctrl+V reach the view only with the pointer over it; hover before the keys. On tic01's test area, (25.5, 32.5) is on a raised part (z 3); paste_doors.rs uses (25.5, 26.5) as its free point.
