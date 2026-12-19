---
type: Manual Page
title: Getting started
description: What Moonglow needs, installing it, the first start (finding the game) and a first module.
tags: [manual, installing]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T08:03:40Z }
---

# Getting started

## What you need

- **Neverwinter Nights: Enhanced Edition**, installed from Steam, GOG, or
  Beamdog. Moonglow reads the game's data from the installation: the
  tilesets, the models, the 2DA tables, the talk table, and the scripts.
  Moonglow ships none of this data.
- A graphics card with **Vulkan**, **Metal** (macOS), or **Direct3D 12**
  (Windows). The area viewer and the model previews need it. If none of
  them is there, Moonglow tries OpenGL. Everything else works without a
  graphics card.
- One of these systems:
  - Linux (x86-64), on a distribution from 2022 or newer;
  - Windows 10 or 11 (x64);
  - macOS 11 or newer, on Apple silicon or Intel.

## Installing

- **Linux, AppImage**: Make the file executable (`chmod +x
  Moonglow-*.AppImage`). Then run it. To put it in your application menu,
  use the AppImage integration of your desktop, for example Gear Lever or
  AppImageLauncher.
- **Linux, Flatpak**: Run `flatpak install Moonglow-*.flatpak`. The
  sandbox sees the game where Steam installs it. The sandbox also sees the
  game's user folder. If the game is in a different folder, you must allow
  that folder (see [Troubleshooting](13-troubleshooting.md)).
- **Windows**: Run `Moonglow-*-setup.exe`. The installer installs Moonglow
  for your user, without administrator rights. If you choose, it installs
  Moonglow for all users instead. It adds a Start menu entry. If you check
  the option, it also makes Windows open `.mod` files with Moonglow.
- **Windows, Scoop**: Run `scoop bucket add moonglow
  https://github.com/jadzziaa/moonglow-toolset`, then `scoop install
  moonglow`. To get a newer release, run `scoop update moonglow`.
- **Windows, zip**: Unpack the zip file and run `moonglow.exe`. This
  installs nothing: you get no Start menu entry and no `.mod` association.
- **macOS**: Open the disk image and drag **Moonglow Toolset** into
  Applications. Apple has not notarized the app. Thus macOS refuses to open
  it the first time. Open **System Settings › Privacy & Security**. Then
  choose **Open Anyway** beside the message about Moonglow Toolset. On
  macOS 14 and older, right-click the app and choose **Open** instead.

## The first start

Moonglow looks for the game in the folder where Steam installs it.
Moonglow also looks for the game's user folder. Your modules, haks, talk
tables, and override are in the user folder.

