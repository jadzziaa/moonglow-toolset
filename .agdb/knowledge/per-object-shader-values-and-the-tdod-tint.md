---
type: Decision
title: Per-object shader values and the TDoD tint
description: "How saved values, TDoD tint and plugin previews reach the game shaders, why materials stay shared across edits, and when the renderer can reuse a value set ID."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-21T12:32:39Z }
touches: [crates/mg-rules/src/tint.rs, "crates/mg-area/src/scene.rs:environment", "crates/mg-preview/src/lib.rs:tinted", "crates/mg-preview/src/lib.rs:finished", "crates/mg-preview/src/lib.rs:append_material_values", "crates/mg-render/src/scene.rs:Instance", "crates/mg-render/src/game.rs:DrawValues::param", "crates/mg-render/src/game.rs:TemplateKey", "crates/mg-render/src/renderer.rs:Renderer::slots", "crates/mg-render/src/renderer/values.rs:ValueSets::begin_frame", "crates/mg-ui/src/blueprint/tint.rs:picker", "crates/mg-render/tests/render.rs:material_edits_stay_with_their_instance_and_can_be_withdrawn"]
asks:
  - Where do tdod_tint and tdod_wallpaper reach the renderer?
  - "Why does changing one object's shader values affect another copy or keep old uniform templates alive?"
  - Why is my test MTR missing from the blueprint preview?
  - Why does the tint disappear with Shaders off?
fingerprint: v3-940a7ff6ec20b4d4.d27d1b68c8de4a50.ebe91a69e2457c33.7a4a10772950a4ab.f064974a57745e42.a8b86af2c1d271af.e2316427c964e375.8a81b9402e206558.6496cd149e37ba9a.5aae0f28100927b9.9f600858f527a831.05f11bd2f5502538/b08bb6b5d45fef5e/f8ee849c2ca094d8.1dc9f9c0fb8f4467
created: 2026-11-06
author: August
---
## Where the values go

`mg_rules::tint` interprets the TDoD locals. For a dynamic placeable, `mg_preview::finished` applies saved `Material` › `ShaderParams`, then the whole object's `tdod_tint` wherever the MTR declares `tdodTint`, followed by each material's `tdod_tint_<mtr>`. Closing the color picker commits one undo step. A static placeable is baked into the scenery and skips these values.

Editor previews append plugin values to a private copy of the ordinary look. `append_material_values` covers the body and its non-item parts. A held item gets its own values when previewed directly. The area GIT's `tdod_wallpaper` goes through `Environment::script` as `scriptableVec1` unless the view provides its own script uniforms.

## Why edits share material slots

Keeping a cloned set of slots per edit retained every old override. Rebuilding temporary slots could also reuse a parameter address for a different material. Keep the original slots, surfaces and pipelines shared. Pass `Instance::material_values` to the game shader draw. The last matching row wins, ignoring ASCII case. A named row may add a parameter. An all-material row matches only a parameter declared by the original MTR.

`TemplateKey` includes the value set ID. For overrides, the original MTR name's address distinguishes two materials with empty parameter slices that share a texture. For ordinary draws the key uses the original parameters' address. `ValueSets::begin_frame` sweeps every eight frames. Only sets used in the interval survive. The renderer discards templates for retired sets before reusing their IDs. Otherwise a later draw can pick up an old color. The GPU regression `material_edits_stay_with_their_instance_and_can_be_withdrawn` checks independent edits and withdrawal.

## Reproducing a tint

Give `blueprint_harness_with` a scratch user directory with the test MTR in `override/` so the game's resource manager can find it. The stock blueprint `plc_chest1` uses `plc_a08` with textures `plc_woodb256`, `plc_rck`, `plc_wood256` and `plc_rugdmtlbrk`. Use the game shaders. The WGSL fallback ignores custom parameters, including tint.
