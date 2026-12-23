---
type: Decision
title: "Animated objects M1: the Player holds no pose and asks the caller for the idle"
description: "Why mg_preview::play::Player::step's lookup takes Option<&str> (None the idle), why the Player keeps no Pose (blend_weight plus a changes counter, the caller keeps the pose drawn last), and how Composed::sample/blend/instances_posed keep today's pictures byte-identical."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T10:20:37Z }
verified:
  - { by: agdb/0.3.0, at: 2026-12-23T10:14:04Z }
  - { by: agdb/0.3.0, at: 2026-12-23T10:49:35Z }
touches: [crates/mg-preview/src/play.rs, crates/mg-preview/src/compose.rs, crates/mg-render/src/anim.rs]
asks:
  - "how does a caller blend an object's animations with mg_preview's Player"
  - "why does Player::step take a lookup of Option<&str>"
  - "how was posing through Composed::sample proved to draw the same pictures"
  - "where does the blend's start pose live for animated objects"
fingerprint: v3-7360beae04616e44.9aae764ff830f224/a2157f676869f281/f676961d993b0cba.82628ab1ccde77bb/30c60feb488d51d5/40c8098169d56f8c.a7b09de549448412/f7b31b3d7729cb35/102aac20f5032dda
created: 2026-11-28
author: augustaugur
---
## Decided (2026-11-28, M1 of docs/animated-objects-proposal.md)
- `Player::step(dt, find, heard)`: `find: &dyn Fn(Option<&str>) -> Option<&Animation>`, `None` = the object's idle. The Player keeps no copy of the idle's name (the look holds it, `set_state` changes it), yet a blend back to the idle (Then::Idle, stop) needs the idle's transtime. Callers pass `|n| composed.animation(n)`.
- The Player holds no `Pose` (play is GPU-free, no render feature). It exposes `blend_weight()` (elapsed / new transtime, in caller's time, not scaled by speed) and `changes()` (a counter); when `changes` moves, the caller moves its last drawn pose into `from` and draws `blend(from, sample(...), w)`. Example in compose.rs's module docs (a no_run doctest) and `a_player_s_change_is_drawn_blended`.
- Pose stores per model `Nodes { locals: Option<Arc<Vec<Local>>> (None = rest), nodes: Arc<Vec<Mat4>> }`; only animated parts get an entry; rigid/skeleton-bound parts are posed from the base's nodes in `instances_posed`, and a part at rest stays `pose: None` on its Instance (as before).
- Chosen, not read in the game: the idle restarts from 0 when returned to; a Loop with something queued plays its round out; an animation the model lacks plays as length 0 (a one-shot ends at once).
## How pictures were proved unchanged
- `render_area` example's `MG_CLOCK=<s>` (added for this), two Chapter1 areas (map_m1q1a, m1q3a) at 1.3/2.7 s, both shader paths; mg-preview's `previews_*` pictures; the M0 timing test's 300-creature grid (`POSE_SHOTS`). Before binaries copied out first, an A/A pair identical, then 21 of 21 byte-identical after. Scripts kept in eng-logs/animated-objects (pictures.sh, compare.py).
