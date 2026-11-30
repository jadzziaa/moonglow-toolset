---
type: Gotcha
title: "Plugin layers: what is kept between frames and what is not"
description: "Plugin layers (API 0.12): why a missing model stayed missing, why no Weak<GameData> is kept, what holding() counts, and why the picture key has the layers' stamp"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-30T22:48:03Z }
touches: [crates/mg-ui/src/layers.rs, crates/mg-area/src/scene/effects.rs]
asks:
  - "why does a plugin layer's model stay missing after it is added to the module"
  - can a view keep a Weak<GameData> between frames
  - how do plugin layers let go of the game data
  - "why does the area picture key hold the layers' stamp"
fingerprint: v2-da16007bde2df15c
created: 2026-11-30
author: augustaugur
---
- `AreaScene::placed_model` must not keep what it read in `AreaScene::parsed`: that keeps `None` for a model not found, and `settle_tiles` never sweeps a `None`, so a model added to the module and saved stayed missing until the area was opened again.
- The game's data is changed through `Arc::get_mut`, which a `Weak` blocks too: nothing kept between frames may hold a `Weak<GameData>`. The generation is `app.load_order`.
- `Layers::holding()` also counts the window's own `(rx, stop)`, so it stays true after the thread ended until the next frame: a test of not waiting asks `game_changes_waiting()`.
- The picture's key needs the layers' stamp: in a window without the focus the animations' step asks for no frame, so a hidden layer would stay drawn.
