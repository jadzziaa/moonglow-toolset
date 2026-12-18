---
type: Decision
title: Rotate Area includes the player start in module.ifo
description: "How a turn keeps the player start aligned with the area and why Aurora's behavior is unsafe on a rectangle."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-18T06:50:27Z }
touches: ["crates/mg-ui/src/area_reshape.rs:rotate", "crates/mg-area/src/reshape.rs:rotate_once", "crates/mg-ui/tests/app/tiles.rs:rotate_area_carries_its_player_start_in_one_step"]
asks:
  - Why did Rotate Area leave the player start outside the map?
  - How do the module entry coordinates and facing turn with the tiles?
  - Does Aurora save the start after rotating a rectangular area?
fingerprint: v3-b1883b75d27c55bf.63584a941bc30aa3.e3012bb950d61b56.9ba84b48c6bee201
created: 2026-12-18
author: august
---
On December 18, 2026 the owner approved carrying the player start through a rotation. In a scratch Aurora module a 90° turn of a 9 by 8 area with the start at (85, 15) produced an invalid start warning and prevented saving. In Moonglow the Start belongs to module.ifo, separate from the ARE and GIT. When Mod_Entry_Area matches, put both coordinate and direction pairs into the same Rotate Area command. Each counterclockwise turn takes (x, y) to (old height in meters minus y, x). The direction takes only the turn (-y, x), with no normalization. Preserve Z. The regression uses a 4 by 2 area, all three turns, Undo and Redo, and a different entry area.
