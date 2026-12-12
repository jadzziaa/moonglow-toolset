---
type: Proposal
title: 'Context menus: one model'
description: The right-click menus of Moonglow Toolset inventoried (about 48, in the area view, the module tree, the tabs, the palette, and the editors' lists), what differed among them, and the one model they are rebuilt to on the branch ui-context-menus - eleven groups in a fixed order drawn by the kit (mg_uikit::menu_groups), one label for one command, keys at a row's right, rows that cannot apply left out, Properties last - with the renames, what is kept on purpose, what is deferred, and nine rulings for the owner (CM-1 to CM-9), each built as its recommendation behind a switch.
tags: [proposal, ui, menus, context-menu, kit, style]
status: draft
generated: { by: claude-code/claude-opus-5-5, at: 2026-12-12T13:15:00Z }
stale_after: 2027-03-01T00:00:00Z
sources:
  - id: request
    resource: human:august (relayed by the orchestrating session, 2026-12-08)
    title: '"rework the list items for all Moonglow Toolset context menus for consistency and consolidation, and propose a similar reworked design for the area view toolbar, to improve the UI/UX for new and returning users"'
  - id: inventory
    resource: crates/mg-ui/src (area_view.rs, area_view/tile_select.rs, tree.rs, tabs.rs, palette_view.rs, browser.rs, hak_view.rs, appearance_gallery.rs, model_textures.rs, table_view.rs, script_view.rs, dialog_view.rs, blueprint/picker.rs, blueprint/inventory.rs, blueprint/creature_lists.rs, row_copy.rs, problems.rs, ro_gff.rs), read at Moonglow 5.21.2 (6447b667b) on 2026-12-08
    title: Every right-click menu as built, with its rows, their order, separators, submenus, keys, tooltips, and when each row shows or is grayed
  - id: kit
    resource: crates/mg-uikit/src/menu.rs (MenuGroup, MENU_GROUPS, menu_groups), crates/mg-ui/src/menu.rs (labels, rulings, the shared rows)
    title: The kit's menu groups and mg-ui's shared menu module
  - id: aurora
    resource: parity/aurora-ui-inventory.md
    title: 'Aurora''s popup menus: pmViewerArea (ends Delete, Tile Properties, Variables, Properties), pmPalette (Edit, Edit Copy, Delete, Export, Import), the conversation editor''s pmMain (Add, Copy, Cut, Paste, Paste As Link, Bookmark)'
  - id: style
    resource: style-guide.md
    title: Interface text style guide (capitalization, the ellipsis, tooltips, context menus)
  - id: toolbar
    resource: area-toolbar-rework-proposal.md
    title: 'The area view toolbar: one model for new and returning builders (the second part of the request)'
---

# Context menus: one model

## 1. The request

The owner asked to "rework the list items for all Moonglow Toolset
context menus for consistency and consolidation".[^request] The second
part of the request, the area view's toolbar, is
[its own proposal](area-toolbar-rework-proposal.md).[^toolbar]

The menus are rebuilt on the branch `ui-context-menus`. Every command
that a menu had is still in it. Where a choice renames something a
builder knows, or is a matter of taste, it is one of the nine rulings
of section 6: the recommendation is what is built, and each ruling is
one switch in the code.

## 2. Before

Moonglow has about 48 right-click menus.[^inventory] Each was written
with its feature, by its own rules. What differed:

- **Order.** Open in Moonglow Viewer was second in the Resources list,
  fourth in the hak editor, and last in the Appearance Gallery.
  Delete stood above the plugins' commands in one menu and below in
  another. Properties was last in the area view's menu, as in Aurora,
  and Tile Properties was in two places. Plugins' commands were first
  in a group's menu and last in the others.
- **Names.** One command had several: Open, View, View Area, and Edit
  all open a thing. Copy… in the module tree and Edit Copy… in the
  palette make a copy and open it. "Copy" was a command, a submenu, and
  a duplicate. Go To stood beside Go to Destination.
- **Separators.** A menu drew its own. Some menus began with one, some
  had two together, and the palette's menu of sixteen to twenty-one
  rows had one.
- **Absent or grayed.** In one menu Find in Palette and Go to
  Destination were absent where they could not apply, and Preview,
  Position, Arrange, and Reuse were grayed.
- **Keys.** Five rows of the area view's menu had their key in their
  label ("Focus Selection (F)"). No other row of any menu showed a
  key, though the menu bar and the text menus show them at the right.
- **Clipboard order.** Copy, Cut, Paste in a conversation; Cut, Copy,
  Paste in an inventory and in every text field.
- **Tooltips.** The same row had a tooltip in one menu and none in
  the next (Properties, Copy to Scratch Folder, Hide Column).

## 3. The model

### 3.1 Groups, in one order

A menu's rows are in groups, and the groups have one order in every
menu. The kit draws them (`mg_uikit::menu_groups`): a menu's code says
which group a row is in, and the kit gives the order and the
separators.[^kit]

| # | Group | Holds | Rows of it |
|---|---|---|---|
| 1 | About | One line that says what the menu acts on, where that is not the one thing under the pointer | 3 objects chosen; Tile (2, 3); read-only here |
| 2 | Open | What opens the thing, looks at it, or goes somewhere from it, and changes nothing. The default command is first (what a double-click does) | Edit, View, Place, Edit 3 Together, Preview, Open in Moonglow Viewer, Conversation, Inventory, Go To, Go to Destination, Find in Palette, Find References, Show in Module Tree, Focus Selection |
| 3 | Edit | The commands that change the thing and that every thing of its sort has | Adjust Location…, Position, Arrange, Lock, Rename…, Move Left, Equip, To Backpack, Mark as Used |
| 4 | Kind | The commands of this kind of thing alone | Redraw Polygon, Make Static, Reverse Door, Initial State, Mute, Light Color, Levelup Wizard…, Rotate Tile, Claim This Area, Update Instances |
| 5 | Clipboard | Cut, Copy, Paste, Paste As Link, always in this order, then the copies of a text, then Edit Copy… | Cut, Copy, Paste, Copy Name, Copy ResRef, Copy All |
| 6 | New | What makes something new, or acts at the point clicked | New Creature…, Add, Add Light Here, Create Waypoint, Set Start Location Here, Test |
| 7 | View | How the thing is listed, shown, or selected, the thing left as it is | Add to Favorites, Hide Column, Bookmark, Select All Listed, Show Another Tile…, Minimize, Move to New Window |
| 8 | Export | What writes the thing out or keeps it for another place | Export…, Export as Blueprint…, Save As…, Extract…, Reuse |
| 9 | Plugins | The plugins' commands | |
| 10 | Delete | What takes the thing away | Delete, Delete…, Remove, Remove from Palette, Close |
| 11 | Properties | The last rows, as in Aurora | Tile Properties, Variables…, Properties |

The order reads as a builder meets a thing: what it is, look at it,
change it, copy it, make another, show it another way, send it out,
and then the two that stand apart, Delete and Properties. Aurora's
area menu ends Delete, Tile Properties, Variables, Properties, and so
does this one.[^aurora]

### 3.2 Separators

The kit draws them, by one rule. A separator stands above and below
every group of two rows or more, below the About line, and above
Plugins, Delete, and Properties. Groups of one row run together. No
separator begins or ends a menu, and no two meet. Cut, Copy, and Paste
are then one block in every menu, and a short menu is not cut into
single rows.

### 3.3 Rows

- **Absent or grayed.** A row that cannot apply to what the menu was
  opened on is left out: Arrange with one object selected, Preview for
  a kind with no model. A row that applies and cannot run now stays,
  grayed, with a tooltip that says why: Paste with nothing copied, Go
  to What Leads Here where nothing leads here.
- **Keys.** A row whose command has a key shows it at the row's right,
  as the menu bar does, and follows the builder's own keys.
- **Labels.** Title case by the style guide. One command has one label
  in every menu. An ellipsis only where the command asks something more
  before it acts. A count follows the verb: Delete 3, Export 3…, Edit 3
  Together. Aurora's captions keep their words (Paste As Link, Mute,
  Turn On, Edit Copy…).
