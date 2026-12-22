---
type: Gotcha
title: Text and file targets for table patches
description: How table comparisons preserve the text and destination of a patch for mg apply or tlk-import.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T08:52:45Z }
touches: [apps/mg/src/diff.rs, apps/mg/tests/diff.rs]
asks:
  - Why did tlk-diff --lines garble Polish characters?
  - What can --resource target in 2da-diff?
  - How are 2DA merge and edit bytes kept identical?
fingerprint: v3-ca846364442ed0e2.eb95dd72b4c5710f/8a336c45c5a3059e/06adf7c7f1a77f32.087aefd86f44984e/58306079b44f03d2/46d5db74bb4d1f3a
created: 2026-12-22
author: august
---
A talk table declares the codepage for its lines through its language. Decode each side and the base separately, including conflicts. A Polish text exported with the CLI's generic Windows-1252 codepage looked wrong and failed to import. Compare the reimported bytes. The three-way merger compares raw entries and keeps A's language. Mixing languages can put B's bytes under A's codepage.

An edit from 2da-diff is a whole-resource replacement. A name parsed by ResKey alone can direct table bytes into module.ifo or a script. Validate the .2da type before writing either output. For a diff use B's bytes exactly. For a merge use A's original layout, serialize once for both files and give each output a different path.
