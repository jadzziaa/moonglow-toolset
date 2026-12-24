---
type: Fact
title: The shared walk takes only the supermodel files in an animation chain
description: "How Gatherer handles supermodels, drawn models and explicit lower copies across the Resources browser, Viewer, CLI and Appearance Gallery."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-24T02:54:04Z }
verified:
  - { by: agdb/0.3.0, at: 2026-12-24T02:16:06Z }
  - { by: codex/gpt-6.3-astra, at: 2026-12-24T02:34:35Z }
  - { by: codex/gpt-6.3-astra, at: 2026-12-24T02:54:05Z }
touches: ["crates/mg-preview/src/files.rs:Gatherer::supermodel", "crates/mg-preview/src/files.rs:Gatherer::add_dependencies", "crates/mg-preview/src/files.rs:Gatherer::model", "crates/mg-preview/src/files.rs:Gatherer::read_model"]
asks:
  - "Why does mgv info or the Appearance Gallery omit a supermodel's textures?"
  - Does mg model-files include supermodels?
  - "Does the engine draw a supermodel's meshes?"
  - Why did mgv 0.7.0 list 38 textures for a creature with none of its own?
  - How do I gather dependencies for an overridden material or a renamed model?
  - How do I tell an unreadable model from a missing dependency?
fingerprint: v3-8470905f4c141131.b22a62e3c8ac63d0.50104ffc79f4e704.65fd9a9ab8a33ba6.1cb3db1b249e2a3c
created: 2026-12-06
author: augustaugur
---
Gatherer::supermodel follows each link for the MDL file alone and reports missing links. The engine uses the animation and skeleton. Meshes, emitter chunks, textures and walkmeshes from that link do not belong to the child. The stock chain c_ghast → c_ghoul → a_ba illustrates this. Stock a_ba names 39 textures, 37 in no game file. mg-render reads supermodels in anim.rs.

Gatherer::model checks walked separately from seen. A file already gathered through a supermodel chain must still be walked when drawn. This distinction affects mgv info, mg model-files, Export Files, mg haks and the Appearance Gallery.

In Resources, pass the selected MDL, MTR or TXI bytes to add_dependencies and keep the original separately. Use the file ResRef for walkmeshes, even on a renamed model. A material slot naming itself asks for the active image and TXI. Do not pull in a higher copy of the material just because its name matches. Other references resolve in the active load order, including emitter chunk models and named shaders.

If a referenced model cannot be parsed, keep its file in the export. Gatherer::unreadable reports it separately because its own references may be absent. Gatherer::missing is for names absent from the load order. A bad selected model stops the dependency search before the review opens.
