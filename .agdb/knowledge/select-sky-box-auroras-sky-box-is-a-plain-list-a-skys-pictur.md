---
type: Decision
title: "Select Sky Box: Aurora's Sky Box is a plain list; a sky's picture from 5 m up, 10 degrees over the horizon, no fade; reader threads joined on drop"
description: "How the sky box picker and its pictures were decided (2026-11-29): what Aurora shows, why a modal picker and not a gallery Kind, the thumbnail camera, and the exit crash of read-apart threads that holding the GPU caused."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T10:36:54Z }
touches: [crates/mg-ui/src/sky_picker.rs, "crates/mg-ui/src/model_view.rs:draw_sky", "crates/mg-ui/src/model_view.rs:PictureReader", "crates/mg-render/src/renderer.rs:TextureReader", crates/mg-ui/tests/app/sky_box_gallery.rs]
asks:
  - "Does Aurora show pictures for the area's sky box?"
  - "From where is a skybox's thumbnail drawn, and why without the fog's fade?"
  - "Why did a test process crash with SIGSEGV after its test passed, in the Vulkan layer at exit?"
  - Why is Select Sky Box a modal picker and not a Kind of the Appearance Gallery?
fingerprint: v2-e0cfb02e6bfc44b4
created: 2026-11-29
author: augustaugur
---
## Decided (2026-11-29, RulesOfOverwatch's ask)
- Aurora: Area Properties › Visual › Customize Environment (`TdlgEnvironment`) has `cbSkyBox`, a TComboBox csDropDownList of skyboxes.2da LABELs, sorted by name with (None) first, no picture anywhere (read live on the off-screen display, zz_raiselower's TTR01).
- Moonglow: the Sky Box list got a picture beside the hovered row (`Form::pictured_choice` with `sky_picker::beside_row`) and Gallery… opens Select Sky Box, a modal like Select Portrait (`Dialog::show_foot`, `picture_well`, `GalleryGrid`). Not an Appearance Gallery Kind: that tab is bound to a blueprint and gives on a click; the sky is a field of an area, or of several edited together, set by OK as one edit through `Form::set_int` (given even where the first already has it, if the others differ: `Form::differs`).
- The picture (`Pictured::Sky`, `model_view::draw_sky`): the model as the scene's `sky` (drawn around the eye, unlit, by `sky_place`), camera at z 5, looking 10 degrees up, fov 60. No skyfade1: the fade is in an area's fog color, and one picture serves areas of different fogs. Beside the area view under Grass_Clear, Desert_Clear, Winter_Clear: the same skies (the view hides the model's hill band behind its ground and fade; the picture keeps it, which tells desert and winter skies apart). Cells show DAY; the preview shows DAWN, DAY, DUSK, NIGHT.

## Watch out
- A test process that drops an app whose pictures or textures were read apart (`background_jobs`) and then exits crashed (SIGSEGV or "corrupted double-linked list" in libVkLayer_khronos_validation) after the test passed: a reader thread (`moonglow textures N`, `moonglow pictures N`) dropped the last clone of `Gpu` while main ran exit(). Both readers now keep their JoinHandles and join on drop (`TextureReader` also sets a stop flag so queued names are passed by). coredumpctl debug PID gives the thread; under gdb it did not reproduce.
- Kittest: a double click is `double_click_now` (two `.click()`s are two clicks); an `egui::Image` with `alt_text` shares its label with a caption of the same words.
