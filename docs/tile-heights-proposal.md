---
type: Proposal
title: 'Flatten Tiles and Keep Connections: a proposal'
description: Two group height commands that keep an area's ground joined (builder requests BR93 Flatten Tiles and BR94 Keep connections on Shift Height) - how both go through Raise/Lower's own corner propagation in mg-tiles, the target height of Flatten, what blocks a tile, the area's edge, groups, placed objects, Undo, the dialogs, the tests, and eleven rulings, ruled by the owner on 2026-12-09.
tags: [proposal, tiles, terrain, heights, mg-tiles, mg-ui]
status: stable
generated: { by: claude-code/claude-opus-5-5, at: 2026-12-09T16:16:59Z }
sources:
  - id: request
    resource: Discord, relayed by the owner (human:august), 2026-12-09
    title: 'Requested by a builder: BR93 Flatten (median height, check the connections, refuse or flatten what can) and BR94 Keep connections (a check box on the group raise/lower dialog)'
  - id: paint
    resource: crates/mg-tiles/src/paint.rs (Rules, Grid::raise, settle, settle_around, apply_rules, stroke, place_group; read at a5797afd9)
    title: The corner model's brushes and their refusal rule
  - id: shift
    resource: crates/mg-ui/src/area_reshape.rs (shift_window, shift), crates/mg-ui/src/tile_select.rs (Height editor, tile menu), crates/mg-area/src/edit.rs (shift_height_edits, tile_height_edits)
    title: Shift Height and Tile Properties' Height, which change Tile_Height alone
  - id: notes
    resource: research/notes_tilesets.md
    title: 'Tilesets: corners, absolute heights, primary rules, Raise/Lower as captured in Aurora (section B.4)'
  - id: palette
    resource: crates/mg-module/src/tileset.rs (the palette's Raise/Lower entry)
    title: Raise/Lower is offered where HasHeightTransition is 1 or a tile has a raised corner
  - id: objects
    resource: deferred.md (Tile Height and what stands on a tile, settled by the owner 2026-10-29)
    title: Raise/Lower's corner strokes move no object; a tile's own height moves what stands over it
  - id: inventory
    resource: parity/aurora-ui-inventory.md
    title: Aurora's Terrain palette has Raise/Lower by corner and no group height command
---

# Flatten Tiles and Keep Connections: a proposal

A builder asks for two commands on a group of selected tiles.[^request]
**Flatten Tiles** (BR93) brings the tiles to one height and keeps them
joined to the tiles around them. **Keep connections** (BR94) is a check
box on the group raise and lower dialog: the tiles around follow, so
the ground stays one piece. Both obey the tileset's height rules, as the
palette's Raise/Lower does.

## What exists today

Moonglow has two height models.[^notes]

- **The corner model** (`mg_tiles::Grid`). Each lattice corner has a
  terrain and an absolute height. The palette's Raise/Lower moves one
  corner a step (`Grid::raise`). Then `settle` moves the neighbors until
  no two neighboring corners are more than a step apart, the primary
  rules apply (`apply_rules`), and `stroke` chooses a fitting tile for
  each changed cell. If one cell has no fitting tile, or a group's tile
  would change, the whole stroke is refused and `Grid::blocked` names the
  cells.[^paint] Shift + drag raises a rectangle this way.
- **The tile's own height** (`Tile_Height`). Shift Height (Edit menu and
  the tile menu) and Tile Properties' Height add steps to the selected
  tiles alone, with what stands on them.[^shift] The neighbors do not
  change, so steps (gaps) stay at the selection's border. This is the
  "raise selected" that the request says breaks the connections.

Aurora has Raise/Lower by corner only; it has no group command to
compare with.[^inventory]

