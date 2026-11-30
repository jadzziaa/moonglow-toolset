---
type: Manual Page
title: Getting started
description: What Moonglow needs, installing it, the first start (finding the game) and a first module.
tags: [manual, installing]
generated: { by: claude-code/claude-opus-5-5, at: 2026-11-30T01:28:43Z }
---

# Getting started

## What you need

- **Neverwinter Nights: Enhanced Edition**, installed (Steam, GOG or
  Beamdog). Moonglow reads the game's data (tilesets, models, 2DA tables,
  the talk table, scripts) from the installation; it ships none of it.
- A graphics card with **Vulkan**, **Metal** (macOS) or **Direct3D 12**
  (Windows) for the area viewer and model previews (OpenGL is tried where
  none of them is there). Everything else works without one.
- Linux (x86-64, a 2022 or newer distribution), Windows 10 or 11 (x64),
  or macOS 11 or newer (Apple silicon or Intel).

## Installing

- **Linux, AppImage**: make the file executable (`chmod +x
  Moonglow-*.AppImage`) and run it. To have it in your application menu,
  use your desktop's AppImage integration (for example Gear Lever or
  AppImageLauncher).
- **Linux, Flatpak**: `flatpak install Moonglow-*.flatpak`. The sandbox
  sees the game where Steam installs it and the game's user folder; a game
  elsewhere needs its folder allowed (see
  [Troubleshooting](13-troubleshooting.md)).
- **Windows**: run `Moonglow-*-setup.exe`. It installs for your user
  without administrator rights (or for all users, if you choose), adds a
  Start menu entry and, if you check it, opens `.mod` files with Moonglow.
- **Windows, Scoop**: `scoop bucket add moonglow
  https://github.com/jadzziaa/moonglow-toolset`, then `scoop install
  moonglow`; `scoop update moonglow` for a newer release.
- **Windows, zip**: unpack it and run `moonglow.exe`. Nothing is
  installed: no Start menu entry, no `.mod` association.
- **macOS**: open the disk image and drag **Moonglow Toolset** into
  Applications. The app is not notarized by Apple, so macOS refuses to
  open it the first time. Open **System Settings › Privacy & Security**
  and choose **Open Anyway** beside the message about Moonglow Toolset (on
  macOS 14 and older, right-click the app and choose **Open**).

## The first start

Moonglow looks for the game where Steam installs it and for the game's
user folder (where your modules, haks, talk tables and override live):

| System | Game | User folder |
| --- | --- | --- |
| Linux | `~/.local/share/Steam/steamapps/common/Neverwinter Nights` (also Steam's Flatpak) | `~/.local/share/Neverwinter Nights` |
| Windows | `C:\Program Files (x86)\Steam\steamapps\common\Neverwinter Nights` | `Documents\Neverwinter Nights` |
| macOS | `~/Library/Application Support/Steam/steamapps/common/Neverwinter Nights` | `~/Documents/Neverwinter Nights` |

A game in another Steam library (on a second drive, say) is found too:
Moonglow reads the list of libraries Steam keeps. So is GOG's usual
folder on Linux (`~/GOG Games/Neverwinter Nights Enhanced Edition`) and
Windows (`GOG Galaxy\Games\Neverwinter Nights Enhanced Edition` under
Program Files, or `GOG Games\Neverwinter Nights Enhanced Edition` on any
drive), and the game Beamdog's client installed (in the libraries its
settings list, else in `Beamdog Library` in your home folder). On
Windows, Steam installed in a folder of your choosing is found through
the registry, where its installer notes the folder. On macOS only
Steam's and Beamdog's folders are looked in: a game from GOG there is
set in Options, as below.