| System | Game | User folder |
| --- | --- | --- |
| Linux | `~/.local/share/Steam/steamapps/common/Neverwinter Nights` (also Steam's Flatpak) | `~/.local/share/Neverwinter Nights` |
| Windows | `C:\Program Files (x86)\Steam\steamapps\common\Neverwinter Nights` | `Documents\Neverwinter Nights` |
| macOS | `~/Library/Application Support/Steam/steamapps/common/Neverwinter Nights` | `~/Documents/Neverwinter Nights` |

Moonglow also finds these games:

- A game in a different Steam library, for example on a second drive.
  Moonglow reads the list of libraries that Steam keeps. On Linux it
  also checks `~/.steam/debian-installation` and the `Steam` folder under
  `XDG_DATA_HOME` if you set that variable to an absolute path.
- A game in `~/GOG Games/Neverwinter Nights Enhanced Edition` on Linux
  or in the `game` folder inside it.
- A game in GOG's usual folders on Windows: `GOG Galaxy\Games\Neverwinter
  Nights Enhanced Edition` under Program Files, or `GOG Games\Neverwinter
  Nights Enhanced Edition` on any drive.
- The game that Beamdog's client installed. Moonglow looks in the
  libraries that the client's settings list. Otherwise, it looks
  in `Beamdog Library` in your home folder.
- On Windows, a Steam installed in a folder of your choice. Moonglow finds
  it through the registry, where the Steam installer records the folder.

On macOS, Moonglow looks only in Steam's folders and Beamdog's folders. If
your game on macOS is from GOG, set its folder in Options, as below.

The log tells you where Moonglow found the game ("Game data loaded from
…"). At first the log is closed. Its last line shows in the Status Bar at
the bottom of the window, beside the **Log** switch. The **Log** switch
opens the log. If the window is 1400 or more wide, the Status Bar also
shows the game's folder at its right end.

If the game is in a different place, for example a folder of your own,
choose **Tools › Options › Folders**. The **Options** tab opens on that
page. Set **Neverwinter Nights installation**. This is the folder that
contains `data/` and `bin/`. If necessary, also set **NWN user folder
(haks, override, modules)**.

## The Welcome page

When no module is open, the **Welcome** tab shows Moonglow's version. It
also shows three columns: Recent Modules; Start and Status; and Learn. In a
narrower window, the page has two columns: Recent Modules over Learn,
beside Start over Status. In a window that is narrower again, it has one
column. Where the page does not fit, it scrolls.

- **Recent Modules**: This list shows the modules that you opened last,
  newest first.
  - Each row shows the module's name over the folder that contains it.
  - The name of a module folder or of a nasher project has a `/` after it.
    The name of a `.mod` or a `.nwm` has none.
  - The folder shows `~` for your home folder. Its tooltip shows the full
    path.
  - At the right end of the row, the list shows when you last opened the
    module ("2 hours ago"). A module from before Moonglow kept these times
    shows no time until you open it again. Saving does not change the time.
  - To open a module, click its row, or press Enter or Space on the row.
  - Tab moves from row to row. This includes the rows below the edge of
    the window.
  - To take a module off the list, right-click its row and choose
    **Remove from List**. Or press Delete on the row that Tab reached.
    Moonglow then also forgets the module's time and the areas that it
    remembers as recently opened in that module. Moonglow does not change
    the module's files. If you open the module again, it comes back on the
    list.
  - You cannot take the open module off the list.
  - Before you open your first module, the list says "No module opened
    yet."
  - **File › Recent Modules** shows the same list. Its last row,
    **Remove from List**, names the same modules, so that you can take
    them off.
  - You can also drop a module's `.mod`, `.nwm`, or folder on the window.
    The module then opens.
- **Start**: **New Module…**, **Open Module…**, and **Open Folder…**. Each
  shows its key, as you bound it in Tools › Options › Keyboard.
- **Without a Module**: These commands open without a module:
  **Open Hak…**, **New Hak**, **Open Tileset…**, **New Tileset…**,
  **2DA File…**, **Talk Table**, **Resource Browser**, and **Appearance Gallery**. All
  eight are also in the Tools menu.
- **Status**: If Moonglow found the game data, this shows
  **Game data found** and the game's folder. If Moonglow found none, it
  tells you what to do, with an **Options…** button. **Options…** opens
  on Folders. If there is a newer release, this column tells you, with the
  buttons for it ([updates](02-main-window.md#updates)). While Moonglow
  asks for updates, it shows "Checking for updates…".
- **Learn**: This column shows **User Manual** and a link to each chapter
  of the manual. Each link opens the manual on its chapter. The two
  chapters on writing plugins have no link here: they are in the manual's
  contents. Under **Help**, the column shows **Command Palette…**,
  **Check for Updates…**, and **About Moonglow Toolset**.

The Status Bar shows the keys of the page: New module, Open module, and
Go to resource or command (Quick Open).

## A first module

1. Choose **File › New Module…** (Ctrl+N). It asks for a
   **Module name**. **Create** makes an empty module, as the module wizard
   of Aurora does. Then it opens the **Area Wizard**.
2. The Area Wizard makes an area in three steps:
   1. Give the area a name and pick a tileset. Press **Next >**.
   2. Choose a size. Press **Next >**.
   3. Press **Finish**.

   If **Open area in the Area Viewer** is checked, the area opens in the
   area viewer. At first, it is checked. To make another area later,
   choose **Wizards › Area Wizard…** (Ctrl+Alt+A). Or choose **New Area**
   (the plus) on the tab bar of the Module panel. While no area is open in
   front, the editor area shows **No area open**, with the buttons
   **Area Wizard…** and **Go to Start**.

   You can use the tileset list with the keyboard as well as with the
   mouse. These are the keys of a list box:
   - **Up**, **Down**, **Home**, **End**, **Page Up**, and **Page Down**
     move the choice. **Page Up** and **Page Down** go by a page: the rows
     in sight, less one. This is the same in every list of Moonglow. If
     no row is chosen, these keys choose the first row, and **End**
     chooses the last row.
   - If you type the first letters of a tileset, the choice goes to it.
   - At first the name field has the keyboard. **Down** in the name field
     moves on into the list.
3. Choose a blueprint in the **Palette** panel on the right, for example a
   creature or a placeable. Then click in the area to place it.
4. Choose **File › Save** (Ctrl+S). If you never saved the module, Moonglow
   first asks where to save it. It offers the module's name as a `.mod` in
   the `modules` folder of your user folder. The game finds the module
   there when you test it.
5. **Build › Test Module** (F9) saves the module. Then it starts the game
   on the module, with your first local character at the start location.

The chapters that follow tell you about each part in detail.
