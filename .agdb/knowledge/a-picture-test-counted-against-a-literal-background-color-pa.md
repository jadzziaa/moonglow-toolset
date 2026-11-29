---
type: Gotcha
title: A picture test counted against a literal background color passes on nothing drawn
description: "Why the swung cape's picture test failed only on Metal: nothing was ever drawn, and the test's literal background [51,64,77] differs by one in rounding between RADV (76) and Metal (77)."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T05:39:10Z }
touches: ["crates/mg-preview/src/compose.rs:a_swung_cape_is_drawn_where_it_swings_and_at_rest_as_posed"]
asks:
  - Why does a_swung_cape_is_drawn fail on macOS with 0 pixels drawn?
  - Does Metal round a clear color differently from RADV?
  - How should a render test count the pixels that are drawn?
  - Is the dangly cape not drawn on Metal?
fingerprint: v2-64880b3d248d0093
created: 2026-11-29
author: augustaugur
---
CI 28's macOS job failed compose::pose_tests::a_swung_cape_is_drawn_where_it_swings_and_at_rest_as_posed with 'the cape and its wearer are drawn: 0 pixels'. Not a Metal rendering fault: on Linux too nothing was drawn. The run animation turns the cape's bone a quarter about z, so the cape hangs in the plane x = 0, and the camera (Camera::orbit yaw -pi/2, eye at x = 0) lay in that plane: edge on, zero area; its wearer's mesh stood at x = -2, out of the 40-degree view. The test counted pixels unlike [51, 64, 77], the background 0.2/0.25/0.3 as 8 bits; RADV writes 0.3 x 255 = 76.5 as 76, Metal as 77, so on Linux all 16384 background pixels counted and it passed vacuously (its at-rest byte-for-byte check compared two empty pictures). Established by dumping the picture's histogram on RADV: one color, [51, 64, 76, 255]. Fix: camera from the south-west (yaw -3pi/4, distance 2.5, target z 0.5), and count pixels unlike a render of the empty scene (198 drawn, 1513 differ when swung, on RADV). Rule: a render test compares against a picture of the empty scene, never a literal background value, and dumps what it counts once to see it is not zero on its own machine.
