---
type: Decision
title: "Selected tiles' outlines drawn on the GPU (Scene::outlines)"
description: "Select Tiles' outlines are world-space line lists kept per (overlay_generation, revision, tiles) and drawn by mg-render's box pipeline, so turning the camera costs no CPU projection."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T19:24:06Z }
touches: ["crates/mg-render/src/scene.rs:Outline", crates/mg-render/src/renderer.rs, "crates/mg-ui/src/tile_select.rs:selection_lines"]
asks:
  - "How are selected tiles' outlines drawn in the area view?"
  - Why did turning the camera with every tile of a hilly area selected cost a millisecond?
  - "How do I draw world-space lines in the area's picture?"
fingerprint: v2-80a4aa464255a066
created: 2026-11-28
author: augustaugur
---
Scene::outlines: Vec<Outline { lines: Arc<[[Vec3;2]]>, line: BoxStroke }>. The renderer keeps a ShapeBuffer per Arc pointer (ViewState.outlines), each line a quad corner pair in the BOX_CUBE layout [[a.xyz,end],[b.xyz,side]], drawn after the boxes with box_line_pipeline (screen-pixel-wide, no depth test) and an identity BoxRaw copy. tile_select::selection_lines(view) keeps TileLines by TileLinesKey {generation, revision, tiles} (no camera key); Drawn.tile_lines puts them in what the picture is drawn from, so a selection change redraws it. The egui outlines were removed. Hills, all 1,024 tiles selected, turning: +628..+969 us -> -111..+137 (vertices 79,720 -> 26,488). Before/after pictures matched (about 272 pixels differ).
