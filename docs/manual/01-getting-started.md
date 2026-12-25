---
type: Manual Page
title: Getting started
description: Install Moonglow, find the game, and build your first playable module.
tags: [manual, installing]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-25T06:38:58Z }
sources:
  - { id: packages, resource: packaging/README.md }
  - { id: folders, resource: crates/mg-resman/src/install.rs }
  - { id: welcome, resource: crates/mg-ui/src/welcome.rs }
  - { id: wizard, resource: crates/mg-ui/src/wizards.rs }
---

# Getting started

## What you need

Install **Neverwinter Nights: Enhanced Edition** from Steam, GOG, or
Beamdog. Moonglow reads the game's tilesets, models, 2DA tables, talk
table, and scripts from your installation. It includes no game data.

| System | Requirements |
| --- | --- |
| Linux | x86-64, distribution from 2022 or later |
| Windows | Windows 10 or 11, x64 |
| macOS | macOS 11 or later, Apple silicon or Intel |

For the area viewer and model previews, use a graphics card with Vulkan,
Metal (macOS), or Direct3D 12 (Windows). If none is available, Moonglow
tries OpenGL. You can use the other editors without a graphics card.

## Installing

Choose one package for your system.

### Linux

- **AppImage**. Put the download in a folder you can write to. For a new
  installation, name it `Moonglow.AppImage`. Run `chmod +x Moonglow.AppImage`
  in that folder. Then start the file. To add it to your application menu,
  use a tool such as Gear Lever or AppImageLauncher.
  [Updates](02-main-window.md#installing-an-update) keep the same path.
- **Flatpak**. Run `flatpak install Moonglow-*.flatpak`. The sandbox can
  read the usual Steam and NWN user folders. If you keep the game
  elsewhere, [give Flatpak access to that folder](13-troubleshooting.md).

### Windows

- **Installer**. Run `Moonglow-*-setup.exe`. Installation for your account
  needs no administrator rights. You can also install for all users.
  The installer adds a Start menu entry and can associate `.mod` files
  with Moonglow.
- **ZIP file**. Unpack the archive. Run `moonglow.exe`. This adds no
  Start menu entry or file association.
- **Scoop**. Add the bucket once, then install Moonglow.

```text
scoop bucket add moonglow https://github.com/jadzziaa/moonglow-toolset
scoop install moonglow
```

To update a Scoop installation, run `scoop update moonglow`.

### macOS

1. Open the disk image.
2. Drag **Moonglow Toolset** into Applications.
3. Open the app.

Apple has not notarized the app, so macOS can block the first start.
If it does, open **System Settings › Privacy & Security**. Choose
**Open Anyway** beside the Moonglow Toolset message. On macOS 14 or
earlier, right-click the app and choose **Open** instead.

## The first start

Moonglow looks for two folders. The game folder contains `data/` and
`bin/`. The user folder holds your modules, haks, talk tables, and
override files.

| System | Game | User folder |
| --- | --- | --- |
| Linux | `~/.local/share/Steam/steamapps/common/Neverwinter Nights` (also Steam's Flatpak) | `~/.local/share/Neverwinter Nights` |
| Windows | `C:\Program Files (x86)\Steam\steamapps\common\Neverwinter Nights` | `Documents\Neverwinter Nights` |
| macOS | `~/Library/Application Support/Steam/steamapps/common/Neverwinter Nights` | `~/Documents/Neverwinter Nights` |

To check the game path, click **Log** in the Status Bar. Look for
"Game data loaded from …". The log starts closed. Its last line appears
beside **Log**. At widths of 1400 points or more, the Status Bar also
shows the game folder on the right.

If Moonglow cannot find the game, or if you use GOG on macOS, set the
folders yourself.

1. Choose **Tools › Options › Folders**.
2. Set **Neverwinter Nights installation** to the game folder.
3. If necessary, set **NWN user folder (haks, override, modules)**.

### Other folders Moonglow checks

- **Steam**. Moonglow checks every Steam library, including those on
  other drives. On Windows, it finds Steam through the registry.
  On Linux, it also checks `~/.steam/debian-installation` and the
  `Steam` folder under `XDG_DATA_HOME` if that path is absolute.
- **GOG on Linux**. Moonglow checks
  `~/GOG Games/Neverwinter Nights Enhanced Edition` and its `game` folder.
- **GOG on Windows**. Moonglow checks `GOG Galaxy\Games\Neverwinter Nights Enhanced Edition`
  under Program Files and `GOG Games\Neverwinter Nights Enhanced Edition` on any drive.
- **Beamdog**. Moonglow checks the libraries in the client's settings.
  Otherwise, it checks `Beamdog Library` in your home folder.

## The Welcome page

With no module open, the **Welcome** tab shows the Moonglow version and
three columns. In a narrower window, **Recent Modules** sits above
**Learn**, beside **Start** and **Status**. The narrowest layout uses
one column. Scroll to see any content below the window.

### Open a module

Drop a `.mod`, a `.nwm`, or a module folder on the window. Or choose
**Open Module…** or **Open Folder…** under **Start**. The buttons show
your shortcuts from **Tools › Options › Keyboard**. The Status Bar shows
the keys for New Module, Open Module, and Quick Open.

**Recent Modules** and **File › Recent Modules** list the last modules
you opened, newest first. An empty list says "No module opened yet."

- Click a row to open it. Or use Tab to reach any row, even below the
  window, and press Enter or Space.
- A trailing `/` marks a module folder or nasher project. A `.mod` or
  `.nwm` archive has no slash. Below the name, `~` means your home
  folder. Point to the path to see it in full.
- The time on the right shows when you last opened the module. Saving
  does not change it. Older entries show a time after you reopen them.

To remove a closed module, right-click its row and choose **Remove from
List**. You can also press Delete on the focused row or use **File ›
Recent Modules › Remove from List**. This clears the time and recent
areas for that module. Your files stay intact. Reopen the module to
restore its entry.

### Work without a module

- **Without a Module** offers **Open Hak…**, **New Hak**, **Open
  Tileset…**, **New Tileset…**, **2DA File…**, **Talk Table**, **Resource
  Browser**, and **Appearance Gallery**. The **Tools** menu has the same
  commands.
- **Status** shows **Game data found** and the folder, or **Options…**
  to set the folders. It shows "Checking for updates…" during a check
  and offers [updates](02-main-window.md#updates) when available.
- **Learn** links to the **User Manual** and its chapters. Open the two
  plugin development chapters from the manual's contents. **Help**
  offers **Command Palette…**, **Check for Updates…**, and **About
  Moonglow Toolset**.

## A first module

1. Choose **File › New Module…** (Ctrl+N) or **New Module…** under **Start**.
2. Enter a **Module name**.
3. Click **Create**. Moonglow creates an empty module and opens the **Area Wizard**.
4. Name your first area.
5. Select a tileset.
6. Click **Next >**.
7. Choose the area size.
8. Click **Next >**.
9. Leave **Open area in the Area Viewer** checked.
10. Click **Finish**. The area opens.
11. In **Palette** on the right, choose a blueprint, such as a creature or placeable.
12. Click in the area to place it.
13. Choose **File › Save** (Ctrl+S).
14. Save the proposed `.mod` file in the `modules` folder of your NWN user folder.
15. Choose **Build › Test Module** (F9). Moonglow saves the module and starts the game.
    Your first local character appears at the start location.

The game looks for the module in that `modules` folder. For other test
options, see [Test Module](09-build-and-test.md#test-module).

### Choose a tileset with the keyboard

The wizard starts in the name field. Press Down to enter the list.
Type the first letters of a tileset to select it.

In a list, Up and Down move one row. Home and End move to the first
and last rows. Page Up and Page Down move by the visible row count
minus one. With no selection, these keys select the first row except
for End, which selects the last.

### Add another area

Choose **Wizards › Area Wizard…** (Ctrl+Alt+A) or click **New Area**
(the plus sign) on the Module panel's tab bar. If no area is in front,
**No area open** offers **Area Wizard…** and **Go to Start**.
