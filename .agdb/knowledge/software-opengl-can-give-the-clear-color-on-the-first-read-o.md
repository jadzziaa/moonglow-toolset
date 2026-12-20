---
type: Gotcha
title: Software OpenGL can give the clear color on the first read of a late draw
description: A second read distinguished a transient readback failure from a material error on llvmpipe. Implicit reflection levels and test geometry account for three repeatable differences.
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T15:35:39Z }
touches: ["crates/mg-render/src/gpu.rs:software_gl", crates/mg-render/src/shader.wgsl, "crates/mg-render/tests/render.rs:a_material_that_samples_the_framebuffer_is_drawn_after_the_shadows"]
asks:
  - Why does the last water or late material frame sporadically come back black on llvmpipe?
  - How did the same software GL target give different pixels on two reads?
  - Why does the 2D reflection use textureSampleBias on CPU OpenGL?
  - Why did emitters and the alpha cutoff depend on the GL adapter?
fingerprint: v3-52a4b3fb39fa3196.d83ef4b6eadaaf22.c6eaf9be2995f1e3.d9039a3bc56eaddc
created: 2026-12-19
author: august
---
December 19, 2026, Mesa llvmpipe. The late solid material could draw a black picture even when its program read neither framebuffer copy. The first read failed in 18 of 64 fresh processes. A second read of that very texture without another draw gave the right picture in all 64. Waiting for the prior submission before copying fixed 96 of 96 runs across Core, compatibility and ES. Both waits use one deadline. This workaround belongs on CPU GL readback. Do not block the watch. Changing the copy format alone did not solve this.

Three other comparisons failed consistently. At one sample the pillar hid nearly all the bolts. Face the recess. A probe on the 0.95 cutoff depended on anisotropic filtering. Give its sample footprint a wider solid center. Keep both original thresholds. For the normal map, a constant environment map removed the excess error and coarse derivatives did not. Using the same implicit level plus bias as the game brought the 99th percentile difference back to one. Read the 2D map before discards only on software GL. The extra reads on hardware cost time in overlapping foliage. Keep explicit gradients for cubes and water. The Radeon GL, ES and Vulkan files agreed byte for byte before and after except for the two deliberately reframed scenes.
