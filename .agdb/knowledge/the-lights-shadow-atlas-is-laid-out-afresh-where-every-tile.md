---
type: Decision
title: "The lights' shadow atlas is laid out afresh where every tile is drawn anew, not by a frame window"
description: "Why LightMaps::hold shrinks the lights' shadow atlas only in a frame whose tiles are all stale, and why the filed 120-frame design was dropped"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-12T07:48:17Z }
touches: ["crates/mg-render/src/shadow.rs:hold", "crates/mg-render/src/shadow.rs:cast_lights"]
asks:
  - why does the light shadow atlas shrink only when every tile is stale
  - why are light shadows coarser after a big area
  - why not shrink the shadow atlas after 120 frames
  - "when is the lights' atlas made again"
fingerprint: v2-c6b715ec0e211966
created: 2026-12-12
author: August
---
LightMaps::hold grows the atlas at once where a plan asks for more maps, and where none of its tiles is kept (afresh: all of cast_lights' tiles stale, as for another area, or day after night) lays it out as atlas_layout(n), the layout a fresh renderer takes, smaller too. Before (until 2026-12-12) it never shrank: past 64 maps the tiles are 256 texels, and the app keeps one Renderer for all area views (mg-ui model_view.rs), so after the Prelude's m0q1b (106 maps) every later area's light shadows were coarser until a restart (prisonmainfloor 24 px, prisonsecondflr 17 px at 512x384).

The deferred entry's design (shrink to the most maps of the last 120 frames) was dropped by the orchestrator's ruling of 2026-12-12: a still view draws only when asked, so the window never runs out without a repaint hook in mg-ui (Interface's), and a picture taken at once stays coarse. Shrinking only in an all-stale frame costs no draw (the tiles are drawn anyway), only one new texture where the layout changes. Tests: mg-render render light_shadows_after_a_scene_of_many_are_drawn_as_fresh (the few must not be the many's first plates, or their tiles are kept and nothing is stale), corpus areas light_shadows_after_a_big_area_are_drawn_as_by_a_fresh_renderer.
