---
type: Research Note
title: Creature challenge rating (Aurora's calculation)
description: How Aurora computes a creature's challenge rating (the engine only returns the stored value) and shows it in Creature Properties, worked out from probe creatures and every stock blueprint and checked against Aurora; implemented in mg_rules::challenge.
tags: [creatures, challenge-rating, aurora, rules]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-28T09:00:08Z }
sources:
  - id: nwtoolset
    resource: "nwtoolset.exe 89.8193.37, 0x52EDE0-0x531874 (the calculation), 0x60B29C and 0x6157B0 (the templates)"
  - id: captures
    resource: "~/.local/share/moonglow-oracle/captures/creature-cr-*.mod, creature-cr-shown.tsv"
  - id: charged-gear
    resource: crates/mg-rules/src/items.rs
    title: Aurora Creature CR and the game value a charge-consuming spell differently
  - id: report
    resource: "a builder's report for 5.16.0: epic undead rated high and low against Aurora, and a request for the decimal value"
---

# Creature challenge rating (Aurora's calculation)

Aurora computes a creature's `ChallengeRating` when its Creature Properties
open (Basic › Challenge Rating; Advanced › Challenge Rating shows the value
before rounding too, below) and stores it on OK, and recomputes every
blueprint's in Build › Build Module › Compile › Creature CR (on by default).
The engine does not: `GetChallengeRating` returns the stored value (a
creature spawned with 42 stored reports 42), so Aurora is the only oracle.
Moonglow's implementation is `mg_rules::challenge` (`GameData::challenge`).

## Where it comes from

Black-box fitting on probe creatures (below) got the structure (hit points
per class hit die, natural AC, feats, racial modifiers, rounding above 1,
fractions below) but not a formula that matched every probe. The
calculation was then read from `nwtoolset.exe` (89.8193.37): the function
that reads `CRValue` (feat.2da), `CRModifier` (racialtypes.2da), `HitDie`,
`SavingThrowTable`, `Innate` (spells.2da), `WALKRATE`/`MOVERATE`
(creaturespeed.2da, appearance.2da) and fractionalcr.2da `Min` and
`Denominator`, at 0x52EDE0–0x531874 with the fraction step at 0x531C58.
Only the arithmetic was taken from it; the result is checked against
Aurora's own output.

## The calculation

L is the sum of the class levels (classes with a level above 0). Each term
is computed and added to a single-precision running sum:

| term | value |
|---|---|
| level | 0.15 L |
| natural AC | 0.1 × NaturalAC |
| gear | 0.2 L × V / (20000 L + 100000), V the gear's value in gold |
| hit points | 0.2 L × HitPoints / E × walk / PC walk |
| abilities | 0.1 L × (Str + Dex + Con + Int + Wis + Cha) / (L + 50) |
| special abilities | 0.15 L × S / (L(L + 1) + 5L), when S > 0 |
| spells | 0.15 L × P / (L(L + 1)), when P > 0 |
| saves | 0.15 L × (B + fortbonus + refbonus + willbonus) / B |
| feats | 0.1 L × F / (L/2 + 7) |

