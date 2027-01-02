---
type: Manual Page
title: Blueprints
description: Use the palette, Appearance Gallery, wizards, and editors to work with blueprints and placed instances.
tags: [manual, blueprints, palettes]
generated: { by: codex/gpt-6.3-astra, at: 2027-01-02T11:11:20Z }
status: stable
stale_after: 2027-03-13T00:00:00Z
sources:
  - id: object-identities
    resource: crates/mg-ui/src/blueprint/uuid.rs, crates/mg-module/src/instances.rs, crates/mg-corpus-tests/tests/engine_ee_fields.rs
    title: Editing and looking up object UUIDs
  - { id: appearance-gallery, resource: crates/mg-ui/src/appearance_gallery.rs }
  - { id: waypoint, resource: crates/mg-ui/src/blueprint/waypoint.rs }
  - { id: wizard, resource: crates/mg-ui/src/blueprint_wizard.rs }
  - { id: material-previews, resource: crates/mg-ui/src/preview_values/views.rs }
  - { id: model-view, resource: crates/mg-ui/src/model_view.rs }
  - { id: creature, resource: crates/mg-ui/src/blueprint/creature.rs }
  - { id: creature-wizard, resource: crates/mg-ui/src/creature_wizard.rs }
  - { id: parts, resource: crates/mg-ui/src/blueprint/part_gallery.rs }
  - { id: delete, resource: crates/mg-ui/src/palette_delete.rs }
  - { id: references, resource: crates/mg-ui/src/references.rs }
  - { id: choices, resource: crates/mg-ui/src/widgets.rs }
  - { id: transitions, resource: crates/mg-ui/src/blueprint/situated.rs }
  - { id: form, resource: crates/mg-ui/src/blueprint/mod.rs }
  - { id: visuals, resource: crates/mg-ui/src/blueprint/visuals.rs }
  - { id: shader-values, resource: crates/mg-render/src/game.rs }
  - { id: comments, resource: crates/mg-edit/src/comments.rs }
  - { id: inventory, resource: "crates/mg-ui/src/blueprint/inventory.rs, item_list" }
  - { id: item-cost, resource: "crates/mg-rules/src/items.rs, GameData::item_cost" }
  - { id: gear, resource: "crates/mg-rules/src/challenge.rs, GameData::gear_value" }
verified:
  - { by: codex/gpt-6.3-astra, at: 2027-01-02T10:31:46Z }
---

# Blueprints

A **blueprint** is an object template. When you place one in an area,
you make an **instance**, a copy you can change independently.

Blueprints include creatures (`.utc`), doors (`.utd`), encounters (`.ute`),
items (`.uti`), stores (`.utm`), placeables (`.utp`), sounds (`.uts`),
triggers (`.utt`), and waypoints (`.utw`).

## Palettes

The Palette panel of the Right Dock shows blueprints by type. Its header has
these items, from the top:

