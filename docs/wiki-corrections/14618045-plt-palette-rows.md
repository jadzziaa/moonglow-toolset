---
type: Wiki Edit
title: "PLT: a palette may have up to 256 rows, and scripts set 0 to 175"
description: Ready-to-paste edit for the nwn.wiki PLT page, which says a palette always has 176 colors and the game loads no more; the client draws all rows of a 256-row palette, and it is the script functions that stop at 175.
tags: [nwn-wiki, corrections]
status: draft
generated: { by: claude-code/claude-opus-5-5, at: 2026-12-01T15:50:37Z }
resource: https://nwn.wiki/spaces/NWN1/pages/14618045/PLT
sources:
  - id: findings
    resource: ../findings.md#palettes-of-more-than-176-rows
    title: "Findings: palettes of more than 176 rows (the client and the server, 2026-12-01)"
  - id: page
    resource: https://nwn.wiki/spaces/NWN1/pages/14618045/PLT
    title: "nwn.wiki: PLT, version 33"
---

# PLT

https://nwn.wiki/spaces/NWN1/pages/14618045/PLT, edit written against version 33 (the local mirror's). The page's other edit is [the metal palette's](14618045-plt-metal-palette.md).

## Edit summary

A replaced palette may have up to 256 rows; the game draws them, and only the script functions stop at 175.

## Change 1

**Find** ("Palette limitations"):

> There are always 176 (0 - 175) options in the palette (relevant for script commands).

**Replace with:**

> The game's palettes have 176 options (0 - 175), which are also all that the script commands set: SetColor and CopyItemAndModify leave the color as it is for 176 and up.

## Change 2

**Find** (the same section):

> The texture names used by the game to replace the colours is hardcoded - ie no more than 176 entries and the file is loaded in a particular way.

**Replace with:**

> The texture names used by the game to replace the colours is hardcoded, and the file is loaded in a particular way: a row is a colour, 0 being the top one. A replaced palette may have up to 256 rows (tested with 32-bit TGA files in override, 89.8193.37), which the game draws for a colour set in a blueprint or through JsonToObject. 255 as an armor part's own colour means none.

## How it was checked

[Findings](../findings.md#palettes-of-more-than-176-rows): one start of the game client with ten 256-row palettes of flat colors, judged by a program and a specification frozen before it, and Moonglow's `engine_palette_rows` in the headless server (colors 0, 175, 176, 200, 254 and 255 read from blueprints, through JSON, and set by script; -1 and 256 by script).
