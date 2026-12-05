---
type: Gotcha
title: "Aurora's challenge rating: WalkRate, template NEWHD, own CostTable"
description: "Three terms Moonglow had wrong against Aurora's CR (epic undead report, 5.16.0), the probe mistake that hid one, and Creature Properties' hit point clamp"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T01:06:59Z }
asks:
  - Why did Moonglow rate the demilich or lich 30 higher than Aurora?
  - "Which field does Aurora read for a creature's speed in the challenge rating?"
  - "Why does the Black Blade of Disaster rate differently by the engine's item cost?"
  - "Why does Aurora's Creature Properties rate a low-hit-point creature higher than Build?"
created: 2026-12-05
author: augustaugur
---
mg_rules::challenge. (1) Walk: Aurora reads WalkRate (creaturespeed.2da row); only Label Default (row 7) or no field falls back to appearance MOVERATE. Old probes set MovementRate, which no UTC has and Aurora ignores, so the walk looked appearance-only. (2) Expected HP die = max(class HitDie, largest TemplateList template's NEWHD from tmlt_<NAME>.ini [NAME], INI restype in the key): lich/vampire 12, paragon 15 (nwtoolset 0x52F12D, 0x6157B0, TMLT_/NEWHD strings). (3) Gear value: a property's own CostTable when nonzero, else itempropdef's (items::item_cost_in_aurora); Black Blade OnHitCastSpell CostTable 13 vs 26; stored Cost ignored, AddCost counts. (4) Creature Properties raises base HitPoints to one per level on open and rates so; Build does not; Moonglow follows Build (deferred.md). Alhoon without known spells shows Calculated 15.04 beside 18: unexplained. Calculated = format {:.2} of the f32. Probes: crates/mg-corpus-tests/examples/cr_probe3_module.rs; captures creature-cr-*.mod. Details: docs/research/notes_creature_cr.md.
