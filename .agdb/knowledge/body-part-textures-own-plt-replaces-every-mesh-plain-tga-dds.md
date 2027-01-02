---
type: Decision
title: "Body part textures: own PLT replaces every mesh, plain TGA/DDS beats PLT"
description: "How the client chooses a body part's PLT, MTR or color image and why a head can look silver in the game despite a textured preview."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2027-01-02T10:28:31Z }
verified:
  - { by: agdb/0.3.0, at: 2027-01-02T10:18:06Z }
  - { by: agdb/0.3.0, at: 2027-01-02T10:28:49Z }
touches: [crates/mg-corpus-tests/tests/client_render.rs, crates/mg-corpus-tests/tests/client_render/programs.rs, crates/mg-corpus-tests/tests/models.rs, crates/mg-corpus-tests/tests/textures.rs, crates/mg-image/src/tga.rs, crates/mg-image/src/dds.rs, crates/mg-corpus-tests/tests/client_render/part_textures.rs, crates/mg-preview/src/creature.rs, crates/mg-preview/src/lib.rs, crates/mg-preview/src/usage.rs, crates/mg-preview/tests/previews.rs, crates/mg-render/src/assets.rs, crates/mg-module/src/doctor/head_plt.rs]
asks:
  - "Why does my part's PLT texture show up on all meshes, including hair or gem meshes, instead of just one?"
  - "Which wins in the client when a PLT and a DDS or TGA share the same name, and does load order matter?"
  - "Why is a custom head silver in game even though the preview shows another head's PLT?"
  - When does a mesh keep its MTR material instead of being replaced by the PLT fallback in read_plt_fallbacks?
fingerprint: v3-f65b4deff399255c.59edda8d0c76c98f/a1729ada5fb14d1d/5d66cbf039b5b83b.c132f455f9cae782/aa8e830056d31faa/7481be37a3cafbc5.f019fe8cbf74af3e/23cecd1e97da6101/3b1c785d912713e0.a9a649d8a19dd3cd/08b9d22b5e04cf2f/6ab140731dcbca6c.01b2f74cd5e6a8d3/3090424aa4b0fc30/9fe8a584d4a3698c.caea968125802b79/cb972632d573c3d8/cdcf5078b83f61c6.9432005aff420f2e/8af6d0e861fa8cde/4ecfb2efe380fdd8.34a7f47b063103e8/fe7eed5a76724e31/fc194a93f404d690.b5ab4ab1ebdbec98/7bf0ba601b5c7dbb/646aa622e4126c61.d48534511f0b4920/1e227ba5f58d341d/da7663fc5ecbe8ed.7cf6a5485b849b81/98402c0ff215f1ad/2b564047e73323fb.5186a434d41b4e85/a116a65706308b63/b644dc2c4f98d0e0.916c8ab640fa0237/166a140122efe51d/f5412326523f9522
created: 2026-11-11
author: August
---
## Decided
- Client reading `part_textures_look` (crates/mg-corpus-tests/tests/client_render/part_textures.rs, groups via MG_GROUPS; pictures in target/test-output/part_textures/): if a part has a PLT of its own name (or the first fallback with a PLT: pheno 0 -> human same gender -> human man; heads stop at their race's pheno 0), EVERY mesh is drawn with that name, whatever it names (non-part TGA/PLT, hair/gem second mesh, bitmap NULL). An own TGA/DDS alone replaces nothing.
- Of a PLT and a DDS/true-color TGA of one name the client draws the DDS/TGA wherever each is in the load order (override, hak, either way round), on parts and items (helmet). A gray 8-bit TGA (type 3) loses to the PLT: the base game's 18 PLT+TGA pairs are all gray (pmd0_head001). Implemented in creature::read_plt_fallbacks and mg_render assets texture_kept/takes_colors via mg_image::tga::is_gray.
- Materials (rows G-L, V): a mesh whose bitmap or materialname names an MTR WITH texture0 keeps the MTR (read_plt_fallbacks skips it via Lookup::has_material_texture); an MTR without texture0 is replaced by the PLT. The client draws the replacement name without its own MTR (row J). Moonglow now does this too through every_mesh_in, plain_name and image_of.
- Robes are parts like any (M, N). A luminance (one-channel) DDS loses to the PLT like a gray TGA (mg_image::dds::is_gray); a gray DXT1 wins. A luminance DDS alone: client garbage colors (deferred).
- TDoD (150 haks): 2,520 parts change, all hak parts, mostly cloth parts whose meshes name `cmh0_`/`qmh0_` PLTs; the client draws them as the new rule does (part_textures_tdod_look, MOONGLOW_HAKS, MG_TDOD_SET=1|2).
- The old "a mesh naming no part's texture keeps it" half had never been read in the client (no stock body part names one; only cloaks).
## Another head's PLT and a silver head
- Run `part_textures_look` with `MG_GROUPS=O_g~`. The authored `pmh0_head245.mdl` names `pmh0_head298` as its bitmap. With only 298's cyan PLT the client draws the head silver and the preview draws cyan. A copy of that PLT under the second head's own number gives cyan in both. Adding only `pmh0_head245.plt` to the first case made that same head cyan in the client, leaving the chest silver. Moonglow's pictures stayed identical.
- Verify checks the winning custom head MDL once, even if unused. `head-plt` needs a rendered mesh naming an existing PLT of another head and no own or same-race, same-gender phenotype-zero PLT. A material that supplies texture0 or a color image that wins over the PLT rules it out. Cache mesh references from the archive and check the textures against the current load order each time. A second hak can change the answer without a change to the first.
## Tried and ruled out
- 24-bit flat palettes in override: the client draws no flat color (gray-green). Use 32-bit palettes with alpha 255.
- "Key TGA loses, override TGA wins": wrong; it is grayscale vs color (row A/B: a gray TGA in override loses too).
## Watch out
- Placement.rotation PI faces the creature to the player; 270deg shows profiles.
- MG_MOONGLOW_ONLY=1 MG_SIDE=after redraws Moonglow's side beside the kept client.png without the client.
- A missing texture reflects the environment in the client. The reflection can be darker in Moonglow (part_textures_look, group Z9@^~).
- To compare a rule over real content: a throwaway cfg(test) module inside mg-preview with HEAD's function copied (`git show HEAD:...`) can reach pub(crate) plt_fallbacks/Lookup; a temporary env switch gives the "before" picture. Remove both after.
