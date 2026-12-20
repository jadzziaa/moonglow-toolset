---
type: Manual Page
title: The main window
description: The main window - the Top Bar, the menus, Quick Open (go to a resource or a command by its name; the Command Palette is Quick Open among the commands), keyboard shortcuts, the three docks (what they hold, folding, the Right Dock's sections, the Properties panel and its states, tool sections) and how they yield in narrow and wide windows, the module tree (names, ResRefs, tags and file extensions), the Outliner (an area's start location and placed objects by kind, with the show or hide eyes; folding it to its header), tabs, editor groups, floating windows, dialogs, Escape, undo and redo, the palette and the galleries, the resource browser, the model viewer, Open in Moonglow Viewer (the right-click item, the scratch folder, and where the Viewer is found), the Bottom Dock (Problems and its filter, Search Results, the report tabs, the log), the Status Bar (switches, hints, counts and the running job), updates (the check and installing an update from the app), and screen readers and desktop agents.
tags: [manual, window, shortcuts]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T13:44:04Z }
status: stable
stale_after: 2027-03-13T00:00:00Z
sources:
  - { id: tab-menu, resource: crates/mg-ui/src/tabs.rs }
  - id: resource-selection
    resource: crates/mg-ui/src/browser.rs
    title: Resource selection and file export
  - id: file-menu
    resource: crates/mg-ui/src/commands.rs, MENUS
  - id: desktop-editors
    resource: crates/mg-ui/src/desktop.rs, Window and Moonglow::desktop_frame
  - id: animation-focus
    resource: crates/mg-ui/src/area_view.rs, animates_now, and crates/mg-ui/src/model_view.rs
  - id: areas-divider
    resource: crates/mg-ui/src/tree.rs, tree_rows and well_handle
  - id: areas-tests
    resource: crates/mg-ui/tests/app/areas_height.rs
---

# The main window

The main window has these parts, from top to bottom:

- The **Top Bar**. It holds the menus, the common commands, and the
  **Quick Open** field, in one row.
