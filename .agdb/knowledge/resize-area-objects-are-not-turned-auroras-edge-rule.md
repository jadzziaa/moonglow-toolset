---
type: Gotcha
title: "Resize Area: objects are not turned; Aurora's edge rule"
description: "Why resize_at turns only the tiles and decides each object's fate in the area's own frame by the tile it stands on (Aurora's floor rule), after a door on a west wall was deleted by a south resize."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-12T12:08:45Z }
touches: ["crates/mg-area/src/reshape.rs:resize_at", crates/mg-ui/src/area_reshape.rs]
asks:
  - Why did resizing an area at the south delete a door?
  - "Which objects does Resize Area delete on the area's edge?"
  - "Does Aurora keep an object exactly on the area's east edge when resizing?"
  - Why does resize_at not rotate the GIT objects?
fingerprint: v2-1144c6f62ddd8c1f
created: 2026-12-12
author: August
---
Bug (builder report, Dec 2026): growing an interior at the south deleted a door in its west wall. resize_at turned the area AND its objects so it could resize at the north and east, then turned them back. Turning maps the west/south edge onto the east/north one, and resize took x >= width*10 (or y >= height*10) as outside, so objects on hooks at x = 0 went. The same >= rule also deleted east/north-edge objects on a plain north-and-east resize. Turning objects four times also drifted Bearing/orientations in the last bits.

Aurora, captured in ~/.local/share/moonglow-oracle/captures/resize-edges/ (test aurora_terrain::resize_keeps_and_takes_the_edges_objects_as_aurora): growing north keeps an object at x = 40 of a 4-wide area; shrinking 4x5 -> 3x3 deletes objects at x = 30 and y = 30. Rule: an object belongs to tile floor(pos/10), clamped into the old area (so the outer edge belongs to the tile inside); it goes if that tile goes. Not a closed or open rectangle test: neither matches both captures.

Fix: only tiles are turned (still needed for the terrain continuation and cut groups, whose typed-hook doors are found in the turned frame). Objects are decided in the original frame by the floor rule with the cut columns/rows on the chosen sides, then translated by Reshaped::moved (rows/columns that came at the south and west); untouched axes are left bit-exact. The UI moves the orbit camera by Reshaped::moved so the tiles stay put on screen (the builder had read the coordinate shift as the tiles moving). Undo and Redo move it back and again: Moonglow::resize_steps records (step, area, moved), and area_reshape::follow, called beside bake_view::follow in the Undo/Redo action, applies it by step number. Resize therefore calls app.apply directly (not Action::Apply) so it learns its step.

Doors follow the same position rule, not hook ownership: Aurora's doors capture (a tic01 room at (1,1), shrunk 4x4 -> 2x2) deletes the doors on the room's east and north hooks though the room stays. A hook-owner rule was tried first and dropped for that. The module's start location (IFO, not GIT) is moved by the UI with reshape::point_after; Aurora leaves it on a cut tile and refuses to save ("placed in an invalid location"), so a probe module for Aurora must keep its start out of the area it shrinks.