The log says where it found the game ("Game data loaded from …"): at
first it is closed, and its last line shows in the Status Bar at the
bottom of the window, beside the **Log** switch that opens it. In a
window 1400 or more wide the Status Bar also shows the game's folder at
its right. If the game is somewhere else (a folder of your own, say),
choose **Tools › Options › Folders** (the **Options** tab opens on
that page). Set **Neverwinter Nights installation** (the folder with `data/`
and `bin/` in it) and, if needed, **NWN user folder (haks, override,
modules)**.

## The Welcome page

With no module open, the **Welcome** tab shows Moonglow's version and,
in three columns, Recent Modules; Start and Status; and Learn. In a
narrower window it has two (Recent Modules over Learn, beside Start
over Status), then one, and the page scrolls where it does not fit:

- **Recent Modules**: the modules you opened last, newest first, each
  its name (a module folder or a nasher project with a `/` after it, a
  `.mod` or `.nwm` without) over the folder it is in (`~` for your
  home folder; the whole path in its tooltip), and at the row's right
  end when it was opened last ("2 hours ago"; a module from before
  Moonglow kept the times shows none until it is opened again; saving
  does not change the time). A click, or Enter or
  Space on the row, opens it; Tab goes from row to row, those below
  the window's edge too. A right click on a row › **Remove from List**,
  or Delete on the row Tab reached, takes it off the list, with its time
  and the areas remembered as opened lately in it; the module's files
  are left as they are, and opening it again puts it back. The module
  open can't be taken off. Before your first module it says "No module
  opened yet." The same list is **File › Recent Modules** (its last
  row, **Remove from List**, names the same modules to take off), and a
  module's `.mod`, `.nwm` or folder dropped on the window opens too.
- **Start**: **New Module…**, **Open Module…** and **Open Folder…**, each
  with its key as you bound it (Tools › Options › Keyboard).
- **Without a Module**: what opens with no module: **Open Hak…**,
  **New Hak**, **Open Tileset…**, **New Tileset…**, **2DA File…**,
  **Talk Table**, **Resource Browser** and **Appearance Gallery** (also
  in Tools).
- **Status**: **Game data found** and the game's folder, or where none
  was found what to do, with **Options…** (it opens on Folders). A newer
  release is told here, with its buttons ([updates](02-main-window.md#updates)),
  and "Checking for updates…" while Moonglow asks.
- **Learn**: **User Manual**, and a link to each of its chapters (but
  the two on writing plugins, which are in its contents), which opens
  the manual on that chapter; under **Help**, **Command
  Palette…**, **Check for Updates…** and **About Moonglow Toolset**.

The Status Bar shows the page's keys: New module, Open module, and Go
to resource or command (Quick Open).

## A first module

1. **File › New Module…** (Ctrl+N) asks for a **Module name**; **Create**
   makes an empty module, as Aurora's module wizard does, and opens the
   **Area Wizard**.
2. The Area Wizard makes an area in three steps: give it a name and
   pick a tileset (**Next >**), choose a size (**Next >**), and press
   **Finish**. With **Open area in the Area Viewer**
   checked (as it is at first), the area opens in the area viewer. For another area later,
   choose **Wizards › Area Wizard…** (Ctrl+Alt+A), or **New Area** (the
   plus) on the Module panel's tab bar. While no area is open in front,
   the editor area shows **No area open**, with **Area Wizard…** and
   **Go to Start** buttons.
   The tileset list is driven from the keyboard as well as the mouse:
   **Up**, **Down**, **Home**, **End**, **Page Up** and **Page Down** move the
   choice, and typing a tileset's first letters goes to it (the keys of a list
   box; the name field has the keyboard first, and **Down** in it goes on into
   the list).
3. Choose a blueprint in the **Palette** panel on the right (a creature,
   a placeable…) and click in the area to place it.
4. **File › Save** (Ctrl+S). A module never saved asks where first, and
   offers its name as a `.mod` in your user folder's `modules` folder,
   where the game finds it to test.
5. **Build › Test Module** (F9) saves the module and starts the game on it,
   with your first local character at the start location.

The following chapters cover each part in detail.
