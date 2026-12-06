---
type: Proposal
title: 'The area toolbar: Lighting and Overlays consolidated'
description: The owner's request on 5.19.0 to recover room on the area header's wide row - Player's light into a Lighting dropdown, and the overlays an icon-only group like the Show toggles - with the header measured at 1280 to 3440 (what it holds, what it needs, what folds), the options for each choice with a recommendation, the room each saves (about 560 px of the 2063 px the wide row needs), what the kit and the tests must change, and eight questions for the owner's ruling.
tags: [proposal, ui, area-view, header, toolbar, overlays, lighting]
status: draft
generated: { by: claude-code/claude-opus-5-5, at: 2026-12-06T15:40:00Z }
stale_after: 2027-03-01T00:00:00Z
sources:
  - id: request
    resource: human:august (2026-12-06, on 5.19.0)
    title: "'Player's light' could be consolidated in a drop down for Lighting so to recover some toolbar space. Overlays could also be consolidated into an icon-only group similar to 'Show Creatures', 'Show Doors', etc."
  - id: header
    resource: crates/mg-ui/src/area_view/header.rs (header, pop_item, shadows_toggle, grid_toggle, walkmesh_toggle), crates/mg-ui/src/area_view.rs (held_menu), branch toolbar-consolidate (develop 8380ee2f0 and ff31a2e4b)
    title: The area header as built
  - id: kit
    resource: crates/mg-uikit/src/header.rs (EditorHeader, the folding steps, records), crates/mg-uikit/src/popover.rs (unfolded_parts, show_unfolded, folded_only, unfolded_only), crates/mg-uikit/src/button.rs (KitButton), crates/mg-uikit/src/shell.rs (Yields, WIDE_FROM 2560)
    title: The kit's header, popover, and button
  - id: measure
    resource: crates/mg-ui/tests/screens.rs area_header_toolbar_widths, run 2026-12-06 (Chapter1, map_m1q1a; target/test-output/screens-toolbar/widths.txt)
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
---

# The area toolbar: Lighting and Overlays consolidated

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

It does not build them. It measures the header, gives the options, and
asks eight questions (section 9).

## 2. What the measurement shows first

- **The wide row exists only in a window 2560 or wider.** The header
  unfolds its popovers by the window's width (`Yields::wide`,
  `WIDE_FROM`), not by the room in its row.[^kit] At 1920 and narrower
  the row is unchanged by this proposal (section 7).
- **At 2560 the Overlays are already folded.** With nothing selected,
  the row is 1872 px. The fully unfolded row needs 2063 px. Overlays
  unfold only from a window of 2752.[^measure]
- **A selection folds Lighting too.** With one object selected, the
  Right Dock takes two columns (741 px), and the row narrows by 401 px.
  At 2560 the row is then 1470 px, and Lighting and Overlays are both
  buttons. The row changes form when the builder clicks an object.
- **At 3440 the room left drops from 685 px to 284 px** when an object
  is selected.

The two consolidations save about 560 px of the 2063 px. After them,
the whole row unfolds at 2560 with nothing selected, and from 2593 with
a selection.

## 3. The header as measured

The test `area_header_toolbar_widths` in `crates/mg-ui/tests/screens.rs`
opens Chapter1's `map_m1q1a` in the full window, with the docks as each
width gives them.[^measure] "Row" is the header's width. "Needed" is
the row less the room left between the left and right groups (the
spacer). "Slack" is that room, less the 4 px gap.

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
a row of 2063 px or more (measured: window 2752).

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
to read on a phone. They are in
`target/test-output/screens-toolbar/` (not committed):

- `1920-right-dark.png`: the Words form.
- `2560-right-dark.png`: Lighting unfolded, Overlays a button.
- `2560-selected-right-dark.png`: Lighting and Overlays both buttons.
- `3440-right-dark.png` and `3440-right-light.png`: all unfolded.
- `*-row-dark.png`: the whole row at each width, at its own size.

An HTML mock of the before and after rows is
`target/test-output/screens-toolbar/area-toolbar-mock.html`.

## 4. Lighting: the dropdown

Today, in the wide row (a mock line is at most 60 characters):

```
[💡 Lighting][◐ Shadows ⌄][☁ Fog][👤 Player's light]
[⌂ Never ⌄][▦][♣][▢][☀][◎]
```

In the folded forms, Player's light is a row of the Lighting popover.
In the wide row the popover has no button, so a row that is only in
the popover (`folded_only`) is not reachable there. The kit drops such
rows when it unfolds (`Popover::unfolded_parts`).[^kit] A dropdown
must therefore be a new holder on the wide row.

### Options

- **A. An arrow joined to the Lighting switch (recommended).** A 16 px
  arrow segment after the switch, joined to it as the Show group's
  arrow is. A click hangs the rest of the Lighting popover: the rows
  that the row does not show. Those are Player's light, the three kinds
  of shadows, and Quality. Saves 97 px (593 to 496).