- **Tooltips.** The same row has the same tooltip in every menu.
- **Submenus.** A submenu holds a run of related commands that would
  make the menu too long (as a rule, four or more of one sort). The
  submenus of today stay, with their names and their rows.

### 3.4 In the code

- `mg_uikit::menu_groups(ui, |ui, group| match group { … })` calls the
  menu's code once for each group, in the order of
  `mg_uikit::MENU_GROUPS`, and draws the separators. A menu draws none
  between groups.
- `crate::menu` in mg-ui holds the labels that several menus share
  (`labels`), the rows with their tooltips (`preview`,
  `find_in_palette`, `find_references`), the keys at a row's right
  (`keyed`), the row that is left out or grayed by ruling CM-4
  (`row_if`), and the switches of the rulings (`rulings`).
- A new menu is written the same way, so it has the order with no
  rule to remember.

## 4. Renames

Every other label stays.

| Where | Before | After | Ruling |
|---|---|---|---|
| Module tree, an area's row | View Area | Edit | CM-2 |
| Resources, a row | Open | Edit (a resource of the module) or View | CM-2 |
| Module tree, a resource's row | Copy… | Edit Copy… | CM-3 |
| A tab | Eject | Move to New Window | CM-8 |
| Resources, a model's row | Save As Text… | Save as Text… | the style guide's "as" |
| Area view | Focus Selection (F), Drop to Ground (G), and three more | The same words, the key at the row's right | keys as the menu bar |

