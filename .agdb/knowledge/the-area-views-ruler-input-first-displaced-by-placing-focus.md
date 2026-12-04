---
type: Gotcha
title: "The area view's Ruler: input first, displaced by placing, focus_at points"
description: "How the area view's Ruler takes input before everything else, what puts it down, and why its point uses focus_at"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-04T03:41:56Z }
touches: [crates/mg-ui/src/area_view/ruler.rs, crates/mg-ui/src/area_view/tools.rs]
asks:
  - How does the Ruler tool take clicks in the area view?
  - Why does the Ruler go away when I paste or place a prefab?
  - "Where does the Ruler's point come from on a tileset built above height 0?"
  - "Where are the Ruler's readout chips placed?"
fingerprint: v2-09b048ebcfa7443e
created: 2026-12-04
author: augustaugur
---
The Ruler (crates/mg-ui/src/area_view/ruler.rs) is a mode flag view.ruler_on, not a palette tool: tool_of returns AreaTool::Ruler first when it is on, and PressTo::Ruler is the first arm of PressTo::of, so input() hands the whole press to ruler::input and returns before selection, drag, and paint code run. Anything else to place (view.pasting, tile_pasting, redraw, palette placing_start/light/appearance) displaces it: ruler::displaced is checked each frame in input() and clears ruler_on and ruler directly. Do not call tools::choose(Select) there: choose turns tile mode off, which would end a tile paste. The point is focus_at(pos) (the walkmesh, else the tile floor, as Alt+middle click) filtered to in_area, then the nearest placeable or door ray_hit in front of it: height 0 is under the floor of tilesets built higher (tcm02 street at 5 m). Chips stack beside the line's middle on its right-hand screen perpendicular (flipped so x >= 0), wholly below or above the point by the sign of side.y so they clear the line, and lifted above view.readout_rect (the coordinates line) if they meet it. Bearing rounds before rem_euclid(360), or 359.6 prints as 360.

Drag (5.15.1, the owner's report that a click-drag did nothing): ruler::input also takes response.drag_started_by(Primary) (a new measure from pointer.press_origin()) and drag_stopped_by(Primary) (the second point where it is let go); egui's drag threshold makes a short press a click. The Status Bar says "Drag: Measure" and, while the button is down with the second point unset, "Release: Second point". Measure::lines rounds height and slope as shown and adds 0.0, so a hair below zero is "+0.00 m", not "-0.00 m".
