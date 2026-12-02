---
type: Manual Page
title: Blueprints
description: Blueprints - the palettes in the Right Dock (types, Standard and Custom, search, List and Gallery, Group by, categories, the right-click menu), the Appearance Gallery, the blueprint editors (header with OK and Cancel, the page rail and pages on one scroll, sections in columns, each kind's pages including a creature's Sound set and Faction on Basic), the wizards, Update Instances, and instances in the Properties panel.
tags: [manual, blueprints, palettes]
generated: { by: claude-code/claude-opus-5-5, at: 2026-12-02T22:56:45Z }
---

# Blueprints

A **blueprint** is a template for an object: a creature (`.utc`), door
(`.utd`), encounter (`.ute`), item (`.uti`), store (`.utm`), placeable
(`.utp`), sound (`.uts`), trigger (`.utt`) or waypoint (`.utw`). Placing
one in an area makes an **instance**, a copy you can change on its own.

## Palettes

The palette (the Right Dock's Palette panel, on the right) shows the
blueprints by type. Its header, from
the top:

- **The types**: a row of icons (tiles, creatures, doors, encounters,
  items, placeables, sounds, stores, triggers, waypoints, prefabs, the
  game's invisible lights and the start location), one click each; the
  pointer over an icon names it, and the type shown is named under the
  row. The icons go to a second and a third row in a pane narrower than
  the thirteen of them, and are a dropdown with their names in a very
  narrow one (under 300 points), with Standard and Custom beside it.
  **Lights** lists the game's invisible lights, placed with a click in
  an area (and, where they are turned on, [lights of any color and
  reach](04-areas.md#lights-of-any-color-and-reach)); **Start Location**
  puts the module's start location where you next click in an area. The type shown last is the one the
  palettes open on the next time Moonglow starts, with what was typed
  in the search and the categories left open.
- **Standard** and **Custom**, beside the type's name: whose blueprints.
- **The search**, the pane's width; its clear button clears it. It
  shows the blueprints that have every word you type in their name,
  resref or tag, in any order (`chest secret`); if none has them all,
  close matches, letters in order (`lngswd` finds Longsword). What is
  typed opens every category with a match (close one again as you look;
  a blueprint it finds that arrives later, made, copied in or named so,
  opens its category too); cleared, each category is open or closed
  again as it was before the search, in the List and the Gallery alike.
- **The list's toolbar**, right over the list, in this order: the two
  arrows open and close every category, the count says how many
  blueprints the list has (or the search found), the two view buttons
  are **List** and **Gallery**, then (with the Gallery on) the
  pictures' size slider in the room left, **New…** makes a blueprint,
  and **More** has **Categories…**, **Refresh Palette** and, for
  placeables, **All Appearances…**. Where less than 60 points are left
  for the slider (a Right Dock under about 370 points), it takes a row
  of its own under the others.
- **Group by** and **Then by Category**, under the toolbar, where the
  project groups the palette another way (below), with the Gallery on,
  and in a very narrow pane (**Category**, grayed, where the project
  offers no other). In the very narrow pane the two arrows that open and
  close every category end the Group by row instead of starting the
  toolbar.

- **Standard**: the game's blueprints (and those of the module's haks),
  in the game's categories.
- **Custom**: the module's custom palette (`itempalcus.itp` for items,
  and so on: what the DM's Creator in the game shows), as Aurora shows
  it: the module's own blueprints, in the categories you give them, and
  every other entry the file has, a hak's blueprint, the override
  folder's or one there is no more. Those are viewed, not edited (Edit
  Copy makes one the module's).

### Grouped another way (Group by)

A blueprint is in one category: its palette file says so, and that is
what the game, the DM's Creator and Aurora show. A project can have
Moonglow show the same blueprints grouped another way as well, by what
each one is (Tables, Seats, Food) beside the themes its categories are,
without copying a blueprint or changing a palette file: a **grouping**,
whose rules are in the [project file](03-modules.md#palette-groupings)
(`[palette.*]` in `moonglow.toml`), shared by the team.

Where the project has one for the type shown, **Group by** is over the
list: **Category** (the palette as it is) or a grouping, by its title.
Grouped:

- **Each group** is a branch of the list, in the order the project file
  gives them (or by name, where the grouping says `order = "name"`),
  with every blueprint that falls in it: a blueprint in two groups shows
  under both. **Other**, last, has those no group takes.
  A group with no blueprint of the palette shown isn't drawn (a group
  of creatures and placeables shows among the creatures only where it
  has creatures); Verify says which groups are empty everywhere.
- **Then by Category** (on unless you turn it off) keeps the palette's
  categories inside each group (Tables › Domains of Dread › Tavern), each
  holding the group's blueprints alone; off, a group lists its
  blueprints at once, in the palette's order.
- **The search** looks within the grouping: it opens the groups with a
  match, and those without one are left out, as categories are. The
  **Gallery** shows the same groups as pictures.
- **Every row works as in the categories**: a click places it, a double
  click opens it, its right-click menu, the arrow keys (a blueprint
  shown twice is two rows, and the keys go on from the one you clicked),
  dragging into an area or, in the Custom palette, onto a category
  inside a group (the blueprint moves to that category), Favorites and
  Recent. The Standard and Custom palettes alike.
- Group by and Then by Category are each type's own, kept for the next
  start, and each grouping remembers which of its groups you left open.

The groups are worked out when the palette or the project's rules
change, not as the list is drawn: the 14,665 placeables of a large
module's palette take a few hundredths of a second. `mg find
--palette-group Kind/Tables` lists a group's blueprints on the
[command line](11-command-line.md).

### Custom palettes and categories

**The custom palettes change only where you change a blueprint.** A save
leaves a palette as it is, byte for byte (and its nasher JSON file
untouched), unless a blueprint of its type was added, changed, renamed or
deleted since the module was opened or saved (here, or outside
Moonglow in a module folder or a nasher project: a `.uti` copied into
the folder is listed as soon as the folder's files are read again, and
the palette changed is unsaved work); then only that blueprint's
entry changes, as Aurora changes it: a new one goes into its category,
an edited one whose name or category no longer matches its entry is
made right and moved to its category (one that still matches is left
alone: a talk-table name stays a `STRREF`), a deleted one's entry goes
(unless a hak still has the blueprint), and a renamed one keeps its
entry where it is. The category an entry goes into is put in order by
name, as Aurora's save puts it (entries of one name in the order they
had, the new one after them); a category no entry went into keeps the
order the file has. A new entry for a name from the talk table is its
`STRREF`, as Aurora's Build writes it (Aurora's Edit Copy writes the
text). As Aurora's save does, every creature entry gets its blueprint's
challenge rating and faction (a faction renamed, or a hak's creature
changed, moves its entries so). Every other entry keeps its fields, its
name and its place: those of a hak's blueprints are never taken out.
Unlike Aurora, a save doesn't put every category in order or drop
fields it doesn't know, so that a commit changes only what you changed.
The command line keeps the palettes the same way: `mg set`, `mg apply`,
`mg import`, `mg replace`, `mg rename` and the plugins' commands run
with `mg plugin run` bring the entries of the blueprints they change up
to date before they save.
**Refresh Palette** (under **More**) makes the custom palette of the type
shown anew from the module's and its haks' blueprints, as Aurora's
Refresh Palette does (Undo takes it back): for entries left stale by
another tool, a merge, or files changed while the module was closed.
Build › Build Module… with **Palettes** does the same for every type.
**Remove from Palette**, on the right-click menu of an entry whose
blueprint isn't the module's (a hak's, the override folder's or one
there is no more), takes that entry alone out of the palette (Undo puts
it back); the blueprint stays where it is.

A right click on a blueprint, on a category or in the room under the
list offers **New Creature…** (or the kind shown): the wizard New… opens.
In the Custom palette, a category, a group and the room also offer
**Add Category…**: the Categories window (below) opens with the
keyboard in Name, for a new one beside that category, in that group or
at the top. Type its name, then **Add Category** and OK. A project's
own groups (Group by) don't offer it.

**Categories…** (under **More**) edits the categories blueprints of the type
shown go in: **Add Category**, **Add Group** (a branch that holds
categories), **Rename** and **Remove**, in the group chosen or at the
top. The game's categories are the starting point; with a change the
module gets a list of its own, kept in the module (`placeablepal.itp` for
placeables, and so on: the palette skeleton that content packs ship in
their haks), and the blueprints' Category lists and the custom palette
follow it. A new category takes the list's next free number (one a
removed category had is given again only once the later ones are
taken), up to 255 categories in all.
- **Drag a row** to move it: onto another's upper half to go before it,
  onto its lower half to go after it, or into it if it is a group; held
  near the list's top or bottom, it scrolls the list, as the wheel does
  while you hold it. The
  module's own categories show in the order you give them, in the
  palette and in the blueprints' Category lists (the game's show by
  name, as in Aurora). With **Tools › Options › General › List a blueprint's
  categories alphabetically** on, the Category lists are in alphabetical
  order instead; the palette keeps yours.
- A renamed category keeps its blueprints. **Remove** on one the
  module's blueprints are in asks where they go: choose a category and
  **Move and Remove** (or **Keep It**); with OK they are moved there
  and the category is removed, one step to undo, and Cancel moves
  nothing.
- A name is written as the game reads text in its language (Tools › Options ›
  Language), so that the DM's Creator in the game shows it as typed; a
  name with letters that text cannot hold is refused, and says so. For
  a name in each player's language, as the game's own categories have
  theirs, name it by a talk-table line: **StrRef** and **Name by
  StrRef** take a line's number (its text shows beside it), and **Move
  Name to Talk Table** names the category by a new line of the module's
  own talk table holding the name typed (translate the line in the
  table's other languages' files). The line is added with OK, where a
  category is still named by it, and Cancel adds none; until then the
  list shows the name, and several moved in one go take a line each.
- **Use the Game's Categories** drops the module's list.
- Aurora reads custom categories from palette files kept in a module
  too, so the module's categories should show there as they are.

### Choosing, placing and the keys

Choose a blueprint to place it in an area, or drag it there. Hover over
one to see its resref, tag and, for creatures, doors, items and
placeables, a picture; for the others, what there is to say of them (a
sound's sounds, a trigger's kind, an encounter's creatures, a store's
prices, a waypoint's map note).

A row is one line: a name too long for the pane is cut short, and the
pointer over it shows it whole, with its ResRef, tag and challenge
rating. Widen the pane to see more.

**Favorites** and **Recent** sit at the top of each palette. Right-click a
blueprint › **Add to Favorites**; Recent holds the last dozen you placed.
Both are kept between sessions.

Drag a custom blueprint onto another category of the custom palette to
move it there.

**The arrow keys** move through the palette after a click in it, as in
Aurora's: **Up** and **Down** go from row to row, and a blueprint they
come to is selected, as by a click. **Left** on a blueprint goes to its
category; on a category it closes it, or goes to the one it is in.
**Right** opens a category, and goes into one that is open. **Enter**
opens the blueprint's editor (a standard one is viewed), as a double
click does, and opens or closes a category. **Home** and **End** go to
the list's top and bottom. While the
keys are on a category, the blueprint selected stays in hand. The keys
are the palette's, wherever the pointer is (Ctrl+F goes to its search;
there Escape clears what is typed, and Escape again, or Down, goes back
to the list), until the
pointer is back in an area's view, where they move the camera again;
W, A, S and D move it all along.

### List and Gallery

**List** and **Gallery**, the two view buttons of the list's toolbar,
choose how the palette shows its blueprints. **Gallery** shows them as
pictures in a grid rather than a list of names, to choose by eye (creatures, doors, items and
placeables, the types with a model, and waypoints by their flags).
Whether it is on is kept between sessions. With Gallery on, the
toolbar has the pictures' **size** slider after the view buttons (it
takes a row of its own where the pane is too narrow for it), the same
size as the Appearance Gallery's, kept; the pictures grow to fill the
pane's width. Each category's heading says how many blueprints it
has. A picture has its name under it on up to two lines (a longer one
ends in an ellipsis), and the ResRef or challenge rating on a third
where Options show them. A picture is clicked, dragged and
right-clicked as a name is; with the keys (click a picture or a
category, or Down from the search), Up and Down go a row of pictures
at a time and Left and Right a picture (Left from the first: to its
category), Home and End to the list's first and last row (a category
or a picture), Page Up and Page Down a list's height of rows (headings
and closed categories count as rows), and the row they reach is
brought into sight. While the Gallery has the keys with nothing held
to place (a category clicked), the Status Bar lists its own (**Drag**
Place, **Up** / **Down** Row of pictures, **Left** / **Right** One
picture, **Click** Select, **Alt** + **Right Drag** Turn where the
area's selection turns, **Ctrl** + **Drag** Move view); with a picture
clicked, its blueprint is held to place, and the Status Bar shows
placing's hints (**Placing** and the ResRef, **Click** Place,
**Shift** + **Click** Place more, the turn) with the Gallery's arrows
after them. The pointer resting on a picture shows it larger with its
name, ResRef, Tag (read from its blueprint once, for the picture
hovered) and challenge rating left of the Right Dock, never over the
dock or the picture (above or below it where there is no room beside
the dock), and not while something is dragged. In a window 2560
points wide or more, the Gallery's column of the Right Dock is 480
points wide (drag the line between the columns to change it; that
width is kept). The pictures are made a few at a time as they come
into sight, and only those in sight and the row after them. Each is pictured from its front, a little to the
side: a creature from the side it faces, a placeable from the side it
faces at Bearing 0 (south, as the game and Aurora show it; the
Preview opens on the same side), a shield from its front (its model
faces its bearer), and a thing made for a wall from the side that
shows it; the light goes round with the view. Each fills its picture
as it stands, a long or tall thing too (a dragon, a banner).

### The right-click menu

A blueprint's right-click menu in the palette, and what its commands
lead to:

- **Edit**: open a custom blueprint in its editor (or double-click it).
- **Replace Selected › Replace Selected with This**: the objects of that type selected in the area become
  ones of this blueprint, made as [Update Instances](#update-instances) makes them
  (Aurora has no command to replace; its Update Instances is the same
  remaking): where they stand, facing as they face, with their visual
  transform (a tilt, a scale), a trigger's or an encounter's outline and
  an encounter's spawn points. Their tag, name, scripts and variables
  become the blueprint's; **Replace Selected › Replace Selected, Keeping
  Tags and Scripts** keeps each one's own instead (a placeholder replaced
  by the real thing keeps the tag its scripts know it by), the rest coming
  from the blueprint. A placeable the blueprint makes static loses
  its transform, as checking Static does. Locked objects are left. One
  Undo puts the old ones back. With the Gallery, this swaps a placed
  object for a neighboring one in a click or two.
- **View**: open one of the game's blueprints to look at, page by page
  as its editor shows it (or double-click it). It can't be changed
  there: its fields are dimmed and take no typing, but their text can
  be chosen and copied (a click in one, Ctrl+A, Ctrl+C; a list's
  **Find** is still typed in), its pages and lists can still be looked
  through, and a change tried is refused with a note that offers **Edit
  Copy…**.
- **Copy › Copy ResRef** and **Copy › Copy Tag**: the blueprint's, to
  paste (in a script), without opening it.
- **Export…** (a custom blueprint, or the several selected): the Export
  window with them chosen, as File › Export….
- **Edit Copy…**: copy any blueprint, standard or custom, into the module
  as a new custom one, and open it. It asks for the copy's ResRef (a free
  one is offered, after your builder code where you have one, named as
  Aurora's Edit Copy names it: without `nw_`, the first free number after
  the blueprint's own, `nw_w1copy007` to `w1copy008`) and Tag first.
  The copy's window keeps it with **OK** (or its tab's close button, unless
  **Closing a window cancels its changes (as Aurora)** is on in Tools ›
  Options › General);
  its **Cancel** (or Escape) takes the copy back with what you changed in
  it, as one step that Undo takes back, so a copy made only to try
  something leaves nothing behind, as in Aurora. The module tree's
  **Copy…** of a blueprint, and an area object's **Add to Palette**
  (the new blueprint, and the object named for it), do the same. A
  wizard's blueprint is made at **Finish**, and stays when the window it
  opens is canceled, as in Aurora.
- **Delete**: remove a custom blueprint from the module (or the several
  selected: **Delete N**), as one step that Undo takes back. Where
  objects are placed from it, a window asks first, listing them as
  [Update Instances](#update-instances) does and saying how many there
  are in how many areas:
  - **Delete, Keep Instances** (Enter) removes the blueprint and leaves
    its objects where they are, as before.
  - **Delete with N Instances** removes the objects too, in
    every area, open or not, in the same step. An area that is another
    builder's and kept read-only ([claims](03-modules.md#claimed-areas)) is left as it
    is: the window says how many stay there.
  - **Cancel** (or Escape) changes nothing.

  An item's blueprint takes the items lying in areas with it; the items
  that placed objects hold (in a chest, a creature's inventory, a store)
  stay, and the window says so. With nothing placed from it, the
  blueprint is deleted without asking. The module tree's **Delete…** of
  a blueprint (or of several resources, blueprints among them) offers the
  same choice in its own window ([The main window](02-main-window.md)).
- **Preview**: show the blueprint in the model viewer. An item modeled
  lying (a sword) is stood up; a helmet and a shield show as worn, a
  shield from its front. A blueprint
  without a model (a store, a sound, a trigger, a waypoint, an
  encounter) shows its fields instead, and a store what it sells, page
  by page.
- **Update Instances** (custom blueprints): remake the objects placed
  from the blueprint ([below](#update-instances)).
- **Add to Favorites** (or **Remove from Favorites**), **Find
  References** (a **References** tab listing where the module places or
  names it, each line going there), and **Remove from Palette** (above)
  are on the same menu, with the
  plugins' commands for the type last.

### The Appearance Gallery

**Tools › Appearance Gallery**, or **All Appearances…** under
**More** in the palette's Placeables, opens the **Appearance Gallery**:
a tab
whose header holds **Placeables**, **Creatures** and **Doors** (which
table's appearances), **Find**, the size slider and the count ("838
appearances (appearance.2da)", or "12 of 838" while Find narrows it;
where the tab is narrow, the slider and the count go into the header's
**…** (More)); under it a line says what a click does, with **Use
the Selection** where it was opened for one object (with a placeable
selected in the area and the Placeables shown: "A click takes a
placeable to place. Right click gives it to the 1 placeable
selected."). Where Find leaves none, it says "No appearance matches." The picture
clicked (or the one the arrow keys moved to) shows in the Right Dock's
**Preview** (its model, still: the play button sets it moving) and
**Appearance** (its row: the name, label and model, and a creature's
model type, size, movement rate, personal space, height and blood
color, a placeable's sound, shadow size and static, a door's sound and
whether it blocks sight); floating, the tab takes the two panels into
its own window. The Status Bar names what the mouse does here (Click
Give the appearance or Take to place, Right Click Menu where the
menu's **Give to the Selection** gives it, Drag Place in an area,
Double Click and the wizard it opens; only those true at the moment)
and, at its right, the count the header says ("838 appearances", or
"12 of 838 appearances" while Find narrows it). Every appearance in
`placeables.2da`, `appearance.2da` or `genericdoors.2da` as a picture
(a creature's: the creature it gives appearances to as it is, its
head, colors, phenotype and what it wears, in each appearance; else a
plain body), those that are only an effect (flames,
sparks, shafts of light) too. It is a tab like any other: it opens as a
tab or in a window of its own as **Tools › Options › General › Open editors**
says, and can be docked beside the area or maximized. A
click on a placeable's picture takes it to place, as the palette's
click does: it shows see-through where it would go as the pointer
moves over the area's view, Q and E turn it, and a click there places a
plain, static placeable of that appearance, named for it and of no
blueprint (Shift + click: another; right click or Escape: stop). Drag a
picture into the area's view to place one the same way. A creature's
or a door's picture, clicked, is given to the objects of that kind
selected in the area shown; a placeable's is given from its right-click
menu, **Give to the Selection**. The tab stays open to try another. A
**double click** makes a blueprint of the appearance: the Placeable or
Door Wizard (the Creature Wizard for a creature) opens with it, named
for it, and the blueprint's Properties open after, as for a palette's
blueprint. **Find** narrows it by name, and the
slider sets how large the pictures are at least: they grow to fill the
tab's width (the palette's Gallery has the same slider, and the size is
kept). A model the palettes don't offer can be chosen here. A picture
framed in red, marked **No model**, is a row with no model to draw (see
"An appearance with no model" below); the pointer resting on it says
why.

**Down** in Find gives the pictures the arrow keys, with the cursor on the
first picture shown, and Enter or Space takes it as a click does.

**Gallery…** beside the appearance in a placeable's, creature's or
door's Properties (a blueprint's, or a placed one's) opens the gallery
at that object's
own appearance, so its neighbors in the table are beside it; a click
gives it to that object (**Use the Selection** goes back to the
area's selection).

### Several blueprints together

**Ctrl+click** chooses several custom blueprints of one type, and
**Shift+click** those from the one selected to the one clicked, in its
category (**Ctrl+Shift+click** adds them to those already chosen). With
several chosen, the right-click menu offers:
- **Edit N Together**: one editor for all of them. A change is set on
  each, as one undoable step (in Variables: what you add, change or
  delete, each blueprint keeping its other variables). Every page is
  offered, the lists too (below).
- **Update Instances of N**.
- **Delete N**: one window for all of them, the objects placed from them
  counted together.

#### Lists edited together

A page of a list (skills, feats, special abilities, classes, spells,
item properties, an encounter's creatures, a store's restrictions, an
inventory) shows, for several blueprints or placed objects, every
entry any of them has. One all of them have shows as it does for one;
one only some have is marked **≠ 2 of 3** (how many of how many), and
a value where those that have it differ (a rank, a level, the uses) is
marked **≠** and shows the first one's.

- **Adding** an entry adds it to each that lacks it, at the end of its
  own list, and leaves those that have it. **Give to All**, beside or
  under an entry some have, does the same; a half-checked box (a feat
  some have, a spell some know) gives it to the rest.
- **Removing** an entry (its row's **Remove**) takes it, every copy of it,
  from each that has it.
- **A value** typed or picked (a skill's rank, a class's level, an
  ability's uses, a property's parameters, an item's flags) is set on
  each that has the entry.
- Each change is one step, which Undo takes back whole, and the line
  under the window's heading says what it did: "Add feat: Added to 2;
  left: mg_b: has it already."

The rules still hold, and what one of them can't take is left, and
said: a creature takes up to 8 classes, and keeps its last one; a class
changed into one a creature has already leaves that creature (one
creature's own Classes page refuses it too, and the log says so); an item
property goes only to an item whose base item takes it. Item properties
are told apart by their type, subtype and value: an Enhancement Bonus
+1 and a +2 are two entries, and +1 added to an item with +2 gives it
both. Spells are edited per class: the class buttons are the
spellcasting classes any of them has (≠ with how many), and the page
edits that class's lists on each creature that has it; Save Class
Spell List saves one creature's, so it is grayed. A store's
restrictions show the first one's mode (≠ where others are in the
other); a base item added goes to the stores in that mode, and a mode
clicked moves each store's items to it. An inventory lists each item
blueprint they hold, with how many the first holds: an item picked in
the palette (**Add Item**), pasted (**Paste**: every item copied, in its
order, one step) or dropped from the
palette goes to each at its own first free place (a store's on the
page of its kind; a placeable without an inventory is left); a
creature's equipment shows each slot's item, ≠
where they wear others, and **Equip** there puts the item chosen in the
palette on each (what each wore goes to its backpack; the question
about a feat it lacks is asked of one creature only). The Levelup
Wizard levels one creature at a time. Moving an item from one of them
to another, and a held item's own Properties, are for one at a time.

### An object's scale

A placed creature's Properties have **Scale** on the Appearance page, a
placeable's on Basic and an item's on Appearance; a placeable's and an
item's blueprints have it too, and the game gives it to what it creates
from them. (An item carried has none; a door has none.) It is a
slider from 0.25 to 4, and the number, which takes 0.01 to 100 (the
slider shows a value past its ends at its end, and leaves it). It is the
Scale of **Adjust Location…**, written the same way. The area's view
shows it while you drag the slider, and letting go is one undoable step.
With several objects it is set on each, and the rest of each one's
visual transform (its turn, its offset, its head's own scale) stays. Set
to 1, nothing is left of it in the file where it was all the transform
said; a placed object whose blueprint has a transform keeps an entry that
says 1, so Update Instances leaves it at 1. A static placeable takes no
scale: the game draws it at its own size. Where the file's `ScaleY` or `ScaleZ` is not its `ScaleX`, the
page says that the game scales by `ScaleX` alone.

The **Preview** and the palette's picture frame the model to their window,
so the scale does not show there: look at the area, where a blueprint
about to be placed is shown at its own. Update Instances and Replace
Selected keep a placed object's scale; one placed with none before its
blueprint had one takes the blueprint's. Add to Palette leaves it out.

A creature's blueprint has no Scale: `CreateObject` ignores the visual
transform the file may hold. (`JsonToObject` of its JSON reads it, and
`CreateObject` does read a placeable's or an item's.) To scale a creature
a script creates or a spawn brings, call `SetObjectVisualTransform` in its
spawn script. What an encounter brings could not be tested.

### Update Instances

Update Instances remakes each object placed from a blueprint, as Aurora's
does. It keeps where the object stands, which way it faces, a trigger's
or encounter's outline (and an encounter's own outline color) and its
visual transform (a scale, a tilt); one that has none takes its
blueprint's. Everything else comes from
the blueprint, including the object's tag, name, scripts, local variables
and a door's transition. A window lists the objects it would change:
- **Every area**, or **Only** the area shown (named).
- **Uncheck** objects to leave them as they are; **All** and **None**
  check or uncheck every one.
- **Update N** (the number checked) changes them as one undoable step, and the log lists
  each object updated: its area, kind, tag and blueprint.
- **List Again** shows when objects were added to or removed from one of
  the areas with the window open (the list is of the areas as they
  were): Update waits until the objects are listed again, all checked.

A custom category's right-click menu updates the instances of every
blueprint in it, and **Edit › Update All Instances…** those of every
blueprint the module has.

An item's blueprint reaches the items that placed objects hold as well:
in a chest, in a creature's pack and what it has equipped, on a store's
pages, and in a bag in any of them. Each is listed with what holds it
("held item" or "equipped item"), and keeps its place in the inventory,
its slot, and what is said of it there (whether it drops or can be
stolen, a store's endless supply); how many of it there are is the
blueprint's, as in Aurora (a stack of twenty arrows becomes the
blueprint's stack: uncheck it to keep it).

### Wizards

New blueprints come from the **Wizards** menu (or the palette's **New…**). Each
type's wizard asks what Aurora's asks (the base item for an item, the
appearance for a placeable, the classes for a creature…), a palette
category and a name, then makes the blueprint, and opens its Properties
where the last page's **Launch Properties Dialog** box is checked
(unchecked at first but in the Sound Wizard and in one the Appearance
Gallery's double click opens; checked in every wizard with Tools › Options › General › [**Open a new blueprint's
Properties**](10-options.md) on). The Name
page shows the ResRef and Tag the blueprint gets, made from the name as
Aurora makes them (after [your builder code](03-modules.md#your-builder-code),
in a project where you have one): type others there to choose your own.
A ResRef the module has already is refused there; one taken between that
page and **Finish** gives the next free one from it, and no blueprint is
replaced. The Creature Wizard offers the racial types that have a name,
and a monster's portraits whatever its gender.

The wizards' lists of one choice (the Area Wizard's tilesets, the Creature Wizard's
racial types, classes, factions and palette categories, the Item Wizard's item types,
the Store Wizard's stores and the Script Wizard's lists) are each one stop of
**Tab**: Tab goes to the list, ringed while it has the keyboard, and on past it to the
next control, and the arrows move inside it. A palette category tree's **Right** opens
the category at the choice and **Left** folds it (or goes up to the category a row is
in). Tab stays in the wizard, as in every dialog on top: after its last control it goes round to its first,
**Shift+Tab** the other way. The lists take the keys of a list box while they have the keyboard: **Up** and
**Down** move the choice by one, **Home** and **End** go to the first and the last,
**Page Up** and **Page Down** move it a page, and letters typed in quick succession (a
pause of a second starts over) go to the first row that begins with them; the same
letter again goes round the rows that begin with it. The choice is scrolled into sight.
A click on the list gives it the keyboard, as does a page's opening where it has no
text field; on the Area Wizard's first page the name field has the keyboard first, so
typing there never moves the list, and **Down** (or **Up**, **Page Down**, **Page Up**)
in the field goes on into the list. In the Store Wizard, **Down** from the search field
does the same. A double click still goes on.

Each wizard (the Creature Wizard and the blueprint wizards) shows a step
list at its left ("Step N of M", with a check on the steps done, the
current one highlighted and the rest dimmer) and a page bar, an icon and
the page's title, over each page (in a window too narrow for both, the
step list is left out and the page bar names the page). The footer is **< Back**, **Next >**
(the main button), **Finish** and **Cancel**; on the last page **Finish**
is the main button and **Next >** is off. **Enter** presses the main
button while it is enabled, and **Escape** is Cancel. The blueprint
wizards are resizable, and their **Launch Properties Dialog** box is at
the footer's left on the last page.

The Item Wizard's Name page has Aurora's **Magical**: checked, choose an
**Item Level** (1-5, 6-10, 11-15, 16-20) and an **Item Quality** (Low,
Medium, High, Godly), and the item gets random properties as Aurora's
wizard gives them, from the toolset's tables for its kind of item
(`itmwizmelee.2da`, `itmwizarmor.2da`, `itmwizpotion.2da`…): the first
of the strength the level and quality reach, then weaker ones while the
item stays worth no more than an item for that level may be
(itemvalue.2da). Potions, scrolls, wands and trap kits get one; magic
staves three spells; staves, rods and wands 50 charges; scrolls and
wands may be used by bards, wizards and sorcerers, staves by wizards and
sorcerers. Only properties the base item can have are given. A magical
item is made unidentified, as Aurora makes it; gems and gauntlets get no
properties, as Aurora gives them none. Torches, books, kits,
containers and creature items aren't made magical.

## The editors

A name or description whose text is the talk table's (a StrRef, as the
game's blueprints have) shows in blue, a name with its StrRef inside its
field at the right end, a description with it under the text; typing
there gives the blueprint text of its own. The **…** after a name's
field, and at the right of a description's heading (which names the
language edited, "Description English"), edits the text in every
language.

Each blueprint opens with Aurora's pages, as a tab or in a window of
its own as **Tools › Options › General › Open editors** says (a tab at
first), or where you last put an editor of its kind. Its header shows the blueprint's kind (its icon), its
name and its ResRef (in a narrow window the ResRef is left out first,
then the name is cut short), and at its right end **OK** and
**Cancel**. Its window opens 980 points wide where the
screen has the room (Module and Area Properties 930), enough for the
page rail and a page's widest layout beside it. The pages are a column
of icons at the left, the page rail, each named in its tooltip (hold
the pointer over an icon to read it), at every width of the window:
the rail takes 32 points, leaving the rest to the pages. They stand one
after another on one scroll, each under a bar with its name, so the
wheel goes from one page into the next. The wheel over a list inside a
page (the inventory's contents, the palette, Skills, Feats, Spells,
Variables) scrolls the list alone, also at its end; over the rest of the
page, its bar or a list whose rows all fit, it scrolls the pages. Click a
page on the rail (or
press Up and Down there) to bring its bar to the top; the rail fills in
the page at the top and marks the others in view with a line at its
left edge. Tab goes from field to field down the pages, each field
brought into view as the keyboard comes to it. The rail, each list, each
tree (a palette's, the available item properties) and an inventory's
contents are one stop each, the arrows moving inside: the rail's stop is the
page in view, and a list is ringed while it has the keyboard. A list of
check boxes (feats, spells) ticks the row at its cursor with **Space**, and
a grid of pictures (an item's parts, the lighting schemes) has the one
chosen as its stop. In a list that selects several (an inventory's
contents, the haks in use), **Shift** with the arrows selects the rows from
the one chosen last and **Ctrl** with them adds the next row. Only the pages in view
are drawn, so a creature's fourteen pages cost what the few in view do.

A page's fields are grouped in sections under bold headings: a
creature's Basic page has Identity (its names and tag), Race and
Appearance (race, appearance, phenotype, gender and sound set),
Palette (its challenge rating, category and faction), Portrait and
Conversation, with its Description across the page under them; its
Statistics page has Ability Scores, Armor Class, Hit Points and Saves.
Where the page is wide enough, its sections flow into columns at least
440 points wide each, down the first column and on down the next (Tab
goes in the same order): two where the page has 912 points or more (a
docked editor with a side dock folded, a wide window), one in a docked
editor beside both docks at 1600 and in a window at its first width. Where the room beside the page rail holds
four columns of 480 points or more (a docked editor on a 3440-wide
screen: six), the pages themselves stand side by side in columns, no
more columns than the form has pages, each page under the
column that ends highest, a line between the columns, so that a
creature's fourteen pages are in view at once. A page keeps its column
while the window keeps its number of columns (a page that grows moves
only the pages under it); a list's page (Skills, Feats, Spells,
Variables) is given what room its column has left in view. The list
marks every page in view, a page clicked there comes as near the top as
the scroll goes, and Tab goes page after page in the list's order, to a
page in another column out of view too. Module Properties and Area
Properties stand their pages side by side the same way.

A creature's Classes page is in Alignment, Classes and Associates; its
Skills stand in two lists side by side where the page is wide enough;
its Advanced page's check boxes two to a row, Challenge Rating under
them. Where a page is narrow, a row of controls goes onto two lines
rather than past its edge (a door's Gallery… under its generic
appearance, a texture's replacement under its name).

An **Inventory** page (a creature's, a placeable's, a store's) stands
the item palette at its left and what it holds beside it, each column
as tall as the view less a strip under it and scrolling inside: opening
a palette category moves nothing beside it, and the wheel over a column
scrolls that column until its end (over the strip under them, the next
page's bar, it scrolls the pages). A page under 596 points wide (a
window opened beside the area under about 660) stacks them: the
palette, its tree no more than two fifths of the view, over the
contents, their names whole. An encounter's Creature List stands its
creature palette beside its list the same way.

A number field's arrows stand one over the other at its right end, as
high as the field together: click one, or hold it, or press Up and Down
in the field, for one more or one less.

Every change takes effect at once and is one undoable step. **OK**
closes the window (what was changed is the module's
already, as it is when the window is closed by its tab's close button); Cancel closes it
and sets back the fields that were changed in it since it was opened, as
one step that Undo takes back. What was changed somewhere else meanwhile
(the same object moved in its area, another field set by a script or a
plugin) stays. So you can try things and take them back: add, change or
remove an item's properties to see what it would cost and the level it
would ask for (its Total cost and Required level show each change), then
press **Cancel** or Escape, and the item, its cost and level are as they
were. (Aurora's window drops its changes when closed by its close button too.
Moonglow's tab close button keeps them, as OK does, unless **Closing a window
cancels its changes (as Aurora)** is on in Tools › Options › General: then
closing the window any way but OK (its tab's close button, the tab's **Close**,
**Close Others** or **Close All**, Ctrl+W) does what its Cancel does,
as one step that Undo takes back, and Edit Copy's copy closed so is not
made; a window with nothing changed just closes. A window closed
because its module closes, or because what it shows was deleted, is
only closed.) A placed object's Properties
have the two as well, and so do several blueprints or objects edited
together; the game's own
blueprint, shown to look at, has **Close**. Module Properties, Area
Properties (of one area or several) have them at their header's right
end too, over their pages on a rail the same way; the conversation editor,
the journal and the faction editor have the same two at their header's
right end, and the raw fields view under its fields. There Cancel sets back the fields and lists the window
changed (a conversation's lines, a journal's categories), each field
alone (an area's music, not its sounds with it); a file the window made
(`module.jrl`, `repute.fac`) is gone again, and where a faction was
removed, the objects renumbered for it are numbered back, keeping what
else was changed in them meanwhile. A text field typed in keeps the
keyboard and what is typed when another page is brought to the top (its
page stays drawn while it has the keyboard); left by a click elsewhere,
or with its window closed, it is set as it goes, and Cancel sets that
back too. Fields Moonglow does not show are kept as they are.

The editors of files saved when asked (a 2DA, a hak, a tileset, the
talk table, a script) have **OK** and **Cancel** at their header's right
end too: OK saves (a new
hak asks where; a script's Save puts its text into the module) and
closes the window; Cancel closes it as last saved, asking first where
there are unsaved changes (**Save**, **Don't Save** or **Cancel**). A
script's close buttons ask the same, and so do the talk table's for
lines changed in its own editor; lines typed for the module's fields in
other editors stay for the module's Save. (Closing a window cancels its
changes leaves these editors' close buttons as they are.) A talk table found in a hak has
**Close**.

Shared parts:

- **Name** and other text players see: localized strings (the **…**
  button opens String Edit). With Tools › Options › Language › Put text typed
  into the talk table on, what you type goes into the module's custom
  talk table as a line of its own, and the field names it: see [Text
  typed into the talk table](03-modules.md#text-typed-into-the-talk-table).
- **Tag** and **ResRef**: changing a blueprint's ResRef renames it
  everywhere, objects placed from it included (see
  [Modules](03-modules.md)); Edit Copy makes a copy under another name.
- **Scripts**: event scripts, picked from the module's and the game's
  (**Edit** opens one).
- **Variables (N)…** (N: how many it has): local variables the object
  starts with, in a window whose edges are dragged to size it; the same list is the **Variables**
  page of every Properties window (after Advanced; an item's after
  Properties), edited in place: what you change there is set when you
  leave the field you typed in (a variable added or deleted, a set
  added: at once), one step of Undo, as the window's OK sets it. Area
  Properties and Module Properties have the page too. Listed by name (each case alike;
  one added goes at the bottom, and they are saved in the order they
  were made). Ints, floats and strings are edited; an object's or a
  location's variable (which only scripts set) is shown as it is and
  kept. A string that holds a color (`#rrggbb`), or a tint's variable
  (`tdod_tint…`, an area's `tdod_wallpaper`), has a color swatch beside
  it: pick a color there, and its text is the color's. On the page, a
  color is set as its picker closes, one step of Undo, and while it is
  being picked the area view draws a placed object with it (its tint
  shown as you drag across the picker). A placed object's opens from its right-click menu too
  (**Variables…**), in the area or the module tree. **Variable sets** carry variables from
  one object to another, in any module. **Save Set…** keeps them under a
  name (a set of that name is replaced, which is said under the name);
  **Save to File…** saves them as a set file (`.vars.json`)
  wherever you choose, to share or to keep beside a module. **Add Set**
  adds a set to the variables: a saved one, chosen by its name (with the
  pointer resting on it, what it holds), or a file's (**Add from
  File…**, one or several at once). It adds rather than replaces, hence its
  name: a variable of the same name takes the set's type and value, and
  the others stay. **Copy Set** and **Paste Set** carry them without
  keeping a set: Copy Set puts the variables on the clipboard (as a set
  file's text, to paste in another object's or blueprint's Variables, in
  any module, or into a message to another builder), and Paste Set adds
  what is there as Add Set adds a saved set (text that isn't a set is
  said so in the log, and nothing is changed). A set's values are read
  as the Variables window reads them (an int may be typed `0x10`); a
  value that is no number of its type isn't saved or copied, and the log
  names it. As with Add Set, **OK** writes them. In Add Set's menu, **Manage Sets…** opens the Variable
  Sets window, where a saved set is renamed (**Rename…**: a name another
  set has, in any case, or one that can't name a file is refused) or
  deleted (**Delete**; **Undo Delete** puts the last one back while the
  window is open), and **Open Sets Folder** opens the folder they are
  kept in. Saved sets are small JSON files, `NAME.vars.json`, in the
  `variable-sets` folder of Moonglow's data folder:
  `~/.local/share/moonglow/variable-sets` on Linux,
  `%APPDATA%\Moonglow\variable-sets` on Windows and
  `~/Library/Application Support/Moonglow/variable-sets` on macOS (see
  [where Moonglow keeps its
  files](13-troubleshooting.md#where-moonglow-keeps-its-files)). They can
  be copied in, shared and edited by hand (the menu reads the folder
  each time it opens): `{ "variables": [ { "name": "MG_LOOT", "type":
  "int", "value": 3 } ] }`, each `type` one of `int`, `float` and
  `string`; object and location variables aren't kept. A file there that
  isn't a set (a JSON mistake, a type of another name) is listed as
  "NAME (not a set)", in the menu (where it can't be added) and in the
  Variable Sets window, with what is wrong with it as the pointer rests
  on it. In a project that describes
  its variables (`variables.toml`), the window offers their names as one
  is typed, sets their types and offers their values: see [Described
  variables](03-modules.md#described-variables).
- **Comments**: notes for the builder, not seen in the game.
- **Arrows after a number**, where Aurora's field has them (a creature's
  statistics, class levels, challenge rating adjustment and corpse decay
  time; placeables' and doors' hit points, hardness and saves; lock and
  trap DCs; an item's stack size, charges and additional cost, and a
  property's chance; encounters' creatures and respawns; stores' mark up
  and mark down; sounds' distances and intervals; a trigger's highlight
  height; Module Properties' starting date and time, and Area
  Properties' weather, fog, shadow opacity, music delay and check
  modifiers; the Creature, Levelup and Script Wizards' class levels and
  the Script Wizard's other numbers; the Area Wizard's and Resize Area's
  size; Adjust Location's position, bearing, scale, rotations and
  translations; Options' spawn point marker size, recovery copy and
  conversation backup intervals): a click makes
  it one more or one less (a sound's cutoff distance and intervals ten;
  Adjust Location's position, translations and scale a tenth, its
  bearing and rotations a degree, steps of Moonglow's choosing),
  within the field's limits. Held down, an arrow goes on after a moment;
  **Up** and **Down** in the field do the same. A click, a key or a
  whole held run is one undoable step.
- **Category**: the palette category, on Basic (an item's General): a
  placed object's says "(placed in an area)".
- **Advanced** (an item's Description) ends with **Variables (N)…**
  (above) and, for a blueprint of every type but waypoints, **Update
  Instances** ([above](#update-instances)).
- **Visuals** (creatures, items, placeables, doors; triggers have the
  last part only): what Enhanced Edition's scripts can change about an
  object's look, set from the start. Aurora has no fields for these. The
  game reads them when it loads the object, so no script is needed: a
  field set here works as the script call would.
  - **Texture Replacements**: a texture of the object's model drawn with
    another. The page lists the textures its models use, each with its
    picture and what it is drawn as: its meshes' textures, the textures
    of the materials (MTRs) a mesh is drawn with *(material …)*, its
    particle emitters' *(emitter)* and its lights' lens flares
    *(flare)*. **Select Texture…** opens
    a gallery of the game's, the haks' and the module's DDS and TGA
    textures, with **Find** to search them by name and their pictures
    made as they come into sight, each in its own shape; a click chooses one, **OK** or a
    double-click takes it. The interface's pictures, which no model is
    drawn with (item, feat and spell icons, portraits, load screens, the
    area map's tiles and the GUI's own: more than three quarters of the
    game's textures), are left out unless **Interface textures too** is
    checked. The textures sit in a well with its scroll bar, their names
    in monospace; it opens at the texture chosen, or else at the one
    being replaced, ringed, which the preview at the right shows with
    its name. **OK** stays off until another is chosen; the arrow keys
    choose as they move and Enter is then **OK**; Esc or the close
    button is **Cancel**. The gallery closes
    when its page is left. The name can
    also be typed after **Drawn as**.
    **Reset** removes a replacement. PLT textures are marked *PLT*: a
    replacement draws the texture picked in their place, as it is,
    without the object's colors, as the game does. A texture whose name is longer than 16 characters is listed
    *(name too long)* with nothing to pick: a replacement names a
    texture by a resref, which holds 16. A replacement of a texture the model lacks is kept and shown
    *(not in the model)*; **Any name** adds one for any two names. The
    area view and the model viewer show them.
    - A placeable's or a door's textures are its model's; an item's,
      those of the models its base item and parts give it.
    - A creature's are its own body's: its appearance's model, or, for
      a body of parts, the parts its armor (or, without one, its own
      fields) names, its head, wings and tail. Body parts and heads are
      mostly PLTs. What it holds and its helmet and cloak are items'
      models, not listed: the game doesn't replace their textures for
      the creature, by the field or the script call.
  - **Animation Replacements**: an animation played as another. Both
    are picked from the animations of the object's model and its
    supermodels (a list with **Filter** when there are many); **Add**
    adds the pair, **Reset** removes one. Names the model lacks are kept
    and shown *(not in the model)*, and **Any name** adds any two.
  - **Shader Parameters**: an integer or four numbers a material's shader
    reads (`SetMaterialShaderUniformInt` and `…Vec4`). They do nothing
    with the stock shaders. The material is an MTR's name, and the game
    passes the values only to a mesh drawn with that MTR when the MTR
    names its own shaders (`customshadervs`, `customshaderfs`); declare
    each parameter in it too (`parameter int Name 0`). With
    [Shaders](04-areas.md#the-header) on, the area view and the
    blueprint's view draw them.
  - **Tint**, at the top of a placeable's page, where its model has a
    material that takes one: The Domains of Dread's colorways, the color
    its scripts give a placeable's fabric as the module loads. A material
    takes a tint when its MTR names the module's tint shader and declares
    `parameter float tdodTint R G B S` (red, green and blue 0 to 1, then
    the strength, 0 for the material as made). **Whole object** colors
    every such material, and each material's own row colors that one
    over it. Each has a color swatch: click it to pick a color (set when
    the picker closes, as one undoable step; while it is open, the area
    view draws a placed placeable in the color being picked), or paste one (`#2a4d8f`,
    `42, 77, 143`) with the pointer on it. What is set is a local
    variable, `tdod_tint` for the whole object and `tdod_tint_<mtr>` for
    a material (`"#rrggbb"`), which the module's script reads; **Clear**
    takes one out. The area view draws the tint as the game does, with
    the Shaders switch on. A static placeable takes none in the game (the
    client merges it into the tiles as made): the section says so, and
    Verify warns of one (`static-tint`). The variables are where a tint
    is set: a `tdodTint` stored in **Shader Parameters** as well is said
    there, and Verify warns of one a variable also sets (`tint-stored`),
    as the module's script sets the variables' over it.
  - The highlight color, the mouse cursor over the object, its text
    bubble (its name, or text that replaces it or goes before or after
    it), whether it is highlighted and named on mouse-over and with Tab,
    and how far away it can be seen (45 m unless set).
- **Lists of choices** (an appearance, a race, a part, a palette
  category, an item property's spell) work alike everywhere, the 2DA
  editor's, Area Properties' and Advanced Search's too. One of more than
  12 rows is in its names' order, as a creature's feats and spells are
  (parts and costs keep their numbers' order, an item property's values
  in Advanced Search too, categories the palette's unless Tools ›
  Options › General sorts them), and a shorter one keeps the
  game's order, where it means something (movement rates,
  difficulties); one of more than 30 has a
  **Filter** field above its rows, which narrows them by name (case and
  accents aside: `arbol` finds `Árbol`) or to a row's number, and opens
  at the row chosen, as quick with a table of tens of thousands of rows
  as with a short one. They take
  the arrow keys once clicked or reached with Tab: Up and Down choose
  the one before and after, Page Up and Page Down ten away, Home and End
  the first and last. Every other dropdown takes them the same way: a
  creature's Alignment, the Mouse cursor and Text bubble, and those of
  Options, Module Properties, the conversation, NUI, 2DA and tileset
  editors, the wizards, the resource browser and Advanced Search, and a
  described variable's dropdown of its values. Open, or with its box clicked,
  a list of choices takes letters too, as lists do on every desktop
  (a long list types into its Filter field instead): a letter goes to
  the first choice that begins with it, the same letter again to the
  next, and letters typed together to the one that begins with them all
  (after a second's rest, typing begins anew). The lists of commands (Add
  hak…) and of checks (a 2DA's flags) take them too:
  Down opens one, Up and Down (Home, End) go along its rows, and Enter or
  Space does what a click there does (a command closes the list; a check box
  leaves it open for the next). Escape closes a list and gives up the
  keys, as everywhere: click it again to go on. A creature's and a placeable's Appearance list, and a
  door's Appearance type and Generic appearance, show each appearance's
  picture beside the row the pointer rests on (Appearance type's **Use
  Generic Appearance**: the generic door chosen), and the chosen one's with
  the pointer resting on the list's box: leave it there and the picture
  follows the arrow keys. An item's lists of its model and parts (a
  model, a weapon's parts' shapes and colors, an armor's parts) show the
  item as it would be with each, its inventory icon beside its model,
  the same way (on a woman where the item is shown on one); an armor
  part's, that part alone beside them too. A creature's Appearance list
  shows the creature as it is in each appearance: its head, colors,
  gender, phenotype and what it wears (what it may not wear left off, as
  the game does). A body or armor part's list
  takes the mouse wheel too, with the pointer resting on it: down to the
  next part, up to the one before, without opening it.
- **The model in the Preview panel:** a creature's, an item's, a
  placeable's and a door's editor (a blueprint's, or a placed object's
  Properties) brings the Right Dock's **Preview** panel with its own
  model, alone, where the area's tab has the Palette and the Preview of
  the palette's choice; in a floating window it is the window's own
  right pane where the window leaves the form at least 972 points beside
  it (a new window asks for the form's 980 and the pane's 281, as much
  as the screen allows: a window narrower than that, as on a screen of
  1920 or less beside the area's docks, or one left at a narrower size,
  shows no pane, and the Preview button opens the model in a tab or
  window of its own). A change
  shows as you make it. The model is framed whole whatever the panel's
  shape (until you move or zoom the view), and stays whole, at the same
  size, as the view turns about it (tilted far over or under it, a long
  model can reach past the picture's edges); a new appearance is framed
  anew. Over the
  model is one header row:
  **Animation**, **Play** or **Pause**, **Frame**, the **Lights**,
  **Shadow** and **Shaders** switches and **Export Files…**, with what
  has no room in its **…** (More), and **Pop Out**, always there; the
  panel's own header says the model's name, its nodes, meshes and parts
  and its supermodel. The Status Bar gives the view's ways beside it:
  Drag to turn the view, Right Drag or Middle Drag to move it, Wheel to
  zoom, Shift + Wheel to zoom finer. The **Preview** button (a
  creature's Basic page, a placeable's and a door's, an item's) brings
  the panel to the front, the dock unfolded; where none is drawn (the
  area's Properties panel, a window too narrow for its pane) it opens
  the model viewer in a tab or window of its own.
- **An appearance with no model**: when the row an appearance names (a
  placeable's `placeables.2da` row, a door's `doortypes.2da` row or a
  generic door's `genericdoors.2da` row, a creature's `appearance.2da`
  row) has no model to draw, a line in red under the field says why, and
  the Preview panel says it too: the row isn't in the table,
  it names no model, it is reserved (its model is `USER`: rows a table
  keeps for builders), or the model it names is in neither the module,
  its haks nor the game, as in "No model: plc_x99 (placeables.2da row
  451, ModelName) isn't in the module, its haks or the game". The game
  draws nothing for such an object, and Aurora's area view often crashes
  on one: choose another appearance, or add the model to a hak. An
  item's Base type name says so when it isn't a `baseitems.2da` row, and
  a waypoint's Appearance type when its `waypoint.2da` row has no flag
  to draw (the game draws no waypoint: the area view shows none for it).
  A creature that is a body of parts (Human, Elf…) has no model when
  its skeleton isn't there (`pmh0`: its gender, race letter and
  phenotype, or the phenotype's default).
  Past the appearance, the models the object's parts name are checked
  too, a line under the field for each one that is in neither the
  module, its haks nor the game, as in "No model: wswls_t_250 (its
  ModelPart3) isn't in the module, its haks or the game": an item's
  pieces (a weapon's three, a helmet's or a ring's one, a cloak's) and
  an armor's parts (on a man or a woman of phenotype 0), and a body's
  head and parts. The game draws the rest of the object without that
  part. An item with no model of its own at all is drawn as its base
  item's `DefaultModel` (as the game draws its own potions), which is
  said only when that is missing too.
  Verify (**Build › Verify Module**, or **Verify** on the Top Bar) reports the same objects by the same rule
  (a part's model as a warning, placed or not), and also each model of
  the module's or a hak's that an object names and that is there but
  can't be read, with why: "Unreadable model: plc_crate9
  (placeables.2da row 451, ModelName) is there and can't be read: …".
  The Appearance lists mark each such row "(no model)" after its name,
  so you see it before you choose it, and the palette's Gallery marks a
  blueprint whose appearance has no model with **No model** in a red
  frame where its picture would be.

### Creatures

Basic (names and tag; race, appearance with its **Gallery…**,
phenotype, gender and **Sound set**; challenge rating, category and
**Faction** with **Edit Factions**, which opens the faction editor;
portrait; conversation, with **…** and an **Edit** that opens it, or, with
the field empty (or naming a conversation the module doesn't have), a
**New** that makes an empty conversation (the New Conversation window,
named after the blueprint's resref or tag where that name is free), gives
it to the object and opens it, one Undo taking both back (the same on a
placeable's and a door's Advanced page, and for a placed object's
Properties; with no module open **New** is off) -- Aurora's own Edit
with an empty field opens a new conversation, untitled, and gives the
object the name it is saved under, where Moonglow asks the name first; and **No interrupt**; the sound set and the
faction are on Advanced in Aurora; the Sound set list is narrowed by
gender (**Both**, Male, Female) and by type (**All** or a type of
soundsettype.2da), as Aurora's is, and **Play Sample** beside it plays
the set's Selected sound;
the races are those of racialtypes.2da with a name, as in Aurora: a row
with only a label, `DELETED` or CEP's `CEP_RESERVED`, is not listed),
**Statistics** (abilities, saves, armor class, hit points, speed, each
number with Aurora's arrows; the
saves are the game's, also past level 20 with several classes, where
Aurora's are not, and the abilities count the epic Great feats),
**Appearance** (body parts, colors, wings, tail), **Classes**
(classes and levels, a cleric's domains and a wizard's school, the
familiar and animal companion; **Levelup Wizard…** levels the creature up
by the classes' packages), **Skills**, **Feats**, **Spells** (known or prepared by
class and level, as the Feats page: see below), **Special Abilities**, **Inventory**, Scripts,
Advanced, Variables, Visuals, Comments.

Moonglow recomputes the creature's hit points and challenge rating with
every change, as Aurora does on OK.

With **Tools › Options › General › Set a creature's portrait with its
appearance** (off unless asked), an appearance
chosen on the Basic page or in the Appearance Gallery brings the portrait
its appearance.2da row names (`PORTRAIT`, `po_Minotaur`: portraits.2da's
`Minotaur_`), in the same step, which one Undo takes back. An appearance
that names none, or one portraits.2da lacks, leaves the portrait as it is.

- **Appearance** has the creature's wings, tail and colors, and its
  body parts; its model, as it looks now, is the Preview panel's beside
  the editor, so a change shows as you make it (a
  body part may be **0 (none)**, which draws nothing; wings or a tail
  that are an effect, CEP's `@VFX` rows, show their particles, as a
  held torch shows its flame). Each part's list
  offers the numbers the creature's phenotype has a model of and those
  its phenotype.2da `DefaultPhenoType` has, which the game falls back
  to: a phenotype with few parts of its own, or none, wears the default
  body's. A body part's
  mesh that is a skin mesh is drawn as the game draws it: as a plain
  mesh where it is kept as text; where it is compiled, following the
  skeleton's bones if it was compiled against the skeleton (as Beamdog's
  HD bodies are), else not at all; whatever node capart.2da hangs it from
  (a custom skeleton's own bone names, such as an FFXIV body's
  `j_sebo_a`). A custom skeleton plays the animations of its whole chain
  of supermodels, however long, and its materials' custom shaders, with
  the **Shaders** switch on, read every texture an MTR can name
  (`texture0` to `texture10`) and take the values their uniforms are
  declared with where the MTR gives none, as the game does: a body tinted
  by such a shader is drawn in its colors. A creature that had a
  single model keeps no body parts: given an appearance with a body of
  parts, it gets them (each 1, no belt or shoulders) and head 1 in the
  same step, since the game draws no body without them. A head of 0, or
  none, is no head: the game draws the neck alone. **Pop
  Out**, in the Preview's **…** (More), moves the model to a tab or window of its
  own (to keep elsewhere); the panel says so, and **Bring Back** returns
  it there.
- **Feats** shows the feats the creature has beside the list to choose
  from, under **Assigned**; a feat's remove button (**Remove** and its
  name) takes it away. As in Aurora, **OK** writes the creature's feats
  in the order of their names, whether or not anything changed (one step
  of Undo of its own).
- **Feats** and **Spells** are found by name (**Find**) and by category:
  the toolset's categories of feats (combat, defensive, magical…), and
  spells' talent categories (harmful ranged, beneficial healing…).
- **Descriptions:** rest the pointer on a skill, a feat, a spell or a
  special ability to read what the game says of it (Aurora's F1).
- **Special Abilities** lists each ability as the game has it: so many
  **Uses** of a spell at a **Caster Level**. Clicking a spell adds a use;
  the same spell at another caster level is another ability. **Ready**
  says whether the creature has those uses or starts with them spent.
  (The file keeps a byte of flags for each use, whose bits BioWare's
  format names Ready, Spontaneous and Unlimited; the game reads it as
  yes or no, and nothing makes an ability's uses unlimited.)

The game reads a familiar only when one of the creature's classes has
one (an arcane class whose `MinAssociateLevel` in `classes.2da` isn't
255: Wizard, Sorcerer), and an animal companion only for a divine class
(Druid, Ranger, at any level). The Classes page says when it won't.
A domain or school left **Not set** is the game's to choose.

- **Spells** is laid out as the Feats page. **Class** chooses which of
  the creature's spellcasting classes, and **Spell level** narrows the
  class's spells (its column of `spells.2da`) to one level; **Find** and
  the category narrow them too. To the right are the spells the class
  knows (**Known**) or has prepared (**Prepared**, for a class that
  prepares its spells), by level, each level with how many the class may
  have of it ("Level 1: 2 of 3", as Aurora's warnings count them: its
  spell tables, and for a class that prepares them its ability's bonus
  spells). A class that knows its spells has them checked in the list; a
  click on a spell of one that prepares them prepares one more, and the
  number beside a prepared spell (with its arrows) says how many. A
  spell's remove button (**Remove** and its name) takes it away. **Meta-Magic** (for a class that prepares its spells)
  lists the metamagic feats the creature has, as Aurora's does: with one
  chosen, each spell shows its casting level (its level raised by the
  metamagic: Empower Spell two), a click prepares it so, at that level,
  and the count beside it is of those so prepared. A spell prepared with
  metamagic is named as Aurora's summary names it ("Bless (Empower
  Spell)"). One whose casting level would pass 9 can't be prepared.
  **Clear Class Spell List**, **Save Class Spell List…** and **Load Class Spell List…** act on the class's
  lists as a whole.
- On the **Spells** page, a warning names a class's first problem:
  spells of a level the class cannot cast yet, a casting ability too low
  for the spell level, or more spells than the class allows.
- In the **Inventory**, equip items from the item palette into the
  equipment slots, or put them in the backpack. **Equip** under the
  palette puts the chosen item in the first free slot it goes in (a
  ring in the first free ring slot), and says so in the log when every
  such slot is taken; the Equip beside a slot puts it in that one. With
  an item selected, **Equip** takes it from the backpack to a free slot,
  **To Backpack** unequips it into the backpack, and **Properties**
  opens the item's properties: for a placed object (a creature, a
  placeable, a store), the item as that object holds it, to change there
  as in Aurora; for a blueprint, the item's blueprint (the module's to
  edit, the game's to look at). An item moved (Equip, To Backpack, a
  drag to a slot, to the backpack or to another object's inventory) is
  moved as it is, in one step: what was changed in it (its own name,
  tag, charges, properties, flags) goes with it, as in Aurora, and an
  item whose blueprint is gone moves too; only where it is held changes
  (an item in the backpack has a place in its grid, an equipped one its
  slot). A held item's window stays on its item while items are added,
  removed or moved before it (Undo and Redo too), follows it when it is
  moved (to a slot, the backpack or another object), and when the
  creature window's **Cancel** sets its lists back; it keeps its page as
  it was (its scroll, what is being typed in a field). It closes when the
  item is removed, as a placed object's does when the object is deleted.
  In a narrow window (as one
  opens beside the area), each slot shows its name over the item's,
  beside a smaller icon, with Equip over Remove, so the item's name stays
  in sight; a name too long for the room is cut short, and whole in its
  tip. Items are
  dragged, too: from the palette onto a slot (equipped there, if it goes
  in it) or onto the backpack (added); from the backpack onto a slot;
  from a slot onto the backpack, or onto another slot it goes in. An
  item put in a slot that holds one (dropped there, or with the Equip
  beside it) sends that one to the backpack, as it is, in the same step,
  as Aurora does; two rings are not swapped. A weapon dropped on the
  Secondary Weapon slot while the Primary Weapon slot is free goes in
  the primary, as in Aurora (a torch, which goes in the secondary alone,
  in the secondary; so one dragged there from the primary stays in the
  primary, though a missing feat is still asked about). A
  right click on an item anywhere offers the same (**Equip** or **To
  Backpack**, **Cut**, **Copy**, **Remove**, **Find in Palette**, and
  last, as in Aurora's menus, **Properties**), and on the palette's
  items **Add to Backpack**, **Equip** and **Properties**. Properties
  opens the item's blueprint: you can edit the module's blueprints and
  view the game's. **Find in Palette** chooses the item's blueprint in
  the page's item palette (at the slots' left, or over them in a narrow
  window). It looks in the standard palette first, then
  the custom one. It opens the blueprint's category, scrolls the tree to
  it, and clears any search that hides it. It is grayed out if the
  blueprint is in neither palette, for example because the blueprint was
  removed or comes from a hak the module doesn't use. A placeable's and
  a store's items have Find in Palette too, their palette rows have
  Properties, and they take an item dragged from the palette as well.
- **Between inventories, and within one:** drag an item from one object's
  inventory (a creature's backpack or equipment, a placeable's contents,
  a store's page) onto another's list or a creature's slot to move it
  there, as it is (onto a store, to the page its kind goes on: see
  [Stores](#stores)); hold Ctrl as you let go to copy it instead (a copy of
  it as it is; from the game's blueprint, shown to look at, it is always
  a copy). An item carried from a placed object to a blueprint is
  made from its blueprint there, as a blueprint holds only that (and the
  other way round). Drag a row onto
  another row of its own list to move it to that place. **Copy** (a
  row's right-click menu, or Ctrl+C with the pointer over it), **Cut**
  (the menu, or Ctrl+X: copied and taken out, in one step) and
  **Paste** (the menu, **Paste (n)** in the list's heading, or Ctrl+V
  over the list) carry an item from any inventory to any other, in any
  module open after it, as a drag carries it: a placed object's own item
  pasted into a placed object is itself (its own name, tag, properties),
  and between a placed object and a blueprint it is made from its
  blueprint. Equipping an item the
  creature lacks the feat for (a weapon proficiency, an armor weight)
  asks whether to give it the feat. An item equipped that the creature
  may not wear is marked with a warning icon in its slot, its tip saying why: the game
  takes it off, into the backpack, as it loads the creature (placed in
  an area or made from its blueprint), and `ActionEquipItem` doesn't
  put it on, so the area view and the creature's preview leave it off
  too. The creature may wear an item when it has one of the feats the
  item needs (on its Feats page), and, for each kind of Use
  Limitation property the item has, fits one of them: one of its
  classes, its race, its alignment (an Alignment Group or a Specific
  Alignment: either kind fits). An item's worth and the creature's
  level are no matter. A store's items can be marked
  **Infinite** (its Inventory's column).
- **The keys:** an inventory's contents (a placeable's, a store's page, a
  creature's backpack) and a creature's equipment are one stop of Tab,
  after the palette's Find, its tree and Add Item; a row's own buttons
  (Remove, Infinite, Equip) are no stops of their own. With the keyboard
  there, the arrows choose a row, **Delete** removes the rows selected (in
  one step; on the equipment, unequips the slot at the cursor), **Space**
  turns a store item's Infinite on or off, and **Shift+F10** opens the
  row's menu (Cut, Copy, Properties…) under it.
- **Several items at once:** Ctrl+click adds an item to those selected
  (or takes it away) and Shift+click selects the items from the one
  clicked last, in any inventory: a creature's slots and backpack
  together, a placeable's contents, a store's page. Drag one of those
  selected, or Copy or Cut it, and all of them go, in their order (a
  creature's slots first, then its backpack), each as it is, in one step
  that says how many (**Move 3 items**, **Paste 3 items**, **Cut 3
  items**); while they are dragged, how many shows beside the pointer.
  An item not selected is dragged, copied or cut alone. Onto a list
  they all go in, each at the first free place after those before it;
  onto a row of their own list they move before it together; onto a
  creature's own backpack, those of its slots come off into it. Onto a
  creature's slot, one goes in the slot: the one the drag began on
  where it goes there, else the first of them that does (the slot's own
  rules, the free primary weapon slot and the missing feat question
  included); the rest, from another object, go to the backpack after
  what the slot held, and the creature's own stay where they are. If
  none goes in that slot, nothing changes and the Log says so. (Aurora
  selects one item at a time.)
- **Dropable and Pickpocketable:** under the palette, as in Aurora's
  inventory, **Options** shows the item selected (**Selected Item**) and
  its **Dropable** and **Pickpocketable** boxes, grayed until you click
  an item, equipped or in the backpack. Ctrl+click adds an item to the
  selection (or takes it away) and Shift+click selects the items from the
  one clicked last; the boxes then set every item selected, in one step,
  and show a dash where the items differ. A dropable item is left on the
  creature's remains when it is killed (the script function
  `GetDroppableFlag`); a pickpocketable one can be stolen from it with
  Pick Pocket (`GetPickpocketableFlag`). Neither is set on a new item,
  and the game reads them so: a box set is written as the byte 1 in the
  item's `Dropable` or `Pickpocketable` field, and a box cleared leaves
  the field out, as Aurora writes them. The same Options are on a placed
  creature's Inventory, for the items it holds. A placeable's and a
  store's inventories have no such boxes: Aurora writes the fields for a
  creature's items alone.
- The **Creature Wizard** makes a creature from a race, classes and levels,
  gender, appearance, portrait, faction and name, leveled as the game's
  packages level it. Its appearances are pictures, narrowed by **Find**;
  its portraits are the race's and gender's, in the table's order, the
  module's own among them, as Aurora's wizard lists them (a race with
  none of the gender, as a monster's, those of no gender); **All
  portraits** offers every creature's portrait, not the race's alone;
  its categories are the custom palette's (no Familiars or Summoned
  Monsters, as in Aurora); and its Name page takes a ResRef and Tag of
  your own.
- **Portraits…** chooses the portrait from the game's: **Select
  Portrait** shows **Characters and Creatures**, **Placeable Objects and
  Doors** or **Plot Characters**, narrowed by **Race** and **Gender**,
  with the one chosen large at the right. It opens at the one the object has, its
  portraits in rows that fill the room (the space left over goes
  between them), in a well with its scroll bar. A click chooses one,
  the arrow keys, Home, End, Page Up and Page Down move the choice;
  **OK** (or Enter, or a double click) takes it, **Cancel**, Esc or the
  close button leaves the portrait as it was. The count is at the
  footer's left. The Creature Wizard's appearances and portraits are
  laid out the same way, the arrow keys choosing there too.

### Items

**General** (name, base item, cost, charges, stack size, plot, stolen,
cursed, identified; the base item's statistics), **Appearance** (by the
base item: a model, three weapon parts, or the armor's parts and colors,
with the inventory icon as the game shows it (a DDS icon's rows as
stored, its first row at the bottom, as a TGA's; an icon that is only a
DDS, with no TGA of its name anywhere, as the red cross the game shows
for it); a model and each of a
weapon's three parts are also chosen by picture: a model's by the item's
icon as it would be with each (what of it is drawn, at most 128 points
tall, each in a cell as large as the largest drawn, so the grid stands
in even lines and columns), a weapon's part by that part alone, as
large as it is in the icon, a part with a model and no icon by its
number, and an armor's parts under their lists by **Pictures of**: the
part chosen in the row of part buttons there (the torso first; each
picture named by its number, a torso's armor class under it), two rows
of pictures at a time, each of its models alone as the
body shown wears it, in the armor's colors, opened at the armor's own,
a click giving the armor that one (the thighs, shins and feet both
sides together); the item's model shows in the Preview panel beside the
editor and follows each change; an armor or a cloak is shown on a man or, with **Shown on
› Female**, on a woman, and an armor's inventory icon is then the one a
woman's inventory shows (the game has no woman's icon of a cloak). Shown
on is Tools › Options › General's **Show armor and cloaks on a woman**, kept
when Moonglow closes: inventories, a store's pages, the palette's
pictures and its Preview show armor and cloaks so too; under it, **Race**
and the phenotype choose the body in the same way, a player race's, its
models drawn and the icons as they are; an armor's part or a cloak the
game has no model of for that body is named, "No model made for this
body", and is not drawn. That is what the files have, not a promise of
what the game draws in its place. A human woman's cloak with no model of
hers is shown as a man's, and the line says so. A helmet shown alone has
one model for everyone and does not change), **Properties** (the item
properties its base item allows, with their parameters; **Search** over the list finds a property or one of its choices, a spell of Cast Spell, by every word typed; the list is a tree of one Tab stop, **Right** and **Left** opening and folding a property's choices, **Enter** or a double click adding the one chosen), Variables, Visuals,
Description, Comments. Moonglow recomputes the item's cost with every
change, as the game computes it. A stack can exceed its base item's
limit (Aurora stops there; the game keeps the stack whole). Charges go up
to 250, the most the game reads.

An armor's part lists offer the rows of its parts_*.2da that have an
`ACBONUS` (as Aurora's do), and **0 (none)** first for every part, which
the game's tables mostly leave out: an armor with no part there. As in
the game, the wearer's own body part then shows there (the preview's
man or woman shows bare skin); a creature whose own part is 0 as well
shows nothing there. A creature's body parts offer 0 (none) the same
way, on its Appearance page. An armor whose torso has no `ACBONUS` (a
torso of 0) is clothing, as the game has it: armor class 0, 1 lb, and
priced as armor class 0.

An armor's **Part colors** (under its colors on the Appearance page) give
one part a color of its own: choose the part, then a color for any of its
six channels. A channel left at **Default** takes the armor's color;
**Reset** returns one to it. Parts with colors of their own are marked
`*` in the list. The preview, a creature wearing the armor and its
inventory icon (a part's piece of it, as the game's inventory shows it)
show them. Aurora has no page for these (the game added them for scripts) and
Moonglow keeps the ones an armor already has.

The lists of colors, a creature's and an item's, have a color for each
row of the palette texture (`pal_cloth01` and the others): 176 in the
game's, 0 to 175, and up to 256 in one of your own, which the game draws
too (a script's `SetColor` and `CopyItemAndModify` stop at 175). The
rows are those of the palette the game would load, yours if you have
replaced it, so a shorter one lists fewer. A color past the palette's
last row, set by another program, keeps its number, which the list shows
until you pick another. Moonglow draws it gray. What the game draws for a
color past a shorter palette's last row isn't known. With the list focused, the down arrow, Page Down and
End leave it as it is. The up arrow and Page Up step back from it into
the list, and Home goes to the first color. A part's list ends at 254,
as a part's color of 255 is none and shows as Default.

### Placeables and doors

Basic (name, appearance, initial state, hit points, saves, plot, static,
usable, has inventory), **Lock** (locked, key, DCs), **Trap**, **Area
Transition** (a door's: where it leads, a door, area transition
trigger or waypoint), Scripts, Advanced, Variables, Visuals,
Description, Comments. A placeable's **Inventory** page, after Basic,
holds what it holds where **Has inventory** is checked (else it says
there is none). A placeable can have an inventory without being
usable: players
can't open it, but scripts can reach what it holds. The Inventory page
stands the item palette beside the contents as a creature's does (see
"The editors").

**Setup Area Transition…**, on a door's or an area transition trigger's
Area Transition page, sets up where it leads, as Aurora's does: choose
the **Target area**, then click a door (a blue square), an area
transition trigger (an orange diamond, at the middle of its outline) or a
waypoint (a green dot) on its map ([Minimaps](04-areas.md#minimaps); the
one under the pointer named beside it), or in the lists of its doors,
triggers and waypoints with tags beside the map, each by its tag (which
the transition names) with its name beside it. Every area transition
trigger is listed, linked or not, but the object itself; generic and
trap triggers lead nowhere and aren't. Two objects of one tag are two
rows, and the row picked is the one linked. The areas are listed by name;
**All**, **Doors**, **Waypoints** and **Triggers** choose what the map
and the lists show; the window's edges are dragged to size it, the lists
taking the room. It opens on the destination set, where there is one
(for a trigger, the one whose waypoint it names).

**Connection type** chooses which ends are linked:

- **Both Ways** (the default): each leads to the other.
- **Current To Target**: this door or trigger leads there; the target is
  left as it is.
- **Target To Current**: the target leads here; this one is left as it
  is.

What leads to a door names the door's tag (**Destination is a** Door).
What leads to a trigger leads to that trigger's **waypoint**, tagged
`WP_` and the trigger's tag, standing at the middle of the trigger's
outline, facing north (Destination is a Waypoint): OK makes it in the
trigger's area, as Aurora does, unless a waypoint of that tag already
stands inside the trigger's outline (from an earlier run), which is used
again. A door is given no waypoint. A waypoint as the target is led to
from this end alone: Both Ways and Target To Current are grayed. So are
they for a blueprint, or several objects edited together, which have no
one place to be led back to, and for an object without a tag.

Under the lists the window says what OK will do: the waypoints it makes
or uses again, a tag that is still its blueprint's (other objects may
share it, and the transition would lead to whichever the game finds
first), a link OK replaces (the object it led to is left as it was), and
an area that is read-only in a project that keeps others' areas so (OK
is grayed while the connection chosen would change it; one that leaves
it alone can still be chosen). **OK** (or a double click) writes both
ends and the waypoints at once, one step to undo; Cancel changes
nothing. Closing the Properties window with Cancel afterwards leaves the
transition as set up: Undo takes it back whole. The waypoints made are
weighed for duplicate tags as any object placed is.

Checking **Static** on a placed placeable takes its visual transform off
(its scale, rotations and offsets from Adjust Location or the rings), as
Aurora does: the game draws a static placeable without one. It is the
same step as Static, for each placeable edited together, and Undo puts
the transform back; unchecking Static gives none back.

A placeable's Advanced page has **Illuminated**: whether its light is on
when the game loads it, the state scripts read and change with
`GetPlaceableIllumination` and `SetPlaceableIllumination`. Aurora doesn't
show it; the game keeps it in a field of its own (`LightState`), which
Moonglow writes only once the box is changed, so a placeable left as it
is stays lit, as it always was. The light it turns on and off is its
appearance's (placeables.2da's `LightColor`: a brazier, a lamp post, the
invisible "Light" placeables); the light nodes of the placeable's own
model shine either way, as they do in the game. Off, the area view and
the preview draw the placeable without that light, and an invisible
light's sun in the area view turns gray. An appearance without a light
isn't lit by the game whatever the box says; the box can be set all the
same (on unless you uncheck it), for when the appearance's row gains a
light later.

A **static** placeable doesn't reflect its appearance's environment map
(placeables.2da's `Reflection`) in the game, and doesn't in the area view
or the preview: the alpha of its textures is their transparency, as for
any placeable without one. A texture's own map (a TXI's `envmaptexture`)
it keeps. A placeable that isn't static reflects its appearance's map,
`default` being the game's `chrome1` (silver) wherever it stands, as in
the game: not the area's map (in the rural interior, `tin01`, a copper
brown), which a creature's appearance reflects. A texture's own
`envmaptexture default` reflects the map its placeable names, and the
area's where the placeable's is `default` or none, as in the game.

The faction lists (a creature's Basic page, a placeable's, a door's, a
trigger's and an encounter's Advanced page) leave out the PC faction: it is the
players' alone, and the game puts a creature of it in Hostile. An object
that already has it keeps it, shown as "PC (not for objects)", until
another is picked; Verify Module warns of it, and of an object with no
faction at all, which the game reads as the PC faction (of a
trigger's, no: Aurora writes faction 0 for a trigger whose blueprint
has none).

### Triggers and encounters

Triggers: Basic (generic, area transition or trap), Area Transition, Trap,
Scripts, Advanced, Variables, Visuals, Comments. Encounters: Basic (difficulty, spawn option,
the fewest and most creatures it spawns, 1 to 8: a minimum typed above the
maximum raises the maximum to it, as Aurora's does; respawns; on a
placed encounter, its **Outline color** in the area view, Moonglow's own:
see [Areas](04-areas.md)), **Creature List** (from the creature palette, with unique
creatures marked; right-click a palette row and choose **Properties** to
open the creature's blueprint), Scripts, Advanced, Variables, Comments.

### Stores

Basic (name, sell markup and buy markdown, identify price, stolen goods,
the most it pays for an item, its gold), the **Inventory**, Advanced,
Variables, **Restrictions** (base items the store will not buy, or will
only buy) and Comments. The Inventory, the item palette beside it as a
creature's (see "The editors"), stands in its store pages (Armor,
Weapons, Potions & Scrolls, Rings & Amulets, Miscellaneous; their tabs
go onto a second row where the column is too narrow for one), each item
optionally infinite, and listed with what the store sells it for and
buys it for: its cost at the store's sell mark up and buy mark down,
rounded down and 1 gp at the least, as Aurora's Inventory shows them (a
buyer's Appraise is the game's to add). An item added, pasted, dropped
from the palette or dragged in from another inventory goes on the page
its kind belongs on, whichever page is shown (a sword dropped on Potions
& Scrolls goes to Weapons), and that page is then shown; one moved in
from another store keeps its own infinite mark. With the page's list
reached by Tab or a click, **Space** turns the selected items' Infinite on
or off, **Delete** removes them and **Shift+F10** opens the row's menu.

Wherever items are added from the item palette (a store's or a
placeable's inventory, a creature's backpack), the item chosen in the
palette is shown under the tree (beside it, where the palette stands over
the contents on a wide page) before you add it: its icon, base item, cost,
weight, damage or armor class, the level and Lore it needs, and its
properties.

### Sounds

Basic (the sounds, volume, **Play** and **Stop** to hear them),
**Positioning** (everywhere in the area, or from a place, with its
distances), **Advanced** (active, play style: once, repeating or seamlessly
looping; random or in order; interval and its variation; times of day;
pitch and volume variation), Variables, Comments.

### Waypoints

Basic (name, tag, appearance, map note), Advanced, Variables,
Description, Comments.

## Instances

An object placed in an area has the same pages as its blueprint, less
its Comments. Select it and they show in the **Properties** panel, the
Right Dock's lower section under the Palette and the Preview, with every
area tool but Select Tiles (whose lower section is Tile Properties): the
header says what is shown ("Placeable", "3 placeables"), and the pages
are the icons down the panel's left edge (the page shown is kept for
each type of object; in the panel's narrow room an Inventory page
stands its item palette over what it holds). There is no OK or Cancel: each change is the
module's at once, one step that **Edit › Undo** (Ctrl+Z) takes back.
Several objects of one type selected are edited together (each field
changed is set on each; ≠ marks where they differ); a selection of
several types says so and shows no fields. With nothing selected the
panel says how to choose ("Click an object to see its properties here,
or drag a box over several of one type."); with the start location
selected, that its menu's **Adjust Location…** places it exactly. In an area another builder
holds, in a project that keeps those read-only, the fields are only
looked at.

A double click on an object in the area's view shows the Properties
panel in front, the Right Dock unfolded on it (in a window under 1400
points wide, its Properties tab between Palette and Preview); the object
is selected, whatever key is held (a second click with Ctrl would take
it out of the selection: a double click keeps it, with the others). A
double click on its row in the module tree or the Outliner goes to it
instead, and a third click opens its Properties in a tab or window, as
below. **Hide Properties**, the × at the panel's header's end, hides the
Properties pane alone until **View › Properties Panel** brings it back.
In the panel's narrow room the pages fit its width: the fields fill it,
scripts and conversations stay compactly aligned with their **…** and
**Edit** on one line, and a page's tables stand their columns under one
another (a creature's ability scores show each total and bonus as
"12 (+1)", the racial modifier in its tip). With the keyboard on the
pages' icons (F6), Up and Down show the page before or after. In the
wide layout (a window 2560 points wide or more, [The main
window](02-main-window.md)) the panel hides while nothing editable is
selected, once the click is over: in **Two Columns** its column goes
and the area gets that width back, in **Stacked** the palettes take the
dock's whole height, and in **One Tab Bar** its tab leaves the bar. In
its own full-height column (**Two Columns**) it shows every page on
one scroll instead, each under its heading in the icons' order, and
the icons are its index: the page at the top is marked, a page clicked
comes to the top (the page at the top clicked again brings its heading
back), the wheel scrolls through them all, and Tab goes from
page to page, the field it reaches scrolled into sight. Only the pages
in sight are drawn. The page at the top is kept for each type of object,
as the page shown is in a narrower window: another chest shows the place
the last one was left at, and a narrower window shows that page alone.
**Stacked (Half-Height)** keeps it under the palettes at half the
dock's height, one page shown. **Open in Tab**, at the panel's header's
end (under 1400, at its top), an object's right-click › **Properties**
(in the area's view, the module tree or the Outliner) and a triple click
on its row open the Properties window, a tab or a window as Tools ›
Options › General › Open editors says, with **OK** and **Cancel**, and
close the docked Properties pane while it is open; **Pop In**, beside
Maximize/Restore on the window's bar (or beside OK and Cancel on a
docked Properties tab), puts them back in the Right Dock. Changing an instance changes neither its blueprint nor other
instances. **Reuse › Add to
Palette** (its right-click menu) turns an instance into a new custom
blueprint, and **Update Instances** on a blueprint remakes its instances from it.
