---
type: Gotcha
title: "Gallery pictures: dropping models on the window thread was the slow frame"
description: "Appearance Gallery frames of 10-18 ms were not drawing (0.2 ms a creature) but dropping each drawn picture's Composed models on the window's thread (5-9 ms) and redrawing waiting pictures every frame; fixed with jobs::let_go and Ready::waited."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T19:24:06Z }
touches: ["crates/mg-ui/src/model_view.rs:make_thumbnail", "crates/mg-ui/src/jobs.rs:let_go", "crates/mg-render/src/renderer.rs:take_finished"]
asks:
  - "Why were the Appearance Gallery's picture frames slow?"
  - "How do I drop GPU models off the window's thread?"
  - Why redraw a waiting thumbnail only after progress?
  - Do gallery pictures need a worker renderer?
fingerprint: v2-fc9d5029672b87bc
created: 2026-11-28
author: augustaugur
---
Measured 28 Nov 2026 with eprintln around make_thumbnail: draw_composed's framing 0.04 ms, render_picture 0.2 ms avg (1.7 max), but the ready branch took 6-10 ms: the Ready (Composed GPU models) dropped at the end of scope. Now pushed to Thumbnails::drawn_models and sent to crate::jobs::let_go, one persistent thread ("moonglow let go"). A thread spawned per frame instead made the pictures in sight finish in 0.55 s instead of 0.3 (contention); dropping batched on the window's thread kept 15-53 ms frames. 61% of draws were Err(Waiting) redraws: Ready::waited holds Renderer::progress() at the wait and the picture is drawn again only when it moved; make_thumbnails calls Renderer::take_finished() (game.poll + take_textures) first so progress counts what arrived without a draw. Result: slowest frame 10.6-18.0 -> 2.4-2.8 ms, all in sight in 0.27-0.32 s. A worker-device renderer for pictures was not needed.
