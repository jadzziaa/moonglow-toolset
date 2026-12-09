---
type: Manual Page
title: Coming from Aurora
description: For builders who know Aurora - the Aurora problems Moonglow doesn't have, the habits to change, what is easy to miss, and going back to Aurora.
tags: [manual, aurora]
generated: { by: claude-code/claude-opus-5-5, at: 2026-12-09T13:14:10Z }
---

# Coming from Aurora

Moonglow is meant to feel like Aurora. The palettes, property pages,
fields, wizards, and mouse bindings are Aurora's. What Moonglow writes is
what Aurora writes. A module that you save in one toolset opens in the
other. Thus you can switch back and forth with the same game version. Or
you can try Moonglow on a copy first.

For builders who know Aurora, this chapter tells you:
- which of Aurora's familiar problems Moonglow does not have;
- what works differently;
- where to find the things that are easy to miss.

## Problems you can leave behind

Each item first tells you what Aurora does. Then it tells you what
Moonglow does instead.

- **Windows only.** On Linux and macOS, Aurora runs through Wine, Proton,
  or CrossOver, and an update can break it. Moonglow runs natively on
  Linux, Windows, and macOS.
- **32-bit.** Aurora can run out of memory on big modules and big areas.
  It does not read haks past 2 GB. Moonglow is 64-bit. It stays quick with
  hundreds of areas, thousands of blueprints, and dozens of haks. The game
  itself reads nothing past 2 GiB into a hak. Thus Verify names what a hak
  of that size holds past the mark.
- **Graphics crashes.** Aurora's area view uses OpenGL, and some graphics
  drivers and overlays make OpenGL crash. Moonglow's area view uses
  Vulkan, Metal, or Direct3D 12. It uses OpenGL only if none of them is
  there. If the graphics card cannot draw, only the area view and the
  previews are not available. Every editor still works.
- **Error boxes that keep coming back** until you end the program.
  Moonglow writes problems to the **Log** and continues. The Log is a tab
  of the Bottom Dock. The Log switch at the left of the Status Bar opens
  it. While the Log is closed, the switch shows its last line. Build and
  Verify also list their problems in **Problems**, beside the Log.
  **Build › Verify Module** finds most of what makes Aurora crash in
  custom content:
  - the counts of a tileset;
  - a missing tile model;
  - two 2DA rows that run together;
  - an object on a 2DA row that is not there.

  Verify names the hak, the file, and the row (see [Build, verify
  and test](09-build-and-test.md)).
- **`temp0`.** Aurora unpacks the module into a `temp0` folder.
  Antivirus software and file locks can disturb this folder. Crash
  recovery from it can damage the module. Moonglow keeps the module in
  memory. When you save, Moonglow writes a new file beside the old one.
  Then it replaces the old file, and keeps the previous version as a
  `.bak`. Recovery copies of unsaved work are separate files. Moonglow
  offers them back at the next start (see [Modules](03-modules.md)).
- **Lost data.** When Aurora saves, it drops the fields that it does not
  know, for example EE's texture replacements and animation replacements.
  Also, a talk-table name can become plain text. Moonglow saves everything
  that it does not edit exactly as it read it.
- **EE data with no field.** For these, you needed a GFF editor or a
  script:
  - texture, animation, and shader replacements, highlight colors,
    cursors, and text bubbles (the **Visuals** page of an editor);
  - area flags other than interior, underground, and natural;
  - the colors of each part of an armor;
  - a creature's familiar, animal companion, domains, and school;
  - stacks larger than the limit of the base item.

  Moonglow has fields for all of them. Each field is checked against what
  the game reads (see [Blueprints](05-blueprints.md)). Moonglow keeps the
  replacement texture of a tile (`Tile_ReplaceTex`, a field that BioWare
  did not use). You edit it among the raw fields of the area.
- **One modal dialog at a time.** In Aurora, a dialog can open behind the
  main window. Moonglow's editors are tabs. You can keep a script, a
  conversation, and the area open together. Put them side by side in
  editor groups (**View › Split Editor**, Ctrl+\\), or in windows of their
  own (see [The main window](02-main-window.md)).
- **Limited undo.** Aurora's undo has a fixed number of levels. You
  cannot undo changes to conversation nodes. Moonglow's undo is unlimited.
  It covers every change in every editor: a field, a node, a tile, or a
  moved object. Edit › Undo names what it will undo.
