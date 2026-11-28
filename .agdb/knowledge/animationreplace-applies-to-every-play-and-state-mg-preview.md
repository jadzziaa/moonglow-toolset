---
type: Gotcha
title: AnimationReplace applies at every state change; Preview keeps the whole list (M2)
description: "AnimationReplace is applied by the client at every state change; since M2 Preview::animation_replace keeps it whole and set_state and Live plays go through it"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T10:54:27Z }
touches: ["crates/mg-preview/src/lib.rs:replaced", "crates/mg-area/src/lib.rs:set_state", crates/mg-corpus-tests/tests/client_render/animated_objects.rs]
asks:
  - Does a door state change keep an AnimationReplace replacement?
  - "Where does Moonglow keep an object's AnimationReplace list?"
  - Which state does a door opened by script take?
  - Do visual effect models cast sun shadows in the NWN client?
fingerprint: v2-f33bb900d7ba28f0
created: 2026-11-28
author: augustaugur
---
Animated objects Q4 (client reading 2026-11-28, client_render/animated_objects.rs): AnimationReplace is a name map the client consults again at every state change: it survives every door and placeable state change (only resting-state animations were replaced and seen; transitions and scripted plays going through it is inferred). Built in M2: mg_preview::replaced keeps the whole list in Preview::animation_replace (and still sets Preview::idle to the replaced idle); AreaObject::set_state sets AnimationState and the idle through Preview::replaced_name; every Live play goes through Composed::play_name. A door opened by script with no opener takes state 2 (opened2); a placeable saves its state as Animation (75 open, 76 closed), not AnimationState: mg_preview::saved_state and placeable_state_of read it. Q7: effect models cast the sun's shadows, so M4 puts them in the shadow pass.
