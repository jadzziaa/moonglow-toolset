---
type: Manual Page
title: The main window
description: Find commands, use keyboard shortcuts, and arrange editors, docks, and windows.
tags: [manual, window, shortcuts]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-29T00:39:57Z }
status: stable
stale_after: 2027-03-13T00:00:00Z
sources:
  - id: appearance-gallery
    resource: crates/mg-ui/src/appearance_gallery.rs
  - id: appimage
    resource: crates/mg-update/src/appimage.rs, crates/mg-ui/src/updates.rs, apps/moonglow/src/main.rs
  - id: tab-menu
    resource: crates/mg-ui/src/tabs.rs
  - id: resource-selection
    resource: crates/mg-ui/src/browser.rs
    title: Resource selection and file export
  - id: resource-dependencies
    resource: crates/mg-ui/src/browser/dependencies.rs
    title: Review the selected copies and their dependencies
  - id: resource-references
    resource: crates/mg-preview/src/files.rs
    title: Model, material, and TXI references
  - id: file-menu
    resource: crates/mg-ui/src/commands.rs, MENUS
  - id: desktop-editors
    resource: crates/mg-ui/src/desktop.rs, Window and Moonglow::desktop_frame
  - id: animation-focus
    resource: crates/mg-ui/src/area_view.rs, animates_now, and crates/mg-ui/src/model_view.rs
  - id: areas-divider
    resource: crates/mg-ui/src/tree.rs, tree_rows and well_handle
  - id: area-menu
    resource: crates/mg-ui/src/tree.rs, TreeMenus::resource
  - id: areas-tests
    resource: crates/mg-ui/tests/app/areas_height.rs
  - id: area-objects
    resource: crates/mg-ui/src/outliner.rs, crates/mg-ui/src/tree.rs and crates/mg-ui/tests/app/outliner.rs
verified:
  - { by: codex/gpt-6.3-astra, at: 2026-12-29T00:43:29Z }
---

# The main window

