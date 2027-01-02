---
type: Decision
title: Play Sample advances from the last playable creature sound
description: How a creature voice preview starts on Selected and follows SSF order despite duplicate names and unavailable files.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2027-01-02T10:30:39Z }
touches: ["crates/mg-ui/src/blueprint/creature.rs:sound_set_choice", "crates/mg-ui/src/blueprint/creature.rs:sample_of", "crates/mg-ui/src/audio.rs:play_sound_as"]
asks:
  - Why does Play Sample repeat the same NPC voice clip?
  - Which SSF slot starts a creature sound set preview?
  - When does the voice sample reset after a selection change?
fingerprint: v3-638d0341339bcaed.377b14646ea7eaa8.fb112d70a193791a.322599d60a9fbd87
created: 2027-01-02
author: August
---
On the first click try Selected (slot 21), then start at the first playable slot if Selected fails. On later clicks start after the last success in SSF order. When another slot names the same resource as Selected, keep its occurrence at slot 21. Keeping the earliest occurrence instead would make the next click start at the wrong place. Use SsfEntry::sound_name through the first NUL and ResRef equality for case variants.

Try each name at most once per click. Use play_sound on Preview to check both lookup and decoding, including module overrides. The last sound can repeat if every other name fails. Keep only its name with the live form and selection. Changing the voice and then changing back must reset the position even without a click in between. The app test play_sample_cycles_through_the_creatures_sound_set checks the bytes sent to the speaker and the undo history.
