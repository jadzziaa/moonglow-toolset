---
type: Fact
title: fonts_made numbers font atlases across contexts
description: "Tab titles and script lines are cached by script_layout::fonts_made; it was a per-context count from 0, so a test that hands the same Moonglow to a second Harness reused galleys from the first context's atlas and drew garbled text. Now a process-wide counter."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-06T16:29:20Z }
asks:
  - Why is a dock tab title garbled in a screens.rs picture?
  - Why does text from a cached galley look broken in a second harness?
  - What does fonts_made return and why is it process-wide?
  - Can new glyphs growing the egui font atlas garble earlier text?
created: 2026-12-06
author: augustaugur
---
Symptom: project-variables.png (screens.rs project_variables_placeable) showed the first dock tab's title as broken glyph pieces; the first harness's picture was fine. A reviewer guessed atlas growth from new glyphs (em dash, not-equal sign): wrong. epaint keeps glyph UVs in texels, so growth is harmless; overflow wraps but sets fill_ratio 1 and begin_pass clears galley caches next frame. The cause: tabs::prepare keys titles by (..., pixels_per_point, fonts_made). fonts_made was a per-context count starting at 0, so a second egui Context (Harness::into_state, then Harness::builder with the same app) matched the key and reused the first context's galleys. Fix: watch_fonts numbers each atlas from a process-wide AtomicU64 (0 = not watched yet). The real app has one context. Test: script_layout another_context_lays_the_lines_out_again.
