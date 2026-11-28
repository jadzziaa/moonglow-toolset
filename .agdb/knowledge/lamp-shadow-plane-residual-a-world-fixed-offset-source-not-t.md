---
type: Fact
title: "Lamp shadow plane residual: a world-fixed offset source, not the lamp model or the view"
description: "What is known about the ~0.02 the client's lamp shadow runs under Moonglow's distance rule, and which runs ruled out the lamp's model and the camera."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T19:21:47Z }
touches: [crates/mg-render/src/shadow.rs, "crates/mg-corpus-tests/tests/client_render/batch10.rs:batch10_plane_world"]
asks:
  - "Why does the client's lamp shadow run about 0.02 lighter than the rule?"
  - Does the shadow plane offset turn with the lamp or the camera?
  - "How was the plane's world position read from the client?"
  - "Has the client's code been read for the shadow plane residual?"
fingerprint: v2-dd04dd230c0dc3b4
created: 2026-11-28
author: augustaugur
---
batch10_plane_world paints the shadow plane's own world x/y/z (fs_shadowplane patched; exact values), so no camera fit. Per shadow the client runs under the rule by its own amount (0.003 E .. 0.045 SW), constant along it. Every pixel fits the rule from a source 0.15-0.26 m east, 0-0.08 m north of the lamp light, radius ~14.5 (for shadowradius 15), rms 0.003-0.006.
Ruled out: lamp model (turned 90/180: unchanged, but the lamp post model is symmetric), the view (camera facing east, ring ac: offset stayed east). The 'g' run (dFdx/dFdy x40) was too coarse (1/255 steps = 0.0001/pixel) to tell per-pixel radial from per-triangle; use x1000 next time.
Stopped short of the client's code (owner's last resort); the deferred Shadows entry waits on his word. Fit script: grid over offset with linear lstsq alpha = a + b*d, pixels 0.02<alpha<0.98 and |alpha-rule|<0.05 (stray clamped pixels at x/y=6 wreck the fit), casters 4 and 5 left out.
