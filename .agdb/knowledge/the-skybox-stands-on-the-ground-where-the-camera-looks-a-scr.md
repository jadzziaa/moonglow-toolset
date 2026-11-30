---
type: Decision
title: "The skybox stands on the ground where the camera looks; a script's camera is its distance and pitch at fov 45"
description: "The client places the skybox and its fog-colored fade on the player's ground height (View::ground), not z 0; checked with a raised field; also a script's camera is exact at a 45 degree field of view."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T03:06:59Z }
touches: ["crates/mg-area/src/scene.rs:View", "crates/mg-render/src/renderer.rs:sky_place", crates/mg-corpus-tests/tests/client_render/sky_fog.rs, crates/mg-corpus-tests/tests/areas.rs]
asks:
  - "Why is the sky's fade band too low when the player stands on raised ground?"
  - At what height does the game client place the skybox?
  - What field of view and distance does the client use for SetCameraFacing?
  - Why did Moonglow Client see the sky under red fog tinted differently from retail?
supersedes: [the-sky-under-a-camera-beyond-the-games-reach-raised-by-the]
fingerprint: v2-dd6dce5d0be7cffa
created: 2026-11-29
author: augustaugur
---
## Decided (2026-11-28, client_render/sky_fog.rs, 89.8193.37)
- The client stands the skybox and skyfade1 on the ground where its camera looks (the player's feet), around the eye. Proof: a ttr01 field raised whole (every Tile_Height 1, player at z 5) gives the client's picture of the field at 0 to the pixel (0.006-0.3 of 255), sky included. The earlier rule "z 0 for every game camera, over any tile" (superseded note) was only ever checked with the player at z 0.
- Moonglow: `mg_area::View::ground` (default 0; mg-ui passes the orbit target's z; a client passes the player's feet z). mg-area gives the scene's sky and fade instances a translation to it; `mg_render::renderer::sky_place` still puts them about the eye and raises them for cameras past GAME_CAMERA_REACH (now relative to that ground).
- Result: every Moonglow Client region (sky, far, near) within 1 of 255 of the client under red fog, amounts 0 and 80, cameras 10 and 20 m at pitch 65, raised or not. Moonglow Client's "sky under fog" tint (6-16 in a builder's area, player at z 5) was this, plus its own camera framing; the fog itself was right.
## The camera
- A script's SetCameraFacing(90, D, 65), given a second after entry, is drawn from exactly D and 65 with a 45 degree vertical fov, focus 1.25: fitted with all free, ground error 0.2-0.3 of 255. Camera::GAME_FOV 48 and the fitted GAME_ENTRY/GAME_SCRIPTED_12_45 are the same pictures fitted with too wide a view; the constants were left (readings fitted with them). Fit the fov too, or the ground fit lands on a wrong distance (18.75 m for 20).
## Still true from the superseded note
- Cameras beyond the game's reach (25 m): the sky raised by (distance - REACH) * sin(elevation) so the eye stands as high over the sky's ground as the farthest game camera; wide top-down views then show the fade's lower band at the sides as the client does.
## Watch out
- In a builder's area (all its module's haks via MG_AREA_MODULE) the client kept its own camera, not the delayed SetCameraFacing: compare such pictures only after checking the client's camera took the order.
- The client's ground past the area's edge in these pictures is not the tile border (off in the tests' settings).
