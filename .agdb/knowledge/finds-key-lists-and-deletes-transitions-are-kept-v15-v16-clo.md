---
type: Decision
title: "Find's key lists and Delete's transitions are kept (V15, V16 closed)"
description: "How a second Find reuses the layers' wanted key list, how Delete finds transitions by a destination-tag map, and what each is keyed by."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T18:21:04Z }
touches: [crates/mg-module/src/search.rs, crates/mg-module/src/rename.rs, crates/mg-module/src/lib.rs]
asks:
  - Why is a second Find with haks and game still 13 ms?
  - "What invalidates Kept's wanted list?"
  - How does links_into find transitions without walking every resource?
  - "What is Module::names_revision?"
fingerprint: v2-40d73af2e52e69c8
created: 2026-11-28
author: augustaugur
---
Kept::wanted (search.rs) lists the searched layers' keys once, keyed by GameData::generation, each layer's (label, fingerprint) and Module::names_revision (lib.rs: one global counter, bumped when a key is added or removed, not when bytes are set again; a clone changed apart gets its own number). Layers must be in the key: a ResMan rescan changes layers without bumping the game's revision. Kept::outside is keyed by ResKey alone (one layer reads each key) so no String clone per key per Find. What is left of a second Find over 45,000 blueprints, about 13 ms, is the walk of the kept results, their sort and joined(): a Find's own work. UsageIndex::tag_areas is a TagMaps (area counts plus LinkedTo leads by destination tag); links_into sorts and dedups (ResKey, index) leads, same order as the old walk (test the_map_of_transitions_finds_what_the_walk_does keeps the walk as the oracle). Timed 28 Nov at load 11-20 (quiet lock held, other sessions' rustc outside it): V15 second Find 21/27/36 -> 12/15/23 ms, V16 first question 309/324/449 -> 148/189/230 ms, later ones 120/134/190 -> 0.9 ms.
