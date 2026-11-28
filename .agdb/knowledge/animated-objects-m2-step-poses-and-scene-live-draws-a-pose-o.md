---
type: Decision
title: "Animated objects M2: step poses and scene_live draws; a pose of another look is not drawn"
description: "Why AreaScene::step (not scene_live) poses keyed objects, how a re-dress or set_state is handled, why the replacement is applied once and why static placeables ignore plays"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T10:54:12Z }
touches: [crates/mg-area/src/live.rs, "crates/mg-area/src/scene.rs:step", "crates/mg-area/src/scene.rs:scene_live"]
asks:
  - "Why does AreaScene::step pose objects instead of scene_live?"
  - "What happens to a Live object's blend when its look changes after set_state or a re-dress?"
  - "Why is AnimationReplace not applied to Composed::idle again in play_name?"
  - Why are Live notices in key order?
fingerprint: v2-1d7b2934dbed4c4a
created: 2026-11-28
author: augustaugur
---
- scene_live takes &Live (the scene is drawn from shared refs), so the blend's start pose must be kept by step: Live's Entry holds the player, the pose drawn last (Drawn, with the Arc<Shown> address of the look it was made of) and the pose a blend runs from. scene_live draws Drawn only if its look address is the object's current look; else (not stepped since add, or re-dressed / set_state + update_objects) it samples what plays at the player's time. Composed::blend takes the new pose where node counts differ, so a blend from another look's pose is safe.
- Preview::idle stays the replaced idle (as replaced() always set it, so pictures are unchanged); plays go through Composed::play_name = Preview::replaced_name then the creature model's c-name (crun for run, the client stand-in's rule). Never pass c.idle through play_name again: a swapping list (open->close, close->open) would swap back.
- A static placeable is drawn at its idle's start whatever is asked (client: no animation on static placeables); its player still steps, its one-shots end.
- Live is a BTreeMap<ObjectKey, Entry>: one step's notices come in key order, deterministic.
- SimKey: keyed objects' sims keyed by (ObjectKey, emitting source index, emitting model address); no carry_over for them. Unkeyed keep object_place + carry_over unchanged.
- Consequence for M3: posing cost moved into step (every added object sampled every step, seen or not), so sight culling must cover step.