| Part | What you can find there |
| --- | --- |
| **Top Bar** | Menus, common commands, and **Quick Open**. |
| **Left Dock** | The module tree (**Module**) and resource browser (**Resources**). The [Outliner](#the-outliner) below them lists the objects in the current area. Other editors can have their own Outliner. |
| Tabs | Open editors in the center of the window. |
| **Right Dock** | Panels for the active editor. An area has **Palette**, **Preview**, and **Properties**. See [The docks](#the-docks). |
| **Bottom Dock** | The **Log**, **Problems**, **Search Results**, and panels for some editors. See [The Bottom Dock](#the-bottom-dock). |
| **Status Bar** | Switches for the Bottom Dock, key hints, counts, the current job, the module name, and the game folder. See [The Status Bar](#the-status-bar). |

The Top Bar uses icons for buttons. Its controls appear in this order, from left to right.

- The menus.
- **New**, **Open**, and **Save**, then **Undo** and **Redo**.
- The **Quick Open** field, "Go to resource or command", with its key
  (Ctrl+P). See [Quick Open](#quick-open).
- **Compile**, **Verify**, and **Test Module**. The arrow beside Test Module
  offers **Test Module, Choose Character**.

Put the pointer on a button to see its name and key. The Top Bar is the same
in every editor. Each editor header is one row that adapts to its own width.
For what the bar drops in a small window, see
[Narrow and wide windows](#narrow-and-wide-windows).

Other common commands have their own places:

- **Module Properties** (a box) and **New Area** (the Area Wizard, a plus):
  icons on the tab bar of the Module panel, beside **Expand All** and
  **Collapse All**.
- **View › Go to Start Location**: also the button under the compass of the
  area view. This button and the Start filter show its circled arrow.
- The resource browser: the Resources tab of the Left Dock (Tools ›
  Resource Browser).
- The palettes and the Preview: panels of the Right Dock (Tools › Palettes,
  Tools › Preview).

Each kind of object has one icon everywhere, such as on the area header and in
the palette row of types. The icons are gray. To color them by kind, turn on
**Colored icons** in Options › General (off by default). The colors show in
the module tree, the Outliner, the palette row of types, the Resources panel,
Quick Open, and the hak editor list.

## Menus

| Menu | Commands |
| --- | --- |
| File | New Module…, Open Module…, Open Folder…, Recent Modules (with [Remove from List](01-getting-started.md#the-welcome-page)), Save, Save As…, [Save As Folder…](03-modules.md#opening-and-saving), Save As nasher Project…, Project ([the project's commands](03-modules.md#the-projects-commands): its update and its submit), Import…, Import Files…, Import Folder… (see also [where dropped files go](03-modules.md#import-and-export)), Export…, [Export Changed Resources…](03-modules.md#import-and-export), Import Conversation…, Close, and Exit. |
| Edit | Undo, Redo, Module Properties, Builder Code… ([your code](03-modules.md#your-builder-code), for a module folder or a nasher project), Claims Table… ([who holds each area](03-modules.md#claimed-areas), in a project that keeps claims), Resize Area…, Rotate Area…, Tile Heights (submenu: Shift Height… and Flatten Tiles…), Fill Selected Tiles, Fill Selected Tiles with Copied Tiles ([filling tiles](04-areas.md#filling-tiles)), Change Tileset… ([Areas](04-areas.md)), Find Instance…, Prefabs, Edit Areas Together…, Update All Instances… ([for every blueprint](05-blueprints.md#update-instances)), Find and Replace Text…, Find References…, Advanced Search…, Convert Indentation to Tabs, and Convert Indentation to Spaces. |
| View | Left Dock, Right Dock, Properties Panel, Reference Pane, Log, Wrap Lines, Copy Log, Save Log…, Clear Log, Go to Start Location, Split Editor, Tab Menu, Interface Size, Bring All Editors Back, Hide All Panels, and Reset Layout. |
| Wizards | Area Wizard…, Creature Wizard…, a wizard for each other blueprint type (Door, Encounter, Item, Placeable, Sound, Store, Trigger, Waypoint), and the wizards of enabled plugins. |
| Tools | New Conversation…, Faction Editor, Journal Editor, Talk Table, 2DA File…, Script Editor, New Script…, New NUI Window… ([NUI Creator](18-nui-creator.md)), Palettes, Preview, Appearance Gallery, Resource Browser, Tilesets (New Tileset…, Open Tileset…), Haks (New Hak, Open Hak…, Build Hak from Folder…), Reload Resources, and Options…. |
| Build | Compile All Scripts, Compile Models, Build Module…, Publish to NWSync…, NWSync Content…, Verify Module, Round-Trip Check, Test Module, Test Module, Choose Character, Stop Test Server, Pack *file*, Add Left-Out Files to nasher.cfg, and Area Statistics. |
| Plugins | The commands of enabled plugins, **Panels** (plugin panels, where any exist), Manage Plugins, and Install Plugin from File… ([Plugins](15-plugins.md)). |
| Help | User Manual, Command Palette… ([Quick Open](#quick-open)), Check for Updates… ([Updates](#updates)), and About Moonglow Toolset. |

**Edit menu notes**

- Undo and Redo name the module step that they take. In a hak or 2DA editor,
  they name that editor's step. While a script editor has the keyboard, they
  belong to the script and read plain Undo and Redo ([Scripts](07-scripts.md)).
  See [Undo and redo](#undo-and-redo).
- The two Convert Indentation commands act on the script in front
  ([Scripts](07-scripts.md)).

**View menu notes**

- **Left Dock** is the Module and Resources panels. **Right Dock** is the
  Palette, Preview, Properties, and Tile Properties panels. **Properties
  Panel** is the Properties pane alone, beside an area. **Reference Pane** is
  the script Reference ([Scripts](07-scripts.md)). Each of these and **Log**
  is checked while shown.
- **Wrap Lines** wraps long lines in the script or NUI window source in front.
  It is checked while on for that kind of editor
  ([Scripts](07-scripts.md#the-script-editor)).
- For **Split Editor** and **Tab Menu**, see
  [Tabs and windows](#tabs-and-windows).
- **Interface Size** has Zoom In, Zoom Out, Reset Zoom, and sizes from 90% to
  300%. The size in use is checked (Options › General › Interface size).
- **Hide All Panels** reads Show All Panels while the panels are hidden.

**Other menu notes**

- **Stop Test Server** shows while the local Test Module server runs. **Pack
  *file*** and **Add Left-Out Files to nasher.cfg** show only in a nasher
  project.
- **Manage Plugins** opens the Plugins tab, a document tab in the middle. If
  the tab is open, it comes to the front. Close it from its tab menu, like any
  tab.

**Menus by keyboard**

- Press and release Alt alone, or press F10, to open the first menu. The same
  key closes the menus. With the pointer over an area view, F10 is Select
  Tiles or Objects (as in Aurora), so use Alt.
- Alt plus the underlined first letter opens that menu (Alt+F for File, Alt+V
  for View). If you give that key to a command in Options › Keyboard, it runs
  the command instead. AltGr plus a letter (a character of another keyboard
  layout) opens no menu.
- Left and Right move between menus and wrap around. Up and Down move between
  rows and skip separator lines and unavailable rows.
- A letter goes to the next row that begins with it.
- Enter or Space chooses the marked row. Right opens a submenu, and Left closes
  it. Escape closes the submenu that the keys are in, or else the menus.
- While a menu is open, point at another menu name to open it.

**Tall menus.** A menu taller than the window, including a right-click menu or
submenu, fills the window height and scrolls. Use the wheel or its scroll bar.
The marked row scrolls into view. Each menu opens at its first rows.

**Right-click menus by keyboard.** Shift+F10 or the Menu key opens the
right-click menu of what has the keyboard. The menu opens under the row, not at
the pointer, with its first row marked. Escape closes it and returns the
keyboard. Choose rows as in the top menus. The menu matches the right-click
menu of the same thing:

- A list with arrow keys (module tree, Outliner, palette, Resources, Prefabs,
  hak, Open Script, the blueprint list of an inventory, or the contents or
  equipment of an inventory): the menu of the row at the cursor, or of the
  group or category heading.
- A gallery: the menu of the picture at the cursor. The gallery scrolls to it
  first if needed.
- A table: the menu of the column heading of the selected cell.
- A conversation: the menu of the selected line.
- An area view: the menu of the selection, at the first selected object. With
  nothing selected, the menu of the ground at the middle of the view. In
  Select Tiles or with a tile brush, the menu of the first selected tile.
- An area header control (Fog, Paint, Grid, and others): that control's menu.
- A text field: Cut, Copy, Paste, and Select All. While you type a name in
  Open Script, this is the field menu.

Some menus need a right click because Tab skips the control. Other menus cover
the same commands:

- The Areas heading menu has the commands of the grip under Areas.
- A floating window's title bar buttons do what its menu does.
- Heading and tab menus have the commands of the empty space under a palette
  and on the Right Dock bar.

**Tab menus by keyboard**

- On a tab bar, move with Tab or Shift+Tab. Shift+F10 or Menu opens the focused
  tab's menu without bringing it to the front. Enter or Space on the title
  brings the tab to the front.
- Inside an editor, press Ctrl+Shift+F10 (**View › Tab Menu**) for the menu of
  the front tab. This also works in a desktop window and where Tab indents a
  script. Escape returns to the editor. To change the key, find **Tab Menu** in
  **Options › Keyboard**.

## Quick Open

**Quick Open** finds a resource or command by name. Click the Top Bar field or
press **Ctrl+P**, type part of a name, choose with the arrow keys, and press
Enter (or click a row). The list under the field puts the best match first and
shows at most 50 rows. A last line says how many more there are. Type more to
shorten the list.

Quick Open searches three groups:

- **Module resources**, by file name (`hello.nss`, so also by ResRef), and
  areas and blueprints also by name, as the Module panel Filter does. Placed
  objects, their names, and their tags are left out, though the Filter finds
  them. A resource opens as a module tree double-click opens it (area tab,
  script editor, blueprint Properties). If it is open, it comes to the front of
  its window. A resource with no editor (compiled script, texture) opens
  read-only, as from the Resources panel. A texture shows as its picture.
- **Commands**: menu commands, enabled plugin commands, exporters, importers,
  wizards, panels, and open project commands (File › Project). Each shows its
  menu and key. An unavailable command is dimmed, its tooltip says why, and
  Enter does not run it.
- **Load order resources** (the game's, your haks', and override's). They open
  read-only, as from the Resources panel, and each shows where the game reads
  it from. A resource that your module also has (such as a script that it
  overrides) is listed once, as the module's.

If the last word names a type, only resources of that type show. `.utc`, alone
or after other words, lists creature blueprints. `hello nss` finds `hello.nss`
and not `hello.ncs`.

**Order.** In each group, resources with their own tab or view (script, area,
blueprint, conversation, model, 2DA, text, texture, sound) come before the rest
(compiled script, script debug file, walkmesh). Within each half:

1. A name equal to your text.
2. A name that begins with it.
3. A name where it begins a word (`formosa` in `m1q3_formosa_9`).
4. A name that contains it anywhere.
5. A name that has every typed word, apart (`sword iron` finds "Iron Sword").
6. A command found only with its menu name (`mod build` finds Verify Module,
   in the Build menu).

At each step, a name match beats a ResRef match, which beats a file name
match. Then the shorter name comes first, then alphabetical order. Case and
accents do not count (`arbol` finds "Árbol").

**Empty field.** Quick Open offers the areas of this module that you opened
last, most recent first. For an area of another module, open that module first
(File › Recent Modules). With no module open, it offers recent modules and the
commands that work without one. A chosen module opens after the unsaved work
question, as with File › Open Module….

**Commands only.** **Help › Command Palette…** (Ctrl+Shift+P) opens the field
with `>` typed. Text after `>` searches only commands.

**Keys in the field**

- Down and Up move the choice and wrap around. Page Down and Page Up move by a
  page.
- Tab stays in the field while the list is open.
- **Escape** closes Quick Open and returns the keys to what had them. An area
  view gets its camera keys back, and a field gets your typing back.
- A click outside closes Quick Open and runs nothing.

While you type, keys that type characters belong to the field, so a command on
a plain letter waits. Ctrl+Z and Ctrl+Shift+Z undo your typing, never a module
change. Other command keys:

- **Run and close Quick Open:** commands that save, build, test, show a panel,
  open a view or tool, or give help. For example, Ctrl+S saves the module, F9
  tests it, and F1 opens the manual.
- **Wait:** commands that change or close the module, a resource, or a tab
  (Undo, Redo, New, Open and Close Module, Import, the wizards, Script Editor,
  New Script, Close Tab, the tab and pane keys, Reload Resources, and Clear
  Log), and plugin and project commands.
- A menu key (Alt, F10) closes Quick Open.
- While an input method composes a character, it takes Enter, the arrows, and
  Escape.
- While a job has the window, Quick Open is dimmed.

**Changing the key.** If you give Ctrl+P to another command in Tools ›
Options › Keyboard, or a plugin or project gives it to one of its commands,
that command keeps it. Quick Open then has no key, and its field shows none,
until Ctrl+P is free or you give Quick Open another key. The field then shows
that key. Before you apply, Options › Keyboard shows no conflict, and the Quick
Open row says "No key while … has Ctrl+P". You can give any command a key
there.

## Keyboard shortcuts

These are the default keys. On macOS, use Cmd in place of Ctrl. Where Aurora
has the command, the key is Aurora's. The menus show the current keys.
**Tools › Options › Keyboard** changes them, except Ctrl plus a digit and the
copy, cut, and paste keys below.

A key that you give to a command runs only that command, even where it would
type a character, as Alt plus a character can. The script editor and NUI window
source do not type it. A key with no command types as before, so AltGr plus a
character still works on German and French keyboards.

| Keys | Command |
| --- | --- |
| Ctrl+N | New module. |
| Ctrl+O | Open module. |
| Ctrl+S | Save the module. In a script editor with the keyboard, save the script into the module instead ([Scripts](07-scripts.md)). |
| Ctrl+Z | Undo. |
| Ctrl+Y, Ctrl+Shift+Z | Redo. |
| Ctrl+H | Find and Replace Text (opens the Bottom Dock on Search Results). |
| Ctrl+Alt+A | Area Wizard. |
| Ctrl+Alt+F | Faction Editor. |
| Ctrl+Alt+J | Journal Editor. |
| F7 | Compile all scripts. |
| F9 | Save the module and test it in the game. |
| Shift+F9 | Save the module, test it, and choose the character in the game. |
| F1 | User Manual. |
| Ctrl+Alt+V | New Conversation. |
| Ctrl+Alt+S | Script Editor, on a new untitled script. |
| Ctrl+Alt+C | Creature Wizard. |
| Ctrl+Alt+I | Item Wizard. |
| Ctrl+Alt+R | Reorient Camera: the last shown area faces north again. Also the button under that area's compass. |
| F11 | Full screen. |
| Alt+X | Exit (File › Exit), Aurora's key. |
| Ctrl+W, Ctrl+F4 | Close the front tab of the focused editor group. |
| Ctrl+Tab, Ctrl+Page Down | Next tab of the focused group. |
| Ctrl+Shift+Tab, Ctrl+Page Up | Previous tab. |
| Ctrl+1 to Ctrl+9 | Go to that tab of the focused editor group, or of a focused window with several tabs. Ctrl+9 is the last tab. Not while you type in a text field. In the script editor, these are bookmarks. |
| Ctrl+\ | Split Editor: move the front tab to another editor group. With one group, to a new group at the right. |
| Ctrl+Shift+F10 | Open the menu of the front tab. |
| Ctrl+Shift+T | Reopen the last closed tab. |
| Ctrl+Shift+M | Maximize the window of the front tab, or put it back. |
| F6, Shift+F6 | Move the arrow keys to the next or previous pane (see the list after this table). |
| Ctrl+Alt+1, Ctrl+Alt+2, Ctrl+Alt+3 | Show or fold the Left Dock, the Right Dock, and the log. The Left Dock shows its current panel. Ctrl+Alt+1 also works with no module open, where it shows Resources. |
| Ctrl+Alt+0 | Hide all three, or show them all. |
| Ctrl+Plus (or Ctrl+=), Ctrl+Minus, Ctrl+0 | Zoom In, Zoom Out, and Reset Zoom: the whole interface one size larger, smaller, or at 100% (View › Interface Size). |
| Ctrl+P | Quick Open. |
| Ctrl+Shift+P | Command Palette (Quick Open with commands only). |
| Delete | In inventory contents reached by Tab or click, remove the selected items in one step. On creature equipment, unequip the slot at the cursor ([Blueprints](05-blueprints.md#creatures)). |
| Space | On a store's item page reached by Tab or click, toggle Infinite for the selected items. In a list of feats or spells, toggle the checkbox at the cursor. |
| Shift+F10, the Menu key | Open the right-click menu of what has the keyboard ([Menus](#menus)). |
| Tab, Shift+Tab | Next or previous control. A list is one stop, with arrows for its rows. In a dialog or wizard on top (also a tool window), Tab wraps, and with nothing chosen it goes to the first control. |

**F6 and Shift+F6** move through these panes in order:

1. The visible Left Dock panel.
2. Its [Outliner](#the-outliner), if present.
3. The Outliner of a floating editor. A floating conversation, table, NUI
   window, tileset, hak, or Faction Editor has its own Outliner on the left.
4. The middle.
5. The visible Right Dock panel. Each open tool section, and Properties or
   Tile Properties under the panel, is also a stop.
6. The right pane of a floating editor.
7. The log.

The arrow keys then go to what the pane has:

| Pane | Where the keys go |
| --- | --- |
| Left Dock | The rows of the module tree or resource browser, at the last row, or else the first. |
| Middle | The front tab's talk table lines, 2DA cells, or tileset tile table (first cell if none is selected), or else an area view. |
| Palette, tileset palette, Prefabs | The first row. The tileset palette and Prefabs rows are outlined while they have the keys. |
| Preview | The model. Left and Right turn it, and Up and Down look over or under it, as a drag does. |
| Properties | The page shown on its rail. |
| Tile Properties | Its first control. |
| Cell panel of a table | Its Value field. |
| References panel | Its button. |
| String panel of a talk table | Its Text. |
| Components panel of a NUI window | Find a control. |
| NUI window Checks (Bottom Dock) | The control of the first row. |
| Problems | The place of the first finding. |
| Tileset Textures | The first Copy. |
| Log | Scrolls the log (also after a click in it). Up and Down by line, Page Up and Page Down by page, and Home and End to the ends. |

Escape returns the keys. They also return to an area view when the pointer
enters, moves, or presses in it, but not when it only rests there.

**Copy, cut, and paste** each have a usual key and the classic Aurora and
Windows key:

| Keys | Command |
| --- | --- |
| Ctrl+C, Ctrl+Insert | Copy |
| Ctrl+X, Shift+Delete | Cut |
| Ctrl+V, Shift+Insert | Paste |

They work wherever there is something to copy: text fields, the script editor,
area view objects (pointer over the view), conversation lines, inventory items,
2DA editor cells, and NUI window elements. Shift+Delete always cuts to the
clipboard. Where Delete alone deletes (the area view selection), Shift+Delete
does not delete. These keys are not in the Options.

**Text fields.** Every text field has **Cut**, **Copy**, **Paste**, and
**Select All** on its right-click menu (Shift+F10). Cut and Copy need selected
text. Cut and Paste are grayed in read-only text.

Multiline fields (descriptions, comments, conversation lines, talk table
strings, and String Edit texts) take **Page Down** and **Page Up**. The cursor
moves by one less than the visible lines, and the field scrolls with it. Shift
extends the selection. NUI Creator preview fields do not take these keys,
because the game's fields do not.

**Line ends.** These fields show plain line ends, even for text stored with
Windows line ends (CRLF), as most of the game's multiline text is (such as
conversation lines and comments). No hidden character stops the cursor, and
pasted text also has plain line ends. What you type is stored with the text's
own line ends:

- Unchanged lines keep their line ends.
- New lines take the line end that most lines of the text use.
- A one-line field keeps the text's line ends.
- A single-line text gets what Aurora gives a line typed there: a plain line
  end in localized text (description, name, conversation line, journal entry),
  as in talk table strings, and CRLF in a comment.

The area view and editors have their own keys. Their chapters list them.

## The docks

**What they hold**

- **Left Dock**: the Module and Resources panels, with the
  [Outliner](#the-outliner) under them beside an area or an editor with its own
  Outliner.
- **Right Dock**: the panels of the front editor.
  - Beside an area: palettes, Preview, and Properties (or Tile Properties).
  - Beside a creature, item, placeable, or door editor: that editor's
    **Preview** alone.
  - Beside a script, conversation, 2DA, talk table, NUI window, tileset, hak,
    journal, factions, or the Appearance Gallery: that editor's own panels (see
    its chapter).
- **Bottom Dock**: the log and its neighbors
  ([The Bottom Dock](#the-bottom-dock)).

Every module comes with the palette in the Right Dock. Drag the dock's left
edge to widen it (for default widths, see
[Narrow and wide windows](#narrow-and-wide-windows)).

**The docks follow the front tab.** An area tab, or the tab that says no area
is open, shows the area's panels. A tab with no panels, such as Module
Properties or the manual, hides the Right Dock, and the middle takes its room.
Edit Areas Together open in the dock shows the dock beside any tab. The dock
returns folded or not, and as wide, as it was. A tool in its own window leaves
the dock as the area under it has it. With two panes side by side, the dock
follows the last clicked pane.

**Tools › Palettes** restores a folded dock. Beside a tab with no panels, it
shows the dock until an area tab is in front again. With no game data (no game
folder found), it still shows the dock, which says "No game data.".

**Folding.** Fold docks to give the area view room. **View** has a checked item
for each: Left Dock, Right Dock, and Log. **Hide All Panels** hides them all.
Beside a tab with no Right Dock, it hides and shows only the other two, leaves
the Right Dock's fold for the next area, and grays View › Right Dock
(unchecked). Each dock also has its own control:

- **Left Dock**: the arrow at the end of its tab bar (**Fold the Left Dock**),
  after the other controls in Tab order. Folded, it leaves a strip at the left:
  - **Show the Left Dock** (top arrow) restores the last panel.
  - **Module** (a box) and **Resources** (a folder) restore that panel.
  - **Outliner**, under them while an area or an editor with an Outliner is in
    front, restores the dock with the arrow keys in the Outliner.

  Drag the dock edge to resize. A restored dock is as wide as before. You
  cannot drag its panels to another side or into the middle.
- **Right Dock**: mirrored. Its arrow (**Fold the Right Dock**) is at the end
  of its tab bar, by the window edge. Drag its left edge (lit under the
  pointer) to resize it, from 280 points to two fifths of the window. A
  floating editor's Preview pane has the same edge. Folded, it leaves a strip
  at the right with **Show the Right Dock** and a button for each of its
  panels. Beside an area, these are **Palette**, **Properties** or Tile
  Properties, and **Preview** (an eye). Each restores the dock on that panel.
- **Log**: the **Log** switch at the left of the Status Bar (lit while open).
  View › Log shows the log in front of the Bottom Dock, or closes the dock. The
  log returns at the same height.

**The Right Dock beside an area** holds **Palette**, **Preview**, and
**Properties**. While **Select Tiles** is on, **Tile Properties** replaces
Properties when its header toggle shows it. The first layout depends on window
width:

- From 1400 points: Palette and Preview are tabs in the upper section, with
  Properties under them. Drag the seam to share the height.
- Under 1400 points: all three are tabs of one tab bar.
- From **2560** points: Palette and Preview form a first column (340 points, or
  half the dock), beside Properties in a full-height second column.

Arrange these three panes freely. Drag a tab or panel header onto another pane
or a dock edge, where a highlight shows the landing place. Or right-click a tab
or header for **Two Columns**, **Stacked (Half-Height)**, **One Tab Bar**, pane
moves, and **Reset Right Dock Layout**. Properties at half height stays
available, also on ultrawide displays. Each panel or column remembers its
selected tab and share. A section keeps its height when a pane in it is shown
or hidden (for example, Properties with nothing selected in a wide window).

If you drag an area into its own window, Properties (or Tile Properties) goes
to the right pane of that window, and the palettes stay in the Right Dock. If
the window is too narrow for the pane and a 400-point view, the pane is not
drawn until you widen the window or dock the area.

**Properties** shows the area view selection. Its header says, for example,
"Placeable", "3 placeables", "5 objects", or "none selected". It shows the
fields of one object, or of several objects of one type, which you edit
together. See [Blueprints](05-blueprints.md#instances), which also covers the
single-scroll pages at full height in wide windows. It shows these messages:

- Nothing selected: "Click an object to see its properties here, or drag a box
  over several of one type.".
- Only the start location: Adjust Location in its menu places it exactly.
- Several types: how many objects of how many types, and to select one type to
  edit them together.

To open the same Properties in a window or tab with OK and Cancel (the docked
pane then closes):

- **Open in Tab** in the Properties header.
- **Properties** in the object's right-click menu in the area view, module
  tree, or Outliner.
- A triple click on the object's row in the module tree or Outliner.

**Pop In**, beside Maximize/Restore on the window bar or beside OK and Cancel
on a docked Properties tab, returns Properties to the Right Dock. **Hide
Properties** (the × at the end of the header, or in the Right Dock menu) hides
only that pane. **View › Properties Panel** or **Show Properties** (Right Dock
menu) restores it.

**Tool sections** are Right Dock sections for a tool: **Edit Areas Together**
(beside any tab, after you move it to the dock), **Custom Light** or Change
Light, and **Bake Walkmesh to Transform** (beside their area,
[Areas](04-areas.md)).

- An open section sits under the others, with its actions in a row at the top:
  the main action first and the leaving action last. Edit Areas Together has
  **Open in Tab**, **Cancel All**, and **Close**.
- At first it takes two thirds of the dock height, or all but the Properties
  header if nothing is selected. If you drag the seam over it, the dock keeps
  that share until Moonglow closes.
- The section's command shows the dock with the section in front, even if the
  dock is folded or hidden, and gives it the keys. It keeps them over the area
  view until you press outside it (also in Properties). F6 stops at it.
- Cancel or Close closes it. Custom Light and Bake Walkmesh also close by their
  main action. Opening another module closes all sections.
- Under 1400 points, the section is the first tab of the one tab bar. A narrow
  tab bar shows only its icon, with the name in its tooltip. Edit Areas
  Together uses the icon of the area header's Together switch. Custom Light and
  Bake have their own icons.

**Edit Areas Together** opens in its own tab. Right-click the tab and choose
**Move to New Window** for a window. **Move to Right Dock** (the icon at the
right end of its action row) docks it, and **Move to Tab** in the dock moves it
back. The checked areas, page, and edits stay. Moonglow remembers the place for
the next time you use the command. Closing the tab closes the tool, like
**Close**. In the tab, the tool keeps the keys as the section does.

**Sizes.** Folds and dock sizes survive a restart. In a small window, Moonglow
draws docks smaller:

- A side dock is at most two fifths of the window and leaves the middle 490
  points where possible.
- The log is at most half the window height.
- In the narrowest windows, docks shrink further to stay inside.

A large window restores the size. Only dragging a dock edge changes the kept
size, and you can drag at any window width.

**View › Reset Layout** restores the first layout: side docks unfolded at first
widths, the log closed (and at first height when opened), and the remembered
editor places forgotten, so each kind opens as Options › General › Open editors
says ([Tabs and windows](#tabs-and-windows)).

### Narrow and wide windows

Docks and bars give way as the window narrows. Only window width decides this.
Your folds, dock widths, and Outliner seam stay as you left them when the
window is wide again. A narrow window saves none of them.

**Default widths** of a dock whose width you have not set:

- **Right Dock**: 320 points, 280 under 1400 points, and 741 from 2560.
- **Left Dock**: 320 points from 2560 (wider than in smaller windows).

**What gives way**

| Under | Change |
| --- | --- |
| 1500 points | The Left Dock folds to its strip. |
| 1400 points | The Right Dock is 280 points until you drag its edge. A wider dock you set stays, up to two fifths of the window. A clipped palette name shows in full on hover. The [Status Bar](#the-status-bar) also gives way. |
| 1300 points | Compile, Verify, and Test Module show icons only, and Quick Open is at most 300 points wide. |
| 962 points | Both side docks do not fit beside the middle, so restoring one folds the other. Its arrow says "Show the Right Dock in place of the Left Dock". |
| 796 points | The Right Dock also folds, so the middle keeps at least 490 points. If you restore it, it stays until the window is 796 points or wider. |

**Left Dock under 1500 points.** The strip has Module, Resources, and, beside
an area, Outliner. Restore the dock beside the middle with its arrow, a strip
button, View › Left Dock, Ctrl+Alt+1, Show in Module Tree, or Tools › Resource
Browser. The middle gives it room. It stays restored while the window is under
1500 points. From 1500 points, it is unfolded or folded as you left it, and it
folds again if the window narrows again.

In a narrow window, the arrows and View rows say what they do, such as "Show
the Left Dock in this narrow window" and "Fold the Left Dock back to its
strip".

**Keys in a hidden panel.** If the panel with the arrow keys disappears (folded
by width or by you, the Right Dock beside a tab with none, or the Outliner
without an area tab), the keys go to the current tab and stay there when the
panel returns. Choosing another tab of the same dock moves the keys with it. F6
skips folded docks. Restoring a module's tabs changes no dock folds.

**Top Bar.** From 1300 points, the Quick Open field is at most 440
points wide (under 1300, at most 300). As the bar runs short, the field narrows,
then becomes a magnifying glass icon (key in its tooltip). Then, in order,
these go: Compile, Verify, and Test Module, then the Quick Open icon, then New,
Open, Save, Undo, and Redo. All remain in the menus (File, Edit, Build). Ctrl+P
and Help › Command Palette… still open Quick Open, drawn over the middle of the
bar.

**Smallest window.** You cannot make the window narrower than the menus. The
minimum is 420 by 320 points, scaled by Options › General › Interface size
(immediately on change). A window left smaller opens at the minimum. At that
size:

- Both docks are strips, with the middle between.
- The Top Bar has only menus.
- The Status Bar has icon switches and the counts that fit.
- An unfolded Left Dock shows icon tabs, with the Outliner folded to its
  header.

**Wide layout (2560 points or more).** The Module panel is 760 points high over
the Outliner unless you dragged the seam. Moonglow keeps the Right Dock width
you set here apart from the narrower-window width.

- A Right Dock over 560 points wide (by default or by dragging) in **Two
  Columns** has Palette and Preview in the first column, and Properties (or
  Tile Properties) with any tool section under it in the second. Drag the seam
  between them. Each column is at least 280 points. The share is kept per kind
  of editor until View › Reset Layout. **Fold the Right Dock** is at the
  top-right of the outer column.
- Properties hides while nothing editable is selected (empty ground, the start
  location, or several types). In Two Columns, the area gets the column's
  width. In Stacked, the palettes take the full height. In One Tab Bar, the tab
  goes. It returns when something editable is selected. The dock changes only
  after the mouse button is up and the double-click time passes, so the area
  view does not move under a click, double click, or drag.
- **Stacked (Half-Height)** keeps Properties under the palettes at half
  height. F6 stops at each pane. The pane you last press or reach with F6 is the
  one that the strip and View › Right Dock restore.

**One-panel docks** (such as a blueprint editor's Preview) start 549 points
wide, so a creature's pages beside it stand in five 480-point columns on a 3440
screen (560 points would give four). Moonglow keeps the width you set per kind
of editor, apart from the area's two columns.

## The module tree

The **Module** panel lists the module by kind: Areas, Conversations, Scripts,
NUI Windows ([NUI Creator](18-nui-creator.md)), blueprints (Creatures, Doors,
Encounters, Items, Placeables, Sounds, Stores, Triggers, Waypoints), and
Journal and Factions. Each group row has its kind icon (colored with Options ›
General › Colored icons) and, at the right, its item count. **Module
Properties** is at the top. Under the groups is the count of resources that no
group lists.

**Tabs.** The other tab, **Resources**, is
[the resource browser](#the-resource-browser). At the first dock width, the
tabs show words, narrower and closer to the tab edges if needed. In a narrower
dock, beside the four Module buttons and the fold arrow, they show icons only
(a box and a folder), with names in tooltips. The tabs stay in place when you
switch. With a tab focused, Left and Right go to the other tab, and Enter and
Space choose it.

The Module tab bar has **Module Properties**, **New Area** (the Area Wizard),
**Expand All**, and **Collapse All**.

**Filter.** The field under the tab bar narrows every group to rows whose name
or ResRef has all your words, in any order. Case and accents do not count
(`arbol` finds `Árbol`, and `sword iron` finds `Iron Sword`). Every Filter and
Find field of names works this way (palettes, resource browser, lists,
wizards). Group counts show what it finds. **Clear Filter** clears it, and the
tree and Areas well return to their earlier positions. The Filter stays in view
while the tree scrolls.

**The Areas group scrolls by itself.** Areas and their opened objects are in a
well with its own scroll bar. Groups under it stay put, however many areas you
have. The wheel over the well scrolls it, and at its top or foot it scrolls the
tree. Home and End go to the ends of the well when the pointer is over it, and
otherwise to the ends of the tree (also when Areas is closed). Choosing a tab,
selecting an object in an area view, or using the keys scrolls the well to that
area or object and brings the well into view.

**Opened out** (**Open Out**, the default), areas fill the panel to its foot,
with a grip line there as a bar. The other groups (Conversations, Scripts, and
the rest) are hidden, leaving only the areas and the Outliner.

- If all areas fit with the groups shown (few areas), the groups stay shown, as
  with **Fit**, until the areas no longer fit (more areas or a lower window).
  Then the groups hide and the areas stay put. They return when the areas fit
  again.
- If you hid the groups yourself (double-click or **Open Out** on the menu),
  they stay hidden.

To show the groups again:

- **Drag the bar up.** The areas get the height where you leave it.
- **Double-click the bar.** The areas return to their earlier height (fitted if
  they were opened out before).

Only you undo the opened-out state:

- While the Filter has text, the groups stay hidden. When shown, they list what
  the Filter finds.
- If **Areas** is closed, drag the bar up from the panel foot. A label shows
  the **Areas** height in rows. Drag back to the bottom before release to hide
  the groups again. **Areas** stays closed until you open it.
- To show the groups and keep the previous height, click **Show Other Groups**
  under **Areas**. It appears only when **Areas** is closed and the groups are
  hidden.

**Show in Module Tree** on a tab whose item is in a hidden group shows the
groups.

**With the groups shown**, the line is at the foot of the well, over the next
group row. **Fit** sizes the well so every group stays in view: the tree view
height minus one row for each other row (Module Properties, each group, and the
line), in whole rows. It is at least five rows in a low window (scroll for the
groups), and never more than the number of areas.

- Drag the line up to shorten the well, in whole rows, down to five.
- Drag it down to make the well taller, as far as you like. Groups that no
  longer fit scroll on their own under the line (wheel, Home, End, keys).
- **Drag it to the last row of the panel, or double-click it,** to open the
  areas out. Moonglow keeps the earlier height for the way back.
- A height set in a taller window is held to a shorter window.
- Where every area fits, the line stops under the last area.

The Areas group menu has **Areas Group Height**: **Fit**, **As Dragged (N
Rows)** (shown while you have a dragged height), and **Open Out**. Right-click
the line or bar for the same choices. Moonglow keeps the choice across runs and
modules. **View › Reset Layout** opens the areas out again.

Upgrading: Moonglow 5.11 laid out opened-out areas in the tree, with the groups
under the last area. If you updated from 5.11, opened out is now the bar at the
foot, and a chosen height stays. Before 5.11, Fit was the default and was not saved as a choice, so areas
are opened out after that upgrade.

With the groups shown, no line is drawn while the areas fit or the group is
closed. The group row arrow folds the group, and **Collapse All** folds all
groups. While the Filter has text, the well keeps its height. If the results
fit, the line is there only for its double click. A well so tall that the
groups scroll keeps its draggable line.

**Long rows.** Moonglow cuts a row's name and dimmed text with an ellipsis, as
in the Outliner. Hover for the whole text. Area marks (who holds it, *(not in
the area list)*) keep their room after the name, which is cut shorter but never
below half the row. Past that, the marks are cut too.

**Names and ResRefs.** Resources are listed by ResRef, as in Aurora. **Tools ›
Options › General › List areas by name** and **List blueprints by name** each
change one kind:

- Rows are listed and ordered by name, ignoring case and accents (`Árboles`
  beside `arboles`, `Ἀθῆναι` beside `Αθηναι`, and `ёлка` beside `елка`). A
  leading space is kept, as in Aurora, so such a name lists first. An unnamed
  area or blueprint keeps its ResRef.
- With areas by name, area tab titles are the area names.
- The Filter matches name or ResRef.
- A row tooltip shows the name, file name with extension, and tag (where tags
  show).

Further options:

- **Show ResRefs beside names** adds the dimmed ResRef after the name in the
  tree, and shows `Name (resref)` in the palettes, to tell same names apart.
- **Show tags beside names in the module tree** adds a blueprint's dimmed tag
  after its label (after the ResRef, with a dot between, if both show), and a
  placed object's tag after its name, as the Outliner does. A waypoint,
  otherwise listed by tag alone as in Aurora, shows name then tag. The Filter
  then also finds blueprints by tag. It finds placed objects by tag either way.
- **Show file extensions in the module tree** lists blueprints, NUI windows,
  journal, and factions by file name (`guard.utc`, not `guard`). Without it,
  only a resource whose group holds another file with the same ResRef shows its
  extension. Only Journal and Factions holds two types, and a module's own
  `module.jrl` and `repute.fac` differ, though a hand-added `repute.jrl` beside
  `repute.fac` would share. Areas, conversations, and scripts always list by
  ResRef alone.

The Filter finds a resource by its file name with extension (`.utc`), however
rows show it. Dimmed text that does not fit is cut with an ellipsis (hover for
all).

**Typing ResRefs.** A ResRef you type (blueprint name, Copy, Rename, script
name field) takes only letters, digits, and `_`, at most 16 characters, in
lower case, as in Aurora. Other characters typed or pasted are dropped
(`My Chest!` becomes `mychest`). A name the game finds that has other
characters (a hak's `my-tex`, picked with **…**) is kept.

**Language.** Names show in the editing language (**Options › Language**). Else
they show as the game shows them (talk table string), else in another language,
English first. `mg areas` and `mg find` name them the same way.

**Areas not in the area list** are marked *(not in the area list)*. The module
holds the ARE file, but `Mod_Area_list` does not name it (a copy made outside
the toolset can be such an area), so the game never loads it. **Add to the
Module's Area List** (right-click) adds it, and one Undo removes it. `mg areas`
and `mg info` report it too.

**Placed objects.** An area's arrow shows its **Start Location** (only in the
module's start area, see [The Outliner](#the-outliner)) and its objects, kind
by kind in Aurora's order (Creatures, Doors, Encounters…). Tools › Options ›
General › **Hide empty groups in the module tree** hides empty kinds and
groups. Objects sort by name, or tag if unnamed. Waypoints list by tag, as in
Aurora, since names repeat and scripts and transitions use tags. Hover for name
and tag, as in the Outliner.

- Click to select in the area view. The camera and tree stay still, so a second
  click makes a double click.
- Double-click to focus the camera. A third click opens Properties.
- Press `.` to focus the camera on the selection. **F** focuses only from the
  area view, because letters go to the rows.

**Right-click menus** order commands the same way: open or show, change, Cut,
Copy, and Paste, make new, Export, plugin commands, Delete, and Properties last.
The menu of a placed object has:

- **Go To**.
- **Preview** (creatures, doors, items, and placeables, as placed).
- **Open in Moonglow Viewer**, if installed, for those same objects, even when
  the area view hides their kind (visibility does not change).
- **Find in Palette**: shows the object's blueprint in the Palette, as in
  [the view menu](04-areas.md). One object at a time.
- **Go to Destination** and **Go to What Leads Here** (doors, triggers, and
  waypoints, see [Areas](04-areas.md#selecting-and-arranging-objects)).
- **Adjust Location…**: selects the object and opens
  [Adjust Location](04-areas.md). The camera moves only if the clicked object's
  middle is off screen.
- **Copy**: paste in any area with Ctrl+V, at the same height above ground,
  even if its view is closed.
- **Export as Blueprint…**: writes it into an archive as its own blueprint, as
  Add to Palette does, to [import](03-modules.md#import-and-export) elsewhere.
- Plugin commands, then **Delete**.
- **Variables…** (its variables window, as Aurora's list) and **Properties**,
  last, as in Aurora.

Ctrl+click adds or removes a chosen object. Shift+click chooses a listed range.
The area view selects them, and objects selected together in the view are
marked in the tree. Right-click one of several for a menu that starts with the
count ("3 objects chosen"): **Go To** (selects each), **Adjust Location…**,
**Copy**, plugin commands, **Delete** (one undo step), and **Properties** (one
kind, edited together).

**Filtering objects.** The Filter finds objects by name or tag in every area,
opened or not. Matching areas and kinds open as you type and show only matching
objects. A click on their arrow (or Collapse All) closes them until the text
changes.

**Other rows.** On a conversation, script, or blueprint, **Edit** (or a
double-click) opens it. Blueprint menus also have **Preview** (model viewer)
and **Open in Moonglow Viewer**
([Open in Moonglow Viewer](#open-in-moonglow-viewer)). With **Tools ›
Options › Script Editor › Open scripts in the external editor**, a
double-click on a script also opens your own editor.

Drag a blueprint onto an area view to place it, as from the palette.

**Expand All** and **Collapse All** (icons on the Module tab bar, and on the
palettes) open and close every group at once. While the tree or a palette has
the keys, **Ctrl+Shift+Right** and **Ctrl+Shift+Left** do the same (Options ›
Keyboard, under Module Tree and Palettes). Collapse All also closes opened
areas and their kinds. Expand All leaves them closed, since an area can hold
hundreds of objects.

**Area menu.** **View** opens the area in 3D or brings its tab to the front.
**Properties** opens [Area Properties](04-areas.md#area-properties).
**Edit Areas Together…** lets you change several areas at once.
**Fields** shows the raw `.are` and `.git` fields.
**Placeables** lets you make placeables static or dynamic.

Script, area, conversation, and blueprint menus have **Find References** and **Rename…**
([Modules](03-modules.md)). Every resource menu has **Edit Copy…**, **Export**,
and **Delete…**. Export has:

- **Export…**, **Export as Files…**, and **Copy to Scratch Folder**.
- Areas: also **Export Model Files…**, **Export Minimap…**, and **Export
  Minimap with Map Notes…** ([Minimaps](04-areas.md#minimaps)).
- Conversations: also **Export as Ink…**, **Export as Twine…**, **Export as
  Text…**, and **Export as CSV…**.

**Several resources.** Ctrl+click adds or removes a row, and Shift+click chooses
a range. A click alone chooses one row again. Right-click a chosen row for a
menu that starts with the count ("3 resources chosen"):

- **Edit N Together**: one Properties window for blueprints of one kind, or the
  Edit Areas Together section for areas.
- Areas: **Placeables › Make Placeables Static** and **Dynamic**.
- **Export** (**Export…**, **Export as Files…**, **Copy to Scratch Folder**).
  Areas add **Export Minimaps…** and **Export Minimaps with Map Notes…** (a
  `NAME.png` per area, [Minimaps](04-areas.md#minimaps)). Conversations add the
  four story exports.
- Plugin commands, if all are one kind.
- **Delete…** (also the Delete key on a chosen row).

Mixed kinds also have Export and Delete….

**Conversation exports.** **Export as Ink…**, **Export as Twine…**,
**Export as Text…**, and **Export as CSV…** (one or several conversations) ask for a folder. Each conversation
becomes its own file named by ResRef (`gate.ink`, `gate.twee`, `gate.txt`,
`gate.csv`), exactly as the editor's [Export](06-conversations.md) writes it,
including unsaved changes. Moonglow lists existing files once. **Replace N**
replaces only the listed files. **Skip Those** keeps them and writes the rest.
**Cancel** writes nothing. If another file appears while you decide, Moonglow
keeps it. The log shows the destination, count, and any errors. On the
[command line](11-command-line.md), use `mg dialog-export --to`.

**Edit Copy…** copies a resource under a new ResRef (a free one is offered).
For a blueprint or area, it also asks for a Tag: the original's for a
blueprint, or the ResRef for an area (following the ResRef until you edit the
Tag). An area copy includes everything placed and joins the area list. One Undo
removes the copy.

**Delete…** (or the Delete key, on the row under the pointer) asks first, and
Undo restores it.

- An area goes with its placed objects and leaves the area list.
- A script goes with its compiled script.
- A NUI window goes with its settings and two scripts.
- A script with unsaved editor text is named in the question. Undo restores the
  text as typed.
- You cannot delete the module's start area. Move the start location first.

Moonglow changes nothing that names the deleted item. Before you answer, the
window lists what names it: places (a creature's OnSpawn, a door's
conversation, a blueprint's placed object, module events), script strings that
spell its name, and, for an area, doors and triggers elsewhere that lead to its
objects by a tag unique to that area. **Find References** opens the full list.
For a blueprint with placed objects, the window lists them and offers
([Blueprints](05-blueprints.md#the-right-click-menu)):

- **Delete, Keep Instances**.
- **Delete with N Instances** also removes placed objects in one step. The
  count excludes read-only areas, inventories, and stores. It updates if
  area claims change while the window is open.
- **Cancel**.

With several rows, one step deletes them all. The start area and protected
project areas are excluded, and the window says so. Delete a protected area
alone, and Moonglow asks.

Right-click a group (Areas, Scripts, Creatures…) or one of its resources for
**New …** (the group's wizard, or New Script or New Conversation, as in the
Wizards menu).

### Raw fields view

The raw fields view lists and edits every field of a resource. Numbers that are
rows of a game table show the row name, with a list to choose by name:

- Area music and ambient sounds.
- Creature race, classes, feats, and spells.
- Item base item and properties.
- Item property subtype, cost table, value, parameter, and parameter value,
  each from the table that the other property fields name (Ability Bonus,
  Strength, +2).
- Object appearance.
- Trap type.
- Loading screen.
- Base items a store buys or will not buy.

Object factions show module faction names, conversation animations show as on
the Other Actions page, and creature skills and store pages are named in their
lists. StrRef numbers, including a palette's `STRREF`, show the talk table
text. A faction of 0 (in a blueprint or an area's object) is marked as the
player-only PC faction, which Verify warns about (not for triggers). In a
terminal, `mg gff --names` names these numbers, with `--module` for factions.
`mg find --where` and `mg areas --set` take a row label or name instead of a
number.

### Keyboard in the module tree

A click on a row gives the tree the arrow keys (a click in the palette gives
them to the palette). A thin outline shows the pane with the keys. The tree
keeps them until the pointer is in an area view, where they move the camera.

- Up and Down move by row. Page Up and Page Down move by a page (visible rows,
  less one). Home and End go to the first and last rows.
- Right opens a row (group, area, or kind), then goes to its first row. Left
  closes it, or goes to its parent.
- Enter opens the area, script, conversation, or blueprint, goes to a placed
  object in its view, or opens or closes a group or kind.
- **Type a name** to go to it, wherever the pointer is. Quick letters combine
  (`shopt` goes to `ShopThing`), and spaces count (`beggar's nest: t`). Case
  and accents do not. A one-second pause restarts. A repeated letter goes to
  the next match, as in Aurora's tree and the conversation tree. Matching
  uses visible names: groups, resources (area name when listed by name, else
  ResRef), kinds, and placed objects (waypoint tags). Meanwhile, camera letters
  (W, A, S, D…) do not move the camera until the pointer is back in an area
  view.
- F2 renames and Delete deletes the resource under the pointer, or else the row
  at the keys, after asking. The question takes your typing, Escape, and Enter
  (**Delete** in Delete questions). Afterward, the tree keeps the keys: at the
  renamed row, or after deletion, at the next row, previous row, or group.
- On a placed object, Delete deletes it (Undo restores it, and the keys go to
  the next row). F2 does nothing, since its name and tag are in Properties.

**Find.** Ctrl+F (**Find**, under Script Editor in **Options › Keyboard**) goes
to the Filter. Escape clears it, and Escape again returns to the rows. Down
goes to the first match. In the rows, Escape returns the keys, and the current
row is marked and scrolled into view. The palette search does the same. So do
the **Find** fields of the hak editor, tileset editor, and tiles palette (Down
chooses the first table row or goes to the first list row) and of the
Appearance Gallery (Down goes to the first picture). Prefabs has no search. Use
a click or F6 to give it the keys.

## The Outliner

While an area tab is in front, the **Outliner** under the Left Dock tabs lists
the area's placed objects by kind, in the order of the area view's Show
toggles: Creatures, Doors, Encounters, Items, Placeables, Sounds, Stores,
Triggers, Waypoints. Each kind has a count and an **eye**. The module's start
area has a **Start Location** row first. The header names the area and has
**Expand All** and **Collapse All** (their Options › Keyboard keys work while
the Outliner has the arrow keys).

**Filter by name or tag** searches this area's objects. Type any part of a
name or tag. Words can be in any order. The filter ignores case and accents.
Matching kinds open and show a count such as **3 of 42**. Each area keeps
its own filter, separate from the module tree.

Press **Ctrl+F** with the arrow keys in the Outliner to focus the filter.
**Down** moves to the first match. **Escape** clears the filter and restores
your open and closed kinds. Press it again to return to the rows.

**Eyes** are the Show toggles of the area view. Click an eye to hide that kind:
the eye is struck through, the row turns gray, and the header toggle goes off.
Click again to show. The header toggle and the eye stay in step, in every area
view. A hidden object cannot stay selected.

**Start Location** (where players start the module) appears above the kinds
when the filter is empty.

- Click to select it in the view, as clicking its marker does. Ctrl or Shift
  leaves the selection as is. The camera stays. Its Properties and
  [Adjust Location](04-areas.md#show) follow as for the marker.
- Double-click or Enter goes to it, as **Go to Start Location** does.
- Its menu has **Go To** and **Adjust Location…** (not in an area that another
  builder holds, where you cannot move it, as in the view menu).
- The row eye and **Show Start Location** on the area header control the marker
  in every view. Hiding it clears its selection, and selecting the row shows it
  again. The row is marked while the view has it selected. Arrow keys pass
  through it like a kind row.
- The module tree also lists it, first under its opened area, with the same
  click, double click, and menu. If the area tab is closed, a click opens it
  with the start location selected. The Filter leaves it out, as it lists only
  found objects.

**Kinds** open with a click on the row or arrow and list each object with its
name and gray tag (cut with ellipses in a narrow dock, hover for more). An
empty kind has no arrow. Kinds start closed, except the selected object's kind.
Selecting an object in the view reveals its row if it passes the filter.

**Selecting.** Click a row to select the object. The camera stays. In Select
Tiles, a click returns to objects, as a view click does. Ctrl+click adds or
removes, and Shift+click selects a listed range (from the object last selected
in the view, if you selected one since). Going to or selecting an object of a
hidden kind, from the Outliner or module tree, shows that kind everywhere.

Double-click a row to focus the camera on the object, and click a third time
for Properties. Right-click for the
[placed object menu](#the-module-tree) of the module tree. Filtering keeps
your selection in the area. Commands on a selected row affect only selected
objects that match the filter.

A click on a row gives the Outliner the arrow keys:

- Up and Down move by row, Page Up and Page Down by a page, and Home and End to
  the ends.
- Right and Left open and close a kind.
- Enter selects the object and moves the camera to it. `.` focuses the
  selection without clearing the Outliner.
- Letters go to the next matching name.
- Delete removes the row's object and any matching objects selected with it.
  After deleting several, move the pointer or use the arrow keys to choose
  another row.
- Escape returns the keys.

F6 reaches the Outliner after the Left Dock tab.

**The seam** between the Left Dock tabs and the Outliner is draggable. At first
it is 496 points from the dock top, and Moonglow remembers where you leave it.
In a short window each side keeps a few rows, and the seam returns when the
window grows. In the shortest windows, the Outliner gives way first, folding to
its header (with Expand All and Collapse All) while the panel above keeps its
Filter and five rows. **View › Reset Layout** restores the seam.

**Folding.** The chevron at the right of the Outliner header folds it to that
bar at the foot of the dock, so the module tree gets the full height (useful
for long area lists). Click again to restore the previous height. One fold
applies to every editor with an Outliner (area, conversation, 2DA, NUI window,
tileset, hak, and Faction Editor) and is saved. **View › Reset Layout** or the
Outliner button on the folded dock strip unfolds it. While folded:

- The module tree follows the area selection again (see
  [The module tree](#the-module-tree)).
- F6 skips the Outliner.
- If it had the arrow keys, the panel above gets them.

In a dock too short for rows, the chevron is dimmed until the window is taller.
Where the Outliner is alone in the Left Dock (for example, a 2DA, tileset, or
hak with no module or Resource Browser open), its header holds the dock's fold
button instead.

**When it shows.** The Outliner follows the active middle tab. Areas,
conversations, 2DAs, NUI windows, tilesets, haks, and the Faction Editor each
have one. This section describes the area Outliner unless stated.

- Under 1500 points, the dock and Outliner fold into a strip, and its Outliner
  button restores them ([Narrow and wide windows](#narrow-and-wide-windows)).
- Beside another tab (Module Properties, script, blueprint, or no area open),
  the Left Dock holds only its panel, at full height.
- With **Open editors: As Floating Windows**, a tool window leaves the Outliner
  as the area under it has it.
- The module tree also keeps each area's objects under its row.

**NUI windows.** On the Design page in the Editor view, the Outliner shows the
window as a tree ([NUI Creator](18-nui-creator.md)). The header names the
window and has Expand All, Collapse All, and Outliner Actions, over Find a layer
or ID… and the rows. Its seam is separate, at first 416 points from the dock
top. The Right Dock then holds the window's Components, Properties, and
Bindings, top to bottom.

## Tabs and windows

A **document tab** shows:

- Its kind icon (area, script, creature, or the tool icon for Module
  Properties, the manual, or a plugin panel).
- Its name.
- A **dot** for unsaved changes. It marks a typed script not saved into the
  module. It marks a hak, 2DA, tileset, or talk table not saved to its file.
  It marks an area, conversation, blueprint, or Module Properties changed since
  the last module save. Saving or undoing to the saved state removes it. For module resources,
  the dot appears at once but clears a moment after changes stop, when Moonglow
  compares with the saved copy.
- A **close button**: always on the front tab of a group, and on hover
  elsewhere. Its room is kept, so names do not move.

A screen reader says the name and, with the dot, "modified". The window title
keeps its star for unsaved module changes.

**Crowded bars.** Names shorten in the middle, keeping the start, end, and whole
extension (`at_m1q4c_m1q_001.nss` reads `at…01.nss`), to about eight letters at
least, with the full name in the tooltip. Past that, the bar scrolls with the
wheel, and the front tab scrolls into view.

**Editor groups** place tab groups side by side in the main pane.

- **Split Editor** (button at the right of the focused group's tab bar, shown
  when the group has more than one tab, **View › Split Editor**, or Ctrl+\\)
  moves the front tab into a new right-hand group with half the room and
  focuses it. With two or more groups, it moves the tab to the next group, or
  from the last group to the one before.
- Drag a tab to a group side to make a group, or into another tab bar to move
  it.
- The focused group has an accent line over its front tab, and the others a
  gray line. The docks follow the focused group's front tab, and tab keys act
  there.
- Closing a group's last tab removes the group, and its neighbor takes the
  room. With all tabs closed, the pane says no area is open.
- Groups are saved with the module's open tabs.
- **F6** treats the editor area as one pane: the focused group's front tab.

**With no area open**, the pane offers **Area Wizard…** and **Go to Start**
(opens the start area at the start location, grayed with no areas). Open an
area by double-clicking it under Areas, or with [Quick Open](#quick-open). Side
panes keep their widths.

### Moving an editor to another monitor

1. Right-click a tab and choose **Move to Desktop Window**. To keep several
   tabs together, choose **Move Group to Desktop Window** (in a split floating
   window, this moves the whole window).
2. Drag the new window by its system title bar to the other monitor.

You can move an area, script, viewer, or other editor. Welcome and No Area Open
stay in the main window.

- The editor keeps its changes, and opening the same resource brings it
  forward.
- The Module tree, Palette, and Outliner stay in the main window.
- A NUI design takes its split source along. To move only the source, use its
  tab.
- To see an area or model animate on one monitor while you edit on another,
  turn on **Keep animating behind other windows** in
  [Options › Area](10-options.md#area).

To return windows:

- **Dock Back** on a desktop tab menu returns that window. If its original
  group is gone, look in the main pane.
- **View › Bring All Editors Back** returns all of them, for example after you
  disconnect a monitor. **View › Reset Layout** does too.
- Closing a desktop window closes its editors. Answer unsaved work questions as
  when you close tabs.

Moving to the desktop does not change **Open editors**. On reopening a module,
remembered editors open inside the main window. **Move to New Window** and tab
dragging still arrange editors within Moonglow.

### Where editors open

Areas always open as main pane tabs. Everything else (blueprint and object
editors, scripts, conversations, Module Properties, Faction and Journal
Editors, read-only resources, this manual, Options, and plugin panels) follows
**Options › General › Open editors**:

- **As Tabs** (new installations): a tab in the last clicked group.
- **As Floating Windows**: a window sized for its content over the area, which
  stays put.

Model views (a blueprint's Pop Out, the palette Preview, a tile's model)
always open in their own window, to sit beside their editor. Tile Properties is
not a window: it is the lower Right Dock section while Select Tiles is on
([Areas](04-areas.md#tile-properties)). Palettes are not a tab: they are a Right
Dock panel.

**A kind you move opens where you last put one.** For each kind (scripts,
conversations, the Faction Editor, and so on):

- Drag a window by its tab into the main pane beside the area tabs, and the
  next opens as a tab there.
- Drop it on a side of the main pane, and it becomes a split pane (left, right,
  top, or bottom). The next one splits off that side at the same size. Moved to
  the side of the area group, the next opens in the group there.
- Drag a tab out, or choose **Move to New Window**, and the next floats.

This works in either mode and is saved until **View › Reset Layout**. With tabs,
a tab moved to a window is kept as "goes to a window", and a tab's group is
kept only when you moved it (drag or Split Editor), not when groups changed
around it. With windows, floating is the default, so Moonglow does not save it.

**Scripts gather in one window.** With a script window open, another script
becomes a tab of it. **Options › Script Editor › Open scripts as tabs of one
window** (on by default) controls this. Off, each script has its own window.

**A module reopens with its tabs** (areas, scripts, blueprints, conversations,
side editors, and tools), in the same panes and windows, split as before, with
the same front tabs. Each view is restored:

- An area's camera.
- A script's scroll position, cursor, and bookmarks.
- A conversation's selected line, bookmarks, and folded branches.
- The talk table line.
- The page of a Properties window.

Set this in Options › General ([Modules](03-modules.md)).

### Floating windows

**Size.** A window opens at the size the last window of its kind had. Each
editor kind, and each blueprint type, has its own size (a waypoint's Properties
do not take an encounter's). Moonglow also keeps a dragged size. A window never
opens larger than Moonglow's window.

A window has a border, rounded corners, a shadow, and a top **bar** with:

- The **Collapse** arrow, which folds the window to its bar (**Expand** opens
  it).
- The window's tabs.
- **Minimize**, **Maximize**, and **Close Window**, at the right.

Tab reaches the arrow, tabs, and then Close Window. Close Window closes the
window and its tabs, and a tab that asks before closing still asks. **Closing a
window cancels its changes (as Aurora)** in Options › General decides whether
changes are kept.

**Split windows** have a bar per pane, with **Close Pane** in place of Close
(Shift changes nothing). Right-click Close to close the whole window. Tabs never
run under the buttons. In a narrow window, they shorten and then scroll. The
minimum width is 235 points (buttons and one tab).

**Moving and resizing.** Drag a window only by its bar, unless Options ›
General › **Move windows by dragging anywhere in them** is on. Resize by the
bottom right **grip** or any edge or corner. The grip is lit where a drag takes
it.

**Maximize** over the whole Moonglow window, under the Top Bar, with any of:

- A double-click on the window's tab or bar (again to restore).
- **Maximize** and **Restore** on the tab menu, or the button before Close
  Window (its icon shows which it does).
- **Ctrl+Shift+M** (Maximize Window in Options › Keyboard) for the front tab's
  window. Without one, the command is grayed with "No floating editor window is
  open".

This works for any window, including a tab dragged out of a pane (such as
Module Properties). A maximized window stays full when Moonglow resizes. Docked
tabs have no Maximize.

**Minimize** (the dash, also on the bar and tab menus) hides the window and
keeps its tabs and contents. The Status Bar shows a **chip** for it
([The Status Bar](#the-status-bar)). Restore it with a click on the chip (same
place and size, in front, with the keys), by opening anything in one of its
tabs (module tree, Quick Open, Go to Definition…), or by opening a script while
the script window is minimized (the script joins it). The chip menu has
**Restore** and **Close Window** (closes its tabs, restoring the window if a
tab asks first). Minimized windows stay minimized when the module reopens.
**View › Reset Layout** restores them all. **Collapse** is the other way to make
room: it folds the window in place.

**Pane sizes** are saved per editor kind, also after restarts: the right pane
width (an area's Properties, a script's Reference) and the bottom pane height (a
script's Compiler, Help, Bookmarks, and Search Results).

### Dialogs

A dialog is a question, a picker (such as Select Portrait), or a wizard. It
opens centered in the main window, whichever docks are open, and never exceeds
it. In a short window, its
body scrolls so the title row and buttons stay reachable, and it can cover what
is behind (also the Welcome page title). The body has 12 points of padding.

**Title row.** Drag it to move the dialog. Dragging elsewhere does nothing.

- A dialog that Escape closes (Build Module, Rename, About) has **Close** at
  the right of the row, after its own buttons in Tab order. Select Portrait and
  Select Texture have it too, and it is their Cancel.
- A dialog answered only by its buttons (a question, a wizard) has none.
- Foldable dialogs (most that Escape closes) have an arrow at the left:
  **Collapse** and **Expand**.
- A job window (progress, or a plugin's question) has the row but no Close.
  Answer it with its Cancel.

**Footer.** Every dialog has one, under a rule. At the left is a note, count,
or setting check box, such as **Don't ask when nothing else names them** (Delete
from Module), **Always do this** (Open Directory as a Module), or **Don't ask
again** (Close Moonglow?). At the right are buttons: the main action first
(accent fill, with **< Back** before it in a wizard), then other actions, then
**Cancel** or the leaving button (**Done**, **Later**, **Close**). A dialog with
a title row Close (Publish to NWSync) has no second Close in the footer.

**Enter** presses an enabled main action, also from a one-line text field.
**Escape** cancels or closes. A plugin message with only OK closes with either.

**Enter does not press** actions that grant trust, override protection,
overwrite, or quit. Click them, or Tab to them and press Enter or Space:

- **Close Moonglow** (Close Moonglow?).
- **Change It Anyway** (Protected Area).
- **Save Anyway** (Areas Not Yours and Before Saving).
- **Replace N** (Files Already in the Hak).
- **Allow All** (This Project Comes with Plugins).
- A plugin's Remove and Replace.
- **Allow and Run** (Run a Project Command?).
- **Yes** (a plugin's yes or no question).
- **Keep Moonglow's** (Changed Outside Moonglow).

**Front window first.** A job window or plugin question over a dialog takes
Enter and Escape. A picker opened from a dialog takes keys first. In a
scrolling dialog, Tab scrolls to the focused control. Only job windows, plugin
questions, the talk table question, and Before Saving dim what is behind.

### Escape

Press **Escape** to dismiss the front dialog or cancel an edit. If a menu,
list, picker, or Quick Open is open, Escape closes it first. For example,
closing a picker leaves its Properties window open.

In **Properties** and **Options**, Escape acts like **Cancel**. This
also works in a docked tab at the front of its group in either editor
mode. A floating model window closes when the pointer is over it.
Escape leaves ordinary tabs open, including scripts, conversations,
side editors, and docked model views.

**Which editor responds?** Look first at keyboard focus. A field you
clicked or reached with Tab has focus. Otherwise, the last click
determines which editor handles Escape.

- If a floating script has focus, a Properties tab under the pointer
  stays open.
- If a docked Properties tab has focus, Escape cancels that tab even
  with the pointer over a different tab.
- The pointer picks the docked tab only when no field has focus and
  the last click went to a dock, a bar, or a tab without OK and Cancel.
  A window in front can still take Escape first.

**While typing**. In a text or number field, Escape cancels the window
or tab immediately and discards what you typed. To keep the change,
click elsewhere or press Tab in a single-line field.

- A search or filter field handles Escape first. Examples include the
  module tree's Filter and the inventory's Find.
- In Properties, Escape clears a search and leaves the field. Press
  Escape again to cancel the window.
- In a dialog or list, Escape clears the search. Press it again to
  close the dialog or list. This applies to Open Script, wizard Find,
  Open 2DA, the Area chooser, Command Palette, and Filter in long lists.

**While placing or dragging**. With the pointer over the area, Escape
drops a blueprint, paste, or terrain brush and keeps the window open.
While you hold a mouse button down, Escape cannot close the editor.

**Recovering a change**. One **Edit › Undo** restores a canceled
Properties edit, including Module and Area Properties. Unapplied
Options changes are lost. If Escape undoes changes, the log tells
you what happened. With the log closed, look in the Status Bar for
a message such as "Escape canceled Module Properties: its changes
are set back. Edit › Undo brings them back." If nothing changed,
there is no message.

### Closing tabs

Right-click a tab for:

- **Rename…** (module area, script, conversation, or blueprint): renames it
  everywhere the module names it (an area with its instances and area list
  entry), and the tab.
- **Move to New Window**.
- **Close**, **Close Others**, **Close Tabs to the Right**, and **Close All**,
  last, on its group or window.

A middle click closes a tab. A window with **OK** and **Cancel** closed by its
close button, a Close command, or Ctrl+W keeps its changes, like OK. With
**Closing a window cancels its changes (as Aurora)** on, it acts like Cancel.

**Tab keys** act on the focused editor group or a focused multi-tab window:

- Ctrl+W or Ctrl+F4 closes the front tab. File › Close (closes the module) has
  no key until you set one. In Aurora, it is Ctrl+F4.
- Ctrl+Tab and Ctrl+Shift+Tab cycle tabs. With Options › General **Ctrl+Tab
  goes to the tab used last**, they follow recent use while Ctrl is held: one
  press goes back, and another returns.
- Ctrl plus a digit goes to a tab by number
  ([Keyboard shortcuts](#keyboard-shortcuts)).
- Ctrl+Shift+T reopens the last closed tab. Moonglow keeps twenty and skips
  tabs whose area or script is gone.

**Save questions.** A hak, 2DA, tileset, or script with unsaved changes, or a
talk table with lines changed in its editor (also while it shows `dialog.tlk`),
asks **Save**, **Don't Save**, or **Cancel**. Close All asks for each in turn,
and Cancel keeps that tab and the rest open.

Closing Moonglow, File › Exit, File › Close, and opening another module ask the
same for each unsaved hak, 2DA, or tileset, by name, after the module's own
question. That question's **Don't Save** drops only module changes. **Cancel**
anywhere closes nothing.

If a save fails, the question and the editor (also the talk table's) say why,
and the editor stays open. Fix the cause (for example, a file added to a hak
that is gone from disk) and **Save** again, choose **Don't Save**, or Undo the
change. A failed module save asks again and says why. A hak, 2DA, or tileset
open when another module opens stays open.

Closing a tab or window never loses work: each change is part of the module
(and undoable) as soon as you make it. **Save** writes the module.

### The module tree follows the tab

When you choose a tab (click, Ctrl+Tab, Ctrl+Page Down, Ctrl plus a digit, or
open it from the tree, a script field's Edit, or Find References…), the tree
marks its resource row, opens the group, and brings the row into view. This
covers areas, scripts, conversations, blueprints, NUI windows, journal, and
factions.

- Placed object Properties mark the area. Module Properties marks its top row.
- A tab of several resources chooses each, as Ctrl+click would, and shows the
  first.
- The keys stay with the tab. A visible row stays put, and a hidden one moves to
  the middle with the following rows in view.
- A tab that comes forward because the one before closed was not chosen (an
  area, or Properties opened from the tree): the tree stays. The row in hand
  stays marked while a tab of its resource is open.
- The first click in a just-opened tab that the tree already went to does not
  choose it again.
- Rows you chose in the tree since (to delete or export) stay chosen.
- A chosen tab whose row the Filter hides is listed anyway until the Filter
  text changes.

With Options › General › **Show the tab chosen in the module tree** off, the
tree stays put and only the front area is marked, as in Aurora (whose other
editors are dialogs). **Show in Module Tree** on the tab menu still goes to the
row and opens an area to its objects.

**Selected objects.** An object selected in the area view or
[Outliner](#the-outliner) is marked in the tree. When the Outliner is shown (an
area tab in front and the Left Dock unfolded), it follows the selection, and
the tree stays put: it does not open the area or scroll. What counts is the
dock as drawn:

- A narrow-window folded dock shows neither, and the tree does not catch up
  later.
- A dock you unfolded by hand in a narrow window shows the Outliner, and the
  tree stays still, even if you had folded it yourself
  ([Narrow and wide windows](#narrow-and-wide-windows)).

Without the Outliner (another tab in front, or the Outliner folded by its
chevron, see [The Outliner](#the-outliner)), the tree follows from your next
selection. Folding the Outliner does not move the tree.

- An area opened out in the tree opens the object's kind and shows its row (a
  visible row stays, otherwise it centers).
- A closed area opens to the object, as in Aurora, unless Options › General ›
  **Show the object selected in an area in the module tree** is off. Then the
  tree goes to objects only in already opened areas.

Actions in the tree (click, keys, Go To) move it either way.

### Undo and redo

**Undo and redo** cover every change in every editor, without limit: typed
fields, moved objects, painted tiles, and compiled scripts.

**File editors** (hak, 2DA, tileset, talk table) keep their own steps, with
Ctrl+Z, Ctrl+Y, and Ctrl+Shift+Z (or your keys) while the pointer is over them.
A 2DA also takes them while the keys are in its grid. These keys never undo the
module there.

**Edit › Undo and Redo** and the Top Bar buttons act on the editor you are
working in: the one the pointer came from straight to them, or else the last
one you clicked or typed in (docked or windowed, its tab in front). After a
click in the module tree, an area, the log, or the Status Bar, they act on the
module again, whatever tab is in front. Passing over a view on the way to the
Top Bar does not make it your working view.

With the pointer on the Top Bar, Ctrl+Z does what its Undo says. Elsewhere it
follows the pointer: over the module tree, it undoes the module, even while the
Top Bar Undo still acts on your last clicked editor (for example, after you
clicked its Find field without typing).

Where an editor names its steps, so do Undo and Redo ("Undo Add files" in a hak
editor, "Undo Empty 1 cell" in a 2DA). Tileset and talk table editors say plain
Undo. An editor with nothing to undo grays them and does not act on the module.

A Find field undoes its own typing after you type. Clicked but not typed in, it
has nothing, and Undo belongs to the editor. Likewise, fields elsewhere leave
Undo to the module.

A **script editor** keeps its own text steps. While it has the keyboard,
Ctrl+Z, Ctrl+Y, your Options › Keyboard keys, Edit › Undo and Redo, and the Top
Bar all act on the script ([Scripts](07-scripts.md)).

### Colors

A color swatch (area lighting, a light, a NUI color, Options colors) opens a
picker:

- The copy button copies the values (`158, 151, 211`).
- **Paste Color**, or **Ctrl+V** with the picker open or the pointer on the
  swatch, takes `158, 151, 211`, `#9e97d3`, `rgb(158, 151, 211)`, or values
  from 0 to 1.
- The hex code field beside Paste Color follows the picker. Type or paste a
  color there.
- The swatch's right-click menu has **Copy Color** and **Paste Color**.

## The palette

The **Palette** panel of the Right Dock is Aurora's palette. Choose:

1. A blueprint type from the icon row (two rows in a narrower dock, or a
   dropdown of names under 300 points wide, as in a window under 1400).
2. **Standard** (game blueprints) or **Custom** (module blueprints).
3. A blueprint from the categories.

Then click in an area to place it ([Areas](04-areas.md)).

- The **Tiles** type shows the tileset brushes. The area view **Terrain** tool
  shows this type.
- While area view **Paint** is on, a **Brush** section under the placeables list
  names the brush's blueprints, each with **×** to remove it.
- The last three types are **Prefabs**, **Lights** (the game's invisible
  lights, placed where you click), and **Start Location** (where players enter
  the module, placed where you click).

**Preview tab.** It is Aurora's Preview window for the chosen blueprint: name,
tag, resref, comments, a few type fields, an item's inventory icon, and a
store's stock by page. Creatures, doors, items, and placeables show in 3D under
the fields, with the model viewer's header row and info line. Beside a
blueprint's own editor, the Preview shows that editor's model
([The docks](#the-docks), [Blueprints](05-blueprints.md)), and Tools › Preview
brings up that Preview.

- **Tools › Preview**, or the Preview button on a folded dock strip, brings it
  forward beside any tab.
- It is drawn only while in front, and then shows whatever the palette has
  chosen. Choosing a blueprint does not switch tabs.
- While the blueprint stays chosen, it keeps its camera, animation, Pause or
  Play, and Lights, even while hidden. A new choice resets them.
- Escape over the Preview or palette keeps the blueprint in hand. Only over the
  area does Escape drop it.

**One picture per model.** Moonglow draws a 3D view once per frame. If the same
blueprint or model is already in a tab (its model tab, a floating editor with
its Preview, or a read-only model), that tab draws it, and the Preview shows the
same picture, fitted, under "The same picture as the other preview of this
model." Both include unsaved edits, and drag or wheel on either moves the one
camera. Animation, Play, and Lights are in the tab's header row.

After a palette click, arrow keys move through rows and open and close
categories ([Blueprints](05-blueprints.md)). Tools › Options › General › **Hide
empty categories in the palettes** hides empty ones
([Options](10-options.md#module-tree-and-palettes)).

**Galleries.** The **List** and **Gallery** buttons over the list show names or
pictures ([Blueprints](05-blueprints.md#palettes)). The tiles palette has the
same switch for terrains and features
([Areas](04-areas.md#painting-terrain)).

**Tools › Appearance Gallery** shows pictures of placeables, creatures, doors,
and waypoint flags. In the Placeables or Waypoints palette, **More › All
Appearances…** opens the gallery for that type. **Find** narrows the pictures
by name. Use the arrow keys to see each model in **Preview** and its details
in **Appearance**. See [The Appearance Gallery](05-blueprints.md#the-appearance-gallery).

## The resource browser

The **Resources** tab of the Left Dock lists every resource in the game's load
order (game files, haks, override, and module), with its source layer. Show it
with **Tools › Resource Browser**. With no module open, the dock has only this
tab. Click **Module** to return to the tree. The dock keeps your last tab while
Moonglow runs.

**Controls**

- **Type**: a type-ahead filter with check boxes for one or several resource
  types, **Clear All**, and **Select Matching**.
- **Name**.
- **Overridden copies**.

A count line shows listed of total ("12 of 113538 resources", plus overridden
copies). Each row has a kind icon, name, and layer. In a narrow dock, the name
wins: the layer is cut with an ellipsis, then dropped. A long name is cut in the
middle (`act_q2dji…stone.nss`) to keep its distinguishing end. Hover for both
in full ("portraits.2da from hak:low, overridden by hak:top"), or widen the
dock.

A symbolic link in `override` or `development` is read like a copied file.
Moonglow does not follow links to folders.

### View, copy, and save

Double-click a resource (or press Enter) to view it read-only in a tab or
window: GFF as a field tree, 2DA tables, scripts and text, pictures and sounds
as in the hak editor Preview, and models and blueprints with **Preview** in the
model viewer. You can copy it to the module or save it (**Save As…**, also on
the list menu). A compiled model shows as its source text, and **Save as
Text…** saves that. **Open in Moonglow Viewer** shows a model, walkmesh,
texture, or blueprint in the Viewer
([Open in Moonglow Viewer](#open-in-moonglow-viewer)). The row menu starts with
**Edit** for module resources with an editor, and otherwise **View**.

### Export

**Select files.** Click a row. To add or remove a row, use Ctrl+click
(Command+click on macOS). To select a range, use Shift+click. If you change
a filter, toggle **Overridden copies**, or click **Refresh**, select the files
again. **Refresh** reads the load order again.

**Choose which files to save.**

- **One file.** Right-click the row and choose **Save As…**. You can change
  the file name. For a compiled model, **Save as Text…** saves its source text.
- **Selected files.** Right-click a selected row. Check the selection count
  and choose **Export Selected as Files…**.
- **All listed files.** Set a type or name filter. Click **Export N as Files…**
  on the tab bar. This includes all visible overridden copies.

**Models as text** converts all compiled models in a batch, including dependencies.
Other files keep their original bytes. Look below **Overridden copies** when
the list contains models. If you select a model, you can also change this
setting on the row menu. If a conversion fails, the export stops before it
writes that model. The log identifies the file.

**Export with dependencies.** Dependencies are the files that a resource uses.

1. Select one or more models (MDL), materials (MTR), or texture information files (TXI).
   You can include other file types in the same selection.
2. Right-click a selected row and choose **Export Selected with Dependencies…**.
3. Check **Selected** and **Dependencies** for the files and their source layers.
4. Check **Missing** for references that Moonglow could not find.
   **Unreadable** lists files that Moonglow found but could not check.
   These files can have more dependencies.
5. To omit dependencies from the game installation, clear **Include game dependencies**.
   This keeps any game files that you selected.
6. Check the file count. Click **Choose Folder…** and select the destination.

Moonglow reads each selected copy from its layer. It uses the current load order
for references. For example, a model from a lower hak can use a texture from a
higher hak. Moonglow exports a shared texture only once.

The search includes walkmeshes, supermodel files, emitter chunk models, material
textures, named shaders, and textures in TXI files. It does not follow shader
includes, SET files, or 2DA tables.

All batch exports skip the game's `dialog.tlk`. Export it from the Talk Table
tab. If files exist in the folder, you can choose **Replace N**, **Skip Those**,
or **Cancel**. You can also cancel the export in the progress window.

### Overridden copies

A resource in several layers (a portraits.2da in two haks, or a texture in a
hak and the game) is listed once, for the copy the game reads, with each
overridden copy indented and dimmed under it ("hak:low, overridden by
hak:top"). For an overridden copy you can:

- **View** it (a 2DA shows from that layer down).
- Copy it into the module, or **Save As…** it.
- **Preview** a model or blueprint in 3D with the rest of the load order as the
  game reads it (without Export Files…, since it would gather the game's).
- **Edit in name.hak**, for a table in your own hak.

With **Overridden copies** off, only the game's copy is listed. **Export N as
Files…** writes game copies into your folder and listed overridden copies into
layer subfolders (`hak_low/portraits.2da`). Both commands for selected files use
the same folders. If two files would share a path, even with different
capitalization, Moonglow stops before writing anything. Export them separately.
If two layers have the same name, save the copy from its row in **Resources**.
`mg which NAME.EXT --module MODULE` lists copies in load order.

### Read-only tabs

The header names the source with a lock ("Read-only: from the game's data",
"from low.hak", "from the override folder", or "from the module"), only the
lock and a tooltip when narrow, and the kind ("UTC file"). At the right:

- **Copy to Module**: one Undo step. Off with no module open, when the module
  already has a copy, or, in a folder or nasher project, for kinds with no file
  extension. The tooltip says why.
- **Save As…**.
- For a 2DA, **Edit…** (or **Edit in name.hak**).

The tab is otherwise uneditable. For the front read-only tab (also in a
floating window under the pointer or last clicked), the right of the Status Bar
shows resource, layer, and size ("nw_chicken.utc from key:nwn_base, 3078
bytes"). The lock tooltip gives the same when narrow. While you use the
Resources panel, its count comes first ("633 of 119065 resources, 8 overridden
copies").

**GFF fields** have name, type, and value columns. Numbers show their meaning,
as `mg gff --names` does: a 2DA row label (Appearance_Type 31 Chicken, a feat
name) or StrRef text. Missing values say "(no row 65000 in appearance.2da)" or
"(no string 16000000)". None values (no StrRef, a Race of 255, a blank row
label) show nothing. A module talk table string shows its text if Moonglow read
that table, else "(string 5 of the module's talk table, not read here)". Click
rows to fold lists and structs (counts are dim). Folds persist while the tab is
open. Only visible rows are drawn, so 50,000 fields scroll like 50.

**GFF row menu** (right-click, or Shift+F10 on a row with the keyboard):

- **Copy Value**: the raw value (string without quotes and with line breaks,
  resource name, number, or void bytes as hexadecimal). Ctrl+C does this on a
  focused row.
- **Copy English Text**, or **Copy StrRef** for a localized string without its
  own text.
- **Copy All Languages**, where there are several ("English: Hen").
- **Copy Meaning**, where a number has one.
- **Copy Name** (the field name).

From the keyboard, the first item is focused, Tab moves, Enter copies, and
Escape closes and returns to the row.

**Pictures** (TGA, DDS, or PLT in each layer's first color) start fitted, never
enlarged, with their size under them ("512 by 512 pixels"). Large ones say
"Reading the picture…" while loading, and the window keeps working.

- Wheel: zoom about the pointer, from fit to 16 times, sharp above actual size,
  with the percent in the corner.
- Drag: pan a large picture (not out of the tab).
- Double-click: fit to actual pixels, centered on the click (a small picture
  goes to four times). From any zoom, double-click returns to fit.
- **+**, **-**, and **0** (pointer over it) zoom and fit.
- A resized room keeps it fitted. The hak editor Preview zooms the same way.

**Sounds** (WAV or BMU) have **Play** and **Stop** and their size. A WAVE named
`.bmu` is marked as one the game does not play. One sound plays at a time (another Play
anywhere takes over), and closing or hiding its tab stops it.

**Models** (a layer's copy) open in the viewer, paused until you press Play.
**Show Bytes** in the header's More (**Show as Text** for a model) replaces the
viewer with the first bytes in hexadecimal (or the model text). Choose it again
to return. Kinds with no viewer show only first bytes.

**Find in text** (scripts such as `nwscript.nss`, other text, model text, or
bytes). **Ctrl+F** (or Find in the Command Palette) opens a bar with **Find
What**, **Match Case**, and **Match Whole Word Only**. **F3** or **Enter** goes
to the next match, and **Shift+F3** or **Shift+Enter** (or the arrows) to the
previous, wrapping. All matches are highlighted, the current one scrolls into
view, and the bar counts them ("3 of 120 matches", or "40 found so far" while
searching long text, a slice per frame, so the window never stops). Escape or
Close returns the keys to the text.

The text has the keys while its tab is in front and no list has them. Click in
it first, because the module tree's Ctrl+F goes to its Filter. With Floating
Windows, the last clicked text gets the keys, wherever the pointer is. A new
window takes them while the pointer is over its text until you click one.

**Selecting text.** Drag over visible lines, or press **Ctrl+A**. **Ctrl+C**
copies. The right-click menu (Shift+F10) has **Cut**, **Copy**, **Paste**,
**Select All**, and then **Find…**. Cut and Paste are grayed, and Copy needs a
selection (a right click on selected lines keeps them). Escape closes the menu,
not the Find bar.

### 2DA tables

A 2DA shows the game's copy read-only, with StrRef columns (Name, Description,
StrRef, and the like) as text. **StrRefs as numbers** shows the numbers. The
grid is the 2DA editor without editing:

- Scroll bars, with column names fixed at the top and row numbers at the left.
- Click a cell to select it and see its whole value over the grid.
- Arrow keys, Tab, Page Up, Page Down, Home, and End move, and Shift extends.
- **Ctrl+C** copies cells as a spreadsheet does.
- **Find** narrows to rows with the text in a cell. **Go to** takes a row
  number.
- Drag a column name's right edge to size it, or double-click for the widest
  cell. The 2DA editor shares this width.
- Right-click a column name to hide it (**Show Hidden Columns** restores) or
  reset widths.

Typing, pasting, and deleting change nothing. **Edit…** opens it in
[the 2DA editor](03-modules.md#the-2da-editor). When several layers have the
table (a hak copy over the game's), the view adds:

- A **From** column: the lowest layer the row came from unchanged.
- Colored cells where a higher layer changed them, showing the lower value on
  hover.
- A line of what each layer adds and changes.
- A menu to show one layer's rows.

### Search fields

The resource **Name** field:

- Ctrl+F with the pointer over the panel goes to it.
- Escape clears, and again leaves.
- Down goes into the list, where Up, Down, Page Up, Page Down, Home, and End
  choose, and Enter opens.

A row click also gives the list the keys, and **F6** steps to and past it.
Switching Module or Resources moves keys between lists. The **Find** fields of
the hak, tileset, and 2DA editors and the Appearance Gallery take Ctrl+F and
Escape the same way, with the pointer over them. Ctrl+F is **Find** in
**Options › Keyboard** (under Script Editor), and your key there applies to
every search field, including wizards, Open Script, Open 2DA, and the Area
chooser (pointer over their window), but not the script editor's side lists,
where it is the script Find.

Every search field finds rows with all your words, in any order, in any of
these fields:

| List | Looks in |
|---|---|
| The module tree | The name and the ResRef of a resource. The name and the tag of a placed object. |
| The palettes, the item picker | The name, ResRef, and tag. If nothing has every word, the palettes show close matches: the letters in order. |
| Find Instance | The tag and the blueprint. Each field has its own words. |
| The resource browser, the hak editor, Transfer | The ResRef or the file name. |
| The tileset editor | The model and its terrains. |
| A 2DA | Every cell, and the value of a cell by its name. |
| The Area chooser | The ResRef and the name (not the tag). |

Down leaves the field for the list where the list has its own keys (module
tree, palettes, resource browser). In Open Script and Quick Open, Up and Down
choose while you type. Elsewhere, Down stays in the field.

## The model viewer

Open models from the resource browser. Open blueprints (creatures, items,
placeables, doors) with **Preview** in the palette, module tree, or blueprint
window. Open placed objects from their right-click menu (area or module tree) or
Properties.

- Drag to turn. Right or middle drag to move.
- Wheel to zoom (finer with Shift or Ctrl). Pinch on a touchpad, and scroll
  sideways to move left or right, as in the area view.
- Play animations, including supermodel ones.

The header row has **Animation**, **Play** or **Pause**, **Frame**, the
**Lights**, **Shadow**, and **Shaders** switches, and **Export Files…**. What
does not fit goes into **More**, never a second row. In a page or panel, **Pop
Out** is there too. A model tab shows name, nodes, meshes, parts, and supermodel
over the row.

- **Frame** fits the model, also in a narrow view. It stays framed as the view
  changes shape, until you move or zoom. Turning keeps it whole at the same
  size, though a long model can leave the edges at steep tilts. An item modeled
  lying down (a sword or axe) stands on end, its flat side toward you.
- **Lights** uses the model's light nodes.
- **Shadow** (on by default, remembered) casts the sun's shadow on an undrawn
  ground. At first, the sun is high over your shoulder. A model that reaches
  below its feet stands on the ground at its lowest point. Gallery, palette, and hover previews have no shadow.
- **Shaders** uses the game's shaders, including custom material shaders, and
  wind-swayed leaves move while playing. It is the area header switch (Areas ›
  The header).

## Open in Moonglow Viewer

Moonglow Viewer is a separate program of the Moonglow suite. If Moonglow finds
it, **Open in Moonglow Viewer** is on these right-click menus:

- **Resources**: models, walkmeshes (`.wok`, `.pwk`, `.dwk`), textures
  (`.tga`, `.dds`, `.plt`), and creature, item, placeable, and door
  blueprints.
- **Hak editor** list: the same kinds, as the hak has them now, even unsaved
  ([Modules](03-modules.md#the-hak-editor)).
- **Palette** and **module tree**: blueprints.
- **Appearance Gallery**: appearances and textures in its Textures list
  ([Blueprints](05-blueprints.md#the-appearance-gallery)). For a waypoint,
  Viewer opens the flag model.
- A tile's textures list ([Areas](04-areas.md#a-tiles-textures)).
- **Area view**, **module tree**, and **Outliner**: a single placed creature,
  item, placeable, or door, with its colors and parts
  ([Areas](04-areas.md)).

The item is gray for files the Viewer cannot open (such as scripts or 2DAs).
Hover for why. If Moonglow finds no Viewer, the item is absent.

**What opens.** The Viewer opens one file, so Moonglow writes a new folder in its
cache and opens the item there. The folder holds:

- The item as it is in its editor, with unsaved changes.
- The files that draw it, where the module, haks, override, or development
  folder supply them: models, walkmeshes, textures, materials, and TXI files.
- A creature's worn item blueprints.
- Appearance 2DA files (`appearance`, `placeables`, `genericdoors`,
  `baseitems`, `capart`, `cloakmodel`, and others) that the module or a hak
  changes.

The Viewer reads this folder before the game's files and reads game files from
the game, so it draws the item as the module has it. An appearance opens as a
temporary creature, placeable, or door blueprint with that 2DA row. A placed
object opens as a blueprint with its items. These are not added to the module.
On start, Moonglow deletes folders older than one day and keeps newer ones for
other open windows. The log gives the folder and file count, or why the Viewer
did not start.

**Finding the Viewer.** Moonglow looks at start and when Options closes, in this
order:

1. **Options › Folders › Moonglow Viewer program**, if set
   ([Options](10-options.md#moonglow-viewer)).
2. `moonglow-viewer` on the `PATH`.
3. Linux: `~/.local/bin`, then the Flatpak
   `io.github.moonglow_toolset.MoonglowViewer`.
4. Windows: `%LOCALAPPDATA%\Programs\Moonglow Viewer`, then
   `Program Files\Moonglow Viewer`.
5. macOS: `/Applications/Moonglow Viewer.app`, then
   `~/Applications/Moonglow Viewer.app`.

Set the path in Options for an AppImage, which can be anywhere. The Toolset
Flatpak searches only inside its sandbox. It cannot start a Viewer on the host
or in another Flatpak, but you can set an Options path to a compatible Viewer
inside the sandbox.

## The Bottom Dock

The Bottom Dock, under the tabs, holds **Problems**, **Search Results**, and the
**Log**, whatever is in front. Before them are the front editor's panels: a
script's **Compiler**, **Help**, and **Bookmarks**
([Scripts](07-scripts.md)), or a NUI window's **Checks**, whose switch counts
findings ([NUI Creator](18-nui-creator.md)). After them are open
[reports](#reports), each with a Status Bar switch.

- A switch that is off opens the dock on its panel, and one that is on closes
  it. With no choice, the dock opens on the editor's first panel (a script's
  Compiler), or the log.
- A command that fills a tab opens the dock on it. New NUI window errors open
  Checks, and a failed compile opens Compiler.
- At its lowest, the dock still shows the panel's form (or header) and one row.
- In a narrow window between side docks, tabs show icons with tooltips. Narrower
  than that, the tab bar is empty, and the Status Bar switches choose.

### Problems

**Problems** lists each source's latest findings under its name, errors first,
replacing its earlier ones. The sources are:

- A tileset **Check** ([Making tilesets](04-areas.md#making-tilesets)).
- **Build Module** and **Verify Module**
  ([Build and test](09-build-and-test.md)).
- **nasher Sources**: files that a
  [nasher project](03-modules.md#nasher-projects-version-control) leaves out
  (no place to go to).

**Working with findings**

- Click a finding's place to go there. Click to choose a row. Arrows, Page Up,
  Page Down, Home, and End move, and Enter or double-click goes to it.
- Right-click (or Shift+F10) a finding for **Copy** (one line, whole message)
  and **Copy All** (all findings under all headings). Ctrl+C copies the chosen
  one.
- Right-click a heading, or use its **Problems Actions** (`…`) button, for
  **Copy These Findings**, **Save These Findings As…** (text file), and Remove
  from Problems (also Delete on a focused heading). Each acts on that heading.

**Counts and state**

- Source counts show once, in place of the tab bar, and match the switch.
- While Build or Verify runs, Problems says so ("Verify Module is running").
- The Build Module heading has **Counted as Used** where you asked for Unused
  results, and an Unused result's menu has **Mark as Used**. Verify findings
  have a fix button where Verify offers one. After the module changes, the Build
  heading says "Changed since the check: not counted".
- The switch counts current findings only. Findings of a file that changed,
  closed unsaved, or vanished stay listed and marked. The switch is red for any
  error. A Check with findings opens Problems.
- An empty Problems says what fills it. A floating tileset's Check also fills
  this main window panel.

#### Filter the findings

The filter bar at the top of Problems has a search box and **Errors** and
**Warnings** toggles. It applies to all sources.

1. Click in Problems.
2. With the pointer on Problems, press Ctrl+F (or click the search box).
3. Type words. A finding shows when each is in its message, check ID, or place
   (case does not matter).
4. Click **Errors** or **Warnings** to hide that severity, and again to show.

The check ID is not in the row. Hover over the message for it ("Check:
set-model"). Verify Module and tileset Check give IDs. Build Module and missing
references do not.

- The bar says how many show ("12 of 340 shown"). The switch and tab bar still
  count all current findings. A fully hidden source keeps its heading with
  "None match the filter".
- In the search box, Escape clears. Escape again, or Down, returns to the rows
  (Down chooses the first shown). **Clear Problems Filter** (`×`) also clears.
- The filter stays when a source runs again. Ctrl+F is **Find** in **Options ›
  Keyboard** (under Script Editor).
- Ctrl+F goes to this box only with the pointer on Problems and keys in it (by
  click, or when Verify or Build brings it forward). Otherwise it goes to the
  front script Find or conversation Search, even after Verify or Build.

Copy and save act on shown findings only. **Copy All** copies them, and the
heading items become **Copy Shown Findings** and **Save Shown Findings As…**.
The saved file starts with the filter, for example `# Filter: "chest", warnings
hidden. 12 of 340 findings shown.`, which copied lines do not. A hidden finding
cannot stay chosen, so Ctrl+C copies only shown findings.

### Search Results

**Search Results** lists the last search: a script's Find In Files, Find In
Currently Open Scripts, or References. Its switch counts the lines, and a click
opens one. **Edit › Find Instance…** and **Edit › Find and Replace Text…**
(Ctrl+H) also open here, with their form as the panel header
([Areas](04-areas.md), [Find and Replace Text](03-modules.md#find-and-replace-text)). Right-click (or Shift+F10) a row
for **Copy** (the row as one line) and **Copy All** (every row in order). Ctrl+C
copies the chosen row. Hover over a cut script or string line for all of it.

### Reports

A report is a dock tab after the Log while open:

- **Hak Pak Conflict Analysis**
  ([What the module uses of its haks](03-modules.md#what-the-module-uses-of-its-haks)).
- **Resources Used**
  ([Area Statistics](09-build-and-test.md#area-statistics)).
- **Claims Table** ([Claimed areas](03-modules.md#claimed-areas)).

Each has a Status Bar switch. **Close Report** (end of the tab bar, also in the
command palette) closes the front one.

- Click a column head to sort, again to reverse (Resources Used does not sort).
- After a row click, arrows, Page Up, Page Down, Home, and End move. A report
  opened by its command takes them at once and keeps them until you click
  elsewhere, even over an area. The Status Bar shows the keys of the list that
  has them.
- Ctrl+C copies the row. Right-click (or Shift+F10) for Copy and **Copy All**
  (in sorted order).
- A narrow Claims Table narrows other columns first, then folds row actions into
  an **Actions** button.

### The log

The log shows messages such as what opened or saved, compiler errors, and
missing resource warnings. Warnings are yellow and errors red. Each line starts
with its time (`14:03:27`), like script Compiler messages, and copied lines
keep it.

At the right of the tab bar:

- **Copy Log** (View › Copy Log): the whole log to the clipboard.
- **Save Log** (View › Save Log…): to a text file, with times.
- **Clear Log** (View › Clear Log): empties it, so you do not confuse a second
  Verify report with the first.

In a narrow dock they give way from the end, Clear Log first (all are in View).
A line with more (such as Compile All Scripts) has **Details**, which opens and
closes the extra lines. Copy Log and Save Log include them either way,
indented.

Open or close the log with the **Log** switch, View › Log, or Ctrl+Alt+3. Drag
its top edge to resize, down to one line. New installations start closed, and
others keep your choice.

While closed, its last line follows the Log switch, without time, in yellow or
red for warnings and errors, cut with an ellipsis if short of room. Only a
message's first line shows, and blank output is skipped. Hover for the time and
first lines ("… more in the log" for long ones). Click to open the log. A screen
reader says "Last log line:" and the line.

## The Status Bar

The Status Bar runs along the foot of the window.

**Left:** switches for **Log**, **Problems** (with count), the editor's own (a
script's **Compiler**, **Help**, and **Bookmarks**, or a NUI window's
**Checks** with count), **Search Results** (with count), and open
[reports](#reports). Then, while the log is closed, its last line
([The log](#the-log)).

**Middle:** hints. **Right:** counts, the running job, the module name, and the
game folder. "(modified)" shows with unsaved changes. Hover over the name for
the module file, and over the folder for its full path.

**Script errors.** A script's as-you-type error shows red in the log line spot,
open log or not, until a later warning or error is logged (information lines do
not replace it). It shows whole where possible. Others give way only as needed,
in this order: game folder, hints (last first), switch words, module name, and
cursor line and column. Only then is the error cut, with all of it in the
tooltip.

**Hints** show keys and mouse actions for the tab you work in (the front tab of
the last clicked pane), as key caps and words: **Drag** Move, **Alt** + **Drag**
Raise, **Q** **E** Turn by a step. They change as you work:

| Area state | Hints |
| --- | --- |
| Nothing selected | Click Select, Drag Move or box, Ctrl + Drag Move view, and Ctrl + Right Drag Turn view. |
| Objects selected | Drag Move, turning ring Turn, Q and E Turn by a step (if something turns, unlike a sound), Shift Handles, Alt + Drag Raise (if something is not a creature, which stays on the ground), and G Drop to ground. Alt + Right Drag also turns the selection. While the ring shows, the hint is for the ring. |
| Shift held | Handle hints: Move along an axis, plus Tilt and Scale where the models allow. |
| Dragging | The one object's live kind, tag, blueprint, place, and facing (also while Q or E turns it), then Esc Cancel, Middle Drag Turn view, and the snap. |
| Tool in hand | A note of what is in hand ("Placing nw_chicken", "In hand: Raise/Lower", "Painting 2 placeables") and that tool's hints: blueprint, light, or start location placement, paste, Paint, Select Tiles, tile brush, Redraw Polygon, and Ctrl + wheel scaling. |

- A refused step (a tile stroke, scaling a static placeable) shows why first.
- Area keys (Q, E, G, Page Up and Page Down, B) and presses act with the
  pointer over the view, though hints show their effect anywhere. A dialog,
  menu, or job window blocks them and hides area hints (counts stay).
- Hints show your current keys. A command with no key has no hint. On a Mac,
  Ctrl and Alt show as Cmd and Option.

**Other tabs**

- **Welcome:** New module, Open module, and Quick Open.
- **Appearance Gallery:** click, right click, drag, and double click on a
  picture as they apply now. A click gives the appearance to a selected object,
  or takes a placeable or waypoint to place. A click that would do nothing has no
  hint. Arrow keys show while the pictures have them, with a count at the right.
- **Script:** Find, Find next, Definition, References, Complete, Bookmark,
  Compile all, and Replace.
- **Resources panel** (pointer over it or keys in its list): Up or Down and
  Enter (with keys), Double Click to open, Right Click for more, and Find (to
  the Name field with the pointer over it).
- **OK/Cancel tab** (Options, Properties): Tab and Shift + Tab, and Esc Cancel
  where [Escape](#escape) would cancel it. Not while a field, the
  module tree, Resources, or log has the keys, or a menu is open, or the pointer
  is over a floating model. Options also shows Enter OK while the pointer is
  over it and no field or the module tree has the keys (the tree takes Enter
  first).

If Escape would cancel a tab other than yours (a Properties tab beside the
area, pointer over it), its hint comes first and names it ("Esc: Cancel Module
Properties"). A screen reader reads each hint as one label ("Shift, Right Drag:
Turn"). Hints have no Tab stop.

**Minimized windows** have a chip between the hints and counts
([Floating windows](#floating-windows)): the front tab's icon and name, a dot
for any unsaved tab, and a tab count for several (gathered scripts). Hover for
all tabs. Click to restore, or right-click for **Restore** and **Close Window**.
A screen reader reads "Restore" and the name.

**Counts**

- Script: cursor position ("Line 17, column 12").
- Area: selection, then size and objects ("11 by 11 tiles", "192 objects",
  counting shown kinds). One object reads "1 selected" (hover for kind, tag,
  blueprint, place, and facing, shown in the hints while dragging). Several read
  "3 selected". Select Tiles shows "2 by 3 tiles selected" or "Tile (4, 4)
  selected", and a tile brush also shows the tile under the pointer.
- Other tabs: none.

**Running job.** Long work runs as a job (Build Module, Compile All Scripts,
Verify Module, Find Instance, Find and Replace Text, Hak Pak Conflict Analysis,
hak save, NWSync publish, or a project or plugin command). The right of the bar
shows its name and a progress bar (or a moving mark when progress is unknown).
Hover for progress. One job runs at a time, in a window with **Cancel**. Work
you ask for meanwhile waits, and the log says so. An NWSync Content Sync shows
the same way while no job runs, but it is not a job: you can keep working, and
its Cancel is in its own window
([NWSync content instead of haks](09-build-and-test.md#nwsync-content-instead-of-haks)).

**Short of room.** Under 1400 points, switches show icons only (names in
tooltips), and the game folder goes. From 1400 points, parts give way in this
order:

1. The game folder.
2. Hints, last first, each whole. A leading note is cut with an ellipsis (full
   text in its tooltip).
3. Minimized chips become icons (names in tooltips).
4. Extra chips fold into a last **+2** chip whose menu lists them.
5. Switches become icons.
6. The last log line shortens (from a short width beside area hints, a bit more
   beside other hints) and then goes. A script error takes the room it needs and
   leaves the chips their **+N**.
7. Counts go, last first. The chips' **+N** stays while it fits.
8. The job name is cut, and its bar stays.
9. The module name and files-being-read note are cut. "(modified)" stays. Hover
   for the whole text.

## Updates

**Help › Check for Updates…** (also a button in Help › About Moonglow Toolset)
asks GitHub for the latest release. It says you have the newest, or shows the
newer release's notes with **Open the release page** (in your browser). Drafts
never count, and pre-releases count only with Tools › Options › Updates ›
Include pre-releases. Offline, or refused by GitHub (rate limits), it says why.
Moonglow sends only that one request, with no identifier, path, or module data.
**Check Again** repeats, and **Close** closes.

**Automatic checks** run at each start and daily, unless Tools › Options ›
Updates disables them. A package-manager copy never asks by itself (see
[When Moonglow does not install it](#installing-an-update)). For a new release,
the window opens once per release per run, with the notes and:

- **Install Now**.
- **Install on Exit**.
- **Don't Remind Me About This Version** (later versions are still reported).
- **Always install updates** (Options › Updates › Install updates
  automatically): downloads this release at once, installs it on close, and
  installs later releases without the window.

After you close the window, a line under the Top Bar reports the update. On the
Welcome page, the Status says it instead while in view (without Don't Remind Me
or close). If you scroll past it, or a floating editor covers it, the line
reports it. The line has **What's New…**, **Install Now**, **Install on Exit**,
**Don't Remind Me About This Version**, and **Close Update Notice** (hides the
line until the next check). A copy Moonglow cannot install gets the reason in
the window and **Release Page** on the line instead of the install buttons.

### Installing an update

From the window or notice:

- **Install Now** downloads and verifies your package. Moonglow installs
  an AppImage immediately. The Windows installer, Windows zip
  files, and macOS app install on close. The window asks **Restart Moonglow
  now?**. **Restart Now** asks about unsaved work (as Exit does), closes,
  installs, and restarts with the same module. **Later** waits for the next
  start.
- **Install on Exit** downloads and verifies now and installs on close. After a
  crash or power loss, nothing installs, and the notice offers it again.
- Progress shows in the notice and window. The Windows installer runs by itself
  on close, into the same folder for the same users (Program Files needs an
  administrator). After **Restart Now**, it restarts Moonglow. Otherwise the new
  version runs next start. Zip files replace those in your unpacked folder and
  touch nothing else.

**Linux AppImage.** Updates use `Moonglow.AppImage` in the same folder.
Moonglow updates the `moonglow` and `mg` links and desktop shortcuts
that point to the previous file. The old name still works as a link.
If another installation uses the new name, the update stops. Put the
download in its own folder and start it there.

Custom names stay in use. A portable AppImage keeps its name so it can
still find its `.home` or `.config` folder. On drives without link support,
updates keep the original name.

An older updater could leave a previous version in the filename. Start
Moonglow once to update those links. To check the version, use **Help ›
About Moonglow Toolset** or `mg --version`. The window keeps its current
version until you restart. Moonglow keeps the previous version beside the
AppImage with the extension `.rollback`. To restore it, close Moonglow.
Make a copy of the rollback file and rename the copy over the active image.

**Verification.** Each release has SHA-256 checksums in `SHA256SUMS`, signed
with a [minisign](https://jedisct1.github.io/minisign/) key whose public half
is built in. Moonglow installs only if:

- the signature verifies,
- the signature was made for this release, and
- the downloaded file's checksum is the signed one.

Otherwise the window says why (for example, "the release's signature doesn't
verify"), links the release page, offers **Try Again**, and installs nothing.
Downloads go beside the file they replace, under a name that starts with
`.moonglow-update-`, and are renamed only after the checks. Broken or interrupted downloads are removed (and
leftovers at next start).

With two Moonglow windows, the one that downloaded installs on close. The other
leaves the download alone and, if asked, says another running Moonglow has the
update.

**When Moonglow does not install it**, the window says why, with **Open the
release page** where it asked GitHub:

| Case | What happens |
| --- | --- |
| Flatpak | Help › Check for Updates… asks nothing (no sandbox network) and says only that Flatpak updates it (`flatpak update io.github.moonglow_toolset.Moonglow`), with no release page or Check Again. No automatic checks ([Options](10-options.md#updates)). |
| Scoop or Nix | The package manager updates it (`scoop update moonglow`, or your Nix flake or channel). No automatic checks, but Help still reports newer releases. |
| Built from source or a distribution package | Moonglow does not install updates. The same applies when you start it from a terminal or editor that is itself an AppImage, whose file is not Moonglow's to replace. |
| Unwritable folder | An AppImage in `/opt`, or an app in `/Applications` for a non-administrator. Said before download. Update as you installed it. |
| No project key | The build does not install updates. |
| No cache folder | No user cache (for example, no home folder). Moonglow never downloads to the shared system temporary folder. |

## Screen readers and desktop agents

Moonglow exposes its controls to the system accessibility interface (UI
Automation on Windows, the macOS accessibility API, and AT-SPI on Linux), so
screen readers and desktop automation can read and press them by name. It builds
this only when a program asks, so it otherwise costs nothing. On Linux, the
desktop accessibility bus must be on (its `IsEnabled` setting, which Orca or the
desktop accessibility settings turn on). The Flatpak can ask the desktop for it.

Every field has its label's name (a form's "First name", a table column
heading), so a screen reader says what the field is for.
