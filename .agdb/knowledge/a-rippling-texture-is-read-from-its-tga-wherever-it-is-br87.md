---
type: Fact
title: "A rippling texture is read from its TGA wherever it is (BR87, Abyss lava)"
description: "Why lava (tde01_lava01, Abyss tileset) drew flat gray/brown: a texture whose TXI has proceduretype arturo is read by the client from its TGA anywhere in the load order, over any DDS; Moonglow took the DDS and grayed it."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-08T01:37:14Z }
touches: ["crates/mg-resman/src/lib.rs:texture_tga_first", crates/mg-render/src/assets.rs, "crates/mg-preview/src/replaceable.rs:texture_file", "crates/mg-corpus-tests/tests/client_render/batch6.rs:procedure_dds_beside_tga"]
asks:
  - Why is lava flat brown or gray in the area view?
  - Does the client take the DDS or the TGA for a texture with proceduretype arturo?
  - Why are animated tiles of the Abyss tileset not rendered?
  - Where does the DDS-over-TGA texture order not hold?
fingerprint: v2-34fce7f3998b6cd0
created: 2026-12-08
author: augustaugur
---
- BR87 (Abyss tileset, 5.21.0): the lava is the game's own `tde01_lava01`, not a hak file. The TGA-header and "converted DDS to TGA" theories were dead ends: the hak ships no lava texture, models are ASCII trimeshes (no animmesh, no UV animation).
- `tde01_lava01` has a DXT1 DDS and a TGA both in key:nwn_base, TXI `proceduretype arturo`, `distort 1`. ResMan's texture order (class-first, DDS over TGA) took the DDS; `procedure_picture` then draws a rippling DDS as LOST_RIPPLE_GRAY (client-verified for a DDS with no TGA). Area light tints that gray brown.
- Client (`procedure_dds_beside_tga`, 2026-12-07): with the procedure, the TGA wins wherever it is - same layer as the DDS, and the key's TGA under an override DDS. So `ResMan::texture_tga_first` / `texture_layer_tga_first`; `Assets for ResMan::texture_kept` and mg-preview `texture_file` use them when `txi.arturo() && !txi.water()`.
- One rule for the non-renderer callers: `mg_rules::drawn_texture_layer` (mg-preview `files.rs` = mg model-files, `replaceable::texture_file` = Tile Properties, apps/mg `texture.rs` by name, doctor `dds-luminance`), with mg-image `Txi::reads_tga_first`. It lives in mg-rules because mg-resman sits below mg-image and mg-preview's mg-module dependency is optional (feature `usage`): putting it in mg-module broke the default-feature build.
- Shiny water kept on the old order on purpose: the water findings (fswater reading the DDS's smallest-mip alpha as clarity) were read with DDS pictures; not re-checked for a water TGA.
- Open: the lava DDS alone + TXI is NOT drawn at all by the client (card invisible), whereas hotcoal/floor DDS were gray. Moonglow still draws gray. Filed in docs/deferred.md (Models and textures).
- Repro: `looks::look_module_area` with MG_MODULE/MG_AREA/MG_TEST_USER (a scratch user dir with abyss.hak in its hak/).
