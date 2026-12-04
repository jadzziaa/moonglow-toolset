---
type: Gotcha
title: "Object lift: measured on the floor under it, not the nearest face"
description: "How an object's height above the ground is measured for paste, drag and Copy, and why the nearest walkmesh face was wrong on Medieval City 2."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-04T02:42:35Z }
touches: [crates/mg-ui/src/area_view.rs, crates/mg-area/src/walk.rs, crates/mg-ui/tests/app/paste_height.rs]
asks:
  - Why does a pasted object land below the floor on Medieval City 2?
  - "How is an object's height above the ground measured for paste and drag?"
  - "What does floor_under do and why not Ground::height?"
  - How do I reproduce a paste or drag at the foot of a building wall in tests?
fingerprint: v2-47e55fae02fdd160
created: 2026-12-04
author: augustaugur
---
An object's height above the ground (lift_on / lift_over in area_view.rs; kept by paste, drag, the module tree's Copy, saved prefabs) is measured with Ground::floor_under: the highest walkmesh face at its xy no more than SUNK (1 m) above it.

Watch out: the nearest face (Ground::height(xy, z)) was wrong on tcm02. Its building blocks are Obscuring/Nonwalk faces 3-9 m above the 5 m street, with no street face under them. A planter at a wall's foot has its center over the block, got a lift of -3.45 to -9, and a paste put the copy that far under the street (the owner's report, 2026-12-03: the paste landed at z 0, raised by hand to 8.82).

No floor under it: the lift is 0 for a copy; a drag keeps its height until a floor is within SUNK (moved(), Lift = Option<f32>), so it neither climbs onto the block nor sinks. Drop to Ground (G) still uses the nearest face (not changed).

Reproduce: tests/app/paste_height.rs, tcm02 tile 72 (tcm02_b32_01) at column 1, row 1, a chest at (16.25, 13, 5). Walkmesh::of_tile heights already include the tile's base (no +5). Tilt the camera only for a picture: tilted, the pointer meets a nearer face.
