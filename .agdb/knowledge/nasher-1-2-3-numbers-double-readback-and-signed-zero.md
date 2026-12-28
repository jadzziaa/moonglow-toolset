---
type: Gotcha
title: "nasher 1.2.3 numbers, Double readback and signed zero"
description: "Why nasher JSON needs exact decimal parsing, how older trees avoid incidental rewrites, and where a zero can lose its sign."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-28T05:33:09Z }
touches: ["crates/mg-gff/src/json.rs:TextStyle::NASHER", "crates/mg-module/src/nasher/mod.rs:Conversion::from_text", "crates/mg-module/src/nasher/project.rs:same_source", "crates/mg-module/src/nasher/project.rs:Project::save", "apps/mg/src/merge.rs:merge_gff"]
asks:
  - Why does an unrelated coordinate change from 95.9779 to 95.97790000000001?
  - Why does 15000000000000030.0 read back two units low?
  - Why did locking an object rewrite an old .git.json?
  - Why does merge-gff conflict over the sign of zero?
fingerprint: v3-7eb18b4d532be105.71826950d54abf1f.47887d3eb1ecb9c4.bcb2a22c1fad64f7.a8d8fce8699bad08.09e42cd79e74e130
created: 2026-12-28
author: august
---
Compare nasher 1.2.3's unpacked files directly. The 1.1.3 release used 16 significant digits. Releases 1.2.0 through 1.2.2 still wrote negative zero. A file with a real edit can change spelling once. A lock or an area Version alone must leave the earlier source and the remembered on-disk bytes alone.

Compare old JSON numbers at the field's precision. With truncateFloats set to 32, 1.570794224739075 and 1.5707942247390747 describe the same Float and different Doubles. Rounding an old source to the current project setting before deciding whether to keep it can hide a real change.

The short decimal for a large GFF Double can expose a second rounding in serde_json. The feature float_roundtrip keeps 15000000000000030.0 exact through Conversion::from_source. Without it, this number reads as 15000000000000028. The older scientific spelling hid the error.

One side can save a new tag while rewriting X from -0.0 to 0.0. The other can move X. Compare exact zeros alike only for JSON merges and retain the original bytes for a winning input. Keep binary GFF equality bitwise and NWNT formatting independent.
