---
type: Gotcha
title: SQLite reads a whole blob for substr(); use incremental blob I/O for a header
description: "Why GameStorage::stored_head reads an NWSync data file's header through rusqlite's blob_open rather than SQL substr()."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T08:50:45Z }
touches: [crates/mg-nwsync/src/game.rs, crates/mg-nwsync/src/haks.rs, crates/mg-nwsync/src/cache.rs]
asks:
  - "Why does GameStorage::stored_head use blob_open instead of substr?"
  - Does SQLite substr on a blob read the whole value?
  - How are NWSync resource sizes found when the manifest says 0?
  - "Why does mg-nwsync enable rusqlite's blob feature?"
fingerprint: v2-4bb71011e23acbca
created: 2026-12-05
author: augustaugur
---
GameStorage::stored_head reads a data file's first 16 bytes (the NSYC header, with the resource's size) through rusqlite's blob_open (the blob feature, enabled in crates/mg-nwsync/Cargo.toml), not through SQL. substr(data, 1, 16) loads the whole value, its overflow pages too: on a fixture of 4,000 blobs (257 MB), measured with /proc/self/io rchar, it read 273.9 MB per pass, exactly as select data did. length(data) alone is answered from the row header. blob_open read 11.55 MB (index and leaf pages), 46 ms became 26 ms warm. haks::sizes takes sizes this way for manifests the game kept without their file (every size 0, the usual case: the game's manifest_cache table is empty). Cache files read only their first 16 bytes and their length (Cache::stored_head). Review 5.16 FM2.
