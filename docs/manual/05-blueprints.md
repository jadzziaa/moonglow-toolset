---
type: Manual Page
title: Blueprints
description: Blueprints - the palettes in the Right Dock (types, Standard and Custom, search, List and Gallery, Group by, categories, the right-click menu), the Appearance Gallery, the blueprint editors (header with OK and Cancel, the page rail and pages on one scroll, sections in columns, each kind's pages including a creature's Sound set and Faction on Basic, the project's names, tooltips, and hidden fields, the project's variables as fields on the Project Variables page, pages that plugins add), the wizards, Update Instances, and instances in the Properties panel.
tags: [manual, blueprints, palettes]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-21T11:41:51Z }
status: stable
stale_after: 2027-03-13T00:00:00Z
sources:
  - { id: material-previews, resource: crates/mg-ui/src/preview_values/views.rs }
  - { id: model-view, resource: crates/mg-ui/src/model_view.rs }
  - { id: creature, resource: crates/mg-ui/src/blueprint/creature.rs }
  - { id: parts, resource: crates/mg-ui/src/blueprint/part_gallery.rs }
  - { id: delete, resource: crates/mg-ui/src/palette_delete.rs }
  - { id: references, resource: crates/mg-ui/src/references.rs }
  - { id: choices, resource: crates/mg-ui/src/widgets.rs }
  - { id: transitions, resource: crates/mg-ui/src/blueprint/situated.rs }
  - { id: form, resource: crates/mg-ui/src/blueprint/mod.rs }
  - { id: visuals, resource: crates/mg-ui/src/blueprint/visuals.rs }
  - { id: shader-values, resource: crates/mg-render/src/game.rs }
  - { id: comments, resource: crates/mg-edit/src/comments.rs }
  - { id: inventory, resource: crates/mg-ui/src/blueprint/inventory.rs, item_list }
---

# Blueprints

A **blueprint** is a template for an object. The object can be a creature
(`.utc`), a door (`.utd`), an encounter (`.ute`), an item (`.uti`), a store
(`.utm`), a placeable (`.utp`), a sound (`.uts`), a trigger (`.utt`), or a
waypoint (`.utw`). When you place a blueprint in an area, you make an
**instance**. An instance is a copy that you can change on its own.

## Palettes

The palette shows the blueprints by type. The palette is the Palette
panel of the Right Dock, on the right. Its header contains these items,
from the top:

