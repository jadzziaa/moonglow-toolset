---
type: Fact
title: "NWN:EE engine combat formulas measured (BR101)"
description: "What the NWN:EE engine was measured to compute for a creature's armor class, attacks, saves, SR and hit points, where it departs from the rules text, and how its script/NWNX readers differ."
tags: [rules]
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-12T21:48:56Z }
touches: [crates/mg-rules/src/combat.rs, crates/mg-corpus-tests/tests/engine_combat.rs]
asks:
  - How does the game compute Tumble or monk armor class?
  - "Why does GetAC differ from the Combat section's armor class?"
  - "Why does an item's +20 saving throw bonus not count?"
  - How are attacks per round counted past level 20 or with creature weapons?
fingerprint: v2-16e68d987d38a1d7
created: 2026-12-12
author: August
---
Measured with nwserver probes in engine_combat.rs (Dec 2026), not from the rules text:

- Tumble AC = base ranks / TUMBLE_NUM_RANKS_PER_AC_BONUS (5); Dex does not count. Dodge items stack; Haste item = +4 dodge.
- Monk AC (armor row 0, no shield): levels/5 from class levels even without feat 260; Wisdom needs feat 260 AND monk levels.
- Pale Master AC 2 + 2*(lvl/4); Red Dragon Disciple AC 1-4:+1, 5-7:+2, 8-9:+3, 10-14:+4, +1 per 5 after - both from class levels, not feats. Champion of Torm saves +lvl/2 only with Sacred Defense (904).
- Deathless Vigor HP = 30 + 3*p + 5*(p/5), p = PM levels past 10 (fighter: flat 30).
- An item saves property over +12 counts NOTHING (+12 counts, +13..+20 dropped); two items add up to the +20 limit.
- Plot creatures ignore their items' decreases (AC, ability, saves, attack penalty).
- Immobile creature (WalkRate 1) wearing any item: Dex counts as 3. Abilities floor at 3 after racial adjustment.
- BAB past 20: +1 per 2 levels; attacks per round use the first-20-levels BAB only. Creature weapons: BAB count of attacks. Crossbows: full attacks without Rapid Reload. Double weapon's other end is a light offhand.
- Readers: GetAC excludes size and the Dodge feat; NWNX_Creature_GetAttackBonus excludes size and reads creature-weapon creatures as unarmed; NWNX GetAttacksPerRound excludes Haste's extra attack; GetArmorClassVersus on a fresh creature = flat-footed (Uncanny Dodge keeps Dex), with size.
- NWNX GetAttackBonus crashed nwserver when every hand was asked; ask melee/ranged by the right weapon, offhand only with a non-shield weapon.
