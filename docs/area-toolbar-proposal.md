---
type: Proposal
title: 'The area toolbar: Lighting and Overlays consolidated'
description: The owner's request on 5.19.0 to recover room on the area header's wide row - Player's light into a Lighting dropdown, and the overlays an icon-only group like the Show toggles - with the header measured at 1280 to 3440 (what it holds, what it needs, what folds), the options for each choice with a recommendation, the room each saves, what the kit and the tests must change, eight questions, and the owner's ruling of 2026-12-06 (every recommendation, 1A to 8A), built and measured - the wide row needs 1405 px in place of 2066 and is whole at 2560 with an object selected (65 px to spare).
tags: [proposal, ui, area-view, header, toolbar, overlays, lighting]
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-13T13:36:04Z }
stale_after: 2027-03-01T00:00:00Z
sources:
  - id: area-row
    resource: crates/mg-ui/src/area_view/header.rs
    title: Area header layout and controls
  - id: brush
    resource: crates/mg-ui/src/paint_mode.rs
    title: Paint mode and Brush controls
  - id: request
    resource: human:august (relayed by the orchestrating session, 2026-12-06)
    title: '''Player''s light'' could be consolidated in a drop down for Lighting so to recover some toolbar space. Overlays could also be consolidated into an icon-only group similar to ''Show Creatures'', ''Show Doors'', etc.'
  - id: header
    resource: crates/mg-ui/src/area_view/header.rs (header, pop_item, shadows_toggle, grid_toggle, walkmesh_toggle), crates/mg-ui/src/area_view.rs (held_menu), branch toolbar-consolidate (develop 8380ee2f0 and ff31a2e4b)
    title: The area header as built
  - id: kit
    resource: crates/mg-uikit/src/header.rs (EditorHeader, the folding steps, records), crates/mg-uikit/src/popover.rs (unfolded_parts, show_unfolded, folded_only, unfolded_only), crates/mg-uikit/src/button.rs (KitButton), crates/mg-uikit/src/shell.rs (Yields, WIDE_FROM 2560), crates/mg-uikit/icons/icons.json
    title: The kit's header, popover, button, and icon set
  - id: measure
    resource: crates/mg-ui/tests/screens.rs area_header_toolbar_widths, run 2026-12-06 (Chapter1, map_m1q1a, the Select tool; target/test-output/screens-toolbar/widths.txt)
    title: The header measured at nine window widths, and the least row on which each popover unfolds
  - id: tests
    resource: crates/mg-ui/tests/app/area_header.rs (the_area_header_holds_every_control_from_420_to_1600, the_wide_row_unfolds_the_popovers_with_their_words, held_menus_have_rows_as_wide_as_the_menu), crates/mg-ui/tests/app/common.rs (AREA_HOLDERS, open_area_tool)
    title: The tests that pin every control of the header
  - id: redesign
    resource: docs/ui-redesign-proposal.md sections 5.2, 5.3, 7, 8.1, and 9.1; docs/ui-redesign-moves.md (Area Editor, At 3440 by 1440)
    title: The UI redesign's header, its yields, and its wide row
  - id: agdb-header
    resource: .agdb/knowledge/area-header-m4-u3-how-tests-reach-its-controls-and-what-the.md
    title: 'Area header (M4 U3): how tests reach its controls'
  - id: style
    resource: docs/style-guide.md
    title: Interface text style guide
  - id: ruling
    resource: human:august (relayed by the orchestrating session, 2026-12-06)
    title: 'Toolbar: 1A 2A 3A 4A 5A 6A 7A 8A'
  - id: measure-after
    resource: crates/mg-ui/tests/screens.rs area_header_toolbar_widths and area_header_arrows, run 2026-12-06 on the built change (branch toolbar-consolidate; target/toolbar-after/)
    title: The header measured again after the build, at the same nine window widths
---

# The area toolbar: Lighting and Overlays consolidated

> **December 13, 2026 · BR106, option A.** The [area header](manual/04-areas.md#the-header)
> still uses one row. Pane width now determines the view controls for
> every tool. The snap steps stay visible before Show gains shortcuts.
> Lighting, Shadows, Overlays and Walkmesh have separate switches and
> settings arrows wherever they appear on the row. Scene starts with
> Fade Geometry and holds the drawing options. The previous automatic
> unfolding rules and width measurements below describe the earlier
> design. The independent Walkmesh choice and remembered shadow kinds
> from BR91 still apply.


## 1. The request

The owner asked, on 5.19.0:[^request]

> "Player's light" could be consolidated in a drop down for Lighting so
> to recover some toolbar space. Overlays could also be consolidated into
> an icon-only group similar to "Show Creatures", "Show Doors", etc.

This document reads the request as three changes:

1. Player's light leaves the row and goes into a Lighting dropdown.
2. The overlays become a group of icon toggles, as the Show group is.
3. An overlay with settings (Grid's Subdivide, Walkmesh's two kinds)
   keeps them.

It measures the header, gives the options, and asks eight questions
(section 9). The owner chose every recommendation, and the change is
built: section 10 has the ruling and the measured numbers after it.

## 2. What the measurement shows first

- **The wide row exists only in a window 2560 or wider.** The header
  unfolds its popovers by the window's width (`Yields::wide`,
  `WIDE_FROM`), not by the room in its row.[^kit] At 1920 and narrower
  this proposal changes nothing (section 7).
- **At 2560 the Overlays are already folded.** With nothing selected,
  the row is 1872 px. The fully unfolded row needs 2063 px. Overlays
  unfold only from a window of 2752.[^measure]
- **A selection folds Lighting too.** With one object selected, the
  Right Dock takes two columns (741 px), and the row narrows by 401 px.
  At 2560 the row is then 1470 px, and Lighting and Overlays are both
  buttons. The row changes form when the builder clicks an object.
- **At 3440 the room left drops from 685 px to 284 px** when an object
  is selected.

The recommended set (section 9) saves about 655 px. The whole row then
unfolds at 2560, with or without a selection, so it no longer changes
form when the builder clicks an object.

## 3. The header as measured

The test `area_header_toolbar_widths` in `crates/mg-ui/tests/screens.rs`
opens Chapter1's `map_m1q1a` in the full window, with the docks as each
width gives them.[^measure] "Row" is the header's width. "Needed" is
the row less the room left between the left and right groups (the
spacer). "Slack" is that room, less the 4 px gap.

The measurement is of the Select tool's header. While Paint or Select
Tiles is the tool in hand, their options take the left group, and the
left group's width differs. The right group, which this proposal
changes, is the same with every tool.

| Window | Selection | Form | Row | Needed | Slack | Folded |
|---|---|---|---|---|---|---|
| 1280 | none | Compact | 947 | 587 | 360 | all (icons) |
| 1600 | none | Words | 992 | 978 | 14 | all (words) |
| 1920 | none | Words | 1312 | 978 | 334 | all (words) |
| 2560 | none | Unfolds | 1872 | 1505 | 367 | Overlays |
| 2560 | one | Unfolds | 1470 | 986 | 484 | Lighting, Overlays |
| 3000 | none | Unfolds | 2311 | 2066 | 245 | none |
| 3440 | none | Unfolds | 2751 | 2066 | 685 | none |
| 3440 | one | Unfolds | 2350 | 2066 | 284 | none |

The row is the window less 689 px with nothing selected, and less
1090 px with a selection (from 2560). The kit unfolds every popover on
a row of 2063 px or more (measured: window 2752). The 3 px between
2063 and 2066 is rounding in the parts' rectangles. This document uses
2063 as the base.

More holds To Scratch at every width (and Save as Prefab… with two or
more selected). Nothing else goes into More from 1280 to 3440.

### 3.1 The parts of the wide row (px)

| Popover | Unfolded | As a button | Parts |
|---|---|---|---|
| Lighting | 593 | 80 | switch 84, Shadows 104, Fog 58, Player's light 110, Fade Geometry 91, five icons 22 each |
| Overlays | 643 | 82 | switch 22, Grid 77, Minimap 87, Alignment guides 138, Traps 68, Walkmesh 112, Sound ranges 115 |
| Audio | 74 | 66 | three icons 22 each |

Parts are 4 px apart. Day | Night is 86 px, Area Properties 107 px,
More 22 px. The left group (Show, Snap, Turn, Together, Onto Objects)
is 484 px at every width from 1600.

### 3.2 Pictures (before)

Each picture is the header row, cropped. The `right` pictures are the
right group at twice the size, cut into pieces of 560 px and stacked,
to read on a phone. The test writes them to
`target/test-output/screens-toolbar/` (not committed):

- `1920-right-dark.png`: the Words form.
- `2560-right-dark.png`: Lighting unfolded, Overlays a button.
- `2560-selected-right-dark.png`: Lighting and Overlays both buttons.
- `3440-right-dark.png` and `3440-right-light.png`: all unfolded.
- `*-row-dark.png`: the whole row at each width, at its own size.

Copies, with `widths.txt` and an HTML mock of the before and after rows
(`area-toolbar-mock.html`), are in `target/toolbar-proposal/`, which no
test run empties.

## 4. Lighting: the dropdown (question 1)

The mocks use letters for icons. Legend: L Lighting (a bulb), S
Shadows, F Fog, P Player's light, a Animations, g Grass, b Tile border,
k Sky, h Shaders, `v` a chevron, `|` a 1 px seam between joined parts.

Today, in the wide row:

```
[L Lighting][S Shadows v][F Fog][P Player's light]
[Fade: Never v][a][g][b][k][h]
```

In the folded forms, Player's light is a row of the Lighting popover.
In the wide row the popover has no button, so a row that is only in
the popover (`folded_only`) is not reachable there. The kit drops such
rows when it unfolds (`Popover::unfolded_parts`).[^kit] A dropdown
must therefore be a new holder on the wide row.

### Options

The last column says whether the whole row still unfolds at 2560 with
an object selected (a row of 1470 px), with the overlays as in section
5 (180 px).

| Option | Lighting | Row needs | Whole at 2560, selected |
|---|---|---|---|
| A | 401 | about 1408 | yes, 62 px spare |
| B | 496 | about 1503 | no, 33 px short |
| C | 365 | about 1372 | yes, 98 px spare |
| D | 505 | about 1512 | no |
| E | 479 | about 1486 | no |

- **A. An arrow on the switch; Player's light and Fade Geometry in it
  (recommended).** A 16 px arrow segment after the Lighting switch,
  joined to it as the Show group's arrow is. A click hangs the rest of
  the Lighting popover: Player's light, Fade Geometry, the three kinds
  of shadows, and Quality. Saves 192 px (593 to 401). It is the one
  option that keeps the row whole at 2560 with a selection, while Fog
  keeps its word. Fade Geometry then costs a click, and its value is
  not on the row.
- **B. An arrow on the switch; Player's light alone in it.** Exactly
  what was asked. Saves 97 px (593 to 496). At 2560 with a selection
  the overlay group folds back to its button (question 8).
- **C. A, and Fog an icon.** Saves 228 px (593 to 365).
- **D. Player's light an icon toggle, no dropdown.** Drop its word.
  Saves 88 px. It is not what was asked.
- **E. A held or right-click menu on the switch.** The pattern of
  Shadows, Grid, and Walkmesh. Saves 114 px, but nothing on the row
  says the menu is there, and a click on the switch turns the lighting
  off.

After, with A:

```
[L Lighting|v][S Shadows v][F Fog][a][g][b][k][h]
```

After, with B:

```
[L Lighting|v][S Shadows v][F Fog][Fade: Never v]
[a][g][b][k][h]
```

**The switch hidden.** The header's right-click menu can hide the
Lighting switch (`hidden_area_tools`, "Lighting"). Then the arrow
stands alone as an icon button with a chevron (`[L v]`, 36 px, the
compact header's popover button), so the dropdown is still reachable.

**What the arrow's popover holds (question 2).** It holds the rows that
the row does not show. The other choice is the whole Lighting popover,
the same as the folded form shows. That repeats the rows that are on
the row beside it.

Day | Night stays where it is. It changes often, and it is not a row
of the Lighting popover.

## 5. Overlays: the icon group

Legend: O Show overlays (the master switch), G Grid, M Minimap, A
Alignment guides, T Traps, W Walkmesh, R Sound ranges.

Today, in the wide row:

```
[O][G Grid v][M Minimap][A Alignment guides]
[T Traps][W Walkmesh v][R Sound ranges]
```

After, with 3A, 4A, and 5A:

```
[O|v] [G|M|A|T|W|R]
```

The group is 180 px (master 22, arrow 16, a 4 px gap, six icons of 22
joined by 1 px seams). Today it is 643 px. It saves 463 px.

### 5.1 Members, icons, and order (question 3)

All six overlays, in today's order: Grid, Minimap, Alignment guides,
Traps, Walkmesh, Sound ranges. Each icon is already in mg-uikit's drawn
set (`crates/mg-uikit/icons/icons.json`, checked) and is drawn on the
wide row today. No new glyph is needed.[^kit]

| Overlay | Icon (icons.json) | Settings |
|---|---|---|
| Show overlays (master) | `overlays` | none |
| Grid | `grid` | Subdivide |
| Minimap | `minimap` | none |
| Alignment guides | `align-guides` | none |
| Traps | `trap` | none |
| Walkmesh | `walkmesh` | Ground walkmesh, Object walkmeshes |
| Sound ranges | `sound-ranges` | none |

The arrow is the kit's chevron (`paint_chevron`), not an icon.

The other order (3B) puts the aids to placing first and the game's
data second: Grid, Alignment guides, Minimap, then Walkmesh, Traps,
Sound ranges.

### 5.2 Tooltips (question 6)

An icon alone shows its tooltip in place of its name (`KitButton`), so
each tooltip must say the name. The current tips do not: "Show the
area's map in a corner: click or drag on it to look there". The style
guide says a tooltip begins with what the control does, not with its
name.[^style] The header's icon toggles already break that rule on
purpose: "Together: turn several selected objects…" and "Night: show
the area at night (off: by day)".

With 6A (the header's form, "Name: what it does"):

| Control | Tooltip |
|---|---|
| Show overlays | Overlays: show or hide every overlay at once |
| Overlays arrow | Overlay settings: grid squares and which walkmeshes |
| Grid | Grid: show the tile grid. Hold or right-click to subdivide it. |
| Minimap | Minimap: the area's map in a corner. Click it to look there. |
| Alignment guides | Alignment guides: show where a moved object lines up |
| Traps | Traps: outline trapped doors and placeables in red |
| Walkmesh | Walkmesh: show the walkmeshes chosen last. Hold or right-click to choose. |
| Sound ranges | Sound ranges: show each placed sound's circles |
| Lighting arrow (1A) | More lighting: the player's light, fade geometry, and shadows |

With 6B the tip begins with a verb and holds the name: "Show the grid
of tiles", "Show the area's minimap in a corner". The name is then not
the first word, and a builder who scans for it reads further.

The accessible names stay as they are ("Grid", "Minimap", "Show
overlays"). The two arrows are named "Lighting" and "Overlays", the
names of the popovers they open.

### 5.3 Settings of an overlay (question 4)

Grid has Subdivide. Walkmesh has Ground walkmesh and Object walkmeshes.
Today each is a toggle with a chevron, and its menu opens when it is
held or right-clicked. A click on the chevron toggles the overlay. It
does not open the menu.[^header]

- **A. The group's arrow, and the held menus kept (recommended).** The
  arrow after the master switch hangs the rest of the Overlays popover:
  Subdivide and the two walkmesh rows. Grid and Walkmesh also keep
  their held and right-click menus, and their tooltips say so. Width:
  180 px. One arrow serves both, and it is the same kit part as
  Lighting's arrow (question 1).
- **B. A split arrow on Grid and Walkmesh.** Each gets its own 16 px
  arrow segment. A click on the arrow opens its menu. Width: 197 px.
  Easy to find, but two more segments in a group of icons.
- **C. Icon and chevron in one button.** Grid and Walkmesh are 36 px
  (an icon, a chevron), as the compact header's popover buttons. Hold
  or right-click opens the menu, as today. Width: 191 px. The chevron
  looks like it opens on a click, and it does not.

A small corner mark (a 3 px triangle at the bottom right of Grid and
Walkmesh) can go with A, at no width. This proposal does not recommend
it: the arrow already shows that settings exist.

### 5.4 The master switch (question 5)

- **A. First, joined to the arrow, set apart by a gap (recommended).**
  `[O|v] [G|M|A|T|W|R]`. The master is the Overlays icon, as it is on
  the wide row today. While it is off, the six toggles are drawn
  disabled and keep their state (the popover's rule today).
- **B. Only in the arrow's popover.** Saves 23 px. The one way to turn
  every overlay back on is then one click deeper.
- **C. Inside the joined group, first.** It reads as one more overlay.

The master switch cannot be hidden today: the Overlays item stays on
the header while it is off, as the one way back.

## 6. Room recovered

Derived from the parts measured (section 3.1), not measured on a built
row. The base is the kit's 2063 px. "After" slack is the measured slack
plus the saving.

| Change | Before | After | Saved |
|---|---|---|---|
| Lighting, 1A | 593 | 401 | 192 |
| Lighting, 1B | 593 | 496 | 97 |
| Lighting, 1C | 593 | 365 | 228 |
| Overlays, 3A 4A 5A | 643 | 180 | 463 |
| Whole row, 1A 3A 4A 5A | 2063 | about 1408 | about 655 |
| Whole row, 1B 3A 4A 5A | 2063 | about 1503 | about 560 |

What that does at each wide window:

| Window | Selection | Row | Before | After, 1A | After, 1B |
|---|---|---|---|---|---|
| 2560 | none | 1872 | Overlays folded, slack 367 | all, slack about 464 | all, slack about 369 |
| 2560 | one | 1470 | Lighting, Overlays folded | all, slack about 62 | Overlays folded, slack about 65 |
| 3000 | none | 2311 | all, slack 245 | all, slack about 900 | all, slack about 805 |
| 3440 | none | 2751 | all, slack 685 | all, slack about 1340 | all, slack about 1245 |
| 3440 | one | 2350 | all, slack 284 | all, slack about 939 | all, slack about 844 |

With a selection, everything unfolds from a window of about 2498 with
1A (that is, at every wide width), about 2593 with 1B, and 3153 today.

### 6.1 What folds first (question 8)

When the wide row is short, the kit folds from the right group's end:
Audio (saves 8 px), then the overlay group (98 px), then Lighting. With
1A this happens only when the builder drags a dock wider than its first
width. With 1B it happens at 2560 with a selection.

- **A. As now, from the right end (recommended).** The kit's rule for
  every editor's header. No new code.
- **B. Lighting first, the overlay icons kept.** The overlay icons are
  cheap and used while working, but this needs a per-item order in the
  kit's folding steps.

## 7. Narrow widths (question 7)

The Compact (editor under 990) and Words forms do not unfold, by the
Main board's design (`PopForm::Words`: "the Main board's row at 1600
keeps them as buttons whatever room it has").[^header]

- **A. Unchanged (recommended).** Player's light (and, with 1A, Fade
  Geometry) stays a row of the Lighting popover. The overlays stay rows
  of the Overlays popover.
- **B. The overlay group may unfold in the Words form where it fits.**
  It costs 98 px more than the button. It fits at 1920 (slack 334) but
  not at 1600 (slack 14). The row then changes form between 1600 and
  1920 too, which section 5.2 of the redesign does not have.

## 8. What the build changes

This section was written for the build that follows a ruling. It is
built (section 10).

- **mg-uikit, `Popover`.** A wide-row arrow after the master switch
  (`Popover::unfolded_arrow` or similar), joined to the switch, or an
  icon button with a chevron where the switch is hidden. It hangs the
  rows that the row does not show (the `folded_only` rows). It is named
  by the popover's name. A way to draw the unfolded check toggles as
  one joined group (`KitButton::joined` exists).
- **mg-ui, `header.rs`.** Player's light (and Fade Geometry, 1A)
  becomes `folded_only`. The overlays drop `unfolded_words(true)`. Grid
  and Walkmesh's wide-row parts become icon toggles, their held menus
  kept. The tooltips of section 5.2.
- **Tests.**[^tests]
  - `the_wide_row_unfolds_the_popovers_with_their_words` changes: the
    overlays are icon-wide, and Player's light is not on the row.
  - `open_area_tool` (`tests/app/common.rs`) opens a holder whose place
    is `Unfolded` by its arrow, so `area_tool` finds Player's light,
    Subdivide, and the walkmesh rows at 2560 and wider. `AREA_HOLDERS`
    keeps its rows.
  - `the_area_header_holds_every_control_from_420_to_1600` must keep its
    guarantee: every control is on the row, in More, or in a holder
    `area_tool` opens, at every width it sweeps. The build checks this
    for the rows that become `folded_only`.
  - `held_menus_have_rows_as_wide_as_the_menu` keeps Grid and Walkmesh.
    Its menus are as wide as their button, so on a 22 px icon they are
    as wide as their rows.
  - `area_header_toolbar_widths` gives the after numbers. Section 6
    becomes measured.
- **Documents.** The redesign's section 5.3 and the moves' "At 3440 by
  1440" say that Grid, Minimap, Walkmesh, and Sound Ranges carry their
  words and Fade Geometry is a combo on the row. They change.[^redesign]
  The manual's areas chapter (`docs/manual/04-areas.md`) names Player's
  light.

Not in this proposal: Shadows keeps its words and its chevron, and its
held menu, as today.

## 9. Questions

1. **Lighting's dropdown.** A: an arrow on the switch, with Player's
   light and Fade Geometry in it (the row stays whole at 2560 with a
   selection). B: an arrow, Player's light alone. C: A, and Fog an icon.
   D: Player's light an icon toggle. E: a held menu on the switch.
   **Recommended: A.**
2. **What an arrow's popover holds.** A: the rows that the row does not
   show. B: the whole popover, rows on the row included.
   **Recommended: A.**
3. **The overlay icons' order.** A: today's (Grid, Minimap, Alignment
   guides, Traps, Walkmesh, Sound ranges). B: aids first (Grid,
   Alignment guides, Minimap), then the game's data (Walkmesh, Traps,
   Sound ranges). **Recommended: A.**
4. **An overlay's settings.** A: the group's arrow, and the held menus
   kept. B: a split arrow on Grid and Walkmesh. C: an icon and chevron
   in one button, held as today. **Recommended: A.**
5. **The master switch.** A: first, joined to the arrow, set apart from
   the six by a gap. B: only in the arrow's popover. C: first inside the
   joined group. **Recommended: A.**
6. **Icon tooltips.** A: "Name: what it does", as Together and Night,
   and the style guide notes the exception for icons alone. B: begin
   with a verb, the name inside the sentence. **Recommended: A.**
7. **Narrow widths.** A: Compact and Words unchanged. B: the overlay
   group may unfold in the Words form where it fits (1920, not 1600).
   **Recommended: A.**
8. **What folds first on a short wide row.** A: as now, from the right
   end (the overlay group before Lighting). B: Lighting first, the
   overlay icons kept. **Recommended: A** (with 1A it applies only to
   docks dragged wider).

Answer line (copy, change what differs):

```
Toolbar: 1A 2A 3A 4A 5A 6A 7A 8A
```

## 10. The owner's ruling (2026-12-06)

The owner answered:[^ruling]

```
Toolbar: 1A 2A 3A 4A 5A 6A 7A 8A
```

Every recommendation. The change is built on the branch
`toolbar-consolidate`.

### 10.1 What was built

- **Lighting (1A, 2A).** An arrow of 16 px is joined to the Lighting
  switch by a 1 px seam: `[L Lighting|v]`. It hangs the rows that the
  row does not show, under the popover's title: the three kinds of
  shadows and Quality, then Player's light and Fade Geometry (the order
  of the folded popover). Player's light and Fade Geometry left the row.
  The kinds of shadows are in the arrow as option A said, beside the
  Shadows toggle's held menu.
- **Overlays (3A, 4A, 5A).** The master switch, the arrow joined to it,
  a gap of 4 px, then the six overlays in today's order as one joined
  group of icons: `[O|v] [G|M|A|T|W|R]`. The arrow hangs Subdivide,
  Ground walkmesh, and Object walkmeshes, grayed while the switch is off.
  Grid and Walkmesh keep their held and right-click menus, now on 22 px
  icons with no chevron.
- **Tooltips (6A).** The icons alone say "Name: what it does", with the
  texts of section 5.2. The Lighting icons (Animations, Grass, Tile
  border, Sky, Shaders) and the three Audio icons of the wide row have
  the same form. The rows of the folded popovers keep their tips. The
  style guide has the rule for an icon alone.
- **Narrow widths (7A) and folding (8A).** Unchanged: Compact and Words
  keep their popovers as they were, and a short wide row folds from the
  right end.
- **The switch hidden.** The arrow alone is the title's icon and a
  chevron (36 px). Where every row an arrow would hang is hidden, there
  is no arrow.
- **The kit.** `Popover::unfolded_arrow`, `Popover::join_unfolded`,
  `Popover::unfolded_only_joined` (a part of the caller's that joins the
  group, told its corners by `JoinedAt`), `Popover::switch_tip`,
  `PopCheck::unfolded_tip`, `Popover::show_unfolded_with_arrow` (the
  editor header opens the arrow as its own popover: named as the
  popover, opened by the keyboard, closed by Escape, one open at a
  time), and `popover::arrow_segment`.

### 10.2 Measured after

The same test and the same cases as section 3 (`area_header_toolbar_widths`):[^measure-after]

| Window | Selection | Form | Row | Needed | Slack | Folded |
|---|---|---|---|---|---|---|
| 1280 | none | Compact | 947 | 587 | 360 | all (icons) |
| 1600 | none | Words | 992 | 978 | 14 | all (words) |
| 1920 | none | Words | 1312 | 978 | 334 | all (words) |
| 2560 | none | Unfolds | 1872 | 1405 | 467 | none |
| 2560 | one | Unfolds | 1470 | 1405 | 65 | none |
| 3000 | none | Unfolds | 2311 | 1405 | 906 | none |
| 3440 | none | Unfolds | 2751 | 1405 | 1346 | none |
| 3440 | one | Unfolds | 2350 | 1405 | 945 | none |

Section 6 in measured numbers:

| Change | Before | Estimated | Measured | Saved |
|---|---|---|---|---|
| Lighting | 593 | 401 | 401 | 192 |
| Overlays | 643 | 180 | 180 | 463 |
| Whole row (needed) | 2066 | about 1408 | 1405 | 661 |

- The wide row is whole at every wide window, with or without a
  selection. With a selection it would unfold from a window of 2495,
  under the 2560 where the wide row begins. The row no longer changes
  form when the builder clicks an object.
- From 1280 to 1920 nothing changed, as 7A says.
- In `widths.txt`, the line named Lighting (and Overlays) is now the
  arrow, 16 px, named as its popover.

The pictures after are in `target/toolbar-after/`, with the same names
as the pictures before in `target/toolbar-proposal/`, and the two
arrows open, dark and light (`lighting-arrow-*.png`,
`overlays-arrow-*.png`).

### 10.3 Tests

- `area_header.rs`: `the_wide_row_unfolds_the_popovers_and_joins_the_overlays`
  (the words, the icons, each arrow joined by 1 px, the six joined in
  order 4 px after the arrow, Player's light and Fade Geometry not on the
  row), `the_wide_row_s_arrows_hang_what_the_row_does_not_show`,
  `the_wide_row_s_arrows_open_by_the_keyboard`,
  `each_overlay_icon_toggles_and_names_itself_in_its_tip`,
  `grid_and_walkmesh_held_menus_change_their_settings` (a right click and
  a hold), `the_wide_row_stays_whole_at_2560_with_and_without_a_selection`,
  `the_lighting_arrow_alone_and_gone`, `an_arrow_open_as_the_row_folds`;
  the sweep `the_area_header_holds_every_control_from_420_to_1600` finds
  every popover control at every width it tries, 2560 with a selection
  too.
- `common.rs`: `open_area_tool` opens an unfolded Lighting or Overlays by
  its arrow; `header_holds` checks an unfolded popover's parts beside its
  arrow.
- mg-uikit's `header_arrow.rs`: the arrow's rows, the keyboard, the
  rows following the switch, no arrow where none is asked or it would
  hang nothing, the arrow alone, the joined icons, and a popover unfolded
  by itself.

[^request]: The owner's request on 5.19.0, relayed by the orchestrating session.
[^measure]: `area_header_toolbar_widths`, run 2026-12-06; `widths.txt`.
[^kit]: `crates/mg-uikit/src/header.rs`, `popover.rs`, `shell.rs`, `icons/icons.json`.
[^header]: `crates/mg-ui/src/area_view/header.rs`.
[^style]: `docs/style-guide.md`, Tooltips.
[^tests]: `crates/mg-ui/tests/app/area_header.rs`, `common.rs`; how they reach the header's controls: the agdb note `area-header-m4-u3`.[^agdb-header]
[^agdb-header]: `.agdb/knowledge/area-header-m4-u3-how-tests-reach-its-controls-and-what-the.md`.
[^redesign]: `docs/ui-redesign-proposal.md` 5.3; `docs/ui-redesign-moves.md`.
[^ruling]: The owner's ruling, relayed by the orchestrating session, 2026-12-06.
[^measure-after]: `area_header_toolbar_widths` and `area_header_arrows`, run 2026-12-06 on the built change; `target/toolbar-after/widths.txt`.