## 5. Kept on purpose

- Aurora's captions: Mute and Turn On, Paste As Link, the two Initial
  State submenus (a door's and a placeable's).
- Delete takes a thing out of the module, and Remove takes it out of a
  list that does not own it (a hak's entry, an inventory's item, a
  palette's row). Both words stay.
- Save As…, Extract…, and Export… stay: each is its list's own word.
- Every submenu of today, with its rows.
- Open in Moonglow Viewer stays, grayed, where the Viewer cannot open
  the file, with the tooltip that says why. Absent, the row would
  look as if no Viewer were installed.
- The menus of text fields, the script editor's text menu, the Right
  Dock panels' menu, a minimized window's chip, a floating window's
  bar, and the area header's menus. The header's are part of
  [the toolbar's proposal](area-toolbar-rework-proposal.md).

## 6. The owner's rulings

Each is built as its recommendation. The switch is named, so another
answer is a change of one line.

1. **CM-1, where Delete is.** A: … Plugins, Delete, then Variables…
   and Properties last (Aurora's end of a menu). B: Properties, then
   Delete last. C: Delete, Plugins, Properties (the plugin manual's
   words of today). **Recommended and built: A.** Switch: the order of
   `mg_uikit::MENU_GROUPS`.
2. **CM-2, the row that opens a thing.** A: Edit where the editor can
   change it, View where it is read-only (Aurora's and the palette's
   words; the tree's View Area and the Resources list's Open take
   them). B: Open and View. C: as before. **Recommended and built: A.**
   Switch: `menu::labels::EDIT` and `menu::open_label`.
3. **CM-3, a copy that opens.** A: Edit Copy… in the tree as in the
   palette and in Aurora. B: Duplicate… in both. C: as before (Copy… in
   the tree). **Recommended and built: A.** Switch:
   `menu::labels::EDIT_COPY`.
4. **CM-4, rows that cannot apply.** A: left out. B: grayed, as some
   were. **Recommended and built: A.** Switch:
   `menu::rulings::LEAVE_OUT_WHAT_CANNOT_APPLY`.
5. **CM-5, New on a row.** A: New Creature… on a blueprint's or a
   resource's row stands in the New group, after the row's own
   commands (it stays first in the menu of a group or a category).
   B: first in the menu, as before. **Recommended and built: A.**
   Switch: `menu::rulings::NEW_ON_A_ROW`.
6. **CM-6, Cut, Copy, and Paste in the area view's menu.** A: added,
   with their keys (the menu had none). The menu's Paste puts the
   copies down at once at the point clicked; Ctrl+V shows them first
   and waits for a click. B: none, as before. **Recommended and built: A.**
   Switch: `menu::rulings::AREA_CLIPBOARD_ROWS`.
7. **CM-7, a conversation line's menu.** A: in the order of every
   menu (Cut, Copy, Paste, Paste As Link, then Add, Bookmark, Delete).
   B: in Aurora's order, as before (Add, Copy, Cut, Paste, Paste As
   Link, Bookmark). **Recommended and built: A.** Switch:
   `menu::rulings::CONVERSATION_IN_AURORA_ORDER`.
8. **CM-8, a tab's Eject.** A: Move to New Window. B: Eject, as
   before. **Recommended and built: A.** Switch:
   `menu::labels::MOVE_TO_NEW_WINDOW`.
9. **CM-9, a right-click on the ground with objects or the start
   location selected.** A: the tile's commands are one submenu, named
   as the tile ("Tile (2, 3)"), and the menu is the selection's. B: the
   tile's rows first, under their heading, as before. **Recommended and built: A.** Switch:
   `menu::rulings::TILE_SUBMENU_WITH_A_SELECTION`.

Answer line (copy, change what differs):

```
Context menus: CM-1 A, CM-2 A, CM-3 A, CM-4 A, CM-5 A, CM-6 A, CM-7 A, CM-8 A, CM-9 A
```

## 7. Deferred

Five things came up that are beyond the request. They are in
[the deferred list](deferred.md) with this reason.

- **The Menu key and Shift+F10 for every context menu.** Some lists
  open their menu from the keyboard and some do not. One rule for all
  is a change to each list's focus and keys.
  Done on 2026-12-12: every context menu with a Tab stop opens by the
  keys, at the cursor's row or the selection, through one rule of the
  kit (`mg_uikit::keyed_menu`). The document tabs' menu waits in
  [deferred](deferred.md).
- **Copy All Names in the menu of a model's textures.** The Appearance
  panel's texture menu has it and the model's has not. It is a new row.
- **Open in Moonglow Viewer on a placed object's row of the module
  tree.** The area view's menu has it and the tree's has not. It is a
  new row.
- **A context menu taller than the window.** It is cut off at the
  bottom and does not scroll. In the smallest window (420 by 320) the
  last rows of a placed object's menu cannot be reached with the
  pointer. They could not before either: a creature's menu was 467
  points tall and is 551 now. The ground menu with nothing selected is
  317 points and fits. A menu that scrolls is a change to the kit's
  menu for every menu. Done on 2026-12-09 (ruling EM-2 A): every menu
  that is taller than the window scrolls, by the mouse wheel and by the
  keys (`mg_uikit::menu_scroll`).
- **Add Light Here over a lake.** The light goes under the water,
  because the menu's point is the lake's bed. It was so before. The
  menu's Paste now takes the water's point, as Ctrl+V does.

[^request]: The owner's request, relayed by the orchestrating session on 2026-12-08.
[^inventory]: Every right-click menu as built at Moonglow 5.21.2, read on 2026-12-08.
[^kit]: `crates/mg-uikit/src/menu.rs` and `crates/mg-ui/src/menu.rs`.
[^aurora]: [Aurora's interface](parity/aurora-ui-inventory.md), the popup menus.
[^toolbar]: [The area view toolbar: one model for new and returning builders](area-toolbar-rework-proposal.md).
