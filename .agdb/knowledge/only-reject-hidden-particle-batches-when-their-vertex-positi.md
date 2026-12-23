---
type: Gotcha
title: Only reject hidden particle batches when their vertex positions are known
description: A replacement vertex program or include can move a soft particle back on screen. Rejecting its batch also removes the depth copy it needs.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-23T10:25:12Z }
touches: ["crates/mg-render/src/assets.rs:Assets::projects_particles_in_place", "crates/mg-render/src/reach.rs:Frustum::hides_points", crates/mg-render/tests/render/frame_data.rs]
asks:
  - Why did an off-screen emitter cause a full framebuffer copy?
  - When can the renderer skip a batch before upload?
  - Why does a replacement include disable particle culling?
fingerprint: v3-cc48afa7f082a867.8a703ec7ef6c07f4.0705d43c7d2f9f3b.8fecb9869dd02f55/697b8d6648dcbca1/d214f7e53b01c899
created: 2026-12-23
author: august
---
Reject a finished particle batch only when all its vertices lie beyond the same frustum plane, with room for roundoff. Do this after simulation and before the soft-particle pass decides to copy depth. A batch can cross the screen with every corner outside.

For game shaders, a replacement vsparticle or one of its includes can displace every vertex. The resource manager checks the source of the complete include chain. Other asset providers must opt in if they know it is safe. A test shader that translates a hidden quad into view must keep the draw and its depth copy.
