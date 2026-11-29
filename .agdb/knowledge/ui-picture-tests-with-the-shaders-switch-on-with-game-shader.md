---
type: How-to
title: "UI picture tests with the Shaders switch on: with_game_shaders"
description: "How mg-ui's app tests run a picture comparison with the game's shaders as well as Moonglow's own (with_game_shaders, chosen_game_shaders, game_shaders_ready), and the idle model view caveat."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T19:08:27Z }
touches: [crates/mg-ui/tests/app/common.rs, crates/mg-ui/tests/app/drawing.rs, crates/mg-ui/tests/app/gpu_memory.rs]
asks:
  - "how do I run an area view test with the game's shaders on"
  - why do the area harness tests turn the Shaders switch off
  - "why does an idle model view keep rendering with the game's shaders"
fingerprint: v2-38781c6f51cd4dfe
created: 2026-11-28
author: augustaugur
---
2026-11-28 (def-e). area_app_with (every area_harness) chooses the switch OFF by default (pictures don't change as programs compile). A picture test runs both arms: for shaders in [false, true] { with_game_shaders(shaders, body_in) } (thread-local choice read by chosen_game_shaders(); set-ups building their own app use Some(chosen_game_shaders())). After opening, game_shaders_ready(&mut h) waits (deadline 60 s) until viewport.renderer.drawn.game > 0 and game_pending == 0; all 3D views share that one renderer. Call it again after reopening an area (an_area_read_apart... failed with 26k pixels otherwise). With the game's shaders a PLAYING model view redraws every clock step (programs reading the clock: model_view.rs last_timed, by design), so idle-picture tests pause it (playing = false) in the on arm. 16 tests armed (drawing, gpu_memory, palettes, resources); input/layout/panel tests and screens.rs stay off.
