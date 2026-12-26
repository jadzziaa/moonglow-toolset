---
type: Gotcha
title: Distinguish repeated emitter tracks by branch and part
description: Particle simulation and drawing must sample the same emitter even when a clip repeats both a name and a part number.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-26T07:49:17Z }
touches: ["crates/mg-render/src/particles.rs:anim_node", "crates/mg-render/src/particles.rs:branch", "crates/mg-render/src/particles.rs:group_emitters", "crates/mg-render/src/particles.rs:Particles::step_layers", "crates/mg-area/src/scene.rs:AreaScene::particles_with", "crates/mg-mdl/src/binary_write.rs:anim_node"]
asks:
  - Why does a second emitter keep spawning particles when its birthrate is zero?
  - Can I bind particle animations by part number alone?
  - How do I match duplicate emitter names in partial or reordered clips?
  - Why do both emitters change when a tile animation keys only one?
fingerprint: v3-76e6d5c6382fd330.f065eb38dbb18ff8.777848fe7dcdccb4.5ae7c20a87c6e02b.b3fa5c5cb5b46a59.2426952e40ffe2db.581d6ce0b6ff9375
created: 2026-12-26
author: August
---
Two emitters can have the same name and different birthrate, alpha or spin keys. Taking the first track by name gives both emitters the same keys. A compiler that looks up parts by name can also give both tracks the first part number.

Keep case-insensitive name matching for a unique emitter even if a partial clip has different numbers. For repeated names match the whole branch before using a shortened path. A supermodel can name its root differently, and a clip can start at a named group. A group present in a clip is different from an omitted parent, even when both have a like-named emitter below them. Use part numbers for siblings and clips that leave out the distinguishing groups. A track for a different branch or a different known part alone leaves this emitter at rest. If the tracks share the same branch and part or lack numbers, keep the first indistinguishable match.

Resolve each tile layer before combining it with others. A filtered list of tracks loses the tree its parent indices refer to. The same emitter keyed on two layers can also look like two siblings with a repeated part. Borrow the last layer that keys each emitter, using the longest clip for the clock.

Simulation, billboards, lightning and chunks all sample the same binding. The global pose has separate rules for supermodels and worn models. The repeated_emitters tests check births and alpha, and the two chimneys in kept_emitters_follow_the_tiles check day and night together.
