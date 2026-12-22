---
type: Manual Page
title: Options
description: Every page of the Options tab, theme files, and where the settings are kept.
tags: [manual, options]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-22T10:43:51Z }
status: stable
stale_after: 2027-03-13T00:00:00Z
sources:
  - id: nwnsc-115
    resource: "https://github.com/nwneetools/nwnsc/releases/tag/v1.1.5"
  - id: external-compiler
    resource: "crates/mg-module/src/external_compiler.rs, ExternalCompiler and collect_messages"
  - id: area-options
    resource: "crates/mg-ui/src/options.rs, OptionsPage::Area"
  - id: animation-focus
    resource: "crates/mg-ui/src/area_view.rs, animates_now, and crates/mg-ui/src/model_view.rs"
---

# Options

Open **Tools › Options**. Select a page on the left. Options opens as a tab,
or in its own window if you chose **As Floating Windows** under General ›
Editors. You can dock it like any other editor.

**OK** saves all eleven pages at once, including the theme and interface
size. With the pointer over Options and no text field active, **Enter** does
the same. To discard changes on every page, click **Cancel**, close the tab,
or press Escape.

Most changes leave the module open. Moonglow reloads game data if you change
the game or user folder, folder aliases, Workshop or userpatch settings, or
switch to another installed game language. It asks about unsaved work before
reopening the module from disk.

Each page lists Aurora's options in their familiar order, followed by
Moonglow's additions. The General page fits one to three columns. On wide
screens they group Editors through Testing, Windows and Tabs through
Appearance, and Questions through Troubleshooting. On narrower screens the
last two groups share a column. Labels move above their controls as needed.

## Folders

### Game Installation

- **Neverwinter Nights installation** points to the game folder containing
  `data/` and `bin/`.
- **NWN user folder (haks, override, modules)** holds your modules, haks, talk
  tables, override, and characters. Leave it blank to use `NWN_HOME` or
  `NWN_USER_DIRECTORY`, then the game's usual folder if neither is set.
  `moonglow --user-dir FOLDER` overrides this choice for one run. You can
  make a shortcut for each test folder. Options shows the override and
  saves any change for next time.
- **Follow nwn.ini's folder aliases** is on by default. Moonglow and `mg`
  read and write files in the folders listed under `[Alias]` in `nwn.ini`
  (`HAK=`, `TLK=`, `OVERRIDE=`, `DEVELOPMENT=`, `MODULES=`, `PATCH=`…).
  For example, you can share haks and talk tables with the original game.
  Options lists the aliases below the user folder. If `nwn.ini` belongs to
  another installation, clear the box to use the user folder's own
  subfolders (`mg --no-aliases`).

Relative aliases start in the user folder. Under Proton or Wine, Moonglow
resolves Windows paths such as `C:\users\steamuser\Documents\…` through the
user folder's Wine prefix. A leading `~` in a folder you enter means your
home folder, as in `~/.local/share/Neverwinter Nights`. Missing folders
appear below the field and in the log when game data loads.

### Game Content

Workshop and userpatch content are off by default, as in Aurora. Other
players need the same content if your module relies on it. Changing either
setting reloads game data.

