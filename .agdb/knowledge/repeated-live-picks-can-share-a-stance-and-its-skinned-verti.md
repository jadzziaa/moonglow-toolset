---
type: Fact
title: Repeated live picks can share a stance and its skinned vertices
description: Choose between one intersection and the prepared geometry for several rays at one pose.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-23T09:46:48Z }
touches: ["crates/mg-preview/src/compose.rs:prepare_pick", "crates/mg-area/src/scene.rs:prepare_pick_live", "crates/mg-preview/tests/previews.rs:a_dragon_s_box_is_around_its_pause_not_its_rest"]
asks:
  - Why can several ray hits on one creature transform its vertices repeatedly?
fingerprint: v3-04049fdb3d382ec2.95c87e04edb1e57c.57e319741bb7c1f4.c019fef711655f31
created: 2026-12-23
author: august
---
A stance fixes node transforms, but finding bounds and doing independent triangle tests still skin the vertices on each call. For many rays at one pose, Composed::prepare_pick keeps those vertices and the rigid inverse transforms. AreaScene::prepare_pick_live also freezes the object placement. Rebuild the pick when the pose or placement changes. Use the original streaming calls for one ray or just the bounds. The dragon grid compares both poses with individual hits. The door test keeps the closed pick while opening the same object.
