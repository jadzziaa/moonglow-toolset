---
type: Proposal
title: 'Fill Tiles: a proposal'
description: A command that fills the selected tiles (or the whole area) with a terrain, a tile, a group, or a repeated copied block, so that a builder does not copy and paste ever bigger blocks (builder request BR96) - what Shift + drag already does, the one engine for each source, the border, heights, groups, objects, and lights, Undo, the time on a 32 × 32 area, the UI, the tests, and eight rulings, ruled by the owner on 2026-12-09 and built.
tags: [proposal, tiles, terrain, mg-tiles, mg-ui]
status: stable
generated: { by: claude-code/claude-opus-5-5, at: 2026-12-09T23:13:43Z }
sources:
  - id: request
    resource: Discord, relayed by the owner (human:august), 2026-12-09
    title: 'Requested by a builder: BR96, a "fill area with tile" option instead of copying and pasting ever bigger blocks of tiles'
  - id: paint
    resource: crates/mg-tiles/src/paint.rs (Grid::paint, place_tiles, place_group, set_heights, flatten_height, cell_corners; read at 6beba6fdc)
    title: The corner model's brushes, block placement and the height engine of BR93
  - id: drag
    resource: crates/mg-ui/src/terrain_mode.rs (TerrainDrag::marked, paint_corners, work_out_preview, tile_command_with, kept_edits; read at 6beba6fdc)
    title: Shift + drag fills a rectangle today; what a tile command does to lights and doors
  - id: select
    resource: crates/mg-ui/src/tile_select.rs (input, copy_tiles, paste_input; read at 6beba6fdc)
    title: Select Tiles, Copy and Paste of tiles
  - id: manual
    resource: manual/04-areas.md (Painting terrain, Tiles)
    title: The manual documents Shift + drag for terrains, not for a Gallery tile
  - id: heights
    resource: tile-heights-proposal.md
    title: BR93 and BR94, their engine and the owner's rulings (OB-1 C, FL-1 B, FL-2 B)
  - id: notes
    resource: research/notes_tilesets.md (sections B.4, B.5, I)
    title: Border terrain on the outer corners of a new area; whether Aurora forces it is open
  - id: inventory
    resource: parity/aurora-ui-inventory.md (Area editor)
    title: Aurora's Terrain palette paints one corner (4 tiles) at a time and has no fill
  - id: timing
    resource: a throwaway corpus test (not committed), release build, ttr01 and tcn01, 32 × 32 new areas, 2026-12-09
    title: The time of a whole-area fill, measured
  - id: aurora-border
    resource: the Aurora oracle (Aurora 8193.37, off-screen), captures in the oracle's captures/border/ (ttr01 and tcn01, 10 × 10 areas, 13 strokes of water each), 2026-12-09
    title: Aurora paints the area's outer corners and does not force the Border terrain back
---

# Fill Tiles: a proposal

A builder asks for a "fill area with tile" option, so that they do not
have to copy and paste ever bigger blocks of tiles.[^request] This
proposal adds **Fill Tiles**: the selected tiles (or the whole area)
take a terrain, a tile, a group, or a copied block repeated.

## What exists today

- **Shift + drag with a terrain brush** marks the rectangle of corners
  from where the drag began, and paints them all when you let go: one
  Undo step, with a preview.[^drag] The manual says so.[^manual] This
  is a fill of a dragged rectangle with a terrain. A drag from one corner
  of the area to the opposite one fills the whole area (a spot more
  than half a tile past the edge marks nothing).
- **Shift + drag with a Gallery tile** marks the rectangle of tiles and
  places the tile in each, one after the other (`TerrainDrag::marked`,
  `paint_corners`; read in the code, not run). The manual does not say this; it says only that a
  drag places the tile in each tile that the pointer passes.
- **Select Tiles + Ctrl+C/V** pastes a block once (`place_tiles`), with
  the copied tiles' lights.[^select] There is no Select All for tiles.
- **Aurora** paints one corner (four tiles) at a time, and has no fill
  (from the inventory; not driven on the oracle).[^inventory]

