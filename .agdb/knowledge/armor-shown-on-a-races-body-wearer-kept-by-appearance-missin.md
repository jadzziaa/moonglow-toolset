---
type: Decision
title: "Armor shown on a race's body: Wearer, kept by appearance, missing models named"
description: "How the item preview's race and phenotype work (Wearer, Settings::wearer, body lists), why the setting is kept by appearance row, and why item_on, Shown and the human woman's cloak fall back stay as they were."
tags: [ui]
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-30T07:41:20Z }
touches: [crates/mg-preview/src/item.rs, crates/mg-rules/src/bodies.rs, crates/mg-ui/src/worn.rs]
asks:
  - How do I draw an armor or cloak preview on another race or phenotype?
  - Why does the armor race setting keep an appearance.2da row and not a racialtypes row?
  - "What does 'No model made for this body' mean and does the game fall back to the human's part?"
  - Why are item pictures kept by Wearer and not by a bool?
fingerprint: v2-bdb6c40d701fe014
created: 2026-11-30
author: augustaugur
---
## Decided
- Owner's rulings (2026-11-30): race AND phenotype, player races (a hak's own too), one option for everything, human by default; existing signatures and `Shown` stay. `item_on(female)` is `item_worn(Wearer::human(female))`.
- The setting keeps the appearance.2da row (None is human, 6): two races of one appearance dress alike, and a renumbered racialtypes.2da can't lose it. A body or phenotype the tables lack shows human, normal, and stays kept (`worn::chosen`); the default reads no table, since it is asked every frame.
- A cloak: the two skeletons of `models::skeletons` as a worn cloak in creature.rs. The human of phenotype 0 keeps the old rule (a woman's, else the man's, else the base item's default model); another body with no model is `PreviewError::NoModel`, not the default bag.
- `missing_models` says only what the files lack. Whether the game falls back to the human's part was open when built: a client run was designed for it.
- Pictures are kept by `(Pictured, Wearer)`, `Wearer::default()` for everything that is no item blueprint; `Pictured::Item` holds its own wearer beside its struct.

## Watch out
- Helmets alone have one model (`helm_NNN`); only a creature's scale follows the race. Icons follow gender alone (`wearer.female`).
- A test filter of words like "a_body" matches GPU tests of mg-preview's compose: name whole tests.