- **The wheel zooms the area** while you scroll a palette. In Moonglow,
  the wheel scrolls whatever is under the pointer.
- **Game patches break the toolset**, because Aurora updates with the
  game. Moonglow has releases of its own, and you choose when to update.
- **Small text and icons** on high-resolution screens, and no dark mode.
  Moonglow follows the display scaling of the system. It has a dark theme
  and a light theme (Tools › Options › General). Ctrl + plus and Ctrl +
  minus make everything larger or smaller.
- **Testing.** Aurora's F9 has problems that the wiki warns about. It
  always picks the first character. To see a changed hak, you must
  restart it. Moonglow starts the game in the way that the wiki
  recommends. It offers **Test Module, Choose Character** (Shift+F9) and
  **Test › Test From Here** (in the right-click menu of the area view). It
  reloads changed haks and 2DAs while you work.
- **Outside editors.** With Aurora, you must copy scripts that you edit in
  a different editor into `temp0`. Moonglow's **External Editor** (in the
  header of the script) opens the script in your editor. The saves of
  your editor come straight back into the module.

## Habits to change

- **A change applies as you make it.** To take a change back, use Undo
  (Ctrl+Z), as many times as you need. The **OK** and **Cancel** of the
  editors, at the right end of their header, work as Aurora's do.
  [Differences from Aurora](12-differences.md) tells you what each does.
- **A placed object's properties are in the Right Dock.** Select an
  object in the area, and its **Properties** show in the Right Dock. They
  show under the Palette, or in a narrower window as a tab beside it. Each
  change applies at once, as a step of Undo. **Open in Tab** at the top of
  the Properties opens them in a tab of their own, with OK and Cancel.
  Properties in the right-click menu of the object does the same.
- **A form's pages are icons at its left, not tabs across its top.**
  Aurora's row of page tabs is Moonglow's page rail: a column of icons.
  The tooltip of each icon gives the name of its page. The pages stand one
  after another on one scroll. Thus the wheel goes from one page into the
  next. A click on an icon brings its page to the top.
- **Save writes everything**: the module, and every script that you
  edited. The **Compile** button of a script saves and compiles that
  script. F7 compiles all the scripts.
- **Editors open as tabs** beside the tab of the area. To see two editors
  side by side, drag a tab to a side of the editor area, or use
  **View › Split Editor** (Ctrl+\\). You can have editors over the area in
  windows of their own, as in Aurora. To do this, set **Tools › Options ›
  General › Open editors** to As Floating Windows. Areas stay tabs. In
  that mode, editors of one kind (Properties, scripts, conversations) open
  as tabs of one window. An option in General, in Script Editor, and in
  Conversation Editor each turns this off for its kind.
- **The Welcome tab** replaces Aurora's start dialog. A module folder
  opens with File › Open Folder. [Differences from
  Aurora](12-differences.md) tells you how Moonglow opens a `.mod` with
  its folder beside it.
- **The camera** also moves with W, A, S, and D, and a right drag turns
  it. The other bindings are Aurora's (see [Areas](04-areas.md)).
- **Settings are Moonglow's own.** Moonglow does not read Aurora's
  `nwtoolset.ini`. Moonglow finds a Steam installation by itself. If it
  does not, set the game's folder once in Tools › Options › Folders.

[Differences from Aurora](12-differences.md) lists every departure that
Moonglow makes on purpose. It also lists the few Aurora features that are
not done yet.

## Where Aurora's Toolbars Went

Aurora has five toolbars in one bar: File, Display, Selection Mode,
Object Filters, and Preview. Moonglow has every command of them, in
other places. The table tells you where each one is. Quick Open (Ctrl+P,
then `>`) also finds each command by its Aurora name, for example
"Select Terrain", "Show Merchants", or "Render AABB Nodes".

