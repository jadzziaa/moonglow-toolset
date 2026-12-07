---
type: Proposal
title: 'Open in Moonglow Viewer: a design'
description: How the Toolset could open a model, texture, blueprint, or appearance row in Moonglow Viewer's window with the module's haks and load order (ruling T6, for 5.21) - what the Viewer's window can take today (one file path, no --hak or --root), the three ways to give it the module's files, where the menu item goes, how the Viewer is found, and the questions for the owner with a recommendation each.
tags: [proposal, viewer, integration]
status: draft
generated: { by: claude-code/claude-opus-5-5, at: 2026-12-07T05:25:32Z }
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
---

# Open in Moonglow Viewer: a design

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
[^main]: `apps/moonglow-viewer/src/main.rs` in Moonglow Viewer, at d541897.
[^manual]: Moonglow Viewer's manual, chapters 1 and 5.
[^gatherer]: `mg_preview::files::Gatherer`; `mg model-files` in [the command line](manual/11-command-line.md).
[^packaging]: Moonglow Viewer's `packaging/windows/moonglow-viewer.iss` (`DefaultDirName={autopf}\Moonglow Viewer`, `PrivilegesRequired=lowest`).
