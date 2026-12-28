---
type: Fact
title: Empty items and the order of Cast Spell costs
description: "What zero charges do to item value, the single-precision Acid Fog price and the two cost slots the server tracks."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-28T06:49:12Z }
touches: ["crates/mg-rules/src/items.rs:GameData::spell_cost", "crates/mg-rules/src/items.rs:GameData::item_cost_by", "crates/mg-corpus-tests/tests/engine_item_cost.rs:item_costs_match_the_engine"]
asks:
  - "Why does an empty Aid item cost 2,925 gp in the editor and 1 gp on the server?"
  - Does 0 Charges/Use mean the same thing as no charges left?
  - "Why is Acid Fog worth 12,869 gp at 20 charges?"
  - "Does reversing Cast Spell properties change an item's cost?"
fingerprint: v3-ca507ffc0095f2a5.041c28e1f5851014.8fb0143ca58b1c36.a1b4e337fc35502c
created: 2026-12-28
author: August
---
Put Charges in the identified UTI before CreateObject. Compare GetGoldPieceValue immediately and after re-identification. None of the 2,763 stock blueprints pairs zero charges with a spell that spends charges. Synthetic probes on three base items show iprp_chargecost rows 2–6 scale even at zero. Row 7 (0 Charges/Use) keeps its full value. An empty Aid item with BaseItem 24 and CostValue 4 computes zero before the game's 1 gp minimum. Keep the separate Aurora challenge rating path independent of this server evidence.

Multiply the two f32 costs, then multiply by Charges and divide by 50. Acid Fog at row 4 and 20 charges falls just under 12,870. Keep property order. A new high replaces first and leaves second unchanged, so Aid gets an extra quarter after Acid Fog or between Animate Dead (subtype 2) and Acid Fog, but loses it when Aid is first and Acid Fog second.
