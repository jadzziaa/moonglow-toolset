---
type: Gotcha
title: "Stale textures: a material key's lost-ripple name counts for its texture"
description: "Moonglow's own water binds a texture's gray under name + LOST_SUFFIX in its material key; kept.rs credits and lets go of such names as the base texture, or a drawn water texture went stale and its tile blinked."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T08:30:33Z }
touches: [crates/mg-render/src/renderer/kept.rs]
asks:
  - "Why did Moonglow's own water tile blink after 30 seconds?"
  - How does the stale texture eviction treat LOST_SUFFIX names?
  - Which texture does a lost-ripple material key stand for?
fingerprint: v2-3abde51805358487
created: 2026-12-05
author: augustaugur
---
Moonglow's own water (Shaders off, render() without copies, unlit instances) draws a shiny-water texture's gray (TextureEntry::lost) through a material whose key names the texture as "name\u{1}lost" (renderer.rs LOST_SUFFIX). No cache.textures entry has that name; the real entry is "name". Once surfaces are cached nothing calls texture(name), so its own used stamp stops too. Before review 5.16 (RN1), kept.rs's last_drawn credited the frame's stamp to the suffixed name only, so the drawn texture went stale after STALE_AFTER and, past the stale budget (256 MB on integrated GPUs), was let go while on screen: the tile vanished for some frames while the texture was read again, and the suffixed material stayed (binds_gone did not match it), holding the old gray outside texture_memory. Now kept.rs maps every key name through texture_of (strip LOST_SUFFIX) in last_drawn_in (used by both last_drawn and let_go_in) and in binds_gone. Test: render.rs moonglow_s_own_water_keeps_its_texture_while_drawn. kept_texture in renderer.rs follows the same rule.
