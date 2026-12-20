---
type: Gotcha
title: Keep shader defaults separate for pairs with identical source and different names
description: The client tracks unset uniforms by program name. Reproduce the error with a shared bitmap and a separate materialname. Different bitmaps hide it.
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T18:18:10Z }
touches: ["crates/mg-render/src/game.rs:ValuesKey", "crates/mg-render/tests/render.rs:shared_textures_keep_their_material_parameters_across_draws_and_frames", "crates/mg-corpus-tests/tests/client_render/batch6.rs:identical_programs_keep_their_own_material_defaults"]
asks:
  - Why does one custom material turn black after loading another shader?
  - Can identical shader sources share templates with initializers?
  - How do I test two material files with a shared material number?
fingerprint: v3-0fa191c998b3e346.d1b7b770f719ea44.1b722cb3a2bd20c3.69779664af000c40
created: 2026-12-19
author: august
---
- item6q established that setting a parameter in a sibling material suppresses its declared value on the same pair. The client also distinguishes named pairs with identical GLSL. On December 19, 2026, both starts of the eight-card comparison, including reversing the mesh order and exchanging names, gave the colors black red blue green blue black blue blue.
- The old value_ids key used assembled text and two flags. When two named pairs shared a material number, the first empty-parameter template supplied both defaults. Keep the lowercased names used in set_on in ValuesKey when the plan has ParamOr. Preserve sharing between the passes of a pair.
- In the test use bitmap mgwhite and materialname for each distinct MTR. Naming each bitmap after its material can assign distinct material numbers even when texture0 is the same in every MTR. That version passed before the fix. The corrected small test gave three black squares instead of blue black blue.
