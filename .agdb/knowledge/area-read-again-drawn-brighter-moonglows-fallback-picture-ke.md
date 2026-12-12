---
type: Gotcha
title: "Area read again drawn brighter: Moonglow's fallback picture kept, not a hak include"
description: "Why an area view looked brighter with the game's shaders after the game data changed, and what fixed it (programs_waited / programs_still_made)."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-12T09:04:04Z }
touches: [crates/mg-ui/src/area_view.rs, "crates/mg-render/src/renderer.rs:programs_still_made", crates/mg-ui/tests/app/area_reread.rs]
asks:
  - "Why is an area drawn brighter after the haks are closed and opened again with the game's shaders?"
  - "Does the area view redraw its picture when the game's shader pipelines finish?"
  - "Why does settle return while the area view still shows Moonglow's own shader instead of the game's?"
  - Is a program cache keyed without the hak layer making inc_lighting stale?
fingerprint: v2-50567f72f7e3aa0a
created: 2026-12-12
author: August
---
## Cause (2026-12-12)
- The "brighter" picture after a reread was Moonglow's own WGSL shader, not another lighting of the game's: shaders off gives the same mean (TDoD tkc02: game 64,58,60; Moonglow 82,75,74).
- game_data_changed -> clear_textures forgets the game pipelines; the area is drawn with Moonglow's shader while they are made. When they were made, the area view kept its picture to the next animation step (40 ms) with only a delayed repaint (request_repaint_after). kittest's try_run only follows immediate repaints, and under_way counted pending programs, not a picture still to redraw with them, so settle ended on the fallback picture. In the app it showed for one step.
- Textures had `read_all` for exactly this; programs had nothing. Fix: AreaView::programs_waited (drawn.game_pending > 0 at its draw) + Renderer::programs_still_made() == 0 -> not kept. Model views: the same test shape (plc_a01, programs held) passed without any change, so they were left alone.

## Ruled out by experiment
- Hak inc_lighting vs stock include (by_source keyed by ResMan identity, which never changes as layers change): a scratch hak with a brightened inc_lighting draws the same first and after reload, same as the include in override. Stock tilesets and Reload Resources showed no change either.
- Reproducing needs the reread's draw to land while programs are pending and the next frame within 40 ms: the test holds the worker (guard::hold_programs, gpu::alone), steps until the frame just run drew with programs pending, then wait_for_game_programs + settle.
