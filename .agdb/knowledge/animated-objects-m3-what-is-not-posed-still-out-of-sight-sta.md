---
type: Decision
title: "Animated objects M3: what is not posed (still, out of sight) stays drawn, and bindings are kept"
description: "How mg-area's step_seen and scene_live skip posing still and out-of-sight objects without dropping them from the scene (their shadows), where bindings and the idle's start pose are cached, and how a part-only animation times the playback."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T12:04:40Z }
touches: ["crates/mg-area/src/scene.rs:step_seen", "crates/mg-area/src/scene.rs:out_of", "crates/mg-preview/src/compose.rs:Bindings", "crates/mg-preview/src/compose.rs:timed_by", "crates/mg-preview/src/play.rs:REBASE"]
asks:
  - why is an object out of sight still in the scene?
  - "what does Usage::posed count?"
  - why does step_seen exist beside step?
  - why does a creature with an invisible base time its idle by a part?
fingerprint: v2-bf16a0cafb7aa3e3
created: 2026-11-28
author: augustaugur
---
- Out of sight (View::sight; AreaScene::step_seen given the same sight): an object whose box as it stands, grown to twice its size, is wholly outside the frustum is not posed anew, but stays in the scene: shadow::plan takes every instance as a caster whatever the camera sees, so dropping it would lose a shadow falling into view. A keyed object keeps the pose its last step in sight made (its time, lights and emitters run on); an unkeyed one is drawn at its idle's start (Composed::start_pose, made once). View::sight None (the area view's) poses everything, so its pictures are unchanged. step_seen is a sibling of step so M2's signature stays (step = step_seen(.., None)).
- Still: step keeps the pose when the animation and time are the same bits as last step and no blend runs (paused, held at a one-shot's end, a static placeable, whose played() is always idle at 0).
- Usage::posed = objects the last step posed anew + objects the last scene posed (not drawn from a step's pose, in sight). Two Cells in AreaScene.
- Bindings: Placed::bindings, RwLock<HashMap<(animation address, wearer scale bits), Arc<Binding>>>; the address is stable because Placed::anims keeps the owning models. anim::Binding::scaled/worn bind exactly as locals_scaled/locals_worn did (test compares poses).
- Composed::timed_by: the Player of an object is given the base's animation, else the first animated part's of that name (invis_cr_030 carrying c_cat), so its loop wraps at the part's length: a time kept for days stays fine. A loop no model has is taken back by play::REBASE (3600 s). Changes M2: a one-shot only a part has now lasts the part's length instead of ending at once.
