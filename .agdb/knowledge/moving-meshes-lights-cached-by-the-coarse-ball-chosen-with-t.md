---
type: Decision
title: "Moving meshes' lights: cached by the coarse ball, chosen with the exact ball"
description: "Why ReachCache::reaching takes a key ball and an exact ball, which meshes count as moving (skinned, vertex-animated, and since M3 a posed object's mesh whose ball changed since the frame before), and what a moving mesh may miss."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T11:57:53Z }
touches: [crates/mg-render/src/reach.rs, crates/mg-render/src/renderer.rs]
asks:
  - "why does ReachCache::reaching take two balls?"
  - why were lights chosen anew for every mesh of 300 creatures every frame?
  - "what is ReachCache::moving for?"
  - can a swaying creature miss a light at its cutoff edge?
fingerprint: v2-ae9a0cee5af8bb1b
created: 2026-11-24
author: augustaugur
---
The renderer keys a moving mesh's light choice by coarse_ball (centre snapped to 0.25 m, radius grown) so the cache holds while it sways. With more than 32 lights reaching, ranking by the coarse ball could pick a different 32 than the mesh's own ball, so ReachCache::reaching(key, exact, ..) chooses anew with grid.reaching on the exact ball and only caches under the coarse key. Trade-off: the kept choice is the first exact ball's; while the mesh drifts inside its coarse ball a light reaching only the drifted ball is not added (it is at its cutoff), and two moving meshes sharing a coarse ball share the first one's choice.

Moving meshes: skinned, vertex-animated (MeshState vertices), and since animated objects M3 (2026-11-28) a mesh of any instance but a tile or grass (posed, or carried by its instance's transform: a part hung from a node has no pose of its own) whose own ball differs from the one it had at the same place last frame (ReachCache::moving, balls_before/balls_now by place). Without it a body part hung from a node (2382 instances, 6521 meshes for 300 bodies of parts) chose its lights anew every frame: lights_chosen 6388 a frame, reaching 14.5% of the frame, 0.6 ms of 3.3 ms encoding; after it lights_chosen 1. A still mesh and every mesh in a frame's first keep their own ball, so one-frame pictures are unchanged; tiles and grass never count as moving (places shift when objects are added, and a still mesh read as moving for a frame would take the coarse key). Gotcha: gating it on inst.pose.is_some() left the hung parts out (lights_chosen 2097 a frame, +0.3 ms encoding at 300 bodies): they move by Instance::transform, pose None.

Tests: reach::tests::a_mesh_known_by_a_coarse_ball_takes_its_own_ball_s_lights (33 lights, no GPU); render.rs a_mesh_a_skin_sways_takes_its_lights_as_chosen and a_mesh_its_node_carries_takes_its_lights_as_chosen (chosen [1,1,0..], the picture after 8 frames equals a fresh renderer's, still and tile cases). render_area MG_LIVE=open MG_LIVE_FRAMES=1 against MG_LIVE=open: Chapter 1, 8 of 8 lit pictures identical.