With Shift Height by 1 on a 2 × 2 selection of a grass area, the four
tiles stand a step up, and a vertical gap shows at all four sides of the
selection: the tiles around keep their old height, and no slope joins
them. (The pictures were shown in the review. They are not kept in the
repository, because they are made from the game's tiles.)

## One engine for both: `Grid::set_heights`

Both commands are one new `Grid` method, and `Grid::raise` becomes its
one-corner case, so the propagation has one copy:

```text
set_heights(index, rules, targets: &[((x, y), height)], hold: Hold) -> Option<Stroke>
  1. set each target corner to its height
  2. settle_around(locked = the targets, plus every corner outside them if hold == Outside)
  3. any two neighboring corners still more than a step apart -> refused,
     blocked = the cells between them
  4. apply_rules for each target corner, in row order from the south-west,
     with the same lock: a rule that would rewrite a held corner blocks
  5. stroke(): fitting tiles, groups kept, or refused with Grid::blocked
```

`settle_around` with a `locked` test already exists; `place_group` uses
it.[^paint] An earlier session did not add a `raise_corners` because a
Shift + drag gives the same tiles as one stroke. That holds for a
one-step raise of a rectangle, but not here: `Grid::raise` settles with
nothing locked, so a corner taken two or more steps drags the corners
outside the selection along, which Flatten must not do. Flatten also
moves corners by different amounts. (Single raises may also be refused
part of the way on a custom tileset; this is possible, not measured.)

**Assumption.** When many corners change in one stroke, the rules apply
in row order. Aurora cannot confirm this, because it has no group
command. The test is that the result equals the corner-by-corner drag
wherever the drag is not refused.

**What the tileset allows** is the same as for Raise/Lower: the command
is offered where the palette offers Raise/Lower (HasHeightTransition, or
a tile with a raised corner).[^palette] A terrain that has no raised
tiles cannot rise, because no tile fits. Rules like `Water@1 next to
Grass@0 -> Grass@1` add their rings. Groups are locked unless "Allow
editing tiles of groups and features" is on (`Grid::free_groups`).

## BR93: Flatten Tiles

- **Target height.** The median of the selected cells' base heights (a
  cell's lowest corner, as `Tile_Height` stores it). With an even count,
  see FL-1. The dialog shows the median, and the builder can type
  another height.
- **The targets** are every corner of the selected cells. With
  `Hold::Outside`, no corner outside the selection moves. A rule
  that would rewrite one of them blocks. The tiles
  around may get another tile (a slope, for example), but their own
  outer corners stay, so they keep their other connections.
- **What blocks a tile.** An outside corner more than a step from the
  target height, a cell with no fitting tile, or a group's tile that
  would change. On an area that Shift Height has already split, the
  lattice reads the corner of the later tile (`Grid::new`). Flatten then
  joins the selection to that corner.
- **Blocked tiles:** refuse the whole command, or flatten what can be
  flattened (FL-2). "What can" removes the blocked cells from the
  selection and tries again, until the stroke is accepted or nothing
  is left.
- **Report.** The log and the view's notice say, for example: "Flatten
  Tiles: 14 of 18 selected tiles at height 2; 4 kept (a corner of the
  tiles around is 2 steps lower)". The tiles that are kept flash, as
  Raise/Lower's blocked cells do now.

## BR94: Keep connections on Shift Height

- A check box **Keep connections** in Shift Height, enabled when Tiles
  is Selected (KC-3). When it is on, Shift Height becomes `set_heights`
  with each corner of the selection at its height + By and
  `Hold::None`. The slopes inside the selection stay as they are.
- **Spread.** On open ground, `settle` makes rings around the selection,
  one step lower in each ring: By − 1 rings of corners move, so By rings
  of tiles get new tiles (with By = 1, the ring of tiles around becomes
  slopes). Rules can add more, and the spread stops at the area's edge
  (KC-1).
- **A neighbor that cannot change** (a group, no fitting tile): refuse
  all and show the blockers (KC-2), as Raise/Lower does.
- **Below 0.** Raise/Lower does not take a corner below 0. Keep
  connections follows that rule, and Shift Height without the check box
  keeps its ±1024.
- A group selected whole moves as one fixed placement at its height +
  By (`Stroke::fixed`). A group selected in part is refused, as today.

## Both commands

- **The area's edge.** The outer corners are corners like the others,
  and the spread stops there. The game draws the border beyond them at
  the height of the edge tile. Whether every tileset has the border
  pieces for a raised edge was not checked.
- **Placed objects (OB-1).** Raise/Lower moves no object, and the owner
  settled this on 2026-10-29. Shift Height moves objects with the tile's
  own height.[^objects] For these commands, the recommendation is that
  each object over a changed cell moves by the change of the ground
  under its own point. The ground is read from the walkmeshes of the old
  tile and the new tile. Where a tile has no walkmesh, the object moves
  by the change of the cell's base height. The module's start location
  moves the same way.
- **Undo.** Each command is one `Command` ("Flatten Tiles", "Shift
  Height"), with the tile edits and the object edits in it
  (`tile_command_with`'s `extra`). One Undo takes all of it back.
- **Preview.** In the dialog, the cells that change are outlined in the
  view, and the cells that block are marked in the error color. The
  footer gives the counts. The preview uses the same `set_heights` call
  without applying it.

## UI

- **Flatten Tiles…**: in the tile menu (a right-click on selected tiles,
  under Shift Height…) and in Edit › Tile Heights (EM-1), enabled when tiles are selected.
  The dialog has Height (the median filled in), the counts, and OK and
  Cancel (FL-3). There is no default key, but one can be bound in Keys.
- **Shift Height…**: the Keep connections check box under Tiles, with
  the tooltip "Raise or lower the tiles around too, so the ground stays
  joined". The log message without the box stays as it is. With the box,
  the message says how many tiles around changed.

## Tests

- **mg-tiles unit:** `set_heights` with one corner equals `raise`. Flatten
  makes a flat block. Tests for the median with ties. An outside corner
  2 steps away blocks. A group blocks. Flatten what can is
  deterministic. Keep connections by 3 moves 2 rings of corners, retiles 3 rings of tiles, and is refused at a
  group and below 0.
- **mg-corpus-tests (`tiles.rs`):** on every shipped tileset with heights,
  `raise` through `set_heights` gives the same strokes as before. Keep
  connections by 1 on a rectangle gives the same lattice as
  `a_rectangle_raised_corner_by_corner_is_a_plateau`.
- **mg-ui `--test app`:** the menu items, the dialog, the preview counts,
  one Undo, the objects moved, the messages, and the refusal. Add
  `flatten_tiles.rs` and extend `shift_height.rs`.
- **Pictures:** before and after pictures on ttr01 (grass and water
  rules) and on a tileset of several levels, from `area_harness`, and the
  two dialogs in `screens`.
- **Engine and client:** none is needed. The tiles are the tileset's own
  fits, so the area is consistent, as after any brush. One
  `client_render` picture of a flattened area is a check that costs
  little.

## Rulings for the owner

**FL-1 Even count.** A: the lower of the two middle heights. **B: the
middle height that changes fewer corners, then the lower one
(recommended: least change).** C: the upper one.

**FL-2 Blocked tiles.** A: refuse all and show the blockers. **B: flatten
what can be flattened and report what is kept (recommended: the preview
shows it before OK, and Undo is one step).**

**FL-3 Flatten's form.** **A: a small dialog with the height and a
preview (recommended).** B: no dialog; act at once to the median, and
report.

**KC-1 Spread.** **A: no limit, as Raise/Lower (recommended: on open
ground it is By rings of tiles).** B: a limit of N tiles, refused beyond it.

**KC-2 A neighbor that cannot change.** **A: refuse all and show it
(recommended: the rule of every brush).** B: hold that corner and shift
what can be shifted.

**KC-3 The check box.** **A: off by default and remembered
(recommended: Shift Height stays as builders know it).** B: on by
default.

**OB-1 Placed objects.** A: none move, as Raise/Lower. B: by the change
of the cell's base height, as Shift Height. **C: by the change of the
ground under each object (recommended: right on slopes).**

Answer line (the recommendations): `FL-1: B, FL-2: B, FL-3: A, KC-1: A, KC-2: A, KC-3: A, OB-1: C`

## Rulings

The owner ruled on 2026-12-09: `FL-1: B, FL-2: B, FL-3: A, KC-1: A, KC-2: A, KC-3: A, OB-1: C`, and, after the first build, `EM-1: B, FT-1: A, FT-2: A, ST-1: A`.

- **FL-1: B** (2026-12-09). With an even count, the middle height that
  changes fewer corners, then the lower one.
- **FL-2: B** (2026-12-09). Flatten what can be flattened, and report
  what is kept.
- **FL-3: A** (2026-12-09). A small dialog with the height and a preview.
- **KC-1: A** (2026-12-09). No spread limit, as Raise/Lower.
- **KC-2: A** (2026-12-09). Refuse all and show a neighbor that cannot
  change.
- **KC-3: A** (2026-12-09). Keep connections is off by default, and the
  settings remember it.
- **OB-1: C** (2026-12-09). An object over a changed tile moves by the
  change of the ground under it. This replaces the ruling of 2026-10-29
  (A, no object moves) for Flatten Tiles and for Shift Height with Keep
  connections only. The palette's Raise/Lower keeps ruling A: it moves
  no object.
- **EM-1: B** (2026-12-09). The Edit menu's tile height commands, Shift
  Height… and Flatten Tiles…, are in one submenu of Edit, Tile Heights.
  The tile menu keeps its entries.
- **FT-1: A** (2026-12-09). A tile whose own tile still fits at its new
  height keeps that tile, its lights, and its look.
- **FT-2: A** (2026-12-09). Flatten Tiles shows in red the cells that
  stop the change, not the selected tiles that it keeps.
- **ST-1: A** (2026-12-09). This proposal's status is `stable` (OKF v0.2
  has no `ruled`), and this section records the rulings.

## What was built

Both commands were built as the rulings say (`Grid::set_heights`,
`Grid::flatten`, `Grid::shift_heights` in mg-tiles; `tile_heights.rs`
in mg-ui). One detail that the proposal did not settle (ruled FT-1 A): in both
commands, a tile whose own tile still fits at its new height keeps that
tile, its lights, and its look (in `Stroke::fixed`). The other tiles that
change get tiles that fit, chosen at random as a brush chooses them. Keep
connections by 1 on a rectangle gives the same lattice as the
corner-by-corner drag on every shipped tileset with heights, so the
row-order assumption held there.

With the submenu (EM-1 B), the Edit menu is one row shorter, but at the
least window size (420 × 320 points) it still runs past the window's
foot: its rows from Update All Instances… down are out of the window.
The submenu itself is in the window there
(`edit_tile_heights_holds_the_height_commands`).

[^request]: Requested by a builder (Discord), BR93 and BR94
[^paint]: crates/mg-tiles/src/paint.rs
[^shift]: Shift Height and Tile Properties' Height
[^notes]: research/notes_tilesets.md
[^palette]: crates/mg-module/src/tileset.rs
[^objects]: deferred.md, settled 2026-10-29
[^inventory]: parity/aurora-ui-inventory.md
