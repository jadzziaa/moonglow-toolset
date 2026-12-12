---
type: Gotcha
title: "Client camera readings: judge markers by each candidate's own pixel count; trees and the GUI cover markers"
description: "How item 5's camera batch read the client's camera, why its first start was undecided, and what a marker judge must guard against in a client picture."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-12T11:28:58Z }
touches: [crates/mg-corpus-tests/tests/client_render/camera_refs.rs, crates/mg-render/src/scene.rs]
asks:
  - Why was the first camera batch start undecided though E45 fit at 0.00 px?
  - How do I judge colored markers in a client screenshot against candidate cameras?
  - What field of view and focus does the NWN client camera use?
  - Does the camera focus follow race or appearance HEIGHT?
fingerprint: v2-9918547d13eadf8c
created: 2026-12-12
author: August
---
- Read (2026-12-12, 8193.37-17, camera_refs.rs): the client draws SetCameraFacing exactly as given at fov 45; the entry view is 20 m / 50; the focus is appearance.2da HEIGHT - 0.5 in camera mode 1, which follows SetCreatureAppearanceType, not race. Camera::GAME_* hold it; old fits live on as client_render.rs FITTED_48_* until each client test is judged again.
- Gotcha: the city area (tcn01, Reading::new) has trees and building edges that partly cover markers, and the client's GUI (portrait, chat panel, compass, quickbar) covers the picture's edges. A partly covered marker's middle moves by up to 6 px. The first start was UNDECIDED only for that reason.
- Guard: a candidate counts a found marker only with >= 90% of the pixels THAT candidate predicts (a minimum over candidates fails: a near camera's big square, half covered, still exceeds a far camera's count), and needs >= 8 such markers. Keep markers' boxes off the GUI rectangles.
- Predict each candidate's middles by rasterizing the scene's own triangles (pixel-center coverage), not projected centers: the matches were 0.00 px with identical pixel counts.
- A ruler of crossed strips (for placeables' unknown bearing): read the bands beside the middle 7 px, where the edge-on strip blurs band edges.
