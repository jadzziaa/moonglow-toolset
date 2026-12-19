---
type: Gotcha
title: "Gallery pictures: dropping models on the window thread was the slow frame"
description: "Appearance Gallery frames of 10-18 ms were not drawing (0.2 ms a creature) but dropping each drawn picture's Composed models on the window's thread (5-9 ms) and redrawing waiting pictures every frame; fixed with jobs::let_go and Ready::waited, a waiting picture skipped only while something is still being read."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T05:55:18Z }
touches: ["crates/mg-ui/src/model_view.rs:make_thumbnail", "crates/mg-ui/src/jobs.rs:Retired", "crates/mg-render/src/renderer.rs:take_finished"]
asks:
  - "Why were the Appearance Gallery's picture frames slow?"
  - "How do I drop GPU models off the window's thread?"
  - Why redraw a waiting thumbnail only after progress?
  - Do gallery pictures need a worker renderer?
fingerprint: v2-aebbe0b9a4ebe8c6
created: 2026-11-28
author: augustaugur
---
Measured 28 Nov 2026 with eprintln around make_thumbnail: draw_composed's framing 0.04 ms, render_picture 0.2 ms avg (1.7 max), but the ready branch took 6-10 ms: the Ready (Composed GPU models) dropped at the end of scope. Now pushed to Thumbnails::drawn_models and sent to Thumbnails.retired.let_go on one worker ('moonglow let go') that drains its queue and joins when the gallery cache is dropped. A thread spawned per frame instead made the pictures in sight finish in 0.55 s instead of 0.3 (contention); dropping batched on the window's thread kept 15-53 ms frames. 61% of draws were Err(Waiting) redraws: Ready::waited holds Renderer::progress() at the wait. make_thumbnails calls Renderer::take_finished() (game.poll + take_textures) first; it returns how much is in flight (asked textures + game.busy()). A waiting picture is skipped only while progress has not moved AND in_flight > 0: with nothing in flight it is drawn again (otherwise a picture whose texture never comes, or whose read finished between frames, would wait forever; test a_gallery_s_pictures_made_apart_wait_for_their_textures_and_come). Result (13 runs at the last commit): slowest frame 10.6-18.0 / 12.1-14.5 at 3459b143 -> 2.4-3.2 ms (one run of 13 8.6, not reproduced), all in sight in 0.28-0.36 s. A worker-device renderer for pictures was not needed.
