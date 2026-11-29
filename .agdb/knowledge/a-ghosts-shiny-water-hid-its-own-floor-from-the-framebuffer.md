---
type: Gotcha
title: "A ghost's shiny water hid its own floor from the framebuffer copy"
description: "Why a see-through instance (blueprint ghost, paste) with fswater water showed the ground instead of its basin (the depth pre-pass laid the water's depth; Moonglow's depth hid the game program's own colour on some back ends: DEPTH_FIRST_BIAS), why shiny water of mesh alpha under 1 (plc_shrine) read a copy not yet made, and why a tile brush's water preview can look light."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T09:38:40Z }
touches: [crates/mg-render/src/renderer.rs, crates/mg-corpus-tests/tests/game_shaders.rs, crates/mg-render/tests/render.rs, crates/mg-corpus-tests/tests/client_render.rs, crates/mg-ui/tests/app/tiles.rs]
asks:
  - "Why does a placeable's ghost show the ground through its fountain basin, with no water and no floor?"
  - "What does ghost_solid do in Renderer::render_targets and which meshes skip it?"
  - "Why was the Shrine of Umberlee's pool black with the game's water on?"
  - "Why is a ghost's floor black on Windows WARP or wgpu's OpenGL back end but not on Vulkan?"
  - What is DEPTH_FIRST_BIAS and why do depth-first draws have their own pipeline?
fingerprint: v2-f82801f944b7cd71
created: 2026-11-29
author: augustaugur
---
## Cause 1: the ghost's depth pre-pass
- Instances drawn see-through (opacity < 1: GHOST_OPACITY 0.8 blueprints and pastes, PREVIEW_OPACITY 0.85 tile-brush tiles) put every mesh in Pass::Blend; a mesh solid of its own (ghost_solid) first lays its depth with Moonglow's shader, so the instance's nearer surfaces hide its farther ones.
- Shiny water drawn by fswater is late (reads_fb): after the framebuffer copy. Its depth, laid in the pre-pass, hid the basin floor (TDoD's dd_tap_stron1030) from the copy: no water, no floor, faint spouts. Fix: ghost_solid &= !reads_fb.
## Cause 3: the pre-pass depth by another shader (CI 31, Windows WARP)
- The pre-pass depth is Moonglow's WGSL; the colour after it is the game's program, its OpenGL clip space taken to wgpu's (gl_depth_to_wgpu), its Solid part (kept alpha >= 0.95) unbiased, LessEqual. On some back ends the game's depth comes out a hair farther: the colour is rejected by its own mesh's depth. a_ghost_s_shiny_water_shows_its_own_floor's floor black at 1x on D3D12 WARP; reproduced here with WGPU_BACKEND=gl (radeonsi), not Vulkan or llvmpipe; passed with the pre-pass off (proof).
- Shows only where the program's output alpha ignores the opacity (the test's authored fslit writes 1); stock fslit multiplies by it, landing in the biased Fringe.
- Fix: DEPTH_FIRST_BIAS (constant 8, slope 1, away from the eye) on a depth_first pipeline of its own (pipelines keyed (pass, skinned, twosided, depth_first); Draw::depth_first). The depths no longer batch with the same mesh's colour: instances_are_drawn_in_the_order_of_the_meshes_they_meet 11 -> 12 batches, pictures still equal.
## Cause 2: one-part water never late
- Water of mesh alpha < 1 at opacity 1 is GamePass::Ordered (no fringe): pushed with late: false, drawn before the copy, reading none. plc_shrine (ttr01_water01, Alpha 0.8) had a black pool; the client shows its floor through the water (shrine_pool_look). Fix: late: reads_fb && pass == Pass::Blend there.
## Tile brush (pictured, never wrong)
- Rural water tiles' water has transparencyhint 1: see-through, so never ghost_solid. a_water_brush_s_preview_draws_its_water_as_laid: preview 0.93-0.96 of the laid colour, at 5.7.0 too.
- The preview's pipelines are looked up by its own slots: until they are made (game_background), Moonglow's own water stands in, lighter (fit 1.11). A picture taken before settle() shows that, not a bug: wait with settle (still_finishing) before looking. A patched fswater in MG_TEST_USER's override (painting magenta) told it apart.
## Measured
- Fountain ghost basin share: 0.06 before, 0.89 after (game water); 0.80 own water; 0.79 own shaders. Shrine 0.82/0.92/0.92.
## Watch out
- Ghosts are 0.8 opaque by design; over dark ground they look nearly solid. Measure by fitting, not by eye.
- client_render scenes from AreaScene::scene have no particles: run AreaScene::particles for emitters (the shrine's spray) before comparing.
- Stock shiny-water placeables: plc_shrine/plc_shrine2, dag_bluewater*/dag_grnwater*, ptm_tnowater1; plc_j02 (Fountain) has none.
