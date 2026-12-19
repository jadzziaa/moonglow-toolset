---
type: Gotcha
title: "Renderer on wgpu's OpenGL back end: three causes and their guards"
description: "Why mg-render failed 37-40 of its 93 picture tests on WGPU_BACKEND=gl and what keeps each cause out (depth read as float, std430 storage, one sample on GL via Gpu::samples), and why mg-ui's tests' device needs graphics_setup's limits on GL."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T15:35:38Z }
touches: ["crates/mg-render/src/gpu.rs:samples", "crates/mg-render/src/framebuffer.rs:DEPTH_READ", crates/mg-shader/src/layout.rs, "crates/mg-shader/src/link.rs:split_module", "crates/mg-render/tests/render.rs:moonglow_s_own_shaders_are_written_in_glsl_as_opengl_writes_them", "crates/mg-ui/src/lib.rs:graphics_setup"]
asks:
  - Why does the renderer draw black or nothing on OpenGL?
  - Why is MSAA off on the GL backend?
  - Why are draw values padded to 16 bytes in split_uniforms?
  - Why do the shaders bind depth as float instead of texture_depth_2d?
  - Why do mg-ui tests panic with too many StorageBuffers in VERTEX on GL?
fingerprint: v3-07b5743456a5cc70.cd0282246527017f.a01c458590cfd52a.b1dc4887a450e84b.86f587f3c6a19869/dd621f1d1e8cc7f3/532d054e78c2b338.5498f4bd734579c1.dca4d34e58ef280f
created: 2026-11-19
author: augustaugur
---
Rechecked December 19, 2026. A core GL context can omit the color_buffer_float extension even where the API has floating point targets. wgpu-hal 30 then omits R32Float and Rgba32Float render attachments. Use Depth32Float for the framebuffer copy and Rgba32Uint for the watch on all GL contexts. The watch writes the four floats by bit pattern. Clear with the bits of 1.0 too, since clearing to integer 1 would count a missing draw as nearer than the far plane. All 161 renderer tests and eight texture tests passed on Radeon GL and GLES, llvmpipe core, compatibility and GLES, and RADV Vulkan. See also the software GL readback note.

Measured 2026-11-19 on Mesa radeonsi (iGPU, the one EGL gives), wgpu/naga 30.0.1. Finding: moonglow-client docs/research/opengl-fallback.md.

1. Depth read by textureLoad: naga's GLSL writer makes a depth texture a shadow sampler and refuses texelFetch ("WGSL `textureLoad` from depth textures is not supported in GLSL"). The four readers (framebuffer copies, shadow darkening, volume depth copy, watch) declare `framebuffer::depth_read_type` and bind `framebuffer::DEPTH_READ` (float, not filterable). Shadow maps keep texture_depth_2d: they are sampled with comparison, which GLSL has. Guard: render.rs writes every `wgsl_sources()` module in GLSL (no GPU needed).
2. naga's GLSL writes storage buffers as `layout(std430)` with no offsets or strides, so the driver lays them out itself. split_module lays the draw's and lights' elements out by std430 (layout::relayout for arrays and nested structs) and pads with u32 `mg_unused` words to the 16-byte span; split_uniforms refuses any program whose blocks differ (layout::module_differs, uniforms by std140). 7 of 65 stock programs had elements that differed (fsc, fsc_ls, fsfbgam, fsfblvls, fsfbshrp, fsfbssao, fsparticle: tails only). Guard: mg-shader unit tests and the corpus shader test (splits by mg_render::uniform_part too and writes GLSL).
3. wgpu-hal 30's GL back end never makes GL_TEXTURE_2D_MULTISAMPLE: a multisampled texture that is also TEXTURE_BINDING gets glTexStorage2DMultisample on GL_TEXTURE_2D, GL_INVALID_ENUM, silently (only MESA_DEBUG=1 shows it); everything drawn into it is lost. Gpu::samples(wanted) returns 1 on GL; Renderer::new, Targets::new, watch::Sampler::new ask it; a caller's own pipeline into the targets must too (Targets::samples). Only a run with WGPU_BACKEND=gl catches this one coming back. If wgpu-hal gains multisampled textures (C1 upstream), Gpu::samples is the one place to change.

4. Outside mg-render (found 2026-11-19, mg-ui on GL: 514 of 1314 app tests panicked). egui-wgpu's default device_descriptor asks for `Limits::downlevel_webgl2_defaults()` when the adapter is GL: no storage buffers in the vertex stage, so the renderer's 'frame' bind group layout is a validation panic. The tests' device (egui_kittest::wgpu::default_wgpu_setup) took that; the window's (apps/moonglow) asks for adapter.limits() and never did. mg_ui::graphics_setup now raises GL's asked limits to at least Limits::default(), clamped to the adapter's (keeping egui's 8192 texture cap that drawing.rs's refused-texture test needs; adapter.limits() alone broke it). No caller outside mg-render makes its own pipeline into the targets: mg-ui (model_view::SAMPLES), mg-preview's and the corpus tests and examples pass 4 to Renderer::new/Targets::new, which clamp; the area view's watch::Sampler takes its targets' samples (Targets::samples). With WGPU_BACKEND set, Options' backend note gains a sentence (tests look it up with label_contains).