- **B. A, and Fade Geometry also in the dropdown, Fog an icon.** Fade
  Geometry (91 px) goes into the arrow's popover, and Fog loses its
  word. Saves 228 px (593 to 365). Fade Geometry is used often in
  interiors, so this costs a click there.
- **C. Player's light an icon toggle, no dropdown.** Drop its word.
  Saves 88 px. It is not what was asked.
- **D. A held or right-click menu on the switch.** The pattern of
  Shadows, Grid, and Walkmesh. Saves 114 px, but nothing on the row
  says the menu is there, and a click on the switch turns the lighting
  off.

After, with A:

```
[💡 Lighting|⌄][◐ Shadows ⌄][☁ Fog][⌂ Never ⌄]
[▦][♣][▢][☀][◎]
```

**What the arrow's popover holds (question 2).** With A, it holds the
rows that the row does not show. The other choice is the whole Lighting
popover, the same as the folded form shows. That repeats the rows that
are on the row beside it.

Day | Night stays where it is. It changes often, and it is not a row
of the Lighting popover.

## 5. Overlays: the icon group

Today, in the wide row:

```
[◈][▦ Grid ⌄][◰ Minimap][⫴ Alignment guides]
[⩚ Traps][△ Walkmesh ⌄][◎ Sound ranges]
```

After, with 3A, 4A, and 5A:

```
[◈|⌄] [▦|◰|⫴|⩚|△|◎]
```

The group is 180 px (master 22, arrow 16, a 4 px gap, six icons of 22
joined by 1 px seams). Today it is 643 px. It saves 463 px.

### 5.1 Members, icons, and order

All six overlays, in today's order: Grid, Minimap, Alignment guides,
Traps, Walkmesh, Sound ranges. Each icon is already in mg-uikit's drawn
set (`crates/mg-uikit/icons/icons.json`) and is drawn on the wide row
today. No new glyph is needed.[^header]

| Overlay | Icon (mg-uikit) | Settings |
|---|---|---|
| Show overlays (master) | `overlays` | none |
| Grid | `grid` | Subdivide |
| Minimap | `minimap` | none |
| Alignment guides | `align-guides` | none |
| Traps | `trap` | none |
| Walkmesh | `walkmesh` | Ground walkmesh, Object walkmeshes |
| Sound ranges | `sound-ranges` | none |

The arrow is the kit's chevron (`paint_chevron`), not an icon.

The other order (question 3, B) puts the aids to placing first and the
game's data second: Grid, Alignment guides, Minimap, then Walkmesh,
Traps, Sound ranges.

### 5.2 Tooltips

An icon alone shows its tooltip in place of its name (`KitButton`), so
each tooltip must say the name. The current tips do not: "Show the
area's map in a corner: click or drag on it to look there". The style
guide says a tooltip begins with what the control does, not with its
name.[^style] The header's icon toggles already break that rule on
purpose: "Together: turn several selected objects…" and "Night: show
the area at night (off: by day)". Question 6 asks which rule wins.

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
| Lighting arrow | More lighting: the player's light, shadows, and quality |

With 6B the tip begins with a verb and holds the name: "Show the grid
of tiles", "Show the area's minimap in a corner". The name is then not
the first word, and a builder who scans for it reads further.

