---
type: Fact
title: A location draws one model of an effect row; instant on an object stands still 4 s
description: "Which model of a visualeffects.2da row the client draws at a location (head, else impact, else ground) and how a duration row applied to an object as DURATION_TYPE_INSTANT plays, read in reading_effect_model_pairs."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T18:40:25Z }
touches: [crates/mg-preview/src/vfx.rs, crates/mg-area/src/scene/effects.rs, crates/mg-area/src/live.rs]
asks:
  - why does only one model of my effect show at a location
  - what does a duration effect applied as instant do on a creature
  - how long does an instant effect with no impact animation stand
  - "what does AreaScene::apply_effect's duration argument do"
fingerprint: v2-688f3617927af571
created: 2026-11-28
author: augustaugur
---
Client batch 2026-11-28 (client_render animated_objects.rs reading_effect_model_pairs; pictures eng-logs/def-e/out):
- At a location a row of 2-3 models draws ONE: Imp_HeadCon_Node's, else Imp_Impact_Node's, else the ground's (medium), whatever each plays. vfx::VisualEffect::model_at_location. The clock batch's 'impact node alone' was this, not one stick hiding another (checked with sticks set 0.4 m apart). The head's model stands at the location's ground.
- On an object every hook's model draws (two-model row on a bandit: both), instant or kept.
- A D row applied to an object as instant: a model with impact plays it + FIRED_HOLD 3 s; one with only a duration plays NOTHING (sliding sticks of 0.5 and 2.5 s stood still) and goes with the 1 s-impact one, 3.6-4.4 s: STILL_STAND = 1 + FIRED_HOLD. vfx::Applied {Kept, Instant, AtLocation} drives sequence/lasts; AreaScene::apply_effect takes mg_area::EffectDuration {Instant, Lasting}.
- By analogy, not read: F/P rows on objects with no impact stand still the same; conjure01/cast01/travel01/default played once.
- Method: give every model its own dx and color, keep sticks short (0.6 m) and near the camera (y 21.5 from the player at 20,20 with camera 90/12/45): tall sticks' tops leave the client picture.
