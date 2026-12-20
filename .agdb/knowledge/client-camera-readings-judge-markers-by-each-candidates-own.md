---
type: Gotcha
title: "Client camera readings: judge markers by each candidate's own pixel count; trees and the GUI cover markers"
description: "How item 5's camera batch read the client's camera, why its first start was undecided, and what a marker judge must guard against in a client picture."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T21:07:02Z }
touches: [crates/mg-corpus-tests/tests/client_render/camera_refs.rs, crates/mg-render/src/scene.rs]
asks:
  - Why was the first camera batch start undecided though E45 fit at 0.00 px?
  - How do I judge colored markers in a client screenshot against candidate cameras?
  - What field of view and focus does the NWN client camera use?
  - Does the camera focus follow race or appearance HEIGHT?
fingerprint: v3-a8279cc03ab62631.7098eb9d4e15e820/61e2556a3291df30/dd9f64cdee2bd8d8.c2a196800d4b08bf/a751444946b30981/e67d52983c1bad89
created: 2026-12-12
author: August
---
- Read in camera_refs.rs on December 12, 2026, with 8193.37-17. The entry view is 20 m at 50 degrees and the vertical field of view is 45 degrees. In camera mode 1 the focus follows appearance.2da HEIGHT less 0.5 m when SetCreatureAppearanceType changes the appearance. Race alone does not change it. A delayed SetCameraFacing takes its requested view within the camera limits. The December 19 comparison found the 25 m limit in the torch scene and checked the 200 m exception in the tile border scene. Tests now use Camera::GAME_* and keep FITTED_48_* for deliberate controls and fit searches.
- Gotcha: the city area (tcn01, Reading::new) has trees and building edges that partly cover markers, and the client's GUI (portrait, chat panel, compass, quickbar) covers the picture's edges. A partly covered marker's middle moves by up to 6 px. The first start was UNDECIDED only for that reason.
- Guard: a candidate counts a found marker only with >= 90% of the pixels THAT candidate predicts (a minimum over candidates fails: a near camera's big square, half covered, still exceeds a far camera's count), and needs >= 8 such markers. Keep markers' boxes off the GUI rectangles.
- Predict each candidate's middles by rasterizing the scene's own triangles (pixel-center coverage), not projected centers: the matches were 0.00 px with identical pixel counts.
- A ruler of crossed strips (for placeables' unknown bearing): read the bands beside the middle 7 px, where the edge-on strip blurs band edges.
