---
type: Proposal
title: 'Open in Moonglow Viewer: a design'
description: How the Toolset opens a model, texture, blueprint, or appearance row in Moonglow Viewer's window with the module's haks and load order (ruling T6, for 5.21) - what the Viewer's window can take (one file path, no --hak or --root), the three ways to give it the module's files, where the menu item goes, how the Viewer is found, the owner's ruling (1A 2A 3A, a scratch folder, every menu, found plus an Options path), and what the Viewer was found to read beside the item.
tags: [proposal, viewer, integration]
status: stable
generated: { by: claude-code/claude-opus-5-5, at: 2026-12-07T07:06:26Z }
sources:
  - id: owner
    resource: human:august
    title: 'The owner''s ruling for Toolset 5.21: T6, "Open in Moonglow Viewer" (triage page https://claude.ai/artifact/9C7ax6ChmNxJ1PvXMjYrFq)'
  - id: viewer-main
    resource: ~/Projects/moonglow-viewer/apps/moonglow-viewer/src/main.rs (read 2026-12-07, at d541897)
    title: The Viewer's window opens the first command-line argument as a file, and takes nothing else
  - id: viewer-manual
    resource: ~/Projects/moonglow-viewer/docs/manual/01-getting-started.md, 05-command-line.md
    title: What the Viewer opens; a file's folder acts as an override folder; --hak, --root, and --folder are the mgv command line's alone
  - id: viewer-packaging
    resource: ~/Projects/moonglow-viewer/packaging (moonglow-viewer.iss, macos/Info.plist, linux/*.desktop)
    title: Where the Viewer installs on Windows, macOS, and Linux
  - id: gatherer
    resource: crates/mg-preview/src/files.rs (Gatherer), docs/manual/11-command-line.md (mg model-files)
    title: The Toolset's walk of the files a model or blueprint is drawn with (Export Files, mg model-files)
  - id: ruling
    resource: human:august
    title: 'The owner''s ruling, "Viewer: 1A 2A 3A" (7 December 2026, relayed by the orchestrating session)'
  - id: viewer-library
    resource: ~/Projects/moonglow-viewer/crates/mgv-library/src/lib.rs (Library::open_file, set_opened_folder), crates/mgv-stage/src/subject.rs (read 2026-12-07, at d541897)
    title: The opened file's folder is a directory layer of the Viewer's load order at priority 99, above the game, for every resource type
  - id: experiment
    resource: mgv 0.7.1 render of a scratch folder written by the Toolset's test (target/viewer-experiment), 2026-12-07
    title: Which files beside a blueprint change what the Viewer's library draws
---

# Open in Moonglow Viewer: a design

## The owner's ruling (2026-12-07)

The owner ruled **"Viewer: 1A 2A 3A"**:[^ruling] a scratch folder (1A),
the item on every right-click menu that lists such an item, the area
view's placed objects included (2A), and the Viewer found in the order
of question 3, with an Options field for its path (3A). It is built in
Toolset 5.21 (`crates/mg-ui/src/open_in_viewer.rs`; the manual's
[Open in Moonglow Viewer](manual/02-main-window.md#open-in-moonglow-viewer)).
What was built:

- **The folder** is new for each open, under the Toolset's cache folder
  (`open-in-viewer/PID-N`). It holds the item as the editor has it
  (unsaved changes included), and each file the module, its haks,
  override, or the development folder give for it: the models,
  walkmeshes, textures, materials, and TXI files of the `Gatherer`'s
  walk; for a creature, the item blueprints that it wears
  (`Equip_ItemList`); and for an object, the 2DAs that its look reads
  (`appearance`, `gender`, `phenotype`, `racialtypes`, `capart`,
  `parts_chest`, `parts_robe`, `cloakmodel`, `wingmodel`,
  `tailmodel`, `baseitems`, `itempropdef`, `iprp_visualfx`,
  `visualeffects`, `progfx`, `placeables`, `genericdoors`,
  `doortypes`, `replacetexture`) where the load order's copy is not
  the game's. A model, a texture, or a walkmesh gets no 2DAs. The game's
  own files are not copied. An appearance row opens as a `.utc`,
  `.utp`, or `.utd` made for the row (`appearance_7.utc`,
  `placeables_12.utp`). A placed object opens as the blueprint that Add
  to Palette would make of it, with the items it holds, kept out of the
  module. The window deletes the folders more than a day old as it
  starts; newer ones can be another running Toolset's.
- **The menus**: Resources, the hak editor's list (the hak as it is
  now), the palette and the module tree (blueprints: grayed on a kind
  the Viewer does not open), the Appearance Gallery's pictures and its
  Textures list, a tile's textures list, and the area view's placed
  creature, item, placeable, or door.
- **The search**, a pure function of the platform, `PATH`, the home
  folder, the Windows program folders, the files that exist, and
  whether the Flatpak is installed (read from Flatpak's folders, no
  program started), so each platform's order is unit tested on Linux.
  An Options path that names no file finds nothing: the builder chose
  that one. On macOS the path may name the app.

## What the Viewer reads beside the item (checked 2026-12-07)

The Viewer's library makes the opened file's folder a directory layer
of its load order at priority 99, above the game and the Viewer's own
haks and folders.[^library] Nothing limits it to some types, so 2DAs
beside the file are read too. The Viewer's window was not started (the
tests use a stand-in). The same library was run through `mgv render`
on a folder that the Toolset's test wrote for a placeable blueprint
whose look is a hak's placeables.2da row, model, and texture:[^experiment]

| Beside the `.utp` | What it draws |
|---|---|
| All three | The hak's model, with the hak's texture |
| No `placeables.2da` | The game's row 0 (an armoire): the folder's 2DA is what gives the row |
| No model | Nothing: "No model: zz_rock (placeables.2da row 0, ModelName) isn't in the module, its haks or the game" |
| No texture | The hak's model, untextured |

So the Viewer needs each of them, and the folder does not need to work
around the Viewer: it reads 2DAs beside the file. A creature's items
are read by `EquippedRes` through the same load order
(`mgv-stage`'s `subject.rs`), so the worn `.uti` files beside it are
used. This was read in the code, not run: the experiment used a
placeable alone.

The owner ruled that the Toolset offers **Open in Moonglow Viewer** on
the files that the Viewer reads, when the Viewer is installed, with the
module's haks and load order.[^owner] One fact makes this a choice: the
Viewer's window takes **one file path** and nothing else.[^main] It has no
`--hak`, `--root`, or resource name. Those are options of `mgv`, the
Viewer's command line, alone.[^manual] The window also cannot open an
appearance row from the command line.

## What the Viewer can take today (0.7.1)

- `moonglow-viewer PATH`: it opens the file. A file's folder acts as an
  override folder: textures, materials, and supermodels beside the file
  are used before the game's.[^manual]
- It reads `.mdl`, `.wok`, `.pwk`, `.dwk`, `.tga`, `.dds`, `.plt`,
  `.utc`, `.uti`, `.utp`, and `.utd`.
- Haks and folders added with **File › Add Hak** are kept in the
  Viewer's settings for every later start.
- Each start is a new window. The Viewer has no way to receive a file
  into a window that is already open.

## How the module's files reach the Viewer (question 1)

**A. The Toolset writes a scratch folder (recommended).** The Toolset
already finds every file that the game draws an object with (the
`Gatherer` of **Export Files** and `mg model-files`).[^gatherer] For Open
in Moonglow Viewer it writes the item and those files, taken from the
module's load order (the module, its haks, override, and development
folder), into a new folder in the Toolset's cache. It then starts
`moonglow-viewer FOLDER/ITEM`.

- It works with the Viewer that the owner has now (0.7.1).
- It shows **unsaved changes**: the Toolset writes the blueprint as it
  is in the editor, not as it is on disk.
- An **appearance row** opens as a creature blueprint that the Toolset
  makes for that row (`Appearance_Type`), which the Viewer assembles as
  the game does.
- The folder also gets the 2DAs that the look reads (`appearance`,
  `parts_*`, `placeables`, `genericdoors`, `baseitems`, `capart`) where the
  module or a hak changes them. Without them, the Viewer would use the
  game's rows.
- The game's own files are not copied. The Viewer reads those from the
  game.
- Old scratch folders are deleted when the Toolset starts.

**B. The Viewer's window takes `--hak`, `--root`, `--folder`, and a
resource name (Viewer 0.8).** The Toolset passes the module's haks and
folders and the item's name. This needs work in the Viewer (another
project), a version check, and options that are not kept in the
Viewer's settings. It reads only what is saved on disk, so unsaved
changes do not show, and a module in a `.mod` file needs a reader for it
in the Viewer.

**C. Both:** B where the Viewer is 0.8 or newer, A otherwise. This is
two ways to keep and test.

## Where the item goes (question 2)

**A. On every right-click menu that lists such an item (recommended):**

- **Resources** (the resource browser): models, textures, and blueprints.
- The **Hak editor**'s list.
- The **palette**: a blueprint.
- The **module tree**: a blueprint of the module.
- The **Appearance Gallery**: a row.
- A model's **Textures** list: a texture.
- The **area view**: a placed creature, item, placeable, or door, as it
  is placed (its own colors and parts).

**B.** The same, without the area view's placed objects.

The item is not shown when no Viewer is found, and it is grayed on a
resource that the Viewer does not read.

## How the Viewer is found (question 3)

The Toolset looks for it in this order:

1. `moonglow-viewer` on the `PATH`.
2. Linux: `~/.local/bin`, then the Flatpak
   `io.github.moonglow_toolset.MoonglowViewer`.
3. Windows: `%LOCALAPPDATA%\Programs\Moonglow Viewer\moonglow-viewer.exe`,
   then `Program Files\Moonglow Viewer\` (the installer's
   `{autopf}`).[^packaging]
4. macOS: `/Applications/Moonglow Viewer.app` and `~/Applications/`.

An AppImage can be anywhere. **A (recommended):** also give **Options**
a field, **Moonglow Viewer**, for its path. Empty means "find it". **B:**
find it only.

The Toolset looks once at start and again when Options closes, not on
each right-click.

## Questions for the owner

1. **What is passed:** a scratch folder of the item and its files (**A**,
   recommended), the Viewer's own `--hak` options in 0.8 (B), or both (C).
2. **Where:** every right-click menu with such an item, the area view's
   placed objects included (**A**, recommended), or without the area view
   (B).
3. **The Viewer's path:** found, plus a field in Options (**A**,
   recommended), or found only (B).

Answer line: `Viewer: 1A 2A 3A`

[^owner]: The owner's ruling T6, relayed by the orchestrating session on 7 December 2026.
[^ruling]: "Viewer: 1A 2A 3A", 7 December 2026.
[^library]: Moonglow Viewer's `Library::set_opened_folder` (`crates/mgv-library/src/lib.rs`), at d541897.
[^experiment]: `mgv render --no-user-dir FOLDER/zz_rockbp.utp`, mgv 0.7.1, one class of file taken away at a time.
[^main]: `apps/moonglow-viewer/src/main.rs` in Moonglow Viewer, at d541897.
[^manual]: Moonglow Viewer's manual, chapters 1 and 5.
[^gatherer]: `mg_preview::files::Gatherer`; `mg model-files` in [the command line](manual/11-command-line.md).
[^packaging]: Moonglow Viewer's `packaging/windows/moonglow-viewer.iss` (`DefaultDirName={autopf}\Moonglow Viewer`, `PrivilegesRequired=lowest`).
