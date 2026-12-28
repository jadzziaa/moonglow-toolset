---
type: Fact
title: Empty items and the order of Cast Spell costs
description: "How charges affect game prices and Aurora challenge ratings, including single precision and the two costs the game tracks."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-28T09:00:58Z }
touches: ["crates/mg-rules/src/items.rs:GameData::spell_cost", "crates/mg-rules/src/items.rs:GameData::item_cost_by", "crates/mg-rules/src/challenge.rs:GameData::gear_value", "crates/mg-corpus-tests/tests/engine_item_cost.rs:item_costs_match_the_engine"]
asks:
  - "Why does an empty Aid item cost 2,925 gp in the editor and 1 gp on the server?"
  - Does 0 Charges/Use mean the same thing as no charges left?
  - "Why is Acid Fog worth 12,869 gp at 20 charges?"
  - "Does reversing Cast Spell properties change an item's cost?"
  - Should changing Charges affect the challenge rating of a creature with that item equipped?
fingerprint: v3-5551b7470f4222b7.041c28e1f5851014.eb89340e1e222782.8fb0143ca58b1c36.86445e31342e298c
created: 2026-12-28
author: August
---
Set Charges on the identified UTI before CreateObject. Compare GetGoldPieceValue at creation and after re-identification. None of the 2,763 stock blueprints pairs zero charges with a spell that spends charges. On three synthetic base items, iprp_chargecost rows 2–6 scale even at zero. Row 7 (0 Charges/Use) keeps its full value. An empty Aid item with BaseItem 24 and CostValue 4 computes zero before the game's 1 gp minimum.

Multiply the two f32 costs, then multiply by Charges and divide by 50. Acid Fog at row 4 and 20 charges falls just under 12,870. Keep property order. A new high replaces first and leaves second unchanged. Aid gets an extra quarter after Acid Fog or between Animate Dead (subtype 2) and Acid Fog, but loses it when Aid is first and Acid Fog second.

Aurora's Build Module > Creature CR uses full Cast Spell cost regardless of remaining charges. The item's stored Cost is irrelevant. Sweep a Fighter 5 across 1–90 hit points to see the difference after rounding. In creature-cr-charges.mod and creature-cr-charge-rows.mod, full cost matched all 5,040 ratings. Scaling only nonzero charges missed 928. See docs/research/notes_creature_cr.md, Charged gear. Keep the game price and Aurora's gear valuation separate.
