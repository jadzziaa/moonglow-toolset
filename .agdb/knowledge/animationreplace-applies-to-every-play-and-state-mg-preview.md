---
type: Gotcha
title: AnimationReplace applies to every play and state; mg-preview keeps it for the idle only
description: "AnimationReplace must be kept whole for animated objects: the client applies it to every play and state, mg-preview applies it to the idle only"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T10:30:18Z }
touches: ["crates/mg-preview/src/lib.rs:replaced", crates/mg-corpus-tests/tests/client_render/animated_objects.rs]
asks:
  - Does a door state change keep an AnimationReplace replacement?
  - Why does mg_preview drop AnimationReplace after the idle and what must M2 change?
  - Which state does a door opened by script take?
  - Do visual effect models cast sun shadows in the NWN client?
fingerprint: v2-98fac882a9a04ca2
created: 2026-11-28
author: augustaugur
---
Animated objects Q4 (client reading 2026-11-28, client_render/animated_objects.rs): AnimationReplace is a name map the client consults again at every state change: it survives every door and placeable state change (only resting-state animations were replaced and seen; transitions and scripted plays going through it is inferred). mg_preview::replaced (lib.rs) applies it only to the look's idle at read time and drops the rest, so M2's set_state/state_idle and every Play must go through the kept map (Composed::animation), or a replaced door state draws the stock pose. A door opened by script with no opener takes state 2 (opened2); a placeable saves its state as Animation (75 open, 76 closed), not AnimationState. Q7: effect models cast the sun's shadows, so M4 puts them in the shadow pass.