- The **Left Dock**. It has two panels, each on a tab of its own:
  **Module** (the module tree) and **Resources** (the resource browser).
  While an area is in front, the **Outliner** is under these panels. The
  Outliner shows what the area holds: see [The Outliner](#the-outliner).
  Some other editors bring an Outliner of their own.
- The **tabs**, in the middle.
- The **Right Dock**, on the right. Beside an area, it has the
  **Palette** and **Preview** panels on two tabs, and **Properties** (what
  is selected) under them. Beside another editor, it has that editor's
  own panels: see [The docks](#the-docks).
- The Bottom Dock, under the tabs. It holds the **log**, **Problems**,
  and **Search Results**. Beside a script, it also holds the script's
  Compiler, Help, and Bookmarks. Beside a NUI window, it also holds the window's
  Checks. See [The Bottom Dock](#the-bottom-dock).
- The **Status Bar**. At its left are the switches of the Bottom Dock.
  While the log is closed, the last line of the log is there too. In the
  middle of the Status Bar are the **hints** of the tab you work in. Each
  hint is a key or a gesture, and what it does. At the right of the
  Status Bar are the counts of that tab, a job while one runs, the name of
  the module, "(modified)" while there are unsaved changes, and the game's
  folder. Rest the pointer on the name to see the module's file. Rest the
  pointer on the folder to see its whole path. See [The Status
  Bar](#the-status-bar).

The buttons of the Top Bar are icons. After the menus come **New**,
**Open**, and **Save**, then **Undo** and **Redo**. In the middle of the
bar is the **Quick Open** field. It says "Go to resource or command", and
its key, Ctrl+P, is at its right end: see [Quick Open](#quick-open). At
the right end of the bar are **Compile**, **Verify**, and **Test
Module**. An arrow beside Test Module opens a menu that has **Test
Module, Choose Character**. If you rest the pointer on a button, its
tooltip gives its name and its key.

In a window under 1300 points wide, Compile, Verify, and Test Module also
show their icons alone. In such a window, the Quick Open field is at most
300 points wide. In a wider window, the field is at most 440 points wide.
As the window narrows, the field narrows with the room that the bar
leaves it. Then the field becomes its icon, a magnifying glass, with its
key in its tooltip. In a narrower window, the build actions (Compile,
Verify, and Test Module) go. Then the Quick Open icon goes. Last, the
quick actions (New, Open, Save, Undo, and Redo) go. Each of these
commands is also in the menus (File, Edit, Build). Quick Open still opens
by its key and by Help › Command Palette…. Its field is then drawn over
the middle of the bar.

You cannot make the window narrower than the menus. Its smallest size is
420 by 320 points. This smallest size grows with Options › General ›
Interface size, and it follows that setting as soon as the setting
changes. A window that was left smaller opens at the smallest size.

The Top Bar is the same whatever an editor shows. The header of each
editor is one row, and that header yields to its own width.

The icons are Moonglow's own drawings, one for each command. Other common
commands have places of their own:

- **Module Properties** (a box) and **New Area** (the Area Wizard, a
  plus) are icons on the tab bar of the Module panel, beside **Expand
  All** and **Collapse All**.
- **View › Go to Start Location** is also the button under the compass
  of the area view. This button and the Start filter show its circled
  arrow.
- The resource browser is the Resources tab of the Left Dock (Tools ›
  Resource Browser).
- The palettes and the Preview are panels of the Right Dock (Tools ›
  Palettes, Tools › Preview).

Each kind of object has one icon wherever it appears: on the header of
the area and in the palette's row of types. The icons are all one gray.
Options › General has **Colored icons**, which is off by default. With it
on, the icon of each kind has a color of its own in the module tree, the
Outliner, the palette's row of types, the Resources panel, Quick Open,
and the list of the hak editor.

## Menus

| Menu | Commands |
| --- | --- |
| File | New Module…, Open Module…, Open Folder…, Recent Modules (with [Remove from List](01-getting-started.md#the-welcome-page)), Save, Save As…, [Save As Folder…](03-modules.md#opening-and-saving), Save As nasher Project…, Project ([the project's commands](03-modules.md#the-projects-commands): its update and its submit), Import…, Import Files…, Import Folder… (Moonglow also imports [files that you drop onto the window](03-modules.md#import-and-export)), Export…, [Export Changed Resources…](03-modules.md#import-and-export), Import Conversation…, Close, and Exit. |
| Edit | Undo and Redo. Each names the step of the module that it takes. From the editor of a hak or of a 2DA, each names that editor's step instead: see Undo and redo under [Tabs and windows](#tabs-and-windows). While a script's editor has the keyboard, they are the script's own, and they say plain Undo and Redo: see [Scripts](07-scripts.md). Then Module Properties, Builder Code… ([your code](03-modules.md#your-builder-code), for a module folder or a nasher project), Claims Table… ([who holds each area](03-modules.md#claimed-areas), in a project that keeps claims), Resize Area…, Rotate Area…, Tile Heights (a submenu: Shift Height… and Flatten Tiles…), Fill Selected Tiles and Fill Selected Tiles with Copied Tiles ([filling tiles](04-areas.md#filling-tiles)), Change Tileset… ([Areas](04-areas.md)), Find Instance…, Prefabs, Edit Areas Together…, Update All Instances… ([for every blueprint](05-blueprints.md#update-instances)), Find and Replace Text…, Find References…, Advanced Search…, Convert Indentation to Tabs, and Convert Indentation to Spaces. The last two act on the script in front: see [Scripts](07-scripts.md). |
| View | Left Dock (the Module and Resources panels), Right Dock (the Palette, Preview, and Properties panels, and also Tile Properties), Properties Panel (beside an area, its Properties pane alone), Reference Pane (beside a script, its Reference: [Scripts](07-scripts.md)), and Log. Each of these is checked while it is shown. Wrap Lines wraps the long lines of the editor in front, a script or the source of a NUI window, and is checked while it is on for that kind of editor ([Scripts](07-scripts.md#the-script-editor)). Then Copy Log, Save Log…, Clear Log, Go to Start Location, Split Editor and Tab Menu (see [Tabs and windows](#tabs-and-windows)), Interface Size, Bring All Editors Back, Hide All Panels, and Reset Layout. Interface Size has Zoom In, Zoom Out, Reset Zoom, and the sizes from 90% to 300%. The size in use is checked (Options › General › Interface size). Hide All Panels says Show All Panels while the panels are hidden. |
| Wizards | Area Wizard…, Creature Wizard…, a wizard for each other blueprint type (Door, Encounter, Item, Placeable, Sound, Store, Trigger, Waypoint), and the wizards of the plugins that are enabled. |
| Tools | New Conversation…, Faction Editor, Journal Editor, Talk Table, 2DA File…, Script Editor, New Script…, New NUI Window… ([NUI Creator](18-nui-creator.md)), Palettes, Preview, Appearance Gallery, Resource Browser, Tilesets (New Tileset…, Open Tileset…), Haks (New Hak, Open Hak…, Build Hak from Folder…), Reload Resources, and Options…. |
| Build | Compile All Scripts, Compile Models, Build Module…, Publish to NWSync…, NWSync Content…, Verify Module, Round-Trip Check, Test Module, Test Module, Choose Character, Stop Test Server, Pack *file*, Add Left-Out Files to nasher.cfg, and Area Statistics. Stop Test Server is there while the local server of Test Module runs. Pack *file* and Add Left-Out Files to nasher.cfg are there only in a nasher project. |
| Plugins | The commands of the plugins that you have enabled, **Panels** (the panels of the plugins, where they have any), Manage Plugins (the Plugins tab), and Install Plugin from File… ([Plugins](15-plugins.md)). The Plugins tab is a document tab in the middle. If it is open already, it is brought to the front. You close it from the menu of its tab, as you close any tab. |
| Help | User Manual, Command Palette… ([Quick Open](#quick-open)), Check for Updates… ([Updates](#updates)), and About Moonglow Toolset. |

**The menus by the keyboard.** Press Alt alone and let it go, or press
F10, to open the first menu. The same key closes the menus. (With the
pointer over an area view, F10 is Select Tiles or Objects, as in
Aurora. There, Alt opens the menus.) Left and Right go from menu to menu,
and they go round from one end to the other. Up and Down go from row to
row. They pass over the lines and over the rows that you cannot choose
now. Enter or Space chooses the row that is marked. Right on a row with a
submenu opens the submenu, and Left closes it. Escape closes the submenu
that the keys are in. If the keys are in no submenu, Escape closes the
menus. While a menu is open, the pointer over the name of another menu
opens that menu. Alt and the first letter of a menu open that menu. The
letter is underlined: Alt+F for File, Alt+V for View. While a menu is
open, a letter goes to the next row that begins with that letter. If you
give a command the key of Alt and a menu's letter in Options › Keyboard,
that key does the command instead of opening the menu. AltGr and a
letter (a character of another keyboard layout) opens no menu.

**A menu taller than the window.** A menu that is taller than the
window fills the window from its top edge to its bottom edge, and it
scrolls. This applies to every menu: the menus of the Top Bar, the
right-click menus, and their submenus. Turn the mouse wheel over the
menu, or drag its scroll bar, to show more rows. When the keys mark a
row that is out of view, the menu scrolls to show that row. Each time
a menu opens, it shows its first rows.

**Right-click menus by the keyboard.** Shift+F10, or the Menu key of
the keyboard, opens the right-click menu of what has the keyboard. The
menu opens under the row, not at the pointer, and its first row is
marked. Choose a row as in the menus of the Top Bar. Escape closes the
menu, and the keyboard goes back to what had it. The menu is the one
that a right click on the same thing gives:

- In a list that takes the arrow keys (the module tree, the Outliner, a
  palette, the Resources list, the Prefabs list, a hak, Open Script,
  the blueprint list of an inventory, the contents and the equipment of
  an inventory), the menu of the row at the cursor. On the heading of a
  group or a category, the menu of that heading.
- In a gallery, the menu of the picture at the cursor. If the picture is
  out of view, the gallery scrolls to it first.
- In a table, the menu of the column heading of the cell that is
  selected. In a conversation, the menu of the line that is selected.
- In an area view, the menu of the selection, at the first object
  selected. With nothing selected, the menu of the ground at the middle
  of the view. In Select Tiles and with a tile brush, the menu of the
  first tile selected.
- On a control of the area's header (Fog, Paint, Grid, and the others),
  the menu of that control.
- In a text field, Cut, Copy, Paste, and Select All.

Some menus need a right click because Tab skips the control. The Areas
heading has the commands for the grip under Areas. The buttons on a
floating window's title bar do what its menu does. The menus on the
headings and tabs have the commands for the empty space under a
palette and on the Right Dock's bar.

On the tab bar, use Tab or Shift+Tab to move the focus. Shift+F10 or
the Menu key opens the focused tab's menu without bringing it to the
front. Enter or Space on the title brings the tab to the front.

From inside an editor, press Ctrl+Shift+F10 (**View › Tab Menu**) to
open the menu of the tab in front. This also works in a desktop window
and where Tab indents a script. Escape returns to the editor. To change
the shortcut, look for **Tab Menu** in **Options › Keyboard**.

While you type a name in Open Script, Shift+F10 opens the menu of the
field.

## Quick Open

**Quick Open** goes to a resource or a command by its name. It is the
field of the Top Bar, and its key is **Ctrl+P**. Click the field or press
its key, and type part of a name. Choose with the arrow keys, and press
Enter to open the resource or run the command. A click on a row does the
same. A list under the field shows what Quick Open finds, the best match
first. The list shows at most 50 rows at a time. A last line says how
many more there are, and if you type more, the list becomes shorter.
Quick Open finds three groups:

- **The resources of the module.** Quick Open finds them by the name of
  their file (`hello.nss`, so also by their ResRef). It finds an area or
  a blueprint by its name too, as the Filter of the Module panel finds
  them. Quick Open leaves out the objects placed in an area, and their
  names and tags, though the Filter also looks through those. A resource
  opens as a double-click in the module tree opens it: the tab of an
  area, the editor of a script, the Properties of a blueprint. If the
  resource is open already, it comes to the front of its window. A
  resource with no editor (a compiled script, a texture) opens
  read-only, as the Resources panel shows it. A texture shows as its
  picture.
- **The commands.** These are the commands of the menus, the commands of
  the enabled plugins, the exporters, the importers, the wizards, the
  panels, and the commands of the open project (File › Project). Each
  shows its menu and its key. A command that you cannot use now is
  dimmed. Its tooltip says why, and Enter does not run it.
- **The resources of the load order** (the game's, your haks', and
  override's). They open read-only, as the Resources panel opens them.
  Each shows where the game reads it from. If your module also has a
  resource of the same name (a script that it overrides), Quick Open
  lists that resource once, as the module's.

If the last word names a type, Quick Open finds only the resources of
that type. `.utc` (alone, or after other words) lists the blueprints of
the creatures. `hello nss` finds `hello.nss` and does not find
`hello.ncs`.

In each group, some resources open in a tab of their kind or in a view of
their own: a script, an area, a blueprint, a conversation, a model, a
2DA, a text, a texture, a sound. These come before the rest: a compiled
script, the debug file of a script, a walkmesh. In each of these two
halves, the order is this:

1. A name equal to what you typed.
2. A name that begins with what you typed.
3. A name where what you typed begins a word (`formosa` in
   `m1q3_formosa_9`).
4. A name that has what you typed anywhere.
5. A name that has every word you typed, apart (`sword iron` finds "Iron
   Sword").
6. Last, a command that Quick Open finds only with the name of its menu
   (`mod build` finds Verify Module, in the Build menu).

At each step, a match on the name comes before a match on the ResRef,
then a match on the name of the file. After that, the shorter name comes
first, and then the alphabetical order decides. Case and accents do not
count: `arbol` finds "Árbol".

If you have typed nothing, Quick Open offers the areas of this module
that you opened last, the most recent first. To open an area of another
module, you must open its module first: File › Recent Modules. If no
module is open, Quick Open offers the recent modules and the commands
that work without a module. If you choose a recent module, Moonglow opens
it. Before it opens the module, it asks about unsaved work, as File ›
Open Module… does.

**Help › Command Palette…** (Ctrl+Shift+P) is Quick Open among the
commands alone. It opens the field with `>` typed. Quick Open looks for
whatever follows a `>` among the commands only.

In the field, these keys work:

- Down and Up move the choice, from the last row back to the first.
- Page Down and Page Up move the choice by a page.
- Tab stays in the field while the list is open.
- **Escape** closes Quick Open and gives the keys back to what had them
  before. An area view keeps its keys: W moves its camera again. A
  field where you were typing takes your typing again.

A click outside Quick Open closes it and runs nothing. While you type in
the field, a key that types a character belongs to the field. A command
that has a plain letter as its key does not run, and waits. Undo and
Redo (Ctrl+Z, Ctrl+Shift+Z) take back your typing, never the last change
of the module.

Some commands with keys run from the field and close Quick Open. These
are the commands that save, build, test, show a panel, open a view or a
tool, or give help. For example, Ctrl+S saves the module, F9 tests it,
and F1 opens the manual. Other commands wait. These are the commands
that change or close the module, a resource, or a tab: Undo, Redo, New,
Open and Close Module, Import, the wizards, Script Editor, New Script, Close Tab and the
keys of the tabs and the panes, Reload Resources, and Clear Log. The
commands of the plugins and of the project also wait. A menu that you
open by its key (Alt, F10) closes Quick Open. While an input method
composes a character, Enter, the arrows, and Escape belong to the input
method. While a job has the window, Quick Open is dimmed.

Ctrl+P is the key of Quick Open, unless Ctrl+P is given to another
command. You can give it in Tools › Options › Keyboard, or a plugin or a
project can give it to one of its commands. Then that command keeps
Ctrl+P, and Quick Open has no key. Its field then shows no key. This
stays so until Ctrl+P is free again, or until you give Quick Open a key
of your own. The field then shows that key. Tools › Options › Keyboard
shows this before you apply: it shows no conflict, and on the row of
Quick Open it says "No key while … has Ctrl+P". You can give any command
a key there.

## Keyboard shortcuts

On macOS, Cmd takes the place of Ctrl. The keys below are the default
keys. Where Aurora has the command, they are Aurora's keys. **Tools ›
Options › Keyboard** changes them. It does not change Ctrl and a digit,
and it does not change the copy, cut, and paste keys below. The menus
show the current keys. A key that you give a command runs only the
command, also where it would type a character, as Alt and a character
does: the script editor and the source of a NUI window do not type it.
A key that no command has types as before, so AltGr and a character
still type on German and French keyboards.

| Keys | Command |
| --- | --- |
| Ctrl+N | New module. |
| Ctrl+O | Open module. |
| Ctrl+S | Save the module. In a script editor that has the keyboard, Ctrl+S saves the script into the module instead. This is the script's own Save: see [Scripts](07-scripts.md). |
| Ctrl+Z | Undo. |
| Ctrl+Y, Ctrl+Shift+Z | Redo. |
| Ctrl+H | Find and Replace Text. It opens the Bottom Dock on Search Results. |
| Ctrl+Alt+A | Area Wizard. |
| Ctrl+Alt+F | Faction Editor. |
| Ctrl+Alt+J | Journal Editor. |
| F7 | Compile all scripts. |
| F9 | Save the module and test it in the game. |
| Shift+F9 | Save the module and test it, and choose the character in the game. |
| F1 | User Manual. |
| Ctrl+Alt+V | New Conversation. |
| Ctrl+Alt+S | Script Editor, on a new untitled script. |
| Ctrl+Alt+C | Creature Wizard. |
| Ctrl+Alt+I | Item Wizard. |
| Ctrl+Alt+R | Reorient Camera. The camera of the area that was shown last faces north again. This is also the button under the compass of that area. |
| F11 | Full screen. |
| Alt+X | Exit (File › Exit). This is Aurora's key. |
| Ctrl+W, Ctrl+F4 | Close the tab in front, in the editor group that has the focus. |
| Ctrl+Tab, Ctrl+Page Down | Go to the next tab of the group that has the focus. |
| Ctrl+Shift+Tab, Ctrl+Page Up | Go to the previous tab. |
| Ctrl+1 to Ctrl+9 | Go to the tab of that number in the editor group that has the focus, or in a window of several tabs that has the focus. Ctrl+9 goes to the last tab. These keys do not work while you type in a text field. In the script editor, Ctrl and a digit is a bookmark. These keys are not in the Options. |
| Ctrl+\ | Split Editor. It moves the tab in front to another editor group. If there is one group, it moves the tab to a new group at the right. |
| Ctrl+Shift+F10 | Open the menu of the tab in front. |
| Ctrl+Shift+T | Open again the tab that was closed last. |
| Ctrl+Shift+M | Maximize the window of the tab in front, or put it back. |
| F6, Shift+F6 | F6 gives the arrow keys to the next pane, and Shift+F6 to the pane before. The order is the visible panel of the Left Dock, its [Outliner](#the-outliner) if present, the Outliner of a floating editor, the middle, the visible panel of the Right Dock, the right pane of a floating editor, and the log. A floating conversation, table, NUI window, tileset, hak, or Faction Editor has its own Outliner on the left. In the Right Dock, an open tool section is also a stop, each section its own. Properties or Tile Properties under the panel is also a stop. In Properties, the page shown on its rail takes the keyboard. In Tile Properties, its first control takes it. The Cell panel of a table gives it to its Value field, and the References panel to its button. The String panel of a talk table gives it to its Text. The Components panel of a NUI window gives it to its Find a control field. The Checks of a NUI window, in the Bottom Dock, give the keyboard to the control of its first row. Problems gives it to the place of its first finding. The Textures of a tileset give it to its first Copy. The arrow keys go to what the pane has. In the Left Dock, they go to the rows of the module tree or the list of the resource browser, at the row they were at, or else at the first row. In the middle, they go to what the tab in front has: the lines of a talk table, the cells of a 2DA, the tile table of a tileset (at its first cell if no cell is selected), or else an area view. In a palette, they go to its first row. The rows of the tileset palette and the Prefabs list also take them, and these are outlined while they have the keys. In the Preview, they go to the model. Left and Right then turn the model, and Up and Down look over it or under it, as a drag does. In the log, the arrow keys scroll it. This is also so after a click in the log. Up and Down scroll a line, Page Up and Page Down a page, and Home and End go to its start and its end. Escape hands the keys back. If the pointer comes into an area view, or moves or presses in it, the keys go back to the view. A pointer that rests there does not give them back. |
| Ctrl+Alt+1, Ctrl+Alt+2, Ctrl+Alt+3 | Show or fold away the Left Dock, the Right Dock, and the log. The Left Dock is shown on whichever panel it shows, Module or Resources. Ctrl+Alt+1 also works with no module open, where the dock shows Resources. The Right Dock holds the palettes and the Preview. |
| Ctrl+Alt+0 | Hide all three, or show them all. |
| Ctrl+Plus (or Ctrl+=), Ctrl+Minus, Ctrl+0 | Zoom In, Zoom Out, and Reset Zoom. They make the whole interface a size larger, a size smaller, or set it back to 100% (View › Interface Size). |
| Ctrl+P | Quick Open: go to a resource or a command. |
| Ctrl+Shift+P | Command Palette (Quick Open among the commands). |
| Delete | If you reached the contents of an inventory by Tab or by a click, Delete removes the items that are selected, in one step. On the equipment of a creature, it unequips the slot at the cursor ([Blueprints](05-blueprints.md#creatures)). |
| Space | If you reached the page of items of a store by Tab or by a click, Space turns the Infinite of the selected items on or off. In a list of check boxes (feats, spells), Space ticks the row at the cursor of the list. |
| Shift+F10, the Menu key | Open the right-click menu of what has the keyboard: the row at the cursor of a list, the module tree, a palette or a gallery, the selection of an area view, or a field ([Menus](#menus)). |
| Tab, Shift+Tab | Go to the next or the previous control. A list is one stop, and you reach its rows with the arrows. In a dialog or a wizard on top (also a tool window), Tab goes round: after the last control it goes to the first, and Shift+Tab goes the other way. If nothing is chosen, Tab goes to the first control of the dialog. |

**Copy, cut, and paste** have two keys each. One is the usual key. The
other is the classic key that Aurora and Windows programs also take:

| Keys | Command |
| --- | --- |
| Ctrl+C, Ctrl+Insert | Copy |
| Ctrl+X, Shift+Delete | Cut |
| Ctrl+V, Shift+Insert | Paste |

These keys work wherever there is something to copy: text fields and the
script editor, objects in the area view (with the pointer over it),
conversation lines, items in an inventory, cells in the 2DA editor, and
elements of a NUI window. Shift+Delete always cuts, into the clipboard.
Where Delete alone deletes (the selection of the area view),
Shift+Delete does not delete. These keys are also not in the Options.

Every text field has **Cut**, **Copy**, **Paste**, and **Select All** on
its right-click menu. Shift+F10 opens this menu from the keyboard. Cut
and Copy work when text is selected. Cut and Paste are grayed in
text that is only for reading.

**Text fields of several lines** take **Page Down** and **Page Up**.
These fields are descriptions, comments, the text of a conversation line,
the strings of the talk table, and the texts of String Edit. The cursor
goes down or up by as many lines as the field shows, less one, and the
field scrolls with it. With Shift, the selection reaches to there. (The
text fields of a NUI window, which you try in the preview of the NUI
Creator, do not take these keys, because the game's fields do not.)

These fields show plain line ends. Some text is stored with Windows line
ends (CRLF), as most of the game's own text of several lines is, such as
its conversation lines and comments. In such text, there is no hidden
character at the end of each line for the cursor to stop on. Text that
you paste also comes with plain line ends.

What you type is stored with the text's own line ends. The lines that you
did not change keep their line ends. New lines take the kind of line end
that most lines of the text have. A field of one line keeps the line ends
that its text has. If a text had a single line, it gets the line end that
Aurora gives a line typed there. In a localized text (a description, a
name, the text of a conversation line, a journal entry), this line end is
plain, as in a string of the talk table. In a comment, it is CRLF.

The area view and the editors have their own keys. Their chapters list
them.

## The docks

**What they hold.**

- The **Left Dock** holds the Module and Resources panels. While an area
  (or an editor with an Outliner of its own) is in front, the
  [Outliner](#the-outliner) is under them.
- The **Right Dock** holds the panels of the editor in front. Beside an
  area, these are the palettes, the Preview, and Properties (or Tile
  Properties). Beside the editor of a creature, an item, a placeable, or
  a door, it holds that editor's own **Preview** alone. Beside a script,
  a conversation, a 2DA, the talk table, a NUI window, a tileset, a hak,
  the journal, the factions, or the Appearance Gallery, it holds that
  editor's own panels. The chapter of the editor says which panels.
- The **Bottom Dock** holds the log and its neighbors ([The Bottom
  Dock](#the-bottom-dock)).

The palette comes with each module, in the Right Dock. At first it is
320 points wide. In a window under 1400 points, it is 280 points wide,
and in a window 2560 points wide or wider, it is 741 points wide. In
every window, drag its left edge to make it wider: see
[Narrow and wide windows](#narrow-and-wide-windows).

The docks follow the tab you work in. The Right Dock holds the panels of
the tab in front of the middle. The tab of an area brings the area's
panels. With no area open, the tab that says so also brings the area's
panels. While a tab that brings no panels is in front, the Right Dock is
not drawn at all. Examples are Module Properties and the manual. The
middle then has the room. Edit Areas Together, while it is open in the
dock, brings the dock beside any tab. When the dock comes back, it is as it was:
folded or not, and as wide. A tool in a window of its own leaves the dock
as the area under it has it. Where you work in two panes side by side,
the dock follows the pane where you clicked last.

If you fold the dock away, **Tools › Palettes** brings it back. Beside a
tab that brings no panels, Tools › Palettes shows the dock all the same,
until the tab of an area is in front again. If Moonglow read no game data
(it found no game folder), Tools › Palettes still shows the dock. Its
panel then says "No game data.".

**Folding.** The docks fold away to give the area view the room.
**View** has an item for each dock, checked while the dock is shown:
Left Dock (whichever of its panels it shows), Right Dock, and Log. View
also has **Hide All Panels**. Beside a tab that brings no Right Dock,
Hide All Panels hides and shows the other two. It leaves the Right Dock
folded or not, as it was, for the next area. View › Right Dock is then
grayed and not checked. Each dock also has one control of its own for
folding.

- The **Left Dock** has a small arrow at the end of its tab bar, after
  the buttons of its panel (**Fold the Left Dock**). Tab reaches the
  arrow after the other controls of the tab bar. Drag the edge of the
  dock to make it wider or narrower. When the dock is folded, it leaves a
  thin strip at the left of the window. At the top of the strip is the
  arrow that brings the dock back (**Show the Left Dock**). This arrow
  brings the dock back on the panel that it showed. Under the arrow is a
  button for each of its panels (**Module**, a box; **Resources**, a
  folder). Each button brings the dock back on that panel. While an area
  (or an editor with an Outliner of its own) is in front, there is also a
  button for the **Outliner** under them. It
  brings the dock back, with the arrow keys in the Outliner. The dock
  comes back as wide as it was. Its panels stay in it: you cannot drag
  either of them to another side or into the middle.
- The **Right Dock** is the same, mirrored. Its arrow is at the end of
  its tab bar, by the edge of the window (**Fold the Right Dock**). Drag
  its left edge to make it wider. It is at least 280 points wide and at
  most two fifths of the window. The edge is lit under the pointer. The
  Preview pane of a floating editor has the same edge. When the Right
  Dock is folded, it leaves a thin strip at the right of the window. At
  the top of the strip is **Show the Right Dock**. Under it is a button
  for each panel that the dock holds. Beside an area, these are
  **Palette**, **Properties** or Tile Properties, and **Preview**, an eye.
  Beside another editor, they are the panels of that editor. Each button
  brings the dock back on that panel.
- The **log** opens and closes by its switch, **Log**, at the left of
  the Status Bar. The switch is lit while the log is open. View › Log
  shows the log in front of the Bottom Dock, or closes the dock. The log
  comes back as high as it was.

**The Right Dock beside an area** holds **Palette**, **Preview**, and
**Properties**. While **Select Tiles** is on, it holds **Tile
Properties** in place of Properties, when the toggle of its header shows
it. At first, the layout depends on the width of the window:

- In a window from 1400 points wide, Palette and Preview are tabs of the
  upper section, and Properties is under them. You drag the seam between
  them to share the height of the dock.
- In a window under 1400 points, the three are tabs of one tab bar.
- In a window **2560** points wide or wider, Palette and Preview stand in
  a first column, beside Properties in a second column of the full
  height. The first column is 340 points, or half the dock.

You can arrange these three panes freely. Drag any tab or panel header
onto another pane or onto an edge of the dock. A highlight shows where it
will land. You can also right-click a tab or a panel header of the Right
Dock. Its menu has **Two Columns**, **Stacked (Half-Height)**, **One Tab
Bar**, moves for each pane, and **Reset Right Dock Layout**. The
menu keeps Properties at half height available, also on ultrawide displays. Each panel or column remembers its selected tab and
its share. A section keeps its height when a pane in it is shown or
hidden (for example, Properties while nothing is selected, in a wide
window).

If you drag an area out into a window of its own, Properties (or Tile
Properties) is in the right pane of that window. The palettes stay in
the Right Dock. If the window is too narrow for the pane and a view of
400 points beside it, the pane is not drawn. The pane comes back when you
make the window wider, or when you dock the area again.

**Properties** shows what is selected in the area view. Its header
says what is selected: "Placeable", "3 placeables", "5 objects", "none
selected". It shows the fields of one object, or the fields of several
objects of one type, which you edit together. [Blueprints](05-blueprints.md#instances)
tells more. That chapter also says how the pages stand on one scroll
when Properties is shown at full height in wide windows. Properties also
shows these messages:

- With nothing selected, it says "Click an object to see its properties
  here, or drag a box over several of one type.".
- With the start location alone selected, it says that Adjust Location
  in the menu of the start location places it exactly.
- With objects of several types selected, it says how many objects of
  how many types are selected. It also says to select objects of one type
  to edit them together.

**Open in Tab**, in the header of Properties, opens the Properties of the
same objects in a window or a tab of their own, with OK and Cancel. While
that is open, the docked Properties pane closes. These also do the same:

- **Properties** in the right-click menu of an object, in the area view, the module tree, and the Outliner.
- A triple click on the row of an object in the module tree or the
  Outliner.

**Pop In** puts the Properties back in the pane of the Right Dock. It is
beside Maximize/Restore on the bar of the window, or beside OK and Cancel
on a docked Properties tab. **Hide Properties**, the × at the end of the
Properties header, hides only the Properties pane. Palette and Preview
stay. **View › Properties Panel**, or **Show Properties** in the
right-click menu of the Right Dock, brings it back. **Hide Properties**
in that menu also hides it.

**A tool section** is a section of the Right Dock for a tool. The tool
sections are **Edit Areas Together**, beside any tab, after you move it
to the dock (see below), and **Custom
Light** or Change Light and **Bake Walkmesh to Transform**, beside their
area ([Areas](04-areas.md)). While a tool section is open, it is a
section of its own under the others. Its actions are in a row at its
top. The main action is first, and the action that leaves is last. For
Edit Areas Together, these are **Open in Tab**, **Cancel All**, and
**Close**. At first, the section takes two thirds of the height of the
dock. If nothing is selected, it takes all but the header of Properties.
If you drag the seam over the section, the dock keeps that share until
Moonglow closes.

The command of a tool section shows the dock with the section in front,
also when the dock is folded or hidden. The command gives the section the
keys. The section keeps the keys over the area view until you
press anywhere outside the section, also in Properties. F6 stops at the
section as at the other sections. The section closes by its Cancel or
its Close. Custom Light and Bake Walkmesh also close by their main
action. Each section also closes when another module is opened.

In a window under 1400 points, the tool section is the first tab of the
one tab bar. Where the tab bar is narrow, the tab shows its icon alone,
with its name in its tooltip. The icon of Edit Areas Together is the icon
of the Together switch on the header of the area. Custom Light and Bake
have their own icons.

Edit Areas Together opens in a tab of its own. To put the tab in a
window of its own, right-click the tab and click **Move to New Window**.
To put the tool in the Right Dock, click **Move to Right Dock** (the icon
at the right end of its row of actions). In the dock, **Move to Tab**
puts it back in a tab. The tool keeps its checked areas, its page, and
its edits when it moves. Moonglow keeps your choice: the command then
opens the tool where you put it last. If you close the tab, the tool
closes, as **Close** does. In the tab, the tool keeps the keys as the
section does.

**Sizes.** What is folded stays folded the next time that Moonglow
starts, and the sizes of the docks stay too. In a window too small for
the size of a dock, Moonglow draws the dock smaller:

- A side dock is at most two fifths of the window. It leaves the middle
  490 points, where the window has them.
- The log is at most half the height of the window.
- In the narrowest windows, a dock is narrower than that, so that it
  stays inside the window.

When the window is large again, the dock is as large again. Only a drag
of the dock's edge changes the size that the dock keeps. You can drag
the edge of each dock in a window of any width.

**View › Reset Layout** puts the window back as Moonglow first opens it.
The Left and Right Docks are unfolded, at their first widths, and the log
is closed. If you open the log again, it is at its first height. Reset
Layout also forgets where you put each kind of editor. Each kind then
opens again as Options › General › Open editors says (see [Tabs and
windows](#tabs-and-windows)).

### Narrow and wide windows

As the window narrows, the docks and the bars give way. Only the width of
the window decides this, and nothing that you chose changes. Your folds,
the widths of the docks, and the seam over the Outliner are as you left
them when the window is wide again. A narrow window writes none of them.

- Under **1500 points**, the Left Dock folds to its strip by itself.
  The strip has Module, Resources and, beside an area, the Outliner. These
  bring the dock back beside the middle: its arrow, a button of the strip,
  View › Left Dock, its key (Ctrl+Alt+1), Show in Module Tree, or Tools ›
  Resource Browser. The middle gives the dock the room, as at any width.
  F6 goes only among what is shown: it passes over a folded dock. The dock
  stays so while the window is under 1500 points. From 1500 points, the
  dock is as you left it yourself: unfolded, or folded if you folded it.
  So if the window becomes narrow again, the dock folds again.
- Under **1400** points, the Right Dock is 280 points wide until you
  drag its edge. If you made it wider, it keeps that width, up to two
  fifths of the window. A name too long for the palette shows in full
  when you put the pointer on its row.
  The Status Bar also gives way, as [The Status Bar](#the-status-bar)
  says.
- Under **1300** points, Compile, Verify, and Test Module lose their
  words, and the Quick Open field is at most 300 points wide.
- Under **962** points, the two side docks do not both fit beside the
  middle. If you bring one back, the other folds. Its arrow says "Show the
  Right Dock in place of the Left Dock".
- Under **796** points, the Right Dock also folds to its strip, so that
  the middle keeps at least 490 points. If you bring it back, it stays so
  until the window is 796 points or wider.

The arrows and the rows of View say what they do in a narrow window:
"Show the Left Dock in this narrow window", "Fold the Left Dock back to
its strip".

Sometimes the panel that has the arrow keys is no longer shown. Its dock
is folded, by the width of the window or by you. The Right Dock is gone
beside a tab that brings none. The Outliner is gone with the tab of the
area. Then the arrow keys go to the tab you work in, and they stay there
when the panel comes back. If you choose another tab of the same dock,
the keys go with that tab. When Moonglow opens the tabs of a module as
you left them, it changes the fold of no dock.

The smallest window is 420 by 320 points. In it, both docks are strips,
with the middle between them. The Top Bar has its menus alone. The Status
Bar has its switches as icons and the counts that it has room for. If
you unfold the Left Dock there, it shows its tabs as icons, and the
Outliner under it is folded to its header.

In a window **2560** points wide or wider (the wide layout), a dock whose
width you have not chosen is wider. The Left Dock is 320 points, and the
Right Dock is 741 points. Unless you dragged the seam, the Module panel
is 760 points high over the Outliner. Moonglow keeps the width that you
drag the Right Dock to there apart from the width that you drag it to in
a narrower window. Each layout gives back its own width.

In the wide layout, a Right Dock wider than 560 points in the **Two
Columns** layout stands in two columns. It can be that wide at its width
at first, or because you dragged it so. Palette and Preview are tabs in
the first column. Properties (or Tile Properties) is in the second
column, with an open tool section under it. You drag a seam between the
columns to share the dock. Each column is at least 280 points. The share
is kept for each kind of editor, and View › Reset Layout forgets it. The
**Fold the Right Dock** arrow is at the top-right corner of the outer
column.

In the wide layout, Properties hides itself while nothing editable is
selected: empty ground, the start location, or objects of several types.

- In Two Columns, its column goes, and the dock gives that width back to
  the area.
- In Stacked, the palettes take the whole height of the dock.
- In One Tab Bar, its tab leaves the bar.

Properties comes back when something editable is selected. The dock
changes only when the mouse button is up and the double-click time has
passed. This is so that the area view does not move under a
click, a double click, or a drag. **Stacked (Half-Height)** keeps
Properties under the palettes, at half the height of the dock. F6 stops
at each pane. The pane where you press, or that you reach with F6, is the
panel of the dock. That panel is the one that the strip and View › Right
Dock bring back.

Beside an editor whose dock holds one panel alone (the editor of a
blueprint and its Preview), the dock is 549 points wide at first. With
this width, the pages of a creature beside it stand in five columns of
480 points on a 3440 screen. At 560 points, they would make four
columns. Moonglow keeps the width that you drag this dock to for that
kind of editor, apart from the two columns of the area.

## The module tree

The **Module** panel of the Left Dock lists what the module holds, by
kind. The groups are Areas, Conversations, Scripts, NUI Windows ([NUI
Creator](18-nui-creator.md)), the blueprints (Creatures, Doors,
Encounters, Items, Placeables, Sounds, Stores, Triggers, Waypoints), and
Journal and Factions. The row of each group has the icon of its kind. With
Options › General › Colored icons, the icon has the color of its kind. At
the right of the row is how many items the group holds. **Module
Properties** is at the top. Under the groups is how many other resources
the module has, which are the resources that no group lists.

(The other tab of the dock, **Resources**, is [the resource
browser](#the-resource-browser). At the first width of the dock, the tabs
show their words. Where the words fit only so, the tabs are narrower and
their words are nearer the sides of the tabs. Where the dock is narrower
than that, beside the four buttons of the Module panel and the fold
arrow, the tabs show their icons alone, a box and a folder. Their names
are in their tooltips. The tabs are the same on either tab, so a tab
stays where it was when you choose the other. If a tab has the keyboard,
Left and Right go to the other tab, as Enter and Space choose it.)

When the Module tab is chosen, the tab bar has four buttons: **Module
Properties**, **New Area** (the Area Wizard), **Expand All**, and
**Collapse All** (see below).

**Filter** is the field under the tab bar. It narrows every group to the
rows that have every word you typed in their name or ResRef. The words
can be in any order. Case and accents do not count: `arbol` finds
`Árbol`, and `sword iron` finds `Iron Sword`. Every Filter and Find
field of names works so: the palettes', the resource browser's, a
list's, and a wizard's. Its clear button, **Clear Filter**, clears it.
While the Filter has text, the count of each group is the count of what
it finds. The Filter stays in sight while the tree scrolls. With the
pointer over the tree, Home and End go to the top and the bottom of the
tree. With the pointer over the well of the Areas group, they go to the
top and the bottom of the well (see below). When you clear the Filter,
the tree and the well are where they were before you typed anything.

**The Areas group scrolls by itself.** Its rows, and the objects of the
areas that are opened out, are in a well of their own, with a scroll bar
of its own. The groups under it stay where they are, however many areas
the module has. The mouse wheel over the well scrolls the well. At the
top or the foot of the well, the wheel scrolls the tree around it. Home
and End over the well go to its top and its foot. Elsewhere over the
tree, and also when the Areas group is closed, they go to the top and the
foot of the tree. The tree goes to an area or an object when you choose a
tab, select an object in an area view, or use the keys. The well
scrolls to that area or object, and the tree scrolls the well into view.

**Opened out** (**Open Out**, the default), the areas take the panel
down to its foot. There, a line with a grip in its middle stays as a bar.
The groups under the areas (Conversations, Scripts, and the rest) are
hidden. This is for when you want only the areas and the Outliner.

- If every area fits with the groups shown (a module with few areas), the
  groups are shown, as with **Fit**. They stay shown until the areas no
  longer fit, because you added areas or made the window lower. Then the
  groups are hidden, and the areas stay where they are. When the areas
  fit again, the groups come back.
- If you hid the groups yourself (with a double click, or with **Open
  Out** on the menu), they stay hidden, however few the areas are.

To bring the groups back, **drag the bar up**. The areas are then as
high as where you leave the bar. Or **double-click** the bar. The groups
then come back, and the areas are as high as before: fitted where they
were opened out before. Only
you undo the opened-out state:

- While the Filter has something typed, the groups stay hidden. When you
  show them again, they list what the Filter finds in them.
- If **Areas** is closed, drag the bar up from the foot of the panel.
  A label shows the height you are setting for **Areas** in rows.
  Drag back to the bottom before you let go to hide the other groups
  again. **Areas** stays closed until you open it.
- To bring back the other groups and keep the previous height, click
  **Show Other Groups** under **Areas**. This button appears only when
  **Areas** is closed and the other groups are hidden.

**Show in Module Tree** on the tab of something in one of the hidden
groups shows the groups again.

**With the groups shown, the line runs along the foot of the well**,
over the row of the next group. **Fit** makes the well as high as leaves
every group in sight. Its height is the height of the view of the tree,
less a row for each of the other rows of the tree (Module Properties, the
row of each group, and the line). The height is in whole rows. In a low
window, it is never fewer than five rows, and you then scroll to the
groups under the well. It is also never more rows than the module has
areas: with three areas, it is three rows, and the next group is right
under them.

Drag the line up to make the well shorter, in whole rows, down to five
rows. Drag the line down to make the well taller, as far down as you
like. The groups under the well are pushed down. Where they no longer all
fit, they scroll by themselves under the line: with the wheel over them,
with Home and End, and with the keys. If you **drag the line to the foot
of the panel** (its last row), **or double-click it**, the line opens the
areas out, and the groups are hidden. Moonglow keeps the height from
before, for the way back. A height that you dragged to in a taller window
is held to the window in a shorter window. Where every area fits, the
line stops under the last area.

The right-click menu of the Areas group has the choices under **Areas
Group Height**: **Fit**, **As Dragged (N Rows)**, and **Open Out**. As
Dragged (N Rows) is shown while the well has a height that you dragged it
to. A right click on the line or on the bar also has these choices.
Moonglow keeps the choice from run to run, for every module. **View ›
Reset Layout** opens the areas out again.

(Moonglow 5.11 laid out the areas opened out in the tree, with the groups
under the last area. If you updated from 5.11, opened out is now the bar
at the foot, and a height that you chose stays as it was. Before 5.11,
Fit was the default, and Moonglow did not keep it as a choice. If you
updated from a version before 5.11, the areas are opened out.)

With the groups shown, the line is not drawn while the areas fit as they
are, or while the group is closed. The arrow of the group's row folds the
whole group, and **Collapse All** folds every group. While the Filter has
something typed, the well keeps its height. Where what the Filter finds
fits, the line under the well is there only for its double click. A well
so tall that the groups under it scroll keeps its line, and you drag it
as always.

If a row is too long for the pane, Moonglow cuts it short with an
ellipsis at its edge. This applies to its name and to what is dimmed
after the name, as for the rows of the Outliner. Rest the pointer on the
row to see the whole. (An area's marks, who holds it and *(not in the
area list)*, keep their room after its name, and the name is cut
shorter. But the name is never cut below half the row. Past that, the
marks are cut too.)

Resources are listed by their ResRefs, as in Aurora. **Tools › Options
› General › List areas by name** changes this for areas, and **List
blueprints by name** for blueprints. Each option works alone:

- Those resources are listed by their names instead. They are in
  the order of the names, with case and accents aside. So `Árboles`
  stands beside `arboles`, as polytonic Greek `Ἀθῆναι` stands beside
  `Αθηναι` and Russian `ёлка` beside `елка`. A space at the start of a
  name is kept, as in Aurora, so a name written with one is listed
  first. An area or a blueprint without a name keeps its ResRef.
- With areas by name, the tabs of areas have the names of the areas as
  their titles.
- The filter finds either the name or the ResRef.
- If the pointer rests on a row, it shows the name, the name of the file
  with its extension, and the tag, where tags are shown.

**Show ResRefs beside names** adds the ResRef, dimmed, after the name in
the tree. In the palettes, the same option shows `Name (resref)`. Use it
to tell apart resources that have one name.

**Show tags beside names in the module tree** adds the tag of a
blueprint, dimmed, after what the blueprint is listed by. Where both the
ResRef and the name show, the tag comes after the ResRef too, with a dot
between. It also adds the tag of a placed object after its name, as the
Outliner shows it. A waypoint is otherwise listed by its tag alone, as
Aurora lists waypoints. With this option, a waypoint shows its name and
then its tag. With this option, the Filter also finds blueprints by their
tags. The Filter finds placed objects by their tags either way.

**Show file extensions in the module tree** lists blueprints, NUI
windows, the journal, and the factions by the names of their files
(`guard.utc`, not `guard`). Without this option, only a resource whose
group holds another file of the same ResRef shows its extension. Only
the Journal and Factions group holds two types. A module's own
`module.jrl` and `repute.fac` do not share one ResRef. But a
`repute.jrl` that you put in by hand beside `repute.fac` would share
one. Areas, conversations, and scripts are listed by their ResRefs alone
either way.

The Filter finds a resource by the name of its file, with its extension
(`.utc`), however the rows show it. Where the dimmed words do not fit,
Moonglow cuts them short with an ellipsis. Rest the pointer on the row to
see them whole.

A ResRef that you type takes letters, digits, and `_` alone, at most 16
characters, in lower case, as in Aurora. This applies to the new name of
a blueprint, of Copy, or of Rename, and to the name of a script in its
field. Moonglow leaves out other characters that you type or paste
(`My Chest!` goes in as `mychest`). A name that the game finds that has
other characters (the `my-tex` of a hak, picked with **…**) is kept as it
is.

A name is shown in the language that you edit (**Options › Language**).
If it has no text in that language, it is shown as the game shows it (its
string in the talk table). If that also has no text, it is shown in
another language, with English first. `mg areas` and `mg find` name them
in the same way.

**An area that the area list of the module leaves out** is marked *(not
in the area list)*. This is an ARE file that the module holds but that
its `Mod_Area_list` does not name. A copy made outside the toolset can be
such an area. The game loads only the areas that the list names, so
nothing in the game reaches this area. **Add to the Module's Area List**
in its right-click menu puts it in the list. One Undo takes it away
again. `mg areas` and `mg info` say the same about it.

**What is placed in an area.** The arrow before an area opens it out to
its **Start Location** and its objects. The Start Location is there only
in the area that the module starts in: see [The
Outliner](#the-outliner). The objects are kind by kind, as Aurora lists
them (Creatures, Doors, Encounters…). Tools › Options › General ›
**Hide empty groups in the module tree** leaves out a kind with nothing
placed, and a group of the tree with nothing in it. In each kind, the
objects are sorted by name, or by tag where an object has no name.
Waypoints are listed by tag instead, as Aurora lists them. Waypoints
often share a name, and scripts and transitions go by their tags. If the
pointer rests on a row, it shows the name and the tag, as on a row of the
Outliner.

- Click an object to select it in the area view. The camera stays
  where it is, and the tree stays still, so a second click makes a double
  click.
- Double-click an object to focus the camera on it.
- A third click opens its Properties, as Properties in its menu does.
- Press `.` to focus the camera on the selection. The letters go to the
  rows, so **F** focuses only from the area view.

Every right-click menu has its commands in the same order: what opens or
shows the thing first, then what changes it, Cut, Copy, and Paste, what
makes a new thing, Export, the commands of the plugins, Delete, and
Properties last.

The right-click menu of a placed object has these items:

- **Go To**.
- **Preview**, for creatures, doors, items, and placeables, as they are
  placed.
- **Open in Moonglow Viewer**, if installed, for one of those same
  objects. You can open an object even when its kind is hidden in the
  area view. Its visibility stays the same.
- **Find in Palette**. It shows in the Palette the blueprint that the
  object was made from, as in [the menu of the view](04-areas.md). It
  works on one object at a time.
- **Go to Destination** and **Go to What Leads Here**, on doors,
  triggers, and waypoints (see
  [Areas](04-areas.md#selecting-and-arranging-objects)).
- **Adjust Location…**. The object is selected in the area view, and
  [Adjust Location](04-areas.md) opens for it, as in the menu of the
  view. The camera goes there only if the middle of the object you
  clicked is out of the picture.
- **Copy**. You can paste the copy in any area with Ctrl+V, as high above
  the ground as it stood, whether its area view is open or not.
- **Export as Blueprint…**. It writes the object into an archive as a
  blueprint of its own, as Add to Palette makes one. Another module can
  then import it: see [Modules](03-modules.md#import-and-export).
- The commands of the plugins.
- **Delete**.
- Last, as in Aurora, **Variables…** (the window of its variables, as
  Aurora's list has it) and **Properties**.

Ctrl and a click adds an object to the objects chosen, or takes it away.
Shift and a click chooses the objects from the one clicked before to this
one, in the order listed. The area view selects them. Objects
selected together in the view are also marked in the tree. A right click
on one of several chosen objects acts on them all. The menu starts with a
line that says how many there are ("3 objects chosen"):

- **Go To** selects each in the view.
- **Adjust Location…**.
- **Copy**.
- The commands of the plugins.
- **Delete**, in one step to undo.
- **Properties**, for objects of one kind, which you edit together.

The Filter finds objects by name or by tag in every area, whether the
area is opened out or not. If an area holds an object that the Filter
finds, the area is shown opened out to it. The Filter narrows the objects
of an opened area to those it finds. The areas and the kinds in which it
finds objects open as you type. A click on their arrow (or Collapse All)
closes them again. They stay closed until what is typed changes.

**Edit** on the right-click menu of any other row (a conversation, a
script, a blueprint) opens it, as a double click does. The menu of a
blueprint also has **Preview** (the model viewer) and **Open in Moonglow
Viewer** (see [Open in Moonglow Viewer](#open-in-moonglow-viewer)). A double click on a
script opens its editor. With **Tools › Options › Script Editor › Open
scripts in the external editor**, it also opens your own editor.

**Expand All** and **Collapse All** are the two icons on the tab bar of
the Module panel. The palettes have their own. They open and close every
group of the tree at once. While the tree (or a palette) has the keys,
**Ctrl+Shift+Right** and **Ctrl+Shift+Left** do the same (Options ›
Keyboard, under Module Tree and Palettes). Collapse All also closes every
area that is opened out to its objects, and the kinds under it. Expand
All leaves those closed, because the objects of an area can be hundreds
of rows.

A double click opens a resource in its editor. If you drag a blueprint
onto an area view, Moonglow places it there, as from the palette.

The right-click menu of an area starts with **Edit** and **Edit Areas
Together…**. It also has **Fields** (the raw fields of its `.are` and
`.git` files), **Placeables** (Make Placeables Static and Dynamic), and
last, as in Aurora, **Properties** (Area Properties). The menu of a
script, an area, a conversation, or a blueprint has **Find References**
and **Rename…** (see [Modules](03-modules.md)). The menu of any resource
has **Edit Copy…**, **Export**, and **Delete…**. Export has **Export ›
Export…**, **Export › Export as Files…**, and **Export › Copy to Scratch
Folder**. For an area, Export adds **Export Model Files…**, **Export
Minimap…**, and **Export Minimap with Map Notes…**
([Minimaps](04-areas.md#minimaps)). For a conversation, Export adds
**Export as Ink…**, **Export as Twine…**, **Export as Text…**, and
**Export as CSV…** (see below).

**Several resources at once.** Ctrl and a click adds a row to the rows
chosen, or takes it away. Shift and a click chooses the rows from the row
clicked before to this one, in the order listed. The chosen rows are
marked. A right click on one of them offers what Moonglow can do to them
all. The menu starts with a line that says how many there are ("3
resources chosen"):

- **Edit N Together**. For blueprints of one kind, it opens one
  Properties window, and what you change is set on each. For areas, it
  opens the Edit Areas Together section of the Right Dock.
- For areas, **Placeables › Make Placeables Static** and **Dynamic**.
- **Export** (**Export…**, **Export as Files…**, **Copy to Scratch
  Folder**). For areas, it also has **Export Minimaps…** and **Export
  Minimaps with Map Notes…**. These write the map of each area into a
  folder as `NAME.png` ([Minimaps](04-areas.md#minimaps)). For
  conversations, it also has the four exports below.
- The commands of the plugins for them, where they are all of one kind.
- **Delete…**. The Delete key on one of the rows does the same.

Resources of different kinds chosen together also have Export and
Delete…. A click alone chooses one row again.

**Conversations as stories.** On one conversation, or on several chosen
rows that are all conversations, the Export menu has **Export › Export as
Ink…**, **Export as Twine…**, **Export as Text…**, and **Export as
CSV…**. Each asks for a folder. It writes each conversation into that
folder as a file of its own, named after its ResRef (`gate.ink`,
`gate.twee`, `gate.txt`, `gate.csv`). It writes the file exactly as the
[Export](06-conversations.md) of the conversation editor writes it. A
conversation that is open in an editor goes as it is there, with the
changes that are not saved yet. If the folder has files of those names,
Moonglow asks about them once, and names each, before it overwrites
them. You choose **Replace N**, **Skip Those** (and write the rest), or
**Cancel**. The log says how many files were written and where. If a
file cannot be written, the log names it and says why, and Moonglow
writes the rest. `mg dialog-export --to` does the same from the
[command line](11-command-line.md).

**Edit Copy…** makes a copy in the module under a ResRef that you give.
Moonglow offers a free ResRef. For a blueprint or an area, Edit Copy…
also asks for a Tag. For a blueprint, the Tag is the original's Tag. For an
area, the Tag is the ResRef, and it follows the ResRef as you type, until
you change the Tag yourself. An area is copied with everything placed in
it, and the copy joins the area list of the module. One Undo takes the
copy away.

**Delete…** (or the Delete key, on the row under the pointer) asks
first. Undo brings back what it deleted.

- An area goes with everything placed in it, and it leaves the area list
  of the module.
- A script goes with its compiled script.
- A NUI window goes with its settings and its two scripts.
- If a script that goes has unsaved text in its editor, the question
  names the script. The text goes as typed, and Undo brings it back as
  typed.
- You cannot delete the area that the start location of the module is
  in. Set the start location in another area first.

Moonglow changes nothing that names what is deleted. Before you answer,
the window says what names it:

- The places that name it: the OnSpawn of a creature, the conversation of
  a door, an object placed from a blueprint, the events of the module.
- Strings in scripts that spell its name.
- For an area, the doors and the triggers of other areas that lead to its
  objects, by a tag that no object of another area has.

**Find References** in that window opens the whole list. If objects are
placed from a blueprint that you delete, the window lists those objects.
It then offers the choice of the palette
([Blueprints](05-blueprints.md#the-right-click-menu)):

- **Delete, Keep Instances** deletes what is chosen, and leaves the
  objects.
- **Delete with N Instances** also removes the objects from every area,
  in the same step. It does not remove the objects in an area that is
  read-only here, nor items that inventories and stores hold.
- **Cancel**.

If several rows are chosen, the window lists them and deletes them as one
step. The start area, and a protected area of a project, stay out of it,
and the window says so. To delete a protected area, delete it alone, and
Moonglow asks you.

A right click on a group (Areas, Scripts, Creatures…) or on one of its
resources offers **New …**. It opens the wizard of the group, or the New
Script or New Conversation window, as the Wizards menu has them.

The raw fields view lists every field of a resource, and you can edit
each field. Some numbers are a row of one of the game's tables. The view
shows such a number with the name of the row beside it, in a list where
you can choose another row by name. These numbers are:

- the music and the ambient sounds of an area;
- the race, classes, feats, and spells of a creature;
- the base item and the properties of an item;
- the subtype, cost table, value, parameter, and parameter value of an
  item property. Each is of the table that the other fields of the
  property name: Ability Bonus, Strength, +2;
- the appearance of an object;
- the type of a trap;
- a loading screen;
- the base items that a store buys or will not buy.

The faction of an object is also shown so, by the factions of the module.
The animation of a conversation line is shown so too, as the Other
Actions page lists them. The skills of a creature and the pages of a
store are named in their lists. The view shows the text of a string of
the talk table beside its number. It does this for the `STRREF` of a
palette too. If the faction of an object is 0 (in a blueprint, or in an
object that an area places), the view marks it as the PC faction, which
is for the players alone. Verify warns of this, but not for a trigger.
From a terminal, `mg gff --names` names these numbers in the same way. It
names a faction with `--module`. `mg find --where` and `mg areas --set`
take the label or the name of a row in place of its number.

**The keyboard in the tree.** A click on a row gives the tree the arrow
keys, wherever the pointer goes after. The tree keeps them until the
pointer is in an area view. There, the arrow keys move the camera
again. (The same click in the palette gives the keys to the palette.) A
thin outline shows which pane has the keys.

- Up and Down go from row to row.
- Page Up and Page Down go by a page: the rows in sight, less one.
- Home and End go to the first row and the last row.
- Right opens a row that opens (a group, an area out to what is placed
  in it, a kind of object there). Then Right goes to the first row in it.
- Left closes a row that is open. If the row is not open, Left goes to
  the row that it is in.
- Enter opens the area, script, conversation, or blueprint of the row. On
  a placed object, it goes to the object in its area view. On a
  group or a kind, it opens or closes it.

While the tree has the keys, you can type a name to go to the row that it
begins. This works wherever the pointer is. The letters that you type in
quick succession go together (`shopt` goes to `ShopThing`). A space can
be among them, as in `beggar's nest: t`. Case and accents do not count. A
pause of a second starts again. One letter, or the same letter again and
again, goes to the next row that begins with it. This is as in Aurora's
tree and in the conversation tree. The letters go by the rows in sight,
as they show:

- the name of a group;
- the name of a resource (the area's own name where areas are listed by
  name, or else its ResRef);
- in an area opened out, the name of a kind;
- in a kind that is open, the name of a placed object (the tag of a
  waypoint).

Meanwhile, the camera keys of the area among the letters (W, A, S, D…)
do not move the camera. When the pointer is back in an area view,
these keys are the camera's again.

F2 renames, and Delete deletes, the resource of the row under the
pointer. If no row is under the pointer, they act on the row the keys are
at. Both ask first, as the menu of the row does. What you type in the
window that asks belongs to that window alone: the name in the Rename
window, Escape, and Enter, which is **Delete** in the question of Delete.
When that window closes, the tree is as it was, and the keys are its own,
at the same row. After a rename, the keys are at the new place of the
renamed row. After resources are deleted, the keys are at the row that
takes their place: the next row in the group, or else the row before, or
else the row of the group.

At a placed object, Delete deletes it as **Delete** in its menu does.
Undo brings it back. The keys then go to the row after it. F2 does
nothing there, because the name and the tag of the object are in its
Properties.

Ctrl+F (**Find**, under Script Editor in **Options › Keyboard**) goes to
the Filter. There, Escape clears what is typed. Escape again goes back
into the rows, where the keys were. Down goes to the first row that the
Filter finds. The search of the palette has the same keys, and Down goes
to its first row. The **Find** fields of the hak editor, the tileset
editor, and the tiles palette have them too. There, Down chooses the
first row of the table, or goes to the first row of the list. The **Find**
of the Appearance Gallery has them too, and its Down goes to its first
picture. The Prefabs list has no search, and its keys come with a click
or with F6. In the rows, Escape hands the keys back. The row that the
keys are at is marked and brought into view.

## The Outliner

While the tab of an area is in front of the middle, the **Outliner** is
under the tabs of the Left Dock. It lists what the area holds: its placed
objects by kind. The kinds are in the order of the Show toggles of the
area view: Creatures, Doors, Encounters, Items, Placeables, Sounds,
Stores, Triggers, Waypoints. Each kind shows how many objects there are,
and an **eye** at its right. In the area that the module starts in, a
**Start Location** row comes before the kinds. The header of the Outliner
names the area. It has **Expand All** and **Collapse All**, which open
and close every kind at once. Their keys (Expand All and Collapse All in
Options › Keyboard) work there while the Outliner has the arrow keys.

**The eyes** are the Show toggles of the area view: one state, two
controls. Click the eye of a kind to hide its objects in the view. The
eye is then struck through, the row of the kind turns gray, and its
toggle on the header of the area goes off. Click the eye again to show
the objects. A toggle on the header changes the eye with it. What is
hidden is hidden in every area view. A hidden object cannot stay
selected.

**The start location** is where players start the module. It has a row
of its own, first, above the kinds, in the area that the module starts
in. No other area has this row. The row stays in sight however long the
kinds opened under it are.

- Click the row to select the start location in the view, as a click on
  its marker there does. Ctrl or Shift with the click leaves the
  selection as it is, as on the marker. The camera stays where it is. Its
  Properties and [Adjust Location](04-areas.md#show) follow as they do
  for the marker.
- Double-click the row, or press Enter at it, to go to the start
  location, as **Go to Start Location** does.
- Its right-click menu has **Go To** and **Adjust Location…**. Adjust
  Location… is not there in an area that another builder holds, where you
  cannot move the start location. The menu of the view also leaves it out
  there.

The eye on the row and **Show Start Location** in the area header
control the marker in every area view. Hiding the marker clears its
selection. Selecting the row shows the marker again. The row is marked while
the view has the start location selected. The arrow keys go through the
row as through the row of a kind. The module tree also lists the start
location, first under its area when the area is opened out. There it has
the same click, double click, and menu. If the tab of the area is closed,
a click opens the tab, with the start location selected. The Filter
leaves the start location out of the module tree, as it lists only the
objects that it finds.

**A kind** opens with a click on its row (or its arrow). It then lists
its objects, each with its name and, gray after the name, its tag. Where
the dock is narrow, Moonglow cuts both short with an ellipsis. Rest the
pointer on a row for what it does. A kind with nothing placed has no
arrow. At first the kinds are closed, except the kind of the object that
is selected. If you select an object in the view, the Outliner opens its
kind and scrolls to its row, which is marked. An area can hold hundreds
of objects of one kind. Only the rows in sight are drawn.

**Selecting from it.** Click the row of an object to select the object
in the view. The camera stays where it is. In Select Tiles, a click on a
row comes back to the objects, as a click on an object in the view does.
Ctrl+click adds a row to the selection or takes it out. Shift+click
selects the rows from the row clicked before to this one, in the order
listed. If you selected an object in the view since then, Shift+click
goes from that object. If you go to or select an object of a kind that is
hidden in the view, from the Outliner or from the module tree, that kind
is shown in every view, as its Show toggle would show it. This is because
you asked to see that object.

Double-click a row to go to the object in the area, which focuses the
camera on it. Click a third time to open its Properties, as Properties in
its menu does. Right-click a row for the menu of a placed object in the
module tree: Go To, Preview, Find in Palette, Go to Destination and Go
to What Leads Here (on doors, triggers, and waypoints, see
[Areas](04-areas.md#selecting-and-arranging-objects)), Adjust Location…,
Copy, Export as Blueprint…, the commands of the plugins, Delete,
Variables…, and Properties. If you right-click one of the selected rows, the menu
acts on all of those selected.

A click on a row gives the Outliner the arrow keys, as in the module
tree:

- Up and Down go from row to row. Page Up and Page Down go by a page
  (the rows in sight, less one), and Home and End go to the ends.
- Right and Left open and close a kind.
- Enter goes to the object: it selects the object and moves the camera
  to it.
- `.` focuses the selection in the area, and does not clear the
  Outliner.
- Letters go to the row whose name begins with them.
- Delete deletes the object at the row, and the objects selected with
  it.
- Escape hands the keys back.

F6 reaches the Outliner after the tab of the Left Dock.

**The seam** between the tabs of the Left Dock and the Outliner is there
to drag, to give either side more room. At first it is 496 points from
the top of the dock. Moonglow keeps where you leave it, also the next
time that Moonglow starts. In a window too short for it, each side keeps
a few rows. When the window is tall again, the seam is back where you
left it. In the shortest windows, the Outliner gives way first. It folds
to its header, which still has Expand All and Collapse All. The panel
over it keeps its Filter and five rows. The rows of the Outliner come
back when there is room. **View › Reset Layout** puts the seam back.

**Folding it.** The chevron at the right end of the header of the
Outliner folds it to that one header bar, at the foot of the Left Dock.
The panel over it (the module tree) then takes the whole height of the
dock. This helps when you browse a long list of areas. Click the chevron
again, and the Outliner comes back at the height that it had. The fold is
one fold for every editor that brings the Outliner: an area, a
conversation, a 2DA, a NUI window, a tileset, a hak, and the Faction
Editor. Moonglow keeps the fold the next time that it starts. **View ›
Reset Layout** unfolds it, and so does the Outliner button on the strip
of the folded dock. While the Outliner is folded:

- The module tree follows the selection in the area again (see [The
  module tree](#the-module-tree)).
- F6 passes over the Outliner.
- If the Outliner had the arrow keys when you folded it, it hands them to
  the panel over it.

In a dock too short for the rows of the Outliner, the chevron is dimmed.
Only a taller window brings the rows back. Where the Outliner is alone in
the Left Dock (for example, a 2DA, tileset, or hak with no module or
Resource Browser open), the end
of its header holds the fold button of the dock instead.

**When it shows.** The Outliner follows the active tab in the middle.
Areas, conversations, 2DAs, NUI windows, tilesets, haks, and the Faction
Editor each have an Outliner. This section describes the area Outliner
unless it says otherwise.

A window under 1500 points folds the dock and the Outliner into a
strip. The Outliner button of the strip brings them back (see [Narrow
and wide windows](#narrow-and-wide-windows)). Beside any other tab (Module
Properties, a script, a blueprint), or beside the tab that says no area
is open, the Left Dock holds the panel of its tab alone, at the whole
height. A tool in a window of its own (with **Open editors: As Floating
Windows**) leaves the Outliner as the area under it has it. The module
tree also keeps the objects of each area, under the row of the area: both
stay.

**Beside a NUI window**, on its Design page in the Editor view, the
Outliner is the window as a tree (see [NUI
Creator](18-nui-creator.md)). Its header names the window. The header
has Expand All, Collapse All, and Outliner Actions, over Find a layer or
ID… and the rows. Its seam is its own. At first the seam is 416 points
from the top of the dock, and Moonglow keeps it apart from the seam of
the area and of the conversation. Meanwhile, the Right Dock holds the
Components of the window, over Properties, over Bindings.
## Tabs and windows

**A document tab** shows these:

- The icon of its kind: an area's, a script's, or a creature's icon, or
  the tool's own icon for Module Properties, the manual, or the panel of
  a plugin.
- Its name.
- A **dot** after the name, where what the tab shows has changes that
  are not saved. This is so for a script that you typed in and did not
  save into the module. It is so for a hak, a 2DA, a tileset, or the talk
  table that you did not save to its file. It is so for an area, a
  conversation, a blueprint, or Module Properties that changed since the
  module was last saved. The dot goes when you save, or when you undo
  back to what was saved. For the resources of the module, the dot goes a
  moment after the change rests. The dot comes at once with a change, but
  Moonglow compares the resource with what was saved only when the
  resource is no longer changing.
- A **close button**. The tab in front of its group always shows it.
  Another tab shows it while the pointer is over the tab. Its room is
  kept, so the name does not move when the button comes.

A screen reader says the name of the tab and, with the dot, "modified".
The title of the window keeps its star for the unsaved changes of the
module. If a group has more tabs than its bar holds, Moonglow cuts their
names short in the same way. Each name keeps about eight letters at
least, and the whole name is in the tooltip of the tab. Past that, the
bar scrolls (with the wheel over it). The tab that comes to the front is
scrolled into sight. Moonglow cuts a name in the middle, so that its
start and its end show and its extension stays whole:
`at_m1q4c_m1q_001.nss` reads `at…01.nss` in a crowded bar.

**Editor groups.** The main pane can hold groups of tabs side by side.
**Split Editor** moves the tab in front to a group of its own at the
right, with half the room, and gives that group the focus. Split Editor
is the button at the right end of the tab bar of the focused group, View
› Split Editor, and Ctrl+\\. With two groups or more, Split Editor moves
the tab into the group beside it: the next group, or for the last group,
the group before. The button is there while the group has more than one
tab. If you drag a tab to a side of a group, Moonglow also makes a group
there. If you drag a tab into the tab bar of another group, Moonglow
moves it there.

The group with the focus has the accent line over its tab in front. The
other groups have a gray line. The docks follow the tab in front of the
group with the focus (an area brings the Palette and Preview), and the
tab keys act in that group. When the last tab of a group closes, the
group goes, and its neighbor takes its room. When every tab is closed,
the main pane says that no area is open. Moonglow keeps the groups with
the open tabs of the module, and they come back as they were. **F6**
gives the arrow keys to the editor area as one pane, which is the tab in
front of the focused group.

**With no area open**, the main pane says so. It shows **Area Wizard…**
and **Go to Start**. Go to Start opens the area that the module starts
in, at the start location. It is grayed in a module with no areas. Open
an area from Areas in the Module panel (double-click), or with [Quick
Open](#quick-open). The panes beside the main pane keep their widths.

### Moving an editor to another monitor

Right-click a tab and choose **Move to Desktop Window**. Drag the new
window by its system title bar to the other monitor. To keep several
tabs together, choose **Move Group to Desktop Window**. In a split
floating window this moves the whole window. You can move an area,
a script, a viewer or another editor. Welcome and No Area Open stay
in the main window.

The editor keeps its changes. Opening the same resource brings its
editor forward. The Module tree, Palette and Outliner stay in the main
window. A NUI design takes its split source along. To move just the
source, use its tab instead.

To watch an area or model animate on one monitor while you edit on
the other, turn on **Keep animating behind other windows** in
[Options › Area](10-options.md#area).

- **Dock Back** on a desktop tab's menu returns the window to Moonglow.
  If its original group is gone, look for the tabs in the main pane.
- **View › Bring All Editors Back** returns all desktop windows. Use
  this if you disconnect a monitor. **View › Reset Layout** also
  returns the editors.
- Closing the desktop window closes its editors. Answer any questions
  about unsaved work as you would when closing their tabs.

Moving an editor to the desktop leaves the **Open editors** setting
alone. When you reopen the module, the editors Moonglow remembers
open inside its main window. **Move to New Window** and dragging a
tab still arrange editors inside Moonglow.

### Where editors open

Areas always open as tabs in the main pane. Everything else opens as
**Options › General › Open editors** says. Everything else is: blueprint
and object editors, scripts, conversations, Module Properties, the
Faction and Journal Editors, a resource opened read-only, this manual,
Options, and the panel of a plugin. The option has two values:

- **As Tabs**: a tab of the focused editor group, which is the group
  that you clicked last. A new installation starts with this value.
- **As Floating Windows**: a window of its own over the area, with a
  size for what it shows, so the area view stays where it is.

The view of a model opens in a window of its own with either value. This
is so for the Pop Out of a blueprint, the Preview of the palette, and the
model of a tile. You can then look at it beside the editor it came from.
(Tile Properties is not a window. It is the lower section of the Right
Dock while Select Tiles is on: [Areas](04-areas.md#tile-properties).) The
palettes are not a tab. They are the panel of the Right Dock.

**A kind that you move opens where you last put one.** Drag a window by
its tab into the main pane (beside the tabs of the areas). The next
window of that kind (the next script, the next conversation, the Faction
Editor again) then opens there as a tab, not as a window over the area.
If you drop the window on a side of the main pane, it becomes a pane of
its own, split off the left, right, top, or bottom. The next window of
that kind then opens in a pane split off that side again, as large as
the pane was. If you move one to the side of the group of the areas, the
next opens in the group there. Drag a tab out, or choose **Move to New
Window** on its menu, to float it. The next of its kind then opens as a
window again.

This is so in either mode. Moonglow keeps it between runs, until **View ›
Reset Layout** forgets the place of every kind. With editors as tabs, a
tab that you move out to a window is kept as "goes to a window". A tab
that moves among the groups is kept only when you moved it (you dragged
it, or Split Editor moved it). It is not kept when the groups around it
changed. With editors as windows, a window is where one opens anyway, so
Moonglow does not keep it.

**Scripts gather in one window.** If you open a script while the window
of another script is open, the script becomes a tab of that window, not
one more window. This is **Options › Script Editor › Open scripts as
tabs of one window**, which is on by default. If it is off, each script
has a window of its own.

**A module opens again with its tabs.** These are the tabs that were open
when you closed the module: the areas, scripts, blueprints,
conversations, side editors, and tools. They open in the same panes and
windows, split as they were, where you moved them. The tab that was in
front of each pane is in front again. Each view is as you left it:

- the camera of an area;
- the scroll, cursor, and bookmarks of a script;
- the selected line, bookmarks, and folded branches of a conversation;
- the line of the talk table;
- the page of a Properties window.

This is set in Options › General; see [Modules](03-modules.md).

### Floating windows

A window opens as large as the last window of its kind was when you left
it. If you resize the window of a conversation, the next conversation
opens at that size. Each kind of editor has its own size, and so does
each type of blueprint. For example, the Properties of a waypoint open at
the size the last waypoint's Properties had, not at the size of an
encounter's. Moonglow also keeps a size that you drag at an edge or a
corner. A window never opens larger than the window of Moonglow.

A window has a border, rounded corners, and a shadow under it. A **bar**
goes across its top. The bar has these:

- At its left, the **Collapse** arrow. It folds the window to its bar.
  **Expand**, the same arrow, opens the window again.
- The tabs of the window.
- At its right, **Minimize**, **Maximize**, and **Close Window**.

Tab reaches these from left to right: the arrow, the tabs, and then
Close Window. Close Window closes the window and its tabs, as closing
each tab would. A tab that asks before it closes asks.
**Closing a window cancels its changes (as Aurora)** in Options ›
General decides whether its changes are kept.

A window split in panes has a bar on each pane. On that bar, Close is
**Close Pane**, which closes the tabs of that pane. Shift changes
nothing on these buttons. The right-click menu of Close offers to close
the whole window. The tabs never run under Minimize, Maximize, and
Close. In a narrow window, the tabs are cut short, and then they scroll
with the wheel. A window is never narrower than 235 points, the room for
its buttons and one tab.

You drag the window by its bar (its tabs and the bar beside them), and
only by its bar. A drag on a part of the window that is not a control
does not move it. Options › General › **Move windows by dragging
anywhere in them** changes that. The **grip** in the bottom right corner
shows where to drag to resize the window. Any edge or corner also
resizes it. The grip is lit where a drag takes it.

**Double-click the tab of a window** (or the bar beside it) to maximize
the window over the whole window of Moonglow, under the Top Bar.
Double-click again to put it back. **Maximize** and **Restore** are also
on the right-click menu of the tab. The button at the right of the bar
of the window, before Close Window, also does this. It shows which it
does: a maximize icon, or a restore icon while the window is maximized.
**Ctrl+Shift+M** (Maximize Window in Options › Keyboard) does this for
the window of the tab in front. Where there is no such window, the
command is grayed, with "No floating editor window is open". Any window
does this, also a window of a tab that you dragged out of a pane (also
Module Properties from the main pane). A maximized window stays over the
whole window of Moonglow when that window is resized. A tab docked in the
main window has no Maximize on its menu, and a double click on it
maximizes nothing.

**Minimize** is the dash before Maximize. It is also on the right-click
menus of the bar and of the tab. It takes a window out of the way. The
window is hidden, and its tabs and what they hold are kept as they were.
The Status Bar shows a **chip** for it (see [The Status
Bar](#the-status-bar)). A click on the chip puts the window back where it
was, at its size, in front, and with the keys. These also put it back:

- opening anything whose tab is in the window (from the module tree,
  Quick Open, Go to Definition…);
- opening a script while the window of the scripts is minimized. The
  script joins the window, and the window comes back.

The right-click menu of the chip has **Restore** and **Close Window**.
Close Window closes the tabs of the window, as its Close does. If a tab
asks first, the window comes back while it asks. A window that you left
minimized stays minimized when the module opens again. **View › Reset
Layout** brings every minimized window back. **Collapse** is the other
way to make room: it folds the window to its bar where the window
stands.

The panes of a window keep their sizes by kind. Moonglow keeps, for each
kind of editor, the width that you drag the right pane to (the
Properties of an area, the Reference of a script). It also keeps the
height that you drag the bottom pane to (the Compiler, Help, Bookmarks,
and Search Results of a script). The next window of that kind opens with
those sizes, also after a restart.

### Dialogs

A dialog is a question, a picker such as Select Portrait, or a wizard. A
dialog opens in the middle of the main window, whichever docks are open.
It is never taller or wider than the main window. In a short window, its
body scrolls, so its title row and every button stay in reach. A dialog
in the middle of a short window can cover what is behind it, also the
title of the Welcome page.

The **title row** of a dialog goes across its top, with the title at the
left. Drag the row to move the dialog. A drag on the rest of the dialog,
where there is no control, moves nothing.

- A dialog that Escape closes (Build Module, Rename, About) has a
  **Close** at the right of the row. When you go through the dialog with
  Tab, this Close comes after the dialog's own buttons.
- The pickers Select Portrait and Select Texture also have this Close.
  Their Close is their Cancel.
- A dialog that only its own buttons answer (a question, a wizard) has
  no Close.
- A dialog that folds has the arrow at the left of the row. Most dialogs
  that Escape closes fold. **Collapse** folds the dialog to its row, and
  **Expand** shows it again as it was.
- The window of a job (the progress of a running command, the question
  of a plugin) has the same row, with no Close. Its Cancel answers it.

**Every dialog has a footer** at its foot, under a rule. At the left of
the footer is a note, a count, or the check box of one setting. Examples
are **Don't ask when nothing else names them** in Delete from Module,
**Always do this** in Open Directory as a Module, and **Don't ask again**
in Close Moonglow?. At the right of the footer are its buttons. The main
action comes first, in the accent fill. In a wizard, **< Back** comes
before it. Then come the other actions. Last comes **Cancel**, or the
button that leaves without acting (**Done**, **Later**, **Close**). A dialog that Escape closes by the Close of its title row (Publish to NWSync) does not have a second Close in its footer.

**Enter** presses the main action whenever the action is enabled. This
is also so while a text field of one line has the keys. Enter does not
press it while it is disabled. **Escape** is Cancel, or it closes the
dialog. The message of a plugin, whose only button is OK, closes by
either key.

**Enter is not taken** by a main action that grants trust, overrides a
protection, overwrites, or quits. These actions are:

- Close Moonglow? (**Close Moonglow**);
- Protected Area (**Change It Anyway**);
- Areas Not Yours and Before Saving (**Save Anyway**);
- Files Already in the Hak (**Replace N**);
- This Project Comes with Plugins (**Allow All**);
- the Remove and Replace of a plugin;
- Run a Project Command? (**Allow and Run**);
- a question of a plugin that asks yes or no (**Yes**);
- Changed Outside Moonglow (**Keep Moonglow's**).

Click the action, or reach it with Tab and press Enter or Space.

**The keys go to the window in front.** If the window of a long work or
a question of a plugin is over a dialog, Enter and Escape belong to that
window. A picker that you open from a dialog takes the keys before the
dialog under it. In a dialog whose body scrolls (in a short window), Tab
brings the control that it moves to into sight. The body has 12 points
of padding. Only the window of a long work, the question of a plugin, the
talk-table question, and Before Saving dim what is behind them.

### Escape

**Escape** closes the window in front:

- A dialog, as its Cancel or its close button does. A picker that you
  opened from a Properties window closes alone, and the Properties window
  stays.
- Then a window with **OK** and **Cancel** (a Properties window,
  Options), as its **Cancel** does, as in Aurora. What you changed in it
  is set back.
- The window of a model, while the pointer is over it.

**A docked tab with OK and Cancel** is canceled by Escape in the same
way, in either mode, while it is in front of its group. Such tabs are
Module Properties (which the module opens docked), a Properties tab, and
Options as a tab.

**The keyboard decides first.** Escape goes where the keyboard is: the
field that has the keys (because you clicked it or reached it with Tab).
If no field has the keys, Escape goes where you last clicked, whatever
the pointer is over. A window there keeps Escape. For example, the
window of a floating script that has the keys takes Escape for itself,
and no docked tab under the pointer is canceled. A docked tab with OK and
Cancel there is canceled, not the tab that the pointer is on. The tab
under the pointer takes Escape only when the keyboard is in nothing that
takes Escape. That is so when your last click was on a dock, a bar, or a
tab without OK and Cancel, and no field has the keys.

When Escape sets changes back, it says so in the log. The Status Bar
shows that line while the log is closed: "Escape canceled Module
Properties: its changes are set back. Edit › Undo brings them back." One
**Edit › Undo** brings back what a Properties tab or window set back
(also Module and Area Properties). What Options had not applied is
dropped. Escape says nothing where nothing was changed.

Escape goes first to what is open over it or has it:

- an open menu or list;
- Quick Open;
- a dialog;
- a window in front with OK and Cancel, where the keyboard is not in the
  tab;
- a search or filter field (the Filter of the module tree, the Find of
  an inventory).

Nothing happens while a mouse button is held (a drag). Escape does not
close a tab without OK and Cancel (a script, a conversation, a side
editor, the docked view of a model).

In a text or number field too, Escape is at once the Cancel of the
window or the tab, as in Aurora. What you typed there is set back with
the rest. To keep what you typed and leave the field, click elsewhere,
or press Tab in a field of one line. In a search field of a Properties
window or tab (the Find of an inventory or of a list), Escape clears
what is typed and then leaves the field. The next Escape is the
window's. In a search field of a dialog, Escape clears what is typed,
and the next Escape closes the dialog (or the list). Such fields are the
name in Open Script, the Find of a wizard, Open 2DA, the Area chooser,
the Command Palette, and the Filter of a long dropdown. If you have
something in hand in the area (a blueprint to place, a paste, a terrain
brush) and the pointer is over the area, Escape lets go of it and leaves
the window open.

### Closing tabs

Right-click a tab for its menu. For an area, a script, a conversation,
or a blueprint of the module, the menu has **Rename…**. Rename… renames
the resource everywhere that the module names it (an area with its
instances and its entry in the area list of the module), and its tab with
it. The menu also has **Move to New Window**, which moves the tab to a
window of its own. Its last commands are **Close**, **Close Others**,
**Close Tabs to the Right**, and **Close All**. These act on the tabs of
its group or window.

You can close a window with **OK** and **Cancel** by the close button of
its tab, by Close, Close Others, Close Tabs to the Right, or Close All,
or by Ctrl+W. It then keeps what you changed in it, as OK does. With
**Closing a window cancels its changes (as Aurora)** on in Options ›
General, it does what its Cancel does instead.

**The tab keys** work on the editor group with the focus, or on a window
with the focus that has more than one tab:

- Ctrl+W (or Ctrl+F4) closes the tab in front. File › Close, which
  closes the module, has no key until you give it one in the Options. In
  Aurora, its key is Ctrl+F4.
- Ctrl+Tab and Ctrl+Shift+Tab go round the tabs. Options › General has
  **Ctrl+Tab goes to the tab used last**. With it on, the keys go in the
  order that the tabs were last used, for as long as Ctrl is held. One
  press goes back to the tab before, and one press again returns.
- Ctrl and a digit goes to a tab by its number (see [Keyboard
  shortcuts](#keyboard-shortcuts)).
- Ctrl+Shift+T opens again the tab that was closed last. Moonglow keeps
  the last twenty. It passes over a tab whose area or script is gone from
  the module.

A middle click on a tab closes it.

Some tabs ask first, as their close button does, and as the module
asks: **Save**, **Don't Save**, or **Cancel**. These are a hak, a 2DA, a
tileset, or a script with unsaved changes, and the talk table with lines
changed in its own editor (also while it shows `dialog.tlk`). If you
close several tabs at once (Close All), Moonglow asks about each in turn.
Cancel keeps that tab and the rest open.

These also ask in the same way: closing the window of Moonglow, File ›
Exit, File › Close, and opening another module. They ask about each hak,
2DA, or tileset with unsaved changes, by its name, in turn. If the module
also has unsaved changes, they ask after the module's own question. The
**Don't Save** of the module's question drops only the module's changes.
Then they go on. **Cancel** at any of the questions closes nothing.

If a save fails, Moonglow says why in the question and under the editor
(also under the editor of the talk table). The editor stays open. Correct the
cause, for example a file added to a hak that is since gone from the
disk, and **Save** again. Or choose **Don't Save**, or take the change
back with Undo. The module's own question does the same. If its **Save**
fails (a place that Moonglow cannot write to), it asks again and says
why. A hak, 2DA, or tileset that is open when another module opens stays
open.

Closing a tab or a window never loses work. Every change is part of the
module (and you can undo it) the moment that you make it. **Save** writes
the module.

### The module tree follows the tab

**The module tree follows the tab chosen.** A tab can be chosen in three
ways: you click it, you reach it by the keys (Ctrl+Tab, Ctrl+Page Down,
Ctrl and a digit), or you open it (from the tree, the Edit of a script
field, Find References…). The tree then marks the row of the tab's
resource as the row in hand. It opens the group of the row and brings the
row into view. This is so for an area, a script, a conversation, a
blueprint, a NUI window, the journal, or the factions. For the Properties
of a placed object, the row is its area. Module Properties marks its row
at the top. A tab of several resources (the Properties of several
blueprints or areas) chooses each of them, as Ctrl and a click would, and
brings the first into view. The keys stay with the tab. A row that is in
view stays where it is. A row out of sight comes to the middle of the
pane, with the rows after it in sight too.

A tab that comes to the front because the tab before it was closed was
not chosen. This can be an area, or a Properties window opened from the
tree. The tree then stays where it is. The row in hand stays marked
while a tab of its resource is open. When its last tab closes, the row
is no longer marked. The first click in a tab that the tree has gone to already (a tab just opened) does not choose the tab either.
Rows that you chose in the tree since then, such as several to delete
or export together, stay chosen. If you choose a tab whose row the Filter hides, while the
Filter has something typed, the tree lists the row under the Filter all
the same. The Filter stays as it is. This lasts until what is typed
changes.

If **Show the tab chosen in the module tree** in Options › General is
not checked, the tree stays where it is, and only the area in front is
marked. This is as in Aurora, whose other editors are dialogs, and whose
tree marks the area in front alone. **Show in Module Tree** on the menu
of the tab goes to its row, whatever the option says. It also opens an
area out to what is placed in it.

An object selected in the area view (or in the
[Outliner](#the-outliner)) is marked in the tree. The Outliner shows
while the tab of an area is in front and the Left Dock is unfolded. Then
the Outliner follows the selection, and the tree stays where you left it.
The tree does not open the area out, and does not scroll to the row of
the object. What counts is the dock as it is drawn:

- If a narrow window folded the dock, neither shows, and the tree does
  not move. It does not catch up when the dock comes back.
- If you unfolded the dock there by hand (see [Narrow and wide
  windows](#narrow-and-wide-windows)), the Outliner shows and the tree
  stays still. This is so even where you had folded the dock yourself.

Without the Outliner, the tree follows the selection. This is so when
another tab is in front, such as a script or Module Properties. It is
also so when the Outliner is folded to its header by its chevron (see
[The Outliner](#the-outliner)). The tree follows from the next object
that you select. Folding the Outliner does not move the tree.

- If the area is opened out in the tree (the arrow beside its row), the
  kind of the object opens, and its row is brought into view. A row that
  is in view stays where it is. A row out of sight comes to the middle.
- If the area is closed in the tree, the tree opens it out to the
  object, as in Aurora.
- If **Show the object selected in an area in the module tree** in
  Options › General is not checked, the area stays closed. The tree then
  goes to an object only where its area is opened out already.

What you do in the tree itself (a click, its keys, Go To) moves it
either way.

### Undo and redo

**Undo and redo** cover every change, in every editor, without limit: a
field that you type into, an object that you move, a tile that you
paint, a script that you compile.

The editors of files of their own (a hak, a 2DA, a tileset, the talk
table) keep their own steps. Their keys for Undo and Redo are Ctrl+Z,
Ctrl+Y, and Ctrl+Shift+Z, or the keys set in Options › Keyboard. These
keys act on that editor while the pointer is over it. In a 2DA, they also
act on the editor while the keys are in its grid. There, they never take
back the last change of the module.

Edit › Undo and Redo, and the Undo and Redo of the Top Bar, act on the
editor you are working in. That is the editor the pointer went from
straight to them. If there is none, it is the editor where you last
clicked or typed. Its tab is in front, docked or in a window of its own.
After a click in the module tree, an area, the log, or the Status Bar,
they act on the module again, whatever editor's tab is in front. If the
pointer passes over a view on the way to the Top Bar, you are not working
in that view.

With the pointer on the Top Bar, Ctrl+Z does what its Undo and Edit ›
Undo say. Elsewhere, Ctrl+Z follows the pointer. So over the module
tree, it acts on the module, even while the Undo of the Top Bar still
acts on the editor where you last clicked. For example, you clicked its
Find field and did not type in it.

Undo and Redo name the step where the editor names its steps: "Undo Add
files" in a hak's editor, "Undo Empty 1 cell" in a 2DA's. The editors of
a tileset and of the talk table say plain Undo. If an editor has nothing
of its own to take back, Undo and Redo are grayed. They do not act on
the module.

A text field in one of these editors (its Find field) takes back its own
typing after you type in it. If you clicked into it and did not type in
it, it has nothing of its own, and Undo is the editor's. In the same way,
a field elsewhere leaves Undo to the module.

The editor of a script keeps its own steps of its text. While it has the
keyboard, these are all the script's: Ctrl+Z and Ctrl+Y, the keys set in
Options › Keyboard, Edit › Undo and Redo, and the Undo and Redo of the
Top Bar (see [Scripts](07-scripts.md)).

### Colors

The swatch of a color opens a picker. Examples are the lighting of an
area, a light, a NUI color, and the colors of the Options. The copy
button of the picker copies the values of the color (`158, 151, 211`).
**Paste Color** under it takes a color from the clipboard. **Ctrl+V**
does the same while the picker is open or the pointer is on the swatch.
It takes these forms: `158, 151, 211`, `#9e97d3`, `rgb(158, 151, 211)`,
or values from 0 to 1. Beside Paste Color, the hex code of the color
(`#9e97d3`) follows the picker as you drag it. Type or paste a color
there, and the picker takes it. The right-click menu of the swatch also
has **Copy Color** and **Paste Color**.

## The palette

The **Palette** panel of the Right Dock is Aurora's palette. You choose
three things:

- A blueprint type, in the row of icons at its top. Where the dock is
  narrower than the icons, they are in two rows. Where the panel is under
  300 points wide, as in a window under 1400, they are a dropdown
  of their names.
- **Standard** (the game's blueprints) or **Custom** (the module's).
- A blueprint from the categories.

Click in an area to place the chosen blueprint (see
[Areas](04-areas.md)). On its **Tiles** type, the palette shows the
brushes of the tileset instead. The **Terrain** tool of the area view
shows this type. While **Paint** of the area view is on, a **Brush**
section under the list of placeables names the blueprints that the brush
paints with. Each has a row with **×**, which takes it out of the brush.

The last three items of the row of types are these:

- **Prefabs**.
- **Lights**: the game's invisible lights. You choose one, and Moonglow
  puts it where you click in an area.
- **Start Location**: where the character of a player enters the module.
  When it is chosen, a click in an area puts it there.

The **Preview** tab beside the palette shows the chosen blueprint. It is
Aurora's Preview window. It shows the name, tag, resref, comments, and a
few fields of the blueprint's type. It shows the inventory icon of an
item and the stock of a store by page. It shows creatures, doors, items,
and placeables in 3D under their fields, with the header row of the
model viewer (and its info line over that row). Beside the own editor of
a blueprint, the Preview is that editor's, of its own model ([The
docks](#the-docks), [Blueprints](05-blueprints.md)). Tools › Preview then
brings that Preview.

Moonglow draws a 3D view once a frame. The same blueprint or model can be
in a tab already: the tab of its model, its editor floating in a window
with its own Preview, or the model open read-only. Then the tab draws it,
and the Preview shows that same picture, fitted, under the line "The same
picture as the other preview of this model." Both read the blueprint as
its editor has it, with unsaved edits too, so they are always the same
picture. A drag or the wheel over either turns, moves, and zooms the one
camera. The animation, Play, and Lights are in the header row of the
tab.

Moonglow draws the Preview only while its tab is in front. Behind the tab
of the palette, it reads and draws nothing. When it is in front, it shows
whatever is chosen in the palette at that moment. Choosing a blueprint
does not change the tab. While a blueprint stays chosen, its preview
keeps its camera, the animation chosen, Pause or Play, and its Lights
switch. It keeps them behind the tab of the palette or beside another
tab, however long. When you choose another blueprint, they start again.
Escape with the pointer over the Preview (or the palette) leaves a
blueprint in hand to place. Only over the area does Escape let go of it.

**Tools › Preview** brings the Preview to the front, with the dock,
beside any tab. The Preview button of the strip, when the dock is folded,
does the same. After a click in the palette, the arrow keys move through
its rows and open and close its categories (see
[Blueprints](05-blueprints.md)). Tools › Options › General › **Hide
empty categories in the palettes** leaves out the categories with no
blueprint in them ([Options](10-options.md#module-tree-and-palettes)).

**The galleries.** **List** and **Gallery** are the two view buttons
over the list of the palette. They show its blueprints as names, or as
pictures to choose by eye ([Blueprints](05-blueprints.md#palettes)). The
tiles palette has the same switch, and shows its terrains and features as
pictures ([Areas](04-areas.md#painting-terrain)). **Tools › Appearance
Gallery** (or **All Appearances…** under **More** of the placeables
palette) opens as any editor does. It opens as a document tab in the
middle, or as a window of its own, as Open editors says (see [Tabs and
windows](#tabs-and-windows)). It shows every placeable, creature, and
door appearance as a picture. The appearance that you click shows in the
Preview and Appearance panels of the Right Dock beside it
([Blueprints](05-blueprints.md#palettes)).

## The resource browser

The **Resources** tab of the Left Dock lists every resource that the game
sees in its load order (the game's files, haks, override, the module). It
shows the layer that each resource comes from. **Tools › Resource
Browser** shows it: the dock unfolds on that tab. With no module open,
the Left Dock has the Resources tab alone. Click **Module** to go back to
the module tree. While Moonglow runs, the dock shows the tab that you
chose last.

At the top of the panel are these:

- **Type**: a type-ahead filter that you can fill in, with check boxes to
  select one or several resource types, **Clear All**, and **Select
  Matching**.
- The **Name** field.
- **Overridden copies**.

Under them is how many resources are listed, of how many ("12 of 113538
resources", and the overridden copies listed). Each row has the icon of
its kind, its name, and at the right the layer that it comes from. Where
the dock is too narrow for both, the name comes first. Moonglow cuts the
layer short with an ellipsis to the room that the name leaves it. Where
only a few letters of the layer would fit, Moonglow leaves it out. A name
longer than the row is cut in its middle, so its start and its end are
in sight (`act_q2dji…stone.nss`). This is because names that begin in
the same way differ at their ends. If you rest the pointer on the row,
it shows both whole ("portraits.2da from hak:low, overridden by
hak:top"). Drag the edge of the dock to make it wider.

A file linked into `override` or `development` (a symbolic link) is read
as the game reads it, as a file copied there. Moonglow does not follow a
link to a folder.

Double-click a resource (or press Enter on it) to view it read-only, in a
tab or a window of the editor area. It shows GFF files as a field tree,
and it shows 2DA tables, scripts, and other text. It shows pictures and
sounds as the Preview of the hak editor shows them. Models, and blueprints
with **Preview**, show in the model viewer. You can also copy the
resource into the module, or save it to a file (**Save As…**, also on its
right-click menu in the list). A compiled model shows as the text that it
compiles from, and **Save as Text…** saves it as that text. **Open in
Moonglow Viewer** on the right-click menu shows a model, a walkmesh, a
texture, or a blueprint in Moonglow Viewer (see [Open in Moonglow
Viewer](#open-in-moonglow-viewer)). The right-click menu of a row starts
with **Edit** for a resource of the module that opens in its editor. For
everything else, it starts with **View**.

To export just the models or other files you want, click the first
row. Ctrl+click (Command+click on macOS) adds or removes a row.
Shift+click selects a range in the order shown. Right-click one of the
selected rows and choose **Export Selected as Files…**. The menu shows
how many files you selected. **Save As…** still saves just the row you
right-clicked. Changing the name or type filter, toggling **Overridden
copies**, or refreshing the list clears the selection.

The tab bar of the panel has two buttons:

- **Export N as Files…** (an arrow out of a tray) writes all the listed
  resources into a folder, even if you selected only some of them.
  The count includes the overridden copies shown. The game's own
  `dialog.tlk` is excluded from both exports. Use the Talk Table tab
  to export it. The button works when a type or part of a name narrows
  the list. Its tooltip says how many: "Write the 627 listed resources
  into a folder as files". With the whole load order listed, the tooltip
  says to narrow the list first.
- **Refresh** reads the load order again.

Both export commands write the files as they are. With **Models as
text** checked, compiled models go out as the text that they compile
from. Models as text is under
Overridden copies, and it shows when models are listed. If the folder has
some of the files already, Moonglow asks first (**Replace N**, **Skip
Those**, or **Cancel**). Moonglow writes the files while a window shows
how far it is, with **Cancel**.

The header of the read-only tab says where the resource is from. It shows
a lock and "Read-only: from the game's data", "from low.hak", "from the
override folder", or "from the module". Where the tab is narrow, it shows
only the lock, with the words in its tooltip. The header also says the
kind ("UTC file"). At its right end are **Copy to Module** and **Save
As…**. Copy to Module is one Undo step on the module. It is off where no
module is open or where the module has its own copy, and its tooltip says
why. For a 2DA, the header adds **Edit…** (or **Edit in name.hak**). A
module kept as files (a folder or a nasher project) cannot hold a
resource whose kind has no file extension. Copy to Module is off on such
a resource there, and its tooltip says so. You cannot change anything in
the tab.

A GFF file shows its fields in three columns: name, type, and value.
Beside a number is its meaning, as `mg gff --names` gives it: the label
of a 2DA row (Appearance_Type 31 Chicken, the name of a feat), or the
text of a StrRef. Where the row or the string is missing, it says "(no
row 65000 in appearance.2da)" or "(no string 16000000)". A value that
means none has nothing beside it, as `mg gff --names` prints nothing.
Such values are no StrRef, a Race of 255, and a row whose label is blank.
A string of the talk table of the module shows its text where the module
names a talk table that Moonglow has read. Otherwise it says "(string 5
of the module's talk table, not read here)". Lists and structs fold with
a click on the row. Their counts are quieter than the values. The tab
keeps the folds while it is open. Moonglow draws only the rows in sight,
so a GFF of fifty thousand fields scrolls as one of fifty.

A picture (a TGA, a DDS, or a PLT in the first color of each layer) and a
sound (a WAV or a BMU) are shown with the viewers of the Preview of the
hak editor. At first the picture is fitted to the tab, but it is never
enlarged. Its size is under it ("512 by 512 pixels"). While Moonglow
reads a large picture, it says "Reading the picture…", and the window
goes on meanwhile.

- The wheel over a picture zooms it about the pointer: the pixel under
  the pointer stays under it. The zoom goes from the fit up to 16 times
  its size. Above actual size, its pixels stay sharp. While it is zoomed,
  its percent shows at the corner.
- A drag pans a picture larger than the tab. You cannot drag it out of
  the tab.
- A double click goes from the fit to actual pixels, centered on the
  point you clicked. A small picture, already shown at actual size, goes
  to four times. From any zoom, a double click goes back to the fit.
- With the pointer over it, **+** and **-** zoom and **0** fits it
  again.

A picture that is shown while the room is resized stays fitted. The
Preview of the hak editor zooms its picture in the same way.

A sound shows with **Play** and **Stop** and its size. A WAVE under
`.bmu` is marked as one that the game does not play. One sound plays at a
time: another Play anywhere takes over. The sound stops when you close
its tab or put it behind another tab. A model opened read-only (the copy
of a layer) is drawn in the model viewer, paused until you press its
Play. **Show Bytes** in the More of the header (**Show as Text** for a
model) shows the first bytes in hexadecimal (the text, for a model) in
place of the viewer. Choose it again to show the viewer. A kind with no
viewer shows only its first bytes.

A text shown read-only has **Find**. Such a text is a script such as
`nwscript.nss`, any other text, the text of a model, or the first bytes.
**Ctrl+F** (or Find in the Command Palette) opens a bar over it. The bar
has the words of the script editor: **Find What**, **Match Case**, and
**Match Whole Word Only**. It also has its keys:

- **F3** or **Enter** goes to the next match.
- **Shift+F3** or **Shift+Enter** goes to the previous match. The arrows
  beside the field do the same.
- These go round from the last match to the first.

Every match is highlighted. The chosen match is brought into sight, and
the bar counts the matches ("3 of 120 matches"). Moonglow looks through
a long text a slice in each frame ("40 found so far" meanwhile), so the
window never stops. Escape (or Close on the bar) closes the bar and gives
the keys back to the text.

The keys belong to the text while its tab is in front and no list has
them. The Ctrl+F of the module tree goes to its Filter, so click in the
text first. With Floating Windows, the text where you last clicked takes
the keys, wherever the pointer rests. Until you click in one, a window
that just opened takes them while the pointer is over its text.

Drag over the lines in sight to choose some of them, or press **Ctrl+A**
for the whole text. **Ctrl+C** copies it. The right-click menu of the
text (Shift+F10 from the keyboard) has **Cut**, **Copy**, **Paste**, and
**Select All**, as text fields have. Cut and Paste are grayed. Copy is
there when lines are chosen, and a right click on them keeps them chosen.
Then the menu has **Find…**. Escape closes the menu, not the Find bar.

Right-click a row for its menu. If the row has the
keyboard, Shift+F10 opens it too.

- **Copy Value** copies the value itself, not as the column shows it: a
  string without its quotes and with its line breaks, a resource name, a
  number, or the bytes of a void as hexadecimal.
- For a localized string, the item says what it copies: **Copy English
  Text**, or **Copy StrRef** where the string has no text of its own.
- Where a localized string has more than one language, **Copy All
  Languages** copies each language on a line of its own ("English: Hen").
- **Copy Meaning** copies what is beside the number, where it has a
  meaning.
- **Copy Name** copies the name of the field.

If you open the menu from the keyboard, its first item has the keyboard.
Tab moves on, Enter copies, and Escape closes the menu and gives the
keyboard back to the row. **Ctrl+C** on a row that has the keyboard
copies its value, as Copy Value does.

The right end of the Status Bar says the resource, its layer, and its
size ("nw_chicken.utc from key:nwn_base, 3078 bytes"). It does this for
the read-only tab in front. It also does this for a read-only tab that
floats in a window of its own, when the pointer is over that window or
you clicked it last. Where the tab is narrow and its header shows only
the lock, the tooltip of the lock says the same. While you use the
Resources panel, the count of the panel comes first ("633 of 119065
resources, 8 overridden copies").

Several layers can have a resource: a portraits.2da in two haks, or a
texture in a hak and in the game's files. The list shows such a resource
once, for the copy that the game reads. Under it, indented and dimmed, is
each copy that this copy overrides: "hak:low, overridden by hak:top". You
can do these things with an overridden copy:

- **View** it as its layer has it. A 2DA shows from that copy
  down, with the layers below it.
- Copy it into the module.
- Save it (**Save As…**, also on its right-click menu).
- See a model or a blueprint of it in the 3D viewer (**Preview** on its
  right-click menu). The viewer draws that copy with the rest of the load
  order as the game reads it. The viewer leaves out its Export Files…
  there, because what it gathers is the game's.
- For a table in one of your own haks, **Edit in name.hak** opens it
  there.

With **Overridden copies** unchecked, the list shows only the copy that
the game reads. **Export N as Files…** writes the copies that the game
reads into the folder that you choose. Each listed overridden copy goes
into its layer's subfolder (`hak_low/portraits.2da`). **Export Selected
as Files…** uses the same folders for the copies you select. If two
files would have the same path, even with different capitalization,
Moonglow stops before writing any files. Export those copies separately
into different folders. On the command line, `mg which NAME.EXT
--module MODULE` lists the copies in load order.

The **Name** field has the keys of the side panes:

- With the pointer over the panel, Ctrl+F goes to the field.
- Escape clears what is typed, and Escape again leaves the field.
- Down goes into the list. There, Up and Down (and Page Up, Page Down,
  Home, End) choose a row, and Enter opens it.

A click on a row also gives the list the keys. **F6** steps to the list
and on from it. If you choose the Module or Resources tab, the keys go
from the one list to the other. The **Find** fields of the hak editor,
the tileset editor, the 2DA editor, and the Appearance Gallery take
Ctrl+F and Escape in the same way, with the pointer over them. Ctrl+F is
**Find** in **Options › Keyboard** (under Script Editor). The keys that
you give it there go to every search field. This includes the fields of
the wizards, Open Script, Open 2DA, and the Area chooser, with the
pointer over their window. It does not include the side lists of the
script editor, where the keys are the Find of the script.

Every search field finds a row that has every word you typed, in any
order, in any one of the fields of the row. Which fields those are
differs by list:

| List | Looks in |
|---|---|
| The module tree | The name and the ResRef of a resource. The name and the tag of a placed object. |
| The palettes, the item picker | The name, ResRef, and tag. If nothing has every word, the palettes show close matches: the letters in order. |
| Find Instance | The tag and the blueprint. Each field has its own words. |
| The resource browser, the hak editor, Transfer | The ResRef or the file name. |
| The tileset editor | The model and its terrains. |
| A 2DA | Every cell, and the value of a cell by its name. |
| The Area chooser | The ResRef and the name (not the tag). |

Down leaves the field for its list where the list has keys of its own:
the module tree, the palettes, and the resource browser. In Open Script
and Quick Open, Up and Down choose while you type. Elsewhere, Down belongs
to the field.

A 2DA shows the copy that the game reads, read-only. Its StrRef columns
(Name, Description, StrRef, and the like) show as their text. **StrRefs
as numbers** shows the numbers. The view is the grid of the 2DA editor,
with the editing left out:

- Its rows scroll with scroll bars at the right and at the bottom. The
  names of the columns stay at the top, and the numbers of the rows stay
  at the left.
- A click selects a cell, and the whole value of the cell shows over the
  grid.
- The arrow keys, Tab, Page Up and Page Down, Home, and End move. With
  Shift held, the selection grows.
- **Ctrl+C** copies the selected cells as a spreadsheet copies them.
- **Find** narrows the rows to those with the text in a cell.
- **Go to** takes the number of a row.
- To set the width of a column, drag the edge at the right of its name.
  A double click there makes the column as wide as its widest cell. This
  width is also the width in the 2DA editor for that table.
- A right click on the name of a column opens a menu. The menu hides the
  column (**Show Hidden Columns** brings it back) or resets the widths.

Nothing that you type, paste, or delete changes the table. **Edit…**
opens the table in the 2DA editor (see [the 2DA
editor](03-modules.md#the-2da-editor)). When several layers have the
table (the copy of a hak over the game's), the view adds:
- a **From** column with the layer that each row comes from: the lowest
  layer that the row has come down from unchanged;
- colored cells where a higher layer changed them, with what they were
  below (hover over one);
- a line on what each layer adds and changes;
- a menu to show the rows of one layer only.

## The model viewer

Models open in the model viewer from the resource browser. Blueprints
(creatures, items, placeables, doors) open in it through **Preview**: in
the palette, in the module tree, or in the window of a blueprint. A
placed object opens in it as it is placed, from its right-click menu in
the area or the module tree, or from its Properties.

- Drag to turn the model. Drag with the right or the middle button to
  move it.
- Use the wheel to zoom. The zoom is finer with Shift or Ctrl held. You
  can also pinch on a touchpad. A sideways scroll moves the model left
  and right, as in the area view.
- Play its animations, also those from its supermodels.

Its controls are one header row over the view: **Animation**, **Play**
or **Pause**, **Frame**, the **Lights**, **Shadow**, and **Shaders**
switches, and **Export Files…**. What has no room goes into the **More**
of the row, never onto a second row. In a page or a panel, **Pop Out** is
in More too. The tab of a model shows its name, nodes, meshes, parts, and
supermodel over the row.

**Frame** fits the whole model in the view, also in a narrow view (the
Preview beside a form). The view stays framed as its shape changes,
until you move or zoom it. When you turn the model, it stays whole in the
view, at the same size. If you tilt the view far over or under it, a
long model can reach past the edges of the view. An item that is modeled
lying down (a sword, an axe) is stood on its end, with its broad side to
you: a blade shows its flat side, not its edge.

**Lights** lights the model with its own light nodes.

**Shadow** has the model cast the shadow of the sun on a ground under it,
as the ground of an area takes the shadow of a creature. It is on unless
you turn it off, and Moonglow remembers it. The ground itself is not
drawn, so the model looks as it did, with its shadow on the background.
When the viewer opens, the sun is high over your shoulder. A model that
reaches below its feet stands on the ground at its lowest point. The
pictures of the galleries, of the palettes, and of the preview of a
hovered row have no shadow.

**Shaders** draws the model with the game's own shaders, also the custom
shaders of a material. Leaves that the wind sways move while the viewer
plays. It is the same switch as the one on the area header (Areas › The
header).

## Open in Moonglow Viewer

Moonglow Viewer is the model viewer of the Moonglow suite, a separate
program. If Moonglow finds the Viewer, the right-click menus have
**Open in Moonglow Viewer** on these items:

- The **Resources** panel: a model, a walkmesh (`.wok`, `.pwk`,
  `.dwk`), a texture (`.tga`, `.dds`, `.plt`), and a creature, item,
  placeable, or door blueprint.
- The list of the **hak editor**: the same kinds of files, as the hak
  has them now, also before you save it
  ([Modules](03-modules.md#the-hak-editor)).
- The **palette** and the **module tree**: a blueprint.
- The **Appearance Gallery**: an appearance, and a texture in its
  Textures list ([Blueprints](05-blueprints.md#the-appearance-gallery)).
- The textures list of a tile ([Areas](04-areas.md#a-tiles-textures)).
- The **area view**, **module tree**, and **Outliner** offer the command
  for a single placed creature, item, placeable, or door, with its own colors and parts
  ([Areas](04-areas.md)).

The item is gray on a file that the Viewer cannot open, for example a
script or a 2DA. Hold the pointer on it to see why. If Moonglow does not
find the Viewer, the item is not on the menus.

The Viewer opens one file. Thus Moonglow writes a new folder in its cache
folder, and starts the Viewer on the item in that folder. The folder
holds:

- The item, as it is in its editor. Changes that you did not save are
  in it.
- The files that the item is drawn with, where the module, its haks, the
  override folder, or the development folder give them: models,
  walkmeshes, textures, materials, and TXI files.
- For a creature, the item blueprints that it wears.
- The 2DA files that the look of an object reads (`appearance`,
  `placeables`, `genericdoors`, `baseitems`, `capart`, `cloakmodel`,
  and others), where the module or a hak changes them.

The game's own files are not in the folder. The Viewer reads them from
the game. The Viewer reads the files in the folder before the game's
files, so it draws the item as the module has it. An appearance opens
as a blueprint that Moonglow makes for it: a creature, a placeable, or a
door, with that row of its 2DA. A placed object opens as a blueprint of
it, with the items that it holds. These blueprints are not put in the
module. When Moonglow starts, it deletes the folders that are more than
one day old. It keeps newer folders, because another Moonglow window
that is open can use them.

The log says which folder Moonglow wrote, and how many files it wrote. If
the Viewer does not start, the log says why.

Moonglow looks for the Viewer when it starts, and again when Options
closes. It looks in this order:

1. The path in **Options › Folders › Moonglow Viewer program**, if you
   set one ([Options](10-options.md#moonglow-viewer)).
2. `moonglow-viewer` on the `PATH`.
3. On Linux: `~/.local/bin`, and then the Flatpak
   `io.github.moonglow_toolset.MoonglowViewer`.
4. On Windows: `%LOCALAPPDATA%\Programs\Moonglow Viewer`, and then
   `Program Files\Moonglow Viewer`.
5. On macOS: `/Applications/Moonglow Viewer.app`, and then
   `~/Applications/Moonglow Viewer.app`.

An AppImage can be anywhere. For an AppImage, set its path in Options.

The Toolset Flatpak searches inside its sandbox. It cannot start a
Viewer installed on the host or in another Flatpak. You can set an
Options path to a compatible Viewer executable inside the sandbox.

## The Bottom Dock

The Bottom Dock under the tabs holds **Problems**, **Search Results**,
and the **Log**, whatever is in front. Before them are the panels that
the editor in front brings: the **Compiler**, **Help**, and **Bookmarks**
of a script (see [Scripts](07-scripts.md)), or the **Checks** of a NUI window,
whose switch counts what the checks found (see [NUI
Creator](18-nui-creator.md)). After them are the open
[reports](#reports). Each report is a tab with its switch in the Status
Bar.

A switch that is off opens the dock on its panel. A switch that is on
closes the dock. If you chose nothing, the dock opens on the first panel
of the editor (the Compiler of a script), or else on the log. A command
that fills a tab opens the dock and brings the tab to the front. New
errors of a NUI window open the dock on Checks, as a failed compile of a
script opens it on Compiler. However low you drag the dock, it still
shows the form (or the header) of the panel and one whole row.

Where the Bottom Dock is narrow (in a narrow window, beside both side
docks), its tabs show their icons alone, with their names in their
tooltips. If the dock is narrower than the icons of the tabs, the tab bar
is empty, and the switches of the Status Bar choose the panel.

### Problems

**Problems** lists what each source of findings found last, each under
its name, with errors first. The findings of a source replace what the
source found before. The sources are the **Check** of a tileset (see
[Making tilesets](04-areas.md#making-tilesets)), **Build Module**,
**Verify Module** (see [Build and test](09-build-and-test.md)), and
**nasher Sources**, the files that a
[nasher project](03-modules.md#nasher-projects-version-control) leaves
out. A click on the place of a finding goes there. A file under **nasher
Sources** has no place to go to.

- A click chooses a row. The arrow keys, Page Up, Page Down, Home, and
  End move the choice. Enter or a double click goes to the row.
- A right click on a finding chooses it. Its menu, or Shift+F10 on the
  chosen finding, has **Copy** and **Copy All**. Copy copies the finding
  as one line, with its whole message. Copy All copies every finding
  listed under every heading.
- Ctrl+C copies the chosen finding.

The counts of a source show once, in the place of the tab bar, and they
agree with the counts of its switch. While Build Module or Verify Module
runs, Problems says so ("Verify Module is running"). The heading of
Build Module has **Counted as Used**, where you asked the build for its
Unused results. The right-click menu of an Unused result has **Mark as
Used**. The findings of Verify Module have their fix button beside them,
where Verify offers one. When the module changes after the check of
Build Module, its heading says "Changed since the check: not counted".

The switch of Problems counts the current findings. Findings of a file
that changed since, or that was closed without saving, or that is gone,
stay listed and marked, but the switch does not count them. The switch
is red where one finding is an error. A Check that finds anything opens
the dock on Problems.

A right click on a heading, or its **Problems Actions** button (`…`),
offers **Copy These Findings**, **Save These Findings As…** (into a text
file), and Remove from Problems. Delete does Remove from Problems while
the heading has the focus. Each acts only on the findings of that
heading. When Problems is empty, it says so, and it says what fills it.
Problems belongs to the main window: the Check of a floating tileset
fills it too.

#### Filter the findings

The filter bar is at the top of Problems. It has a search box, an
**Errors** toggle, and a **Warnings** toggle. The filter applies to the
findings of all the sources.

To show only some findings:

1. Click in Problems.
2. Keep the pointer on Problems and push Ctrl+F. The search box gets
   the keyboard. You can also click in the search box.
3. Type one or more words. A finding shows when each word is in its
   message, in the ID of its check, or in its place. Case is not
   important.
4. To hide all the errors, click **Errors**. To hide all the warnings,
   click **Warnings**. Click the toggle again to show them.

The ID of the check is not in the row. Put the pointer on the message to
see it in the tip (for example, "Check: set-model"). Verify Module and
the Check of a tileset give an ID. Build Module and a missing reference
do not give an ID.

While a filter is set, the bar shows how many findings it shows, for
example "12 of 340 shown". The switch and the tab bar continue to count
all the current findings. If a filter hides all the findings of a
source, its heading stays and says "None match the filter".

In the search box, Escape clears the words. Escape again, or Down, takes
the keyboard back to the rows. Down also chooses the first finding that
shows. The **Clear Problems Filter** button (`×`) also clears the words.
Ctrl+F is **Find** in **Options › Keyboard** (under Script Editor).

The filter stays when a source finds again. For example, the findings of
a new Verify Module run show through the same filter.

The copy and save commands use only the findings that show:

- **Copy All**, in the menu of a finding, copies only the findings that
  show.
- In the menu of a heading, **Copy These Findings** becomes **Copy Shown
  Findings**, and **Save These Findings As…** becomes **Save Shown
  Findings As…**.
- The file that **Save Shown Findings As…** writes starts with a line
  that gives the filter, for example `# Filter: "chest", warnings
  hidden. 12 of 340 findings shown.` The copied lines do not have this
  line.

A finding that the filter hides cannot stay chosen. Thus Ctrl+C copies
only a finding that shows.

Ctrl+F goes to the search box only when the pointer is on Problems and
Problems has the keys. Problems gets the keys when you click in it, and
when Verify Module or Build Module brings it to the front. When the
pointer is not on Problems, Ctrl+F goes to the Find of the script or the
Search of the conversation in front, also after Verify Module or Build
Module.

### Search Results

**Search Results** lists what the last search found: the Find In Files
of a script, Find In Currently Open Scripts, and References. Its switch
shows how many lines there are. A click on a line opens it. **Edit ›
Find Instance…** and **Edit › Find and Replace Text…** (Ctrl+H) also
open the dock on Search Results, with their form as the header of the
panel: see [Areas](04-areas.md) and [Find and Replace
Text](03-modules.md#find-and-replace-text). A right click on a row
chooses it. Its menu, or Shift+F10 on the chosen row, has **Copy** and
**Copy All**. Copy copies the whole row as one line. Copy All copies
every row in the order shown. Ctrl+C copies the chosen row. If a line of
a script or a string is cut short, its tooltip shows it whole.

### Reports

A report is a tab of the dock, after the Log, while the report is open.
The reports are:

- **Hak Pak Conflict Analysis** ([What the module uses of its
  haks](03-modules.md#what-the-module-uses-of-its-haks));
- **Resources Used** ([Area
  Statistics](09-build-and-test.md#area-statistics));
- **Claims Table** ([Claimed areas](03-modules.md#claimed-areas)).

Each has its switch in the Status Bar while it is open. **Close
Report**, a button at the end of the tab bar of the dock, closes the
report in front. It is also a command in the command palette.

The table of a report sorts by a column head. Click the head, and click
again for the other order. The table of Resources Used does not sort.
After a click on a row, the table takes the arrow keys, Page Up, Page
Down, Home, and End. If its command opened the report, the table takes
them at once. The keys then stay with it until you click elsewhere, also
with the pointer over an area. Ctrl+C copies the row. A right click on a
row chooses it. Its menu, or Shift+F10, has Copy and **Copy All**. Copy
All copies every row in the sorted order. The Status Bar shows the keys
of the list that has them. Where the Claims Table is narrow, its other
columns narrow first. Its actions fold into one **Actions** button for
each row only where they still do not fit.

### The log

Messages go to the log, in the Bottom Dock under the tabs. Examples are
what was opened or saved, compiler errors, and warnings about missing
resources. Warnings are yellow, and errors are red. Each line begins with
the time that it was written (`14:03:27`), as the Compiler messages of
the script editor do. A line that you select and copy from the log takes
its time with it.

On the right of the tab bar of the log are three buttons:

- **Copy Log** (or View › Copy Log) puts the whole log on the clipboard.
- **Save Log** (View › Save Log…) writes the log into a text file, each
  line with its time.
- **Clear Log** (View › Clear Log) empties the log. Then you do not
  mistake the report of a second Verify for the report of the first.

A line that has more to say (the line of Compile All Scripts) has a
**Details** button beside it. Details opens the lines under it, and
closes them again. Copy Log and Save Log include these lines whether
they are open or not, indented under their line. Where the Bottom Dock is
narrow, the three buttons give way from the end, Clear Log first. They
are also in the View menu.

The **Log** switch at the left of the Status Bar (or View › Log,
Ctrl+Alt+3) opens and closes the log. Drag its top edge to make it
higher or lower, down to one line. A new installation of Moonglow starts
with the log closed. An installation that has run before keeps the log
as you left it.

While the log is closed, its last line follows the Log switch in the
Status Bar, without its time. A warning is yellow, and an error is red.
Where the bar has too little room, the line is cut short with an
ellipsis. Only the first line of a message shows. A blank line (the empty
output of a command) is passed over for the message before it. Rest the
pointer on the line for its time and its first lines. A long message
says "… more in the log". Click the line to open the log. A screen
reader hears it as "Last log line:" and the line.

## The Status Bar

The Status Bar is the row along the foot of the window.

At its left are the switches of the Bottom Dock: **Log**, **Problems**
with its count, the editor's own switches, **Search Results** with its
count, and a switch for each open [report](#reports). The editor's own
switches are the **Compiler**, **Help**, and **Bookmarks** of a script,
and the **Checks** of a NUI window with its count. After the switches,
while the log is closed, is the last line of the log (see [The
log](#the-log)).

Beside a script whose check as you type found an error, that error shows
in red in that place, whether the log is open or not. It stays until a
warning or an error is logged after it, which then shows instead.
Information lines do not replace it. Wherever the bar has room for it,
the error shows whole. The other parts give way only as far as the error
needs, in this order:

1. The game's folder.
2. The hints, the last first.
3. The words of the switches.
4. The name of the module is cut short.
5. Last, the line and column of the cursor.

Only then is the error itself cut short, with all of it in its tooltip.

In the middle of the Status Bar are the **hints**. At its right are the
counts, a running job, the name of the module, and the game's folder.

**Hints.** The hints say what the keys and the mouse do in the tab you
work in. That is the tab in front of the pane where you last clicked, as
the docks follow it. Each hint is a key cap or two and a word: **Drag**
Move, **Alt** + **Drag** Raise, **Q** **E** Turn by a step. They change
as you work:

- In an area with nothing selected, they are Click Select, Drag Move or
  box, Ctrl + Drag Move view, and Ctrl + Right Drag Turn view.
- With objects selected, they are Drag Move, the turning ring Turn, and
  Q and E Turn by a step (where something selected turns: a sound does
  not). They are also Shift Handles, Alt + Drag Raise (where something
  selected is not a creature, because creatures stand on the ground),
  and G Drop to ground. Alt + Right Drag also turns the selection. While
  the ring shows, the hint is for the ring.
- With Shift held, they are the hints of the handles: Move along an axis,
  and Tilt and Scale where the models of the selection take them.
- During a drag, they show where the one object dragged or turned is now:
  its kind, tag, blueprint, place, and facing. Moonglow reads these as it
  moves, also while Q or E turns it. Then come Esc Cancel, Middle Drag
  Turn view, and the snap.
- Each tool in hand has its own hints, after a note of what is in hand
  ("Placing nw_chicken", "In hand: Raise/Lower", "Painting 2
  placeables"). Such tools are a blueprint, a light, or the start
  location being placed, a paste, Paint, Select Tiles, a tile brush,
  Redraw Polygon, and the scaling of Ctrl + wheel.

If a step was refused (a tile stroke, the scale of a static placeable),
the reason is a note at the head of the hints. The keys of the area (Q,
E, G, Page Up and Page Down, B) and presses act while the pointer is over
the area view. The hints say what they do there, wherever the
pointer is. While a dialog, a menu, or the window of a job is in front,
the view takes neither, and the area shows no hints. Its counts stay.

The keys shown are yours. If you gave a command another key in Options ›
Keyboard, the hint shows that key. A command that you left without a key
has no hint. On a Mac, Ctrl and Alt show as Cmd and Option.

Other tabs have their own hints:

- The Welcome page shows the keys of New module, Open module, and Quick
  Open.
- The Appearance Gallery shows what a click, a right click, a drag, and a
  double click on a picture do as things stand. A click gives the
  appearance where there is an object to give it to. Where there is none,
  it takes a placeable to place. Where a click would do nothing, there is
  no hint for it. The gallery also shows the arrow keys while its
  pictures have them, and its count at the right.
- The tab of a script shows its keys: Find, Find next, Definition,
  References, Complete, Bookmark, Compile all, and Replace.
- The Resources panel shows its own hints while the pointer is over it or
  its list has the keys. Up or Down to move in the list and Enter to
  open show where the list has the keys. It also shows Double Click to
  open, Right Click for more, and the key of Find, which goes to its Name
  field with the pointer over it.
- A tab with OK and Cancel (Options, a Properties tab) shows Tab and
  Shift + Tab for its fields. It shows Esc Cancel where an Escape would
  cancel it, by the rule under [Tabs and windows](#tabs-and-windows). It
  does not show Esc Cancel while a field has the keys, because which tab
  the Escape is for shows only when you press it. Nor does it show it
  while the module tree, the Resources panel, or the log has the keys,
  which take Escape first. Nor does it show it while a menu is open, or
  with the pointer over the window of a floating model, which an Escape
  closes. For Options, it also shows Enter OK, while the pointer is over
  Options and neither a field nor the module tree has the keys. The tree
  takes Enter first.

If an Escape would cancel a tab other than the one you work in (a
Properties tab beside the area, with the pointer over it), its hint comes
first and names that tab ("Esc: Cancel Module Properties"). A screen
reader reads each hint as one label ("Shift, Right Drag: Turn"). The
hints take no Tab stop.

**Minimized windows.** After the hints, before the counts, is a chip for
each [floating window that is minimized](#floating-windows). The chip
shows the icon and the name of the tab in front of the window. It shows
the unsaved dot where any of its tabs has changes. It shows a count where
the window holds several tabs (the scripts gather in one window). Rest
the pointer on the chip to see every tab in the window. Click the chip
to put the window back. Right-click it for **Restore** and **Close
Window**. A screen reader reads the chip as "Restore" and the name.

**Counts.**

- The tab of a script shows where its cursor is ("Line 17, column 12").
- The tab of an area shows its size and how many objects it holds ("11 by
  11 tiles", "192 objects"). The count is of the objects of the kinds
  shown. Before these, it shows what is selected. For one object, it
  shows "1 selected". Rest the pointer on it to see the kind, tag,
  blueprint, place, and facing of the object. A drag of the object shows
  these among the hints as it moves. For several objects, it shows, for
  example, "3 selected". In Select Tiles, it shows "2 by 3 tiles
  selected" or "Tile (4, 4) selected". With a tile brush, it also shows
  the tile under the pointer.
- Another tab has no counts.

**A running job.** Some long work runs as a job. Examples are Build
Module, Compile All Scripts, Verify Module, Find Instance, Find and
Replace Text, the Hak Pak Conflict Analysis, saving a hak, a publish to
NWSync, and the command of a project or of a plugin. While a job runs,
the right of the Status Bar shows its name and a bar. The bar shows how
much is done where the job says it. Where the job does not say it, a
mark goes to and fro. Rest the pointer on the bar to see how far the job
is. One job runs at a time, in a window of its own with **Cancel**, and
you stop it with Cancel. Work that you ask for meanwhile waits, and the
log says so. An NWSync Content Sync shows there in the same way while no
job runs, but it is not a job. You work on while it downloads, and its
Cancel is in its own window (see [NWSync content instead of
haks](09-build-and-test.md#nwsync-content-instead-of-haks)).

**When it is short of room**, the parts of the Status Bar give way in
this order. In a window under 1400 points, the switches (Log, Problems,
Search Results, the reports', and the editor's own) show their icons
alone, with their names in their tooltips. The game's folder goes too,
whatever the room. From 1400 points, the order is:

1. The game's folder goes.
2. The hints go, the last first, each whole. A note at their head is cut
   short with an ellipsis, with its whole words in its tooltip.
3. The chips of minimized windows show their icons alone, with their
   names in their tooltips.
4. The chips beyond the room fold into one last chip, **+2**, whose menu
   lists them.
5. The switches show their icons alone.
6. The last line of the log is cut short from its usual width down to a
   few words, and then it goes. Its usual width is short beside the hints
   of an area, and a little more beside the hints of another tab. The
   error of a script, which takes the room that it needs, leaves the
   chips their **+N**.
7. The counts go, the last first. The **+N** of the chips stays while
   there is room for it.
8. The name of a running job is cut short, and its bar is kept.
9. Last, the name of the module and the note of files being read are cut
   short. "(modified)" is kept. Rest the pointer on any of them for the
   whole.

## Updates

**Help › Check for Updates…** asks GitHub for the latest release of
Moonglow. It is also a button in Help › About Moonglow Toolset. It says
either that your copy is the newest, or that a newer one is out. For a
newer release, it shows its notes (what is new in it) and **Open the
release page** (in your browser). Drafts never count. Pre-releases count
only with Tools › Options › Updates › Include pre-releases. If you are
offline, or if GitHub refuses (it limits how often you can ask it), the
window says why. Moonglow sends only that one request. It sends nothing
else: no identifier, no path, and nothing about your modules. **Check
Again** asks again, and **Close** closes the window.

**Moonglow also asks by itself**, in the background. It asks at each
start and once a day while it runs, unless Tools › Options › Updates says
not to. A copy that a package manager updates never asks by itself: see
[When Moonglow does not install it](#installing-an-update). When a newer
release is out, this window opens on it. The window shows the notes,
**Install Now**, **Install on Exit**, and **Don't Remind Me About This
Version**. After Don't Remind Me About This Version, Moonglow still tells
you about a later version. Under these is **Always install updates**
(Options › Updates › Install updates automatically). With it, Moonglow
downloads this release at once and installs it as Moonglow closes. It
installs later releases without the window. The window opens once for
each release while Moonglow runs.

When you close the window, a line under the Top Bar says that the update
is out. On the Welcome page, its Status says so instead, where the Status
is in sight, without Don't Remind Me and the close button. Where the page
is scrolled past the Status, or a floating editor stands over it, the
line under the Top Bar tells it. The line has **What's New…** (the
window again), **Install Now**, **Install on Exit**, **Don't Remind Me
About This Version**, and **Close Update Notice** (its close button).
Close Update Notice closes the line until the next check. For a copy that
Moonglow does not install, the window says why in place of Install Now
and Install on Exit. The line then offers **Release Page** in their
place.

### Installing an update

Where Moonglow updates itself, it installs the new release from the
window or from the notice:

- **Install Now** downloads the package for your copy, verifies it, and
  installs it. Moonglow replaces the AppImage where it is. The file keeps
  its name and its place, so a link to it, such as
  `~/.local/bin/moonglow` or `mg`, still works. Moonglow installs the
  Windows installer, the files of the Windows zip, and the macOS app as
  it closes. The window then asks **Restart Moonglow now?**. **Restart
  Now** first asks about unsaved work, as Exit does. Then it closes
  Moonglow, installs the update, and starts Moonglow again with the
  module that was open. **Later** leaves the update for the next start.
- **Install on Exit** downloads and verifies the package now, and
  installs it when Moonglow closes. So the next start is the new version.
  If Moonglow does not close normally (it crashes, or the computer is
  turned off), nothing is installed, and the notice offers the update
  again.
- The progress shows in the notice and in the window. The Windows
  installer runs by itself as Moonglow closes. It installs into the same
  folder, for the same users. Under Program Files, Windows asks for an
  administrator. After **Restart Now**, the installer starts Moonglow
  again when it is done. Otherwise the new version runs the next time
  that you start Moonglow. The files of the zip replace the files of the
  folder that you unpacked it into, and nothing else there is touched.

**What is checked.** Each release publishes the SHA-256 checksums of its
packages in a file, `SHA256SUMS`. The project signs this file with a
[minisign](https://jedisct1.github.io/minisign/) key, whose public half
is built into Moonglow. Moonglow installs a package only when all of
these are true:

- the signature verifies;
- the signature was made for this release;
- the checksum of the downloaded file is the one signed.

Otherwise the window says why (for example, "the release's signature
doesn't verify") and links the release page, with **Try Again**. Try
Again starts the download again. Nothing is installed. Moonglow writes a
download beside what it replaces, under a name that starts with
`.moonglow-update-`. It renames the download only when it has checked
it. Moonglow removes a broken or interrupted download. It removes what
such a download leaves behind at the next start.

With two Moonglow windows open, the window that downloaded the update
installs it as it closes. The other window leaves that download alone.
If you ask it to install the update too, it says that another Moonglow
that is running has the update.

**When Moonglow does not install it**, the window says why. Where it asked
GitHub, it also shows **Open the release page**. These are the cases:

- Flatpak installed it. Help › Check for Updates… asks GitHub nothing,
  because the sandbox of the Flatpak has no network. It says only that
  Flatpak updates this copy (`flatpak update
  io.github.moonglow_toolset.Moonglow`). It shows no release page and no
  Check Again. Moonglow also asks nothing by itself
  ([Options](10-options.md#updates)).
- Scoop or Nix installed it. The package manager updates it (`scoop
  update moonglow`; for Nix, the flake or the channel that it comes
  from). Moonglow does not ask by itself. Help › Check for Updates…
  still asks, and it says so when a newer release is out.
- A copy built from source, or installed by the package of a
  distribution. This is also so when Moonglow was started from a
  terminal or an editor that is itself an AppImage: the file of that
  program is not Moonglow's file to replace.
- A folder that Moonglow cannot write to (an AppImage in `/opt`, or the
  app in `/Applications` for a user who is not an administrator).
  Moonglow says so before it downloads anything. Update it as you
  installed it.
- A build without the key of the project. It does not install updates.
- No cache folder of yours is found to download into (for example, no
  home folder is set). Moonglow never downloads an update into the shared
  temporary folder of the system.

## Screen readers and desktop agents

Moonglow offers its controls to the accessibility interface of the
system: UI Automation on Windows, the accessibility API on macOS, and
AT-SPI on Linux. So a screen reader, or a program that drives desktop
applications, can read the controls by name and press them. Moonglow
builds that description only while such a program asks for it. Otherwise
it costs nothing. On Linux, Moonglow offers it while the accessibility
bus of the desktop is on. This is its `IsEnabled` setting, which a screen
reader such as Orca, or the accessibility settings of the desktop, turn
on. The Flatpak is allowed to ask the desktop for it.

Every field has the name of the label beside it or over it (the "First
name" of a form, the heading of a column of a table). So a screen reader
says what a field is for, not only what it holds.
