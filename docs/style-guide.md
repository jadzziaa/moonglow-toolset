---
type: Guide
title: Interface text style guide
description: How Moonglow's interface text is written - which text takes title case and which sentence case, how tooltips are kept short, and the spelling - for every change that adds or changes a label, a heading, a tooltip or a message.
tags: [style, interface, text, guide]
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-26T22:20:35Z }
sources:
  - id: owner
    resource: conversation with the owner, 2026-11-08
    title: 'The owner''s observations: headings in title case, in American English; tooltips concise as industry tooltips are, few semicolons; a style guide for future agents'
  - id: owner-2026-12-03
    resource: conversation with the owner, 2026-12-03
    title: No contractions and the serial comma in all text (house style); ASD-STE100 for the manual and release notes
  - id: toolbar-ruling
    resource: docs/area-toolbar-proposal.md (the owner's ruling, 2026-12-06)
    title: 'Toolbar 6A: an icon alone has the tooltip "Name: what it does"'
  - id: context-menus
    resource: docs/context-menus-proposal.md (2026-12-08, the rulings CM-1 to CM-9 open)
    title: 'Context menus: one model (the groups, their order, and the rules for rows)'
  - id: area-menu
    resource: crates/mg-ui/src/tree.rs, TreeMenus::resource
verified:
  - { by: codex/gpt-6.3-astra, at: 2026-12-26T22:24:28Z }
---

# Interface text style guide

What the window says is read in passing, while the builder works on
something else. It is short, plain and the same from one window to the
next. Code comments, commit messages, the log, and the manual are not
interface text: they keep their own, longer style. The rules of
**Words** below apply to all of them too, and the manual and the
release notes are written in ASD-STE100 style (the release notes by
their charter).

## Title case and sentence case

**Title case** for what names a place or an action:

- window and dialog titles (**Setup Area Transition**, **Area Wizard**);
- section headings (`widgets::section_heading`: **Saving and Exporting**);
- tabs and pages (**Basic**, **Visual Transform**);
- menus and their items (**Edit › Change Tileset…**);
- buttons, toolbar buttons and their names in tips (**Give to the
  Selection**, **Show All**, **Go to Start Location**), except that a
  button whose title names a control keeps that control's own casing
  (**Swap layout · content**, as Layers names the swap layout);
- a tool or mode with a name of its own that the manual uses, even when
  its control is a switch or a checkbox (**📌 Exact Tile**, **All Tiles
  (Ignore Fit)**);
- the column headings of tables.

**Sentence case** for everything that is read rather than chosen:
field labels (`widgets::field_label`), checkboxes and radio buttons
that are settings (**Hide empty groups in the module tree**), tooltips,
the status line, notes under a field, the log, and messages. A tool's
name keeps its capitals in them (**Exact Tile: click or drag…**).

In title case, every word is capitalized except, when they are not the
first or the last word:

- articles: a, an, the;
- coordinating conjunctions: and, but, or, nor, for, so, yet;
- short prepositions: as, at, by, for, from, in, into, of, off, on,
  onto, out, over, per, to, up, via, with;
- `to` before a verb (**Go to Start Location**, **Add to Palette**).

A word after a colon or a dash starts with a capital. Words that are
written a fixed way keep it: ResRef, 2DA, NWSync, NUI, TLK, GFF, MTR,
Tag. A file name, a resref, a variable or a key stays as it is
(`tdod_tint`, `module.ifo`, Ctrl+Z).

## Tooltips

A tooltip says what the control does, or what it is, in one short
sentence: about twelve words, never more than two sentences.

- Begin with what it does (**Pick the color**; **Shows the area at
  night**), not with the control's name again.
- No semicolons. Split the thought into two sentences, or keep the
  first half.
- No history: who asked for it, what it did before, and why it changed
  belong in the log and the code's comments.
- No lists of every case. The common one, and where to read more
  (the manual) if the rest matters.
- Keys in the form the menus show them: **Ctrl+Shift+S**.
- Units and limits where they help: **Tiles, 10 m each**; **0 to 255**.

A long explanation that a builder needs belongs under the field as a
weak note, or in the manual, not in a tooltip.

**A control has one name**, in title case wherever it is named: on the
header's row, as a popover's row, in its tooltip, in its right-click
menu (**Hide Grid**), in Quick Open, and in Options' list of the
header (**Snap to Grid**, **Use Area Lighting**, **Play Placed
Sounds**). Where a popover's row is shorter than the control's name, so
that the popover's heading is not said twice (**Ambient Sound** under
Audio), the row's accessible name is still the control's.