- **The types**: a row of icons for tiles, creatures, doors, encounters,
  items, placeables, sounds, stores, triggers, waypoints, prefabs, the
  game's invisible lights, and the start location. Click an icon to show
  that type. Hover over it to see its name. The name of the current type is
  under the row.
  - A pane narrower than the thirteen icons wraps them onto a second and a
    third row. A very narrow pane (under 300 points) has a dropdown with
    their names instead, with Standard and Custom beside it.
  - **Lights** lists the game's invisible lights. Click in an area to place
    one. Where [lights of any color and reach](04-areas.md#lights-of-any-color-and-reach) are turned on, Lights
    lists them too.
  - **Start Location** puts the module's start location where you next click
    in an area.
  - At the next start, the palettes keep the type shown last, the search text,
    and the open categories.
- **Standard** and **Custom**, beside the type's name: choose whose
  blueprints the palette shows.
- **The search**: the width of the pane, with a clear button.
  - It finds the blueprints that have every word you type in their name,
    ResRef, or tag, in any order (`chest secret`). If no blueprint has all
    the words, it shows close matches, with the letters in order (`lngswd`
    finds Longsword).
  - When you type, every category with a match opens, also one that gets a
    match later (you make, copy in, or rename a blueprint). You can close a
    category while you search.
  - When you clear the search, each category is open or closed as before. The
    List and the Gallery work the same way.
- **The list's toolbar**, directly above the list, in this order:
  - Two arrows that open and close every category.
  - The count of blueprints in the list, or of search matches.
  - The **List** and **Gallery** view buttons.
  - In the Gallery, the size slider for the pictures, which fills the space
    left.
  - **New…** makes a blueprint.
  - **More** has **Categories…** and **Refresh Palette**. For placeables and
    waypoints, it also has **All Appearances…**. If the project hides the game's
    blueprints, it also has **Show the Game's Blueprints**
    ([below](#the-games-own-blueprints-stock)).

  If less than 60 points are left for the slider (a Right Dock under about
  370 points), the slider gets its own row below.
- **Group by** and **Then by Category**, under the toolbar. Group by offers
  the palette's categories, the built-in **Source**
  ([below](#where-a-blueprint-comes-from-source)), and the project's groupings
  (below). In the very narrow pane, the two arrows are at the end of the
  Group by row instead.
- **Filter**, under Group by: shows only the blueprints of the groups that
  you choose ([below](#only-some-groups-filter)).

**Standard** and **Custom** list different blueprints:

- **Standard**: the blueprints of the game and of the module's haks, in the
  game's categories.
- **Custom**: the module's custom palette (`itempalcus.itp` for items, and
  so on), which the DM's Creator in the game and Aurora also show. It has the
  module's own blueprints, in the categories you give them. It also has every
  other entry in the file: a blueprint of a hak or of the override folder, or
  one that no longer exists. You can view those other entries, but not edit
  them. To make one the module's own, use Edit Copy.

### Grouped another way (Group by)

Each blueprint is in one category, set by its palette file. The game, the DM's
Creator, and Aurora show that category. A project can also have Moonglow group
the same blueprints another way, for example by what each one is (Tables,
Seats, Food) beside categories that are themes. Such a **grouping** does not
copy a blueprint or change a palette file. The team shares its rules in the
[project file](03-modules.md#palette-groupings) (`[palette.*]` in
`moonglow.toml`).

Choose **Group by** above the list: **Category** (the palette as it is),
**Source**, or a grouping of the project, by its title. When the palette is
grouped:

- **Each group** is a branch of the list, in the order of the project file (by
  name with `order = "name"`). It has every blueprint that falls in it, so a
  blueprint in two groups shows under both. **Other**, last, has the
  blueprints that no group takes. A group with no blueprint of the palette
  shown is not drawn: a group of creatures and placeables shows among the
  creatures only if it has creatures. Verify tells you which groups are empty
  everywhere.
- **Then by Category**, on unless you turn it off, keeps the palette's
  categories inside each group (Tables › Domains of Dread › Tavern), with only
  the group's blueprints. When off, a group lists its blueprints directly, in
  the palette's order.
- **The search** looks in the grouping. It opens the groups that have a match
  and leaves out the others, as with categories. The **Gallery** shows the
  same groups as pictures.
- **Rows work as in the categories**, in Standard and Custom:
  - Click to place, double-click to open, and right-click for the menu.
  - The arrow keys work. A blueprint shown twice is two rows, and the keys
    continue from the row you clicked.
  - You can drag a blueprint into an area. In Custom, you can also drag it
    onto a category inside a group to move it to that category.
  - Favorites and Recent work.
- Each type has its own Group by and Then by Category settings, kept for the
  next start. Each grouping remembers which of its groups you left open.

Moonglow calculates the groups when the palette or the project's rules change,
not when it draws the list. The 14,665 placeables of a large module's palette
take a few hundredths of a second. `mg find --palette-group Kind/Tables` lists
the blueprints of a group on the [command line](11-command-line.md).

### Where a blueprint comes from (Source)

Every project has the **Source** grouping, with no rules to write. It groups
each blueprint by the place that gives the game its file:

- **Game**: the game's own files (its archives and its patch).
- **Haks**: a hak of the module, or the content that a server publishes for
  NWSync.
- **Module**: the module, also for a blueprint with the ResRef of a game's
  blueprint.
- **Override**: a folder over the game's files: the override folder, a Steam
  Workshop item, or the development folder.
- **Other**: no file gives the blueprint (a palette entry of a blueprint that
  no longer exists).

Group by and Filter offer Source in every palette. In the Filter, **Source:
Haks** shows only your haks' blueprints, and **Source: Game** finds the game's
blueprints in a custom palette. A project grouping with the id `source` or the
title Source replaces the built-in one. `mg find --palette-group Source:Game`
lists the same blueprints on the [command line](11-command-line.md).

### The game's own blueprints (stock)

Set `stock` in the [project file](03-modules.md#palette-groupings) under
`[palette]` to help builders distinguish project blueprints from the game's.

- `stock = "show"` (default) lists both together.
- `stock = "mark"` adds a small **game** mark after each stock name or at
  the top left of its Gallery picture.
- `stock = "hide"` excludes stock blueprints from the palette, search,
  Filter, and Group by counts. Empty stock categories disappear. Under
  Group by, the palette says **The game's blueprints are hidden**.

**More › Show the Game's Blueprints** reveals them until you click again or
close Moonglow. **Find in Palette** on a placed stock object also reveals
them and adds a log entry. The project's setting stays unchanged.

Hiding leaves placed objects alone. Editor pickers still list stock
blueprints so you can keep references such as a store's items or an
encounter's creatures. With `stock = "hide"`, [Verify](09-build-and-test.md#verify-module)
warns about each placed stock object (`stock-blueprint`).

### Only some groups (Filter)

**Filter** shows only the groups that you choose. It offers Source and each
grouping of the project for the type shown, and you can choose from more than
one. For example, Kind: Tables and Property: Large shows the large tables.

1. Click **Filter** to list each grouping, its groups, and **Other**.
2. Click the groups that you want. Each group shows how many blueprints you see
   if you choose it.
3. Click outside the list to close it.

The palette then shows:

- **The blueprints in a chosen group of each grouping used.** Two groups of one
  grouping (Tables and Seats) show the blueprints of both. Groups of two
  groupings (Tables and Large) show only the blueprints in both.
- **Other** can be chosen too. Kind: Other shows what no group of Kind takes.
- **A chip for each chosen group**, after Filter. Its cross takes the group
  out. **Filter** shows how many you chose, for example **Filter (2)**.
  **Clear Filter**, at the end of the list, takes them all out.
- **The count**: the toolbar shows how many of the palette's blueprints you see
  (`25 of 31346 items`). Each category and group counts what it shows.

With the rest of the palette:

- **Group by** groups what passes the filter. A blueprint in two groups shows
  under both, even if you chose only one of them in the filter.
- **The search** looks only in what passes.
- **The Gallery**, the arrow keys, the right-click menu, and drag work as usual.
- **Favorites** and **Recent** show only what passes.
- If the filter hides the blueprint that you are placing, you can still place
  it.
- Each type has one filter for Standard and Custom, kept for the next start.
- If a chosen group leaves the project (renamed or removed by a change to the
  rules or the list), its chip is grayed and matches no blueprint. If it was
  your only group of that grouping, the palette is empty, and the list names
  the groups you chose, with **Clear Filter** below.

A filter change uses the groups already calculated. With TDoD's 31,346
placeables, it takes about two thousandths of a second. `mg find` with more
than one `--palette-group` lists the same blueprints on the [command line](11-command-line.md).

### Custom palettes and categories

**The custom palettes change only where you change a blueprint.** A save
leaves a palette, and its nasher JSON file, byte for byte as it is, unless a
blueprint of its type was added, changed, renamed, or deleted since the module
was opened or saved. This includes changes made outside Moonglow in a module
folder or nasher project. For example, a `.uti` copied into the folder shows
in the list when Moonglow reads the folder again, and the changed palette is
unsaved work. Then only that blueprint's entry changes, as Aurora changes it:

- A new blueprint goes into its category.
- If an edited blueprint's name or category no longer matches its entry,
  Moonglow corrects the entry and moves it to its category. A matching entry
  stays as it is (a name from the talk table stays a `STRREF`).
- A deleted blueprint's entry goes, unless a hak still has the blueprint.
- A renamed blueprint keeps its entry where it is.

Moonglow also writes entries as follows:

- As Aurora's save does, it puts the category that receives an entry in order
  by name. Entries with the same name keep their order, and the new entry goes
  after them. Other categories keep the order in the file.
- A new entry for a talk-table name is its `STRREF`, as Aurora's Build writes
  it. (Aurora's Edit Copy writes the text.)
- As Aurora's save does, it gives every creature entry the challenge rating and
  faction of its blueprint. If you rename a faction, or change a creature of a
  hak, Moonglow updates its entries to match.

All other entries keep their fields, name, and place. Moonglow never removes
the entries of a hak's blueprints. Unlike Aurora, a save does not sort every
category or drop fields that it does not know, so a commit has only your
changes. The command line keeps palettes the same way: `mg set`, `mg apply`,
`mg import`, `mg replace`, `mg rename`, and plugin commands run with `mg plugin
run` update the entries of the blueprints they change before they save.

**Refresh Palette** (under **More**) makes the custom palette of the type
shown again from the blueprints of the module and its haks, as Aurora's does.
Undo takes it back. Use it for entries left stale by another tool, a merge, or
files changed while the module was closed. Build › Build Module… with
**Palettes** does this for every type.

**Remove from Palette** is on the right-click menu of an entry whose blueprint
is not the module's: it is in a hak or the override folder, or no longer
exists. It removes only the entry, and the blueprint stays. Undo puts the
entry back.

The right-click menu of a blueprint, a category, or the space under the list
offers **New Creature…** (or the kind shown), which opens the New… wizard. In
Custom, a category, a group, and the space under the list also offer **Add
Category…**. It opens the Categories window (below) with the keyboard in Name.
The new category goes beside that category, in that group, or at the top. Type
its name, click **Add Category**, then OK. A project's own groups (Group by)
do not offer this command.

**Delete Category** is on the right-click menu of a category that the module
added (in its own list, but not in the game's or haks'). The game's categories
do not have it. If none of the module's blueprints are in the category,
Moonglow deletes it at once. If some are, it asks first:

- The question says how many blueprints move, and where. A group holds no
  blueprints, so they cannot go to the category's group.
- Moonglow chooses the first other category of that group (or of the list, if
  the group has no other). You can choose another.
- **Delete** moves the blueprints and deletes the category. **Cancel** changes
  nothing. One Undo puts back the category and each blueprint's category.

To delete a group, use **Remove** in the Categories window (below). If that
window has changes, click OK or Cancel there first.

**Categories…** (under **More**) edits the categories for the blueprints of
the type shown: **Add Category**, **Add Group** (a branch that holds
categories), **Rename**, and **Remove**, in the chosen group or at the top. It
starts with the game's categories. Your first change gives the module its own
list (`placeablepal.itp` for placeables, and so on), which is the palette
skeleton that content packs ship in their haks. The blueprints' Category lists
and the custom palette follow it. A new category takes the next free number,
up to 255 categories in all. A removed category's number is used again only
when the later numbers are taken.

- **Drag a row** to move it. Drop it on:
  - the upper half of a row, to put it before that row;
  - the lower half of a row, to put it after that row;
  - a group, to put it into that group.

  Hold the row near the top or bottom of the list, or use the wheel while you
  hold it, to scroll. The module's categories show in your order, in the
  palette and in the blueprints' Category lists. The game's categories show by
  name, as in Aurora. If **Tools › Options › General › List a blueprint's
  categories alphabetically** is on, the Category lists are alphabetical, and
  the palette keeps your order.
- A renamed category keeps its blueprints. If you **Remove** a category that
  has blueprints of the module, Moonglow asks where they go. Choose a category
  and **Move and Remove**, or choose **Keep It**. OK then moves and removes, as
  one step to undo. Cancel moves nothing.
- Moonglow writes a name as the game reads text in its language (Tools ›
  Options › Language), so the DM's Creator shows it as you typed it. It refuses
  a name with letters that this text cannot hold, and tells you. To name a
  category in each player's language, as the game's categories are, use a
  talk-table line:
  - **StrRef** and **Name by StrRef** take the number of a line. Its text shows
    beside it.
  - **Move Name to Talk Table** names the category by a new line in the
    module's talk table, with the name you typed. Translate that line in the
    files of the table's other languages.

  Moonglow adds the line when you click OK, if a category still uses it.
  Cancel adds none. Until then, the list shows the name. If you move several
  names at once, each gets its own line.
- **Use the Game's Categories** drops the module's list.
- Aurora also reads custom categories from palette files in a module, so these
  should show there as they are, with each level by name.

**New Palette…** (in the Categories window) starts the list of categories
again, from one of these:

- **Nothing**: one category, "Unsorted". You can type another name in **First
  category**.
- **The game's categories**: the list from the game and the haks.
- **A skeleton file**: **Choose File…** takes a skeleton (`placeablepal.itp`
  for placeables, and so on), or a module (`.mod`) or hak that has one.
  **Choose Module Folder…** takes a module kept as a folder. Moonglow keeps
  the file as it is. It refuses a file of another type, or with blueprints in
  it (a standard or custom palette), and says why.

The module's blueprints of the type keep their category numbers. A blueprint
whose number is not in the new list moves to its first category. Before you
click **Make**, the window says how many move, and where. If you start from the
game's categories, none move. The window then says how many are in categories
that the game does not have. These leave the custom palette, as with **Use the
Game's Categories**. Hidden blueprints (category 255) stay hidden. The haks'
blueprints do not move: they are not in the custom palette if the new list does
not have their category.

If the module already has its own list, the window says that New Palette
replaces it, and **Make** asks first: **Replace** continues, and **Cancel**
changes nothing. If the Categories window has changes, click OK or Cancel there
first.

**Make** keeps the new list in the module and moves the blueprints, as one
step. Undo puts back the list and each blueprint's category. The Categories
window then shows the new list, and the custom palette follows it when you
save. The Standard palette does not change. Aurora reads a list made from
nothing or from a file, with its moved blueprints, as Moonglow makes them.

### Choosing, placing and the keys

Click a blueprint to place it in an area, or drag it there. Its tooltip shows
the ResRef and tag, plus a picture for creatures, doors, items, and
placeables. For other types, it shows useful facts: a sound's sounds, a
trigger's kind, an encounter's creatures, a store's prices, or a waypoint's
map note.

Each row is one line. Moonglow cuts short a name too long for the pane. Hover
over it to see the full name with ResRef, tag, and challenge rating, or widen
the pane.

**Favorites** and **Recent** are at the top of each palette. To add a
favorite, right-click a blueprint › **Add to Favorites**. Recent holds the last
dozen blueprints you placed. Moonglow keeps both between sessions.

To move a custom blueprint to another category of the custom palette, drag it
onto that category.

**The arrow keys** work after you click in the palette, as in Aurora:

- **Up** and **Down** go from row to row, and select a blueprint as a click
  does.
- **Left** on a blueprint goes to its category. On a category, it closes it, or
  goes to the category that it is in.
- **Right** opens a category. On an open category, it goes into it.
- **Enter** opens the blueprint's editor, as a double-click does (a standard
  blueprint opens for viewing). On a category, it opens or closes it.
- **Home** and **End** go to the top and the bottom of the list.

While the keys are on a category, you still hold the selected blueprint. The
palette keeps the keys, wherever the pointer is, until the pointer is back in
an area's view. There, they move the camera again. Ctrl+F goes to the search.
In the search, Escape clears what you typed, and Escape again, or Down, goes
back to the list. W, A, S, and D always move the camera.

### List and Gallery

The **List** and **Gallery** view buttons choose how blueprints show.
**Gallery** is a grid of pictures, to choose by eye. It has pictures for
creatures, doors, items, and placeables (the types with a model), and for
waypoints, which show by their flags. Moonglow keeps the setting.

In the Gallery:

- The **size** slider is after the view buttons (see [Palettes](#palettes) for
  a narrow pane). It shares the Appearance Gallery's size, which Moonglow
  keeps. The pictures grow to fill the pane.
- Each category heading says how many blueprints it has.
- The name is under each picture, on up to two lines. A longer name ends in an
  ellipsis. Where Options show them, the ResRef or challenge rating is on a
  third line.
- You click, drag, and right-click a picture as you do a name.
- To use the keys, click a picture or a category, or press Down from the
  search. Then:
  - Up and Down go one row of pictures.
  - Left and Right go one picture. Left from the first picture goes to its
    category.
  - Home and End go to the first and last row of the list (a category or a
    picture).
  - Page Up and Page Down go the height of the list in rows, counting headings
    and closed categories.
  - Moonglow scrolls the row you reach into sight.
- While the Gallery has the keys and you hold nothing to place (you clicked a
  category), the Status Bar lists its keys: **Drag** Place, **Up** / **Down**
  Row of pictures, **Left** / **Right** One picture, **Click** Select,
  **Alt** + **Right Drag** Turn where the area's selection turns, and
  **Ctrl** + **Drag** Move view.
- When you click a picture, you hold its blueprint to place. The Status Bar
  then shows the hints for placing (**Placing** and the ResRef, **Click**
  Place, **Shift** + **Click** Place more, and the turn), then the Gallery's
  arrows.
- When you hover over a picture, it shows larger, with name, ResRef, Tag, and
  challenge rating. Moonglow reads the Tag once, for the picture under the
  pointer. The larger picture is left of the Right Dock, or above or below the
  picture if there is no space beside the dock. It never covers the dock or the
  picture, and does not show while you drag.
- In a window 2560 points wide or more, the Gallery's column of the Right Dock
  is 480 points wide. Drag the line between the columns to change it. Moonglow
  keeps the width.
- Moonglow makes the pictures a few at a time: only those in sight and the row
  after them.
- Each object shows from its front, a little to the side:
  - a creature from the side it faces;
  - a placeable from the side it faces at Bearing 0 (south, as the game and
    Aurora show it, and where the Preview opens);
  - a shield from its front (its model faces its bearer);
  - an object made for a wall from the side that shows it.

  The light turns with the view. Each object fills its picture as it stands,
  also a long or tall one (a dragon, a banner).

### The right-click menu

A blueprint's right-click menu in the palette has these commands:

- **Edit**: opens a custom blueprint in its editor. You can also double-click
  it.
- **View**: opens a game blueprint for viewing, page by page, as its editor
  shows it. You can also double-click it. You cannot change it:
  - Its fields are dimmed. You can select and copy their text (click in a
    field, then Ctrl+A, Ctrl+C), and type in a list's **Find**.
  - You can look through its pages and lists.
  - If you try a change, Moonglow refuses it, with a note that offers **Edit
    Copy…**.
- **Preview** opens creatures, items, placeables, and doors in the model
  viewer. Items modeled lying down, such as swords, stand upright. Helmets
  and shields appear as worn, with shields facing you.

  For blueprints without a model (stores, sounds, triggers, waypoints, and
  encounters), use the **Preview** panel. It shows the fields and, for a
  store, the items for sale on each page.

- **Open in Moonglow Viewer**: shows a creature, item, placeable, or door
  blueprint in Moonglow Viewer, with the files of the module and its haks. It
  is gray on other blueprints. See [Open in Moonglow Viewer](02-main-window.md#open-in-moonglow-viewer).
- **Find References**: opens a **References** tab that lists where the module
  places or names the blueprint. Each line goes to its place.
- **Replace Selected › Replace Selected with This**: turns the objects of that
  type selected in the area into objects of this blueprint, as [Update Instances](#update-instances) remakes them. (Aurora has no replace command,
  but its Update Instances remakes the same way.) The new objects keep:
  - their position and direction;
  - their visual transform (a tilt, a scale);
  - a trigger's or an encounter's outline;
  - an encounter's spawn points.

  Their tag, name, scripts, and variables come from the blueprint. **Replace
  Selected › Replace Selected, Keeping Tags and Scripts** keeps each object's
  own tag, name, scripts, and variables. For example, a placeholder that you
  replace with the real object keeps the tag that its scripts know. If the
  blueprint makes a placeable static, the placeable loses its transform, as
  when you check Static. Locked objects stay as they are. One Undo puts the old
  objects back. With the Gallery, this swaps a placed object for a neighbor in
  one or two clicks.
- **Update Instances** (custom blueprints): remakes the objects placed from the
  blueprint ([below](#update-instances)).
- **Copy › Copy ResRef** and **Copy › Copy Tag**: copy the ResRef or tag to
  paste (in a script), without opening the blueprint.
- **Edit Copy…**: copies a standard or custom blueprint into the module as a
  new custom blueprint, and opens it. It first asks for the ResRef and Tag, and
  offers a free ResRef that starts with your builder code, if you have one.
  Moonglow names it as Aurora's Edit Copy does: without `nw_`, and with the
  first free number after the blueprint's own (`nw_w1copy007` becomes
  `w1copy008`).
  - **OK** keeps the copy. So does the tab's close button, unless **Closing a
    window cancels its changes (as Aurora)** is on in Tools › Options ›
    General.
  - **Cancel** (or Escape) takes the copy back, with your changes in it, as one
    step that Undo takes back. So a copy made only to try something leaves
    nothing behind, as in Aurora.
  - The module tree's **Edit Copy…** does the same. So does an area object's
    **Add to Palette**, for the new blueprint and the object that Moonglow
    names for it.
  - A wizard makes its blueprint at **Finish**. The blueprint stays if you
    cancel the window that the wizard opens, as in Aurora.
- **New Creature…** (or the kind shown): see above.
- **Add to Favorites** (or **Remove from Favorites**).
- **Export…** (a custom blueprint, or several selected): opens the Export
  window with them chosen, as File › Export… does.
- The plugins' commands for the type.
- **Delete**: removes a custom blueprint from the module (**Delete N** for
  several), as one step that Undo takes back. If objects are placed from it, a
  window asks first. It lists them as [Update Instances](#update-instances)
  does, and says how many there are in how many areas.

  The delete buttons stay unavailable until the window has checked what else in
  the module names the blueprints. It lists those places and any script strings
  that spell the names, or says it found none. For one blueprint with
  references, **Find References** opens them in the References tab without
  deleting anything. You can cancel while the check runs.

  - **Delete, Keep Instances** (Enter) removes the blueprint and leaves its
    objects in place.
  - **Delete with N Instances** also removes the objects in all editable
    areas, open or closed, in the same step. The window counts objects in
    [read-only areas](03-modules.md#claimed-areas) separately and leaves
    them in place. The counts update if claims change.
  - **Cancel** (or Escape) changes nothing.

  An item blueprint takes with it the items that lie in areas, but not those
  that placed objects hold (in a chest, a creature's inventory, or a store),
  and the window says so. If nothing is placed from a blueprint, Moonglow
  deletes it without asking. The module tree's **Delete…** of a blueprint (or
  of several resources, with blueprints among them) offers the same choice in
  its own window ([The main window](02-main-window.md)).
- **Remove from Palette** (above).

### The Appearance Gallery

Open **Tools › Appearance Gallery**. In the Placeables or Waypoints palette,
**More › All Appearances…** opens the gallery for that type.

- Select **Placeables**, **Creatures**, **Doors**, or **Waypoints** in the header.
  In a narrow window, use the list of types.
- Use **Find** to filter the pictures by name.
- The slider changes the picture size.
- The count shows how many appearances match **Find** and how many rows are hidden.
- **Hide rows with no model** is on by default. Moonglow keeps your setting.
  It hides rows with no model to draw (see "An appearance with no model"
  below): a row that names no model, is reserved (`USER`), or names a model
  that is not in the game, its haks, the module, or the override. The row's
  label has no effect: an `OS_RESERVED` row whose model is there stays. So do
  the current appearance and the appearance you took to place. The lists in
  Properties and the Waypoint Wizard use this setting too.

If a control does not fit in the header, open **…** (More).
The line below the header tells you what a click does.
If **Find** has no results, select **Clear Find** to see all the pictures again.

The picture you click, or reach with the arrow keys, shows in two panels of the
Right Dock:

- **Preview** shows the model. Select **Play** to start the animation.
  For creatures and placeables, use the scale bar on the left to compare
  sizes. The bar usually shows 1 m at the camera's focus. Its length and
  label adjust as you zoom. Parts closer to the camera look larger.
- **Appearance** shows its row: name, label, and model. A creature also shows
  model type, size, movement rate, personal space, height, and blood color. A
  placeable shows sound, shadow size, and static. A door shows sound and
  whether it blocks sight. Under the row, **Textures** lists the model's
  textures.

**Textures** lists each texture that the game loads to draw the appearance, as
the Preview draws it:

- the textures that the model names;
- the textures of the models that its emitters throw;
- for a creature, the textures of each part model of the plain body;
- the textures that a material (`.mtr`) or a TXI file names.

The list leaves out supermodel textures, because the game uses a supermodel for
animations and skeleton and does not draw its meshes. For example, `a_ba`
names 39 textures, and the game has files for only 2. It also leaves out
`standardmaterial` (in any case), a default name that 3D tools write and the
game ignores. `mg model-files` leaves them out too.

Under each name, a line gives the file type (DDS, TGA, or PLT) and where it
loads from: **Game data**, **Hak:** and the hak's name, **Module**, or
**Override folder**. With a material, it also says where `name.mtr` loads from.
A texture found nowhere in the load order is red, with "Missing: found nowhere
in the load order". The heading gives the count, for example "Textures (7, 2
missing)". A model found nowhere shows in red above the list.

Hover over a cut-off line to see all of it. Right-click a name for **Open in
Moonglow Viewer**, **Copy Name**, and **Copy All Names** (one on each line).
Moonglow reads the textures once for each appearance you choose, and again when
the game data changes (you add a hak or use **Reload Resources**). Like the
Preview, the list shows the module's files as the game data has them. It is the
same list that `mg model-files` gives for the model.

A floating tab takes the two panels into its own window.

The Status Bar names only the mouse actions that apply at the moment:

- Click: Give the appearance, or Take to place.
- Right Click: Menu. Its **Give to the Selection** gives the appearance. Its
  **Open in Moonglow Viewer** shows the flag model for a waypoint. For other
  types, it shows a blueprint that Moonglow makes for the appearance.
  See [Open in Moonglow Viewer](02-main-window.md#open-in-moonglow-viewer).
- Drag: Place in an area.
- Double Click, and the wizard it opens.

At its right, the Status Bar shows the header's count ("838 appearances", or
"12 of 838 appearances" while Find narrows it).

The pictures come from `placeables.2da`, `appearance.2da`, `genericdoors.2da`,
and `waypoint.2da`. They include effects such as flames, sparks, and shafts of
light. If you select a creature, each picture shows it with its head, colors,
phenotype, and equipment. If the creature has no body parts, the pictures
show the parts the new appearance would add. With no creature selected,
the pictures show a plain body. Each waypoint picture shows the flag
from the row's `RESREF` column. A waypoint can store only rows 0 through 255.

It opens as a tab or in a window of its own, as **Tools › Options › General ›
Open editors** says. You can dock it beside the area or maximize it.

- Click a placeable or waypoint picture to take it from the gallery.
  A preview follows the pointer over the area. Q and E turn it.
  Click in the area to place the object without a blueprint. A placeable
  is static unless its light flickers. Shift + click keeps the object ready
  to place again. A right-click or Escape stops.
- You can also drag a placeable or waypoint picture into the area.
- Click a creature's or a door's picture to give the appearance to the selected
  objects of that kind in the area shown. For placeables and waypoints,
  use **Give to the Selection** on the picture's right-click menu.
  **Undo** restores the previous appearances in one step.
- The tab stays open, so that you can try another.
- Double-click a picture to open the wizard for that type of blueprint.
  The wizard uses the selected appearance and its name. In the Waypoint
  Wizard, you can change the tag and the flag before you finish.
  The new blueprint opens in Properties by default.
- The slider sets the smallest picture size, which the palette's Gallery shares
  and Moonglow keeps. The pictures grow to fill the tab.
- You can choose a model here that the palettes do not offer.
- A picture framed in red and marked **No model** is a row with no model to
  draw (see "An appearance with no model" below). Hover over it to see why. If
  no row of the table has a model, the tab says so and offers **Show Rows with
  No Model**.

**Down** in Find gives the arrow keys to the first picture. Enter or Space takes
it, as a click does.

In Properties, **Gallery…** opens the gallery at the current appearance of
the blueprint or placed object. Click a picture to change that object's
appearance. **Use the Selection** returns to the area controls described above.

### Several blueprints together

**Ctrl+click** chooses several custom blueprints of one type. **Shift+click**
chooses from the selected one to the clicked one, in its category.
**Ctrl+Shift+click** adds that range to those chosen. The right-click menu then
has:

- **Edit N Together**: one editor with every page and list (below). A change
  applies to all of them, as one step to undo. In Variables, what you add,
  change, or delete applies to all, and each blueprint keeps its other
  variables.
- **Update Instances of N**.
- **Delete N**: one window for all of them, which counts their placed objects
  together.

#### Lists edited together

Some pages are lists: skills, feats, special abilities, classes, spells, item
properties, an encounter's creatures, a store's restrictions, and an
inventory. With several blueprints or placed objects, such a page shows every
entry that any of them has:

- An entry that all have shows as for one.
- An entry that only some have is marked **≠ 2 of 3** (how many of how many).
- If those that have an entry differ in a value (a rank, a level, the uses),
  the value is marked **≠** and shows the first object's value.

To change them:

- **Adding** an entry adds it to the end of the list of each object that does
  not have it. **Give to All**, beside or under an entry that some have, does
  the same. A half-checked box (a feat that some have, a spell that some know)
  gives the entry to the rest.
- **Removing** an entry (its row's **Remove**) takes it, and every copy, from
  each object that has it.
- **A value** that you type or pick (a skill's rank, a class's level, an
  ability's uses, a property's parameters, an item's flags) is set on each
  object that has the entry.
- Each change is one step, and Undo takes it back whole. The line under the
  window's heading says what it did: "Add feat: Added to 2; left: mg_b: has it
  already."

If an object cannot take a change, Moonglow leaves it and says so:

- A creature takes up to 8 classes, and keeps its last one.
- A creature that already has the class you change to is left. One creature's
  Classes page refuses it too, and the log says so.
- An item property goes only to an item whose base item takes it.

Moonglow tells item properties apart by type, subtype, and value. So an
Enhancement Bonus +1 and a +2 are two entries, and if you add +1 to an item
with +2, it gets both.

Spells are edited per class. The class buttons are the spellcasting classes
that any of the creatures has (with ≠ and how many). The page edits that
class's lists on each creature that has the class. Save Class Spell List saves
one creature's list, so it is grayed.

A store's restrictions show the first store's mode, with ≠ where other stores
use the other mode. A base item that you add goes to the stores in that mode.
When you click a mode, Moonglow moves each store's items to it.

An inventory lists each item blueprint that the objects hold, with how many the
first object holds.

- Pick an item in the palette (**Add Item**), use **Paste** (every item copied,
  in order, as one step), or drop it from the palette. The item goes to each
  object at its first free place, in a store on the page of its kind. A
  placeable without an inventory is left.
- A creature's equipment shows each slot's item, with ≠ where they differ.
  **Equip** there puts the item chosen in the palette on each creature, and
  what each wore goes to its backpack. Moonglow asks about a feat that a
  creature does not have for one creature only.

These work on one object at a time: the Levelup Wizard, moving an item between
the objects, and a held item's own Properties.

### Object UUIDs

A UUID lets a script find one object with `GetObjectByUUID`, even if
several objects share a tag.

1. Open one object's properties. Choose **Advanced**, or **General** for
   an item. Sounds have no UUID.
2. Beside **UUID**, click the die to generate an ID, or paste one with
   the dashes in place. Moonglow saves the letters in lowercase.
3. Click **Copy UUID** to use it in a script. **Clear UUID** removes the
   saved ID.

For a specific object in an area, set its UUID on the placed object.
Only one loaded object can keep a given UUID. A script can use
`JsonToObject` to keep the ID in a template. Include the outline when
creating a trigger or encounter. `CreateObject` gives a creature a new ID.
A placeable, item, store, or waypoint can keep the blueprint's ID the
first time a script creates it.

Moving an object keeps its ID. New copies, including objects placed from
a blueprint or prefab, start without one. **Verify Module** warns about
invalid or repeated IDs. [Areas](04-areas.md#area-properties) have their
own UUIDs. The [module UUID](03-modules.md#module-properties) is for NWSync.

### An object's scale

**Scale** is in a placed creature's Properties (Appearance page), a placeable's
(Basic), and an item's (Appearance). Placeable and item blueprints have Scale
too, and the game gives it to what it creates from them. A carried item and a
door have no Scale.

The row has:

- A slider from 0.25 to 4 that sets `ScaleX`. A value past its ends shows at
  the end and does not change. The area's view shows the scale while you drag.
- A lock, beside the slider.
- Three number fields, **ScaleX**, **ScaleY**, and **ScaleZ**, each 0.01 to
  100.

The game draws `ScaleX` on all three axes and ignores `ScaleY` and `ScaleZ`, as
Moonglow does.

- **Lock on:** the slider or any field sets all three values.
- **Lock off:** each field sets its own value, and the slider only `ScaleX`.

The lock starts on if the three values are equal (with several objects, if
each object's are). It is a view setting and writes nothing to the file.

Each change is one step to undo, named for the row (**Scale**, or the project's
name for it), with the axis when the lock is off (**Scale Y**). With several
objects, Moonglow sets the value on each, and **≠** marks a field in which they
differ. The rest of each visual transform (turn, offset, head's own scale)
stays.

**Adjust Location…** has one **Scale** field. It shows `ScaleX`, and a change
sets all three values, as in Aurora. The scale handle and **Ctrl** + wheel in
the area's view do the same.

If you set all three values to 1, and the transform had only scale, none of it
is left in the file. A placed object whose blueprint has a transform keeps an
entry of 1, so that Update Instances leaves it at 1. A static placeable takes
no scale: the game draws it at its own size. If the file's `ScaleY` or `ScaleZ`
differs from its `ScaleX`, the page also says so below the form.

**Preview** and the palette pictures fit each model to the available space.
The scale bar in **Preview** shows the size of the original creature or
placeable model. To see the effect of **Scale**, look in the area.
The area also shows the scale before you place a blueprint.
Update Instances and Replace Selected keep a placed object's scale. An
object placed with no scale before its blueprint had one takes the
blueprint's. Add to Palette leaves the scale out.

A creature's blueprint has no Scale, because `CreateObject` ignores the visual
transform that its file can hold. (`JsonToObject` of its JSON reads it, and
`CreateObject` does read a placeable's or an item's.) To scale a creature that
a script creates or a spawn brings, call `SetObjectVisualTransform` in its
spawn script. What an encounter brings could not be tested.

### Update Instances

Update Instances remakes each object placed from a blueprint. The object
keeps its position, direction, and UUID. A trigger or encounter keeps its
outline, and an encounter keeps its outline color. An object keeps its
visual transform (such as a scale or tilt) or takes the blueprint's if it has none.

Updating a container, creature, or store replaces its inventory, including
any IDs on the contents. To keep a particular item's UUID, update the item
alone and leave its holder unchecked.

Everything else comes from the blueprint, including tag, name, scripts, local
variables, and a door's transition. A window lists the objects that it would
change:

- **Every area**, or **Only** the area shown (named).
- **Uncheck** objects to leave them as they are. **All** and **None** check or
  uncheck all.
- **Update N** (the number checked) changes them as one step to undo. The log
  lists each object's area, kind, tag, and blueprint.
- **List Again** appears if objects were added to or removed from one of the
  areas while the window was open. Update waits until the objects are listed
  again, all checked.

A custom category's right-click menu updates the instances of every blueprint
in it. **Edit › Update All Instances…** does every blueprint in the module.

An item blueprint also updates the items that placed objects hold: in a chest,
in a creature's pack and equipment, on a store's pages, and in a bag in any of
these. The window lists each with its holder ("held item" or "equipped item").
Each item keeps its place in the inventory, its slot, and its marks there
(whether it drops or can be stolen, a store's endless supply). The stack size
is the blueprint's, as in Aurora. For example, a stack of twenty arrows becomes
the blueprint's stack. Uncheck the stack to keep it.

### Wizards

Make blueprints from the **Wizards** menu (or the palette's **New…**). Each
wizard asks what Aurora's asks (the base item for an item, the appearance for a
placeable, the classes for a creature…), plus a palette category and a name.
The blueprint's Properties open if the last page's **Launch Properties Dialog**
box is checked. The box starts checked in the Sound Wizard, in a wizard opened
by the Appearance Gallery's double-click, and in every wizard when Tools ›
Options › General › [**Open a new blueprint's Properties**](10-options.md) is
on. Otherwise it starts unchecked.

The Name page shows the ResRef and Tag that the blueprint gets. They are made
from the name, as in Aurora, and in a project start with [your builder code](03-modules.md#your-builder-code). Type others to choose your own. The
page refuses a ResRef that the module has. If the ResRef is taken before
**Finish**, the wizard uses the next free one and replaces no blueprint. The
Creature Wizard offers the racial types that have a name, and a monster's
portraits whatever its gender.

Some lists are one **Tab** stop: the Area Wizard's tilesets; the Creature
Wizard's racial types, classes, factions, and palette categories; the Item
Wizard's item types; the Store Wizard's stores; and the Script Wizard's lists.

- Tab goes to the list, and on past it. The list is ringed while it has the
  keyboard, and the arrows move inside it.
- In a palette category tree, **Right** opens the category at the choice.
  **Left** folds it, or goes to the category that a row is in.
- Tab stays in the wizard, as in every dialog on top, and goes from the last
  control to the first. **Shift+Tab** goes back.
- A list with the keyboard takes list box keys:
  - **Up** and **Down** move by one, and **Page Up** and **Page Down** by a
    page.
  - **Home** and **End** go to the first and the last row.
  - Letters typed quickly go to the first row that begins with them. A second's
    pause starts over. The same letter again goes round those rows.
- The list scrolls the choice into sight.
- Click a list to give it the keyboard. A page that opens with no text field
  also gives it the keyboard.
- On the Area Wizard's first page, the name field has the keyboard first, so
  typing there never moves the list. **Down** (or **Up**, **Page Down**, **Page
  Up**) in the field goes into the list. In the Store Wizard, **Down** from the
  search field does the same.
- A double-click still goes on.

Each wizard (the Creature Wizard and the blueprint wizards) has a step list at
its left: "Step N of M", with steps done checked, the current step highlighted,
and the rest dimmed. A page bar over each page has an icon and title. A window
too narrow for both leaves out the step list.

The footer has **< Back**, **Next >** (the main button), **Finish**, and
**Cancel**. On the last page, **Finish** is the main button and **Next >** is
off. **Enter** presses the main button while it is enabled. **Escape** is
Cancel. You can resize the blueprint wizards. Their **Launch Properties
Dialog** box is at the left of the footer on the last page.

The Item Wizard's Name page has Aurora's **Magical** box. Check it, then choose
an **Item Level** (1-5, 6-10, 11-15, 16-20) and an **Item Quality** (Low,
Medium, High, Godly). The item gets random properties, as in Aurora, from the
toolset's tables for its kind of item (`itmwizmelee.2da`, `itmwizarmor.2da`,
`itmwizpotion.2da`…). The wizard first gives a property of the strength that
the level and quality reach, then weaker ones while the item's value stays
within the limit for that level (itemvalue.2da).

- Potions, scrolls, wands, and trap kits get one property. Magic staves get
  three spells. Staves, rods, and wands get 50 charges.
- Bards, wizards, and sorcerers can use scrolls and wands. Wizards and
  sorcerers can use staves.
- The wizard gives only properties that the base item can have.
- A magical item is unidentified, as in Aurora.
- Gems and gauntlets get no properties, as in Aurora.
- The wizard does not make torches, books, kits, containers, or creature items
  magical.

## The editors

Some names and descriptions come from the talk table (a StrRef, as in the
game's blueprints) and show in blue. A name has its StrRef at the right end of
its field, a description under its text. If you type there, the blueprint gets
text of its own. The **…** after a name's field, and at the right of a
description's heading, edits the text in every language. The heading names the
language edited ("Description English").

Blueprints open with Aurora's pages, in a tab or a window of their own, as
**Tools › Options › General › Open editors** says (a tab at first), or where
you last put an editor of that kind.

- The header shows the kind (its icon), name, and ResRef, with **OK** and
  **Cancel** at the right. A narrow window leaves out the ResRef first, then
  cuts the name short.
- The window opens 980 points wide if the screen has the space (Module and Area
  Properties: 930), to fit the page rail and the widest page layout.
- The page rail is a column of icons at the left, shown at every width, 32
  points wide. Hover over an icon to read its page's name.
- The pages follow one another on one scroll, each under a bar with its name.
- Over a list inside a page (the palette, Skills, Feats, Spells, Variables),
  the wheel scrolls only the list, also at its end. Elsewhere, or over a list
  whose rows all fit, it scrolls the pages.
- To bring a page to the top, click it on the rail (or press Up and Down
  there). The rail fills in the top page and marks the other pages in view with
  a line at its left edge.
- Tab goes from field to field down the pages, and scrolls each into view.
- The rail, each list, each tree (a palette's, the available item properties),
  and an inventory's contents are one Tab stop each, with the arrows moving
  inside. The rail's stop is the page in view. A list with the keyboard is
  ringed.
- In a list of feats or spells, **Space** toggles the checkbox at the cursor.
- In a grid of pictures (an item's parts, the lighting schemes), the chosen
  picture is the stop.
- In a list that selects several rows (an inventory's contents, the haks in
  use), **Shift** + arrows selects from the row chosen last, and **Ctrl** +
  arrows adds the next row.
- Moonglow draws only the pages in view, so a creature's fourteen pages cost
  only what those in view cost.

A page's fields are in sections under bold headings. For example, a creature's
Basic page has Identity (names and tag), Race and Appearance (race, appearance,
phenotype, gender, and sound set), Palette (challenge rating, category, and
faction), Portrait, and Conversation, with its Description across the page
under them. Its Statistics page has Ability Scores, Armor Class, Hit Points,
Saves, and Combat.

A wide page puts its sections in columns at least 440 points wide, down the
first column and then the next, and Tab follows the same order. There are two
columns from 912 points (a docked editor with a side dock folded, or a wide
window), and one in a docked editor beside both docks at 1600, or in a window
at its first width.

If the space beside the rail holds four columns of 480 points or more, whole
pages stand side by side (six in a docked editor on a 3440-wide screen), no
more columns than there are pages. Each page goes under the column that ends
highest, and lines separate the columns. So all fourteen pages of a creature
are in view at once.

- A page keeps its column while the number of columns stays the same. A page
  that grows moves only the pages under it.
- A list's page (Skills, Feats, Spells, Variables) takes the space that its
  column has left in view.
- The rail marks every page in view. A click on one brings it as near the top
  as the scroll goes.
- Tab goes page by page in the rail's order, also to a page out of view in
  another column.
- Module Properties and Area Properties put their pages side by side the same
  way.

A creature's Classes page has the sections Alignment, Classes, and Associates.
Its Skills are in two lists side by side if the page is wide enough. Its
Advanced page's check boxes are two to a row, with Challenge Rating under them.
On a narrow page, a row of controls wraps onto two lines: for example, a door's
Gallery… goes under its generic appearance, and a texture's replacement under
its name.

An **Inventory** page (a creature's, a placeable's, a store's) has the item
palette at its left and the contents beside it.

- Each column is as tall as the view, less a strip under it, and scrolls
  inside.
- When you open a palette category, nothing beside it moves.
- The wheel scrolls the column under it. If the last item in the Backpack, a
  chest, or a store is only partly in view, keep scrolling over the items.
- To scroll the pages, turn the wheel over the strip under the columns (the
  next page's bar).
- On a page under 596 points wide (a window beside the area, under about 660),
  the columns stack: the palette over the contents, with its tree at most two
  fifths of the view. The contents show their names whole.

An encounter's Creature List puts its creature palette beside its list the same
way.

A number field's arrows are one over the other at its right end. To add or take
away one, click or hold an arrow, or press Up and Down in the field.

Every change takes effect at once and is one step to undo.

- **OK**, or the tab's close button, closes the window. Your changes are
  already in the module.
- **Cancel** closes the window and sets back the fields that you changed since
  you opened it, as one step that Undo takes back.
- Changes made elsewhere meanwhile stay (the object moved in its area, or a
  field set by a script or plugin).

So you can try things and take them back. For example, change an item's
properties and watch its Total cost and Required level. Then press **Cancel**
or Escape to restore the item.

(Aurora also drops changes when you close its window by the close button.
Moonglow's tab close button keeps them, as OK does, unless **Closing a window
cancels its changes (as Aurora)** is on in Tools › Options › General. Then
closing the window any way but OK acts as Cancel, as one step that Undo takes
back: the tab's close button, its **Close**, **Close Others**, or **Close
All**, and Ctrl+W. An Edit Copy's copy closed this way is not made. A window
with no changes just closes, as does one whose module closes or whose content
was deleted.)

These windows also have OK and Cancel:

- A placed object's Properties.
- Several blueprints or objects edited together.
- Module Properties and Area Properties (one area or several), at the right end
  of the header, over pages on a rail.
- The conversation editor, the journal, and the faction editor, at the right
  end of the header.
- The raw fields view, under its fields.

The game's own blueprint, shown for viewing, has **Close**.

In these other windows, Cancel sets back the fields and lists that the window
changed (a conversation's lines, a journal's categories), each field alone (an
area's music, not its sounds with it). A file that the window made
(`module.jrl`, `repute.fac`) is gone again. If you removed a faction, the
objects that Moonglow renumbered get their old numbers back, and keep other
changes made meanwhile.

A text field keeps the keyboard and your typing when another page reaches the
top, and its page stays drawn. If you click elsewhere or close its window,
Moonglow sets the field, and Cancel sets that back too. Fields that Moonglow
does not show stay as they are.

The editors of files that are saved when you ask (a 2DA, a hak, a tileset, the
talk table, a script) also have **OK** and **Cancel** at the right end of the
header.

- OK saves and closes the window. A new hak asks where to save. A script's Save
  puts its text into the module.
- Cancel closes the window as last saved. With unsaved changes, it asks first
  (**Save**, **Don't Save**, or **Cancel**).
- A script's close buttons ask the same, as do the talk table's close buttons
  for lines changed in its own editor. Lines typed for the module's fields in
  other editors stay for the module's Save.
- The option Closing a window cancels its changes does not change these
  editors' close buttons.
- A talk table found in a hak has **Close**.

Shared parts:

- **Name** and other text that players see: localized strings. **…** opens
  String Edit. If Tools › Options › Language › Put text typed into the talk
  table is on, what you type becomes a new line in the module's custom talk
  table, and the field names the line. See [Text typed into the talk table](03-modules.md#text-typed-into-the-talk-table).
- **Tag** and **ResRef**: a change to a blueprint's ResRef renames it
  everywhere, also in the objects placed from it (see
  [Modules](03-modules.md)). Edit Copy makes a copy under another name.
- **Scripts**: event scripts from the module and the game. **Edit** opens one.
- **Variables (N)…** (N: how many): the local variables that the object starts
  with, in a window that you can size by its edges.
  - Every Properties window has the same list as its **Variables** page (after
    Advanced, or for an item, after Properties), edited in place. Moonglow sets
    a change when you leave the field. An added or deleted variable, or an
    added set, is set at once. Each is one step of Undo, as the window's OK
    sets it.
  - Area Properties and Module Properties have the page too.
  - If the project describes variables as fields, a **Project Variables** page
    follows, with each as its own field: a check box, a list of values, a
    number in its range, a tag, a resource, or text. See [The project's variables as fields](#the-projects-variables-as-fields).
  - The variables are listed by name, ignoring case. A new one goes at the
    bottom. Moonglow saves them in the order they were made.
  - You can edit ints, floats, and strings. An object's or a location's
    variable (set only by scripts) shows as it is, and is kept.
  - A string that holds a color (`#rrggbb`), or a tint's variable
    (`tdod_tint…`, an area's `tdod_wallpaper`), has a color swatch. Pick a
    color there to set the text. On the page, Moonglow sets the color when the
    picker closes, as one step of Undo. The area view shows a placed object in
    the color while you pick.
  - A placed object's Variables window also opens from its right-click menu
    (**Variables…**), in the area or the module tree.
  - **Variable sets** carry variables from one object to another, in any
    module.
    - **Save Set…** keeps them under a name. A set of that name is replaced,
      and the window says so under the name.
    - **Save to File…** saves them as a set file (`.vars.json`), to share or
      to keep beside a module.
    - **Add Set** adds a saved set, chosen by name, or one from a file (**Add
      from File…**, one file or several). Hover over a saved set's name to see
      what it holds. It adds and does not replace, hence its name: a variable
      of the same name takes the set's type and value, and the others stay.
    - **Copy Set** and **Paste Set** work without keeping a set. Copy Set puts
      the text of a set file on the clipboard, to paste in another object's or
      blueprint's Variables, in any module, or in a message to another
      builder. Paste Set adds it, as Add Set adds a saved set. If the text is
      not a set, the log says so, and nothing changes.
    - Set values are read as in the Variables window (an int can be `0x10`). A
      value that is not a number of its type is not saved or copied, and the
      log names it.
    - As with Add Set, **OK** writes them.
    - Add Set's **Manage Sets…** opens the Variable Sets window. There you can
      rename (**Rename…**) or delete (**Delete**) a saved set. Rename refuses a
      name that another set has, in any case, or that cannot name a file.
      **Undo Delete** puts back the last deleted set while the window is open.
      **Open Sets Folder** opens the folder of the sets.
    - Saved sets are JSON files, `NAME.vars.json`, in the `variable-sets`
      folder of Moonglow's data folder:
      `~/.local/share/moonglow/variable-sets` on Linux,
      `%APPDATA%\Moonglow\variable-sets` on Windows, and
      `~/Library/Application Support/Moonglow/variable-sets` on macOS (see
      [where Moonglow keeps its files](13-troubleshooting.md#where-moonglow-keeps-its-files)).
    - You can copy sets in, share them, and edit them by hand. The menu reads
      the folder each time it opens. The format is:
      `{ "variables": [ { "name": "MG_LOOT", "type": "int", "value": 3 } ] }`.
      Each `type` is `int`, `float`, or `string`. Sets do not keep object and
      location variables.
    - A file there that is not a set (a JSON mistake, a wrong type name) is
      listed as "NAME (not a set)" in the menu, where you cannot add it, and in
      the Variable Sets window. Hover over it to see what is wrong.
  - In a project that describes its variables (`variables.toml`), the window
    offers their names as you type, sets their types, and offers their values.
    See [Described variables](03-modules.md#described-variables).
- **Comments**: notes for the builder. The game does not show them.
- **Arrows after a number**, where Aurora's field has them:
  - a creature's statistics, class levels, challenge rating adjustment, and
    corpse decay time;
  - placeables' and doors' hit points, hardness, and saves;
  - lock and trap DCs;
  - an item's stack size, charges, and additional cost, and a property's
    chance;
  - encounters' creatures and respawns;
  - stores' mark up and mark down;
  - sounds' distances and intervals;
  - a trigger's highlight height;
  - Module Properties' starting date and time;
  - Area Properties' weather, fog, shadow opacity, music delay, and check
    modifiers;
  - the class levels of the Creature, Levelup, and Script Wizards, and the
    Script Wizard's other numbers;
  - the size in the Area Wizard and in Resize Area;
  - Adjust Location's position, bearing, scale, rotations, and translations;
  - Options' spawn point marker size, and the recovery copy and conversation
    backup intervals.

  Click an arrow to add or take away one, within the field's limits. Some
  fields use steps of Moonglow's choosing: a sound's cutoff distance and
  intervals step by ten.
  Adjust Location's position, translations, and scale step by a tenth, and its
  bearing and rotations by a degree. A held arrow repeats after a moment. **Up**
  and **Down** in the field do the same. A click, a key, or a whole held run is
  one step to undo.
- **Category**: the palette category, on Basic (an item's General). A placed
  object's Category says "(placed in an area)".
- **Advanced** (an item's Description) ends with **Variables (N)…** (above),
  and, for every blueprint but a waypoint, with **Update Instances**
  ([above](#update-instances)).
- **Visuals** (creatures, items, placeables, doors, and, for the last part
  only, triggers): the looks that Enhanced Edition's scripts can change, set
  from the start, so you need no script. Aurora has no fields for these. The
  game reads them when it loads the object, and each works as the script call
  would.
  - **Texture Replacements**: draws one of the model's textures with another.
    - The page lists the models' textures, each with its picture and use: mesh
      textures, particle emitter textures *(emitter)*, and lens flares of
      lights *(flare)*. It does not list the textures of the materials
      (MTRs) that a mesh is drawn with, because a replacement of one shows
      nothing in the game (see below).
    - **Select Texture…** opens a gallery of the DDS and TGA textures of the
      game, haks, and module. **Find** searches by name. Moonglow makes their
      pictures as they come into sight, each in its own shape. Click to choose
      one, and **OK** or double-click to take it.
    - Unless **Interface textures too** is checked, the gallery leaves out the
      interface's pictures, which no model uses: item, feat, and spell icons,
      portraits, load screens, area map tiles, and GUI pictures. These are more
      than three quarters of the game's textures.
    - The textures are in a scrolling well, with names in monospace. It opens
      at the chosen texture, or else the one being replaced, and rings it. The
      preview at the right shows it with its name.
    - **OK** stays off until you choose another texture. The arrow keys choose
      as they move, and Enter is then **OK**. Esc or the close button is
      **Cancel**.
    - The gallery closes when you leave its page.
    - You can also type the name after **Drawn as**.
    - **Reset** removes a replacement.
    - PLT textures are marked *PLT*. A replacement draws the picked texture
      instead, without the object's colors, as the game does.
    - A texture name over 16 characters is listed *(name too long)* with
      nothing to pick, because a replacement names a texture by a ResRef, which
      holds 16.
    - Moonglow keeps a replacement of a texture that the model lacks, and shows
      it *(not in the model)*. **Any name** adds a replacement between any two
      names.
    - A static placeable keeps its original appearance. You can store
      replacements on it, but to see them in the game or Moonglow, clear
      **Static**.
    - On other objects, a replacement changes the mesh's own texture. A new
      name that is a material (an MTR) brings its maps and settings, and if the
      material gives no first texture, the mesh keeps its image. If the new
      name is a picture, a material named like the old texture can still cover
      it with its own first texture.
    - A replacement can also affect other meshes of the object. Even a
      replacement for a name the model does not use removes the materials that
      meshes name with `materialname`, so a material named like a mesh's
      texture can take over.
    - A placeable's or a door's textures are its model's. An item's are those
      of the models that its base item and parts give it.
    - A creature's textures are those of its own body: its appearance's model,
      or for a body of parts, the parts that its armor names (without armor,
      its own fields), with its head, wings, and tail. Body parts and heads are
      mostly PLTs. What it holds, its helmet, and its cloak are item models:
      they are not listed, and the game does not replace their textures for the
      creature, by field or script.
  - **Animation Replacements**: plays one animation as another.
    - Pick both from the animations of the model and its supermodels. A long
      list has **Filter**.
    - **Add** adds the pair, and **Reset** removes one.
    - Moonglow keeps names that the model lacks, shown *(not in the model)*.
      **Any name** adds any two.
  - **Shader Parameters**: an integer or four numbers that a material's shader
    reads (`SetMaterialShaderUniformInt` and `…Vec4`).
    - They do nothing with the stock shaders.
    - The material is the name of an MTR. The game passes the values only to a
      mesh drawn with that MTR, and only if it names its own shaders
      (`customshadervs`, `customshaderfs`). Declare each parameter in the MTR
      too (`parameter int Name 0`).
    - For a shader parameter of type `float`, choose **Vector** and use the
      first box. Moonglow uses all four boxes for a `vec4`.
    - With [Shaders](04-areas.md#the-header) on, the area view and the
      blueprint's view draw them. A
      [plugin](15-plugins.md#shader-values-in-previews) can override them in
      the picture, and the model information lists those plugins. The boxes
      always show the object's own values.
  - **Tint**: at the top of a placeable's page, where its model has a material
    that takes a tint. This is The Domains of Dread's colorways: the color that
    its scripts give a placeable's fabric when the module loads.
    - A material takes a tint when its MTR names the module's tint shader and
      declares `parameter float tdodTint R G B S`. R, G, and B are red, green,
      and blue, 0 to 1. S is the strength, and 0 is the material as made.
    - **Whole object** colors every such material. A material's own row colors
      it over that.
    - Click a color swatch to pick a color. Moonglow sets it when the picker
      closes, as one step to undo, and the area view shows a placed placeable
      in it meanwhile. With the pointer on the swatch, you can also paste a
      color (`#2a4d8f`, `42, 77, 143`).
    - The tint is a local variable: `tdod_tint` for the whole object and
      `tdod_tint_<mtr>` for a material (`"#rrggbb"`). The module's script reads
      it. **Clear** takes one out.
    - With the Shaders switch on, the area view draws the tint as the game does.
    - A static placeable takes no tint in the game, because the client merges it
      into the tiles as made. The section says so, and Verify warns of one
      (`static-tint`).
    - The section also says if a `tdodTint` is stored in **Shader Parameters**.
      Verify warns of one that a variable also sets (`tint-stored`), because the
      module's script sets the variable's value over it.
  - The highlight color, the mouse cursor over the object, and its text bubble
    (its name, or text that replaces it or goes before or after it). Also
    whether mouse-over and Tab highlight and name it, and how far away it can be
    seen (45 m unless set).
- **Lists of choices** (an appearance, a race, a part, a palette category, an
  item property's spell) work the same everywhere, also in the 2DA editor, Area
  Properties, and Advanced Search.
  - A list of more than 12 rows is in name order, as a creature's feats and
    spells are. Parts and costs keep number order, as do an item property's
    values (also in Advanced Search). Categories keep the palette's order,
    unless Tools › Options › General sorts them.
  - A shorter list keeps the game's order where that has a meaning (movement
    rates, difficulties).
  - A list of more than 30 rows has a **Filter** field above its rows. It
    matches names, ignoring case and accents (`arbol` finds `Árbol`), or a row
    number. The list opens at the chosen row, and is as quick with tens of
    thousands of rows as with a few.
  - Click or Tab to a list, then move with Up and Down, Page Up and Page Down
    (the rows that the open list shows, less one), and Home and End.
  - Every other dropdown takes the arrow keys the same way: a creature's
    Alignment, the Mouse cursor, the Text bubble, and those of Options, Module
    Properties, the conversation, NUI, 2DA, and tileset editors, the wizards,
    the resource browser, Advanced Search, and a described variable's values.
  - An open or clicked list also takes letters. A long list types into its
    Filter field instead.
    - A letter goes to the first choice that begins with it, and the same letter
      again to the next.
    - Letters typed together go to the choice that begins with them all. After a
      second's rest, typing begins again.
  - Lists of commands (Add hak…) and of checks (a 2DA's flags) take keys too.
    Down opens one, Up and Down (Home, End) go along its rows, and Enter or
    Space acts as a click. A command closes the list. A check box leaves it open.
  - Escape closes a list and gives up the keys. Click the list to continue.
  - The appearance lists for creatures, placeables, doors, and waypoints
    show a picture when you move the pointer over a row. For a door,
    **Use Generic Appearance** shows the selected generic door.
    Over the list's box, it shows the chosen appearance, and if you leave the
    pointer there, the picture follows the arrow keys.
  - An item's model and part lists (a model, the shapes and colors of a
    weapon's parts, an armor's parts) show the item with each choice the same
    way, with its inventory icon beside the model. On a person, the item is
    shown on a woman. An armor part's list also shows that part alone.
  - A creature's Appearance list shows the creature in each appearance: head,
    colors, gender, phenotype, and what it wears. What it cannot wear is left
    off, as in the game.
  - The mouse wheel over a body or armor part's list, without opening it, goes
    to the next part (Down) or the part before (Up).
- **The model in the Preview panel:** a creature's, item's, placeable's, or
  door's editor (blueprint or placed object) shows its model alone in the Right
  Dock's **Preview** panel. In the area's tab, the dock has the Palette and the
  Preview of the palette's choice instead.
  - A floating window uses its own right pane if that leaves the form at least
    972 points. A new window asks for 980 for the form and 281 for the pane, as
    much as the screen allows. A narrower window shows no pane. This happens on
    a screen of 1920 or less beside the area's docks, or with a window left
    narrower.
  - A change shows as you make it.
  - The whole model is framed, whatever the panel's shape, until you move or zoom
    the view. It stays whole, at the same size, as the view turns. (Tilted far
    over or under it, a long model can reach past the edges.) A new appearance is
    framed again.
  - A header row over the model has **Animation**, **Play** or **Pause**,
    **Frame**, the **Lights**, **Shadow**, and **Shaders** switches, and
    **Export Files…**. What has no space goes into its **…** (More). **…** (More)
    › **Pop Out** opens the preview in its own tab or window, also on a wide
    panel. The panel says so, and **Bring Back** returns the model.
  - The panel's own header gives the model's name, nodes, meshes, parts, and
    supermodel.
  - The Status Bar gives the mouse actions: Drag to turn, Right Drag or Middle
    Drag to move, Wheel to zoom, and Shift + Wheel to zoom finer.
  - The **Preview** button (on a creature's Basic page, a placeable's, a door's,
    and an item's) brings the panel to the front, with the dock unfolded. Where
    no panel is drawn (the area's Properties panel, a window too narrow for its
    pane), it opens the model viewer in a tab or window.
- **An appearance with no model**: the row that an appearance names can have no
  model to draw. That row is a placeable's `placeables.2da` row, a door's
  `doortypes.2da` row, a generic door's `genericdoors.2da` row, or a creature's
  `appearance.2da` row. A red line under the field, and the Preview panel, say
  why:
  - the row is not in the table;
  - the row names no model;
  - the row is reserved (its model is `USER`: rows kept for builders);
  - the model is not in the module, its haks, or the game, as in "No model:
    plc_x99 (placeables.2da row 451, ModelName) isn't in the module, its haks or
    the game".

  The game draws nothing for such an object, and Aurora's area view often crashes
  on one. Choose another appearance, or add the model to a hak.
  - An item's Base type name says so when it is not a `baseitems.2da` row.
  - A waypoint's Appearance type says so when its `waypoint.2da` row has no flag
    to draw. (The game draws no waypoint, and the area view shows none for it.)
  - A creature of parts (Human, Elf…) has no model when its skeleton is not
    there (`pmh0`: its gender, race letter, and phenotype, or the phenotype's
    default).
  - Moonglow also checks the models that the object's parts name, and shows each
    missing one under the field, as in "No model: wswls_t_250 (its ModelPart3)
    isn't in the module, its haks or the game". The parts are an item's pieces (a
    weapon's three, a helmet's or a ring's one, a cloak's), an armor's parts (on
    a man or woman of phenotype 0), and a body's head and parts. The game draws
    the rest of the object without that part.
  - An item with no model of its own is drawn as its base item's `DefaultModel`
    (as the game draws its own potions). Moonglow says so only if that model is
    missing too.
  - Verify (**Build › Verify Module**, or **Verify** on the Top Bar) reports
    these objects by the same rule, and a part's model as a warning, placed or
    not. It also reports each model of the module or a hak that an object names
    and that cannot be read, with the reason: "Unreadable model: plc_crate9
    (placeables.2da row 451, ModelName) is there and can't be read: …".
  - The Appearance lists mark each such row "(no model)" after its name. While
    **Hide rows with no model** in the Appearance Gallery's header is on (the
    default), the lists leave these rows out: a placeable's, creature's, and
    waypoint's Appearance type, and a door's Appearance type and Generic
    appearance. The object's current appearance stays, with its mark. A door's
    generic type (`doortypes.2da` row 0) always stays, as does a creature of
    parts that lacks only a part's model. The palette's Gallery marks a
    blueprint of this kind with **No model** in a red frame.

### The project's names for fields

A team can rename a field of the door, placeable, and creature editors, give it
a tooltip, or hide it. The team writes this in the project file, in
`[fields.door]`, `[fields.placeable]`, and `[fields.creature]` ([Field names](03-modules.md#field-names)). For example, a team whose doors use
Fortitude as their armor class names the field "Armor class". The same keys
name a field in a struct (the Visuals page's mouse cursor), a list (its page or
section), a list's column, and a row of several fields (the scale, the tint).

- The project's name replaces Moonglow's on the field's row, for the blueprint
  and each placed object of that type, in the editor's window or tab, in the
  Properties panel, and when you edit several objects together.
- A long name wraps in the column of names.
- If the project gives a tooltip, hover over the name to read it.
- A list's name titles its page (on the rail and over the page) or its section.
  A column's name is its heading. In the Classes list, the class column's name
  is in each row's name ("Path 1" for "Class 1"), and a name for the level gives
  that column a heading.
- **Edit › Undo** and **Redo** use the project's name ("Undo Armor class"), also
  for a column or a row of several fields. A preset that sets several fields
  keeps its own name (the creature's **Alignment** list), as does adding or
  removing an entry (**Add class**).
- A hidden field is not drawn. Its value stays in the file, and copy, paste,
  and save keep it. **Load Script Set** does not change a hidden script. Verify
  does not report a hidden field that has a value.
- A note under each page with hidden fields, columns, or sections gives their
  number and Moonglow's names for them ("2 fields hidden by the project:
  Hardness and Will save"). Hover over the note to read why.
- A hidden list's section is not drawn. A page that is a hidden list is not on
  the rail, and the note under the first page names it ("1 page hidden by the
  project: Special Abilities").
- If all fields of a section are hidden (all six ability scores), the section
  and its heading are not drawn. If all fields of a page that is not a list are
  hidden, the page stays on the rail with only the note.
- **Advanced › Edit GFF** shows every field, with the project's name after the
  GFF label and "hidden in Properties" after a hidden field's label, also for a
  field in a struct and a list's column in each entry. The read-only view of a
  resource does the same.

### The project's variables as fields

A team can show some local variables as fields of their own, on the **Project
Variables** page of Properties, with `form = true` on each in `variables.toml`
([Described variables](03-modules.md#described-variables)). For example, if a
team describes `breakable` as a bool, each placeable has a **Breakable** check
box.

- The page is after the Variables page on the rail, only for kinds of object
  that have a `form = true` variable. It is in the editor's window or tab, the
  Properties panel (in the wide layout, as one more section), Area Properties,
  Edit Areas Together, and Module Properties.
- The fields are in the order of the file. A field's name is the variable's
  `label`, or else its name. Its tooltip is the description and the `help`.
- A bool is a check box, a variable with values is a list, and a number is a box
  that keeps it in range. A `tag` variable is a list of the module's tags of its
  kind, a `resref` variable is the resource picker for its type, and other text
  is a text box.
- A variable that the object lacks shows **Not set**, with its default in gray.
  A value you set adds it, and **Clear** removes it. Each is one step of Undo,
  named after the field.
- With several objects, a field where they differ has the "≠" mark and shows
  the first object's value. What you set goes to each object.

### Pages that plugins add

A plugin can add a page to the Properties of some kinds of object (since plugin
API 0.15). For example, the example plugin `lock-notes` adds a **Lock Notes**
page to doors and placeables, with the lock and a note for its scripts.

- The page is after the Variables page (and the Project Variables page) on the
  rail, with the plugin mark on its button. It is in the editor's window or
  tab, and the Properties panel (in the wide layout, as one more section).
- Its first line names the plugin. Its **Refresh** draws the page again.
- Moonglow draws the page again after each change of the module. With several
  objects, the page gets all of them.
- A field or button runs a plugin command, one step of Undo each. The window's
  **Cancel** does not take back the change: use Undo.
- If the plugin's code fails, or takes more than 250 milliseconds, the page
  shows the error instead. Other pages do not change.
- If two pages have the same name, the second gets the plugin's name in
  parentheses (`Notes (Field notes)`).
- An item in an inventory has no plugin pages.
- On a game blueprint, the page is read-only, like the others.
- Plugins › Panels does not show these pages.

[Writing plugins](16-writing-plugins.md#a-page-of-properties) tells how to
write a page.

### Creatures

A creature's editor has these pages:

- **Basic**:
  - names and tag;
  - race, appearance with its **Gallery…**, phenotype, gender, and **Sound
    set**;
  - challenge rating, category, and **Faction** with **Edit Factions** (the
    faction editor);
  - portrait;
  - conversation, with **…** and **Edit**. If the field is empty, or names a
    conversation that the module lacks, the button is **New**. It makes an empty
    conversation (the New Conversation window, named after the ResRef or tag if
    free), gives it to the object, and opens it. One Undo takes both back. A
    placeable's and door's Advanced page, and a placed object's Properties, work
    the same way. With no module open, **New** is off. With an empty field,
    Aurora's Edit opens a new, untitled conversation, and gives the object the
    name it is saved under. Moonglow asks for the name first.
  - **No interrupt**.

  Aurora has the sound set and faction on Advanced. As in Aurora, you can
  narrow the Sound set list by gender (**Both**, Male, Female) and type
  (**All**, or a type from `soundsettype.2da`).

  Click **Play Sample** to hear the Selected sound, or the first playable
  sound if Selected is unavailable. Keep clicking to hear the rest in file
  order. Playback skips duplicate names and files it can't play, then wraps
  around. Changing the sound set or creature starts the preview over.

  The races are those of racialtypes.2da that have a name, as in Aurora. A row
  with only a label, `DELETED`, or CEP's `CEP_RESERVED` is not listed.
- **Statistics**: abilities, saves, armor class, hit points, and speed, each
  with Aurora's arrows. The saves are the game's, also past level 20 with several
  classes, where Aurora's are not. The abilities count the epic Great feats. The
  Armor Class section is Aurora's: base, Dexterity, size, and natural armor,
  without gear.

  The **Combat** section at the end shows the numbers the game calculates from
  the creature and what it wears:

  - **Armor class**, with armor, shield, and items. The armor limits Dexterity,
    items' bonuses of one kind do not add up (dodge bonuses do, with Tumble and
    Haste), and a monk without armor and shield adds Wisdom and its level bonus.
    Size counts, as against an attack. A script's `GetAC` leaves out size, and
    the Dodge feat, which counts against one opponent only.
  - **Base attack bonus**, also past level 20.
  - For each hand (main hand, off hand, ranged weapon, unarmed, or each creature
    weapon): each attack's bonus in a round, for example `+15/+10` (Haste adds
    one), and the **Damage**: dice, bonus, and average of a hit, for example
    `1d8+4 (avg 8.5)`, then critical range and multiplier (`19-20/x2`). A
    creature with creature weapons shows each one's attack bonus, and **Attacks
    in a round**, each made with one of them.
  - **Saves**, **Spell resistance**, and **Hit points**, with items' bonuses.

  Hover over a number or its label to see the terms that add up. If the creature
  wears an item that it may not wear, the section names the item and leaves it
  out, as the game takes it off.

  The numbers follow the game as measured, also where it differs from the rules
  text:

  - An item's saving throw bonus over +12 counts nothing. Two items' bonuses add
    up, to +20. The tooltip names an item whose bonus does not count.
  - A **Plot** creature takes no decrease from its items (lower armor class,
    abilities, saves, attack penalties, and damage penalties). The tooltip says
    so where one is left out.
  - A creature weapon needs the Creature Weapon Proficiency feat. Without it, the
    game takes the creature weapons off and the creature fights unarmed.
  - Haste adds one attack at the first attack's bonus.
  - The section leaves out what depends on the fight: a creature that does not
    see its target yet attacks 4 lower, and one that flanks its target (with
    another attacker on the other side) attacks 2 higher.
  - An immobile creature (movement rate Immobile) that wears any item has a
    Dexterity of 3.
  - An ability is not lower than 3, also after the race's adjustment.
  - Epic levels add to the base attack bonus but not to the attacks in a round.
    Deathless Vigor gives a Pale Master more hit points after its tenth level.

  The numbers come from the creature, its items, and the module's own tables
  (ruleset.2da, baseitems.2da, the classes' tables), so changed rules there
  count. A server's scripts, hooks, and NWNX can change the numbers in the game:
  spells, effects from a spawn script, and a server's own combat rules are not
  in the file.
- **Appearance**: body parts, colors, wings, and tail.
- **Classes**: classes and levels, a cleric's domains and a wizard's school, the
  familiar, and the animal companion. **Levelup Wizard…** levels the creature up
  by the classes' packages.
- **Skills**.
- **Feats**.
- **Spells**: known or prepared, by class and level, laid out as the Feats page
  (see below).
- **Special Abilities**.
- **Inventory**.
- **Advanced**: ResRef, treasure model, corpse decay time, perception range,
  subrace, deity, variables, check boxes, and **Challenge Rating**:
  - **Calculated**: the rating before rounding and the adjustment, to two decimal
    places as in Aurora, to show how near the next rating is. You cannot edit it.
  - **Adjustment**: a number added to the rating.
  - **Challenge rating**: the rating that the creature gets, also shown on Basic.
- Scripts, Variables, Visuals, and Comments.

Moonglow calculates hit points and challenge rating again with every change (as
Aurora does on OK), with Aurora's calculation for the rating:

- The hit points count against the classes' hit dice. A template from Aurora's
  **Apply Template** (a lich, a vampire) can make the die larger: a lich has a
  d12.
- The speed is the creature's **Movement rate** (Statistics page), or the
  appearance's speed if it is **Default**.
- Equipment counts toward the rating. For **Cast Spell**, the rating
  uses the full value even if the item has run out of charges. The
  item's **Total cost** uses the charges left.

When Aurora's Creature Properties opens, it gives a creature at least one base
hit point for each level (a level 30 wizard with 20 gets 30), and the rating
changes. Moonglow does not change the hit points. So Aurora's **Calculated**
value differs for such a creature until you give it the same hit points.

On **Basic**, the **Appearance** dropdown keeps its filter when you close the
list. For example, type `minot`, choose **Minotaur**, then press Down to try
**Minotaur, Chieftain**. With the box in focus, Up, Down, Page Up, Page Down,
Home, and End use only the matches. If nothing matches, they leave the
appearance alone.

**×** beside the filter text shows all appearances again. Filtering and
clearing do not change the creature. The filter belongs to this form and this
creature or group. It also works on placed creatures in **Properties**.

**Tools › Options › General › Set a creature's portrait with its appearance** is
off unless you turn it on. Then an appearance chosen on Basic or in the
Appearance Gallery also brings the portrait that its appearance.2da row names
(`PORTRAIT`, `po_Minotaur`: portraits.2da's `Minotaur_`), in the same step. If
the row names no portrait, or one that portraits.2da lacks, the portrait stays.

- **Appearance** has wings, tail, colors, and body parts. The Preview panel shows
  the model as you change it.
  - For a creature made of parts, go to **Body Parts**. Under **Pictures of**,
    choose a part such as **Head** or **Torso**. The pictures show that part
    alone, in the creature's colors, even if armor covers it in Preview. The
    lists offer the same choices.
  - Click a picture to use it. With the gallery in focus, browse with the arrow
    keys and press **Enter** or **Space** to choose. The two sides are
    independent. Choose **0 (none)** to leave a part out.
  - In a wide window, the gallery fills the space beside the lists down to the
    last part. In a narrow window, it is above the lists.
  - With several creatures, the pictures use the first one's body and colors,
    and your choice applies to all in one Undo step.
  - Wings or a tail that are an effect (CEP's `@VFX` rows) show their particles,
    as a held torch shows its flame.
  - Each part's list offers the numbers that the creature's phenotype has a model
    of, and those of its phenotype.2da `DefaultPhenoType`, which the game falls
    back to. A phenotype with few or no parts of its own wears the default
    body's parts.
  - Moonglow draws a skin mesh body part as the game does. A mesh kept as text is
    drawn as a plain mesh. A compiled mesh follows the skeleton's bones if it was
    compiled against the skeleton (as Beamdog's HD bodies are). Otherwise it is
    not drawn at all, whatever node capart.2da hangs it from (for example, a
    custom skeleton's own bone names, such as an FFXIV body's `j_sebo_a`).
  - A custom skeleton plays the animations of its whole chain of supermodels.
    With the **Shaders** switch on, its materials' custom shaders read every
    texture that an MTR can name (`texture0` to `texture10`). Where the MTR gives
    no value for a uniform, they take the declared value, as the game does. So a
    body tinted by such a shader shows its colors.
  - A creature that had a single model keeps no body parts. An appearance with a
    body of parts gives it parts (each 1, with no belt or shoulders) and head 1
    in the same step, because the game draws no body without them.
  - A head of 0, or no head, is no head. The game draws the neck alone.
- **Feats** shows the creature's feats under **Assigned**, beside the list to
  choose from. A feat's remove button (**Remove** and its name) takes it away. As
  in Aurora, **OK** writes the feats in name order, even if nothing changed, as
  one Undo step of its own.
- Find **Feats** and **Spells** by name (**Find**) and category: the toolset's
  feat categories (combat, defensive, magical…) and the spells' talent
  categories (harmful ranged, beneficial healing…).
- **Descriptions:** hover over a skill, feat, spell, or special ability to read
  what the game says of it (Aurora's F1).
- **Special Abilities** lists each ability as **Uses** of a spell at a **Caster
  Level**.
  - Click a spell to add a use.
  - The same spell at another caster level is another ability.
  - **Ready** says whether the creature has those uses or starts with them spent.
  - (The file keeps a byte of flags for each use. BioWare's format names its bits
    Ready, Spontaneous, and Unlimited. The game reads the byte as yes or no, and
    nothing makes an ability's uses unlimited.)

The game reads a familiar only for an arcane class whose `MinAssociateLevel` in
`classes.2da` is not 255 (Wizard or Sorcerer), and an animal companion only for
a divine class (Druid, Ranger), at any level. The Classes page says when the
game will not read them. The game chooses a domain or school left **Not set**.

- **Spells** is laid out as the Feats page.
  - **Class** chooses which spellcasting class the page shows.
  - **Spell level** narrows the class's spells (its column of `spells.2da`) to
    one level. **Find** and the category narrow them too.
  - At the right are the spells that the class knows (**Known**) or has prepared
    (**Prepared**, for a class that prepares spells), by level. Each level shows
    how many the class can have ("Level 1: 2 of 3"), counted as Aurora's
    warnings do: from its spell tables, and for a preparing class, also its
    ability's bonus spells.
  - A class that knows its spells has them checked in the list.
  - For a preparing class, a click prepares one more of a spell. The number
    beside a prepared spell (with its arrows) says how many.
  - A spell's remove button (**Remove** and its name) takes it away.
  - **Meta-Magic** (preparing classes) lists the creature's metamagic feats, as
    in Aurora. With one chosen, each spell shows its casting level (Empower
    Spell raises it by two), a click prepares it at that level, and the count
    is of spells prepared so.
  - A spell prepared with metamagic is named as in Aurora's summary ("Bless
    (Empower Spell)").
  - You cannot prepare a spell whose casting level would pass 9.
  - **Clear Class Spell List**, **Save Class Spell List…**, and **Load Class
    Spell List…** act on the class's lists as a whole.
- On **Spells**, a warning names a class's first problem: spells of a level that
  it cannot cast yet, a casting ability too low for the spell level, or more
  spells than it allows.
- In the **Inventory**, equip items from the item palette into the equipment
  slots, or put them in the backpack.
  - **Equip** under the palette puts the chosen item in the first free slot it
    fits (a ring in the first free ring slot). If every such slot is taken, the
    log says so. The Equip beside a slot puts the item in that slot.
  - With an item selected, **Equip** takes it from the backpack to a free slot,
    **To Backpack** unequips it, and **Properties** opens its properties. For a
    placed object (creature, placeable, store), this is the item that the object
    holds, to change there as in Aurora. For a blueprint, it is the item's
    blueprint (edit the module's, view the game's).
  - A move (Equip, To Backpack, a drag to a slot, the backpack, or another
    inventory) keeps the item as it is, in one step, with its own name, tag,
    charges, properties, and flags, as in Aurora, even if its blueprint is gone.
    Only its place changes: a grid place in the backpack, or a slot.
  - A held item's window stays on its item when items are added, removed, or
    moved before it (also by Undo and Redo), follows it when it moves (to a
    slot, the backpack, or another object) or when the creature window's
    **Cancel** sets the lists back, and keeps its page (scroll, typing in a
    field). It closes when the item is removed, as a placed object's window
    does when the object is deleted.
  - In a narrow window (as one opens beside the area), each slot shows its name
    over the item's name, beside a smaller icon, with Equip over Remove, so the
    item's name stays in sight. A name too long is cut short, and the tooltip
    shows it whole.
  - You can also drag items:
    - from the palette onto a slot (equipped, if it fits) or the backpack
      (added);
    - from the backpack onto a slot;
    - from a slot onto the backpack, or another slot it fits.
  - If you put an item in a slot that holds one (drop or Equip beside it), the
    old item goes to the backpack, as it is, in the same step, as in Aurora. Two
    rings are not swapped.
  - A weapon dropped on the Secondary Weapon slot while the Primary Weapon slot
    is free goes in the primary, as in Aurora. So a weapon dragged there from
    the primary stays in the primary. A torch fits only the secondary, so it
    stays there. Moonglow still asks about a missing feat.
  - A right-click on an item offers **Find in Palette**, **Equip** (in a
    creature's backpack) or **To Backpack** (on a slot), **Cut**, **Copy**,
    **Paste** (not on a slot), **Remove**, and last, as in Aurora,
    **Properties**. A palette item offers **Add to Backpack**, **Equip**, and
    **Properties**, which opens the item's blueprint: edit the module's, view
    the game's.
  - **Find in Palette** chooses the blueprint in the page's item palette (left
    of the slots, or over them in a narrow window), standard palette first, then
    custom. It opens its category, scrolls to it, and clears any search that
    hides it. It is grayed if neither palette has the blueprint (removed, or
    from a hak that the module does not use).
  - A placeable's and a store's items have Find in Palette too. Their palette
    rows have Properties, and you can drag items from the palette onto them.
- **Between inventories, and within one:**
  - Drag an item from one object's inventory (backpack, equipment, contents, or
    store page) onto another's list or a creature's slot to move it there, as it
    is. Onto a store, it goes to the page for its kind (see [Stores](#stores)).
  - Hold Ctrl when you release it to copy it instead. From a game blueprint
    shown for viewing, it is always a copy.
  - Between a placed object and a blueprint, either way, the item is made from
    its blueprint, because a blueprint holds only that.
  - Drag a row onto another row of its own list to move it to that place.
  - **Copy**, **Cut**, and **Paste** carry an item from any inventory to any
    other, also in a module opened later, as a drag does.
    - **Copy**: on a row's right-click menu, or Ctrl+C with the pointer over the
      row.
    - **Cut**: on the menu, or Ctrl+X. The item is copied and taken out, in one
      step.
    - **Paste**: on the menu, **Paste (n)** in the list's heading, or Ctrl+V
      over the list.

    A placed object's item pasted into a placed object stays itself (its own
    name, tag, properties). Between a placed object and a blueprint, it is made
    from its blueprint.
  - If you equip an item and the creature lacks its feat (a weapon proficiency,
    an armor weight), Moonglow asks whether to give the creature the feat.
  - An equipped item that the creature cannot wear has a warning icon, and its
    tooltip says why. When the game loads the creature (placed or created from
    its blueprint), it moves the item to the backpack. `ActionEquipItem` does not
    put it on. So the area view and the preview leave it off too.
  - A creature can wear an item if it has one of the feats that the item needs
    (on its Feats page), and, for each kind of Use Limitation property, it fits
    one of them: a class, its race, or its alignment (an Alignment Group or a
    Specific Alignment: either kind fits). The item's worth and the creature's
    level do not matter.
  - You can mark a store's items **Infinite** (a column of its Inventory).
- **The keys:** an inventory's contents (a placeable's, a store's page, a
  creature's backpack) and a creature's equipment are one stop of Tab, after the
  palette's Find, its tree, and Add Item. A row's buttons (Remove, Infinite,
  Equip) are not stops. There:
  - the arrows choose a row;
  - **Delete** removes the selected rows, in one step. On the equipment, it
    unequips the slot at the cursor;
  - **Space** turns a store item's Infinite on or off, on several selected rows
    in one step;
  - **Shift+F10** opens the row's menu (Cut, Copy, Properties, and so on).
- **Several items at once:** Ctrl+click adds an item to the selection, or takes
  it away. Shift+click selects from the item clicked last. This works in any
  inventory (a creature's slots and backpack together).
  - Drag, Copy, or Cut one selected item to take all of them, in their order
    (slots first, then backpack), each as it is, in one step that says how many
    (**Move 3 items**, **Paste 3 items**, **Cut 3 items**). While you drag, the
    number shows beside the pointer.
  - An item that is not selected goes alone.
  - Onto a list, they all go in, each at the first free place after those before
    it.
  - Onto a row of their own list, they move together before it.
  - Onto a creature's own backpack, items from its slots come off into it.
  - Onto a creature's slot, one item goes in: the one you dragged, if it fits,
    else the first that fits. The slot's rules apply, including the free primary
    weapon slot and the missing feat question. The rest, if from another object,
    go to the backpack after what the slot held. The creature's own items stay.
  - If none fits the slot, nothing changes, and the Log says so.
  - (Aurora selects one item at a time.)
- **Dropable and Pickpocketable:** under the palette, as in Aurora, **Options**
  shows the **Selected item** and its **Dropable** and **Pickpocketable** boxes.
  - They are grayed until you click an equipped or backpack item.
  - With several items selected (see **Several items at once** above), they set
    all of them in one step, with a dash where the items differ.
  - A dropable item is left on the remains when the creature is killed (script
    function `GetDroppableFlag`).
  - A pickpocketable item can be stolen with Pick Pocket
    (`GetPickpocketableFlag`).
  - A new item has neither, and the game reads them so. A checked box writes the
    byte 1 in the item's `Dropable` or `Pickpocketable` field, and a cleared box
    leaves the field out, as Aurora does.
  - A placed creature's Inventory has the same Options. A placeable's and a
    store's do not, because Aurora writes these fields only for a creature's
    items.
- The **Creature Wizard** makes a creature from race, classes and levels, gender,
  appearance, portrait, faction, and name, and levels it by the game's packages.
  - Its appearances are pictures, narrowed by **Find**.
  - Its portraits are the race's and gender's, in the table's order, with the
    module's own among them, as in Aurora. A race with none of the gender, such
    as a monster's, lists those of no gender.
  - **All portraits** offers every creature's portrait.
  - **Find a portrait** searches the portraits that the wizard offers.
    The search keeps your selection, even if no portraits match.
  - Its categories are the custom palette's. There are no Familiars or Summoned
    Monsters, as in Aurora.
  - Its Name page takes a ResRef and Tag of your own.
- **Portraits…** chooses from the game's portraits.
  - **Select Portrait** shows **Characters and Creatures**, **Placeable Objects
    and Doors**, or **Plot Characters**, narrowed by **Race** and **Gender**,
    with the chosen portrait large at the right.
  - It opens at the object's portrait. The portraits are in rows that fill a
    scrolling well, with the spare space between them.
  - **Find a portrait** narrows the list here and in the **Creature Wizard**.
    Type part of a name, such as `hu_m` or `po_hu_m`, or a row number from
    `portraits.2da`. The search ignores case. To see the ResRef and row
    number, move the pointer over a portrait.
  - Press **Ctrl+F** in the portrait grid to search. **Down** or **Enter**
    selects the first match. With the field empty, either key returns to
    the grid and keeps your choice.
  - To clear the search, click the × or press **Esc** in the field.
    Press **Esc** again to cancel the dialog.
  - Click, or use the arrow keys, Home, End, Page Up, or Page Down, to choose.
  - **OK** (or Enter, or a double-click) takes it. **Cancel**, Esc, or the close
    button leaves the portrait as it was.
  - The count is at the left of the footer.
  - The Creature Wizard's appearances and portraits are laid out the same way,
    with the same arrow keys.

### Items

An item's editor has these pages:

- **General**: name, base item, cost, charges, stack size, plot, stolen, cursed,
  identified, and the base item's statistics.
- **Appearance**: a model, three weapon parts, or the armor's parts and colors,
  by base item. The inventory icon shows as in the game:
  - A DDS icon's rows show as stored, first row at the bottom, as a TGA icon's
    do.
  - A DDS icon with no TGA of its name anywhere shows as the game's red cross.

  You can also pick a model, and each of a weapon's three parts, by picture:
  - A model by the item's icon as it would be with it. Each picture shows what of
    the icon is drawn, at most 128 points tall, in cells the size of the largest,
    so the grid is even.
  - A weapon's part by that part alone, as large as in the icon.
  - A part with a model and no icon by its number.

  Choose an armor's parts by **Pictures of**, under their lists:
  - It shows the part chosen in the row of part buttons there, the torso first.
    Each picture has its number. A torso's picture has its armor class under it.
  - It shows two rows of pictures at a time, each one of the part's models alone,
    as the body shown wears it, in the armor's colors.
  - It opens at the armor's own part.
  - A click gives that part to the armor. The thighs, shins, and feet change on
    both sides.

  The item's model shows in the Preview panel and follows each change.
  - An armor or cloak is shown on a man, or on a woman with **Shown on ›
    Female**. An armor's inventory icon is then a woman's. (The game has no woman's icon of a
    cloak.)
  - Shown on is Tools › Options › General's **Show armor and cloaks on a woman**.
    Moonglow keeps it when it closes. Inventories, a store's pages, the
    palette's pictures, and its Preview follow it too.
  - Under it, **Race** and the phenotype choose a player race's body. Moonglow
    draws its models, and shows the icons as they are.
  - If the game has no model of an armor's part or cloak for that body, the page
    names the part, "No model made for this body", and does not draw it. That is
    what the files have, not a promise of what the game draws instead.
  - A human woman's cloak with no model of hers is shown as a man's, and the line
    says so.
  - A helmet shown alone has one model for everyone.
- **Properties**: the item properties that the base item allows, with their
  parameters.
  - **Search** over the list finds a property or one of its choices (for example,
    a spell of Cast Spell), by every word typed. When you type, every property
    with a match opens, and you can close one. When you clear the search, each is
    open or closed as before.
  - The list is a tree of one Tab stop. **Right** and **Left** open and fold a
    property's choices. **Enter** or a double-click adds the selected choice.
- Variables, Visuals, Description, and Comments.

Moonglow recalculates **Total cost** with every change. For a **Cast Spell**
property that spends charges, the game values 50 charges at full price.
At zero charges, that spell adds nothing to the cost. Single-use spells,
spells that spend zero charges, and spells with daily or unlimited uses
keep their value. **Total cost** shows the calculated amount before the
game applies its 1 gp minimum to ordinary identified items.

Charges go up to 250, the most the game reads. A stack can be larger than
the base item's limit (Aurora stops at the limit, and the game keeps the
stack whole).

An armor's part lists offer the rows of its parts_*.2da that have an `ACBONUS`,
as in Aurora. Every part's list also offers **0 (none)** first, which the game's
tables mostly leave out: an armor with no part there. As in the game, the
wearer's own body part then shows (bare skin on the preview's man or woman), or
nothing if the creature's part is 0 too. A creature's body parts offer 0 (none)
the same way, on its Appearance page. An armor whose torso has no `ACBONUS` (a
torso of 0) is clothing, as in the game: armor class 0, 1 lb, and priced as
armor class 0.

**Part colors** (under the colors on the Appearance page) give one part a color
of its own. Choose the part, then a color for any of its six channels.

- A channel at **Default** takes the armor's color. **Reset** returns it there.
- Parts with colors of their own are marked `*` in the list.
- The preview shows them, as does a creature that wears the armor, and the
  inventory icon on that part's piece, as in the game.
- Aurora has no page for these (the game added them for scripts). Moonglow keeps
  the part colors an armor already has.

The color lists, for a creature and an item, have a color for each row of the
palette texture (`pal_cloth01` and the others).

- The game's palettes have 176 rows, 0 to 175.
- A palette of your own can have up to 256, and the game draws them too. (A
  script's `SetColor` and `CopyItemAndModify` stop at 175.)
- The rows are those of the palette that the game would load, so a shorter
  replacement lists fewer colors.
- A color past the palette's last row, set by another program, keeps its number
  until you pick another. Moonglow draws it gray. What the game draws then is not
  known.
- With the list focused, the down arrow, Page Down, and End do not change such a
  color. The up arrow and Page Up step back into the list. Home goes to the
  first color.
- A part's list ends at 254, because a part's color of 255 is none and shows as
  Default.

### Placeables and doors

A placeable's or a door's editor has these pages:

- Basic: name, appearance, initial state, hit points, saves, plot, static,
  usable, and has inventory.
- **Lock**: locked, key, and DCs.
- **Trap**.
- **Area Transition** (a door's): where it leads: a door, an area transition
  trigger, or a waypoint.
- Scripts, Advanced, Variables, Visuals, Description, and Comments.

A placeable's **Inventory** page is after Basic. With **Has inventory** checked,
it holds the contents. Otherwise it says there is no inventory. A placeable can
have an inventory and not be usable: players cannot open it, but scripts can
reach what it holds. The page puts the item palette beside the contents, like a
creature's (see "The editors").

**Setup Area Transition…**, on a door's or an area transition trigger's Area
Transition page, sets where the object leads, as in Aurora.

**Go To**, beside **Destination tag**, goes to the object that the transition
leads to. Only a placed door or trigger has it, because a blueprint is in no
area.

- It finds the object as Go to Destination in the area view's menu does
  ([Areas](04-areas.md#selecting-and-arranging-objects)): a door for **Door**,
  else a waypoint, with the tag letter for letter.
- The object's area opens or comes to the front, with the object selected and
  framed.
- If several objects have the tag, Go To opens the same list as the menu, with
  the one that the game takes first.
- Go To is gray if no object has the tag or the tag is empty. It is also gray
  for objects edited together whose destination tags or types differ, or for
  more than 64 objects.

To set up a transition:

- Choose the **Target area**. With more than 30 areas, type part of the name or
  ResRef in **Filter** (case and accents do not matter), then click a match or
  use the arrow keys and Enter. Escape clears the filter, then closes the list.
  In shorter lists, type the start of a name to jump to it.
- Then click the destination on the area's map
  ([Minimaps](04-areas.md#minimaps)). A door is a blue square, an area
  transition trigger an orange diamond at the middle of its outline, and a
  waypoint a green dot. The window names the object under the pointer.
- Or choose it in the lists of the area's tagged doors, triggers, and waypoints
  beside the map. Each row shows the tag (which the transition names) and name.
- The lists show every area transition trigger, linked or not, except the object
  itself. Generic and trap triggers lead nowhere, and are not listed.
- Objects with the same tag are separate rows. The row you pick is linked.
- The areas are listed by name.
- **All**, **Doors**, **Waypoints**, and **Triggers** choose what the map and
  lists show.
- Drag the window's edges to size it. The lists take the space.
- The window opens on the set destination, if any. For a trigger, that is the
  one whose waypoint it names.

**Connection type** chooses which ends are linked:

- **Both Ways** (the default): each leads to the other.
- **Current To Target**: this door or trigger leads there. The target stays as it
  is.
- **Target To Current**: the target leads here. This one stays as it is.

What leads to a door names the door's tag (**Destination is a** Door). What leads
to a trigger leads to that trigger's **waypoint** (Destination is a Waypoint),
tagged `WP_` and the trigger's tag, at the middle of its outline, facing north.
OK makes it in the trigger's area, as in Aurora, or uses one of that tag that
already stands inside the outline. A door gets no waypoint.

If the target is a waypoint, only this end can lead to it, so Both Ways and
Target To Current are grayed. They are also grayed for a blueprint, several
objects edited together (which have no one place to lead back to), and an
object without a tag.

Under the lists, the window says what OK will do:

- the waypoints it makes or uses again;
- a tag that is still the blueprint's. Other objects can share it, so the
  transition would lead to whichever the game finds first;
- a link that OK replaces (the object it led to stays as it was);
- an area that is read-only, in a project that keeps other builders' areas so.
  OK is grayed while the chosen connection would change that area. You can
  choose one that leaves it alone.

**OK** (or a double-click) writes both ends and the waypoints at once, as one
step to undo. Cancel changes nothing. If you then Cancel the Properties window,
the transition stays as set up, and Undo takes it back whole. Moonglow checks
new waypoints for duplicate tags, like any placed object.

When you check **Static** on a placed placeable, Moonglow removes its visual
transform (scale, rotations, and offsets from Adjust Location or the rings), as
in Aurora, because the game draws a static placeable without one. This is the
same step as Static, for each placeable edited together. Undo restores the
transform. Unchecking Static brings none back.

A placeable's Advanced page has **Illuminated**: whether its light is on when
the game loads it. Scripts read and change this with `GetPlaceableIllumination`
and `SetPlaceableIllumination`.

- Aurora does not show it. The game keeps it in its own field (`LightState`),
  which Moonglow writes only after you change the box. So a placeable that you
  leave alone stays lit.
- It controls the appearance's light (placeables.2da's `LightColor`): a brazier,
  a lamp post, the invisible "Light" placeables. The light nodes of the model
  itself shine either way, as in the game.
- When it is off, the area view and preview draw the placeable without that
  light, and an invisible light's sun in the area view turns gray.
- An appearance without a light stays unlit, whatever the box says. You can
  still set the box (on unless you uncheck it), in case the row gets a light.

A **static** placeable does not reflect its appearance's environment map
(placeables.2da's `Reflection`) in the game, area view, or preview. The alpha of
its textures is transparency, as for any placeable without a map. It keeps a
texture's own map (a TXI's `envmaptexture`).

A placeable that is not static reflects its appearance's map. A map of `default`
is the game's `chrome1` (silver), wherever it stands, as in the game. It is not
the area's map (in the rural interior, `tin01`, a copper brown), which a
creature's appearance reflects. A texture's `envmaptexture default` reflects the
placeable's map. If that map is `default` or none, it reflects the area's map,
as in the game.

The faction lists (a creature's Basic page, and a placeable's, door's, trigger's,
and encounter's Advanced page) leave out the PC faction. It is only for players,
and the game puts a creature of it in Hostile.

- An object that already has it keeps it, shown as "PC (not for objects)", until
  you pick another.
- Verify Module warns of it, and of an object with no faction, which the game
  reads as PC. It does not warn of a trigger with no faction, because Aurora
  writes faction 0 for a trigger whose blueprint has none.

### Triggers and encounters

A trigger's editor has these pages: Basic (generic, area transition, or trap),
Area Transition, Trap, Scripts, Advanced, Variables, Visuals, and Comments.

An encounter's editor has these pages:

- Basic:
  - difficulty and spawn option;
  - the fewest and most creatures it spawns, 1 to 8. A minimum above the maximum
    raises the maximum to it, as in Aurora;
  - respawns;
  - on a placed encounter, its **Outline color** in the area view. This is
    Moonglow's own field (see [Areas](04-areas.md)).
- **Creature List**: from the creature palette, with unique creatures marked. To
  open a creature's blueprint, right-click a palette row and choose
  **Properties**.
- Scripts, Advanced, Variables, and Comments.

### Stores

A store's editor has these pages:

- Basic: name, sell markup and buy markdown, identify price, stolen goods, the
  most it pays for an item, and its gold.
- The **Inventory**.
- Advanced and Variables.
- **Restrictions**: base items that the store will not buy, or will only buy.
- Comments.

The Inventory has the item palette beside it, like a creature's (see "The
editors"), in the store's pages: Armor, Weapons, Potions & Scrolls, Rings &
Amulets, and Miscellaneous. In a narrow column, their tabs wrap onto more rows.
In a short window where the tabs and list are taller than the column, the column
scrolls, and the list keeps its full height.

- Each item can be infinite.
- Each item shows the store's sell and buy prices: its cost at the sell mark up
  and buy mark down, rounded down, at least 1 gp, as in Aurora. (The game adds a
  buyer's Appraise.)
- An item that you add, paste, drop, or drag in goes on the page for its kind,
  whichever page is shown (a sword dropped on Potions & Scrolls goes to
  Weapons), and that page is then shown.
- An item moved from another store keeps its infinite mark.
- In the page's list (by Tab or click), **Space** turns the selected items'
  Infinite on or off, **Delete** removes them, and **Shift+F10** opens the
  row's menu.

Wherever you add from the item palette (a store or placeable inventory, a
backpack), the palette shows the chosen item under the tree before you add it.
On a wide page where the palette is over the contents, it shows the item beside
the tree: icon, base item, cost, weight, damage or armor class, the level and
Lore it needs, and properties. When you type in its **Find**, every category with
a match opens, and you can close one. When you clear Find, each category is open
or closed as before.

### Sounds

A sound's editor has these pages:

- Basic: the sounds, the volume, and **Play** and **Stop** to hear them.
- **Positioning**: everywhere in the area, or from a place, with its distances.
- **Advanced**:
  - active;
  - play style: once, repeating, or seamlessly looping;
  - random or in order;
  - interval and its variation;
  - times of day;
  - pitch and volume variation.
- Variables and Comments.

### Waypoints

On **Basic**, **Appearance type** sets the flag that marks the waypoint in
the area view. The list always has a **Filter** field.
Enter a name or a row number. **Gallery…** opens the
[Appearance Gallery](#the-appearance-gallery) at the current flag.

A different flag leaves the name, tag, route, and map note unchanged.
To edit the map note, open **Advanced**. The other pages are **Variables**,
**Description**, and **Comments**.

## Instances

A placed object has the same pages as its blueprint. Its **Comments** hold a
note about that object alone, so two chests of one blueprint can differ. The
blueprint keeps its own comments.

All nine kinds of placed objects take comments, including sounds and items on
the ground. An item in an inventory has no area comment. Moonglow keeps the
notes in the area's `.gic` file. A new object gets an empty `Comment` field even
if the note is blank, but an encounter gets it only when you add a note. Objects
without the field can still take notes.

If the file is missing, you can still enter a note. Keep the file with its area
when you copy module files. A comment travels with its object when you cut or
copy and paste it into another area.

When you select an object, its pages show in the **Properties** panel, the lower
part of the Right Dock, under the Palette and Preview. It is there with every
area tool except Select Tiles, whose lower part is Tile Properties.

- The header says what is shown ("Placeable", "3 placeables").
- The page icons are down the left edge. Moonglow keeps the page shown for each
  object type.
- In the narrow panel, an Inventory page puts its item palette over the contents.
- There is no OK or Cancel. Each change applies at once, as one step that
  **Edit › Undo** (Ctrl+Z) takes back.
- Several objects of one type are edited together: a field you change is set on
  each, and ≠ marks where they differ.
- A selection of several types says so, and shows no fields.
- With nothing selected, the panel says: "Click an object to see its properties
  here, or drag a box over several of one type."
- For the start location, the panel says that its menu's **Adjust Location…**
  places it exactly.
- In another builder's area, in a project that keeps those read-only, you can
  only look.

A double-click on an object in the area view brings Properties to the front,
with the Right Dock unfolded. In a window under 1400 points wide, the Properties
tab is between Palette and Preview. The double-click selects the object,
whatever key is held. (A second Ctrl+click would deselect it, but a
double-click keeps it with the others.) A double-click on its row in the module
tree or Outliner goes to the object instead. A third click opens its Properties
in a tab or window, as below.

**Hide Properties**, the × at the end of the panel's header, hides only the
Properties pane, until **View › Properties Panel** brings it back.

The pages fit the narrow panel:

- The fields fill it.
- Scripts and conversations stay compactly aligned, with **…** and **Edit** on
  one line.
- A page's tables put their columns under one another. For example, a
  creature's ability scores show total and bonus as "12 (+1)", with the racial
  modifier in the tooltip.
- With the keyboard on the page icons (F6), Up and Down show the page before or
  after.

In the wide layout (2560 points wide or more, [The main window](02-main-window.md)), the panel hides while nothing editable is selected,
after the click is over.

- In **Two Columns**, its column goes, and the area gets the width.
- In **Stacked**, the palettes take the full height of the dock.
- In **One Tab Bar**, its tab leaves the bar.

In **Two Columns**, its own full-height column shows every page on one scroll,
each under its heading, in the order of the icons, which are its index:

- The page at the top is marked.
- A clicked page comes to the top. Click the top page again to bring its heading
  back.
- The wheel scrolls through all the pages.
- Tab goes from page to page, and scrolls the field into sight.
- Moonglow draws only the pages in sight.
- Moonglow keeps the top page for each object type, as it keeps the page shown in
  a narrower window, so another chest shows where you left the last one. A
  narrower window shows only that page.

**Stacked (Half-Height)** keeps the panel under the palettes at half the dock's
height, with one page shown.

Three commands open the Properties window:

- **Open in Tab**, at the end of the panel's header (under 1400, at its top).
- An object's right-click › **Properties** (in the area view, module tree, or
  Outliner).
- A triple-click on its row.

It opens as a tab or window, as Tools › Options › General › Open editors says,
with **OK** and **Cancel**. While it is open, the docked Properties pane closes.
**Pop In**, beside Maximize/Restore on the window's bar (or beside OK and Cancel
on a docked Properties tab), puts the pages back in the Right Dock.

A change to an instance does not change its blueprint or other instances.
**Reuse › Add to Palette** (on its right-click menu) turns an instance into a new
custom blueprint. A blueprint's **Update Instances** remakes its instances.
