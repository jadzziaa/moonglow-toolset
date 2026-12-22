---
type: Manual Page
title: Coming from Aurora
description: Find familiar commands, learn the new shortcuts, and move a module between Aurora and Moonglow.
tags: [manual, aurora]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-22T06:06:04Z }
sources:
  - { id: commands, resource: crates/mg-ui/src/commands.rs }
  - { id: controls, resource: crates/mg-ui/src/area_view/controls.rs }
  - { id: keyboard, resource: crates/mg-ui/src/keys.rs }
  - { id: editors, resource: crates/mg-ui/src/options.rs }
  - { id: parity, resource: docs/parity/aurora-ui-inventory.md }
---

# Coming from Aurora

You can open the same module in Aurora and Moonglow. Use the same game
version in both. To try Moonglow first, work on a copy.

The palettes, fields, wizards, and mouse controls should feel familiar.
For a command you cannot find, press **Ctrl+Shift+P** and type its
Aurora name. See [Where Aurora's Toolbars Went](#where-auroras-toolbars-went)
for a quick guide.

## Problems you can leave behind

### Installation and graphics

- **Platforms**. Moonglow runs natively on Linux, Windows, and macOS.
  On Linux and macOS, Aurora needs Wine, Proton, or CrossOver.
- **Updates**. Aurora updates with the game. Moonglow has its own
  releases, and you choose when to update.
- **Large modules**. Moonglow is 64-bit. Aurora is 32-bit and can run
  out of memory on large areas or modules. Both Aurora and the game
  have trouble with large haks. The game cannot read resources beyond
  2 GiB in a hak. Verify identifies the affected resources.
- **Graphics**. Aurora uses OpenGL, which can conflict with drivers
  or overlays. Moonglow tries Vulkan, Metal, or Direct3D 12 before
  OpenGL. If the GPU cannot draw the area or previews, you can still
  use the editors.
- **Display size**. Moonglow uses your system's display scaling.
  Press Ctrl + plus or Ctrl + minus to change it. Choose a dark or
  light theme in **Tools › Options › General**.

### Finding problems

Click **Log** on the left of the Status Bar to open the Bottom Dock.
When the log is closed, the Status Bar shows its last line. You can
keep working while Moonglow records errors there. Build and Verify
also list findings in **Problems** beside the log.

Before you open custom content in Aurora, run **Build › Verify Module**.
Look for incorrect tileset counts, missing tile models, joined 2DA rows,
and objects that refer to missing rows. Verify names the hak, file,
and row where possible. See [Build, verify and test](09-build-and-test.md).

### Saving your work

Aurora unpacks modules in `temp0`, where file locks, antivirus
software, and recovery after a crash can interfere. Moonglow keeps
the module in memory. When you save a `.mod`, it writes a new file
beside the old one, replaces the original, and keeps a `.bak`.
It stores recovery copies separately and offers them the next time
you start. See [Modules](03-modules.md).

Moonglow preserves fields you leave untouched. Aurora can drop
Enhanced Edition fields such as animation and texture replacements,
or turn a talk-table reference into plain text.

**Edit › Undo** names the change it will reverse. Module Undo has no
fixed limit and covers fields, tiles, moved objects, and conversation
nodes. Aurora limits the number of Undo steps and cannot undo changes
to conversation nodes.

### Enhanced Edition fields

You can edit these values without a separate GFF editor or a script.

- Texture, animation, and shader replacements, highlight colors,
  cursors, and text bubbles on **Visuals**.
- Area flags beyond interior, underground, and natural.
- Colors for individual armor parts.
- A creature's familiar, animal companion, domains, and school.
- Stacks larger than the base item's limit.

See [Blueprints](05-blueprints.md). To edit an individual tile's
replacement texture, use `Tile_ReplaceTex` in the area's raw fields.
Moonglow preserves this field even though BioWare did not use it.

## Habits to change

### Open and arrange editors

**Welcome** replaces Aurora's startup dialog. Choose **File › Open
Folder…** for a module folder. If a folder and `.mod` share a name,
you can [choose which to open](12-differences.md).

Editors open as tabs. Keep a conversation, its scripts, and an area
open together. To put two editors side by side, drag a tab to an edge
of the editor area or choose **View › Split Editor** (Ctrl+\\).
See [The main window](02-main-window.md).

For floating windows, set **Tools › Options › General › Open editors**
to **As Floating Windows**. Areas stay in tabs. Properties, scripts,
and conversations each share a window with other editors of the same
kind. To separate them, change the grouping in **General**, **Script
Editor**, or **Conversation Editor**, respectively.

Moonglow keeps its own settings and ignores `nwtoolset.ini`. It finds
most Steam installations automatically. If it misses yours, set the
game folder under **Tools › Options › Folders**.

### Edit properties and save

1. Select a placed object. Look for **Properties** below the Palette
   in the Right Dock or, in a narrow window, on the tab beside it.
2. Change a field. The change takes effect immediately. Press Ctrl+Z
   to undo it.
3. For **OK** and **Cancel**, choose **Open in Tab** at the top of
   Properties or right-click the object and choose **Properties**.
   See [Differences from Aurora](12-differences.md).

The icons on the left of a form replace Aurora's page tabs. Hover over
an icon for the page name. Click it to jump to that page, or scroll
through all the pages. The wheel scrolls whichever pane is under the
pointer, so scrolling the palette leaves the camera alone.

**Save** writes the module and your changes to named scripts.
**Compile** in a script's header saves and compiles that script.
Press F7 to compile all scripts. **External Editor** in the header
opens the script in your editor. Moonglow picks up its saves without
a manual copy to `temp0`.

### Move around and test

Use W, A, S, and D to move the camera. Right-drag to turn it. See
[Areas](04-areas.md) for the other mouse controls.

F9 uses your first character. For another one, choose **Test Module,
Choose Character** (Shift+F9). To start at a specific point, right-click
the area and choose **Test › Test From Here**. Moonglow can reload
changed haks and 2DAs while you work.

## Where Aurora's Toolbars Went

Aurora groups five toolbars in one bar. Look for their commands in the
Top Bar, the area header, the tool shelf, and the docks. You can also
press Ctrl+P and type `>` followed by an Aurora name such as "Select
Terrain", "Show Merchants", or "Render AABB Nodes".

| Aurora | Where to look in Moonglow |
| --- | --- |
| File | Top Bar. New (Ctrl+N), Open (Ctrl+O), Save (Ctrl+S), Undo (Ctrl+Z), and Redo (Ctrl+Y). |
| Display | Below the compass at the top right. **Go to Start Location**, **Reorient Camera**, **Focus Selection**, and **View the Whole Area**. |
| Selection Mode | Tool shelf on the left. **Select Tiles** (F10) replaces Select Terrain. Use **Select Objects** for objects. |
| Object Filters | **Show** at the start of the header's right group. **Show Creatures** through **Show Waypoints**, **Show Stores** (Show Merchants), **Show Start Location**, **Show All**, and **Show None**. |
| Preview lighting | **Lighting**. Use **Shadows**, **Fog**, and **Use Area Lighting**. In wide windows, Shadows has its own switch and arrow. |
| Preview sound | **Audio**. Use **Play Ambient Sound**, **Play Ambient Music**, and **Play Placed Sounds**. |
| Show Preview Window | **Preview** in the Right Dock. |
| Environment › Display Grid | **Overlays › Grid**. |
| Environment › Fade Geometry | **Lighting › Fade Geometry**. |
| Environment › Render AABB Nodes | **Walkmesh › Ground Walkmesh**. |
| Paint Terrain on the palette | **Terrain** on the tool shelf. |

Assign shortcuts in **Tools › Options › Keyboard**. To hide a control,
right-click it and choose **Hide**. See [The header's menus](04-areas.md#the-headers-menus).

## Easy to miss

### Finding things

- **Quick Open** (Ctrl+P) finds areas, blueprints, scripts, other
  resources, and commands from a few letters. Ctrl+Shift+P searches
  only commands.
- **Status Bar** hints change with the tool and pointer position.
- **Outliner** below Module shows area objects by kind, conversation
  bookmarks, or 2DA columns. Click an object to select it. Click the
  eye beside its kind to show or hide that kind.
- **Palette** search accepts names, ResRefs, and tags and can find
  close matches. Hover for a picture. Favorites and Recent appear
  first. Drag custom blueprints between categories.
- **Edit › Find Instance…** lists placed objects under **Search
  Results** in the Bottom Dock. Double-click a result to go there.
- In the module tree, right-click and choose **Find References**
  for a script, area, conversation, blueprint, or tag. **Rename**
  updates references in one step.

### Editing scripts and conversations

| Task | Command |
| --- | --- |
| Complete a function, constant, or variable | F2 or Ctrl+Space. Names come from `nwscript.nss`, the script, and its includes. |
| Go to a definition | F12 or Ctrl+click. |
| Find uses | Shift+F12. |
| Rename a symbol everywhere | Ctrl+Shift+R. |
| Search and replace across scripts, including unsaved edits | **Find In Files**. |
| Go to a compiler error, including one in an include file | Click the message on the **Compiler** tab in the Bottom Dock. |

Errors appear as you type. Use `mg lsp` for similar help in VS Code,
Neovim, or other editors. See [Scripts](07-scripts.md).

[Conversation](06-conversations.md) lines show their scripts and
journal updates. In **Test**, switch each condition to TRUE or FALSE
to follow the game's choices. Export to plain text, CSV, Twine, or Ink.
Use **File › Import Conversation** to bring text back from Twine or Ink.

### Working in areas

- Shift + right-click a tile to cycle through variants.
- Snap to a grid or angle. Turn with Q and E and drop to the ground
  with G. The pointer position shows centimeters.
- Align, space, mirror, or lock objects. Save a group as a prefab
  from the area's right-click menu and place it with **Edit › Prefabs**.
- Use **Walkmesh › Object Walkmeshes** to see where placeables and
  doors block movement. **Ground Walkmesh** is beside it.
- In the module tree, right-click one or more areas and choose
  **Export › Export Minimap…**. You can include map notes in the PNGs.

### Editing several resources

- Ctrl+click custom blueprints to edit them or update their instances
  together. Right-click a category to update the whole category.
- **Edit › Edit Areas Together…** sets lighting, fog, weather, music,
  scripts, and variables for the areas you check. You can move the tab
  to the Right Dock.
- Save variable sets and sets of conversation script parameters for reuse.
- **Edit › Find and Replace Text…** (Ctrl+H) covers names, descriptions,
  conversations, and the journal.

### Resources and custom content

**Tools › Resource Browser** opens **Resources** in the Left Dock.
Check where a module, hak, or game resource came from. Models open in
the model viewer. For 2DAs, you can read StrRefs as text, see which hak
provides each row, and check what changed.

- **Edit…** opens the module table, a hak table, or a copy in the
  [2DA editor](03-modules.md#the-2da-editor). In the hak editor, use
  **More › Edit Table**.
- **Tools › Talk Table** edits the module's talk table. Use **Move
  to Talk Table** in String Edit to store text there by StrRef.
- **Tools › Tilesets** edits `.set` files, builds their palettes,
  and renders their minimaps. It covers the work of the Set File Editor.
- **Tools › Haks** builds a hak from a folder and lets you add, rename,
  extract, and remove files without the name truncation of nwhak.
- In **Module Properties › Custom Content**, use **Add Haks and Talk
  Table…** to attach downloaded content. Changes apply without reopening
  the module. **Check for Conflicts** lists shared resources, which copy
  wins, and which game resources the haks replace in the Bottom Dock.
- **File › Import Files…** and **Import Folder…** bring loose files
  into the module. You can also drop files on the window. Check the
  existing resources you want to replace. See
  [Import and export](03-modules.md#import-and-export) for `.erf`
  archives and individual files.

### Building and sharing

- Turn on **Unused** in **Build › Build Module** to list unused resources.
  It starts off. Each script appears once with its files. Scripts named
  in spell or area-of-effect 2DAs or in script strings count as used.
  For names built at runtime, mark scripts as used in the project file.
  Aurora leaves it alone. See [What counts as used](09-build-and-test.md#what-counts-as-used).
- **Build › Publish to NWSync** and `mg nwsync` write the repository
  from which players download the server's haks.
- **File › Save As nasher Project** saves text files for Git. Moonglow
  opens and edits them in place. See [Modules](03-modules.md).
- Use `mg` to pack, unpack, verify, and compile in a terminal or build
  pipeline. Use `mg find` and `mg info` to inspect a module and `--json`
  for machine-readable output. See [Command-line tools](11-command-line.md).

## Going back to Aurora

Save the module with the same game version you use in Aurora. Keep a
backup before saving from Aurora, especially if you use Enhanced
Edition fields. See [Differences from Aurora](12-differences.md)
for the fields Aurora can discard.
