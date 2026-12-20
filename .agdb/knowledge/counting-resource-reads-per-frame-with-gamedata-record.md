---
type: How-to
title: "Counting resource reads per frame with GameData::record"
description: "How to count what a view reads from the game's resources on each idle frame, and why a recording over many frames undercounts."
tags: []
status: deprecated
generated: { by: agdb/0.2.0, at: 2026-12-05T09:33:38Z }
touches: [crates/mg-resman/src/record.rs, crates/mg-ui/src/blueprint/creature.rs]
asks:
  - How do I count resource reads per frame in a UI test?
  - "Why does GameData::record show so few reads over 50 frames?"
  - "How was the creature Advanced page's Calculated label measured?"
fingerprint: v2-2881b73f3a9b6a91
created: 2026-12-05
author: augustaugur
---
A ResMan recording (GameData::record, ResMan::record) keeps each resource once: over 50 frames it shows the unique keys read, not the reads per frame. While a recording is under way the table caches also note their reads again (lists made from tables are made again), so a recording sees 2DA reads that an unrecorded frame does not make.

To see what a view reads every frame: settle, run one frame, then start a recording, run one more frame, finish it, and filter the reads by the Debug text of the key (for example '.uti' for item blueprints, 'tmlt' for template INIs). The table reads in that list are the recording's own; the UTI and INI reads are the view's.

Used for Review 5.16's BP2 (creature Advanced page, Calculated label, ten stock items worn): 24 reads in one idle frame (10 UTI, 1 template INI) before the per-form cache (blueprint/creature.rs form_challenge), 3 (none of them UTI) after. The frame time did not move measurably (0.6 to 0.8 ms both ways, optimized test build).
