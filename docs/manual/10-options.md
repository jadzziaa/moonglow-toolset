---
type: Manual Page
title: Options
description: The Options tab page by page (folders and the NWSync upload command, area, general with Open editors (as tabs or as floating windows), the theme, the graphics backend, script editor with its tips over names, conversation editor, sounds, verify, language, keyboard, updates with installing them automatically and pre-releases), theme files, and where the settings are kept.
tags: [manual, options]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T13:44:04Z }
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

**Tools › Options** opens Options, with Aurora's pages and Moonglow's
own Updates page. It opens as a tab. With **As Floating Windows**
(General, Editors), it opens as a window of its own. It docks and tabs
as the other editors do. Its eleven pages are listed at the left, each
with its icon. **OK** and **Cancel** are at the right end of its header.
Where a page groups its options under headings, this chapter does too.
Sounds, Verify, Keyboard, and Updates have no headings. In each page,
Aurora's own options come first, in Aurora's order, and then Moonglow's.
The General page sets its headings in columns:

- in three columns where Options is wide. The first column is Editors to
  Testing. The second is Windows and Tabs, Module Tree and Palettes, and
  Appearance. The third is Questions to Troubleshooting.
- in two columns where Options is narrower: Editors to Testing, and then
  the rest.
- in one column where Options is narrower still.

No control is ever cut. Interface size, Graphics backend, and the
Questions have their labels in a column beside their controls. If a
question's dropdown has no room beside its label, the label goes over
it. **OK** applies the changes of every page, and writes the settings
once. **Enter** does the same, with the pointer over Options and nothing
typed in. The module stays open. **Cancel**, closing the tab, or Escape
drops every page's changes. Nothing changes before OK, the theme and the
interface size included. Only these changes make Moonglow read the
game's data again: another game folder or user folder, the folder
aliases, the Workshop and userpatch switches, or a language that the
game has installed (the Language page). Moonglow first asks about
unsaved work. Then it opens the module again from its file.

## Folders

### Game Installation

- **Neverwinter Nights installation**: the game's folder, with `data/`
  and `bin/` in it. Moonglow reads the game's data from here.
- **NWN user folder (haks, override, modules)**: the folder where your
  modules, haks, talk tables, override, and characters are. If it is
  empty, Moonglow uses `NWN_HOME` (or `NWN_USER_DIRECTORY`) if it is
  set. Otherwise, it uses the game's usual folder. If you start Moonglow as
  `moonglow --user-dir FOLDER`, it uses that folder instead, for as long
  as it runs, and this page says so. What you set here is kept for the
  next start. A shortcut for each user folder that you test with can
  name its folder in this way.
  The folders that the game keeps in the user folder are where its
  `nwn.ini` puts them, as the game finds them. Moonglow reads and writes
  a folder named under `[Alias]` (`HAK=`, `TLK=`, `OVERRIDE=`,
  `DEVELOPMENT=`, `MODULES=`, `PATCH=`…) in that place. A folder given
  relative to the user folder is within the user folder. For example,
  the haks and talk tables can be kept with the original game, beside
  Enhanced Edition. This page lists each such folder under the user
  folder. `mg` follows these folders too. If the game wrote a Windows
  path under Proton or Wine (`C:\users\steamuser\Documents\…`), Moonglow
  reads it through the Wine prefix that the user folder is in.
  **Follow nwn.ini's folder aliases** is on by default. You can uncheck
  it when that `nwn.ini` is another installation's. Moonglow then reads
  the user folder's own folders (`mg --no-aliases`). A folder typed with
  a leading `~` (`~/.local/share/Neverwinter Nights`) is in your home
  folder, as a shell takes it. If a folder does not exist, Moonglow says
  so under the field, and in the log as the game data loads, because
  nothing is found there.

### Game Content

- **Read Steam Workshop content**: off by default, as in Aurora. The
  reason: an item that you subscribed to for play is not your module's,
  and a module that needs it works only for players who have it too. If
  it is on, Moonglow reads the Steam Workshop items that you are
  subscribed to with the game's data. It reads them as the game reads
  them when it is started through Steam:
  - each item's `override`, under your own;
  - its haks and talk tables, found by name;
  - its `portraits`, `ambient`, and `music`, under your own and over the
    game's.

  An item's module is opened as any module, with File › Open. Changing
  this option reads the game's data again. `mg --workshop` reads the
  items too. The option also decides how Test Module starts a Steam copy
  of the game: through Steam if it is on, and without Steam's app ID if
  it is off. Thus the test and Moonglow's views agree. The game, started
  through Steam, loads the items that you subscribe to. Moonglow reads
  every item that Steam has downloaded. Thus an item that you
  unsubscribed from, but that is still on disk, is in Moonglow's view
  alone. See [Build, verify and test](09-build-and-test.md).
