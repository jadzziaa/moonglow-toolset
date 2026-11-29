---
type: Gotcha
title: "A ghost's shiny water hid its own floor from the framebuffer copy"
description: "Why a see-through instance (blueprint ghost, paste, tile-brush preview) with fswater water showed the ground instead of its basin (ghost_solid depth pre-pass laid the water's depth before the floor), and why shiny water of mesh alpha under 1 (plc_shrine) read a copy not yet made (Ordered draws were never late); both fixed in render_targets."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T08:02:28Z }
touches: [crates/mg-render/src/renderer.rs, crates/mg-corpus-tests/tests/game_shaders.rs, crates/mg-render/tests/render.rs, crates/mg-corpus-tests/tests/client_render.rs]
asks:
  - "Why does a placeable's ghost show the ground through its fountain basin, with no water and no floor?"
  - "What does ghost_solid do in Renderer::render_targets and which meshes skip it?"
  - "Why was the Shrine of Umberlee's pool black with the game's water on?"
  - What is the ghost opacity and why does a ghost look nearly opaque?
fingerprint: v2-7b7b1e3bf03466fa
created: 2026-11-29
author: augustaugur
---
## Cause 1: the ghost's depth pre-pass
- Instances drawn see-through (opacity < 1: GHOST_OPACITY 0.8 blueprints and pastes, PREVIEW_OPACITY 0.85 tile-brush tiles) put every mesh in Pass::Blend; a mesh solid of its own (ghost_solid) first lays its depth with Moonglow's shader (depth INFINITY, first in rank 3), so the instance's nearer surfaces hide its farther ones.
- Shiny water drawn by fswater is late (reads_fb): after the framebuffer copy. Its depth, laid in the pre-pass, hid the basin floor under it (TDoD's dd_tap_stron1030, floor in the same mesh as the rim), so the copy held the ground and fswater painted it: no water, no floor, faint spouts.
- Fix: ghost_solid &= !reads_fb. The late water is still depth-tested against the ghost's own solids (a bridge over it stays in front: a_ghost_s_shiny_water_shows_its_own_floor).
## Cause 2: one-part water never late
- Water of mesh alpha < 1 at opacity 1 is GamePass::Ordered (one part, no fringe pipeline): pushed in the None branch with late: false, so drawn before the copy, reading none (render_image: black; area view: the last frame's). plc_shrine (ttr01_water01, Alpha 0.8) had a black pool. Fix: late: reads_fb && pass == Pass::Blend there. The client shows the pool's floor through the water (shrine_pool_look, ignored, on the off-screen display).
## Measured
- Ghost basin share of the placed colour (fit of (ghost-ground)/(placed-ground) over the water's pixels): fountain 0.06 before, 0.89 after with game water, 0.80 Moonglow water, 0.79 own shaders; shrine 0.82/0.92/0.92.
## Watch out
- Ghosts are 0.8 opaque by design; over dark ground they look nearly solid. Measure by fitting, not by eye.
- Stock placeables with shiny water: plc_shrine/plc_shrine2 (ttr01_water01), dag_bluewater*/dag_grnwater* pools, ptm_tnowater1; plc_j02 (the stock Fountain) has none.
