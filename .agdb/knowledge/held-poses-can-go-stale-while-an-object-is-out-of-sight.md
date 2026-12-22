---
type: Gotcha
title: Held poses can go stale while an object is out of sight
description: Why an area has to sample a returning object even if its animation and playback time are unchanged.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T05:39:12Z }
touches: ["crates/mg-area/src/scene.rs:step_seen", "crates/mg-area/src/live.rs:Drawn", "crates/mg-area/tests/live.rs:an_animation_held_at_its_end_out_of_sight_catches_up_once_seen"]
asks:
  - Why does a door look partly open after it finishes opening off camera?
  - Can step_seen reuse a pose when animation and time are unchanged?
  - How do I check that a held animation catches up once after culling?
fingerprint: v3-cb7536ff465cbca5.768dc60ba0f5a04f.1c41f5413a323b85.edf53fb483421657
created: 2026-12-22
author: August
---
Playback and the drawn pose have different lifetimes. An object outside the view keeps its old pose for shadows while its animation clock advances for mesh state, emitters, lights and events. If a one-shot reaches Then::Hold there, the next visible step already sees the final time. Comparing the time alone reused the old pose indefinitely. A blend can also leave a partial pose at an unchanged time.

Keep that pose until the object returns, marking it stale when the sample was skipped. Sample once on return, including the final unblended pose when a transition ends. The live area regression renders a door, advances it out of view and compares the first returning frame to an always-visible control. Before the fix it matched the opening frame instead. Check Usage::posed on the following frame as well, so catching up does not make every held object pose every frame.
