---
type: Gotcha
title: "frame_perf's client part, and how it is built at an older commit for a before and after"
description: "client_frames_at_144 (frame_perf, by hand) times a game client's frame: a player running through a builder's large area by night. How the part is made, and why it reads Drawn's counters through Debug, so that one file builds at an older commit."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T22:22:13Z }
touches: [crates/mg-ui/tests/frame_perf.rs]
asks:
  - How do I time a game client's frame with the player walking and a light moving?
  - How do I run client_frames_at_144 at an older commit for a before and after?
  - "Why does frame_perf read Drawn's counters through Debug?"
fingerprint: v2-6fb6faf22ded442c
created: 2026-11-29
author: augustaugur
---
client_frames_at_144 in crates/mg-ui/tests/frame_perf.rs: a builder's large area (MOONGLOW_HAKS) made night, 12 casting lamp posts 4 m apart along a path, 100 creatures (ogre, commoner, mind flayer row 413 skinned, dryad row 51 dangly), the player running at 4 m/s under Camera::game at GAME_ENTRY (19 m, 50 deg) with Moonglow Client's focus 1.49 and fov 45; Fast and High parts, each from clock 0, so FRAME_PARTS_SHOTS pictures compare run to run. The three casting lights chosen by night change twice in the default 288 frames (printed).

Before and after: the file builds at an older commit unchanged because Drawn's counters that did not exist then (game_bone_slices, game_bone_bytes) are read from Drawn's Debug by name (drawn_counter, 'n/a' where missing); never name those fields directly in frame_perf. Copy frame_perf.rs onto a worktree at the old commit and build with its own CARGO_TARGET_DIR.
