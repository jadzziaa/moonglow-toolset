---
type: Decision
title: "Appearance Gallery Textures: the model-files walk, read once per row"
description: "The Appearance panel's Textures list is mg_preview::files::textures on Gatherer (mg model-files' walk: supermodels' files only, emitter chunks, creature parts), not replaceable::uses (one model only, as the tile views' model_textures uses it); read on a thread, cached per (kind, row, ws revision, load_order) in Moonglow::gallery_textures; test gotchas: a Label's text is the accesskit value, RichText color is the galley section's, not fallback_color."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T21:44:54Z }
asks:
  - "Where does the Appearance Gallery's Textures list come from?"
  - Why do model_textures and the gallery list textures differently?
  - How does a UI test read the color of a RichText label?
  - "Why does a kittest get_by_label not find a Label's text?"
created: 2026-12-05
author: augustaugur
---
Shared walk: mg_preview::files::Gatherer is what mg model-files uses; files::textures lists its textures map with image layer (texture_layer, else PLT), mtr layer, missing (from Gatherer::missed). replaceable::uses reads one model only (no supermodel), which model_textures (tile views) keeps. Gallery: appearance_gallery::TexturesCache on Moonglow (Gallery derives Clone+PartialEq, so the in-flight slot cannot live there); the slot is filled even if the thread panics or cannot spawn, so settle does not hang; under_way names it. The gallery's game data does not hold the module's unsaved resources: the UI test writes its module texture into the .mod before opening. Tests: egui Label text is the accesskit node's value (get_by_label finds buttons only); a RichText color is galley.job.sections[0].format.color, status_bar's text_color reads fallback_color, which RichText leaves at the default. standardmaterial (a binary model's material name) shows missing in both mg model-files and the panel.