| Aurora | Moonglow |
|---|---|
| File: New, Open, Save, Undo, Redo | The Top Bar (Ctrl+N, Ctrl+O, Ctrl+S, Ctrl+Z). |
| Display: Go to Start Location, Reorient Camera | The buttons under the compass, at the top right of the view. Focus Selection and View the Whole Area are there too. |
| Selection Mode: Select Terrain, Select Objects | The tool shelf, at the left of the view: **Select Tiles** (F10) and **Select Objects**. |
| Object Filters: Show Creatures … Show Waypoints, Show Merchants, Show Start Location, Show All, Show None | **Show**, the first control of the header's right group: **Show Creatures** … **Show Waypoints**, **Show Stores** (Aurora's Show Merchants), **Show Start Location**, **Show All**, and **Show None**. |
| Preview: Display Shadows, Fog, Use Area Lighting | The **Lighting** popover: **Shadows**, **Fog**, and **Use Area Lighting**. In a wide window, **Shadows** is a switch with its own arrow, as Lighting is. |
| Preview: Play Ambient Sound, Play Ambient Music, Play Placed Sounds | The **Audio** popover: **Play Ambient Sound**, **Play Ambient Music**, and **Play Placed Sounds**. |
| Preview: Show Preview Window | The **Preview** tab of the Right Dock. |
| Environment menu: Display Grid, Fade Geometry, Render AABB Nodes | The **Overlays** popover: **Grid**. The **Walkmesh** button: **Ground Walkmesh**. The **Lighting** popover: **Fade Geometry**. |
| The palette's Paint Terrain | The tool shelf: **Terrain**. |

