---
type: Gotcha
title: Reversing a loop at zero and after its model loads
description: "How a player distinguishes a fresh start from a wrap, orders endpoint events, and recovers the phase of a loop that ran without a model."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-23T09:38:09Z }
verified:
  - { by: agdb/0.3.0, at: 2026-12-23T10:49:34Z }
touches: ["crates/mg-preview/src/play.rs:Player::advance", "crates/mg-preview/src/play.rs:events", "crates/mg-area/tests/live.rs:loop_direction_and_stop_blend_are_per_object"]
asks:
  - Why does reversing at zero repeat a contact or finish a queued loop immediately?
  - Why can a reverse animation show the wrong pose when its model becomes available?
  - How should loop markers at zero and length be ordered when changing direction?
  - Why did a one-shot started past its end report a marker?
fingerprint: v3-b08edb356419c2d3.48a7a31ab23df24c.5e967c99a24c5db2.f36d3ba29234deae
created: 2026-12-23
author: August
---
In a loop, store phase zero at either wrap. Arriving forward crosses the marker at length and then the one at zero. Arriving backward crosses zero and then length. Leaving that point backward starts a whole cycle at length, excluding that endpoint. A fresh play at zero still emits its own starting marker. Taking the sign of the speed for direction matters because a forward play may start beyond its length. Treating every descending interval as backward also reported the last marker of an already finished one-shot.

A missing loop keeps its clock modulo REBASE for animated parts. A short backward step can leave that clock close to an hour. Once the animation is known, reduce the prior reverse phase by its length before looking for crossings. Otherwise the correct marker can be thousands of seconds away. Compute whole laps by division and bound the number reported independently of the final phase.
