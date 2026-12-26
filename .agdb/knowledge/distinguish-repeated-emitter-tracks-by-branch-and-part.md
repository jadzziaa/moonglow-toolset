---
type: Gotcha
title: Distinguish repeated emitter tracks by branch and part
description: Particle simulation and drawing must sample the same emitter even when a clip repeats both a name and a part number.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-26T07:13:55Z }
touches: ["crates/mg-render/src/particles.rs:anim_node", "crates/mg-render/src/particles.rs:Branch", "crates/mg-mdl/src/binary_write.rs:anim_node"]
asks:
  - Why does a second emitter keep spawning particles when its birthrate is zero?
  - Can I bind particle animations by part number alone?
  - How do I match duplicate emitter names in partial or reordered clips?
fingerprint: v3-0b936484349c0286.777848fe7dcdccb4.d45431e217b43f20.a86409f6e146595c
created: 2026-12-26
author: August
---
An emitter name can repeat on different branches with different birthrate, alpha or spin keys. Taking the first track by name gives both emitters the same keys. Part numbers alone also fail. When writing a compiled animation, the model writer looks up a node by name and can give both tracks the first part.

For a unique emitter keep case-insensitive name matching even if a partial clip has different numbers. For duplicates, compare enough ancestor names to identify the branch. A missing track on an identifiable branch leaves the emitter at rest. Use part numbers to separate siblings when possible. If the names, branches and parts cannot distinguish the tracks, keep the first match.

The particle simulation, billboards, lightning and chunks all use the same lookup. The global pose binding has different rules for supermodels and worn models. The repeated_emitters tests check both how many particles are born and the alpha drawn.