- **The types**: a row of icons. The icons are tiles, creatures, doors,
  encounters, items, placeables, sounds, stores, triggers, waypoints,
  prefabs, the game's invisible lights, and the start location. One
  click on an icon shows that type. When the pointer is over an icon,
  a tooltip names it. The name of the type shown is under the row.
  If the pane is narrower than the thirteen icons, the icons go to a
  second and a third row. In a very narrow pane (under 300 points), the
  icons become a dropdown with their names, and Standard and Custom are
  beside it.
  **Lights** lists the game's invisible lights. You place one with a
  click in an area. Where they are turned on, Lights also lists [lights
  of any color and reach](04-areas.md#lights-of-any-color-and-reach).
  **Start Location** puts the module's start location where you next
  click in an area.
  The palettes open on the type shown last when Moonglow starts the
  next time. They also keep what was typed in the search and which
  categories were left open.
- **Standard** and **Custom**, beside the type's name: these choose
  whose blueprints the palette shows.
- **The search**: it is the width of the pane. Its clear button clears
  it. The search shows the blueprints that have every word you type in
  their name, ResRef, or tag, in any order (`chest secret`). If no
  blueprint has all the words, the search shows close matches, with the
  letters in order (`lngswd` finds Longsword). When you type, every
  category with a match opens. You can close a category again while you
  look. If a blueprint that the search finds arrives later (you make it,
  copy it in, or give it a matching name), its category opens too. When
  you clear the search, each category is open or closed again as it was
  before the search. This is the same in the List and in the Gallery.
- **The list's toolbar**: it is directly above the list. Its items are,
  in this order:
  - The two arrows open and close every category.
  - The count says how many blueprints the list has, or how many the
    search found.
  - The two view buttons are **List** and **Gallery**.
  - When the Gallery is on, the size slider for the pictures fills the
    space that is left.
  - **New…** makes a blueprint.
  - **More** contains **Categories…** and **Refresh Palette**. For
    placeables, it also contains **All Appearances…**. If the project
    hides the game's blueprints, it also contains **Show the Game's
    Blueprints** ([below](#the-games-own-blueprints-stock)).

  If less than 60 points are left for the slider (a Right Dock under
  about 370 points), the slider takes a row of its own under the other
  items.
- **Group by** and **Then by Category**: these are under the toolbar.
  Group by offers the palette's categories, the built-in **Source**
  ([below](#where-a-blueprint-comes-from-source)), and each grouping of
  the project (below). In the very narrow pane, the two arrows that open
  and close every category are at the end of the Group by row. They are
  not at the start of the toolbar.
- **Filter**: this is under Group by. It shows only the blueprints of
  the groups that you choose ([below](#only-some-groups-filter)).

- **Standard**: the game's blueprints and the blueprints of the
  module's haks, in the game's categories.
- **Custom**: the module's custom palette (`itempalcus.itp` for items,
  and so on). This is what the DM's Creator in the game shows. Moonglow
  shows it as Aurora shows it. It contains the module's own blueprints,
  in the categories you give them. It also contains every other entry
  the file has: a blueprint of a hak, a blueprint of the override
  folder, or a blueprint that no longer exists. You can view those
  other entries, but you cannot edit them. To make one of them the module's own, use Edit Copy.

### Grouped another way (Group by)

A blueprint is in one category. Its palette file says which category.
The game, the DM's Creator, and Aurora show that category. A project
can also have Moonglow show the same blueprints grouped another way.
For example, it can group them by what each one is (Tables, Seats,
Food), beside the themes that its categories are. This does not copy a
blueprint, and it does not change a palette file. This is a
**grouping**. Its rules are in the [project
file](03-modules.md#palette-groupings) (`[palette.*]` in
`moonglow.toml`), and the team shares them.

**Group by** is above the list. In it you choose **Category** (the
palette as it is), **Source**, or a grouping of the project, by its
title. When the palette is grouped:

- **Each group** is a branch of the list. The groups are in the order
  that the project file gives them. If the grouping says
  `order = "name"`, they are in order by name. Each group has every
  blueprint that falls in it. If a blueprint is in two groups, it shows
  under both. **Other** is last, and has the blueprints that no group
  takes.
  If a group has no blueprint of the palette shown, Moonglow does not
  draw it. For example, a group of creatures and placeables shows among
  the creatures only if it has creatures. Verify tells you which groups
  are empty everywhere.
- **Then by Category** is on unless you turn it off. When it is on,
  each group keeps the palette's categories inside it (Tables › Domains
  of Dread › Tavern). Each category holds only the group's blueprints.
  When it is off, a group lists its blueprints directly, in the
  palette's order.
- **The search** looks in the grouping. It opens the groups that have a
  match. It leaves out the groups that have no match, as it does with
  categories. The **Gallery** shows the same groups as pictures.
- **Every row works as in the categories**:
  - A click places it.
  - A double-click opens it.
  - It has its right-click menu.
  - The arrow keys work. A blueprint shown twice is two rows, and the
    keys continue from the row you clicked.
  - You can drag it into an area. In the Custom palette, you can also
    drag it onto a category inside a group, and the blueprint moves to
    that category.
  - Favorites and Recent work.

  This is the same in the Standard and in the Custom palettes.
- Each type has its own Group by and Then by Category settings.
  Moonglow keeps them for the next start. Each grouping remembers which
  of its groups you left open.

Moonglow calculates the groups when the palette or the project's rules
change. It does not calculate them when it draws the list. The 14,665
placeables of a large module's palette take a few hundredths of a
second. `mg find
--palette-group Kind/Tables` lists the blueprints of a group on the
[command line](11-command-line.md).

### Where a blueprint comes from (Source)

**Source** is a grouping that every project has. You do not write rules
for it. It puts each blueprint in the group of the place that gives the
game its file:

- **Game**: the game's own files (its archives and its patch).
- **Haks**: a hak of the module, or the content that a server publishes
  for NWSync.
- **Module**: the module. A blueprint of the module that has the ResRef
  of a game's blueprint is the module's.
- **Override**: a folder over the game's files: the override folder, a
  Steam Workshop item, or the development folder.
- **Other**: a blueprint that no file gives (a palette entry of a
  blueprint that no longer exists).

Group by and Filter offer Source in every palette. Use **Source: Haks**
in the Filter to see only your haks' blueprints, or **Source: Game** to
find the game's blueprints in a custom palette. If the project has a
grouping with the id `source` or the title Source, that grouping takes
the name, and Moonglow does not offer the built-in one. `mg find
--palette-group Source:Game` lists the same blueprints on the [command
line](11-command-line.md).

### The game's own blueprints (stock)

A project can mark the game's blueprints, or hide them, so that builders
use the project's own blueprints. Set `stock` in the `[palette]` table of
the [project file](03-modules.md#palette-groupings):

- `stock = "show"`: the palettes show the game's blueprints as any
  other. This is the default.
- `stock = "mark"`: a small **game** mark is after the name of each of
  the game's blueprints in the list. In the Gallery, the mark is at the
  top left of the picture.
- `stock = "hide"`: the palettes do not show the game's blueprints. The
  search does not find them, and Filter and Group by do not count them.
  A category that only the game's blueprints filled is not shown. Under
  Group by, the palette says **The game's blueprints are hidden**.

When the project hides them, **More › Show the Game's Blueprints** shows
them again until you close Moonglow. Click it again to hide them. The
setting of the project does not change. **Find in Palette** on an object
placed from a game's blueprint also shows them, and the Log says so.

Hiding changes only the palette. The objects that are already placed do
not change. The blueprint pickers in the editors (the creatures of an
encounter, the items of a store) still show the game's blueprints,
because those lists refer to blueprints that already exist, and a
reference to a game's blueprint must stay possible to see and keep.
Verify warns about each object that is placed from a game's blueprint
(`stock-blueprint`, [Verify](09-build-and-test.md#verify-module)).

### Only some groups (Filter)

**Filter** shows only the blueprints of the groups that you choose. You
can choose groups from more than one grouping. For example, choose
Kind: Tables and Property: Large to see the large tables. Filter is
under Group by. It offers Source in every palette, and each grouping of
the project for the type shown.

1. Click **Filter**. A list opens. It has each grouping of the palette,
   with its groups and **Other**.
2. Click the groups that you want. Each group shows how many blueprints
   you see if you choose it.
3. Click outside the list to close it.

The palette then shows:

- **The blueprints in one of the groups you chose in each grouping.**
  Two groups of one grouping (Tables and Seats) show the blueprints of
  both. Groups of two groupings (Tables and Large) show the blueprints
  that are in both.
- **Other** is a group that you can choose. Kind: Other shows the
  blueprints that no group of Kind takes.
- **A chip for each group that you chose**, after Filter. Its cross takes
  the group out. **Filter** shows how many groups you chose, for example
  **Filter (2)**. **Clear Filter**, at the end of the list, takes them all
  out.
- **The count**: the toolbar shows how many blueprints you see, of all
  the blueprints of the palette (`25 of 31346 items`). Each category and
  group counts the blueprints that it shows.

Filter works with the rest of the palette:

- **Group by** puts what the filter lets through in its groups. A
  blueprint that is in two groups shows under both, also when you chose
  only one of them in the filter.
- **The search** looks only in what the filter lets through.
- **The Gallery**, the arrow keys, the right-click menu, and drag work
  as without the filter.
- **Favorites** and **Recent** show only the blueprints that the filter
  lets through.
- If the filter hides the blueprint that you are placing, you can still
  place it.
- Each type has its own filter. The Standard and Custom palettes of a
  type use the same one. Moonglow keeps it for the next start.
- If a group that you chose is no longer in the project (a change to
  the rules or the list renamed it or took it out), its chip shows
  grayed. That group matches no blueprint. If it is the only group of
  its grouping that you chose, the palette is empty, and the list says
  which groups you chose. **Clear Filter** is under that message.

Moonglow sorts the blueprints into groups when the palette or the
project's rules change. When you change the filter, Moonglow uses those
groups again. With TDoD's 31,346 placeables, a change of the filter takes
about two thousandths of a second. `mg find` with more than one
`--palette-group` lists the same blueprints on the [command
line](11-command-line.md).

### Custom palettes and categories

**The custom palettes change only where you change a blueprint.** A
save leaves a palette as it is, byte for byte. It also leaves the
palette's nasher JSON file untouched. The exception is when a blueprint
of its type was added, changed, renamed, or deleted since the module
was opened or saved. This includes a change here, or a change outside
Moonglow in a module folder or a nasher project. For example, a `.uti`
copied into the folder shows in the list as soon as Moonglow reads the
folder's files again, and the changed palette is unsaved work. In that
case, only that blueprint's entry changes, as Aurora changes it:

- A new blueprint goes into its category.
- If an edited blueprint's name or category no longer matches its
  entry, Moonglow corrects the entry and moves it to its category. If
  the entry still matches, Moonglow leaves it alone. For example, a
  name from the talk table stays a `STRREF`.
- A deleted blueprint's entry goes, unless a hak still has the
  blueprint.
- A renamed blueprint keeps its entry where it is.

Moonglow puts the category that an entry goes into in order by name,
as Aurora's save does. Entries with the same name stay in the order
they had, and the new entry goes after them. A category that no entry
went into keeps the order that the file has. A new entry for a name
from the talk table is its `STRREF`, as Aurora's Build writes it.
(Aurora's Edit Copy writes the text.) As Aurora's save does, every
creature entry gets the challenge rating and faction of its blueprint.
If you rename a faction, or change a creature of a hak, Moonglow moves
its entries to match. Every other entry keeps its fields, its name,
and its place. Moonglow never takes out the entries of a hak's
blueprints. Unlike Aurora, a save does not put every category in order,
and it does not drop fields that it does not know. Thus a commit
changes only what you changed.
The command line keeps the palettes in the same way. `mg set`,
`mg apply`, `mg import`, `mg replace`, `mg rename`, and the plugins'
commands that run with `mg plugin run` bring the entries of the
blueprints they change up to date before they save.

**Refresh Palette** (under **More**) makes the custom palette of the
type shown again from the blueprints of the module and of its haks. It
works as Aurora's Refresh Palette does. Undo takes it back. Use it for
entries that another tool, a merge, or files changed while the module
was closed left stale.
Build › Build Module… with **Palettes** does the same for every type.

**Remove from Palette** is on the right-click menu of an entry whose
blueprint is not the module's: a blueprint of a hak, a blueprint of the
override folder, or a blueprint that no longer exists. It takes only
that entry out of the palette. Undo puts it back. The blueprint stays
where it is.

When you right-click a blueprint, a category, or the space under the
list, the menu offers **New Creature…** (or the kind shown). It opens
the New… wizard.
In the Custom palette, a category, a group, and the space under the
list also offer **Add Category…**. This opens the Categories window
(below), with the keyboard in Name. The new category goes beside that
category, in that group, or at the top. Type its name, then click
**Add Category** and OK. A project's own groups (Group by) do not offer
this command.

**Delete Category** is on the right-click menu of a category that the
module added (a category of the module's own list that the game and the
haks do not have). The game's categories do not show this command. If
none of the module's blueprints are in the category, Moonglow deletes it
immediately. If blueprints are in it, Moonglow asks first. The question
tells how many blueprints move, and the category that they move to. A
group holds no blueprints, thus they cannot go to the group of the
category. At first, Moonglow chooses the first other category of that
group (or the first category of the list, if the group has no other).
You can choose a different category. Click **Delete** to move the
blueprints there and delete the category. Click **Cancel** to change
nothing. Undo puts back the category and the category of each
blueprint, as one step. To delete a group, use **Remove** in the
Categories window (below). If the Categories window has changes, click
OK or Cancel there first.

**Categories…** (under **More**) edits the categories that the
blueprints of the type shown go in. Its commands are **Add Category**,
**Add Group** (a branch that holds categories), **Rename**, and
**Remove**. They act in the group chosen or at the top. The game's
categories are the starting point. When you make a change, the module
gets a list of its own. The module keeps the list (`placeablepal.itp`
for placeables, and so on). This is the palette skeleton that content
packs ship in their haks. The blueprints' Category lists and the custom
palette follow it. A new category takes the next free number of the
list, up to 255 categories in all. Moonglow gives again a number that a
removed category had only when the later numbers are taken.

- **Drag a row** to move it:
  - Drop it on the upper half of another row to put it before that row.
  - Drop it on the lower half of a row to put it after that row.
  - Drop it on a group to put it into that group.

  If you hold it near the top or the bottom of the list, the list
  scrolls, as the wheel does while you hold it. The module's own
  categories show in the order you give them, in the palette and in the
  blueprints' Category lists. The game's categories show by name, as in
  Aurora. If **Tools › Options › General › List a blueprint's
  categories alphabetically** is on, the Category lists are in
  alphabetical order instead. The palette keeps your order.
- A renamed category keeps its blueprints. If you **Remove** a category
  that the module's blueprints are in, Moonglow asks where they go.
  Choose a category and **Move and Remove**, or choose **Keep It**.
  When you click OK, Moonglow moves the blueprints there and removes
  the category. This is one step to undo. Cancel moves nothing.
- Moonglow writes a name as the game reads text in its language
  (Tools › Options › Language). Thus the DM's Creator in the game shows
  it as you typed it. If a name has letters that this text cannot hold,
  Moonglow refuses it and tells you so. To give a category a name in
  each player's language, as the game's own categories have, name it by
  a talk-table line:
  - **StrRef** and **Name by StrRef** take the number of a line. The
    text of the line shows beside it.
  - **Move Name to Talk Table** names the category by a new line of the
    module's own talk table. The line holds the name you typed.
    Translate the line in the files of the table's other languages.

  Moonglow adds the line when you click OK, if a category is still
  named by it. Cancel adds no line. Until then, the list shows the
  name. If you move several names at once, each gets its own line.
- **Use the Game's Categories** drops the module's list.
- Aurora also reads custom categories from palette files kept in a
  module. Thus the module's categories should show there as they are.
  Aurora shows each level of the list by name.

**New Palette…** (in the Categories window) starts the list of
categories again. Choose where it starts from:

- **Nothing**: a list with one category. Its name is "Unsorted", but you
  can type another name in **First category**.
- **The game's categories**: the list that the game and the haks give.
- **A skeleton file**: click **Choose File…** to choose a skeleton
  (`placeablepal.itp` for placeables, and so on), or a module (`.mod`) or
  a hak that has one. Click **Choose Module Folder…** for a module that
  is kept as a folder. Moonglow keeps the file as it is. A file of
  another type, or a file with blueprints in it (a standard or custom
  palette), is refused. The window tells you why.

The module's blueprints of the type keep their category numbers. If the
new list does not have the number of a blueprint, the blueprint moves
to the first category of the new list. The window tells how many
blueprints move, and to which category, before you click **Make**. If
you start from the game's categories, no blueprint moves. In that case,
the window tells how many blueprints are in categories that the game
does not have: these blueprints leave the custom palette, as with **Use
the Game's Categories**. A hidden blueprint (category 255) stays hidden.
The blueprints of the haks do not move: if the new list does not have
their category, they are not in the custom palette.

If the module already has its own list for the type, the window tells
you that New Palette replaces it, and **Make** asks first. Click
**Replace** to continue. **Cancel** changes nothing. If the Categories
window has changes, click OK or Cancel there first.

**Make** keeps the new list in the module, and moves the blueprints, as
one step. Undo puts back the list and the category of each blueprint.
Then the Categories window shows the new list. When you save, the
custom palette follows the new list. The Standard palette does not
change. Aurora reads a list from nothing and a list from a file, with
the moved blueprints in them, as Moonglow makes them.

### Choosing, placing and the keys

Choose a blueprint to place it in an area, or drag it there. When you
hover over a blueprint, a tooltip shows its ResRef and tag. For
creatures, doors, items, and placeables, it also shows a picture. For
the other types, it shows the useful facts about them: a sound's
sounds, a trigger's kind, an encounter's creatures, a store's prices,
and a waypoint's map note.

A row is one line. If a name is too long for the pane, Moonglow cuts it
short. When the pointer is over it, a tooltip shows the full name, with
its ResRef, tag, and challenge rating. Widen the pane to see more.

**Favorites** and **Recent** are at the top of each palette. To add a
blueprint to Favorites, right-click it › **Add to Favorites**. Recent
holds the last dozen blueprints you placed. Moonglow keeps both between
sessions.

To move a custom blueprint to another category of the custom palette,
drag it onto that category.

**The arrow keys** move through the palette after you click in it, as
in Aurora's palette:

- **Up** and **Down** go from row to row. When they come to a
  blueprint, they select it, as a click does.
- **Left** on a blueprint goes to its category. On a category, Left
  closes it, or goes to the category that it is in.
- **Right** opens a category. On a category that is open, Right goes
  into it.
- **Enter** opens the blueprint's editor, as a double-click does. A
  standard blueprint opens for viewing. On a category, Enter opens or
  closes it.
- **Home** and **End** go to the top and the bottom of the list.

While the keys are on a category, you continue to hold the selected
blueprint. The keys belong to the palette, wherever the pointer is,
until the pointer is back in an area's view. There, the keys move the
camera again. Ctrl+F goes to the palette's search. In the search,
Escape clears what you typed, and Escape again, or Down, goes back to
the list. W, A, S, and D move the camera at all times.

### List and Gallery

**List** and **Gallery** are the two view buttons of the list's
toolbar. They choose how the palette shows its blueprints. **Gallery**
shows them as pictures in a grid, not as a list of names, so that you
can choose by eye. The pictures are for creatures, doors, items, and
placeables (the types with a model), and for waypoints, which show by
their flags. Moonglow keeps the setting between sessions.

When Gallery is on:

- The toolbar has the **size** slider for the pictures after the view
  buttons. If the pane is too narrow for it, the slider takes a row of
  its own. The size is the same as the Appearance Gallery's, and
  Moonglow keeps it. The pictures grow to fill the width of the pane.
- The heading of each category says how many blueprints it has.
- A picture has its name under it, on up to two lines. A longer name
  ends in an ellipsis. Where Options show them, the ResRef or the
  challenge rating is on a third line.
- You click, drag, and right-click a picture as you do a name.
- To use the keys, click a picture or a category, or press Down from
  the search. Then:
  - Up and Down go one row of pictures at a time.
  - Left and Right go one picture. Left from the first picture goes to
    its category.
  - Home and End go to the first and the last row of the list (a
    category or a picture).
  - Page Up and Page Down go the height of the list in rows. Headings
    and closed categories count as rows.
  - Moonglow scrolls the row they reach into sight.
- While the Gallery has the keys and nothing is held to place (you
  clicked a category), the Status Bar lists the Gallery's own keys:
  **Drag** Place, **Up** / **Down** Row of pictures, **Left** /
  **Right** One picture, **Click** Select, **Alt** + **Right Drag** Turn
  where the area's selection turns, and **Ctrl** + **Drag** Move view.
- When you click a picture, you hold its blueprint to place. The Status
  Bar then shows the hints for placing (**Placing** and the ResRef,
  **Click** Place, **Shift** + **Click** Place more, and the turn),
  with the Gallery's arrows after them.
- When the pointer rests on a picture, Moonglow shows the picture
  larger, with its name, ResRef, Tag, and challenge rating. Moonglow
  reads the Tag from the blueprint once, for the picture under the
  pointer. The larger picture is to the left of the Right Dock. It is
  never over the dock or over the picture. If there is no space beside
  the dock, it is above or below the picture. It does not show while
  you drag something.
- In a window 2560 points wide or more, the Gallery's column of the
  Right Dock is 480 points wide. To change the width, drag the line
  between the columns. Moonglow keeps that width.
- Moonglow makes the pictures a few at a time as they come into sight.
  It makes only the pictures in sight and the row after them.
- Moonglow shows each object from its front, a little to the side:
  - a creature from the side it faces;
  - a placeable from the side it faces at Bearing 0 (south, as the game
    and Aurora show it; the Preview opens on the same side);
  - a shield from its front (its model faces its bearer);
  - an object made for a wall from the side that shows it.

  The light turns with the view. Each object fills its picture as it
  stands. This is also true of a long or tall object (a dragon, a
  banner).

### The right-click menu

A blueprint's right-click menu in the palette has these commands. Each
item says what the command leads to:

- **Edit**: opens a custom blueprint in its editor. You can also
  double-click it.
- **View**: opens one of the game's blueprints for viewing, page by page,
  as its editor shows it. You can also double-click it. You cannot
  change it there:
  - Its fields are dimmed and do not accept typing. But you can select
    and copy their text: click in a field, then Ctrl+A, Ctrl+C. You can
    still type in a list's **Find**.
  - You can still look through its pages and lists.
  - If you try a change, Moonglow refuses it, with a note that offers
    **Edit Copy…**.
- **Preview**: shows the blueprint in the model viewer.
- **Open in Moonglow Viewer**: shows a creature, item, placeable, or
  door blueprint in Moonglow Viewer, with the files of the module and
  its haks. The item is gray on other blueprints. See [Open in Moonglow
  Viewer](02-main-window.md#open-in-moonglow-viewer).
  - Moonglow stands up an item that is modeled lying down (a sword).
  - A helmet and a shield show as worn. A shield shows from its front.
  - A blueprint without a model (a store, a sound, a trigger, a
    waypoint, an encounter) shows its fields instead. A store also
    shows what it sells, page by page.
- **Find References**: opens a **References** tab that lists where the
  module places or names the blueprint. Each line goes to its place.
- **Replace Selected › Replace Selected with This**: the objects of that
  type selected in the area become objects of this blueprint. Moonglow
  makes them as [Update Instances](#update-instances) makes them.
  (Aurora has no command to replace. Its Update Instances does the same
  remaking.) The new objects keep:
  - their position;
  - the direction they face;
  - their visual transform (a tilt, a scale);
  - a trigger's or an encounter's outline;
  - an encounter's spawn points.

  Their tag, name, scripts, and variables become the blueprint's.
  **Replace Selected › Replace Selected, Keeping Tags and Scripts**
  keeps each object's own tag, name, scripts, and variables instead,
  and takes the rest from the blueprint. For example, a placeholder that
  you replace with the real object keeps the tag that its scripts know
  it by. If the blueprint makes a placeable static, the placeable loses
  its transform, as it does when you check Static. Moonglow leaves
  locked objects as they are. One Undo puts the old objects back. With the Gallery, this command swaps a placed object for a neighboring
  one in one or two clicks.
- **Update Instances** (for custom blueprints): remakes the objects
  placed from the blueprint ([below](#update-instances)).
- **Copy › Copy ResRef** and **Copy › Copy Tag**: copy the blueprint's
  ResRef or tag, to paste (in a script), without opening it.
- **Edit Copy…**: copies any blueprint, standard or custom, into the
  module as a new custom blueprint, and opens it. First it asks for the
  copy's ResRef and Tag. It offers a free ResRef. Where you have a
  builder code, the ResRef starts with it. Moonglow names it as Aurora's
  Edit Copy does: without `nw_`, and with the first free number after
  the blueprint's own (`nw_w1copy007` becomes `w1copy008`).
  - The copy's window keeps the copy when you click **OK**. Its tab's
    close button also keeps it, unless **Closing a window cancels its
    changes (as Aurora)** is on in Tools › Options › General.
  - The window's **Cancel** (or Escape) takes the copy back, with what
    you changed in it. This is one step that Undo takes back. Thus a
    copy made only to try something leaves nothing behind, as in Aurora.
  - The module tree's **Edit Copy…** of a blueprint does the same. An area
    object's **Add to Palette** also does the same, for the new
    blueprint and the object that Moonglow names for it.
  - A wizard makes its blueprint at **Finish**. The blueprint stays if
    you cancel the window that the wizard opens, as in Aurora.
- **New Creature…** (or the kind shown): see above.
- **Add to Favorites** (or **Remove from Favorites**).
- **Export…** (for a custom blueprint, or the several selected): opens
  the Export window with them chosen, as File › Export… does.
- The plugins' commands for the type.
- **Delete**: removes a custom blueprint from the module (or the several
  selected: **Delete N**). This is one step that Undo takes back. If
  objects are placed from the blueprint, a window asks first. It lists
  them as [Update Instances](#update-instances) does, and says how many
  there are in how many areas.

  Before either delete button becomes available, the window checks
  what else in the module names the blueprints. It lists those places
  and any script strings that spell the names, or tells you it found
  none. For one blueprint with references, **Find References** opens
  them in the References tab without deleting anything. You can
  cancel while the check runs.

  - **Delete, Keep Instances** (Enter) removes the blueprint and leaves
    its objects where they are, as before.
  - **Delete with N Instances** removes the objects too, in every area,
    open or not, in the same step. Moonglow leaves an area as it is if
    the area is another builder's and is kept read-only
    ([claims](03-modules.md#claimed-areas)). The window says how many
    objects stay there.
  - **Cancel** (or Escape) changes nothing.

  An item's blueprint takes the items that lie in areas with it. The
  items that placed objects hold (in a chest, in a creature's inventory,
  in a store) stay, and the window says so. If nothing is placed from
  the blueprint, Moonglow deletes it without asking. The module tree's
  **Delete…** of a blueprint (or of several resources, with blueprints
  among them) offers the same choice in its own window ([The main
  window](02-main-window.md)).
- **Remove from Palette** (above).

### The Appearance Gallery

**Tools › Appearance Gallery** opens the **Appearance Gallery**. In the
palette's Placeables, **All Appearances…** under **More** also opens it.
The Appearance Gallery is a tab. Its header holds:

- **Placeables**, **Creatures**, and **Doors**: these choose which
  table's appearances the tab shows.
- **Find**.
- The size slider.
- The count: "838 appearances (appearance.2da)", or "12 of 838" while
  Find narrows it. When rows are hidden, the count says how many, as in
  "485 appearances, 212 hidden (genericdoors.2da)".
- **Hide rows with no model**: on, the tab does not show the rows that
  have no model to draw (see "An appearance with no model" below). Such
  a row names no model, is reserved (`USER`), or names a model that is
  not in the game, its haks, the module, or the override. The label of
  the row has no effect: a row labeled `OS_RESERVED` whose model is
  there stays. The row of the object that the tab gives appearances to
  stays too, and so does the placeable that you took to place. This
  check box is on by default, and Moonglow keeps your setting. The
  Appearance lists in Properties use the same setting.

If the tab is narrow, the slider, the count, and the check box go into
the header's **…** (More). Under the header, a line says what a click
does. Where the tab was opened for one object, the line has **Use the
Selection**. For example, with a placeable selected in the area and the
Placeables shown,
the line says: "A click takes a placeable to place. Right click gives it
to the 1 placeable selected." If Find leaves no appearance, the line
says "No appearance matches."

The picture you click (or the one that the arrow keys moved to) shows
in two panels of the Right Dock:

- **Preview** shows its model, still. The play button sets it moving.
- **Appearance** shows its row: the name, label, and model. For a
  creature, it also shows the model type, size, movement rate, personal
  space, height, and blood color. For a placeable, it shows the sound,
  shadow size, and static. For a door, it shows the sound and whether
  the door blocks sight. Under the row, **Textures** lists the textures
  of the model.

**Textures** lists each texture that the game loads to draw the
appearance, as the Preview draws it. The list has these textures:

- The textures that the model names.
- The textures of the models that its emitters throw.
- For a creature, the textures of each part model of the plain body.
- The textures that a material (`.mtr`) or a TXI file names.

The list does not include the textures of the model's supermodels. The
game uses a supermodel for its animations and its skeleton, and does not
draw the meshes of the supermodel. For example, `a_ba` names 39
textures, and the game has files for only 2 of them.

The list does not include `standardmaterial`, in any case of letters.
3D tools write this default name into a model, and the game ignores it.
`mg model-files` also leaves it out.

Under the name of each texture, a line gives the file type (DDS, TGA, or
PLT) and where the file loads from: **Game data**, **Hak:** and the name
of the hak, **Module**, or **Override folder**. If the texture has a
material, the line also gives where `name.mtr` loads from. A texture
that is in no part of the load order shows in red, with the words
"Missing: found nowhere in the load order". The heading gives the count,
for example "Textures (7, 2 missing)". A model that is found nowhere
shows in red above the list.

A long line is cut short. Hold the pointer on it to see all of it.
Right-click a name for its menu. **Open in Moonglow Viewer** shows the
texture in Moonglow Viewer. **Copy Name** copies the name, and **Copy All
Names** copies all the names, one on each line. Moonglow reads the
textures one time for each appearance that you choose. It reads them
again when the game data changes, for example when you add a hak or use
**Reload Resources**. Like the Preview, the list shows the module's files
as the game data has them. The list is the same as the list that `mg
model-files` gives for the model.

When the tab floats, it takes the two panels into its own window.

The Status Bar names what the mouse does here. It shows only the
actions that are true at the moment:

- Click: Give the appearance, or Take to place.
- Right Click: Menu, where the menu's **Give to the Selection** gives
  the appearance. **Open in Moonglow Viewer** on the menu shows the
  appearance in Moonglow Viewer, as a blueprint that Moonglow makes for
  it (see [Open in Moonglow
  Viewer](02-main-window.md#open-in-moonglow-viewer)).
- Drag: Place in an area.
- Double Click, and the wizard it opens.

At its right, the Status Bar shows the count that the header says ("838
appearances", or "12 of 838 appearances" while Find narrows it).

The tab shows every appearance in `placeables.2da`, `appearance.2da`, or
`genericdoors.2da` as a picture. A creature's picture shows the creature
that it gives appearances to, as that creature is: its head, colors,
phenotype, and what it wears, in each appearance. Otherwise, the picture
shows a plain body. Appearances that are only an effect (flames, sparks,
shafts of light) show too.

The Appearance Gallery is a tab like any other. It opens as a tab or in
a window of its own, as **Tools › Options › General › Open editors**
says. You can dock it beside the area or maximize it.

- A click on a placeable's picture takes it to place, as the palette's
  click does. As the pointer moves over the area's view, the placeable
  shows see-through where it would go. Q and E turn it. A click there
  places a plain, static placeable of that appearance. Moonglow names
  it for the appearance, and it has no blueprint. Shift + click places
  another. A right-click or Escape stops.
- To place one in the same way, drag a picture into the area's view.
- When you click a creature's or a door's picture, Moonglow gives the
  appearance to the objects of that kind selected in the area shown.
  You give a placeable's appearance from its right-click menu, with
  **Give to the Selection**.
- The tab stays open, so that you can try another appearance.
- A **double-click** makes a blueprint of the appearance. The Placeable
  or Door Wizard (the Creature Wizard for a creature) opens with the
  appearance, and names the blueprint for it. After that, the
  blueprint's Properties open, as for a palette's blueprint.
- **Find** narrows the pictures by name.
- The slider sets the smallest size of the pictures. They grow to fill
  the width of the tab. The palette's Gallery has the same slider, and
  Moonglow keeps the size.
- You can choose here a model that the palettes do not offer.
- A picture framed in red and marked **No model** is a row with no
  model to draw (see "An appearance with no model" below). When the
  pointer rests on it, a tooltip says why. With **Hide rows with no
  model** on, you see such a picture only for the current appearance.
  If every row of the table has no model, the tab says so and gives
  **Show Rows with No Model**.

**Down** in Find gives the arrow keys to the pictures, with the cursor
on the first picture shown. Enter or Space takes the picture, as a click
does.

**Gallery…** is beside the appearance in a placeable's, creature's, or
door's Properties (a blueprint's, or a placed object's). It opens the
gallery at that object's own appearance, so the appearances next to it
in the table are beside it. A click gives the appearance to that object.
**Use the Selection** goes back to the area's selection.

### Several blueprints together

**Ctrl+click** chooses several custom blueprints of one type.
**Shift+click** chooses the blueprints from the one selected to the one
clicked, in its category. **Ctrl+Shift+click** adds them to the
blueprints already chosen. When several are chosen, the right-click
menu offers:
- **Edit N Together**: one editor for all of them. Moonglow sets a
  change on each, as one undoable step. In Variables, Moonglow sets what
  you add, change, or delete, and each blueprint keeps its other
  variables. The editor offers every page, and the lists too (below).
- **Update Instances of N**.
- **Delete N**: one window for all of them. The window counts the
  objects placed from them together.

#### Lists edited together

Some pages are lists: skills, feats, special abilities, classes, spells,
item properties, an encounter's creatures, a store's restrictions, and
an inventory. For several blueprints or placed objects, such a page
shows every entry that any of them has.

- An entry that all of them have shows as it does for one.
- An entry that only some have is marked **≠ 2 of 3** (how many of how
  many).
- If the objects that have an entry differ in a value (a rank, a level,
  the uses), the value is marked **≠** and shows the first object's
  value.

- **Adding** an entry adds it to each object that does not have it, at
  the end of that object's own list. It leaves the objects that have it.
  **Give to All**, beside or under an entry that some have, does the
  same. A half-checked box (a feat that some have, a spell that some
  know) gives the entry to the rest.
- **Removing** an entry (its row's **Remove**) takes it, and every copy
  of it, from each object that has it.
- **A value** that you type or pick (a skill's rank, a class's level, an
  ability's uses, a property's parameters, an item's flags) is set on
  each object that has the entry.
- Each change is one step, and Undo takes it back whole. The line under
  the window's heading says what the change did: "Add feat: Added to 2;
  left: mg_b: has it already."

The rules still apply. If one of the objects cannot take a change,
Moonglow leaves that object and says so:

- A creature takes up to 8 classes, and keeps its last one.
- If you change a class into one that a creature has already, that
  creature is left. One creature's own Classes page refuses it too, and
  the log says so.
- An item property goes only to an item whose base item takes it.

Moonglow tells item properties apart by their type, subtype, and value.
An Enhancement Bonus +1 and a +2 are two entries. If you add +1 to an
item with +2, the item gets both.

Spells are edited per class. The class buttons are the spellcasting
classes that any of the creatures has (with ≠ and how many). The page
edits that class's lists on each creature that has the class. Save Class
Spell List saves the list of one creature, so it is grayed.

A store's restrictions show the first store's mode. They show ≠ where
other stores are in the other mode. A base item that you add goes to the
stores in that mode. When you click a mode, Moonglow moves each store's
items to it.

An inventory lists each item blueprint that the objects hold, with how
many the first object holds.

- You can pick an item in the palette (**Add Item**), paste it
  (**Paste**: every item copied, in its order, as one step), or drop it
  from the palette. The item goes to each object at that object's own
  first free place. In a store, it goes on the page of its kind. A
  placeable without an inventory is left.
- A creature's equipment shows each slot's item, with ≠ where the
  creatures wear different items. **Equip** there puts the item chosen
  in the palette on each creature. What each creature wore goes to its
  backpack. Moonglow asks the question about a feat that a creature does
  not have for one creature only.

The Levelup Wizard levels one creature at a time. Moving an item from one of the objects to another works for one object
  at a time. A held item's own
Properties are also for one object at a time.

### An object's scale

**Scale** is in these places:

- a placed creature's Properties, on the Appearance page;
- a placeable's Properties, on Basic;
- an item's Properties, on Appearance.

A placeable's and an item's blueprints have Scale too, and the game
gives it to what it creates from them. A carried item has no Scale. A door has no Scale.

The row has these controls:

- A slider from 0.25 to 4. It sets `ScaleX`. If the value is past the
  ends of the slider, the slider shows it at its end and does not change
  it. The area's view shows the scale while you drag the slider.
- A lock, beside the slider.
- Three number fields, **ScaleX**, **ScaleY**, and **ScaleZ**. Each
  takes 0.01 to 100.

The game draws `ScaleX` on all three axes. It ignores `ScaleY` and
`ScaleZ`. Moonglow draws the same.

- **Lock on:** a change to the slider or to one field sets all three
  values to the new value.
- **Lock off:** each field sets only its own value. The slider sets only
  `ScaleX`.

When the row opens, the lock is on if the three values are equal, and
off if they are different. With several objects, the lock is on only if
the three values of each object are equal. The lock is a setting of the
view. It writes nothing to the file.

Each change is one undoable step. The step has the name of the row
(**Scale**, or the project's name for it). With the lock off, the name
also gives the axis, for example **Scale Y**. With several objects,
Moonglow sets the value on each, and **≠** marks a field in which the
objects differ. The rest of each object's visual transform (its turn,
its offset, its head's own scale) stays.

**Adjust Location…** has one **Scale** field. It shows `ScaleX`, and a
change to it sets all three values, as in Aurora. The scale handle and
**Ctrl** + wheel in the area's view do the same.

If you set all three values to 1, and the scale was all that the
transform said, nothing of it is left in the file. A placed object whose
blueprint has a transform keeps an entry that says 1, so that Update
Instances leaves it at 1. A static placeable takes no scale: the game
draws it at its own size. If the file's `ScaleY` or `ScaleZ` is not the
same as its `ScaleX`, the page also says so below the form.

The **Preview** and the palette's picture fit the model to their
window, so the scale does not show there. Look at the area instead.
There, a blueprint about to be placed shows at its own scale. Update
Instances and Replace Selected keep a placed object's scale. If an
object was placed with no scale before its blueprint had one, it takes
the blueprint's. Add to Palette leaves the scale out.

A creature's blueprint has no Scale, because `CreateObject` ignores the
visual transform that the file can hold. (`JsonToObject` of its JSON
reads it, and `CreateObject` does read a placeable's or an item's.) To
scale a creature that a script creates or a spawn brings, call
`SetObjectVisualTransform` in its spawn script. What an encounter
brings could not be tested.

### Update Instances

Update Instances remakes each object placed from a blueprint, as
Aurora's Update Instances does. It keeps:

- the position of the object;
- the direction it faces;
- a trigger's or encounter's outline (and an encounter's own outline
  color);
- its visual transform (a scale, a tilt). An object that has no
  transform takes its blueprint's.

Everything else comes from the blueprint. This includes the object's
tag, name, scripts, local variables, and a door's transition. A window
lists the objects that it would change:
- **Every area**, or **Only** the area shown (named).
- **Uncheck** objects to leave them as they are. **All** and **None**
  check or uncheck every object.
- **Update N** (the number checked) changes them as one undoable step.
  The log lists each object updated: its area, kind, tag, and
  blueprint.
- **List Again** shows if objects were added to or removed from one of
  the areas while the window was open. (The list is of the areas as they
  were.) Update waits until the objects are listed again, all checked.

A custom category's right-click menu updates the instances of every
blueprint in that category. **Edit › Update All Instances…** updates
the instances of every blueprint that the module has.

An item's blueprint also reaches the items that placed objects hold:
in a chest, in a creature's pack and what it has equipped, on a store's
pages, and in a bag in any of them. The window lists each item with
what holds it ("held item" or "equipped item"). Each item keeps:

- its place in the inventory;
- its slot;
- what is said of it there (whether it drops or can be stolen, a
  store's endless supply).

The number of items in a stack is the blueprint's, as in Aurora. For
example, a stack of twenty arrows becomes the blueprint's stack. To
keep the stack, uncheck it.

### Wizards

New blueprints come from the **Wizards** menu (or the palette's
**New…**). Each type's wizard asks what Aurora's wizard asks (the base
item for an item, the appearance for a placeable, the classes for a
creature…). It also asks for a palette category and a name. Then it
makes the blueprint. It opens the blueprint's Properties if the last
page's **Launch Properties Dialog** box is checked.

- The box is unchecked at first.
- It is checked at first in the Sound Wizard, and in a wizard that the
  Appearance Gallery's double-click opens.
- It is checked in every wizard when Tools › Options › General ›
  [**Open a new blueprint's Properties**](10-options.md) is on.

The Name page shows the ResRef and Tag that the blueprint gets. The
wizard makes them from the name, as Aurora makes them. In a project
where you have [your builder code](03-modules.md#your-builder-code),
they start with it. To choose your own, type others there. The page
refuses a ResRef that the module has already. If the ResRef is taken
between that page and **Finish**, the wizard gives the next free ResRef
after it, and it replaces no blueprint. The Creature Wizard offers the
racial types that have a name. It offers a monster's portraits
whatever the monster's gender.

Some wizard lists hold one choice: the Area Wizard's tilesets, the
Creature Wizard's racial types, classes, factions, and palette
categories, the Item Wizard's item types, the Store Wizard's stores,
and the Script Wizard's lists. Each of these lists is one stop of
**Tab**.

- Tab goes to the list, and on past it to the next control. The list is
  ringed while it has the keyboard. The arrows move inside it.
- In a palette category tree, **Right** opens the category at the
  choice. **Left** folds it, or goes up to the category that a row is
  in.
- Tab stays in the wizard, as in every dialog on top. After the last
  control, Tab goes round to the first control. **Shift+Tab** goes the
  other way.
- While a list has the keyboard, it takes the keys of a list box:
  - **Up** and **Down** move the choice by one.
  - **Home** and **End** go to the first and the last row.
  - **Page Up** and **Page Down** move the choice one page.
  - Letters typed in quick succession go to the first row that begins
    with them. A pause of a second starts over. The same letter again
    goes round the rows that begin with it.
- The list scrolls the choice into sight.
- A click on the list gives it the keyboard. When a page opens and has
  no text field, the list also gets the keyboard.
- On the Area Wizard's first page, the name field has the keyboard
  first. Thus typing there never moves the list. **Down** (or **Up**,
  **Page Down**, **Page Up**) in the field goes on into the list.
- In the Store Wizard, **Down** from the search field does the same.
- A double-click still goes on.

Each wizard (the Creature Wizard and the blueprint wizards) shows a step
list at its left. The step list says "Step N of M". It shows a check on
the steps done, highlights the current step, and shows the rest dimmer.
Over each page, the wizard shows a page bar with an icon and the page's
title. In a window too narrow for both, the wizard leaves out the step
list, and the page bar names the page.

The footer has **< Back**, **Next >** (the main button), **Finish**, and
**Cancel**. On the last page, **Finish** is the main button and
**Next >** is off. **Enter** presses the main button while it is
enabled. **Escape** is Cancel. You can resize the blueprint wizards.
Their **Launch Properties Dialog** box is at the left of the footer on
the last page.

The Item Wizard's Name page has Aurora's **Magical** box. If you check
it, choose an **Item Level** (1-5, 6-10, 11-15, 16-20) and an **Item
Quality** (Low, Medium, High, Godly). The item then gets random
properties, as Aurora's wizard gives them. The properties come from the
toolset's tables for its kind of item (`itmwizmelee.2da`,
`itmwizarmor.2da`, `itmwizpotion.2da`…). The wizard first gives a
property of the strength that the level and quality reach. Then it gives
weaker ones while the item stays worth no more than an item for that
level can be (itemvalue.2da).

- Potions, scrolls, wands, and trap kits get one property.
- Magic staves get three spells.
- Staves, rods, and wands get 50 charges.
- Bards, wizards, and sorcerers can use scrolls and wands. Wizards and
  sorcerers can use staves.
- The wizard gives only properties that the base item can have.
- The wizard makes a magical item unidentified, as Aurora makes it.
- Gems and gauntlets get no properties, as Aurora gives them none.
- The wizard does not make torches, books, kits, containers, and
  creature items magical.

## The editors

Some names and descriptions take their text from the talk table (a
StrRef, as the game's blueprints have). Such a name or description
shows in blue. A name shows its StrRef inside its field, at the right
end. A description shows its StrRef under the text. If you type there,
the blueprint gets text of its own. The **…** after a name's field, and
at the right of a description's heading, edits the text in every
language. The description's heading names the language edited
("Description English").

Each blueprint opens with Aurora's pages. It opens as a tab or in a
window of its own, as **Tools › Options › General › Open editors** says
(a tab at first), or where you last put an editor of its kind.

- Its header shows the blueprint's kind (its icon), its name, and its
  ResRef. In a narrow window, the header leaves out the ResRef first,
  then cuts the name short. At the right end of the header are **OK**
  and **Cancel**.
- Its window opens 980 points wide where the screen has the space
  (Module and Area Properties: 930). This is enough for the page rail
  and the widest layout of a page beside it.
- The pages are a column of icons at the left, the page rail. A tooltip
  names each page: hold the pointer over an icon to read it. The rail
  shows at every width of the window. It takes 32 points, and leaves the
  rest to the pages.
- The pages stand one after another on one scroll. Each is under a bar
  with its name. Thus the wheel goes from one page into the next.
- The wheel over a list inside a page (the palette, Skills, Feats,
  Spells, Variables) scrolls only the list, also
  at the end of the list. Over the rest of the page, over its bar, or
  over a list whose rows all fit, the wheel scrolls the pages.
- To bring a page's bar to the top, click the page on the rail (or press
  Up and Down there). The rail fills in the page at the top. It marks
  the other pages in view with a line at its left edge.
- Tab goes from field to field down the pages. Moonglow brings each
  field into view when the keyboard comes to it.
- The rail, each list, each tree (a palette's, the available item
  properties), and an inventory's contents are one stop each. The arrows
  move inside them. The rail's stop is the page in view. A list is
  ringed while it has the keyboard.
- In a list of check boxes (feats, spells), **Space** ticks the row at
  its cursor.
- A grid of pictures (an item's parts, the lighting schemes) has the
  chosen picture as its stop.
- In a list that selects several rows (an inventory's contents, the
  haks in use), **Shift** with the arrows selects the rows from the row
  chosen last. **Ctrl** with the arrows adds the next row.
- Moonglow draws only the pages in view. Thus a creature's fourteen
  pages cost only what the few in view cost.

A page's fields are in sections under bold headings. For example, a
creature's Basic page has these sections: Identity (its names and tag),
Race and Appearance (race, appearance, phenotype, gender, and sound
set), Palette (its challenge rating, category, and faction), Portrait,
and Conversation. Its Description is across the page under them. Its
Statistics page has Ability Scores, Armor Class, Hit Points, Saves, and
Combat.

If the page is wide enough, its sections flow into columns. Each column
is at least 440 points wide. The sections go down the first column and
then down the next. Tab goes in the same order.

- There are two columns where the page has 912 points or more (a docked
  editor with a side dock folded, or a wide window).
- There is one column in a docked editor beside both docks at 1600, and
  in a window at its first width.

If the space beside the page rail holds four columns of 480 points or
more, the pages themselves stand side by side in columns. (A docked
editor on a 3440-wide screen holds six.) There are no more columns than
the form has pages. Each page goes under the column that ends highest.
A line is between the columns. Thus a creature's fourteen pages are in
view at once.

- A page keeps its column while the window keeps its number of columns.
  If a page grows, it moves only the pages under it.
- A list's page (Skills, Feats, Spells, Variables) gets the space that
  its column has left in view.
- The rail marks every page in view. When you click a page there, it
  comes as near the top as the scroll goes.
- Tab goes page after page in the rail's order. It also goes to a page
  in another column that is out of view.
- Module Properties and Area Properties put their pages side by side in
  the same way.

A creature's Classes page has the sections Alignment, Classes, and
Associates. Its Skills stand in two lists side by side where the page
is wide enough. Its Advanced page's check boxes are two to a row, with
Challenge Rating under them. If a page is narrow, a row of controls goes
onto two lines, not past the edge of the page. Examples are a door's
Gallery… under its generic appearance, and a texture's replacement
under its name.

An **Inventory** page (a creature's, a placeable's, a store's) puts the
item palette at its left and what it holds beside it.

- Each column is as tall as the view, less a strip under it, and
  scrolls inside.
- When you open a palette category, nothing beside it moves.
- The wheel over a column scrolls that column. If you can see only
  part of the last item in the Backpack, a chest or a store, keep
  scrolling over the items to bring the whole row into view.
- To scroll the pages, move the pointer to the strip under the columns
  (the next page's bar) and turn the wheel.
- A page under 596 points wide (a window opened beside the area under
  about 660) stacks the columns. The palette is over the contents, and
  its tree is no more than two fifths of the view. The contents show
  their names whole.

An encounter's Creature List puts its creature palette beside its list
in the same way.

A number field's arrows stand one over the other at its right end.
Together they are as high as the field. To add one or take away one,
click an arrow, hold it, or press Up and Down in the field.

Every change takes effect immediately and is one undoable step.

- **OK** closes the window. What you changed is already the module's.
  This is also true when you close the window with its tab's close
  button.
- **Cancel** closes the window. It sets back the fields that you changed
  in it since you opened it, as one step that Undo takes back.
- What changed somewhere else meanwhile stays. Examples are the same
  object moved in its area, or another field set by a script or a
  plugin.

Thus you can try things and take them back. For example, add, change,
or remove an item's properties to see what the item would cost and the
level it would ask for. Its Total cost and Required level show each
change. Then press **Cancel** or Escape, and the item, its cost, and
its level are as they were.

(Aurora's window also drops its changes when you close it by its close
button. Moonglow's tab close button keeps them, as OK does, unless
**Closing a window cancels its changes (as Aurora)** is on in Tools ›
Options › General. When that option is on, if you close the window any
way but OK, the close does what its Cancel does, as one step that Undo
takes back. The other ways are its tab's close button, the tab's
**Close**, **Close Others**, or **Close All**, and Ctrl+W. An Edit
Copy's copy closed in such a way is not made. A window with nothing
changed just closes. A window that closes because its module closes,
or because what it shows was deleted, only closes.)

These windows also have OK and Cancel:

- A placed object's Properties.
- Several blueprints or objects edited together.
- Module Properties and Area Properties (of one area or several). They
  have them at the right end of their header, over their pages on a
  rail in the same way.
- The conversation editor, the journal, and the faction editor. They
  have the same two buttons at the right end of their header.
- The raw fields view, under its fields.

The game's own blueprint, shown for viewing, has **Close**.

In these other windows, Cancel sets back the fields and lists that the
window changed (a conversation's lines, a journal's categories). It sets
back each field alone: an area's music, not its sounds with it. A file
that the window made (`module.jrl`, `repute.fac`) is gone again. Where
a faction was removed, the objects that Moonglow renumbered for it get
their old numbers back, and keep what else changed in them meanwhile.

If you type in a text field, it keeps the keyboard and what you typed
when another page comes to the top. Its page stays drawn while it has
the keyboard. If you leave it by a click elsewhere, or close its window,
Moonglow sets the field as it goes, and Cancel sets that back too.
Moonglow keeps the fields that it does not show as they are.

The editors of files that are saved when you ask (a 2DA, a hak, a
tileset, the talk table, a script) also have **OK** and **Cancel** at
the right end of their header.

- OK saves and closes the window. A new hak asks where to save. A
  script's Save puts its text into the module.
- Cancel closes the window as last saved. If there are unsaved changes,
  it asks first (**Save**, **Don't Save**, or **Cancel**).
- A script's close buttons ask the same. The talk table's close buttons
  ask the same for lines changed in its own editor. Lines typed for the
  module's fields in other editors stay for the module's Save.
- The option Closing a window cancels its changes does not change these
  editors' close buttons.
- A talk table found in a hak has **Close**.

Shared parts:

- **Name** and other text that players see: localized strings. The
  **…** button opens String Edit. If Tools › Options › Language › Put
  text typed into the talk table is on, what you type goes into the
  module's custom talk table as a line of its own, and the field names
  the line. See [Text typed into the talk
  table](03-modules.md#text-typed-into-the-talk-table).
- **Tag** and **ResRef**: if you change a blueprint's ResRef, Moonglow
  renames it everywhere, also in the objects placed from it (see
  [Modules](03-modules.md)). Edit Copy makes a copy under another name.
- **Scripts**: event scripts, picked from the module's and the game's
  scripts. **Edit** opens one.
- **Variables (N)…** (N: how many it has): the local variables that the
  object starts with. They are in a window; drag its edges to size it.
  - The same list is the **Variables** page of every Properties window
    (after Advanced; for an item, after Properties). You edit it in
    place. Moonglow sets what you change there when you leave the field
    you typed in. A variable added or deleted, or a set added, is set
    immediately. Each is one step of Undo, as the window's OK sets it.
  - Area Properties and Module Properties have the page too.
  - When the project describes variables as fields, the **Project
    Variables** page comes after the Variables page. It shows each of
    those variables as a field of its own: a check box, a list of
    values, a number in its range, a tag, a resource, or text. See [The
    project's variables as fields](#the-projects-variables-as-fields).
  - The variables are listed by name, with upper and lower case alike.
    A new variable goes at the bottom. Moonglow saves them in the order
    they were made.
  - You can edit ints, floats, and strings. Moonglow shows an object's
    or a location's variable (which only scripts set) as it is, and
    keeps it.
  - A string that holds a color (`#rrggbb`), or a tint's variable
    (`tdod_tint…`, an area's `tdod_wallpaper`), has a color swatch
    beside it. Pick a color there, and its text becomes the color's. On
    the page, Moonglow sets a color when its picker closes, as one step
    of Undo. While you pick it, the area view draws a placed object with
    it. The tint shows as you drag across the picker.
  - A placed object's Variables window also opens from its right-click
    menu (**Variables…**), in the area or in the module tree.
  - **Variable sets** carry variables from one object to another, in
    any module.
    - **Save Set…** keeps them under a name. If a set of that name
      exists, Moonglow replaces it, and says so under the name.
    - **Save to File…** saves them as a set file (`.vars.json`) where
      you choose, to share or to keep beside a module.
    - **Add Set** adds a set to the variables. The set can be a saved
      one, chosen by its name. When the pointer rests on the name, a
      tooltip shows what the set holds. The set can also come from a
      file (**Add from File…**, one file or several at once). Add Set
      adds; it does not replace. That is why it has its name. A variable
      of the same name takes the set's type and value, and the others
      stay.
    - **Copy Set** and **Paste Set** carry variables without keeping a
      set. Copy Set puts the variables on the clipboard, as the text of
      a set file. You can paste them in another object's or blueprint's
      Variables, in any module, or into a message to another builder.
      Paste Set adds what is there, as Add Set adds a saved set. If the
      text is not a set, the log says so, and nothing changes.
    - Moonglow reads a set's values as the Variables window reads them.
      An int can be typed `0x10`. If a value is not a number of its
      type, Moonglow does not save or copy it, and the log names it.
    - As with Add Set, **OK** writes them.
    - In Add Set's menu, **Manage Sets…** opens the Variable Sets
      window. There you can rename a saved set (**Rename…**) or delete
      it (**Delete**). Rename refuses a name that another set has, in
      any case, or a name that cannot name a file. **Undo Delete** puts
      the last deleted set back while the window is open. **Open Sets
      Folder** opens the folder that keeps them.
    - Saved sets are small JSON files, `NAME.vars.json`, in the
      `variable-sets` folder of Moonglow's data folder:
      `~/.local/share/moonglow/variable-sets` on Linux,
      `%APPDATA%\Moonglow\variable-sets` on Windows, and
      `~/Library/Application Support/Moonglow/variable-sets` on macOS
      (see [where Moonglow keeps its
      files](13-troubleshooting.md#where-moonglow-keeps-its-files)).
    - You can copy sets in, share them, and edit them by hand. The menu
      reads the folder each time it opens. The format is:
      `{ "variables": [ { "name": "MG_LOOT", "type":
      "int", "value": 3 } ] }`. Each `type` is one of `int`, `float`,
      and `string`. Sets do not keep object and location variables.
    - A file there that is not a set (a JSON mistake, a type of another
      name) is listed as "NAME (not a set)". It shows in the menu, where
      you cannot add it, and in the Variable Sets window. When the
      pointer rests on it, a tooltip says what is wrong with it.
  - In a project that describes its variables (`variables.toml`), the
    window offers their names as you type one. It sets their types and
    offers their values. See [Described
    variables](03-modules.md#described-variables).
- **Comments**: notes for the builder. The game does not show them.
- **Arrows after a number**, where Aurora's field has them. These fields
  have them:
  - a creature's statistics, class levels, challenge rating adjustment,
    and corpse decay time;
  - placeables' and doors' hit points, hardness, and saves;
  - lock and trap DCs;
  - an item's stack size, charges, and additional cost, and a
    property's chance;
  - encounters' creatures and respawns;
  - stores' mark up and mark down;
  - sounds' distances and intervals;
  - a trigger's highlight height;
  - Module Properties' starting date and time;
  - Area Properties' weather, fog, shadow opacity, music delay, and
    check modifiers;
  - the class levels of the Creature, Levelup, and Script Wizards, and
    the Script Wizard's other numbers;
  - the size in the Area Wizard and in Resize Area;
  - Adjust Location's position, bearing, scale, rotations, and
    translations;
  - Options' spawn point marker size, and the recovery copy and
    conversation backup intervals.

  A click on an arrow adds one or takes away one, within the field's
  limits. Some fields use steps of Moonglow's choosing: a sound's cutoff
  distance and intervals step by ten. Adjust Location's position,
  translations, and scale step by a tenth, and its bearing and
  rotations by a degree. If you hold an arrow down, it continues after
  a moment. **Up** and **Down** in the field do the same. A click, a
  key, or a whole held run is one undoable step.
- **Category**: the palette category, on Basic (an item's General). A
  placed object's Category says "(placed in an area)".
- **Advanced** (an item's Description) ends with **Variables (N)…**
  (above). For a blueprint of every type but waypoints, it also ends
  with **Update Instances** ([above](#update-instances)).
- **Visuals** (creatures, items, placeables, doors; triggers have only
  the last part): what Enhanced Edition's scripts can change about an
  object's look, set from the start. Aurora has no fields for these. The
  game reads them when it loads the object, so no script is necessary. A
  field set here works as the script call would.
  - **Texture Replacements**: a texture of the object's model drawn with
    another texture.
    - The page lists the textures that its models use. Each has its
      picture and what it is drawn as: its meshes' textures, its
      particle emitters' textures *(emitter)*, and its lights' lens
      flares *(flare)*. The page does not list the textures of the
      materials (MTRs) that a mesh is drawn with. In the game, a
      replacement of a material's texture shows nothing (see below).
    - **Select Texture…** opens a gallery of the DDS and TGA textures of
      the game, the haks, and the module. **Find** searches them by
      name. Moonglow makes their pictures as they come into sight, each
      in its own shape. A click chooses one. **OK** or a double-click
      takes it.
    - The gallery leaves out the interface's pictures, which no model is
      drawn with, unless **Interface textures too** is checked. These
      are item, feat, and spell icons, portraits, load screens, the area
      map's tiles, and the GUI's own pictures: more than three quarters
      of the game's textures.
    - The textures are in a well with its scroll bar, with their names
      in monospace. The well opens at the texture chosen. If no texture is chosen, it
  opens at the texture being replaced. The texture that the well opens at
  is ringed. The preview at the right shows that texture with its name.
    - **OK** stays off until you choose another texture. The arrow keys
      choose as they move, and Enter is then **OK**. Esc or the close
      button is **Cancel**.
    - The gallery closes when you leave its page.
    - You can also type the name after **Drawn as**.
    - **Reset** removes a replacement.
    - PLT textures are marked *PLT*. A replacement draws the texture
      picked in their place, as it is, without the object's colors, as
      the game does.
    - A texture whose name is longer than 16 characters is listed
      *(name too long)*, with nothing to pick. The reason is that a
      replacement names a texture by a ResRef, which holds 16
      characters.
    - Moonglow keeps a replacement of a texture that the model does not
      have, and shows it *(not in the model)*. **Any name** adds a
      replacement for any two names.
    - A static placeable keeps its original appearance. You can store
      texture replacements on it. To see them in the game or in
      Moonglow, clear **Static**.
    - On other objects a replacement changes the mesh's own texture.
      If the new name is a material (an MTR), it brings its maps and
      settings. If that material gives no first texture, the mesh keeps
      its original image. If the new name is a picture, a material named
      like the old texture can still cover it with its own first texture.
    - A replacement can also affect other meshes on the same object.
      Even a replacement for a name the model does not use removes the
      materials the meshes name with `materialname`. A material named
      like the mesh's texture can then take over.
    - A placeable's or a door's textures are its model's. An item's
      textures are those of the models that its base item and parts
      give it.
    - A creature's textures are its own body's: its appearance's model.
      For a body of parts, they are the parts that its armor names (or,
      without armor, that its own fields name), its head, wings, and
      tail. Body parts and heads are mostly PLTs. What the creature
      holds, its helmet, and its cloak are items' models, and are not
      listed. The game does not replace their textures for the creature,
      by the field or by the script call.
  - **Animation Replacements**: an animation played as another.
    - You pick both from the animations of the object's model and its
      supermodels. When there are many, the list has **Filter**.
    - **Add** adds the pair. **Reset** removes one.
    - Moonglow keeps names that the model does not have, and shows them
      *(not in the model)*. **Any name** adds any two.
  - **Shader Parameters**: an integer or four numbers that a material's
    shader reads (`SetMaterialShaderUniformInt` and `…Vec4`).
    - They do nothing with the stock shaders.
    - The material is the name of an MTR. The game passes the values
      only to a mesh drawn with that MTR, and only when the MTR names
      its own shaders (`customshadervs`, `customshaderfs`). Declare each
      parameter in the MTR too (`parameter int Name 0`).
    - For a shader parameter of type `float`, choose **Vector** and enter
      the number in the first box. Moonglow uses all four boxes for a
      `vec4`.
    - With [Shaders](04-areas.md#the-header) on, the area view and the
      blueprint's view draw them. A [plugin](15-plugins.md#shader-values-in-previews)
      can override them in the picture. The model information lists the
      plugins that supplied values. The boxes here always show the object's
      own values.
  - **Tint**: at the top of a placeable's page, where its model has a
    material that takes a tint. This is The Domains of Dread's
    colorways: the color that its scripts give to a placeable's fabric
    when the module loads.
    - A material takes a tint when its MTR names the module's tint
      shader and declares `parameter float tdodTint R G B S`. R, G, and
      B are red, green, and blue, 0 to 1. S is the strength, and 0 is
      the material as made.
    - **Whole object** colors every such material. Each material's own
      row colors that material over it.
    - Each has a color swatch. Click it to pick a color. Moonglow sets
      the color when the picker closes, as one undoable step. While the
      picker is open, the area view draws a placed placeable in the
      color being picked. You can also paste a color (`#2a4d8f`,
      `42, 77, 143`) with the pointer on the swatch.
    - What you set is a local variable: `tdod_tint` for the whole object
      and `tdod_tint_<mtr>` for a material (`"#rrggbb"`). The module's
      script reads it. **Clear** takes one out.
    - The area view draws the tint as the game does, with the Shaders
      switch on.
    - A static placeable takes no tint in the game, because the client
      merges it into the tiles as made. The section says so, and Verify
      warns of one (`static-tint`).
    - The variables are where you set a tint. If a `tdodTint` is also
      stored in **Shader Parameters**, the section says so there. Verify
      warns of one that a variable also sets (`tint-stored`), because
      the module's script sets the variables' value over it.
  - The highlight color, the mouse cursor over the object, and its text
    bubble (its name, or text that replaces the name or goes before or
    after it). Also whether it is highlighted and named on mouse-over
    and with Tab, and how far away it can be seen (45 m unless set).
- **Lists of choices** (an appearance, a race, a part, a palette
  category, an item property's spell) work in the same way everywhere.
  This includes the lists of the 2DA editor, Area Properties, and
  Advanced Search.
  - A list of more than 12 rows is in the order of its names, as a
    creature's feats and spells are. Parts and costs keep the order of
    their numbers. An item property's values keep it too, also in
    Advanced Search. Categories keep the palette's order, unless Tools ›
    Options › General sorts them.
  - A shorter list keeps the game's order, where that order has a
    meaning (movement rates, difficulties).
  - A list of more than 30 rows has a **Filter** field above its rows.
    The field narrows them by name, with case and accents ignored
    (`arbol` finds `Árbol`), or to a row's number. The list opens at
    the row chosen. It is as quick with a table of tens of thousands of
    rows as with a short one.
  - The lists take the arrow keys when you click them or reach them
    with Tab. Up and Down choose the row before and after. Page Up and
    Page Down go one page away: the rows that the open list shows, less
    one. Home and End go to the first and the last row.
  - Every other dropdown takes the arrow keys in the same way: a
    creature's Alignment, the Mouse cursor, and the Text bubble. Also
    the dropdowns of Options, Module Properties, the conversation, NUI,
    2DA, and tileset editors, the wizards, the resource browser, and
    Advanced Search, and a described variable's dropdown of its values.
  - When it is open, or when you click its box, a list of choices also
    takes letters, as lists do on every desktop. A long list types into
    its Filter field instead.
    - A letter goes to the first choice that begins with it.
    - The same letter again goes to the next one.
    - Letters typed together go to the choice that begins with them
      all. After a second's rest, typing begins again.
  - The lists of commands (Add hak…) and of checks (a 2DA's flags) take
    the keys too. Down opens one. Up and Down (Home, End) go along its
    rows. Enter or Space does what a click there does. A command closes
    the list. A check box leaves it open for the next check.
  - Escape closes a list and gives up the keys, as everywhere. To
    continue, click it again.
  - A creature's and a placeable's Appearance list, and a door's
    Appearance type and Generic appearance, show each appearance's
    picture beside the row that the pointer rests on. For Appearance
    type's **Use Generic Appearance**, the picture is of the generic
    door chosen. When the pointer rests on the list's box, the list
    shows the picture of the chosen appearance. If you leave the
    pointer there, the picture follows the arrow keys.
  - An item's lists of its model and parts (a model, the shapes and
    colors of a weapon's parts, an armor's parts) show the item as it
    would be with each choice, in the same way. Its inventory icon is
    beside its model. Where the item is shown on a person, that person
    is a woman. An armor part's list also shows that part alone beside
    them.
  - A creature's Appearance list shows the creature as it is in each
    appearance: its head, colors, gender, phenotype, and what it wears.
    What it cannot wear is left off, as the game does.
  - A body or armor part's list also takes the mouse wheel, with the
    pointer resting on it. Down goes to the next part. Up goes to the
    part before. The list does not open.
- **The model in the Preview panel:** a creature's, an item's, a
  placeable's, and a door's editor (a blueprint's, or a placed object's
  Properties) brings the Right Dock's **Preview** panel with its own
  model, alone. In the area's tab, the dock has the Palette and the
  Preview of the palette's choice instead.
  - In a floating window, the Preview is the window's own right pane, if
    the window leaves the form at least 972 points beside it. A new
    window asks for 980 for the form and 281 for the pane, as much as
    the screen allows. A narrower window shows no pane. This happens on
    a screen of 1920 or less beside the area's docks, or with a window
    left at a narrower size. Then the Preview button opens the model in
    a tab or window of its own.
  - A change shows as you make it.
  - The model is framed whole, whatever the panel's shape, until you
    move or zoom the view. It stays whole, at the same size, as the view
    turns about it. (Tilted far over or under it, a long model can reach
    past the edges of the picture.) A new appearance is framed again.
  - Over the model is one header row: **Animation**, **Play** or
    **Pause**, **Frame**, the **Lights**, **Shadow**, and **Shaders**
    switches, and **Export Files…**. What has no space goes into its
    **…** (More). To open the preview in its own tab or window, choose
    **…** (More) › **Pop Out**, even on a wide panel.
  - The panel's own header says the model's name, its nodes, meshes,
    and parts, and its supermodel.
  - The Status Bar gives the ways to use the view beside it: Drag to
    turn the view, Right Drag or Middle Drag to move it, Wheel to zoom,
    and Shift + Wheel to zoom finer.
  - The **Preview** button (on a creature's Basic page, a placeable's
    and a door's, and an item's) brings the panel to the front, with
    the dock unfolded. Where no panel is drawn (the area's Properties
    panel, a window too narrow for its pane), the button opens the model
    viewer in a tab or window of its own.
- **An appearance with no model**: the row that an appearance names can
  have no model to draw. That row is a placeable's `placeables.2da` row,
  a door's `doortypes.2da` row, a generic door's `genericdoors.2da` row,
  or a creature's `appearance.2da` row. Then a line in red under the
  field says why, and the Preview panel says it too. The reasons are:
  - the row is not in the table;
  - the row names no model;
  - the row is reserved (its model is `USER`: rows that a table keeps
    for builders);
  - the model it names is not in the module, its haks, or the game, as
    in "No model: plc_x99 (placeables.2da row 451, ModelName) isn't in
    the module, its haks or the game".

  The game draws nothing for such an object, and Aurora's area view
  often crashes on one. Choose another appearance, or add the model to a
  hak.
  - An item's Base type name says so when it is not a `baseitems.2da`
    row.
  - A waypoint's Appearance type says so when its `waypoint.2da` row has
    no flag to draw. (The game draws no waypoint, and the area view
    shows none for it.)
  - A creature that is a body of parts (Human, Elf…) has no model when
    its skeleton is not there (`pmh0`: its gender, race letter, and
    phenotype, or the phenotype's default).
  - After the appearance, Moonglow also checks the models that the
    object's parts name. A line under the field shows each one that is
    not in the module, its haks, or the game, as in "No model:
    wswls_t_250 (its ModelPart3) isn't in the module, its haks or the
    game". These parts are an item's pieces (a weapon's three, a
    helmet's or a ring's one, a cloak's), an armor's parts (on a man or
    a woman of phenotype 0), and a body's head and parts. The game draws
    the rest of the object without that part.
  - An item with no model of its own at all is drawn as its base item's
    `DefaultModel` (as the game draws its own potions). Moonglow says so
    only when that model is missing too.
  - Verify (**Build › Verify Module**, or **Verify** on the Top Bar)
    reports the same objects by the same rule. It reports a part's
    model as a warning, placed or not. It also reports each model of the
    module or of a hak that an object names and that is there but
    cannot be read, with the reason: "Unreadable model: plc_crate9
    (placeables.2da row 451, ModelName) is there and can't be read: …".
  - The Appearance lists mark each such row "(no model)" after its
    name, so you see it before you choose it. While **Hide rows with no
    model** in the Appearance Gallery's header is on (the default), the
    lists do not show these rows. This applies to a placeable's, a
    creature's, and a waypoint's Appearance type, and a door's
    Appearance type and Generic appearance. The object's current
    appearance stays in the list, with its mark. A door's generic type
    (`doortypes.2da` row 0) always stays. A creature that is a body of
    parts stays when only a part's model is missing. The palette's Gallery
    marks a blueprint whose appearance has no model with **No model** in
    a red frame where its picture would be.

### The project's names for fields

A team can give its own names to the fields of the door, placeable, and
creature editors. It can also give a field a tooltip, or hide a field.
The team writes these in the project file, in `[fields.door]`,
`[fields.placeable]`, and `[fields.creature]`
([Field names](03-modules.md#field-names)). For example, a team whose
doors use Fortitude as their armor class names the field "Armor class".
The same keys name a field in a struct (the Visuals page's mouse
cursor), a list (its page or section), a list's column, and a row of
several fields (the scale, the tint).

- The project's name replaces Moonglow's name on the field's row. The
  name applies to the blueprint and to each object of that type that is
  placed in an area. It applies in the editor's window or tab, in the
  Properties panel, and when you edit several objects together.
- A long name wraps in the column of names.
- If the project gives a tooltip, hold the pointer over the name to read
  it.
- A list's name is the title of its page (on the rail and over the
  page) or of its section. A column's name is its heading. In the
  Classes list, the class column's name is in each row's name ("Path 1"
  for "Class 1"), and a project name for the level gives the level
  column a heading.
- **Edit › Undo** and **Redo** name a change by the project's name
  ("Undo Armor class"), also a change to a column or to a row of several
  fields. A preset that sets several fields keeps its own name (the
  creature's **Alignment** list). A change that adds or removes an entry
  keeps its own name (**Add class**).
- A hidden field is not drawn. Its value stays in the file, as it was.
  Copy, paste, and save keep it. **Load Script Set** does not change a
  hidden script. Verify does not report a hidden field that has a value.
- Under each page that has hidden fields, columns, or sections, a note
  gives their number and their names in Moonglow ("2 fields hidden by
  the project: Hardness and Will save"). Hold the pointer over the note
  to read why.
- A hidden list's section is not drawn. A page that is a hidden list is
  not on the rail. The note under the first page names it ("1 page
  hidden by the project: Special Abilities").
- When the project hides all the fields of a section (for example, all
  six ability scores), the section and its heading are not drawn. When
  it hides all the fields of a page that is not a list, the page stays
  on the rail and shows only the note.
- **Advanced › Edit GFF** shows every field. It shows the project's name
  after the GFF label, and "hidden in Properties" after a hidden field's
  label. It does this for a field in a struct and for a list's column in
  each entry too. The read-only view of a resource does the same.

### The project's variables as fields

A team can show some of its local variables as fields of their own, on
the **Project Variables** page of Properties. The team writes
`form = true` on each such variable in its `variables.toml`
([Described variables](03-modules.md#described-variables)). For
example, a team whose placeables can break describes `breakable` as a
bool, and each placeable then has a **Breakable** check box.

- The page comes after the Variables page on the rail. It is there only
  when a variable with `form = true` goes on that kind of object. The
  page is in the editor's window or tab, in the Properties panel (also
  in the wide layout, as one more section), in Area Properties, in Edit
  Areas Together, and in Module Properties.
- The fields are in the order of the file. A field's name is the
  variable's `label`, or else its name. Its tooltip is the description
  and the `help`.
- A bool has a check box. A variable with values has a list. A number
  has a box that keeps it in its range. A `tag` variable has a list of
  the module's tags of its kind. A `resref` variable has the resource
  picker for its type. Other text has a text box.
- A variable that the object does not have shows **Not set**, and its
  default in gray. A value that you set adds the variable. **Clear**
  removes it. Each is one step of Undo, named after the field.
- When you edit several objects together, a field where they differ has
  the "≠" mark and shows the first object's value. What you set goes to
  each object.


### Pages that plugins add

A plugin can add a page to the Properties of some kinds of object
(since plugin API 0.15). For example, the example plugin `lock-notes`
adds a **Lock Notes** page to doors and placeables. The page shows the
lock of the door or the placeable, and a note for its scripts.

- The page comes after the Variables page (and after the Project
  Variables page) on the rail. Its button on the rail has the plugin
  mark. The page is in the editor's window or tab, and in the
  Properties panel (also in the wide layout, as one more section).
- The first line of the page says which plugin the page is from. Its
  **Refresh** draws the page again.
- Moonglow draws the page again after each change of the module. When
  you edit several objects together, the page gets all of them.
- A field or a button of the page runs a command of the plugin. Each
  command is one step of Undo. The **Cancel** of the window does not
  take back the change that a command made: use Undo.
- When the plugin's code fails, or it takes more than 250 milliseconds,
  the page shows the error in place of its contents. The other pages
  are not changed.
- If two pages have the same name, Moonglow adds the plugin's name in
  parentheses to the second page's name (`Notes (Field notes)`).
- An item that an inventory holds has no pages from plugins.
- On a blueprint of the game's, the page is read-only, as the other
  pages are.
- Plugins › Panels does not show these pages.

[Writing plugins](16-writing-plugins.md#a-page-of-properties) tells how
to write a page.
### Creatures

A creature's editor has these pages:

- **Basic**:
  - names and tag;
  - race, appearance with its **Gallery…**, phenotype, gender, and
    **Sound set**;
  - challenge rating, category, and **Faction** with **Edit Factions**,
    which opens the faction editor;
  - portrait;
  - conversation, with **…** and an **Edit** that opens it. If the field
    is empty (or names a conversation that the module does not have),
    the button is a **New** instead. **New** makes an empty
    conversation (the New Conversation window, named after the
    blueprint's ResRef or tag where that name is free), gives it to the
    object, and opens it. One Undo takes both back. This is the same on
    a placeable's and a door's Advanced page, and for a placed object's
    Properties. With no module open, **New** is off. With an empty
    field, Aurora's own Edit opens a new, untitled conversation, and
    gives the object the name that the conversation is saved under.
    Moonglow asks for the name first.
  - **No interrupt**.

  In Aurora, the sound set and the faction are on Advanced. The Sound
  set list is narrowed by gender (**Both**, Male, Female) and by type
  (**All**, or a type of soundsettype.2da), as Aurora's is. **Play
  Sample** beside it plays the set's Selected sound.
  The races are those of racialtypes.2da that have a name, as in
  Aurora. A row with only a label, `DELETED`, or CEP's `CEP_RESERVED` is
  not listed.
- **Statistics**: abilities, saves, armor class, hit points, and speed.
  Each number has Aurora's arrows. The saves are the game's, also past
  level 20 with several classes, where Aurora's are not. The abilities
  count the epic Great feats. The Armor Class section is Aurora's: the
  base, Dexterity, size, and natural armor, without the creature's gear.

  The **Combat** section at the end of the page shows the numbers that
  the game calculates from the creature and the items that it wears:

  - **Armor class**, with its armor, shield, and items. The armor limits
    Dexterity, the items' bonuses of one kind do not add up (dodge
    bonuses do, with Tumble and Haste), and a monk out of armor and
    without a shield adds Wisdom and its levels' bonus. The size counts,
    as it does against an attack. A script's `GetAC` leaves the size out,
    and the Dodge feat too, which counts against one opponent only.
  - **Base attack bonus**, also past level 20.
  - For each hand (main hand, off hand, ranged weapon, unarmed, or each
    creature weapon): the attack bonus of each attack in a round, for
    example `+15/+10` (Haste adds one), and the **Damage**: the dice,
    the bonus, and the average of a hit, for example `1d8+4 (avg 8.5)`, then the critical
    range and multiplier (`19-20/x2`). A creature with creature weapons
    shows each weapon's attack bonus, and **Attacks in a round**: each
    attack is made with one of its creature weapons.
  - **Saves**, **Spell resistance**, and **Hit points**, with the items'
    bonuses.

  Put the pointer on a number or its label to see the terms that it
  adds up. If the creature wears an item that it may not wear, the
  section names the item under its numbers. The game takes that item
  off, so the numbers leave it out.

  The numbers follow the game, which was measured, also where it is not
  what the rules text says:

  - An item's saving throw bonus over +12 counts nothing. Two items'
    bonuses add up, to +20. The tooltip names an item whose bonus does
    not count.
  - A creature with **Plot** set takes no decrease from its items:
    their lower armor class, abilities, saves, attack penalties, and
    damage penalties do not count. The tooltip says so where an item's decrease is left out.
  - A creature weapon needs the Creature Weapon Proficiency feat. Without
    it, the game takes the creature weapons off and the creature fights
    unarmed.
  - Haste adds one attack at the first attack's bonus.
  - In a fight, the moment adds its own, which the section leaves out: a
    creature that does not see its target yet attacks 4 lower, and one
    that flanks its target (with another attacker on the other side)
    attacks 2 higher.
  - An immobile creature (movement rate Immobile) that wears any item
    has a Dexterity of 3.
  - An ability is not lower than 3, also after the race's adjustment.
  - Epic levels add to the base attack bonus but not to the attacks in a
    round. Deathless Vigor gives a Pale Master more hit points after its
    tenth level.

  The numbers come from the creature, its items, and the module's own
  tables (ruleset.2da, baseitems.2da, the classes' tables). Thus a
  module's changed rules in its tables count. A server's scripts, hooks,
  and NWNX can change the numbers in the game: spells, effects that a
  spawn script gives, and a server's own combat rules are not in the
  file.
- **Appearance**: body parts, colors, wings, and tail.
- **Classes**: classes and levels, a cleric's domains and a wizard's
  school, the familiar, and the animal companion. **Levelup Wizard…**
  levels the creature up by the classes' packages.
- **Skills**.
- **Feats**.
- **Spells**: known or prepared, by class and level, laid out as the
  Feats page (see below).
- **Special Abilities**.
- **Inventory**.
- **Advanced**: the blueprint's ResRef, treasure model, corpse decay
  time, perception range, subrace, deity, variables, the check boxes,
  and **Challenge Rating**:
  - **Calculated**: the rating before Moonglow rounds it and adds the
    adjustment, with two decimal places, as Aurora shows it. Use it to
    see how near a creature is to the next rating. You cannot edit it.
  - **Adjustment**: a number that Moonglow adds to the rating.
  - **Challenge rating**: the rating that the creature gets. The Basic
    page shows the same rating.
- Scripts, Variables, Visuals, and Comments.

Moonglow calculates the creature's hit points and challenge rating
again with every change, as Aurora does on OK. The challenge rating
uses the same calculation as Aurora. These are some of its parts:

- The hit points count against the hit dice of the classes. A template
  that Aurora's **Apply Template** gave the creature (a lich, a vampire)
  can make the hit die larger. For example, a lich has a d12.
- The speed is the creature's **Movement rate** (Statistics page). If
  the movement rate is **Default**, the speed of the appearance is used.
- The value of each item that the creature wears is added.

Aurora's Creature Properties gives a creature at least one base hit
point for each level when it opens. A wizard of level 30 with 20 base
hit points gets 30, and the rating changes. Moonglow does not change
the hit points. Thus, for such a creature, Aurora's **Calculated**
value is different until you give the creature the same hit points.

On **Basic**, the **Appearance** dropdown keeps its filter when you
close the list. For example, type `minot`, choose **Minotaur**, then
press Down to try **Minotaur, Chieftain**. With the box in focus, Up,
Down, Page Up, Page Down, Home, and End use only the matches. If
nothing matches, the keys leave the appearance alone.

Click **×** beside the filter text to see all appearances again.
Filtering and clearing the filter leave the creature unchanged.
The filter belongs to this form and this creature or group of
creatures. It also works on placed creatures in **Properties**.

**Tools › Options › General › Set a creature's portrait with its
appearance** is off unless you turn it on. When it is on, an appearance
chosen on the Basic page or in the Appearance Gallery brings the
portrait that its appearance.2da row names (`PORTRAIT`, `po_Minotaur`:
portraits.2da's `Minotaur_`). This happens in the same step, and one
Undo takes it back. If the appearance names no portrait, or names one
that portraits.2da does not have, the portrait stays as it is.

- **Appearance** has the creature's wings, tail, colors, and body parts.
  The creature's model, as it looks now, is in the Preview panel beside
  the editor. Thus a change shows as you make it.
  - For a creature made of parts, go to **Body Parts**. Under
    **Pictures of**, choose a part such as **Head** or **Torso**.
    The pictures show that part alone, in the creature's colors, even
    if armor covers it in Preview. The lists offer the same choices.
  - Click a picture to use it. With the gallery in focus, use the arrow
    keys to browse and press **Enter** or **Space** to choose. The two
    sides are independent. For example, changing the right hand leaves
    the left hand as it was. Choose **0 (none)** to leave a part out.
  - In a wide window the gallery fills the space beside the lists down
    to the last part. In a narrow window it sits above the lists.
  - If you edit several creatures together, the pictures use the first
    creature's body and colors. Your choice applies to the group in one
    Undo step.
  - Wings or a tail that are an effect (CEP's `@VFX` rows) show their
    particles, as a held torch shows its flame.
  - Each part's list offers the numbers that the creature's phenotype
    has a model of. It also offers the numbers that its phenotype.2da
    `DefaultPhenoType` has, because the game falls back to those. A
    phenotype with few parts of its own, or none, wears the default
    body's parts.
  - If a body part's mesh is a skin mesh, Moonglow draws it as the game
    draws it. Where the mesh is kept as text, it is drawn as a plain
    mesh. Where it is compiled, it follows the skeleton's bones if it
    was compiled against the skeleton (as Beamdog's HD bodies are).
    Otherwise it is not drawn at all. This is true whatever node
    capart.2da hangs it from (for example, a custom skeleton's own bone
    names, such as an FFXIV body's `j_sebo_a`).
  - A custom skeleton plays the animations of its whole chain of
    supermodels, however long. With the **Shaders** switch on, its
    materials' custom shaders read every texture that an MTR can name
    (`texture0` to `texture10`). Where the MTR gives no value for a
    uniform, the shaders take the value the uniform is declared with,
    as the game does. Thus a body tinted by such a shader is drawn in
    its colors.
  - A creature that had a single model keeps no body parts. If you give
    it an appearance with a body of parts, it gets body parts (each 1,
    with no belt or shoulders) and head 1 in the same step. The reason
    is that the game draws no body without them.
  - A head of 0, or no head, is no head. The game draws the neck alone.
  - **Pop Out**, in the Preview's **…** (More), moves the model to a tab
    or window of its own, to keep elsewhere. The panel says so, and
    **Bring Back** returns the model there.
- **Feats** shows the feats that the creature has, under **Assigned**,
  beside the list to choose from. A feat's remove button (**Remove** and
  its name) takes it away. As in Aurora, **OK** writes the creature's
  feats in the order of their names, whether or not anything changed.
  This is one step of Undo of its own.
- You find **Feats** and **Spells** by name (**Find**) and by category.
  The categories are the toolset's categories of feats (combat,
  defensive, magical…) and the spells' talent categories (harmful
  ranged, beneficial healing…).
- **Descriptions:** rest the pointer on a skill, a feat, a spell, or a
  special ability to read what the game says of it (Aurora's F1).
- **Special Abilities** lists each ability as the game has it: a number
  of **Uses** of a spell at a **Caster Level**.
  - A click on a spell adds a use.
  - The same spell at another caster level is another ability.
  - **Ready** says whether the creature has those uses or starts with
    them spent.
  - (The file keeps a byte of flags for each use. BioWare's format names
    its bits Ready, Spontaneous, and Unlimited. The game reads the byte
    as yes or no, and nothing makes an ability's uses unlimited.)

The game reads a familiar only when one of the creature's classes has
one. This is an arcane class whose `MinAssociateLevel` in `classes.2da`
is not 255: Wizard or Sorcerer. The game reads an animal companion only
for a divine class (Druid, Ranger), at any level. The Classes page says
when the game will not read them.
If a domain or school is left **Not set**, the game chooses it.

- **Spells** is laid out as the Feats page.
  - **Class** chooses which of the creature's spellcasting classes the
    page shows.
  - **Spell level** narrows the class's spells (its column of
    `spells.2da`) to one level. **Find** and the category narrow them
    too.
  - To the right are the spells that the class knows (**Known**) or has
    prepared (**Prepared**, for a class that prepares its spells), by
    level. Each level shows how many spells of that level the class can
    have ("Level 1: 2 of 3"). The count is as Aurora's warnings count
    them: from its spell tables, and for a class that prepares its
    spells, also its ability's bonus spells.
  - A class that knows its spells has them checked in the list.
  - For a class that prepares its spells, a click on a spell prepares
    one more. The number beside a prepared spell (with its arrows) says
    how many.
  - A spell's remove button (**Remove** and its name) takes it away.
  - **Meta-Magic** (for a class that prepares its spells) lists the
    metamagic feats that the creature has, as Aurora's does. When one is
    chosen, each spell shows its casting level: its level raised by the
    metamagic (Empower Spell: two). A click prepares the spell so, at
    that level. The count beside it is of the spells prepared so.
  - A spell prepared with metamagic is named as Aurora's summary names
    it ("Bless (Empower Spell)").
  - You cannot prepare a spell whose casting level would pass 9.
  - **Clear Class Spell List**, **Save Class Spell List…**, and **Load
    Class Spell List…** act on the class's lists as a whole.
- On the **Spells** page, a warning names a class's first problem:
  spells of a level that the class cannot cast yet, a casting ability
  too low for the spell level, or more spells than the class allows.
- In the **Inventory**, equip items from the item palette into the
  equipment slots, or put them in the backpack.
  - **Equip** under the palette puts the chosen item in the first free
    slot it goes in (a ring in the first free ring slot). If every such
    slot is taken, the log says so. The Equip beside a slot puts the
    item in that slot.
  - With an item selected, **Equip** takes it from the backpack to a
    free slot. **To Backpack** unequips it into the backpack.
    **Properties** opens the item's properties. For a placed object (a
    creature, a placeable, a store), this is the item as that object
    holds it, to change there as in Aurora. For a blueprint, this is the
    item's blueprint (the module's to edit, the game's to look at).
  - When you move an item (Equip, To Backpack, a drag to a slot, to the
    backpack, or to another object's inventory), Moonglow moves it as it
    is, in one step. What was changed in it (its own name, tag, charges,
    properties, flags) goes with it, as in Aurora. An item whose
    blueprint is gone moves too. Only where it is held changes. An item
    in the backpack has a place in its grid, and an equipped item has
    its slot.
  - A held item's window stays on its item while items are added,
    removed, or moved before it (Undo and Redo too). It follows the item
    when the item is moved (to a slot, the backpack, or another object),
    and when the creature window's **Cancel** sets its lists back. It
    keeps its page as it was (its scroll, what is being typed in a
    field). It closes when the item is removed, as a placed object's
    window does when the object is deleted.
  - In a narrow window (as one opens beside the area), each slot shows
    its name over the item's name, beside a smaller icon, with Equip
    over Remove. Thus the item's name stays in sight. If a name is too
    long for the space, Moonglow cuts it short, and the tooltip shows
    it whole.
  - You can also drag items:
    - from the palette onto a slot (equipped there, if it goes in the
      slot) or onto the backpack (added);
    - from the backpack onto a slot;
    - from a slot onto the backpack, or onto another slot it goes in.
  - If you put an item in a slot that holds one (dropped there, or with
    the Equip beside it), the item that was there goes to the backpack,
    as it is, in the same step, as Aurora does. Two rings are not
    swapped.
  - If you drop a weapon on the Secondary Weapon slot while the Primary
    Weapon slot is free, it goes in the primary, as in Aurora. A torch goes in the secondary only, so a torch goes in the
  secondary. Thus a weapon dragged there from the primary stays in the
  primary. Moonglow still asks about a missing feat.
  - A right-click on an item anywhere offers the same commands:
    **Find in Palette**, **Equip** (in a creature's backpack) or **To
    Backpack** (on a slot), **Cut**, **Copy**, **Paste** (not on a slot),
    **Remove**, and last, as in Aurora's menus, **Properties**. On the
    palette's items, it offers **Add to Backpack**, **Equip**, and
    **Properties**. Properties opens the item's blueprint. You can edit
    the module's blueprints and view the game's.
  - **Find in Palette** chooses the item's blueprint in the page's item
    palette (at the left of the slots, or over them in a narrow window).
    It looks in the standard palette first, then in the custom one. It
    opens the blueprint's category, scrolls the tree to it, and clears
    any search that hides it. It is grayed out if the blueprint is in
    neither palette, for example because the blueprint was removed or
    comes from a hak that the module does not use.
  - A placeable's and a store's items have Find in Palette too. Their
    palette rows have Properties. They also take an item dragged from
    the palette.
- **Between inventories, and within one:**
  - Drag an item from one object's inventory (a creature's backpack or
    equipment, a placeable's contents, a store's page) onto another's
    list or a creature's slot to move it there, as it is. Onto a store,
    it goes to the page its kind goes on (see [Stores](#stores)).
  - Hold Ctrl when you release it to copy it instead: a copy of it as
    it is. From the game's blueprint, shown for viewing, it is always a
    copy.
  - An item carried from a placed object to a blueprint is made from
    its blueprint there, because a blueprint holds only that. The same
    is true the other way round.
  - Drag a row onto another row of its own list to move it to that
    place.
  - **Copy**, **Cut**, and **Paste** carry an item from any inventory to
    any other, in any module open after it, as a drag carries it.
    - **Copy**: on a row's right-click menu, or Ctrl+C with the pointer
      over the row.
    - **Cut**: on the menu, or Ctrl+X. The item is copied and taken
      out, in one step.
    - **Paste**: on the menu, **Paste (n)** in the list's heading, or
      Ctrl+V over the list.

    A placed object's own item pasted into a placed object is itself
    (its own name, tag, properties). Between a placed object and a
    blueprint, it is made from its blueprint.
  - If you equip an item and the creature does not have the feat for it
    (a weapon proficiency, an armor weight), Moonglow asks whether to
    give the creature the feat.
  - If the creature cannot wear an equipped item, a warning icon marks
    the item in its slot, and its tooltip says why. The game takes the
    item off, into the backpack, when it loads the creature (placed in
    an area or made from its blueprint). `ActionEquipItem` does not put
    it on. Thus the area view and the creature's preview leave it off
    too.
  - The creature can wear an item when two conditions are true. First,
    it has one of the feats that the item needs (on its Feats page).
    Second, for each kind of Use Limitation property that the item has,
    the creature fits one of them: one of its classes, its race, or its
    alignment (an Alignment Group or a Specific Alignment: either kind
    fits). An item's worth and the creature's level do not matter.
  - You can mark a store's items **Infinite** (a column of its
    Inventory).
- **The keys:** an inventory's contents (a placeable's, a store's page,
  a creature's backpack) and a creature's equipment are one stop of Tab,
  after the palette's Find, its tree, and Add Item. A row's own buttons
  (Remove, Infinite, Equip) are not stops of their own. With the
  keyboard there:
  - the arrows choose a row;
  - **Delete** removes the rows selected, in one step. On the equipment,
    it unequips the slot at the cursor;
  - **Space** turns a store item's Infinite on or off. On several rows
    selected, it sets them all in one step;
  - **Shift+F10** opens the row's menu (Cut, Copy, Properties, and so on)
    under it.
- **Several items at once:** Ctrl+click adds an item to the selection
  (or takes it away). Shift+click selects the items from the item
  clicked last. This works in any inventory: a creature's slots and
  backpack together, a placeable's contents, or a store's page.
  - If you drag one of the selected items, or Copy or Cut it, all of
    them go, in their order (a creature's slots first, then its
    backpack). Each goes as it is, in one step that says how many
    (**Move 3 items**, **Paste 3 items**, **Cut 3 items**). While you
    drag them, the number shows beside the pointer.
  - An item that is not selected is dragged, copied, or cut alone.
  - Onto a list, they all go in. Each goes at the first free place
    after the items before it.
  - Onto a row of their own list, they move together before it.
  - Onto a creature's own backpack, the items from its slots come off
    into it.
  - Onto a creature's slot, one item goes in the slot. That is the item
    the drag began on, if it goes there. Otherwise it is the first of
    them that goes there. The slot's own rules apply, including the free
    primary weapon slot and the missing feat question. The rest, if they
    come from another object, go to the backpack after what the slot
    held. The creature's own items stay where they are.
  - If none goes in that slot, nothing changes, and the Log says so.
  - (Aurora selects one item at a time.)
- **Dropable and Pickpocketable:** under the palette, as in Aurora's
  inventory, **Options** shows the item selected (**Selected item**) and
  its **Dropable** and **Pickpocketable** boxes.
  - The boxes are grayed until you click an item, equipped or in the
    backpack.
  - Ctrl+click adds an item to the selection (or takes it away).
    Shift+click selects the items from the item clicked last. The boxes
    then set every item selected, in one step. They show a dash where
    the items differ.
  - A dropable item is left on the creature's remains when the creature
    is killed (the script function `GetDroppableFlag`).
  - A pickpocketable item can be stolen from the creature with Pick
    Pocket (`GetPickpocketableFlag`).
  - Neither is set on a new item, and the game reads them so. A box set
    is written as the byte 1 in the item's `Dropable` or
    `Pickpocketable` field. A box cleared leaves the field out. This is
    how Aurora writes them.
  - The same Options are on a placed creature's Inventory, for the items
    it holds.
  - A placeable's and a store's inventories have no such boxes, because
    Aurora writes the fields only for a creature's items.
- The **Creature Wizard** makes a creature from a race, classes and
  levels, gender, appearance, portrait, faction, and name. It levels
  the creature as the game's packages level it.
  - Its appearances are pictures, narrowed by **Find**.
  - Its portraits are the race's and the gender's, in the table's order,
    with the module's own among them, as Aurora's wizard lists them. For
    a race with none of the gender, such as a monster's, it lists those
    of no gender.
  - **All portraits** offers every creature's portrait, not only the
    race's.
  - Its categories are the custom palette's. There are no Familiars or
    Summoned Monsters, as in Aurora.
  - Its Name page takes a ResRef and Tag of your own.
- **Portraits…** chooses the portrait from the game's portraits.
  - **Select Portrait** shows **Characters and Creatures**, **Placeable
    Objects and Doors**, or **Plot Characters**, narrowed by **Race**
    and **Gender**. The chosen portrait shows large at the right.
  - It opens at the portrait that the object has. Its portraits are in
    rows that fill the space. The space left over goes between them.
    They are in a well with its scroll bar.
  - A click chooses one. The arrow keys, Home, End, Page Up, and Page
    Down move the choice.
  - **OK** (or Enter, or a double-click) takes it. **Cancel**, Esc, or
    the close button leaves the portrait as it was.
  - The count is at the left of the footer.
  - The Creature Wizard's appearances and portraits are laid out in the
    same way, and the arrow keys choose there too.

### Items

An item's editor has these pages:

- **General**: name, base item, cost, charges, stack size, plot,
  stolen, cursed, and identified, and the base item's statistics.
- **Appearance**: this depends on the base item. It is a model, three
  weapon parts, or the armor's parts and colors. The page shows the
  inventory icon as the game shows it:
  - A DDS icon's rows show as they are stored, with its first row at
    the bottom, as a TGA icon's rows do.
  - An icon that is only a DDS, with no TGA of its name anywhere, shows
    as the red cross that the game shows for it.

  You can also choose a model, and each of a weapon's three parts, by
  picture:
  - A model by the item's icon as it would be with each model. Each
    picture shows what of the icon is drawn, at most 128 points tall.
    Each is in a cell as large as the largest picture drawn, so the grid
    stands in even lines and columns.
  - A weapon's part by that part alone, as large as it is in the icon.
  - A part that has a model and no icon by its number.

  You choose an armor's parts by **Pictures of**, under their lists:
  - It shows the part chosen in the row of part buttons there. The torso
    is first. Each picture is named by its number. A torso's picture
    has its armor class under it.
  - It shows two rows of pictures at a time. Each picture is one of the
    part's models alone, as the body shown wears it, in the armor's
    colors.
  - It opens at the armor's own part.
  - A click gives that part to the armor. The thighs, shins, and feet
    change on both sides together.

  The item's model shows in the Preview panel beside the editor, and
  follows each change.
  - An armor or a cloak is shown on a man. With **Shown on › Female**,
    it is shown on a woman. An armor's inventory icon is then the one
    that a woman's inventory shows. (The game has no woman's icon of a
    cloak.)
  - Shown on is Tools › Options › General's **Show armor and cloaks on a
    woman**. Moonglow keeps it when it closes. Inventories, a store's
    pages, the palette's pictures, and its Preview also show armor and
    cloaks in that way.
  - Under it, **Race** and the phenotype choose the body in the same
  way. The body is a player race's body. Moonglow draws its models, and
  shows the icons as they are.
  - If the game has no model of an armor's part or a cloak for that
    body, the page names the part, "No model made for this body", and
    Moonglow does not draw it. That is what the files have. It is not a
    promise of what the game draws in its place.
  - A human woman's cloak that has no model of hers is shown as a man's
    cloak, and the line says so.
  - A helmet shown alone has one model for everyone, and does not
    change.
- **Properties**: the item properties that its base item allows, with
  their parameters.
  - **Search** over the list finds a property or one of its choices
    (for example, a spell of Cast Spell), by every word typed. When you
    type, every property with a match opens. You can close a property
    again while you look. When you clear the search, each property is
    open or closed again as it was before.
  - The list is a tree of one Tab stop. **Right** and **Left** open and
    fold a property's choices. **Enter** or a double-click adds the
    choice selected.
- Variables, Visuals, Description, and Comments.

Moonglow calculates the item's cost again with every change, as the
game calculates it. A stack can be larger than its base item's limit.
(Aurora stops at the limit. The game keeps the stack whole.) Charges go
up to 250, the most that the game reads.

An armor's part lists offer the rows of its parts_*.2da that have an
`ACBONUS`, as Aurora's lists do. Every part's list also offers
**0 (none)** first, which the game's tables mostly leave out. This is an
armor with no part there. As in the game, the wearer's own body part
then shows there. (The preview's man or woman shows bare skin.) If a
creature's own part is 0 as well, nothing shows there. A creature's body
parts offer 0 (none) in the same way, on its Appearance page. An armor
whose torso has no `ACBONUS` (a torso of 0) is clothing, as the game
has it: armor class 0, 1 lb, and priced as armor class 0.

An armor's **Part colors** (under its colors on the Appearance page)
give one part a color of its own. Choose the part, then a color for any
of its six channels.

- A channel left at **Default** takes the armor's color. **Reset**
  returns a channel to it.
- Parts with colors of their own are marked `*` in the list.
- The preview shows them. A creature that wears the armor shows them.
  The armor's inventory icon shows them too, on a part's piece of the
  icon, as the game's inventory shows it.
- Aurora has no page for these. (The game added them for scripts.)
  Moonglow keeps the part colors that an armor already has.

The lists of colors, for a creature and for an item, have a color for
each row of the palette texture (`pal_cloth01` and the others).

- The game's palettes have 176 rows, 0 to 175.
- A palette of your own can have up to 256, and the game draws them too.
  (A script's `SetColor` and `CopyItemAndModify` stop at 175.)
- The rows are those of the palette that the game would load. If you
  replaced the palette, they are yours. Thus a shorter palette lists
  fewer colors.
- A color past the palette's last row, set by another program, keeps
  its number. The list shows that number until you pick another color.
  Moonglow draws it gray. What the game draws for a color past a
  shorter palette's last row is not known.
- With the list focused, the down arrow, Page Down, and End leave such
  a color as it is. The up arrow and Page Up step back from it into the
  list. Home goes to the first color.
- A part's list ends at 254, because a part's color of 255 is none and
  shows as Default.

### Placeables and doors

A placeable's or a door's editor has these pages:

- Basic: name, appearance, initial state, hit points, saves, plot,
  static, usable, and has inventory.
- **Lock**: locked, key, and DCs.
- **Trap**.
- **Area Transition** (a door's): where it leads. It can lead to a door,
  an area transition trigger, or a waypoint.
- Scripts, Advanced, Variables, Visuals, Description, and Comments.

A placeable's **Inventory** page comes after Basic. If **Has
inventory** is checked, the page holds what the placeable holds. If it
is not checked, the page says that there is no inventory. A placeable
can have an inventory without being usable. Then players cannot open
it, but scripts can reach what it holds. The Inventory page puts the
item palette beside the contents, as a creature's does (see "The
editors").

**Setup Area Transition…** is on a door's or an area transition
trigger's Area Transition page. It sets up where the object leads, as
Aurora's does.

**Go To**, beside **Destination tag**, goes to the object that the
transition leads to. It is only on the page of a placed door or trigger.
A blueprint is in no area, so its page does not have it.

- It finds the object as Go to Destination in the area view's menu does
  ([Areas](04-areas.md#selecting-and-arranging-objects)): a door for
  **Door**, else a waypoint, with the tag letter for letter.
- The area of the object opens in its view, or comes to the front. The
  object is selected and framed.
- If more than one object has the tag, Go To opens the same list as the
  menu, with the object that the game takes first.
- If no object has the tag, or the tag is empty, Go To is gray.
- If you edit several objects together and their destination tags or
  types are different, Go To is gray. There is not one place to go to.
  Go To is also gray for more than 64 objects together, because Moonglow
  does not compare that many.

- Choose the **Target area**. When the list has more than 30 areas,
  type any part of the displayed name or ResRef in **Filter**. Case
  and accents do not matter. Click a match or use the arrow keys and
  press Enter to choose it. Escape clears the filter, then closes the
  list. In shorter lists, type the start of a name to jump to it.
- Then click the destination on the area's map
  ([Minimaps](04-areas.md#minimaps)). The map shows a door as a blue
  square, an area transition trigger as an orange diamond at the middle
  of its outline, and a waypoint as a green dot. The window names the
  object under the pointer beside it.
- Or choose it in the lists of the area's doors, triggers, and
  waypoints with tags, beside the map. Each row shows the object's tag
  (which the transition names), with its name beside it.
- The lists show every area transition trigger, linked or not, except
  the object itself. Generic and trap triggers lead nowhere, and are
  not listed.
- Two objects with the same tag are two rows. The row that you pick is
  the one that is linked.
- The areas are listed by name.
- **All**, **Doors**, **Waypoints**, and **Triggers** choose what the
  map and the lists show.
- Drag the window's edges to size it. The lists take the space.
- The window opens on the destination that is set, if there is one.
  For a trigger, that is the destination whose waypoint it names.

**Connection type** chooses which ends are linked:

- **Both Ways** (the default): each leads to the other.
- **Current To Target**: this door or trigger leads there. The target
  stays as it is.
- **Target To Current**: the target leads here. This one stays as it
  is.

What leads to a door names the door's tag (**Destination is a** Door).
What leads to a trigger leads to that trigger's **waypoint**
(Destination is a Waypoint). The waypoint is tagged `WP_` and the
trigger's tag. It stands at the middle of the trigger's outline, facing
north. OK makes it in the trigger's area, as Aurora does. But if a
waypoint of that tag already stands inside the trigger's outline (from
an earlier run), OK uses it again. A door gets no waypoint.

If the target is a waypoint, only this end leads to it, so Both Ways
and Target To Current are grayed. They are also grayed for a blueprint
and for several objects edited together, because these have no one
place to be led back to. They are also grayed for an object without a
tag.

Under the lists, the window says what OK will do:

- the waypoints that it makes or uses again;
- a tag that is still its blueprint's. Other objects can share that
  tag, and the transition would lead to whichever object the game finds
  first;
- a link that OK replaces. The object that it led to stays as it was;
- an area that is read-only, in a project that keeps the areas of other
  builders so. OK is grayed while the connection chosen would change
  that area. You can still choose a connection that leaves it alone.

**OK** (or a double-click) writes both ends and the waypoints at once,
as one step to undo. Cancel changes nothing. If you then close the
Properties window with Cancel, the transition stays as it was set up.
Undo takes it back whole. Moonglow checks the waypoints made for
duplicate tags, as it checks any object placed.

If you check **Static** on a placed placeable, Moonglow takes its
visual transform off, as Aurora does. The transform is its scale,
rotations, and offsets from Adjust Location or the rings. The reason is
that the game draws a static placeable without one. This is the same
step as Static, for each placeable edited together. Undo puts the
transform back. If you uncheck Static, no transform comes back.

A placeable's Advanced page has **Illuminated**. It sets whether the
placeable's light is on when the game loads it. Scripts read and change
this state with `GetPlaceableIllumination` and
`SetPlaceableIllumination`.

- Aurora does not show it. The game keeps it in a field of its own
  (`LightState`). Moonglow writes that field only after you change the
  box. Thus a placeable that you leave as it is stays lit, as it always
  was.
- The light that it turns on and off is its appearance's light
  (placeables.2da's `LightColor`): a brazier, a lamp post, the invisible
  "Light" placeables. The light nodes of the placeable's own model shine
  either way, as they do in the game.
- When it is off, the area view and the preview draw the placeable
  without that light. An invisible light's sun in the area view turns
  gray.
- The game does not light an appearance without a light, whatever the
  box says. You can set the box all the same (it is on unless you
  uncheck it), for a time when the appearance's row gets a light.

A **static** placeable does not reflect its appearance's environment
map (placeables.2da's `Reflection`) in the game. It also does not
reflect it in the area view or the preview. The alpha of its textures
is their transparency, as for any placeable without a map. It keeps a
texture's own map (a TXI's `envmaptexture`).

A placeable that is not static reflects its appearance's map. A map of
`default` is the game's `chrome1` (silver), wherever the placeable
stands, as in the game. It is not the area's map (in the rural
interior, `tin01`, a copper brown), which a creature's appearance
reflects. A texture's own `envmaptexture default` reflects the map that
its placeable names. If the placeable's map is `default` or none, it
reflects the area's map, as in the game.

The faction lists leave out the PC faction. These lists are on a
creature's Basic page, and on a placeable's, a door's, a trigger's, and
an encounter's Advanced page. The PC faction is only for the players,
and the game puts a creature of it in Hostile.

- An object that already has it keeps it, shown as "PC (not for
  objects)", until you pick another faction.
- Verify Module warns of it.
- Verify Module also warns of an object with no faction at all,
  which the game reads as the PC faction. Verify Module does not warn of a
  trigger with no faction, because Aurora writes faction 0 for a trigger
  whose blueprint has none.

### Triggers and encounters

A trigger's editor has these pages: Basic (generic, area transition,
or trap), Area Transition, Trap, Scripts, Advanced, Variables, Visuals,
and Comments.

An encounter's editor has these pages:

- Basic:
  - difficulty and spawn option;
  - the fewest and the most creatures it spawns, 1 to 8. If you type a
    minimum above the maximum, the maximum goes up to it, as Aurora's
    does;
  - respawns;
  - on a placed encounter, its **Outline color** in the area view. This
    is Moonglow's own field (see [Areas](04-areas.md)).
- **Creature List**: from the creature palette, with unique creatures
  marked. To open a creature's blueprint, right-click a palette row and
  choose **Properties**.
- Scripts, Advanced, Variables, and Comments.

### Stores

A store's editor has these pages:

- Basic: name, sell markup and buy markdown, identify price, stolen
  goods, the most it pays for an item, and its gold.
- The **Inventory**.
- Advanced and Variables.
- **Restrictions**: base items that the store will not buy, or will
  only buy.
- Comments.

The Inventory has the item palette beside it, as a creature's does
(see "The editors"). It stands in the store's pages: Armor, Weapons,
Potions & Scrolls, Rings & Amulets, and Miscellaneous. If the column is
too narrow for one row of their tabs, the tabs go onto more rows. In a
short window, where the tabs and the list are taller than the column,
the column scrolls, and the list keeps all of its height.

- Each item can be infinite.
- Each item is listed with what the store sells it for and buys it for.
  This is its cost at the store's sell mark up and buy mark down,
  rounded down, and 1 gp at the least, as Aurora's Inventory shows
  them. (The game adds a buyer's Appraise.)
- An item that you add, paste, drop from the palette, or drag in from
  another inventory goes on the page that its kind belongs on,
  whichever page is shown. (A sword dropped on Potions & Scrolls goes
  to Weapons.) That page is then shown.
- An item moved in from another store keeps its own infinite mark.
- When you reach the page's list with Tab or a click, **Space** turns
  the selected items' Infinite on or off. **Delete** removes them.
  **Shift+F10** opens the row's menu.

Wherever you add items from the item palette (a store's or a
placeable's inventory, a creature's backpack), the palette shows the
chosen item under the tree before you add it. On a wide page where the
palette stands over the contents, it shows the item beside the tree. It
shows the item's icon, base item, cost, weight, damage or armor class,
the level and Lore it needs, and its properties. When you type in its
**Find**, every category with a match opens. You can close a category
again while you look. When you clear Find, each category is open or
closed again as it was before.

### Sounds

A sound's editor has these pages:

- Basic: the sounds, the volume, and **Play** and **Stop** to hear them.
- **Positioning**: everywhere in the area, or from a place, with its
  distances.
- **Advanced**:
  - active;
  - play style: once, repeating, or seamlessly looping;
  - random or in order;
  - interval and its variation;
  - times of day;
  - pitch and volume variation.
- Variables and Comments.

### Waypoints

A waypoint's editor has these pages: Basic (name, tag, appearance, map
note), Advanced, Variables, Description, and Comments.

## Instances

An object placed in an area has the same pages as its blueprint. Open
**Comments** to leave a note about that particular object. For example,
two chests made from the same blueprint can have different notes. The
blueprint keeps its own comments.

You can comment on any of the nine kinds of placed objects, including
sounds and items on the ground. An item held in an inventory has no
separate area comment. Moonglow keeps the notes in the area's `.gic`
file. For a new object, Moonglow writes an empty `Comment` field even
if you leave the note blank. An encounter gets the field when you add
a note. Existing objects without the field can still take notes.

If the file is missing, you can still enter a note. Keep the file
with its area when you copy module files. A comment travels with its
object when you cut or copy it and paste it into another area.

When you select an object, the pages show in the **Properties**
panel. This panel is the lower section of the Right Dock, under the
Palette and the Preview. It is there with every area tool except Select
Tiles, whose lower section is Tile Properties.

- The header says what is shown ("Placeable", "3 placeables").
- The pages are the icons down the left edge of the panel. Moonglow
  keeps the page shown for each type of object.
- In the narrow space of the panel, an Inventory page puts its item
  palette over what it holds.
- There is no OK or Cancel. Each change is the module's immediately. It
  is one step that **Edit › Undo** (Ctrl+Z) takes back.
- If you select several objects of one type, you edit them together.
  Moonglow sets each field you change on each object. ≠ marks where
  they differ.
- A selection of several types says so, and shows no fields.
- With nothing selected, the panel says how to choose: "Click an object
  to see its properties here, or drag a box over several of one type."
- With the start location selected, the panel says that its menu's
  **Adjust Location…** places it exactly.
- In an area that another builder holds, in a project that keeps those
  areas read-only, you can only look at the fields.

A double-click on an object in the area's view shows the Properties
panel in front, with the Right Dock unfolded on it. In a window under
1400 points wide, the Properties tab is between Palette and Preview.
The double-click selects the object, whatever key is held. (A second
click with Ctrl would take it out of the selection. A double-click
keeps it, with the others.) A double-click on its row in the module
tree or the Outliner goes to the object instead. A third click opens
its Properties in a tab or window, as described below.

**Hide Properties** is the × at the end of the panel's header. It hides
only the Properties pane, until **View › Properties Panel** brings it
back.

In the narrow space of the panel, the pages fit its width:

- The fields fill it.
- Scripts and conversations stay compactly aligned, with their **…**
  and **Edit** on one line.
- A page's tables put their columns under one another. For example, a
  creature's ability scores show each total and bonus as "12 (+1)",
  with the racial modifier in the tooltip.
- With the keyboard on the pages' icons (F6), Up and Down show the page
  before or after.

In the wide layout (a window 2560 points wide or more, [The main
window](02-main-window.md)), the panel hides while nothing editable is
selected, after the click is over.

- In **Two Columns**, its column goes, and the area gets that width
  back.
- In **Stacked**, the palettes take the full height of the dock.
- In **One Tab Bar**, its tab leaves the bar.

In its own full-height column (**Two Columns**), the panel shows every
page on one scroll instead. Each page is under its heading, in the
order of the icons. The icons are its index:

- The page at the top is marked.
- A page that you click comes to the top. If you click the page at the
  top again, its heading comes back.
- The wheel scrolls through all the pages.
- Tab goes from page to page, and Moonglow scrolls the field it reaches
  into sight.
- Moonglow draws only the pages in sight.
- Moonglow keeps the page at the top for each type of object, as it
  keeps the page shown in a narrower window. Another chest shows the
  place where you left the last one. A narrower window shows only that
  page.

**Stacked (Half-Height)** keeps the panel under the palettes at half
the height of the dock, with one page shown.

Three commands open the Properties window: **Open in Tab**, at the end
of the panel's header (under 1400, at its top); an object's
right-click › **Properties** (in the area's view, the module tree, or
the Outliner); and a triple-click on its row. The window is a tab or a
window, as Tools › Options › General › Open editors says. It has **OK**
and **Cancel**. While it is open, the docked Properties pane closes.
**Pop In**, beside Maximize/Restore on the window's bar (or beside OK
and Cancel on a docked Properties tab), puts the pages back in the Right
Dock.

If you change an instance, its blueprint does not change, and other
instances do not change. **Reuse › Add to Palette** (on its right-click
menu) turns an instance into a new custom blueprint. **Update
Instances** on a blueprint remakes its instances from it.
