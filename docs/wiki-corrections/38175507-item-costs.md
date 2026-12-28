---
type: Wiki Edit
title: itemprops.2da (Item Costs) — charges, spell order, totals and creation
description: Ready-to-paste edit for the Item Costs section of the nwn.wiki itemprops/itempropdef/iprp_costtable/iprp_paramtable page, matching how the engine prices items.
tags: [nwn-wiki, corrections]
status: draft
generated: { by: codex/gpt-6.3-astra, at: 2026-12-28T09:00:08Z }
resource: https://nwn.wiki/spaces/NWN1/pages/38175507/itemprops.2da+itempropdef.2da+iprp_costtable.2da+and+iprp_paramtable.2da
sources:
  - id: proposal
    resource: ../wiki-proposal.md
  - id: findings
    resource: ../findings.md
  - id: engine
    resource: crates/mg-corpus-tests/tests/engine_item_cost.rs
    title: Private NWN:EE server comparisons of item prices
  - id: page
    resource: https://nwn.wiki/spaces/NWN1/pages/38175507/itemprops.2da+itempropdef.2da+iprp_costtable.2da+and+iprp_paramtable.2da
    title: 'nwn.wiki: itemprops.2da, itempropdef.2da, iprp_costtable.2da and iprp_paramtable.2da, version 25'
verified:
  - { by: codex/gpt-6.3-astra, at: 2026-12-28T06:53:39Z }
---

# itemprops.2da (Item Costs) — charges, spell order, totals and creation

This draft covers the Item Costs section of [itemprops.2da, itempropdef.2da, iprp_costtable.2da and iprp_paramtable.2da](https://nwn.wiki/spaces/NWN1/pages/38175507/itemprops.2da+itempropdef.2da+iprp_costtable.2da+and+iprp_paramtable.2da), version 25 in the December 28, 2026 mirror.[^page]

## Edit summary

Correct the charge table and the Acid Fog example. Explain how empty items, spell order, truncation, additional cost and stack size affect the price the game calculates on creation.

## Change 1

Replace the step that names `iprp_charges.2da`.

> Look up the Cost field in iprp_chargecost.2da at the property's CostValue row (for example, 3 charges per use has a multiplier of 0.65).

## Change 2

Replace the game calculation from “Multiply both together” through the step that halves the spell cost. Keep the note about full charges separate from the game calculation.

> Multiply the spell cost by the charge multiplier. Use single-precision floating point throughout.
>
> - For iprp_chargecost.2da rows 2–6 (5 down to 1 charge per use), multiply the result by the remaining charges and then divide by 50. With zero charges, the spell contributes zero.
> - Single Use (row 1), 0 Charges/Use (row 7), uses per day (rows 8–12) and Unlimited Use (row 13) keep their value at any charge count.
> - For Acid Fog at 3 charges per use with 20 charges left, the game computes 49,500 × 0.65 × 20 ÷ 50. Single precision gives about 12,869.999. On a small miscellaneous item with no other costs, the final price truncates to 12,869 gp.
>
> Add half of each spell's cost to the active cost. Keep the fractions for the next step.

## Change 3

Replace the paragraph beginning “With the above calculation the two highest” and its two sub-points.

> Start two values, first and second, at zero. Read the Cast Spell properties in order. If the spell's cost exceeds first, replace first and leave second alone. Otherwise, if the cost exceeds second, replace second. After the last spell, add half of first and a quarter of second to the active cost.
>
> - On a small miscellaneous item with 50 charges, both spells at 1 charge per use, Aid followed by Acid Fog gives 51,750 gp. Reversing them gives 52,875 gp because Aid then fills second. An earlier second can also survive a new high. With Animate Dead (iprp_spells row 2), Aid and Acid Fog in that order, Aid stays second and the total is 58,500 gp.
> - Three equal Acid Fog spells in the example above fill both slots. The active cost is about 28,957.5, with one full contribution, one at three quarters and one at half.

## Change 4

Replace the sentence beginning “For each of these values” and its example.

> Truncate the positive price in two parts and the negative price separately. Use trunc(Base Cost + Active Cost) + trunc(Positive Passive Multiplier² × 1,000) for the positive price and trunc(Negative Passive Multiplier² × 1,000) for the negative price. For example, with a base cost of 10, the three Acid Fog spells give 28,967 before the passive contribution.

## Change 5

Replace the step beginning “Then add on the Additional Cost”.

> Truncate after applying ItemMultiplier, add the unsigned AddCost from the item's GFF, then multiply by the stack size. The total is (trunc(max(Positive − Negative, 0) × ItemMultiplier) + AddCost) × StackSize. For identified items, GetGoldPieceValue returns zero for plot items, creature weapons and hides, and gold itself. Otherwise it returns at least 1 gp.

## Change 6

Add a list item before “The item was identified”.

> The game creates the item. GetGoldPieceValue immediately after CreateObject already reflects the calculated price for an identified item, even if the blueprint's stored Cost is out of date.

## How it was checked

`item_costs_match_the_engine` in Moonglow Toolset runs a private Linux NWN:EE server (89.8193.37, data r1284). It reads `GetGoldPieceValue` immediately after `CreateObject` and again after clearing and restoring identification.[^engine]

The 156 Aid blueprints combine base items 0, 24 and 46, rows 1–13 and 0, 1, 10 or 50 charges. Each has `Identified` 1, `StackSize` 1, `AddCost` 0 and a deliberately stale `Cost` of 1,234. The blueprint sets `Charges` before creation. On base item 24, row 4 gave 1, 58, 585 and 2,925 gp. Row 7 gave 13,500 gp throughout. Five more items check single precision and spell order.

The full run also matched all 2,763 stock items after re-identification. On creation it matched all 1,272 stock items that started identified. Changing to descending spell order would raise 16 stock prices, including `x0_it_mneck002` from 6,526 to 7,538 gp. Negative property costs have unit tests only. The creation checks cover `CreateObject` and leave placed items and store stock untested. See [Findings](../findings.md#items-and-costs).[^findings]

In a separate check, the server matched all 90 Acid Fog cases and all six orders of Acid Fog, Aid, and Animate Dead. Aurora's **Creature CR** uses the full spell value at any charge count. See the [charged gear tests](../research/notes_creature_cr.md#charged-gear).

[^page]: [Item Costs, version 25](https://nwn.wiki/spaces/NWN1/pages/38175507/itemprops.2da+itempropdef.2da+iprp_costtable.2da+and+iprp_paramtable.2da), checked against the December 28 mirror.
[^engine]: [Server probe and comparison](../../crates/mg-corpus-tests/tests/engine_item_cost.rs), run on December 28, 2026.
[^findings]: [Items and costs](../findings.md#items-and-costs) includes the full formula and engine results.
