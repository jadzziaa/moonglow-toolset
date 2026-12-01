---
type: Decision
title: "PLT colors past 175: shown as their number, kept by the keys"
description: "How the color choosers show and step from a creature's or item's color past the palette's last row, and why it was a fault before."
tags: [palettes]
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-01T14:15:00Z }
touches: [crates/mg-ui/src/widgets.rs, crates/mg-ui/src/blueprint/mod.rs]
asks:
  - Why does the color chooser keep 200 when an arrow key is pressed?
  - What happens to a PLT color past 175 when a blueprint is opened and saved?
  - Where do the arrow keys stop in the color chooser for a palette with fewer rows?
  - Why does no_interface_color_is_written_into_the_code fail on a color in a test?
fingerprint: v2-9793d9044caa7c37
created: 2026-12-01
author: augustaugur
---
Decided:
- A PLT color above the list (set by a script or tool) is one step after the last listed color the palette has (widgets::palette_steps): Up and Page Up go into the list, Home to 0, Down, Page Down and End leave it. Listed are the palette's rows, 176 in the game's and up to 256 in a builder's (the client draws them: docs/findings.md), a part's own to 254, so no key lands on a color that can't be shown. mg_uikit::palette_swatches keeps its signature for Moonglow Viewer; palette_swatches_to takes the last color.
- A script can't set past 175: SetColor does nothing, CopyItemAndModify copies with the color unchanged (engine_palette_rows). Blueprints and JsonToObject can.
- egui lays a popup out first with its rows as low as they get and keeps that height: a short swatch list is cut unless the content sets a min height.
- It was shown clamped to 175 (blueprint/mod.rs and item.rs), so Up wrote 174 and 175 could not be picked. Opening and saving never lost it: a form writes a color only when one is picked.
- tones past the palette's rows are gray, as Plt::colorize draws them. A part's 255 is none, and shows Default.
- mg-ui's chrome_colors test counts colors written in the code, tests inside src included: compare with to_array().
