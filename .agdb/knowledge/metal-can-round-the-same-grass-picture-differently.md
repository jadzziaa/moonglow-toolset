---
type: Gotcha
title: Metal can round the same grass picture differently
description: "How the seam test distinguishes rounding on a repeat draw from a change in wind, pressure or visibility."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-28T19:44:47Z }
touches: [crates/mg-area/tests/grass_controls.rs, crates/mg-area/src/grass_controls.rs]
asks:
  - Why did the grass seam test fail on macOS when the scene had not changed?
fingerprint: v3-0cc00081b0616ba9.81c8f8cb5e37aa2b/b385b8729091f9c7/9537fbdf7d6b0ee3.a5df9cfcbaaa4db5/89ba8550810cb378/7688d9f306826cb7
created: 2026-12-28
author: august
---
On macOS a repeated draw of the same model, pose and vertices changed a green channel from 102 to 103. Drawing the original scene again changed about 100 of 345,600 pixels, almost all by one. The same comparisons were exact on Radeon, software Vulkan, software OpenGL and Direct3D 12.

Keep the scene comparisons exact. For pictures, sum the largest channel difference at each pixel in the part of the image under test. The observed repeat differences added up to less than two full channels. The intended effects changed thousands of pixels. Check a substantial change in the intended region and a small bound elsewhere. A test for any difference at all can pass even if wind stops.
