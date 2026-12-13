---
type: Proposal
title: 'The area view toolbar: one model for new and returning builders'
description: A proposal, now built (the owner ruled TB-1 to TB-8 all A on 2026-12-08; section 11 records the details the build chose, and the request BR91 that gave Walkmesh its own button again and Shadows a split button as Lighting's), to rework the area view's toolbar (the tool shelf, the header, the compass, and the list that hides controls) in the spirit of the context menu model - each place holds one kind of thing, each control has one name, a right-click on a control is that control's menu, and properties come last - with what a new builder and a returning Aurora builder meet today, the row at each width, the names and tooltips to change, and eight rulings for the owner (TB-1 to TB-8), each with a recommendation.
tags: [proposal, ui, area-view, header, toolbar, tool-shelf, compass, discoverability]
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
    resource: human:august (relayed by the orchestrating session, 2026-12-08)
    title: '"rework the list items for all Moonglow Toolset context menus for consistency and consolidation, and propose a similar reworked design for the area view toolbar, to improve the UI/UX for new and returning users"'
  - id: header
    resource: crates/mg-ui/src/area_view/header.rs, crates/mg-ui/src/area_view/tools.rs, crates/mg-ui/src/area_view/bar.rs, crates/mg-ui/src/area_view.rs (toolbar_menu, held_menu), crates/mg-ui/src/icons.rs (AREA_TOOLS), crates/mg-ui/src/keys.rs, at Moonglow 5.21.2 (6447b667b)
    title: The area header, the tool shelf, the compass, the Status Bar's hints, and the hide list as built
  - id: consolidated
    resource: area-toolbar-proposal.md
    title: 'The area toolbar: Lighting and Overlays consolidated (the owner''s ruling of 2026-12-06, 1A to 8A, and the header measured)'
  - id: menus
    resource: context-menus-proposal.md
    title: 'Context menus: one model (the groups, their order, and the rulings CM-1 to CM-9)'
  - id: aurora
    resource: parity/aurora-ui-inventory.md
    title: 'Aurora''s interface, section 1: the five toolbars of the main frame (File, Display, Selection Mode, Object Filters, Preview)'
  - id: manual
    resource: manual/04-areas.md, manual/14-coming-from-aurora.md
    title: The manual on the header, the tool shelf, and the compass, and what it tells a builder who comes from Aurora
  - id: style
    resource: style-guide.md
    title: Interface text style guide (capitalization, tooltips, the rule for an icon alone)
---

# The area view toolbar: one model for new and returning builders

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

The owner asked for the context menus to be reworked "for consistency
and consolidation", and for "a similar reworked design for the area view
toolbar, to improve the UI/UX for new and returning users".[^request]

The context menus are reworked on the branch `ui-context-menus`
([the model](context-menus-proposal.md)).[^menus] This document is the
second part. It is a proposal: nothing here is built. Section 9 lists
eight rulings, each with a recommendation.

It does not reopen the ruling of 2026-12-06 on Lighting and
Overlays.[^consolidated] The arrows, the icon group, the held menus,
the tooltips of the form "Name: what it does", and the widths at which
the header changes form all stay.

## 2. What is there now

"The toolbar" is five places around the 3D view.[^header]

| Place | What it holds | Controls |
|---|---|---|
| The **tool shelf**, left of the view | The tool in hand: Select Objects, Select Tiles (F10), Paint (B), Ruler (M), and Terrain | 5 |
| The **header's left group** | With Select Objects: the ten Show toggles with All and None, then Snap, Turn, Together, and Onto Objects. With Paint: the brush's settings. With Select Tiles: the tile commands | 17, 4, or 9 |
| The **header's right group** | Day and Night, then Lighting, Overlays, and Audio, then Area Properties and More | 22, and More |
| The **compass**, top right of the view | Reorient Camera (Ctrl+Alt+R) and Go to Start Location | 2 |
| The **Status Bar** | What the keys and the mouse do in the view now | hints |

A right-click on the header opens a list of 43 names with check marks:
the controls it can hide. The same list is in Tools > Options > Area >
Header.

The header has three forms. Compact is a header row under 990 points.
Words is from 990 points. Wide is a window from 2560 points, where the
popovers unfold into the row. The wide row needs 1405 px. At a window
of 1600 the Words row has 14 px to spare.[^consolidated]

## 3. What a builder meets

### 3.1 A new builder

1. **The left group is two things.** The manual says the left group is
   "what you do: which objects show, and how they are placed". Which
   objects show is a setting of the view. It sits beside the settings
   of the tool.
2. **Show leaves the row with the tool.** With Paint or Select Tiles in
   hand, the Show toggles go into More. A builder who hid the creatures
   and then took Paint cannot see why there are no creatures.
3. **Nothing says whose settings the left group shows.** The group
   changes when the tool changes, with no name on it. With the Ruler or
   Terrain in hand it keeps Snap, Turn, Together, and Onto Objects, the
   settings of another tool.
4. **A control has several names.** The switch of the placed sounds is
   "Sounds" on its row, "Play Sounds" to a screen reader and in the
   list, and "Sounds" in the stored list, beside "Show Sounds" (the
   kind toggle). "Turn" is a snap toggle, an angle list, and two keys.
   "Show All" is a command of the Show group and also the button that
   brings back every hidden control. Section 5 has the whole list.
5. **Icons alone do not say their names.** The five tools of the shelf
   are icons alone, and no tooltip of theirs begins with the name. The
   same is true of Snap, Turn, Show Start, and the three compact
   popover icons. Fog and More have no tooltip at all.
6. **The right-click has a hidden exception.** A right-click on the
   header opens the hide list, except on Shadows, Grid, and Walkmesh in
   the wide row, where it opens that control's settings. Only the
   manual says so.
7. **The hide list is in another order, with other names.** Its order
   is the retired toolbar's. Snap, Turn, Together, and Onto Objects are
   first on the row and follow Music in the list. The shelf's tools and
   the compass's buttons are in it with no heading.
8. **Most of the header has no key and is not in Quick Open.** No Show
   toggle, overlay, or Lighting control is a command. Two camera
   commands have a key and no control: Focus Selection (F) and View the
   Whole Area (Numpad 5, a key most laptops do not have).

### 3.2 A builder who returns from Aurora

Aurora has five toolbars in one bar: File, Display, Selection Mode,
Object Filters, and Preview.[^aurora] Moonglow has every command of
them, in other places and some under other names.

| Aurora | Moonglow |
|---|---|
| File: New, Open, Save, Undo, Redo | The Top Bar (Ctrl+N, Ctrl+O, Ctrl+S, Ctrl+Z) |
| Display: Go to Start Location, Reorient Camera | Under the compass |
| Selection Mode: Select Terrain, Select Objects | The tool shelf: Select Tiles (F10), Select Objects |
| Object Filters: Show Creatures … Show Waypoints, Show Merchants, Show Start Location, Show All, Show None | The Show group: the same names, but Show Stores and Show Start, and All and None on an arrow |
| Preview: Display Shadows, Fog, Use Area Lighting | Lighting: Shadows, Fog, and the switch "Use the area's lighting" |
| Preview: Play Ambient Sound, Play Ambient Music, Play Placed Sounds | Audio: Ambient, Music, Sounds |
| Preview: Show Preview Window | The Right Dock's Preview tab |
| Environment menu: Display Grid, Fade Geometry, Render AABB Nodes | Overlays: Grid and Ground walkmesh. Lighting: Fade Geometry |
| The palette's Paint Terrain | The tool shelf: Terrain |

The manual's chapter for Aurora builders does not have this
table.[^manual] It names the area's header in one sentence, on Object
walkmeshes. A returning builder who looks for "Select Terrain",
"Show Merchants", or "Render AABB Nodes" finds nothing by that name, in
the interface or in Quick Open.

## 4. The model

The context menus now follow one model: a fixed order of groups, one
name for one action, keys shown in one way, and Properties last. The
toolbar gets the same four rules.

### 4.1 Each place holds one kind of thing

| Place | Holds | Changes with |
|---|---|---|
| The tool shelf | The tools | never |
| The header's left group | The settings of the tool in hand, under the tool's name | the tool |
| The header's right group | The view: what it draws, when, how it is lit, what lies over it, what plays. Then Area Properties, then More | never |
| The compass | The camera | never |
| The Status Bar | What the keys and the mouse do now | the tool and the selection |

Two things move to make this true.

- **Show joins the view** (ruling TB-1). It becomes the first part of
  the right group: Show, Day and Night, Lighting, Overlays, Audio. The
  order goes from what the view draws to what it plays. Show then stays
  on the row with every tool. Where the row is short it folds into its
  popover button ("Show 9 of 10"), the form it has in the compact
  header today, and never into More.
- **The left group belongs to the tool in hand** (ruling TB-2). It
  opens with the tool's icon and name, as a quiet label that gives way
  first where the row is short. It holds only what that tool reads.
  The Ruler gets Copy Measure (Ctrl+C) and Clear (Esc), which have keys
  and no control today. Terrain gets the name of the brush in hand and
  the Eraser (X). A build checks which of Snap, Turn, Together, and
  Onto Objects each tool reads, and shows those alone.

The row in the Words form, with Select Objects in hand:

```
 shelf   left: the tool in hand                          right: the view
 [>]   Select Objects  [Snap 1 m v][Angle 15° v][Tg][On]      [c d e i p s $ t w *|v] [Day|Night] [Lighting v] [Overlays v] [Audio v] | Area Properties  ...
 [#]
 [b]
 [r]
 ---
 [t]
```

With Paint in hand, the right group is the same and Show is its button:

```
 Paint  [Scatter|Row|Fill|Erase]  Radius 3 m  Density 40 a tile  [Brush v]      [Show 9 of 10 v] [Day|Night] [Lighting v] [Overlays v] [Audio v] | Area Properties  ...
```

The width the row needs with Select Objects in hand does not change:
the same controls are on it, in another order. With Paint and with
Select Tiles in hand the row holds the Show button where it held
nothing. That width is not measured. A build measures it with
`area_header_toolbar_widths` for each tool, and the Show button gives
way before any setting of the tool does.

### 4.2 One name for one control

A control has one name: on its row, in its tooltip, in its popover, in
the list that hides it, in Options > Keyboard, in Quick Open, and in
the manual. Where Aurora has a caption for the same command and the
caption is clear, the name is Aurora's. Section 5 has the table
(ruling TB-4), and ruling TB-5 is the case of a name inside a popover.

### 4.3 A right-click on a control is that control's menu

The context menus have one rule: a right-click on a thing gives the
commands of that thing, in the order of the groups. The header gets the
same rule (ruling TB-3). The exception for Shadows, Grid, and Walkmesh
then is the rule.

| Right-click on | Menu |
|---|---|
| Grid, in the wide row | Grid (check), Subdivide (the five squares), then **Hide Grid**, then **Customize Header…** |
| Fog, or any control with no settings | **Hide Fog**, **Customize Header…** |
| A tool of the shelf | **Hide Paint**, **Customize Header…** |
| The row where it is empty | **Customize Header…**, and **Show Every Control** where one is hidden |

The control's settings are the menu's Edit group, Hide is its View
group, and Customize Header… is its Properties group, the last, as in
every context menu. Holding a control with a held menu opens the same
menu, as today.

**Customize Header…** opens Tools > Options > Area > Header. The list
there is in the order of the row, under headings, with the row's names:

| Heading | Controls |
|---|---|
| Tools | Select Tiles, Paint, Ruler |
| Placing | Snap to Grid, Snap to Angle, Together, Onto Objects |
| Show | the nine kinds, Show Start Location, Show All, Show None |
| View | Day and Night |
| Lighting | Use Area Lighting, Shadows, Fog, Player's Light, Fade Geometry, Animations, Grass, Tile Border, Sky, Shaders |
| Overlays | Grid, Minimap, Alignment Guides, Traps, Walkmesh, Sound Ranges |
| Audio | Play Placed Sounds, Play Ambient Sound, Play Ambient Music |
| Area | Area Properties, To Scratch |
| Camera | Reorient Camera, Go to Start Location |

The button that brings every control back is **Show Every Control**,
since "Show All" is a command of the Show group.

### 4.4 Properties last, and keys shown in one way

- Area Properties is the last control of the row before More, as
  Properties is the last row of a menu. It is so today. More keeps its
  rows in the order of the menu groups: what the row has no room for,
  then To Scratch and Save N as Prefab… (the Export group).
- The tile commands that the header shows with Select Tiles in hand are
  already in the order of the tile's menu: Refine, Appearance, and
  Rotate, then Cut, Copy, and Paste, then Delete, then Tile Properties.
  They keep it, and the two follow one order from now on.
- A menu shows a key at the right of its row. A tooltip shows it last,
  in brackets. A control with a key bound shows it (ruling TB-6).

## 5. Names

Ruling TB-4. One name in every place the control is named.

| Now | Proposed | Why |
|---|---|---|
| Show Start (the toggle), Start (its popover row and the list) | **Show Start Location**; the popover row is Start Location | Aurora's caption; every other kind is "Show" and the kind |
| All, None (the list), Show All or None (the arrow) | **Show All**, **Show None** in the list; All and None stay as the rows under Show | Aurora's captions; "All" alone says nothing in a list of 43 |
| Night (the list's name for Day and Night) | **Day and Night** | It hides both |
| Snap | **Snap to Grid** | Says what it snaps to, beside the next |
| Turn (the toggle), Turn angle (its list) | **Snap to Angle** | "Turn" is also what Q and E do; this one is a snap |
| Use the area's lighting (the switch), Lighting (in the list) | **Use Area Lighting**; the popover stays Lighting | Aurora's caption; the list's "Lighting" hid only the switch |
| Show overlays (the switch) | **Show Overlays** | A control's name, in title case |
| Sounds, Play Sounds; Ambient; Music | **Play Placed Sounds**, **Play Ambient Sound**, **Play Ambient Music**; the rows in Audio are Placed Sounds, Ambient Sound, and Ambient Music | Aurora's captions; "Sounds" no longer means two things |
| Walkmesh… (the list) | **Walkmesh** | It opens nothing; the row says Walkmesh |
| Show All (the list's button) | **Show Every Control** | Not the Show group's Show All |
| Select Tiles or Objects (Options > Keyboard) | **Select Tiles** | The shelf's name |
| Paint Placeables (Options > Keyboard) | **Paint** | The shelf's name |

Show Stores keeps its name: Moonglow says Stores in every place, and
the table for Aurora builders (section 8) gives "Show Merchants".

The stored list of hidden controls keeps names from the retired
toolbar. A build reads the old names as the new ones, so a builder's
hidden controls stay hidden.

**Case (ruling TB-5).** A control's name is in title case in the list
and in the manual ("Player's Light", "Tile Border") and in sentence
case on its popover row and in its tooltip ("Player's light", "Tile
border:"). The style guide gives sentence case to a check box that is
a setting, and title case to a button, a menu row, and "a tool or mode
with a name of its own that the manual uses, even when its control is
a switch or a checkbox".[^style] A header control is such a thing. The
recommendation is title case in every place: the control is one named
thing, a button on the wide row, and the manual then prints one form.

## 6. Tooltips

These follow the style guide and the ruling 6A of 2026-12-06: an icon
alone says "Name: what it does", with the key last.[^style] They need
no ruling. The names are those of section 5.

| Control | Now | Proposed |
|---|---|---|
| Select Objects | Select objects | Select Objects: select, move, and turn placed objects |
| Select Tiles | Select tiles rather than objects (F10) | Select Tiles: select tiles instead of objects (F10) |
| Paint | Paint the placeables chosen in the palette onto the ground (B) | Paint: paint the palette's chosen placeables onto the ground (B) |
| Ruler | Measure the distance, height, and angle between two points (M) | Ruler: measure distance, height, and angle between two points (M) |
| Terrain | Paint terrain with the tile palette's brushes | Terrain: paint terrain with the Tiles palette's brushes |
| Show Start Location | Show the start location's marker, a blue ring with a red arrow | Show Start Location: its marker is a blue ring with a red arrow |
| Snap to Grid | Snap moved and placed objects to the grid | Snap to Grid: moved and placed objects stop on the grid |
| Snap to Angle | Snap turned objects to the angle | Snap to Angle: turned objects stop at each step of the angle |
| Lighting (compact) | Lighting, shadows, fog, the player's light and how the scene is drawn | Lighting: the area's lighting, shadows, fog, and how the scene is drawn |
| Overlays (compact) | Grid, minimap, alignment guides, walkmeshes and sound ranges | Overlays: the grid, minimap, guides, walkmeshes, and sound ranges |
| Audio (compact) | Placed sounds, ambient sound and music | Audio: play placed sounds, ambient sound, and music |
| Area Properties (compact) | Area properties | Area Properties: the area's name, size, scripts, and settings |
| Fog (wide) | none | Fog: draw the area's fog |
| More | none | More: controls with no room on the row, and To Scratch |
| Cut, Copy, Paste (tiles) | Cut tiles (Ctrl+X) | Cut Tiles (Ctrl+X) |
| Refine Tile | Refine Tile: the first tile the next that fits there, the others of its kind made that tile too (T) | Refine Tile: the next tile that fits here (T) |
| Next Tile Appearance | Next Tile Appearance: another tile of the same kind here, turned as this one where it fits (N) | Next Tile Appearance: another tile of this kind (N) |
| Rotate Tile | Rotate Tile: a quarter turn counterclockwise, where the tile still fits its neighbors (R, or Shift+R clockwise) | Rotate Tile: a quarter turn where it still fits (R) |
| Ground Walkmesh | The ground's walkmesh, walkable faces green (Aurora's Render AABB Nodes) | Ground Walkmesh: walkable faces in green |

Aurora's name for the ground's walkmesh leaves the tooltip and goes
where a returning builder looks for it: Quick Open (ruling TB-6) and
the manual's table (section 8).

B and M take their tool only with the pointer over the view, and F10
with the pointer anywhere over the editor. A build makes the three the
same (anywhere over the editor), so a tooltip's key is true where the
builder reads it.

## 7. Keys, Quick Open, and the camera

**Ruling TB-6.** Every toggle of the header becomes a command. It can
be given a key in Tools > Options > Keyboard, and it has none at first,
so no key of today changes. It is in Quick Open under its name and
under Aurora's: "Show Merchants" finds Show Stores, "Select Terrain"
finds Select Tiles, "Display Grid" finds Grid, and "Render AABB Nodes"
finds Ground Walkmesh. A key that a builder gives shows in the
control's tooltip.

**Ruling TB-7.** The compass holds the camera. Two camera commands
have a key and no control: Focus Selection (F) and View the Whole Area
(Numpad 5). They join Reorient Camera and Go to Start Location under
the compass, with tooltips that name their keys, and the list can hide
them. A laptop with no number pad then has a way to see the whole
area.

## 8. The first run, and builders from Aurora

**Ruling TB-8.** Two things, both small.

- **One card, once.** The first time an area opens, a card lies over
  the view with four lines, each beside the place it names: the tools
  (the shelf), the settings of the tool in hand (the header's left),
  the view (the header's right), and what the keys do now (the Status
  Bar). It has one button, Got It, and a link, "Coming from Aurora?",
  to the manual's table. Help > Area View Tour shows it again. It is
  never shown twice by itself.
- **The table of section 3.2 in the manual**, in chapter 14 (Coming
  from Aurora), under a heading "Where Aurora's toolbars went", with
  the new names of section 5.

## 9. The owner's rulings

Each has a recommendation. Nothing here is built.

1. **TB-1, where Show is.** A: first in the view's group, at the
   right, and on the row with every tool (folded to its button where
   the row is short, never in More). B: at the left as today, but on
   the row as its button with Paint or Select Tiles in hand. C: as
   today. **Recommended: A.**
2. **TB-2, the left group.** A: it opens with the name of the tool in
   hand and holds only what that tool reads (the Ruler: Copy Measure
   and Clear; Terrain: the brush in hand and the Eraser). B: the name
   alone, with the groups as today. C: as today. **Recommended: A.**
3. **TB-3, a right-click on the header.** A: the menu of the control
   under the pointer (its settings, Hide, Customize Header…), and the
   whole list in Options, under headings in the row's order. B: the
   whole list on every right-click as today, but under headings, in
   the row's order, with the row's names. C: as today.
   **Recommended: A.**
4. **TB-4, the names.** A: the table of section 5. B: only the names
   that differ from their own row (the list's Start, All, None, Night,
   Walkmesh…, Play Sounds, and Show All, and the two names in Options >
   Keyboard), with Snap, Turn, the Audio rows, and the two switches as
   they are. C: as today. **Recommended: A.** A row of the table can be
   refused by itself.
5. **TB-5, the case of a name in a popover.** A: title case in every
   place a header control is named. B: sentence case on a popover's
   rows and in tooltips, as today, and title case in the list.
   **Recommended: A.**
6. **TB-6, keys and Quick Open.** A: every header toggle is a command
   with no key at first, in Quick Open under its name and Aurora's.
   B: A, and keys at first for a few (a second proposal chooses them).
   C: as today. **Recommended: A.**
7. **TB-7, the camera under the compass.** A: Focus Selection and View
   the Whole Area join the compass's buttons. B: as today (keys and
   menus alone). **Recommended: A.**
8. **TB-8, the first run.** A: the card, once, and the table for
   Aurora builders in the manual. B: the table alone. C: neither.
   **Recommended: A.**

Answer line (copy, change what differs):

```
Toolbar rework: TB-1 A, TB-2 A, TB-3 A, TB-4 A, TB-5 A, TB-6 A, TB-7 A, TB-8 A
```

## 10. What a build would change

- **The header** (`area_view/header.rs`): the Show group moves to the
  right group and takes its popover form by the room it has; the left
  group gets the tool's label and a group for the Ruler and for
  Terrain. The kit's header already folds a group into a popover.
- **The right-click** (`area_view.rs`, `toolbar_menu`): a menu for each
  control through `mg_uikit::menu_groups`, as the context menus are
  built, and the list of Options under headings.
- **The names**: the constants of `icons.rs` (`AREA_TOOLS`) and
  `header.rs`, the names of `keys.rs`, and a table that reads a stored
  list's old names.
- **The commands** (`commands.rs`, `keys.rs`): one for each toggle,
  with Aurora's captions as other words in Quick Open.
- **The compass** (`area_view/tools.rs`): two buttons.
- **The first run**: one card of the kit and one setting that it was
  seen.
- **Tests**: `area_header.rs` pins every control of the header from
  420 to 1600 points and the wide row. Those tests follow the names
  and the new order. `area_header_toolbar_widths` measures the row for
  each tool at the nine window widths, before and after.
- **The manual**: chapter 4 (The header, Show, Placing, The tool shelf
  and the compass) and chapter 14 (the table).

## 11. As built

The owner ruled every point A on 2026-12-08. The build (branch
`area-toolbar`) chose these details where the proposal left them open:

- **Show gives way first** of the right group's items when a tool other
  than Select Objects is in hand: it is then always the popover button,
  and never goes into More. The tool's name in the left group gives way
  before anything else (the kit's `Item::gives_way_first`).
- **The Ruler shows no snapping**, since its points do not snap. Q and
  E still turn a selection by the Snap to Angle step while the Ruler is
  in hand; that is left as it was (a question for the owner in the
  handback).
- **Paint keeps the snaps in its Brush popover**, under "Placing, as
  with the Select tool", as before.
- **The combos are named Snap Grid and Snap Angle** (their buttons are
  Snap to Grid and Snap to Angle); their right-click menus give the
  steps.
- **Walkmesh is one control to hide but two commands**, Ground Walkmesh
  and Object Walkmeshes, since a key turns one of them. Fade Geometry
  is no command (it is a choice of three, not a toggle).
- **The Day and Night command** turns night on and off.
- **Select Objects and Terrain are key commands** with no key, beside
  Select Tiles (F10), Paint (B), and Ruler (M).
- **A popover's button** (Lighting, Overlays, Audio, the folded Show)
  has a menu of Customize Header… and, where a control is hidden, Show
  Every Control: its rows are hidden one by one from their own menus.
- **Show Every Control** is in the View group, before Customize Header…
  (Properties), as the menu model orders its groups.
- **Use Area Lighting keeps the word "Lighting"** on the wide row, as
  the switch in the popover's title row: the popover's name, so that the
  row's width (and where the popovers unfold) stays as measured. Its
  accessible name, its tip, its menu, Quick Open, and Options say Use
  Area Lighting.
- **Fog's tooltip** says what it does ("Draw the area's fog"), since its
  words show beside the pointer on the row where it stands.
- **The first-run card** is shown only by the desktop app
  (`Moonglow::first_run_cards`), so the tests' windows do not show it,
  and it is kept as seen when it first shows: a builder who upgrades
  sees it once.
- **Focus Selection by the compass is grayed** with nothing selected,
  and a grayed button has no right-click menu.

### After 5.22.0: Walkmesh and Shadows (BR91)

The owner's request on 5.22.0 (BR91, 2026-12-09) changed two controls
of the header and supersedes the area toolbar proposal's rulings 3A to
5A for Walkmesh and its held menu for Shadows:

- **Walkmesh is a button of its own again**, after the Overlays popover
  and before Audio. It is a popover named Walkmesh with a switch (**Show
  Walkmesh**: hides the walkmeshes shown, or shows those chosen last)
  and the rows **Ground Walkmesh** and **Object Walkmeshes**. On the
  wide row it unfolds into an icon switch and an arrow joined to it, as
  Lighting and Overlays do. Elsewhere it is a button with its words, or
  an icon in the compact header. The Overlays popover keeps five
  overlays, and its switch no longer hides the walkmeshes (the owner's
  ruling BR91 A). Bake Walkmesh to Transform turns on Object Walkmeshes
  (kept) and leaves the Overlays switch alone. It is still one control to hide, under the Overlays
  heading of Options › Area › Header, and the two commands (Ground
  Walkmesh, Object Walkmeshes) are unchanged.
- **Shadows on the wide row is a split button as Lighting is**: a switch
  with its words (**Show Shadows**, "Shadows" on the row) and an arrow
  named Shadows, joined to it, which hangs a popover titled Shadows: the
  three kinds and Quality (Fast | High). A click on the switch turns
  every kind off, or on again as they were. Lighting's arrow no longer
  hangs the kinds (the kit's `Popover::hung_only`). Where the header
  does not unfold, the kinds stay in the Lighting popover.
- Neither has a held menu now: a right click on either opens the
  header's menu of the control (Hide Walkmesh, Hide Shadows). Grid keeps
  its held menu.
- At 1600 points the row is about 95 points longer, so Snap to Grid and
  Snap to Angle lose their values and Area Properties becomes an icon
  earlier than before. Pictures before and after: `--test screens
  area_header_br91`.

[^request]: The owner's request, relayed by the orchestrating session on 2026-12-08.
[^header]: The area header, the tool shelf, the compass, the Status Bar's hints, and the hide list as built at Moonglow 5.21.2.
[^consolidated]: [The area toolbar: Lighting and Overlays consolidated](area-toolbar-proposal.md), sections 9 and 10.
[^menus]: [Context menus: one model](context-menus-proposal.md).
[^aurora]: [Aurora's interface](parity/aurora-ui-inventory.md), section 1.
[^manual]: The manual, chapters 4 and 14.
[^style]: [The style guide](style-guide.md), Tooltips.