So the request is half met, and the builder did not find it. What is
missing: a fill of a selection that is not a rectangle, a fill of the
whole area without a long drag, and a repeated block.

## The sources, and one engine for each

| Source | Engine (exists) | Result |
| --- | --- | --- |
| **Terrain** (the brush in hand) | `Grid::paint` per corner, as the Shift + drag does | The tileset chooses a variant for each tile at random, and makes the transitions. "Random rotation or variant" is this. |
| **A tile** (Gallery picture, its turn) | `Grid::place_tiles` with a 1 × 1 block | Every tile is that tile. |
| **A group** (its turn) | `place_tiles` with the group as the block | Copies of the group side by side. |
| **The copied tiles** | `place_tiles` with the clipboard as the block | The block repeated, with its lights. |

A tile, a group, and the clipboard are one case: **a block repeated
over the target**, from the south-west corner of the target's bounding rectangle, in one
`place_tiles` call[^paint] (all copies `fixed`, then one settle of the tiles
around). No new propagation: `place_tiles` uses the same
`settle_around` as BR93's `set_heights`.[^heights] As for Paste, it
applies no primary rules and holds no corner outside: the ground
around follows to within a step.

**A block that does not repeat.** Two copies side by side fit only when
the block's east side matches its west side, and its north side its
south side (corner terrains, heights, crossers). A road tile does not.
`place_tiles` does not check this, because a pasted block has no copy
beside it. The fill checks it first (FI-4).

**A copy cut by the target's border.** Copies are cut where the target
ends: at the east and north sides of a rectangle, and on every side of
a selection that is not a rectangle. A group in the block that the cut would split is
left out whole, and its cells are matched like terrain (`None` in the
block), as a group's empty cells are now.

## The tileset's rules

- **The border of the target (FI-3).** A terrain fill paints every
  corner of the selected tiles. The selected tiles become the terrain,
  and the ring of tiles around them takes the transitions, as Shift +
  drag does now. The other choice paints only the inside corners: no
  tile outside changes, and the selection's own border tiles are the
  transitions (a selection one tile wide changes nothing). A block fill
  sets the cells of the target and fits the ring around it, as Paste.
- **Heights.** A terrain fill changes terrains, not heights (`paint`
  sets the terrain; a rule such as water beside grass can still lift a
  ring, as the brush does). A block fill puts every copy at one base
  height (FI-5): the copies keep their own steps above it, and the tiles
  around follow to within a step (`settle_around`). To make the target
  flat first, the builder uses Flatten Tiles.
- **Groups in the target, or across its border.** As every brush: kept,
  and their tiles left out of the fill and reported, unless **Allow
  editing tiles of groups and features** is on (`free_groups`), when
  they are replaced whole.
- **Refusals (FI-6).** Where no tile fits (a corner of the area's ring,
  a group), the fill takes what it can and reports the rest, as Shift +
  drag and Flatten Tiles (FL-2 B) do. `place_tiles` refuses a block
  whole over a group, so a block fill retries without the cells in the
  way, as `Grid::flatten` does.
- **The area's edge (FI-7).** The outer corners hold the tileset's
  `Border` terrain in a new area.[^notes] A whole-area fill can paint
  them, or keep them. Measured: on ttr01 every outer corner takes water
  or trees; on tcn01 (Border is `building`) 32 of the 128 outer corners
  refuse water.[^timing] Aurora does not force the ring (measured after
  the rulings; see What was built).

## Objects, lights, tile properties

