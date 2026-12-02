---
type: Manual Page
title: The main window
description: The main window - the Top Bar, the menus, Quick Open (go to a resource or a command by its name; the Command Palette is Quick Open among the commands), keyboard shortcuts, the three docks (what they hold, folding, the Right Dock's sections, the Properties panel and its states, tool sections) and how they yield in narrow and wide windows, the module tree (names, ResRefs, tags and file extensions), the Outliner (an area's start location and placed objects by kind, with the show or hide eyes; folding it to its header), tabs, editor groups, floating windows, dialogs, Escape, undo and redo, the palette and the galleries, the resource browser, the model viewer, the Bottom Dock (Problems, Search Results, the report tabs, the log), the Status Bar (switches, hints, counts and the running job), updates (the check and installing an update from the app), and screen readers and desktop agents.
tags: [manual, window, shortcuts]
generated: { by: claude-code/claude-opus-5-5, at: 2026-12-02T22:56:45Z }
---

# The main window

From top to bottom: the **Top Bar** (the menus, the common
commands and the **Quick Open** field, in one row), then the **Left Dock** with its two panels, each
on a tab of its own (**Module**, the module tree, and **Resources**, the
resource browser), and under them, while an area is in front, the
**Outliner** (what the area holds: see [The Outliner](#the-outliner)), the
**tabs** in the middle and the **Right Dock** on the right, with the
**Palette** and **Preview** panels on two tabs beside an area, and
**Properties** (what is selected) under them (beside another editor,
that editor's own panels: see [The docks](#the-docks)), the
**log**, **Problems** and **Search Results** in the Bottom Dock under the
tabs (beside a script, its Compiler and Bookmarks too; beside a NUI
window, its Checks: see [The Bottom Dock](#the-bottom-dock)), and the
**Status Bar** (the Bottom Dock's
switches at its left and, while the log is closed, its last line; in its
middle the **hints** of the tab you work in, each a key or a gesture and
what it does; at its right that tab's counts, a job while one runs, the
module's name, "(modified)" while there are unsaved changes, and the
game's folder: rest the pointer on the name for the module's file, on
the folder for its whole path). See [The Status Bar](#the-status-bar).

The Top Bar's buttons are icons: **New**, **Open** and **Save** after
the menus, then **Undo** and **Redo**; in its middle the **Quick Open**
field ("Go to resource or command", with its key, Ctrl+P, at its right
end: see [Quick Open](#quick-open)); at its right end **Compile**,
**Verify** and **Test Module**, with an arrow beside Test Module whose
menu has **Test Module, Choose Character**. Rest the pointer on a button
and its tip names it, with its key. In a window under 1300 points wide
Compile, Verify and Test Module show their icons alone too, and the
Quick Open field is at most 300 points wide (440 in a wider one). As the
window narrows, the field narrows with the room the bar leaves it, then
becomes its icon (a magnifying glass, its key in its tip); narrower
still the build actions go (Compile, Verify and Test Module), then the
Quick Open icon, and last the quick actions (New, Open, Save, Undo and
Redo): each is in the menus as well (File, Edit, Build), and Quick Open
still opens by its key and by Help › Command Palette…, its field then
drawn over the bar's middle. The window can't be made narrower than the menus
(420 by 320 points, which grow with Options › General › Interface size
and follow it as soon as it changes); one left smaller opens at that
size. The Top Bar
is the same whatever an editor shows: each editor's one-row header
yields to its own width. The icons are Moonglow's own drawings, one to a
command. Other common commands have homes of their own:
**Module Properties** (a box) and **New Area** (the Area Wizard, a
plus) are icons on the Module panel's tab bar, beside **Expand All** and
**Collapse All**; **View › Go to Start Location** is also the button
under the area view's compass (it and the Start filter show its circled
arrow); the resource browser is the Left Dock's Resources tab (Tools ›
Resource Browser), and the palettes and the Preview are the Right
Dock's panels (Tools › Palettes, Tools › Preview). Each kind of object has one icon wherever it appears: on the area's header and in the palette's row of types. The icons are one gray; with **Colored icons** (Options › General, off by default) each kind's icon in the module tree, the Outliner, the palette's row of types, the Resources panel, Quick Open and the hak editor's list has a color of its own.

## Menus

| Menu | Commands |
| --- | --- |
| File | New Module…, Open Module…, Open Folder…, Recent Modules (with [Remove from List](01-getting-started.md#the-welcome-page)), Save, Save As…, Save As nasher Project…, Project ([the project's commands](03-modules.md#the-projects-commands): its update and submit), Import…, Import Files…, Import Folder… ([files dropped onto the window](03-modules.md#import-and-export) are imported too), Export…, [Export Changed Resources…](03-modules.md#import-and-export), Import Conversation…, Close, Exit |
| Edit | Undo, Redo (each names the module's step it takes, or, from a hak's or a 2DA's editor, that editor's: see Undo and redo under [Tabs and windows](#tabs-and-windows); with the keyboard in a script's editor they are the script's own and say plain Undo and Redo: see [Scripts](07-scripts.md)), Module Properties, Builder Code… ([your code](03-modules.md#your-builder-code), for a module folder or a nasher project), Claims Table… ([whose each area is](03-modules.md#claimed-areas), in a project that keeps claims), Resize Area…, Rotate Area…, Shift Height…, Change Tileset… ([Areas](04-areas.md)), Find Instance…, Prefabs, Edit Areas Together…, Update All Instances… ([every blueprint's](05-blueprints.md#update-instances)), Find and Replace Text…, Find References…, Advanced Search…, Convert Indentation to Tabs, Convert Indentation to Spaces (the script in front: see [Scripts](07-scripts.md)) |
| View | Left Dock (the Module and Resources panels), Right Dock (the Palette, Preview, and Properties panels, plus Tile Properties), Properties Panel (beside an area, its Properties pane alone), Reference Pane (beside a script, its Reference: [Scripts](07-scripts.md)), Log (each checked while shown), Copy Log, Save Log…, Clear Log, Go to Start Location, Split Editor (see [Tabs and windows](#tabs-and-windows)), Interface Size (Zoom In, Zoom Out, Reset Zoom, and the sizes from 90% to 300%, the one in use checked: Options › General › Interface size), Hide All Panels (Show All Panels while they are hidden), Reset Layout |
| Wizards | Area Wizard…, Creature Wizard…, a wizard for each other blueprint type (Door, Encounter, Item, Placeable, Sound, Store, Trigger, Waypoint), and the enabled plugins' wizards |
| Tools | New Conversation…, Faction Editor, Journal Editor, Talk Table, 2DA File…, New Script…, New NUI Window… ([NUI Creator](18-nui-creator.md)), Palettes, Preview, Appearance Gallery, Resource Browser, Tilesets (New Tileset…, Open Tileset…), Haks (New Hak, Open Hak…, Build Hak from Folder…), Reload Resources, Options… |
| Build | Compile All Scripts, Compile Models, Build Module…, Publish to NWSync…, NWSync Content…, Verify Module, Round-Trip Check, Test Module, Test Module, Choose Character, Stop Test Server (while Test Module's local server runs), Pack *file* and Add Left-Out Files to nasher.cfg (both in a nasher project alone), Area Statistics |
| Plugins | the commands of the plugins you have enabled, **Panels** (their panels, where they have any), Manage Plugins (the Plugins tab), Install Plugin from File… ([Plugins](15-plugins.md)); the Plugins tab is a document tab in the middle, brought to the front where it is open already and closed from its tab's menu as any tab |
| Help | User Manual, Command Palette… ([Quick Open](#quick-open)), Check for Updates… ([Updates](#updates)), About Moonglow Toolset |

**The menus by the keyboard.** Alt, pressed and let go on its own, or
F10 opens the first menu; the same closes the menus. (With the pointer
over an area's view, F10 is Select Tiles or Objects, as in Aurora: Alt
opens the menus there.) Left and Right go
from menu to menu, round the ends; Up and Down from row to row, past the
lines and the rows that can't be chosen now; Enter or Space chooses the
row marked. Right on a row with a submenu opens it, Left closes it;
Escape closes the submenu the keys are in, else the menus. With a menu
open, the pointer over another menu's name opens that one. Alt and a
menu's first letter (underlined: Alt+F for File, Alt+V for View) opens
that menu, and with a menu open a letter goes to the next row that
begins with it. A command given Alt and a menu's letter in Options ›
Keyboard has that key instead of the menu; AltGr and a letter (another
layout's character) opens none.

## Quick Open

**Quick Open** (the Top Bar's field, or **Ctrl+P**) goes to a resource
or a command by its name: click the field or press its key, type part
of a name, choose with the arrow keys, and Enter opens or runs it (a
click on a row does too). Under the field a list shows what it finds,
best first, at most 50 at a time; a last line says how many more there
are, and typing more narrows them. In three groups:

- **the module's resources**, by their file's name (`hello.nss`, so
  by their ResRef too) and, for an area or a blueprint, by its name, as
  the Module panel's Filter finds them; the objects placed in an area,
  their names and tags, which the Filter also looks through, are left
  out. One opens as a double-click in the module tree opens it: an
  area's tab, a script's editor, a blueprint's Properties (one already
  open comes to the front of its window); one with no editor (a
  compiled script, a texture) opens read-only, as the Resources panel
  shows it (a texture as its picture);
- **the commands**: those of the menus, the enabled plugins' commands,
  exporters, importers, wizards and panels, and the open project's
  commands (File › Project), each with its menu and its key. One that
  can't be used now is dimmed, its tip says why, and Enter leaves it;
- **the load order's resources** (the game's, your haks', override's),
  which open read-only, as the Resources panel opens them, each with
  where the game reads it from. One your module has too (a script it
  overrides) is listed once, as the module's.

A last word that names a type narrows the resources to that type:
`.utc` (alone, or after other words) lists the creatures' blueprints,
and `hello nss` finds `hello.nss` and not `hello.ncs`.

Within a group, the resources that open in a tab of their kind or in a
view of their own (a script, an area, a blueprint, a conversation, a
model, a 2DA, a text, a texture, a sound) come before the rest (a
compiled script, a script's debug file, a walkmesh), each half in this order: a name equal to what you typed first, then one that begins with
it, then one where it begins a word (`formosa` in `m1q3_formosa_9`),
then one that has it anywhere, then one that has every word you typed
apart (`sword iron` finds "Iron Sword"), and last a command found only
with its menu's name (`mod build` finds Verify Module, in the Build
menu). At each step a match on the name comes before one on the ResRef,
then one on the file's name, then the shorter name, then the
alphabetical order. Case and accents don't count: `arbol` finds
"Árbol".

With nothing typed it offers the areas of this module you opened last,
most recent first (an area of another module needs its module opened:
File › Recent Modules). With no module open, it offers the recent
modules (choosing one opens it, asking first about unsaved work as File ›
Open Module… does) and the commands that work without a module.

**Help › Command Palette…** (Ctrl+Shift+P) is Quick Open among the
commands alone: it opens the field with `>` typed, and whatever follows
a `>` is looked for among the commands only.

In the field, Down and Up move the choice (from the last back to the
first), Page Down and Page Up by a page; Tab stays in the field while
the list is open; **Escape** closes it and gives the keys back to what
had them (an area's view keeps its keys: W moves its camera again; a
field you were typing in takes your typing again). A click outside
closes it without running anything. While you type in it, a key that
types is the field's (a command given a plain letter waits), and Undo
and Redo (Ctrl+Z, Ctrl+Shift+Z) take back your typing, never the
module's last change. Of the commands with keys, those that save,
build, test, show a panel, open a view or a tool, or help run from the
field and close Quick Open (Ctrl+S saves the module, F9 tests it, F1
opens the manual); those that change or close the module, a resource
or a tab wait (Undo, Redo, New, Open and Close Module, Import, the
wizards, New Script, Close Tab and the tabs' and panes' keys, Reload
Resources, Clear Log), as do the plugins' and the project's commands.
A menu opened by its key (Alt, F10) closes Quick Open. While an input
method composes a character, Enter, the arrows and Escape are its.
While a job has the window, Quick Open is dimmed.

Ctrl+P is Quick Open's key unless you gave Ctrl+P to another command
(in Tools › Options › Keyboard, or a plugin or a project gave it to
one of theirs): that command keeps it, and Quick Open is then without a
key (its field shows none) until Ctrl+P is free again, or until you
give Quick Open a key of your own, which its field then shows. Tools ›
Options › Keyboard shows it so before you apply: no conflict, and on
Quick Open's row "No key while … has Ctrl+P". Any command can be given
a key there.

## Keyboard shortcuts

On macOS, Cmd takes the place of Ctrl. These are the default keys
(Aurora's, where Aurora has the command). **Tools › Options › Keyboard**
changes them, all but Ctrl and a digit and the copy, cut and paste
keys below; the menus show the current keys.

| Keys | Command |
| --- | --- |
| Ctrl+N | New module |
| Ctrl+O | Open module |
| Ctrl+S | Save the module; in a script editor that has the keyboard, the script into the module (its own Save: see [Scripts](07-scripts.md)) |
| Ctrl+Z | Undo |
| Ctrl+Y, Ctrl+Shift+Z | Redo |
| Ctrl+H | Find and Replace Text (opens the Bottom Dock on Search Results) |
| Ctrl+Alt+A | Area Wizard |
| Ctrl+Alt+F | Faction Editor |
| Ctrl+Alt+J | Journal Editor |
| F7 | Compile all scripts |
| F9 | Save and test the module in the game |
| Shift+F9 | Save and test it, choosing the character in the game |
| F1 | User Manual |
| Ctrl+Alt+V | New Conversation |
| Ctrl+Alt+S | New Script |
| Ctrl+Alt+C | Creature Wizard |
| Ctrl+Alt+I | Item Wizard |
| Ctrl+Alt+R | Reorient Camera: the camera of the area shown last faces north again (the button under its compass) |
| F11 | Full screen |
| Alt+X | Exit (File › Exit, Aurora's key) |
| Ctrl+W, Ctrl+F4 | Close the tab in front (of the editor group with the focus) |
| Ctrl+Tab, Ctrl+Page Down | Next tab (of the group with the focus) |
| Ctrl+Shift+Tab, Ctrl+Page Up | Previous tab |
| Ctrl+1 to Ctrl+9 | The tab of that number in the editor group with the focus, or in a window of several tabs with the focus (Ctrl+9: its last), except while you type in a text field (in the script editor Ctrl and a digit is a bookmark); not in the Options |
| Ctrl+\ | Split Editor: the tab in front to another editor group (a new one at the right where there is one group) |
| Ctrl+Shift+T | Reopen the tab closed last |
| Ctrl+Shift+M | Maximize the window of the tab in front, or put it back |
| F6, Shift+F6 | The arrow keys to the next pane, left to right and then down (the Left Dock's panel shown, the Outliner under it while an area, a conversation, a 2DA, a NUI window, a tileset or the Faction Editor is in front (a conversation's bookmarks, a table's bookmarks and columns, a NUI window's tree, a tileset's parts, the factions; with no module open, a table's columns are the Left Dock's Outliner alone), a floating conversation's, table's or NUI window's window's Outliner at its left, the middle, the Right Dock's panel in front where the dock is drawn (and an open tool section's, each its own stop; and Properties or Tile Properties under it: Properties' page shown on its rail, and Tile Properties' first control, take the keyboard; a table's Cell its Value field and References its button; a talk table's String its Text; a NUI window's Components its Find a control field); a NUI window's Checks, in the Bottom Dock, its first row's control; Problems its first finding's place; a tileset's Textures its first Copy), a floating editor's window's right pane, the log), or the one before: to what the pane has (in the Left Dock the module tree's rows or the resource browser's list, at the row they were at, else the first; in the middle what its tab in front has: a talk table's lines, a 2DA's cells, a tileset's tile table, at its first cell if none is selected, else an area's view; a palette at its first row (the tileset palette's rows and the Prefabs list too, outlined while they have the keys); the Preview's model, which Left and Right then turn about and Up and Down over or under it, as a drag does). In the log (also after a click in it) they scroll it: Up and Down a line, Page Up and Page Down a page, Home and End to its start and end; Escape hands them back. The pointer coming into an area's view, or moving or pressing in it, gives them back to the view (one resting there does not) |
| Ctrl+Alt+1, Ctrl+Alt+2, Ctrl+Alt+3 | Show or fold away the Left Dock (on whichever panel it shows, Module or Resources; with no module open too, where it shows Resources), the Right Dock (the palettes and the Preview), the log |
| Ctrl+Alt+0 | Hide all three, or show them all |
| Ctrl+Plus (or Ctrl+=), Ctrl+Minus, Ctrl+0 | Zoom In, Zoom Out, Reset Zoom: the whole interface a size larger, a size smaller, or back to 100% (View › Interface Size) |
| Ctrl+P | Quick Open: go to a resource or a command |
| Ctrl+Shift+P | Command Palette (Quick Open among the commands) |
| Delete | With an inventory's contents reached by Tab or a click: remove the items selected, in one step (on a creature's equipment: unequip the slot at the cursor) ([Blueprints](05-blueprints.md#creatures)) |
| Space | With a store's page of items reached by Tab or a click: turn the selected items' Infinite on or off; in a list of check boxes (feats, spells): tick the row at its cursor |
| Shift+F10 | The right-click menu of the row or field with the keyboard (an inventory's row: under it) |
| Tab, Shift+Tab | The next or previous control; a list is one stop, its rows reached with the arrows. In a dialog or a wizard on top (tool windows too) Tab goes round: after the last control to the first, and Shift+Tab the other way; with nothing chosen, Tab goes to its first control |

**Copy, cut and paste** have two keys each, the usual ones and the
classic ones Aurora and Windows programs also take:

| Keys | Command |
| --- | --- |
| Ctrl+C, Ctrl+Insert | Copy |
| Ctrl+X, Shift+Delete | Cut |
| Ctrl+V, Shift+Insert | Paste |

They work wherever there is something to copy: text fields and the
script editor, objects in the area viewer (with the pointer over it),
conversation lines, items in an inventory, cells in the 2DA editor and
elements of a NUI window. Shift+Delete always cuts, into the clipboard:
where Delete alone deletes (the area viewer's selection), Shift+Delete
does not. These keys are not in the Options either.

Every text field has **Cut**, **Copy**, **Paste** and **Select All** on
its right-click menu (Shift+F10 opens it from the keyboard): Cut and
Copy with text selected, Cut and Paste grayed in text that is only to
be read.

**Text fields of several lines** (descriptions, comments, a
conversation line's text, the talk table's strings, String Edit's
texts) take **Page Down** and **Page Up**: the cursor goes down or up by
as many lines as the field shows (less one), and the field scrolls with
it; with Shift, the selection reaches to there. (A NUI window's text
fields, tried in the NUI Creator's preview, don't take them: the game's
don't.) They show plain line ends: a text stored with Windows line ends
(CRLF, as most of the game's own text of several lines is, its
conversation lines and comments) has no hidden character at the end of
each line for the cursor to stop on, and text you paste comes with plain
line ends too. What you type is stored with the text's own line ends:
lines you didn't change keep theirs, and new lines take the kind most of
its lines have; a one-line field keeps those its text has. A text that
had a single line gets the line end Aurora gives a line typed there:
plain in a localized text (a description, a name, a conversation line's
text, a journal entry), as in a talk table's string, and CRLF in a
comment.

The area viewer and the editors have their own keys; their chapters list
them.

## The docks

**What they hold.** The **Left Dock** holds the Module and Resources
panels, with the [Outliner](#the-outliner) under them while an area is
in front; the **Right Dock** holds the panels of the editor in front:
beside an area the palettes, the Preview and Properties (or Tile
Properties); beside a creature's, an item's, a placeable's or a door's
editor that editor's own **Preview** alone; beside a script, a
conversation, a 2DA, the talk table, a NUI window, a tileset, a hak,
the journal, the factions or the Appearance Gallery, that editor's own
panels (its chapter says which); the **Bottom Dock** holds the log and its
neighbors ([The Bottom Dock](#the-bottom-dock)). The palette comes with
each module, in the Right Dock, 320 points wide at first (280 in a
window under 1400 points, 741 in a window 2560 or wider: see [Narrow
and wide windows](#narrow-and-wide-windows)). The docks follow the tab
you work in: the Right Dock holds the panels of the tab in front of the
middle (an area's, or with no area open the tab saying so, brings the
area's), and is not drawn at all while a tab that brings no panels is
(Module Properties, the manual: the middle then has the room; Edit Areas Together, while open, brings it beside any tab); it
comes back as it was, folded or not, as wide. A tool in a window of its
own leaves it as the area under it has it. Where you work in two panes
side by side, it follows the one you last clicked in. If you fold the
dock away, **Tools › Palettes** brings it back; beside a tab that
brings no panels, it shows the dock all the same until an area's tab is
in front again. With no game data read (no game folder found), Tools ›
Palettes still shows the dock, its panel saying "No game data.".

**Folding.** The docks fold away to give the area's view the room:
**View** has each (Left Dock, whichever of its panels it shows; Right
Dock; Log), checked while shown, and **Hide All Panels** (beside a tab
that brings no Right Dock, it hides and shows the other two and leaves
the Right Dock folded or not as it was, for the next area; View › Right
Dock is grayed and not checked then). Each also has one control of its
own for it. The **Left Dock** has a small arrow at the end of its tab
bar, after its panel's buttons (**Fold the Left Dock**); drag the dock's
edge to make it wider or narrower. Tab reaches the arrow after the tab
bar's other controls. Folded, the dock leaves a thin strip at the
window's left with the arrow that brings it back (**Show the Left
Dock**) at its top: it brings the dock back on the panel it showed.
Under it is a button for each of its panels (**Module**, a box;
**Resources**, a folder), which brings it back on that panel, and while
an area is in front one for the **Outliner** under them, which brings
the dock back with the arrow keys in the Outliner. It comes back as
wide as it was. Its panels stay in it: neither can be dragged to
another side or into the middle. The **Right Dock** is the same,
mirrored: its arrow at the end of its tab bar by the window's edge
(**Fold the Right Dock**), its left edge dragged to make it wider (at
least 280 points, at most two fifths of the window; the edge is lit
under the pointer, and a floating editor's Preview pane has the same
edge); folded, a thin strip at the window's right with **Show the Right
Dock** at its top and a button for each panel it holds (beside an area
**Palette**, **Properties** or Tile Properties, and **Preview**, an eye;
beside another editor, that editor's panels), which brings it back on
that panel. The **log** opens and closes by its switch, **Log**, at the
left of the Status Bar, lit while the log is open (View › Log shows the
log in front of the Bottom Dock, or closes the dock); it comes back as
high as it was.

**The Right Dock beside an area** holds **Palette**, **Preview**, and
**Properties** (or **Tile Properties** while **Select Tiles** is on,
when its header toggle shows it). At first, in a window from 1400
points wide, Palette and Preview are tabs of the upper section and
Properties is under them, the seam between them dragged to share the
dock's height; in a window under 1400 the three are tabs of one tab
bar; and in a window **2560** points or wider Palette and Preview stand
in a first column (340 points, or half the dock) beside Properties in a
full-height second column. You can rearrange these three
panes freely: drag any tab or panel header onto another pane or dock edge
(a highlight shows where it will land), or right-click a Right Dock
tab or panel header to choose **Two Columns**, **Stacked
(Half-Height)**, **One Tab Bar**, per-pane moves, or **Reset Right Dock
Layout** (keeping half-height Properties available even on ultrawide
displays). Each panel or column remembers its selected tab and share, and
a section keeps its height as a pane in it is shown or hidden (Properties
while nothing is selected, in a wide window). An
area dragged out into a window of its own has Properties (or Tile
Properties) in its window's right pane, the palettes staying in the
Right Dock; in a window too narrow for the pane and a view of 400 points
beside it, the pane is not drawn, and comes back as the window is
widened (or dock the area again).

**Properties** shows what is selected in the area's view, its header
saying what ("Placeable", "3 placeables", "5 objects", "none selected"):
one object's fields, or those of several of one type edited together
([Blueprints](05-blueprints.md#instances), which also says how its
pages stand on one scroll when shown full-height in wide windows). With
nothing selected it says "Click an object to see its properties here, or
drag a box over several of one type."; with the start location alone
selected, that Adjust Location in its menu places it exactly; with
objects of several types, how many of how many types are selected, and
to select objects of one type to edit them together. Its header's
**Open in Tab** opens the same objects' Properties in a window or tab of
their own, with OK and Cancel, and closes the docked Properties pane
while that is open (so does **Properties** in an object's right-click
menu, in the area's view, the module tree and the Outliner, and a triple
click on its row there). **Pop In**, beside Maximize/Restore on the
window's bar (or beside OK and Cancel on a docked Properties tab), puts
them back in the Right Dock's pane. **Hide Properties**, the × at the
end of the Properties header, hides the Properties pane alone, Palette
and Preview staying; **View › Properties Panel**, or **Show Properties**
in the Right Dock's right-click menu, brings it back (**Hide
Properties** there hides it too).

**A tool section** (**Edit Areas Together**, beside any tab; **Custom
Light** or Change Light and **Bake Walkmesh to Transform**, beside their
area: [Areas](04-areas.md)) is, while open, a section of its own under
the others, its actions in a row at its top (the main action first,
what leaves last: Edit Areas Together's **Open in Tab**, **Cancel All**
and **Close**), taking two thirds of the dock's height at first (all
but Properties' header while nothing is selected); drag the seam over
it and the share is kept until Moonglow closes. Its command shows the
dock (folded or hidden too) with the section in front and gives it the
keys, held over the area's view until you press anywhere outside it,
Properties included; F6 stops at it as at the other sections. It closes
by its Cancel or Close (Custom Light and Bake Walkmesh also by their
main action) and when another module is opened. Under 1400 points it is
the first tab of the one tab bar, its icon alone where the tab bar is
narrow (Edit Areas Together's that of the area header's Together
switch, Custom Light's and Bake's their own), its name in its tip.

**Sizes.** What is folded stays so the next time Moonglow starts, and
so do the docks' sizes. In a window too small for a dock's size it is
drawn smaller (a side dock at most two fifths of the window and leaving
the middle 490 points where the window has them, the log at most half
its height, the Right Dock 280 in a window under 1400, and in the
narrowest windows narrower than that so as to stay inside), and it is
as large again when the window is; only dragging its edge changes the
size it keeps (the Right Dock's edge is not dragged in a window under
1400). **View › Reset Layout** puts the window back as Moonglow first
opens it: the Left and Right Docks unfolded at their first widths and
the log closed (opened again, it is at its first height); and it
forgets where each kind of editor was put, so that each opens again as
Options › General › Open editors says (see [Tabs and
windows](#tabs-and-windows)).

### Narrow and wide windows

As the window narrows the docks and bars give way, by its width alone,
and nothing you chose is changed: your folds, the docks' widths and the
seam over the Outliner are as you left them once the window is wide
again, and a narrow window writes none of them. Under **1500 points**
the Left Dock folds to its strip by itself (Module, Resources and,
beside an area, the Outliner). Its arrow, a strip button, View › Left
Dock, its key (Ctrl+Alt+1), Show in Module Tree or Tools › Resource
Browser bring it back beside the middle, which gives it the room as at
any width (F6 goes only among what is shown: it passes a folded dock
by); it stays so while the window is under 1500, and from 1500 it is as
you left it yourself (unfolded, or folded if you folded it), so a
window narrowed again folds it again. Under **1400** the Right Dock is
280 points wide whatever width you gave it (the width you gave comes
back with a wider window), and the Status Bar gives way as [The Status
Bar](#the-status-bar) says. Under **1300** Compile, Verify and Test
Module lose their words and Quick Open's field is at most 300 points
wide. Under **962** both side docks don't fit beside the middle:
bringing one back folds the other ("Show the Right Dock in place of the
Left Dock", its arrow says). Under **796** the Right Dock folds to its
strip too, so that the middle keeps at least 490 points; brought back,
it stays so until the window is 796 or wider. The arrows and View's
rows say what they do in a narrow window ("Show the Left Dock in this
narrow window"; "Fold the Left Dock back to its strip"). Where the
panel that has the arrow keys is no longer shown (its dock folded, by
the window's width or by you; the Right Dock gone beside a tab that
brings none; the Outliner gone with the area's tab), they go to the tab
you work in, and stay there when the panel comes back; another tab of
the same dock chosen, they go with the tab. Opening a module's tabs as
you left them changes no dock's fold. The smallest window, 420 by 320
points, has both docks as strips and the middle between them, the Top
Bar its menus alone and the Status Bar its switches as icons and the
counts it has room for; the Left Dock unfolded there shows its tabs as
icons, and the Outliner under it folded to its header.

In a window **2560** points or wider (the wide layout), a dock whose
width you haven't chosen is wider: the Left Dock 320 and the Right Dock
741, and the Module panel 760 high over the Outliner unless you dragged
the seam. The Right Dock's width you drag there is kept apart from the
one you drag in a narrower window: each layout gives back its own.
There a Right Dock wider than 560 in the **Two Columns** layout (at its
width at first, or dragged so) stands in two columns, Palette and
Preview as tabs in the first and Properties (or Tile Properties) in the
second, an open tool section under it, a seam between them that you drag
to share the dock (each column at least 280; kept for each kind of
editor, and forgotten by View › Reset Layout), the **Fold the Right
Dock** arrow at the top-right corner of the outer column. In the wide
layout Properties hides itself while nothing editable is selected
(empty ground, the start location, objects of several types): in Two
Columns its column goes and the dock gives that width back to the area,
in Stacked the palettes take the dock's whole height, and in One Tab Bar
its tab leaves the bar. It comes back when something editable is
selected. So that the area's view does not move
under a click, a double click or a drag, the dock changes only once the
mouse button is up and the double-click time has passed. **Stacked
(Half-Height)** keeps Properties under the palettes at half the
dock's height. F6 stops at each pane, and the one
you press in or reach is the dock's panel (the one its strip and View ›
Right Dock bring back).
Beside an editor whose dock holds one panel alone (a blueprint's editor
and its Preview), the dock there is 549 wide at first: a creature's
pages beside it stand in five columns of 480 on a 3440 screen, where at
560 they would make four. The width you drag it to is kept for that
kind of editor, apart from the area's two columns.

## The module tree

The Left Dock's **Module** panel lists what the module holds, by kind:
Areas, Conversations, Scripts, NUI Windows ([NUI
Creator](18-nui-creator.md)), the blueprints (Creatures, Doors,
Encounters, Items, Placeables, Sounds, Stores, Triggers, Waypoints) and
Journal and Factions, each group's row with its kind's icon (in its
kind's color with Options › General › Colored icons) and,
at the right, how many it holds; **Module Properties** is at the top,
and under the groups how many other resources the module has (those no
group lists). (The dock's other tab, **Resources**, is [the resource
browser](#the-resource-browser); the tabs show their words at the
dock's first width, the tabs narrower and their words nearer the tabs'
sides where only so they fit,
and where the dock is narrower than that, beside the Module panel's four
buttons and the fold arrow, their icons alone, a box and a folder, with
their names in their tips: the
same on either tab, so a tab stays where it was when you choose the
other. With a tab reached by the keyboard, Left and Right go to the
other tab, as Enter and Space choose it.) With
the Module tab chosen, the tab bar has four buttons: **Module Properties**,
**New Area** (the Area Wizard), **Expand All** and **Collapse All**
(below). **Filter** (the field under the tab bar) narrows every group to the
rows with every word typed in their name or ResRef, in any order, case
and accents aside (`arbol` finds `Árbol`, `sword iron` finds `Iron
Sword`, as every Filter and Find field of names does: the palettes', the
resource browser's, a list's, a wizard's; its clear button, **Clear
Filter**, clears it; each group's count is then of what it finds); it
stays in sight while the tree scrolls, and Home and End go to the
tree's top and bottom with the pointer over it (over the Areas group's
well, to the well's: below). Cleared, the tree and the well are where
they were before anything was typed.

**The Areas group scrolls by itself**: its rows (and the objects of the
areas opened out) are in a well of their own, with a scroll bar of its
own, and the groups under it stay where they are however many areas the
module has. The mouse wheel over the well scrolls it (at its top or
foot, the tree around it), and Home and End over it go to its top and
foot; elsewhere over the tree, the Areas group closed too, to the
tree's. An area or an object the tree goes to (a tab chosen, an object
selected in an area's view, the keys) is scrolled to in the well, and
the well into the tree's view.

**Opened out** (**Open Out**, the default), the areas take the panel
down to its foot, where a line with a grip in its middle stays as a bar,
and the groups under the areas (Conversations, Scripts and the rest)
are hidden, for when you want only the areas and the Outliner. Where
every area fits with the groups shown (a module of few areas), they are
shown, as with **Fit**, until the areas no longer fit (areas added, or
the window made lower): then they are hidden, the areas staying where
they are, and back when the areas fit again. Hidden by you (a double
click, or **Open Out** on the menu), they stay hidden however few the
areas are. **Drag
the bar up** to bring the groups back, the areas as high as where you
leave it, or **double-click** it: the groups are back with the areas as
high as before, fitted where they were opened out before. Only you undo
it: the groups stay hidden while the Filter has something typed (what
it finds in them is listed when you show them again), and the bar stays
at the panel's foot while the Areas group is closed. **Show in Module
Tree** on a tab of something in one of them shows them again.

**With the groups shown, the line runs along the well's foot**, over
the next group's row. **Fit** makes the well as high as leaves every
group in sight: as high as the tree's view less a row for each of its
other rows (Module Properties, each group's row and the line), in whole
rows, never fewer than five in a low window (the groups under it are
then scrolled to), and no more rows than the module has areas (three
areas, three rows, the next group right under them). Drag the line up
to make the well shorter, in whole rows, down to five, or down to make
it taller, as far down as you like: the groups under it are pushed
down, and where they no longer all fit, they scroll by themselves under
the line (the wheel over them, Home and End, the keys). **Dragged to the
panel's foot** (its last row), **or double-clicked**, the line opens the
areas out, the groups hidden, and the height before is kept for the way
back. A height dragged to in a taller window is held to the window in a
shorter one, and where every area fits, the line stops under the last.

The Areas group's right-click menu has the choices under **Areas Group
Height**: **Fit**, **As Dragged (N Rows)** (shown while the well has a
height you dragged it to) and **Open Out**; a right click on the line or
the bar has them too. The choice is kept from run to run, for every
module, and **View › Reset Layout** opens the areas out again. (Moonglow
5.11 laid the areas opened out in the tree, the groups under the last
area: updated from it, opened out is the bar at the foot, and a height
you chose stays as it was. Before 5.11, Fit was the default, and was not
kept as a choice: updated from then, the areas are opened out.) With the
groups shown, the line is not drawn while the areas fit as they are or
the group is closed (its row's arrow folds the whole group, and
**Collapse All** every group). While the Filter has something typed,
the well keeps its height, and where what it finds fits, the line under
it is for its double click alone (a well so tall that the groups under
it scroll keeps its line, dragged as ever).

A row too long for the
pane is cut short with an ellipsis at its edge (its name, and what is
dimmed after it), as the Outliner's rows are; rest the pointer on it
for the whole. (An area's marks, who holds it and *(not in the area
list)*, keep their room after its name, which is cut the shorter, but
never below half the row: past that the marks are cut too.)

Resources are listed by their ResRefs, as in Aurora. With **Tools ›
Options › General › List areas and blueprints by name**, areas and
blueprints are listed by their names instead (in the names' order,
case and accents aside, so `Árboles` stands beside `arboles`, as
polytonic Greek's `Ἀθῆναι` beside `Αθηναι` and Russian's `ёлка` beside
`елка`; a space a name begins with is kept, as in Aurora, so a name
written with one is listed first; one without a name keeps its ResRef), areas' tabs are titled by name, the
filter finds either, and the pointer resting on a
row shows its name, its file's name with its extension, and its tag
where tags are shown.
**Show ResRefs beside names** adds the ResRef, dimmed after the name in
the tree (as `Name (resref)` in the palettes): for telling apart
resources of one name. **Show tags beside names in the module tree**
adds a blueprint's tag, dimmed after what it is listed by (after its
ResRef too where both show, with a dot between), and a placed object's
after its name, as the Outliner shows it (a waypoint, listed by its tag
alone otherwise, as Aurora lists them, shows its name and then its
tag); the Filter then finds blueprints by their tags too, and placed
objects by theirs either way. **Show file extensions in the module
tree** lists blueprints, NUI windows, the journal and the factions by
their files' names (`guard.utc`, not `guard`); without it, only a
resource whose group holds another file of the same ResRef shows its
extension (only the Journal and Factions group holds two types, and a
module's own `module.jrl` and `repute.fac` don't share one: a
`repute.jrl` put in by hand beside `repute.fac` would), and areas, conversations
and scripts are listed by their ResRefs alone either way. The Filter
finds a resource by its file's name, extension and all (`.utc`), however
the rows show it. Where the dimmed words don't fit, they are cut short
with an ellipsis; rest the pointer on the row for them whole.
A ResRef you type (a blueprint's, Copy's or Rename's new name, a
script's in its field) takes letters, digits and `_` alone, at most 16,
in lower case, as in Aurora: other characters typed or pasted are left
out (`My Chest!` goes in as `mychest`). A name the game finds that has
others (a hak's `my-tex`, picked with **…**) is kept as it is.
A name is shown in the language you edit (**Options › Language**), else
as the game shows it (its talk-table string), else in another language,
English first; `mg areas` and `mg find` name them the same way.

**An area the module's area list leaves out** (an ARE the module holds
that its `Mod_Area_list` doesn't name, as a copy made outside the toolset
can be) is marked *(not in the area list)*: the game loads only the
areas the list names, so nothing in the game reaches it. Its right-click
menu's **Add to the Module's Area List** lists it (one Undo takes it
away again); `mg areas` and `mg info` say the same of it.

**What is placed in an area:** the arrow before an area opens it out to
its **Start Location** (in the area the module starts in: see [The
Outliner](#the-outliner)) and its objects, kind by kind as Aurora lists them (Creatures, Doors,
Encounters…; a kind with nothing placed, and a group of the tree with
nothing in it, are left out with Tools › Options › General › **Hide
empty groups in the module tree**), sorted by name (its tag, without one). Waypoints are listed
by tag instead, as Aurora lists them (they often share a name, and their
tags are what scripts and transitions go by); the pointer resting
on a row shows its name and its tag, as the Outliner's does. Click an
object to select it in the area's view (the camera stays where it is and
the tree stays still, so a second click makes a double click);
double-click to focus the camera on it, and a third click opens its
Properties, as its menu's Properties does; press `.` to focus the
camera on the selection (letters go to the rows, so **F** focuses only
from the area's view); right-click for **Go To**, for
**Adjust Location…** (the object, or those chosen, selected in the
area's view and [Adjust Location](04-areas.md) opened for them, as the
view's own menu has it; the camera goes there only where the middle of the
one you clicked is out of the picture), for **Preview** (creatures, doors, items and placeables, as placed),
**Find in Palette** (the blueprint it was made from, shown in the
Palette, as [the view's menu](04-areas.md) has it; one object at a time),
**Copy** (pasted in any area with Ctrl+V, as high above the ground as it
stood, its area's view open or not), **Delete** and **Export as
Blueprint…** (written into an archive as a blueprint of its own, as Add
to Palette makes one, for another module's Import: see
[Modules](03-modules.md#import-and-export)), and last, as
in Aurora, **Variables…** (its variables' window, as Aurora's list has
it) and **Properties**. Ctrl and a click adds an object to those chosen
(or takes it away), Shift and a click chooses those from the one clicked
before to it, as listed; the area's view selects them, and objects
selected together in the view are marked in the tree too. A right click
on one of several chosen acts on them all: **Go To** (each selected in
the view), **Copy**, **Delete** (one step to undo), **Properties** (of
objects of one kind, edited together) and the plugins' commands. The
Filter finds objects by name or tag in every area, opened out or not
(an area that holds one it finds is shown opened out to it), and narrows
an opened area's objects to those it finds. The areas and the kinds it
finds objects in open as it is typed, and close again with a click on
their arrow (or Collapse All), staying closed until what is typed
changes.
**Edit** on the right-click menu of any other row (a conversation, a
script, a blueprint) opens it, as a double click does; a blueprint's
also has **Preview** (the model viewer).
A double click on a script opens its editor (and, with **Tools › Options
› Script Editor › Open scripts in the external editor**, your own editor
too).

**Expand All** and **Collapse All** (the two icons on the Module panel's
tab bar; the palettes have their own) open and close every group of the
tree at once; with the keys in the tree (or a palette),
**Ctrl+Shift+Right** and **Ctrl+Shift+Left** do the same (Options ›
Keyboard, under Module Tree and Palettes). Collapse All also closes
every area opened out to its objects, and the kinds under it; Expand All
leaves them closed (an area's objects can be hundreds of rows).

A double click opens a resource in its editor. A blueprint dragged onto an
area's view is placed there, as from the palette. A right click on an area
offers **View Area**, **Placeables** (Make Placeables Static and
Dynamic), **Fields** (the raw fields of its `.are` and `.git` files),
and last, as in Aurora, **Properties** (Area Properties); on a script,
area, conversation or blueprint, **Find References** and **Rename…** (see
[Modules](03-modules.md)); on any resource, **Copy…**, **Delete…** and
**Export**: **Export › Export…**, **Export › Export as Files…** and
**Export › Copy to Scratch Folder** (an area's adds **Export Model
Files…**, **Export Minimap…** and **Export Minimap with Map Notes…**
([Minimaps](04-areas.md#minimaps)); a conversation's, **Export as
Ink…**, **Export as Twine…**, **Export as Text…** and **Export as
CSV…**, below).

**Several resources at once:** Ctrl and a click adds a row to those
chosen (or takes it away), Shift and a click chooses those from the row
clicked before to it, as listed; they are marked. A right click on one
of them offers what is done to them all: **Edit N Together** (blueprints
of one kind: one Properties window, what you change set on each; areas:
the Right Dock's Edit Areas Together section), **Export** (**Export…**, **Export as Files…**, **Copy to Scratch
Folder**; for areas, **Export Minimaps…** and **Export Minimaps with
Map Notes…**, each area's map into a folder as `NAME.png`
([Minimaps](04-areas.md#minimaps)); for conversations, the four below), **Delete…** (and the
Delete key on one of them), for areas **Placeables › Make Placeables
Static** and **Dynamic**, and the plugins' commands for them (where
they are all of one kind). Resources of different kinds chosen together
have Export and Delete… too.
A click alone chooses one row again.

**Conversations as stories:** on one conversation, or several chosen
that are all conversations, **Export › Export as Ink…**, **Export as
Twine…**, **Export as Text…** and **Export as CSV…** ask for a folder
and write each conversation into it as a file of its own named after
its ResRef (`gate.ink`, `gate.twee`, `gate.txt`, `gate.csv`), exactly as
the conversation editor's [Export](06-conversations.md) writes it (a
conversation open in an editor goes as it is there, changes not saved
yet included). Files of those names in the folder are asked about once,
each named, before they are overwritten (**Replace N**, **Skip Those**
and write the rest, or **Cancel**).
The log says how many were written and where; one that can't be
written is named there with why, and the rest are written. `mg
dialog-export --to` does the same from the [command
line](11-command-line.md).

**Copy…** makes a copy in the module under a ResRef you give (a free one
is offered), and for a blueprint or an area a Tag: a blueprint's
original's, an area's the ResRef, following it as you type until you
change the Tag yourself. An area is copied with
everything placed in it and joins the module's area list; one Undo takes
the copy away.

**Delete…** (or the Delete key, on the row under the pointer) asks
first, and Undo brings back what it deleted. An area goes
with everything placed in it and leaves the module's area list; a script
goes with its compiled script, a NUI window with its settings and its two
scripts. A script that goes whose editor holds unsaved text is named
when it asks: the text goes as typed, and Undo brings it back so. The
area the module's start location is in can't be deleted: set the start
location in another area first. Nothing
that names what is deleted is changed, and the window says what does,
before you answer: the places that name it (a creature's OnSpawn, a
door's conversation, an object placed from a blueprint, the module's
events), strings in scripts that spell its name, and for an area the
doors and triggers of other areas that lead to its objects (by a tag no
other area's object has); **Find References** there opens the whole
list. Where objects are placed from a blueprint among them, the window
lists those objects and offers the palette's choice
([Blueprints](05-blueprints.md#the-right-click-menu)): **Delete,
Keep Instances** deletes what is chosen and leaves them, **Delete with N Instances** removes them
from every area in the same step (not those in an area read-only here,
nor items held in inventories and stores), and **Cancel**. Of several chosen, the window lists them and deletes them as one
step; the start area, and a protected area of a project (delete it
alone, to be asked), stay out of it, said so.

A right click on a group (Areas, Scripts, Creatures…) or on one of its
resources offers **New …**: the group's wizard, or the New Script or New
Conversation window, as the Wizards menu has them.

The raw fields view lists every field of a resource, each editable. A
number that is a row of one of the game's tables is shown with the row's
name beside it, in a list to choose another by name: an area's music and
ambient sounds, a creature's race, classes, feats and spells, an item's
base item and properties, an item property's subtype, cost table, value,
parameter and its value (each of the table the property's other fields
name: Ability Bonus, Strength, +2), an object's appearance, a trap's type,
a loading screen, the base items a store buys or won't. So is an object's
faction (by the module's own factions), and a conversation line's
animation (as the Other Actions page lists them). A creature's skills
and a store's pages are named in their lists, and a talk-table string's
text is shown beside its number, a palette's `STRREF` too. An object's faction of 0 (a
blueprint's, or one an area places) is marked as the PC faction, the
players' alone, which Verify warns of (a trigger's, no). From a
terminal, `mg gff --names` names them the same way (a faction with
`--module`), and `mg find
--where` and `mg areas --set` take a row's label or name in place of its
number.

**The keyboard in the tree.** A click on a row gives the tree the arrow
keys, wherever the pointer goes after, until it is in an area's view,
where they move the camera again (the same click in the palette gives
them to the palette); a thin outline shows which pane has them:
Up and Down go from row to row, Page Up and Page Down by ten, Home and
End to the first and the last. Right opens a row that opens (a group,
an area out to what is placed in it, a kind of object there), then goes
to the first row in it; Left closes a row that is open, else goes to
the row it is in. Enter opens the row's area, script, conversation or
blueprint, goes to a placed object in its area's view, and opens or
closes a group or a kind. Typing a name goes to the row it begins, while
the tree has the keys, wherever the pointer is: the letters typed in
quick succession go by all of them (`shopt` to `ShopThing`, a space among them as in `beggar's nest:
t`), case and accents aside, and a pause of a second starts over; one
letter, or the same letter again and again, goes to the next row that
begins with it, as in Aurora's tree and the conversation tree. The
letters go by the rows in sight, as they show: a group's name, a
resource's (an area's own name where areas are listed by name, else its
ResRef), and in an area opened out a kind's name and, in a kind open,
a placed object's name (a waypoint's tag). The area's camera
keys among the letters (W, A, S, D…) don't move the camera meanwhile;
with the pointer back in an area's view, they are the camera's again. F2 renames and Delete deletes the resource of the row
under the pointer, or else of the row the keys are at (both ask first,
as the row's menu does). What is typed in the window that asks (the
Rename window's name, Escape, Enter, which is **Delete** in Delete's
question) is the window's alone: closed, the tree is as it was, the
keys its own at the same row (at the renamed row's new place once it is
renamed). Once resources are deleted, the keys are at the row that takes
their place: the next in the group, else the one before, else the
group's row. At a placed object, Delete deletes it as its
menu's **Delete** does (Undo brings it back), and the keys go on to the
row after it; F2 does nothing there (its name and tag are in its
Properties). Ctrl+F (**Find**, under Script Editor in **Options › Keyboard**) goes to the
Filter; there, Escape clears what is typed, and Escape again goes back
into the rows, where they were; Down goes to the first row the Filter
finds (the palette's search has the same keys, and Down goes to its
first row; so have the hak editor's, the tileset editor's and the
tiles palette's **Find**, where Down chooses the first row of the table
or goes to the list's first row, and the Appearance Gallery's, whose Down
goes to its first picture; the Prefabs list has no search, and its keys
come with a click or F6). In the rows, Escape hands the keys back. The row the keys are at is marked, and brought into view.

## The Outliner

Under the Left Dock's tabs, while an area's tab is in front of the
middle, the **Outliner** lists what the area holds: its placed objects
by kind, in the order of the area view's Show toggles (Creatures,
Doors, Encounters, Items, Placeables, Sounds, Stores, Triggers,
Waypoints), each with how many there are and an **eye** at its right,
after a **Start Location** row in the area the module starts in.
Its header names the area, and has **Expand All** and **Collapse All**,
which open and close every kind at once (their keys, Options ›
Keyboard's Expand All and Collapse All, work there while the Outliner
has the arrow keys).

**The eyes** are the area view's Show toggles: one state, two controls.
Click a kind's eye to hide its objects in the view (the eye is struck
through, the kind's row turns gray, and its toggle on the area's header goes off), and again to show them; a toggle on
the header changes the eye with it. What is hidden is hidden in every
area view, and a hidden object can't stay selected.

**The start location** (where players start the module) has a row of
its own, first, above the kinds, in the area the module starts in (no
other area has it): it stays in sight however long the kinds opened
under it are. Click it to select the start location in the view, as a
click on its marker there does (Ctrl or Shift with the click leave the
selection as it is, as on the marker; the camera stays where it is; its
Properties and [Adjust Location](04-areas.md#show) follow as they do
for the marker); double-click it, or press Enter at it, to go to it, as
**Go to Start Location** does. Its right-click menu has **Go To** and
**Adjust Location…** (left out in an area another builder holds, where
the start location can't be moved, as the view's own menu leaves it
out). Its eye is the area header's **Show Start** toggle, the marker
shown or hidden in every area view; selecting the start location from
its row shows a hidden marker. The row is marked while the view has the
start location selected, and the arrow keys go through it as through a
kind's row. The module tree lists it too, first under its area opened
out, with the same click, double click and menu (with the area's tab
closed, a click opens it, the start location selected); the Filter
leaves it out there, as it lists only the objects it finds.

**A kind** opens with a click on its row (or its arrow) and lists its
objects, each with its name and, gray after it, its tag; both are cut
short with an ellipsis where the dock is narrow (rest the pointer on a
row for what it does). A kind with nothing placed has no arrow. Kinds
are closed at first, but for the one of the object selected: select an
object in the view and the Outliner opens its kind and scrolls to its
row, marked. An area can hold hundreds of one kind; only the rows in
sight are drawn.

**Selecting from it**: click an object's row to select it in the view
(the camera stays where it is; in Select Tiles a click on a row comes
back to the objects, as a click on an object in the view does).
Ctrl+click adds a row to the selection or takes it out, Shift+click
selects those from the row clicked before to it, as listed (an object
selected in the view since is the one it goes from). Going to or
selecting an object of a kind hidden in the view, from the Outliner or
from the module tree, shows that kind in every view, as its Show toggle
would: you asked to see that object. Double-click a row
to go to (focus the camera on) the object in the area, and click a third
time to open its Properties, as its menu's Properties does; right-click it
for the module tree's menu of a placed object (Go To, Adjust Location…,
Preview, Find in Palette, Copy, Delete, Export as Blueprint…, the plugins' commands,
Variables…, Properties), on all of those selected where you right-click
one of them. A click on a row gives it the arrow keys, as in the module
tree: Up and Down go from row to row (Page Up and Page Down by ten, Home
and End to the ends), Right and Left open and close a kind, Enter goes
to the object (selected, the camera to it), `.` focuses the selection in
the area without clearing the Outliner, letters go to the row whose name
begins with them, Delete deletes the object at the row (those selected
with it too), Escape hands the keys back. F6 reaches it after the Left
Dock's tab.

**The seam** between the Left Dock's tabs and the Outliner is dragged
to give either more room. It is 496 points from the dock's top at
first; where you leave it is kept (the next time Moonglow starts too),
and in a window too short for it each keeps a few rows, the seam back
where you left it once the window is tall again. In the shortest windows
the Outliner gives way first: it folds to its header (Expand All and
Collapse All still on it), the panel over it keeping its Filter and five
rows, and its rows come back once there is room. **View › Reset
Layout** puts it back.

**Folding it**: the chevron at the right end of the Outliner's header
folds it to that one header bar at the foot of the Left Dock, and the
panel over it (the module tree) takes the dock's whole height, which
helps when you browse a long list of areas. Click the chevron again and
the Outliner comes back at the height it had. The fold is one for every
editor that brings the Outliner (an area, a conversation, a 2DA, a NUI
window, a tileset, a hak, the Faction Editor), and is kept the next time
Moonglow starts; **View › Reset Layout** unfolds it, and so does the
Outliner's button on the folded dock's strip. While it is folded, the
module tree follows the selection in the area again (see [The module
tree](#the-module-tree)), and F6 passes the Outliner by; folded with the
arrow keys, it hands them to the panel over it. In a dock too short for
its rows the chevron is dimmed: only a taller window brings them back.
Where the Outliner is alone in the Left Dock (a 2DA with no module
open), the end of its header holds the dock's own fold button instead.

**When it shows**: only while an area's tab is the one in front of the
middle (the docks follow the tab you work in, as the Right Dock does),
and the Left Dock is unfolded: a window under 1500 points folds the
dock, the Outliner with it, to the strip, whose Outliner button brings
them back (see [Narrow and wide windows](#narrow-and-wide-windows)).
Beside another tab (Module Properties, a script, a blueprint) or the
tab that says no area is open, the Left Dock is its tab's panel alone,
the whole height. A tool in a window of its own (with **Open editors:
As Floating Windows**) leaves it as the area under it has it. The
module tree keeps each area's objects too, under its row: both stay.

**Beside a NUI window** on its Design page in the Editor view, the
Outliner is the window as a tree (see [NUI
Creator](18-nui-creator.md)): its header names the window and has
Expand All, Collapse All and Outliner Actions, over Find a layer or ID… and
the rows. Its seam is its own, 416 points from the dock's top at first
and kept apart from the area's and the conversation's. The Right Dock
holds the window's Components over Properties over Bindings meanwhile.

## Tabs and windows

**A document tab** shows its kind's icon (an area's, a script's, a
creature's, the tool's own for Module Properties, the manual or a plugin's
panel), its name, a **dot** after the name where what it shows has
changes not saved (a script typed in and not saved into the module, a hak,
2DA, tileset or the talk table not saved to its file, an area,
conversation, blueprint or Module Properties changed since the module was
last saved; the dot goes when it is saved, or undone back to what was
saved: for the module's resources a moment after the change rests, as
the dot comes at once with a change and the resource is compared with
what was saved only once it is no longer changing), and a **close button**: on the tab in front of its group always,
on another while the pointer is over it (its room is kept, so the name
does not move as it comes). A screen reader says the tab's name and, with
the dot, "modified". The window's title keeps its star for the module's
unsaved changes. Where a group has more tabs than its bar holds, their
names are cut short alike (to about eight letters at least, the whole name
in the tab's tip), and past that the bar scrolls (the wheel over it); the
tab brought to the front is scrolled into sight. A name is cut in the
middle, so that its start and its end show and its extension stays
whole: `at_m1q4c_m1q_001.nss` reads `at…01.nss` in a crowded bar.

**Editor groups.** The main pane can hold groups of tabs side by side:
**Split Editor** (the button at the right end of the focused group's tab
bar, View › Split Editor, Ctrl+\\) moves the tab in front to a group of
its own at the right, half the room, and gives it the focus; with two
groups or more it moves the tab into the group beside (the next, or for
the last the one before). It is there while the group has more than one
tab. Dragging a tab to a side of a group makes a group there too, and
into another group's tab bar moves it there. The group with the focus has
the accent line over its tab in front, the others a gray one; the docks
follow its tab in front (an area brings the Palette and Preview), and the
tab keys act in it. A group whose last tab closes goes, its neighbor
taking its room; with every tab closed the main pane says no area is
open. The groups are kept with the module's open tabs and come back as
they lay. **F6** gives the arrow keys to the editor area as one pane, the
tab in front of the focused group.

**With no area open**, the main pane says so, with **Area Wizard…** and
**Go to Start** (the area the module starts in, at the start location;
grayed in a module with no areas): open an area from the Module panel's
Areas (double-click), or with [Quick Open](#quick-open). The panes
beside it keep their widths.

### Where editors open

Areas always open as tabs in the main pane. Everything else (blueprint
and object editors, scripts, conversations, Module Properties, the Faction
and Journal Editors, a resource opened read-only, this manual, Options, a
plugin's panel) opens as **Options › General › Open editors** says:
**As Tabs**, a tab of the focused editor group (the group last clicked;
a new installation starts so), or **As Floating Windows**, a window of
its own over the area, sized for what it shows, so the area view stays
put. A model's view (a blueprint's Pop Out, the palette's Preview, a
tile's model) opens in a window of its own either way, to look at beside
the editor it came from. (Tile Properties is the Right Dock's lower
section while Select Tiles is on, not a window: [Areas](04-areas.md#tile-properties).)
The palettes are not a tab: they are the Right Dock's panel.

**A kind you move opens where you last put one**: drag a window by its
tab into the main pane (beside the areas' tabs), and the next window of
that kind (the next script, the next conversation, the Faction Editor
again) opens there as a tab, not as a window over the area; dropped on
a side of the main pane (a pane of its own split off its left, right,
top or bottom), the next opens in a pane split off that side again, as
large as it was; one moved to the side of the areas' group opens in the
group there. Drag a tab out, or choose **Eject** on its menu, to float
it, and the next of its kind opens as a window again. This holds in
either mode, is kept between runs, and lasts until **View › Reset
Layout** forgets every kind's place. With editors as tabs, a tab moved
out to a window is kept as "goes to a window"; one moved among the
groups is kept only when you moved it (dragged it, or Split Editor did),
not when the groups around it changed. With editors as windows, a
window is where one opens anyway, and is not kept.

**Scripts gather in one window.** A script opened while another's
window is open becomes a tab of that window, not one more window
(**Options › Script Editor › Open scripts as tabs of one window**, on by
default; off, each script has a window of its own).

**A module opens again with its tabs**: the areas, scripts, blueprints,
conversations, side editors and tools open when it was closed, in the
same panes and windows (split as they were, where they were moved to),
each pane's tab in front in front, and each view as it was left: an
area's camera, a script's scroll, cursor and bookmarks, a
conversation's selected line, bookmarks and folded branches, the talk
table's line, a Properties window's page (Options › General; see
[Modules](03-modules.md)).

### Floating windows

A window opens as large as one of its kind was last left: resize a
conversation's window, and the next conversation opens at that size (each
kind of editor has its own, and each type of blueprint: a waypoint's
Properties opens at the size the last waypoint's was left, not an
encounter's), and a size dragged at its edge or corner is kept so; a
window never opens larger than Moonglow's window.
A window has a border, rounded corners and a shadow under it, and a
**bar** across its top: the **Collapse** arrow at its left (folds the
window to its bar; **Expand**, the same arrow, opens it again), its
tabs, and at its right **Minimize**, **Maximize** and **Close Window** (Tab
reaches them left to right: the arrow, the tabs, then Close Window), which closes
the window and its tabs as closing each tab would (what asks before it
closes asks, and **Closing a window cancels its changes (as Aurora)** in
Options › General decides whether its changes are kept). A window split
in panes has a bar on each, whose Close is **Close Pane**, closing that
pane's tabs (Shift changes nothing on these buttons; the right-click
menu of the Close offers to close the whole window). The tabs never run
under Minimize, Maximize and Close: in a narrow window they are cut short, then
scroll with the wheel, and a window is never narrower than 235 points,
the room for its buttons and one tab. The window is dragged by its bar (its tabs and
the bar beside them), and only by it: a drag on a part of the window
that isn't a control doesn't move it (Options › General › **Move windows
by dragging anywhere in them** does). The **grip** in its bottom right
corner shows where to drag to resize it (any edge or corner does), lit
where a drag takes it.

**Double-click a window's tab** (or the bar beside it) to maximize it
over the whole of Moonglow's window under the Top Bar, and again to put
it back; **Maximize** and **Restore** are on the tab's right-click menu
too, and the
button at the right of the window's bar, before Close Window, does it
and shows which it is: a maximize icon, or restore while the window is
maximized. **Ctrl+Shift+M** (Maximize Window in Options › Keyboard) does
it for the window of the tab in front (grayed, with "No floating editor
window is open", where there is none). Any window does this, one of a
tab dragged out of a pane (the main pane's Module Properties too) as
well. A maximized window stays over the whole of Moonglow's window as
that is resized. A tab docked in the main window has no Maximize on its
menu, and a double click on it maximizes nothing.

**Minimize** (the dash before Maximize, also on the bar's and the tab's
right-click menus) takes a window out of the way: it is hidden, its
tabs and what they hold kept as they were, and the Status Bar shows a
**chip** for it (see [The Status Bar](#the-status-bar)). A click on the
chip puts the window back where it was, at its size, in front and with
the keys; so does opening anything whose tab is in it (from the module
tree, Quick Open, Go to Definition…), and opening a script while the
scripts' window is minimized (the script joins it, and it comes back).
The chip's right-click menu has **Restore** and **Close Window**, which
closes the window's tabs as its Close does (where one asks first, the
window comes back while it asks). A window left minimized stays so when
the module is opened again; **View › Reset Layout** brings every one
back. **Collapse** is the other way to make room: it folds the window to
its bar where it stands.

A window's panes keep their sizes by kind: the width you drag its right
pane to (an area's Properties, a script's Reference) and the height you
drag its bottom pane to (a script's Compiler, Help, Bookmarks and Search
Results) are kept for that kind of editor, and the next window of the
kind opens with them, after a restart too.

### Dialogs

A dialog (a question, a picker such as Select Portrait, a wizard) opens
in the middle of the main window, whichever docks are open. It is never
taller or wider than the main window: in a short window its body
scrolls, so its title row and every button stay in reach (and a dialog
in the middle of a short window can cover what is behind it, the
Welcome page's title too). Its **title row** runs across its top, the
title at the left: drag the row to move the dialog (a drag on the rest
of it, where no control is, moves nothing). A dialog that Escape closes
(Build Module, Rename, About) has a **Close** at the row's right, after
its own buttons when you go through it with Tab, and so do the pickers
Select Portrait and Select Texture, whose Close is their Cancel; one
that only its own buttons answer (a question, a wizard) has none. A
dialog that folds (most dialogs that Escape closes) has the arrow at the
row's left: **Collapse** folds it to its row, **Expand** shows it again
as it was. A job's window (a running command's progress, a plugin's
question) has the same row, with no Close: its Cancel answers it.

**Every dialog has a footer** at its foot, under a rule: at its left a
note, a count or one setting's check box (Delete from Module's **Don't
ask when nothing else names them**, Open Directory as a Module's **Always
do this**, Close Moonglow?'s **Don't ask again**), at its right its
buttons. The main action comes first, in the accent fill (a wizard's **<
Back** before it), then the other actions, then **Cancel**, or what
leaves without acting (**Done**, **Later**, **Close**) last. A dialog
that Escape closes by its title row's Close (Publish to NWSync) has no Close in its footer
too. **Enter** presses the main action whenever it is enabled, also with a
one-line text field holding the keys, and not while it is disabled;
**Escape** is Cancel, or closes the dialog (a plugin's message, whose
only button is OK, closes by either). **Enter is not taken** by a main
action that grants trust, overrides a protection, overwrites or quits:
Close Moonglow? (**Close Moonglow**), Protected Area (**Change It
Anyway**), Areas Not Yours and Before Saving (**Save Anyway**), Files
Already in the Hak (**Replace N**), This Project Comes with Plugins
(**Allow All**), a plugin's Remove and Replace, Run a Project Command?
(**Allow and Run**), a plugin's question asking yes or no (**Yes**) and
Changed Outside Moonglow (**Keep Moonglow's**). Click it, or reach it
with Tab and press Enter or Space. **The keys go to the window in
front**: with a long work's window or a plugin's question over a
dialog, Enter and Escape are that window's, and a picker opened from a
dialog takes them before the dialog under it. In a dialog whose body
scrolls (a short window), Tab brings the control it moves to into sight.
The body has 12 points of padding. Only the long work's window, a
plugin's question, the talk-table question and Before Saving dim what is
behind them.

### Escape

**Escape** closes the window in front: a dialog (as its Cancel or close
button does; a picker opened from a Properties window closes alone, and
the window stays), then a window with **OK** and **Cancel** (a
Properties window, Options) as its **Cancel** does, as in Aurora: what
was changed in it is set back; a model's window while the pointer
is over it. **A docked tab with OK and Cancel** (Module Properties, which
the module opens docked, a Properties tab, Options as a tab) is canceled
by Escape the same way, in either mode, while it is in front of its
group. **The keyboard decides first**: Escape goes where the keyboard is,
the field that has the keys (clicked, or reached with Tab), or else where
you last clicked, whatever the pointer is over. A window there keeps it
(a floating script's window with the keys takes Escape for itself, and no
docked tab under the pointer is canceled); a docked tab with OK and
Cancel there is canceled, not the one the pointer is on. Only where the
keyboard is in nothing that takes Escape (your last click on a dock, a
bar, a tab without OK and Cancel, no field with the keys) does the tab
under the pointer take it. Escape that sets changes back says so in the
log, which the Status Bar shows while the log is closed: "Escape canceled
Module Properties: its changes are set back. Edit › Undo brings them
back." One **Edit › Undo** brings back what a Properties tab or window
set back (Module and Area Properties too); what Options had not applied is
dropped. Nothing is said
where nothing was changed. Escape goes first to what is open over it or has it: an
open menu or list, Quick Open, a dialog, a window in front with OK and
Cancel where the keyboard is not in the tab, a search or filter field (the module tree's Filter, an
inventory's Find), and nothing happens while a mouse button is held (a
drag). It does not close a tab without OK and Cancel (a script, a
conversation, a side editor, a model's view docked). In a text or number
field too, Escape is the window's or the tab's Cancel at once, as in
Aurora (what was typed there is set back with the rest): to keep what you
typed and leave the field, click elsewhere (or press Tab in a field of one line). In a search
field of a Properties window or tab (an inventory's or a list's Find) it
clears what is typed, then leaves the field, and the next Escape is the
window's. In a dialog's search field (Open Script's name, a wizard's
Find, Open 2DA, the Area chooser, the Command Palette, a long dropdown's
Filter) Escape clears what is typed, and the next Escape closes the
dialog (or the list). With something in hand in the area (a blueprint to
place, a paste, a terrain brush) and the pointer over the area, Escape
lets go of that and leaves the window open.

### Closing tabs

Right-click a tab for **Close**, **Close
Others**, **Close Tabs to the Right** and **Close All** (the tabs of its
group or window) and **Eject** (to a window of its own), and for an area,
script, conversation or blueprint of the module, **Rename…**: it is renamed
everywhere the module names it (an area with its instances and its entry in
the module's area list), and its tab with it. A window with **OK** and
**Cancel** closed by its tab's close button, Close, Close Others, Close Tabs to the
Right, Close All or Ctrl+W keeps what was changed in it, as OK does;
with **Closing a window cancels its changes (as Aurora)** on in
Options › General, it does what its Cancel does instead.

**The tab keys** work on the editor group with the focus, or on a
window with the focus that has more than one tab: Ctrl+W (or Ctrl+F4) closes the tab in
front (File › Close, which closes the module, has no key until you give
it one in the Options: in Aurora it is Ctrl+F4),
Ctrl+Tab and Ctrl+Shift+Tab go round them (with **Ctrl+Tab goes to the
tab used last** on, in Options › General, in the order they were last
used for as long as Ctrl is held: one press goes back to the tab before,
and again returns), Ctrl and a digit goes to one by its number (see
[Keyboard shortcuts](#keyboard-shortcuts)), and Ctrl+Shift+T opens the tab
closed last again (the last twenty are kept; one whose area or script is
gone from the module is passed over). A middle click on a tab closes it.
A hak, a 2DA, a tileset or a script with unsaved changes, or the talk
table with lines changed in its own editor (also while it shows
`dialog.tlk`), asks first,
as its close button does, and as the module asks: **Save**, **Don't Save** or
**Cancel**. Closing several at once (Close All) asks of each in turn;
Cancel keeps that one and the rest open. Closing Moonglow's window, File
› Exit, File › Close and opening another module ask the same way: of
each hak, 2DA or tileset with unsaved changes by its name, in turn, after
the module's own question if the module has unsaved changes too (its
**Don't Save** drops only the module's), and then go on. **Cancel** at
any of them closes nothing. A save that fails says why, in the question
and under its editor (the talk table's too), which stays open: put the
cause right (a file added to a hak that has gone from disk since, say)
and **Save** again, or **Don't Save**, or take the change back with Undo.
The module's own question does the same: when its **Save** fails (a
place that can't be written), it is asked again, saying why. A hak,
2DA or tileset open when another module is opened stays open.

Closing a tab or window never loses work: every change is part of the
module (and undoable) the moment you make it. **Save** writes the module.

### The module tree follows the tab

**The module tree follows the tab chosen**: a tab clicked, reached by
the keys (Ctrl+Tab, Ctrl+Page Down, Ctrl and a digit) or opened (from
the tree, a script field's Edit, Find References…) marks its resource's
row in the tree as the one in hand, opens its group and brings the row
into view: an area, a script, a conversation, a blueprint, a NUI window,
the journal or the factions (a placed object's Properties: its area);
Module Properties marks its row at the top. A tab of several
(Properties of several blueprints or areas) chooses each of them, as
Ctrl and a click would, the first brought into view. The keys stay with
the tab, and a row in view stays where it is; one out of sight comes to
the middle of the pane, the rows after it in sight too. A tab that
comes to the front because the one before it was closed (an area, a
Properties window opened from the tree) was not chosen: the tree stays
where it is. The row in hand stays marked while a tab of its resource
is open; its last tab closed, the row is no longer marked. Nor is the first click in a tab the tree has gone to
already (one just opened): rows chosen in the tree since, several to
delete or export together, stay chosen. A tab whose row the Filter
hides, chosen while the Filter has something typed, is listed under it
all the same (the Filter stays as it is) until what is typed changes.
With **Show the tab chosen in the module tree** unchecked in Options ›
General, the tree stays where it is and only the area in front is
marked, as in Aurora (whose other editors are dialogs, and whose tree
marks the area in front alone). **Show in Module Tree** on the tab's
menu goes to its row whatever the option says, and opens an area out
to what is placed in it.

An object selected in the area's view (or in the
[Outliner](#the-outliner)) is marked in the tree. While the Outliner
shows (an area's tab in front, the Left Dock unfolded), the Outliner
follows the selection and the tree stays where you left it: it neither
opens the area out nor scrolls to the object's row. What counts is the
dock as it is drawn: folded by a narrow window, neither shows and the
tree moves for nothing (it does not catch up when the dock comes back);
unfolded there by hand (see [Narrow and wide
windows](#narrow-and-wide-windows)), the Outliner shows and the tree
stays still, even where you had folded the dock yourself. Without the
Outliner (another tab in front, such as a script or Module Properties),
or with the Outliner folded to its header by its chevron (see [The
Outliner](#the-outliner)), the tree follows, from the next object you
select (folding it does not move the tree): where the area is opened out in the tree (the arrow
beside its row), the object's kind opens and its row is brought into
view (a row in view stays where it is; one out of sight comes to the
middle); an area left closed in the tree is opened out to it, as in
Aurora; with **Show the object selected in an area in the module tree**
unchecked in Options › General, it stays closed, and the tree goes to an
object only where its area is opened out already. What you do in the
tree itself (a click, its keys, Go To) moves it either way.

### Undo and redo

**Undo and redo** cover every change, in every editor, without limit: a
field typed into, an object moved, a tile painted, a script compiled.
The editors of files of their own (a hak, a 2DA, a tileset, the talk
table) keep their own steps: Undo and Redo, by their keys (Ctrl+Z,
Ctrl+Y and Ctrl+Shift+Z, or those set in Options › Keyboard), are that
editor's with the pointer over it (and a 2DA's while the keys are in
its grid), and never the module's last change there. Edit › Undo and
Redo and the Top Bar's act on the editor you are working in: the one
the pointer went from straight to them, else the one you last clicked
in or typed in (its tab in front, docked or in a window of its own).
After a click in the module tree, an area, the log or the Status Bar,
they are the module's again, whatever editor's tab is in front;
passing over a view on the way to the Top Bar is not working in it.
With the pointer on the Top Bar, Ctrl+Z does what its Undo and Edit ›
Undo say; elsewhere it follows the pointer, so over the module tree it
is the module's even while the Top Bar's is still the editor's you
last clicked in (its Find field clicked, say, and not typed in). They name the step where the editor names its steps ("Undo
Add files" in a hak's, "Undo Empty 1 cell" in a 2DA's; a tileset's and
the talk table's say plain Undo), and an editor with nothing of its
own to take back leaves them grayed, not the module's. A text field in one of
these editors (its Find field) takes back its own typing once you have
typed in it; clicked into and not typed in, it has nothing of its own,
and Undo is the editor's, as a field elsewhere leaves Undo to the
module's. A script's editor
keeps its own steps of its text: while it has the keyboard, Ctrl+Z and
Ctrl+Y, the keys set in Options › Keyboard, Edit › Undo and Redo and
the Top Bar's are all the script's (see [Scripts](07-scripts.md)).

### Colors

A color's swatch (an area's lighting, a light, a NUI color,
the Options' colors) opens a picker. Its copy button copies the color's values
(`158, 151, 211`), and **Paste Color** under it, or **Ctrl+V** while it is
open or the pointer is on the swatch, takes one from the clipboard:
`158, 151, 211`, `#9e97d3`, `rgb(158, 151, 211)`, or values from 0 to 1.
Beside Paste Color, the color's hex code (`#9e97d3`) follows the picker
as it is dragged; type or paste a color there and the picker takes it.
The swatch's right-click menu has **Copy Color** and **Paste Color** too.

## The palette

The Right Dock's **Palette** panel is Aurora's palette: choose a
blueprint type (the row of icons at its top, in two rows where the dock
is narrower than them, and a dropdown of their names where the panel is
under 300 points wide, as in a window under 1400),
**Standard** (the game's blueprints) or **Custom** (the module's), and a
blueprint from the categories. Click in an area to place the chosen
blueprint (see [Areas](04-areas.md)). On its **Tiles** type (the area
view's **Terrain** tool shows it), the palette shows the tileset's
brushes instead. While the area view's **Paint** is on, a **Brush**
section under the placeables' list names the blueprints the brush
paints with, a row each with **×** to take it out of the brush. The row's last three are
**Prefabs**, **Lights** (the game's invisible lights, one chosen and
then put where an area is clicked) and **Start Location** (where a
player's character enters the module: chosen, a click in an area puts
it there). The **Preview** tab beside it shows the chosen blueprint
(Aurora's Preview window): its name, tag, resref, comments and a few
fields of its type, an item's inventory icon, a store's stock by page,
and creatures, doors, items and placeables in 3D under their fields,
with the model viewer's header row (its info line over it). Beside a
blueprint's own editor the Preview is that editor's, of its own model
([The docks](#the-docks), [Blueprints](05-blueprints.md)); Tools ›
Preview then brings that one. A 3D view is drawn once a frame:
where the same blueprint or model is in a tab already (its model's tab,
its editor floating in a window with its own Preview, or the model open
read-only), the tab draws it and the Preview shows that same picture,
fitted, under the line "The same picture as the other preview of this
model." Both read the blueprint as its editor has it, unsaved edits
too, so they are always the same picture. Dragging or the wheel over
either turns, moves and zooms the one camera; the animation, Play and
Lights are in the tab's header row. The
Preview is drawn only while its tab is in front (behind the palette's
it reads and draws nothing), and then shows whatever is chosen in the
palette at that moment; choosing a blueprint does not change the tab.
While a blueprint stays chosen, its preview keeps its camera, the
animation chosen, Pause or Play and its Lights switch, behind the
palette's tab or beside another tab, however long; another blueprint
chosen, they start afresh. Escape with the pointer over the Preview
(or the palette) leaves a blueprint in hand to place: only over the
area does it let go of it.
**Tools › Preview** (or the strip's Preview button, the dock folded)
brings it to the front, with the dock, beside any tab. After a click
in the palette, the
arrow keys move through its rows and open and close its categories (see
[Blueprints](05-blueprints.md)). Tools › Options › General › **Hide
empty categories in the palettes** leaves out the categories with no
blueprint in them ([Options](10-options.md#module-tree-and-palettes)).

**The galleries.** **List** and **Gallery**, the two view buttons over
the palette's list, show its blueprints as names or as pictures to
choose by eye ([Blueprints](05-blueprints.md#palettes)); the tiles
palette has the same switch, its terrains and features as pictures
([Areas](04-areas.md#painting-terrain)). **Tools › Appearance
Gallery…** (or **All Appearances…** under the placeables palette's
**More**) opens as any editor does (a document tab in the middle, or a
window of its own as Open editors says, under [Tabs and
windows](#tabs-and-windows)): every
placeable, creature and door appearance as a picture, with the one
clicked in the Right Dock's Preview and Appearance panels beside it
([Blueprints](05-blueprints.md#palettes)).

## The resource browser

The Left Dock's **Resources** tab lists every resource the game sees in
its load order (the game's files, haks, override, the module), with the
layer each one comes from. **Tools › Resource Browser** shows it: the
dock unfolded on that tab (with no module open, the Left Dock with the
Resources tab alone). Click **Module** to go back to the module tree;
the dock shows the tab chosen last while Moonglow runs. At the top of the
panel are **Type** (a form-fillable type-ahead filter with checkboxes to
select one or several resource types, **Clear All**, and **Select
Matching**), the **Name** field and **Overridden copies**, and under
them how many resources are listed, of how many ("12 of 113538
resources", and the overridden copies listed). Each row has its kind's
icon, its name, and at the right the layer it comes from. Where the
dock is too narrow for both, the name comes first: the layer is cut
short with an ellipsis to the room the name leaves it, or left out
where only a few letters of it would fit, and a name longer than the
row is cut in its middle, its start and its end in sight
(`act_q2dji…stone.nss`), since names that begin alike differ at their
ends. Resting the pointer on the row shows both whole ("portraits.2da
from hak:low, overridden by hak:top"). Widen the dock by dragging its
edge. A file linked into `override` or `development`
(a symbolic link) is read as the game reads it, as a file copied there; a
link to a folder is not followed. Double-click a resource (or press
Enter on it) to view it read-only in a tab or window of the editor area
(GFF files as a field tree, 2DA tables, scripts and other text, pictures
and sounds as the hak editor's Preview shows them; models, and
blueprints with **Preview**, in the model viewer), copy it into the
module, or save it to a file (**Save As…**, also on its right-click
menu in the list; a compiled model shows as the text it compiles from,
and **Save As Text…** saves it so). The panel's tab bar has two buttons:
**Export N as Files…** (an arrow out of a tray) writes all the
resources listed into a folder, once a type or part of a name narrows
the list (its tip says how many: "Write the 627 listed resources into
a folder as files"; with the whole load order listed it says to narrow
the list first), and **Refresh** reads the load order
again. Files go out as they are; with **Models as text** checked (under
Overridden copies, shown when models are listed), compiled models go
out as the text they compile from. Where the folder has some of the
files already, it asks first (**Replace N**, **Skip Those**, or
**Cancel**), and the files are written while a window shows how far it
is, with **Cancel**.

The read-only tab's header says where the resource is from (a lock and
"Read-only: from the game's data", "from low.hak", "from the override
folder", "from the module"; only the lock where the tab is narrow, the
words in its tip) and its kind ("UTC file"), and at its right end
**Copy to Module** (one Undo step on the module; off, its tip saying
why, where no module is open or the module has its own) and **Save
As…**; a 2DA adds **Edit…** (or **Edit in name.hak**). A module kept as
files (a folder or a nasher project) cannot hold a resource whose kind
has no file extension: Copy to Module is off on one there, its tip
saying so. Nothing in the tab can be changed. A GFF file shows its
fields in three columns, name, type and value, with a number's meaning
beside it as `mg gff --names` gives it: a 2DA row's label
(Appearance_Type 31 Chicken, a feat's name), a StrRef's text, "(no row
65000 in appearance.2da)" or "(no string 16000000)" where the row or
the string is missing. A value that means none (no StrRef, a Race of
255, a row whose label is blank) has nothing beside it, as `mg gff
--names` prints nothing; a string of the module's talk table shows its
text where the module names one Moonglow has read, else "(string 5 of
the module's talk table, not read here)". Lists and structs fold (a
click on the row), their counts quieter than the values; the folds are
kept while the tab is open, and only the rows in sight are drawn, so a
GFF of fifty thousand fields scrolls as one of fifty.

A picture (a TGA, a DDS, or a PLT in each layer's first color) and a
sound (a WAV or a BMU) are shown with the hak editor's Preview's viewers:
the picture fitted to the tab at first, never enlarged, its size under it
("512 by 512 pixels"; while a large one is read, "Reading the picture…",
the window going on meanwhile). The wheel over a picture zooms it about
the pointer (the pixel under the pointer stays under it), from its fit up
to 16 times its size, with its pixels kept sharp above actual size, and
its percent at the corner while it is zoomed; dragging pans a picture
larger than the tab (it can't be dragged out of it); a double click goes
from the fit to actual pixels, centered on the point clicked (a small
picture, already shown at actual size, to four times), and from any zoom
back to the fit; and with the pointer over it, **+** and **-** zoom and
**0** fits it again. A picture shown while the room is resized stays
fitted. The hak editor's Preview zooms its picture the same way. The
sound with **Play** and **Stop**, its
size, and a WAVE under `.bmu` marked as one the game does not play. One
sound plays at a time: another Play anywhere takes over, and the sound
stops when its tab is closed or put behind another. A model opened
read-only (a layer's copy) is drawn in the model viewer, paused until its
Play. **Show Bytes** in the header's More (**Show as Text** for a model)
shows the first bytes in hexadecimal (a model's text) in place of the
viewer, and again the viewer; a kind with no viewer shows its first
bytes alone.

A text shown read-only (a script such as `nwscript.nss`, any other
text, a model's text, the first bytes) has **Find**: **Ctrl+F** (or
Find in the Command Palette) opens a bar over it with the script
editor's words, **Find What**, **Match Case** and **Match Whole Word
Only**, and its keys: **F3** or **Enter** for the next match,
**Shift+F3** or **Shift+Enter** for the previous (the arrows beside the
field too), round from the last to the first. Every match is
highlighted, the one chosen brought into sight, and the bar counts
them ("3 of 120 matches"); a long text is looked through a slice a
frame ("40 found so far" meanwhile), so the window never stops. Escape
(or the bar's Close) closes it and gives the keys back to the text.
The keys are the text's while its tab is in front and no list has them
(the module tree's Ctrl+F is its Filter's: click in the text first); as
Floating Windows, the text last clicked in takes them, wherever the
pointer rests (until one is clicked, a window just opened takes them
with the pointer over its text).
Drag over the lines in sight to choose some of them, or press
**Ctrl+A** for the whole text, and **Ctrl+C** copies it. Its
right-click menu (Shift+F10 from the keyboard) has the text fields'
**Cut**, **Copy**, **Paste** and **Select All**, Cut and Paste grayed
and Copy with lines chosen (a right click on them keeps them), then
**Find…**; Escape closes the menu, not the Find bar.

Right-click a row (or, with the row holding the keyboard, press
Shift+F10) for its menu: **Copy Value** copies the value itself, not as
the column shows it (a string without its quotes and with its line
breaks, a resource name, a number, a void's bytes as hexadecimal); a
localized string's item says what it copies (**Copy English Text**, or
**Copy StrRef** where it has no text of its own) and, where it has more
than one language, **Copy All Languages** copies each on a line of its
own ("English: Hen"); **Copy Meaning** copies what is beside the
number, where it has a meaning; **Copy Name** the field's name. Opened
from the keyboard, the menu's first item has it: Tab moves on, Enter
copies, Escape closes the menu and gives the keyboard back to the row.
**Ctrl+C** on a row holding the keyboard copies its value, as Copy
Value.

The Status Bar's right end says the resource, its layer and its size
("nw_chicken.utc from key:nwn_base, 3078 bytes"), for the read-only tab
in front, or for one floating in a window of its own when the pointer
is over that window or it was clicked last; where the tab is narrow and
its header shows the lock alone, the lock's tip says the same. While
the Resources panel is in use, the panel's count comes first ("633 of
119065 resources, 8 overridden copies").

A resource that several layers have (a portraits.2da in two haks, a
texture in a hak and in the game's files) is listed once for the copy
the game reads, and under it, set in and dimmed, each copy that copy
overrides: "hak:low, overridden by hak:top". Open one of those to view
it as its layer has it (a 2DA from that copy down, with the layers below
it), copy it into the module or save it (**Save As…**, also on its
right-click menu), or see a model or blueprint of it in the 3D viewer
(**Preview** on its right-click menu: that copy, drawn with the rest of
the load order as the game reads it; the viewer's Export Files… is left
out there, as what it gathers is the game's); for a table in one of your own haks, **Edit in
name.hak** opens it there. With **Overridden copies** unchecked, it lists
the copy the game reads alone. **Export N as Files…** writes the copies
the game reads into the folder chosen, and each overridden copy listed
into a folder of its layer's under it (`hak_low/portraits.2da`). `mg which NAME.EXT --module
MODULE` says the same on the command line.

Its **Name** field has the side panes' keys: Ctrl+F, with the pointer
over the panel, goes to it; Escape clears what is typed, and Escape
again leaves it; Down goes into the list, where Up and Down (Page Up,
Page Down, Home, End) choose a row and Enter opens it. A click on a row
gives the list the keys too, and **F6** steps to the list and on from
it. Choosing the Module or Resources tab takes the keys from the one
list to the other. The **Find** fields of the hak editor, the
tileset editor, the 2DA editor and the Appearance Gallery take Ctrl+F
and Escape the same way, with the pointer over them. Ctrl+F is
**Find** in **Options › Keyboard** (under Script Editor): the keys given to it there go to
every search field (the wizards', Open Script's, Open 2DA's and the
Area chooser's with the pointer over their window; not the script
editor's side lists, where they are the script's Find).

Every search field finds a row with every word typed, in any order,
in any one of the row's fields; what those are differs by list:

| List | Looks in |
|---|---|
| The module tree | a resource's name and ResRef; a placed object's name and tag |
| The palettes, the item picker | name, ResRef and tag (with nothing that has every word, the palettes show close matches: letters in order) |
| Find Instance | the tag and the blueprint, each field its own words |
| The resource browser, the hak editor, Transfer | the ResRef or the file name |
| The tileset editor | the model and its terrains |
| A 2DA | every cell, and a cell's value by its name |
| The Area chooser | ResRef and name (not the tag) |

Down leaves the field for its list where the list has keys of its own
(the module tree, the palettes, the resource browser; in Open Script
and Quick Open, Up and Down choose while you type); elsewhere
Down is the field's.

A 2DA shows the copy the game reads, read-only, with its StrRef columns
(Name, Description, StrRef and the like) as their text; **StrRefs as
numbers** shows the numbers. It is the 2DA editor's grid with the
editing left out: its rows scroll with scroll bars at the right and the
bottom, the column names staying at the top and the rows' numbers at the
left; a click selects a cell (its whole value is shown over the grid),
the arrow keys, Tab, Page Up and Down, Home and End move (Shift held,
the selection grows), and **Ctrl+C** copies the cells selected as a
spreadsheet copies them; **Find** narrows the rows to those with the
text in a cell, **Go to** takes a row's number; a column's width is set
by dragging the edge at the right of its name (a double click there: as
wide as its widest cell), and is the 2DA editor's for that table too,
and the menu a right click on its name opens hides it (**Show Hidden
Columns** brings it back) or resets the widths. Nothing typed, pasted or
deleted changes it. **Edit…** opens the table in the 2DA editor (see
[the 2DA editor](03-modules.md#the-2da-editor)). When several layers have the table (a hak's copy over
the game's), the view adds:
- a **From** column with the layer each row comes from: the lowest one
  it has come down from unchanged;
- cells a higher layer changed, colored, with what they were below
  (hover over one);
- a line on what each layer adds and changes;
- a menu to show only one layer's rows.

## The model viewer

Models open in the model viewer from the resource browser, and blueprints
(creatures, items, placeables, doors) through **Preview**: in the palette,
the module tree, a blueprint's window; a placed object, as it is placed,
from its right-click menu in the area or the module tree, or its
Properties. Drag to turn
the model (right or middle button to move it), use the wheel to zoom
(finer with Shift or Ctrl held, or pinch on a touchpad; a sideways
scroll moves it left and right, as in the area view), and play its
animations, including those from its supermodels. Its controls are
one header row over the view: **Animation**, **Play** or **Pause**,
**Frame**, the **Lights**, **Shadow** and **Shaders** switches and
**Export Files…**; what has no room goes into the row's **More** (in a
page or a panel, **Pop Out** is there too), never onto a second row. A
model's tab says its name, nodes, meshes, parts and supermodel over the
row. **Frame** fits the whole model in the view, across a narrow one too
(the Preview beside a form), and the view stays framed as its shape
changes until you move or zoom it; turned about, the model stays whole
in the view, at the same size (tilted far over or under it, a long model
can reach past the view's edges). An item modeled lying
(a sword, an axe) is stood on its end, its broad side to you: a blade
shows its flat, not its edge. **Lights**
lights it with its own light nodes. **Shadow** (on unless you turn it
off, and remembered) has the model cast the sun's shadow on a ground
under it, as an area's ground takes a creature's shadow: the ground
itself isn't drawn, so the model looks as it did, with its shadow on the
background (the sun high over your shoulder as the viewer opens; a
model reaching below its feet stands on the ground at its lowest
point). The pictures
of the galleries, the palettes and a hovered row's preview have no
shadow. **Shaders** draws it with the game's
own shaders, a material's custom ones among them (wind-swayed leaves move
while the viewer plays): the same switch as the area header's
(Areas › The header).

## The Bottom Dock

The Bottom Dock under the tabs holds **Problems**, **Search Results**
and the **Log** whatever is in front, and before them the panels the
editor in front brings (a script's **Compiler** and **Bookmarks**: see
[Scripts](07-scripts.md); a NUI window's **Checks**, its switch counting
what the checks found: see [NUI Creator](18-nui-creator.md)), and after
them the [reports](#reports) open, each a tab with its switch in the
Status Bar. A switch off opens the dock on its panel, one on closes the
dock. Where nothing was chosen, the dock opens on the editor's own first
panel (a script's Compiler), else on the log. A command that fills a
tab opens the dock and brings the tab to the front: a NUI window's new
errors open it on Checks, as a script's failed compile opens it on
Compiler. However low you drag the dock, it still shows the panel's
form (or header) and one whole row. Where the Bottom Dock is narrow (in
a narrow window, beside both side docks), its tabs show their icons
alone, their names in their tips; narrower than the tabs' icons, the
tab bar is left empty, and the Status Bar's switches choose the panel.

### Problems

**Problems** lists what each source of findings found last, each under
its name, errors first, a source's findings replacing what it found
before: a tileset's **Check** (see [Making
tilesets](04-areas.md#making-tilesets)), **Build Module** and **Verify
Module** (see [Build and test](09-build-and-test.md)); a click on a
finding's place goes there. A row is chosen by a click, the arrow keys,
Page Up, Page Down, Home and End move the choice, and Enter or a double
click goes to it. A finding's right click (which chooses it) or
Shift+F10 on the one chosen has **Copy**, the finding as one line with
its whole message, and **Copy All**, every finding listed under every
heading; Ctrl+C copies the one chosen. A source's counts are said once, in the tab bar's
place, and agree with its switch's; while Build Module or Verify Module
runs, Problems says so ("Verify Module is running"). Build Module's
heading has **Counted as Used** (where the build was asked for its
Unused results); an Unused result's right-click menu has **Mark as
Used**; Verify Module's findings have their fix button beside them
where one is offered. When the module changes after Build Module's
check, its heading says "Changed since the check: not counted". Its
switch counts the current findings (those of a file changed since,
closed without saving or gone stay listed, marked, not counted), red
where one is an error; a Check that finds anything opens the dock on
it. A heading's right click, or its **Problems Actions** button (`…`), offers
**Copy These Findings**, **Save These Findings As…** (into a text file)
and Remove from Problems (Delete with it focused), each on that
heading's findings alone. With nothing in it, it says so and what fills it. It is
the main window's: a floating tileset's Check fills it too.

### Search Results

**Search Results** lists what the last search found (a script's Find In
Files, Find In Currently Open Scripts and References); its switch shows
how many lines, and a click on one opens it. **Edit › Find Instance…**
and **Edit › Find and Replace Text…** (Ctrl+H) open the dock on it too,
with their form as the panel's header: see [Areas](04-areas.md) and
[Find and Replace Text](03-modules.md#find-and-replace-text). A row's
right click (which chooses it) or Shift+F10 on the one chosen has **Copy**, the row whole
as one line, and **Copy All**, every row in the order shown; Ctrl+C
copies the one chosen, and a script's line or a string cut short is
whole in its tip.

### Reports

A report is a tab of the dock while it is open, after the Log:
**Hak Pak Conflict Analysis** ([What the module uses of its
haks](03-modules.md#what-the-module-uses-of-its-haks)), **Resources
Used** ([Area Statistics](09-build-and-test.md#area-statistics)) and
**Claims Table** ([Claimed areas](03-modules.md#claimed-areas)), each
with its switch in the Status Bar while it is open. **Close Report**, a
button at the end of the dock's tab bar (also a command in the command
palette), closes the one in front. A report's table sorts by a column
head (click; again for the other way; Resources Used's does not), takes
the arrow keys, Page Up, Page Down, Home and End after a click on a row
(or at once, when its command opened it: the keys stay with it until
you click elsewhere, even with the pointer over an area), and Ctrl+C
copies the row; a row's right click (which chooses it) or Shift+F10 has
Copy and **Copy All**, every row in the order sorted. The Status Bar shows the keys of the list that has
them. Where the Claims Table is narrow, its other columns narrow first,
and its actions fold into one **Actions** button per row only where they
still do not fit.

### The log

Messages go to the log, in the Bottom Dock under the tabs: what was
opened or saved, compiler errors, warnings about missing resources.
Warnings are yellow, errors red. Each line begins with the time it was
written (`14:03:27`), as the script editor's Compiler messages do; a
line selected and copied from the log takes its time with it. On the
right of its tab bar, **Copy Log** (or View › Copy Log) puts the whole
log on the clipboard and **Save Log** (View › Save Log…) writes it into
a text file, each line with its time; **Clear Log** (View › Clear Log)
empties it: a second Verify's report isn't then mistaken for the
first's. A line that has more to say (Compile All Scripts') has a
**Details** button beside it, which opens the lines under it and closes
them again; Copy Log and Save Log have them whether open or not, indented
under their line. Where the Bottom Dock is narrow, the three buttons give way
from the end (Clear Log first): they are in the View menu too. The **Log** switch at the left of the Status
Bar (or View › Log, Ctrl+Alt+3) opens and closes it; drag its top edge
to make it higher or lower, down to a line. A new installation of
Moonglow starts with the log closed; one that has run before keeps it
as you left it.

While the log is closed, its last line follows the Log switch in the
Status Bar, without its time: a warning in yellow, an error in red, cut
short with an ellipsis where the bar is short of room. Only a message's
first line is shown, and a blank line (a command's empty output) is
passed over for the message before it. Rest the pointer on it for its
time and its first lines (a long message says "… more in the log");
click it to open the log. A screen reader hears it as "Last log line:"
and the line.

## The Status Bar

The row along the window's foot. At its left, the Bottom Dock's
switches: **Log**, **Problems** with its count, the editor's own (a
script's **Compiler**, **Help** and **Bookmarks**, a NUI window's **Checks** with its
count), **Search Results** with its count, and a switch for each
[report](#reports) open; after them, while the log is closed, its last
line (see [The log](#the-log); beside a script whose check as you type
found an error, that error in red in its place, whether the log is open
or not, until a warning or an error is logged after it, which shows
instead; information lines do not). The error is shown whole wherever the
bar has room for it: the others give way only as far as it needs, the
game's folder first, then the hints (from the last), then the switches'
words, then the module's name is cut short, and the cursor's line and
column go last; only then is the error itself cut short, with all of it
in its tip. In its middle the **hints**; at its right the counts, a running job, the
module's name and the game's folder.

**Hints.** What the keys and the mouse do in the tab you work in (the
one in front of the pane you last clicked in, as the docks follow it),
each a key cap or two and a word: **Drag** Move, **Alt** + **Drag**
Raise, **Q** **E** Turn by a step. They change as you work: in an area
with nothing selected they are Click Select, Drag Move or box, Ctrl +
Drag Move view and Ctrl + Right Drag Turn view; with objects selected,
Drag Move, the turning ring Turn and Q and E Turn by a step (where
something selected turns: a sound does not), Shift Handles, Alt + Drag
Raise (where something selected is not a creature: creatures stand on
the ground) and G Drop to ground (Alt + Right Drag turns the selection
too; the ring is what is hinted while it shows); with Shift held, the
handles' (Move along an axis, and Tilt and Scale where the selection's
models take them); during a drag, where the one object dragged or
turned is now (its kind, tag, blueprint, place and facing, read as it
moves, also while Q or E turns it), then Esc Cancel, Middle Drag Turn
view and the snap; and for each tool in hand (a blueprint, a light or the start
location being placed, a paste, Paint, Select Tiles, a tile brush,
Redraw Polygon, Ctrl + wheel's scaling) its own, after a note of what is
in hand ("Placing nw_chicken", "In hand: Raise/Lower", "Painting 2
placeables"). A reason a step was refused (a tile stroke, a static
placeable's scale) is a note at the head of the hints. The area's keys
(Q, E, G, Page Up and Page Down, B) and presses act while the pointer is
over the area's view: the hints say what they do there, wherever the
pointer is. While a dialog, a menu or a job's window is in front, the
view takes neither, and the area shows no hints (its counts stay). The
keys shown
are yours: a command you gave another key in Options › Keyboard shows
that key, and one you left without a key has no hint; on a Mac,
Ctrl and Alt show as Cmd and Option. The Welcome page shows New module,
Open module and Quick Open's keys; the Appearance Gallery what a click,
a right click, a drag and a double click on a picture do as things
stand (a click gives the appearance where there is an object to give
it to, takes a placeable to place where there is not; nothing where a
click would do nothing), the arrow keys while its pictures have them,
and its count at the right; a script's tab its keys (Find, Find
next, Definition, References, Complete, Bookmark, Compile all,
Replace); the Resources panel, while the pointer is over it or its list
has the keys, its own (Up or Down to move in the list and Enter to open,
where the list has the keys; Double Click to open, Right Click for more,
and Find's key, which goes to its Name field with the pointer over it); a tab with OK and Cancel (Options, a Properties tab) Tab and
Shift + Tab for its fields, Esc Cancel where an Escape would cancel it
(by the rule under [Tabs and windows](#tabs-and-windows): not while a
field has the keys, where which tab the Escape is for shows only as you
press it, nor while the module tree, the Resources panel or the log has
the keys, which take it first, nor while a menu is open, nor with the
pointer over a floating model's window, which an Escape closes), and,
for Options, Enter OK while the pointer is over it and neither a field
nor the module tree has the keys (the tree takes Enter first). Where an Escape would cancel a tab other than the
one you work in (a Properties tab beside the area, the pointer over
it), its hint comes first and names it ("Esc: Cancel Module
Properties"). A
screen reader reads each hint as one label ("Shift, Right Drag:
Turn"); the hints take no Tab stop.

**Minimized windows.** After the hints, before the counts, a chip for each
[floating window minimized](#floating-windows): the icon and name of the
window's tab in front, the unsaved dot where any of its tabs has
changes, and a count where it holds several (the scripts gather in one
window). Rest the pointer on it for every tab in it; click it to put the
window back; right-click it for **Restore** and **Close Window**. A
screen reader reads it as "Restore" and the name.

**Counts.** A script's tab shows where its cursor is ("Line 17, column
12"). An area's tab shows its size and how many objects it holds
("11 by 11 tiles", "192 objects"; the objects of the kinds shown), and
before them what is selected ("1 selected", rest the pointer on it for
the object's kind, tag, blueprint, place and facing, which a drag of it
shows among the hints as it moves; "3 selected";
in Select Tiles "2 by 3 tiles selected" or "Tile (4, 4) selected") and,
with a tile brush, the tile under the pointer. Another tab has none.

**A running job.** While long work runs as a job (Build Module, Compile All Scripts,
Verify Module, Find Instance, Find and Replace Text, the Hak Pak Conflict
Analysis, a hak saved, an NWSync publish, a project's or a
plugin's command, among others), the right of the Status Bar shows its name and a bar: how much is done
where the job says, a mark going to and fro where it does not. Rest the
pointer on it for how far it is. One job runs at a time, in a window of
its own with **Cancel**, which is how it is stopped; work asked for
meanwhile waits (the log says so). An NWSync Content Sync is shown
there the same way, while no job runs, but it is not a job: you work on
while it downloads, and its Cancel is in its own window (see
[NWSync content instead of haks](09-build-and-test.md#nwsync-content-instead-of-haks)).

**When it is short of room**, its parts give way in this order. In a
window under 1400 points the switches (Log, Problems, Search Results,
the reports' and the editor's own) show their icons alone, their names in their tips, and
the game folder goes, whatever the room. From 1400 the game folder goes
first; then the hints, the last one first, each whole (a note at their
head is cut short with an ellipsis, its whole words in its tip); then
the chips of minimized windows show their icons alone, their names in
their tips; then those beyond the room fold into one last chip, **+2**,
whose menu lists them; then the switches show their icons alone. Then the
log's last line, cut short from its usual width (a
short one beside an area's hints, a little more beside another tab's)
down to a few words, then gone (a script's error, which takes the room it
needs, leaves the chips their **+N**); then the counts, the last first,
the chips' **+N** staying while there is room for it; then a
running job's name is cut short (its bar kept); and last the module's
name and the note of files being read are cut short ("(modified)" kept;
rest the pointer on any of them for the whole).

## Updates

**Help › Check for Updates…** (also a button in Help › About Moonglow Toolset) asks
GitHub for Moonglow's latest release and says either that yours is the
newest or that a newer one is out, with its notes (what is new in it)
and **Open the release page** (in your browser); drafts never count,
and pre-releases only with Tools › Options › Updates › Include
pre-releases. Offline, or when GitHub refuses (it limits how often it is
asked), the window says why. What is sent is that one request and
nothing else (no identifier, path or anything about your modules).
**Check Again** asks again, and **Close** closes the window.

**Moonglow also asks by itself**, in the background, at each start and
once a day while it runs, unless Tools › Options › Updates says not to
(a copy a package manager updates never asks by itself: see [When
Moonglow doesn't install it](#installing-an-update)). When a newer
release is out, this window opens on it, with its notes, **Install
Now**, **Install on Exit** and **Don't Remind Me About This Version** (a later
version is told again), and under them **Always install updates**
(Options › Updates › Install updates automatically: this release
downloaded at once and installed as Moonglow closes, and later ones
without the window). It opens once for each release while Moonglow
runs. Once it is closed, a line under the Top Bar says so (on the
Welcome page, its Status says so instead, without Don't Remind Me and
the close button, where the Status is in sight; where the page is
scrolled past it, or a floating editor stands over it, the line under
the Top Bar tells it), with **What's New…** (the window again),
**Install Now**, **Install on Exit**, **Don't Remind Me About This Version** and
**Close Update Notice** (its close button) to close it until the next
check. For a copy Moonglow doesn't install, the window says why in
place of Install Now and Install on Exit, and the line offers **Release Page** in
their place.

### Installing an update

Where Moonglow updates itself, it installs the new release from the
window or the notice:

- **Install Now** downloads the package for your copy, verifies it, and
  installs it: the AppImage is replaced where it is (the file keeps its
  name and place, so a link to it, such as `~/.local/bin/moonglow` or
  `mg`, still works); the Windows installer, the Windows zip's files and
  the macOS app are installed as Moonglow closes. The window then asks
  **Restart Moonglow now?**: **Restart Now** asks about unsaved work
  first, as Exit does, then closes Moonglow, installs the update and
  starts it again with the module that was open. **Later** leaves it for
  the next start.
- **Install on Exit** downloads and verifies the package now and installs it when
  Moonglow closes, so the next start is the new version. If Moonglow
  doesn't close normally (it crashes, or the computer is turned off),
  nothing is installed, and the notice offers the update again.
- The progress shows in the notice and the window. The Windows installer
  runs by itself as Moonglow closes (into the same folder, for the same
  users; under Program Files Windows asks for an administrator); after
  **Restart Now** it starts Moonglow again when it is done; otherwise
  the new version runs the next time you start Moonglow. The zip's files
  replace those of the folder you unpacked it into, and nothing else
  there is touched.

**What is checked.** Each release publishes the SHA-256 checksums of its
packages in a file, `SHA256SUMS`, signed by the project with a
[minisign](https://jedisct1.github.io/minisign/) key whose public half
is built into Moonglow. Moonglow installs a package only when that
signature verifies, it was made for this release, and the downloaded
file's checksum is the one signed. Otherwise the window says why (for
example, "the release's signature doesn't verify") and links the release
page, with **Try Again** (the download started over), and nothing is
installed. A download is written beside what it replaces, under a name
starting `.moonglow-update-`, and renamed only once it is checked; a
broken or interrupted download is removed, and what one leaves behind
is removed at the next start.

With two Moonglow windows open, the one that downloaded the update
installs it as it closes. The other leaves that download alone, and if
asked to install the update too it says that another Moonglow that is
running has it.

**When Moonglow doesn't install it**, the window says why (with **Open
the release page** where it asked GitHub):

- Flatpak installed it: Help › Check for Updates… asks GitHub nothing
  (the Flatpak's sandbox has no network) and says only that Flatpak
  updates this copy (`flatpak update io.github.moonglow_toolset.Moonglow`),
  with no release page and no Check Again; nothing is asked by itself
  either ([Options](10-options.md#updates)).
- Scoop or Nix installed it: the package manager updates it (`scoop
  update moonglow`; for Nix, the flake or channel it comes from). Moonglow doesn't ask by itself, and Help › Check
  for Updates… still asks, and says so of a newer release.
- A copy built from source, or installed by a distribution's package
  (also when it was started from a terminal or an editor that is itself
  an AppImage: that program's file is not Moonglow's to replace).
- A folder Moonglow can't write to (an AppImage in `/opt`, the app in
  `/Applications` for a user who isn't an administrator): it says so
  before downloading anything. Update it as you installed it.
- A build without the project's key: it doesn't install updates.
- No cache folder of yours is found to download into (no home folder
  is set, for example): Moonglow never downloads an update into the
  system's shared temporary folder.

## Screen readers and desktop agents

Moonglow's controls are offered to the system's accessibility interface
(UI Automation on Windows, the accessibility API on macOS, AT-SPI on
Linux), so a screen reader, or a program that drives desktop
applications, can read them by name and press them. Moonglow builds that
description only while such a program asks for it; otherwise it costs
nothing. On Linux it is offered while the desktop's accessibility bus
is on (its `IsEnabled` setting, which a screen reader such as Orca, or
the desktop's accessibility settings, turn on). The Flatpak is allowed
to ask the desktop for it.

Every field is named by the label beside it or over it (a form's
"First name", a table's column heading), so a screen reader says what a
field is for, not just what it holds.
