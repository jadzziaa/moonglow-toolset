---
type: Decision
title: Texture replacements on meshes with materials follow the game (issue 59)
description: "An object's TextureReplace is kept apart from Moonglow's own renames (Part::replaced, Instance::replaced) and applied to the mesh's material first by replaced_material: bitmap only, new MTR name wins, same-name MTR texture0 wins over a new picture, materialname lost (observed, untraced)."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-03T12:42:32Z }
touches: ["crates/mg-render/src/renderer.rs:replaced_material", "crates/mg-preview/src/lib.rs:replaced", "crates/mg-render/src/scene.rs:Instance"]
asks:
  - why does a texture replacement not show on a mesh with an MTR
  - where are ReplaceObjectTexture or TextureReplace renames applied in the renderer
  - "why are Part::replaced and Part::textures separate maps"
  - does a replacement rename normal or specular map slots
fingerprint: v2-830fb1d07e94f5ea
created: 2026-12-03
author: augustaugur
---
The object's replacements (`TextureReplace` / `ReplaceObjectTexture`) are NOT put in `Part::textures` / `Instance::textures` any more: that map also carries Moonglow's own renames (a part's own PLT via `plt_fallbacks`, helmet and cloak textures, a tile's `replace_tex`, the empty-name rename), which rename every slot by name and must keep the mesh's material. Mixing them made the game's rule impossible to apply (a "drop materialname on any replacement" rule keyed on the shared map would strip helmets' materials).

So `mg_preview::replaced` writes `Part::replaced` (skipping an old name already in `Part::textures`, as the former `or_insert` did), compose carries it to `Instance::replaced`, and `surface()` rewrites the mesh's `Material` with `replaced_material` before `slots()` (so the `lost` water path and the slots cache follow). Rule, from the reporter's 17 client cards (issue 59) and their reading of `Gob::ReplaceTexture`/`Material::ReplaceTexture`/`BindAllStandardTextures`:
- matches only the mesh's own bitmap, never an MTR's texture0 or the material name;
- new name is an MTR: it becomes `mat.mtr` (all slots and params);
- else a same-name MTR with texture0 keeps the bitmap name (image_of follows it: material wins); same-name MTR without texture0: texture = new, mtr = old bitmap; no MTR: texture = new;
- `mat.mtr` (materialname) is cleared whenever the instance has any replacement: OBSERVED only (cards i j k n p), not traced in the client.
Texture1-3 are not renamed by a replacement (implied, unmeasured). Test: mg-preview `previews` `texture_replacements_on_materials_look_as_in_the_game` (fixtures written at runtime; real ResMan, since TestAssets in mg-render's tests does not follow a same-name MTR over a TGA of the name, so card c would be wrong there).