The accessible names stay as they are ("Grid", "Minimap", "Show
overlays"). The two arrows are named "Lighting" and "Overlays", the
names of the popovers they open.

### 5.3 Settings of an overlay

Grid has Subdivide. Walkmesh has Ground walkmesh and Object walkmeshes.
Today each is a toggle with a chevron, and its menu opens when it is
held or right-clicked. A click on the chevron toggles the overlay. It
does not open the menu.[^header]

- **A. The group's arrow, and the held menus kept (recommended).** The
  arrow after the master switch hangs the rest of the Overlays popover:
  Subdivide and the two walkmesh rows. Grid and Walkmesh also keep
  their held and right-click menus, and their tooltips say so. Width:
  180 px. One arrow serves both, and it is the same part as Lighting's
  arrow (4A).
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

### 5.4 The master switch

- **A. First, joined to the arrow, set apart by a gap (recommended).**
  `[◈|⌄] [▦|◰|⫴|⩚|△|◎]`. The master is the Overlays icon, as it is
  on the wide row today. While it is off, the six toggles are drawn
  disabled and keep their state (the popover's rule today).
- **B. Only in the arrow's popover.** Saves 23 px. The one way to turn
  every overlay back on is then one click deeper.
- **C. Inside the joined group, first.** It reads as one more overlay.

## 6. Room recovered

Derived from the parts measured (section 3.1), not measured on a built
row. The kit's row need is 2063 px today.

| Change | Before | After | Saved |
|---|---|---|---|
| Lighting, 1A | 593 | 496 | 97 |
| Lighting, 1B | 593 | 365 | 228 |
| Overlays, 3A 4A 5A | 643 | 180 | 463 |
| Whole row, 1A 3A 4A 5A | 2063 | about 1503 | about 560 |

What that does at each wide window:

| Window | Selection | Row | Before | After (1A 3A 4A 5A) |
|---|---|---|---|---|
| 2560 | none | 1872 | Overlays folded, slack 367 | all unfolded, slack about 369 |
| 2560 | one | 1470 | Lighting, Overlays folded | Overlays folded, slack about 65 |
| 3000 | none | 2311 | all, slack 245 | all, slack about 808 |
| 3440 | none | 2751 | all, slack 685 | all, slack about 1248 |
| 3440 | one | 2350 | all, slack 284 | all, slack about 847 |

With a selection, everything unfolds from a window of about 2593
(today: 3153).

**What folds first (question 8).** At 2560 with a selection the row is
33 px short. The kit folds from the right group's end: Audio (saves
8 px), then Overlays. The overlay group folds back to its "Overlays ⌄"
button. The other choice folds Lighting first and keeps the overlay
icons, which are cheap and used while working.

## 7. Narrow widths

The Compact (editor under 990) and Words forms do not unfold, by the
Main board's design (`PopForm::Words`: "the Main board's row at 1600
keeps them as buttons whatever room it has").[^header]

- **A. Unchanged (recommended).** Player's light stays a row of the
  Lighting popover. The overlays stay rows of the Overlays popover.
- **B. The overlay group may unfold in the Words form where it fits.**
  It costs 98 px more than the button. It fits at 1920 (slack 334) but
  not at 1600 (slack 14). The row then changes form between 1600 and
  1920 too, which section 5.2 of the redesign does not have.

## 8. What the build changes

This section is for the build that follows a ruling. Nothing here is
built.

- **mg-uikit, `Popover`.** A wide-row arrow after the master switch
  (`Popover::unfolded_arrow` or similar), joined to the switch. It
  hangs the rows that the row does not show (the `folded_only` rows).
  It is named by the popover's name. A way to draw the unfolded check
  toggles as one joined group (`KitButton::joined` exists).
- **mg-ui, `header.rs`.** Player's light becomes `folded_only`. The
  overlays drop `unfolded_words(true)`. Grid and Walkmesh's wide-row
  parts become icon toggles, their held menus kept. The tooltips of
  section 5.2.
- **Tests.**[^tests]
  - `the_wide_row_unfolds_the_popovers_with_their_words` changes: the
    overlays are icon-wide, and Player's light is not on the row.
  - `open_area_tool` (`tests/app/common.rs`) opens a holder whose place
    is `Unfolded` by its arrow, so `area_tool` finds Player's light,
    Subdivide, and the walkmesh rows at 2560 and wider. `AREA_HOLDERS`
    keeps its rows.
  - `the_area_header_holds_every_control_from_420_to_1600` keeps its
    guarantee: every control is on the row, in More, or in a holder
    `area_tool` opens, at every width it sweeps.
  - `held_menus_have_rows_as_wide_as_the_menu` keeps Grid and Walkmesh.
    Its menus are as wide as their button, so on a 22 px icon they are
    as wide as their rows.
  - `area_header_toolbar_widths` gives the after numbers. Section 6
    becomes measured.
- **Documents.** The redesign's section 5.3 and the moves' "At 3440 by
  1440" say that Grid, Minimap, Walkmesh, and Sound Ranges carry their
  words. They change.[^redesign] The manual's areas chapter
  (`docs/manual/04-areas.md`) names Player's light.

Not in this proposal: Shadows keeps its words and its chevron, and its
held menu, as today.

## 9. Questions

1. **Lighting's dropdown.** A: an arrow joined to the Lighting switch.
   B: A, with Fade Geometry in the dropdown and Fog an icon. C: Player's
   light an icon toggle, no dropdown. D: a held or right-click menu on
   the switch. **Recommended: A.**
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
   end (the overlay group first). B: Lighting first, the overlay icons
   kept. **Recommended: A.**

Answer line (copy, change what differs):

```
Toolbar: 1A 2A 3A 4A 5A 6A 7A 8A
```

[^request]: The owner's request on 5.19.0, 2026-12-06.
[^measure]: `area_header_toolbar_widths`, run 2026-12-06; `widths.txt`.
[^kit]: `crates/mg-uikit/src/header.rs`, `popover.rs`, `shell.rs`.
[^header]: `crates/mg-ui/src/area_view/header.rs`.
[^style]: `docs/style-guide.md`, Tooltips.
[^tests]: `crates/mg-ui/tests/app/area_header.rs`, `common.rs`; how they reach the header's controls: the agdb note `area-header-m4-u3`.[^agdb-header]
[^agdb-header]: `.agdb/knowledge/area-header-m4-u3-how-tests-reach-its-controls-and-what-the.md`.
[^redesign]: `docs/ui-redesign-proposal.md` 5.3; `docs/ui-redesign-moves.md`.
