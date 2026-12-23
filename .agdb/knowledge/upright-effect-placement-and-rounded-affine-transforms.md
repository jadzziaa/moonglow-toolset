---
type: Gotcha
title: Upright effect placement and rounded affine transforms
description: Why a pitched beam can roll near south and why a valid inverse can fail an exact affine test.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-23T10:44:22Z }
touches: ["crates/mg-area/src/scene/effects/motion.rs:facing", "crates/mg-area/src/scene/effects.rs:affine_transform"]
asks:
  - Why does a local Z lift lower the source of a southbound beam?
  - How should a vertical or zero-length projectile face?
  - Why does a location effect reject an inverse affine transform?
fingerprint: v3-b76519da9b0d63d5.8be65d9b71538a7c.0c688500d2309273
created: 2026-12-23
author: August
---
The shortest rotation from +Y to a pitched direction has no upright constraint. Near south it can flip local Z, dropping a lifted beam source. Take the horizontal right axis from forward crossed with world Z, then up from right crossed with forward. Vertical paths use +X for right. Coincident endpoints keep the world axes. Compose the caller's local offset, rotation and scale only after building this frame.

Inverting a translated, rotated and scaled affine matrix produced a last row ending in 0.99999994. For location and beam transforms, allow a finite absolute error of 1e-6 per last-row entry and restore (0, 0, 0, 1) before composition. Otherwise translation can leak into the basis. Reject larger deviations and nonfinite values before replacing an occurrence.
