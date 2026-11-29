---
type: Fact
title: "A body part's skin weighted to its own nodes: the client maps bone i to skeleton node i"
description: "How the client draws a compiled or text body-part skin whose bones are the part's own nodes, and the bind-pose length bug that made Moonglow's copy turn wrong."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T19:21:47Z }
touches: ["crates/mg-preview/src/compose.rs:bound_to_skeleton", "crates/mg-preview/src/compose.rs:on_skeleton"]
asks:
  - "Where does the client draw a body part skin weighted to the part's own dummy?"
  - Why was the own-part skin rotated wrong in Moonglow?
  - Are text skins weighted to their own nodes drawn by the client?
fingerprint: v2-5f9fdd102384bb31
created: 2026-11-28
author: augustaugur
---
batch10_own_part_skin (2026-11-28, three cameras): a COMPILED skin weighted to the part's own nodes is drawn as if bone index i were skeleton node i in tree order (pmh0: 0 = root at the feet, 1 = rootdummy near the waist), through the part's own inverse bind: to-root at the feet, to-bone near the waist with the bone's turn undone. A TEXT own-node skin is drawn nowhere (the 2026-10 "out of shape, above its place" was not seen again).
Moonglow: bound_to_skeleton = bones non-empty and every bone < skeleton nodes and < inverse_bind.len(); on_skeleton must binds.resize(from + nodes.len(), identity), else the stored binds of a part-sized bind pose are misaligned and the skin turns wrong. The unit test passed by coincidence with 3+3 nodes: the test part now has an extra part_c dummy so it fails without the resize.
