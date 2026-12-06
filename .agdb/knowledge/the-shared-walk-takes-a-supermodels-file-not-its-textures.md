---
type: Fact
title: "The shared walk takes a supermodel's file, not its textures"
description: "mg_preview::files::Gatherer follows a supermodel chain for the links' MDL files only (Gatherer::supermodel): the engine draws none of a supermodel's meshes, so their textures, emitter chunks and walkmeshes are not the model's. The full walk there was why mgv 0.7.0 listed a_ba's textures for every creature on it."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-06T06:15:01Z }
touches: [crates/mg-preview/src/files.rs]
asks:
  - "Why does mgv info or the Appearance Gallery not list a supermodel's textures?"
  - Does mg model-files include supermodels?
  - "Does the engine draw a supermodel's meshes?"
  - Why did mgv 0.7.0 list 38 textures for a creature with none of its own?
fingerprint: v2-ad8794413ce01ced
created: 2026-12-06
author: augustaugur
---
Gatherer::supermodel adds each link's MDL (missing ones said) and follows its chain; nothing a link names. Gatherer::model checks walked (models walked as drawn), not seen, so a model gathered as a supermodel's file and drawn later is still walked. Engine basis: stock a_ba names 39 textures, 37 in no game file; mg-render reads supermodels only in anim.rs. Watch out: mgv's textures (Gatherer::add_read_model + texture_names) goes through this walk; a change here changes mgv info, mg model-files, Export Files, mg haks (usage.rs) and the Appearance Gallery at once. Stock test chain: c_ghast -> c_ghoul -> a_ba.
