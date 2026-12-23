---
type: Gotcha
title: One HLSL stage name can hide a second compiled variant
description: "The same pair of program names, pass and geometry can produce two different HLSL files. Compare the actual stage text and profile."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-23T10:27:47Z }
touches: [crates/mg-corpus-tests/tests/hlsl.rs, "crates/mg-render/src/game.rs:PipelineKey::line"]
asks:
  - Why are there two vslit and fslit opaque fragment programs?
  - How can the DXC sweep miss a shader that the renderer created?
  - Does each shader variant reach the Windows compiler?
fingerprint: v3-a45c24e0ee66df9b.7480adb8e0d3008a/b49ce28f9c1175af/7597668028157886.c88f21ce06d7d7af
created: 2026-12-23
author: august
---
A single opaque pair such as vslit and fslit can be compiled with or without NO_DISCARD. Their old output label was the same. A second distinct stage overwrote both the first file and its compilation request. A check for duplicate labels exposed this on the installed areas.

Keep one entry per distinct HLSL text, entry point and profile. Number the files after deduplication. Compare compiled output across versions by content because the ordinal can change. Ask for the cutaway variants explicitly as ordinary editor views leave the opening off.
