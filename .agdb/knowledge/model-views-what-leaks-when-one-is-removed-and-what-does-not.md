---
type: Gotcha
title: "Model views: what leaks when one is removed, and what does not"
description: "Removing a ModelView without let_go_of_targets leaks only egui's texture binding; the renderer's per-view entries prune themselves; close() already lets go first; views with no picture or no GPU were never let go of."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T08:53:22Z }
touches: [crates/mg-ui/src/model_view.rs, crates/mg-ui/src/hak_view/panels.rs]
asks:
  - why does a hak preview leak GPU memory when arrowing through models
  - does Renderer views_kept grow when a model view is dropped
  - how to remove model views without leaking their textures
  - why are model views never let go of without a GPU
fingerprint: v2-6cfdd13a20287799
created: 2026-12-05
author: augustaugur
---
- A ModelView has no Drop. Removing one from app.model_views without Viewport3d::let_go_of_targets leaves egui-wgpu's registered texture (render_state.renderer texture(id) stays Some) for the session. Remove views through model_view::retain_views, which lets go first (review 5.16, VW1).
- The renderer's own per-view state does NOT leak: Renderer::draw_scene calls Views::take_gone, which drops the state of views whose targets were dropped, at the next frame drawn. views_kept() stayed 1 while three hak models were arrowed through; test on the egui texture instead.
- Moonglow::close_keeping calls let_go_of_view_targets before model_views.clear(), so module close was already right (the review's third site did not hold).
- model_view::let_go_of_unseen used to return at once with no viewport, and show() returned before setting last_frame for a view whose model failed (with no GPU the model is an Err too). Such views were kept until the module closed (VW4). Test: preview_panel::a_preview_drawn_with_no_picture_goes_once_unchosen.
