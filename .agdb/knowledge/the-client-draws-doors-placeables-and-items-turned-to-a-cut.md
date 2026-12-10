---
type: Decision
title: "The client draws doors, placeables and items turned to a cut tenth of a degree"
description: "Why the area view draws a door's, placeable's or item's model at mg_rules::placement::client_turn (Bearing 90 shows 89.9), how the server's float chain was found with a shader probe and an LD_PRELOAD shim, and what was ruled out."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-07T08:20:11Z }
touches: ["crates/mg-rules/src/placement.rs:client_turn", "crates/mg-area/src/lib.rs:client_rotation", "crates/mg-corpus-tests/tests/client_render.rs:orientation_look", "crates/mg-corpus-tests/tests/client_render.rs:panels_look"]
asks:
  - Why does a placeable at Bearing 90 show a seam or skew in the game but not in the area view?
  - "How does the game client round or quantize an object's facing or Bearing?"
  - "How can I read the client's world matrix or which libm calls it makes for an object?"
  - Why does model_transform differ from transform for a placeable?
fingerprint: v2-9d0844cf2472472d
created: 2026-12-07
author: augustaugur
---
## Decided
- The server sends a door's, placeable's or item's turn in tenths of a degree, cut (trunc) from f32 math: door/placeable q = sincosf(Bearing*0.5); angle = atan2f(2c*s, 1-2s^2); item angle = atan2f(-XOrientation, YOrientation); deg = angle*(180/pi_f32), +360 if < 0; tenths = trunc(deg*10). Reproduces 118 client readings bit for bit (mg-rules tests). Creatures arrive whole; visual-transform rotations are not cut.
- model_transform draws AreaObject::client_rotation; transform() keeps the file's turn (walkmesh is server-side). Items keep their read XOrientation/YOrientation (AreaObject::facing), used only while rotation is unchanged.
## How it was found
- orientation_look: a cube with UVs in 100..101; inc_standard.shd patched to pass m_view_inv*m_mv through varyings and paint 16 cells with its entries (16 bits each in R,G; cell index in B). Read to 0.00002 deg.
- tools/nwclient MG_CLIENT_PRELOAD with a shim logging sinf/cosf/sincosf/atan2f from the main binary (caller < 0x7f...): showed sincosf(b/2) (quaternion), the server's atan2f, and the client's atan2f of a vector already cut to 40.9 deg made with no libm call.
## Tried and ruled out
- Fitting chains on (cosf b, sinf b) or degrees in f64: ~10/97 wrong; the quaternion vector and the f32 180/pi_f32 constant were both needed. Truncating negatives toward zero and floor both fail; the +360 happens in degrees before *10.
## Watch out
- The first grid row (y=13 about a player at 20,20) hides under the chat window; door meshes don't take the probe (use the shim). A cube texture with alpha cuts cells (use an opaque one). The log only flushes if the shim fflushes every line (the client is killed -9).
- Measured on Linux glibc; Windows/macOS libm could cut a few turns otherwise (deferred).
