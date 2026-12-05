---
type: How-to
title: "App tests without AccessKit: frames drawn by hand, as kittest wraps them"
description: "How to test a UI path that runs only without AccessKit (the conversation tree's culled rows), since kittest's steps refuse to run without it."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T09:41:25Z }
touches: [crates/mg-ui/tests/app/conversations.rs, crates/mg-ui/src/dialog_view.rs]
asks:
  - how do I test a UI path that only runs without AccessKit
  - why does kittest panic with AccessKit was disabled
  - "how is the conversation tree's culled drawing path tested"
  - Dropped TexturesDelta with unapplied deltas in a test
fingerprint: v2-74a99f03fedfab78
created: 2026-12-05
author: augustaugur
---
- egui_kittest 0.37 turns AccessKit on in every harness, and Harness::step panics ("AccessKit was disabled") after ctx.disable_accesskit(). Every app test therefore runs the AccessKit branch of a view that forks on accesskit_node_builder(..).is_some(), such as the conversation tree (dialog_view.rs: every row with AccessKit, the rows in sight alone without).
- To test the other branch: disable AccessKit and draw frames by hand with ctx.run_ui, wrapping app.ui as kittest's AppKind::run_ui does (scope_builder, then Frame::central_panel with outer margin 8), so ids match. frame_perf.rs did this first; conversations.rs has frame_without_accesskit and rest_without_accesskit (rest: no frame asked for at once and nothing under way, with a deadline).
- Read what was drawn from the FullOutput's shapes (text shapes and their galleys), not by label. Clear its textures_delta, or epaint panics on drop (Dropped TexturesDelta with unapplied deltas).
- Filter text by the view's own x range: the Node panel beside the tree says the chosen line too.
- Two events in one kittest step get a frame each and output is the last frame's: a press that asks for the clipboard is lost. Put the press and release in one frame's input (input_mut().events), as fields.rs's enter_in_one_frame and choose_text_row do.