- **Read userpatch.ini's haks**: off by default, as in Aurora, for the
  same reason. If it is on, Moonglow reads the haks that your
  `userpatch.ini` names (`PatchFile000=…` and on, the highest number
  winning). It reads them from the `patch` folder in your user folder,
  or from the folder that `nwn.ini` names as `PATCH`. It reads them under
  the module and its haks, and over `override`, as the game reads them
  (measured in the game's server). Thus the HD Pack and the like show in
  the area view and the previews. Aurora does not read them.
  `mg --userpatch` does. Their own files are not checked as the module's
  custom content. Changing this option reads the game's data again.

  A player has what only your own content provides only if the player
  has the same content. Thus Verify warns of each reference that only
  userpatch.ini's haks, your `override` folder, or a Workshop item
  satisfies ("only in userpatch.ini's haks", "only in your override
  folder", "only in a Steam Workshop item"). It also warns of a custom
  talk table found first there. The game reads a talk table from there
  too, and a player without it cannot load the module. Content that you
  keep in `override` on purpose does not have to fill Verify's report.
  Leave it out in [Verify](#verify)'s **Also leave out**. Moonglow reads
  music and ambient sounds in these haks as any of their resources, as
  the game reads them.
- **Reload haks, override and development when they change**: on by
  default. The system tells Moonglow when they change. Where the system
  cannot tell it, Moonglow checks every few seconds. Moonglow then reads
  again what changed (see [Build, verify and test](09-build-and-test.md)).
  The same switch makes Moonglow read again a nasher project's own
  files, a module folder's files, and a `.mod`, when another program
  changes them (see [Modules](03-modules.md)). It also does this for the
  tilesets open in the tileset editor (see [Areas](04-areas.md)).

### Moonglow Viewer

- **Moonglow Viewer program**: the program that **Open in Moonglow
  Viewer** starts. Click **Browse…** to choose it. On macOS, you can
  choose the app (`Moonglow Viewer.app`). If the field is empty,
  Moonglow looks for the Viewer where its packages install it, and the
  line under the field says where it found it. If the field has a path,
  Moonglow uses only that program. If no program is at that path, the
  line says so, and the menus do not have the item. Moonglow looks for
  the Viewer again when Options closes.
  In the Toolset Flatpak, choose a program that can run inside its sandbox. See [Open in Moonglow
  Viewer](02-main-window.md#open-in-moonglow-viewer).

### Sending Files

- **Scratch folder (To Scratch)**: the folder where **To Scratch** (in
  the script editor, and in the area header's More) and **Export › Copy
  to Scratch Folder** (in the module tree) copy a script with its
  compiled script, or an area, as loose files. If it is empty, Moonglow
  asks for it the first time. See [Modules](03-modules.md).
- **NWSync upload command**: the command that **Upload** in Build ›
  Publish to NWSync runs to send the repository to your web server. The
  command runs once for each part (`{part}`: `data`, then `manifests`,
  then `latest`), in the repository's folder (`{folder}`). **It reads
  what I type** gives the command a line under its output, as a
  project's command with `input = true` has. A project's
  `[nwsync] upload` is used in its place. See [Uploading to the web
  server](09-build-and-test.md#uploading-to-the-web-server).

## Area

### View

- **Background Color** of the area viewer: if **Custom** is checked, the
  color that you choose. Otherwise, the area's fog color.
- **Show Encounter Spawnpoint Markers**, and their **Height** and
  **Width**, in tenths of a meter (12 and 4 at first). At each spawn
  point, the area view draws a 3D wireframe prism of that size, and an
  arrow that points the way that what spawns there faces.
- **Show Door Orientation Arrows**.
- **Show stores as $ signs**: the game's marker for a store, not an
  arrow along its facing.
- **Show the turning and tilt rings around selected objects**: the area
  view shows the ring that turns the selection when you drag it round.
  While Shift is held, it also shows the two rings that tilt its models,
  with the arrows that move it along one axis (see [Areas](04-areas.md)).
  This option is on by default.
- **Middle drag moves the view** (off by default): a middle drag moves
  the camera, as Ctrl + drag does, and Alt + middle drag turns it. The
  two are swapped (see [the camera](04-areas.md#the-camera)). A right
  drag turns the camera either way.

### Graphics

- **Shadows quality**: how the area view draws the game's shadows (its
  **Shadows**). You can also choose it in the area header's Lighting
  popover (see [Areas](04-areas.md#lighting)).
  - **Fast** (the default): a shadow map stands in for the game's
    shadows. It is cheap in every area. In a large area seen out to its
    far side, its edges up close are a little soft and stepped.
  - **High**: stencil shadow volumes, the game's own kind. Each mesh
    flagged `shadow` is extruded away from the sun (or from a creature's
    light). The edges are as sharp as the picture's, and smoothed with
    it, as the game draws them at its highest shadow setting. High costs
    more where many tiles cast at once (the largest areas seen whole).
    Its depth and stencil buffer matches the size and sample count
    of the view.

  With High, skins (a robe's or a dragon's wings' skinned meshes) cast no
  shadows, as the wiki says of the game. With Fast, skins cast shadows.
  With High, every creature in a light's reach casts that light's
  shadows. But of the dynamic placeables and doors, only the six nearest
  the light that have a shadow to cast do so. This keeps three lamps
  among a hundred of them each to about 1 ms. With Fast, every creature,
  and every dynamic placeable and door, in the light's reach casts. With
  High, Moonglow makes a model's shadow beside the frames, the first time
  the model casts. Thus an area opens without waiting for its shadows.
  They show a few frames later (about 30 ms for the largest stock area).
- **Largest textures**: for a GPU with little memory (an integrated one,
  or a card of 2 to 4 GB).
  - **As they are** (the default) draws every texture at its own size.
  - **1024**, **512**, or **256 pixels** draws a larger texture at that
    size. Its larger levels are left out, as the game's lower texture
    quality leaves them out. The textures are read again when this
    option changes.

  Each halving takes a quarter of the memory. The Domains of Dread's
  woods, whose textures are mostly 1024 pixels, take 870 MB of textures
  as they are, and 240 MB at 512. The stock game's textures are mostly
  512 pixels or less. Textures not drawn for a while (those of closed
  areas, and those of pictures scrolled past) are let go of when they
  take more than a gigabyte (a quarter of a gigabyte on an integrated
  GPU). They are read again when they are drawn again. Moonglow
  compresses TGA pictures of 64 pixels or more as it reads them, as the
  game's DDS textures already are. They then take a quarter to an eighth
  of the memory: Tyrants of the Moonsea's area092 takes 21 MB of
  textures instead of 31. These are kept as stored:
  - the colored copies of PLTs (armor, clothes, bodies), whose sharp
    edges between colors compression would blur. Thus an area full of
    creatures in their own colors takes as much memory as before.
  - normal, specular, and roughness maps.
  - particles' pictures, and textures drawn added to what is behind
    them, where compression's slight tints would add up to visible
    blotches.
- **Area view resolution**: for a GPU that draws the areas slowly (an
  integrated one).
  - **Full** (the default) draws the area views' pictures at every pixel
    of the screen.
  - **75%** or **50%** draws them at that share of the pixels, each way.
    The picture is stretched to the view, and it is softer because of
    this. What is drawn over the picture (outlines, handles, Sound
    Ranges' rings, the map) stays sharp.

  A picture takes about as long as its pixels. On the integrated GPU of
  a Ryzen 9 9950X, with Tyrants of the Moonsea's largest area turning, a
  picture took 80 ms at Full, 45 at 75%, and 20 at 50%. At 50%, the
  view's targets took a quarter of the memory.
- **Anti-aliasing**: how smooth the edges of the 3D views are (the area
  views, the model viewer, and the previews).
  - **4×** (the default) smooths them with four samples a pixel.
  - **8×** and **16×** smooth them with eight and sixteen samples. They
    are smoother still, at more of the GPU's time and memory.
  - **2×** smooths them with two samples, and **Off** does not smooth
    them at all. These are for a slow GPU, or for one with little
    memory.

  Only what the GPU can draw is offered. OpenGL draws Off only. Some GPUs
  stop at 8×, AMD's Radeon RX 9070 XT on Linux among them. If a setting
  was saved on another machine, and the GPU cannot draw it, Moonglow
  draws the most that the GPU can, under the setting: 16× on a GPU that
  takes up to 8 draws 8×. On Tyrants of the Moonsea's area092 at
  3440×1400, Off took 192 MB less a view than 4×. It also took a tenth
  less time a picture on the integrated GPU of a Ryzen 9 9950X (27 ms
  against 30). 2× is between them. On a Radeon RX 9070 XT, with the water
  test area at 3440×1400, 8× held 110 MB more than 4× (397 MB allocated
  against 287, and Off 178). It took about a millisecond more of the GPU
  a frame (5.4 ms against 4.3, seen close).
- **Keep animating behind other windows** lets an area or model keep
  playing while you work in another program or another
  [Moonglow desktop window](02-main-window.md#moving-an-editor-to-another-monitor).
  By default, animations pause when their window loses focus. This
  reduces GPU use.

### Editing

- **Lights of any color and reach, written into a hak** (off by
  default): this is Moonglow's own option. If it is on, the area's **Add
  Light Here** and the palette's **Lights** offer **Custom Light…** (see
  [Areas](04-areas.md#lights-of-any-color-and-reach)). Custom Light
  writes a light's model and a placeables.2da row into a hak that you
  choose. The module's players must have that hak. If the option is off,
  Moonglow never writes anything into a hak for a light, and nothing of
  the feature shows except this option. A project's `moonglow.toml` can
  set it for the team (`[lights] generated`). The project's setting wins
  over this option.
- **Allow dragging outside area** is off by default. Turn it on to drag
  existing placeables beyond the last tile. Select only placeables.
  New objects and pasted copies still go inside the area.
  See [Dragging outside the area](04-areas.md#dragging-outside-the-area).
- **Allow editing tiles of groups and features** (off by default): this
  is Moonglow's own option. If it is off, a group or feature (a barn, a
  gate, a statue) is one thing:
  - Next and Previous Tile Appearance, Rotate Tile, Refine Tile, Shift +
    click, and painting terrain leave its tiles as they are. The Status
    Bar says why, and its tiles flash red.
  - Tile Properties offers it no variants.
  - No group goes over part of another, as Aurora refuses it.
  - The Eraser and Delete take it away whole.

  If the option is on, you can change each of its tiles alone. A group
  placed over another takes that one away whole. Delete takes a group's
  tile alone, as Aurora's Delete does. The page and the Status Bar warn,
  because a group left half changed is hard to see and to put right
  later. Undo puts it right. See [Areas](04-areas.md#painting-terrain).

### Header

This group of options sets which controls the area's header shows: on
its row, in its popovers, and in the wide row where they unfold. It also
sets which tools the tool shelf shows, and which buttons are under the
compass. It has a check box for each control, under headings in the
order of the row: Tools, Placing, Show, View, Lighting, Overlays, Audio,
Area, and Camera. All of them are shown at first. Each control has the
same name here as on the header and in its tip. **Walkmesh** hides both
walkmeshes.

**Show Every Control** puts back every control. To hide one control,
you can also right-click it and choose **Hide**. **Customize Header…**
on that menu opens this group of options. A hidden control is still a
command: its key and Quick Open still work. This group of options is
Moonglow's own (see [The header's
menus](04-areas.md#the-headers-menus)).

## General

### Editors

- **Open editors**: **As Tabs** or **As Floating Windows**. This option
  sets where an editor opens when nothing of its kind has a place kept.
  The editors are a script, a conversation, a blueprint's or a placed
  object's Properties, Module Properties, the Faction and Journal
  Editors, this manual, Options, and a plugin's panel. **As Tabs** opens
  the editor as a tab of the focused editor group. **As Floating
  Windows** opens it as a window of its own over the area. Areas always
  open as tabs. A new installation starts with tabs. A settings file that
  does not name this switch (an older Moonglow's file) keeps floating
  windows.
  A kind of editor that you have moved opens where you last put one, in
  either mode, until **View › Reset Layout** (see
  [The main window](02-main-window.md), Tabs and windows). A model's
  view and Tile Properties open in a window of their own in both modes.
  With the keyboard on the switch, Left and Right (or Home and End)
  choose. Tab goes on past the switch.

**Open a new blueprint's Properties**: off by default. Its tooltip is
"Check the wizards' Launch Properties box to begin with.". If it is on,
every wizard's **Launch Properties Dialog** box (the Creature Wizard's
**Launch Creature Properties**) starts checked. Thus the blueprint that
you finish opens in its Properties. If you uncheck the box, the
blueprint does not open in its Properties, that time. If the option is
off, the boxes start unchecked. The exceptions are the Sound Wizard's
box, and the box of a wizard that the Appearance Gallery's double-click
opens. These two are checked either way. Edit Copy and Add to Palette
open the new blueprint whether the option is on or off. An import and a
plugin's command open none. See [Blueprints](05-blueprints.md#wizards).

Under **Floating windows** are the three settings of editors' windows.
A window is one in As Tabs too, for a kind of editor that you moved to a
window:

- **Open Properties as tabs of one window**: on by default. A
  blueprint's or a placed object's Properties open as a tab of the
  window that Properties are already open in. If the option is off, each
  opens in a window of its own. A tab dragged out is a window of its own
  again, so that you can set two side by side. (The Script Editor page
  has the same option for scripts.)
- **Closing a window cancels its changes (as Aurora)**: off by default.
  Its tooltip is "Closing an editor with OK and Cancel takes back its
  changes, as Cancel does". This applies to a window with **OK** and
  **Cancel**: a blueprint's or a placed object's Properties, several
  edited together, Module and Area Properties, a conversation, the
  journal, the factions, the raw fields view, or a NUI window. You can
  close such a window in another way than OK: with its tab's close
  button, the tab's **Close**, **Close Others**, **Close Tabs to the
  Right**, or **Close All**, or Ctrl+W. It then does what its Cancel
  does, as Aurora's close button does. What was changed in it is set
  back, as one step that Undo takes back. If you close Edit Copy's or
  Add to Palette's new blueprint in this way, the blueprint is not made.
  A window with nothing changed just closes. If the option is off,
  closing the window keeps the changes, as OK does. Windows closed
  because the module closes, or because what they show was deleted, are
  only closed. The 2DA, hak, tileset, talk table, and script editors ask
  about their unsaved changes either way.
- **Move windows by dragging anywhere in them**: off by default. A
  window of tabs (Properties, conversations, scripts…) moves by its tab
  bar alone. Thus a click that misses a control does not move it. If the
  option is on, any part of the window that is not a control moves it
  too.

### Saving and Exporting

- **Create backups of modules**: each save also keeps the module as it
  was, in `<name>.BackupMod`.
- **Build module on save**: Moonglow runs Build Module (with its
  defaults) before each save.
- **Write a .mod beside a module folder on save** (on): Moonglow saves a
  module opened as a folder into the folder, and also as `<folder>.mod`
  next to the folder, as Aurora saves a module directory. Thus the game
  has a module file to load. Switch the option off to keep a folder a
  folder (for example, a source tree that something else packs). The
  `.mod` that was there is kept as its `.BackupMod` (if backups are on).
  A nasher project is not packed in this way: it has **Build › Pack**
  *file*.
- **Keep a recovery copy of unsaved work every … minutes**: 5 by default
  (see [Modules](03-modules.md)).

### Opening Modules

- **Open a module on the area opened last**: on by default. The first
  time, the module opens on the first area that the module tree lists
  (see [Modules](03-modules.md)).
- **Open a module with the tabs it had when it was closed**: on by
  default. The areas, scripts, blueprints, conversations, side editors
  (a hak, a 2DA, a tileset), and tools that were open when a module was
  closed open again with it. They open in their order and places
  (windows split, and where they were), with the one in front in front.
  Each view is as it was left: an area's camera, a model view's camera,
  a script's scroll, cursor, and bookmarks, a conversation's selection,
  bookmarks, and folds, the talk table's line, a Properties window's
  page, a hak's selection, a 2DA's cell, a tileset's page and tile, and
  Advanced Search's conditions. Moonglow keeps these in its data folder,
  not in the module (see [Modules](03-modules.md)). If none are kept,
  the module opens on the area opened last, as above. If the option is
  off, Moonglow neither keeps a module's tabs nor opens them again.

### Testing

- **Minimize Toolset on test module**. Whether a test starts a Steam
  copy of the game through Steam follows **Read Steam Workshop content**
  on the Folders page. Version 5.1.0 retired the separate option that
  was here.

### Windows and Tabs

- **Ctrl+Tab goes to the tab used last** (off): Next Tab and Previous
  Tab go through a pane's tabs in the order that they were last used,
  for as long as Ctrl is held. One press goes back to the tab before. If
  the option is off, they go to the next tab, in the order that the tabs
  lie. Each pane and window keeps its own order. A tab that comes to the
  front of a window while you work in another place (for example, a
  script opened from a field's Edit) counts as used there.

### Module Tree and Palettes

- **Show the object selected in an area in the module tree**: on by
  default. An object selected in an area's view opens its area out in
  the module tree, and the tree goes to the object's row there, as
  Aurora does. If the option is off, the tree goes to the object only if
  its area is already opened out (the arrow beside the area's row). An
  area left closed stays closed.
- **Show the tab chosen in the module tree**: on by default. When a tab
  is clicked, reached with the keys, or opened, the tree marks its
  resource (a script, conversation, blueprint, area…), opens its group,
  and brings its row into view. The keys stay with the tab. If the
  option is off, the tree stays where it is, and marks only the area in
  front, as Aurora's tree does. Show in Module Tree, on a tab's menu,
  goes to the resource either way.
- **List areas by name** (off): areas are listed by name, not by
  ResRef, in the module tree, in the tabs of areas, in Find Instance's
  In Area, and in the area transition's destinations.
- **List blueprints by name** (off): blueprints are listed by name, not
  by ResRef, in the module tree. The two options are independent. A
  settings file from before 5.17 that had the old option **List areas
  and blueprints by name** set turns on both.
- **Show ResRefs beside names**. In the tree, the ResRef shows dimmed
  after the name. In the palettes, it shows as `Name (resref)`.
- **Show tags beside names in the module tree** (off): a blueprint's tag
  shows dimmed after what the blueprint is listed by. Where both show,
  the tag comes after the blueprint's dimmed ResRef, with a dot between
  them. A placed object's tag shows dimmed after its name, as the
  Outliner shows it. A waypoint's tag shows in this way too. Otherwise, a
  waypoint is listed by its tag alone, as Aurora lists waypoints.
  Waypoints are then in the order of their names. The Filter then finds
  blueprints by their tags too.
- **Show file extensions in the module tree** (off). Its tooltip is
  "Show guard.utc rather than guard for blueprints and other files". If
  the option is on, blueprints, NUI windows, the journal, and the
  factions are listed by their files' names (`guard.utc`). If it is off,
  they are listed by their ResRefs alone (`guard`). The exception is
  where the Journal and Factions group holds two files of one ResRef:
  these keep their extensions. A module's own files there are
  `module.jrl` and `repute.fac`, which do not share one ResRef. Only a
  file put in by hand would share one, for example a `repute.jrl` beside
  `repute.fac`. Areas, conversations, and scripts are listed by their
  ResRefs either way, as in Aurora. The Filter finds a resource by its
  file's name, with the extension (`.utc`, `guard.utc`), whichever is
  shown.

  The tree's rows under these three options follow one rule. A row says
  the name if it is listed by name. Otherwise, it says the ResRef, with its
  extension where extensions are shown. After that, the row shows dimmed
  the ResRef (where ResRefs are shown and the row says a name), and the
  tag (where tags are shown). What does not fit the dock is cut with an
  ellipsis. When the pointer rests on the row, the row shows the whole:
  the name, the file's name with its extension, and the tag. A screen
  reader hears the whole on one line,
  `Hent Fynolds (creature007) (GUARD_HENT)`. For a row listed by its
  ResRef, the screen reader hears the file's name (`creature007.utc`).
- **Hide empty groups in the module tree** (off): the tree leaves out its
  groups with nothing in them (Scripts (0)), and the kinds of object
  that an area has none of (Doors (0)). If the option is off, they are
  listed, as Aurora lists them. A hidden group's New is in the Wizards
  and Tools menus.
- **Hide empty categories in the palettes** (off): the palettes leave out
  the categories with no blueprint in them (or in the categories under
  them). The Custom palette leaves them out too. A search still shows
  what it finds. A blueprint's Category list and Palette › Categories
  have every category either way. If the option is off, every category
  is listed, as Aurora lists them.
- **List a blueprint's categories alphabetically**: a blueprint's
  Category list is in alphabetical order, not in the palette's order
  (the order that Palette › Categories gives them). The order ignores
  case and accents (`Árboles` beside `arboles`, not after `z`). A
  group's own categories (`Oficios / Herrero`) stay together under it.
- **Show challenge ratings in the creature palette**: this option is on
  by default.
- **Show armor and cloaks on a woman**: Moonglow shows an armor's or a
  cloak's model on a woman's body. It shows an armor's inventory icon as
  a woman's inventory shows it (`ipf_` parts). A cloak's icon is the
  man's, because the game has no other. This applies in inventories, a
  store's pages, the palette's pictures and Preview, and the item's
  Properties. The **Shown on** of the item's Appearance page changes it
  too. The option is off by default, which shows a man's. A creature's
  own Inventory page shows the icons of its Gender, as the game does.
- **Show armor on**, a race and, under it, a phenotype: the body that
  body armor and cloaks are shown on. Unless you choose another, this is
  a human's body, of phenotype 0. The races are those that players
  choose (racialtypes.2da's `PlayerRace`, a hak's own races too), each
  by its appearance. Two races of one appearance are one entry, named by
  the first. The phenotypes are those that the body has a skeleton of.
  The item's Properties, on its Appearance page, have both beside
  **Shown on**. If the open module does not have the chosen race or
  phenotype, Moonglow shows a human, and the choice stays for a module
  that has it. Icons do not change, because the game has them by gender
  alone.
- **Set a creature's portrait with its appearance** (off): when you
  choose an appearance, Moonglow sets the portrait that the appearance's
  appearance.2da row names, in the same step
  ([Blueprints](05-blueprints.md)).

### Appearance

- **Interface size**: the size of the whole interface, text and all,
  from 90% to 300% of its usual size. 250% and 300% are for a 4K screen
  at its usual scale. **View › Interface Size** sets it too, from the
  menu, where the size in use is checked. So do its **Zoom In**
  (Ctrl+Plus or Ctrl+=), **Zoom Out** (Ctrl+Minus), and **Reset Zoom**
  (Ctrl+0, back to 100%), which are in the Command Palette as well.
  These commands set the size at once, without OK, and the row here
  follows them. If the window's least size would not fit the screen at a
  size, that size is not offered in the menu or here. A larger size
  saved for another screen stays as saved. Moonglow uses it as the
  largest size that fits, and keeps the setting for a larger screen. A
  size that Ctrl with + and - made before 5.2, without this setting,
  becomes its nearest size here the first time 5.2 starts.
- **Theme**: the colors of the interface. The list shows **Dark** (the
  default), **Light** (white panels and fields on a light gray
  ground, dark text, the same blue for what is chosen), and then each theme file in the themes
  folder, by its name (see [Theme Files](#theme-files)). The theme
  changes when OK closes Options, in every window, as Interface size
  does. Cancel leaves it as it was. What a 3D view, a model preview, or a
  NUI window shows (the game's own look) is the same in all themes. So
  are the script editor's colors where you set a Background of your
  own: a dark Background takes the dark theme's colors, and a light one
  takes the light theme's colors. Thus its text stays readable,
  whichever theme the window wears. (The **Light theme** switch of
  earlier versions is now Light in this list. Your setting stays as it
  was.)
  - When you choose a theme file, Options shows the text colors of the
    file that have a contrast under 4.5:1, and the surface for each (for
    example, `text-3 on bar: 3.9:1`). Such text can be hard to read.
    Moonglow uses the file all the same. Disabled text (`text-off`) is
    not checked, because it must be faint. If the file does not read,
    Options tells you why, with the line.
  - **Save Theme As…** writes the theme in use (Dark, Light, or a theme
    file) to a new file, with all 90 colors. The file has the name that
    you give it. Use it as a start for a theme of your own.
  - **Open Themes Folder** opens the themes folder in your file manager.
    Moonglow makes the folder if it is not there.
- **Smooth scrolling** (on): a mouse wheel's notch eases the list or the
  page over a moment. So does a jump (Go to Line, a search result or a
  problem gone to, a row brought into sight). If the option is off, both
  land at once: each notch moves its whole step in the frame that it
  comes in. A touchpad scrolls as it does either way, because the system
  gives it its own glide. So does a wheel that turns in fine steps (a
  high-resolution wheel). Ctrl with the wheel still zooms. A 3D view's
  wheel zoom, which follows the wheel's scrolling, arrives at once too.
- **Colored icons** (off): each kind's icon has a color of its own in the
  module tree, the Outliner, the palette's row of types, the Resources
  panel, Quick Open, and the hak editor's list. Thus you can tell the
  kinds apart at a glance: creatures red, encounters orange, areas tan,
  sounds yellow, stores lime, triggers green, waypoints cyan, doors
  blue, scripts indigo, placeables violet, items magenta, and
  conversations pink. In the area view, encounters, triggers, and sounds
  are drawn in the same color families. The rest (folders, files, the
  journal, NUI windows, models, textures, commands, tools) stay gray. A
  selected row, and the palette's type that is chosen, keep their white
  icon. A dimmed row (an empty kind, a kind hidden in the area, an
  overridden copy in the Resources panel) keeps its gray icon. The
  colors are as clear in the light theme as in the dark one. The option
  changes when OK closes Options, without a restart. If it is off, every
  icon is the one gray, as before.
- **Graphics backend** (Automatic): what the window, the area view, and
  the previews draw with. **Automatic** is the graphics library's choice
  (wgpu's choice), except that an AMD GPU on Windows draws through
  Direct3D 12, not Vulkan. Automatic is **checked as Moonglow starts**.
  Before the window opens, Moonglow draws a small scene offscreen
  through its own pipelines, and compares it with what it must look like
  (in under a tenth of a second here). If the backend draws nothing,
  Moonglow checks the same GPU's other backend, and takes it. Moonglow
  remembers the backend that failed. Automatic passes over that backend
  on this GPU until the GPU's driver changes, or until Moonglow is
  updated. Below the choice, the page lists the backends found drawing
  wrong, with what found it and when. These are the backends that
  Automatic passes over, and those that it draws with all the same where
  no other backend is left (one backend on the platform, or every one
  found wrong). **Try Again** forgets them, when you choose OK. The page
  also lists where the notice that the game's shaders draw wrong was
  hidden (**Don't Show Again**). **Show Again** shows the notice from the
  next start. See
  [Troubleshooting](13-troubleshooting.md#an-area-draws-nothing-or-loses-its-tiles-on-an-amd-gpu-under-windows).
  Or choose one backend: **Vulkan** or **Direct3D 12** on Windows,
  **Vulkan** on Linux, and **Metal** on macOS (the only one there). Only
  the platform's backends are offered. Moonglow keeps a backend chosen
  here, even if the check finds it drawing nothing. A notice under the
  Top Bar then says so, and offers the other backend. OpenGL is not
  offered. Moonglow draws with OpenGL only where nothing else is there:
  with one sample a pixel, and no anti-aliasing. It starts OpenGL's
  driver only then, and a backend chosen here is the only one it starts.
  The choice takes effect
  the next time Moonglow starts, and the page says what this run draws
  with. If a backend has no adapter on this machine, Moonglow falls back
  to Automatic, and the log says so. The `WGPU_BACKEND` environment
  variable (`vulkan`, `dx12`, `metal`, or `gl`), when it is set, decides
  over this setting. It can name OpenGL, which this page does not
  offer. As with a backend chosen here, Moonglow keeps the backend that
  the variable names, even if the check finds it drawing nothing. The
  variable is a way out if the backend chosen does not start. The
  [command line](11-command-line.md) uses Automatic independently
  of this setting. For `mg nui render`, you can choose a backend
  with `--backend`. A recognized `WGPU_BACKEND` overrides both.

### Questions

Under this heading, you answer once for all what Moonglow asks. Each
question's own **Always do this** box (or **Don't ask again**) sets its
choice here too. Some questions would throw work away if answered once
for all: unsaved changes as a window closes, and Changed Outside
Moonglow, for files that another program changed while you had unsaved
edits of them. These questions always ask.

- **A .mod with its folder beside it** (Ask which to open): if you open
  a `.mod` with a folder of its name beside it (`mymodule.mod` and
  `mymodule/`, a module directory as Aurora keeps one), Moonglow asks
  whether to open the folder or the `.mod`, as Aurora asks. **Open the
  folder** opens the folder without asking (Aurora's Always open module
  directories). **Open the .mod** opens the `.mod`. See
  [Modules](03-modules.md#opening-and-saving).
- **Exporting to an archive there** (Ask: append or overwrite): File ›
  Export to an `.erf` that is there already asks whether to append to it
  or overwrite it, as Aurora asks. **Append to it** adds the resources
  without asking. Resources of the same names are replaced, and the rest
  that the archive holds are kept. **Overwrite it** replaces the archive
  with an archive of the resources alone. The question's **Always do
  this** sets this too. See [Modules](03-modules.md#import-and-export).
- **Files there already** (Ask: replace or skip them): this is for files
  of the same names where Moonglow writes. These are files added to a
  hak (the hak editor's Add Files), files that a hak is extracted into,
  the resource browser's **Export as Files**, a model's **Export
  Files**, conversations or minimaps exported into a folder, NUI windows
  imported, and the tileset editor's **Make Palette** and **Render
  Minimap Pictures**. Moonglow asks each time (**Replace 3**, with the
  number of files, **Skip Those**, Cancel). Or it always replaces them.
  Or it always leaves them as they are, and writes the others.
- **Equipping without the feats** (Ask, as Aurora): this is for
  equipping a creature, on its Inventory page, with an item that it
  lacks the feats for. Moonglow asks, as Aurora asks. Yes adds the first
  feat that it lacks, and equips the item. No leaves the item
  unequipped. Or Moonglow always does the one or the other.
- **Ask before deleting from the module** (on): Delete… in the module
  tree asks first. If the option is unchecked, Moonglow deletes at once
  what nothing else in the module names (Undo brings it back). It still
  asks about what something names, and the window says what names it.
- **Ask before the window is closed**: on by default. The window's close
  button asks before Moonglow closes, when nothing is unsaved. With
  unsaved changes, it asks about those, as always. File › Exit closes
  without this question.

### Warnings

- **Show reserved Blueprint ResRef namespace warning**: a blueprint
  named like the game's blueprints (`nw_` or `x0_` to `x3_`).
- **Show standard resource overwrite warning**: the module adds a
  resource that the game has.
- **Show resource in Hak Pak warning**: a hak has a resource that the
  module adds, and the game uses the hak's resource.
- **Show duplicate tags warning after a paste or a copy**: off by
  default, because Aurora has no such warning. If a project's
  `moonglow.toml` sets `[tags] paste_warning`, Moonglow follows it,
  whatever it says. See [Areas](04-areas.md#duplicate-tags).
- **Show invalid creature spell assignment warning** and **Show
  creature inventory warning**: see [Blueprints](05-blueprints.md).

### Troubleshooting

- **Write a debug log**: Moonglow writes what it does, step by step, in
  the `logs` folder of its data folder, in a file for each start. This
  option is on unless you switch it off (see
  [Troubleshooting](13-troubleshooting.md)).

## Script Editor

### Compiling

- **Automatically Compile Scripts on Save**: a script's own Save, and
  saving the module, compile the scripts whose text they save. A script
  that another program saved in the module's folder or nasher project is
  compiled too, when Moonglow reads it again.
- **Generate Debug Information When Compiling Scripts** (`.ndb` files):
  this applies to the script compiled in its editor, and to Compile All
  Scripts. Compile All Scripts compiles again a script that has no debug
  file yet.
- **Check for errors as you type**: on by default. Moonglow compiles the
  script a moment after you stop typing. Its first error shows in the
  Status Bar, whole, and at the head of Compiler, with its line
  underlined (see [Scripts](07-scripts.md)). If the option is off, there
  is no check, and no line is kept for it.
- **External Script Compiler**: a compiler program to use in place of the
  built-in one. If it is empty, Moonglow uses the built-in one, which is
  the game's and Aurora's own. Compile in the script editor, Compile All
  Scripts, the build, and what is compiled before a test or an export go
  through it. Errors as you type stay the built-in compiler's.
- **Its arguments** (shown once a compiler is chosen): how the program is
  run. If it is empty, Moonglow uses the usual line for the program, by
  the program's name: `nwn_script_comp`'s line (neverwinter.nim), or
  `nwnsc`'s line. The line shows in the empty field. When you rest the
  pointer on the field, it lists the places that Moonglow fills in:
  - `{files}` gives the full path of each script as a separate argument.
  - `{relative_files}` gives the same paths relative to the scratch
    source folder, where the command runs.
  - `{src}`: a scratch folder that Moonglow writes the scripts to
    compile to, and the module's scripts that they include, however
    indirectly;
  - `{out}`: the folder that the compiled scripts are read from;
  - `{game}` and `{user}`;
  - `{haks}`: the module's haks, comma-separated. A hak whose path has a
    comma in it cannot be passed in this way, and the compile says which
    hak.

  An option whose place has nothing to give is left out. Generate Debug
  Information adds `-g` to the usual lines.

  For `nwnsc` 1.1.5, leave **Its arguments** empty. If you copied the
  old default into this field, clear it. To keep other options, replace
  `{files}` with `{relative_files}` and remove `-q`. The compiler appends
  the input path to the output folder. Its **Compiling** lines tell
  Moonglow which script included a file with an error.

### Editing

- **Warn before editing a game script**: on by default. Edit beside a
  game's or a hak's script warns that, if you save it, the module's copy
  takes its place (see [Scripts](07-scripts.md#script-fields)). The
  warning's **Never warn again** turns this option off.
- **Code Templates Directory**: your own templates, listed with the
  game's templates.
- **Indent with** Spaces (the default) or Tabs, and **Indent width**
  (4): what Tab puts in, and Shift+Tab takes off, in a script that has
  no indented line to go by. A script that has some indented lines is
  indented as it is (see [Scripts](07-scripts.md)). With spaces, Tab goes
  to the next multiple of the width. The width is also a tab's width,
  for Convert Indentation.
- **Open scripts as tabs of one window**: on by default. A script opens
  as a tab of the window that scripts are already open in. If the option
  is off, each opens in a window of its own. (Scripts docked in the main
  pane open there either way.)
- **Show declarations in tips**: on by default. If you rest the pointer
  on the name of a function or constant, or move the cursor onto one
  with the arrow keys, a tooltip shows its declaration and the first
  line of its documentation (see [Scripts](07-scripts.md)). If the option
  is off, neither tooltip shows. The completion list's detail stays.

### External Editor

- **External Script Editor**: the program that the External Editor
  button opens scripts in.
- **Open scripts in the external editor**: a script opened from the
  module tree opens there as well. So does a script opened by the script
  editor's Open…, made by New Script or Save As, opened by the Script
  Wizard or by the NUI Creator's handlers and opener script, or opened by
  Edit beside a script's name. What the external editor saves comes back
  into Moonglow's editor. Going to a line (a compiler message,
  Definition, References, a search result) stays in Moonglow's editor.
  In a nasher project, the external editor gets the project's own file
  (see [Scripts](07-scripts.md)).
- **…and not in Moonglow's editor**: with the option above, only the
  external editor opens, for a script kept as a file of its own (a
  nasher project's, a module folder's). Moonglow reads what the external
  editor saves as it reads files changed outside (Folders). A script in a
  `.mod` file still opens in Moonglow's editor too, because that is how
  the external editor's saves come back. So does a script of which
  Moonglow holds unsaved text. So does a new script (New Script, Save
  As), until File › Save writes its file.

### Font and Colors

- This section sets the editor's **Font size**, a color for each kind of
  text (comments, keywords, strings…), and **Background**, with a
  preview. The lines are spaced with the font size: 18 points apart at
  the usual 13. Each color, and the Background, is the theme's unless its
  **Custom** is checked. A theme file can set these colors too (its
  `[script]` part, see [Theme Files](#theme-files)). A color that you
  choose here is used before the theme file's color. Colors that you did
  not choose follow the Background's lightness. **Reset to Defaults**
  sets these back. It leaves the indentation alone.

## Conversation Editor

### Editing

- **Show popup when creating a new text entry**: a new line asks for its
  text first.
- **Show speaker name before text**.
- **Open conversations as tabs of one window**: on by default. A
  conversation opens as a tab of the window that a conversation is
  already open in. If the option is off, each opens in a window of its
  own.
- **Automatically backup the conversation files** every … minutes.

### Text

- **Font size**: the size of the conversation editor's text (its lines,
  its buttons, the fields under them, and the lists and right-click
  menus opened from it), apart from the rest of the window. **Default**
  goes back to the window's own size.
- **NPC Text Color** and **Player Text Color**: by default, red and
  blue. They are darker in the light theme, where a link's lines are a
  darker gray too. Thus they stand out against white as they do against
  the dark theme's black. A theme file can set these colors too (its
  `[conversation]` part, see [Theme Files](#theme-files)). A color that
  you choose here is used before the theme file's color. **Default**
  beside a color that you chose goes back to the theme's color.

### Links

- **Paste Link Options** and **Drag Link Options**: whether Paste As
  Link and Ctrl + drag link the source to the destination, or the
  reverse.

## Sounds

- **Play placed sound objects in area**, **Play ambient sound in area**,
  and **Play ambient music in area**: what plays when an area view
  opens. The area header's Audio popover also turns each on and off.
- **Ambient music volume**.

## Verify

This page sets what **Build › Verify Module** reports (in the Problems
panel and the log). It has groups that you can leave out, for example a
hak's tileset errors that you are not going to fix, which hide the
rest. The groups are **Missing references**, **Tilesets**, **Models and
materials**, **2DAs**, **Objects' and areas' 2DA rows and variables**,
**Talk table and archives**, and **Plugins' checks**. The arrow beside a
group lists the checks that it holds. You can leave out each check
alone, by the id that `mg checks` gives it. Hover over a check to see
what it holds to be true. Under **Missing references** are the
categories of Build Module's Missing Resources (the references that the
module's creatures make, its doors' references…). Under **Plugins'
checks** are each enabled plugin's checks. A check that you left out of
a plugin that is not enabled now stays listed there too, so that you can
check it again.
**Also leave out** takes these, separated by commas: haks
(`tdod_tiles01.hak`), globs of haks (`hak:cep2*`), the `override` or `development` folder, resources
(a tileset, `ttr01.set`, with its tiles' models, a 2DA, or a model),
globs of resources (`ashto_*.mdl`, `[tz]cn01.set`), and what only your
own content has (`references:override`, `references:userpatch`,
`references:workshop`, or all three as `references:local`: see [Game
Content](#game-content)). A glob matches the whole name of a resource,
with its extension, and case is not important. It takes `*`, `?`,
`[abc]`, `[a-z]`, `[!abc]`, and `{a,b}` ([Build, verify and
test](09-build-and-test.md#verify-module) tells what each one matches).
If a word is none of these, Moonglow says so under the field, and does
not keep it. This includes a glob in a group, a check, or a category of
references, and a glob that Moonglow cannot read (`[tz.set`), with the
reason. When a module is open, the field shows under it how many
resources or haks each glob matches (`[tz]cn01.set: 2 resources`,
`hak:cep2*: 16 haks`). If a word leaves nothing out (no resource of the
module matches it, or no hak of the module does), the field gives a
warning. Moonglow keeps the word, because your
list can name content of another module. The project file's `[verify]
skip` also leaves things out, for the whole team
([The project file](03-modules.md#the-project-file-moonglowtoml)).
The field shows those words too, with "from the project".
What you typed there shows there again the next time Options opens, so
that you can take it out. Verify does not check what is left out at
all. Thus leaving out the tilesets and models of a module with many haks
makes Verify much quicker. After a Verify, the log's summary line names
what it left out, not checked, with where each thing was given. This is so that a module is not taken to be clean for what was not looked at. `mg verify --skip` does the same from a
terminal.

## Test Module

This page sets what **Build › Test Module** and **Test From Here** start
([Build, verify and test](09-build-and-test.md#a-command-of-your-own)).
**Minimize Toolset on test module** stays on General's Testing, where
Aurora has it.

### Test Module Starts

- **The game, on the module** (the default): the game on the module,
  with your first character, as Aurora's F9 does. A project that uses
  NWNX is served by a
  [local server with NWNX](09-build-and-test.md#test-module-with-nwnx)
  that the game joins.
- **A command of my own**: the **Command** that you type. The system's
  shell runs it in the module's folder once the module is saved (Test
  From Here writes its copy instead), with `{module_path}` and
  `{module_name}` filled in. Its output goes to the log.

### Joining the Server

With **A command of my own**, **Then start the game, joining the server**
waits up to two minutes for a server to answer at **Server address**
(`127.0.0.1:5121` when the field is empty). Then it starts the game
connected to the server, with the **Player password** if the server
has one.

### Quick Start

With the game, **Quick Start** is for a project that uses NWNX, whose
module a local server tests
([Test Module with NWNX](09-build-and-test.md#test-module-with-nwnx)).
**Join with a chosen character** makes the game join with the open
project's **Character**: the one chosen for the project last. This is
one of your local vault's characters (by name), or a file chosen with
**Choose a File…**. The character is alone on the character list, and
you confirm it once there: no argument of the game's skips that step.

## Language

This page sets the language that text is shown and edited in, for
modules made for players of another language: **Use Default Language:
English**, or **Specified Language:** and one language of the list
(English, French, German, Italian, Spanish, Polish). Names,
descriptions, and conversation lines show and edit that language's text,
and String Edit opens on it. If Polish is chosen, String Edit also reads
and writes a text's English (and other western) entries as a Polish game
shows them, in the Polish codepage. Polish modules keep Polish names
there. Moonglow also reads and saves scripts in the chosen language's
codepage (Windows-1250 for Polish): see [Scripts](07-scripts.md).
If a text has no text in that language, Moonglow shows its text in
another language instead. It shows English if the text has any English
(as Aurora shows a name written in English alone). In the palette, the
module tree, a conversation's lines, and the journal's lists, Moonglow
shows that text as it is. In the fields that edit it (a blueprint's, an
area's, Module Properties', the journal's, a conversation line's),
Moonglow shows it in the talk table's color, with the language named
beside it. Typing there gives the text a version in the language that
you edit.

If your game has that language installed (a folder for it under the
game's `lang`), Moonglow also reads the game's own text in that
language: names and descriptions kept as talk-table references, and the
names of races, classes, feats, and the rest. Otherwise, they stay in
English. If you choose another language here, Moonglow reads the game's
data again, and opens the open module again from its file. Moonglow
asks first if the module has unsaved changes.

### Talk Table

**Put text typed into the talk table** (off by default): if
it is on, a name, a description, or a conversation line that you type
becomes a line of the module's custom talk table, at the next free line
of the project's lines. The field names that line by its StrRef. If the
option is off, the text is the field's own, as Aurora writes it. **When
the talk table has the text already**: **Ask** (the default: Use Line N,
Add a Line, or Keep in the File), **Use that line**, **Add a line**, or
**Keep it in the file**. The question's **Always do this** sets it too.
A project's `moonglow.toml` with `[talk] typed` turns the option on (or
off) for everyone who opens its module. The switch then shows the
project's word, grayed, with a line that says so, and your own setting
is kept for other modules. See [Text typed into the talk
table](03-modules.md#text-typed-into-the-talk-table).

## Keyboard

This page lists every command and its keys, in groups by where the
command works: **General** (anywhere), **Plugins**, **Project
Commands**, **Area**, **Script Editor**, **Conversation Editor**, **2DA
Editor**, **Module Tree and Palettes**, and **NUI Creator**. Every
command of the menus is listed under General, in the menus' order,
whether it has a key or not. For example, you can give Build Module or
Verify Module a key here. **Find a command** narrows the list to what
you type (a command's name, or its group's name).
- **Add a key** (the plus button), and then the keys, adds a key. While
  it waits for one, every key is the key to add, Enter too (Enter is not
  OK then). Escape gives up only the waiting: Options stays open, with
  the changes made so far. A key's own button (for example, **Remove
  Ctrl+S from Save**) removes the key. A command can have several keys,
  or none.
- **Reset** gives a command Moonglow's keys back. **Reset All** does
  this for every command.
- **Export…** writes the keys that you chose as a file (a `.json`, named
  `moonglow-keys.json` unless you name it otherwise), to keep or to give
  to someone. **Import…** takes such a file's keys in place of yours.
  Every command that the file does not name goes back to Moonglow's
  keys. As with the rest of Options, OK keeps them.
- **Conflicts:** if two commands share a key where both work, the key is
  named above the list. (A key of the whole window wins over the
  editors' own keys.)
- **NUI Creator** holds the keys of its Design page, over its canvas, and
  in its Outliner while the Outliner has the arrow keys:
  - Delete Element (Delete);
  - Duplicate Element (Ctrl+D);
  - Move Element Up and Down (Alt+Up, Alt+Down);
  - Select Previous and Next Element (Up, Down);
  - Fold Element or Select Its Parent (Left);
  - Unfold Element or Select Its First Child (Right).

  See [NUI Creator](18-nui-creator.md).
- **2DA Editor** holds the grid's bookmark keys, while the grid has the
  keys (a table read in the resource browser too): Toggle Bookmark (F5),
  Next Bookmark (Ctrl+F2), and Previous Bookmark (Ctrl+Shift+F2). The
  Script Editor and Conversation Editor groups have a Next Bookmark and
  a Previous Bookmark of their own, on the same keys. See
  [The 2DA editor](03-modules.md#the-2da-editor).
- **Module Tree and Palettes** holds Expand All (Ctrl+Shift+Right) and
  Collapse All (Ctrl+Shift+Left), while the module tree or a palette has
  the keys.
- The commands of enabled [plugins](15-plugins.md) are listed under
  **Plugins**, with the key that each plugin suggests. You can give them
  keys, as you can to any other command.
- The open project's [commands](03-modules.md#the-projects-commands)
  (`[commands]` in its `moonglow.toml`) are listed under **Project
  Commands**, with the key that the project gives each one (`key`).
  Moonglow keeps the keys that you choose by the command's name.

Save's key saves the module. But in a script editor that has the
keyboard, it is that script's own Save (see [Scripts](07-scripts.md)),
whichever key Save has.

Keys match exactly: Shift+Q is not Q. Text editing, Escape and Enter,
Copy, Cut, and Paste, Delete in the area view, and the script editor's
numbered bookmarks (Ctrl and a digit) keep their keys. Consider a key
that you give to a command of the whole window, alone or with Shift (a
letter, a digit, Space, Delete, an arrow). That key stays the text
field's while a text field has the keyboard. Keys with Ctrl or Alt, the
function keys, and Escape work there too. On a Mac, Option with a key
that types is the field's as well, because there it types a letter of
its own.

## Updates

This page is Moonglow's own: Aurora has no such page.

- **Check for updates automatically** (on by default): Moonglow asks
  GitHub for its latest release, in the background. It asks at each
  start (and when you switch the option on), and once a day while it
  runs. When a newer release is out, Moonglow opens the Check for
  Updates window on it. Then a line under the Top Bar says so (see
  [Help › Check for Updates](02-main-window.md#updates)). The check
  never holds up the start or the window. If Moonglow is offline, or on
  any error, it says nothing (a line in the
  [debug log](13-troubleshooting.md#something-fails-without-a-word) at
  most), and it asks again a day later.
- **Install updates automatically** (off): Moonglow downloads and
  verifies a newer release that the automatic check finds, in the
  background. It installs the release when Moonglow closes, so the next
  start is the new version, and the window does not ask. The line under
  the Top Bar says so, and offers **Restart Now**. The window's **Always
  install updates** switches this option on. The option is grayed where
  Moonglow does not install updates itself (see
  [Installing an update](02-main-window.md#installing-an-update)).
- **Include pre-releases** (off): Moonglow offers a newer pre-release
  too (a release candidate, to try before the release). Releases are
  offered whatever this option says.
- What is sent: one HTTPS request at each start, and one a day while
  Moonglow runs, to `api.github.com`. It asks for the latest release's
  version, notes, and page. With Include pre-releases, it asks for the
  twenty newest releases instead. Its User-Agent is Moonglow's version
  (`Moonglow/3.3.0`), as GitHub asks of every program. Nothing about
  you, your computer, or your modules is sent: no identifier, path, or
  setting. GitHub sees the request as it sees any request, from your
  address (or your proxy's address, where `HTTPS_PROXY` or `ALL_PROXY`
  names one). Installing an update also downloads the release's package
  for your copy, and its signed checksums, from `github.com` (which
  hands the files over from its file host). It sends the same
  User-Agent, and nothing else.
- **Last checked**: when the automatic check last asked.
- **Not reminded about**: the version that **Don't Remind Me About This
  Version** put aside. **Remind Me Again** tells of it again. A later
  version is told of anyway.

If a package manager installed Moonglow (Flatpak, Scoop, or Nix: the
program in `/nix/store`), the package manager updates Moonglow. Thus the
automatic check is off, and the page says how that copy is updated
(`flatpak update io.github.moonglow_toolset.Moonglow`,
`scoop update moonglow`, or the flake or channel that Nix took it from).
For a Scoop or Nix copy, Help › Check for Updates asks when you choose
it, and says the same. The page's note on what is sent names that one
request, not one at each start. In the Flatpak, whose sandbox has no
network, Help › Check for Updates asks nothing, and only says to update
Moonglow with Flatpak. The page says so too, and describes no request,
because nothing is sent from the Flatpak. The AppImage, the Windows
installer and zip, and the macOS app check as described above, and they
install updates themselves.

The command-line tool, `mg`, never checks.

## Theme Files

A theme file changes the colors of the Dark theme or of the Light theme.
It is a text file in TOML, as a project's `moonglow.toml` is. Its name
ends in `.toml`. Put it in the themes folder. Then choose it in
**General › Appearance › Theme**. The themes folder is in Moonglow's
data folder, not in the settings folder:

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
- **`[colors]`** sets any of the 90 colors of the interface, by the
  name of each. Write each color as `"#rrggbb"`, or as `"#rrggbbaa"`
  with an opacity. A color that the file does not set keeps the color
  of the base theme. To see all the names, choose a theme and click
  **Save Theme As…**. The file that it writes has all 90 names. Some names:
  `base` (behind the docks), `panel` (the panels and windows), `bar`
  (the bars and tab bars), `raised` (buttons), `inset` (text fields),
  `text`, `text-2`, `text-3` (strong to weak text), `accent` (lines
  and text in the accent color), and `accent-fill` (what is chosen).
- **`[script]`** sets the script editor's colors: `text`, `comment`,
  `directive`, `keyword`, `number`, `string`, `constant`, `error`,
  and `background`.
- **`[conversation]`** sets the conversation editor's NPC text (`npc`)
  and player text (`pc`).
- A color that you choose in Options (Script Editor, Conversation Editor)
  has priority over the color in the theme file.

When you save a change to the theme file in use, Moonglow uses the
change in approximately one second. You do not have to open Options
again. If a name in the file is not the name of a color, Moonglow
ignores it. The log then shows a warning with the line of the name. If
Moonglow cannot read the file (a bad TOML line, a bad color, or a bad
base), Moonglow uses the base theme. The log then shows the line of the
problem.

Two sample themes, Deep Sea (on the dark theme) and Parchment (on the
light theme), are in the source code, in
[docs/themes](https://github.com/jadzziaa/moonglow-toolset/tree/develop/docs/themes).
Copy one to the themes folder to try it.

## Where the settings are kept

| System | Folder |
| --- | --- |
| Linux | `~/.local/share/moonglowtoolset` |
| Windows | `%APPDATA%\Moonglow Toolset\data` |
| macOS | `~/Library/Application Support/Moonglow-Toolset` |

The settings are the file `app.ron` there. A setting saved by a newer
Moonglow that this one cannot read is at its default. (This happens if
you went back a version, or if you run two side by side.) The other
settings are as you left them. If a setting, or the whole file, does
not read at all, Moonglow keeps the file as it was, beside it, before it
saves its own (`app.ron.unreadable-` and the time). It says which
settings in the log. To have them back, close Moonglow, and put that
file in `app.ron`'s place, under the version that wrote it.

Two Moonglows open at once share the file. Each saves the options that
you changed in it, and leaves the others as the other window saved
them. Thus an option set in one window is not put back by the other. An
option changed in both is as the window that saved last has it. A window
saves an option within a second after you change it, and the other
window shows it at once (for example, the theme). An option that you
changed in a window and that it did not save yet stays as you set it.
This applies to the options of Tools › Options. Each window keeps its
own layout: the sizes of its docks, panels, and windows, the panels it
shows, and what is open in it.
If the other window changes the game's folders or the language edited,
this window reads the game's data again, as **OK** in Options does. It
asks about unsaved work first.