- **Read Steam Workshop content** includes downloaded items (`mg --workshop`).
  Your own `override` takes priority over each item's `override`. Moonglow
  finds haks and talk tables by name. An item's `portraits`, `ambient`, and
  `music` take priority over the game's files but yield to yours. Open an
  item's module with **File › Open**.

  The setting also controls how [Test Module](09-build-and-test.md#test-module)
  starts the Steam game. If you unsubscribe from an item but its files stay
  on disk, Moonglow still sees it and the game does not. See
  [Build, verify and test](09-build-and-test.md).
- **Read userpatch.ini's haks** loads packages such as the HD Pack in the
  area view and previews (`mg --userpatch`). Moonglow reads the haks listed
  in `userpatch.ini` (`PatchFile000=…` and up, highest number first) from
  the user folder's `patch` directory or the `PATCH` alias in `nwn.ini`.
  The module and its haks take priority over these files, which in turn
  take priority over `override`. This includes music and ambient sounds.
  Verify excludes the patch files themselves from the module's custom
  content checks.
- **Reload haks, override and development when they change** is on by
  default. Moonglow watches for changes and checks every few seconds if
  the system cannot send notifications. This also covers nasher projects,
  module folders, `.mod` files, and open tilesets. See
  [Build, verify and test](09-build-and-test.md), [Modules](03-modules.md),
  and [Areas](04-areas.md).

Verify flags references that work only on your computer with “only in
userpatch.ini's haks”, “only in your override folder”, or “only in a Steam
Workshop item”. It also warns when it finds a custom talk table there first.
Players who lack that table cannot load the module. To exclude intentional
overrides from the report, use **Also leave out** in [Verify](#verify).

### Moonglow Viewer

Use **Browse…** to set the **Moonglow Viewer program** for
[Open in Moonglow Viewer](02-main-window.md#open-in-moonglow-viewer).
On macOS you can select `Moonglow Viewer.app`. In the Toolset Flatpak,
choose a program that runs inside its sandbox.

Leave the field blank to search the usual installation locations. If you
enter a path, Moonglow checks only that path. The line below shows the
result. The menu command appears only when Moonglow finds the Viewer.
Moonglow checks again when you close Options.

### Sending Files

- **Scratch folder (To Scratch)** receives loose files from **To Scratch**
  in the script editor or the area header's More menu, and from **Export ›
  Copy to Scratch Folder** in the module tree. You can send an area or a
  script with its compiled copy. Leave this blank to choose a folder on
  first use. See [Modules](03-modules.md).
- **NWSync upload command** runs when you click **Upload** in **Build ›
  Publish to NWSync**. It runs in the repository folder (`{folder}`) once
  per part (`{part}`). Check **It reads what I type** to type input below
  the output, as for a project command with `input = true`. A project's
  `[nwsync] upload` takes precedence. See
  [Uploading to the web server](09-build-and-test.md#uploading-to-the-web-server).

## Area

### View

- **Background Color** uses the area's fog color unless you check **Custom**.
- **Show Encounter Spawnpoint Markers** draws a wireframe prism at each spawn
  point. An arrow shows which way the creature will face. **Height** and
  **Width** are in tenths of a meter, initially 12 and 4.
- **Show Door Orientation Arrows** shows which way doors face.
- **Show stores as $ signs** replaces facing arrows with the game's store
  marker.
- **Show the turning and tilt rings around selected objects** is on by
  default. Drag the ring to turn the selection. Hold Shift for two tilt
  rings and arrows to move along one axis. See [Areas](04-areas.md).
- **Middle drag moves the view** (off) swaps middle drag and Alt + middle drag.
  Turn it on to pan with middle drag (like Ctrl + drag) and turn with Alt +
  middle drag. Right drag always turns [the camera](04-areas.md#the-camera).

### Graphics

For a slow GPU, try lower **Area view resolution** first. To save memory,
limit **Largest textures** or reduce **Anti-aliasing**.

**Shadows quality** is also in the area's
[Lighting](04-areas.md#lighting) popover. Turn on **Shadows** to see it.

- **Fast** (default) uses a shadow map. It handles large areas well, though
  nearby edges can look soft or stepped when the whole area is in view.
  Skinned meshes, such as robes and dragon wings, cast shadows. A light
  casts shadows from every creature, dynamic placeable, and door in reach.
- **High** uses the game's stencil shadow volumes. Each mesh marked
  `shadow` extends away from the sun or a creature's light. Edges match
  the view's resolution and smoothing. The depth and stencil buffer uses
  the view's dimensions and sample count. Drawing many tiles at once costs
  more. Moonglow prepares shadows in the background the first time a model
  casts one. They appear a few frames after the area opens (about 30 ms
  in the largest stock area).

  As in the game, skinned meshes cast no shadows on High. Each light covers
  all creatures in reach but only the six nearest dynamic placeables and
  doors that cast shadows. In a test with 100 such objects and three lamps,
  each lamp took about 1 ms.

**Largest textures** helps on integrated GPUs and cards with 2 to 4 GB of
memory. **As they are** (default) keeps full size. **1024**, **512**, and
**256 pixels** omit larger levels, as the game's lower texture quality does.
Changing this setting reloads the textures.

Halving both dimensions cuts memory use to a quarter. Most stock textures
are 512 pixels or smaller. The Domains of Dread's woods use mostly 1024-pixel
textures, taking 870 MB at full size and 240 MB at 512. Above 1 GB (a
quarter of a gigabyte on integrated GPUs), Moonglow releases textures it
has not drawn recently and reloads them as needed.

Moonglow compresses TGA images of 64 pixels or more on load. The game's DDS
textures are already compressed. Compressed images use a quarter to an
eighth of the memory. In Tyrants of the Moonsea's area092, total texture
memory fell from 31 MB to 21 MB. Moonglow leaves these images uncompressed
on load.

- Tinted PLTs for armor, clothes, and bodies, to keep color boundaries sharp.
  Areas full of individually colored creatures get no saving on these.
- Normal, specular, and roughness maps.
- Particle images and textures that add their colors to the background.
  Small color errors would accumulate into blotches.

**Area view resolution** defaults to **Full**. At **75%** or **50%**, Moonglow
renders that fraction of the width and height and stretches the result.
The scene looks softer, but outlines, handles, Sound Ranges rings, and the
map stay sharp. Turning the largest Tyrants of the Moonsea area on a Ryzen 9
9950X's integrated GPU took 80 ms per frame at Full, 45 at 75%, and 20 at
50%. The 50% render targets used a quarter of the memory.

**Anti-aliasing** smooths edges in area views, the model viewer, and previews.
The default **4×** takes four samples per pixel. **8×** and **16×** improve
smoothing at a cost in GPU time and memory. **2×** saves both. **Off**
disables smoothing.

Only supported choices appear. OpenGL offers Off only. When you move settings
to another machine, Moonglow uses the highest supported value up to your
choice. For example, 16× becomes 8× on a Radeon RX 9070 XT running Linux.

| Test at 3440×1400 | Result |
| --- | --- |
| Tyrants of the Moonsea, area092, Ryzen 9 9950X integrated GPU | Off saved 192 MB per view and cut frame time from 30 to 27 ms compared with 4×. The 2× result fell between them. |
| Water test area, Radeon RX 9070 XT | Off used 178 MB, 4× used 287 MB, and 8× used 397 MB. That extra 110 MB at 8× took close-up frame time from 4.3 to 5.4 ms. |

**Keep animating behind other windows** keeps areas and models playing while
you work in another program or another
[Moonglow desktop window](02-main-window.md#moving-an-editor-to-another-monitor).
By default, animations pause when the window loses focus to reduce GPU use.

### Editing

- **Lights of any color and reach, written into a hak** adds **Custom Light…**
  to **Add Light Here** and the palette's **Lights**. It writes a model and
  a placeables.2da row to a hak you choose. Players need that hak. By
  default, Moonglow hides this command and writes no light files. A project's
  `[lights] generated` setting in `moonglow.toml` takes precedence. See
  [Areas](04-areas.md#lights-of-any-color-and-reach).
- **Allow dragging outside area** lets you move existing placeables beyond
  the last tile. Select only placeables. New objects and pasted copies stay
  inside. This is off by default. See
  [Dragging outside the area](04-areas.md#dragging-outside-the-area).
- **Allow editing tiles of groups and features** lets you change individual
  tiles in a barn, gate, statue, or other group. Delete removes one tile,
  as in Aurora. Placing a group over another removes the older group in full.
  Options and the Status Bar warn about partial edits because they can be
  hard to spot. Use **Undo** to restore the group.

  By default, Moonglow keeps each group intact. Next and Previous Tile
  Appearance, Rotate Tile, Refine Tile, Shift + click, and terrain painting
  leave group tiles unchanged. The tiles flash red and the Status Bar
  explains why. Tile Properties offers no variants. Groups cannot overlap
  partway. The Eraser and Delete remove the whole group. See
  [Areas](04-areas.md#painting-terrain).

### Header

Choose the controls shown in the area header, its popovers and wide row,
the tool shelf, and below the compass. The checkboxes follow the header
order from Tools, Placing, Show, View, Lighting, Overlays, and Audio to
Area and Camera. **Walkmesh** controls both walkmeshes.

All controls start visible. Right-click one and choose **Hide**, or use
**Customize Header…** to open these options. Hidden commands still work
through their keys and Quick Open. **Show Every Control** restores them all.
See [The header's menus](04-areas.md#the-headers-menus).

## General

### Editors

**Open editors** sets where each kind of editor first opens. On new
installations, **As Tabs** opens a tab in the focused group. **As Floating
Windows** opens a window over the area. Older settings files without this
option keep floating windows. Use Left and Right or Home and End to choose,
then Tab to move on.

This applies to scripts, conversations, blueprint and instance Properties,
Module Properties, the Faction and Journal Editors, the manual, Options, and
plugin panels. Once you move an editor, others of its kind reopen there until
**View › Reset Layout**. Areas always open as tabs. Model views and Tile
Properties always open in their own windows. See Tabs and windows in
[The main window](02-main-window.md).

**Open a new blueprint's Properties** starts wizards with **Launch Properties
Dialog** checked (**Launch Creature Properties** for creatures). It is off by
default. Change the box in a wizard to override it once. The Sound Wizard and
wizards opened by double-clicking in the Appearance Gallery always start with
the box checked. Edit Copy and Add to Palette always open Properties. Imports
and plugin commands leave it closed. See [Blueprints](05-blueprints.md#wizards).

**Floating windows** also applies to editors you move into a window while
using As Tabs.

- **Open Properties as tabs of one window** groups blueprint and instance
  Properties by default. Drag a tab out to compare two windows side by side.
  Turn this option off to open each separately. Scripts have their own
  setting on the Script Editor page.
- **Closing a window cancels its changes (as Aurora)** is off by default.
  Normally, closing an editor with **OK** and **Cancel** keeps changes like
  OK. Turn this on to make closing act like Cancel. This covers the tab's
  close button, **Close**, **Close Others**, **Close Tabs to the Right**,
  **Close All**, and Ctrl+W.

  This applies to blueprint and instance Properties (including group edits),
  Module and Area Properties, conversations, journal, factions, raw fields,
  and NUI windows. Cancel reverts changes in one step that **Undo** can
  restore. Canceling a new blueprint from Edit Copy or Add to Palette drops
  it. Closing the module or deleting the resource simply closes its editors.
  The 2DA, hak, tileset, talk table, and script editors still ask about
  unsaved changes.
- **Move windows by dragging anywhere in them** lets you drag a tabbed
  window by any empty space. By default, drag its tab bar.

### Saving and Exporting

- **Create backups of modules** keeps the previous save in `<name>.BackupMod`.
- **Build module on save** runs Build Module with its defaults before saving.
- **Write a .mod beside a module folder on save** is on by default. Saving
  a module folder also creates `<folder>.mod` alongside it for the game to
  load. With backups on, the old `.mod` becomes its `.BackupMod`. Turn this
  option off if another tool packs the folder. For nasher projects use
  **Build › Pack** *file*.
- **Keep a recovery copy of unsaved work every … minutes** defaults to 5.
  See [Modules](03-modules.md).

### Opening Modules

Both options start on.

- **Open a module on the area opened last** returns to that area. The first
  time, Moonglow opens the first area in the module tree. See
  [Modules](03-modules.md).
- **Open a module with the tabs it had when it was closed** restores the
  layout, split windows, tab order, and active tab. This covers areas,
  scripts, blueprints, conversations, side editors, and tools. Without a
  saved layout, the last-area setting applies. Turn this off to stop saving
  and reopening tabs.

  Moonglow keeps these details in its own data folder, outside the module.
  It remembers area and model cameras, script scroll position, cursor and
  bookmarks, conversation selection, bookmarks and folds, talk table line,
  Properties page, hak selection, 2DA cell, tileset page and tile, and
  Advanced Search conditions. See [Modules](03-modules.md).

### Testing

**Minimize Toolset on test module** minimizes Moonglow during a test.
**Read Steam Workshop content** on the Folders page controls whether
[Test Module](09-build-and-test.md#test-module) launches the Steam copy
through Steam.

### Windows and Tabs

**Ctrl+Tab goes to the tab used last** switches Next Tab and Previous Tab
from tab order to recent use. Press once to go back. Keep Ctrl down to cycle
through the history. Each pane and window tracks its own history. A tab
brought forward from elsewhere, such as a script opened with a field's Edit
button, counts as used in its own window. The option starts off.

### Module Tree and Palettes

- **Show the object selected in an area in the module tree** expands the
  area and scrolls to the object. Turn it off to follow the selection only
  in areas you have already expanded.
- **Show the tab chosen in the module tree** expands the resource's group
  and scrolls to its row when you open or switch tabs, including with the
  keyboard. Focus stays on the tab. Turn it off to mark only the active area
  and keep the tree in place. **Show in Module Tree** on a tab always works.

Both options start on. You can also change how the tree labels rows.

- **List areas by name** (off) uses names in the tree, area tabs, Find Instance's
  In Area list, and area transition destinations.
- **List blueprints by name** (off) uses names in the tree. These settings are
  independent. Enabling **List areas and blueprints by name** before 5.17
  turns on both when you upgrade.
- **Show ResRefs beside names** adds a dimmed ResRef in the tree and
  `Name (resref)` in palettes.
- **Show tags beside names in the module tree** (off) adds dimmed tags to
  blueprints and placed objects. A dot separates a tag from a dimmed ResRef.
  Waypoints then appear by name with the tag alongside, in name order.
  Otherwise they appear by tag alone. Filter also finds blueprint tags when
  this option is on.
- **Show file extensions in the module tree** (off) shows `guard.utc` in place of
  `guard` for blueprints. It also applies to NUI windows, journals, and
  factions. Areas, conversations, and scripts keep their usual labels.
  Files with the same ResRef in Journal and Factions always keep extensions.
  Normally the group holds `module.jrl` and `repute.fac`, but you might add
  `repute.jrl`. Filter matches `.utc` and `guard.utc` even when hidden.

Rows show the name or ResRef first, then any extra details in dim text.
Hover over a shortened row for the name, full filename, and tag. A screen
reader combines them on one line, for example
`Hent Fynolds (creature007) (GUARD_HENT)`. For a row listed by ResRef it
reads the filename, such as `creature007.utc`.

- **Hide empty groups in the module tree** (off) hides groups such as Scripts (0)
  and empty object groups such as Doors (0). Use Wizards or Tools for a
  hidden group's New command.
- **Hide empty categories in the palettes** (off) hides categories without
  blueprints in them or their subcategories, including in Custom. Search
  still shows all matches. A blueprint's Category list and Palette ›
  Categories always show all categories.
- **List a blueprint's categories alphabetically** sorts the Category list
  by name instead of the order in Palette › Categories. Sorting ignores case
  and accents (`Árboles` beside `arboles`, before `z`) and keeps subcategories together
  (`Oficios / Herrero`).
- **Show challenge ratings in the creature palette** is on by default.
- **Show armor and cloaks on a woman** changes the preview body and uses
  women's armor icons (`ipf_` parts). The game has only men's cloak icons.
  The default is a man's body. The setting applies to inventories, stores,
  palette pictures, Preview, and item Properties. Change it there with
  **Shown on** on the Appearance page. A creature's Inventory always uses
  its own Gender for icons.
- **Show armor on** sets the race and phenotype for body armor and cloak
  previews. The default is human, phenotype 0. Races come from `PlayerRace`
  in racialtypes.2da, including hak races. Races sharing an appearance use
  the first race's name. Only phenotypes with a skeleton for that body
  appear. Both choices also sit beside **Shown on** in item Properties.
  If a module lacks your choice, you see a human until you open a module
  that supports it. Icons depend only on gender.
- **Set a creature's portrait with its appearance** also applies the
  portrait from appearance.2da in the same step. It is off by default. See
  [Blueprints](05-blueprints.md).

### Appearance

**Interface size** scales the whole interface, including text, from 90% to
300%. Try 250% or 300% on a 4K screen at its usual scale. **View › Interface
Size** marks the current size. These commands also appear in the Command
Palette and take effect immediately, even with Options open.

- **Zoom In** (Ctrl+Plus or Ctrl+=)
- **Zoom Out** (Ctrl+Minus)
- **Reset Zoom** (Ctrl+0) returns to 100%.

Moonglow offers only sizes that let the smallest window fit the screen.
If you saved a larger size on another screen, Moonglow uses the largest
that fits and keeps your preference. On the first start after upgrading
from before 5.2, Moonglow rounds an earlier keyboard zoom to the nearest size.

**Theme** lists **Dark** (default), **Light**, and your
[Theme Files](#theme-files). Light uses white panels and fields on light gray
with dark text. Both themes mark selections in blue. Moonglow remembers the
old **Light theme** switch.

**OK** applies the theme to all windows. **Cancel** leaves them unchanged.
3D views, model previews, and NUI windows keep the game's appearance. If you
set a custom Background in the script editor, its text colors follow the
brightness of that background.

- For a custom file, Options lists text with contrast below 4.5:1 and its
  background, for example `text-3 on bar: 3.9:1`. The warning excludes
  disabled text (`text-off`). You can still use the theme. If the file
  will not load, Options shows the error and line number.
- **Save Theme As…** writes all 90 colors of the current theme to a file
  you can name and edit.
- **Open Themes Folder** opens the folder in your file manager, creating
  it if needed.

**Smooth scrolling** eases mouse wheel steps and jumps to a line, search
result, problem, or row. Turn it off for immediate steps and jumps, including
wheel zoom in 3D views. Ctrl with the wheel still zooms. Touchpads and
high-resolution wheels keep the system's own motion. This option starts on.

**Colored icons** helps distinguish resource types in the module tree,
Outliner, palette, Resources panel, Quick Open, and hak editor. Click **OK**
to apply it without restarting. Icons are gray by default.

| Type | Color | Type | Color |
| --- | --- | --- | --- |
| Creatures | Red | Waypoints | Cyan |
| Encounters | Orange | Doors | Blue |
| Areas | Tan | Scripts | Indigo |
| Sounds | Yellow | Placeables | Violet |
| Stores | Lime | Items | Magenta |
| Triggers | Green | Conversations | Pink |

Encounters, triggers, and sounds use related colors in the area view. In
both themes, selected rows and the selected palette type keep white icons.
Other types and dimmed rows (empty groups, hidden types, overridden copies)
stay gray.

**Graphics backend** controls how Moonglow draws the window, areas, and
previews. The page shows the current backend. Changes take effect on restart.

- **Automatic** (default) uses wgpu's choice, with Direct3D 12 on Windows
  for AMD GPUs. Before opening the window, Moonglow draws a small test scene
  offscreen and checks the result. If it is blank, Moonglow tries the same
  GPU's other backend. It remembers failures on that GPU until you update
  the driver or Moonglow.
- Options lists failed checks, their dates, and the reason for each. Automatic
  skips failed backends unless none are left. Click **Try Again** and then
  **OK** to clear the record. If you hid a shader warning with **Don't Show
  Again**, click **Show Again** to restore it at the next start. See
  [Troubleshooting](13-troubleshooting.md#an-area-draws-nothing-or-loses-its-tiles-on-an-amd-gpu-under-windows).
- You can choose **Vulkan** or **Direct3D 12** on Windows, **Vulkan** on
  Linux, or **Metal** on macOS. Moonglow starts only the backend you choose.
  If it draws a blank scene, a notice under the Top Bar offers the alternative.
  Your choice stays in effect. If the backend has no adapter, Moonglow logs
  the problem and falls back to Automatic.
- OpenGL runs with one sample per pixel and no anti-aliasing. Automatic
  starts it only as a last resort.

If the selected backend will not start, set `WGPU_BACKEND` to `vulkan`, `dx12`,
`metal`, or `gl`. This also lets you choose OpenGL. As with a manual choice,
a blank test scene does not override the variable. The
[command line](11-command-line.md) uses Automatic independently of Options.
For `mg nui render` you can choose `--backend`. A recognized `WGPU_BACKEND`
overrides both.

### Questions

Choose which questions to answer each time. Checking **Always do this** or
**Don't ask again** in a dialog also changes its setting here. Moonglow
always asks about unsaved work when you close a window or when a file with
unsaved edits changes outside Moonglow (**Changed Outside Moonglow**).

- **A .mod with its folder beside it** defaults to **Ask which to open**.
  When `mymodule.mod` and `mymodule/` sit side by side, choose **Open the
  folder** (Aurora's Always open module directories) or **Open the .mod**
  to skip the question. See [Modules](03-modules.md#opening-and-saving).
- **Exporting to an archive there** controls **File › Export** to an existing
  `.erf`. By default, Moonglow asks whether to append or overwrite.
  **Append to it** replaces matching resources and keeps everything else.
  **Overwrite it** keeps only the new export. See
  [Modules](03-modules.md#import-and-export).
- **Files there already** defaults to Ask. **Replace 3**, for example,
  replaces the three listed files. **Skip Those** keeps them and writes
  the rest. **Cancel** writes nothing. Choose **Replace them** or **Skip them**
  to use the same answer every time. During a folder export, Moonglow
  leaves files that appeared after the check untouched.

  This setting covers adding files to a hak, extracting them, **Export as
  Files** in the resource browser, **Export Files** on a model, conversation
  and minimap folder exports, NUI imports, and the tileset editor's **Make
  Palette** and **Render Minimap Pictures**.
- **Equipping without the feats** defaults to Ask. On a creature's Inventory
  page, **Yes** adds the first missing feat and equips the item. **No**
  leaves it unequipped. Choose **Add the feats** or **Don't equip it** to skip the question.
- **Ask before deleting from the module** is on by default. Turn it off to
  let **Delete…** in the module tree remove unreferenced resources at once.
  **Undo** restores them. If anything uses the resource, Moonglow still asks
  and lists the references.
- **Ask before the window is closed** is on by default. The window's close
  button asks for confirmation even when everything is saved. **File › Exit**
  skips that question. Both commands always ask about unsaved changes.

### Warnings

- **Show reserved Blueprint ResRef namespace warning**: a blueprint named like
  the game's blueprints (`nw_` or `x0_` to `x3_`).
- **Show standard resource overwrite warning**: the module adds a resource
  that the game has.
- **Show resource in Hak Pak warning**: a hak has a resource that the module
  adds, and the game uses the hak's resource.
- **Show duplicate tags warning after a paste or a copy**: off by default,
  because Aurora has no such warning. If a project's `moonglow.toml` sets
  `[tags] paste_warning`, Moonglow follows it, whatever this option says. See
  [Areas](04-areas.md#duplicate-tags).
- **Show invalid creature spell assignment warning** and **Show creature
  inventory warning**: see [Blueprints](05-blueprints.md).

### Troubleshooting

**Write a debug log** records each session in a separate file under `logs`
in Moonglow's data folder. It is on by default. See
[Troubleshooting](13-troubleshooting.md).

## Script Editor

### Compiling

- **Automatically Compile Scripts on Save** compiles scripts saved from the
  editor or with the module. It also compiles scripts reloaded after an
  external save in a module folder or nasher project.
- **Generate Debug Information When Compiling Scripts** writes `.ndb` files.
  This applies to the editor and Compile All Scripts, which recompiles any
  script missing its debug file.
- **Check for errors as you type** is on by default. After a brief pause,
  Moonglow compiles the script, underlines the first error, and shows the
  full message in the Status Bar and at the top of Compiler. Turn this off
  to skip the check and reclaim the line. See [Scripts](07-scripts.md).
- **External Script Compiler** replaces the built-in game and Aurora
  compiler for editor commands, Compile All Scripts, builds, tests, and
  exports. Leave it blank to use the built-in compiler for everything.
  Checks as you type always use the built-in compiler.

**Its arguments** appears when you select a compiler. Leave this blank to
use the defaults shown for `nwn_script_comp` (neverwinter.nim) or `nwnsc`.
Hover over the field to see these substitutions.

| Placeholder | Value |
| --- | --- |
| `{files}` | Full path of each script as a separate argument |
| `{relative_files}` | Paths relative to the scratch source folder, where the command runs |
| `{src}` | Scratch folder holding the scripts and all module scripts they include, directly or indirectly |
| `{out}` | Folder where Moonglow looks for compiled scripts |
| `{game}` and `{user}` | Game and user folders |
| `{haks}` | Comma-separated module haks. A comma in a hak path stops compilation and the error names the hak. |

Moonglow omits options with empty substitutions. Generate Debug Information
adds `-g` to the default arguments.

For `nwnsc` 1.1.5, clear any old default you copied into **Its arguments**.
If you need other custom options, replace `{files}` with `{relative_files}`
and remove `-q`. The compiler appends the input path to the output folder.
Its **Compiling** lines identify which script included a file with an error.

### Editing

- **Warn before editing a game script** is on by default. When you click
  Edit beside a game or hak script, Moonglow warns that saving creates a
  module copy that takes precedence. **Never warn again** turns the warning
  off. See [Scripts](07-scripts.md#script-fields).
- **Code Templates Directory** adds your templates to the game's list.
- **Indent with** Spaces (default) or Tabs and **Indent width** (default 4)
  apply when the script has no indentation to follow. Tab adds indentation
  and Shift+Tab removes it. With spaces, Tab advances to the next multiple
  of the width. Convert Indentation also uses this width for tabs. See
  [Scripts](07-scripts.md).
- **Open scripts as tabs of one window** groups floating scripts by default.
  Turn it off for separate windows. Docked scripts still open in the main
  pane.
- **Show declarations in tips** displays the declaration and first line of
  documentation when you hover over a function or constant or move the
  cursor onto it with the arrow keys. Turn it off to hide both tips. The
  completion list keeps its details. See [Scripts](07-scripts.md).

### External Editor

**External Script Editor** selects the program the External Editor button
launches.

**Open scripts in the external editor** also launches it from the module
tree, Open…, New Script, Save As, the Script Wizard, the NUI Creator's
handler and opener commands, and Edit beside a script name. Moonglow picks
up external saves. In a nasher project, the external editor gets the
project's own file. Jumps from compiler messages, Definition, References,
and search results still open in Moonglow. See [Scripts](07-scripts.md).

**…and not in Moonglow's editor** opens just the external editor for files
in a nasher project or module folder. The Folders page controls reloading.
Moonglow also opens its editor for scripts inside a `.mod` so it can read
back external saves. Scripts with unsaved text and new scripts (New Script,
Save As) also open in Moonglow until **File › Save** writes them to disk.

### Font and Colors

- This section sets the editor's **Font size**, a color for each kind of text
  (comments, keywords, strings…), and **Background**, with a preview. The lines
  are spaced with the font size: 18 points apart at the usual 13. Each color,
  and the Background, is the theme's unless its **Custom** is checked. A theme
  file can set these colors too (its `[script]` part, see
  [Theme Files](#theme-files)). A color that you choose here is used before the
  theme file's color. Colors that you did not choose follow the Background's
  lightness. **Reset to Defaults** sets these back. It leaves the indentation
  alone.

## Conversation Editor

### Editing

- **Show popup when creating a new text entry**: a new line asks for its text
  first.
- **Show speaker name before text**.
- **Open conversations as tabs of one window** groups conversations by
  default. Turn it off for separate windows.
- **Automatically backup the conversation files** every … minutes.

### Text

- **Font size** applies to lines, buttons, fields, lists, and context menus
  in the conversation editor. **Default** restores the window's text size.
- **NPC Text Color** defaults to red and **Player Text Color** to blue. The
  light theme darkens both and the gray link lines for contrast. Your
  choices override the theme's `[conversation]` colors. Use **Default** next
  to a color to restore the theme's choice. See [Theme Files](#theme-files).

### Links

- **Paste Link Options** and **Drag Link Options**: whether Paste As Link and
  Ctrl + drag link the source to the destination, or the reverse.

## Sounds

- **Play placed sound objects in area**, **Play ambient sound in area**, and
  **Play ambient music in area**: what plays when an area view opens. The area
  header's Audio popover also turns each on and off.
- **Ambient music volume**.

## Verify

Choose what **Build › Verify Module** checks and reports in Problems and the
log. For example, you can skip errors in a third-party tileset to focus on
your own content. Expand a group to select checks by ID (`mg checks`).
Hover over a check to see what it tests.

- **Missing references** lists the same categories as Build Module's
  Missing Resources, such as creatures and doors.
- **Tilesets**, **Models and materials**, **2DAs**, **Objects' and areas'
  2DA rows and variables**, and **Talk table and archives** cover game data.
- **Plugins' checks** lists enabled plugins' checks. An excluded check stays
  listed even if you disable the plugin, so you can restore it.

**Also leave out** accepts a comma-separated list.

| Exclude | Examples |
| --- | --- |
| Haks | `tdod_tiles01.hak`, `hak:cep2*` |
| Folders | `override`, `development` |
| A tileset and its tile models, a 2DA, or a model | `ttr01.set`, `ashto_*.mdl`, `[tz]cn01.set` |
| References found only in your [Game Content](#game-content) | `references:override`, `references:userpatch`, `references:workshop`, or `references:local` for all three |

[Verify Module](09-build-and-test.md#verify-module) lists the pattern rules.
Moonglow explains invalid entries below the field and drops them. These
include broken patterns (`[tz.set`) and patterns in a group, check ID, or
reference category.

With a module open, each pattern shows its match count (`[tz]cn01.set: 2 resources`,
`hak:cep2*: 16 haks`). An entry with no matches gets a warning but stays in
your list for other modules. You can remove saved entries here later.

The [project file](03-modules.md#the-project-file-moonglowtoml) can exclude
checks for everyone with `[verify] skip`. Options labels those entries
“from the project”. The [Verify summary](09-build-and-test.md#verify-module)
lists exclusions. Use `mg verify --skip` in a terminal.

## Test Module

This page sets what **Build › Test Module** and **Test From Here** start
([Build, verify and test](09-build-and-test.md#a-command-of-your-own)).
**Minimize Toolset on test module** stays on General's Testing, where Aurora has
it.

### Test Module Starts

- **The game, on the module** (the default): the game on the module, with your
  first character, as Aurora's F9 does. A project that uses NWNX is served by a
  [local server with NWNX](09-build-and-test.md#test-module-with-nwnx) that the
  game joins.
- **A command of my own**: the **Command** that you type. The system's shell
  runs it in the module's folder once the module is saved (Test From Here writes
  its copy instead), with `{module_path}` and `{module_name}` filled in. Its
  output goes to the log.

### Joining the Server

With **A command of my own**, **Then start the game, joining the server** waits
for a server to answer at **Server address** (`127.0.0.1:5121` when the field is
empty), then joins it with the **Player password** if the server has one.
[A command of your own](09-build-and-test.md#a-command-of-your-own) says how
long it waits.

### Quick Start

For projects using [NWNX](09-build-and-test.md#test-module-with-nwnx),
**Quick Start** can join the local test server with the project's last
**Character**. Select **Join with a chosen character**. Choose a local vault character by name or use
**Choose a File…**.

## Language

Choose **Use Default Language: English** or **Specified Language:** and one
of English, French, German, Italian, Spanish, or Polish. This sets the
language for names, descriptions, conversation lines, and String Edit.

Moonglow reads and saves scripts in the selected language's codepage
(Windows-1250 for Polish). In Polish, String Edit also uses the Polish
codepage for English and other Western entries, preserving names stored
that way by Polish modules. See [Scripts](07-scripts.md).

If a translation is missing, Moonglow shows English when available, then
another language. The palette, module tree, conversations, and journal lists
show the fallback text directly. Editable fields show it in the talk table
color with the language beside it. Typing adds a translation in the selected
language.

If the game has this language under `lang`, Moonglow uses it for talk table
names and descriptions, races, classes, feats, and other game text. Otherwise
game text stays in English. Before a language change reloads the game data
and module from disk, Moonglow asks about unsaved changes.

### Talk Table

**Put text typed into the talk table** stores new names, descriptions, and
conversation lines in the next free line within the project's range. The
field refers to that line by StrRef. The default is off, which keeps text
in the field as Aurora does.

**When the talk table has the text already** defaults to **Ask**. Choose
**Use Line N**, **Add a Line**, or **Keep in the File**. Editing a shared
line affects every field that uses it. To keep your choice, check
**Always do this** or select **Use that line**, **Add a line**, or **Keep it
in the file** here.

A project's `[talk] typed` setting in `moonglow.toml` overrides your preference.
The switch shows the project's choice and is disabled. Other modules keep
your own setting. See
[Text typed into the talk table](03-modules.md#text-typed-into-the-talk-table).

## Keyboard

Use **Find a command** to search by command or group name. Groups include
**General**, **Plugins**, **Project Commands**, **Area**, **Script Editor**,
**Conversation Editor**, **2DA Editor**, **Module Tree and Palettes**, and
**NUI Creator**. General lists menu commands in menu order, including
commands without shortcuts such as Build Module and Verify Module.

- Click **Add a key** (plus), then press the shortcut. Enter also works as
  a shortcut while recording. Escape stops recording and leaves Options
  open with your edits intact. Click a shortcut to remove it, for example
  **Remove Ctrl+S from Save**. A command can have several shortcuts or none.
- **Reset** restores one command's defaults. **Reset All** restores all.
- **Export…** writes a `.json` file named `moonglow-keys.json` by default.
  **Import…** replaces your choices and resets commands missing from that
  file. Click **OK** to save.
- **Conflicts** appear above the list when two commands can use the same key
  in the same place. Window-wide commands take priority over editor keys.

**Where shortcuts work**

- **NUI Creator** holds the keys of its Design page, over its canvas, and in its
  Outliner while the Outliner has the arrow keys:
  - Delete Element (Delete).
  - Duplicate Element (Ctrl+D).
  - Move Element Up and Down (Alt+Up, Alt+Down).
  - Select Previous and Next Element (Up, Down).
  - Fold Element or Select Its Parent (Left).
  - Unfold Element or Select Its First Child (Right).

  See [NUI Creator](18-nui-creator.md).
- **2DA Editor** holds the grid's bookmark keys, while the grid has the keys (a
  table read in the resource browser too): Toggle Bookmark (F5), Next Bookmark
  (Ctrl+F2), and Previous Bookmark (Ctrl+Shift+F2). The Script Editor and
  Conversation Editor groups have a Next Bookmark and a Previous Bookmark of
  their own, on the same keys. See
  [The 2DA editor](03-modules.md#the-2da-editor).
- **Module Tree and Palettes** holds Expand All (Ctrl+Shift+Right) and Collapse
  All (Ctrl+Shift+Left), while the module tree or a palette has the keys.
- The commands of enabled [plugins](15-plugins.md) are listed under **Plugins**,
  with the key that each plugin suggests. You can give them keys, as you can to
  any other command.
- The open project's [commands](03-modules.md#the-projects-commands)
  (`[commands]` in its `moonglow.toml`) are listed under **Project Commands**,
  with the key that the project gives each one (`key`). Moonglow keeps the keys
  that you choose by the command's name.

Save's shortcut saves the module, except when a script editor has focus.
Then it saves that script. See [Scripts](07-scripts.md).

Modifiers must match exactly. Shift+Q and Q are different shortcuts.
Text editing, Escape, Enter, Copy, Cut, Paste, Delete in the area view,
and numbered script bookmarks (Ctrl and a digit) keep their keys.

While you type, fields keep letters, digits, Space, Delete, and arrows,
including with Shift. Ctrl and Alt combinations, function keys, and Escape
still work. On a Mac, fields also keep Option combinations that type a
character.

## Updates

- **Check for updates automatically** runs in the background at startup,
  when you turn it on, and once a day while Moonglow runs. It starts on for
  self-updating packages. A newer release opens Check for Updates and adds
  a notice under the Top Bar. See [Help › Check for Updates](02-main-window.md#updates).
  If the check fails, Moonglow tries again a day later. Any error appears
  only in the [debug log](13-troubleshooting.md#something-fails-without-a-word).
- **Install updates automatically** downloads and verifies a newer release
  in the background and installs it when you close Moonglow. The notice
  offers **Restart Now**. This option starts off. **Always install updates**
  turns it on. It is disabled for managed installations. See
  [Installing an update](02-main-window.md#installing-an-update).
- **Include pre-releases** also offers newer release candidates. It is off by
  default. Regular releases always qualify.
- **Last checked** shows the latest automatic check.
- **Not reminded about** shows the release you skipped with **Don't Remind Me
  About This Version**. **Remind Me Again** restores the notice. Later
  versions still appear.

**What the check sends.** Each check makes one HTTPS request to
`api.github.com` for the latest version, notes, and page, or for the twenty
newest releases if you include pre-releases. The User-Agent includes the
Moonglow version (`Moonglow/3.3.0`). Moonglow sends no identifier, path,
setting, or module data. GitHub sees your address or your proxy's address
(`HTTPS_PROXY` or `ALL_PROXY`). Installation downloads the package and signed
checksums from `github.com` and its file host with the same User-Agent.

**How to update** depends on how you installed Moonglow.

| Package | Update method |
| --- | --- |
| AppImage, Windows installer or ZIP, macOS app | Moonglow checks and installs updates itself. |
| Flatpak | Run `flatpak update io.github.moonglow_toolset.Moonglow`. The sandbox has no network access. Even Help › Check for Updates only shows instructions. |
| Scoop | Run `scoop update moonglow`. |
| Nix (under `/nix/store`) | Update through your flake or channel. |

Managed packages skip automatic checks. Scoop and Nix copies contact GitHub
once when you choose **Help › Check for Updates**. The command-line tool
`mg` never checks.

## Theme Files

A theme file changes the colors of the Dark theme or of the Light theme. It is a
text file in TOML, as a project's `moonglow.toml` is. Its name ends in `.toml`.
Put it in the themes folder, then choose it in
**General › Appearance › Theme**. The themes folder is in Moonglow's data
folder, not in the settings folder:

| System | Themes folder |
| --- | --- |
| Linux | `~/.local/share/moonglow/themes` |
| Windows | `%APPDATA%\Moonglow\themes` |
| macOS | `~/Library/Application Support/Moonglow/themes` |

An example:

```toml
name = "Deep Sea"      # the name in the Theme list
base = "dark"          # the theme that it changes: "dark" or "light"

[colors]               # the interface colors, by name
panel = "#101d23"
bar = "#15262d"
accent = "#4fd1c5"
accent-fill = "#0f6b63"

[script]               # the script editor's colors (optional)
comment = "#6fb59a"
keyword = "#4fd1c5"

[conversation]         # the conversation editor's colors (optional)
npc = "#ff8f7a"
pc = "#7fc8ff"
```

- **`base`** is necessary. A theme file changes only one theme.
- **`[colors]`** sets any of the 90 colors of the interface, by name. Write
  each color as `"#rrggbb"`, or as `"#rrggbbaa"` with an opacity. A color that
  the file does not set keeps the color of the base theme. To see all the names,
  choose a theme and click **Save Theme As…**. The file that it writes has all
  90 names. Some names: `base` (behind the docks), `panel` (the panels and
  windows), `bar` (the bars and tab bars), `raised` (buttons), `inset` (text
  fields), `text`, `text-2`, `text-3` (strong to weak text), `accent` (lines and
  text in the accent color), and `accent-fill` (what is chosen).
- **`[script]`** sets the script editor's colors: `text`, `comment`,
  `directive`, `keyword`, `number`, `string`, `constant`, `error`, and
  `background`.
- **`[conversation]`** sets the conversation editor's NPC text (`npc`) and
  player text (`pc`).
- A color that you choose in Options (Script Editor, Conversation Editor) has
  priority over the color in the theme file.

When you save a change to the theme file in use, Moonglow uses the change in
approximately one second. You do not have to open Options again. If a name in
the file is not the name of a color, Moonglow ignores it, and the log shows a
warning with the line of the name. If Moonglow cannot read the file (a bad TOML
line, a bad color, or a bad base), it uses the base theme, and the log shows the
line of the problem.

Two sample themes, Deep Sea (on the dark theme) and Parchment (on the light
theme), are in the source code, in
[docs/themes](https://github.com/jadzziaa/moonglow-toolset/tree/develop/docs/themes).
Copy one to the themes folder to try it.

## Where the settings are kept

| System | Folder |
| --- | --- |
| Linux | `~/.local/share/moonglowtoolset` |
| Windows | `%APPDATA%\Moonglow Toolset\data` |
| macOS | `~/Library/Application Support/Moonglow-Toolset` |

Moonglow saves settings in `app.ron`. If a version cannot read a setting, it
uses that setting's default and keeps the others. This can happen when
switching versions. Before overwriting unreadable settings or a damaged
file, Moonglow saves a copy named `app.ron.unreadable-` followed by the time
and logs the affected settings. To restore the copy, close Moonglow, put
it in place of `app.ron`, and start the version that wrote it.

Open copies share this file. Each saves only the options you changed,
usually within a second. The other windows pick up changes such as a new
theme without losing local edits. If two windows change the same setting,
the last save wins. Layouts, panel sizes, and open tabs remain separate.

A change to game folders or editing language in another window can reload
game data here too. As with **OK** in Options, Moonglow asks about unsaved
work first.
