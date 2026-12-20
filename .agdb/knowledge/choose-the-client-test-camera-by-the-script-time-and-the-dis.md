---
type: Gotcha
title: Choose the client test camera by the script time and the distance limit
description: Two commands for the same angle and distance can yield different views. Keep the log for each view and record the frame times when replaying the game.
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T21:07:02Z }
touches: ["crates/mg-corpus-tests/tests/client_render.rs:scripted_camera_with_limit", "crates/mg-corpus-tests/tests/client_render/animated_objects.rs:effect_camera", "crates/mg-corpus-tests/tests/common/mod.rs:replay_frames"]
asks:
  - Why does a 12 m camera command give the entry view in some client tests?
  - Why does a scripted 30 m view look the same as the 25 m view?
  - "How can I replay client screenshots, including a second view or a timed series?"
  - When should I use the camera limit the test gives SetCameraLimits?
fingerprint: v3-de3c1848aa7c06c3.f11a1e565b077ddf.fa0919bff64f1cda.90bdbe040850e3c7
created: 2026-12-19
author: august
---
- The command for 90, 12, 45 in readings::enter goes out immediately. The client keeps the entry camera at 20 m and 50 degrees. animated_objects::entry delays the same command a second and gets 12 m and 45 degrees. In a slow-loading scene even the delayed command can be early. The creature comparison now delays it 20 s and records the view and positions shortly before MG_READY.
- All 19 torch markers coincided in the game at 25 and 30 m. At 24 m they moved 6.16 px on average. Apply the 25 m limit when matching a normal script. Respect SetCameraLimits for the tile border, shifted heights and night fog. The two extra 150 m sky cameras are renderer-only views.
- MG_CLIENT_PICTURES points at the earlier output root. Use a separate MOONGLOW_TEST_OUTPUT. Keep client_near.png and its log for a second view and client.log for a still that precedes a series. The final game log belongs to the series. client.frames has each exposure midpoint in seconds since the first. The requested interval omits the time taken to record each picture. Preserve both the actual times and the pictures.
- Use common::client_lock and common::client_script together. A caller can hold the display in Rust and leave run-client.sh waiting forever by omitting the lock marker. An outer display hold can hide this error.
