---
type: Fact
title: "Held items: own-node skins drawn, posed by the item's own animation or default; bows in the left hand"
description: "How the client draws a held item's skin (bow string, whip lash, sling cords), how it poses held items and which hand holds bows and crossbows, and how mg-preview's compose matches it."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T01:43:23Z }
touches: [crates/mg-preview/src/compose.rs, crates/mg-preview/src/creature.rs, crates/mg-corpus-tests/tests/client_render/batch10.rs]
asks:
  - Why is a bowstring or whip lash missing on a creature in Moonglow?
  - Which animation poses a held item such as a sling or whip?
  - Which hand does the client hold a bow or crossbow in?
  - "Why does a previews test lose the creature's weapon?"
fingerprint: v2-dc1f75222294c4bc
created: 2026-11-29
author: augustaugur
---
2026-11-28 batch10_held_skin (+ MG_B10_HELD_SET=ranged), pictured in one pose (pause1) on human men: the client draws a held item's skin weighted to the item's OWN nodes (longbow strings wbwln_m_* text 011 and BioWare-compiled 012, whip lash wwhip_m_011, one heavy crossbow's string wbwxh_t_011, one sling's cords wbwsl_011). Shortbows (wbwsh_m_*), light crossbows, other models, bodies and poses are INFERRED. compose::without_skins had hidden every held item's skin; now kept when own_nodes (text: bones resolved by name; compiled: node numbers < nodes and < inverse_bind). Skins to the skeleton's nodes (lforearm_g) stay hidden (weights to unknown names are dropped, bones empty).

A held item is posed by its own animation of the name the creature plays, else its 'default' (Composed::held_pose via part_sampled for non-animated held parts; anims are loaded for held items in place_unguarded). The sling's default gathers its cords in the hand; at rest they hang to the knee. Torch emitters still use equip's end (emitting()).

Also pictured: a longbow (WeaponWield 5) worn in the right-hand slot is held in lhand; a heavy crossbow (6; shortbows and light crossbows inferred) in the right hand raises the arm via the skeleton's xbowr overlay (CROSSBOW_OVERLAY, like torchl). previews.rs test needs FeatList (weapon proficiencies) or from_utc_as_the_game drops the item.
