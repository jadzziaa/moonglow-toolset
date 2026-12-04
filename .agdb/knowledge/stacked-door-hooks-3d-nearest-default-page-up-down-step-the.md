---
type: Fact
title: "Stacked door hooks: 3D-nearest default, Page Up/Down step the stack (hook_pick)"
description: "A door takes, of hooks in 4 m ground reach, the tile-under-pointer hook first, then the 3D-nearest (hook_near); Page Up/Down while a door goes on a hook step through hooks within HOOK_STACK (0.5 m) via AreaView::hook_pick (a Cell, cleared by picked_hook when the pointer's nearest hook is in another stack or none). Stock test tiles: trm02 tile 331, tcm02 tile 1607."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-04T02:47:44Z }
touches: [crates/mg-area/src/lib.rs, crates/mg-ui/src/area_view.rs, crates/mg-ui/tests/app/free_doors.rs]
asks:
  - How do I place a door on a hook directly above another hook?
  - Why does Page Up change the door hook instead of moving to the next surface?
  - Which stock tiles have door hooks stacked one above another?
  - "Why does a dragged door stay on its own floor's hook?"
fingerprint: v2-64a08a18368bd475
created: 2026-12-04
author: augustaugur
---
## Decided (3 Dec 2026, owner's ruling via the orchestrator)
- hook_near ranks: tile under p first, then 3D distance (was ground-plane distance; stacked hooks tied and the list order won, so the upper one was unreachable). door_at passes the walkmesh hit under the pointer (Ground::hit, any floor), door_drag_hook passes the door's own z: a drag keeps its floor.
- AreaView::hook_pick (Cell, so &self paths door_at/door_drag_hook use it): picked_hook keeps it only while the nearest hook is in its stack (AreaModel::hook_stack, HOOK_STACK 0.5 m), else clears it.
- input(): Page Up/Down with a door on a hook (ghost_door Hook, or a lone door's Move drag onto a hook) call step_hook; if it moved, the key is consumed (keymap.consume) so the surface step below does nothing.
- Pastes put doors on no hook (unchanged).
## Watch out
- Stock stacked hooks: only trm02 tile 331 (5.9/9.9 m) and tcm02 tile 1607 (10.22/15.07 m) among the stock tilesets scanned.
- UI test drags at a low camera: a few pixels move the ground offset meters (grazing); drag from pitch 1.0.
- A point 'beyond' the stack toward the camera fell outside the view; check rect.contains before hovering.