**An icon alone** (a toggle or a button with no words beside it) shows
its tooltip in place of its name, so the tooltip begins with the name
and a colon, then says what it does: **Grid: show the tile grid. Hold
or right-click to subdivide it.**; **Day and Night: show the area at
night (off: by day)**. A builder who scans the icons finds the name
first. Where there is nothing more to say than the name, the name alone
is the tooltip (**Show Creatures**). The same control drawn with its
words (a popover's row, the wide row's words) keeps a tooltip that
begins with what it does, since the name is already beside the
pointer. A key given the control in Options › Keyboard ends the
tooltip, in brackets. The owner's rulings on the area toolbar,
2026-12-06, and TB-5 of 2026-12-08.

**A right-click on a header control** is that control's menu, in the
groups below: its settings, then **Hide** and its name (View), then
**Customize Header…** (Properties). The row where no control is has
**Show Every Control** and **Customize Header…**.

## Context menus

Every right-click menu has its rows in the same groups, in the same
order ([the model](context-menus-proposal.md)). The kit draws the
order and the separators (`mg_uikit::menu_groups`): a menu's code names
the group of each row and draws no separator between groups.

| Group | Holds |
|---|---|
| About | One line that says what the menu acts on (**3 objects chosen**) |
| Open | What opens the thing, looks at it, or goes somewhere from it. The default command is first |
| Edit | The commands that change the thing and that every thing of its sort has |
| Kind | The commands of this kind of thing alone |
| Clipboard | **Cut**, **Copy**, **Paste**, **Paste As Link**, in this order, then the copies of a text |
| New | What makes something new, or acts at the point clicked |
| View | How the thing is listed, shown, or selected |
| Export | What writes the thing out |
| Plugins | The plugins' commands |
| Delete | What takes the thing away |
| Properties | **Variables…** and **Properties**, the last rows, as in Aurora |

- **One command, one label.** Use the shared labels in `mg-ui`'s
  `menu::labels`. **Edit** opens an editor. **View** opens a read-only
  resource or, on an area in the module tree, the 3D view.
  **Properties** opens the area's settings. **Edit Copy…** makes a copy
  and opens it. **Delete** takes a resource out of the module.
  **Remove** takes it out of a list that does not own it.
- **A row that cannot apply is left out.** A row that applies and
  cannot run now stays, grayed, with a tooltip that says why
  (**Nothing copied to paste**).
- **A key is at the row's right**, as in the menu bar, never in the
  label.
- **A count follows the verb**: **Delete 3**, **Export 3…**, **Edit 3
  Together**.
- **A submenu** holds a run of related commands of one sort that would
  make the menu too long: as a rule, four or more.
- **The same row has the same tooltip** in every menu.

## Words

- **American English**: color, gray, center, meter, license, armor,
  behavior, -ize (organize, normalize), traveled, canceled.
- **No contractions** outside the interface: does not, cannot, is
  not, will not. Interface text (labels, tooltips, messages) may use
  them, which keeps tooltips short (**Can't be undone**), and a label
  Moonglow takes from the game or Aurora keeps its words (**Don't
  Save**).
- **The serial comma** before the last item of a list: **Linux,
  Windows, and macOS**.
- The game's own names, as the game and Aurora write them: Placeable,
  Waypoint, Area Transition, Static, Plot, Faction.
- Say what the builder sees, not how Moonglow does it: **Not found in
  the module or its haks**, not **ResMan lookup failed**.
- A count with its noun, singular for one: **1 placeable**,
  **3 placeables**.
- An ellipsis (…, one character) after a command that asks something
  more before it acts (**Save As…**, **Tint…**), and nowhere else.

## For changes

A change that adds or changes interface text follows this guide, and a
test that finds a control by its label (`get_by_label`) is changed with
it. `CLAUDE.md` points here.