Each of these controls is a command. In Aurora, these commands have no
keys. In Moonglow, they also have no keys at first. To give one a key,
use **Tools › Options › Keyboard**. To hide a control that you do not
use, right-click it and choose **Hide** (see [The header's
menus](04-areas.md#the-headers-menus)).

## Easy to miss

Some of these are in Aurora too, but builders often do not see them. The
others are Moonglow's own.

- **Quick Open**: The field in the Top Bar (Ctrl+P) goes to an area, a
  blueprint, a script, or any resource, by a few letters of its name. It also runs a command by a few letters
  of its name. Ctrl+Shift+P (or `>` first) looks only among the
  commands.
- **The Status Bar's hints**: At the bottom of the window, key caps show
  what the mouse and keys do where the pointer is. The hints change with
  the tool in hand.
- **The Outliner**, under the Module panel, lists what the editor in front
  holds:
  - the objects of an area, by kind. A click selects an object in the
    view. The eye of each kind shows or hides that kind.
  - the bookmarks of a conversation;
  - the columns of a 2DA.
- **Completion in the script editor**: F2 or Ctrl+Space completes
  functions, constants, and variables from `nwscript.nss`, from the
  script, and from its includes.
- **Code navigation**: F12 (or Ctrl+click) goes to the definition of a
  name. Shift+F12 lists its uses. Ctrl+Shift+R renames it everywhere.
  Errors show while you type. `mg lsp` brings the same features to
  VS Code, Neovim, and other editors (see [Scripts](07-scripts.md)).
- **Find In Files** searches every script in the module. It can replace
  in all of them, including scripts with unsaved edits.
- **Compiler messages** (the **Compiler** tab of the Bottom Dock): Click a
  message to go to its line, even if the line is in an include.
- **Palette search**: The search field at the top of a palette finds
  blueprints by name, ResRef, or tag. If nothing matches exactly, it finds
  close matches. Hover over a blueprint for a picture. Favorites and
  Recent are at the top of the palette. You can drag custom blueprints
  between categories.
- **Edit › Find Instance** lists every object placed in the module, in
  **Search Results** in the Bottom Dock. Double-click an object to go to
  it.
- **Tile variants**: Shift + right-click steps the tile under the pointer
  through its variants.
- **Unused resources**: Build › Build Module can list the resources that
  nothing in the module uses. **Unused** is off by default.
  - The list names a script once, with the files that it has.
  - A script that the game's 2DAs run (the script of a spell, or of an area
    of effect) counts as used.
  - A script that a string in a script names counts as used.
  - Sometimes a script runs a different script by a name that it makes
    while it runs. You can mark the script that it runs as used in the
    project file. Aurora leaves the project file alone
    ([What counts as used](09-build-and-test.md#what-counts-as-used)).
- **Hak conflicts**: Module Properties › Custom Content › Check for
  Conflicts lists, in a tab of the Bottom Dock:
  - the resources that several haks provide, and which one the game uses;
  - the game's resources that the haks replace.
- **The resource browser** is the Resources tab of the Left Dock. Tools ›
  Resource Browser shows it.
  - It shows any resource in the game, the haks, or the module, and where
    the resource comes from.
  - Models open in the model viewer.
  - A 2DA shows its StrRefs as text, which hak each row comes from, and
    what a hak changed.
  - **Edit…** in the browser opens the table in the
    [2DA editor](03-modules.md#the-2da-editor). It opens the module's
    table, a hak's table, or a copy. **Edit Table**, in More in the hak
    editor, also opens the table there.
- **Talk tables**: Tools › Talk Table edits the module's own talk table.
  **Move to Talk Table** in String Edit puts a text there, by StrRef.
- **Tilesets**: Tools › Tilesets edits `.set` files, which is the job of
  the Set File Editor. It also makes their palettes and renders their
  minimap pictures.
- **NWSync**: Build › Publish to NWSync (and `mg nwsync`) writes the
  repository that the players of a server download its haks from.
- **Keys**: You can change the keys (Tools › Options › Keyboard). At
  first they are Aurora's.
- **Area visibility**:
  - **Object Walkmeshes** (in the Walkmesh popover of the area header)
    shows where placeables and doors keep creatures out. It is beside
    **Ground walkmesh**.
  - **Export Minimap…** saves the map of an area as a PNG. It is under
    Export in the right-click menu of an area in the module tree. It can
    save the maps of several areas at once. It can mark their map notes,
    as the game's map marks them.
- **Haks**: Tools › Haks builds a hak from a folder. It also opens a hak,
  so that you can add, rename, extract, and remove files. This is the job
  of nwhak, but without nwhak's cut-short names. Module Properties ›
  Custom Content › **Add Haks and Talk Table…** attaches downloaded
  content in one step. Hak changes apply without reopening the module.
- **Placing and arranging** (see [Areas](04-areas.md)):
  - snapping to a grid and to angles;
  - Q and E to turn, and G to drop to the ground;
  - lining up, spacing out, and mirroring;
  - locking objects so that they are out of the way;
  - prefabs (in the right-click menu of an area, and Edit › Prefabs);
  - the position of the pointer, to the centimeter.
- **Conversations** (see [Conversations](06-conversations.md)):
  - Lines name their scripts and journal updates.
  - Test follows the conditions as the game does. You switch each
    condition TRUE or FALSE.
  - Export goes to plain text, CSV, Twine, or Ink. File › Import
    Conversation imports from Twine or Ink.
- **Loose files in**: File › Import Files and Import Folder… bring
  scripts, blueprints, areas, and the rest into the module as files, not
  only from an `.erf`. Files that you drop onto the window do the same.
  Where the module already has a file, Moonglow replaces it if you check
  it (see [Modules](03-modules.md#import-and-export)).
- **Bulk edits** (see [Blueprints](05-blueprints.md) and
  [Modules](03-modules.md)):
  - Ctrl+click several custom blueprints to edit them together, or to
    update all their instances at once. The right-click menu of a category
    does this for the whole category.
  - **Edit › Edit Areas Together** (a tab, or a section of the Right Dock) sets the
    lighting, fog, weather, music, scripts, and variables of the areas that
    you check (see [Areas](04-areas.md)).
  - You can save variable sets, and sets of the parameters of a
    conversation script.
  - **Edit › Find and Replace Text** (Ctrl+H) works across names,
    descriptions, conversations, and the journal.
- **Find References and Rename** (in the right-click menu of the module
  tree): Find References shows where a script, area, conversation,
  blueprint, or tag is used. Rename renames a resource everywhere in one
  step (see [Modules](03-modules.md)).
- **Version control**: **File › Save As nasher Project** keeps the module
  as text files for git. Moonglow opens and saves these files in place
  (see [Modules](03-modules.md)).
- **Command line**: `mg` packs, unpacks, verifies, and compiles from a
  terminal or a build pipeline. `mg find` and `mg info` answer questions
  about a module. Every `mg` command answers in JSON with `--json` (see
  [Command-line tools](11-command-line.md)).

## Going back to Aurora

Nothing that Moonglow writes locks you in. Moonglow writes the same files
that Aurora would write. Thus a module that you save in either toolset
opens in the other, and the game sees the same module. Use the same game
version in both, because Aurora updates with the game.
