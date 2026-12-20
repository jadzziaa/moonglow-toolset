---
type: Decision
title: Texture replacements on meshes with materials follow the game (issue 59)
description: "Which bitmap, replacement material and maps the client actually shows on a dynamic or static object."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T06:43:38Z }
touches: ["crates/mg-render/src/renderer.rs:replaced_material", "crates/mg-preview/src/lib.rs:replacements", "crates/mg-render/src/scene.rs:Instance"]
asks:
  - Why does the replacement of a texture hidden by an MTR do nothing?
  - Does ReplaceObjectTexture change a normal or specular map?
  - "Why are Part::replaced and Part::textures separate maps?"
  - Why did a replacement drop materialname on a different mesh?
fingerprint: v3-46fac8622dc38d2d.9103a298073ce8ad.4bc95c4d0971281f.5aae0f28100927b9
created: 2026-12-03
author: augustaugur
---
Keep TextureReplace and ReplaceObjectTexture pairs in Part::replaced and Instance::replaced. The editor's own PLT, helmet, cloak and tile renames in textures can affect every slot and must keep the explicit material. The object's pairs act before slots. Test against ResMan. TestAssets in the renderer prefers a plain image beside an MTR of the same name, unlike ResMan.

Linux client, December 19. The forty cards in client_render::see_through_fresh::replaced_materials include the reporter's seventeen plus controls. By field and scripted call on ASCII and compiled placeables, static placeables kept their appearance. On dynamic ones every nonempty pair drops materialname on every mesh, even when the target is missing or no bitmap matches. A matching new material supplies all slots and parameters. Without texture0 its diffuse is the original bitmap's plain image (plain_name), bypassing the original bitmap's MTR. A missing target instead leaves that MTR active. Record an identity pair to retain the fact that the object has replacements. A new plain image can still be covered by a same-name MTR of the old bitmap. Naming a normal, specular or roughness map as the old name does not rename that map. The ambient term can disappear even with the correct bitmap if a zero roughness map meets a normal bent away from the eye. Guard the singular specular calculation.
