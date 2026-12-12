---
type: Fact
title: "NWN:EE engine combat formulas measured (BR101)"
description: "What the NWN:EE engine was measured to compute for a creature's armor class, attacks, saves, SR and hit points, where it departs from the rules text, and how its script/NWNX readers differ."
tags: [rules]
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-12T22:47:58Z }
touches: [crates/mg-rules/src/combat.rs, crates/mg-corpus-tests/tests/engine_combat.rs]
asks:
  - How does the game compute Tumble or monk armor class?
  - "Why does GetAC differ from the Combat section's armor class?"
  - "Why does an item's +20 saving throw bonus not count?"
  - How are attacks per round counted past level 20 or with creature weapons?
  - Why does an unarmed creature make an extra attack in a fight?
fingerprint: v2-ca03a1de85a02a6e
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
- BAB past 20: +1 per 2 levels; attacks per round use the first-20-levels BAB only. Creature weapons: BAB count of attacks; they need Creature Weapon Proficiency (feat 289, baseitems ReqFeat0), else the game unequips them and the creature fights unarmed; their own enhancement/AB/Weapon Focus count in a fight. Crossbows: full attacks without Rapid Reload. Double weapon's other end is a light offhand.
- Readers: GetAC excludes size and the Dodge feat; NWNX_Creature_GetAttackBonus excludes size and a creature weapon's own enhancement/AB/focus (they count in a fight); NWNX GetAttacksPerRound excludes Haste's extra attack; GetArmorClassVersus on a fresh creature = flat-footed (Uncanny Dodge keeps Dex), with size.
- NWNX GetAttackBonus crashed nwserver when every hand was asked; ask melee/ranged by the right weapon, offhand only with a non-shield weapon.
- Fights (NWNX_Damage attack event, NWNX_DAMAGE_SKIP=n; attacks_in_a_fight_match_nwnx, 29 attackers, ~500 hits a run, 10/10 runs): each attack's bonus, the round's count and each hit's damage (iBase + the kinds; within dice+bonus, x multiplier on result 3) match. Situational modifiers, measured: -4 while the attacker does not see its target (GetObjectSeen(target, attacker) == 0; what looked like "the first round is 4 lower"), +2 while it flanks it (NWNX_Creature_GetIsFlanking; with attackers 5 m apart a neighbor on the far side made it random, about 6 runs in 10, and it looked like a monk-only +2). An attack of opportunity (iAttackType 65002) takes a slot of the round; an "unarmed extra" (iWeaponAttackType 8) was seen only in rounds with an AoO, not in all of them (cause not isolated), so it is not an extra attack per round. Haste's attack is type 6 at the first attack's bonus. Count a round's slots as the max iAttackNumber over non-type-8 events, from the second round. Plot also ignores an item's damage penalty.
