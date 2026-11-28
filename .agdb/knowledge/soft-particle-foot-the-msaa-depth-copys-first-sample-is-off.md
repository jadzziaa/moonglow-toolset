---
type: Gotcha
title: "Soft particle foot: the MSAA depth copy's first sample is off the pixel's middle"
description: "Why Moonglow's soft particle foot faded early (the depth copy took MSAA sample 0), where the client reads the depth at each anti-aliasing count (0, 2, 4, 8, 16), how the copy reads there for Moonglow's 1x to 16x (16x's pattern mean is off-center), and why water tests compare only fully covered pixels at 8x."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T13:18:45Z }
touches: [crates/mg-render/src/framebuffer.rs, crates/mg-corpus-tests/tests/client_render/batch8d.rs, "crates/mg-render/tests/render.rs:a_soft_particle_s_foot_reads_the_depth_where_the_client_does", crates/mg-render/src/gpu.rs]
asks:
  - "Why does a soft particle's foot fade earlier in Moonglow than in the client?"
  - Which sample of the multisampled depth does the framebuffer copy (texFBDepth) take?
  - "Does the client's anti-aliasing change where soft particles fade, and how does Moonglow match 8x and 16x?"
  - Why does a water test fail at 8x MSAA but pass at 4x?
fingerprint: v2-74ffbf2b692a3b5f
created: 2026-11-28
author: augustaugur
---
## Cause (settled 2026-11-28)
- The framebuffer copy (`framebuffer::source`) took sample 0 of the 4x MSAA depth. Vulkan's standard 4x pattern puts sample 0 at y = 0.125 of the pixel (3/8 row above the middle), so the floor depth read behind a soft particle was farther and the foot faded 0.37 rows early (2.11 rows to half vs client 2.65). Per-sample run: samples 0..3 moved the half 3.07/3.35/3.60/3.82 rows; the mean equals one-sample rendering exactly.
- Fix (first): the copy averaged the samples (the middle, as client AA 0). Replaced the same day by the client's per-count read place (below). Both the game's programs and particle.wgsl (Shaders off) read this copy.
## How the candidates were told apart
- Moonglow alone: env-switched sample index in the copy (experiment only), 1x vs 4x.
- Client: `batch8d_soft_foot` with `MG_SOFT_FOOT_AA` (0 default; schema default 0), and `batch8d_soft_foot_depths`: patched fsparticle paints GetDepth, -GetFragmentViewZ, nearClip, far in 16 bits (R hi, G lo, B=1 marker, alpha 1, Normal particle only). Depth behind = 0 exactly at the coverage edge in both: lookup and linearization are right. Client near 0.1 / far 45; Moonglow 0.1 / 200 (irrelevant: each linearizes its own).
- Edges: a no-AA picture's edge is whole rows; compare feet by the zero of the painted depth-behind, or by the line through sqrt(fade) (linear in rows), not the 0.9 crossing.
## Left
- 0.13 rows remain, 0.08 of it the fitted reference camera (the rest reading noise): it is ~1 m nearer than the client's eye (particle 22.10 vs 23.10 m), floor depth 0.0329 vs 0.0319 m/row. Test camera only.
- Client AA, by the owner's ruling "follow" (2026-11-28): the client reads ONE sample's place: (right, down) px 2: (-1/4,+1/4), 4: (-1/8,+3/8), 8 and 16: (-3/16,+5/16) (16 = 8 depth samples). Measured by batch8d_soft_foot_offsets (depth painted over the floor + a card turned 30 deg; least squares on AA0's gradients; residual 0.0002 m = one fixed place, not nearest/mean). Copy now reads there per Moonglow count (1,2,4,8,16 -> client 0,2,4,8,16; framebuffer::client_depth_read): samples' mean + dpdxFine/dpdyFine gradient * offset (copy rows are flipped: down = -dpdy), nearest sample where the samples are not one plane.
- 8x/16x (owner: "add", 2026-11-28): SAMPLE_COUNTS = [1,2,4,8,16], offered where every target format takes the count (Gpu::sample_counts); a saved 16 on an 8-max GPU draws 8 (options::samples_drawn). sample_places holds the Vulkan spec's standard 8/16 patterns in 1/16 px. The 16x pattern's mean is NOT the pixel's middle (-1/32, -1/32 px): places_and_mean subtracts it, else the read is 1/32 px off. RADV (RX 9070 XT and the iGPU) takes up to 8 only: 16x is checked here only by naga (lib.rs wgsl_sources over SAMPLE_COUNTS) and the pattern unit test (deferred: waits on a 16x GPU). Seen: client 8 and 16 at (-0.190,+0.315), Moonglow 8x (-0.196,+0.313); fade half 2.95 vs 2.88.
- Gotcha: water tests that compare a resolved picture at every pixel the water touches fail at 8x (73 of 397): 8 samples catch the water's edge in pixels 4 miss, and an edge pixel blends what is behind. Compare only pixels covered whole (render.rs covered_whole).
- Punch-Through reads fade 0 in the client's painted picture (old oddity of the reading).
