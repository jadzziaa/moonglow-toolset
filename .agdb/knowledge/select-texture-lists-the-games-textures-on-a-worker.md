---
type: Decision
title: "Select Texture lists the game's textures on a worker"
description: "Select Texture's 135k game texture names are listed and sorted once per load order on a 'moonglow textures' thread (background_jobs on), the window showing 'Listing the textures…' until ready."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T19:24:06Z }
touches: ["crates/mg-ui/src/blueprint/replacements.rs:game_textures"]
asks:
  - "Why did Select Texture's first opening take 12 ms?"
  - "Where is the game's texture list for Select Texture made?"
  - Why does Select Texture say Listing the textures?
fingerprint: v2-5de5a3579b1aa975
created: 2026-11-28
author: augustaugur
---
GameTextures { Listed(Arc<Textures>) | Listing(Arc<OnceLock<..>>) } per load_order; inline when background_jobs is off (tests). texture_names returns Option and merges the module's own textures as before. textures() prefetches (let _ = game_textures(..)) so the list is usually ready when the gallery opens. First opening 11.8-12.9 ms -> 3.5-3.8 ms.
