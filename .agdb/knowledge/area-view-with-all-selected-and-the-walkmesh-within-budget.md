---
type: Decision
title: Area view with all selected and the walkmesh within budget
description: "Records how area view stays within frame budget with everything selected: Sound Ranges shares cached LineShape buffers, ReachCache reuses light results, walkmesh uses per-tile culling with identical pixels; notes area084 cost caveats."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T12:17:42Z }
touches: [crates/mg-render/src/renderer.rs, crates/mg-render/src/reach.rs, crates/mg-render/src/scene.rs, crates/mg-ui/src/area_view.rs, crates/mg-ui/tests/frame_perf.rs]
asks:
  - How do I stop Sound Ranges from re-uploading line geometry every frame when the camera turns and dot counts change?
  - "Why didn't a whole-frame Vec<Line> cache work for sound range drawing in area_view.rs?"
  - "When does ReachCache invalidate its LightGrid::reaching results, and does light colour flicker affect it?"
  - "Why is the area084 idle view slower than the pointer view in frame_perf, and how do I compare FRAME_SHOTS pictures?"
fingerprint: v3-bdc0501b7ea7eab6.69d979e1151a48bc/6f4052ecedf59f68/8e6bc911157f12f6.d4b3ebd78393294c/858fdbe70f53400b/6430081bc8a78c56.c2a196800d4b08bf/a751444946b30981/e67d52983c1bad89.a6e7f8fced36a6da/65dfd9e66c8939d0/d4427102c22c455b.b2785cda12dafc11/b2ba9d3d1f23f102/d7002e2462b9786e
created: 2026-10-30
author: August
---
**December 19, 2026.** Two runs on the workbench with the camera over the raised ground passed the 8.68 ms limit for all six area084 walkmesh cases after sharing ground vertices and reducing draw setup. The highest median in those two runs was 8.58 ms. Keep the exception list and the heavy woods checks. Check the note on reproducing the walkmesh overlay before comparing pictures with animated objects.

**Correction, 2026-11-21 (M5 V3):** "within budget" no longer holds for area084. Since V3 opens the camera over area084's raised ground (about 34 m up), frame_perf's six "all selected, walkmesh" rows draw the whole area from 120 m while turning and stand over the budget (about 12 ms with a game client running; the overlays about 2 ms of it). By the owner's ruling they are named in `KNOWN_OVER` under the deferred "The largest areas in full view". Before V3 these views looked from under the ground and drew little. See `the-area-views-grid-and-overlays-take-no-fog-a-camera-under.md`.

## Decided
- Sound Ranges draws copies of a shape per dot count (`mg_render::LineShape`, `sound_shapes()` in area_view.rs, built once): the renderer keeps each shape's lines in a buffer keyed by the `Arc`'s pointer (held in the cache so the pointer stays theirs) and sends only the copies. A whole-frame cache of `Vec<Line>` would not have worked: 2-5 of 299 sounds change dot count most frames as the camera turns.
- `ReachCache` (reach.rs): LightGrid::reaching results keyed by the ball's bits, kept while every light's position, cutoff and priority are bit-equal to the last frame's; two generations (now/before) so only the last frame's meshes are kept. Colour changes (flicker) don't invalidate.
- Walkmesh overlay: per-tile box culling (all 8 corners in front of the near plane and beside one side of the rect) plus a no-cut path for faces wholly in front; same arithmetic as `screen_polygon`/`clip_polygon` (the `ahead` vector computed once is bit-equal), so pixels are identical.
## Watch out
- area084's base frame at 120 m is ~4-5 ms of renderer encode (3,900 meshes, 2,500 batches, ~200 pipelines with shadows on); the overlays have ~1.5 ms between them.
- frame_perf's views differ pointer/idle/wheel because the camera keeps turning across them: "idle" being slower is a different part of the area, not noise.
- `FRAME_SHOTS=1` pictures are deterministic but for the log panel's clock (bottom left); compare with a pixel diff and look at the bbox.
- The overview/turning *wheel* views of area084 draw the whole area (16k meshes, ~9 ms encode, as area_parts' overview) and were over before this too.
