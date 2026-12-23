---
type: Decision
title: Present the finished picture after the scene resolves
description: "Which texture to capture or present after post effects and overlays, and why a second MSAA resolve lost the interface."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-23T10:25:12Z }
touches: ["crates/mg-render/src/present.rs:Presenter::encode_from", "crates/mg-render/src/present.rs:Frame::present_encoded_from", crates/mg-render/examples/window.rs]
asks:
  - Why did the overlay disappear on a 4× BGRA surface?
  - Can a caller present a separate post texture without copying it back?
  - Which view should a screenshot read after post effects?
  - How does the presenter handle an sRGB surface?
fingerprint: v3-15bcc30c18479618.af2622ec363260b6/4da8cffeb089afaa/ccd67fe5ce317eea.7d4d115bf20556c0.61db6414090532d8
created: 2026-11-19
author: augustaugur
---
Keep the scene's resolved picture in Targets.color. The scene can resolve several passes and the renderer watch reads color_view. A second resolve from msaa_view used to erase overlays on a 4× Bgra8Unorm surface. A surface promises RENDER_ATTACHMENT only, and its channel order can differ.

Use Frame::present_encoded to show the scene and overlays drawn into color_view. For a separate post texture, draw the interface into that texture, pass it to Frame::present_encoded_from and read that same texture for captures. Bind by view identity. Equal sizes and formats can refer to different pictures.

Both paths finish with a full-screen triangle that reads one texel per pixel and writes opaque alpha. A gamma-encoded source uses a non-sRGB view. For an sRGB surface the draw decodes it first so the surface gives back the original color within one 8-bit step. Test both directions of a change of source with what_is_presented_is_what_the_targets_hold. Also check what_is_drawn_over_the_resolved_picture_is_presented.
