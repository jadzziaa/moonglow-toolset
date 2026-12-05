---
type: Gotcha
title: "Object lift: measured on the floor under it; up to 0.25 m counts as on the ground"
description: "How an object's height above the ground is measured for paste, drag, Copy and prefabs; why the nearest face was wrong on Medieval City 2; the 0.25 m on-ground rule for floating copies on steps."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T02:40:13Z }
touches: ["crates/mg-ui/src/area_view.rs:lift_over", crates/mg-ui/tests/app/paste_steps.rs, crates/mg-ui/tests/app/paste_height.rs]
asks:
  - Why does a pasted object land below the floor on Medieval City 2?
  - Why did pasted lamp posts float above the gravel on the plaza steps?
  - "How is an object's height above the ground measured for paste and drag?"
  - What is ON_GROUND and when does an object keep its lift?
fingerprint: v2-52fbf2d5854d47fb
created: 2026-12-04
author: augustaugur
---
An object's height above the ground (lift_over / lift_on in area_view.rs; kept by paste, drag, arrange, the module tree's Copy, saved prefabs) is measured with Ground::floor_under: the highest walkmesh face at its xy no more than SUNK (1 m) above it.

Rule (owner, 5.16.0): a lift > 0 and <= ON_GROUND (0.25 m) counts as 0, so a drag and a paste put the object on the face under it; higher lifts are kept (Alt raises); sunk objects (negative lift) keep their depth. Why: copies of lamp posts pasted across tcm02's plaza steps (tcm02_p03_*) floated. The plaza walkmesh has ONE face at every point (steps are a 1 m ramp, street 5, gravel 4), and an object exactly on it pastes and drags on the ground every frame; the float came from a small lift the originals already had (placed on the drawn treads, another program, a small raise). Tests: tests/app/paste_steps.rs (tile 1719 at column 1, row 1; plc_lamppost; copy needs the pointer over the view before Ctrl+C).

Wall-foot gotcha: the nearest face (Ground::height(xy, z)) was wrong on tcm02. Its building blocks are faces 3-9 m above the 5 m street with no street face under them; a planter at a wall's foot got a lift of -3.45 to -9 and a paste put the copy that far under the street. No floor under it: the lift is 0 for a copy; a drag keeps its height until a floor is within SUNK (moved(), Lift = Option<f32>). Drop to Ground (G) still uses the nearest face. Reproduce: tests/app/paste_height.rs, tcm02 tile 72 at column 1, row 1, a chest at (16.25, 13, 5).