- **Placed objects (FI-8).** A terrain fill does not move the ground,
  and objects stay, as for any brush. A block fill can move a tile's
  ground (the copies' heights). Paste and the brushes move no object;
  OB-1 C (an object moves with the ground under it) was ruled for
  Flatten Tiles and Keep connections only. No brush removes objects.
- **The tileset's doors** that the new tiles bring or take are added or
  removed, as for every tile command (`door_edits`).
- **Lights and properties.** A terrain, tile, or group fill gives fresh
  lights from the area's lighting scheme, and removes a replacement
  texture where the tile changes, as the brushes do. A clipboard fill
  keeps each copied tile's lights, loops, and replacement texture, as
  Paste does (`kept_edits`).

## Undo, time, preview

- **Undo:** one `Command` ("Fill Tiles with Water"), the tile edits, the
  doors, and any object edits in it.
- **Time:** a whole 32 × 32 terrain fill, corner by corner, is 1.3 to
  3.8 ms; one `place_tiles` of 1,024 tiles is 0.2 to 1.8 ms; the same
  tile placed tile by tile is 21 to 45 ms (release build).[^timing] The
  preview already works out the fill each time the marked tiles change
  and keeps it (`work_out_preview`), so no new cost.

## UI

- **Fill Selected Tiles with *Brush*** (FI-1): in the tile menu (a
  right-click on selected tiles) and in the Edit menu beside Tile
  Heights, enabled with tiles selected and a terrain, tile, or group
  brush in the palette. The item names the brush: "Fill Selected Tiles
  with Water".
- **Fill Selected Tiles with Copied Tiles**: the same places, enabled
  when the clipboard holds tiles of this tileset.
- **Select All Tiles** (FI-2): Ctrl+A in Select Tiles, and in the tile
  menu, for the whole area.
- **No window.** The fill acts at once; the hover of the menu item shows
  the preview (the tiles that change, the cells that refuse in red).
  Undo is one step.
- **Messages:** "Fill Tiles with Water: 96 tiles; 4 kept (a group)".
  Refused: "The copied block does not repeat: its east side does not
  match its west side". The refused cells flash, as now.
- **The manual** gains a short "Filling tiles" section, and says that
  Shift + drag fills a rectangle with a Gallery tile too.

## Tests

- **mg-tiles unit:** a block fill of a 1 × 1 uniform tile equals the
  tile-by-tile placement; a block that does not repeat is refused and
  names its side; a cut copy leaves a split group out; a group in the
  target is kept, the rest filled on a retry, and reported; one base
  height.
- **mg-corpus-tests (`tiles.rs`):** on every shipped tileset, a terrain
  fill of a 32 × 32 area leaves no seams (`mg_tiles::seams`), and a fill
  of the selection equals the Shift + drag of the same rectangle.
- **mg-ui `--test app`:** the menu items and when they are enabled,
  Select All Tiles, one Undo, lights kept for the clipboard and fresh
  for a terrain, the doors, the objects (FI-8), the messages; `fill_tiles.rs`.
- **Pictures:** before and after on ttr01 (water over grass, a 2 × 2
  block repeated) from `area_harness`; kept out of the repository.

## Rulings for the owner

**FI-1 Where the source comes from.** **A: the brush in hand in the
palette, and the clipboard (recommended: no new chooser; the palette
already gives the terrain, the tile and the group with its turn).** B: a
Fill window with its own list of terrains, tiles and groups.

**FI-2 The whole area.** **A: Select All Tiles (Ctrl+A in Select Tiles,
and the tile menu), then fill (recommended: one command for every
target).** B: a separate Fill Area command. C: neither; Shift + drag
from one corner of the area to the opposite one, as today.

**FI-3 The border of a terrain fill.** **A: every corner of the
selected tiles; the tiles around take the transitions (recommended: the
selected tiles all become the terrain, as Shift + drag does now).** B:
the inside corners only; no tile outside changes.

**FI-4 A block that does not repeat.** **A: refuse, and say which side
(recommended: no fill with broken seams).** B: place the copies, and
choose the seam tiles again to fit. C: place them as they are (Exact
Tile), seams left.

**FI-5 A block fill's height.** A: the base of the target's south-west
tile, as Paste. **B: the median of the target's base heights, as Flatten
Tiles (FL-1 B) (recommended: not set by one corner of the target).**

**FI-6 What cannot be filled.** A: refuse all and show it. **B: fill
what can, and report what is kept (recommended: as Shift + drag and
Flatten Tiles).**

**FI-7 The area's outer corners in a whole-area fill.** **A: painted as
any corner; where no tile fits they are kept and reported (recommended:
no special case, the tileset decides).** B: always kept (the tileset's
Border).

**FI-8 Placed objects over a block fill's tiles.** **A: they stay, as
for Paste and the brushes (recommended: a fill is a brush; Flatten
Tiles is there to move ground with its objects).** B: they move with the
ground under them, as OB-1 C. C: they are removed.

Answer line (the recommendations): `FI-1: A, FI-2: A, FI-3: A, FI-4: A, FI-5: B, FI-6: B, FI-7: A, FI-8: A`

## Rulings

The owner ruled on 2026-12-09: `FI-1: A, FI-2: A, FI-3: A, FI-4: A, FI-5: B, FI-6: B, FI-7: A, FI-8: A`
(every recommendation).

- **FI-1: A** (2026-12-09). The source is the brush chosen in the
  palette, or the copied tiles. No new chooser.
- **FI-2: A** (2026-12-09). Select All Tiles (Ctrl+A in Select Tiles,
  and the tile menu), then the fill.
- **FI-3: A** (2026-12-09). A terrain fill paints every corner of the
  selected tiles; the tiles around take the transitions.
- **FI-4: A** (2026-12-09). A block that does not repeat is refused, and
  the message names the sides.
- **FI-5: B** (2026-12-09). A block fill stands at the median of the
  selected tiles' base heights, by Flatten Tiles' own rule.
- **FI-6: B** (2026-12-09). Fill what can be filled, and report what is
  kept.
- **FI-7: A** (2026-12-09). The area's outer corners are painted as any
  other; where no tile fits, they are kept and reported.
- **FI-8: A** (2026-12-09). Objects stay where they are.

## What was built

As the rulings say: `Grid::fill_terrain` and `Grid::fill_block` in
mg-tiles (`paint/fill.rs`), `tile_fill.rs` in mg-ui, Edit › Fill
Selected Tiles and Edit › Fill Selected Tiles with Copied Tiles under
Tile Heights, the tile menu's rows in Select Tiles, and Select All Tiles
(Ctrl+A; a key that gives way where a builder gave Ctrl+A to another
area command). A block fill takes the median through
`Grid::flatten_height`, the one copy of FL-1 B. A terrain fill keeps the
tile of every cell whose corners and edges come back as they were.

One detail the proposal did not settle. Choosing a brush in the palette
puts Select Tiles down and clears the selection, and Select Tiles puts
the brush down. So "the brush in hand" is never there with tiles
selected. The fill takes **the terrain, tile, or group chosen last** in
the palette, kept after it is put down (`Palette::fill_brush`), of the
area's tileset, with the view's quarter turns for a tile or a group. The
order of work is: choose the brush, select the tiles, fill.

Time, measured in the corpus sweep (release build): every terrain and
one tile of each of the 33 shipped tilesets over a 10 × 10 area, 148
fills, in 0.15 s, with no new seams.

**Aurora and the Border, measured after the rulings.**[^aurora-border]
Aurora does not force the Border terrain on an area's outer ring. On
ttr01 (Border `Grass`) every outer corner painted with water took it,
the four area corners too, and later saves kept the water tiles. On
tcn01 (Border `building`) some outer corners took water (the middles
of the edges, and the corners next to the area corners), and the four
area corners and the corners next to them on the other side were
refused with a red cursor and no change. That matches FI-7 A: the
outer corners are painted where a tile fits and kept where none does.
The build stays as ruled. Not separated on the oracle: whether those
tcn01 refusals are "no tile fits" (as in Moonglow) or a rule of their
own.

[^request]: Requested by a builder (Discord), BR96
[^paint]: crates/mg-tiles/src/paint.rs
[^drag]: crates/mg-ui/src/terrain_mode.rs
[^select]: crates/mg-ui/src/tile_select.rs
[^manual]: manual/04-areas.md, Painting terrain
[^heights]: tile-heights-proposal.md
[^notes]: research/notes_tilesets.md
[^inventory]: parity/aurora-ui-inventory.md
[^timing]: A throwaway corpus test, 2026-12-09
[^aurora-border]: The Aurora oracle, captures/border/, 2026-12-09
