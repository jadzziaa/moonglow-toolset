---
type: Decision
title: "Game draws' bone slices: the mesh's bones alone, bound as long as the block, shared by pose and mesh"
description: "Why a skinned game draw's slice of the bones buffer is shorter than its binding, what keeps that valid in wgpu and the shader, and when two draws share a slice."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T12:53:41Z }
touches: ["crates/mg-render/src/game.rs:GameShaders::push", "crates/mg-render/src/game.rs:Blocks", crates/mg-render/src/renderer.rs]
asks:
  - Why is a bones slice shorter than the m_bones block it is bound as?
  - Why does the bones buffer reach past the bytes written?
  - When do two skinned draws share their bones?
  - What is game_bone_bytes in Drawn?
fingerprint: v2-9eaac4fca63c442b
created: 2026-11-29
author: augustaugur
---
2026-11-29 (render-p1; the one item kept of Phase 1).
- A skinned draw's slice holds its mesh's n bones (n x 64 B, at min_uniform_buffer_offset_alignment; Plan::bones_filled, only for a block of m_bones alone at offset 0), but the binding stays plan.size: wgpu checks a binding against the layout's min_binding_size, which must be at least the shader's declared block (4 KiB for 64 bones).
- Past the written bones the binding reads the next slice. Safe because skin_vertices maps every bone index past the mesh's to bone 0 with weight 0: no vertex names a bone >= n (n = skin.bones.len() = inverse_bind.len()).
- wgpu 30 (binding_model.rs, BindGroup validate_dynamic_bindings): maximum_dynamic_offset = buffer.size - binding end, so the buffer must reach the last slice's at + plan.size. Blocks::reach tracks it, fit grows to it. Without it the test a_skinned_draw_by_the_game_s_programs_writes_its_mesh_s_bones_alone panics (offset 61952 over 61440).
- Sharing: DrawValues::skin = (pose address, mesh address); bones are to_skin * pose[b] * inverse_bind, a function of those two alone. Key (pose, mesh, plan.size) in GameShaders::shared_bones, cleared in begin.
- zero_bones is 0 in the first frame a program is made (made inside the frame): the zeros' room appears from the second; tests count from the second frame.
- Grass field (frame_perf grass, Shaders on, across): 1.56 MB -> 36 KB a frame; CPU within noise there. In a game client's frame it gained frame time, Fast and High, timed on the branch it is merged from, against its base; beside the gain High's GPU time is up, in that timing and in the one before it (on render-p1), its cause unknown. It missed the limit set for it by one step of the median and was taken by the owner's ruling after that. One scene, one machine.