- **E**, the expected hit points: for each class, level × (die + 1) / 2
  added to the total and truncated (Fighter 5: 27). The die is the class's
  `HitDie`, or the largest template hit die if that is larger: for each
  entry of `TemplateList` (what Apply Template wrote: `TemplateID`, a
  crtemplates.2da row), `NEWHD` under `[NAME]` in `tmlt_<NAME>.ini` (a
  resource of the game's key, type INI). Lich, Vampire, Curst, Revenant,
  Mummy, HalfDragon1 and 2 have 12, Paragon 15; HalfFiend, HalfCele and
  XVIMBEAST none (0). `HitPoints` is the base (rolled) hit points;
  Constitution's do not count.
- **walk**: creaturespeed.2da `WALKRATE` of the creature's `WalkRate` row
  (Statistics › Movement Rate). If that row's `Label` is `Default` (row 7),
  or the field is missing, the row whose `2DAName` is the appearance's
  `MOVERATE` (a human's NORM: 1.75). **PC walk** is row 0's (2.00). (The
  first probes set `MovementRate`, which no UTC has and Aurora does not
  read, and every stock bandit has `WalkRate` 7, so they showed the
  appearance alone.)
- **V** is the total value of equipped items (`Equip_ItemList`). Carried
  items (`ItemList`), creature weapons, and hides do not count. Aurora
  recalculates each value. Changing the Black Blade of Disaster's stored
  `Cost` from 1 to 1,000,000 leaves the rating unchanged. `AddCost` counts.
  `GameData::item_cost_in_aurora` differs from the game in two ways.
  - A passive property can name its own `CostTable`. Zero uses the type's
    `CostTableResRef` in itempropdef.2da. The Black Blade's On Hit Cast
    Spell specifies table 13 (spell level) in place of 26 (caster level).
    Aurora values the blade at 3,920,650 gp and the game at 3,212,110 gp.
  - Cast Spell uses its full cost, even on an empty item. The
    [game price](../findings.md#items-and-costs) scales spells that
    consume charges by the number left. See [Charged gear](#charged-gear).
- **S**: the spells.2da `Innate` levels of `SpecAbilityList`.
- **P**: the `Innate` levels of the spells each class casts from:
  `MemorizedList0`–`9` for classes that memorize (classes.2da
  `MemorizesSpells`), `KnownList0`–`9` for the others (a wizard's known
  spells count nothing, a sorcerer's do); plus the special abilities
  again, which so count in both terms. Cantrips add nothing (Aurora adds
  0.5 and truncates).
- **B**: the base saves (Fortitude + Reflex + Will) of every class's
  SavingThrowTable at its level; 1 if they add up to 0.
- **F**: feat.2da `CRValue` of each feat, read as an integer (so `0.5` and
  `0.2`, most feats, count 0 and `1` counts 1); a feat with no CRValue
  (`****`) counts 1.

Then the sum is multiplied by racialtypes.2da `CRModifier` of the race (if
it has one), and rounded:

- above 0.75: if below 1.5, 0.25 less; then to the nearest whole number,
  halves down (the fraction must exceed 0.5 to round up);
- at most 0.75: 0.35 less, then rounded the same way.

`CRAdjust` is added to both the value and the rounded number. If the value
is then above 0.75, the rating is the rounded number; otherwise it is a
fraction: the first fractionalcr.2da row whose `Min` the value reaches
(0.40 → 1/2, 0.30 → 1/3, 0.20 → 1/4, 0.15 → 1/6, else 1/8). A creature
without class levels is rated 1/8.

Special abilities count once, whatever the classes (probes with one,
two and three classes and 1 to 30 special abilities).

## What Creature Properties shows

Advanced › Challenge Rating has **Calculated** (read-only), **Adjustment**
and **Challenge Rating**. Calculated is the value after the shift (0.25
below 1.5, 0.35 at most 0.75) and before `CRAdjust` and the fraction: the
single-precision value with two decimal places, rounded (28.268 shows
28.27, 18.125 18.12 and 23.375 23.38, as Rust's `{:.2}` does). Basic shows
the rating alone. Moonglow shows the same: Calculated on Advanced
(`Challenge::calculated_text`), the rating on Basic and Advanced.

Two things in Creature Properties differ from Build, and Moonglow follows
Build:

- **Hit points.** As it opens, Creature Properties raises the base hit
  points to one a level (a wizard 30 with 20 shows 30 on Statistics) and
  rates the creature so: Calculated 15.67 and rating 16 for a lich wizard
  30 with 20 hit points, which Build rates 15 (15.33). Moonglow does not
  change the hit points (`docs/deferred.md`).
- **The alhoon without its known spells.** `x2_mindflayer003`
  (aberration 8, sorcerer 8, the lich template) with its sorcerer's
  known spells removed shows Calculated 15.04 beside a rating of 18. Build
  rates it 18 too, and Moonglow 18.04. Without the template, or with its
  known spells, Calculated agrees with the rating. Why the field shows
  15.04 there was not worked out.

## The builder's report (5.16.0)

Moonglow rated 92 of the game's 1582 stock creature blueprints differently
from Aurora's Build, among them the epic undead: the demilich and the
summoned lich 30 (31 and 30 for Aurora's 24 and 23), the alhoon (21 for
18), the mummy warrior (21 for 22). The terms that differed:

- the walk rate (the creature's `WalkRate`, not its appearance's): the
  dragon familiars, the mummy warrior, the golem, the formian queen
  (Immobile: no hit point term at all), the basilisk, the old man;
- template hit dice: the demilich, the summoned lich 30, the alhoon;
- Aurora's item value: the Black Blade of Disaster.

Stripping one term at a time from each of the 92 (`ablate=`) and reading
Calculated in Creature Properties for 16 of them found the terms; the
code at 0x52F12D (a list on the creature, `TemplateList`, read through
0x6157B0 and the `TMLT_`/`NEWHD` strings) and 0x52F866 (the `WalkRate`
row's `Label` against `Default`) confirmed them. Ratings, before and after
the fix, with the values Creature Properties showed:

| blueprint | Aurora | before | before (calculated) | after | after (calculated) | Aurora (calculated) |
|---|---|---|---|---|---|---|
| `nw_gntfrost` | 10 | 11 | 10.82 | 10 | 10.12 |  |
| `nw_lich001` | 28 | 28 | 28.27 | 28 | 28.27 | 28.27 |
| `nw_lichboss` | 21 | 21 | 20.56 | 21 | 20.56 |  |
| `nw_oldman` | 1/4 | 1/6 | 0.19 | 1/4 | 0.24 | 0.24 |
| `nw_oldwoman` | 1/4 | 1/6 | 0.19 | 1/4 | 0.24 |  |
| `x0_basilisk` | 5 | 6 | 5.95 | 5 | 5.35 | 5.35 |
| `x0_fm_fdrg05` | 3 | 4 | 3.60 | 3 | 3.40 |  |
| `x0_fm_fdrg07` | 4 | 5 | 4.62 | 4 | 4.36 |  |
| `x0_fm_fdrg09` | 5 | 6 | 5.64 | 5 | 5.31 |  |
| `x0_fm_fdrg11` | 6 | 7 | 6.73 | 6 | 6.34 |  |
| `x0_fm_fdrg13` | 7 | 8 | 7.76 | 7 | 7.30 |  |
| `x0_fm_fdrg15` | 8 | 9 | 8.85 | 8 | 8.32 |  |
| `x0_fm_fdrg17` | 9 | 10 | 9.86 | 9 | 9.26 |  |
| `x0_fm_fdrg19` | 10 | 11 | 10.86 | 10 | 10.19 |  |
| `x0_fm_fdrg21` | 11 | 12 | 12.16 | 11 | 11.42 |  |
| `x0_fm_fdrg22` | 12 | 13 | 12.66 | 12 | 11.89 |  |
| `x0_fm_fdrg23` | 12 | 13 | 13.20 | 12 | 12.38 |  |
| `x0_fm_fdrg24` | 13 | 14 | 13.70 | 13 | 12.85 |  |
| `x0_fm_fdrg25` | 13 | 14 | 14.22 | 13 | 13.33 |  |
| `x0_fm_fdrg26` | 14 | 15 | 14.72 | 14 | 13.80 |  |
| `x0_fm_fdrg27` | 14 | 15 | 15.25 | 14 | 14.28 |  |
| `x0_fm_fdrg28` | 15 | 16 | 15.74 | 15 | 14.74 |  |
| `x0_fm_fdrg29` | 15 | 16 | 16.27 | 15 | 15.22 |  |
| `x0_fm_fdrg30` | 16 | 17 | 16.76 | 16 | 15.68 | 15.68 |
| `x0_fm_fdrg31` | 16 | 17 | 17.28 | 16 | 16.16 |  |
| `x0_fm_fdrg32` | 17 | 18 | 17.77 | 17 | 16.62 |  |
| `x0_fm_fdrg33` | 17 | 18 | 18.29 | 17 | 17.10 |  |
| `x0_fm_fdrg34` | 18 | 19 | 18.82 | 18 | 17.58 |  |
| `x0_fm_fdrg35` | 18 | 19 | 19.33 | 18 | 18.06 |  |
| `x0_fm_fdrg36` | 19 | 20 | 19.82 | 19 | 18.51 |  |
| `x0_fm_fdrg37` | 19 | 20 | 20.34 | 19 | 18.98 |  |
| `x0_fm_fdrg38` | 19 | 21 | 20.82 | 19 | 19.43 |  |
| `x0_fm_fdrg39` | 20 | 21 | 21.33 | 20 | 19.90 |  |
| `x0_fm_fdrg40` | 20 | 22 | 21.82 | 20 | 20.35 |  |
| `x0_fm_pdrg003` | 2 | 3 | 2.50 | 2 | 2.36 |  |
| `x0_fm_pdrg009` | 5 | 6 | 5.82 | 5 | 5.49 |  |
| `x0_fm_pdrg013` | 7 | 8 | 7.92 | 7 | 7.47 |  |
| `x0_fm_pdrg015` | 8 | 9 | 8.98 | 8 | 8.47 |  |
| `x0_fm_pdrg017` | 9 | 10 | 9.96 | 9 | 9.38 |  |
| `x0_fm_pdrg019` | 10 | 11 | 10.93 | 10 | 10.29 |  |
| `x0_fm_pdrg020` | 11 | 12 | 11.51 | 11 | 10.83 |  |
| `x0_fm_pdrg021` | 11 | 12 | 12.13 | 11 | 11.42 |  |
| `x0_fm_pdrg022` | 12 | 13 | 12.63 | 12 | 11.88 |  |
| `x0_fm_pdrg023` | 12 | 13 | 13.16 | 12 | 12.37 |  |
| `x0_fm_pdrg024` | 13 | 14 | 13.65 | 13 | 12.83 |  |
| `x0_fm_pdrg025` | 13 | 14 | 14.18 | 13 | 13.31 |  |
| `x0_fm_pdrg026` | 14 | 15 | 14.67 | 14 | 13.77 |  |
| `x0_fm_pdrg027` | 14 | 15 | 15.19 | 14 | 14.25 |  |
| `x0_fm_pdrg028` | 15 | 16 | 15.68 | 15 | 14.70 |  |
| `x0_fm_pdrg029` | 15 | 16 | 16.20 | 15 | 15.18 |  |
| `x0_fm_pdrg030` | 16 | 17 | 16.69 | 16 | 15.64 |  |
| `x0_fm_pdrg031` | 16 | 17 | 17.21 | 16 | 16.11 |  |
| `x0_fm_pdrg032` | 17 | 18 | 17.69 | 17 | 16.57 |  |
| `x0_fm_pdrg033` | 17 | 18 | 18.21 | 17 | 17.04 |  |
| `x0_fm_pdrg034` | 17 | 19 | 18.70 | 17 | 17.49 |  |
| `x0_fm_pdrg035` | 18 | 19 | 19.21 | 18 | 17.96 |  |
| `x0_fm_pdrg036` | 18 | 20 | 19.69 | 18 | 18.41 |  |
| `x0_fm_pdrg037` | 19 | 20 | 20.20 | 19 | 18.88 |  |
| `x0_fm_pdrg038` | 19 | 21 | 20.68 | 19 | 19.33 |  |
| `x0_fm_pdrg039` | 20 | 21 | 21.19 | 20 | 19.80 |  |
| `x0_fm_pdrg040` | 20 | 22 | 21.67 | 20 | 20.24 |  |
| `x0_fm_pdrg08` | 5 | 6 | 5.73 | 5 | 5.40 |  |
| `x0_form_queen` | 20 | 25 | 26.02 | 20 | 21.16 | 21.16 |
| `x0_form_warrior` | 4 | 3 | 3.49 | 4 | 3.71 |  |
| `x0_wyrmling_blk` | 3 | 4 | 3.63 | 3 | 3.47 |  |
| `x0_wyrmling_brs` | 4 | 5 | 4.66 | 4 | 4.49 |  |
| `x0_wyrmling_brz` | 5 | 6 | 5.62 | 5 | 5.37 |  |
| `x1_fm_fdrg21` | 11 | 12 | 12.16 | 11 | 11.42 |  |
| `x1_fm_fdrg22` | 12 | 13 | 12.66 | 12 | 11.89 |  |
| `x1_fm_fdrg23` | 12 | 13 | 13.20 | 12 | 12.38 |  |
| `x1_fm_fdrg24` | 13 | 14 | 13.70 | 13 | 12.85 |  |
| `x1_fm_fdrg25` | 13 | 14 | 14.22 | 13 | 13.33 |  |
| `x1_fm_fdrg26` | 14 | 15 | 14.72 | 14 | 13.80 |  |
| `x1_fm_fdrg27` | 14 | 15 | 15.25 | 14 | 14.28 |  |
| `x1_fm_fdrg28` | 15 | 16 | 15.74 | 15 | 14.74 |  |
| `x1_fm_fdrg29` | 15 | 16 | 16.27 | 15 | 15.22 |  |
| `x1_fm_fdrg30` | 16 | 17 | 16.76 | 16 | 15.68 |  |
| `x1_fm_pdrg21` | 11 | 12 | 12.13 | 11 | 11.42 |  |
| `x1_fm_pdrg22` | 12 | 13 | 12.63 | 12 | 11.88 |  |
| `x1_fm_pdrg23` | 12 | 13 | 13.16 | 12 | 12.37 |  |
| `x1_fm_pdrg24` | 13 | 14 | 13.65 | 13 | 12.83 |  |
| `x1_fm_pdrg25` | 13 | 14 | 14.18 | 13 | 13.31 |  |
| `x1_fm_pdrg26` | 14 | 15 | 14.67 | 14 | 13.77 |  |
| `x1_fm_pdrg27` | 14 | 15 | 15.19 | 14 | 14.25 |  |
| `x1_fm_pdrg28` | 15 | 16 | 15.68 | 15 | 14.70 |  |
| `x1_fm_pdrg29` | 15 | 16 | 16.20 | 15 | 15.18 |  |
| `x1_fm_pdrg30` | 16 | 17 | 16.69 | 16 | 15.64 |  |
| `x2_demilich001` | 24 | 31 | 31.16 | 24 | 24.12 | 24.12 |
| `x2_dracolich001` | 43 | 43 | 42.51 | 43 | 42.51 |  |
| `x2_golem001` | 35 | 28 | 28.46 | 35 | 35.48 | 35.48 |
| `x2_mindflayer003` | 18 | 21 | 21.40 | 18 | 18.28 | 18.28 |
| `x2_s_bblade` | 39 | 34 | 33.58 | 39 | 39.25 | 39.25 |
| `x2_s_lich_20` | 21 | 21 | 23.36 | 21 | 23.36 | 23.36 |
| `x2_s_lich_22` | 25 | 25 | 24.93 | 25 | 24.93 |  |
| `x2_s_lich_24` | 22 | 22 | 23.84 | 22 | 23.84 |  |
| `x2_s_lich_26` | 23 | 23 | 25.38 | 23 | 25.38 |  |
| `x2_s_lich_30` | 23 | 30 | 29.82 | 23 | 22.89 | 22.89 |
| `x2_s_mummywarr` | 22 | 21 | 20.89 | 22 | 22.36 | 22.36 |
| `x3_masterius001` | 32 | 32 | 62.77 | 32 | 62.77 | 62.77 |
| `x3_wereboar001` | 9 | 8 | 8.03 | 9 | 8.69 |  |


## Checked against Aurora

`stock_and_epic_challenge_ratings_match_aurora` rates 6668 creatures from
Build captures made by `crates/mg-corpus-tests/examples/cr_probe3_module.rs`
(`tools/aurora/build_in_aurora.sh` with `MOONGLOW_BUILD_COMPILE=creature`):

- `creature-cr-epic.mod`: every stock creature blueprint as it is (1582),
  and probes: the undead class (d12) at levels 1 to 40 as an undead and a
  human with hit points swept, fighters 21 to 40 as undead, a level list
  (`LvlStatList`) with larger hit dice (no effect), special abilities 1 to
  30 with one, two and three classes, 10 to 80 feats of CRValue 1 and the
  epic feats at levels 5 and 30, saves past level 20 with bonuses, each
  template on a wizard 10, two templates, templates at epic levels and
  with several classes, the alhoon's variants, every `WalkRate` and none,
  and the Black Blade with its stored `Cost`, properties and `AddCost`
  changed;
- `creature-cr-ablate.mod`: the same stock blueprints, and the 92 that
  differed each with one term taken out (gear, feats, special abilities,
  spells, save bonuses, race, adjustment, natural AC, abilities,
  appearance, level list).

All match. `calculated_ratings_match_aurora_s_creature_properties` holds
Calculated, as Moonglow shows it, to the 166 values read in Creature
Properties (`creature-cr-shown.tsv`, OCR of the field; the hit point rule
above applied, the four alhoon readings left out). The older captures:

`crates/mg-corpus-tests/tests/aurora_creatures.rs`
(`challenge_ratings_match_aurora`) rates the 4182 probe creatures of four
captures and compares with what Aurora's Build stored; all match. The
creatures are the bandit
`nw_bandit001` made plain (no feats, abilities 10, natural AC 0, Fighter 5,
base HP 25) with one thing changed, made by
`crates/mg-corpus-tests/examples/cr_probe2_module.rs`:

- `creature-cr-build.mod` (default mode): levels 1–40, hit points, natural
  AC 1–30, feats (CRValue 1, 0.5, 0.2), special abilities 1–10, each
  ability, every class at levels 1, 5, 10, every race, save bonuses,
  skills, sizes, several classes;
- `creature-cr-hp.mod` (`hp`): hit points 1–300 against levels 1–20 for
  hit dice d4–d12;
- `creature-cr-fine.mod` (`fine`): the same in single steps, and levels
  1–40 at 1 hit point;
- `creature-cr-terms.mod` (`terms`): movement rates 0–8, a fast appearance,
  single special abilities, wizard and sorcerer spell lists, equipped and
  carried items, feats without a CRValue, each over hit points 1–90 (where
  the rating steps up shows the change's size).

### Charged gear

On December 28, 2026, Aurora 89.8193.37 rebuilt 5,040 challenge ratings
with **Build Module** › **Compile** › **Creature CR**. Each test used the
plain level 5 fighter from `creature-cr-terms.mod` at 1–90 base hit points.
The fighter held one short sword in the right hand. Each sword had a
stored `Cost` of 1,234 gp. Each initial rating was 42. Changing the hit
points exposed differences that rounding would hide on a single creature.

Of the 16 swords in `creature-cr-charges.mod`, three used Acid Fog at
1 charge per use. At 0, 10, and 50 charges, all 90 ratings matched the
plain sword with 99,000 gp of `AddCost`. At 10 charges the game adds
19,800 gp. That control differed at 34 hit point values. Acid Fog at
3 charges per use gave the same ratings at 0, 20, and 50 charges. Aid
also matched at 0 and 50.

The 40 swords in `creature-cr-charge-rows.mod` covered rows 2–6 of
iprp_chargecost.2da with 0, 1, 10, 50, 100, and 250 charges. All six
sets of ratings for each row matched the plain sword with the full
spell value added. Row 7 (0 Charges/Use) was also constant. The test
measured the rating Aurora saves. It did not measure a sale price.

## Earlier probes

`creature-probes.mod` (`examples/cr_probe_module.rs`, the bandit with base
HP 10, Str 15, Dex 13, Con 12 and its 11 feats) holds 22 creatures opened
and confirmed in Creature Properties; `aurora_creatures.rs` checks their
maximum hit points.
