---
type: Decision
title: "Stick to Ground: where the drag rule lives, Space's flip, and why tests turn the ring off"
description: "How Stick to Ground (area header toggle, Space held flips it) changes a drag's heights, what it leaves alone, the per-drag surface cache, and the UI-test gotcha that a press on a post's pole took the turning ring."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-12T16:44:18Z }
touches: ["crates/mg-ui/src/area_view.rs:drag_lift", "crates/mg-ui/src/area_view.rs:stuck", "crates/mg-ui/src/area_view.rs:STICK_FLIP", crates/mg-ui/tests/app/stick_to_ground.rs]
asks:
  - Where is Stick to Ground applied in a drag?
  - "Why doesn't Arrange or an arrow drag stick to the ground?"
  - Why does my area drag test turn the object instead of moving it?
  - Is the Space flip bindable in Options Keyboard?
fingerprint: v2-3fb667ba39665ee5
created: 2026-12-12
author: August
---
Builder request 12 Dec 2026, owner rulings E-1a (toggle), sunk keeps depth, E key Space.
- Rule: drag_lift(kind, lift, stick) = lift.min(0) for Placeable/Door/Item/Store when stick (sticks()); waypoints/sounds keep height. Applied ONLY in AreaView::dragged's unlocked Drag::Move arm via stuck()/moved_by(stick=true); moved() (also used by Arrange) passes false. X/Y arrow drags (locked) keep their height on purpose (earlier builder report). The floor is still found from the object's real lift (near = z - real lift); only the result uses the stuck lift.
- With Onto Objects: ray down from floor+ONTO_REACH, object tops only (not ground: a bridge 1.5 m up would catch it). Candidates = shown placeables/doors not selected with xy AABBs, cached per drag in AreaView::drag_surfaces (cleared with lifts) as Footprints: boxes bucketed in 2 m squares (boxes over 32 squares a side, or none, in `everywhere`). A ray at each box (hits_box inverts a matrix) for each dragged object was 0.6 s a frame; a scan of every AABB per dragged object was still 2.6 ms (release, 2,500 over 2,500) and the mesh hits were negligible (a temporary switch skipping ray_hit changed nothing); the grid made it 0.07 ms. Measure with AreaView::dragged() called in a loop mid-drag (pub): whole harness frames (~30 ms) were too noisy, and eu-stack is refused (ptrace not permitted) on this machine.
- Commit: moves_command takes hand: &dyn Fn(ObjectKind)->bool; the stick release passes sticks, so only stuck objects get hand_lift_edit (MG_Lifted cleared), a waypoint in the same drag gets plain move edits.
- Space: STICK_FLIP const, hard-coded like SNAP_FLIP (V), computed in snapping() with keyboard_taken guard (egui fakes a click on the focused widget on Space); view.stick_to_ground = setting != stick_flipped, each frame.
- Test gotcha: holding a lamp post by its pole 1 m above its feet while the post stands on the floor grabbed the turning ring (facing changed 35/311 degrees, no move); with 2 selected, same. Set settings.no_turn_ring = true in such harnesses. kittest drag_at/drop_at worked no better than press()+step.
