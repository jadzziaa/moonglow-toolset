---
type: Finding
title: Findings
description: What Moonglow's authors learned about NWN:EE that is undocumented or documented wrongly - item costs, creatures, areas and tiles, talk tables and 2DAs, haks, GFF fields, what Aurora writes - each saying how it was checked, where Moonglow implements it and what nwn.wiki says.
tags: [findings, engine, aurora, gff, 2da, nwn-wiki]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-28T11:30:37Z }
sources:
  - id: particle-faces
    resource: docs/research/notes_models.md
    title: Client observations for horizontal and upright particles
  - id: engine
    resource: The game itself (NWN:EE 89.8193.37) - a private nwserver, and the game client read back by screenshot; tests engine_* and client_* in crates/mg-corpus-tests/tests
    title: Checks in the game
  - id: aurora
    resource: The Aurora toolset 89.8193.37 (EE 1.89) under Wine, its output compared field by field; tests aurora_* in crates/mg-corpus-tests/tests
    title: Checks against Aurora
  - id: neverwinter-nim
    resource: https://github.com/niv/neverwinter.nim
    title: neverwinter.nim's tools (differential checks)
  - id: nwn-wiki
    resource: https://nwn.wiki
    title: nwn.wiki, searched through the local mirror synced 2026-09-29
---

# Findings

What Moonglow's authors learned about Neverwinter Nights: Enhanced Edition
while building it, that we could not find documented elsewhere, or found
documented wrongly. Each finding was checked against the game (a private
`nwserver`, or the game client read back by screenshot), against Aurora
(the original toolset, 89.8193.37 / EE 1.89, run under Wine, its output
compared field by field), or against neverwinter.nim's tools. Each says how
it was checked, where Moonglow implements it, and what the
[NWN wiki](https://nwn.wiki) says, so others can verify it and use it.

Tests are in `crates/mg-corpus-tests/tests/` unless a path is given:
`engine_*` run the game's server, `client_*` the game client, `aurora_*`
compare with files Aurora wrote. Aurora's captures and the game's data are
not in the repository; the tests read them from the tester's machine.

The wiki was searched through a local mirror (synced 2026-09-29) and the
NWN Lexicon. Where a finding contradicts the wiki, `docs/wiki-proposal.md`
proposes the correction, page by page. BioWare's format PDFs, linked from the wiki, could not be
searched; a few facts here may be in them.

## Items and costs

### An item's value (`GetGoldPieceValue`, UTI `Cost`)

Use single precision for floating-point operations. Keep the fractions
until the truncation steps below.

1. **Base cost:** `baseitems.2da BaseCost`. For armor (`ModelType` 3),
   `armor.2da COST` at the row given by `parts_chest.2da ACBONUS` of
   `ArmorPart_Torso`, rounded (a blank one, row 0: below).
2. **Passive properties** (all but Cast Spell, `itempropdef` row 15): each
   costs (`itempropdef Cost`, or if empty the subtype table's `Cost` at the
   property's `Subtype`) × (the cost table's `Cost` at `CostValue`; the
   table is the `iprp_costtable.Name` row named by `CostTableResRef`, factor
   1 if that is 0 or empty). Positive costs sum into P, negative ones (as
   magnitudes) into N.
3. **Each spell** costs `iprp_spells.Cost[Subtype]` ×
   `iprp_chargecost.Cost[CostValue]`. For `CostValue` 2–6 (5 down to 1
   charge per use), multiply that result by `Charges` and then divide by
   50. At zero charges the spell contributes zero. Single Use (row 1),
   0 Charges/Use (row 7), uses per day (rows 8–12) and Unlimited Use
   (row 13) keep their value.
4. **Spell total** is half of every spell's cost plus first/2 plus
   second/4. Start both slots at zero and visit spells in property order.
   A cost above first replaces first and leaves second unchanged.
   Otherwise a cost above second replaces second. The old first never
   moves to second. A spell already in second can keep its quarter even
   when a more expensive spell comes later.
5. **Totals** use two positive terms and one negative term. Compute
   plus = trunc(base + spell total) + trunc(P² × 1000) and
   minus = trunc(N² × 1000). Then unit = trunc(max(plus − minus, 0) ×
   `ItemMultiplier`) and value = (unit + `AddCost`) × `StackSize`.
   AddCost counts once per item, after truncation.
6. **Script values** are 0 for plot items, creature-slot items (claws,
   bites, hides) and gold (base item 76). Other identified items report
   at least 1 gp, even a stack of 99 plain arrows with a calculated value
   of 0. Items created from blueprints with `Identified` 0 can report
   less than the identified price. The stock scroll `x2_it_sparscr305`
   gives 0 gp on creation and 216 gp after identification. The small
   miscellaneous item `nw_it_msmlmisc05` gives 1 and 14,400 gp respectively,
   despite its zero base cost.

- **Checked** in `engine_item_cost.rs`, `item_costs_match_the_engine`, on
  a private Linux `nwserver` 89.8193.37, data r1284. Each synthetic item
  starts identified, with stack size 1, `AddCost` 0 and stored `Cost` 1,234.
  The blueprint sets `Charges` before `CreateObject`. The following
  `GetGoldPieceValue` readings held both immediately and after clearing
  and restoring identification.
  - **Aid** (property 15, subtype 1, cost table 3) on base items 0, 24 and
    46, rows 1–13, with 0, 1, 10 and 50 charges makes 156 cases. On a
    small miscellaneous item (24), row 4 gives 1, 58, 585 and 2,925 gp.
    Row 7 gives 13,500 gp every time. With zero charges, row 4 leaves a
    short sword (0) worth 20 gp and a magic wand (46) worth 1 gp.
  - **Acid Fog** (subtype 0) on base item 24, row 4, with 20 charges
    gives 12,869 gp. The single-precision product of 49,500 and 0.65 is
    just below 32,175. After scaling, the spell costs about 12,869.999.
    Three copies together give 28,957 gp.
  - **Property order** on base item 24, row 6, with 50 charges gives
    51,750 gp for Aid then Acid Fog and 52,875 gp for Acid Fog then Aid.
    With Animate Dead (subtype 2), Aid and Acid Fog in that order, Aid
    stays in second and the item is worth 58,500 gp.
- **Stock items** share the same server run. The full sweep matched all
  2,763 blueprints after re-identification and all 1,272 initially
  identified items on creation. None pairs zero charges with a spell that
  consumes them. Sorting spells by decreasing price raised 16 calculated
  prices. For example, `x0_it_mneck002` is worth 6,526 gp when identified.
  Sorting would give 7,538 gp. Negative property costs are covered by
  unit tests in `crates/mg-rules/src/items.rs`.
- **Moonglow** writes the result of `GameData::item_cost` in
  [items.rs](../crates/mg-rules/src/items.rs) to the blueprint's `Cost`
  before the game's 1 gp minimum. On base item 24 with Aid, row 4, and
  zero charges, that amount is 0. A separate `ObjectToJson` check on
  creation showed 1 in the live item's `Cost`.
- **Creature challenge ratings** use the full spell value regardless of
  the charges left. Aurora's [charged gear tests](research/notes_creature_cr.md#charged-gear)
  covered rows 2–6 at charge counts from 0 to 250.
- A second private server run checked 90 Acid Fog items, all six
  orders of Acid Fog, Aid, and Animate Dead, and the 40 swords from
  the second Aurora module. All 136 prices matched on creation and
  after identification. Charges above 50 increased the game price
  without raising the creature's rating.
- The [Item Costs correction](wiki-corrections/38175507-item-costs.md)
  covers the charge table name, the rows that scale, the Acid Fog example,
  spell order, truncation, `AddCost` per item and the 1 gp minimum.

### A torso with no `ACBONUS` is clothing

An armor whose `ArmorPart_Torso` names a parts_chest.2da row with a blank
`ACBONUS` (row 0 and row 2 of the game's table) or a row the table lacks
(250) has armor class 0, as a torso of `ACBONUS` 0.00 has: `GetItemACValue`
0, `GetWeight` 10 (1.0 lb) and `GetGoldPieceValue` 1, its `Cost` 1, which
are armor.2da row 0's `WEIGHT` and `COST`. A plain armor with torso 4
(4.00) gives 4, 300 and 100. Moonglow had read a blank as no armor class:
no weight on the General page and a base cost of 0 (a builder's report on
2.0.0); it now reads a blank or missing row as 0.

- **Checked:** engine, `engine_armor_torso.rs`
  `an_armor_whose_torso_has_no_armor_class_is_clothing` (`nw_aarcl001`
  with no properties, torsos 0, 1, 2, 4 and 250; 2026-10-26, EE
  89.8193.37).
- **Moonglow:** `crates/mg-rules/src/items.rs` (`GameData::armor_class`),
  `crates/mg-ui/src/blueprint/item.rs` (`statistics`).
- **Wiki:** the armor.2da page says parts_chest.2da's `ACBONUS`, rounded,
  is the row of armor.2da the armor takes; what a blank cell or a missing
  row gives is missing.

### Created items are priced anew

For identified items, `GetGoldPieceValue` immediately after `CreateObject`
already reflects the game calculation. Of the 2,763 shipped blueprints,
265 store a `Cost` different from the calculation before the game's
adjustments. For example, `nw_it_mbelt016` stores 14,440 and reports
14,441. The 99 magic arrows in `nw_wammar002` store 1,940 and report
1,881 (19 × 99).

- **Checked** by `engine_item_cost.rs` on creation for identified blueprints
  and after re-identification for all items in the run. Placed instances
  and store stock were not probed.
- **Wiki:** the Item Costs section says the game doesn't recalculate the
  value "dynamically… unless…" and does not list object creation.

### Stacks and charges

A 5,000-arrow stack stays 5,000 though the base item stacks to 99; a UTI
with `Charges` 255 reads back as 250.

- **Checked:** engine, `engine_ee_fields.rs`
  `the_engine_reads_the_ee_fields_aurora_has_none_for`.
- **Wiki:** the Item page says large stacks "can be defined"; the load-time
  clamp to 250 is not documented.

### The Item Wizard's random properties (Magical)

Aurora's Item Wizard has **Magical** on its Name page; ticked, it enables
**Item Level** (1-5, 6-10, 11-15, 16-20) and **Item Quality** (Low,
Medium, High, Godly), and Next waits for both. The item gets random
properties from the toolset's `itmwiz*.2da` (columns `Prop SubProp
CostTable CostVal ParamTable Param Value`; `Value` is a tier, 0 to 8 for
weapons and armor, 0 to 12 for potions, scrolls, wands and trap kits, 0
to 15 for staves). 354 items Aurora made show the rules: 127 of 27 base
items (longswords three times at every level and quality, the rest at
two to eleven of them), then 227 more (longswords twelve times at every
level band's Low and six at every other quality from 6-10 up; armor at
each band; amulets, belts, boots, bracers, cloaks, rings and helmets six
times at 16-20 Godly, and the first six 48 times more at 6-10 Low):

- **The table** follows baseitems.2da `PropColumn`: 0 melee, 1 ranged
  (also the unenchanted wand), 2 throw, 3 staves, 4 rods, 5 ammo, 6
  armor (and shields), 7 helmet, 8 potion, 9 scroll, 10 wands, 12 trap;
  16 (amulets, belts, boots, bracers, cloaks, rings) gets the helmet
  table's properties. The two tables differ in one row, the armor's
  Weight Reduction in tier 2, which itemprops.2da allows column 16: of
  the 48 at 6-10 Low, whose first property is of tier 2, none drew it
  (under the armor table one in nine would; all 48 missing it is a
  chance of 0.4%). 11, 13–15 and 18–20 (thieves' tools, creature
  items, books and other unequippables, containers, healer's kits,
  torches) can't be made magical; 17 (gems) and 21 (gauntlets) can, and
  get no properties.
- **The first property's tier** is `round(step × top / 12)` (halves
  up), the step `3 × level + quality` (0 to 12), `top` the table's
  highest tier: 2L + {0,1,1,2} on the 9-tier tables, 3L + Q on the
  13-tier ones, 13 for a 16-20 Medium staff.
- **The rest** are one or two tiers lower, as long as the item's value
  stays within itemvalue.2da `MAXSINGLEITEMVALUE` at character level
  5L + Q + 2 (Medium to Godly: the band's third to fifth level), Low at
  4L + 1 (levels 1, 5, 9 and 13: Low items cost up to 434, 4863, 12350
  and 32430 at the four bands; an 11-15 Low armor of 12350 is past level
  8's 12000, which an earlier fit took). Low items, like the others, take the rest one
  or two tiers lower (a 6-10 Low armor's second is one lower) and more
  than one of them (seven 6-10 Low longswords and armor have three).
  The first is kept whatever it is worth (a 6-10 Low scroll costs
  5403), and an expensive one (Regeneration) leaves a Medium to Godly
  item with that one alone. No property is
  repeated (a +2 sword got no +1); one row's property may be in several
  tiers (Enhancement +1 is in three of the melee table's), weighting it.
  Up to four were seen (16-20 Godly throwing weapons and unenchanted
  wands); the tiers of the rest vary between one and two lower.
- **Potions, scrolls, wands and trap kits** get one property; **magic
  staves** three spells, two of the first's tier and one a tier lower
  (clamped at 0); **rods** up to three. Staves, rods and wands have 50
  `Charges`. Scrolls and wands also get Use Limitation: Class for Bard,
  Wizard and Sorcerer (classes 1, 10, 9, in that order), staves for
  Wizard and Sorcerer, whatever the spell.
- The item is written with `Identified` 0, and its `Cost` with the
  properties (Aurora's `Cost` for a +2 longsword was 7248 where the
  engine's is 7250).
- Aurora's tables hold properties itemprops.2da doesn't allow: Vampiric
  Regeneration (row 67) on ranged weapons, Freedom of Movement (75) on
  thrown ones.

The draws themselves are Aurora's random number generator's; Moonglow
makes its own (seeded) with these rules, and only properties the base
item can have.

- **Checked:** Aurora, `aurora_item_wizard.rs` (every captured item holds
  to the rules), and `item_wizard.rs` (every base item, level and
  quality of the install gives properties its base item can have, with
  subtypes, values and parameters from its tables); implemented in
  `crates/mg-rules/src/item_wizard.rs`.
- **Wiki:** the 2da Files page lists the `itmwiz*.2da` as "Toolset only;
  Item Wizard 2da files" and says nothing of how they are used.

## Creatures

### Challenge rating, as Aurora computes it

L is the total class level (classes above level 0, at most 8). The terms
are added in order to a single-precision sum, with f32 weights:

| Term | Value |
| --- | --- |
| Level | 0.15 L |
| Natural AC | 0.1 × `NaturalAC` |
| Gear | 0.2 L × V / (20000 L + 100000) |
| Hit points | (0.2 L × `HitPoints` / E) × walk / PC walk |
| Abilities | 0.1 L × (the six base scores, no racial adjustment) / (L + 50) |
| Special abilities (if S > 0) | 0.15 L × S / (L² + 6L) |
| Spells (if P > 0) | 0.15 L × P / (L² + L) |
| Saves | 0.15 L × (B + `fortbonus` + `refbonus` + `willbonus`) / B |
| Feats | 0.1 L × F / (L/2 + 7) |

- **V:** the value of equipped items only (`Equip_ItemList`, creature slots
  excluded).
- **E:** for each class, level × (`HitDie` + 1) / 2, truncated per class
  (Fighter 5: 27). `HitPoints` is the rolled base, without Constitution.
  The term is skipped if E = 0.
- **walk:** `creaturespeed.2da WALKRATE` of the row whose `2DAName` is the
  appearance's `MOVERATE`; PC walk is row 0 (2.00). The creature's own
  `MovementRate` field has no effect.
- **S:** the sum of `spells.2da Innate` over `SpecAbilityList`. **P:** the
  sum of max(0, `Innate`) over the special abilities again, plus each
  class's `MemorizedList0–9` (classes with `MemorizesSpells` 1) or
  `KnownList0–9` (others). A wizard's known spells count nothing.
- **B:** Fort + Ref + Will from each class's `SavingThrowTable` at its
  level; 1 if that is 0.
- **F:** the sum of `feat.2da CRValue` read as an integer (0.5 and 0.2
  count 0, `****` counts 1).

Then multiply by `racialtypes.2da CRModifier`; above 0.75 subtract 0.25
when below 1.5, at 0.75 or less subtract 0.35; round with halves down
(1.5 gives 1); add `CRAdjust` to the value and to the rounded number. Above
0.75 the rating is rounded + `CRAdjust`; otherwise 1/`Denominator` of the
first `fractionalcr.2da` row whose `Min` the value reaches (0.40: 1/2,
0.30: 1/3, 0.20: 1/4, 0.15: 1/6, else 1/8). No class levels: 1/8. The game
never recomputes it.

- **Checked:** Aurora, `aurora_creatures.rs` `challenge_ratings_match_aurora`:
  4,182 probe creatures from Build › Compile › Creature CR plus 22 from
  Creature Properties, sweeping levels 1–40, hit points, natural AC, feats,
  special abilities, every class and race, saves, movement rates, spells
  and gear. The structure was read from `nwtoolset.exe` and confirmed
  against its output (`docs/research/notes_creature_cr.md`).
- **Moonglow:** `crates/mg-rules/src/challenge.rs`.
- **Wiki:** missing (no formula). The feat.2da page calls `CRValue` a float
  weight; it is read as an integer.

### Maximum hit points, as Aurora computes them

`MaxHitPoints` = `HitPoints` + (Constitution modifier, base Con plus the
racial adjustment) × total level + total level with Toughness (feat 40); at
least 1. Epic Toughness is not included (the game adds it).

- **Checked:** Aurora, `aurora_creatures.rs` `max_hit_points_match_aurora`;
  `creature_stats.rs` `max_hit_points_match_the_stored_ones` (1,520 of
  1,582 base creatures).
- **Moonglow:** `crates/mg-rules/src/creatures.rs` (`creature_stats`).
- **Wiki:** the Creature JSON page says only "HitPoints + Constitution
  bonuses/penalties".

### Saving throws past level 20, and the Great ability feats

A creature's base saves come from its classes' tables for its first 20
levels, taken in the order of its classes (the first class's levels,
then the next's, until 20 are counted); every two levels past 20 add a
point to each save, whatever the classes. A fighter 20 / wizard 20 has
the fighter's saves at 20 and ten more on each, not the two tables'
rows added. A single class past 20 comes to the same either way (its
table's epic rows are that rule). Aurora adds each class's table at its
full level (nwn-issues 816), and so did Moonglow through 1.21.3.

The epic Great Strength, Dexterity, Constitution, Intelligence, Wisdom
and Charisma feats (feat.2da rows 764 to 823, ten of each) each add a
point to the ability's score itself: `GetAbilityScore` with the base
asked for has them, and so the modifiers and the saves.

- **Checked:** in the game's server, `engine_saves.rs`
  `saving_throws_match_the_engine`: thirteen creatures of the Creature
  Wizard's making, of one to three classes and 10 to 40 levels, each
  save equal to the Statistics page's.
- **Moonglow:** `crates/mg-rules/src/creatures.rs` (`creature_stats`).
  The stored maximum hit points stay Aurora's (the Constitution the
  blueprint has, without the Great Constitution feats). The game adds
  those feats' hit points to the maximum itself, as it adds Epic
  Toughness's, but works out the hit points a creature starts with
  from `CurrentHitPoints` and the Constitution without them: a fighter
  30 with four of them, `CurrentHitPoints` its base as Aurora writes
  it, starts at 249 of 309. Moonglow writes the base and the feats'
  hit points there (`CreatureStats::current_hit_points`), and it starts
  whole (`engine_saves.rs`
  `great_constitution_s_hit_points_are_the_engine_s_to_add`).
- **Wiki:** missing.

### The feats whose saves the engine hard-codes

The game adds to a creature's saves for these feats, by feat.2da row,
whatever the feat's own cells say: Great Fortitude (14), Lightning
Reflexes (24) and Iron Will (22) 2 to their save; Epic Fortitude (583),
Epic Reflexes (585) and Epic Will (695) 4 to theirs; Lucky (248) and Luck
of Heroes (382) 1 to all three; Bullheaded (380) 1 to Will; Snake Blood
(386) 1 to Reflex; Strong Soul (388) 1 to Fortitude and Will; Divine
Grace (217) and Dark Blessing (473) the Charisma modifier to all three,
each its own (a creature with both gets it twice).

- **Checked:** in the game's server, `engine_saves.rs`
  `save_feats_match_the_engine`: a fighter 10 of Charisma 18 with none
  of them, with each, with Divine Grace and Dark Blessing together and
  with the three epic ones, each save equal to the Statistics page's.
  Through 3.18.1 the page left out the epic three, Dark Blessing,
  Bullheaded, Snake Blood and Strong Soul (the code review of November
  2026, G3).
- **Moonglow:** `crates/mg-rules/src/creatures.rs` (`SAVE_FEATS`,
  `creature_stats`).
- **Wiki:** not looked for.

### Aurora's Levelup Wizard

Levels are applied one at a time, in class-slot order:

- **Package:** the levelling class's `classes.2da Package`, not the
  creature's `StartingPackage`.
- **Hit points:** a player class (`PlayerClass` 1) at character level 1
  gets its whole hit die; otherwise (`HitDie` + 1)/2 a level, the total
  floored at the end (Fighter 1 to 10 gains 49); a monster class's first
  level gets the average.
- **Ability:** +1 to the package's `Attribute` every 4th character level.
- **Skills:** `SkillPointBase` + Int modifier + the race's
  `ExtraSkillPointsPerLevel`, × `FirstLevelSkillPointsMultiplier` at level
  1; spent a rank at a time, round-robin down `SkillPref2DA`, class skills
  only, capped at level + 3; leftovers go to `SkillPoints`.
- **Feats, in order:** the race's `FeatsTable` at level 1; domain feats
  (`domains.2da GrantedFeat`) at class level 1; the class's list-3 feats at
  `GrantedOnLevel`, each replacing the feat it is the `SUCCESSOR` of; normal
  picks at level 1 and every `NormalFeatEveryNthLevel`, plus
  `ExtraFeatsAtFirstLevel`; bonus picks where `BonusFeatsTable` has one. A
  pick is the first feat in `FeatPref2DA` that the levelling class's
  cls_feat table lists (lists 0/1 for normal, 1/2 for bonus;
  `ALLCLASSESCANUSE` ignored) whose prerequisites are met; feats granted
  earlier in the level count, the level's other picks do not.
- **A new preparing caster's spells:** each level's slots filled with the
  first domain's spell, then the package's spells of that level, then the
  first of those repeated (a Cleric 5 gets Inflict Minor Wounds five times).
- **Package gear:** each item goes to its first `EquipableSlots` slot if
  free and it is `Category` 1–8 or a creature item; otherwise into the
  10-wide backpack at the first place it fits, row by row.

- **Checked:** Aurora, `aurora_levelup.rs` `levelling_up_matches_aurora` and
  `aurora_creature_wizard.rs` (19 creatures of 17 racial types). Known-spell
  classes were not checked.
- **Moonglow:** `crates/mg-rules/src/levelup.rs`.
- **Wiki:** missing (the wiki describes the game's levelup, not Aurora's).

### Aurora's spell-assignment warnings

On OK, each spellcasting class gets at most one warning, the first that
applies: spells above the highest level it casts (dialog.tlk 67093); a
casting ability (with racial adjustment) below 10 + the spell level
(67094); too many spells of a level (67095). The limit for preparing
casters is the `SpellGainTable` slots + ((modifier − level)/4 + 1), also at
level 0 (Wizard 1 with Int 10: 4 cantrips), which the game does not do;
for known-spell casters `SpellKnownTable`, +1 at level 0 only. Preparing
classes are checked on `MemorizedList*`, the others on `KnownList*`.

- **Checked:** Aurora, `aurora_spell_warnings.rs` (30 creatures).
- **Moonglow:** `crates/mg-rules/src/spell_warnings.rs`.
- **Wiki:** the Creature page says the toolset validates very lightly
  ("only on clerics?"); it checks wizards, sorcerers and bards too.

### What the Creature Wizard writes

- Abilities: the first class's `classes.2da Str`–`Cha`, without racial
  adjustments; `StartingPackage` its `Package`.
- Alignment from a per-race table in the toolset, not a 2DA: dwarf lawful
  good; elf and half-elf chaotic good; gnome neutral good; half-orc and fey
  chaotic neutral; goblinoid neutral evil; aberration, monstrous and orc
  chaotic evil; others neutral.
- Hides: dragons `nw_it_creitemdra`, elementals `nw_it_creitemele`.
- `SoundSetFile` 24448 (no soundset.2da row: silent); `Tag` the first name;
  `x2_def_*` event scripts; `DecayTime` 5000, `PerceptionRange` 11;
  `WalkRate` the creaturespeed.2da row matching the appearance's `MOVERATE`.
- `Interruptable`, `NoPermDeath` and `Disarmable` hold uninitialized bytes
  (144, 95, 16).

- **Checked:** Aurora, `aurora_creature_wizard.rs`
  `creature_wizard_matches_aurora`. The construct hide was not captured.
- **Moonglow:** `crates/mg-module/src/blueprints.rs`.
- **Wiki:** missing.

### Familiar and companion fields are read only for classes that have them

`FamiliarType`/`FamiliarName` are read only with an arcane class whose
`MinAssociateLevel` isn't 255 (otherwise 0 and ""); `CompanionType`/
`CompanionName` likewise for divine classes. The level doesn't gate the
reading (a level-3 ranger's companion is read). `Domain1`/`Domain2` and
`School` on a `ClassList` entry are read for classes with `PickDomains`/
`PickSchool`; a cleric without them gets domains 0 and 1.

- **Checked:** engine, `engine_ee_fields.rs`.
- **Wiki:** the fields are documented; the class gating is not.

### A special ability's flags are one yes or no

A `SpecAbilityList` entry with any of the flags' three bits set (Ready,
Spontaneous, Unlimited) is a use the creature has; with none it is spent.
Unlimited does not make the uses unlimited: each entry is used up.

- **Checked:** engine, `engine_special_abilities.rs`.
- **Moonglow:** one switch, Ready, on a creature's Special Abilities
  page (three until 1.19.5).
- **Wiki:** not compared.

### Aurora's Spells page

Aurora's Creature Properties › Spells, watched for a cleric (level 1 and,
with domains Air and Animal, level 9), a cleric given Empower Spell, and a
sorcerer:

- **The list** is every spell of the class's column of `spells.2da`, all
  levels 0 to 9 whatever the class's level, with Prepared (Known for a
  class that knows its spells), Name, Spell Level and Casting Level.
  **Spell Level** (All Levels, Level 0 to 9) narrows it by the spell's
  own level.
- **Meta-Magic** lists None and the metamagic feats the creature has
  (Empower Spell, once the feat was ticked; None alone before); it is
  off for a class that knows its spells. With one chosen, each spell's
  Casting Level is its level raised by the metamagic (Empower: +2; Aura
  versus Alignment, level 8, shows 10), every spell is still listed
  (`spells.2da`'s `MetaMagic` column is not read: Animate Dead, which
  lacks Empower's bit, is there), and Prepared counts the spell with
  that metamagic: one Bless prepared so went in at level 3 and reads 0
  again with None chosen.
- **Spell Selection Summary** lists "Level 0" to "Level 9", each
  followed by its spells as "5 x Cure Minor Wounds", a metamagic one as
  "1 x Bless (Empower Spell)".
- **Domain spells** outside the cleric's column are not listed: with
  domains Air and Animal, no Call Lightning.
- **Escape** in a field of Creature Properties (the Tag, typed into)
  closes the window as Cancel does: what was typed is gone.

- **Checked:** Aurora, by hand on the oracle (2026-10-26), with the
  creatures of `spell-warnings/set4.mod`.
- **Moonglow:** the Spells page has the Meta-Magic list, the casting
  level beside the spell level with a metamagic chosen (a spell cast
  above level 9 can't be chosen: no list keeps it), counts by metamagic,
  and names a metamagic spell as the summary does; its levels show how
  many the class may have rather than Aurora's bare "Level 1". Escape in
  a field leaves the field; Escape with no field typed in closes the
  window keeping what was changed (Cancel sets it back).
- **Wiki:** not compared.

## Areas and tiles

### The tile grid

Tile (x, y) is `Tile_List[y × Width + x]`, row-major from the south-west;
its center is at (10x + 5, 10y + 5). `Tile_Orientation` o is o quarter
turns counter-clockwise: with corners [TL, TR, BR, BL] and edges [T, R, B,
L], one turn gives new[i] = old[(i + 1) mod 4]. A corner's absolute height
is the SET corner height + `Tile_Height`, and neighbours agree on it; the
floor is at `Tile_Height` × `Transition`.

- **Checked:** game data (161,000 shared corner and edge checks in 439
  areas, `tiles.rs` `shipped_tile_grids_are_consistent`); engine
  (`engine_terrain.rs`: a corner raised twice in Rural, Transition 5,
  stands at 10.00 m).
- **A tile's own height:** the engine stands each tile at its own
  `Tile_Height` × `Transition`, whatever its neighbors' heights, with
  its walkmesh: a flat Rural tile at -1, -3, 2, 19, 50, 255 and 1000
  steps had its ground at -5, -15, 10, 95, 250, 1275 and 5000 m, grass
  underfoot (engine, `engine_terrain.rs`
  `a_tile_s_own_height_stands_where_the_engine_puts_it`). The game's own
  areas reach 19; below 0 is not in them but loads. Tile Properties'
  Height (issue #29) sets it.
- **Seams the game ships:** of the install's 1,462 areas (102,182
  tiles), 75 pairs of neighbors disagree (69 cells). 66 are a group's
  own: ttu01's two-tile group (Tile0=299, Tile1=300) has Floor on its
  left and Rock on its right in both tiles, so they disagree with each
  other where they meet, and whatever the tile beside that corner has
  disagrees with one of them (Kingmaker, Hordes' chapter 1, Infinite
  Dungeons); tid01's and tni01's groups disagree inside about a
  crosser; trs02's `path` is on one tile only, 582 of group 12, and
  declared as no crosser, so nothing outside the group can meet it.
  Nine are an area's own, where the tileset has tiles that fit:
  Tyrants of the Moonsea's `moonseablockade` and `moonseabattle` (tss13)
  put the plain deck, tile 0, beside a group's gangplank, where tiles
  392 to 403 are that same deck model with a gangplank edge; Darkness
  over Daggerford's `c1ar2000_northco` (tno01) ends a sandbank at a
  cliff tile (2, 5) that has none, where 42 free tiles carry one. The
  game takes them as they are: they ship in the modules it plays (game
  data, `tiles.rs` `shipped_tile_grids_are_consistent`; not run in the
  engine here). Verify's `tile-seam` says the nine and not the 66
  (`mg verify` on those modules).
- **Moonglow:** `crates/mg-area/src/lib.rs`, `crates/mg-tiles`
  (`seams`, Verify's `tile-seam`).
- **Wiki:** missing (no page documents the ARE `Tile_*` fields).

### Door hooks, and the doors Aurora places itself

A door on a hook stands at tile center + Rz(90° × o)·(X, Y) + (0, 0,
`Tile_Height` × `Transition` + Z), with `Bearing` = radians(hook
Orientation + 90° × o), plus π when reversed. Aurora places a door itself
only on hooks with `Type` ≠ 0, using `doortypes.2da TemplateResRef` and
`Appearance` = Type; replacing a tile removes the doors on its typed hooks.

- **Checked:** game data (1,854 doors within 1e-5 m); Aurora,
  `aurora_terrain.rs` `group_doors_match_aurora`; engine,
  `engine_terrain.rs`.
- **Moonglow:** `crates/mg-area/src/terrain.rs` (`door_edits`).
- **Wiki:** "Adding Doors to a Tile" explains the offsets but not the
  rotation or the Type ≠ 0 rule.

### Custom tilesets' counts are not to be trusted

Custom tilesets in use on a persistent world carry `Doors=` values that
are no counts. Of 65 tilesets in one server's content, 9 had such tiles
(350 in all), beside tiles with true counts: `Doors=1869573190`,
`1953393015`, `1634169902`, which as bytes read `Floo`, `wint`, `.tga`:
whatever was in the memory of the editor that wrote them. One tileset
had a hole among its groups (`[GROUPS] Count=270`, no `[GROUP266]`). A
reader that loops up to a declared count never ends, and runs out of
memory if it notes each missing section. Read the `[TILE<n>DOOR<d>]`
sections that exist (numbered below the count), and leave a missing
group out.

- **Checked:** game data (65 tilesets served by a live server, so the
  game takes them; not run in the engine here); `mg-set`'s
  `counts_that_are_no_counts_cost_nothing`, `small_formats.rs`.
- **Moonglow:** `crates/mg-set/src/lib.rs` (`Sections`).
- **Wiki:** missing.

### A tileset with holes is read tile by tile

Old tilesets merged by hand from many can have holes: a `[TILEn]`
section the count calls for missing, a tile without `Model=`, a
terrain's, crosser's or rule's section missing. The game reads the
rest. A tile without its section or a model has no walkmesh, as a tile
whose model doesn't exist has none (`GetSurfaceMaterial` at its centre
reads what it reads for those), and the tiles after it keep their
numbers; a model named in capitals is the same model; missing terrain,
crosser and rule sections change nothing the server reads. (A
builder's tileset drew no tiles at all in Moonglow, which failed such a
file whole.)

A tileset whose lines end in a bare LF, not CRLF, is another matter:
with one in a hak the server never gets past "Loading Module" (the same
file with CRLF loads in a second). Every shipped tileset's lines end in
CRLF. Moonglow keeps a file's line ends and writes new ones with CRLF.
The server read a mix of LF and CRLF, including 600 bytes of LF lines
before a final CRLF line. It read 256 bytes after the last CRLF but
aborted with 257. In a separate check it read a line of 255 ASCII
characters and aborted at 256, with either line ending. On Linux the
test disables core dumps before starting these servers so the aborts
leave the installation untouched.

- **Checked:** engine (`engine_tileset_holes`: ttr01.set with holes cut
  in it, in a hak, and with its CRLF turned to LF); `small_formats.rs`
  (no shipped tileset has a hole or a bare LF).
- **Moonglow:** `crates/mg-set/src/lib.rs` (`Sections::items`,
  `Tile::is_hole`), the area's problems (`crates/mg-area/src/lib.rs`),
  the doctor's `set-hole` and `set-line-ends`.
- **Wiki:** missing.

### Aurora's terrain painting

- **Terrain brush:** sets one corner's terrain, keeping its height.
  Primary rules apply to all eight neighbours, diagonals included, by
  relative height: with base = min(h_placed, h_adj), the rule for (Placed,
  h_placed − base, Adjacent, h_adj − base) applies, and `Changed@k` sets
  the neighbour to base + k. Pairs more than a step apart match no rule,
  and rules don't chain. Only cells touching a changed corner, and the four
  around the painted one, get a new random tile (with new random lights).
  If any of them fits no tile, the stroke does nothing.
- **Raise/Lower:** one corner one step; the eight neighbours follow,
  recursively, so no two adjacent corners differ by more than a step
  (raising three times makes rings at 3, 2, 1); rules then apply as if the
  corner were painted at its new height. Lowering at 0 changes nothing but
  re-picks the tiles.
- **Crossers:** each cell is split by its diagonals into four quarters, one
  per edge; the crosser goes on the edge of every quarter the drag passes
  through, the first included. A click without moving puts it on the
  edge of the quarter clicked (refused, it changes nothing; Aurora's
  cursor, the quarter, is red there). It is laid edge by edge as the
  drag goes, each on what came before: an edge no tile fits is held and
  tried again with the next (a stream across a road fits only both
  sides at once, a bridge), one that fits neither with it nor alone is
  passed over, and the rest of the drag is laid (a road dragged into a
  wall stops at it; a corridor dragged through a room goes on beyond).
  A drag is refused only when none of it fits.
- **Eraser:** acts on the tile, not a corner, and does not paint the
  Default terrain: it clears the tile's crossers and re-picks it and its
  neighbours across the cleared edges; a tile that then fits nothing loses
  its other crossers, outward.
- **Groups:** Tile0 under the pointer; each right-click turns the group a
  quarter counter-clockwise about Tile0 (offset (c, r) → (−r, c), every
  tile the same orientation); placed at the height of the ground under
  Tile0 (its lowest corner), overwriting the terrain and re-picking the
  tiles around.

- **Checked:** Aurora, `aurora_terrain.rs` `painting_matches_aurora` (73
  scripted steps in four tilesets, five of them crosser clicks and six
  drags partly refused, and eight
  group placements); game data
  (770 group placements).
- **Moonglow:** `crates/mg-tiles/src/paint.rs`.
- **Wiki:** the Tilesets page says only that the toolset "will perform a
  check on adjacent tiles". "SET File Format" says primary rules are "not
  used in practice… set Count=0": 23 base tilesets use them, up to 192
  rules. BioWare's ITP document says the Eraser paints the Default
  terrain; it doesn't.

### Aurora's Tile Properties: the model's lights and loops

Tile Properties always shows its seven controls, and enables those the
tile's model has: Main Light 1 and 2 where it has a light node
`<model>ml1`/`ml2`, Source Light 1 and 2 where it has a node
`<model>sl1`/`sl2`, Animation Loop 1 to 3 where it has an animation
`animloop01` to `03`. The others are greyed out: a swatch drawn blank,
not in its stored color, and a checkbox unchecked even where the file has
1. The tileset's `MainLight1`..`AnimLoop3` flags can't be what it reads:
the game's sets flag all seven on every tile. With several tiles selected
(a dragged box), a control is enabled where any of them has it. Its
title bar's ✕ discards a change without asking; OK applies it.

- **Checked:** Aurora on the oracle, by hand: a tin01 area with tiles 18
  (`tin01_d11_01`: ml1 only), 0 (ml1, ml2, sl1, sl2), 134 (ml1, ml2,
  loops 1 to 3) and 45 (ml1, ml2, loops 1 and 2), each tile's Tile
  Properties, then 18 with 0 and 0 with 134 together (October 2026).
- **Moonglow:** `mg_area::TileFeatures`, `crates/mg-ui/src/tile_select.rs`
  (which asks before its ✕ discards, a builder's ask).
- **Wiki:** "Model Special Nodes" names the `ml`/`sl` nodes; that the
  toolset greys out the controls follows BioWare's ARE document.

### Resize Area and Rotate Area

Resize keeps the south-west corner. New corners copy the nearest old
corner and new edges the nearest old edge across; new tiles are random
among those that fit (edge tiles are not copied as tiles). Shrinking
replaces what is left of groups cut by the new edge with terrain tiles and
removes their doors. Rotate (counter-clockwise, an area H tiles high): tile
(x, y) → (H − 1 − y, x), orientation + 1; a point (x, y) → (10H − y, x);
door bearings + 90°, wrapped into [−π, π).

- **Checked:** Aurora, `aurora_terrain.rs` `resize_and_rotate_match_aurora`.
- **Moonglow:** `crates/mg-area/src/reshape.rs`.
- **Wiki:** "Area Editor" says enlarging "will copy the same tiles that
  were on those edge areas"; it doesn't. Rotate is not documented.

### What the Area Wizard writes

- **Terrain:** corners get the SET's `Default`, the outer ring `Border`,
  and the corners within half a cell of the center `Floor` (one for even
  sizes, 2×2 for odd), all at height 0; random tiles that fit. If none
  fits, Aurora raises an access violation (Lizardfolk Interior at 5×5
  always does).
- **Names:** resref = the name's letters, digits and `_`, lowercased, at
  most 16 ("Area 001" → `area001`); tag the same with case kept, at most
  32.
- **Lighting and weather:** the areag.ini `EnvScheme` row of
  environment.2da: `LIGHT_*` → `Sun*`, `DARK_*` → `Moon*` (ambient,
  diffuse, fog color, fog amount, shadows), `DAYNIGHT` → `DayNightCycle`/
  `IsNight`, `ShadowOpacity` = round(`SHADOW_ALPHA` × 100), `RAIN`/`SNOW`/
  `LIGHTNING`/`WIND` → `ChanceRain`/`ChanceSnow`/`ChanceLightning`/
  `WindPower`; `FogClipDist` 45.0, `SkyBox` 0. Each tile's
  `Tile_MainLight1`/`2` and `Tile_SrcLight1` is a random pick from
  `MAIN1_COLOR1-4`, `MAIN2_COLOR1-4` and `SECONDARY_COLOR1-4`;
  `Tile_SrcLight2` equals `Tile_SrcLight1`.
- **Module:** the first area becomes `Mod_Entry_Area`, entered at its
  center facing north.

- **Checked:** Aurora, `aurora_new.rs` `new_modules_and_areas_match_aurora`
  (over 40 areas across all 33 tilesets); engine, `engine_new_module.rs`.
- **Moonglow:** `crates/mg-module/src/new.rs`, `crates/mg-tiles/src/lib.rs`.
- **Wiki:** the environment.2da page lists the columns without
  descriptions; the mapping, the Floor patch and the crash are missing.

### A lighting scheme chosen for an area

Area Properties › Visual's scheme list, on an existing area, writes what
the Area Wizard writes from the row (above), and more:

- **Fog and sky set back:** `FogClipDist` becomes 45.0 and `SkyBox` 0
  whatever they were (77.0 and 3 in the probe); the other fields of the
  area are kept.
- **Every tile's lights picked anew:** each tile's `Tile_MainLight1`/`2`
  and `Tile_SrcLight1` from the row's colors at random, `Tile_SrcLight2`
  equal to `Tile_SrcLight1` (all 16 of the probe's, set to 31, changed;
  nothing else of a tile). The page says so: choosing a scheme loses
  "custom tile lighting".
- **`Version`** counts up, as whenever Aurora saves an area.

- **Checked:** Aurora, `aurora_lighting_scheme.rs` (Interior Evil, row 16,
  on a 4×4 Rural area whose tiles were lit 31).
- **Moonglow:** `Scheme::applied_fields` and `tile_fields` in
  `crates/mg-module/src/new.rs`; Area Properties, Copy This Page to
  Every Area and `mg areas --lighting-scheme` use them.
- **Wiki:** not described.

### ARE colors and tile lights, stored and read

The ARE color fields (`Sun/Moon` `AmbientColor`, `DiffuseColor`,
`FogColor`) are DWORD `0x00BBGGRR`; `GetAreaLightColor` and `GetFogColor`
return `0xRRGGBB`. `Tile_SrcLight1/2` stores the
`TILE_SOURCE_LIGHT_COLOR_*` constant + 1, 0 meaning off, so
`GetTileSourceLight*Color` returns the stored value − 1 (a stored 0 reads
255); `Tile_MainLight*` stores the constant as is.

- **Checked:** engine, `engine_new_module.rs` `new_module_runs_in_the_engine`
  (every tileset).
- **Wiki:** missing (no ARE field page; the source-light offset is not in
  the Lexicon).

### Fog

Fog ends at `FogClipDist`. Its start in meters is the smaller of
`camera distance + 10 − FogAmount` and `FogClipDist − 1`. Use the
distance from the player that `SetCameraFacing` takes. With a 45 m
clip and Fog Amount 12, fog starts at 18 m at the entry distance of
20 m and at 3.5 m when the camera moves to 5.5 m. The pitch and skybox
do not change either distance. These measurements concern fog alone.

The same rule applies to the sun by day and the moon at night. Fog
remains on at amount 0. If the amount exceeds camera distance plus 10,
the fog starts behind the camera. The fog color is the stored color,
in gamma space.

- **Checked:** game client, `client_render.rs` `fog_uniforms_match_the_client`
  (the camera as a player enters) and `night_fog.rs`
  `fog_start_follows_the_camera` (cameras from 5.5 to 25 m, the start moving
  back past 20 m as before it, pitch 45 and
  84, amounts 0 to 30, day and night), the shader's uniforms read back by
  a debug copy of the game's own shader include in a scratch `override`;
  `night_fog_matches_the_client` compares the pictures (The Domains of
  Dread's Shard at night with a clip distance of 22, and a rural area).
- **Moonglow:** `crates/mg-area/src/scene.rs` (`fog_from`, `View::camera`).
- **Wiki:** no formula. "Area Lighting" and "Render Distance with Fog and
  Skyboxes" say a skybox extends the fog clip distance; the fog end stays
  at `FogClipDist` (the draw distance was not measured).

POST HOC: this agreement was read after the fact, from a run that was not designed
to test the fog. That run is the first day run of the tile bucket test (see "Stock
tiles' buckets in an area, by day"). Its kept picture was compared with Moonglow
drawn with the area's fog on: black fog from 30 m to `FogClipDist` 45, at an amount
of 0, from the script's 20 m camera. The client's brightness over Moonglow's was
1.006, 1.002, 1.035 and 1.014 on the four tiles read. Their fitted gains were 0.97
to 1.00. Without the fog, the two tiles in the far row had been at about 0.56.
Nothing was designed to confirm here, but it agrees with the formula above, fogged
by planar view depth as Moonglow fogs (2026-12-02).

### The skybox's height and a script's camera

The client stands the skybox and its horizon fade (`skyfade1`, in the
fog's color) on the ground where its camera looks, the player's feet,
around the eye: a rural field raised whole by a level (every tile's
`Tile_Height` 1, the player 5 m up) gives the client the same picture as
the field at 0 to the pixel (0.006 to 0.3 of 255), its sky and fade
included. Moonglow's sky stood at height 0 whatever the ground, so over
the raised field (and in a builder's area, where the
player stands at 5 m) the fade's band showed 5 m too low: Moonglow
Client's "sky under fog" tint of 6 to 16 at pitch 65. With the sky on
the ground where the camera looks, every region of the picture is
within 1 of 255 of the client's under a red fog at amounts 0 and 80,
cameras at 10 and 20 m, raised or not. The fog itself needed nothing:
the fog's start and the sky's fade color were right. Against Moonglow
Client's retail pictures of that area (session e10fog2, read locally),
the sky's rows came within 3 of retail's once it stood on the player's
ground (green and blue of the `sky` region 6.4 off before, 2.0 after);
what is left (red 7 to 9 low) is the ground's far edge, which lies
lower in retail's picture: it follows where the player stands (6 m
further north brings the region within 1.5 to 4) and the camera's
focus, not the fog.

A script's `SetCameraFacing(90, distance, 65)` (given a second after
entry) is drawn from exactly that distance and pitch with a vertical
field of view of 45 degrees about a point 1.25 m over the feet: fitted
with all three free, the ground matched to 0.2 to 0.3 of 255 at 10 and
20 m. Read since for every camera ("The client's camera, read", below).

The 1.25 m is the elf's: the client tests' player is the first of the
game's own characters (`aluviandarkstar.bic`, an elf woman by its `Race`
and `Appearance_Type`). It was fitted at 20 m and 50 degrees in camera
mode 1 (the entry view; 18 places, 1.254, standard deviation 0.003), and
is taken, not fitted, at other distances, pitches and modes. Moonglow
Client read other races in the game: human 1.45 to 1.50 m top down and
1.95 to 2.0 in the chase camera, dwarf 1.00 and 1.50 (within 0.6 px),
half-orc 1.70 and 2.19 (within 3.8 px). Top down, `appearance.2da`'s
`HEIGHT` less 0.5 agrees with the four (elf 1.75, human 2, dwarf 1.5,
half-orc 2.25, the half-orc within 0.05); read since to be the rule
("The client's camera, read", below).

- **Checked:** game client, `client_render.rs`
  `sky_under_fog_matches_the_client` (`client_render/sky_fog.rs`,
  89.8193.37, 2026-11-28).
- **Moonglow:** `mg_area::View::ground` (the area view gives the
  orbit's target height), the scene's sky instances, and
  `mg_render::renderer::sky_place`;
  `areas.rs` `the_sky_stands_on_the_ground_the_camera_looks_at`.
- **Wiki:** not described.

### The client's camera, read

The client draws a script's `SetCameraFacing(facing, distance, pitch)`
at that distance and pitch within the camera limits, with a vertical
field of view of 45 degrees, about a point the player's `appearance.2da` `HEIGHT` less
0.5 m over its feet (camera mode 1, top down). Its own camera as the
player enters is 20 m at 50 degrees. Read in one batch of 11 client
starts on a flat city square, each card judged by the middles of colored
squares (on the ground and 2 m up) against candidate cameras named in
advance, every candidate's middles painted from the scene's own
triangles; the cards, markers and limits were hashed before the first
start:

| Card | The script's camera | Read | Worst marker |
|---|---|---|---|
| Entry view | (90, 12, 45) at once, not taken | 20 m, 50, 45 degrees | 0.64 px (the old 19 m at 48: 11.1) |
| Turned | (0, 12, 45) a second after entry | exact | 0.58 px (11 m at 44 and 48: 8.9) |
| Close | (90, 3, 80) | exact | 0.08 px (0.92 of the distance: 19.6) |
| Steep | (90, 5.5, 84) | exact | 0.10 px |
| Far | (90, 25, 10) | exact | 0.04 px |
| Focus | (90, 6, 60), the player's appearance set by script | elf 1.25, dwarf 1.00, human 1.50, half-orc 1.75 m | the fit and two rulers beside the player agree to 0.01 m |
| `HEIGHT` alone | an elf row copied with `HEIGHT` 2.75 | 2.25 m | as above |

The focus follows the appearance the player has (set by
`SetCreatureAppearanceType` at entry), read from its `HEIGHT` column,
not from its race. The entry view, read first and last, agreed to
0.00 px. The client tests' earlier camera (48 degrees, 19 m at 50, 11 m
at 44, a script's camera at 0.92 of its distance and a degree less
pitch) was fitted with the wider field of view; it is refuted at every
card. The chase modes (0 and 2) were not read.

- **Checked:** game client, `client_render.rs` `camera_refs_batch`
  (`client_render/camera_refs.rs`, 8193.37-17, 2026-12-12; its first
  start, judged before markers covered by the area's trees were left
  out, was undecided and is kept as a lead).
- **Moonglow:** `mg_render::Camera::GAME_FOV`, `GAME_ENTRY`,
  `GAME_SCRIPTED_12_45` and `GAME_FOCUS` (the elf's: no view of
  Moonglow's has a player); `client_render.rs` retains
  `FITTED_48_*` for controls and for reproducing the earlier searches.
- **Wiki:** not described.

#### The measured view on the earlier pictures

On December 19, 2026 we redrew each scene below twice against the same
client picture. Only the test camera changed. The figures give the
range of mean absolute RGB errors per channel, out of 255. We used
`client_render::picture_difference`'s rectangle, from 10% to 90% of the
width and 10% to 70% of the height, to leave out the game's controls.
A scene can have several drawings, for example with both shader settings.

| Client test | Drawings | Earlier fit | Measured view |
|---|---:|---:|---:|
| `heed_armourer_look`, entry and three turns | 8 | 10.52–15.03 | 0.11–2.58 |
| `heed_interior_look`, four lighting setups | 8 | 6.65–18.73 | 0.78–1.28 |
| `local_z_particles_lie_as_the_client_lays_them` | 1 | 7.36 | 0.30 |
| `surfaces_in_the_client`, unmarked | 3 | 16.83–17.71 | 9.45–10.50 |
| `shadows_look`, seven scenes | 35 | 15.14–17.16 | 1.65–4.58 |
| `shadows_on_see_through`, tree and water | 6 | 16.43–18.07 | 7.26–8.64 |
| `soft_particles_in_the_client`, look | 2 | 7.29–7.34 | 0.28–0.32 |

All 63 drawings got closer over that rectangle. The picture and region
limits stayed the same. Individual samples can move the other way. Over
the last eight rows where a particle meets the floor, the mean error with
the fade went from 2.2 to 1.7 for Normal, stayed at 0.3 for Punch-Through
and rose from 3.0 to 4.2 for Lighten. Without the fade, Lighten gave
10.2 with either camera.

#### Stock scenes at entry and after a turn

On the same day we recorded each of these client views once and used
it for both redraws. A command issued at entry left the initial camera
in place. A delayed one set the view to the distance and pitch in the
script. The test character's focus was 1.25 m above its feet.

| Client test | Drawings | Earlier fit | Measured view |
|---|---:|---:|---:|
| `reference_scenes_match_the_client` | 4 | 5.05–5.91 | 0.29–0.34 |
| `creatures_look` | 2 | 8.47 | 0.52 |
| `items_look` | 2 | 50.57 | 4.18 |
| `heads_look` | 5 | 18.33–18.49 | 1.16–1.25 |
| `upright_particles_look` | 5 | 5.11–5.88 | 0.17–0.28 |
| `panels_look` | 2 | 0.06 | 0.04 |
| `placeables_look` | 2 | 8.39 | 3.49 |
| `cutouts_look` | 2 | 7.45 | 0.28 |
| `visual_transforms_look` | 2 | 8.60 | 3.65 |
| `area_env_map_look` | 8 | 11.71–15.74 | 10.85–12.09 |
| `grass_and_sky_look` | 2 | 14.71 | 6.24 |
| `grass_overrides_look` | 2 | 17.72–18.72 | 11.30–12.53 |
| `area_lighting_look` | 6 | 2.50–11.42 | 0.83–11.18 |
| `shrine_pool_look` | 2 | 8.64–8.65 | 3.75–3.76 |
| `sky_under_the_game_s_farthest_camera_look` | 4 | 5.49–8.45 | 0.23–6.30 |

All 50 central errors decreased. Both reference scenes still pass the
same color limits, and each now has to beat a redraw with the old fit.
The two heads with models are still distinct (their difference went
from 1.69 to 1.68). The upright particles still face the viewer, with
the plain one now 103 to 104 pixels wide in place of 102. The narrower
field of view culled two of the panel scene's 57 meshes. The separate
`particles_look` capture has no Moonglow comparison by default.

The table isolates the camera. Looking at the grass pictures also
showed a separate fault in `grass_and_sky_look`. Its redraw omitted
the grass and the armoire the script creates. With those restored the
error at entry went from 14.71 to 10.67 with Shaders off and 11.88
with them on. With `MG_CLOSE=1` (3 m, 80 degrees) it went from 67.21
to 8.23 and 7.76. We checked both sets of pictures and added a check
that the scene actually contains grass.

The sky test also measures the ground and sky separately. The best
ground matches with the measured field of view landed at exactly the
two scripted views, so the test can now use those settings directly.
At 25 m and 1 degree the ground error fell from 8.53 to 0.22 and the
sky error from 0.34 to 0.27. At 25 m and 60 degrees the ground error
fell from 8.87 to 1.99, but the sky error **rose from 7.91 to 9.15**
over 221,566 pixels. Both shader settings gave the same sky readings.
The two extra views at 150 m have no client equivalent.

#### The camera limits and timing

The default distance limit matters for a long view. We ran
`part_emitters_torch_light` with the same 19 colored markers at three
distances, looking north at a pitch of 10 degrees. The client's
markers at 30 m landed on the same pixels as at 25 m. At 24 m they
moved by a mean of 6.16 pixels. Drawing the 30 m request at 25 m
brought the mean distance between corresponding markers down from
19.22 to 0.22 pixels. All 30 drawings of the scene came closer to
the client's. Their mean error fell from 17.37 to 7.02 per channel.

`reading_tile_border` sets its own limit of 200 m with
`SetCameraLimits`. The game took the requested 40 m view. Giving that
test the default limit raised the error from 7.68 to 24.02. The sky
test's two extra 150 m views belong to Moonglow alone and keep their
full distance.

#### Further comparisons on still pictures

We drew 98 more tests on December 19, 2026, using the same client
pictures for the earlier fit and the measured camera. Of the 616
drawings, 610 came closer, five moved farther away and one was
unchanged. The ranges below use the same central rectangle and units
as the earlier comparisons. A program that paints a diagnostic color
can make a large difference from ordinary shading. We kept those
pictures in the count.

| Client test | Drawings | Earlier fit | Measured view |
|---|---:|---:|---:|
| `batch10_casting_lights` | 3 | 10.46–10.62 | 0.48–0.90 |
| `batch10_held_skin` | 2 | 24.72 | 5.40 |
| `batch10_own_part_skin` | 2 | 9.25 | 0.84 |
| `batch10_plane_world` | 3 | 6.44–6.48 | 0.34–0.41 |
| `batch10_see_through_confirmed` | 2 | 14.35–14.37 | 1.74–1.75 |
| `batch10_soft_kinds_in_a_model` | 2 | 14.83–14.84 | 1.74–1.76 |
| `batch10_static_against_soft` | 2 | 14.90–14.94 | 1.72–1.89 |
| `batch10_two_lamps` | 3 | 7.56–7.69 | 0.15–0.46 |
| `batch8d_bucket_across_models` | 2 | 15.66–15.71 | 1.95–2.02 |
| `batch8d_particle_size` | 1 | 8.88 | 0.34 |
| `batch8d_phenotype_15_parts` | 2 | 23.79 | 10.72 |
| `batch8d_see_through_two_models` | 2 | 14.49–14.50 | 1.80–1.82 |
| `batch8d_soft_foot` | 4 | 7.47–7.53 | 0.24–0.46 |
| `batch8d_soft_foot_depths` | 8 | 7.32–7.83 | 0.05–0.81 |
| `batch8d_soft_foot_offsets` | 4 | 7.74–7.76 | 0.55–0.81 |
| `reading_additive_blending` | 4 | 7.23–7.28 | 0.26–0.28 |
| `reading_emitters_from_above` | 2 | 22.58–23.71 | 14.32–15.70 |
| `reading_grass_placement` | 4 | 39.00–80.60 | 30.51–77.72 |
| `reading_shadows_of_doors_items_and_heights` | 2 | 19.31–20.39 | 10.64–12.01 |
| `reading_visual_transform_without_scope_0` | 2 | 7.07 | 0.27 |
| `reading_wings_without_bones` | 2 | 8.99 | 0.54 |
| `reading_far_water_by_part` | 10 | 13.71–24.24 | 5.83–16.45 |
| `reading_framebuffer_copy_over_water` | 2 | 15.90–16.07 | 7.68–8.01 |
| `reading_low_sun_building` | 10 | 11.11–13.93 | 4.61–4.82 |
| `reading_ribbon_pieces_and_order` | 2 | 8.41 | 2.13 |
| `reading_see_through_crossing` | 2 | 8.19 | 0.34 |
| `reading_sky_fade` | 14 | 9.67–67.97 | 1.62–67.20 |
| `reading_tangents` | 2 | 7.45–9.17 | 0.35–2.57 |
| `reading_tangents_flat_in_uv` | 2 | 7.26–8.31 | 0.30–1.53 |
| `batch6_bioware_dxt1` | 2 | 9.49 | 1.94 |
| `batch6_bioware_dxt1_one_bit` | 2 | 14.30 | 0.50 |
| `batch6_cut_out_lighter` | 9 | 0.45–210.13 | 0.02–208.83 |
| `batch6_grass_material` | 14 | 17.31–107.85 | 11.67–102.25 |
| `batch6_include_splicing` | 2 | 8.05–9.93 | 0.82–3.12 |
| `batch6_item_env_map_own_model` | 2 | 18.75–21.02 | 1.27–4.54 |
| `batch6_lamp_shadow_levels` | 60 | 4.56–17.48 | 0.11–1.06 |
| `batch6_light_shadow_casters` | 5 | 9.10–18.21 | 5.72–17.32 |
| `batch6_light_shadow_ring` | 10 | 1.13–7.84 | 0.76–1.25 |
| `batch6_player_light_shadows` | 16 | 0.72–15.17 | 0.10–3.11 |
| `batch6_procedure_on_dds` | 2 | 9.94 | 0.62 |
| `batch6_replaced_textures` | 2 | 13.30 | 4.01 |
| `batch6_ribbon_sizes` | 8 | 10.07–22.58 | 4.13–17.72 |
| `batch6_supermodel_chain` | 2 | 8.92 | 0.33 |
| `batch6_tga16_texture` | 2 | 11.29–25.22 | 1.56–18.73 |
| `procedure_dds_beside_tga` | 4 | 9.11–9.12 | 0.51–0.52 |
| `batch7_low_sun_city_tiles` | 68 | 10.72–14.89 | 2.07–6.25 |
| `batch7_wall_sides` | 2 | 13.33 | 3.60 |
| `batch9_see_through_statics` | 2 | 14.61–14.62 | 1.78–1.80 |
| `batch9_soft_edge_levels` | 2 | 20.27–20.28 | 1.52 |
| `batch9_static_alpha_mean` | 2 | 14.81–14.82 | 1.70–1.71 |
| `batch9_static_alpha_mean_checks` | 2 | 14.29–14.30 | 1.73–1.75 |
| `batch9_static_alpha_mean_in_a_model` | 2 | 14.20–14.21 | 1.70–1.73 |
| `batch9_static_order` | 2 | 14.57–14.58 | 1.81–1.83 |
| `batch9_static_tile_alpha_mean` | 2 | 11.94–11.95 | 3.23–3.25 |
| `batch9_static_tiles` | 2 | 14.68–14.69 | 1.82–1.84 |
| `chrome1_helmet_reflection_look` | 18 | 0.38–20.21 | 0.03–2.49 |
| `chrome1_reflection_look` | 18 | 1.34–18.58 | 0.11–1.62 |
| `the_player_s_light_lights_a_dark_scene` | 7 | 0.01–31.79 | 0.01–32.85 |
| `reading_copy_order` | 2 | 19.49–19.50 | 12.16–12.23 |
| `reading_custom_skeleton_body` | 2 | 8.95–9.01 | 0.47–0.58 |
| `part_emitters_look` | 24 | 2.86–59.52 | 0.22–59.23 |
| `part_textures_look` | 34 | 19.70–38.57 | 2.58–24.27 |
| `part_textures_renamed_look` | 2 | 25.95–25.99 | 11.86–12.19 |
| `program_choice_in_the_client` | 1 | 63.40 | 61.70 |
| `reading_custom_cloak_base_item` | 2 | 8.90 | 0.37 |
| `reading_dropped_cloak_shine` | 2 | 9.06 | 0.54 |
| `reading_exact_tile_seams` | 2 | 22.66–23.18 | 17.72–18.17 |
| `reading_facelift_cliffs` | 2 | 28.31 | 25.88 |
| `reading_git_sun_direction` | 6 | 10.40–17.12 | 2.37–2.65 |
| `reading_grass_on_placeables` | 2 | 19.30–20.23 | 11.49–12.62 |
| `reading_grass_tufts` | 2 | 39.00–49.40 | 30.51–40.64 |
| `reading_low_sun_shadow_length` | 6 | 15.48–20.50 | 9.18–11.65 |
| `reading_placeable_without_its_state_s_animation` | 2 | 9.03 | 0.51 |
| `reading_shore` | 2 | 18.00–18.79 | 9.33–10.30 |
| `reading_tile_border` | 2 | 13.24 | 7.68 |
| `reading_tile_heights` | 6 | 25.68–95.32 | 9.22–92.00 |
| `reading_tile_replacement_texture` | 8 | 19.88–20.89 | 8.29–9.69 |
| `script_uniforms_in_the_client` | 1 | 12.97 | 0.35 |
| `high_shadows_beside_the_client` | 36 | 9.14–58.92 | 0.10–50.38 |
| `reading_shift_height` | 2 | 13.78 | 3.82 |
| `reading_punch_cut` | 2 | 19.06–20.12 | 10.21–11.55 |
| `reading_soft_depth` | 2 | 19.75–20.68 | 10.64–11.62 |
| `torch_arm_held_as_the_client_holds_it` | 8 | 14.09–14.81 | 1.34–2.26 |
| `custom_shader_uvs_look` | 2 | 11.16–15.79 | 0.25–5.37 |
| `reading_chunk_size` | 2 | 8.74 | 0.33–0.34 |
| `reading_item_env_map` | 2 | 18.61–20.31 | 0.38–3.18 |
| `reading_item_part_scopes` | 2 | 19.63–19.64 | 1.86 |
| `reading_missing_helmet_model` | 2 | 14.89 | 4.59 |
| `reading_motion_blur_rule` | 2 | 13.44 | 13.26 |
| `reading_part_scopes` | 2 | 14.68 | 6.10 |
| `reading_particle_spin_and_order` | 2 | 3.01 | 1.41 |
| `reading_particle_turn_and_birth` | 2 | 4.24 | 2.55 |
| `reading_see_through_cut_out` | 2 | 8.38–8.39 | 0.30–0.31 |
| `reading_static_placeable_emitters` | 2 | 7.10 | 0.59 |
| `torch_arm_look` | 12 | 14.33–15.21 | 0.90–2.99 |
| `night_fog_matches_the_client` | 14 | 1.75–3.47 | 0.14–3.29 |
| `tdod_custom_shaders_look` | 5 | 6.79–10.13 | 0.27–6.97 |
| `part_emitters_torch_light` | 30 | 7.13–22.95 | 0.12–17.64 |

The five increases and the tie occurred in three tests.

* `reading_sky_fade` on the global setting went from 67.16 to 67.20
  with Moonglow's shaders and from 24.74 to 25.68 with the game's.
* `batch6_cut_out_lighter` on the black control went from 44.08 to
  45.42 with Moonglow's shader.
* `the_player_s_light_lights_a_dark_scene` on the light count pictures
  went from 27.94 to 28.55 at `a7c` and 31.79 to 32.85 at `a80` with
  Moonglow's shader. At `a7c` the game's shader gave 0.0124 both times.

In all five pictures that moved farther away, the client used
a diagnostic shader. The sky test paints the global color over
the sky and the horizon band. Moonglow draws the band with its
own fade on both settings. The cutout test paints black at the
original opacity and the light test paints the number of lights
in red. With the game's shaders off, Moonglow draws the room
normally. Color differences in these pictures include both the
change of view and what the shaders were asked to paint.

Three tests read values from the pictures. In `batch7_bucket_order`
the plain static placeable with the see-through mesh first gave
`NO_DISCARD 0` on 100% of the pixels read, up from 99%. All the same
programs and flags won. `fog_start_follows_the_camera` and
`reading_git_sun_uniform` gave the same reported distances and
directions.

For `moonglow_light_shadows` we drew 15 scenes with each shader setting
against the corresponding `reading_light_shadows` pictures. All 30
came closer. Their mean error fell from 4.76 to 0.56.

#### Where the client put the creatures

The client separates creatures placed too close together. In
`part_textures_tdod_look` it could also finish loading after the
one-second camera command. We sent the command at 20 seconds,
recorded the player's position and every creature's position and
facing at 24.5 seconds and signaled readiness at 25 seconds. The
capture followed the usual three-second wait.

The first two redraws use the module's positions. The third uses
the positions recorded in the game. Each cell gives mean error
with Shaders off and then on, against the same client picture.

| Group | Moved | Earlier fit | Measured view | Measured view and positions |
|---|---:|---:|---:|---:|
| 1 | 0 of 4 | 24.81, 22.26 | 6.23, 1.92 | 6.23, 1.92 |
| 2 | 4 of 5 | 29.12, 26.53 | 13.49, 10.07 | 6.61, 2.25 |
| 3 | 5 of 6 | 27.26, 26.30 | 16.05, 13.73 | 8.47, 3.53 |

A stored picture now has a record of the camera, times, positions
and a digest of its pixels. The test checks the whole record before
replacing the earlier picture. It refuses incomplete records and
records that belong to another picture. An old picture without a
record carries a warning about the unverified camera. We excluded
such pictures here.

We drew all three groups again from the client logs and again
from the records beside the pictures. Each replay reproduced the
corresponding redraws byte for byte.


#### Timed pictures

The effect tests give the camera command one second after entry,
including the command for 12 m at 45 degrees. The game takes that
view. When the script issues the same command immediately on entry,
the game keeps its 20 m view at 50 degrees. We check the command
and the projection together.

We recorded the time halfway through each screenshot. A replay
reads those times and the same client pictures, including the
separate still where a test takes one. It refuses missing frames
and inconsistent times. We replayed the recordings twice.

For each test we give the number of client pictures, the number
of comparisons and the mean error in the same central rectangle
as for still pictures. We compared each drawing to the same set
of client frames with each camera. We used its corresponding
frame where the test pairs them. The other comparisons cover the
whole sequence, so several can use one drawing. The final columns
count the comparisons where the measured view moved closer to the
client or farther away. A dash means the test read the client's
pictures alone. These figures include differences in animation
phase, effects and lighting.

| Test | Pictures | Comparisons | Earlier | Measured | Closer | Farther |
|---|---:|---:|---:|---:|---:|---:|
| `reading_effect_columns_and_places` | 13 | 26 | 13.02 | 2.38 | 26 | 0 |
| `reading_effect_hooks_and_particles` | 6 | 24 | 21.50 | 8.73 | 24 | 0 |
| `reading_effect_model_pairs` | 70 | 280 | 11.46 | 0.41 | 280 | 0 |
| `reading_effect_particles_and_instants` | 18 | 36 | 17.78 | 8.76 | 36 | 0 |
| `reading_effect_sizes` | 2 | 4 | 12.40 | 1.74 | 4 | 0 |
| `reading_effects_fired_at_places` | 18 | 36 | 11.18 | 0.13 | 36 | 0 |
| `reading_fired_effect_clock` | 60 | 240 | 11.64 | 0.73 | 240 | 0 |
| `reading_instant_effects` | 10 | 60 | 14.67 | 5.39 | 60 | 0 |
| `reading_kept_particle_flags` | 24 | 48 | 21.75 | 5.81 | 48 | 0 |
| `reading_visual_effects_on_hooks` | 4 | 8 | 26.17 | 5.43 | 8 | 0 |
| `reading_chunk_spin` | 4 | 8 | 9.37 | 1.33 | 8 | 0 |
| `reading_rippling_glow` | 4 | 8 | 20.45 | 13.55 | 8 | 0 |
| `reading_static_placeable_default_animation` | 6 | 12 | 2.12 | 0.69 | 12 | 0 |
| `batch7_fountain_phase` | 3 | 9 | 15.04 | 9.90 | 9 | 0 |
| `batch8d_item_without_model` | 4 | 0 | — | — | — | — |

Across the 799 comparisons the mean fell from 13.12 to 2.19.
The measured view came closer in every comparison. These are
several comparisons of the same frames, including adjacent
pictures in an animation.


#### Where to point at a transition

For each test we ran the client with the earlier and the measured
projection. We kept the same vertical sweep. Only the horizontal
coordinate of a move or click could change. The runs column counts
launches per projection. In each pair we checked which outlines
appeared on hover and with Tab held, and where applicable which
clicks moved the player or took a transition.

| Test | Runs | Points | Moved | Most pixels | Changed outcomes |
|---|---:|---:|---:|---:|---:|
| `transition_outlines_before_and_after_the_fix` | 5 | 3 | 2 | 1 | 0 |
| `transition_outlines_by_field` | 1 | 6 | 6 | 8 | 0 |
| `transition_outlines_by_height` | 1 | 5 | 4 | 6 | 0 |
| `transition_outlines_by_size_off_the_ground` | 1 | 3 | 3 | 7 | 0 |
| `transition_outlines_by_z_position` | 1 | 4 | 4 | 5 | 0 |
| `transition_outlines_control` | 1 | 4 | 4 | 9 | 0 |
| `transition_outlines_fix_clicked_and_raised_by_position` | 2 | 4 | 4 | 5 | 0 |
| `transition_outlines_height_tolerance` | 1 | 6 | 6 | 8 | 0 |
| `transition_outlines_with_a_lone_corner` | 6 | 10 | 4 | 6 | 0 |
| `transitions_not_drawn_clicked_and_crossed` | 6 | 6 | 0 | 0 | 0 |

The horizontal coordinate changed for 37 of the 51
points, by at most 9 pixels. All
outcomes agreed over 25 launches per projection.

#### Repeated frames in a light test

In `batch4::reading_custom_light_flicker` a red torch lights two
patches of floor. The western light is static. The eastern one can
flicker. In the first run the eight screenshots spanned 4.46 s but
showed only three different pictures. Five in a row were identical.
The range of red on the eastern patch was 3.16 out of 255, below
the required 4. Changing the camera used to draw the comparison
cannot change these readings. Both come from the running game.

We asked the game for 120 frames per second with vertical sync off.
Even with the game presenting over 120 pictures a second, five runs
gave only 2, 5, 2, 5 and 2 different screenshots out of eight. Taking
a picture first to prime the capture left repeats too. One of those
runs still failed at 3.41.

We now wait 400 ms between attempts and take the first eight
pictures whose bottom fifth differs from all those kept. That strip
contains the moving compass and excludes both patches of floor.
The test stops after 40 attempts and fails if it has fewer than
eight. It never consults the readings to pick a picture. Replays
keep the original pictures, repeats and all.

In five runs and a control with two steady lights, 48 of 80 pictures
qualified. The 32 rejected pictures were exact repeats. In the five
runs the western ranges were 0.051 to 0.094 and the eastern ones
were 8.364, 4.275, 8.446, 8.510 and 5.544. In the control both ranges were zero.
It failed the flicker test as intended. Replaying all 18 recorded
sets reproduced their readings and results, including the failures.

Five more runs with the final test and no presentation monitor
took 74 attempts for 40 pictures. The eastern ranges were
6.097, 4.997, 5.318, 7.680 and 7.320. Each replay reproduced the times and readings.

### Point lights

For a light color c (MDL `color`, or lightcolor.2da RED/GREEN/BLUE):
intensity = max(1, the largest channel of c); the shader's color is
(c / intensity)^2.2; its cutoff = radius × 2.0 × intensity × the MDL
`multiplier`, and `lightColor.a` = ±cutoff², negative for `ambientonly`.
The multiplier lengthens the reach and leaves the color (a gray 0.3 light
with multiplier 2 is as gray, reaching twice as far). A color above 1
makes a light reach further, not brighter (BrightWhite 2.0 on a radius-10
light: color 1, cutoff 40 m). `lightMaxIntensityInv` = 1.5^−2.2 ≈ 0.4098;
`lightFalloffFactor` = 2² × (0.2^−2.2 − 1.5^−2.2) ≈ 136.33.

Tile main lights use lightcolor.2da RED/GREEN/BLUE (TOOLSETRED… are only
the toolset's swatches) with radius 10 (ml1) and 5 (ml2) whatever the model
says, and in place of the node's own color, even a black one (`tni01`'s
smithy: nodes of radius 14 and 9, three of them black, light as row 26
on every tile); source lights take their color from the `fx_flame01`
animation named by the value, radius 7. A tile whose model has no
`ml1`, `ml2`, `sl1` or `sl2` node is lit by none of its settings (the
black filler of `tni01`, whatever main and source lights it is given).

The light nodes of a placeable's own model are lights like any other,
static or not; **Illuminated** (`LightState` 0) turns off only the
appearance's light (placeables.2da `LightColor`), not them. A draw keeps
32 of the lights that reach it, the most important first (by
`lightpriority`, then nearness).

- **Checked:** game client, `client_render.rs` `light_uniforms_match_the_client`
  (seven cases); `model_light_uniforms` (an authored placeable model's
  light node: multipliers 0.5 to 10, colors above and below 1, ambient
  only, static, `LightState` 0, 36 lights at once; the "Light, White"
  placeable with `LightState` 0); `heed_armourer_look` (the `tni01`
  smithy, pictures within 1.6 of 255).
- **Moonglow:** `crates/mg-render/src/scene.rs`, `renderer.rs`
  (`attenuation_params`), `anim.rs`.
- **Wiki:** "Shader Engine Support" lists the uniforms without values.
  "Area Lighting" says the main lights' radius is "set in the MDL" (the
  forced 10/5 is in "Model Special Nodes"); "Tileset Construction Tutorial"
  says tile lights take their colors from tilecolor.2da.

### Colors in the shader

Area ambient and diffuse are uploaded as (byte/255)^2.2, and so are MDL
`ambient`, `diffuse` and `selfillumcolor` (tic01's floor diffuse 0.659 →
0.400).

- **Checked:** game client, `client_render.rs` (`light_uniforms_match_the_client`;
  material values read back, then region means within 1/255 in
  `reference_scenes_match_the_client`).
- **Wiki:** missing (only "fog color is always gamma").

### An area's ambient and diffuse beside its tile lights

The area's ambient and diffuse colors are light, added to the tile and
object lights, not a tint over them: each channel is (byte/255)^2.2 of
white light, so a gray of 60 is 4% of white ambient light everywhere and
170 is 41% of white from the sun's (or moon's) side, the default
direction (towards 4000, 4500, 7000) by day and night alike; an Always
Bright area takes the sun's colors. A white ambient is full white light
on every surface, which drowns the tile lights in the client as well: a
flat, bright picture. Fog of 5 with black fog darkens the far part only
(from 25 m). The client's default settings (bloom, high contrast,
vibrance, sharpening, ambient occlusion on, Performance) make such an
interior more saturated and warmer, not darker (HSV saturation 0.50
against 0.43, red 6 of 255 more, blue 3 less).

A material's custom pair is lit as its fragment program says: a program
that defines `NORMAL_MAP 1` (the game's `fslit_nm`, and Heed's
`fhss_skintile`, which is it with keyholing off) lights as the
normal-mapped programs do, with no light softened past the terminator
and none from a light the surface faces away from, whether or not the
mesh has a render hint or a normal map; one that defines it 0 lights as
`fslit`. In a tile-lit interior drawn by Heed's pair the client's dark
corners are about a tenth darker than `fslit` lights them.

- **Checked:** game client, `heed_interior_look` in `client_render.rs`
  (2026-10-27): a stock 4×4 `tin01` interior (`map_m1q1k002` of Chapter
  1, its tiles' lights) set as Heed's smithy (Always Bright, the
  Interior Bright scheme, black fog of 5, no shadows), with ambient and
  diffuse 60/170, 60/150, 255/170 and 0/0. Moonglow's area view with
  the Shaders switch off and on drew the same picture (0.00 of 255
  apart), within 0.8, 0.7, 1.5 and 0.7 of 255 of the client's mean
  color, and within 8.5 in each of a 3×3 grid of regions (the most in
  the top right, by 6 with no area light too). With Heed's pair on every
  texture of the tiles (`MG_HEED_SHADERS`): Moonglow's own shader was
  0.2 to 0.8 of 255 from the game's programs, brighter in the dark
  corners (17.8 against the client's 15.4 with tile lights alone), its
  mean color 1.1 to 1.7 from the client's; after, 0.00 apart and 0.6 to
  1.5 from the client's. `a_custom_pair_is_lit_as_its_fragment_program_lights`
  in `crates/mg-render/tests/render.rs` holds Moonglow's own shader to the
  game's `fslit_nm` and `fslit` under custom names (before, 99% within
  7 of 255 on the `_nm` one; after, 0).
  `light_uniforms_match_the_client` reads the uniforms themselves.
- **Checked:** game client, `heed_armourer_look` in
  `client_render/armourer.rs` (2026-10-28): Heed's armourer
  (`hss_armourer`, the area he sent; the test builds it of stock
  content): a 4×4 `tni01` of the smithy group in the tileset's black
  filler, his tiles' lights (row 26 on the smithy's main lights, the
  filler's inert), 60/170 by day, black fog of 5, the innkeeper, from
  four cameras (the forge among them). Moonglow's area view with the
  Shaders switch off and on drew the same picture (0.02 of 255 apart at
  most), within 0.1 to 1.6 of 255 of the client's mean color and 1.6 to
  3.1 in any region of the 3×3 grid; his own file and the built one
  drew alike. The area's Lighting Scheme (12) is Aurora's preset, which
  set the colors when it was chosen: neither the client nor Moonglow
  reads it. `a_builders_area_in_the_view_draws_as_the_comparison`
  (`crates/mg-ui/tests/app/drawing.rs`) holds the window's own picture
  of his area to what the comparison draws (within 0.9 of 255). Where
  the client leaves rooms out, that is the visibility of the tile the
  player stands on (on the smithy's doorway tile it drew nothing but
  the innkeeper), which the area view doesn't follow, as Aurora doesn't.
- **Moonglow:** `crates/mg-render/src/scene.rs` (`AreaLight::from_are`),
  `crates/mg-area/src/scene.rs` (`area_light`), `crates/mg-render/src/renderer.rs`
  (`Slots::lit_normal_mapped`).
- **Wiki:** "Area Lighting" gives no formula; that a custom pair is lit
  by its own defines is missing.

### Facing

`GetFacing` is in degrees, 0 east, counter-clockwise, rounded to whole
degrees. Doors and placeables store `Bearing` in radians, facing − 90°;
creatures, waypoints, items and stores store `XOrientation`,
`YOrientation` = (cos f, sin f); module.ifo stores the start's facing as
`Mod_Entry_Dir_X`/`Y` = (cos, sin). The game turns a model by facing − 90°:
a model's front is its +Y axis.

- **Checked:** engine, `engine_facings.rs`
  `bearings_and_orientations_face_as_the_engine_reports` (Bearing 0.5 rad
  reads 119), `engine_area_edits.rs`, `engine_test_start.rs`; client,
  `reference_scenes_match_the_client`.
- **Moonglow:** `crates/mg-module/src/instances.rs`.
- **Wiki:** missing.

### Minimaps

The map draws each tile's `ImageMap2D` turned a quarter counter-clockwise
per `Tile_Orientation` step, Tile_List row 0 at the bottom (south); a tile
without a picture is black. In TGA and DDS alike the first stored row is
the picture's bottom, also in a TGA that declares a top-left origin
(descriptor bit 5): the game ignores it, so a picture saved top row
first, as Krita saves it, shows upside down.

Map notes (read 2026-11-05 for a builder's ask): the map marks a
waypoint's note only where both `HasMapNote` and `MapNoteEnabled` are
set; a disabled note and a waypoint without one show nothing. The mark
is the GUI model `ctl_map_pin`: a 0.1205-unit square (12 pixels) showing
the 12 by 12 texels of `gui_map_pieces` its UVs name, its mesh 0.01 right
and 0.01 down of the waypoint, drawn unscaled over a map whose tiles are
16 pixels (the game's minimap pictures are 16 by 16). The map draws no
text of the note (a pointer resting on a pin showed none either in the
picture taken; what the pointer shows there wasn't settled). The client puts the pin
at whole pixels and spreads the area's meters over the map less two
pixels: on a 4 by 3 area (64 by 48 pixels) and an 8 by 6 one (128 by 96)
with fourteen notes each, every pin is the client's pixel for pixel at
left `floor(s·x) − 3`, top `floor(s·(height − y)) − 4`, with `s` =
(16 × width − 2) / (10 × width) pixels a meter, x and y in meters; a
tall area (3 by 5) was not settled (its map is drawn in two grays).
Moonglow marks the waypoint's own place (16 pixels a tile), within two
pixels of the client's.

- **Checked:** game client, `client_minimap.rs`
  `minimaps_are_laid_out_as_the_client_draws_them` and
  `map_notes_are_marked_as_the_client_marks_them`.
- **Moonglow:** `crates/mg-module/src/minimap.rs`.
- **Wiki:** the layout and rotation are missing (flipping DDS is
  documented); map notes' marking is missing.

### Particles

Gravity is `mass` × 9.8 m/s²; `velocity` is in m/s. On hitting the ground a
particle keeps 0.8 of its speed along it and 0.8 × `bounce_co` off it.
`m_isTinted` multiplies a particle by the area's ambient plus diffuse
(added in gamma space) plus point lights. The three-stop values
(`colorMid`, `alphaMid`, `sizeMid`, `percentStart/Mid/End`) had no visible
effect in the client tests.

`twosidedtex` controls the backs of flat particles. `Billboard_to_World_Z`
faces up. `Billboard_to_Local_Z` faces along the emitter's local Z axis.
With `twosidedtex 0` only the front shows. With `twosidedtex 1` both
sides show. The upright `Aligned_to_World_Z` particles turn toward the
camera, so even from below you see their fronts.

A tile's own emitters (the
`tni01` smithy's forge fire, which lives 5 seconds) burn in the client's
picture taken some seconds after the player enters; whether the client
runs them ahead when the area loads was not measured (Moonglow runs an
emitter new to its view ahead, a tile's as an object's).

- **Checked:** game client screenshots, `client_render.rs` `particles_look`
  (exploration, no assertions; numbers in `docs/research/notes_models.md`);
  `heed_armourer_look` (the forge's fire).
- The [flat-particle comparison](wiki-corrections/26738875-emitter-nodes.md)
  swapped the flags on two overhead particles and two below the camera.
  The renderer test `twosidedtex_shows_the_backs_of_flat_particles` checks
  the same result on both shader paths.
- **Moonglow:** `crates/mg-render/src/particles.rs`; `crates/mg-area/src/scene.rs`
  (`AreaScene::particles`: an emitter new to the view, an object's or a
  tile's, is run ahead).
- **Wiki:** "MDL ASCII Emitter Nodes" describes `mass`, `bounce_co`,
  `m_isTinted`, and `twosidedtex` in less detail.

### A static placeable is an object to scripts

The server keeps a static placeable (`Static` 1) as an object: a script
finds it by its tag (`GetObjectByTag`) and among the area's objects
(`GetFirstObjectInArea`), and reads its local variables. It is Plot,
whatever its file's `Plot` says. (The client merges it into the area's
tiles, so what scripts do to it is not seen.) Of two objects with one
tag in one area, `GetObjectByTag` took the one placed second, and `nNth`
1 the first. Of several across areas and kinds, it takes the one loaded
last and `nNth` counts back from it: the areas in the module's order, an
area's placeables before its waypoints, each kind in the order placed
(`engine_object_by_tag.rs`).

- **Checked:** engine (`engine_static_placeables.rs`: a static and a
  dynamic barrel with a variable each, and two with one tag).
- **Moonglow:** `crates/mg-module/src/areas.rs` (`static_plan`: a
  placeable with variables stays dynamic), `crates/mg-module/src/tags.rs`
  (static placeables' tags count).
- **Wiki:** agrees (Placeable, "Static Placeables": found by
  `GetObjectByTag`, Plot by default); a builders' guide that says no
  script finds one is wrong. Which of two tags is found is missing.

### Where creatures may walk

The server's walkable ground is the tiles' walkmesh faces whose surface
material's surfacemat.2da `Walk` is 1, less every placeable's and door's
walkmesh (the door's of its state) seen from above, placed by the object's
position and Bearing. An object's walkmesh keeps creatures out whatever
its faces' material: a placeable's of `Dirt` (`Walk` 1) is gone round as
one of `Nonwalk` is. `GetGroundHeight` and `GetSurfaceMaterial` read the
tiles alone (under a placeable and a locked door, the tile's ground), and
`GetSurfaceMaterial` says 0 on a `Nonwalk` face, as off the area (where
`GetGroundHeight` is -6), though its height there is the face's.
`JumpToLocation` onto ground a creature may not stand on puts it 0.6 m and
more off, and onto walkable ground leaves it there; `CreateObject` doesn't
move it (the earlier note on placeable walkmeshes). A walker sent through
a locked door stops 0.11 m before its walkmesh's face. An open door's
leaf keeps creatures off where it swung (its `.dwk`'s `open1` or `open2`
mesh), the other state's place left free; `ActionOpenDoor` with no one
opening it opens it the second way (`open2`).

A walker goes on from a tile's walkmesh face only into a face of the same
tile that has both ends of the edge it crosses, whatever the slope: a
welded ramp 1 m up over 10 cm is walked up and down. Height has nothing to
do with it: a level T-junction is a wall, and a step of 1 cm, up or down,
as much as one of 30 cm. Two ends are one not by how near they are: a
coordinate within about 1 mm of a whole metre (0.97 mm is, 0.99 mm isn't)
is taken as that metre, and elsewhere only equal ones are one (0.01 mm
apart at 0.5 m aren't). Vertices of their own at one place are one. That
rule was the third tried: nearness (within 1 mm) and cells of 1/512 m
each fitted the probes they were made from and failed on new ones (the
cells 8 of 12); this one was written down before 12 new probes, and all
12 came out as it said. Seen in y and z; x, and other whole metres than
-1 to 3, are taken to be alike. At the sides of a tile's square the walker
goes on into the next tile whatever the height (a seam 1 m high walked up
and down); which face it takes where the next tile has two there (a deck
over ground) was not tried: the query takes the nearest in height.

A tile's `.wok` is text in the game's own files opened (two of them, and a
probe for binary faces found none in 12,468), so the engine is taken to
join the faces itself. The game's own tiles have such walls. Of 12,469 tile walkmeshes, 91 inner edges of
walkable faces (60 tiles) lie level along another's at a T-junction, and
103 (34 tiles) have ends within 1 cm of another's that aren't one, 43 of
them within 0.1 mm. Walkers sent straight across went round, or stopped:
at City Exterior's `tcn01_r02_01` (a T-junction), `tds01_s15_01` (1 µm: a
walk of some 20 m round), `tts01_s15_01` (20 µm) and `tdm01_j01_03`
(1 µm); `tdc01_c01_01` told nothing (the walker was put past its edge).

Not settled: a creature made (`CreateObject`) in a corridor 1.1 m wide
between `Nonwalk` was sometimes put elsewhere (on a ramp's top, 1 m up),
and one jumped there sometimes stayed where it was.

- **Checked:** engine (`engine_walk_query.rs`: a grid of 6,626 points
  over Rural's random tiles, every height and every material but
  `Nonwalk`'s the query's; 76 jumps; walkers across a square of `Nonwalk`,
  one of `Dirt`, one beside the lane, a door locked shut and one opened,
  jumps onto its two leaves' places; `steps_by_the_engine`, walkers along
  corridors of a tile walkmesh of our own, `welds_by_the_engine`, how near;
  `a_stock_t_junction_by_the_engine`, `a_stock_hair_by_the_engine`; the other
  probes and the sweep of the install's tiles were run once, not kept).
- **Moonglow:** `crates/mg-area/src/walk/query.rs` (`Walkable`: the point
  and segment queries a game client stops its character at walls by).
- **Wiki:** "Placeable Walkmesh (PWK)" says every pwk's material is 7;
  that another blocks as well, and what the two script calls see, is
  missing. "Walkmesh Notes" says unwelded vertices make a gap that
  prevents pathing, and that a tile's edge must be on a whole metre; that
  whole metres alone are snapped, that a level T-junction is a gap too and
  that tiles join at any height is missing.

## Drawing, seen in the game client

All checked by screenshots of the game client beside Moonglow's picture,
by eye (`client_render.rs`, the test named in each; exploration, no
assertions).

### A body part is drawn in its own PLT

A creature's part (`p<g><r><pheno>_<part>NNN`) that has a PLT of its own
name is drawn with that name on every mesh, whatever each mesh names:
another part's texture (the game's thigh 3 names thigh 2's, chest 32
chest 13's: 598 such meshes in the base game), a TGA or a PLT of no
part's name, no texture at all (`bitmap NULL`, as several of CEP's
heads), or one mesh of two whose other names the part's own (a head's
hair, a gem). Without a PLT of its own name, the first of its
fallbacks that has one counts the same: phenotype 0, the human of its
gender, the human man; a head's stop at its race's phenotype 0 (an elf's
or a woman's head with only the human man's PLT of its name keeps what
its mesh names, and a mesh naming its own missing texture is drawn
untextured, light gray). A DDS or TGA of the part's name alone replaces
nothing: the mesh keeps its texture. Of a PLT and a DDS or true-color
TGA of one name, the client draws the DDS or TGA, wherever each is in
the load order (both in the override or in a hak, the TGA in a hak and
the PLT in the override, or the other way about), on a part or on an
item (a helmet); it draws the PLT over a gray TGA of 8 bits (type 3,
with or without alpha bits declared), as the game's own `pmd0_head001`
and `pmh0_handl003` are beside their PLTs, the only PLTs of the base game
with a plain texture of their name; and over a DDS of one luminance
channel, where a DXT1 of gray texels wins as any DDS. Such a luminance
DDS alone the client draws in colors of no rule (60 blue, 128 dark red,
0 and 255 black); Moonglow draws it gray.

Materials: a mesh whose `bitmap` or `materialname` names a material
(MTR) with a `texture0` keeps the material, its own PLT or not; one
naming a material with no `texture0` (a normal map alone) takes the PLT.
The name a mesh is given in place of its own is drawn without that
name's material: with an MTR of the part's own name whose `texture0`
names another texture beside the part's PLT, a mesh naming something
else is drawn in the PLT, a mesh naming the part's own name in the
material. Robes (`p<g><r><pheno>_robeNNN`) are parts as any: an elf's
takes the human man's PLT.

Helmets are drawn the same way: a helmet (`helm_NNN`, worn or as an
item) with a PLT of its own name is drawn in it on every mesh, whatever
the mesh names (a texture that is nowhere, another helmet's PLT, a TGA
of no part's name, no texture); a mesh naming a material with a
`texture0` keeps it, and a TGA of the helmet's name alone replaces
nothing. The game's hood, `helm_033`, names `helm`, which is nowhere
(as `helm_035` does), and nine of the game's helmets name another
helmet's PLT (`helm_006` names `helm_003`'s); Moonglow drew the hood
untextured and shiny, the others in the other helmet's PLT (GitHub
issue 45, a builder's report on 4.0: "the hoods are still missing their
texture"). Of the game's and The Domains of Dread's models, only
helmets, body parts and the game's `gi_cloak01` (the cloak dropped,
whose mesh names its own name) have a PLT of their own name: no shield
or weapon has one. A mesh keeps the material (its normal and specular
maps) of the name it gives, not of the name it is drawn in, on helmets
and body parts alike: a helmet whose mesh names `helm_003` beside the
helmet's own `helm_006.mtr` is drawn with `helm_003`'s normal map. A
mesh whose texture is nowhere is drawn close to a white texture of
alpha 0: wholly reflecting its object's environment map.

The earlier finding said a mesh naming something that is no part's
texture keeps it (a head's hair, a gem): that half had never been read in
the client (no stock body part names such a texture: only the cloaks do,
whose textures come from `cloakmodel.2da`) and was wrong (a builder's
report on 4.0: a part drawn in the texture its mesh names).

- **Checked:** `creatures_look` with `MG_PARTS` (the stock thighs and
  chests, 2026-10-07); `part_textures_look` (2026-11-10): 32 rows of
  authored parts, flat-colored textures and palettes, in the override and
  a hak, beside Moonglow's area view (pictures in
  `target/test-output/part_textures/`); the base game's PLTs with a plain
  texture of their name, `the_game_s_plts_with_a_plain_texture_of_their_name_have_a_gray_tga`;
  the materials, robes and gray DDS rows G to V (2026-11-10). Over the
  owner's module (The Domains of Dread's 150 haks and the base game,
  56,664 part models): the rule draws 2,556 meshes of 2,520 parts
  otherwise than Moonglow drew them before it, all in the haks, nothing
  in the base game: 2,489 meshes naming a PLT, TGA or DDS of no part's
  name (mostly TDoD's `cmh0_`, `cfh0_`, `qmh0_`, `qfh0_` textures on its
  cloth parts, bandages, a snowshoe's wood), 28 naming a material, 29
  newly given the human man's PLT, 10 another name's; none a PLT losing
  to a color texture. Nine of them read in the client beside Moonglow
  before and after (`part_textures_tdod_look`): eight the client draws
  as the rule does (Moonglow before did not), and a head of 146 (its
  mesh naming a material) neither draws. Helmets (2026-11-13,
  `part_textures_look` rows W to Z and 0 to 2, authored, and 3 and 6,
  the game's `helm_033` and `helm_006`): as above. Over the game and
  TDoD's haks the rule draws 11 of the game's helmets and 78 of TDoD's
  otherwise (`models_with_a_plt_of_their_own_name` in mg-preview's
  `tests/previews.rs`, run by hand, lists them); six of TDoD's read in
  the client beside Moonglow before
  and after (`part_textures_tdod_look`, `MG_TDOD_SET=3`: `helm_017`,
  `036`, `071`, `076`, `096`, `033`): the client draws them as the rule
  does (a kettle hat whose mesh names a texture that is nowhere textured
  and dark, where Moonglow drew it shiny gray; horns whose meshes name
  TGAs of other names in the helmet's PLT, where Moonglow drew them
  blue). The same day: two meshes of a helmet ($), a TGA beside its PLT
  (&), the normal maps of materials with striped normal maps on helmets
  and parts (4, 5, 7, 8 and %, +, #, =, seen from above in a darker
  light), and meshes whose texture is nowhere beside white TGAs (Z, 9,
  @, ^, ~).
- **Moonglow:** `crates/mg-preview` (`creature::plt_fallbacks`,
  `creature::helmet_textures`; tests
  `a_helmet_with_a_plt_of_its_name_is_drawn_in_it_whatever_its_meshes_name`,
  `a_part_with_a_plt_of_its_name_is_drawn_in_it_whatever_its_meshes_name`,
  `a_part_s_own_plt_is_used_whatever_its_mesh_names`) and
  `mg_render::Assets::texture_kept` (`only_a_plt_takes_an_instance_s_colors`;
  `mg_image::tga::is_gray`, `mg_image::dds::is_gray`). Not as the
  client: the material of the part's own name is drawn on a mesh given
  that name (row J), and a luminance DDS alone is drawn gray (rows R to
  U); both on [the deferred list](deferred.md).
- **Not read:** a DDS in the game's own files beside a PLT (the game has
  none), a BC4 (one-channel compressed) DDS beside a PLT.
- **Wiki:** missing.

### A creature's parts' emitters: tails, wings, helmets, held items

The emitters of a creature's parts run in the client as its own do:
an effect worn as a tail or wings (CEP's `tailmodel.2da` rows 616 and
up and `wingmodel.2da` 109 and up, `@VFX: ...`, name the game's effect
models, emitters and lights and no mesh; its "Balor: Flame" wings,
`c_wingsbalr`, are wings full of fire emitters), a helmet's, a held
torch's flame. What keys them:

| The part | Its emitters keyed by |
| --- | --- |
| Tail, wings | its own animation of the name the creature plays (`pause1` keyed over 0 at rest: emits); else its own `default` (CEP's 620, `fx_lavaspurt`, 0 at rest, spurts); else as the model has them at rest (619 `wwhip_fxfire` burns; 753 `vdr_smoke`, keyed only in `duration`, smokes) |
| Helmet | as the model has them at rest: its `equip` plays no part (0 at rest, 8 at `equip`'s end: none) |
| Held item (a torch in the left hand) | its `equip`, as it ends: the game's torch (0 at rest, 9 and 12 at `equip`'s end) burns; ours keyed from 8 at rest to 0 at its end throws nothing |

CEP's 629 (`vco_mehanfire01`, keyed only in `conjure01` and `fade`)
shows no particle on a creature standing: its emitters are trails
(`spawntype 1`, made as they move); its three lights light the
creature and the floor. 668 (`vpm_circfire`) shows its flares at
rest, 4 m off, one in sight. Wings a cloak hides (`cloakmodel.2da`
`HIDEWING`) show nothing.

A part's scale sizes its particles and not their speed: a tail at
`WING_TAIL_SCALE` 3 throws squares three times as big that rise as far
in their life as at 1; the tail's visual transform (scope 253) scaled 2
doubles them, moved 0.5 m up starts them 0.5 m up. So does any
object's: a placeable scaled 2 by its visual transform (scope 0) throws
squares twice as big, as fast.

- **Checked:** `part_emitters_look` (`client_render/part_emitters.rs`,
  2026-11-10, EE 89.8193.37): commoners with authored `tailmodel.2da`
  and `wingmodel.2da` rows naming the game's effect models and an
  emitter of ours (12 cm white squares rising 1 m/s), helmets and a
  torch whose models were the override's, beside Moonglow's area view
  (`target/test-output/client_reading_part_emitters_<group>/`).
- **Moonglow:** `mg_preview::compose::Composed::emitting` (each model
  of a preview that emits, keyed as above: tests
  `a_part_s_emitters_hang_where_the_part_does`,
  `a_tail_s_emitters_play_its_own_animation_or_its_default`), drawn by
  the area view (`AreaScene::particles_and_chunks`), the model view and
  the pictures (`mg-ui`'s `model_view.rs`; UI test
  `an_effect_worn_as_a_tail_shows_its_particles`); the size,
  `mg_render::particles` (`a_scaled_emitter_throws_bigger_particles_as_fast`).
  Until 2026-11-10 only a preview's base model was simulated.
- **Not read:** a body part's or a shield's emitters, a held item's
  `default`, a tail's own `cpause1` on a creature standing in `pause1`,
  whether a scaled object scales the models a chunk emitter throws.
- **Wiki:** missing.

### A torch-bearer's raised arm, and an item's light on its wearer

A creature holding a torch (base item 15) in its left hand plays
`torchl` over whatever it plays: the overlay of `a_ba_non_combat`, which
keys only the left arm (`lshould_g`, `lbicep_g`, `lforearm_g`,
`lforearm`, `lhand_g`, `lhand` and a shoulder pad's bone), raises the
arm and holds the torch up. It plays over the base's animation, not at
rest, and over the bones of animated parts (a robe's, a cloak's). No
other base item has an overlay (the wiki's Item page names only the
torch's).

The whole arm is the overlay's, the upper arm too. `torchl` (`animroot
lbicep_g`) keys the orientation of `lbicep_g`, `lforearm_g`, `lforearm`,
`lhand_g` and `lhand`, and each key replaces what the base's animation
keys on that node (it is not added to it); every other node follows the
base's animation. The upper arm then points ahead, about level, and the
forearm up, so the torch stands a forearm's length ahead of the face,
its hand just above the shoulder's height. Looked steeply down on from
ahead (`SetCameraFacing(90, 10, 40)`, about the report's camera)
the arm held ahead is drawn below the head and reads as an upper arm
hanging with only the forearm bent: it is the same pose, which a view
from the side tells apart. Asking for the pause animation by script
(`PlayAnimation(ANIMATION_LOOPING_PAUSE)`) changes nothing of it.

An item's Light property lights its wearer, not its own model. Property
44's `CostValue` (iprp_lightcost: 1 dim 5 m to 4 bright 20 m) and
`Param1Value` (iprp_color: 0 blue, 1 yellow, 2 purple, 3 red, 4 green,
5 orange, 6 white) pick a fixed `visualeffects.2da` row: 153, 157, 161,
165, 177, 169 or 173 by the color, plus the brightness less 1 (the
`VFX_DUR_LIGHT_*` rows; green is 177, which `nwscript.nss` calls grey).
That row's `ProgFX_Duration` names a `progfx.2da` row of type 4:
`Param1` the animation (`Yello_20m`), `Param3` the shadows,
`Param7` the model, `fx_light_clr`, whose `AuroraLight01` is read at
the animation's end (the bright yellow: color 1.75, 1.5, 1, radius 13.3).

The light is the creature's effect, the same for a torch, a cloak, a
ring and `EffectVisualEffect(160)` on the creature: it stands at the
creature model's `headconjure` node plus (0, 0.75, 0.6) in the model's
frame (0.75 m ahead, 0.6 m up), turns with the creature, and follows
the model (a human, a badger, an ogre). `appearance.2da`'s `HEIGHT`,
`PERSPACE` and `CREPERSPACE` change nothing. Of two items' lights the
brightest is taken.

Light added to the floor (linear red, client / Moonglow) by the torch
of a commoner facing south, boxes along his east-west row (m from him)
and his north-south line:

| −7 | −5.5 | −4.5 | −3.5 | −2.5 | −1.5 | +1 | +2 | +3 | +4 | +5 | +6 | +8 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0.071 / 0.073 | 0.127 / 0.131 | 0.197 / 0.201 | 0.320 / 0.323 | 0.524 / 0.522 | 0.806 / 0.794 | 0.952 / 0.924 | 0.655 / 0.649 | 0.407 / 0.411 | 0.249 / 0.254 | 0.158 / 0.161 | 0.103 / 0.107 | 0.050 / 0.052 |

North 2 and 4 m: 0.481 / 0.500, 0.191 / 0.195; south 2, 4, 6, 8 m:
0.887 / 0.872, 0.344 / 0.345, 0.134 / 0.137, 0.062 / 0.064. Green over
red 0.71 on both sides. The root mean square of the log ratio is 0.024
(the torch turned east 0.024, the cloak 0.022, the ring 0.022, the
ogre's torch 0.018, a dim green torch 0.027, green over red about 4.5
on both). Before, Moonglow drew no light; a light at the hand, tried
first, gave about 0.65 of the client's far off.

- **Checked:** `part_emitters_torch_light` (`client_render/part_emitters.rs`,
  2026-11-25, EE 89.8193.37): fifteen runs, each beside Moonglow's view
  of the same scene (`light_<run>_moonglow_on.png`); the arm in
  `part_emitters_look`'s group h, and in
  `torch_arm_held_as_the_client_holds_it` (`client_render/torch_arm.rs`,
  2026-11-26): a bandit (`nw_bandit001`) whose torch's model is a
  magenta stick, seen from ahead, from each side and from behind. The
  stick's middle and direction in the client's picture are Moonglow's
  within 4.5 pixels (of 1024 by 768) and 1 degree, and the pose worked
  out from the keys' within 8 and 1.2; a stick held by the forearm's
  and the hand's keys alone, the upper arm left to the idle, would be
  160 to 185 pixels away. `torch_arm_look` has the pictures with the
  game's torch, the steep camera's and the forced pause's.
- **Moonglow:** `mg_preview::creature` (`Preview::overlay` for the
  torch, `Preview::effect_lights` from `item_light` over
  `DressedLook::brightest_light`, the undrawn slots' lights in
  `DressedLook::light`), drawn by `mg_preview::compose::Composed` for
  the area view, the previews and the gallery (`anim::pose_layers_scaled`,
  `anim::pose_worn_layers`). Tests: `a_torch_in_the_left_hand_raises_the_arm`,
  `an_item_s_light_is_its_color_s_and_brightness_s_effect`,
  `a_creature_s_light_is_its_brightest_item_s`,
  `a_torch_bearer_raises_his_arm_and_lights_around_him`,
  `the_game_s_torch_raises_the_arm_and_lights` (the install's torch),
  `a_torch_bearer_s_whole_arm_is_the_overlay_s` (each keyed node's turn
  the overlay's key, the others the idle's).
- **Not read:** which of two equally bright lights is taken; the light
  of an item lying on the ground or of an item's own preview; colors
  other than yellow and green (they go by the tables); a light on a
  model without `headconjure` (Moonglow puts it at the origin plus the
  offset).
- **Wiki:** the Item page names the torch's overlay; the light's place
  is missing.

### A chunk emitter's models are drawn at their own size

A chunk emitter (`chunkName`) throws its models at their own size,
whatever its `sizeStart` and `sizeEnd`: chunks of sizes 0.25, 0.5 and 1
were alike in the client. Moonglow drew them at that size (half the
client's in `reading_chunk_spin`), and the area view drew none.

- **Checked:** `reading_chunk_size` (`client_render/batch4.rs`,
  2026-11-10, EE 89.8193.37).
- **Moonglow:** `mg_render::particles::Particles::chunks`; the area view
  draws them since 2026-11-10 (`AreaScene::particles_and_chunks`).
- **Wiki:** missing.

### A skin mesh in a body part or a held item

A body part (`pmh0_chest001`) and a held item (the small shield,
`ashsw_011`) were put in the override with their meshes made `skin`
nodes, each vertex weighted to one bone, and looked at on a creature in
the client (`creatures_look` with `MG_OVERRIDE`, and `MG_HELD` for the
shield; the body part's vertices raised 0.6 m, so that the override's
copy could not be taken for the game's).

| The model | The skin's bone | In the client |
| --- | --- | --- |
| Body part, compiled | the skeleton's (`torso_g`, no node of the part) | not drawn |
| Body part, compiled against the skeleton (Beamdog's HD bodies) | the skeleton's | drawn, following the skeleton's bones |
| Body part, text | the same | drawn where the part hangs (read as "a plain mesh" in 2026-10, corrected 2026-11-29, below: bound to the skeleton looks the same) |
| Body part, compiled | the part's own dummy | drawn as if the skeleton's node of the bone's number held it, through the part's own bind pose: at the feet for its root (node 0, the skeleton's root), near the waist for a node of number 1 (`rootdummy`) |
| Body part, text | the part's own dummy | not drawn (2026-11-28, three cameras; seen in 2026-10 as out of shape, above its place) |
| Held item, compiled or text | the skeleton's (`lforearm_g`) | not drawn |
| Held item, compiled or text | the item's own (a bow's string to `BowDummyT`, `DrawDummy` and `BowDummyB`; a whip's lash to its `whipbone*`) | drawn, posed by the item's own nodes as its animation of the creature's has them, else its `default` |

The third row said "drawn as a plain mesh". That reading could not tell a
plain mesh from a skin bound to the skeleton: its one bone, `torso_g`, is
the node the chest hangs from, and a skin weighted to it alone stands and
moves as a mesh hung there does. The engine's code, as the model
specification reads it (nwn-mdl-spec MDL-SKIN-010, -012 and -014), binds
a body part's text skin at its first draw to the creature's skeleton, its
bones by their names, case aside; a name the skeleton has not is dropped.
That fits the fifth row too (the part's own nodes are no names of the
skeleton: nothing drawn). A builder's account (2026-11-29) is of a chest
of one text skin, 15 bones, all the body's and none a node of the part:
the game draws it whole on the body, and following it as it walks, on 24
bodies. Moonglow drew none of it from 2026-10-29: the reader left out
bones that are no nodes of the model, and a skin left with none lost its
faces (right for `c_wings2`'s wing, a skin of no bones, read in
the client), the body parts of this row among them; no test held the
row but by its `render` flag. Moonglow binds such a skin by its
bones' names since 2026-11-29 (`mg_mdl::Skin::named`, which the reader
keeps, and `mg_preview`'s `text_skin`): at rest it stands where a plain
mesh would, and it bends with its bones. **Not seen in a client run of
ours:** that it bends by its bones rather than hangs stiff, and the pose
it is bound in (the rest pose is taken; the game takes the tree as it is
at the first draw). Left as they were, each unread in the client: a skin
with bones both of the part and of the body (not drawn; by the
specification the body's are kept), the part drawn alone, without a body
(not drawn), a head and a held item (the specification has the engine
bind a head to its own tree; not drawn). A face with a vertex none of the
body's bones weighs is not drawn, as `c_wings2`'s.

A builder's report (a body part exported as a skin shows in Moonglow
and not in the game) is the first row. Another's (an armor showing only
its head and pelvis, in Moonglow alone) is the second: Beamdog's HD
bodies (the human male's `pmh0_*` parts) are skins compiled against the
creature's skeleton. Such a skin's bind pose has one entry per node of
the skeleton (56 for `pmh0`), not of the part, and its bones are the
skeleton's nodes by their place in a depth-first walk of its tree
(`pmh0_neck001`: 4, 5 and 2, `neck_g`, `head_g` and `torso_g`; as
nwn-mdl-spec's MDL-SKIN-011 and -012 have it, from the engine's code:
[the comparison](research/notes_mdl_spec.md));
the head and pelvis are plain meshes. A compiled skin that is not so
(the first row's, compiled by `mgv compile`, keeps a bind pose for the
part's own nodes) is not drawn. Moonglow draws the first, second and
last rows as the client does, and the third as said above: the skeleton's skin posed by the base's
nodes (`mg_preview::compose::on_skeleton`); and since 2026-11-28 the
fourth and fifth too: a compiled skin weighted to nodes of its own part
is posed by the skeleton's nodes of its bones' numbers through its own
bind pose, as one compiled against the skeleton is
(`bound_to_skeleton`, its bind pose filled out with the identity to the
skeleton's count), and a text one is not drawn
(`mg_preview::compose::without_skins`). And since 2026-11-28 the last:
a held item's skin weighted to its own nodes (the game's bows' strings,
`wbwln_m_*`, text and compiled, and by inference `wbwsh_m_*`; the whip's lash,
`wwhip_m_011`; a heavy crossbow's string, `wbwxh_t_011`; a sling's
cords, `wbwsl_011`), which Moonglow had left undrawn as a skin of no
skeleton, is drawn posed by the item (`own_nodes`), and a held item is
posed by its own animation of the name the creature plays, else its
`default` (`Composed::held_pose`: a sling's cords gathered in the hand,
where at rest they hang to the knee).

Held so in the client too: a longbow (baseitems.2da `WeaponWield` 5, the
shortbow's too, not pictured), worn in the right hand's slot, in the
creature's **left** hand (`lhand`); a heavy crossbow (6, the light
one's too, not pictured) in the right hand, the arm raised by the skeleton's `xbowr`
over the creature's own animation, as a torch raises the left; a sling in
the right, its arm as it is. Moonglow had held a bow in the right hand
and a crossbow hanging; as the client since 2026-11-28
(`mg_preview::creature`, `CROSSBOW_OVERLAY`).

- **Checked:** the third row's fix in Moonglow alone (2026-11-29,
  `text_skin`'s tests; an authored chest on the human male's skeleton,
  the same picture as a plain mesh's where its one bone is the node it
  hangs from, at rest and walking; none of the game's 1,123 text skins
  names only bones its model has not, so no stock part is drawn
  otherwise). The rest
  by eye, in the client's pictures (2026-10-11); the rule
  on a model read as text and compiled, in `mg-preview`'s
  `a_body_part_s_skin_is_drawn_as_the_game_draws_it`. The compiled
  models were made by `mgv compile`, not the game's own compiler; one
  body part and one item were tried. The second row: the HD pack's
  `pmh0_*` parts in the override of `creatures_look` (2026-10-19), the
  client's armored human whole and its picture beside Moonglow's alike,
  and different from the stock parts'; in Moonglow,
  `a_body_part_bound_to_the_skeleton_follows_its_bones` (a part made so
  by hand). The fourth and fifth rows again (2026-11-28,
  `batch10_own_part_skin`: a tripod of red, green and blue bars as a
  chest part, a control beside skins weighted to the part's root and
  to a bone under it, compiled and text, from the reference camera, the
  west and a wide one): the compiled to-root skin at the feet, the
  to-bone one at about the waist with its bone's turn undone, the text
  ones nowhere; Moonglow's picture alike since
  (`a_body_part_s_skin_of_its_own_nodes_is_posed_by_the_skeleton_s_nodes_of_their_numbers`).
  The held items' own skins (2026-11-28, one pose, `pause1`, on human men
  alone, `batch10_held_skin`: four human
  men holding the game's longbows 11, text, and 12, compiled, its whip
  11, text, and a copy compiled by Moonglow; with
  `MG_B10_HELD_SET=ranged` a longbow, a heavy crossbow and a sling, from
  4 m, Moonglow's picture beside it): every string, lash and cord drawn,
  the bows in the left hand, the crossbow raised, the sling's cords
  gathered; Moonglow's alike since
  (`a_held_item_s_skin_of_its_own_nodes_is_drawn`,
  `a_held_item_plays_its_own_animation_or_its_default`,
  `a_bow_is_held_in_the_left_hand_and_a_crossbow_raised`). A held item in
  an attack (a bow's `bowshot`, a whip's `1hslashl`) was not read: the
  area view shows creatures idle. **Inferred, not pictured:** shortbows,
  light crossbows and every other model, body and pose; the rule is
  taken from the longbows 11 and 12, the whip, one sling and one heavy
  crossbow.

### A builder's FFXIV body

A builder's FFXIV-style races (Q, a human, `pmq0`; V, a Miqo'te,
`pmv0`; 2026-11-04) are skeletons of 195 bones with FFXIV's names, their
animations in a chain of supermodels (`pause1` in the second link;
`pmv0`'s chain is 25 models long), capart.2da hanging the body parts from
those bones (the chest from `j_sebo_a`, the neck from `j_kubi`, the head,
in the right foot's place, from `j_kao`), every part a skin compiled
against the skeleton, and the materials custom shaders that tint from
tint maps and a palette atlas in `texture7` to `texture10` by palette
rows that the MTR (or the builder's scripts) give as parameters. In the
client, a male of each, bare, phenotype 0, stands in his idle, skin, hair
and swimwear tinted, no feature mesh showing (each feature's material has
`fAlphaClipRef 1.1`, every texel cut, until a script lowers it). Where
`pmq0`'s chain ends at a supermodel the files lack (`pmq0_ba3_f1`), the
client still draws him, with the animations the chain has.

Moonglow 3.7.0 drew neither: it took a part for a held item unless the
node it hangs from is named `*_g`, and hid its skins. With the body parts
told apart from held items by what they are, the skin follows the
skeleton as the HD bodies' do. (An item on a `*_g` node, a helmet on
`head_g`, is taken as before: the client's way with a helmet's skin has
not been read.) Two more causes showed: the renderer bound
an MTR's textures up to `texture7` (the game binds `texture0` to
`texture10`), so the tinting shader read white tint maps and a white
palette and drew the bodies white; and a chain of supermodels was
followed for 17 models (and a creature's files for 9), so the animations
past them were not offered. The game's shaders also take a uniform
declared with a value (`uniform float rowHair = 0.172363;`,
`uniform vec4 illumColor = vec4(1.0, …)`) to hold it until it is set, as
OpenGL keeps it (while no MTR sets it on that program: [a later
reading](#a-materials-specularity-and-roughness-on-the-games-programs);
on these bodies Moonglow's pictures with and without the initializers
are the same); Moonglow set such a uniform to zero where the MTR gave
none, and now gives it the declared value (`mg_shader::uniform_defaults`).
Where the game's shaders are off, Moonglow's own shader cannot run the
tinting, and draws the bodies untinted (`texture0`, `xiv_white`, is not
among the files): light gray.

- **Checked:** in the client's pictures beside Moonglow's area view
  (`reading_custom_skeleton_body` in `client_render.rs`, 2026-11-04, the
  builder's files in a scratch override): pose, tint and where the
  bodies stand alike. The builder's appearance.2da gives the elf's and the
  human's rows races V and Q, and the files are the males' alone: the
  client's default character, an elf woman (`pfv0`), could not be loaded
  and the client stayed on its loading screen, so the reading's scratch
  copy gives those two rows the game's races. In Moonglow,
  `a_body_part_bound_to_a_skeleton_of_its_own_names_follows_its_idle`
  (mg-preview, an authored skeleton), `a_long_chain_of_supermodels_is_followed_to_its_end`
  (mg-mdl), `a_long_chain_of_supermodels_brings_every_link` (mg-preview's
  files), `a_uniform_declared_with_a_value_holds_it` (mg-render), and on
  the builder's own files, where they are,
  `a_builder_s_custom_skeleton_body_draws_as_the_client_does`.

### `setfillumcolor` is not self-illumination

2,365 meshes of the game's own ASCII models carry `setfillumcolor`, a
misspelling of `selfillumcolor` that nwnmdlcomp compiled and our notes
said to accept. The game does not read it: an armoire's model replaced
(in a scratch override) by a grey panel whose only glow is
`setfillumcolor 1 0 0` is drawn dark in the client, and the same panel
with `selfillumcolor 1 0 0` red (`placeables_look` with `MG_OVERRIDE`,
2026-10-19). nwn-mdl-spec finds the same in the engine's compile of its
probe `zspec_setfill` (MDL-ASCII-070). Of the game's models, 28 meshes
glow by the misspelling alone, most of them lanterns of `tni01` tiles;
Moonglow drew them lit until 1.34.4, and its reader now gives the word no
meaning (the linter notes it; the decompiler still writes it, for
nwnmdlcomp, before `selfillumcolor`).

- **Checked:** by eye, in the client's pictures beside Moonglow's
  (2026-10-19).

### A part-based creature with no body part fields

A creature made with a single model (the game's `nw_bandit001`,
appearance 269) keeps no `BodyPart_*` field, no `ArmorPart_RFoot` and no
`Appearance_Head`. Given a part-based appearance (Human, row 6) and
nothing else, the client draws no body: a field that is not there is
part 0, which is nothing; and no head, for the same reason (below). An
armor's parts cover that while it is worn, so it shows when the armor is
taken off (a builder's report, "unequipping an armor sets all body parts
to 0"). Moonglow draws the same, and since 1.22.1 sets the parts (1, and
no belt or shoulders, as a creature new in Aurora has them, and head 1)
in the step that gives such a creature a part-based appearance
(`blueprint::with_a_body`).

- **Checked:** by eye, in the client's picture beside Moonglow's
  (2026-10-12; `client_render.rs`'s `creatures_look` with `MG_NO_BODY=1
  MG_WORN=0 MG_APPEARANCES=6,6`): the creature without the fields beside
  one with them. (A head showed there because `MG_NO_BODY` keeps
  `Appearance_Head`; without it there is none: `heads_look`, below.) The
  step, in `a_part_based_appearance_brings_a_body`.

### A head of 0 is no head

A part-based creature whose `Appearance_Head` is 0, or that has no
`Appearance_Head` at all, has no head in the client: the neck is drawn
alone, as for a head number with no model (254). The engine holds 0 for
both (`GetCreatureBodyPart(CREATURE_PART_HEAD)`). It is not drawn as head
1. Moonglow's previews, and so its area view, had drawn head 1 for
either (a builder's report on 2.0.0); they now draw none.

- **Checked:** game client, `client_render.rs`'s `heads_look`
  (2026-10-26, EE 89.8193.37): a human man wearing nothing, one client
  run each for head 0, 1, 2, 254 and no field (the EE twin
  `xAppearance_Head` set with the byte); over the head, the pictures of
  0 and of no field are within 0.4 of 255 of 254's and 2.8 or more from
  head 1's. Moonglow's area view of the same areas is held to the same in
  the test, and its previews in `crates/mg-preview/tests/previews.rs`
  `a_head_of_0_is_no_head`.
- **Moonglow:** `crates/mg-preview/src/creature.rs` (`creature`).
- **Wiki:** the Phenotype Quick Overview calls part 000 "invalid
  (nothing)", which the client's drawing bears out for heads.

### An armor's part 0 leaves its wearer's own part

An armor part 0 is no part: there is no `p<g><r><p>_<part>000` model.
Worn, the client draws the wearer's own body part where the armor's is 0
(a human with body parts 1, under armor whose left bicep, forearm, hand,
shoulder, thigh, shin and foot, neck and belt are 0: a bare left arm and
leg beside the armor's right ones). So 0 is "not visible" only where the
wearer's own part is 0 too. nwn.wiki's Phenotype Quick Overview calls
part 000 "invalid (nothing)", which holds for the model, not for what is
drawn over a body. Most of the game's parts_*.2da leave row 0's
`ACBONUS` blank (all but the belt, shoulder and robe tables), so lists
made of the rows with an `ACBONUS` lacked 0. Moonglow offers 0 for every
armor part (since a builder's report on 2.0.0), and its previews draw
the wearer's part there, as they did.

- **Checked:** by eye, in the client's picture beside Moonglow's
  (2026-10-22; `client_render.rs`'s `creatures_look` with `MG_WORN=1
  MG_PARTS=LBicep=0,LFArm=0,LHand=0,LShoul=0,LThigh=0,LShin=0,LFoot=0,Neck=0,Belt=0`,
  which sets each `ArmorPart_*` and its EE twin). The previews, in
  `an_armor_s_part_0_leaves_its_wearer_s_own`.

### A worn part moves at its wearer's animation scale

A cloak or robe playing its wearer's skeleton's animation moves at the
wearer's `setanimationscale`, not its own model's (a cloak's has none):
on an elf it sits on the shoulders as on a human, and the wings a
cloak's row hides are hidden.

- **Checked:** `creatures_look`; Moonglow's own test
  `a_cloak_sits_on_a_smaller_body_s_shoulders`.
- **Wiki:** missing.

### A shader that switches the environment map off

With an MTR naming a shader whose source has `#define ENVIRONMENT_MAP 0`
(`fslit_nm`), the appearance.2da row's environment map is not reflected:
the texture's alpha is see-through with the MTR's `transparency` and
drawn solid without it. With no shader named, or no MTR, the map shows
where the texture is see-through, `transparency` or not.

- **Checked:** `creatures_look` with `MG_OVERRIDE`.
- **Moonglow:** `crates/mg-render/src/renderer.rs` (`env_switched_off`:
  the shader's source is read for that one line, and not run).
- **Wiki:** missing.

### A static placeable reflects no appearance map

A placeable whose placeables.2da row names an environment map
(`Reflection`: `default` or a named one) reflects it only if it isn't
static: a static one's textures take their alpha for opacity, as without
a map (an alpha-0 card isn't drawn). A texture's own TXI
`envmaptexture` is reflected either way, `default` being the tileset's
`EnvMap`.

- **Checked:** `area_env_map_look` (authored cards in `tin01` and
  `tic01` interiors).
- **Moonglow:** `crates/mg-preview/src/object.rs` (`placeable`).
- **Wiki:** missing.

### A placeable's `Reflection` `default` is `chrome1`

`default` means three things in the game. In placeables.2da's
`Reflection` it is the game's own map, `chrome1`, wherever the
placeable stands; in a texture's TXI `envmaptexture` and in
appearance.2da's `ENVMAP` (a creature's) it is the area's, its tileset's
`EnvMap`. In a rural interior (`tin01`), whose map is a copper brown, a
mirror that isn't static is silver; the armoire's texture with
`envmaptexture default`, and a bone golem, are copper. (Up to 2.5.2
Moonglow drew the mirror copper too: a builder's armor stand, Heed's
report.) A texture's `envmaptexture default` on a placeable is the map
the placeable names, else the area's: on a placeable whose `Reflection`
is `default` too, the area's, not `chrome1`.

- **Checked:** `area_env_map_look` with `MG_ENV_SHAPE=sphere`,
  `MG_ENV_PAINT` and `MG_ENV_CREATURE=24` (2026-10-25): spheres of a gray
  texture reflecting wholly, as the models of the big mirror, a mirror,
  the dwarven mirror, the armoire and the bone golem, each painted with
  the map bound to it by the game's `inc_standard` in the scratch
  override; in `tin01` and `tic01`, static and not. Flat cards facing the
  camera, as first tried, reflect one dark spot of any map: they can't
  tell the maps apart. A texture's `default` on a placeable:
  `program_choice_in_the_client` with `MG_LYING_ENVD=1` and
  `MG_REFLECTION` `default` (the lying square's `texUnitEnv` the
  floor's, `tcn01__ref01`) and `plc_g_env` (`plc_g_env`'s), 2026-10-29.
- **Moonglow:** `crates/mg-preview/src/object.rs`
  (`PLACEABLE_DEFAULT_ENV_MAP`, `Part::env_map_default`); a texture's
  and a creature's `default` in `crates/mg-render/src/renderer.rs`
  (`Instance::env_map_default`).
- **Wiki:** missing.

### The eighth client batch's smaller readings

- **An item that names no model stops the area from loading.** A
  creature holding one (an empty `ItemClass` and `DefaultModel`, a
  class of no model, or a part number past the class's models) leaves
  the client on the loading screen: its log says "CreateItem: Model …
  nor the default model could be loaded", then "Message type mismatch".
  Moonglow draws the creature without the item. Verify warns of it
  (`item-model`, `mg_rules::appearance::item_without_model`).
- **A two-digit phenotype's part** (phenotype 15, `pmh15`) takes its
  textures as a phenotype 0 part does: its own PLT on every mesh, else
  phenotype 0's by the fallback, else what its mesh names.
- **Two static placeables of one texture** keep each model's
  `NO_DISCARD` and opacity: the client's buckets do not reach across
  models.
- **A particle's size** agrees with a card of the same width and
  depth. With the measured camera on December 19 the nearer and farther
  cards were 32.07 and 27.72 pixels wide in the client, 31.72 and 27.68
  in Moonglow. The particles measured 32.00 and 28.00 in the client,
  31.64 and 27.26 in Moonglow. The earlier fit made the whole picture
  3 to 5 percent smaller.
- **The sandboxed client's CD key copy goes with its run:** a joined DM
  run with `MG_CLIENT_CDKEY` set joined its server (the character
  list), and no `cdkey.ini` was left in its scratch folder afterwards
  (`joined_dm_creator_palette`, 2026-11-25).
- **Checked:** `batch8d.rs` in `client_render` (2026-11-25).
- **Wiki:** missing (the item without a model).

### A texture replacement's new name: its material, or the old texture kept

`ReplaceObjectTexture` (and the `TextureReplace` field it saves) draws
the new name through its material. An MTR of the name with a
`texture0` supplies that texture even beside a TGA or PLT of the name.
Without a `texture0` it supplies the material over the old bitmap's
own image. A missing resource leaves the bitmap and its same-name
material in place. Both can drop a separate `materialname`, as the
[next test](#a-texture-replacement-on-a-mesh-with-a-material) shows.
A body part's own name, put on the part's meshes that name
another texture, is drawn the other way: without its material, its PLT
(`part_textures_look`, row J). This holds for creatures and dynamic placeables.

- **Checked:** `part_textures_renamed_look` (2026-11-25; six chests
  and six placeable boxes renamed by the script call, beside Moonglow's
  field), and `part_textures_look`'s row J again (group `GHIJKL`).
- **Moonglow:** `crates/mg-preview/src/lib.rs` (`replaced`,
  `Lookup::has_replacement`); a part's own name marked
  `mg_image::plt::plain_name` in `creature.rs` (`every_mesh_in`), which
  the renderer's `image_of` draws without its MTR.
- **Wiki:** missing.

### A texture replacement on a mesh with a material

A static placeable ignores texture replacements. On a dynamic
placeable `ReplaceObjectTexture` and the `TextureReplace` field act on
the mesh's bitmap. A new material (MTR) supplies its own maps and
parameters. If it omits `texture0` it draws the old bitmap's plain
image, even when there is a material of the old name. A new picture
can still be hidden by the old bitmap's same-name material. Replacing
a normal, specular or roughness map by name leaves that map alone.

A nonempty replacement drops the materials named with `materialname`
on **all** meshes of the dynamic object, including when the new name
is missing or no mesh has the old name. A material named for the
bitmap can take over.

The table has the colors of GitHub issue 59's seventeen cards (a flat
square, `selfillumcolor 1 1 1`, a red bitmap of its own name; green,
blue, and yellow test textures). "Same" is an MTR named like the
bitmap, "separate" an MTR named by `materialname`, "yellow MTR" one
whose `texture0` is yellow with no TGA of its own name.

| Card | Material | Replacement | Game |
| --- | --- | --- | --- |
| a | none | none | red |
| b | same, `texture0` the bitmap | none | red |
| c | same, `texture0` blue | none | blue |
| d | separate, `texture0` blue | none | blue |
| e | none | bitmap to green | green |
| f | same, `texture0` the bitmap | bitmap to green | red |
| g | same, `texture0` blue | bitmap to green | blue |
| h | same, `texture0` blue | `texture0` to green | blue |
| i | separate, `texture0` blue | bitmap to green | green |
| j | separate, `texture0` blue | `texture0` to green | red |
| k | separate, `texture0` blue | material name to green | red |
| l | none | bitmap to the yellow MTR | yellow |
| m | same, `texture0` the bitmap | bitmap to the yellow MTR | yellow |
| n | separate, `texture0` blue | material name to the yellow MTR | red |
| o | separate, `texture0` blue | bitmap to the yellow MTR | yellow |
| p | separate, `texture0` blue | a name nothing uses to green | red |
| q | same, `texture0` blue | a name nothing uses to green | blue |

- **Checked:** the reporter's Linux results for these 17 cards and
  Moonglow's 40-card `client_render` test `replaced_materials`
  (2026-12-19, Linux). The same colors came back three times each for
  ASCII and compiled models, by field and by script. The two meshes
  on one object lost their separate materials together. Four static
  controls kept their original colors. A shader that shows one channel
  of each map, and a parameter that changes its output, distinguish a
  new material from a change of diffuse image alone. One prediction
  was corrected after the run. With both kinds of old material, an
  empty new one showed the original red image. A second set of
  controls confirmed the difference from a missing new name, which
  showed the old bitmap's blue material.
- **Moonglow:** `mg-preview` (`replacements`) keeps the object's pairs
  apart from the editor's own renames. `mg-render` (`replaced_material`)
  applies the object's pairs before looking up the material's slots.
  `replaced_moonglow` checks both shader choices. With Shaders off the
  map-reading shader does not run. Those cards show the diffuse color,
  including the card with a zero roughness map.
- **Wiki:** missing.

### Flails, a rider's shield, the chain's scale and a bodak's tail, read in one run

One client run (2026-12-01; a generated area, the camera the script asks
for), judged by rules fixed and hashed before the run. Every prediction it
was asked came out; one camera, one run, stock models only.

- **A heavy flail, a light flail and a morningstar** held by a man, and the
  stinger's flail, are drawn in the pose of the item's own `default`
  animation, not at rest.
- **A rider's tower shield** (`pmh3`, a skeleton without `lforearm`) is not
  drawn; the same man's on foot is, as Moonglow draws it.
- **A goblin and a tanarukk** play a supermodel's supermodel's animation at
  the chain's scale, not at their own (creatures, as "An animation played
  through a chain of supermodels is scaled by each link" has it for
  placeables).
- **A bodak's tail** (a skeleton without a `tail` node) is not drawn.
- **Three stock placeables with two see-through meshes** (two `plc_x0_vfl`,
  static and dynamic, a dynamic `plc_j08`) have those meshes in the order
  Moonglow draws them in and not in the order it did before 2026-11-28
  (b78c80d6's parent, drawn at the same camera). That the two codes differ
  there through that commit is inferred: every change between them was not
  read.

What it doesn't show:

- A swing, a tail's place, a wrong creature in the bodak's place, whose arm
  or hand holds an item, and any other camera.
- The flails' and the stinger's answers rest on pictures of the body's idle
  alone. One of the stinger's eight pictures was left out of its figures.
- The bodak's answer rests partly, and the placeables' wholly, on bounds
  set after Moonglow's figures were seen, or of no record. The eight
  pictures of the placeables show no variation. Of the pixels that tell the
  two orders apart below the ground's line, 99% of the first vase's, 95% of
  the last's and all of the gravestone's are nearer Moonglow's; the last's
  5% is not explained. Above that line the test's sky (below) is in the
  way, and the judge counts it.
- The placeables' judge had one correction, made after its first attempt
  had been tried on the pictures of both codes and before any client
  picture: it asks for the cards first, and so only refuses more.
- **The rider's body** was 0.688 like Moonglow's where 0.6 was asked. The
  judge takes pixels 40 or more from the sky's color, and the test's own
  view has the fog off, where the sky is black, as in Aurora; the client's
  is the area's fog color, (104, 126, 145), as Moonglow's is with the fog
  on. The horse's dark hide was lost against black. Counted against
  anything not black it is 0.969; what is left is the edges and the neck's
  turn in the idle. Read after the run.
- The runner had a fault: it looked for the client's launcher by another
  path than the test writes, so its log says that no client was started,
  and its stops for a deadline or a void run could not have acted. The
  looks for other clients held, and no stop was needed.

- **Checked:** game client, `client_render.rs`'s `held_items` (b9b8ebd4,
  2026-12-01).
- **Moonglow:** as the client (`mg_preview`'s `Composed`: `held_pose`, and
  a part is drawn only where the base has its node; `animations_scaled`;
  `mg-render`'s see-through list). Not changed by this run.
- **Wiki:** missing.

### A creature's worn and held items reflect the area's map

A helmet, a shield and a weapon a creature wears or holds reflect the
area's environment map (its tileset's `EnvMap`, `tic01__ref01` in
`tic01`), as the creature does, not `chrome1`. A mesh whose texture is
nowhere, drawn as a white texture of alpha 0, reflects wholly, so the map
shows over all of it: a helmet's tops were gray in the client and bluish
in Moonglow until its map was the area's. A placeable's `chrome1` is the
placeable's alone. And on a placeable whose `Reflection` is `default`, a
texture's TXI `envmaptexture` naming a map is not taken: the client
keeps `chrome1` (the TXI's gradient did not show), where Moonglow
reflected the named one. A held item's top still differs in brightness
either way, from 30 below the client's to 46 above it (a shield's top:
95 82 73 in the client, 142 125 112 in Moonglow). The pictures put this
down to the pose, not the shading: each man holds his box at another
angle in the client, at his own phase of the idle animation, so the tops
face other parts of the map. The sides match to a level or two, and the
Shaders switch changes nothing.

- **Checked:** `chrome1_helmet_reflection_look` (2026-11-25; a worn
  `helm_241` box, a held shield and a held long sword, with
  `MG_CHROME_HELD`; the variants `chrome1` and `ref01-gradient`, a
  gradient over `tic01__ref01.tga`, which shows on the client's items
  and, since the fix, on Moonglow's), and `chrome1_reflection_look`
  (boxes over placeables 428 and 447, and a TXI naming a gradient).
- **Moonglow:** `crates/mg-preview/src/creature.rs` and `item.rs`
  (a worn or held part's `env_map` is `default`); the TXI case in
  `crates/mg-render/src/renderer.rs`
  (`a_texture_s_default_map_is_the_area_s_unless_the_object_names_one`).
- **Wiki:** missing.

### The player's own light in a dim area

In a dim area the client lights the scene about the player with one
more light, the player's own: for an elf, `fx_light_clr`'s
`Low_Light_Vision` (progfx.2da row 330), an ambient-only light (no N·L)
of color 0.3 0.3 0.4 and radius 11, uploaded as `lightColor` lin(0.3
0.3 0.4) = 0.0697 0.0697 0.133 with `.a` −484 (22 m squared, the
cutoff multiplier 2 at work). It hangs 0.64 m ahead of the player along
its facing and 2.65 m up, and turns with it. It is there while the
area's ambient and diffuse gray levels add up to less than 128, and out
from 128 (ambient 0x7C alone lit, 0x80 alone not; 0x60 with diffuse
0x1C lit, with 0x20 not; 0x08 with 0x74 lit, with 0x78 not; read with
gray light only); an
invisible player (`VFX_DUR_CUTSCENE_INVISIBILITY`) carries none. In a
dark area (ambient 0x080808, no diffuse) it is nearly all the light
there is: a box that reflects wholly drew its top 23.7 25.9 37.2 in the
client against 4.0 4.0 4.4 in Moonglow's area view, which places no
player, and the floor about the player 17 against 4. With the vision
light made black in the client's override the client drew that top 4.0
4.0 4.3, Moonglow's own; with the same light given to Moonglow's scene,
Moonglow drew it 23.4 25.5 36.6, with the Shaders switch on and off
alike. So the renderer lights as the client does, and nothing else
(the scene color floor, the area's ambient, fog, the tonemap, the
material's emissive) differs; the whole-picture difference fell from
5.7 to 1.3 of 255 from the client's camera, from 9.3 to 2.1 looking
west. Under the sun the light is out and nothing changes; in the
readings' sunless light (ambient 0x606060) it is on and accounts for
the last few levels (a top 45.8 to 50.1 against the client's 50.2).

- **Checked:** `chrome_reflection.rs` (2026-11-26, 89.8193.37):
  `MG_CHROME_PAINT=lights` (`numLights` 1 in the client, 0 in Moonglow,
  at every ambient from 0 to 0x7C), `light0`, `light0a`, `light0world`
  (the place, the player turned with `SetFacing`), `falloff`, and
  `MG_CHROME_AMBIENT` for the rule; the prediction run with
  `MG_CHROME_PLAYER_LIGHT=off`. Held by
  `the_player_s_light_lights_a_dark_scene` (client, ignored) and
  `an_ambient_only_light_lights_a_reflecting_mesh_from_either_side`
  (render).
- **Moonglow:** the area view places no player; since 2026-11-26 its
  Lighting popover's **Player's light** (off by default, the owner's
  ruling) gives this light to the module's start location, in the area
  that holds it, following it as it is moved or turned
  (`mg_area::player_light`, carried by `View::player`); it casts no
  creature shadows, as the client's casts none (below). The readings
  give Moonglow's side the same light where the client's player is seen
  (`client_render/readings.rs`, `player_light`, which calls it).
- **It casts no shadow** [CLIENT] (`batch6_player_light_shadows`,
  2026-11-27, 89.8193.37): the vision model `fx_light_clr` holds a
  second light beside the ambient one, `AuroraLight01`, black with
  `shadow 1` (radius 50, `shadowradius` 15), which was predicted to
  cast the shadows of the creatures about the player. It does not: four
  commoners 3 m about the player in a dim field at night (no moon
  shadows) cast nothing at Creature Shadow Detail Best or Fast (darker
  by 0.001 at most), and with a lamp post 5 m east of the player the
  lamp casts the four commoners' shadows and the player's, as it does in a
  bright area where the vision light is out (0.38 to 0.39 north and
  south of the commoners, 0.21 west of the west one): the vision light
  takes no lamp's place as the light nearest the player. (The vision
  model's black light casts nothing, and the client counts one light
  where the vision model is on, `numLights` 1: the ambient one.) The light
  that casts the creatures' shadows about a player
  (`batch6_player_light_at_night`) is one the player is given, a light
  effect. Held by `batch6_player_light_shadows` (client, ignored) and
  `the_player_s_light_takes_no_lamp_s_place` (render).
- **Unread: colored area light.** The rule was read with gray ambient
  and diffuse only. For colored light Moonglow takes the mean of the
  three channels' sums (the light on while ambient plus diffuse,
  averaged over red, green and blue, is under 128): it is the read rule
  for gray light in whichever byte order, and it calls a deep blue night
  (moon ambient 0x000060, diffuse 0x000040: blue alone 0xA0, the mean
  53) dim, as it looks. The other choice, the brightest channel's sum,
  would put the light out there. Neither is checked against the client;
  a reading with colored ambients (`MG_CHROME_AMBIENT` given a color, the
  `light0` count) would settle it. Nor is another race's vision light
  read (a dwarf's darkvision, a human's default): the player of
  `+TestNewModule` is an elf.
- **Wiki:** [Area Lighting](https://nwn.wiki/spaces/NWN1/pages/38174907/Area+Lighting)
  says the player always carries a light (darkvision, low-light or a
  default) and [progfx.2da](https://nwn.wiki/spaces/NWN1/pages/38175071/progfx.2da)
  names its rows; neither gives its place, that it is ambient only, or
  that a bright area puts it out.

### The game's shaders and Moonglow's own in stock interiors

With the game's stock shaders, the area view draws an interior the same
with its Shaders switch on and off, and as the client does: in seven
stock interiors (`tin01`, `tic01`, `tdc01`, `tdm01`; 2 to 111 lights,
torches and placeables) the two pictures were 130 pixels of 786,432
apart, by at most 4 of 255, and within 2.5 to 15 of 255 of the client's
(where it was furthest, the client leaves out rooms the player's tile
doesn't see, which Moonglow draws, as Aurora does). The client's post
effects (bloom, high contrast, vibrance, sharpening, ambient occlusion:
on by default) make its picture a little more saturated (0.02 to 0.07 of
the HSV saturation) and no darker; High Quality and Performance differ
by a level or two. What does change the switch's side alone is a hak's
or the override's shader include: The Domains of Dread's
`inc_lighting` (Tjured's diffuse wrap) draws an interior a tenth darker
with the game's shaders, and the client draws it so too.

- **Checked:** `area_lighting_look` (with `MG_CLIENT_SETTINGS=owner` and
  `default`, `MG_AREA_HAKS=tdod_shaders`, `MG_MUTATE` showing the game's
  programs draw), and the area view itself:
  `a_stock_interior_looks_alike_with_the_shaders_on_and_off` in
  `crates/mg-ui/tests/app/drawing.rs`.
- **Moonglow:** `crates/mg-render/src/game.rs`.
- **Wiki:** missing.

### The lit check's pink on Heed's Vulkan

The lit check (`mg_render::probe::probe_lit`) draws a red BC1-textured
quad, seen from straight above in the default area light. On this
machine (Radeon RX 9070 XT, Mesa RADV) the stock `vslit`/`fslit` and
Moonglow's own shader both draw its middle [204, 56, 56]: the green and
blue are the stock program's white specular light (its specular color
is white for a red albedo at the default specularity 0.04, metallicness
0). Heed's Radeon RX 580 through AMD's Vulkan driver 25.5.1 drew it
[212, 133, 133] with the game's programs (2.13.1). That is exactly the
stock program with `fNdotV` (the normal against the view) zero, as if
the surface were seen edge on: the Fresnel term at a grazing angle
raises the environment specularity from 0.04 to 0.29 (`mix(1, 0.04,
sqrt(0.55))`), which takes the red light down by the same factor (0.6
of linear light times 0.71, against 0.96) while the diffuse light is
unchanged. Forcing `fNdotV = 0.0` in `inc_lighting` here draws [202,
116, 116]; with the view vector also lying in the surface's plane,
[208, 127, 127].

Nothing Moonglow feeds the program differs by driver: every uniform
block is zeroed on the CPU and then written (the members the contract
leaves zero among them; filled with 1.0 instead they draw [255, 220,
220]), the lights past a draw's count read the table's zeros and the
check has none, naga zero-initializes private and function variables and
reads `OpUndef` as zero, wgpu zero-fills buffers and textures, the
environment, noise and missing slots are bound to white 1×1 textures,
the zero vertex inputs (`vWeight`, `vIndex`) are read only for skinned
meshes, every read of the storage buffers is in bounds, and nothing in
the program's path divides by zero or normalizes a zero vector for this
view. What does change the program is the load order: the check read
`vslit`, `fslit` and their includes as the area view does, from
`override/`, `development/`, a Workshop item and the module's haks
first, and The Domains of Dread's `inc_lighting` shows builders do
replace it. Whether Heed's machine had such a copy or its driver
computes the view vector wrong is not known. The check now draws the
game's own copies (`Assets::game_shader`, the keys' copy) and names any
copy the load order puts over them in its debug-log line, with the
colors each shader drew.

A second builder's card settled which (November 2026): Philos's Radeon
RX 480 through AMD's Windows Vulkan driver, on a release that draws the
game's own copies (the notice's "in the wrong colors" came with them,
50a13f63), drew the same [212, 133, 133] at the same pixel, on every
start. Both cards are Polaris; the stock programs give that pink there
and nowhere else seen, so it is the driver's, not a builder's include.
Moonglow's own shader draws right on both, so the views are drawn by it
there; the notice can be hidden on that GPU, driver and backend (**Don't
Show Again**).

- **Checked:** `the_lit_check_draws_with_the_game_s_programs` and
  `a_builder_s_include_leaves_the_lit_check_to_the_game_s_own`
  (`crates/mg-corpus-tests/tests/hlsl.rs`, pictures in
  `target/test-output/lit-check/`), 2026-10-29. Heed's machine: not
  reproduced (waiting on him: `docs/deferred.md`, "Heed's interiors'
  lighting").
- **Moonglow:** `crates/mg-render/src/probe.rs`, `assets.rs`.
- **Wiki:** missing.

### What a custom shader gets of its mesh

A material's custom vertex program reads each of the model's texture
coordinate sets by the engine's names: `tverts` as `vTcIn`, `tverts1`,
`tverts2` and `tverts3` as `vTcIn1`, `vTcIn2` and `vTcIn3`. A set the
model doesn't have reads zeros (not `tverts`). The MTR's `parameter int`
and `parameter float` lines fill the uniforms of their names; a map the
MTR doesn't name is not bound (its `textureNBound` 0), for a custom pair
as for the stock ones, and the stock include's own defaults follow from
that (specularity 0.04, roughness 0.55, no height or glow). A mesh gets
tangents only where its model has them or a render hint is given (the
model's, or its MTR's `renderhint`); without, `vTangent` and
`fHandedness` are zeros, and the stock include's normal mapping in a
custom pair draws the mesh black (the tangent frame of a zero vector).
A static placeable is drawn the same as one that isn't. (Up to 2.5.3
Moonglow fed every mesh zeros for `vTcIn2` and `vTcIn3`, which drew a
builder's walls one flat, grayish color where his shader picked
`tverts2` or `tverts3`, and made tangents for every mesh: Heed's
report.)

- **Checked:** `custom_shader_uvs_look` (2026-10-25): cards in a `tni01`
  interior whose four sets each cover one stripe of a texture of gray,
  red, green and blue stripes, drawn by a custom pair that picks the set
  by `parameter int nUvmap` and moves it by float parameters (Moonglow's
  own pair, and the builder's), the normal map alone, every map, with a
  render hint and without, static and not. The mean color of each card
  of one stripe in the client and in Moonglow's area view agree within
  0.6 of 255 (set 2: client (18.5, 77.3, 17.7), Moonglow (18.6, 77.4,
  17.7); before, Moonglow (33.7, 33.5, 63.5), what (0, 0) samples,
  saturation 0.47 against 0.77), the cards without a render hint black
  in both; the cards of the whole texture (set 0, and the stock pair's
  for comparison) within 3.4, the stripes' edges filtered a little
  otherwise. `MG_UV_PAINT=bound` painted each card with its bound maps:
  the client's and Moonglow's flags the same on every card, the whole
  picture within 0.6 of 255. Seen on Linux (radv); the black of a
  normal map without tangents (the stock include normalizing a zero
  vector) was not seen on Windows or macOS.
- **Moonglow:** `crates/mg-render/src/model.rs` (`Vertex`: `uv1` to
  `uv3`), `crates/mg-render/src/game.rs` (`attribute`).
- **Wiki:** the MTR page and the 1.74.8159 notes say the sets link to
  `vTcIn1`…`vTcIn3`; what a set the model lacks reads, and that a mesh
  without a render hint has no tangents, are missing.

### Static placeables stand upright

A placeable turned about all three axes stands as its file says; a
static one is drawn upright and at full size whatever its file says
(the server still holds the transform: `GetObjectVisualTransform`
reads it back, see "Visual transforms, as the game reads and draws
them").

- **Checked:** `placeables_look`, `visual_transforms_look`.
- **Moonglow:** `crates/mg-area/src/lib.rs` (`takes_visual_transform`);
  Verify's `static-transform` warning (`crates/mg-module/src/doctor.rs`).
- **Wiki:** missing.

### What a visual transform's rotations turn

The rotations of a visual transform (`RotateX`, `RotateY`, `RotateZ`;
Aurora's and Moonglow's Adjust Location call them X, Y and Z Rotation)
are not about the axes they are named for. X Rotation turns the model
about its upright axis (as Bearing does, counter-clockwise seen from
above), Y Rotation tips it about its own X axis (east at Bearing 0; a
positive angle brings its top south), and Z Rotation leans it about its
own Y axis (a positive angle brings its top east). The game makes them
in that order from the outside in: the model is leaned, then tipped,
then turned. It is scaled by `ScaleX` alone, the same every way
(`ScaleY` and `ScaleZ` change nothing; the script's `SCALE` is one
number), and the translation moves it along the object's own axes,
turned by its Bearing but not by the rotations. A builder's mirror at
Bearing 89.63 with X Rotation -50.8 stands upright, turned on its stand.

- **Checked:** `visual_transforms_look` (mirrors, and chairs whose
  backs show the way they turn, each axis alone and in pairs, in the
  client beside Moonglow's view).
- **Moonglow:** `crates/mg-area/src/lib.rs` (`VisualTransform::matrix`);
  the area view's tilt rings set Y and Z Rotation
  (`crates/mg-ui/src/area_view.rs`). Up to 2.5.3 Moonglow turned the
  model about X for X Rotation, about Y for Y and about Z for Z, and
  scaled each axis by its own field: it laid such a mirror flat.
- **Wiki:** missing; the Lexicon's constant table says only "X-axis
  Rotation".

### A door's, placeable's or item's turn is cut to a tenth of a degree

The game client draws a door, a placeable or an item turned to a tenth
of a degree, and the server's float arithmetic often puts the turn just
under the tenth it was given, so the client draws it a tenth short: a
Bearing of 90° (0x3fc90fdb) is drawn at 89.9°, 2° at 1.9°, 179° at
178.9°, while 15°, 30°, 45°, 91°, 180° and 270° are drawn as they are
(about three in five whole degrees lose a tenth). Two 5 m panels placed
end to end at Bearing 90° are each turned 0.1° about their middles, so
their ends miss each other by 8.7 mm: a step, and a crack where the
area behind shows (issue 65). The server keeps the turn whole
(`GetFacing` reads 180.000000000 for that Bearing; the walkmesh lies at
it). A visual transform's rotations are not cut: Bearing 0 with X
Rotation 90 is drawn at 90°, and Y and Z Rotation stand panels up
flush.

The arithmetic, reproduced bit for bit for 118 Bearings (the angle
functions are the C library's `sinf`, `cosf` and `atan2f`, and every
step is a 32-bit float): the server holds a door's or placeable's turn
as the quaternion of `s, c = sinf, cosf(Bearing · 0.5)`; the turn it
sends is `atan2f(2c·s, 1 − 2s²)`, made degrees by `· (180 / π)`,
plus 360 when under 0, and cut (`trunc`) at `· 10`. An item's comes
from its `XOrientation` and `YOrientation` (x, y) as `atan2f(−x, y)`,
the same way after. The client takes that number of tenths (it makes
the angle's vector without a library call, and its quaternion from
`atan2f` of it). A creature's turn reaches the client whole.

- **Checked:** `orientation_look` in client_render.rs: a cube per
  case, drawn by the client with `inc_standard.shd` patched to paint
  each cube with the entries of its own world matrix
  (`m_view_inv * m_mv`), read back from the picture to 0.00002°
  (Bearings 0 to 99 whole, tenths about 90°, 181 to 270, the issue's
  cases); a preload shim logging the client's own `sinf`, `cosf`,
  `sincosf` and `atan2f` calls showed the quaternion, the vector and
  the cut vector the client gets, for placeables, doors, items and
  creatures. `panels_look`: the issue's two panels, a crack at the seam
  in the client and in the area view (none before the fix), none for
  its second case.
- **Moonglow:** `crates/mg-rules/src/placement.rs` (`client_turn`,
  its tests hold the 118 readings), `crates/mg-area/src/lib.rs`
  (`AreaObject::client_rotation`; `model_transform` draws with it,
  `transform` keeps the file's turn for the walkmesh). Up to 5.20.0
  the area view drew the file's turn, flush.
- **Wiki:** missing. Measured with the Linux client and its built-in
  server; a server on another system's C library could cut a few turns
  otherwise.

### A TGA's origin bits are ignored

The game takes a TGA's rows and columns as stored: neither the top-left
origin bit (5) nor the right-to-left bit (4) changes the picture.

- **Checked:** `placeables_look` with `MG_TGA=16`.
- **Moonglow:** `crates/mg-image`.
- **Wiki:** missing.

### Two-sided faces, cut-outs and decals

A face is drawn from its front only, whatever its texture's TXI says
(`blending punchthrough`, `decal 1`, both or none). An MTR with
`twosided 1` shows it from behind too, lit as its front is, and the
texture's `blending punchthrough` still cuts it out. `decal 1` is drawn
unlit: as bright in an area lit 0x101010 as by day.

A texel is cut out where its alpha is 0.2 or less (`fAlphaDiscardValue`),
whatever the TXI says and with an MTR or without. What is left of a
cut-out (`blending punchthrough`, [Which TXI makes a mesh a
cut-out](#which-txi-makes-a-mesh-a-cut-out)) is drawn solid; of any
other texture, blended.
A cut-out whose mesh's alpha is under 1 is drawn solid and cut all the
same (a disc of `alpha 0.5` opaque, a quarter lighter than the plain
one: `reading_see_through_cut_out`, 2026-10-30); a transparency hint
changes nothing.

- **Checked:** `cutouts_look`; the cut with `MG_DISCARD=1`, which paints
  each surface with the value through a patched `inc_standard.shd`.
- **Moonglow:** `crates/mg-render/src/renderer.rs` (`Slots::twosided`).
- **Wiki:** not compared.

### Which TXI makes a mesh a cut-out

The client takes a mesh to be a cut-out (`blending punchthrough`) by
the TXI of the name it binds, its bitmap: with a bitmap naming a
texture, that texture's TXI (with an MTR named by `materialname` too,
read with the MTR's texture the bitmap's; one naming another texture
is unread);
with a bitmap naming an MTR, the TXI of the MTR's name (`name.txi`
beside `name.mtr`), whatever its texture's TXI says. Such a mesh is
solid where it is kept, `transparencyhint 1` or not and the MTR's
`transparency 1` or not; a mesh whose MTR's texture alone has the TXI is
blended by its texels' alpha, as one of no TXI. Every card is cut at
the same alpha, 0.2: on each, ten of its 16 bands are left, the first
of alpha 52/255, and the one of 50/255 is cut.

- **Checked:** game client, `client_render/soft.rs`'s
  `reading_punch_cut` (ten cards, each read as solid or blended against
  a bar behind it; the reading asserts what was seen), and
  `reading_soft_depth` with `MG_SOFT_KIND=punch` (the hint's cut-out
  cards hide the water and the particle behind them), 2026-11-27.
- **Moonglow:** since 2026-11-27 (`crates/mg-render/src/renderer.rs`,
  `Renderer::surface` and the pass a draw takes), either shader. Before,
  the hint made a cut-out blended, and the TXI was read from the MTR's
  texture: five of the ten cards differed. Mean difference from the
  client's picture, of 255, before and after, the Shaders off and on:
  `reading_punch_cut`'s cards 21.8 to 20.6 and 22.5 to 21.3 (each card
  now as the client's), `reading_soft_depth`'s placeable (`punch`)
  37.7 to 25.7 and 37.9 to 25.2. Test
  `a_cut_out_with_a_transparency_hint_is_solid`; the reading asserts
  Moonglow's cards against the client's.
- **Wiki:** missing.

### Texture filtering by TXI

A texture's own TXI says how it is sampled. `filter 0`: the nearest texel,
near and far, and far of the nearest level alone (its levels are kept).
`mipmap 0` (with `filter 1` or no `filter`): linear near, and far the
nearest texel of the first level. Both: nearest near and far, of the first
level. A DDS's stored levels follow the same rules as a TGA's made ones.
On a mesh and on an emitter's particle alike. Where a bitmap names an MTR
the image's TXI (the MTR's first texture) gives it, not the TXI of the
MTR's name, unlike a cut-out ([Which TXI makes a mesh a
cut-out](#which-txi-makes-a-mesh-a-cut-out)). An alpha of 51 of 255 is
cut, 52 kept, on a lit mesh and with `decal 1`, of a TGA and of a DXT5 DDS.

- **Checked:** game client, `client_render/filter_run.rs` (2026-12-01,
  89.8193.37): sixteen cards facing the camera, read by a script written
  before the run, three pictures alike. Predicted wrong: that `mipmap 0`
  without `filter 0` samples its level linearly far. Not shown: a tile,
  another machine (an oblique angle: the next point). A card of
  `filter 0` alone, far (a gray of any level), says nothing of the levels;
  the DDS of one, whose levels are told apart, reads one level alone.
- **At a slant:** game client, one run (the scene:
  `client_render/slant_run.rs`, 2026-12-01, 89.8193.37; three pictures,
  alike on the quads below), read by a script written before the run. Of
  a texture with `filter 0` and `mipmap 0`, with `filter 1` and
  `mipmap 0`, or with `mipmap 0` alone, the client takes one nearest
  texel at 60 and at 75 degrees, and at 75 degrees also where a pixel is
  under a texel across and over one along. Anisotropic filtering is on
  in it: a texture without a TXI is averaged from a smaller footprint
  than its level's, and a DDS of colored levels shows level 1 where the
  long side asks for a farther one. So no anisotropy with nearest
  (below) is as the client draws. Predicted wrong: that `mipmap 0` would
  be linear near at the slant. *Same class, not the same pixels:* 3,254
  of these quads' 84,420 pixels (3.9%; 6.6% of one quad at most) take
  another texel than Moonglow's. Mapped after the reading, and no part of
  it: each lies within 0.110 texel (0.066 pixel) of a texel border, and
  of the 45,743 pixels 0.12 texel or more from one, none differs.
  Moonglow's own picture is the calculated nearest texel at every pixel.
  That it is the two renderers' rounding of where a pixel lies is
  inferred. Not shown: another card or driver, the client's 1x, 4x and
  16x settings, a tile, a moving camera.
- **Moonglow:** since 2026-12-01 (`mg_render::renderer::Filtering`), both
  paths; before, every texture was linear, and one of `mipmap 0` linear
  far too. The sampler is the first texture's for all of a mesh's slots,
  as clamping is, and has no anisotropy with nearest (wgpu refuses it).
  Tests `a_texture_is_sampled_by_its_image_s_txi` and
  `filter_run_as_the_client_drew_it`, which holds the pictures to the
  client's but in six parts. The three near ones are texels' edges on
  pixels' middles (measured: each differing pixel lies on an edge, and a
  shift of a fiftieth of a pixel clears it). That the far ones of cards
  C, D and E (160 of 380 pixels each) are the same is inferred: there no
  shift clears them.
- **Wiki:** the keys, not what each does far.

### A compiled mesh's index list is drawn, and tiles fade about the player

Where a compiled mesh's index list has more triangles than its face
list, the game draws the list (its first triangles are the faces): most
of Forest - Facelift's cliff tiles (`ttf02`) are whole only so, their
faces alone leaving holes in the ground the client doesn't have. The
client also fades a tile's `tilefade` meshes (black caps, high cliffs,
canopies) about the player as it plays, a few tiles round them, showing
the sky through cliffs beside the player that it draws whole from 14 m
off. The toolset's Fade Geometry is not that: it leaves out every
fading mesh or none, as Aurora's does.

- **Checked:** `reading_facelift_cliffs` (2026-10-29, 89.8193.37):
  ttf02's tiles 0 to 3 beside the player, and with `MG_PC_Y=6` the
  player 14 m south of them, beside Moonglow's area view (`MG_FADE=1`
  with Fade Geometry on).
- **Moonglow:** `crates/mg-mdl/src/binary.rs` (`Mesh::drawn`); Fade
  Geometry in `crates/mg-area/src/scene.rs`.
- **Wiki:** not compared.

### Particles: kept, flip-books and ribbons

Particles an emitter keeps in its own space (`inherit`) fall the
world's way down, whatever way the emitter is turned. Kept particles
go with the object as it moves; `inherit`'s turn with their emitter's
node too as an animation moves it, `inherit_local`'s stay where they
are in the model (visual effects, "Particles kept by the emitter"). A flip-book's
first frame is the picture's top left, and its frames go along a row
and down the rows. A `Linked` ribbon is twice its particles' size
across, each piece showing its particle's frame whole.

- **Checked:** `particles_look` with `MG_PARTICLES=inherit`, `linked`,
  `linked2` (and `MG_GRID`) and `linked4`.
- **Moonglow:** `crates/mg-render/src/particles.rs`.
- **Wiki:** not compared.

### An upright particle turns to the eye

An `Aligned_to_World_Z` particle stands upright and is turned about the
world's Z to face the eye: seen from the north, north-east, east, south
and west, a still 1 m quad is as wide and the same way round each time
(103 px at the test's distance), and so is one whose emitter is turned
a quarter about Z. It keeps no fixed side, neither the world's nor its
emitter's. (A card fixed in the world beside it went from edge on to
face on, so the view did turn.) Moonglow drew it so already; its area
view matches the client's picture within 1 px each way.

- **Checked:** game client, `client_render.rs`'s
  `upright_particles_look` (2026-10-26, EE 89.8193.37), held to it there
  and in `particles.rs`'s `an_upright_particle_turns_to_the_eye`. The
  client's scripted camera takes effect only when set a second after
  the player enters: `SetCameraFacing` in the module's OnClientEnter
  itself left the client's own camera (`particles_look`'s closer
  camera, `grass_and_sky_look`'s `MG_CLOSE` and `grass_overrides_look`'s
  `MG_DISTANCE` and `MG_PITCH` are given a second after since
  2026-10-30, and `particles_look`'s numbers were taken again with it).
- **Moonglow:** `crates/mg-render/src/particles.rs` (`batches`).
- **Wiki:** MDL ASCII Emitter Nodes says the particles "face sideways
  from ground plane"; that they turn to the camera is missing.

### Motion-blurred, spinning and newborn particles

A `Motion_Blur` particle is twice its size across and streaks back
along its path from its head, brightest there and faded out at its
tail; the tail follows the particle about `0.76 × blurlength` seconds
behind, so that a streak grows with its age towards `speed × 0.76 ×
blurlength` (a 2 m/s particle 1.3 m long at 0.9 s with `blurlength` 1,
0.56 m with 0.25); with `blurlength` 0 none is drawn. A Fountain's
`birthrate` under 1 makes no particle at all (0.5 and 0.667, in an
ASCII model or one compiled by nwnmdlcomp), 1.5 makes one and a half a
second. A spinning particle (`particleRot`) starts upright and turns
that many radians a second, anticlockwise as seen. An emitter's
particles are drawn in the order they were born, the newest over the
older, whichever is nearer the eye (a rising and a falling column
alike). A lightning bolt and a `Linked` ribbon are soft as other
particles, `particleSoftness` 10 over the size.

- **Checked:** game client, `client_render.rs`'s `batch4.rs`
  (2026-10-30, EE 89.8193.37): `reading_motion_blur_length`, `_rule`
  and `_single` (columns of 12 cm squares at several speeds, birthrates
  and blur lengths, seen from the side beside green dots a metre
  apart), `reading_particle_turn_and_birth`,
  `reading_particle_spin_and_order` (the four-color texture) and
  `reading_soft_particles_of_lightning_and_linked` (the marked
  `fsparticle`). The blur's 0.76 is fitted to those streaks (within
  0.1 m but for the youngest particles), not taken from the client's
  code.
- **Moonglow:** `crates/mg-render/src/particles.rs` (`motion_blur`,
  `BLUR_SECONDS`, the Fountain's spawn, `batches`).
- **Wiki:** MDL ASCII Emitter Nodes: `blurlength` "how much a motion
  blur particles stretches"; the rule, the birthrate's floor and the
  spin's unit are missing.

### A part's own visual transform, and an item's

A creature's head (scope 254), wings (252) and cloak (243) transformed
alone are drawn as the whole object's transform is, about the node the
part hangs from (`head_g`, the wings' dummy; the cloak about the
creature's feet): scaled, turned about each axis and moved alike in the
client and Moonglow's area view; a creature of one model (the bandit)
with its head scaled is drawn unchanged. A weapon of three models
lying in an area takes 255 as the whole item, 254 as its middle model
(a sword's guard) and 253 as its top (the blade); 252 and 251 change
nothing there.

- **Checked:** game client, `batch4.rs`'s `reading_part_scopes` (with
  `MG_B4_SCOPE` 254, 252 and 243) and `reading_item_part_scopes`
  (2026-10-30), beside Moonglow's area view.
- **Moonglow:** `crates/mg-preview/src/creature.rs` and `item.rs`
  (`scope_matrix`, `Part::local`).
- **Wiki:** missing.

### A static placeable plays no animation

The client plays no animation of a static placeable: a model whose
`default` animation keys a card's position and self-illumination and a
light node's color stood still, static, where a dynamic copy beside it
played them (its light cycling red and blue over the floor). A static
placeable's emitters run (a brazier's fire and smoke, either way).

- **Checked:** game client, `batch4.rs`'s
  `reading_static_placeable_default_animation` (five pictures half a
  second apart) and `reading_static_placeable_emitters` (2026-10-30).
- **Moonglow:** `crates/mg-area/src/scene.rs` (`object_time`).
- **Wiki:** missing.

### A Custom Light's flicker plays on a dynamic placeable

The generated model of a Custom Light with a Torch flicker (a light node
whose `colorkey` is keyed in `default`, compiled to binary by
`mg_module::lights`; red 255 0 0, radius 4) flickers in the client placed
dynamic and stays steady placed static. Eight pictures 0.5 to 0.7 s apart,
the floor's red under each light (0 to 255): static 43.26, 43.22, 43.26,
43.23, 43.25, 43.24, 43.30, 43.25 (spread 0.08); dynamic 39.71, 35.38,
39.70, 36.13, 38.10, 37.52, 42.90, 38.20 (spread 7.52, 83% to 99% of the
static one's against the key table's 70% to 100%). Green and blue do not
move.

- **Checked:** game client, `batch4.rs`'s `reading_custom_light_flicker`
  (2026-11-25, 89.8193.37).
- **Moonglow:** `crates/mg-module/src/lights.rs` (`Flicker`,
  `flicker_animation`); the area view plays it as it plays any `default`.
- **Wiki:** missing.

### A helmet without its model, and bare skin over nothing

A helmet whose `helm_NNN` model isn't there is drawn as its base item's
`DefaultModel` (the bag, `it_bag`) in the head's place, and no head
under it. An armor's part 1 (bare skin) shows the wearer's own part,
and where the wearer has none (no `BodyPart_*` field: a creature of one
model given a part-based appearance) nothing: a commoner made a human
in his clothes, whose arms are part 1, has no arms. (A helmet's model
number is its EE twin `xModelPart1` first, as other part numbers.)

- **Checked:** game client, `batch4.rs`'s
  `reading_missing_helmet_model` (helmets of `ModelPart1` 1, 2 and 250
  and none) and `reading_part_scopes` (2026-10-30), beside Moonglow's
  area view.
- **Moonglow:** `crates/mg-preview/src/creature.rs`; tests
  `a_helmet_without_its_model_is_the_bag` and
  `a_creature_s_own_parts_show_where_its_armor_is_bare`.
- **Wiki:** missing.

### A PLT is replaced by name; a creature's items are not

An object's texture replacement (`TextureReplace`, which
`ReplaceObjectTexture` sets) replaces a PLT texture by its name as it
does a DDS or TGA: a human's head `pmh0_head001` replaced by a red TGA is
drawn plain red, without the object's colors, by the field and by the
script call alike. A creature's replacements don't reach the items it
wears: its helmet's `helm_001` and its cloak's `cloak_003` (both PLTs)
stay as they are, by the field or the script call.

- **Checked:** game client, `batch6.rs`'s `batch6_replaced_textures`
  (2026-11-01, 89.8193.37), beside Moonglow's area view.
- **Moonglow:** `crates/mg-preview/src/lib.rs` (`replaced`,
  `Part::item`); the Visuals page offers Select Texture for PLTs; tests
  `a_creature_s_replacements_leave_its_items_alone` and
  `visuals_page_lists_a_creature_s_plt_textures_with_a_gallery`.
- **Wiki:** the Lexicon's `ReplaceObjectTexture` asks for a "simple"
  new texture; that the old one may be a PLT, and that a creature's
  items are not reached, is missing.

### An animated part plays only the animation asked

Wings or a tail whose model lacks the animation the creature plays play
none of their own: the game's `c_wings2` (all of whose animations are a
creature's) on a human standing in `pause1` is spread as at rest, not in
its `creadyl`.

- **Checked:** game client, `batch2.rs`'s `reading_wings_without_bones`
  from the side and from behind (2026-11-01), beside Moonglow's area
  view before and after the change.
- **Moonglow:** `crates/mg-preview/src/compose.rs`; test
  `an_animated_part_without_the_animation_plays_none_of_its_own`.
- **Wiki:** missing.

### An item on the ground reflects the area's map

An item lying in an area as its own model (a small shield, base item
14, whose `Part1EnvMap` is 1) reflects the area's environment map (the
tileset's `EnvMap`: `tin01__ref01`, copper), not `chrome1`.

- **Checked:** game client, `batch6.rs`'s
  `batch6_item_env_map_own_model` (2026-11-01: the shield's model made a
  sphere of a texture of alpha 0, `inc_standard` painting each
  environment-mapped fragment with its map).
- **Moonglow:** `crates/mg-preview/src/item.rs` (`item_placed`); test
  `what_is_only_worn_lies_in_an_area_as_aurora_shows_it`.
- **Wiki:** missing.

### 15- and 16-bit TGAs

A 16-bit TGA is opaque wherever it is drawn: its top bit is no alpha,
even where the descriptor declares an alpha bit. Its five-bit levels are
`(c << 3) | (c >> 2)` as a model's texture (4 is 33, 30 is 247) and
`c × 255 / 31` rounded down as a NUI image (4 is 32, 30 is 246). Seen
once: a 16-bit TGA named only by a material's `texture0` drew as
uninitialized texture memory, and drew right in the next run, where a
mesh named it as its `bitmap` too.

- **Checked:** game client, `batch6.rs`'s `batch6_tga16_texture`
  (2026-11-01: custom programs painting the texture as sampled, its
  lowest bit and its alpha) and `nui.rs`'s `nui_readings_in_the_client`
  (2026-10-29).
- **Moonglow:** `crates/mg-image/src/tga.rs` (`color`, `read_picture`);
  test `a_16_bit_tga_is_opaque_and_its_levels_are_the_client_s`.
- **Wiki:** missing.

### A shader's includes: indented, missing, deep

The engine splices an `#include` indented by spaces or a tab, as it
splices one at the line's start. A program that includes a file that is
nowhere fails, and the client draws its meshes magenta. Includes nest at
least 1,000 deep (a chain of 1,000 files, each including the next,
compiled and drew).

- **Checked:** game client, `batch6.rs`'s `batch6_include_splicing`
  (2026-11-01, with `MG_DEPTHS` 15 to 18, 24 to 250 and 1,000).
- **Moonglow:** `crates/mg-shader/src/assemble.rs`: indentation, a
  missing include and the depth as the engine (since 2026-11-02 no
  limit: only an include of a file being spliced, a loop that would
  never end, is refused; `includes_nest_as_deep_as_the_engine_takes_them`
  splices chains of 17, 1,000 and 20,000).
- **Wiki:** missing.

### An animation played through a chain of supermodels is scaled by each link

A model playing an animation one of its supermodels owns moves the
animation's positions by its own `setanimationscale` times that of each
supermodel between it and the owner: a model of scale 2 on one of 3 on
the owner plays it at 6, and one of 1 on one of 3 at 3. The owner's own
scale doesn't count (an owner of 0.5 or of 1, alike), nor does a model's
own animation take its scale.

- **Checked:** game client, `batch6.rs`'s `batch6_supermodel_chain`
  (2026-11-01, with `MG_CHAIN_OWNER` 1 and 0.5: dynamic placeables whose
  green card the owner's `default` holds 0.4 m up).
- **Moonglow:** as the client since 2026-11-02 (`mg_mdl::animations_scaled`
  gives each animation its chain's scale; the area view, the previews,
  a part worn on them and the model viewer play it so:
  `a_chain_of_scaled_supermodels_plays_at_each_link_s_scale`).
- **Wiki:** missing.

### Custom creatures' rules read in the client, 2026-12-01

One client run of a scene of cards (retail 89.8193.37-17, a generated
area, the camera at entry), judged by rules fixed and hashed before the
run. An earlier run of it was void (its judge's camera was wrong) and
answers nothing.

- **Position keys through a chain of supermodels**, creatures of type S
  and of type P: the product of each link's scale but the owner's, on
  every axis, as "An animation played through a chain of supermodels"
  has it for placeables.
- **A body part whose node the base model lacks** (no `pelvis_g`; no
  `head_g`) is not drawn, the other parts stand in their places. For the
  head, the last part, "not drawn" and "the rest not drawn after it" look
  alike.
- **A bitmap name of 17 characters** is cut to its first 16, as one of 20
  is. A name that resolves to nothing was drawn in a look of its own, told
  from the ground.
- **Blank and whitespace lines in an ASCII skin's `weights` list** follow
  one rule on all six cards, which nwn-mdl-spec gives as its E28: an empty
  line is spacing, skipped; a line of spaces is a vertex that no bone
  weighs (its faces not drawn), wherever it stands and whatever the count
  of the rows. Until 2026-12-01 Moonglow took both alike: as a vertex, but
  as spacing before the first row and in a list that has all its rows
  without them. It drew three of the six cards otherwise. The cards are ASCII models;
  compiled ones have no such lines. Each card is four quads of four vertices, its list's lines
  by quad: A (bone a), B (bone b), S (four spaces), E (empty). The
  results are the first three quads (low is a's place, high b's):

| Card | Lines | The client | Moonglow then |
|---|---|---|---|
| SP | A S B A (12 rows) | low, gone, high | the same |
| EM | A E B A (12 rows) | low, high, low | low, gone, high |
| WS | A S B A A (16) | low, gone, high | low, high, low |
| WE | A E B A A (16) | low, high, low | the same |
| LS | S B A A (12 rows) | gone, high, low | high, low, low |
| LE | E B A A (12 rows) | high, low, low | the same |

- **`c_quiver`'s malformed `node pos=[...]` lines** (no `parent` line):
  the client draws the body and the 14 arrows' meshes (body 100%, arrows
  99% of their place). Moonglow left all 15 out and has drawn them since
  2026-12-01.

A vertex that no bone weighs in one of a quad's two triangles (card MX,
not judged in that run: its limits did not hold at the camera) was read
again on a card of its own, 2 m square, from a script's camera 6 m away
at 60 degrees (`item6.rs`, start 3, 2026-12-12): the client draws the
other triangle alone (0.537 of the square), its control of every vertex
weighted whole. A face with such a vertex is left out and the rest of
the mesh drawn, as Moonglow draws it (`vs_skinned`'s weightless vertex,
since commit aafcb4df3). Not blind: the places of the first rule's cards, of the name's card
and of four quads of the skins' row were seen in the void run's pictures,
after the predictions were fixed and before this judge was made. So it is a
verdict by fixed rules on pictures nobody had seen, of rules whose authors
had looked at others. It is of this build of the client alone. What isn't said: a client
that doesn't enter the module; tabs, comments, and blank lines after the
last row; what a compiled model does.

- **Checked:** game client, `client_render.rs`'s `custom_creature_rules`
  (2026-12-01).
- **Moonglow:** changed for both since 2026-12-01. The skins' lines are
  read as rule E has them ([below](#blank-lines-among-a-text-skins-weights)).
  The quiver's: a line inside a node that begins with `node` and whose
  second word is not letters alone is skipped (mg-mdl
  `keywords::stray_node`). Any other `node` line there still ends a block
  that lacks its `endnode`: the client was not asked about those.
- **Wiki:** missing.

### A DDS with a rippling procedure loses its picture

A texture with a TXI `proceduretype arturo` whose file is a DDS is
drawn as a flat light gray (about 89, 82, 78 over the reference room,
the same for a DDS of glowing coals and one of floor stones), its
picture lost; the same TXI on a TGA ripples the picture. The DDS itself
is not at fault: BioWare's DXT1 and DXT5, under BioWare's header or the
standard one, draw whole without the procedure. This is The Domains of
Dread's burning zombie's pallor: its glow `dd_ce3_txhotcoal` is an
additive DDS with the ripple, drawn as a gray wash over the body when
the hak's TGA of it isn't there.

Where the texture has a TGA as well, the client reads the TGA for it,
wherever the TGA is in the load order: beside the DDS in the same layer
and under a DDS of a higher one. That is the reverse of the order for
other textures, where a DDS anywhere in a class of layers wins over a
TGA. The game's `tde01_lava01` (the lava of tde01 and of the Abyss
tileset, a DXT1 DDS and a TGA both in the game's key, TXI `proceduretype
arturo` with `distort 1`) is drawn with its TGA's picture (one still
was taken: its moving was not compared); so is the same
pair in `override/`, and the key's TGA under the floor's DDS put in
`override/` as `tde01_lava01.dds`. The game ships four more such pairs:
`c_air_skin`, `c_water_skin`, `tic01_water01`, and `tin01_water02`.
The lava's DDS alone with its TXI looked not drawn in that reading (the
floor showing through the card). Read again over a backdrop of two
colors, it is drawn, and so is every DDS under the procedure: a
mid-gray at half alpha, whatever the image. The lava's DDS and the floor
stones' alike, under the lava's whole TXI or the TXI less any one of
its other groups of lines, are one color over the backdrop at one ratio:
`a` 0.493 to 0.495, the color about (130, 129, 127), beside a card of
our own TGA of (128, 128, 128) at alpha 128 read as 0.499 and (128,
128, 131). Over the floor, half of a gray of 129 and half of the floor
looked like the floor seen through. The coals and floor stones above
are this gray added by its alpha (they are additive).

Two more TXIs, each read on one card and not taken apart further: the
lava's TXI less its `distort 1` line draws nothing (the backdrop whole),
and `proceduretype arturo` alone, on the lava's DDS or the floor's,
draws a picture of the image's own (a pale swirl of it, not the gray).

- **Checked:** game client, `batch6.rs`'s `batch6_bioware_dxt1` and
  `batch6_procedure_on_dds` (2026-11-01); the TGA beside or under the
  DDS, `batch6.rs`'s `procedure_dds_beside_tga` (2026-12-07, builder
  report BR87); the gray's ratio and color, and the two single cards,
  `item6.rs`'s `item6_batch`, start 3 (2026-12-12; starts 1 and 2,
  void by their controls, read the same).
- **Moonglow, the TGA:** reads a rippling texture (not shiny water) from its TGA
  wherever it is since 2026-12-07 (mg-resman `texture_tga_first`, which
  the renderer and Tile Properties' texture list use), so the Abyss
  tileset's lava and tde01's are drawn with their picture. The lava's
  DDS alone is drawn as every DDS under the procedure is (below).
- **Moonglow:** a texture with the procedure whose picture is a DDS
  (compressed) is drawn in a gray: opaque 72 from 2026-11-02 (fitted
  so that the coals' cards drew 86 and 96 of 255 where the client's are
  83 and 92), and since 2026-12-12 the client's, 129 at half alpha
  (`renderer.rs`'s `procedure_picture` and `LOST_PROCEDURE`; Moonglow
  draws `item6`'s cards at `a` 0.502 and about (132, 131, 132)). The two
  single cards' TXIs (no `distort`; the procedure alone) are drawn as
  the rest, not as the client draws them: one card each, and no
  builder's content is known to have them. Shiny water (`bumpmaptexture shinywater` in the TXI) keeps its
  picture since 2026-11-26: the client draws The Domains of Dread's
  fountain and ttr01's pools with their DDS whole, where the gray had
  smoothed the basin's floor out of the water and made its clarity
  (the smallest mip's alpha, which `fswater` reads) opaque, so a
  shallow pool hid its shadowed floor (`client_render.rs`'s
  `tdod_custom_shaders_look` with `MG_FOUNTAIN_OVERRIDE`, `shadows.rs`
  with `MG_SEE_THROUGH_OVERRIDE`: the client's water painted by
  patched `fswater` programs). That is the game's `fswater`'s picture
  (the Shaders switch on). With the switch off Moonglow keeps the
  procedure's flat gray but takes the opacity from the center of the
  smallest mip in the same DDS. It blends the water over the scene
  without the depth refraction of the game's shader. Tested with a blue
  DDS whose finer mips are opaque, over a red card
  (`moonglow_s_own_water_draws_a_lost_ripple_in_its_gray`).
  When the DDS header gives an opaque mean and the surface reflects,
  Moonglow learns only at this step that it must blend the water.
  It projects the mesh's box onto the screen before deciding which
  draws can go together. In
  `the_nearer_ripple_stays_in_front_of_a_pool_between_two_instances`
  a red pool shows through the nearer of two copies of a ripple.
  Comparing the three boxes in different coordinate systems let the
  renderer draw both copies together and hide the red. Drawing the
  meshes separately and in batches now gives the same picture.
  The translucent placement preview also needs the floor under a
  ripple. Writing the water's depth first hid the floor. Skipping
  that step alone helped only when the floor came first in the model.
  Moonglow now draws the ripple after the floor, as it does for the
  placed object. In `a_ghost_s_reflective_ripple_keeps_its_floor_and_bridge`
  the same red shows through in either mesh order, and a blue bridge
  in front still hides both. The fountain and shrine checks in
  `game_shaders.rs` passed on Vulkan, desktop OpenGL and OpenGL ES.
- **Wiki:** missing.

### A material's Specularity and Roughness on the game's programs

The client takes none of an MTR's `Specularity` or `Roughness` lines
when the material draws with the game's own programs: written `0` or
`0.0`, `0.9` or `1`, or `Roughness 0.1` alone, a card with them and a
card without (both with a black specular map, no render hint) are the
same to the pixel. The control beside them, two render-hinted cards,
one with a white specular map, differs (5013 pixels of 6613), so a map
is drawn where the lines are not. Cards of a pair were mirror images
about the camera's middle line under one point light, read against each
other in one picture. Not read: the lines on a render-hinted card, and
`Metallicness` or `CustomSpecularColor` at all.

Under a custom shader pair, a uniform the MTR does not set keeps its
GLSL initializer only while no MTR sets it on that program: a
`uniform vec4 MgTint = vec4(1.0, ...)` multiplied into the program's
output drew a card black where its MTR had no `parameter float MgTint`
line and another card's MTR, on the same program, had one. Read again
in a start of its own (`item6q`, 12 December 2026), each card
against a reference card set to the initializer (0.4): a float and a
vec4 uniform left unset on a program no MTR sets read the initializer
(1.013, 1.004); on a program a sibling MTR sets to 0.8, they read 0
(0.000), not the sibling's value; the siblings themselves 2.008 and
2.027.

The names of the vertex and fragment programs identify a pair even
when two pairs have the same source. On December 19, 2026,
`identical_programs_keep_their_own_material_defaults` used the
same white bitmap on eight cards and named their materials separately.
Two fragment programs had identical text and declared `MgDye` with
a blue initializer. Two materials set it to red and green on the
first pair. The unset cards on that pair drew black. On the other
pair they drew blue. The last two cards checked a separately named
uniform and an explicit blue setting.

The client gave the same eight colors in both starts when we
exchanged the program names and reversed the order of the meshes.
Moonglow had drawn the two unset cards on the second pair black.
With the names included in the cache key for programs with
initializers, the RGB values in all sixteen 13 × 13 squares matched
the client exactly with Shaders on.

Checked: `client_render`'s `item6d` (paper D), one start, 12 December
2026, markers worst 0.07 pixel; every pair the same with equal MTRs.
`client_render`'s `item6q`, start 2 (start 1 void: the builder's
appearance row for the player moved the camera), markers worst 0.16
pixel, both controls read; with it a builder's FFXIV bodies, alike in
the client and Moonglow (Moonglow's pictures with the initializers kept
and zeroed 0 pixels apart, so they decide nothing).
Moonglow: `Renderer::slots` drops `Specularity` and `Roughness` for a
material drawn by the game's programs, hinted or not (the owner's
ruling), and keeps them for a custom pair, so its picture of the paper
reads as the client's. A uniform a custom pair declares with a value
holds it until a material's MTR sets it on that pair, and is zero from
then on where an MTR doesn't (`GameShaders::note_set`, the owner's rule
of 12 December 2026). Every material of a model new to the renderer is
read before the frame's draws are written, so a scene's draws agree in
any order. Moonglow's picture of `item6q` now reads as the client's:
LF0 and LV0 the initializer, SF0 and SV0 zero. The builder's bodies
are unchanged (5 pixels).

### Blank lines among a text skin's weights

In a model kept as text, a completely empty line among a skin's `weights`
counts for nothing. A line that holds only white space counts as a row: a
vertex no bone weighs, whose faces are not drawn. That holds before the first
row and among the rows, whether or not the list is short without them. A
short list takes the lines after it as its last rows. A compiled model has
no such lines.

- **Checked:** game client 8193.37-17, `client_render.rs`'s
  `custom_creature_rules` (2026-12-01):
  six cards, with empty lines and lines of four spaces. Tabs, CRLF and
  comments are nwn-mdl-spec's (MDL-ASCII-050, -003), not seen in the
  client. Lines after the last row are not read, and a list that takes
  `endnode` as a row is not read either.
- **Moonglow:** as the client since 2026-12-01 (`mg_mdl`'s `ascii.rs`,
  `rule_e_reads_the_clients_cards`), with `endnode` and `endlist` ending a
  list as before and comment lines skipped. The linter (so Verify) and the
  reader's notes (so compiling) name a white line there. None of the game's
  7,235 text models has one.
- **Wiki:** missing.

### A DXT1's one-bit texels are opaque black

A DXT1 block whose first color is not above its second (the three-color
mode) holds a "transparent" index 3. The game draws those texels black,
with alpha 1 to everything that reads it. That holds under BioWare's
header (3 channels) and under the standard `DDS ` one. A TXI
`alphamean 0.5` or `blending punchthrough` leaves them opaque and black.
A mesh of `alpha 0.5` draws them evenly half there, as it draws any
black texel. An environment map does not show through them. Four of the
game's 6,737 DDS files hold such texels. In `tdt01_wood04` and
`tdt01_wood05` every block is in that mode, and about a quarter of their
texels are index 3. The game draws them as their texels made black, not
holed. `tts02_gate03` and `tts02_tree01` have a few, in their smaller
levels only. The same texels in a BioWare DXT5 or a 32-bit TGA are
see-through. This was read on lit meshes with the stock lit and
environment-mapped programs. Decals, additive meshes, an MTR's
`transparency`, particles, static buckets and icons were not read.

- **Checked:** game client, `batch6.rs`'s `batch6_bioware_dxt1_one_bit`
  (2026-11-10: standing cards before a yellow board, each card's mean
  read beside Moonglow's area view).
- **Moonglow:** as the client since 2026-11-10. The texture readers give
  such a DXT1 no alpha (`mg_image::dds`, `Texture::to_rgba`), and
  `mg texture convert` and `mg texture info` take a BioWare DXT1 as
  opaque. The renderer uploads a DXT1 with such texels decoded and
  opaque, a cube map's face too (`mg_render::texture`'s
  `one_bit_texels`): the GPU's BC1 gave
  them alpha 0, and with Shaders on Moonglow cut them under a TXI
  `alphamean` or a mesh alpha and reflected through them.
- **Wiki:** missing.

### How far and how fast a texture ripples

With `distort 1`, a rippling texture's picture is pushed about by about
0.82 × `distortionamplitude` texels of the texture itself (RMS over the
picture; its 95th percentile 1.25 ×), whatever its size (64 and 128
texels alike) and whatever `defaultwidth` says (16, 64 or none, alike).
The ripple changes by about 12 texels a second at `speed` 16 and 4.5 at
4, and a picture of it is unlike itself after about 4.5 seconds. With
`distort 0` the channels are `c × channelscale + channeltranslate`: the
zombie's scale 0 and translation 1 draw white.

- **Checked:** game client, `batch6.rs`'s `batch6_ripple` (2026-11-01:
  cards of a texture whose red is its u and green its v, painted as
  sampled, the client's clock along their feet, 60 to 80 pictures over
  20 s; the texel each pixel samples less its mean over the pictures).
- **Moonglow:** as far and as fast since 2026-11-02 (`renderer.rs`'s
  `ripple_of`, `shader.wgsl`'s waves: an RMS of 8.6 texels and 95th
  percentile 12.6 at amplitude 10, 11.9 texels a second at speed 16 and
  4.6 at 4, measured as the client's pictures were by
  `a_texture_ripples_as_far_and_as_fast_as_the_client_s`); `distort 0`'s
  channels baked into the texture. Its waves are its own: they come
  apart from themselves in about a second, where the client's take 4.5.
- **Wiki:** says the amplitude is in texels; that `defaultwidth`
  changes nothing is missing.

### A light's shadow fades with the distance along the ground

A creature's shadow from a lamp is laid over the picture as black of
an alpha that falls off with the floor's distance from the lamp along
the ground, whatever the area's light, the lamp's color or its radius:
alpha = ShadowOpacity/100 × (√(r² − h²) − d) / r, held to 0 and 1 and
no more than the plane's fade up the screen, where `r` is the light's
`shadowradius` (a placeable's light, `fx_placeable01`, 15), `h` the
height of the place it casts from over the floor (the light's
`LightOffsetZ` plus its `verticaldisplacement`: a lamp post's 3.87
and 3) and `d` the floor's distance from the light. It reaches
nothing where the source is `r` away, where the shadow volumes end: a
lamp post's shadow is 0.69 dark 3 m out, 0.52 at 5, 0.26 at 9 and
gone past 13.3 toward a corner of the client's plane, 12.5 between two. The client's alpha, read with `fs_shadowplane`
patched to paint its vertex alpha, is the darkness the picture shows
(1 less Best over Off, within 0.01), so a light's shadow is as dark
in a bright area as in a dim one. The lamp's share of the light, which
Moonglow darkened by from 2026-11-02, matched only in the room it was
read in (0x303030): it gave 0.48 against the client's 0.38 in a dim
field and 0.11 against 0.39 in a bright one.

| Case (ttr01, night, lamp post) | 3 m | 5 m | 7 m | 9 m | 11 m |
|---|---|---|---|---|---|
| ambient and diffuse 0x000000 to 0xC0C0C0 (six), a warm colored one, a white and a red lamp, radius 15 | 0.69 | 0.52 | 0.40 | 0.26 | 0.13 |
| ShadowOpacity 50 | 0.34 | 0.26 | 0.20 | 0.13 | 0.06 |
| `shadowradius` 30 | 0.87 | 0.79 | 0.72 | 0.66 | 0.59 |
| `shadowradius` 12 | 0.57 | 0.36 | – | 0.04 | 0 |
| `verticaldisplacement` 0 | 0.75 | 0.61 | 0.46 | 0.34 | 0.21 |

The rule was written from the first two runs and predicted a third
before it was run (within 0.04 at every distance, most within 0.02:
`shadowradius` 25 at 3, 5, 9 and 11 m 0.84, 0.76, 0.60 and 0.52
against 0.84, 0.74, 0.58 and 0.50; the light 9 m up 0.60, 0.47, 0.20
and 0.07 against 0.61, 0.43, 0.18 and 0.05; a blue lamp in a blue
area at opacity 70, `shadowradius` 18, lifted 1 m 0.56, 0.48, 0.32
and 0.25 against 0.55, 0.47, 0.31 and 0.23; ogres in place of
commoners 0.69, 0.56, 0.29 and 0.16 against 0.67, 0.54, 0.26 and
0.14). Over every pixel of the eleven cases' shadows it is 0.024 from
the client's alpha (root mean square) and 0.019 darker on the whole,
about 0.3 m of distance, not settled by these pictures. Read with the
plane's own world positions painted (2026-11-28, `batch10_plane_world`,
no camera fitted), each shadow runs under the rule by an amount of its
own (0.003 east to 0.045 southwest, the same along it), and every pixel
is fitted to 0.003 to 0.006 by the rule from a source 0.15 to 0.26 m
east and 0 to 0.08 m north of the lamp's light, of radius 14.5 for
15: the same with the lamp post turned 90 and 180 degrees and the
camera turned to face east, so in the world, not the lamp's model's
or the view's. That is the plane's shape: over each shadow the alpha is
flat in the world (fitted to 0.0011, the pictures' own steps), its
gradient 1/14.2 a metre and turned toward the middle of a 40-degree
sector: the client's plane under a light's shadows is a fan of nine
triangles about the light, corners east of it and every 40 degrees on,
its alpha the rule's at the corners and blended between, so that
between two corners the distance is longer than the straight one, by
up to `1 / cos 20°`. Taken so, every pixel of the five rings is the
client's to 0.0016 to 0.0020 (by the straight distance, 0.016 to
0.019), and each shadow within 0.003. In the replays of
`batch6_lamp_shadow_levels`, a `shadowradius` of 25 or 30 leaves one
shadow darker in the client than the fan gives, the commoner 10.5 m
south-west (0.56 against 0.51), not read. How many
creatures in a lamp's reach cast at once is not settled (of eight ogres
in a row, eight shadows by eye, six runs of darker columns counted; the
picture was not kept), and a light the player is given (`VFX_DUR_LIGHT_WHITE_20`)
casts the shadows of the creatures about the player; the player's
vision light casts none ("The player's own light in a dim area").

- **Checked:** game client 89.8193.37, `batch6.rs`'s
  `batch6_lamp_shadow_levels` (2026-11-28: eight commoners 2 to 12 m
  round a lamp post seen from overhead, sixteen cases, the plane's
  alpha and Best against Off; the table above is the plane's alpha by
  the metre, – where no shadow lies that far out), with Moonglow's Fast
  and High beside each;
  `batch3.rs`'s `reading_light_shadows` (an ogre 1.5 to 12 m from a
  lamp post in a 0x303030 room: 0.50, 0.53, 0.38, 0.21, 0.11 and none
  at 11, where the plane's fade, about 0.5 there, holds the near ones
  down), `batch6_light_shadow_casters`, `batch6_player_light_at_night`.
- **Moonglow:** since 2026-11-28 `crates/mg-render/src/shadow.rs` lays a
  light's shadow by that alpha at Fast (the maps) and High (the
  volumes, counted and laid light by light since 2026-11-28),
  `mg_render::light_shadow_fall`; a light's
  shadows reach its `shadowradius` from where they are cast from (they
  reached its cutoff). Beside the client within 0.035 in every case of
  `batch6_lamp_shadow_levels` made with the game's own lamp light (the
  area levels, the colored area, the lamp colors, opacity 50 and the
  ogres): 0.15, 0.38, 0.62, 0.51, 0.26 and 0.71 for the commoners 9, 6,
  3, 4.5, 7.5 and 2 m out, the client's 0.15, 0.37, 0.61, 0.49, 0.26 and
  0.68, the same at every area level, where by the share it was 0.86 to
  1.0 in the black field and 0.03 to 0.12 in the 0xC0C0C0 one; `moonglow_light_shadows` (the 0x303030 room) 0.53,
  0.53, 0.54, 0.50, 0.41, 0.32, 0.24, 0.17, 0.14 and 0.12 at 1.5, 2, 3
  … 10 m and none at 12, about 0.03 over the client's from 4 to 9 m as
  over the overhead readings, with another camera: the rule's 0.02 is
  not the overhead camera's scale. The reading the open item was found
  in, `batch6_player_light_shadows` (another camera, the commoners 3 m
  about the player), drawn again: 0.42, 0.40 and 0.25 north, south and
  west in the dim field and in the bright one alike, the client's 0.39,
  0.38 and 0.21 (by the share 0.48 and 0.51, and 0.11 in the bright
  one). Of six lamp posts (`batch6_light_shadow_ring`'s `lamps`), where
  both cast, 0.392 against the client's 0.391 (by the share 0.14 to
  0.19). A shadow takes its own light's fall where another
  casting light's reach is over it, in the client and since 2026-11-28
  at High too (`batch10_two_lamps`: two low lamp posts 10 m apart, a
  commoner between them; its shadow from the west lamp, lying 1 to 3 m
  from the east one, 0.58, 0.52 and 0.46 against the west lamp's fall
  0.59, 0.52 and 0.46 and the east one's 0.65, 0.72 and 0.78; High,
  which had counted every light's volumes at once and taken the
  darkest fall, gave 0.62, 0.68 and 0.70, Fast 0.55, 0.49 and 0.40, as High is since;
  render test `a_shadow_in_two_lamps_reach_takes_its_own_lamp_s_fall`).
  There both lamps cast, the creatures there and each other's posts, by
  night; by day one light casts (the next section). Where one object's
  shadows from two lights lie over each other, the client takes the
  darker, as Fast does and High since 2026-11-28 (the next section). A placeable's `LightColor` light is read from
  the loaded `fx_placeable01` since 2026-11-28 (its first light
  node's radius, `shadow`, `verticaldisplacement` and `shadowradius`,
  as shipped 10, on, 3 and 15: `mg_preview::placeable_light`), so an
  override of it changes the light and its shadows as in the client:
  drawn again beside the client's pictures, `shadowradius` 30 0.60,
  0.71, 0.84, 0.78, 0.48 and 0.88 for the commoners 9, 6, 3, 4.5, 12
  and 2 m out against the client's 0.60, 0.71, 0.83, 0.77, 0.45 and
  0.88, and `shadowradius` 25 and the blue lamp's (18, lifted 1) within
  0.03 but its commoner 10.5 m out to the southwest (0.12 against 0.19),
  where Moonglow had drawn the shipped light's (with `shadowradius` 30,
  0.14, 0.37 and 0.62 at 9, 6 and 3 m). A light node of a model's own reads
  its `shadowradius` (its radius where it has none, as the wiki says).
  The distance is taken over the client's fan of nine triangles since
  2026-11-28 (`mg_render::fan_distance`, in `light_shadow_fall` and
  the darkening's shader): drawn again beside the client's pictures,
  `batch6_lamp_shadow_levels`' `gray30` 0.140, 0.361, 0.604, 0.485,
  0.069, 0.697 and 0.243 against the client's plane 0.152, 0.375, 0.605,
  0.488, 0.066, 0.699 and 0.254 (by the straight distance 0.143, 0.371,
  0.615, 0.510, 0.094, 0.706 and 0.263), `batch10_plane_world`'s ring
  `a` each shadow within 0.003; test
  `a_light_s_shadow_is_blended_over_the_client_s_fan`. The commoner
  10.5 m south-west with a `shadowradius` of 25, which the replays had
  darker in the client than the fan (0.19 against 0.12), is the
  client's: painted (`batch10_plane_world` with `MG_B10_SR=25`,
  2026-11-28) its shadow lies on ground 1.78 m below its feet, and there
  the client is within 0.03 of the rule at the feet's height and
  Moonglow within 0.0045 (Fast) and 0.0039 (High) of the client; the
  replays' place was 5.9 m off on that lower ground, and every other
  shadow of the ring is within 0.001 of the rule. The figures above by
  the straight distance and the earlier per-shadow ones are medians of
  the pixels Moonglow darkens by over 0.03; over every pixel of the
  client's plane (the client's kept pictures, drawn again 2026-11-29) a
  lamp post's shadow 12 m out to the west, between two corners of the
  fan, ends with the client's: plane 0.008, Moonglow 0.000 (0.065 by the
  straight distance), and the median of Moonglow's darkness less the
  plane's, pixel by pixel, is within 0.012 for each of the 157 shadows of
  the twenty cases that have 40 pixels, at Fast and at High, with none
  darkened past the fall's end. `batch6_lamp_shadow_levels` holds 0.02,
  and `a_light_s_shadow_ends_sooner_between_the_fan_s_corners` and
  `a_lamp_s_shadow_ends_between_the_fan_s_corners` hold the far end
  without the client, in each of the fall's two copies. Beside a
  shadow's outline the two still differ (95th percentiles up to 0.7).
  Read at one commoner alone (`gray30`'s first, 9 m out): the fitted
  camera draws the ground itself about 3 pixels off there, and taking
  that shift out leaves 125 of 251 pixels darkened where the client's
  are not, mostly a rim one pixel wide (inferred: the edges'
  anti-aliasing, and a little idle pose).
- **Wiki:** says `shadowradius` defaults to the radius and that the
  "shadow fades to transparent at 50%"; the fall along the ground, and
  that it is the same in every light, is missing.

### Which lights cast the creatures' shadows: one by day, three by night

How many creatures, and how many doors and dynamic placeables, the
client casts from one light is not settled: of 24 commoners in a ring
5.5 m round one lamp post, 24 were counted by eye in a picture that was
not kept (Moonglow cast 16 until 2026-11-26, the nearest the camera's
target). Which lights cast is chosen in the whole view, about
the player: by night the `max-casting-lights` (3 as it comes, as many as
`settings.tml` says) that cast shadows nearest the player, by day only
the nearest, whatever the setting. One creature casts from two or three
of the chosen lights where they all reach it; the lights not chosen
cast nothing. Dynamic
placeables and doors cast as creatures do, from every chosen light that
reaches them; static placeables cast none; a lamp post casts none from
its own lamp, only from the others. Where one object's shadows from two
lamps lie over each other, the darker of the two is laid, not one over
the other: two lamp posts 1 m apart, a commoner 2.5 m east of them, the
pixels beyond both lamps 0.003 lighter than the darker fall and 0.229
lighter than the two laid one over the other. The distance is to
the light's place, the lamp row's `LightOffsetX` and `Y` (0.004, 0.011)
counted, which breaks a tie between lamps the same distance off. Of six
lamp posts 6 m apart in two rows, the player in the middle: by night the
two 6 m off and (14, 14), the nearest of the four 8.5 m off; by day
(20, 14) alone, the setting 3 or 2. With `max-casting-lights` 1 by
night, (20, 14) alone; with 2, the two 6 m off. In an interior room and
outside, low lamps and high, commoners and ogres alike. Two lamp posts
2.5 m either side of an ogre: by day the west one's shadow alone, from
three cameras; by night both. The camera's place changes nothing.

- **Checked:** game client 89.8193.37, `batch10.rs`'s
  `batch10_casting_lights` (2026-11-28: the plane painted with its
  alpha and the world's x and y; per creature and lamp post, the lamp
  each pixel lies beyond and the client's alpha against that lamp's
  fall; `six_ttr`, `six_tic`, `two_tic`, `two_high` and `equal_we`, by
  night, with commoners and ogres, `MG_CASTING_LIGHTS` 1 and 2; `six_tic`
  and `equal_we` by day, `MG_B10_DAY`); `batch3.rs`'s
  `reading_light_shadows` `equal_we` read again by day from three
  cameras (`MG_B3_VIEW`) and by night (`MG_B3_NIGHT`);
  `batch6.rs`'s `batch6_light_shadow_ring` (`ring`: 24 cast of 24, by
  eye in `darker.png`, picture not reopened: it was not kept; `lamps`, by day: the lamp nearest the player,
  `MG_LAMPS_DY=-3` moving which, `MG_CASTING_LIGHTS` 1 and 3 alike) and
  `batch6_light_shadow_casters` (eight ogres, every one casting),
  2026-11-26; `batch10_casting_lights`' `kinds` (two high lamp posts
  10 m apart in an interior, a commoner, a dynamic and a static armoire
  and a door between them: the dynamic armoire's shadows from both lamps
  within 0.0014 of their falls, the door's within 0.0011, the static
  armoire's none, each post's from the other lamp within 0.0005; none
  from its own, seen in the picture, no plane at the posts' feet, since
  the per-lamp reading cannot tell it, the lamp a centimeter from the post) and `overlap` (the two lamps 1 m apart), by night,
  2026-11-28. Predicted before each run (the tests' documents say
  where a prediction failed: neither the room nor the lamps' height,
  nor the camera's eye, decided; day and night did).
- **Moonglow:** since 2026-11-28 the lights that cast are the client's,
  the camera's target taking the player's place
  (`crates/mg-render/src/shadow.rs`'s `casting_lights`; by day as the
  view shows it, `mg_render::Scene::light_shadows_by_day` from the area
  view's day or night), and each casts every creature in its reach, a
  map for each (a tile of an atlas that grows, up to 4,096 maps), at
  Fast and at High: beside the client in `six_tic` by night and by day
  and `equal_we`, every commoner's and ogre's shadow from every chosen
  lamp within 0.0025 of the client's; render test
  `the_three_lamps_nearest_the_target_cast`. (From 2026-11-26 each
  creature had cast from its own nearest lamp, by the owner's ruling,
  which the ruling of 2026-11-28, "several lamps: read and match",
  replaced.) Since 2026-11-28 dynamic placeables and doors cast them
  too, and static placeables not (`mg_area`'s scene gives them
  `casts_light_shadows`, and a light the object it is of,
  `mg_render::PointLight::object`, which casts none from it), beside the client in `kinds` within 0.0016 on every
  shadow at Fast and at High. Where one object's shadows from two lamps
  lie over each other both take the darker, beside the client in
  `overlap` within 0.0003 (Fast) and 0.0000 (High; High had laid each
  over the other, 0.221 too dark, until each light's darkening went into
  a mask of the darkest, laid once after the lights); render test
  `two_lamps_shadows_over_each_other_take_the_darker`. Whether the
  client casts every dynamic placeable in a chosen light's reach,
  however many, is not settled (`batch10_casting_lights`' `ring`,
  2026-11-28: twelve armoires 4 m round one lamp post, the shadows read
  within 0.002 of the fall, but the second's under 20 pixels and the
  commoner's beside them unread, over the client's own pixels alone).
  Moonglow at High has a cap by the owner's ruling of 2026-11-28, "high
  cost for placeables: cap": each chosen light casts only the six
  placeables and doors nearest it (`mg_render::MAX_CAPPED_LIGHT_SHADOWS`,
  `Instance::light_shadow_capped`), every creature still; Fast casts
  them all. The count from frame_perf's `lamps` (three lamps, all
  three chosen by night, a commoner and 100 dynamic armoires by each,
  3440×1440, 4× MSAA, the quickest tenth, two alternating rounds,
  2026-11-28), the armoires' shadows against the same armoires casting
  none: close up 0.3 ms with two, 0.7 to 0.8 with four, 0.9 to 1.1
  with six, 1.25 to 1.6 with eight and 10.9 uncapped (Shaders on 0.65
  to 0.74, 0.9, 0.7 to 1.1, 1.6 and 11.3); the whole area seen 0.1 to
  0.3 with up to eight and 3.1 to 4.0 uncapped. Six keeps the owner's
  bound of about 1.5 ms with room; render test
  `at_high_the_placeables_nearest_each_light_cast_alone`.
- **Cost** (`frame_perf`'s `game_shaders_frames_at_144`, in process on
  alternate frames against the old path as a hook simulates it, 2026-11-26,
  about 1,500 MHz): the woods' overview and turned unchanged (6.28
  against 6.30 ms, 9.5 against 9.6, the quickest tenth; no creature
  there casts a light's shadow, so only the fixed cost is measured),
  batch6's room quicker (overview 0.82 against 0.99, close 1.23 against
  1.8: a pixel reads only the maps of its square). Under one lamp, close
  up: 0.87 ms at 30 creatures, 1.2 to 1.4 at 100, 2.8 at 500 (about 4 µs
  a creature; 2.2 with only 16 casting), the median the same. The
  creatures play their animations, so every map is drawn again each
  frame there (the timings include it); with the scene's time held
  still none is (500: 2.65 ms against 2.94). The maps past 64 are
  smaller: 512 texels up to 64 maps (a creature's for each light that
  casts it), 256 up to 256, 128 up to 1,024, 64 up to 4,096. Sixteen
  lamps of 500, close up, from 2.6 to 4.9 ms as the camera turns and
  more lamps' maps come into its squares (the quickest tenth 2.7, the
  median 4.4). High's volumes grow with the casting creatures: 4.1 ms at
  30 close up, 11.6 at 100 (2.3 with 16 casting), batch6's room as
  before (the deferred list's "Shadows"). Dynamic placeables round one
  lamp (2026-11-28, `FRAME_LAMP_PLACEABLES`, 3440×1440, close up, Shaders
  on, against a build where creatures alone cast): Fast 0.95 and 1.15 ms
  with 20 and 100 against 0.44 and 0.47, the first caster near a lamp
  costing the pass (about 0.5 ms), each more little, their maps kept;
  High 2.8 to 3.0 and 6.6 ms against 0.44 and 0.48, the volumes' fill.
- **Wiki:** missing.

### The grass's material: linear colors, and a fade by distance

The engine gives the grass's draws the `.set`'s [GRASS] ambient and
diffuse colors made linear (ttr01's 0.5, 0.6, 0.3 as 0.218, 0.325,
0.071), no emissive, and a diffuse alpha that falls with the tufts'
distance from the camera, batch by batch: about 0.94 at 17 m, 0.87 at
18, 0.79 at 19, 0.71 at 20, 0.56 at 22.5 and 0.49 at 24 (about
`(32 − d) / 16`), which `inc_standard` multiplies into the tufts' alpha.

- **Checked:** game client, `batch6.rs`'s `batch6_grass_material`
  (2026-11-01, `fsgrass` patched to paint each; `fade` paints the alpha
  beside the distances from the camera and from the player, which it
  doesn't follow).
- **Moonglow:** the colors as the engine's; the alpha 1, by decision:
  the area view draws grass to the far edge of the view, its camera
  farther off than the game's (the deferred list's M5).
- **Wiki:** missing.

### A see-through cut-out is lit through from behind

A mesh of `alpha 0.5` with a cut-out texture is drawn opaque, but lit
as see-through: the game's lighting passes `1 − alpha` of the light
falling on its back through it (`inc_lighting`'s
`LIGHT_TRANSLUCENCE_VALUE`, the fragment's alpha the mesh's times the
texel's), so a disc lit from behind is a quarter lighter than the same
disc of alpha 1 (its lighting 156 against 126 of 255; its color before
lighting the same; no blending). Moonglow's game path draws it so; its
own shader doesn't.

- **Checked:** game client, `batch6.rs`'s `batch6_cut_out_lighter`
  (2026-11-01, `fslit` patched to paint the color before lighting, the
  lighting, the alpha, and black with the fragment's alpha).
- **Moonglow:** both paths since 2026-11-02 (`shader.wgsl` weighs the
  light from behind by the alpha before a cut-out is made solid: 156,
  98, 39 of 255 beside the client's 156, 99, 40).
- **Wiki:** missing.

### A `Linked` ribbon's cell runs half a particle past the next

A ribbon's piece starts its texture's cell at its older particle and
reaches the next particle at `gap / (gap + size / 2)` of the cell: at a
metre's gap within 0.01 at particle sizes 0.15, 0.3, 0.45, 0.6, 0.9 and
1.2 m (0.93 to 0.63); at half a metre's gap less far (0.85 at 0.3 m and
0.67 at 0.6, where the rule says 0.77 and 0.63). A see-through mesh of
another model in front of a ribbon hides it, as one of its own model
does.

- **Checked:** game client, `batch5.rs`'s
  `reading_ribbon_pieces_and_order` (2026-10-30) and `batch6.rs`'s
  `batch6_ribbon_sizes` (2026-11-01).
- **Moonglow:** the cell's run as the client's since 2026-11-02
  (`particles.rs`'s `reach`); a mesh of `alpha` under 1 hides a ribbon
  behind it since 2026-11-02 (it writes its depth: "A model's meshes of
  `alpha` under 1 are drawn in its order").
- **Wiki:** missing.

### A model's meshes of `alpha` under 1 are drawn in its order

The client draws a model's meshes of mesh `alpha` under 1 in the
model's order, each blended and writing its depth: a card listed after
another and behind it is hidden where they overlap, the one listed
first, nearer, showing alone; listed the other way (the far card
first), both show. What is drawn after them (a ribbon of the model or of
another) is hidden behind them. A texture of alpha 128 on a mesh of
`alpha` 1 (no TXI) is opaque.

- **Checked:** game client, `batch5.rs`'s `reading_see_through_crossing`
  and `reading_ribbon_pieces_and_order` (2026-10-30), `batch6.rs`'s
  `batch6_ribbon_sizes` (2026-11-01: a card of another model).
- **Moonglow:** as the client since 2026-11-02: drawn in one part,
  blended, writing its depth, by its instance's place and then the
  model's order (`mg-render`'s `renderer.rs`, `GamePass::Ordered`;
  `meshes_of_alpha_under_one_are_drawn_in_model_order_writing_depth`,
  `a_mesh_of_alpha_under_one_hides_a_particle_behind_it`). Two models'
  such meshes: the next finding.
- **Wiki:** missing.

### Two placeables' see-through meshes: dynamic ones by their origins, static ones not by distance

Two dynamic placeables' meshes of mesh `alpha` under 1 are drawn
farthest first by where their instances' origins stand from the eye,
not their meshes: a card whose mesh stands 2 m before its model's
origin, nearer the eye than another card but its origin farther, is
drawn first and hides the other where they overlap. Static placeables'
such meshes are not put in order by either: of two cards (red and
blue, `alpha 0.5`) the same color is drawn first in every static pair
of a scene, whichever is nearer; the red in all ten pairs of
`batch9_see_through_statics`, the blue in all eight of
`batch8d_see_through_two_models`. Sharing a texture or a model with a
dynamic placeable changes nothing, nor where the dynamic sharers stand,
nor which is listed first in the area. Which texture goes first was
read again with each texture's cards untied (`batch9_static_order`:
seven sets of two pairs, a lone card of one texture standing apart in
five, the area's list varied, the names swapped): within each set one
texture goes first in both its pairs, but which follows none of a fixed
order by model or texture name (the set whose red card is named `_b`
drew the red first, as the set it copies), the texture listed first in
the area (two pairs listed red first, then blue: the blue first), the
texture listed last, the number of each texture's cards, or their mean
place (a lone red card far behind: the red first in one set, the blue
in another listed blue first in each pair). Not separated: where a set
stands from the eye (the sets that differ only in their listing stood
4.5 m apart), and the tiles its cards stand on (a static placeable is
merged into its tile; one set straddled x 20, the second row y 30).
Nor do the tiles decide it (`batch9_static_tiles`): two models' sixteen
pairs, wholly inside four tiles (two near the camera and two far, at the
same x; two west of it and two east), across x 20 with the nearer card on
the earlier tile or the later, and across y 30, all drew the blue first.
One order holds for two textures over the whole area, whatever their
places, tiles and list; which, no name or list rule read predicts.

- **Checked:** game client, `client_render`'s
  `batch9_see_through_statics` (2026-11-26: dynamic and static pairs,
  the nearer card's mesh before its origin, a texture shared with a
  dynamic placeable of another model, models shared with dynamic
  placeables standing either way round) and `batch8d_see_through_two_models`
  run again the same day, and `batch9_static_order` (2026-11-26: the
  set beside the tree, `x`, read in one pair only) and
  `batch9_static_tiles` (2026-11-26). Its first reading (2026-11-25) had static
  pairs of textures of their own drawn farthest first: its windows, put
  where the fitted camera puts the overlap, read the client's picture a
  few pixels off; the pairs are now read by the pixels of both colors
  over each pair's box (`batch9::mixed_pixels`), and the pictures were
  looked at.
- **Moonglow:** dynamic placeables as the client (`mg-render`'s
  `renderer.rs`, `instance_depth`;
  `two_models_see_through_meshes_go_by_their_instances_origins`). Static
  ones: the next finding, which explains this one's batches (all their
  textures opaque TGAs, of one alpha mean).
- **Wiki:** missing.

### Static placeables' see-through meshes go by their textures' alpha means

The client draws static geometry's (a tile's and a static placeable's)
meshes by texture: of two static see-through meshes (mesh `alpha` under
1), the one whose texture has the higher alpha mean is drawn first,
whichever is nearer and whichever tile or placeable holds it, and all of
them before the dynamic placeables' (which go by their origins, farthest
first). A texture's alpha mean is a PLT's 0.5;
a BioWare DDS's its header's, over a TXI `alphamean` beside it; else
the TXI's `alphamean`; else, of a picture stored uncompressed, the mean
of its texels' alpha over 255 (1 without an alpha channel: a 24-bit
TGA); of a compressed one, 0.5 with an alpha channel (DXT3, DXT5), else
1. Textures of one mean (every opaque TGA's, 1) are left to
`std::sort` over the client's whole static texture list: why three
batches of opaque cards found one texture first in every pair of a
scene and no rule for which.

Read from the client's code (`nm` and `objdump` on `nwmain-linux`, read
only, with the owner's leave as CLAUDE.md's last resort):

- `Scene::AddPartsToDrawBuckets` (0x4751d0) resets the draw buckets,
  takes `AurTextureGetOrdering()` (0x486180: `TextureIndices`,
  0x19abe10) and walks `meshbuckets` (0x19abc60) and `fadebuckets`
  (0x19abc50) in that order, adding each texture's static parts with
  `DrawBucketManager::AddPartToBucket` (0x47be30: the bucket at
  `type * 3 + kind`, then `DrawBucket::Add`, 0x47bce0, a plain append);
  only then does it sort the dynamic objects (`Gob`s, by
  `std::__introsort_loop`) and add theirs.
- `TextureIndices` is the static texture list
  (`CAurTextureBasic::m_StaticTextureList`, 0x19abe40) sorted in
  `AurTextureBuildAndStoreAll` (0x48e680) by `std::sort` (introsort
  0x490160, insertion sort 0x48ff10) with the comparator at 0x4842b0:
  `movss 0x30(%rdi); ucomiss 0x30(%rsi); seta`, the higher +0x30 first.
- `CAurTextureBasic` +0x30 is -1 from the constructor (0x487250);
  `ParseField` (0x4881e0) writes a TXI's `alphamean` there;
  `LoadImage` (0x487980, at build, after the TXI) passes it to
  `AurGetImageWrapper`, whose DDS reader writes a BioWare header's;
  `ConstructImage` (0x48a5d0) sets 0.5 for a PLT; and
  `BuildAndStoreTexture` (0x48b320), where it is still -1, takes 1.0
  (0.5 with four channels) for a compressed format, else
  `ImageGetAlphaMean` (0x4b8770: 1.0 for three channels or fewer, else
  an `f32` sum of each texel's alpha over 255 by their count).

- **Checked:** game client, `client_render`'s `batch9_static_alpha_mean`
  (2026-11-26): seven textures of distinct means from every source above
  (32-bit TGAs of alpha 255 and 245, a BioWare DDS of header 0.9, an
  opaque TGA with a TXI `alphamean 0.8`, a BioWare DDS of header 0.7
  with a TXI of 0.95 beside it, a standard DXT5 DDS, a BioWare DDS of
  0.3), names scrambled against the means, on static cards in twelve
  pairs, each with the red nearer and with the blue: the predicted
  texture, written in the test before the run, drawn first (the
  header over its TXI included). `batch9_static_alpha_mean_checks`: the
  same textures on dynamic cards drew the farther first (the reading of
  the overlaps holds with these textures), and a static card was drawn
  before a dynamic one, whichever was nearer and whichever color.
  `batch9_static_alpha_mean_in_a_model`: two cards of one static model go
  by their means too, against the model's order. (The first run's 245 TGA
  was written 24-bit, of mean 1, tying the 1.0 one, and was run again as
  32-bit.) These three tests' results are read in this record: no table
  was kept, and no picture or log of their 38 pairs (computed:
  24 + 10 + 4) is left. A PLT's
  0.5 and a standard DXT1's 1 are read, not run.
  `batch9_static_tile_alpha_mean` (2026-11-28): tiles' meshes are in
  the same order. Four tiles given models of their own (cards of the
  same textures over a floor, the area's walkmesh kept), 21 pairs
  predicted before the run: six in one tile's model (against the
  model's order and the depth), three across two tiles (against the
  tiles' order and their distance), eight against a static placeable's
  card by the means, four against a dynamic one's (the tile's first,
  whichever was nearer and whichever mean was higher). All 21 held.
  They were replayed 2026-11-29 on committed code at 2098e70a and
  e89c9cd0, 21 of 21 by both shader paths; the client's log was not
  kept, and the player's place came from a rebuilt log or an empty one
  (the same pictures). The meshes were all of mesh `alpha` on test cards
  in tile models of ours: no stock tile was compared.
- **Moonglow:** as the client since 2026-11-26 for static placeables
  and since 2026-11-28 for tiles (`mg-render`'s `renderer.rs`:
  `client_alpha_mean`, `see_through_order`, `in_client_order`;
  `static_see_through_meshes_go_by_their_textures_alpha_means`,
  `a_texture_s_alpha_mean_is_the_client_s`): the
  tiles' 21 pairs as the client's, by both shader paths, where before 10
  differed; the three placeable batches' read in this record, no table
  kept, no picture or log left. Since 2026-11-28 every kind of see-through mesh is in this
  order ([See-through meshes of every kind go in one
  list](#see-through-meshes-of-every-kind-go-in-one-list), next). Textures of one mean keep their origins'
  order (the client's `std::sort` order can't be known), and so do
  means closer than about 6e-5 (Moonglow's key holds 15 bits). As for
  the base game, no stock tile holds two textures of different means among
  meshes of mesh `alpha` under 1 (117 meshes in 113 models; `alpha` above
  0, 80 of them `ttu01`'s water). But the rule also orders hint,
  texture-alpha and MTR meshes; there two different keys occur in 6,341
  models (5,505 without water), unread in the client. (Counted
  2026-11-29 from the models alone, by the rule's own means and keys, by a
  program kept outside the repository. It counted no mesh as an MTR's, and
  put the 161 of tileset tti01 whose bitmap names one at mean 1: of the
  seven MTRs of the base game six have an image of their name,
  `tti01_iceclear`, `tti01_iceclear2d`, `tti01_icefloor`, `tti01_icetrim`,
  `oldf_head` and `oldm_head`; none of the seven names a `texture0` or
  `transparency`. The shipped modules and their haks, which that count left
  out, hold MTRs in one: `doiwd.hak`, 68, of which 58 have an image of
  their name: 56 of these name that image as `texture0`, 2 no `texture0`,
  and none another. Counted 2026-12-01.)
- **Wiki:** missing.

### See-through meshes of every kind go in one list

The client draws every see-through mesh of an object (a mesh of
`alpha` under 1, a DXT5 with `transparencyhint` or without it, an MTR
with `transparency 1`), its soft texels too, from one list in one
order: the static geometry's meshes first, by their textures' alpha
means whatever their kind ([Static placeables' see-through meshes go by
their textures' alpha means](#static-placeables-see-through-meshes-go-by-their-textures-alpha-means);
a bitmap that names an MTR counts as of the mean of the image of its own
name, where one stands beside the MTR, else of mean 1: below), then the dynamic objects by their origins, farthest first,
whatever their meshes' kinds. Within one object the meshes go in its
model's order, those with `transparencyhint` after the others; and
where an object has more than 16 of those, they go in libstdc++'s
`std::sort` order of equal keys (its introsort's median of three and
partition, then the insertion sort: 20 meshes drawn 11th, 20th, 19th
... 12th, 1st, 10th ... 2nd), which an MTR's meshes are not put in.
Where in its code the client does this is not known: the rule is the
pictures'. It was made from 72 pairs (computed: 24 + 24 + 24, the sets
`same`, `mixed` and `static`), three pictures. 13 pairs more were then
predicted from it, and 11 came out as predicted; for the other two (an
MTR's 2nd and 3rd of 20 meshes, its 19th and 20th) the rule was changed,
so that the rule had no fresh test until 2026-12-01's (below), on pairs it
was not made from. Every card is one of ours, on tcn01: no stock model or
tile was compared.

A fresh test (2026-12-01, the predictions committed before the run) came
out as follows. As the rule predicted: two MTR meshes of a 20-mesh model;
a hint of 2 and one of 1, whichever is listed first; 17, 16 and 33 hint
meshes (the 2nd and 3rd, the 2nd and 3rd, the 19th and 20th); a hint mesh
and a mesh of `alpha` under 1 of two dynamic placeables, whose nearer
mesh is 2 m before its model's origin. Not as the rule: a static mesh
whose bitmap names an MTR with a `texture0`, where an image of the
bitmap's own name stands beside the MTR. It was put by that image's mean
(0.3), neither by 1 nor by `texture0`'s (0.9): drawn after a static card
of mean 0.6, which `texture0`'s mean would have put after it, and after
one of 0.95. Only the first of the two pairs of tests tells the
image's mean from `texture0`'s. Where no such image stands, nothing new is
said. A second run the same day (`see_through_mtr`, predictions committed
before it) asked the three cases the first left, with an own image of mean
0.7 between plain cards of mean 0.6 and 0.8: the MTR names its own image
as `texture0`, names no `texture0`, or has no `transparency` (the mesh
`transparencyhint 1`). In all three the client drew the card before the
one of 0.6 and after the one of 0.8, as the own image's mean has it; 1 would have
put it first in both, 0 or 0.5 last in both. Two more sets of 40 pairs
(`client_render`, `material_means`, 2026-12-19) varied the bitmap,
`materialname` and `texture0` independently. A separate material still
left the original bitmap in charge of the order. A mean of 0.3 on the
bitmap put the card after 0.6 even with 0.9 on the visible picture.
Changing only the bitmap's mean to 0.9 put it first. A missing bitmap,
a 24-bit TGA and a PLT on an uncolored placeable all went before 0.6.
A 32-bit TGA with alpha 77 went after. DXT1 headers and TXI
`alphamean` overrode the visible pixels. An attempted rename on a
static placeable left the original order. A dynamic holder followed
the static card. Shiny water went after the card at mesh `alpha` 1
and 0.7.

The Icewind Dale water `iwd01_water01` in `doiwd.hak` uses
`vslit_nm` and `fslit_nm`. Its DDS mean of about 0.924 placed it before
0.90 and after 0.95. This held with a diagnostic material and with
the game's material. Against the nearer card alone, all 24 overlaps
predicted to hide the other card matched exactly at the center
(median of 9 by 9 pixels). The other 24 differed by 11 to 24 steps
out of 255 in at least one channel. Three captures per scene.

The four pairs of dynamic mesh against static water in
`see_through_fresh` had been unreadable under fog. On December 19 the
same test gave 0, 0, 0 and 0 mixed pixels under fog. With only `GetFog`
returning zero it gave 0, 580, 0 and 609 in each of three captures.
The original thresholds now identify water drawn over the copy that
includes the dynamic mesh. The other 36 pairs kept their results.

Still untested is the order of
static textures of one mean: Moonglow takes the depth's (the client's is
its `std::sort`'s over its whole texture list).

- **Checked:** game client 89.8193.37, `client_render`'s batch10
  (2026-11-28), cards 1 m square on placeables in tcn01, each pair read
  by its overlap's mixed pixels: `batch10_soft_kinds_in_a_model` (24
  pairs of one model, of one kind and of two; predicted the hint's and
  the DXT5's in the reverse of the model's order, seen in it, the hint
  after the others), `batch10_static_against_soft` (24 pairs, a static
  card against the other kinds and water; as predicted but the static
  MTR's), `batch10_see_through_confirmed` (13 pairs predicted from the
  first two: 11 as predicted; the two others, the MTR's 2nd before its
  3rd and its 19th before its 20th of 20 meshes, in the model's order).
  The predictions made before the first two sets and `static` were wrong
  in 12, 14 and 2 of 24. `soft::reading_soft_depth`'s two pairs that looked the
  reverse of each other were of a model of more than 16 hint meshes, as
  the `std::sort` simulation gives both. `see_through_fresh` (2026-12-01,
  10 tests of 4 pairs each, 5 controls, 4 references and their edges): one
  run, three pictures alike, the judge and its predictions frozen before.
  `see_through_mtr` (2026-12-01, eight tests of 4 pairs, two of them
  controls known from the first run, 4 references and their edges, 5
  other cards): one run, three pictures read alike, the prediction table,
  scene and judge committed before it; the judge's middle margin was
  written after Moonglow's pictures of an earlier scene of it, before any
  of the client's.
- **Moonglow:** (a static mesh whose bitmap names an MTR goes by its own
  image's mean since 2026-12-01, `own_image_mean` in `renderer.rs`; by 1
  before: of the shipped modules' 1,462 areas, 9,162 pictures, 16 differ
  by it, in iwd01's di_malador and area013, 1 to 6 pixels each at
  1280x800; tileset tti01's 161 ice meshes, the base game's only case,
  draw the same: `tti01_iceclear` reflects an environment map and keeps its
  own alpha, read in Moonglow's shader only) since 2026-11-28 (`mg-render`'s `renderer.rs`: the
  see-through key, `in_client_hint_order`, `std_sort_order`): of the
  same pictures drawn again, Shaders on 85 of 85 (24 + 24 + 24 + 13),
  off 84 of 84 read, with one unreadable at the time. The rule was
  made from 72 of them and altered after the 13 others. They cannot
  serve as independent predictions. The last was `static`'s pair 17,
  a static card behind static water. Replayed 2026-11-29 at b78c80d6,
  e9f82cbb and e89c9cd0, whose pictures of `static` with the Shaders
  off are the same byte for byte, and
  at 797a8fcd, the same file still. Pair 16, the card before the water,
  is the client's since 2026-11-30, read off by the red: Moonglow's own
  water with `transparencyhint` was drawn with the see-through meshes'
  solid parts, before every one of them, and the red was laid over it
  (103 of 255 where it is 117 over the ground; 118 since). It is drawn
  after them now, its solid parts first, as its water without the hint
  (`Draw::after_soft`), of an instance drawn whole: the ordinary water
  (all 83 of ttr01's water meshes have the hint, and 2,013 of the 2,915
  of the stock tiles, counted 2026-11-30). A soft edge before it now lies
  over what is under the water, darker where that is darker, as with the
  Shaders on. On December 19 a new run of `batch10_static_against_soft`
  with plain and marked water confirmed the order in pairs 16 and 17.
  The front card keeps its red over water, while the back card shows
  through with a much darker red. With Shaders off, the old gray
  material hid the back card. Reading the smallest mip's alpha even
  on meshes of alpha 1 and blending the water last gave a red channel
  of 58 over water against 117 on the ground in pair 17. The two
  control patches on water alone can differ in brightness because
  the floor shows through. The test checks each for a neutral color.
  All 24 pairs agree on both paths. The picture with Shaders on
  stayed byte for byte the same.
  Moonglow's own water of mesh `alpha` under 1 (ttu01's 80 water meshes,
  2 other tiles' of the stock ones) goes after them too since 2026-11-30,
  keeping its blending: no game picture, code read only (with the Shaders
  on such water is drawn after the copy, `late`, its comment naming the
  Shrine of Umberlee's). It went among them by its mean, so that a soft
  card under it was hidden where it wrote its depth first. Test
  `moonglow_s_own_water_of_alpha_under_1_is_drawn_after_the_see_through_meshes`.
  Test `moonglow_s_own_water_with_the_hint_is_hidden_behind_a_see_through_card`. The record of what the client drew first is
  `client_render/see_through_client.txt`, made by
  `tools/nwclient/see_through_table.py` from the client runs' logs,
  and the tests hold Moonglow and the client's picture to it.
  A card that was not drawn would give no mixed
  pixels either, which reads as the nearer one first: the tests look for
  each card's own color where the other does not stand. Tests
  `see_through_kinds_are_drawn_in_one_list`,
  `static_see_through_meshes_go_by_their_textures_alpha_means`,
  `equal_keys_go_in_std_sort_s_order`.
- **Grass over translucent static meshes** (December 19, 2026).
  The client draws grass after these meshes. In the rural tileset,
  a horizontal red card above a black floor let us tell the orders
  apart. The grass shader gave each blade green at half opacity.
  Over the low card a single blade left about 63 red and 128 green.
  Red drawn last would leave about 125 red. The high card hid the
  grass behind it, as a check.
  We tried mesh alpha, a translucent DDS and a transparency hint.
  Three client pictures of each kind gave 534 pixels of grass over
  red in the low sample, none in reverse and 5,401 clear red pixels
  in the high sample. Moonglow agreed on the order. The number of
  blades over the sample differed. This checks order, not tuft placement.
  `batch10::grass_order::static_cards_and_grass` checks Moonglow and
  saves the three test modules. For a replay, set `MG_GRASS_ORDER` to
  the folder holding the three `client_reading_grass_order_*` folders,
  each with the client's pictures `client_0.png` through `client_2.png`
  at 1280 by 800. Keep the pictures separate from the current run's
  output.
- **Wiki:** missing.

### The client makes an uncompressed texture's levels by plain means

The client makes the smaller levels of a texture it reads uncompressed
(a TGA) as plain means of the texels above them, a transparent texel's
color counted as an opaque one's: what a TGA keeps under its
transparent parts shows where the texture is seen small. A field of
opaque white and transparent green texels in turn (a one-texel
checker) on a card blended by the texture's alpha is light green over
the ground near (its levels 2 and 3, counted from 0) and far (its level 5),
(124, 184, 119) and (111, 163, 107), where levels weighted by alpha
would be white of alpha a half. A compressed DDS's levels are its own,
as stored.

- **Checked:** game client, `client_render`'s `batch9_soft_edge_levels`
  (2026-11-26: 32-bit TGAs of 512 texels, no TXI, on standing cards
  of `alpha 1`, 2.4 m near and 0.5 m far).
- **Moonglow:** as the client since 2026-11-26, by both of its paths: the
  levels made of RGBA (`mg-render`'s `texture.rs`, `half`) and a texture
  compressed as it is read (`mg_image::encode::compress_plain_levels`):
  (125, 184, 119) and (111, 160, 107) beside the client's pictures
  (`a_read_texture_s_levels_carry_its_transparent_texels_colors`,
  `plain_levels_count_transparent_texels_colors`,
  `a_far_soft_edge_shows_its_transparent_texels_colors`). Before, both
  weighted the colors by alpha, and the fields were gray-white. A
  texture written to a file (`mg texture convert`) keeps its levels
  weighted by alpha, which the client then draws as stored.
- **Repeated on December 19 with the measured camera.** The cards
  project to 101.4 and 15.5 pixels across. The near sample gave
  (124, 184, 119) in all three pictures. On the far card the street
  hides the lower half. A square about the projected center included
  four rows of bare street and averaged (107, 134, 94) in the client.
  We took the sample from the upper half instead, at the same
  projected coordinates in all three pictures. Every pixel in each
  square had more green than red or blue. The client gave
  (112, 171, 109) and both paths in Moonglow gave (112, 170, 108).
- **Wiki:** missing: "DDS" says BioWare used TGAs for interface
  pictures, which don't mipmap; nothing on how a TGA's levels are made.

### The client's clock starts from the machine's

The shaders' `worldtimerTimeOfDay` is the client's own world timer's
time of day: the server's time never reaches it, and the module's
start hour, day and dawn don't move it. The timer is made as the game's
services start (`CClientExoAppInternal::StartServices`, a second or so
before the player enters the area) with a day of 5 minutes an hour
(7,200,000 ms) set to 23:59:56 (10,496,000 ms, past that day's end)
against the machine's `CLOCK_MONOTONIC` (`CExoTimers::GetMicrosecondTimer`:
the time since it booted, not the wall clock, the time zone or daylight
saving); loading the module sets its minutes an hour
(`CWorldTimer::SetMinutesPerHour` from `CNWCModule::LoadModule`), which
changes the day's length but not the offset taken. So the timer is
`(10,496,000 + 7,200,000 × ⌊b / 7,200,000⌋ + t) mod (minutes an hour ×
1,440,000)`, `b` the boot clock's milliseconds as the timer was made and
`t` the milliseconds since; it follows the wall clock within a run, and
its start moves in steps of two hours of the machine's uptime. At 60
minutes an hour, the boot clock at 66,083 s: 75,304,169 eight seconds
in; the wall clock moved two hours, the same; the boot clock moved two
hours, 82,504,381, and four, 3,304,388 (past the day).

- **Checked:** the client's code (89.8193.37: `CWorldTimer::CWorldTimer`,
  `GetWorldTime`, `SetWorldTime`; `GLRender::CheckAndUpdateUniformDirtyDataForFrame`
  reads the client's timer for the uniform) and game client runs,
  `batch7.rs`'s `batch7_timer_origin` (2026-11-02; the clocks moved for
  the client alone by `tools/nwclient/timeshift.c`).
- **Moonglow:** its clock starts at 0 (`mg-render`'s `time_values`): a
  player's machine decides the client's.
- **Wiki:** missing.

### Static geometry is drawn in buckets

A tile's meshes, and a static placeable's, that share a texture are
drawn as one bucket, with the first one's (in the model's order)
`NO_DISCARD` and opacity: an opaque mesh first, a mesh of `alpha 0.5`
after it is drawn solid and not alpha-tested; a mesh of `alpha 0.5`
first, an opaque one after it is drawn half see-through and
alpha-tested. Each keeps its own program (a decal's `vsvt`/`fst`, an
environment map's `vslit_sm`/`fslit_sm`). A dynamic placeable's
meshes are each their own.

- **Checked:** game client, `batch7.rs`'s `batch7_bucket_order`
  (2026-11-02: every stock program marked, three pairs of cards in each
  order, in two static placeables and a tile's model; `MG_UNMARKED=1`
  for the opacity); `programs.rs`'s `program_choice_in_the_client` with
  and without `MG_STATIC=1` (2026-10-29), which first showed it.
  Across models: `batch8d.rs`'s `batch8d_bucket_across_models`
  (2026-11-25, 89.8193.37: four sets of two static placeables, one card
  each, both naming the set's texture, one opaque and one `alpha 0.5`,
  the models and the area's order varied; a card's `NO_DISCARD` marked
  in one run, the cards as drawn in another): every card kept its own
  `NO_DISCARD` and opacity (opaque 1, `alpha 0.5` 0) in all four sets,
  whichever model or area order. Two static placeables of one texture
  do not share a bucket: the client keeps each model's meshes apart.
- **Moonglow:** as the client since 2026-11-02, in a tile and a static
  placeable: a mesh takes the alpha of the first of its model's meshes
  naming the same textures, case not counted (`mg-render`'s
  `GpuMesh::bucket`; `static_geometry_s_meshes_of_one_texture_take_the_first_one_s_alpha`).
  Each model's meshes are kept apart from another model's, as the
  client keeps them.
- **Wiki:** missing.

### Stock tiles' buckets in an area, by day

By day, the client draws the meshes of a stock tile that share a texture as the
previous finding says: each tile model has its own bucket, with its first mesh's
alpha. This is today's order, and Moonglow's (A1).

The other hypotheses all lost:
- one bucket for the area's tiles of that texture, at its first mesh's alpha,
  whichever tile is first (Aa or Ab);
- no bucket on stock tiles, each mesh at its own alpha (A0).

The test area held three of `tdm01`'s crystal tiles: `tdm01_u04_01`,
`tdm01_u07_01` and `tdm01_u06_01`. All three name `tdm01_crystal01`, with
`alpha 0.5` on one mesh a tile. Beside them stood a control tile of our own.

Design 5's frozen run read A1 on 2026-12-02. It started the client once and took
three pictures, each only once the camera check had passed on six reference
cards. Shaders off and on agreed. The orchestrator judged a full copy of the
scratch again and got the same lines.

What decided each pair:
- `u04` alone told A1, A0 and Aa apart: 4,055 px for A1/A0, 5,272 for A1/Aa and
  1,066 for A0/Aa. No other tile repeats that reading. These are pixels where the
  two hypotheses' pictures differ, counted after the cards and every pixel the
  fog changes are taken out. A pair is decided on 400 px at the least.
- The pairs with Ab were told by `u06` (4,119 px) and by the control tile (3,812).
- `u07` told nothing where it stood.

The first day run (2026-12-01) could not tell, because of the fog:
- The client always draws the area's fog. Here it was black, from 30 m to
  `FogClipDist` 45 (see [Fog](#fog)). A `SunFogAmount` of 0 sets where the fog
  starts, not whether there is any.
- The judge drew Moonglow's pictures without fog.
- The far row's stock tiles stood 34 to 44 m from the eye, so the client drew
  them at about 0.56 of Moonglow's brightness. The near row's tiles, fogged only
  at their far edge, were at 0.97.
- Design 5 drew Moonglow with the area's fog. It kept every stock tile nearer
  than the fog's start, and judged only pixels the fog leaves alone.

At night, a tile's meshes are keyed by its night animation. The question there
is whether a keyed mesh keeps its bucket (B1), takes its own animated alpha
(B0), or takes the bucket's alpha from the file with the animation's alpha left
out (B2, with B3 meaning the animation is not played). It is not settled. The
run's only spot that the occlusion search allowed failed its doctored control.
The night waits for a design of its own ([deferred](deferred.md)).

- **Checked:** game client, `tile_bucket.rs`'s `tile_bucket_day` on the branch
  tile-order-run, which is never merged (design 5, 2026-12-02, 89.8193.37).
  - The hypotheses are `mg-render`'s `TileBucket`, on that branch only.
  - The judge's controls were asserted on Moonglow's side first: each
    hypothesis's own picture, plain and doctored; a known gain and offset;
    gains of 0.2 and 5 refused; five wrong cameras voiding; a pair cut to 399
    px voiding.
- **Moonglow:** as the client: `mg-render`'s `GpuMesh::bucket`, unchanged.
- **Wiki:** missing.

### A face casts the sun's shadow from its front only

The client casts the sun's and moon's shadows from the faces whose
front faces the light: a single face with its back to the sun casts
nothing (of two single white walls under a sun low in the west, the
one facing west casts, the one facing east doesn't). Buildings built of
single faces cast only from the sides they turn to the sun: the city's
edge tiles that face into the area (`tcn01_c02_07`, `c02_08`), their
backs to a western sun, leave the street lit; turned the other way,
they cast their long shadows. A cliff's rock face turned from the sun
leaves the ground at its foot lit. A caster out of sight still casts,
and a placeable's shadow at a cliff's top reaches the ground below it.

- **Checked:** game client, `batch7.rs`'s `batch7_wall_sides` and
  `batch7_low_sun_city_tiles` (2026-11-02), `shadows.rs`'s
  `high_shadows_beside_the_client` case `cliff` (the tileset's own
  cliff tiles). Its case `finhead` (run again 2026-11-02, Fast and High
  agreeing with the client 0.49 and 0.57) doesn't tell: the fins'
  shadows overlap in one shape, alike in both at that camera, the two
  fins turned from that sun lying 17 and 28 degrees off its light.
- **Moonglow:** as the client since 2026-11-02: the shadow map culls the
  faces turned from the sun, and High's volumes make no prism of them
  (`crates/mg-render/src/shadow.rs`, `volume.rs`;
  `a_face_casts_the_sun_s_shadow_from_its_front_only`). The city's
  street lit as the client's (`batch7_low_sun_city_tiles` drawn again
  beside its pictures: the street's brightness 55.9 against the
  client's 56.7), the wall turned from the sun casting nothing, the
  cliff's shadows agreeing 0.80 with the client's (0.62 before). A
  light's volumes of an open mesh are still cast from both sides (not
  read).
- **Wiki:** "Model Shadows" says the volumes come of a mesh's faces;
  not that a face casts from its front only.

### Grass and a tile's see-through meshes take the shadows

The client darkens grass and the see-through meshes of tiles by the
sun's shadows as it darkens the ground: their solid texels and their
soft, blended ones alike. Under a white wall's shadow on ttr01, at
Shadow Opacity 100 and the reference camera, a field of grass darkens
by 0.42 where the bare floor does by 0.45; a road decal (transparency
hint 1, most of its texels soft) by 0.39, as its ground by 0.39; a
tree's alpha-blended crown by 0.07 where its ground does by 0.16 (the
crown higher up the screen, where the plane fades). The grass also
covers a creature's feet in the client's pictures. Water takes none of its own: deep water darkens by
0.002 where its ground does by 0.37; a shallow pool darkens by 0.26,
its shadowed floor seen through it. How much of a see-through texture
is soft decides how much must be: ttr01's grass texture has 3% of its
texels solid (alpha 0.95 and over) and 10% soft (0.2 to 0.95), its
road 69% and 16%, its splotch 3% and 33%, its tree leaves 39% and 2%.

- **Checked:** game client, `client_render/shadows.rs`'s
  `shadows_look` (`MG_SHADOW_GRASS=1`) and `shadows_on_see_through`
  (ttr01's `ttr01_h01_01` beside a deep pool, a shallow one with
  `MG_SEE_THROUGH_WATER=53`, and a tall wall shading the tree with
  `MG_SEE_THROUGH_WALLS=11,31.5`), 2026-11-25.
- **Moonglow:** since 2026-11-25 (`crates/mg-render/src/renderer.rs`,
  `shadow.rs`; `mg_shader::Program::darken_by_mask`): the solid part of
  grass and of a receiver's see-through mesh is drawn before the
  shadows are laid, and the soft part after them, multiplied by a mask
  the darkening writes beside the picture ([the research
  note](research/notes_shaders.md) §G.2). Beside the client's: grass
  0.40 (0.34 to 0.36 before), the road 0.42 as its ground 0.42 (0.01
  before), the crown 0.07 as the client's (0.01 before), the road under
  the tall wall 0.45 as its ground (0.00 before); Fast and High, either
  Shaders switch. Water as the client's, the shallow pool darkening by
  0.264 with the Shaders switch on since 2026-11-26 (0.002 before, its
  floor hidden by the rippling procedure's gray: [A DDS with a
  rippling procedure loses its picture](#a-dds-with-a-rippling-procedure-loses-its-picture));
  Moonglow's own water now lets the floor show through according to
  the smallest mip's opacity. The water itself takes no shadow. Test
  `grass_and_see_through_receivers_are_darkened_in_the_shadow`.
- **Wiki:** "Model Shadows" says what casts; not what receives.

### What the framebuffer's copies hold

The client copies its picture and depth for the programs that read
them (`texFBColor`, `texFBDepth`) once a frame, after the see-through
meshes (alpha-blended cards, `transparencyhint 1`, a DXT5 with no
`alphamean`) and before shiny water and `sample_framebuffer` meshes:
the water shows those cards behind it, in color and in depth (a card
standing in a pool shortens the depth the water reads to it). A soft
see-through mesh (a DXT5 of alpha 0.5 texels with `transparencyhint
1`) standing in front of a pool hides the water behind it: the client
draws no water there, as though the mesh wrote its depth. (A 32-bit
TGA of alpha 0.5 texels on a placeable's mesh, with or without the
hint, is drawn opaque.) Which
copy a mesh reads depends on how it is drawn, not on its program:

- shiny water and a material's `sample_framebuffer` mesh read this
  frame's copy;
- a solid or `transparency 1` mesh whose program reads `texFBColor`
  reads the frame before's finished picture, its additive meshes in it
  (a card painting half its copy over red grows redder frame by frame
  and shows the green of an additive card drawn after it);
- particles read a depth copy without the water.

- **Checked:** game client, `client_render/copies.rs`'s
  `reading_copy_order` (`MG_COPY_ORDER=color`, `depth`, `particles`,
  `front`), 2026-11-26.
- **Moonglow:** shiny water and `sample_framebuffer` meshes read a
  copy holding the see-through meshes' solid parts since 2026-11-26
  (`renderer.rs`: their draws sort after them, and the copy is made at
  the first of them; test
  `the_water_s_copy_holds_the_see_through_meshes_behind_it`); particles
  as the client. A see-through mesh's soft part writes its depth since
  2026-11-26 and is drawn after the water, as the client's: the water
  is not drawn behind it ([A see-through mesh's soft texels write their
  depth](#a-see-through-meshs-soft-texels-write-their-depth)). A solid or `transparency 1` mesh reading the copy gets
  this frame's copy, not the frame before's: no program the game or
  The Domains of Dread draws reads it so ([deferred list](deferred.md),
  Settled).
- **Wiki:** missing.

### A see-through mesh's soft texels write their depth

The client writes the depth of a see-through mesh's soft texels (alpha
over its cut of 0.2 and under opaque), not only its solid ones: shiny
water and a particle behind cards of alpha 0.3 to 0.9 are not drawn
where the cards are, each blended over what lies
behind the water or the particle. It does so for a DXT5 with
`transparencyhint 1`, a DXT5 alone, an MTR with `transparency 1` and a
mesh of `alpha` under 1. So soft meshes hide each other by their order:

- within one mesh, by its faces' order: the nearer quad's faces listed
  first hide the farther quad, listed after it the two blend; a decal
  over another decal the same;
- grass tufts hide the decals under them;
- two meshes of one model: in the model's order, but for a model of
  more than 16 meshes with the hint, which go in `std::sort`'s order
  (the reading's model had more: why its hint pairs looked the reverse
  of its MTR's; [See-through meshes of every kind go in one
  list](#see-through-meshes-of-every-kind-go-in-one-list)).

A 32-bit TGA's alpha on a placeable's mesh is drawn opaque, the hint or
not, and a texture with TXI `blending punchthrough` and the hint is a
cut-out, solid, not blended ([Which TXI makes a mesh a
cut-out](#which-txi-makes-a-mesh-a-cut-out)).

- **Checked:** game client, `client_render/soft.rs`'s
  `reading_soft_depth` (`MG_SOFT_KIND=hint`, `dxt5`, `tga`, `punch`,
  `mtr`, `alpha`; `MG_SOFT_GRASS=1` with the grass on), and
  `copies.rs`'s `reading_copy_order` (`MG_COPY_ORDER=front`),
  2026-11-26.
- **Moonglow:** since 2026-11-26 (`crates/mg-render/src/renderer.rs`,
  `game.rs`): a see-through mesh's soft part (`Pass::Fringe`,
  `GamePass::Fringe`) writes its depth; the soft parts are drawn after
  every solid part and before the copy's readers, which come after them.
  Mean difference from the client's picture of the placeable, of 255,
  before and after: the hint's cards in front of the water 25.5 to
  16.3, in front of a particle 62.4 to 20.4, the pairs 15.1 to 14.8, the
  decals with the client's grass on 30.5 to 26.6; the whole placeable
  26.0 to 19.9 (DXT5 and MTR 26.2 to 19.8, mesh alpha 19.1 to 18.3, TGA
  21.2 to 20.3). The grass field under a wall's shadow (`shadows_look`,
  `MG_SHADOW_GRASS=1`) 35.0 to 34.2 from the client's, and ttr01's tree,
  road and splotch (`shadows_on_see_through`) unchanged. Tests
  `soft_texels_hide_the_water_behind_them` and
  `the_water_s_copy_holds_the_see_through_meshes_behind_it`. Left
  (both settled 2026-11-28, once the deferred list's "Soft see-through
  texels"): two meshes of one model go in the client's order ("See-through
  meshes of every kind go in one list"). Moonglow's own water (the
  Shaders switch off, or the game's water off) is drawn after the soft
  parts and the shadows since 2026-11-28 (`Draw::after_soft`; read with a
  pool without the hint, water with it only since 2026-11-30): hidden
  behind a card's soft texels as the client's (`reading_soft_depth`'s
  cards over ttr01's pool, its Shaders-off picture looked at before and
  after: the pool's gray no longer under the cards), and taking no
  shadow, as the client's deep water takes none (it is opaque, so its
  floor's shadow is not seen through it). `shadows_on_see_through`,
  Shaders off, before and after alike: deep water 0.000 (client 0.002),
  the shallow pool 0.001 (client 0.260, its floor hidden as before). Tests
  `moonglow_s_own_water_is_hidden_behind_a_soft_card` and
  `moonglow_s_own_water_takes_no_shadow`. (The punch-through texture
  with the hint, blended here then, is solid since 2026-11-27.)
- **Wiki:** missing.

### A soft particle's foot

A soft particle's fade (`fsparticle`: `sqr(clamp((GetDepth(gl_FragCoord.xy
* vPixelSize) + GetFragmentViewZ()) * particleSoftness, 0, 1))`) reads the
depth behind it (`texFBDepth`) at the pixel's middle in the client at its
default anti-aliasing (`graphics.video.anti-aliasing.mode` 0, the
default its own settings schema gives), and with anti-aliasing at one
fixed place in the pixel, a sample's of its pattern. Painted by a
patched `fsparticle` in 16 bits over a floor and over a card turned 30
degrees behind the particle (the floor's depth changes only up a column,
the card's along a row too), each mode's depths against mode 0's, by
their gradients, give where they were read, right and down, in pixels:

| Client mode | Read at (right, down) | Fade's half over the foot |
|---|---|---|
| 0 | 0, 0 | 2.65 rows |
| 2 | −0.253, +0.249 (−1/4, +1/4) | 2.89 |
| 4 | −0.126, +0.377 (−1/8, +3/8) | 3.01 |
| 8 | −0.186, +0.307 (−3/16, +5/16) | 2.95 |
| 16 | −0.190, +0.315 (as 8) | 2.95 |

What is left over the fit is 0.0002 m, the painting's step: one place
for both surfaces, so one sample, not the nearest of them (which would
move with the surface's slant) nor a mean. Mode 16 reads as 8 (eight
depth samples behind its sixteen). Over the floor the depth behind is 0
at the row the foot covers (344.98 at mode 0, against 345.02 measured
from the coverage) and grows 0.0319 m a row. The client's near plane is
0.1 m here and its far 45 m (`nearClip`, `fDepthToLinearModifier`);
Moonglow's camera gives 0.1 and 200, which changes nothing read here, as
each linearizes its own depth.

- **Checked:** game client, `client_render/batch8d.rs`'s
  `batch8d_soft_foot` (the fade painted; `MG_SOFT_FOOT_AA` for the
  mode), `batch8d_soft_foot_depths` (the floor's and the particle's
  depths and the planes painted) and `batch8d_soft_foot_offsets` (where
  each mode reads, with the card), 2026-11-28.
- **Moonglow:** since 2026-11-28 (`crates/mg-render/src/framebuffer.rs`,
  `client_depth_read`) the framebuffer's depth copy is read where the
  client reads it with as many samples: Options › Area › Anti-aliasing
  offers 1, 2, 4, 8 and 16 where the GPU takes them (`SAMPLE_COUNTS`, 4
  by default; 8 and 16 since 2026-11-28 by the owner's word, "add"; this
  machine's takes up to 8), read as the client's 0, 2, 4, 8 and 16. None
  of Moonglow's samples lies there (the standard patterns, the Vulkan
  specification's), so the
  copy takes the samples' mean (the depth at the pixel's middle over a
  surface) moved by the depth's gradient across the pixels beside it;
  where the samples are not of one plane (an edge), the sample nearest
  that place, of one surface as the client's is. For the game's programs
  and Moonglow's own particles (the Shaders switch off) alike. Read the
  same way: Moonglow 2x at (−0.257, +0.252), 4x at (−0.127, +0.373), 8x
  at (−0.196, +0.313) (the client at 8 and 16 that day: (−0.190,
  +0.315)). Sixteen samples' mean lies a 32nd of a pixel up and left of
  the middle (the pattern's samples sum to −1/2 a sixteenth each way),
  which the copy allows for; eight's and fewer's lie at the middle.
  The copy took the first sample until then, (−0.125, −0.375) at 4x:
  the foot faded 0.37 rows early (the depth behind 0 at row 346.42
  against 346.05 with one sample); for a day it took the samples' mean.
  With the earlier camera fit, the half fade on a Normal particle was
  0 against 1x 2.65 / 2.52; 2 against 2x 2.89 / 2.74; 4 against 4x 3.01 /
  2.86 (2.11 with the first sample); 8 and 16 against 8x 2.95 / 2.88
  (against 4x 2.86; Lighten within 0.04 of these). The 0.13 to 0.15 rows
  left at 0, 2 and 4 (0.07 at 8 and 16) are what was left at 0 before: 0.08 is the comparison's camera, and the
  rest within the reading's noise. Moonglow's fitted camera stood a
  meter nearer (the particle 22.10 m away against 23.10 m in the
  client), and the floor's depth grows 3% faster a row (0.0329 m
  against 0.0319), which alone puts the half 0.08 rows nearer the foot
  (2.58 rows against 2.66, from the depths). Test
  `a_soft_particle_s_foot_reads_the_depth_where_the_client_does`.

  On December 19 we repeated the comparison with the measured
  camera. Both depths now read 23.1014 m at the particle.
  In `batch8d_soft_foot_depths` the floor met it at row 344.982 in
  the client and 344.996 in Moonglow at 1×, with the half fade 2.662
  and 2.663 rows from the foot. At 4× the floor met it at 344.630,
  0.366 rows earlier than at 1×. In `batch8d_soft_foot` the Normal
  particle reached half intensity 2.65, 2.89, 3.01 and 2.94 rows
  from the edge at 1×, 2×, 4× and 8×. The first three agree with
  the client readings above to two decimal places. The fourth differs
  by 0.01 rows.

  Shiny water, which reads the same copy, is unchanged against the
  client's picture at mode 0 (`surfaces_in_the_client`,
  `MG_RUNS=unmarked`: the far water 11.2 of 255 away and the
  shiny-water card 13.8 to 13.7; the picture 16.83). Left ([deferred
  list](deferred.md), "Anti-aliasing 16× on a GPU that takes it"): 16×
  drawn and read, unchecked on this machine's GPU, which takes up to 8.
- **Wiki:** missing.

### When the client shows an area transition

The client draws an area transition trigger (`Type` 1) only with the
pointer over it, as a translucent blue fill of its outline: nothing shows
with nothing held, and holding Tab shows no transition at all (not even
Aurora's own). A click on a shown one takes the player to its
destination; a stock transition fires on the click, not on walking
across it, even a shown one. It is shown, and can be clicked, only when
both hold:

1. its `Geometry` points run counterclockwise seen from above (a
   positive signed area in X and Y). The same trigger with only its
   points' order reversed is never shown nor clickable (five runs);
2. each point is on the ground: the height the client takes is the
   trigger's `ZPosition` plus the point's `PointZ` (a trigger at
   `ZPosition` −1 with `PointZ` 1.025 is shown; at `ZPosition` 1 with
   `PointZ` 0.025 it is not).

| Points above the ground (on flat ground) | Shown |
|---|---|
| 0, 0.025 (Aurora's), 0.03 | yes |
| 0.05 | at some spots, in streaks, or not at all: unreliable |
| 0.1, 0.3, 3; −0.1, −1, −5 | no |

That table is of flat authored ground (`ttr01`). Elsewhere how far off
the client still shows a transition depends on the place, and what
decides it was not found: on a slope of Darkness over Daggerford's
`c1ar1900_lizard` a whole outline is still shown 0.6 m above its
walkmesh, not 1.0 m above nor 0.6 m below; at `c1ar0900_wildhil`'s
`AR0900_AR0700_EXIT` it is shown 0.2 m below and hidden 0.3 m below; in
XP1-Interlude's `area007` a disc was still drawn 1.0 m up (a scene with a
fight and its spells' light in it: no click there was taken, not even
on the shipped trigger). The game's own transitions there, 0.23 to
0.31 m off the walkmesh (flat outlines over sloping ground, one 0.225 m
above flat ground), are shown, and two of them took a click (the third
could not be seen from the camera). The drawn tile surface lies within
0.04 m of the walkmesh under every point of those three: it is not
what makes the difference. An outline at the walkmesh + 0.025 is shown
on every ground measured (flat `ttr01`, Aurora's captures, the three
shipped tiles). A corner alone off the ground (one of four at +0.3,
−0.3 or +0.05; two of four at +0.3) leaves the outline shown in part,
the fill missing near the corner, and clickable at its middle.

A hidden one can't be clicked either: the player walks to the ground
clicked and stands inside it. `Cursor` (0 or 1) and `HighlightHeight`
(0 or 3) make no difference to any of it. Aurora's own painted and
linked trigger, moved onto flat ground with its points left 5 m up (as
painted on its tileset's ground 5 m up), is not shown; with its points
brought to 0.025 it is.

- **Checked:** game client, `client_render/transition_outlines.rs`'s six
  ignored tests (2026-11-12; a pointer moved down a column through a
  row of triggers each differing from the first in one field, shots
  every 20 px, Tab held, clicks), with Aurora's `TT_A1`
  (`transition-triggers/07-s2-both.mod`) as the control. Rounds three
  and four (2026-11-12), in the same file: `transition_outlines_before_and_after_the_fix`
  (Moonglow's fixed build's three triggers of `after-fix.mod` shown and
  taken through; the south-east rectangle in the order 4.1.0 saved it,
  authored by the test, not),
  `transition_outlines_with_a_lone_corner`,
  `shipped_transitions_off_the_walkmesh_are_shown`,
  `shipped_transitions_on_the_walkmesh`,
  `shipped_transitions_far_off_the_walkmesh`,
  `transition_outlines_fix_clicked_and_raised_by_position`,
  `transition_outlines_by_size_off_the_ground` (on flat ground 0.3 m up
  hidden, 2 m and 6 m across, by `ZPosition` or `PointZ` alike), and
  `shipped_transitions_against_the_drawn_tiles` (the drawn surface, no
  client).
- **Moonglow:** draws and saves outlines counterclockwise and on the
  ground, and Verify's `transition-hidden` finds a transition saved
  clockwise and, as a possibility, one left at another level, every
  point more than 1 m off the walkable ground: nearer, the client's
  answer depends on the place
  ([below](#a-triggers-outline-its-points-order-its-heights-and-trigger-type);
  `crates/mg-module/src/doctor.rs`, `TRANSITION_OFF_GROUND`). It says
  nothing of the game's own modules.
- **Wiki:** missing (nothing on triggers' fields or when a transition is
  drawn).

### A replaced animation stays replaced through a state change

An object's `AnimationReplace` (the GIT's struct 11, as
`ReplaceObjectAnimation` keeps it) is not a one-time change to its idle:
the client consults it again whenever the object's state changes. Only
the resting states' animations were replaced and seen; that transitions
(`opening1`, `close2open`) and scripted plays go through it too is
inferred, not read. Six stock
doors (`t_door01`) and six stock chests (`plc_a08`) were opened and
closed by script on a rural field:

- A door whose `opened1` and `opened2` were replaced by `closed` opened
  (`AnimationState` 2, `GetIsOpen` 1) and looked shut in every picture.
- A door whose `closed` was replaced by `opened1` stood in the opened1
  pose at load (state 0), showed `opened2` once opened (state 2), and
  the opened1 pose again once closed (state 0).
- A chest whose `open` was replaced by `close` opened and looked shut. One
  whose `close` was replaced by `open` was opened, then closed, and
  looked open. One whose `default` was replaced by `open` looked open
  from load.

A door's state is 0 while closed. An opener standing on the door's +y
side (at bearing 0) opens it to 1 (`opened1`), one on its −y side to 2
(`opened2`): the panel swings away from the opener. A door opened by a
script with no opener (`AssignCommand(d, ActionOpenDoor(d))`) takes 2.
A placeable's state is saved as `Animation`, not `AnimationState`
(`ObjectToJson`): 0 at load, 75 once opened, 76 once closed. A GIT
`AnimationState` of 1 loads as `Animation` 75 and `GetIsOpen` 1.

- **Checked:** game client, `animated_objects.rs`'s
  `reading_door_states_and_a_replaced_idle` (2026-11-28, client
  8193.37-17): fourteen pictures 2 s apart, told apart by the log's
  times, since the client's window on the off-screen display can show
  the same picture for 12 s and more.
- **Moonglow:** `crates/mg-preview/src/lib.rs` (`replaced` keeps the
  whole list in `Preview::animation_replace`; `Preview::replaced_name`),
  `object.rs` (`state_idle`, `saved_state`, `placeable_state_of`),
  `crates/mg-area/src/lib.rs` (`AreaObject::set_state`) and `scene.rs`
  (`AreaScene::step` plays a keyed object's every play through it:
  `Composed::play_name`), held by `crates/mg-area/tests/live.rs`'s
  `a_replaced_animation_stays_replaced`.
- **Wiki:** missing (the door animations' names are on the Neverblender
  Quickstart page, not which state or side plays which).

### Effect models cast the sun's shadows

A visual effect's model casts the area's sun shadows as a placeable of
the same model does. A box (an opaque mesh with `shadow 1`,
classification `effect`; no stock effect model was tried) hung 2.5 m above its host by an effect (a
`visualeffects.2da` row of type D on the root hooks,
`Imp_Root_S/M/L/H_Node`) cast a full-dark shadow 5 to 9 m east under a low sun
(ttr01, sun (−1, 0, 0.5), shadow opacity 100), on an invisible
placeable and on a badger alike. In the same scene without the effect,
the box and its shadow were both gone and nothing else changed.
Placeables of the same box cast too, whether the model's classification
is `character` or `effect`.

The same effect on a 2 m pillar placeable was never drawn, and effects
applied at a location were not drawn at all, both settled since
("Visual effects: sizes, hooks and effects fired", below): the pillar
(`mg_pillar`, its hook `mg_pillar_ground`) had no `pillar_ground` node, and an effect at a location
is fired, gone before the picture.

- **Checked:** game client, `animated_objects.rs`'s
  `reading_effect_models_and_the_sun_s_shadows` (2026-11-28), with and
  without the effect.
- **Moonglow:** `crates/mg-area/src/scene/effects.rs`
  (`effect_instances`): an effect's meshes cast as what moves does
  (Creature Shadows), each by its own `shadow` flag.
- **Wiki:** missing (Area Lighting says only that bright effect lights
  cast shadows).

### Visual effects: sizes, hooks and effects fired

Which of a `visualeffects.2da` row's models the client draws, and where
and for how long:

- **Size columns.** A large target takes `Imp_Root_L_Node`, a huge one
  `Imp_Root_H_Node`, either the `M` column where its own is empty;
  every other size (tiny, small, medium) takes `M` alone. The `S` column
  is never read: a tiny badger and a small goblin drew the M stick of a
  row naming all four and nothing of a row naming S alone. A medium
  target takes no L or H (as stoneskin's rows mean). A large ogre with
  M and L drew L alone. Placeables and doors are medium. The engine's
  `GetCreatureSize` gave 1 to 5 as `appearance.2da`'s `SIZECATEGORY`.
- **Hooks by name alone.** A placeable's ground hook is `<model name
  less its first four characters>_ground` and nothing else: `aaa_ground`
  on `mgp_aaa` took the elemental shield, `mgp_bbb_ground` on
  `mgp_bbb` and no hook did not, and the model was then not drawn at
  all (not at the origin). A creature lacking the hook draws nothing
  there either: the parrot (`c_a_parrot`, a `headconjure` and no
  `impact`) drew no impact model. A creature's ground model stands at
  its origin, a door's on its `grnd` node. Not read: whether a
  creature's names match by their ending, a placeable's `_impact` and
  `_head_hit`, and a door lacking its hook (Moonglow takes them as the
  ground's rule).
- **Kept or fired.** On an object, a row of `Type_FD` `D`, `B` or no
  value applied for a duration stays (looping its model's `duration`
  after its `impact`); `F` and `P` are fired (as the NWN Lexicon says
  of `EffectVisualEffect`). At a location every effect is fired,
  whatever its duration type. A fired model with an `impact` plays it,
  then stands held at its last frame (its `duration` never played, its
  emitters still making particles) 2.9 to 3.0 s more, and goes with its
  particles: timed by a clock in the picture (a stick its impact slides),
  the shield (impact 0.97 s) and a 12 s impact alike; sticks with impacts
  of 1 and 2.5 s stood 3.4 to 4.4 and 4.9 to 5.9 s, at a location and on
  an object as instant alike. One without an `impact` stays at a
  location, its `duration` looping, never removed (seen through 9 s).
  Read wrongly before: "plays it once and goes" (the pictures' times
  were from the first picture, not from the effect) and the shield's
  particles living out after it (it was the model, standing).
- **One model a location.** Fired at a location, a row of two or
  three models draws one: the head's (`Imp_HeadCon_Node`), else the
  impact point's (`Imp_Impact_Node`), else the ground's, whatever each
  plays (fired or lasting, sticks set apart so none hid another); the
  head's stands at the location's ground as the others would. On an
  object every hook's model is drawn (a row of two on a bandit drew
  both, applied as instant or kept).
- **A duration row applied to an object as instant** with no `impact`
  plays nothing: sticks whose `duration` slid them (0.5 and 2.5 s long)
  stood still where it starts, and went with one of a 1 s impact,
  3.6 to 4.4 s after (3.4 to 4.4 s in the batch before), whatever the
  duration's length (where, fired at a location, it would stay).
- **Removed.** A model with a `cessation` plays it and goes; the
  shield's particles (`lifeExp` 2, none born after the cessation's
  first frame) were seen 1.4 to 2.4 s after it was removed, past the
  cessation's 1 s: they live out (or the model stands on unseen, its
  mesh faded). A copy with no `cessation` went at once, its particles
  with it.
- **Particles kept by the emitter.** The elemental shield's fire
  (`vdr_eleshield`: emitters `Ring01` and `Ring02` 1 m off a dummy that
  turns once a second) glows evenly all round with `inherit_local` 1
  (as shipped) or neither flag, and shows two bright spots that go
  round with `inherit` 1, the edited text or Moonglow's binary of it
  alike: `inherit` keeps the particles in the emitter's space, turning
  with it, `inherit_local` in the model's, not moved by the node an
  animation turns. On a bandit running back and forth, the ring with
  either flag stays a ring about it, and with both 0 its fire is left
  behind along the path: kept particles go with the object. (The ring's
  flames are its mesh, `Cylinder02`. Read wrongly before as all three
  flags alike.) Held still after a fired impact, the dummy stops, and
  the particles gather in two still spots whatever the flag.

- **Checked:** game client, `animated_objects.rs`'s
  `reading_visual_effects_on_hooks`, `reading_instant_effects`,
  `reading_effect_particles_and_instants`, `reading_kept_particle_flags`,
  `reading_fired_effect_lifetimes`, `reading_fired_effect_clock`,
  `reading_effect_model_pairs`, `reading_effect_sizes`, `reading_effect_hooks_and_particles`,
  `reading_effect_columns_and_places` and
  `reading_effects_fired_at_places` (2026-11-28, 89.8193.37), each
  beside Moonglow's picture of the same effects through `mg_area::Live`.
- **Moonglow:** `crates/mg-preview/src/vfx.rs` (`root_for`,
  `hook_node`, `sequence`, `lasts`, `Applied`, `model_at_location`,
  `Kind::of_cell`), `crates/mg-area/src/scene/effects.rs` and `live.rs`
  (`FIRED_HOLD`, `STILL_STAND`, `EffectDuration`: `apply_effect` takes
  the duration type since 2026-11-28; a model's particles live out after
  its cessation, `Leftover`) and `crates/mg-render/src/particles.rs`
  (`inherit_local` particles moved back as their node moves in the
  model; `Particles::stop`). Tests `a_duration_effect_applied_as_instant_is_fired`
  and `a_location_draws_one_model_of_a_row` (`crates/mg-area/tests/effects.rs`).
  Taken by analogy, not read: an `F` or `P` row on an object with no
  `impact` stands still as the duration row applied as instant did, and
  one with only `conjure01`, `cast01`, `travel01` or `default` plays it
  once.
- **Wiki:** differs. visualeffects.2da asks whether `Imp_Root_S_Node`
  works at all: it does not. Model Special Nodes says a missing node
  "should default to the root node": a missing hook draws nothing.

### Palettes of more than 176 rows

A `pal_*` texture of 256 rows in the user folder's `override` is drawn in
all of them: a color is the row of its number counted from the top (color
0 is the top row), 176, 200, 254 and 255 among them. So it is for the ten
layers of a PLT (four of the body's, six of the armor's), each in a flat
palette of its own, and for a part's own color to 254. A part's 255 is
none, and drawn in the armor's, as one with no field.

The server reads such colors from a blueprint as they are and keeps them
through `ObjectToJson` and `JsonToObject`. A script's go to 175:
`CopyItemAndModify` with 176 to 254 or 256 gives a valid copy with the
color unchanged, and `SetColor` with 176 to 256 or -1 does nothing. 255 is
refused for an armor's color. For a part's it takes the color away. -1 is
255 to `CopyItemAndModify`: it takes a part's away, and an armor's is
written as 255. So a script reaches the rows past 175 only through a
blueprint or JSON. (The server had the game's own palettes. Whether a
larger one there would let a script past 175 was not tried.)

Not shown by the run: palettes that are not flat, 24-bit ones (it was 32-bit
TGA), one with fewer rows than the color, a hak's, the inventory's icons,
the game's own color choosers, cloaks, robes, wings and tails, and other
versions of the game.

- **Checked:** game client 89.8193.37, one start on 2026-12-01 with the
  palettes, a skeleton and flat boards of our own, three pictures judged by
  a program and a specification frozen before it (judge's output sha256
  `35fd2335f6028cbdced6a2b310fa5d693a1fe3ed8eca2ee415bf16e6ed85f1ed`, the
  run's log `249146bdf89c3cb2a99cb7b6b80fbec7175c7235a6ed8a9537bbb28642f9eefb`,
  the client's `cda1eb4b14d70ca6cfe4a4713311aef613c1001492f46f037643097e80a498a4`,
  the pictures at 3 and 8 seconds
  `6e4b77c1332a7211e45aeaec248bc795dc25d4975267928fbe968dc2e16c0671`, at 15
  `947d47386664d90b92d67a67f43527a22dbfa5de33f1a221ff8c8eb57fabccd0`, the
  frozen files' list
  `1e17c47ffc48c194170ef8788c92cee8bc63fbef9171606936cfdb101b2e7325`).
  Looked at afterwards: the 14 boards are in place and none is covered. The
  picture at 15 seconds differs from the first only in the compass and, by
  at most 11 levels, in the ground. The server: `engine_palette_rows.rs`,
  which holds all of it, with the game's own palettes.
- **Moonglow:** `mg_image::plt::Plt::colorize` and the color lists
  (`widgets::palette_color`), which have the palette's rows.
- **Wiki:** wrong ([the edit](wiki-corrections/14618045-plt-palette-rows.md)):
  "always 176 (0 - 175)", "no more than 176 entries".

## Talk tables and 2DAs

### Where the game finds a custom talk table

`Mod_CustomTlk` names it without extension. The game looks in the module's
haks first, then the module, then the user's `tlk/` folder; the feminine
table (`<name>f`) is looked up separately in the same order, so a hak's
masculine table can pair with a `tlk/` folder's feminine one. Without a
feminine table, female lookups return the masculine text. The module does
not load at all when the table is missing, when the name ends in `.tlk`,
or when its case differs from the file's on Linux.

- **Checked:** engine, `engine_tlk.rs` `where_the_game_reads_custom_talk_tables`
  (8 cases).
- **Moonglow:** `crates/mg-module/src/talk.rs`, `crates/mg-resman`.
- **Wiki:** wrong: the TLK page says "Tlk files placed into a hakpak won't
  be recognized by the game" ("Content Load Order" says they are). The
  feminine order, the `.tlk` and case failures are missing.

### A talk-table entry's text counts only with its text flag

An entry with text but without flag `0x1` reads as ""; so does a
sound-only entry (`0x2`) and a row past the end. Custom StrRefs are
`0x01000000` + row.

- **Checked:** engine, `engine_tlk.rs`.
- **Moonglow:** `crates/mg-tlk/src/lib.rs`.
- **Wiki:** missing (the TLK page also calls TLK "a GFF file").

### A localized string's own text goes before its StrRef, in any language

A localized string (CExoLocString) with a StrRef and text of its own
shows its own text, not the talk table's line: an item named by custom
StrRef 16777219 with its own English text reads as that text in an
English game. Its own text in another language does too: with only a
French text beside the StrRef, an English game names the item by the
French text. Only a string with no text of its own, in any language,
reads its line. Moonglow's text typed into the talk table therefore
takes the string's own text out, and keeps a string with another
language's text in the file.

- **Checked:** engine, `engine_tlk.rs`
  `a_typed_name_is_read_from_the_custom_talk_table` (an item blueprint's
  `LocalizedName`, by `GetName` on the item created).
- **Moonglow:** `crates/mg-module/src/talk_range.rs` (`in_line`,
  `other_languages`), `crates/mg-ui/src/talk_typed.rs`.
- **Wiki:** missing: the GFF page says a CExoLocString holds a StringRef
  and strings, not which is shown.

### Line ends: plain in talk tables and localized text, CRLF in comments

Every talk table of the install is plain LF: of the strings with a line
end, English `dialog.tlk` has 2,408, German 3,714 (3,731 in
`dialogf.tlk`), French 2,056, Spanish 2,012, Italian 2,006, Polish 2,267,
and not one `\r` among them. GFF text in the game's data is mostly
CRLF: of the 15,116 CExoString and CExoLocString texts with a line end
in the base game's blueprints (BIFs) and the official campaigns' `.nwm`
modules, 13,925 are CRLF and 1,191 LF (conversations 3,721 to 248,
`.gic` comments 9,129 to 0; item descriptions 140 to 256 and module
descriptions 0 to 14 the other way). No one text mixes the two, and
none has a lone `\r`. The game shows both kinds.

What Aurora (EE) writes for a line typed into a text of one line goes by
the kind of field, not by that data: a plain LF in a localized string
(CExoLocString: the module's description, a placeable blueprint's
Description, a conversation line's Text), CRLF in a CExoString (a
conversation line's Comment, a blueprint's Comment). Saving a blueprint
also makes every line end of its comment CRLF, typed in or not (one
stored with LF came back CRLF). Both kinds of field are the same
control in Aurora's forms (a VCL `TMemo`, a Windows edit control, which
gives CRLF), so the plain line end is Aurora's own doing, not Wine's.
Aurora writes no talk table.

- **Checked:** the install (89.8193.37), each string's bytes counted, by
  a script reading the TLK entries and the GFF fields of every
  extracted blueprint and `.nwm` resource. Aurora (89.8193.37, on the
  oracle, 2026-10-26): a line typed into each of those fields of a
  module and saved (capture `line-ends/typed.mod`); test
  `crates/mg-ui/src/text.rs` `a_new_line_takes_the_line_end_aurora_writes`.
  That the fields are `TMemo`s was read from Aurora's decoded form
  resources (the oracle's `uiinv/forms.json`); that an edit control's
  text has CRLF line ends is Windows' documentation, not measured here.
- **Moonglow:** text fields show plain line ends and store the text's
  own, line by line (`crates/mg-ui/src/text.rs` `with_line_ends_or`); a
  line typed into a text of one line gets LF in a localized string and
  a talk table (`with_loc_line_ends`), CRLF in a CExoString and a
  script (`with_line_ends`). What is not typed in keeps its line ends,
  a blueprint's comment too.
- **Wiki:** missing. The 1.87.8193.35 notes say carriage returns had
  been drawn as question marks (among the NUI fixes).

### NUI text fields have no page keys

The game's NUI text field of several lines (`NuiTextEdit` with
`bMultiline`) takes neither Page Down nor Page Up: its caret stays where
it is and its text doesn't scroll, while the arrow keys move the caret
a line.

- **Checked:** the game client (89.8193.37, sandboxed on the off-screen
  display, 2026-10-26): a window with a text field of 60 lines, its
  value watched; a letter typed after each key, the bind read back in
  the module's NUI event script, showed where the caret was.
- **Moonglow:** the NUI Creator's preview (Interact) draws a NUI text
  field as the game's, without page keys
  (`crates/mg-nui-preview/src/preview/text_controls.rs`); Moonglow's own
  text fields of several lines have them (`widgets::page_keys`).
- **Wiki:** missing (the NUI pages don't name the keys a text field
  takes).

### An empty quoted 2DA cell keeps its place

`""` is an empty cell in its column, not skipped (Beamdog's
`random_hostile.2da` row 10 relies on it).

- **Checked:** engine, `engine_2da.rs` `engine_reads_quoted_empty_2da_cells_in_place`.
- **Moonglow:** `crates/mg-2da/src/lib.rs`.
- **Wiki:** the 2da page says a blank quoted field is blank, not that it
  keeps its place. `nwn_twoda` gets this wrong (see below).

## Haks and resources

### Haks over 2 GiB

A resource whose data *starts* at 2³¹ bytes or later in a hak is missing to
the game (a 2DA reads empty, a script doesn't run); one that starts before
is read whole, even if it ends past the mark. A lower hak's copy does not
take over: the game finds the name in the higher hak, fails, and stops.

- **Checked:** engine, sparse 2.1 GiB haks, `engine_big_hak.rs`
  (`the_game_reads_nothing_that_starts_past_2_gib_in_a_hak`,
  `past_2_gib_a_lower_haks_copy_doesnt_count`).
- **Moonglow:** `crates/mg-resman/src/container.rs`, `crates/mg-erf`, the
  content doctor's `erf-size` check.
- **Wiki:** "Resource Limits" and "HAK" give only a 2 GB size guideline
  because "the Toolset… doesn't read past 2GB".

### A hak's folder outranks its place in the list

A hak in the user's `hak/` folder outranks one in the install's `data/hk/`,
even when listed later in `Mod_HakList`. `ResManGetAliasFor` returns
`DEVELOPMENT:`, `OVERRIDE:`, `HD0INSTALL:data/<key>` for the keys and
`CURRENTGAME:<module>` for the module's resources.

- **Checked:** engine, `engine_resman.rs` `resolution_matches_engine`.
- **Moonglow:** `crates/mg-resman/src/lib.rs`, `install.rs`.
- **Wiki:** "Content Load Order" lists user haks above install haks, but
  its hak-order section says only that the first listed wins. The alias
  strings are not documented.

### The body parts the creation screen offers

Character creation's Appearance offers the same body parts to every
race and gender, from no table: part 1 of every part but the belt, the
shoulders and the robe (0), and, by its Tattoo choice (16 patterns),
part 2 of the chest (the pattern's first bit), the biceps (its second),
the shins (its third) and the forearms (its fourth); the thighs have no
tattoo. Its Body offers the phenotypes of ruleset.2da's
`CHARGEN_ENABLED_PHENOTYPES` (a bit each; 5, phenotypes 0 and 2, in the
game's). parts_*.2da is not read. The game's pregenerated characters
are made so (parts 1 and 2 on those parts alone, 0 on the belt and
shoulders).

- **Checked:** the client's code (89.8193.37:
  `CCharacterAppearancePanel::PostAttachmentInitialize`,
  `HandleTattooNextButton`, `HandleBodyNextButton`) and the install's
  pregenerated characters (`data/lcv/*.bic`); the screen not driven.
- **Moonglow:** What the Module Uses (`mg_preview::usage`'s
  `players_choose`).
- **Wiki:** "Character Generation and Levelup" names Head, Tattoo, Body
  and Clothing, not what each offers.

### A woman's inventory icons: armor's, not cloaks'

The base game has a woman's inventory icon of every armor part a man's
has: 182 `ipf_` PLTs beside 182 `ipm_` (belt 17, chest 63, pelvis 39,
robe 11, left and right shoulders 26 each). Of cloaks it has the man's
alone, `icloak_m_001` to `icloak_m_016`, and no `icloak_f_`: a cloak's
icon is the man's whoever wears it.

- **Checked:** the resources, counted by name in the install's load order
  (`nwn_resman_extract -p ipf_`, `-p ipm_`, `-p icloak`), 2026-10-26.
- **Moonglow:** `crates/mg-ui/src/images.rs` (`item_icon_names`,
  `item_icon_on`: a layer without a woman's picture is the man's), shown
  so with Options › General's Show armor and cloaks on a woman.
- **Wiki:** "cloakmodel.2da" names the icon `icloak_m_NNN` and says
  nothing of a woman's; the armor parts' `ipf_` and `ipm_` icons are not
  named in the mirror.

### What the game plays as music and as sounds

The game decides what a sound is from its bytes, but which names it looks
under, and which forms it plays there, differ between music, ambient
sounds and `PlaySound`. Every row below is firm: a working track or sound
played after it in the same launch. Files were in a hak; the `music` user
folder and an area's own `MusicDay` and `MusicNight` (in place of the
script) behaved the same where tried. "MP3" is the MP3 data of a track
of the game's, read from the install by the test; "BMU" is the 8-byte
header `BMU V1.0`.

**Music** (an `ambientmusic.2da` row; only a `.bmu` is looked for):

| Played | Silent |
| --- | --- |
| BMU + MP3 (as shipped); bare MP3 | PCM WAVE of every kind tried (s16 stereo 44100, s16 mono 22050, u8, float32; s24 gave faint noise, never the tone) |
| bare MP3 behind a small ID3v2 tag, a 2 MiB ID3v2 tag, 1 KiB of zeros, 1 KiB of junk starting with a false sync; the same after BMU | IMA ADPCM WAVE; BMU + PCM WAVE; PCM WAVEs with wrong sizes; RF64 |
| MP3 in a RIFF WAVE (`fmt ` tag 0x55), also by the area's own fields and loose in `music` | anything that exists only under the name `.wav` (PCM, BMU + MP3, bare MP3): a music row never finds a `.wav` |

**Ambient sound** (an `ambientsound.2da` row; `.wav`, else `.bmu`):

| Played | Silent |
| --- | --- |
| PCM s16 WAVE; IMA ADPCM WAVE | BMU + MP3 under `.wav`, the game's own `as_an_piranha.wav` (BMU + mono MP3) by its own name included; bare MP3 under `.wav`; MP3 in a RIFF WAVE under `.wav` |
| PCM WAVE with RIFF size 0, and with RIFF size too small (36) | a PCM WAVE whose `data` size runs 1 MB past the file's end |
| BMU + MP3 that exists only as `.bmu` | a PCM WAVE that exists only as `.bmu` (noise in three runs, near silence in two, never its tone) |

**`PlaySound`** (on the player; `.wav` only):

| Played | Silent |
| --- | --- |
| PCM s16 mono WAVE | that sound's MP3 without the header, under `.wav` |
| the shipped `as_an_piranha.wav` (BMU + mono MP3) by its own name, and copied under another | anything that exists only as `.bmu` |
| | stereo files (stereo PCM and stereo MP3 both silent: stereo is the likely cause, not settled) |

**Placed sound objects** (a looping `SoundList` entry of the area's GIT,
present from the start, switched by `SoundObjectPlay` and
`SoundObjectStop`; positional twice, area-wide once; `.wav` only):

| Played | Silent |
| --- | --- |
| PCM s16 mono WAVE; IMA ADPCM mono WAVE | that MP3 without the header, under `.wav`; that MP3 in a RIFF WAVE (tag 0x55) under `.wav` |
| BMU + mono MP3 under `.wav`: the shipped `as_an_piranha.wav` by its own name, and copied under another | anything that exists only as `.bmu` (PCM, BMU + MP3) |
| a PCM s16 stereo WAVE from an area-wide object (`Positional` 0) | the same stereo WAVE from a positional object |
| a stereo IMA ADPCM WAVE from an area-wide object, both channels heard | the same from a positional object, at the stock blueprints' distances (min 1, max 10) and at 50 and 100: flat in both channels (`MG_AUDIO_FORMS=stereo`) |

**Battle music** (`MusicBattleChange` to a custom `ambientmusic.2da` row,
then `MusicBattlePlay`: started by script; only a `.bmu` is looked for),
exactly as music by day and night:

| Played | Silent |
| --- | --- |
| the game's track (BMU + MP3); MP3 in a RIFF WAVE as `.bmu` | a PCM WAVE as `.bmu`; anything that exists only as `.wav` (PCM, BMU + MP3) |

So a builder's "WAV renamed to `.bmu`" plays as music only if the WAVE
holds MP3 (a RIFF WAVE whose format tag is 0x55, which some tools write);
a WAVE of PCM does not, which is what the wiki says. The game finds an
MP3's first frame itself: after an ID3v2 tag of any size tried, after
zeros or junk, with or without the header. A WAVE's RIFF size is not
believed: 0 or too small plays as an ambient sound.

Two of the game's own, read the same way (`MG_AUDIO_FORMS=stock`):
`ambientsound.2da` row 200, `al_mus_throne2` ("Music, Throne Room"), is
silent: its file is BMU + stereo MP3 under `.wav`, and the stock row by its
number with nothing overridden, a new row naming the game's file and its
bytes copied under a test name were all silent in two runs each (-99.3
dBFS, the PCM control playing before and after); every other stock
`ambientsound.2da` row names a WAVE. And a music row whose `Resource` is
longer than 16 characters is silent: Wyvern Crown of Cormyr's row 83,
`mus_wc_ruralguitar` (18), with the file of that name in `data/mus`, in
two runs, while a row naming `mus_wc_ruralg`, the same bytes, played.
Whether the game cuts the name or refuses it is not known (the cut name,
`mus_wc_ruralguit`, exists nowhere either). And the game's own positional
blueprints `lavalakeloop.uts` and `sludgelake.uts` (stereo IMA ADPCM
`al_na_lavalake1.wav` and `al_na_sludglake1.wav`), every field copied into
a placed object (Positional 1, Looping 1, Volume 127, MinDistance 1,
MaxDistance 10), are silent as shipped and play made area-wide (-27.4 and
-35.4 dBFS; `MG_AUDIO_FORMS=stereo`).

So `PlaySound` and placed sound objects agree on what they tried: a
`.wav` holding a WAVE, or MP3 behind the `BMU V1.0` header (nwn.wiki says
the same of MP3 under `.wav`); a positional object plays no stereo WAVE.

Not determined: stereo MP3 by `PlaySound` or from a placed sound (the
game ships no stereo BMU + MP3 `.wav` to use as a control), stereo IMA
ADPCM from a positional sound in an area as shipped (XP2_Chapter2's
`q3_area_sanctum`, read only through its blueprint's fields), battle music
in real combat, a conversation line's sound, and the Windows and macOS
clients.

- **Checked:** the game client, Linux build 26c6e573
  (`bin/linux-x86/build.txt`, Oct 6, 2025; the engine above is 89.8193.37),
  on the off-screen display, by `client_audio.rs`
  (`client_audio`, by hand). `tools/nwclient/run-client.sh` has an opt-in,
  `MG_CLIENT_AUDIO_OUT=<file under SCRATCH>`, which gives the sandboxed
  client OpenAL Soft's `wave` backend (still no audio device), so all the
  client plays is written to a WAV file. The test's module steps through
  the forms by script (music and ambient rows added in a hak, `PlaySound`
  on the player; placed sound objects and battle music with
  `MG_AUDIO_FORMS=placed,battle`, the area-wide object with
  `MG_AUDIO_AREAWIDE=1`); each authored WAVE is a tone of its own frequency, found
  with a Goertzel filter, and the MP3 forms are judged by level against a
  silent control (silence -99.3 dBFS; the game's track -36.6; the ambient
  tone -17.1). The test asserts the controls, PCM as music silent, bare,
  in-WAVE and ID3-tagged MP3 as music played, and PCM and IMA ADPCM as
  ambient played; the rest it prints as observations.
- **Moonglow:** `mg_audio::container` tells a sound's format from its
  bytes and returns the range that is audio (`crates/mg-audio/src/lib.rs`,
  so every reader has it: the area view's Music, Ambient and Sounds, the
  Play buttons of the sound editor, conversations and sound sets, the hak
  editor's View). An MP3's first frame is found (`find_mp3`: ID3v2 tags
  skipped, then the first frame header that a second one confirms, looked
  for up to a mebibyte on), behind `BMU V1.0` or not; a WAVE holding MP3 is
  read from its `data` chunk; a WAVE's RIFF size is not believed. What it
  still refuses says what it is (`an RF64 WAVE, which the game does not
  play`; `a WAVE of a format Moonglow does not play (format 0x0050, MPEG
  layer 1 or 2)`; Windows Media Audio, AAC and Ogg Vorbis named likewise).
  Moonglow still plays the forms the game is silent on and says so in
  the log, once per file and role (the owner's ruling of 2026-11-11): a
  WAVE under `.bmu` as music, a music track that exists only as `.wav`, an
  MP3 under `.wav` as an ambient sound, a WAVE under `.bmu` as an ambient
  sound, a sound that exists only as `.bmu` (a Play button, a placed
  sound); the hak editor's View marks a WAVE under `.bmu`. Music looks for
  the `.bmu` first, as the game does. A WAVE cut short in its data is
  played without a word. Verify holds an area's music and ambient rows to
  the same rules (`sound-silent`, a warning: the `MusicDay`, `MusicNight`
  and `MusicBattle` rows of `ambientmusic.2da`, the `AmbientSndDay` and
  `AmbientSndNight` rows of `ambientsound.2da`, each file judged once a
  run from its first bytes, `mg_audio::container_by_start`), and says a
  placed sound or sound blueprint kept only as `.bmu` is missing, there
  only as the `.bmu`; the rules are kept once, in `mg_audio::role`, for the
  log and Verify alike, battle music and placed sounds by their own
  readings. Verify holds placed sound objects and sound blueprints to them
  too: MP3 under `.wav` without the header, and a stereo WAVE (its `fmt `
  chunk's channels, `mg_audio::wave_channels`) where the object is
  positional; the log, which doesn't know whether a sound is positional,
  says the first only. A row's `Resource` longer than 16 characters is
  said too (read for music; an ambient row's by the same limit on names).
  Stereo MP3 is not judged, nor are stingers. The game's own content
  draws findings by these readings: read in the client and right,
  `ambientsound.2da` row 200, `al_mus_throne2.wav`, which
  `the_game_s_own_music_and_ambient_rows_are_heard` (every row, every
  day) holds to be the one finding, and Wyvern Crown of Cormyr's six
  areas on its row 83, `mus_wc_ruralguitar`, known findings of
  `shipped_modules_have_only_known_findings`; and the positional
  blueprints `lavalakeloop.uts` and `sludgelake.uts`, of the stereo IMA
  ADPCM `al_na_lavalake1.wav` and `al_na_sludglake1.wav`, silent as shipped
  by the client's reading, the two findings
  `the_game_s_own_sound_blueprints_name_only_two_sounds_it_does_not_play`
  holds to (every one of the 301 blueprints, 876 sounds, every day), with
  XP2_Chapter2's `q3_area_sanctum`, a positional LavaLakeLoop placed, a
  known finding of `shipped_modules_have_only_known_findings` (its
  blueprint's fields read; the area's own instance not loaded). No
  blueprint of the game's names MP3 without the header. Unit tests in
  `mg-audio`, among them `mp3_in_the_forms_the_game_plays_decodes`,
  `mp3_inside_a_wave_decodes_from_its_data_chunk`,
  `a_wave_with_wrong_sizes_decodes`, `finds_where_the_mp3_starts`,
  `what_moonglow_does_not_play_is_refused_by_name` and
  `cut_or_garbled_mp3_forms_are_answers_not_panics`; the area view's
  `custom_music_kept_as_mp3_in_a_wave_named_bmu_plays`; the app's
  `audio::tests::the_game_is_silent_where_the_client_was`; the install's
  sounds still all decode and agree with ffmpeg (`audio.rs`).
- **Wiki:** "Sounds and Music" (mirror synced 2026-09-29) says music "Must
  be MP3" and "BMU files cannot be actual WAV encoded files": borne out, no
  PCM WAVE plays as music, but a WAVE holding MP3 does, which it does not
  mention. An MP3 under `.wav` needs the header: borne out for `PlaySound`,
  but an ambient row plays no MP3 under `.wav` at all, header or not,
  where the wiki's table lists ambient sounds as `.wav` with the header.
  The 1.79.8193 patch notes ("The game will now read plain mp3 files (the
  .bmu extension rename is still required...)") are borne out.

## GFF fields

### EE object visual fields

- `TextureReplace` (struct 9): list `TextureReplaceLi` of `OldTexture`/
  `NewTexture`.
- `AnimationReplace` (struct 11): list `AnimationReplace` of
  `OldAnimation`/`NewAnimation`.
- `Material` (struct 7): list `ShaderParams` of `Material`, `Param` and
  `Type` (1 int, 2 vec4), then `Int` or `Float1`–`Float4`.
- `MiscVisuals` (struct 8): `HiliteColorR/G/B` (default −1), `MouseCursor`
  (−1), `TextBubbleText`, `TextBubbleType` (0–3), `UiDiscoverMask` (15),
  `VisibleDistance` (45).

All four are read on placed placeables, doors, creatures and items (and
blueprints created by script); triggers read only `MiscVisuals`;
waypoints, sounds, stores and encounters none. A partial `MiscVisuals`
keeps the defaults for what it lacks.

- **Checked:** engine, `engine_ee_fields.rs` (names from `ObjectToJson`).
- **Moonglow:** `docs/research/notes_ee_fields.md`; the editors' Visuals
  pages.

### Visual transforms, as the game reads and draws them

A placed object's visual transform is `VisTransformList` (struct 6 per
entry): `Scope` (int, 0 for the whole model), then `AnimationSpeed`,
`ScaleX`…`ScaleZ`, `RotateX`…`RotateZ` and `TranslateX`…`TranslateZ`,
each a struct (0) of `TimerType` (int), `ValueTo` (float) and `LerpType`
(int), as Aurora's Adjust Location writes it and Moonglow's does. The
server reads it on placed creatures, doors, items and placeables, static
or not and Useable or not, and the older single `VisualTransform` struct
(floats `ScaleX`… `RotateX`… directly) too: `GetObjectVisualTransform`
returns what the file says for each. Its own save writes a transform a
script set the same way, with `ScaleX` holding the script's one scale and
`ScaleY` and `ScaleZ` left 1. The client draws it on a placed placeable,
Useable or not, but not on a static one, which it draws upright and at
full size (an item's whole transform was not looked at there); what the
rotations turn is in "What a visual transform's rotations turn".
Saved as a `.mod`, as a folder or through a nasher project (Moonglow's
JSON, packed by neverwinter.nim's `nwn_gff`), the fields are the same.

- **Checked:** engine, `engine_visual_transforms.rs`; client,
  `visual_transforms_look`.
- **Moonglow:** `crates/mg-area/src/edit.rs` (`visual_transform_edits`),
  `crates/mg-ui/src/area_tools.rs` (Adjust Location).
- **Wiki:** "Placeables and the Toolset" says transforms are for "a
  usable placeable or a creature"; the engine applies them to placeables
  that aren't Useable as well, and to doors and items.
- **Wiki:** missing.

### A creature blueprint's visual transform is not read

A creature made with `CreateObject` from a blueprint (UTC) that has a
visual transform for the whole model (scope 0, scale 2), as
`VisTransformList` or as the older `VisualTransform` struct, has none:
`GetObjectVisualTransform` returns 1, and a save has none of it. The same
fields copied onto a placed creature (the GIT) are read, both of them, and
a save keeps the 2. What an encounter brings is not settled (its area
entered by a creature, with no player on the server, it brought nothing,
in two runs), nor are a blueprint's entries for its parts (scopes other
than 0). Placeables' and items' blueprints are read (the next finding).

- **Checked:** engine, `engine_visual_transforms.rs`
  (`the_engine_and_a_blueprint_s_visual_transform`, and the next
  finding's test with the list as the engine writes it).
- **Wiki:** missing.

### Which blueprints' visual transforms are read, and what carries one

Set by script (`SetObjectVisualTransform`: Scale 2, Z rotation 30°, Z
translation 0.5 m), an object's transform is one field, `VisTransformList`,
in its `ObjectToJson` (with its state or without: no other field differs
from before) and in a save's GIT. Its one struct (id 6) has `Scope` and,
for each axis, a struct of `TimerType`, `ValueTo` and `LerpType`. The
scale is `ScaleX` alone: `ScaleY` and `ScaleZ` stay 1.

A blueprint with the three values, in any of four forms (the list as
Moonglow writes it, the older `VisualTransform` struct, the list as the
engine saved it, the engine's whole JSON of a scaled object), gives an
object made from it:

| | Creature | Placeable | Item | Door |
|---|---|---|---|---|
| Its fields placed in the GIT | all three | all three | all three | all three |
| `CreateObject` | none | all three | all three | makes no door |
| `JsonToObject` of `TemplateToJson` | all three | all three | all three | all three |

From a placed object that has the transform, or one a script gave it to,
all four kinds keep all three values in each of: `CopyObject`,
`JsonToObject` of `ObjectToJson`, and `RetrieveCampaignObject` of
`StoreCampaignObject`, saved and loaded with the object's state or
without. A transform read is the same two seconds later. So a
creature made by a script comes scaled by `JsonToObject` of its
blueprint's JSON, or by a call in its spawn script.

An entry at rest (every axis at 1 or 0) is read as 1, and carried as 1 by
`CopyObject` and `JsonToObject`. Of an object with both the list and the
older struct, the list is read, an entry at rest too.

The server's readings alone: no client was run, and scopes other than 0
were not tried. The placeables tried are not static.

- **Checked:** engine, `engine_visual_transforms.rs`
  (`the_engine_s_own_visual_transform_and_what_carries_it`,
  `the_engine_reads_an_entry_at_rest_as_1`).
- **Moonglow:** `crates/mg-area/src/edit.rs` (`scale_fields_over`),
  `crates/mg-module/src/instances.rs` (`remade`).
- **Wiki:** missing.

### A visual transform doesn't move a walkmesh

A placeable's walkmesh (`.pwk`) and a door's (`.dwk`) block creatures
where the object's position and Bearing put them, at their own size,
whatever the object's visual transform: the model grows, turns, tilts
and moves, and what it blocks stays. In the server, creatures' paths
(each walks a lane straight across, and goes round a walkmesh on it)
went straight over where a 4 m square scaled 3 times would be, on a
dynamic placeable, a static one and one a script scaled
(`SetObjectVisualTransform`), and round a 12 m square of the same size
unscaled; over the model's spot with TranslateX 4 and round the square
at the placeable; and round a square whose node is 6 m north, where it
was, with X Rotation 90 (about the upright axis) and Y Rotation 90 (a
tilt), over where a turned one would be. A walker meeting a locked door
stops at its face; one 0.95 m inside a Scale 3 door's scaled end walks
on. The server has every one of the transforms (`GetObjectVisualTransform`
returns what the file or the script gave). So a placeable scaled up to
block more needs a model with a larger walkmesh.

- **Checked:** engine, `engine_placeable_walkmesh.rs`
  (`walkmeshes_by_visual_transforms`).
- **Moonglow:** `crates/mg-area/src/walk.rs` (`ObjectWalkmeshes::faces`:
  the area view's Object Walkmeshes).
- **Wiki:** missing.

### EE "x" twin part fields

Each BYTE part field has a WORD twin labelled "x" + its label, cut to 16
characters, written right after it: `xBodyPart_*`, `xArmorPart_LBice`,
`_LShou`, `_LThig`, `_Pelvi`…, `xAppearance_Head`, `xModelPart1`–`3`.
Creatures get part fields only if appearance.2da `MODELTYPE` is `P`. A
creature's right-foot body part is stored as `ArmorPart_RFoot`. How the
game reads parts above 255 was not tested.

- **Checked:** Aurora, `aurora_instances.rs`, `aurora_creature_wizard.rs`;
  game data (Doom of Icewind Dale).
- **Moonglow:** `crates/mg-rules/src/items.rs` (`wide_label`).
- **Wiki:** missing.

### An armor's per-part colors

An armor (UTI) may give each part its own color per channel, over the
item-wide `Cloth1Color`…`Metal2Color`: a BYTE field
`APart_<part>_Col_<channel>`, with `part` an `ITEM_APPR_ARMOR_MODEL_*`
number (0 right foot … 17 left hand, 18 robe) and `channel` an
`ITEM_APPR_ARMOR_COLOR_*` number (0 leather 1, 1 leather 2, 2 cloth 1,
3 cloth 2, 4 metal 1, 5 metal 2: not the order of a PLT's layers). The
game reads the fields from a blueprint (`GetItemAppearance` with index
`6 + part × 6 + channel` returns them, and 255 for a part without one),
and writes exactly these for a color set with `CopyItemAndModify`; a part
without a color of its own has no field. No base-game item has one, and
Aurora has no page for them.

- **Checked:** engine, `engine_armor_colors.rs` (names and types from
  `ObjectToJson`). How the client draws them was not compared; whether
  Aurora drops them on save was not captured.
- **Moonglow:** `crates/mg-rules/src/items.rs` (`armor_part_color`); the
  item editor's Part Colors; `crates/mg-preview/src/creature.rs`.
- **Wiki:** missing.

### A placeable's illumination (`LightState`)

`GetPlaceableIllumination` and `SetPlaceableIllumination` keep a placeable's
light in a BYTE field, `LightState`, which the game reads when it loads the
placeable: from a placed placeable's GIT entry and from a blueprint
created by script. 0 is off, any other value on, and without the field
(as every Aurora file is: Aurora neither shows nor writes it) the light is
on. A placeable whose appearance has no light (placeables.2da `LightColor`
empty) is never lit: the engine reports it off whatever the field says,
and setting it on does nothing. No base-game blueprint has the field.

- **Checked:** engine, `engine_light_state.rs` (a brazier, row 57, and a
  chest, placed and created, with 0, 1, 2 and no field; the field's name
  and type from `ObjectToJson`). Whether the client draws a placeable
  loaded with 0 without its light was not looked at.
- **Moonglow:** `crates/mg-rules/src/placeables.rs`; a placeable's
  Advanced page, **Illuminated**. Source: Jasperre's report (October
  2026).
- **Wiki:** placeables.2da and Area Lighting say the light is controlled
  with `SetPlaceableIllumination`; the field is missing.

### A creature's items: `Dropable` and `Pickpocketable`

What `GetDroppableFlag` and `GetPickpocketableFlag` report for a creature's
item is read from two BYTE fields of its entry, spelled `Dropable` (one
p, unlike the script functions) and `Pickpocketable`: in a blueprint's
`ItemList` (beside `InventoryRes`) and `Equip_ItemList` (beside
`EquippedRes`), and in a placed creature's whole items in the GIT. 1 sets
them; 0 and a field left out do not (an item neither drops nor can be
stolen unless set). Aurora writes 1 for a ticked box and leaves the field
out otherwise (its inventory's Options, `cbDropable` and
`cbPickpocketable`); an item it equips has neither. The game's own
blueprints and modules have only 1 or no field (one base-game blueprint
has a 0); placeables' and stores' items never have them.

- **Checked:** engine, `engine_item_flags.rs` (four backpack items and two
  equipped, set, left out and 0, on a placed creature and on a blueprint
  created by script); Aurora, `aurora_inventory.rs` (items equipped in
  its inventory); the base game's UTCs and Kingmaker's and Witch's Wake's
  GITs counted by hand (October 2026).
- **Moonglow:** `crates/mg-ui/src/blueprint/creature_lists.rs` (the
  Inventory page's Options) and `inventory.rs` (`flag_edit`);
  `crates/mg-module/src/instances.rs` keeps an entry's flags when it
  places a creature (an equipped item's were dropped up to 2.5.4).
  Source: Sacha's report (October 2026).
- **Wiki:** missing; the NWN Lexicon has the functions only.

### A creature's item moved between its backpack and its equipment

A placed creature's items are whole items in the GIT, its backpack's in
`ItemList` and its equipment's in `Equip_ItemList`, and the two differ
only in where the item is held: a backpack item's struct id is its place
in the list and it has `Repos_PosX` and `Repos_Posy` (WORD, its cell in
the inventory grid); an equipped item's struct id is its slot's bit
(0x200 the amulet, 0x100 the right ring) and it has neither. Every other
field is the same in both, `Dropable` and `Pickpocketable` included. A
blueprint's entries differ the same way, with the item named
`InventoryRes` in the backpack and `EquippedRes` in a slot. Aurora moves
the item itself: an item of the creature's own (its own name, tag,
description, flags) dragged from the backpack onto its slot, or from a
slot into the backpack, keeps all of that; the struct id and the grid
fields change, and an item put in the backpack goes at the list's end, at
the first free cell (beside a necklace at 0, 0: 1, 0). Aurora asks
nothing on either move, and a right click on a placed creature's item, in
the backpack or a slot, opens that item's own Item Properties. As with
every item it writes, Aurora adds `xModelPart1` and drops fields it does
not know.

- **Checked:** Aurora, `aurora_inventory.rs`
  (`an_item_aurora_moves_is_kept_as_it_is`: `inventory-moves/before.mod`
  and `after.mod`, an amulet equipped from SPW0's backpack and a ring
  taken off SPW1 into its backpack, each with its own tag and name,
  dropable, pickpocketable and with an unknown field); the campaign
  modules' GITs counted (1663 equipped items, none with `Repos_PosX` or
  `Repos_Posy`; 883 backpack items, all with both; the other fields
  differ only with the kind of item: armor is mostly worn) and the base
  game's and campaigns' UTCs (319 `EquippedRes` entries, none with grid
  fields; 95 `InventoryRes`, all with them) (October 2026).
- **Moonglow:** `crates/mg-module/src/instances.rs` (`listed_item`,
  `equipped_item`) and `crates/mg-ui/src/blueprint/inventory.rs`
  (`carried`), `creature_lists.rs` (Equip, To Backpack, drags) and
  `follow.rs` (an item's own window following it). Up to 2.5.6 a move
  made the item again from its blueprint. Moonglow keeps the fields
  Aurora drops (lossless editing).
- **Wiki:** missing.

### An item put in an equipment slot that is taken

Aurora's inventory never refuses a slot that holds an item, and asks
nothing about it: the item dropped takes the slot, and the one the slot
held goes to the backpack as it is (every field kept; its struct id its
place in the list, at its end, and `Repos_PosX`/`Repos_Posy` the first
free cell, which is where a backpack item just taken out left). This is
so for an item dragged from the backpack, from the palette, and from
another slot: a ring dragged onto the other ring slot leaves its own
slot empty and sends the ring that was there to the backpack (no swap).
The question about a missing feat is asked when a weapon that needs one
is dropped on a weapon slot, before anything moves; No leaves it where
it was, Yes adds the first feat. A longsword dropped on the secondary
weapon slot while the primary is empty goes in the primary slot, so a
drag of the creature's own longsword from the primary to the secondary
slot leaves it in the primary (after the question, and Yes still adds
the feat).

- **Checked:** Aurora, `aurora_inventory.rs`
  (`an_item_aurora_drops_on_a_taken_slot_sends_its_item_to_the_backpack`:
  `inventory-slots/before.mod`, `inventory/before.mod` with items of the
  bandits' own; `after-a.mod`: SPW2's backpack amulet onto its worn one,
  a palette amulet onto SPW3's, SPW4's left ring onto its right ring's
  slot, SPW5's longsword from the primary slot onto the secondary with
  No; `after-b.mod` the same with Yes; `after-c.mod` the sword through
  the backpack onto the secondary slot) (October 2026).
- **Moonglow:** `crates/mg-ui/src/blueprint/creature_lists.rs`
  (`equip_edits`: what the slot held goes to the backpack as it is, in
  the same step; up to 2.5.6 it was deleted). A weapon dropped on the
  secondary slot while the primary is free goes in the primary, the
  primary's own dragged there too (Aurora, 2026-10-30, with a dagger, a
  hand axe and a longsword; a torch stays in the secondary:
  `a_weapon_dropped_on_the_secondary_slot_takes_a_free_primary`).
- **Wiki:** missing.

### Conversation script parameters

Entries and replies have `ActionParams`; links (and `StartingList` entries)
`ConditionParams`; each a list of structs (id = index) with `Key` and
`Value` strings. In the game, greetings' conditions run in order until one
passes; each condition gets only its own link's parameters, and the chosen
node's action its `ActionParams`.

- **Checked:** Aurora, `aurora_dialog.rs`; engine, `engine_dialog.rs`.
- **Moonglow:** `crates/mg-module/src/dialog.rs`.
- **Wiki:** the layout is missing.

### `repute.fac`

A `RepList` entry (`FactionID1`, `FactionID2`, `FactionRep`) is how much
faction 2 likes faction 1, as `GetReputation(member of 2, member of 1)`.
Aurora's Add Faction copies the parent's reputations both ways; any missing
pair Aurora looks up is written as 100; removing a faction shifts later ids
down.

- **Checked:** engine, `engine_factions.rs`; Aurora, `aurora_factions.rs`.
- **Moonglow:** `crates/mg-module/src/factions.rs`.
- **Wiki:** missing (only BioWare's Faction PDF is linked).

### Objects of the PC faction

Faction 0, PC, is the players' (Jasperre: "an invalid faction ID" for
anything else). A creature of it, placed or created by script, is put in
faction 1, Hostile, as it loads: it is of one faction with a hostile
creature (`GetFactionEqual`), a commoner regards it at 0, and it is
saved with `FactionID` 1. A placeable, door or trigger keeps faction 0,
belongs to no creature's faction, and creatures regard it as
`repute.fac` has them regard the PC faction (a commoner at 50, a hostile
creature at 0). No base-game blueprint and no object of the shipped
modules has faction 0; Aurora writes it for a trigger whose blueprint has
no `Faction`.

- **Checked:** engine, `engine_factions.rs`
  (`objects_of_the_pc_faction_in_the_engine`). How a player regards such
  an object was not measured: no player joins a headless server.
- **Moonglow:** the faction lists leave it out
  (`blueprint/situated.rs`, the Store Wizard), and Verify warns of it
  (`pc-faction`, `crates/mg-module/src/doctor.rs`), but not of a
  trigger's: Aurora writes 0 for a trigger whose blueprint has none (the
  owner's decision, 2026-10-21).
- **Wiki:** missing ("repadjust.2da (and Reputation in general)" says a
  PC is not in an NPC faction).

### Smaller layout facts

- The GFF page swaps GIT and GIC: `.git` holds an area's instances, `.gic`
  the toolset's comments for them, one struct per instance, same order.
- Store blueprints keep their palette category in `ID`, not `PaletteID`.
- The engine reads modules the same with their GFF fields in any order and
  with unknown fields added (`engine_modules.rs`, 121,000 objects;
  `engine_locked.rs`).

## What Aurora writes

### The module tree and the window in front

Aurora's module tree doesn't follow the window brought to the front: a
click on an area's tab, or Ctrl+Tab between areas, leaves the tree's
selection, open folders and scroll as they were, and only turns the
area in front's row blue (a mark of its own, apart from the selection).
Areas are the only windows to choose between: the script and
conversation editors and Properties are modal dialogs. A script opened
from an area's Events (Edit) isn't selected in the tree; a double click
on an area selects the Areas folder, not the area. Ctrl+F6 does
nothing, and there is no Window menu.

- **Checked:** Aurora under Wine on *The Dark Ranger's Treasure*
  (2026-10-26), by screenshots.
- **Moonglow:** follows the tab chosen by default (a builders' request);
  Options › General › Show the tab chosen in the module tree off is
  Aurora's way (`crates/mg-ui/src/tree.rs`, `reveal_tab`).
- **Wiki:** missing.

### Placing a blueprint

Palette fields (`PaletteID`, `Comment`, a store's `ID`) are dropped; old
fields become their EE forms (`Tail` → `Tail_New`, `Wings` → `Wings_New`,
`GenericType` → `GenericType_New`); a creature's `SkillList` is padded to
skills.2da's length. Inventories expand from `InventoryRes`/`EquippedRes`
into whole item structs at (−1, −1, −1), struct id the list index
(equipment: the slot bit), property struct ids 0, a `Cost` computed if
missing. A store gets its five pages; a sound's `Priority` is recomputed; a
placeable without `Static` gets !`Useable`; an encounter's `CreatureList`
is sorted by CR, then resref. Triggers and encounters stand at the
outline's first point clicked, with relative X/Y and absolute heights
(ground + 0.025 m); their points are saved in Aurora's own order
([A trigger's outline](#a-triggers-outline-its-points-order-its-heights-and-trigger-type)).
Everything faces north.

- **Checked:** Aurora, `aurora_instances.rs` `placed_objects_match_aurora`;
  engine, `engine_blueprints.rs`.
- **Moonglow:** `crates/mg-module/src/instances.rs`.
- **Wiki:** missing.

### A trigger's outline: its points' order, its heights and Trigger Type

**Order.** Aurora saves every trigger's outline counterclockwise, whatever
the order of the clicks: a clockwise drawing is reversed (five corners
P1…P5 clicked clockwise are saved P1 P5 P4 P3 P2, which no rotation
gives), and the list then starts at the point of smallest X relative to
the trigger's position; of two at exactly the same X, the one clicked
first, whatever its Y (four ties: the encounters ENC_HALF and ENC_TWO,
the triggers TRG_TWO and TRG_ONE, `encounter-redraw/`; TRG_ONE's first
and second clicks tied, and the first, of the greater Y, starts it).
The comparison is exact: a corner clicked 1.9e-6 west of the first is
saved first. A concave outline is kept as drawn (no hull). The trigger
stands at the first click, so (0, 0) is among the points but not
always the first. Generic, trap and transition triggers alike, and
encounters: their outline is saved in the same order.

**Redraw Polygon** puts the object at its new first click and at height
0, the points relative to it at the ground + 0.025, triggers and
encounters alike: gamma's pasted trigger at 5.53 m (`35` to `36`), and
`encounter-redraw/00-raised` to `01-redrawn` (2026-12-05): ENC_HALF at
`ZPosition` 0.5, redrawn clockwise from (18, 17), saved at (18.02,
17.03, 0) with points (-4.04, -3.98), (0, -3.98), (0, 0), (-4.04, 0);
ENC_TWO at 2.0, counterclockwise from (30, 13), saved at (30.03, 13.05,
0) with points (-3.98, 3.98), (-3.98, 0), (0, 0), (0, 3.98); every point
Z 5.025 on ground 5 m up.

**Heights.** Painting, Redraw Polygon and a drag with the mouse each put
every point at the ground (walkmesh) under it + 0.025, point by point;
painting and Redraw also set `ZPosition` 0, a drag leaves it as it was
(so in Aurora a dragged trigger with a `ZPosition` other than 0 ends up
off the ground by it). A paste gives the copy `ZPosition` = the ground's
height at the paste point and keeps the copied `PointZ` (already
absolute), leaving it as high again in the air (5 m on a tileset whose
ground is 5 m up, in the same area or another): Aurora's bug. Changing
the ground under a trigger that doesn't move (Raise/Lower, which
replaces the tiles) leaves the outline where it was, buried or in the
air. Aurora has no Adjust Location and no turning for a trigger. The
waypoint Setup Area Transition makes takes its Z from the points'
stored `PointZ` (their middle), not from the ground.

**Trigger Type.** Generic to Area Transition changes `Type` 0 to 1 and
`Cursor` 0 to 1; Area Transition to Generic changes `Type` alone
(`Cursor` stays 1). Nothing else changes either way. Aurora's Trigger
wizard's Area Transition category writes `Cursor` 0 and
`HighlightHeight` 3.0 (`blueprint-wizards.mod`), which the client shows
all the same.

- **Checked:** Aurora, `transition-triggers/01-painted.mod`,
  `04-base.mod`, `05-concave.mod` (eight drawings of known clicks),
  `06-typechange.mod`, and `24` to `48` (round two, the heights;
  2026-11-12); `encounter-redraw/` (`00-raised` to `01-redrawn`, the
  encounters; `02-triggers` to `04-triggers-tied`, the tied triggers;
  2026-12-05, the module `encprobe` with its objects written by hand);
  `aurora_trigger_order.rs` holds every trigger of `04`, `05` and `23`
  to Moonglow's order and its points to the ground, and the redrawn ones
  to the position, the order (fed the clicks), and the heights.
- **Moonglow:** the order is `mg_module::instances::outline_order`,
  taken by placing, the Alt rectangle, Redraw Polygon and the corner
  handles, for triggers and encounters (`crates/mg-ui/src/area_view.rs`,
  `place`, `redraw_outline`); Redraw Polygon puts the object on its
  first click at height 0 as Aurora's, a corner edit on its first corner
  as saved; a trigger moved (a
  drag, the arrows, Adjust Location, Q and E, a paste) keeps its
  `ZPosition` and has each point put on the ground against it (`PointZ`
  = the ground + 0.025 − `ZPosition`, `mg_area::edit::move_edits_on`,
  `moved_on`): a pasted one lands on the ground, unlike Aurora's.
  Trigger Type sets `Cursor` as Aurora's (`blueprint/trigger.rs`). The
  ground changed under a trigger is left as Aurora leaves it, and
  Verify's `transition-hidden` says of a transition so left a meter or
  more off it that the game may hide it.
- **Wiki:** missing.

### Setup Area Transition with triggers

Whatever links to a trigger links to a waypoint Aurora makes for it:
`WP_` + the trigger's tag (case kept, the trigger's tag never changed),
struct id 5, in the trigger's area, `Appearance` 1, facing north
(`YOrientation` 1; `XOrientation` is 0 or a stray denormal), appended to
the `WaypointList`. Its X and Y are the trigger's position plus the center
of the bounding box of its points (not their mean or centroid); its Z is
the middle of the points' `PointZ` (min + max over 2), not the ground's
(a ground raised under the trigger afterwards leaves it stale). The link
holds `LinkedToFlags` 2 on a waypoint and 1 on a door (the door's tag; a
door gets no waypoint); nothing else of either object changes.

| Current → target (connection) | Current writes | Target writes | Waypoints |
|---|---|---|---|
| trigger → trigger, Both Ways | `WP_<target>` / 2 | `WP_<current>` / 2 | both |
| trigger → trigger, Current To Target | `WP_<target>` / 2 | nothing | target's |
| trigger → trigger, Target To Current | nothing | `WP_<current>` / 2 | current's |
| trigger → door, Both Ways | door's tag / 1 | `WP_<current>` / 2 | current's |
| trigger → door, Current To Target | door's tag / 1 | nothing | none |
| trigger → door, Target To Current | nothing | `WP_<current>` / 2 | current's |
| door → trigger, Both Ways | `WP_<target>` / 2 | door's tag / 1 | target's |
| door → trigger, Current To Target | `WP_<target>` / 2 | nothing | target's |
| door → trigger, Target To Current | nothing | door's tag / 1 | none |
| trigger → waypoint (Current To Target only) | waypoint's tag / 2 | nothing | none |
| door → door, Both Ways | other's tag / 1 | current's tag / 1 | none |

**The dialog** lists, for Trigger, every trigger of `Type` 1 of the target
area, linked or not, under its tag (two alike appear twice), without the
current one; a generic or trap trigger is not listed. Doors and
waypoints list all of the area's. Choosing Waypoint grays out Both Ways
and Target To Current. The Area Transition tab shows only while Trigger
Type is Area Transition. The current object's fields are written by its
Properties' OK, the target's and the waypoints' by the dialog's OK.

**Prompts**, in order: (1) the CURRENT object's tag is still its
blueprint's; (2) the same for the TARGET's; (3) "This action requires
that the current area be saved" (saves it to `temp0`); (4) the object
"already links to" another, the original link to be overwritten. No on
any returns to the dialog with nothing written, except No on the fourth,
which closes it back to Properties. Aurora never retags.

**Aurora's defects**, not copied: every run makes another `WP_<tag>`
(three `WP_TT_A1` after three runs) and never reuses or removes one, nor
the old partner's; Target To Current marks the target's area unchanged,
so the target's link reaches the file only when that area is saved later
for another reason (saving the current one does not flush it); Properties'
Cancel after the dialog's OK leaves a half link (the target and the
waypoints written, the current unlinked); a pasted trigger is left in
the air ([above](#a-triggers-outline-its-points-order-its-heights-and-trigger-type)).

- **Checked:** Aurora, 48 captures in
  `~/.local/share/moonglow-oracle/captures/transition-triggers/`
  (2026-11-12; a module of three areas painted in Aurora; its palette
  places no door on the off-screen display, so the four doors were
  written by `tools/aurora/capture_transition_triggers.py` and linked in
  Aurora; every row above measured, the doors' one-way rows in captures 44
  to 48); `aurora_transitions.rs` holds Moonglow's links to the captures
  field by field (eleven steps).
- **Moonglow:** `crates/mg-edit/src/transition.rs` (`plan`,
  `waypoint_position`), one undoable step. It reuses a waypoint of that
  tag already inside the trigger's box, writes Target To Current's other
  end, writes everything on the window's OK and shows lines in place of
  the prompts ([Differences from Aurora](manual/12-differences.md)).
- **Wiki:** missing.

### Update Instances

It remakes every placed object of the blueprint as if placed anew, keeping
only its position, facing, visual transform, a trigger's or encounter's
`Geometry` and an encounter's `SpawnPointList`. The instance's own `Tag`,
name, scripts, variables, `Plot`, `Locked`, a door's transition and a
sound's volume are lost.

- **Checked:** Aurora, `aurora_update_instances.rs`.
- **Moonglow:** `crates/mg-module/src/instances.rs` (`update`).
- **Wiki:** says only that it updates objects "to match the blueprint".

### Update Instances and held items

Asked "even those inside a container (creature, placeable object,
store)?", Aurora's Update Instances makes the items placed objects hold
again from their blueprint too: name, charges and cost are the
blueprint's, and so is `StackSize` (a chest's three and a creature's
two became one); the place in the grid, `Dropable`, `Pickpocketable`
and a store's `Infinite` stay.

- **Checked:** Aurora, the captures `wave1/update-held.mod` and
  `wave1/pal2-update.mod` (`tools/aurora/capture_wave1.py`).
- **Moonglow:** `crates/mg-module/src/instances.rs` (`update_held`).
- **Wiki:** missing.

### A tile's replacement texture, and the value that crashes the client

A tile's `Tile_ReplaceTex` draws its model's `replace_tex` texture with a
`replacetexture.2da` row: the row before the value's (1 draws row 0, 2
row 1), row 0 for a tile without the field. A value of 0, or one past the
table (3, 255 with the game's two rows), crashes the client as it loads
the area, in `CNWCTile::SetReplaceTexture` (`AurTextureReplaceTileReferences`),
on a tile whose model has a `replace_tex` texture: the game's one such
model is `tms01_c08_01`, which no tileset uses, and neither `replace_tex`
nor the table's `T_Flag02` is in the game.

- **Checked:** the client, `reading_tile_replacement_texture` in
  `crates/mg-corpus-tests/tests/client_render/readings.rs` (an area's
  tiles made `tms01_c08_01`, the textures and rows given colors of their
  own; the crash report in the scratch user directory).
- **Moonglow:** the area view draws the rows so
  (`mg_area::replacement_row`); Tile Properties has no field for it.
- **Wiki:** BioWare's unused functionality ("Replacing Simple
  Textures"); the rule and the crash are missing.

### What Aurora drops when it saves an area or a blueprint

An area's own grass (`GrassDefDisabled`, `GrassOverrides` in the GIT's
`AreaProperties`) is gone from an area Aurora saves; so is the visual
transform (`VisTransformList`) of a static placed placeable, while a
dynamic one's stays. A blueprint written by its Edit and OK has no
`VisTransformList`, static or not (Aurora's blueprints have none).

- **Checked:** Aurora, the captures `wave1/area-saved.mod` (the probe
  `wave1/before.mod`), `wave1/static-bp.mod`, `wave1/pal2-vtdyn.mod`.
- **Moonglow:** keeps what the files have; Verify warns of a static
  object with a visual transform. The manual warns of the grass.
- **Wiki:** missing.

### Add to Palette naming

The new resref is the template without `nw_` and its trailing number; from
the template's number Aurora finds the first unused number, then takes the
next free one after it, skipping one (`nw_wswls001` → `wswls003`).

- **Checked:** Aurora, `aurora_palette_add.rs` (three cases).
- **Moonglow:** `crates/mg-module/src/palette_add.rs`.
- **Wiki:** missing.

### Blueprint wizards

Resref: the name's letters and digits, lowercased, cut to keep a trailing
number within 16 characters ("Area Transition 001" → `areatransitio001`);
any character other than letters, digits, spaces and `_` gives
`blueprintNNN` instead. Sound play styles: once = `Looping` 0,
`Continuous` 0; repeating = 0, 1; seamless = 1, 0 (one sound).
`Priority` (prioritygroups.2da): looping area-wide 2, looping positional 3,
single area-wide 19, single positional 20.

- **Checked:** Aurora, `aurora_blueprints.rs`, `aurora_sounds.rs`.
- **Moonglow:** `crates/mg-module/src/blueprints.rs`.
- **Wiki:** missing.

### Custom palettes (`*palcus.itp`)

Built from the `*pal.itp` skeleton without `TYPE` 0 and 1 nodes, each level
sorted by name with Windows word sort (case-insensitive, `-` and `'`
ignored but for ties); each blueprint a leaf in its `PaletteID`'s category
(stores: `ID`), sorted by name then resref; creatures add `CR` and
`FACTION`.

That is how Aurora makes a palette **anew**, and it does so only in Build
(Compile › Palettes) and the palette's Refresh Palette: from the module's
**and its haks'** blueprints (not the override folder's), a name that is a
talk-table string written as its `STRREF`, a name of the blueprint's own as
`NAME`; entries whose blueprint is in neither go. Otherwise Aurora's custom
palette **is the module's `palcus.itp` as read** (none: the categories,
empty, until a Refresh): it lists the entries of hak blueprints, of the
override folder's and of blueprints there are no more, and leaves out
module blueprints the file doesn't list. A save writes the file back with
every entry as it was (a `STRREF` stays one, a stale name stays stale) but
sorts each category's entries by name and drops fields it doesn't know.
Edit then OK on a blueprint rewrites its entry only when the name shown or
the category differs (as `NAME` text, at its place by name; a talk-table
name shown the same keeps its `STRREF`); Edit Copy and Add to Palette add
an entry as `NAME` text, even for a talk-table name, after an entry of the
same name; Delete takes out the entry alone.

- **Checked:** Aurora, `aurora_new.rs`, `aurora_palettes.rs` (the
  captures `palettes/`, made by `tools/aurora/capture_palettes.py`);
  game data, `palettes.rs` `custom_palettes_rebuild_like_aurora`.
- **Moonglow:** `crates/mg-module/src/palette.rs` (`rebuild_custom_palette`
  for Build, `update_custom_palette` for a save), `new.rs`. A save puts
  in order (by name, stably) only the categories an entry went into and
  drops no fields, and a new entry for a talk-table name is its `STRREF`
  (as Aurora's Build writes it), so that a palette changes only where
  the builder changed something; every creature entry gets its
  blueprint's `CR` and `FACTION`, as Aurora's Save As gives them
  (`aurora_palettes.rs`
  `a_save_gives_creature_entries_their_blueprint_s_cr_and_faction`).
- **Wiki:** "Toolset Palette ITP" says the toolset makes the `palcus.itp`
  from the module's blueprints at every save; Aurora 89.8193.37 doesn't.

A module's own skeleton (`<type>pal.itp`) is what Select Category and
Refresh Palette read: its new and renamed categories, a node's name its
`STRREF` before a `NAME` written out, `DELETE_ME` where there is
neither, written into the `palcus.itp` as `NAME` (or the `STRREF`
alone). The custom palette shown is the `palcus.itp`'s own nodes and
names, each level by name, whatever order the file has; Save As writes
it back in that order, and gives every creature entry its blueprint's
`CR` and `FACTION`, stale or not. A blueprint whose category the
palette lacks (a `PaletteID` of 200, 255, a category the `palcus.itp`
hasn't) is left out by Refresh Palette, and put in the first category
(Battlefield) by Edit and OK.

- **Checked:** Aurora, the captures `wave1/saveas.mod`,
  `wave1/refresh-items.mod`, `wave1/pal2-refresh2.mod`,
  `wave1/pal2-newcat.mod` and `wave1/pal2-saveas.mod`.

Aurora has no command that adds, renames, or deletes a palette category:
its only palette category dialog is Select Category
(`TdlgPaletteChooser`), and a skeleton is changed outside it. So a
category deleted from a module's skeleton leaves its blueprints as said
above: out of a Refresh Palette, and into the first category at an Edit
and OK. Moonglow's Delete Category (on the Custom palette's menu, for a
category the module added) asks instead where the module's blueprints
go, so that none leaves the palette.

- **Checked:** the Aurora form inventory
  (`docs/parity/aurora-ui-inventory.md`, decoded from Aurora's forms).
- **Moonglow:** `crates/mg-ui/src/palette_categories.rs` (`delete`).

A module skeleton made anew (Moonglow's New Palette: one category from
nothing, `NAME` and `ID` 0, `RESTYPE` and `NEXT_USEABLE_ID` at the
root, no "assign to new category" node; or a skeleton file kept as it
is) reads in Aurora as any skeleton of the module's: the Custom tab
shows the custom palette's categories by name with their entries, a
save writes the skeleton back byte for byte and keeps every entry, and
Refresh Palette makes the same entries (a hak's blueprint in a category
the skeleton lacks left out, a hidden one too). Aurora writes a
category's `NAME` before its `ID`.

- **Checked:** Aurora, `aurora_new_palette.rs` (the captures
  `newpal/`, made by `examples/new_palette_probe_module.rs`).
- **Moonglow:** `crates/mg-module/src/palette.rs` (`new_palette`,
  `empty_skeleton`, `skeleton_file`), `palette_categories.rs`
  (`new_window`).

### Build › Compile › Encounters

Each `CreatureList` entry's `CR` and `Appearance` are refreshed from its
creature blueprint (after the creatures' CRs); entries whose blueprint is
gone are deleted.

- **Checked:** Aurora, `aurora_encounters.rs`.
- **Moonglow:** `crates/mg-module/src/build.rs`.
- **Wiki:** missing.

### Script Wizard output that does not compile in EE

An "Actions Taken" script that opens a store with appraise checks and gives
a party reward includes both `nw_i0_tool` and `nw_i0_plot`, which both
define `HasItem`: the EE compiler fails with "DUPLICATE FUNCTION
IMPLEMENTATION".

- **Checked:** Aurora, `aurora_script_wizard.rs` (Aurora's own script fails
  with the built-in official compiler).
- **Wiki:** missing.

### The conversation tree's letters and Escape

Aurora's conversation tree goes to a line by its row's text as drawn,
and an NPC line's row begins with its speaker (`[OWNER] - Over here.`):
from Root, `o` went past that row to the player's `Off I go.`, `h` past
`[OWNER] - Hello there.` to `Hmm.`, and `[` to the first NPC row, the next
one when typed again. Letters typed in quick succession go by all of them
(`gol` to `Gold, please.`, past `Goodbye.`); a letter after a pause of two
seconds starts over. Escape with a line selected does nothing: the window
stays, and Down goes on from the line.

Under Wine the tree is Wine's own tree control, so two things are Wine's
and not necessarily Windows': the same letter typed again quickly (`gg`,
`ggg`) stayed on the first row beginning with it, and how long a pause
starts over.

- **Checked:** Aurora under Wine, driven on the off-screen display
  (2026-10-26), on a conversation made with `mg dialog-import` from a
  Twine story; watched, not captured (no test reads it).
- **Moonglow:** `crates/mg-ui/src/dialog_view.rs` (`row_text`,
  `type_ahead`), test `the_conversation_tree_s_letters_typed_quickly`.
  Moonglow goes round the rows beginning with a letter typed again and
  starts over after a second; its Escape hands the tree's keys back
  (`docs/deferred.md`, the Settled section).
- **Wiki:** missing.

### A module directory beside its .mod

Opening `modules/name.mod` with a folder `modules/name/` beside it,
Aurora asks, in a window titled "Open directory as a module": "A
directory with the same name has been found. Do you want to open this
directory as a module?", then "YES - open directory" and "NO - open
.mod file", with Yes and No (no Cancel). It asks from the welcome
dialog's list and from File's recent modules alike, every time (the
recent list keeps `name.mod` even when the folder was opened). Yes
loads the folder (its own `module.ifo`, not the `.mod`'s) and unpacks
nothing; No unpacks the `.mod` into `modules/temp0/` and loads that.
Saving the folder writes the changed files into it (the module's
`module.ifo` and the palettes; untouched files keep their times) and
packs the folder into `name.mod`, keeping the `.mod` that was there as
`name.BackupMod`. Aurora's Open lists `.mod` files only: a folder with
no `.mod` is not offered. Its Always open module directories (ini
`Always Open Module Directory`) opens the folder without asking.
Whether Aurora also asks for a folder of the name that holds no module
(no `module.ifo`) was not tried; Moonglow asks only for one that does.

The server does not read module directories: `nwserver -module name`
loads `modules/name.mod` with a folder `modules/name/` beside it (one
holding no module) as if the folder were not there, and with only a
folder of the name (no `.mod`) it fails: "LoadModule() Failed:
Unrecognized file type", "Unable to load module". So the game needs the
`.mod` that saving a module directory writes.

- **Checked:** Aurora 89.8193.37 under Wine, driven on the off-screen
  display (2026-10-26), on `dirprobe.mod` and `dirprobe/` told apart by
  their module names; the question captured as a picture
  (`captures/module-folder/prompt.png` in the oracle's folder), the
  rest watched (no test reads it). The server through `mg serve`
  (private), on a scratch user folder.
- **Moonglow:** `crates/mg-ui/src/module_folder.rs` (the question, in
  Aurora's words, and Options › General's A .mod with its folder beside
  it: ask, the folder, or the `.mod`), `write_mod_beside_folder` in
  `crates/mg-ui/src/lib.rs`; test
  `a_mod_with_its_folder_beside_it_asks_which_to_open`. GitHub issue 30.
- **Wiki:** [Open Module Folder](https://nwn.wiki/spaces/NWN1/pages/38176075/Open+Module+Folder)
  has the question's first two lines; the rest is missing.

## Files and tools

### NWSync repositories

A manifest is `NSYM`, version 3, entry count, mapping count; each entry a
20-byte SHA-1, u32 size, 16-byte name (lowercase, NUL-padded) and u16
type, sorted by SHA-1, name, type; resources repeating earlier bytes go in
the mapping section. Data files are `data/sha1/ab/cd/<sha1>`, each an
`NSYC` compressed buffer (magic, 3, algorithm 0/1/2 for none/zlib/zstd,
uncompressed size; zstd adds 1 and dictionary 0). Zstd frames must declare
their content size: neverwinter.nim decompresses in one shot. With the
module included, its `module.ifo` drops `Mod_HakList`, keeps `Mod_Hak` and
gains `Mod_UUID`; `nss`, `ndb` and `gic` are left out.

- **Checked:** against `nwn_nwsync_write`, `nwn_nwsync_print` and
  `nwn_compressedbuf` (manifests byte-identical), `nwsync.rs`. Not tested
  against the game.
- **Moonglow:** `crates/mg-module/src/nwsync.rs`, `crates/mg-erf`.
- **Wiki:** "NWSync technical guide" shows only the folders.

### A module reloaded when empty is advertised without NWSync

A server given its NWSync repository on the command line (`-nwsyncurl`,
`-nwsynchash`) reloads its module when its last player leaves
(`server.reload-when-empty`, Server Options' "Reload Module When Empty",
on by default) and from then on advertises it without the manifest
(`CServerExoAppInternal::PlayerListChange` loads it again with an empty
`NWSync::Advertisement`): the client is told less of the server (61
bytes where it was 125), and one whose haks came by NWSync leaves at
once. A player who downloads leaves the server for it, so on a server
with nobody else on it, the downloader's second join finds no manifest.
With `reload-when-empty = false` it joins and plays. A client started
with `+connect` ends itself (exit 0) whenever it goes back to the main
menu (`CAutoConnectPanel::Bail`): after a download, and after such a
refused join. With the feminine talk table published and downloaded,
the client's own lookups for a woman still read the masculine one.

- **Checked:** game client and server, `joined.rs`'s
  `joined_nwsync_download` (2026-11-02, the client's network log on),
  and their code (89.8193.37).
- **Moonglow:** `mg_testkit::joined` keeps the module loaded; the
  manual's Publish to NWSync says to.
- **Wiki:** missing.

### Talk tables as `nwn_tlk`'s JSON (nasher's)

`nwn_tlk` writes `{"language":N,"entries":[{"id":…,"text":…,"sound":…,"soundLen":…}]}`,
compact with no line end after it (`-p`: two-space indents, `"key": value`,
still no line end; nasher passes neither unless `tlkFlags` does). An entry
is written when its text or sound is not empty, whatever its flags say;
`text` always, `sound` up to its last non-NUL byte, `soundLen` when the
length rounded to four places (in 64 bits) is above 0, as the 32-bit float
that rounding gives, printed as Nim prints a 64-bit float: shortest
digits, ties to the even one (2.4235000610351562, not …563), fixed while
the point is at most 17 digits in, else `d.ddde+NN`, `.0` after a whole
number. Strings are escaped as Nim's `escapeJson`: `\b \t \n \f \r`,
`\u000b` (lower case), `\u0000`–`\u0007`, `\u000E`–`\u001F` (upper case);
DEL and `/` as they are. Text is read and written in `--nwn-encoding`
(windows-1252 by default), never by the table's language: a byte the
codepage has no character for goes out as the raw byte (so the file isn't
UTF-8), a character it can't write comes in as its UTF-8 bytes, C1
controls included. Read back: flags are text 1, sound 2|4 (with or
without a length), a length alone none; the table has max `id` + 1
entries (one when there are none); a repeated `id` takes the later entry
whole; `language`, `entries`, `id` and `text` are required, `soundLen`
must be a float literal and not negative (otherwise an assertion). An
entry with flags and no text points at the running string offset, one
without flags at 0. A tlk target packs `<file's name>.tlk.json` from its
sources and fails on any other name.

- **Checked:** every shipped `dialog.tlk`/`dialogf.tlk` (ten tables, five
  languages), both ways and pretty, byte for byte
  (`tlk::shipped_talk_tables_as_json_as_nwn_tlk_has_them`); `nasher unpack`
  and `nasher pack` of a tlk target (`nasher::a_talk_table_kept_as_nasher_keeps_it`);
  probes of the edges with `-k debug`.
- **Moonglow:** `crates/mg-tlk/src/json.rs`, `crates/mg-module/src/nasher/tlk.rs`.
- **Wiki:** missing.

### The compiler's debug file (`.ndb`)

`NDB V1.0`, then a line of counts (files, structs, functions, variables,
lines); then `N00 <file>`, `s <fields> <name>` with `sf <type> <name>`
fields (vector is struct 0), `f <start> <end> <params> <ret> <name>` with
`fp <type>`, `v <start> <end> <stackoffset> <type> <name>`, and
`l<file> <line> <start> <end>`. Types `i f s o v`, `tNNNN` a struct, `eN`
an engine structure. Prototypes and global constants appear as functions
at `ffffffff`.

- **Checked:** against the compiler's output, `script_frontend.rs`,
  `script_analysis.rs`.
- **Wiki:** missing.

### Aurora's Build compiles as the built-in compiler, but for an include's `main`

Aurora 8193.37-17's Build Module (Compile › Scripts) makes the bytes of
Moonglow's built-in compiler (neverwinter.nim 0972fc1f) for 992 compiled
scripts of the base game's (every fourth source, a third of them with
LF line ends), for constant expressions, unary minus, strings, floats,
`?:`, shifts, switch, structs, vectors and loops, and for a script both
in the module and in a hak: the module's copy, for both (the game puts
a hak above the module). A script's line ends change no compiled byte,
and Aurora saves the sources as they were. One way of writing differs:
a script that includes a file with a `void main()` of its own. Aurora
takes the include's `main` as the entry point, so an `int
StartingConditional()` script compiles to the include's `main` alone,
as does a script that is only the `#include`; the built-in compiler
(since d20453e3, 2026-08) takes the script's own and passes the other
over as an include. In the game Aurora's condition runs the include's
`main` and fails, always: a script that returns nothing is a failed
condition. Moonglow compiles the batch on one compiler a thread: the
order of a batch changes no byte. By the owner's ruling (2026-11-26)
Moonglow keeps the script's own entry point and warns of each script
whose include's entry point Aurora compiles in its place.

- **Checked:** `aurora_scripts` (captures `script-compile-scale/`, made
  by `tools/aurora/capture_compile_scale.py` and
  `tools/aurora/build_in_aurora.sh`), `engine_include_entry`.
- **Moonglow:** `crates/mg-script/nwscript/` (README), `crates/mg-module/src/build.rs`.
- **Wiki:** missing.

### Binary models from the game's own compiler

`nwmain compilemodel` stores `materialname` in a mesh's texture3 slot
(+0x1A8, dropping a `texture3` given with it) and `renderhint` as a u32 at
+0xE4 (1 None, 2 NormalAndSpecMapped, 3 NormalTangents); with a render hint
it stores tangents at +0x258 and handedness at +0x260. Bézier keys get the
column byte 0x10 | columns (`nwnmdlcomp` writes 0x19, and cuts
`orientationbezierkey` to 9 values). The game's IDs for the three-stop
emitter values are alphaMid 448, colorMid 452, percentStart/Mid/End
464–466, sizeMid 468, sizeMid_y 472, where `nwnmdlcomp` uses 464, 468 and
480–488. `nwnmdlcomp` drops `materialname` and `renderhint`.

- **Checked:** the game's compiler on authored probe models, in the
  client's sandbox; fixtures in `crates/mg-mdl/src/binary.rs` and `ctrl.rs`.
- **Wiki:** missing.

### Where tools differ from the engine

- `nwn_twoda` drops `""` cells, shifting the row, and crashes on a table
  with no non-empty rows (retail `iprp_base1.2da`).
- `nwn_gff` keeps fields in hash order and cannot write back JSON with an
  empty label (BioWare's own palettes have one).
- `nwn_script_comp --erfs` puts later archives above earlier ones.
- nasher drops `Mod_ID` and an area's `Version` when unpacking, and rounds
  floats to 4 places (−π becomes +π in `Bearing`): packed modules' objects
  move up to 0.011 m and turn up to 1° in the game.
- nwn.py's script-spec reader misses constants with lowercase letters
  (`DAMAGE_BONUS_1d4`).

- **Checked:** `twoda.rs`, `nwn_gff_diff.rs`, `scripts.rs`, `nasher.rs`,
  `engine_modules.rs`, `nwscript_spec.rs`.
