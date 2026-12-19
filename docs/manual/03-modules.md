---
type: Manual Page
title: Modules
description: Modules - opening and saving, where things are used and renaming, find and replace, advanced search, nasher projects, merging in git (mg merge-gff as the merge driver), the project file (moonglow.toml) and its field names ([fields.<type>]), your builder code, described variables (variables.toml, and their fields on the Project Variables page), claimed and protected areas (the claims table), the project's commands (File › Project, update and submit, one run as the module opens), recovering unsaved work, Module Properties, haks and talk tables, the hak editor, the 2DA editor, import and export.
tags: [manual, modules, haks, nasher]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T15:07:50Z }
sources:
  - { id: conversation-merge, resource: "crates/mg-module/src/merge/align.rs, apps/mg/tests/merge_gff.rs" }
  - id: folder-save
    resource: "crates/mg-ui/src/lib.rs, Action::SaveAsFolderDialog and Action::SaveAt"
  - id: folder-destination
    resource: "crates/mg-module/src/folder.rs, check_new_destination"
---

# Modules

## Opening and saving

Moonglow opens these kinds of module:

- `.mod` archives.
- Folders. A folder is a module unpacked into a directory.
- nasher projects (see below).
- The game's campaign files (`.nwm`). Moonglow reads them as modules.

The sections below tell how to open and save a module.

- **To open a module**, use one of these:
  - **File › Open Module…** (Ctrl+O).
  - **File › Open Folder…**, for a module folder or a nasher project.
  - **File › Recent Modules**.
  - A module named on the command line (`moonglow path/to/module.mod`).
    With `--user-dir
    FOLDER`, Moonglow uses another user folder for that run.

  **A module opens with the tabs it had when it was closed.** These tabs
  open again:
  - its areas, scripts, blueprints, and conversations;
  - placed objects' Properties;
  - the editors of files that are not in the module (a hak, a 2DA, or a
    tileset). Moonglow opens these again by their files;
  - Module Properties;
  - the Faction and Journal editors;
  - the Talk Table;
  - Advanced Search;
  - the Options;
  - the Plugins tab;
  - the User Manual;
  - References. Moonglow does its search again;
  - the Appearance Gallery;
  - a tile's view;
  - a hak's copy of a resource.

  The tabs open in the same order and in the same places. A place is the
  main pane, a pane split off the main pane, or a window. Each window
  opens where it was, with the same tabs, and split into the same panes.
  In each pane, the tab that was in front is in front again. The tab that
  had the keys gets them again.

  Each tab shows what it showed before:
  - An area's view shows its camera where it was.
  - A script shows its scroll position, its cursor, and its bookmarks
    (numbered or not). If the script changed since, Moonglow lets go of
    the bookmarks that are now past its end.
  - The talk table shows its line.
  - A conversation shows its selected line, its bookmarks, and its folded
    branches. This applies only if the conversation is as it was. If
    the conversation changed since, outside Moonglow, these would be on
    other lines, so Moonglow lets them go.
  - A Properties tab shows its page. The Options show their page too.
  - A model view shows its camera.
  - A hak shows its selected resources.
  - A 2DA shows its selected cell.
  - A tileset shows its page, its tile, and its group.
  - Advanced Search shows its conditions. It does not search again for
    what they found: press **Find**.

  Moonglow finds a placed object's Properties again by the object: by
  its tag, its blueprint, and where it stands. Thus, if the area changed
  outside Moonglow since, the tab shows the same object's Properties, or
  no tab opens.

  If the area, script, file, or other resource of a tab is gone,
  Moonglow passes over that tab. The debug log says so.

  Moonglow keeps the tabs in its data folder, never in the module. The
  file is `open-tabs`, one file for each module, found by the module's
  path. For a module folder or a nasher project, Moonglow finds the file
  by its folder. Moonglow writes the tabs when they change. It also
  writes them a second after you move or resize a window. Thus a crash
  loses neither. Moonglow writes what the views show together with the
  tabs, and also when you close the module or quit Moonglow.

  At first, Moonglow reads and draws only the area in front. It reads
  and draws the areas behind it when you choose their tabs.

  A module that you open from its recovery copy (Recover Unsaved Work)
  opens with its tabs too.

  Moonglow keeps no tabs the first time you open a module, or when
  Tools › Options › General's **Open a
  module with the tabs it had when it was closed** is off. Then the module
  opens on the area you opened last in it. The first time, or when that
  area is gone, the module opens on the first area that the module tree
  lists. Tools › Options › General switches this off too.
- **To open a folder, use File › Open Folder…** (or the welcome page's
  button). The file dialog of Open Module… picks files. On Linux, that
  dialog cannot choose a folder: its Open button stays grayed out on a
  folder.
- **A `.mod` with its folder beside it** is a pair such as
  `modules/mymodule.mod` and `modules/mymodule/`. The folder is a module
  directory, as Aurora keeps one: the `.mod` unpacked into a folder with
  the same name. When you open such a `.mod`, Moonglow asks which to
  open, in Aurora's words ("A directory with the same name has been found. Do
  you want to open this directory as a module?"):
  - **Open Directory** opens the folder.
  - **Open .mod File** opens the `.mod`.

  Moonglow asks wherever you open the
  `.mod`: from Open Module…, from Recent Modules, or from the command line.
  Recent Modules remembers which one you opened.

  Tools › Options › General's **A
  .mod with its folder beside it** has three choices:
  - ask;
  - always open the folder, as Aurora's Always open module directories
    does;
  - always open the `.mod`.

  Moonglow saves into the folder that you opened. With **Write a .mod
  beside a module folder on save** (Tools › Options › General, on), Moonglow also writes the folder as the `.mod`, as Aurora does.
  The reason is that the game and its server load the `.mod`, never the
  folder.

  Moonglow finds the folder by its name in any case, as Aurora finds it on
  Windows. For example, on Linux it finds `Mymodule/` beside
  `mymodule.mod`, and it saves that folder as that `.mod`.

  The welcome page's Recent Modules end a folder's name in `/`. Each
  entry names the folder that it is in (`mymodule/ in
  modules`, `mymodule.mod in modules`) and tells when you opened it last.
  When you hover over an entry, the whole path shows, as in the File menu.

  `mg` opens the `.mod` that you give it, as the server does. It says
  that it leaves the folder beside the `.mod` as it is.
- **File › Save** (Ctrl+S) writes the module where it came from, as an
  archive or as a folder.
  - **File › Save As Folder…** saves the module as loose files, even
    straight from the New Module wizard. Create a folder in the picker
    or select an empty one. A name such as `Castle.v2` works. The folder
    becomes the open module, and Ctrl+S saves there from then on.
  - **Save As…** writes a `.mod` in another place. A name without an
    extension still saves a folder if the file picker accepts it. Some
    systems add `.mod` automatically.
  - Both **Save As Folder…** and **Save As…** with no extension require a
    new or empty folder for a copy. By default, saving `Castle.v2/` also
    writes `Castle.v2.mod` beside it. Moonglow stops before saving the copy
    if the archive, its temporary file or a backup it would use already
    exists. Choose another folder name or turn off **Write a .mod beside
    a module folder on save** in **Tools › Options › General**.
  - These checks apply to copies. **Save** updates the open folder and
    its companion archive as usual when that option is on. Choosing the
    open folder in **Save As Folder…** works like **Save**.
  - For a new module, Moonglow offers `<name>.mod` in the user folder's
    `modules` folder. The game (and Test Module) finds it there.
- **A `.mod` that another program saves while the module is open** (for
  example Aurora, or a build): Moonglow reads it again, resource by
  resource, as it reads a module folder's files. This needs Tools ›
  Options › Folders: **Reload haks, override and development when they change**.
  - What changed in the file, and what was added or removed, comes into
    the module.
  - The log names it.
  - If you have unsaved changes to the same resource, **Changed Outside
    Moonglow** asks which to keep. It names the resources in the form
    `castle.mod/area001.are`.
  - Until you answer, Save does not write over the file.
  - If reloading is off, Moonglow does not look at the file, and Save
    writes over it.
- In a module folder, a resource is one file, with its name in lower case
  (`bread.uti`). Aurora can name a file in another way (`bread.UTI`).
  Moonglow reads such a file all the same, and renames it at the next
  save. If a folder has both files, the one changed last is the
  resource. The save leaves only that one file.
- **You work on a module folder in place**, as in Aurora. You can keep
  its scripts open in an editor of your own while the module is open in
  Moonglow.
  - When another program saves, adds, or deletes files in the folder,
    Moonglow reads them again a moment after they are written. This
    needs Tools › Options › Folders: **Reload haks, override and development when they change**.
    Moonglow reads them in the background, as it reads a nasher
    project's files. The log says which files.
  - A save never writes over these files. A file that was changed
    outside, and that you did not change in Moonglow, stays as the other
    program left it. A file that is new to the folder is not removed.
  - If a file was changed both outside and in Moonglow, Moonglow keeps
    yours. Save writes nothing and says which files. **Changed Outside
    Moonglow** asks which to keep.
  - If **Automatically Compile Scripts on Save** is on (Tools › Options ›
    Script Editor), Moonglow compiles a script that it reads again, as it
    compiles one that you save in Moonglow. It also compiles the scripts
    that include it. It compiles a few at a time while you continue to
    work, however many scripts a checkout changed. While it does this,
    the Status Bar says *Compiling scripts changed outside Moonglow…*.
    With an external compiler, Moonglow runs the compiler once for all
    of these scripts. It compiles them as Compile All does, and the log
    says so.
  - If the module had no unsaved changes before, it has none after.
    Moonglow writes the compiled scripts beside their sources at once. (A
    nasher project keeps no compiled scripts: they are made when it
    packs.)
  - The `mg` commands that save a module folder obey the same rules. They
    leave as it is what another program changed in the folder meanwhile.
  - If you copy a blueprint into the folder (for example one that another
    builder sent), it shows in its custom palette as soon as Moonglow
    reads it. This is as after Aurora's Refresh Palette. If a blueprint
    is deleted or changed there, Moonglow removes its palette entry or
    makes the entry correct. Moonglow writes this at the next save.
  - The script editor's external editor opens the folder's own file.
- Saving is safe:
  - Moonglow writes a module archive to a temporary file, then puts the
    file in place. Thus a failure never leaves a half-written module.
  - Moonglow keeps the previous version beside it (`mymodule.mod.bak`).
  - With **Create
    backups of modules** (Tools › Options › General), each save also keeps
    the module as it was in `<name>.BackupMod`.
- **File › Close** closes the module. If there are unsaved changes, it
  asks first. Quitting does the same.

Moonglow keeps everything in a module that it does not understand:
fields with no editor, unknown resources, and unusual orderings. An
untouched module saves as it was. Anything that you only looked at also
saves as it was. Examples are an area that you opened, a Properties tab,
or the areas that Update Instances checked. In a module folder that you
keep in git, a save changes only the files that you actually edited. If
you undo an edit (or set a field back by hand), its file stays as it
was.

## Where things are used, and renaming

**Find References** shows every place where the module names a script,
area, conversation, or blueprint.

- In a large module, the first question reads all of the module. While
  it reads, the window continues to work, and the tab says that it is
  reading. The next questions, for a resource or a tag, read only what
  changed since.
- If you type a number that is not the name of a resource, Moonglow
  takes it as a talk-table line's StrRef. It lists the module's names,
  descriptions, conversation lines, and 2DAs that name that line.
- Find References is in the right-click menus of the module tree and the
  palettes, in the script editor's header (**Used By**), and at **Edit ›
  Find References…**.

- **Places are readable**, for example `keep › creature GUARD › OnSpawn` or
  `guard_talk › NPC line 3 “Halt!” › action`.
  - Click a place to go there: the area with the object selected, the
    conversation line, or the script line.
  - Right-click a place (or press Shift+F10 when the keyboard is on it)
    to open a menu. The menu has **Copy** and **Copy All**, then a
    plugin's commands for the place.
  - **Copy** copies the place, then the resource and field that name it,
    as one line.
  - **Copy All** copies every place in the list.
  - Ctrl+C copies the place that the keyboard is on.
- **Tags work too.** Type a tag in the tab's field. Moonglow finds the
  objects with that tag. It also finds the transitions, locked doors, and
  conversation lines (journal categories) that name it.
- **Strings in scripts** that spell the name are in a separate list, for
  example `ExecuteScript("guard_spawn", …)` or `CreateObject(…, "guard", …)`.
  A script can make names at run time. Thus a name can be in use where
  no list shows it.

**Rename…** renames a resource and everything that names it, as one step.
**Undo** takes that step back. Rename… is in the same menus, and in the
References tab.
- **What moves with the resource:** a script's compiled code, and an
  area's objects and comments.
- **What changes to the new name:**
  - objects' and areas' events;
  - conversation lines;
  - the module's area list and start area;
  - objects placed from a blueprint;
  - inventories and stores;
  - `#include` lines;
  - a script's name in the module's own 2DAs. These are the columns that
    the game runs a script from (a `spells.2da`'s ImpactScript, a
    `traps.2da`'s TrapScript). They are also the columns that a table's
    [description](#a-tables-description) says hold a script.
- **The haks' tables** are not the module's, so Moonglow does not change
  them. If a cell of a hak's table still names a renamed script, the log
  says which cell (the hak, the table, the row, and the column). The game
  runs nothing there until the hak's table names the new script.
- **Strings in scripts** change too if you check **Also change … in
  scripts**. Check these strings in Find References first. A string can
  also be a tag or something else. For example, Neverwinter Chess
  compares tags to `"pawn_b"`, which is also its pawns' blueprint name.
  The log names the strings that still spell the old name.
- **Recompiling:** Moonglow compiles again the scripts whose text changed,
  and every script that includes them.

## Find and Replace Text

**Edit › Find and Replace Text…** (Ctrl+H) opens the Bottom Dock on
**Search Results**. The form is the panel's header. What the form finds
is listed under it.

The form's first row has **Find what**, **Replace with**, **Match
case**, **Whole words**, and **Regular expression**. Its second row has a
check box for each place that it looks in.

The form finds text that players read, in every language that each
string has:
- the module's **Names**;
- **Descriptions**;
- **Conversations**;
- the **Journal**;
- **Other text** (map notes and such).

If you check them on the same row, the form also looks in the fields that
builders and scripts read:
- **Tags** (objects' and areas' tags).
- **ResRefs**: the fields that name a script, a blueprint, or a
  conversation. This does not include a resource's own name. **Rename…**
  changes that name together with everything that names it.
- **Variables**: their names and their string values.
- **Other fields**: the other text fields, for example a door's Linked
  To, a key's tag, and comments.

- **What the form searches:** choose the kinds, whether case is
  important, and whether only whole words count. Without Match case, the
  search ignores accents as it ignores case: `arbol` finds `Árbol`.
- **Regular expression:** Find what is a regular expression (`kz_\d+`,
  `^wp_(gate|well)_1$`, `(inn|tavern)`). Replace with can name what the
  groups of the expression found (`WP_${1}_EXIT`, `$2`). Without Match
  case, the letters A to Z match in either case. (In this mode the
  search does not ignore accents.) If the text is not a regular
  expression, the form says so and does not search for it.
- **What a field holds:**
  - If the new text is not a resource's name (more than 16 letters,
    digits, and `_`), Moonglow leaves the ResRef as it is.
  - If a tag would be longer than 32, Moonglow leaves the tag as it is.
  - The log says so in both cases.
  - If the new tag is the tag of another object, Moonglow says so, as it
    does for a paste ([Duplicate
    tags](04-areas.md#duplicate-tags)).
- **What the form finds** is listed by place, as in Find References.
  - Click a string to choose it. The arrow keys, Page Up, Page Down,
    Home, and End move the choice.
  - Space checks or unchecks the string. Uncheck each string that you
    want to leave as it is.
  - Enter, a double-click, or the place link opens the string.
  - If something that a string was found in changes after the search,
    the panel says that the module changed since. Click **Find** again
    before you replace.
  - Enter in a field searches and gives the keys to the list. Shift+Tab
    goes back to the field.
  - Escape in a field closes the Bottom Dock.
  - The search is a job, with progress and **Cancel**.
  - When you close the module, the panel lets go of the hits. The form
    stays.
- **Replace** changes the checked strings as one step. **Undo** takes
  that step back. Then the panel lists what is left.
  - While the list is current, the panel gives the count as "N strings,
    M times" ("1 string, 1 time").
  - The form has **Find** (the main button) and **Replace in N**. N is
    the number of checked hits. **Replace in N** is off at 0.

The form does not search text from the game's talk table (a string number
with no text of the module's own). That text is not the module's to
change. Scripts have their own **Find in Files**. To find objects by what
they hold (a number, an item property, a class), use **Advanced Search**
(below). `mg replace` does the same from the command line (`--only
tags,resrefs`, `--regex`).

## Advanced Search

**Edit › Advanced Search…** finds the module's blueprints, placed
objects, areas, and conversations by what they hold, not by their tag or
name. It opens as a tab of its own. The tab docks beside the other tabs,
as any tab does. It keeps what it found while you go to each result.
**Look for** chooses what to look for, and **Find** does the search.
These are the kinds of condition:
- **Variables:** by name. `*` matches any run of letters (`*Deidad*`
  finds `sDeidad` and `nDeidadBonus`). The search ignores case. If you
  give a type and a value, it also searches by them.
- **Item properties:** a property (Skill Bonus). If you choose them, also
  its subtype (Hide), its value (+5), and its parameter. They have the
  names that the game gives them.
- **Creatures by class, feat, spell or skill:**
  - A class, with the level that each creature has in it. **Levels**
    limits the search to creatures with a given number of levels in the
    class, for example 4 to 10.
  - A feat.
  - A spell that the creature knows, has memorized, or uses as a special
    ability. **As class** limits the search to creatures that know or
    have memorized the spell as that class: a cleric's Heal, not a
    druid's. A special ability belongs to no class.
  - A skill with at least a given number of ranks.
- **Appearances:** of creatures, placeables, tileset doors, generic
  doors, or waypoints, or items' base types.
- **Scripts attached:** by name, with `*` as in variables. The search
  looks in objects' and areas' events, the module's events, and
  conversation lines' conditions and actions.
- **Any field:** by label (with `*` as in variables), by value, or by
  both.
  - A value is text that strings, resrefs, and every language of names
    and descriptions contain.
  - With **Number** checked, a value is a number. `103` finds every field
    of an integer type that holds exactly 103: an appearance, a portrait,
    or a conversation's link alike. `1.5` finds a float that holds 1.5.
    A range, `5..10` (or `5..`, `..10`), finds every number field in
    that range.

**And…** adds another condition, of any of these kinds. The search keeps
a result only where the same object meets all the conditions. An example
is "Fighters with Alertness" (Creatures by class, and Creatures by
feat).
- An object counts as meeting a condition if it holds what the condition
  finds, or if it is held by it. Examples: fighters that carry an item
  with a property, items held by fighters, and creatures in an area with
  a variable.
- Something that is on no object, such as a conversation's lines, meets
  the conditions in the same resource. An example is a conversation with
  a script on one line and a text on another.
- The window tells what each condition found, after what the first
  condition found (`Class: Fighter, level 5 · Feat:
  Alertness`).

With more than one condition, **Find objects** chooses one of these:
- **meeting all of the conditions**, as above;
- **meeting any of the conditions**. Then the window lists what each
  condition finds, resource by resource. The rows read **Or**, and the
  button reads **Or…**. If two conditions find one place, the window
  lists it once and tells both matches.

Check **Not** beside a condition to leave out the objects that meet it.
The row then reads **Not**.
- A Not leaves out exactly the objects that an And of the same condition
  would keep. "Fighters, not with Alertness" are the fighters without the
  feat.
- An object that holds what a Not finds, or that is held by it, is left
  out too. Examples: fighters that do not carry an item with a property,
  creatures that are not in an area with a variable, and a blueprint that
  does not carry such an item.
- With "any", a Not still leaves out: "Fighters or rogues, not with
  Alertness".
- The first condition is what the search looks for. It has no Not.

The Aurora toolset's Find Instance has neither of these. This is
Moonglow's own.

**Look at** limits the search to one kind of object. Items include those
in inventories, equipment, and stores. Look at also limits the search to
blueprints or to placed objects.

**Regular expressions** makes the names and texts that you ask for into
regular expressions, in place of `*` patterns. These are a variable's
name and value, a script's name, and a field's label and text. A regular
expression matches anywhere in the name unless it is anchored
(`^tdod_(rent|own)`, `^Tag$`). The letters A to Z match in either case.

The lists come from the game's 2DAs and the module's haks. If no game
data is loaded, choose rows by number.

**The haks' and the game's blueprints too** also searches the blueprints
that the module's haks and the game have and the module does not have.
These are the blueprints that the standard palette offers. Each one is as
the game reads it: a hak's blueprint is used in place of the game's
blueprint of the same name.
- The window lists them after the module's blueprints. Each one shows the
  layer that it is read from (`(hak:cep2_top_v28)`,
  `(key:nwn_base)`).
- They are read-only. They are never checked, so you cannot change them
  or edit them together. A click opens the copy for you to look at.
- A module's blueprint that carries a game's item that the search found
  is the module's. So is an encounter that spawns a game's creature that
  the search found. (`crate.utp › carries
  nw_it_gem001.uti`.) You can change these as any other.
- This option costs little: the game's 6,500 or so blueprints add some
  30 ms to a search. But it lists much, so it is off unless you check it.

The window lists what it finds by place, as in Find References: `keep ›
creature GUARD_01 › item OLD_SWORD`, `sword.uti`, `keep (area)`. Beside
each place is what matched (`Skill Bonus: Hide +5`, `sDeidad (string) =
"Ezra"`).
- Click a result to go there.
- Right-click a result for **Copy** and **Copy All**, then a plugin's
  commands for it. **Copy** copies its place and what matched, as one line.
  **Copy All** copies every result in the list, checked or not.
- When the keyboard is on a result's place (Tab), Shift+F10 opens that
  menu and Ctrl+C copies the result.
- The inventory of a creature, placeable, or store blueprint names its
  items' blueprints. Thus the window also lists an item blueprint that
  it found in the places that carry it (`chest.utp › carries
  sword.uti`). This includes bags in bags (`crate.utp › carries pouch.uti
  › carries sword.uti`).
- The window also lists a creature blueprint that it found in the
  encounters that spawn it. These are an encounter blueprint's creatures
  and a placed encounter's creatures (`camp.ute › spawns boss.utc`, `keep
  › encounter CAMP_01 › spawns boss.utc`). A change that you make to one
  of those is made to the creature blueprint.

The command line has the same search: `mg search` ([Command-line
tools](11-command-line.md)). It takes a condition of each kind at once,
class levels and number ranges too, `--any` and `--not`, a spell's class
(`--spell-class`), and the haks' and the game's blueprints
(`--haks-and-game`).

Each result found in the module is checked. Uncheck the results that you
want to leave out (**Check All**,
**Check None**). Then use one of these:
- **Change the N checked** unfolds. It makes one change to each object.
  You choose the change in **Change**, and **Change N Found** makes it,
  in one step that Undo takes back. The changes are:
  - **Set a variable**: Moonglow adds the variable, or replaces its type
    and value. An area's variable goes to its GIT, where the game reads
    it.
  - **Remove a variable**.
  - **Set an event's script**: on the events that the found objects
    have. Where the search found a conversation line's script, it sets
    that script.
  - **Set a field**: by label. You type its value as the field reads it.
    Moonglow sets the field where the search found it (for example a
    class's level). Otherwise, it sets the object's own field. After a
    search of appearances, Moonglow offers an appearance's field. With
    **Add where missing** checked, Moonglow also adds the field to each
    object that does not have it, where that kind of object has the
    field in the game's files. It gives the field the type that those
    files give it. For example, it adds a placed chest's Useable, but not
    an area's. The game reads a missing field as its default. Thus
    **Add where missing** is off unless you check it. When it is off,
    Moonglow leaves an object without the field and says so.
  - **Add a feat** and **Remove a feat**.
  - **Add a class** (at a level) and **Remove a class**.
  - **Add an item property** and **Remove an item property**. You choose
    its type, subtype, value, and parameter as for a condition. Remove
    removes an item's property where it matches the parts that you chose.
    If you chose no part, it removes any property.
  - **Add an item** and **Remove an item**, by the resref of the item's
    blueprint. Add puts one item at each inventory's first free place. In
    a store, it puts the item on the page of its kind. Remove takes every
    one from a backpack, a placeable, or a store.

  The lists obey the rules of [lists edited
  together](05-blueprints.md):
  - Moonglow adds an entry only where it is not there.
  - It adds a class only where there is room. It never removes a
    creature's last class.
  - It adds a property only where the base item takes it.

  Moonglow says what it could not change (for example an object without
  that event or field, a door asked for a feat, or a creature that has
  the feat already). Then the search runs again.
- **Edit the N checked together** unfolds, with a button for each group.
  - It opens blueprints of one type in one tab, as the palette's Edit
    Together does.
  - It opens objects of one kind placed in the areas in one tab, as the
    area's Edit Together does. They can be in one area or in several
    (**Edit 12 creatures in 5
    areas Together**). A field that you set there is set on each object
    in its own area, in one step. Undo and the window's Cancel take that
    step back.
  - The items that placed objects hold (in an inventory, or equipped) and
    that stores sell open together in the same way (**Edit 3 held items
    in 2 areas Together**). The item blueprints and the items that lie in
    an area are not among them, because those pages are not theirs. An
    item inside a held bag is not among them either.
  - Conversations open one at a time. Change sets a script or a field on
    each line that the search found.
  - **Choose N Areas…** (**Choose 1 Area…** for one) opens the Edit Areas
    Together section of the Right Dock. In it, the areas of the checked
    results are checked: the areas found, or the areas that the found
    objects are placed in.

The results are a list of places as the module was at the time of the
search. The module can change after that (for example, an object is
deleted, you use Undo, or a file is read again from outside). Then a
change, an Edit Together, or a click on a place first does the search
again. It checks every result and says so ("The module changed since
this was found…"). It does nothing else. Look at the new list, then ask
again.

## nasher projects (version control)

A `.mod` is one binary file. Thus version control (git) cannot show what
changed in it, or merge the work of two people. Many teams keep their
module as a [nasher](https://github.com/squattingmonk/nasher) project
instead. A nasher project is a folder of text files, one for each
resource (`module.ifo.json`, `area001.git.json`, `my_script.nss`). A
`nasher.cfg` file describes it. Moonglow opens such a project and saves
into it directly. You do not unpack or pack between the toolset and git.

- **To open a project:** use **File › Open Folder…** and choose the
  project's folder (the folder with `nasher.cfg`).
  - Moonglow edits the target that packs a module. If the default target
    packs a module, Moonglow edits the default target.
  - A `nasher.cfg` that is not UTF-8 throughout (for example, with a
    description typed in Windows-1252) opens too, as nasher reads it. If
    Moonglow adds a line to it, every other byte of the file stays as it
    was.
- **Save** writes only the files of the resources that you changed. It
  writes them exactly as `nasher unpack` would. Thus `git diff` shows
  your changes and nothing else:
  - new resources go where the project's rules put them;
  - deleted resources lose their files;
  - Moonglow does not touch the other files in the folder.

  Moonglow writes a new file even if the project's sources (`include` in
  `nasher.cfg`) do not take it in. The log says so. nasher would not pack
  that file, and the project would not read it back when you open the
  project again. Add the file's extension to the include (for example, a
  NUI window's `jui` and `txt`).
- **Moonglow tells you about the files that the include leaves out.**
  These are the files in the source folders that Moonglow would read,
  that the edited target's include leaves out, and that no other target
  of `nasher.cfg` packs. An example is a NUI window's `.txt` only beside
  its `.jui`. When you open a project, and when a file is moved to a
  folder that the include does not look in, the log counts these files by
  type. **Problems** lists each of them under **nasher Sources**.
- **Files that another target packs** are not listed. You can keep a
  hak's files beside the module's scripts. The module's own kinds are the
  exception, so that a NUI window moved out of the module's sources does
  not go unnoticed. These kinds are `jui`, its `txt`, `nss`, `ncs`, the
  files that nasher keeps as JSON, and `2da` if the module target packs
  2DAs. If only another target packs such a file, the log and **Problems**
  say which target.
  - **Add Left-Out Files** (the button beside **nasher Sources** in
    Problems, or **Build › Add Left-Out Files to nasher.cfg**) adds an
    `include` line for the files' kinds beside the include that they lie
    under (`include = "src/**/*.{jui,txt}"`). Then Moonglow reads the
    files, and nasher packs them from then on too.
  - It never takes in a file that another target packs. Where one line
    would, it adds a line for each folder, or for each file.
  - The line goes into the sources of the target that you edit. If that
    target has no includes of its own, it goes into the package's
    sources.
  - If no line would take the files in, Moonglow writes nothing, and the
    log says so.
- **To quiet files that you leave out on purpose**, add an `exclude` to
  the sources of the module target:

  ```toml
  [target]
  name = "default"
  file = "mymodule.mod"

    [target.sources]
    include = "src/**/*.{nss,json}"
    exclude = "src/art/**"
  ```

  - Put it in the target's own `[target.sources]`, not in
    `[package.sources]`. A hak target that has no `exclude` of its own
    takes the package's, and would then leave those files out of the hak.
  - A target's own `exclude` replaces the ones that it took from the
    package or its parent. Write those lines in the target too.
- **A file that Moonglow cannot read** (for example, JSON broken by a
  merge's conflict markers) stays out of the module, and the log says so.
  The rest of the project opens. Repair or delete the file. A save never
  writes over it. When you repair it, Moonglow reads it as an added file.
- **One resource under two spellings** in a folder: for example
  `bread.UTI.json` (Aurora names a new item in this way) beside
  `bread.uti.json`.
  - The resource is the file that nasher packs. When nasher packs, it
    renames the spelling that is not in lower case over the other file,
    whichever file is newer.
  - Moonglow reads that file, and the log says so.
  - The next save leaves that file as it is, as `bread.uti.json`.
  - (A module folder takes the file changed last, [above](#opening-and-saving).
    Aurora's own folders never hold both.)
  - If the same resource is in two folders of the project, nasher packs
    it from one of them, in no fixed order. Moonglow reads the first file
    that it finds and names the other. It leaves both files, for you to
    keep one.
- **Moonglow gets changes made in other places while the project is
  open.**
  - The system tells Moonglow which source files another program changed,
    added, or deleted. The system is inotify on Linux, FSEvents on macOS,
    and ReadDirectoryChangesW on Windows. The other program can be an
    editor, a `git checkout` that discards a change, or a `git pull`.
  - Moonglow reads only those files, a moment after they are written.
    This needs Tools › Options › Folders: **Reload haks, override and development when they change**.
    The log names the files, and open editors show them.
  - If the system cannot tell Moonglow (no watches are left, or there is
    a folder that the system cannot watch), Moonglow looks at every file
    every few seconds instead.
  - When the system does tell it, Moonglow still looks at all the files
    every half minute. This finds a change that the system missed (for
    example, on a network share, a file written on another machine).
  - Moonglow reads a file moved within the project from where it is now.
  - These changes are not unsaved work.
  - If the undo history had changes to one of these files, Moonglow
    clears the history. Undo could not take those changes back from the
    new file.
- **A large pull does not stop the window.**
  - Moonglow waits for a burst of changes to end (a moment with nothing
    more written). Then it reads the changed files in the background while
    you continue to work.
  - While it reads them, the Status Bar says *Reading files changed
    outside Moonglow…*.
  - When it has read all of them, they come into the module all at once.
  - On a project of 21,000 files, a pull of nearly a thousand files is in
    the module 2 s from its start. No frame of the window goes over the
    144 fps budget. A pull of 2,870 files takes about 5 s, with a frame or
    two a few milliseconds over the budget.
  - If you save a file while Moonglow reads it, or if a file is deleted
    and put back meanwhile, Moonglow leaves it for the next look. If a
    file is written again meanwhile, Moonglow reads it again then.
- **If you have unsaved changes to a file that also changed in another
  place**, Moonglow keeps yours. The **Changed Outside Moonglow** window
  asks what to do:
  - **Keep Moonglow's** (the main button): the next Save writes your
    changes over the file.
  - **Take the Files'**: your changes are lost.
  - **Later**: Moonglow leaves the question for now.

  If you are typing in a field when the files come in, Moonglow first
  sets what you typed. Thus it is one of your changes, which Moonglow
  keeps and asks about.
- **Moonglow never overwrites changes made in other places without
  asking.** Until you answer (and when reloading is off), a save that
  would replace or delete a file changed on disk since Moonglow read it
  writes nothing. The log names the files.
- **Areas added on another branch** join the module's area list when you
  open the project.
- **To start a project from any module**, use **File › Save As nasher
  Project…** and choose an empty folder.
  - Moonglow writes a `nasher.cfg` as `nasher init` does, with everything
    under `src/`.
  - Its sources take in scripts, GFF files as JSON, NUI windows, and the
    module's other kinds of file (2DAs, pictures, and compiled scripts
    without their source).
- **Build › Pack** *file* writes the module that the project builds, as
  `nasher
  pack` does.
  - **Test Module** (F9) packs the module into the game's `modules`
    folder and starts the game on it.
  - Models kept as text go into the module as text, as nasher packs them.
    The exception is when the project file says `[pack]
    compile_models = true` ([below](#the-project-file-moonglowtoml)). Then
    they go in compiled, and the sources stay as text.
- **A talk table kept in the project** is the module's talk table. nasher
  keeps a custom talk table as JSON (in the form of `nwn_tlk`, as `nasher
  unpack` writes it). It keeps it in a target of its own, a target that
  packs a `.tlk`:

  ```ini
  [target]
  name = "tlk"
  file = "mytlk.tlk"
    [target.sources]
    include = "src/tlk/mytlk.tlk.json"
  ```

  - The target packs `<name>.tlk.json` from its sources. The module
    target's sources leave that file out (`exclude = "**/*.tlk.json"`),
    as nasher's own example does.
  - If the module names that table (Custom TLK in Module Properties),
    Moonglow reads it from the project, not from the tlk folder. (The tlk
    folder is where `nasher install` puts what it makes of the table.)
    The strings that the module names show their text from it, and the
    [talk table editor](#the-talk-table-editor) edits it.
  - **Save** writes the table back as `nwn_tlk` writes it. A table that
    is untouched, or edited and then taken back, is the file it was, to
    the byte.
  - A table kept in several languages has a target for each language
    (`file = "de/mytlk.tlk"`, with its JSON's `language` German). It
    opens in the game's language, and the editor chooses another.
  - A feminine table is a target of its own (`mytlkf.tlk`, made from
    `mytlkf.tlk.json`), in the same language.
  - Moonglow uses the project's `tlkFlags` as nasher uses them
    (`--nwn-encoding`, `--pretty`). This includes the codepages of more
    than one byte for each character: `cp949`, `cp936`, `cp932`, and
    `cp950`.
  - A project can keep its tables as CSV (`tlkFormat = "csv"`). Then it
    has `<name>.tlk.csv`, as `nasher unpack` writes it. Moonglow reads and
    edits that file, and saves it back as `nwn_tlk` writes CSV. CSV keeps
    no language, so such a table is English. nasher's own pack refuses a
    CSV source ("csv is not a supported source type"). Moonglow makes
    the table from it all the same.
  - Moonglow keeps a line's sound length without a sound, as `nwn_tlk`
    keeps one.
  - `mg build PROJECT
    --target tlk` makes the `.tlk` as nasher does. `mg serve`, `mg
    test`, and `mg watch --serve` make it for the server from the project.
    When the table's file changes, `mg watch` builds again and starts the
    server again.
  - If the table is changed outside Moonglow while it is open (for
    example, by a `git pull`), Moonglow reads it again in the editor. If
    you have unsaved changes there, Moonglow keeps yours, and the log says
    so.
- **A new talk table** that you make in the talk table editor (New Talk
  Table) goes into the project:
  - as `<name>.tlk.json`, where the project's rules put `<name>.tlk`;
  - with a target of its own in `nasher.cfg`, and a target for the
    feminine table;
  - and, where the module target's sources would take the table in,
    Moonglow gives them `exclude =
    "**/*.tlk.json"`.
- **A module target that takes a table's JSON in** (with no such
  exclude): nasher packs the table into the module, converted as `nwn_tlk`
  converts it. Build › Pack and `mg build` do the same.
- **Compiled scripts are build output.** A project keeps scripts only as
  `.nss` files, and Moonglow compiles them when it packs.
  - Moonglow keeps a compiled script without its source (for example, from
    an old module whose source is lost) as it is, as a `.ncs` file in
    the project.
  - The `nasher.cfg` that Save As nasher Project writes takes `.ncs`
    files in, and nasher packs them as they are. (`nasher unpack` loses
    them.)
  - The log names these files.
  - When the source is in the module, Moonglow removes the `.ncs` file at
    the next save.
- **Locked objects stay out of the files.** A lock (the area view's
  **Lock**) is a selection aid that the game ignores. Thus a project's
  area files do not carry it, and locking never shows in a diff.
  - Moonglow keeps a project's locks in its own data folder (`locks/`,
    one file for each project).
  - It puts the locks back on the objects when you open the project, and
    when it reads again an area that changed in another place.
  - Each lock finds its object by the object's place in the area's list,
    its blueprint, its tag, and its position. If another program (or `mg`)
    moved or renumbered an object, the lock finds the object where it
    can. Where it cannot, the object loses its lock.
  - A lock stays on the machine that you made it on. A teammate's
    checkout has no locks.
  - An area file can carry the lock already (written by an earlier
    Moonglow). Each object that stays locked keeps its lock in the file.
    When you unlock that object, Moonglow removes the lock from the file.
  - A `.mod` and a module folder keep their locks in their files, as
    before.

nasher rounds the module's numbers to 4 decimal places (its
`truncateFloats` setting). Thus objects in a project can be up to a
ten-thousandth of a meter from where they were in a `.mod`. In the game,
that can show as a turn of up to one degree. Moonglow uses the project's
own settings (`.nasher/user.cfg`): the number of places, the codepage,
and whether the area list is kept up to date.

**NWNT projects.** A project's settings can say `gffFormat = "nwnt"`
(nasher with WilliamDraco's `nwn_nwnt` as its `gffUtil`). Such a project
keeps its GFF files as NWNT, not as JSON. NWNT has one line for each field
(`Creature List[].Tag$CExoString =
GUARD`).
- Moonglow reads and saves those files as it does JSON.
- It writes each `.nwnt` file as `nasher unpack` writes it:
  - fields sorted;
  - floats to the project's number of places;
  - line breaks in text as `\n`;
  - lines that end in CRLF;
  - without the module's `Mod_ID` and an area's `Version`.

  Thus an untouched file stays as it is.
- A new resource (an area, a blueprint) gets a `.nwnt` file.
- If the project still has a JSON file (from before it changed format),
  Moonglow reads and saves it as JSON.
- Save As nasher Project takes in `.nwnt` files in place of `.json` where
  the settings that it saves under say NWNT. These settings are the
  global `user.cfg`, or one already in the folder's `.nasher`.
- Moonglow cannot write some fields as NWNT:
  - A field whose label has a dot in it. (`nwn_nwnt` reads the dot as
    part of a struct.) The game's own files have no such field.
  - Text with a typed backslash before `n` or `r` (`C:\new`, or `\n`
    meant for a script to expand). NWNT writes a line break in that way,
    so the text would read back with a line break.

  If you save such a file, the save fails and names the field. Change
  the text, or keep the project's GFF files as JSON.
- A field with no label at all is a special case. BioWare's own tileset
  palettes have one, so a palette copied from the game's can have one.
  Moonglow writes, reads, and packs such a field. But `nwn_nwnt` cannot
  read it back, so `nasher pack` fails on that file.

`mg init` and `mg build` do the same from a terminal or a build pipeline
(see [Command-line tools](11-command-line.md)).

## Merging in git

Git merges text line by line. That does not work well for a module's
files. Two builders can each place an object in one area, or each add an
area. Then they change the same lines of the area's `.git.json` or of
`module.ifo.json`, and git calls that a conflict. A `.mod`'s own GFF
files (`.are`, `.git`, `.utc`…) are binary, and git cannot merge them at
all. `mg merge-gff` merges these files by what is in them: object by
object, area by area, and field by field. Git can run it as a *merge
driver*: in every merge, on every file that you assign it to.

**Set it up once for each clone.** Put this in the repository's
`.gitattributes`. That file is committed, so every builder has it:

```
# nasher projects: GFF kept as JSON (or as NWNT: *.are.nwnt and so on)
*.are.json merge=mg-gff
*.git.json merge=mg-gff
*.gic.json merge=mg-gff
*.ifo.json merge=mg-gff
*.ut?.json merge=mg-gff
*.dlg.json merge=mg-gff
*.jrl.json merge=mg-gff
*.fac.json merge=mg-gff
*.itp.json merge=mg-gff
# a module kept as a folder of GFF files
*.are -text merge=mg-gff
*.git -text merge=mg-gff
*.gic -text merge=mg-gff
*.ifo -text merge=mg-gff
*.ut? -text merge=mg-gff
*.dlg -text merge=mg-gff
*.jrl -text merge=mg-gff
*.fac -text merge=mg-gff
*.itp -text merge=mg-gff
```

You name the driver itself in each clone's own settings, once. (Git does
not take commands from a repository that it clones.)

```sh
git config merge.mg-gff.name "Moonglow GFF merge"
git config merge.mg-gff.driver "mg merge-gff %O %A %B --path %P"
```

- `mg` must be on the PATH, or you must name it with its whole path. On
  Windows, the installer does not put `mg` on the PATH: name `mg.exe` in
  Moonglow's folder.
- A project's command, such as a team's update script, gets that path as
  `MOONGLOW_MG`. It can name the driver for its own merges with `git -c
  merge.mg-gff.driver="'$MOONGLOW_MG' merge-gff %O %A %B
  --path %P"`.
- `git config --global` sets up the driver for all your repositories at
  once.

Then `git
merge`, `git pull`, `git rebase`, and `git cherry-pick` merge these files
with the driver.

**What the driver does with each kind of change:**

- If one side changed a value, the driver takes that value. If both sides
  changed it in the same way, that is not a conflict. If both sides changed it,
  each to a different value, that is a **conflict**.
- **An area's placed objects** (creatures, doors, placeables, waypoints,
  triggers, encounters, sounds, stores, and items on the ground) merge
  object by object.
  - The driver keeps all the objects that both sides added.
  - If one side removed an object and the other side did not change it,
    the driver removes it.
  - If one side removed an object and the other side changed it, that is
    a conflict.
  - If both sides edited one object, the driver merges it field by field.

  GFF gives an object no id. Thus the driver recognizes an object by
  these tests, in this order:
  1. it is the same in every field;
  2. the same `ObjectId`, where both have one;
  3. the same blueprint (`TemplateResRef`), tag, and position;
  4. the only object left with its blueprint and tag (so a moved object is
     still that object);
  5. the only object left with its blueprint and position (so a retagged
     object is too).

  If one side both moved *and* retagged an object, the driver takes it as
  removed, and another object as added. If the other side changed the
  object, that is a conflict, not a lost edit. (The driver does not match
  an object by its blueprint alone. Suppose that one side removed an
  object and placed another object of the same blueprint in another
  place. Then a match by blueprint alone would put the other side's
  change on a different object.)
- **The module's area list** is a union: the areas that the base had,
  without those that a side removed, and the new areas of each side.
- **Localized strings** (names, descriptions) merge language by
  language. Your English and their French of one name are both kept. A
  conflict is only the one language that both sides changed.
- These lists merge as follows:
  - **Variables** by name and type. An int and a string with one name are
    two variables, as the game keeps them.
  - **haks** and cached scripts by name.
  - A creature's feats, classes, and spells by what they are.
  - Equipped items by slot.
  - A journal's quests by tag, and their entries by number.
  - A faction file's standings by the pair of factions.
- **Inventories** merge item by item. An item is its blueprint and its
  place in the grid. If two items are put in different places, the driver
  keeps both. It does not look at where items overlap. Also:
  - a store's panes merge by pane;
  - an encounter's creatures merge by blueprint;
  - an item's properties merge by property and subtype;
  - a creature's special abilities merge by spell.
- **A conversation's lines** (NPC entries and PC replies) have numbers
  from their place in their list. Its links name the lines by number.
  - If both sides changed the conversation's lines differently, the driver
    checks that each original line still belongs to the same parent,
    starting at the top. The speaker and the complete text (talk table
    number and all translations) must identify just one line among its
    siblings. Two identical replies can be ambiguous even if the number
    of replies stayed the same.
  - If both builders edited only text, the driver can merge those edits
    by line number and language. All links and other line fields must
    be unchanged, with no identical siblings. Two different edits to the
    same translation conflict at that translation.
  - Moving a reply between branches can leave the link numbers unchanged.
    If an edited line takes another original line's complete text and
    speaker, the driver treats it as a possible move, even under a
    different parent. Two branches that already offered **Continue**
    can still have their replies translated separately.
  - Replacing a line in place with entirely new wording can look exactly
    like rewriting it. If only the text changed, the driver treats it as
    a rewrite. Check the translations after such a replacement.
  - Matched lines merge field by field. Links merge by the line they
    lead to. New lines keep the numbers you gave them. The driver numbers
    the other builder's additions after yours and updates their links.
    Even with `--prefer ours`, their additions stay in a successful merge.
  - A second merge, a rebase or a save in Aurora can put the same line
    at different numbers. To match it at a new number, the driver also
    needs list positions as struct IDs and a word count that agrees with
    the text stored in the file. Words from a talk table can prevent a
    match. The order of replies on screen can differ from storage order.
  - If the driver cannot match lines or links safely, the lines are one
    **conflict**, `/(lines)`. For example, if one builder rewrote a
    greeting and added replies while another added a script to a reply,
    applying the script by number could put it on a different reply.
  - For `/(lines)`, take one side's lines and links together with
    `--prefer` and add the other changes by hand. The end scripts and
    delays still merge separately. If only one side changed lines,
    the driver takes that side's lines, including any deletions.
- **Every other list** (tiles, skills) merges by place. An item is its
  number in the list. If both sides added items at one place, that is a
  conflict.
- If only one side changed a list, the driver takes that side's list as it
  is, with its order. If both sides changed a list that merges item by
  item:
  - the driver keeps the order that one side gave the base's items;
  - each side's new items go after the item that they follow on that side.
    If both sides put an item after the same item, ours goes first;
  - if both sides moved the base's items, each in its own way, that is a
    **conflict** of the list's order (`CONFLICT /Mod_HakList/(order)`).
    This applies to every list, because the order of some lists is the
    game's. (The order of the hak list decides which hak wins.)
    `--prefer` takes that side's order.

**The driver writes the merge over your file (`%A`) in the file's own
form.** It writes a GFF as a GFF. It writes JSON and NWNT as `nasher
unpack` writes them: keys sorted, floats rounded to the project's number
of places, and text in the project's codepage.
- The driver reads those settings from the nasher project that the file
  is in (above `--path`, else above your file). Otherwise it reads them
  from the project that the working folder is in. (Git runs the driver at
  the top of the repository.)
- `--project DIR` names the project if it is in another place.
- If the merge is the same as your file, the driver does not touch your
  file, byte for byte. If the merge is the same as theirs, the result is
  their file.

**On a conflict**, the command exits with an error and leaves your file as
it was. It prints each conflict with its path, for example `CONFLICT
/Placeable List[plc_chest "CHEST" at 10, 4.5]/Tag: "CHEST" -> ours
"RED", theirs "BLUE"`. Git then marks the file as unmerged and leaves
your version in it.

Beside your file, the command writes a **conflict file**. Its name is the
file's name with `.conflicts` added (`src/area1.git.json.conflicts`). It
does not end in `.json`, so that a nasher project does not take it for a
resource. The conflict file holds the edits that make your version into
the merge, in the form that `mg apply` reads ([Edit
files](11-command-line.md#setting-fields-and-edit-files)). First come
their changes that conflict with nothing. Then comes their side of each
conflict. Each edit says which it is in its `note`:

```json
{ "version": 1, "label": "Merge area1.git: theirs' changes, and theirs' side of 1 conflict",
  "edits": [
    { "op": "insert_item", "resource": "area1.git", "list": "/Placeable List",
      "index": 2, "item": { "__struct_id": 9, "Tag": { "type": "cexostring", "value": "RUG" } },
      "note": "merged: theirs' change, which conflicts with nothing (keep it)" },
    { "op": "set_field", "resource": "area1.git", "field": "/Placeable List[0]/Tag",
      "value": { "type": "cexostring", "value": "BLUE" },
      "note": "conflict 1 of 1, theirs' side: /Placeable List[plc_chest \"CHEST\" at 10, 4.5]/Tag (ours \"RED\", theirs \"BLUE\"); take this out to keep ours'" }
  ] }
```

- If you apply the file as it is, it takes their side of every conflict.
- To keep your side of a conflict, remove that conflict's edits from the
  file. Keep the other edits in their order.
- Conflicts whose edits overlap are one group. An example: both sides
  reordered a list, and both changed a value in it. The edits for the
  order put items in other places. The note says the group
  (`conflicts 1 and 2 of 2`). Remove the edits of all the conflicts in
  the group, or of none.

Then apply the file to the project (the folder with `nasher.cfg`) or to
the module folder, and tell git that the file is merged:

```sh
mg apply . src/area1.git.json.conflicts
git add src/area1.git.json
rm src/area1.git.json.conflicts
```

"Ours" and "theirs" are git's terms. In a `git merge` or `git pull`, ours
is the branch that you are on, and theirs is the branch merged into it.
In a `git
rebase`, ours is the branch that you rebase onto, and theirs is your own
commits. With `--json`, `conflict_file` names the conflict file. Each
conflict's `edits` lists its edits by their place in that file (0 is the
first).

Or, take one side for every conflict in that file from git's three
copies:

```sh
git show :1:src/area1.git.json > base.json
git show :2:src/area1.git.json > ours.json
git show :3:src/area1.git.json > theirs.json
mg merge-gff base.json ours.json theirs.json --prefer theirs -o src/area1.git.json
git add src/area1.git.json
```

Or take one side's file whole (`git checkout --ours FILE` or `--theirs`).
Or open the module in Moonglow and make the change there.

The command needs no game installation. `--json` prints the conflicts for
a script or a bot.

**The claims table** ([Claimed areas](#claimed-areas)) has a driver of
its own, `mg merge-claims`. It merges the table area by area.
- Two builders who each claim a new area each add a line with the same
  number at the end of the table. Git calls that a conflict. The driver
  keeps both lines: yours first, and theirs numbered after it.
- If one side changed an area's row (claimed, released, handed on,
  merged, or removed), the driver takes that change.
- If both sides changed an area, each in its own way, that is a conflict.
  If both claimed an area again, for two builders, that is a conflict
  too. The driver says it as `CONFLICT kz_square: … -> ours …, theirs …`.
  `--prefer ours` or `--prefer theirs` settles it, as above.
- The three tables must have the same columns.

Set up this driver as the GFF driver, with the table's path from the
project file's `[claims] file`:

```
# .gitattributes
claims/claims.2da merge=mg-claims
```

```sh
git config merge.mg-claims.name "Moonglow claims table merge"
git config merge.mg-claims.driver "mg merge-claims %O %A %B --path %P"
```

## The project file (moonglow.toml)

A team keeps its rules for Moonglow with its module, in version control.
The rules are in a `moonglow.toml` file. In a nasher project, the file is
beside `nasher.cfg`. In a module folder, it is at the root of the
folder.
- Moonglow reads the file when the module opens. It reads it again when
  it changes, also when Tools › Options › Folders' reloading switch is
  off. The log says so.
- A window that is open at that time (Setup Store) follows the rules as
  they are now.
- A module kept in one file (`.mod`) keeps its own file beside it, named
  by the module, because the module's folder holds other modules too:
  `krezk.moonglow.toml` (and `krezk.variables.toml`, below) beside
  `krezk.mod`.
- For such a file, Moonglow does not read what belongs to a checkout or
  to a builder, and the log says so. These parts belong only to a module
  folder or a nasher project: `[claims]`, `[commands]`, `[plugins]`,
  `[haks]`, `[builder]`, `[nwsync]`'s `upload`, `cache`, and sign-in, and
  `.moonglow/user.toml`.
- Moonglow reads the rest of `[nwsync]` there (`source`, `manifest`,
  `keep`). Thus a `.mod` that you give to others with its file beside it
  opens with its NWSync server's content. Moonglow keeps that content in
  its own cache.
- Without the file, Moonglow does what it does for any module.

The file is UTF-8 text, as is `.moonglow/user.toml`.
- Moonglow also reads a file that has a character typed in another
  encoding (for example, a comment saved as Windows-1252). The log names
  the line.
- What writes into the file (Mark as Used, a plugin's setting, your
  builder code, the lines for typed text) refuses to write until you save
  the file as UTF-8. If Moonglow wrote the file back as it read it, that
  character would be lost permanently.

```toml
[make_static]                       # Make Placeables Static leaves dynamic:
keep_variables = ["tdod_*"]         # a placeable with a variable so named
keep_tags = ["LAMP_*", "TORCH"]     # a placeable whose tag matches
keep_resrefs = ["tdod_*"]           # one placed from a blueprint so named

[tags]
unique = ["TDOD_START_*", "KZ_*"]   # on one object of the module only
unique_in_area = ["*_STORE_*"]      # on one object of each area only
paste_warning = "custom"            # which duplicates a paste says it made

[store]                             # Setup Store
open_script = "tdod_vendor_open"    # the reply that opens the store runs it
tag = "{area}_STORE_{n}"            # the store's tag
blueprint = "tdod_vendor"           # the store blueprint chosen at first
keeper_variable = "tdod_store"      # the shopkeeper's variable: the store's tag

[resrefs]
pattern = "{code}_{name}"           # a new ResRef, by each builder's code

[used]                              # what Unused counts as used, nothing naming it
scripts = ["j_ai_*", "tdod_exec_*"] # run by ExecuteScript by a name made as it runs
blueprints = ["tdod_spawn_*"]       # made by CreateObject so
conversations = []

[tilesets]                          # the tilesets builders pick from
hidden = ["zcn01", "ttf01", "z*"]   # left out of the Area Wizard's list

[verify]                            # what Verify leaves out, for the whole team
skip = ["ashto_*.mdl", "[tz]cn01.set", "c_horse_pack?.mdl"]

[pack]                              # a nasher project's Pack
compile_models = true               # models kept as text go in compiled

[lights]                            # Custom Light: lights written into a hak
generated = true                    # on for the team (off unless said)
hak = "tdod_lights"                 # the hak offered first
first_row = 20000                   # the least placeables.2da row a light takes

[bake]                              # Bake Walkmesh to Transform (below)
rows = "50000-50999"                # the placeables.2da rows baked models take
hak = "mybaked"                     # the hak the baked models go in
names = "mgbk_"                     # baked models' names begin so: mgbk_0001
rows_file = "baked_rows.toml"       # the rows, for the project's build

[talk]                              # text typed into the custom talk table
typed = true                        # on for everyone (off unless said: each builder's Options)
lines = "100000-149999"             # the lines it takes (0 is StrRef 16777216)
map = "tlk/strings.strrefs.json"    # mg tlk-alloc's map: its lines are never taken
[talk.builders]                     # each builder's own part, by their code
ab = "100000-109999"

[claims]
file = "builders/claims.2da"        # who is building which area
others = "warn"                     # another builder's area: "warn" before a save, or "read-only"
unclaimed = "edit"                  # an area no one claimed: "edit", or "warn"
protected = ["kz_*"]                # areas whose Tag and ResRef are kept, besides those merged

[haks]                              # the hak editor's Save updates each hak's source
cep_custom = "source/cep"           # a nasher project with a target that packs cep_custom.hak
tdod_top = { path = ".", target = "top" }  # or the target named

[commands]                          # File › Project
on_open = "update"                  # run as the module opens (asked first)
update = "bin/update"
submit = { run = "bin/submit", windows = "bin\\submit.cmd", label = "Submit for Review" }

[nwsync]
source = "https://nwsync.example.org"  # the haks' content read from this NWSync server
manifest = "latest"                 # or a manifest's SHA-1, to stay on it
upload = "rsync -a {part} builder@nwsync.example.org:/srv/nwsync/"  # Publish to NWSync's Upload

[plugins]
folder = "plugins"                  # the project's own plugins (as without it)

[plugins."tdod.rules"]              # a plugin's settings the team shares
claims = "data/claims.toml"

[palette]
stock = "mark"                      # mark the game's blueprints ("show", "mark", "hide")

[palette.kind]                      # a palette grouping (below)
title = "Kind"
types = ["utc", "uti", "utp"]
words_of = '^.*?:\s*(.*?)\s*(\(|$)'
from = "palette_kinds.toml"
[[palette.kind.group]]
name = "Tables"
types = ["utp"]
names = ["table", "desk", "dining table"]
resrefs = ["dd_*_tbl*"]

[fields.door]                       # the door editor's fields (below)
Fort = { label = "Armor class", tooltip = "The door's armor class against attacks." }
Hardness = { hidden = true }
```

Moonglow matches names by globs, and case is not important. `*` matches
any characters. `?` matches one character. `[abc]` matches one of those
characters. `{a,b}` matches either alternative.

| Key | What it does | Without it |
| --- | --- | --- |
| `[make_static] keep_variables` | A placeable with a variable that these name stays dynamic. With `[]`, variables do not keep a placeable dynamic. | Any variable keeps the placeable dynamic. |
| `[make_static] keep_tags` | A placeable whose tag these name stays dynamic. A placeable whose tag a script of the module names as text stays dynamic in any case. Thus these are for the tags that a script makes up, or names only in a compiled script. | None. |
| `[make_static] keep_resrefs` | A placeable placed from a blueprint that these name (its `TemplateResRef`) stays dynamic. | None. |
| `[tags] unique` | Tags that must be on only one area or placed object. If two have the tag, Verify Module warns (`tag-unique`). | None. |
| `[tags] unique_in_area` | Tags that must be on only one object of each area. An area's own tag counts as in that area. This is how a store's tag works when a script looks for the nearest store with that tag: another area can have one too. If one area has two, Verify Module warns (`tag-unique`). A paste counts them in the area that it pasted into. A tag that these name obeys only these rules, even if a glob of `unique` names it too. For example, with `unique = ["KZ_*"]` and `unique_in_area = ["*_STORE_*"]`, `KZ_SQUARE_STORE_1` can be once in each area. | None. |
| `[tags] paste_warning` | Which tags a change says that it put on more than one object. A change is a paste, a copy, a typed tag, a placed object, or `mg set`. The values are: `"custom"` (the tags that a builder set, not the tag of the object's blueprint, and the tags of `unique` and `unique_in_area`); `"any"`; `"unique"` (only the tags of `unique` and `unique_in_area`); or `"off"`. A static placeable's tag is never said. A tag of `unique_in_area` is said only when it is twice in one area (or, with `"any"`, also in other areas). If this key is set, it has priority over the builder's Tools › Options › General › Show duplicate tags warning. | As the builder's option says: `"custom"` when it is on, `"unique"` when it is off (the default). |
| `[store] open_script` | The script that the shopkeeper's reply runs to open the store. Moonglow writes no script. | An `openstoreNNN` script that calls `OpenStore`. |
| `[store] tag` | The store's tag. `{area}` is the area's tag. `{n}` is the first number that no object has. For a tag of `unique_in_area`, it is the first number that no object of the area has. | The blueprint's tag, with a number where another object has that tag (with a `[store]` section). Without a `[store]` section, Aurora's behavior: the blueprint's tag. |
| `[store] blueprint` | The store blueprint that is chosen at first. | None is chosen. |
| `[store] keeper_variable` | A String variable that Moonglow sets on the shopkeeper to the store's tag. | None. |
| `[resrefs] pattern` | How Moonglow makes the ResRefs that it proposes. `{name}` occurs once. `{code}` (the builder's code) and `{kind}` (the kind's text, by `kinds`) occur at most once each. The rest is letters, digits, and `_` (`"{name}_{code}"`, `"t{code}{name}"`). Without `{code}`, the pattern is the team's prefix, for everyone, with a code or not (`"tdod_{name}"`, `"tdod_{kind}{name}"`). | `"{code}_{name}"`, where a builder has a code. |
| `[resrefs] kinds` | The text that `{kind}` stands for, by the kind of resource: `area`, `creature`, `door`, `encounter`, `item`, `placeable`, `sound`, `store`, `trigger`, `waypoint`, `script`, `conversation` (`{ creature = "n_", item = "i_" }`). A kind that is not named has no text. | No `{kind}` text. |
| `[used] scripts`, `conversations`, `blueprints` | What [Unused](09-build-and-test.md#what-counts-as-used) (Build Module, `mg verify --unused`) counts as used, although nothing in the module names it. Examples: a script that `ExecuteScript` runs by a name made at run time (`"j_ai_" + sMode`), a blueprint that `CreateObject` makes in that way (any type, by its ResRef), and a conversation started in that way. Names and globs follow the rule of Verify's leave-outs (`*`, `?`, `[abc]`, `[a-z]`, `[!abc]`, `{a,b}`, case not important), on the ResRef. Build Module's **Mark as Used** and **Counted as Used** write this key, and so does `mg used`. They keep the rest of the file as it is written. Aurora never touches the file. | None. |
| `[verify] skip` | What [Verify](09-build-and-test.md#verify-module) leaves out for everyone who works on the module: the words of **Options › Verify**'s **Also leave out** and `mg verify --skip`. These are groups, checks, categories of references, haks, folders, resources, globs of haks (`"hak:cep2*"`), and globs of resources (`"ashto_*.mdl"`, `"[tz]cn01.set"`: a glob matches the whole name with its extension, and case is not important). Use it for a list of known-bad content in the team's haks, which the module does not use. Verify leaves out these and each builder's own Options (or `--skip`), both. Its summary line and the JSON's `skipped` say where each thing was given (`from the project`). A word that Verify cannot read gives a warning with its line when the module opens and again when Verify runs, and Moonglow does not use it. A word that leaves nothing out gives a warning when Verify runs. The section is the team's: in `.moonglow/user.toml`, it gives a warning. Moonglow 5.18.0 gives the warning "[verify] is not a section Moonglow reads", and reads the rest of the file. | Nothing is left out but what each builder leaves out. |
| `[tilesets] hidden` | Tilesets, by resref or glob (`["zcn01", "z*"]`, and case is not important), that the [Area Wizard](04-areas.md) and Change Tileset leave out of their lists. Use it for another version of a set that the team does not want builders to pick (the game's set, its EE facelift, or a hak's copy). These tilesets stay in the game's load order. An area on one of them opens, draws, and is named as any other. **Show hidden tilesets** in either window lists them all the same. It is off when the window opens. Change Tileset always lists the area's own tileset. | Every tileset is listed. |
| `[pack] compile_models` | A nasher project's **Build › Pack** (and `mg build`) compiles the models kept as text (ASCII `.mdl`) into the target's file as they go in. It does this as **Compile Models** does for a hak's models. Each model compiles against its supermodel from the project, its haks, or the game. If a model cannot compile (errors in its text, or its supermodel is found nowhere), it goes in as the text that it is, and the log says why. The project's sources stay as text. | The models go in as text. |
| `[lights] generated` | Sets [Custom Light](04-areas.md#lights-of-any-color-and-reach) on (`true`) or off (`false`) for everyone who works on the module, whatever their Tools › Options › Area say. Custom Light makes lights of any color and reach, as a model and a placeables.2da row written into a hak. | Each builder's Tools › Options › Area (off by default). |
| `[lights] hak` | The hak that Custom Light offers first (its name; you can leave out `.hak`), where that hak is one of the module's haks. | None: the builder chooses. |
| `[lights] first_row` | The lowest placeables.2da row that a light takes, past the rows that another hak can add later. The maximum is 65535 (the last row that the game can carry). Past it, Moonglow gives a warning and makes no light. | The end of the table. |
| `[bake] rows` | The placeables.2da rows that [Bake Walkmesh to Transform](#baked-walkmeshes) takes (`"16500-16999"`). The maximum is 65535 (the last row that the game can carry). A bake never takes a row that the game's table holds already. | Moonglow does not offer the command. |
| `[bake] hak` | The hak (its name; you can leave out `.hak`) that the baked models (`.mdl`, `.pwk`) go into, in your user folder's `hak`. The first bake puts it at the top of the module's hak list. | Moonglow does not offer the command. |
| `[bake] names` | The start of the baked models' names: letters, digits, and `_`, at most 12. Four digits follow. | `"mgbk_"` |
| `[bake] rows_file` | The rows file, beside the project file (inside the project). The project's build reads it. | `"baked_rows.toml"` |
| `[talk] typed` | [Text typed](#text-typed-into-the-talk-table) goes into the talk table (`true`) or stays in the field (`false`), for everyone who opens the module, whatever their Tools › Options › Language say. Options shows the project's value, and keeps the builder's own switch for other modules. | Each builder's Tools › Options › Language (off by default). |
| `[talk] lines` | The lines of the custom talk table that [text typed](#text-typed-into-the-talk-table) takes (`"100000-149999"`, or `[100000, 149999]`). Line 0 is StrRef 16777216. You can also set it from Module Properties › Custom Content. | The end of the table. |
| `[talk] map` | `mg tlk-alloc`'s map, from the project's root, inside the project. Moonglow never takes the lines that the map gives keys to (in use or retired). | None. |
| `[talk.builders]` | Each builder's own part of the lines, by their code (`ab = "100000-109999"`). A builder without a part takes from `lines`, past every builder's part. | Everyone takes from `lines`. |
| `[claims] file` | The team's [claims table](#claimed-areas), from the project's root, inside the project. | No claims. |
| `[claims] others` | What happens with an area that another builder claimed. `"warn"`: Moonglow says so, and a save asks before it writes a change to the area. `"read-only"`: Moonglow takes no change to the area. | `"warn"` |
| `[claims] unclaimed` | What happens with an area that no one claimed. `"edit"`: as without a table. `"warn"`: as for another builder's area. | `"edit"` |
| `[claims] protected` | Areas (ResRefs, globs) whose Tag and ResRef are [kept](#protected-areas), in addition to the areas that the table says are merged. | None. |
| `[haks]` | Each hak's [source](#a-haks-source): a nasher project folder, from the project's root, inside the project, by the hak's name. A link is the folder in quotes (`"."` is the project's root), or `{ path = "…", target = "…" }`. Without `target`, the target is the one whose file is the hak's file name. | No links. |
| `[commands]` | The project's [commands](#the-projects-commands), each by its name (letters, digits, `_`, `-`). A command is its text, or `{ run = "…", windows = "…", unix = "…", label = "…" }`. `windows` and `unix` replace `run` on those systems. `label` is its name in the menu. `on_open` is not a command: it names the command that [runs as the module opens](#a-command-as-the-module-opens). | None. |
| `[nwsync] upload` | The command that [Upload](09-build-and-test.md#uploading-to-the-web-server) (Build › Publish to NWSync) runs to send the NWSync folder to the web server. It runs once for each part in turn (`{part}`: `data`, `manifests`, `latest`; `{folder}` is the folder), in the folder. The value is its text, or `{ run = "…", windows = "…", unix = "…", input = true }`. Moonglow asks you about it before it first runs, as for the project's commands. It can also be in `.moonglow/user.toml`, where it has priority over the team's value. | The one in Options › Folders. |
| `[nwsync] source` | The NWSync server that players download the module's haks and talk table from, as nwserver's `-nwsyncurl` gives it (`"https://nwsync.example.org"`). It can also be a [repository folder](09-build-and-test.md#nwsync-content-instead-of-haks): `"file:///srv/nwsync"`; on Windows with its drive, `"file:///D:/nwsync"`; a whole path; or `"../nwsync"`. A path that starts with `./` or `../` is from the project's folder. For a `.mod`, it is from the `.mod`'s folder. Moonglow reads that content from the source, [without the hak files](09-build-and-test.md#nwsync-content-instead-of-haks). It reads it from the game's own NWSync storage and from Moonglow's cache. This content has priority over the haks on disk. It can also be in `.moonglow/user.toml`, where it has priority over the team's value, and beside a `.mod` (`krezk.moonglow.toml`). | Moonglow reads the haks only from disk. |
| `[nwsync] manifest` | Which of the server's manifests to use. `"latest"` is the newest that the server names, or the newest on this machine when Moonglow cannot ask the server. Or give one manifest's SHA-1, to stay on it. It can also be in `.moonglow/user.toml`, where it has priority. | `"latest"` |
| `[nwsync] cache` | The folder that Moonglow downloads NWSync data into (a whole path). A first download of a persistent world's content can be gigabytes. Moonglow reads this key only from `.moonglow/user.toml`. The team's file cannot choose where Moonglow writes. Nor can a `.mod`'s file beside it. (A `.mod` has no `.moonglow/user.toml`, so Moonglow uses its own cache.) | `nwsync` in Moonglow's cache folder (`~/.cache/moonglow`, `%LOCALAPPDATA%\Moonglow\cache`, `~/Library/Caches/Moonglow`). |
| `[nwsync] token`, or `user` and `password` | The sign-in to a [private NWSync server](09-build-and-test.md#a-private-server): a token (`Authorization: Bearer`), or a user and password (`Basic`). Moonglow reads it only from `.moonglow/user.toml`. In the team's file (or beside a `.mod`), Moonglow refuses it, names the file and line, and never sends it. Moonglow never shows it. | None. |
| `[nwsync] host` | The server that the sign-in is sent to (`"nwsync.example.org"`), alone. Give no other host, port, or scheme. Plain `http://` is not allowed, except to this computer. Moonglow reads it only from `.moonglow/user.toml`. | The host of `source` in `.moonglow/user.toml`. Without either, Moonglow sends no sign-in, and says so. |
| `[nwsync] keep` | How many of the manifests used last a clean-up of Moonglow's NWSync cache keeps, in addition to the module's own manifest ([Cleaning up the cache](09-build-and-test.md#cleaning-up-the-cache)). It can also be in `.moonglow/user.toml`, where it has priority, and beside a `.mod`. | 3 |
| `[nwnx] use` | The servers that Moonglow runs for the module (`mg serve`, `mg test`, `mg watch --serve`, [Test Module](09-build-and-test.md#test-module-with-nwnx)) load [NWNX](11-command-line.md#nwnx) (`true`). This applies to every builder who has a `home` set. A builder's own `use = false` (in `.moonglow/user.toml`, which has priority) turns it off for that builder. Linux only: on Windows and macOS the server runs without NWNX, and the Log says so once. | Moonglow does not use NWNX. |
| `[nwnx] home` | NWNX's folder on this machine: the folder with `Binaries/` (`NWNX_Core.so` and the plugins) and `NWScript/`. Give a whole path, `~/` from your home folder, or a path from the project's root. The team's value is a default. Your value, in `.moonglow/user.toml`, has priority. | None: NWNX is off. |
| `[nwnx] env` | A file of `NAME=value` lines for the server (NWNX's settings: `NWNX_CORE_SKIP_ALL=y`, `NWNX_UTIL_SKIP=n`…), from the project's root. Moonglow adds `LD_PRELOAD` and `NWNX_CORE_LOAD_PATH` itself. It can also be in `.moonglow/user.toml`, where it has priority. | NWNX's own defaults (every plugin loads). |
| `[plugins] folder` | The folder of the project's own plugins, from the project's root, inside the project ([A project's own plugins](15-plugins.md#a-projects-own-plugins)). | `plugins` |
| `[plugins."<plugin id>"]` | The values of a plugin's settings of scope `project`, by setting. The id is in quotes because it has dots in it. The Plugins tab's Settings… and the plugin itself write the values here, and keep the rest of the file as it is written. | The settings' defaults. |
| `[palette.<id>]` | A [palette grouping](#palette-groupings): another way for the palettes to show their blueprints (Group by). You can have any number of them. | The palettes show their blueprints only by category and by Source. |
| `[palette] stock` | What the palettes do with the game's own blueprints: `"show"`, `"mark"` (a **game** mark beside each), or `"hide"` (left out of the palettes and their search). With `"hide"`, Verify warns about objects placed from them (`stock-blueprint`). See [The game's own blueprints](05-blueprints.md#the-games-own-blueprints-stock). | `"show"` |
| `[fields.<type>]` | The team's [names, tooltips, and hidden fields](#field-names) for the door, placeable, and creature editors (`door`, `placeable`, `creature`), by GFF label. | Moonglow's names. Every field shows. |

See [Make Placeables Static](04-areas.md#static-placeables-many-at-once),
[Duplicate tags](04-areas.md#duplicate-tags), [Setup
Store](04-areas.md#setup-store), [claimed areas](#claimed-areas), and
[the project's commands](#the-projects-commands).

**What the file does not understand**: the log (and `mg`) says it, by file
and line, and Moonglow reads the rest. This can be a key or a section
that Moonglow does not know, or a value of the wrong kind
(`moonglow.toml:12: "colour" is not a key of
[store]`).
- A file that is not TOML at all is an error, by line. Moonglow leaves
  out its rules until you repair the file.
- A file that the project file names must be inside the project. These
  files are the claims table, the talk table's map, a grouping's `from`,
  and the bake's rows file. An absolute path, or a path with `..`, is
  said in the same way, and Moonglow neither reads nor writes that file.

**Each builder's own settings** go in `.moonglow/user.toml` in the same
folder, never in the file that the team shares.
- Moonglow makes the folder with a `.gitignore` in it that holds `*`.
  Thus the folder stays out of version control without a line in the
  project's own `.gitignore`. If you make a `.moonglow` folder by hand
  without one, the log warns.
- The file holds `[builder] code`, your builder code (below).
- It also holds the values of plugins' settings of scope `user-project`
  (`[plugins."<plugin id>"]`, as in the team's file).
- If you put a team's section there, or `[builder]` in the team's file,
  Moonglow says so and leaves it out.
- Moonglow never keeps in the project's files which of the project's
  commands you allowed to run ([below](#the-projects-commands)).

```toml
# .moonglow/user.toml
[plugins."tdod.rules"]
code = "ab"
```

**Which of the project's own plugins can run is never in the project's
files.** A project's files come with its checkout. A repository could
carry answers of its own, with its plugins "allowed" before anyone was
asked. Moonglow keeps what you answer in its own folder
([A project's own plugins](15-plugins.md#a-projects-own-plugins)). If
either file has a `[project_plugins]` section, the log says so, and
nothing in it allows anything. No setting allows anything either.

### Baked walkmeshes

[Bake Walkmesh to Transform](04-areas.md#selecting-and-arranging-objects)
gives a placed placeable a walkmesh that follows its visual transform.
The command is in an area's Position menu, and is also `mg
bake-walkmesh`. It makes a copy of the placeable's model in the
project's hak and a `placeables.2da` row.

`placeables.2da` is one table, and the highest hak that has one wins.
Thus Moonglow does not write the table. The rows go into the project's
**rows file**. The project's own build adds them to the table that it
writes (for example, a team's library build, as it adds its palette
lists). Moonglow writes the rows file. Edit it in Moonglow, not by
hand:

```toml
# baked_rows.toml: written by Moonglow Toolset (Bake Walkmesh to Transform); the project's
# build adds each row to the placeables.2da it writes. Edit it in Moonglow, not by hand.

[[row]]
row = 50000
copy_of = 1234
model = "mgbk_0001"
label = "Baked: Boulder 03 at 0.25"
```

Each `[[row]]` is a row to add:
- `row` is its number.
- `copy_of` is the row that it copies (every column of that row).
- `model` is its `ModelName`.
- `label` is its `Label`. Spaces are kept, quoted as 2DAs quote them.

If Moonglow cannot read the whole file, it says so by line. It bakes
nothing until it can read the file.

Until the build has added a row, the game has no such row. Moonglow draws
a placeable of that row as the build will make it, and Verify says so.

A module cannot carry the table itself. The engine reads no
`placeables.2da` of a module's own: only a hak's, or the override's.

**Verify Module** (and `mg verify`) compares the bake with the game's
table:

| Check | Finds | |
| --- | --- | --- |
| `bake-rules` | What is wrong with `[bake]` (a range past row 65535, or a missing key) or with its rows file. Also, rows of the range that the game's `placeables.2da` holds already. A bake passes over those rows. | Warnings. A rows file that cannot be read is an error. |
| `bake-row-pending` | A row of the rows file that the `placeables.2da` of the module's haks does not have (the build has not added it yet), or has with another model. | A warning. |
| `bake-unused` | A row of the rows file that no placeable of the module (placed, or a blueprint) uses now. Also, a baked model in the hak that no row names. | A warning. A save offers to clean them up. |

### Palette groupings

A **grouping** shows a palette's blueprints under groups of the team's
own, in addition to their categories. For example, TDoD shows its
placeables by what each one is (Tables, Seats, Food), and also by theme.
- The palette's [Group by](05-blueprints.md#grouped-another-way-group-by)
  offers each grouping in the palettes that it is for.
- Moonglow copies nothing, and no palette file changes. The game, the
  DM's Creator, and Aurora show the palette's own categories.
- Each grouping is a table `[palette.<id>]`. Its id is the key.
- Its groups are `[[palette.<id>.group]]`, in the order that they show.
- You can have any number of each.

```toml
[palette.kind]                 # every type but the doors
title = "Kind"
types = ["utc", "ute", "uti", "utp", "uts", "utm", "utt", "utw"]
words_of = '^.*?:\s*(.*?)\s*(\(|$)'
from = "palette_kinds.toml"

[[palette.kind.group]]
name = "Tables"
types = ["utp"]
names = ["table", "desk", "counter", "dining table"]
resrefs = ["dd_*_tbl*"]

[[palette.kind.group]]
name = "Food"
names = ["cheese", "bread", "ham"]

[palette.role]                 # the items alone, by a list only
title = "Role"
types = ["uti"]
from = "palette_roles.toml"
order = "name"                 # its groups by name
```

| Key | What it does | Without it |
| --- | --- | --- |
| `title` | The grouping's name in Group by. | Its id, as a title (`kind`: Kind). |
| `types` | The blueprint types (extensions) whose palettes offer the grouping. A palette of a type that it leaves out shows only its categories. | Every type. |
| `words_of` | A regular expression. Its first group in brackets is the part of a name that the words are taken from. For example, with names like `Tavern: Table 2 (N2E)`, it is the part after the colon and before the brackets. Thus "after HAM", the pack that a fern was made after, is not a ham. A name that it does not match gives its words whole. | The whole name. |
| `from` | A file beside `moonglow.toml` (inside the project) of lists that a tool writes (below). Moonglow reads it with `moonglow.toml`, and again when it changes. | None. |
| `order` | `"name"`: the groups are sorted by name, both the groups of the rules and the groups of the list. Case and accents are ignored, as the palettes sort names. Other is still last. | `"file"`: first the groups that `moonglow.toml` gives, in its order, then the groups that only the list names, in the list's order. |
| `group` `name` | The group's name. It cannot be `Other`, which holds the blueprints that no group takes. | (A group needs a name.) |
| `group` `types` | The palettes of the grouping that the group is offered in, narrower than the grouping's. | All the palettes of the grouping. |
| `group` `names` | Whole words of a blueprint's name, with case and accents ignored, as the palette shows the name (a talk-table name as the talk table has it). Several words match in that order, next to each other (`"dining table"`). | None. |
| `group` `resrefs` | ResRef patterns (`*` matches any run, and case is ignored). | None. |

The `from` file holds groups by name. Each group is a list of ResRefs.
- A ResRef alone is that blueprint in every palette that the group is
  offered in.
- A ResRef with its type (`dd_x.uti`) is that blueprint only in that
  type's palette.
- If the file names a group that `moonglow.toml` does not name, that is a
  group too. It comes after the groups that `moonglow.toml` names, in the
  file's order.
- If the file names a group that `moonglow.toml` names, the group gets
  its list in addition to its rules.
- A group can hold blueprints of several types.

```toml
# palette_kinds.toml: written by the library build; edit its rules, not this file
"Tables" = ["dd_n2e_table2", "dd_vil_tbl01"]
"Animals" = ["dd_cat01.utp", "dd_wolf01.utc"]
```

### Field names

A team can give its own names to the fields of the door, placeable, and
creature editors, give a field a tooltip, or hide a field. For example,
a team whose doors use Fortitude as their armor class can name that
field "Armor class". The editors then show the team's words
([The project's names for fields](05-blueprints.md#the-projects-names-for-fields)).

- Each type has its table: `[fields.door]`, `[fields.placeable]`, and
  `[fields.creature]`. A table applies to the blueprints of its type and
  to the objects of that type that are placed in areas.
- In a table, the key is the field's GFF label, as **Advanced › Edit
  GFF** shows it (`Fort`, `OpenLockDC`). Case is important.
- The value is a table with one or more of these keys:

| Key | What it does | Without it |
| --- | --- | --- |
| `label` | The name that the editor shows for the field. **Undo** and **Redo** name a change by it. | Moonglow's name. |
| `tooltip` | A tooltip on the field's name. | No tooltip. |
| `hidden` | `true`: the editor does not draw the field. The value stays in the file. Copy, paste, and save keep it. Verify does not report a hidden field that has a value. | `false`: the field shows. |

```toml
[fields.door]
Fort     = { label = "Armor class", tooltip = "The door's armor class against attacks." }
Ref      = { label = "Damage class" }
Hardness = { hidden = true }
Will     = { hidden = true }

[fields.creature.Subrace]           # a table of its own is the same
label = "Bloodline"
```

The fields that a table can name are the fields that the editor draws as
rows. These include the names, the tag, the appearance, the category, the
lock, trap, and transition fields, the scripts, the Advanced page's
fields, the description, and the comment. A creature's also include its
statistics, its colors and body parts, its alignment, and its
associates. A table can also name a field in a struct, a list and its
columns, and a row of several fields (see the next section).
- Some rows set two fields. The table names the first field, and the
  row's name, tooltip, and visibility apply to both: `HP` (with
  `CurrentHP`), a creature's `HitPoints` (with `CurrentHitPoints`), and a
  door's `GenericType_New` (with the older `GenericType`).
- A creature's alignment presets show while one of `GoodEvil` or
  `LawfulChaotic` shows.

#### Fields in a struct, lists, and rows of several fields

A key can also be a path or a row name. Put the key in quotes, because
it has a slash or a colon.

- **A field in a struct.** Write the struct's label, a slash, and the
  field's label, as **Edit GFF** shows them: `"MiscVisuals/MouseCursor"`.
- **A list.** Write the list's label: `ClassList`. The `label` is the
  title of the list's page or section. `hidden = true` hides that page
  or section. The entries stay in the file. Copy and paste keep them.
- **A column of a list.** Write the list's label, a slash, and the
  column's label: `"ClassList/Class"`. Do not write an entry number.
  The key applies to the column in every entry. The `label` is the
  column's heading, and the `tooltip` is on the heading.
- **A row of several fields.** Some rows set more than one field, and no
  one field is the row. Such a row has a row name: `row:` and the row's
  name in Moonglow, as in `"row:Scale"`.

```toml
[fields.creature]
ClassList                = { label = "Paths", tooltip = "The paths that the creature walks." }
"ClassList/Class"        = { label = "Path" }
"ClassList/ClassLevel"   = { label = "Steps" }
SpecAbilityList          = { hidden = true }

[fields.placeable]
"MiscVisuals/MouseCursor" = { label = "Pointer" }
"row:Tint"                = { hidden = true }
```

A row is named by a path when it shows one field. A row that shows two
or more fields gets a row name, because its key cannot be one of its
fields: the highlight color has a red, a green, and a blue field, and the
scale has three fields (or the older `VisualTransform`). A row that
keeps a second field in step (`HP` with `CurrentHP`) keeps the key of
its first field, as the list above says.

These are the paths, lists, and row names that each type's editor shows.
Some columns cannot be hidden. Without them, you cannot add an entry
correctly, or the list has no use. For these columns, `hidden = true`
gives a note, and the `label` and `tooltip` apply.

| Key | Types | What it names |
| --- | --- | --- |
| `ClassList` | creature | The **Classes** section on the Classes page. |
| `ClassList/Class` | creature | The class in each row ("Class 1"). It cannot be hidden. |
| `ClassList/ClassLevel` | creature | The class's level. With a project name, the column has a heading. |
| `row:Domains` | creature | A cleric's two domains (`Domain1` and `Domain2`). |
| `ClassList/School` | creature | A wizard's school. |
| `SkillList` | creature | The **Skills** page. |
| `SkillList/Rank` | creature | The **Rank** column. It cannot be hidden: hide `SkillList`. |
| `FeatList` | creature | The **Feats** page. |
| `SpecAbilityList` | creature | The **Special Abilities** page and its table. |
| `SpecAbilityList/Spell` | creature | The **Ability** column. It cannot be hidden. |
| `SpecAbilityList/SpellCasterLevel` | creature | The **Caster Level** column. |
| `SpecAbilityList/SpellFlags` | creature | The **Ready** column. |
| `Equip_ItemList` | creature | The **Equipment** section on the Inventory page. |
| `ItemList` | placeable, creature | A placeable's **Inventory** page. A creature's **Backpack** section. |
| `VarTable` | door, placeable, creature | The **Variables** page, and the **Variables…** row on the Advanced page. |
| `VarTable/Name` | door, placeable, creature | The **Name** column. It cannot be hidden. |
| `VarTable/Type` | door, placeable, creature | The **Type** column. It cannot be hidden. |
| `VarTable/Value` | door, placeable, creature | The **Value** column. It cannot be hidden: hide `VarTable`. |
| `TextureReplace` | door, placeable, creature | The **Texture Replacements** section on the Visuals page. |
| `AnimationReplace` | door, placeable, creature | The **Animation Replacements** section. |
| `Material` | door, placeable, creature | The **Shader Parameters** section. |
| `row:Highlight color` | door, placeable, creature | The **Highlight color** row (`HiliteColorR`, `G`, and `B`). |
| `MiscVisuals/MouseCursor` | door, placeable, creature | The **Mouse cursor** row. |
| `row:Text bubble` | door, placeable, creature | The **Text bubble** row (`TextBubbleType` and `TextBubbleText`). |
| `MiscVisuals/UiDiscoverMask` | door, placeable, creature | The **Shown** row. |
| `MiscVisuals/VisibleDistance` | door, placeable, creature | The **Visible distance** row. |
| `row:Scale` | placeable, creature | The **Scale** row (a creature's only when it is placed). The names **ScaleX**, **ScaleY**, and **ScaleZ** in the row do not change. |
| `row:Tint` | placeable | The **Tint** section on the Visuals page. |

A page is hidden only when the project hides all of its lists. A
creature's Inventory page goes when the project hides both
`Equip_ItemList` and `ItemList`. Moonglow always shows one page.

These are not names that a table can give: the spells of a class (their
lists are in each class's entry), the columns of the Feats page and of
the inventory, and the columns of the texture, animation, and shader
tables.

Moonglow reads these tables beside a `.mod` too
(`krezk.moonglow.toml`), as it reads palette groupings. They are words
that the team shows, and they run nothing. In `.moonglow/user.toml`
they are not read, because they are the team's.

Moonglow says what it cannot use, by file and line, in the log and in
`mg verify`'s notes, and reads the rest:
- A type that is not `door`, `placeable`, or `creature`.
- A GFF label, path, or row name that the type's editor does not show.
  If only the case is wrong, the note gives the correct key.
- A path with an entry number (`"ClassList/0/Class"`). The note gives
  the column's path.
- A path written with dots and without quotes (`MiscVisuals.MouseCursor`).
  TOML reads it as a table in a table. The note gives the path to write.
- `hidden = true` on a column that cannot be hidden.
- A key that is not `label`, `tooltip`, or `hidden`, a value of the wrong
  kind, or an empty name.

A blueprint goes under every group whose words, patterns, or list take
it. It goes under **Other** where no group takes it.

What Moonglow does not understand is said in the log by file and line,
and by Verify (`palette-rules`). Examples are a key, a type, an
expression that is not a regular expression, a `from` file that is
missing or not TOML, and an entry that is not a ResRef. The grouping
works without it.

Verify also notes these:
- a group that no blueprint of its palettes falls in, in the standard
  palette or the custom palette (`palette-group-empty`);
- blueprints that a `from` file lists and that are nowhere: not in the
  module, its haks, or the game (`palette-list-missing`).

`mg find MODULE --palette-group Kind/Tables` lists a group's blueprints
(`Kind/Other` lists those of no group), with the palette and category
that each is in.

Every project also has the built-in **Source** grouping (Game, Haks,
Module, Override). You do not write it. Do not give a grouping the id
`source` or the title Source, unless you want yours in its place.

The plain `[palette]` table holds one key, `stock`, beside the
groupings. Its value tells the palettes what to do with the game's own
blueprints:

```toml
[palette]
stock = "hide"      # "show" (the default), "mark", or "hide"
```

`"mark"` puts a **game** mark beside each of the game's blueprints.
`"hide"` leaves them out of the palettes, and Verify then warns about
each object placed from one (`stock-blueprint`). Another value is a note
of Verify (`palette-rules`), and the palettes show the blueprints. Do not
use `stock` as the id of a grouping: `[palette.stock]` is a note too.
See [The game's own blueprints](05-blueprints.md#the-games-own-blueprints-stock).

A module can have no custom palette file (a nasher project's `src` often
has none). Then Moonglow compares the groupings with what the palette
pane's Custom shows: the module's own blueprints, as Build's Palettes
would list them. (`mg find` lists the module's haks' blueprints there
too.)

### Your builder code

Two builders can each have a wizard that proposes `merchants001`. Then
they make one file of two in version control. With a builder code, the
ResRefs that Moonglow proposes for new resources begin with your code:
`ab_merchants001` for one builder, `cd_merchants001` for the other.

**Edit › Builder Code…** sets the code.
- The code is letters, digits, and `_`, at most 8. Moonglow keeps it in
  lower case.
- The window shows what the code makes of a name.
- It writes the code into `.moonglow/user.toml`, and keeps the rest of
  that file as it is written.
- **No Code** removes the code.
- The code is for a module folder or a nasher project, not for a module
  kept in one file (`.mod`).
- From a terminal, `mg builder-code PROJECT CODE` does the same
  ([Command-line tools](11-command-line.md)).
- A project can keep a [claims table](#claimed-areas). If the code that
  you choose holds claims there (probably another builder's), Moonglow
  says so. It says so in the window as you type the code, and in the log
  (or `mg builder-code` says so) after you set it. Two builders with one
  code share their claims and the names of their new resources.

```toml
# .moonglow/user.toml
[builder]
code = "ab"
```

- If a name would make the ResRef too long, Moonglow cuts the name and
  keeps the code (16 characters: `ab_areatransi001`).
- A name that begins with your code already does not get it twice: a copy
  of `ab_chicken001` is `ab_chicken002`.
- Moonglow keeps another builder's code as part of the name.
- The team's `[resrefs] pattern` says where the code goes.
- Without a code, Moonglow makes ResRefs from names alone, as Aurora makes
  them. The exception is when the team's pattern has no `{code}`. Then the
  pattern is the team's own prefix, for everyone (`tdod_{name}`, or by
  kind, `tdod_{kind}{name}` with `[resrefs]
  kinds`: `tdod_n_guard` for a creature).

These use the pattern:

- the Area Wizard (which then shows the ResRef under the name), the
  Creature Wizard, and every blueprint wizard (the hint of the ResRef
  field);
- **Reuse › Add to Palette** (`ab_wswls003` for a placed `nw_wswls001`);
- **Setup Store**'s conversation and script (`ab_store001`,
  `ab_openstore001`);
- **Edit Copy…** in the module tree and in the palette
  (`ab_nw_chicken001`);
- the Script Wizard's names (`ab_sc_001`, `ab_at_001`);
- **New Script…**, **New Conversation…**, **New NUI Window…**, and **Add
  Popup Text…**. Their name starts with the code, and the cursor is where
  the name goes (after `ab_`, or before `_ab` with a pattern
  `{name}_{code}`);
- **Import Conversation**'s conversation, named after its file
  (`ab_night_watch`);
- plugins, which ask for a name with `ctx.module:new_name`
  ([Plugin API](17-plugin-api.md)). The area of `ctx.terrain:new_area` is
  named as the Area Wizard names it.

Moonglow takes what you type as you type it. This applies to a name in
those windows (you can erase the code, for a script that must have a
name of its own) and to a ResRef typed in a wizard's ResRef field.
- If a typed ResRef does not have the code, the wizard offers a button
  that puts the code in (**Use ab_shop**).
- If the module has the typed ResRef already, the Creature Wizard makes
  the next free ResRef from it, with the code (`ab_guard`).

### Described variables

A module's scripts read local variables by name and type. A wrong
variable fails without a message:
- A variable read as another type has that type's empty value. An Int
  read as a String is `""`. A String read as an Int is 0.
- A name matches only in its own case (`tdod_lit` is not `TDOD_LIT`), as
  the game's server shows.

A team describes its variables in `variables.toml`, beside its
`moonglow.toml` (or without a `moonglow.toml`). Beside a `.mod`, the file
is the module's own: `krezk.variables.toml`. This is as a table's columns
are described beside the table. The file gives each variable's type, the
values that it takes, the objects that it goes on, what it needs beside
it, its default, and a line of help.

```toml
undescribed = ["tdod_*"]        # a variable so named, described nowhere here, is said

[tdod_workbench]
type = "string"
on = ["placeable"]
values = { forge = "Smithing", tanner = "Leatherworking", loom = "Tailoring", carpenter = "Woodworking", machinist = "Machining", jeweler = "Jewelrymaking", alchemist = "Alchemy", enchanter = "Enchanting", herbalist = "Herblore", fire = "a kitchen, for Cooking", water = "a fishing spot, for Fishing" }
help = "The craft the bench serves; a player works within 5 m of it"

[tdod_harvest]
type = "string"
on = ["placeable"]
values = { herb = "Herblore", ore = "Smithing", timber = "Woodworking" }
help = "What the node yields, once a rest to each character"

[tdod_harvest_dc]
type = "int"
on = ["placeable"]
min = 1
max = 60
default = 15
help = "The Survival check's DC"

[tdod_light]
type = "int"
on = ["placeable"]
values = { 1 = "lit" }
help = "A natural light against delirium, within 3.33 m"

[tdod_crier]
type = "int"
on = ["creature", "placeable"]
values = { 1 = "a crier" }
help = "Players within 5 m say !cry MESSAGE"

[tdod_settlement]
type = "string"
on = ["area"]
help = "The settlement's key: every street of a town has the same"

[tdod_rental]
type = "string"
on = ["creature", "placeable"]
requires = ["tdod_rental_door"]  # on the same object: the proprietor is registered only with both
help = "A rental proprietor: the property's key, never changed"

[tdod_rental_door]
type = "string"
on = ["creature", "placeable"]
help = "The tag of the property's door"

[tdod_rental_term]
type = "string"
on = ["creature", "placeable"]
values = { long = "30 days, paid ahead to 90", short = "7 days" }

[tdod_kind]
type = "string"
on = ["creature"]
values = ["aberration", "beast", "construct", "fiend", "fey", "flora", "humanoid", "ooze", "shapechanger", "undead", "vermin"]
help = "What the creature is, where its race misleads"

["tdod_rental_*"]               # every variable so named that isn't described above
type = "string"
on = ["creature", "placeable"]

["tdod_*_d20"]                  # the scripts' own: never kept in a file
type = "int"
runtime = true
help = "A test's hook: the next d20 rolled (the tests set it on the module)"

[[rules]]                       # needed where another variable has a value
variable = "tdod_rental_term"
is = "long"
require = "tdod_rental_price"

[breakable]
type = "bool"                   # an Int of 0 or 1: a check box
on = ["placeable"]
form = true                     # a field on the Project Variables page
label = "Breakable"             # the field's name
default = 1

[return_point]
type = "string"
on = ["placeable"]
form = true
tag = "waypoint"                # the tag of one of the module's waypoints

[open_dialog]
type = "string"
on = ["placeable"]
form = true
resref = "dlg"                  # the name of a conversation
```

| Key | What it says | Without it |
| --- | --- | --- |
| `[name]` | A variable of that name (in its case), up to 1024 characters. That is what Aurora's Variables window takes. The game reads longer names. A glob (`["tdod_rental_*"]`, in quotes, with `*`, `?`, `[abc]`, and `{a,b}` alternatives) describes every variable that it names and that has no description of its own. A glob can be as long as it needs. | |
| `type` | `"int"`, `"bool"`, `"float"`, `"string"`, `"object"`, or `"location"`. A bool is an Int of 0 (false) or 1 (true), as the game keeps it. A bool has no `values`, `min`, or `max`, and its `default` is 0 or 1. | Any type (the log says so). |
| `on` | What the variable goes on: `module`, `area`, `creature`, `door`, `encounter`, `item`, `placeable`, `sound`, `store`, `trigger`, `waypoint`. This applies to blueprints, placed objects, and the items that they hold alike. | Anything. |
| `values` | The values that it takes: `["herb", "ore"]`, or each value with what it means, `{ forge = "Smithing" }`. | Any. |
| `constants`, `prefix` | Its values are a script's constants whose names begin with the prefix (`constants = "tdod_kind_inc"`, `prefix = "TDOD_KIND_"`). The script is the project's script of that name (in any folder of the project), else the module's, else the game's. | |
| `table`, `column` | Its values are a table's rows. The table is the project's table of that name, the module's, its haks', or the game's. An Int's value is a row's number (named by its `Label`). A String's value is a cell of `column`, or without `column`, the row's own `Label`. | |
| `other = true` | A value that is not listed is correct too. The list is a help. | Only the listed values. |
| `min`, `max` | An Int's or a Float's range. | Any. |
| `help` | A line of help, shown with the variable. | |
| `form = true` | The variable is a field on the **Project Variables** page of Properties (below). It is for one variable with an Int, bool, Float, or String type. A pattern names no single variable, so `form` on a pattern is a note in the log and Moonglow ignores it. `form` on a `runtime` variable, an Object, a Location, or a variable without a type is a note too. | Only on the Variables page. |
| `label` | The name of the field on the Project Variables page (`label = "Breakable"`). | The variable's name. |
| `tag = "waypoint"` | A String that is the tag of one of the module's objects of that kind: `area`, `creature`, `door`, `encounter`, `item`, `placeable`, `sound`, `store`, `trigger`, or `waypoint`. Its field lists those tags. | Any text. |
| `resref = "dlg"` | A String that is the name of a resource of that type, as its file ends (`dlg`, `nss`, `utc`...). Its field has the **…** button that opens the resource picker for that type. A `tag` and a `resref` together, or either one with `values`, `constants`, or `table`, is a note. Moonglow then keeps the first that applies, in this order: the values, `tag`, `resref`. | Any text. |
| `runtime = true` | The scripts set the variable while the server runs (their state, or a test's hook), and it is never kept in a file. No `undescribed` says it, the Variables window does not offer it, and Verify says where one is kept. | Kept in the module's files. |
| `requires` | The variables that it needs beside it, on the same object (`requires = ["tdod_rental_door"]`). If it is set without them, it does nothing that the scripts want. | Not needed. |
| `default` | The value that the scripts take where the variable is not set (for an Int or a Float, a number). A row with that name in the Variables window takes it as its value. | |
| `[[rules]]` (anywhere, each with `variable`, `is`, and `require`) | Where `variable` is set to `is` (or set at all, without `is`), `require` must also be set on the same object. This is as a table's rules have a cell filled where another cell says so. | |
| `undescribed` (at the top) | Names (globs) that are the project's. If a variable has such a name and is described nowhere, Moonglow says so. It gives the described name (or a builder's glob) nearest to it (a typo). | Not said. |

What the file does not understand is said in the log by line, as for
`moonglow.toml`, and Moonglow reads the rest. Moonglow reads the file
again when it changes.

**In a Variables page and in the Variables window**: these are an
object's, a blueprint's, an area's, or the module's. The page is the
list in place. The window is the one that the Advanced page's
**Variables (N)…** opens.
- When you type a name, Moonglow offers the described variables that go
  on that object, each with its type and what it goes on. Then it offers
  the patterns' names (`tdod_rental_*`) by what their names begin with
  (`tdod_rental_`), for you to continue typing from.
- A click takes an offer. Or **Down** and **Up** move to it, and
  **Enter** takes it. (Enter is then the offer's key, not the window's
  OK.) **Escape** closes the offer and leaves the window open.
- A variable that you choose (or type whole) takes its type. You choose a
  value from its values. A list of more than 30 values, such as a
  table's rows, has a Filter field over it. Its help is the name's
  tooltip.
- Under the list, the window says what the description finds wrong:
  another type, a value that is not listed, the wrong kind of object, a
  name in another case, a name like the project's names that is
  described nowhere, or a name that only the scripts set.
- The window also says what a variable needs beside it that the object
  does not have (*tdod_rental needs tdod_rental_door
  beside it*).
- A name typed as one with a `default` takes the default as its value.
- The window's OK (or, on the page, leaving the field) writes it all the
  same, as you have it.

**On the Project Variables page**: an object, a blueprint, an area, or the
module has this page when the project describes a variable with
`form = true` that goes on it. A variable without `on` goes on every
kind of object, as the Variables window offers it everywhere. The page
is on the rail after the Variables page. The page is not there when no
such variable goes on the object.
- Each variable is one row, in the order of the file. The row's name is
  the variable's `label`, or else its name. Hold the pointer over the
  name to read the variable's description and its `help`.
- The field depends on the description:
  - A bool has a check box.
  - A variable with `values`, `constants`, or `table` has a list of its
    values, as the Variables page offers them.
  - An Int or a Float has a number box. The range (`1 to 60`) is beside
    it, and the box keeps the number in that range.
  - A `tag` variable has a text box and a list of the module's tags of
    that kind. You can type a tag that is not in the list.
  - A `resref` variable has a resource box with **…**, which opens the
    resource picker for its type.
  - A String without one of these has a text box.
- A variable that the object does not have is **Not set**. Its field
  shows the `default` (or nothing) in gray. The scripts take the
  default where the variable is not set.
- When you set a value, Moonglow adds the variable with its described
  type. **Clear** removes the variable from the object.
- Each change is one step of Undo. Undo names the step after the field
  ("Undo Breakable", "Undo Clear Breakable").
- If the object has the name as another type (a String where the file
  says bool), the row says so, and the field shows Not set. When you set
  the field, Moonglow replaces that variable with one of the described
  type.
- When you edit several objects together, the field shows the first
  object's value. A "≠" mark before it shows that the objects do not all
  have the same value there. What you set goes to each object, and each
  object keeps its other variables.
- An area's variables are in its GIT, where the game reads them. The
  page sets them there.
- The Variables page still lists every variable, also those that the
  Project Variables page shows.

**Verify Module** (and `mg verify`) compares every variable of the module
with the descriptions:

| Check | Finds | |
| --- | --- | --- |
| `var-type` | A described variable of another type. The scripts read that type's empty value. | An error: Verify fails. |
| `var-value` | A value that is none of its values, out of its range, or no row of its table. A bool that is not 0 or 1. A value in another case is named, because the scripts compare values as written. | A warning. |
| `var-object` | A variable on a kind of object other than what its description says. | A warning. |
| `var-name` | A described name in another case. Also (with `undescribed`) a variable named as the project's variables are, that is described nowhere. | A warning. |
| `var-requires` | A variable set without one that it needs beside it on the same object: its `requires`, or a rule's `require` where its value is the rule's `is`. | A warning. |
| `var-tag` | A `tag` variable whose tag no object of that kind in the module has. `GetObjectByTag` finds nothing. If an object of another kind has the tag, the check names it. An empty value is not set, and the check says nothing about it. | A warning. |
| `var-resref` | A `resref` variable that names a resource that the module, its haks, and the game do not have. For a script (`nss` or `ncs`), its source or its compiled script is enough. | A warning. |
| `var-script` | A variable kept in a file as a type other than the type that every one of the module's scripts reads (or sets) it as. The check uses the variable's name written out (`GetLocalInt(oPC, "tdod_lit")`), not a name that a script builds. The script reads that type's empty value. The check names the script and line. A variable described with a type is compared with that type instead (`var-type`). This check runs with no `variables.toml` too. | A warning. |
| `var-runtime` | A variable described as the scripts' own (`runtime = true`) that is kept in the module. It is there from the start, on every server. (A test's hook set in this way fixes every roll.) A glob of the scripts' can take a variable whose name is near a name of its own entry, or near a name that a builder's glob takes. Then the check gives that name or glob, as `var-name` does. Examples: `tdod_lore_txt`, which `["tdod_lore_*"]` takes: `tdod_lore_text?`; `tdod_rentl_term`: `tdod_rental_*?`. Verify's **Remove the variable** removes it. | An error: Verify fails. |

A file's own glob of the scripts' variables can take a builder's typo. A
name is described by its own entry, else by the first glob that matches
it. Thus put the builders' globs before the scripts' globs. If a glob of
the scripts' takes a typo of a builder's name, `var-runtime` says it,
with the builder's name (or glob) that it is near.

A plugin's tests can run these checks, and `tag-unique`, on a fixture
that is a project of its own: `builtin = "var-runtime"`
([Writing plugins](16-writing-plugins.md#a-plugins-own-tests)).

- `mg vars MODULE` lists the descriptions, with the values that a
  script's constants and a table's rows give (the game's, the project's,
  and the module's haks'). With `--on placeable`, it lists those that go
  on a placeable.
- `mg vars MODULE --undescribed` lists, in place of that, the module's
  variables that no description names. It gives each with its types, what
  it is on and where, and the description that it is near. That is a
  description in another case, or the nearest name of those that
  `undescribed` takes: most probably a typo.
- `mg areas --var NAME=VALUE` gives a described variable its described
  type ([Command-line
  tools](11-command-line.md)).
- A plugin reads the descriptions with `mg.vars.describe(name)`
  ([Plugin API](17-plugin-api.md#mg)).

### Claimed areas

If two builders change one area at the same time, they make the one
conflict that version control cannot merge for them. A team that keeps
its module in git can keep a **claims table**. This is a file of the
checkout that says who is building which area. The team names it in
`moonglow.toml` (`[claims] file`). It is a 2DA, so the team's checks can
read it too:

```text
2DA V2.0

    Area             Builder  Status   Date        Tag
0   kz_square        ab       claimed  2026-10-22  ****
1   kz_abbey_gate    ****     merged   2026-10-01  KZ_ABBEY_GATE
2   kz_bridge        cd       merged   2026-10-20  KZ_BRIDGE
```

| Column | What it says |
| --- | --- |
| `Area` | The area's ResRef. |
| `Builder` | The [builder code](#your-builder-code) of the builder who claimed it. `****` means no one. |
| `Status` | `merged` when the area is in the game. Its Tag and ResRef are then [kept](#protected-areas). Otherwise `claimed` or `free`. |
| `Date` | When the area was last claimed or released. |
| `Tag` | The Tag that the area was merged with. [Verify](#protected-areas) compares the area's Tag with it. |

`Area` and `Builder` are necessary. Moonglow reads the other columns where
the table has them. It keeps a column of the team's own as it is (for
example, a `World` column that marks the areas of the game world). If
Moonglow cannot read a row of the table, the log says so by line, as for
the project file.

**In the window**, with your code set (**Edit › Builder Code…**):

- The module tree marks each claimed area:
  - your area: a check and your code;
  - another builder's area: a lock and that builder's code (in the
    warning color);
  - a merged area: a pin.

  On hover, it shows who claimed the area and since when.
- An area that another builder claimed says so above its view and its
  Properties. So does an unclaimed area in a project that warns of those
  (`unclaimed = "warn"`). **Claim This Area** is beside the message.
- If the project keeps other builders' areas read-only (`others =
  "read-only"`), Moonglow takes no change to such an area. This applies
  to a change from any window, to a rename in another place that would
  change the area, and to a plugin. The tools of the area's view are off,
  and its forms are gray ([Areas](04-areas.md#claimed-and-protected-areas)).
  Moonglow refuses a change made in another way, and the log says why.
- If the project warns (the default), you can change the area. A save
  that would write a change to it asks first (**Areas Not Yours**: **Save
  Anyway**, or Cancel to leave it unsaved). A save of an unclaimed area,
  in a project that warns of those, also asks. If Moonglow reads the table
  again while the question is open (a pull, with Tools › Options ›
  Folders' reloading switch on), the question's list follows the table.
  If no area is left in the list, the save continues.

**Claim This Area** and **Release Claim** are in the area's menu in the
module tree and on its tab.
- They write your row into the table. If the table is not there yet,
  Moonglow makes it, with its folder.
- They change one line, or add one line at the end. Every other line stays
  as it was. Thus, when two builders change claims that the table has,
  git merges the changes by itself.
- If two builders each add a claim at the same time, they add a line at
  the same place, with the same number. Git calls that a conflict. Keep
  both lines: their numbers do not need to be in sequence, because
  Moonglow reads the table by its Area column. Or let
  [`mg merge-claims`](#merging-in-git) merge the table as git's merge
  driver. The driver merges the table by itself.
- Commit the table with your work, so that the others see it.
- An area that another builder claimed is that builder's to release.
- Without a builder code, Claim is in the menu but off.

**Edit › Claims Table…** shows the whole table: every area of the table
and of the module, whose each area is and since when, whether it is
merged or protected, and the areas that the module does not have.
- It is a tab of the Bottom Dock, **Claims Table**. The tab is in front
  when you open it.
- Click a column head (Area, Whose, Notes) to sort by it. Click again to
  sort in the other direction.
- After a click in the table, the arrow keys move the choice, and Ctrl+C
  copies the row.
- **Close Report**, at the end of the dock's tab bar (also in the command
  palette), closes it.
- Beside each area is what you can do with it:
  - **Claim** a free area.
  - **Release** or **Hand To…** one of your areas. For Hand To…, type
    another builder's code. The claim is then theirs.
  - **Take Over…** another builder's area. Moonglow asks first: their
    changes to the area that are not merged yet would be the conflict
    that version control cannot merge. Ask them first.
- Each action writes the table as the menus do. When you take over or hand
  on an area, Moonglow tells you to tell the other builder.

The command line does the same ([Command-line tools](11-command-line.md)):
- `mg claims PROJECT` lists every area of the table and of the module,
  and whose each area is.
- `mg claims PROJECT claim AREA…`, `release AREA…`, and `hand AREA… --to
  CODE` do what the menus and the Claims Table tab do.
- `--force` takes, releases, or hands on another builder's claim. It is
  for the person who keeps the table.
- `merged AREA…` marks areas as merged, with their Tags as the module has
  them.
- If you name several areas, Moonglow changes all of them or none. If one
  area is another builder's, or is not an area of the module, the table
  stays as it was.

### Protected areas

The game keeps a character's position by its area's Tag, and its first
visits by the area's ResRef. When an area is in the game, a new Tag or
ResRef loses both, for everyone who has been there.

An area is protected if the claims table says that it is merged, or if
`[claims] protected` names it. Moonglow asks (**Protected Area**) before
these actions:
- before its Tag changes (in Area Properties, or in any other window);
- before it is renamed (**Rename…**);
- before it is deleted.

The question offers the action's own button first (**Change It
Anyway**…), which is the main button. Then it offers **Make a Copy
Instead…** and **Cancel**. A copy under a new ResRef and Tag is a new
area, and loses nothing.
- **Change It Anyway** (or Rename, or Delete) continues, for that one
  change.
- **Rename It Anyway** opens the Rename window. If you close that window
  without a rename, Moonglow asks again about the area's next rename or
  change of its Tag. It also asks about a Tag changed while the Rename
  window is open.
- One step can change several protected areas (for example, Advanced
  Search's **Set a field** on the Tags of what it found). Then the window
  names each of them, and **Change Them Anyway** is the answer for the
  areas that it named.

**Verify Module** (and `mg verify`) compares the merged areas with the
table:

| Check | Finds | |
| --- | --- | --- |
| `claims-merged` | An area that the table says is merged and that the module does not have (renamed or deleted). | An error: Verify fails. |
| `claims-tag` | A merged area whose Tag is not the Tag that the table records. | An error: Verify fails. |
| `talk-range` | The [lines for typed text](#text-typed-into-the-talk-table) nearly used (a warning) or all used (an error). Also: `mg tlk-alloc`'s lines inside them, builders' parts that share lines, and a builder without a part where others have one. | Warnings, and an error. |

### The project's commands

A team whose module is a git checkout keeps its own scripts to bring in
the work of the others and to give its own work back. These are an update
and a submit, which commit, pull, merge, and push. `moonglow.toml` names
them in `[commands]`. **File › Project** runs them. Thus you do not have
to close Moonglow to run them in a terminal:

```toml
[commands]
update = { run = "bin/update", key = "Ctrl+Shift+U" }
submit = { run = "bin/submit", windows = "bin\\submit.cmd", label = "Submit for Review", writes = false }
```

A command is its text, or a table of these keys:
- `run`, or `windows` and `unix`, each for its systems;
- `label`: its name in the menu. Without it, the menu uses its name in
  the file (`run_tests` as Run tests);
- `key`: the keys that it asks for, as Tools › Options › Keyboard writes
  them;
- `releases_haks = false`: the haks stay open while it runs. Use it for
  a command that changes the module's files but no hak, for example an
  update that merges the work of others with git. Moonglow reads the
  module's files again after the command, as for every command. If the
  command changed the hak list in `module.ifo`, Moonglow then opens the
  haks that the list names. Without this key, the haks are closed while
  the command runs, so that it can write over them;
- `writes = false`: it writes none of the module's files, as for a
  submit. The haks stay open while it runs, as with
  `releases_haks = false`;
- `input = true`: it reads what you type (see step 4 below);
- `view_picture = true`: it gets a picture of the area view (see
  [A picture of the area view](#a-picture-of-the-area-view) below).

The commands are also in **Quick Open**, under Project. They are in
**Tools › Options › Keyboard** under Project Commands. There, the keys that
you choose replace `key`. Moonglow keeps them by the command's name. Thus
a team's `update` keeps its key from one project to the next.

When you choose a command, Moonglow does these steps:

1. **It saves the module first.** It asks as when you close the module
   (Save, Don't Save, Cancel). It also asks about [areas not
   yours](#claimed-areas), as any save does.
2. **It asks you to allow the command**, the first time and each time its
   text changes. **Run a Project Command?** shows what the command runs
   and where.
   - A project's files can name any program. The program runs as you, and
     it can do everything that you can do. Allow it only if you trust
     where the project came from.
   - Moonglow keeps what you allowed in its own settings (in your
     configuration folder). It keeps each command by the full path of the
     project folder, the command's name, and its exact text. It never
     keeps this in the project's files, which a repository could carry.
   - If `moonglow.toml` or `.moonglow/user.toml` has an
     `[allowed_commands]`, Moonglow does not read it, and the log says so.
   - The same project in another folder asks again.
   - A command runs when a module opens only if `on_open` names it
     ([below](#a-command-as-the-module-opens)). Moonglow asks the same
     question first.
   - The question does not stop the editor. If you change something while
     the question is open, Moonglow asks about it (Save, Don't Save,
     Cancel) when you choose **Allow and Run**, before the command runs.
     The question closes when its project closes.
3. **It lets go of the project's files.**
   - It stops looking at them for changes made outside.
   - It closes the module's haks, so that the command can write over any
     of them. (Windows refuses to replace a file that another program has
     open.)
   - Moonglow keeps no other file of the project open.
   - If the game data is still in use, the haks stay open, and the log
     says so.
   - A command with `writes = false` or `releases_haks = false` leaves
     the haks open, so the open areas are not drawn again after it.
   - While the haks are closed, each area view keeps the picture that it
     had. Moonglow does not draw the area again without the haks (an area
     on a hak's tileset would show only its grid). It reads the areas again
     after the command.
4. **It runs the command** in the project's folder, by the system's shell:
   `sh -c` on Linux and macOS, and `cmd /S /C` on Windows. Thus a text
   that begins with a quoted program (`"%MOONGLOW_MG%" tlk-alloc "my
   module"`) runs as written.
   - It sets `MOONGLOW_PROJECT` (the
     folder), `MOONGLOW_BUILDER` (your code, where you have one), and
     `MOONGLOW_MG`. A command with `view_picture = true` can also get
     `MOONGLOW_VIEW_PNG` ([below](#a-picture-of-the-area-view)).
   - `MOONGLOW_MG` is the whole path of the `mg` that came with Moonglow
     (`mg.exe` in its folder on Windows, whose installer does not put it
     on `PATH`). It is for a script that runs `mg`, for example a Git
     merge driver that the script names, such as `mg merge-gff`.
   - The command's output comes into the log as the command writes it
     (its errors in the warning color). It also comes into the window that
     shows while the command runs. That window stays on the last line as
     more comes. A line that the command started and did not end (a
     question, `Continue? [y/N] `) shows there at once.
   - **Cancel** stops the command and what it started (for example, a
     `git` that it runs). On Linux and macOS, Moonglow asks the shell's
     process group to end, and makes it end after two seconds. On
     Windows, it stops the shell's tree of processes.
   - A command is over when its shell ends. A program that its script
     leaves running (`mg watch . &`, a server) continues to run. Moonglow
     no longer reads what it says after the first second.
   - The log says how the command ended: done, or its exit code.
   - **File › Project ›
     Command Output** shows the last command's output afterwards, all of
     it (its last 20,000 lines; the log keeps the rest), how it ended, and
     **Copy**.

   **What you type.** A command whose table says `input = true` reads
   what you type.
   - A line under its output takes your text. Enter or **Send** gives it
     to the command, as a terminal does.
   - The question's line ends there, and what you sent shows after it,
     grayed (`> y`). Moonglow does not put it in the log.
   - **Hide** shows dots for a password and keeps it out of the output.
   - **End Input** closes the command's input, for a command that reads
     to the end of it.
   - Any other command has its input closed. If such a command asks a
     question on its input, it gets an empty answer at once and does not
     wait.
   - You cannot answer from Moonglow a program that asks on the terminal
     itself (`ssh`'s passphrase, `sudo`). Moonglow tells git not to ask
     there (`GIT_TERMINAL_PROMPT=0`, unless you set it yourself). Thus git
     says that it cannot, and does not wait until you cancel it.
   - A password program that git is given (`GIT_ASKPASS`, a credential
     helper) is asked.
5. **It reads the project's files again.**
   - It opens the haks again (where it closed them).
   - It reads what the command changed as it reads any [change made
     outside](#nasher-projects-version-control). (A file that you changed
     too waits in **Changed Outside Moonglow**.) This includes the
     project file and the claims table.

The menu is there but off for a module without commands (a `.mod`, or a
project whose `moonglow.toml` names none). A command without a text for
this system is there but off.

#### A picture of the area view

A command with `view_picture = true` gets a picture of the area view.
For example, a submit script can attach the picture to the pull request
that it opens:

```toml
[commands]
submit = { run = "bin/submit", writes = false, view_picture = true }
```

- Before the command runs, Moonglow writes the area view that you looked
  at last to a PNG file. The picture is the view as Moonglow drew it: the
  camera, the objects, the lighting, and the selection boxes. Moonglow
  writes it before it closes the haks.
- If the view is not fully drawn yet (its models or textures are still
  being read, for example just after you open the area or after an
  update), the command waits until it is. After 20 seconds, the command
  runs without the picture, and the log shows a warning. Thus a picture
  never shows a half-drawn view.
- The picture has the pixel size of the view. If the view is wider than
  1,920 pixels, Moonglow makes the picture smaller, with the same shape.
- `MOONGLOW_VIEW_PNG` is the whole path of the file. The file is in
  Moonglow's own scratch folder (in its cache folder). Moonglow writes the
  same file again for each command, and removes the folder after a week.
- If no area view is open, `MOONGLOW_VIEW_PNG` is not set. This is also
  so if the view's tab was behind another tab for some time, because
  Moonglow then lets go of the picture. Show the area's tab before you run
  the command.
- If Moonglow cannot get the picture, the log shows a warning, and the
  command runs without `MOONGLOW_VIEW_PNG`.
- A command without `view_picture = true` never gets `MOONGLOW_VIEW_PNG`.

To find out if the command got a picture:
- On Linux and macOS (`sh`): `if [ -n "${MOONGLOW_VIEW_PNG:-}" ]; then
  …; fi`.
- On Windows (`cmd`): `if defined MOONGLOW_VIEW_PNG ( … )`.

#### A command as the module opens

`on_open` in `[commands]` names one of the project's commands. Moonglow
runs that command each time that you open the project's module. For
example, a team can bring in the others' work at the start of each
session:

```toml
[commands]
on_open = "update"
update = "bin/update"
```

- `on_open` is the name of a command, not a command. If it names no
  command of `[commands]`, the log says so, and nothing runs.
- Moonglow runs it after the module has opened, and after the plugins'
  `module-opened` jobs. The module is open whatever the command does.
  If the command fails, the log says so, and the module stays open.
- It goes through the same steps as a command that you choose. Moonglow
  asks you to allow it the first time, and each time that its text
  changes. The question says that it runs as the module opens.
- If you click **Cancel**, the command does not run, and the log says so.
  Moonglow keeps no answer. It asks again the next time that you open
  the module.
- After you allow it, it runs each time that the module opens, without a
  question, until its text changes. Allowing it here also allows it from
  the menu.
- A command that you allowed from the menu is not allowed to run as the
  module opens. If a team adds `on_open` for a command that you allowed
  before, Moonglow asks you again before it runs as the module opens.
- It runs once for each opening. The files that it changes are read
  again, as for any command, and that does not run it again.
- It runs only when you open the module. When Tools › Options changes
  the game folder or the user folder, Moonglow opens the module again,
  and the command does not run. When you recover unsaved work, the
  command does not run.
- `mg` never runs it.

## Recovering unsaved work

While a module has unsaved changes, Moonglow writes a recovery copy of it
every 5 minutes. Tools › Options › General sets how often, or turns it
off.
- The copies are in Moonglow's own data folder, never next to the module
  or in the game's folders.
- Moonglow removes them when you save or discard the changes.
- If Moonglow (or the computer) stops first, the next start offers the
  copy in **Recover Unsaved Work**. Open it as an unsaved module (with the
  tabs that it had), then save it where you want.
- A copy can lose its note of where its module is, when the power fails.
  Moonglow offers such a copy too, by its file's name. When you recover
  it, it is a module that was never saved.
- Each copy is a row that shows when it was written, with **Recover** and
  **Discard**.
- Discard deletes nothing yet. It changes the row's buttons into
  **Confirm Discard**, which deletes the copy permanently, and **Keep**,
  which leaves it.
- A copy belongs to the window that writes it, for as long as that
  Moonglow runs. A second Moonglow started meanwhile does not offer it.
  If the second Moonglow has the same module open, it keeps a copy of its
  own.
- As in Aurora, Moonglow also backs up open conversations as
  `<name>.bak` every 5 minutes.

## Module Properties

To open the module's properties, use **Edit › Module Properties**, or
click the top of the module tree. The properties open as a tab. The tab
has Aurora's pages and a Variables page. A rail of icons is at its left,
and the tooltip of each icon gives its name. The pages stand one after
another on one scroll, as a blueprint's pages do ([the
editors](05-blueprints.md#the-editors)). When you click a page on the
rail, that page comes to the top. **OK** and **Cancel** are at the right
end of the tab's header. The header shows the module's name.

- **Basic**: the name and the tag. A tag can have up to 32 characters,
  as every tag can. This page also has the start area and the start
  location. When you move the start location marker in the area viewer,
  the start location moves.
- **Events**: the module's event scripts. Each script has Edit, which
  opens it.
- **Advanced**: the starting date and hour, the minutes per hour, the
  dawn and dusk hours, the experience scale, and the starting movie.
  This page also has **Variables (N)…**, which opens the Variables
  window.
- **Variables**: the module's variables. They are listed in place and
  you edit them there, as you do on a blueprint's Variables page
  ([Described variables](#described-variables)).
- **Project Variables**: the module's described variables as fields,
  when the project's `variables.toml` gives the module one
  ([Described variables](#described-variables)).
- **Description**: the module's description.
- **Custom Content**: the haks the module uses, with the highest
  priority first. If two haks have the same resource, the higher hak
  wins. Moonglow applies the new hak order immediately and records the
  change in the log. Undo and Redo also update the order. This page
  also has the module's custom talk table.

Text fields that players see (names and descriptions) are localized
strings. The field shows the language that you chose in Tools › Options
› Language. The **…** button opens **String Edit**. In String Edit, each
language and gender has its own text, or a talk-table reference. These
fields work as a blueprint's fields do: Moonglow keeps what you typed
when you leave the page, by the pointer or by a key. The journal's
fields work in the same way.

## Haks and custom talk tables

The haks listed in Custom Content are searched before the game's own
files, in their order, as the game does. Thus their tilesets, models,
2DA tables, and blueprints appear in the area viewer, in the palettes,
and in the editors. Haks are looked for in the user folder's `hak`
first, then in the game's `data/hk`. A change to the list takes effect
at once. A change is an addition, a removal, a new order, or an undo.

**While the game data is still in use.** The haks and the module itself
are layers of the game data. Moonglow changes these layers at these
times:

- when a module is opened or closed;
- after edits;
- before a build or a check;
- when the hak list or the custom talk table changes;
- on **Tools › Reload Resources**.

Something can still read the game data at that moment, for example an
area that is still being read, or a job that is running. Then Moonglow
waits a few seconds at most. If the game data is still in use after
that, Moonglow keeps the change. It makes the change as soon as the
game data is free. The log says what waits: "The game data is still in
use (read on another thread, or by a job): the module's haks and
resources will be updated once it is free". Until then, the Status Bar
says *Waiting for the game data to be free…*. When Moonglow makes the
change, the log says "The game data is free again: … updated". If you
close a module and open another one meanwhile, the new module gets its
own haks, in their order, and none of the last module's haks. Moonglow
then draws its areas again with them. A [project
command](#the-projects-commands) can be one that would close the haks
before it runs. Such a command leaves the haks open instead, and the
log says so.

**A language the game has no letters for.** A hak can have an
`encoding.2da`. This is a table that gives, for each of the 256 bytes of
the game's text, the Unicode character that the byte stands for. The
hak ships with fonts drawn to match the table. For example, a Turkish
module gives the bytes of "ð" and "þ" to "ğ" and "ş". Moonglow reads the
table as the game does. It shows and writes the module's text by the
table:

- Names, tags, descriptions, conversations, the journal, scripts, and
  the talk table show the table's letters.
- A letter that you type is saved as its byte.
- A letter that the table has no byte for becomes a "?". Where a field
  says so, the field refuses the letter instead.

The table must be in a hak on the list. The game does not read a table
that is kept in the module itself. Moonglow reads a module without a
table as it always did: as Windows-1252, and Polish text as
Windows-1250. The text of plugins follows the table too. The command
line also follows the table where you give it a module: `mg set`,
`apply`, `find`, `info`, `areas`, `replace`, `dialog-export`,
`dialog-import`, the name that `nwsync` publishes, and `gff` and `lsp`
with `--module`. For this, the command line needs the game installation
to find the hak. `mg gff` on a file of its own, without `--module`,
uses Windows-1252. The sources of a nasher project are written as its
`nasher.cfg` says (`--nwn-encoding`), as nasher's own tools write them.
The game also reads a table from the user folder's `override`, and
Moonglow does too. If a table has no row for a byte, the letter is the
one from the game's language (for a Polish game, Windows-1250).

**The hak list** (Custom Content) numbers the module's haks from the
top. If two haks have a resource of the same name, the game takes the
resource from the hak that is higher in the list.

A hak that is in none of the hak folders is marked **not found**. The
game will not load the module until the hak is there, or until you take
it off the list.

A module from before the list (1.69) names a single hak in its own
field, `Mod_Hak`. If the module has no list, Moonglow and `mg` use this
field, and the empty list says which hak it is. A hak that you add
starts the list. From then on, the list is read in place of the field, so
add the field's hak to the list too.

A hak's name is its file's name, byte for byte. The game opens the file
whose name has the bytes that the module uses for it. The game converts
nothing. A name with a letter outside ASCII (`ñ`) is one byte (0xF1)
when the module was written on Windows. It is two bytes (UTF-8) in a
file named on Linux. To the game, these are two different haks.
Moonglow and `mg` show the bytes of each name as Windows-1252, as the
game reads them. Thus a hak whose file was named `mg_ñhak` on Linux is
listed as `mg_Ã±hak`. Add hak… and Add Haks and Talk Table… write the
bytes of the file that you chose. Haks named in ASCII alone load the
same on every system.

The game also does not fold case. On Linux, `MG_PLAIN` is not
`mg_plain.hak`, and the module will not load. Moonglow marks such a row
**not found: the file is mg_plain.hak**. `mg haks`, Verify, and the log
say which file is there. To fix it, rename the file to the module's
name, or take the name off the list and add the file. The file system
of Windows takes a name in another case for the same file, and so does
the file system of macOS, as it usually is. There the game finds the
file, and Moonglow does not warn. But a module made there can still
fail to load on a Linux server, so name haks in lower case.

A hak or a talk table can be named with a folder separator, a colon, or
a control character (`../x`, `C:\haks\x`). Such a name names no file in
the hak or `tlk` folders. Moonglow and `mg` open nothing for it,
wherever such a path would lead. They say that it is not found, and
why.

- **Choose** a row with a click. Ctrl + click adds a row to the choice,
  or takes it out. Shift + click chooses the rows from the last one
  clicked to this one.
- **Move** what is chosen in one of these ways:
  - Drag a row (by its name or by the dots before it) to where the line
    shows.
  - Use the arrows under the list.
  - Use Alt + Up and Alt + Down.

  Rows chosen together move together. If the list is longer than its
  frame, a row dragged to the top or bottom edge scrolls the list. The
  nearer the row is to the edge, the faster the list scrolls.
- **Remove** takes the chosen rows off the list. Delete does this too.
- **The keys** work after a click in the list, with the pointer over
  it. Up and Down choose the row above or below. With Shift, they
  choose more rows. Home chooses the first row, and End the last.
- Each move or removal is one step to undo.
- **Add hak…** lists the haks in your hak folders that the module does
  not use. A click on a hak adds it at the bottom. You can also open the
  list with the keys: click its box, then press Down. Then Up and Down
  move along the list, and Enter adds the hak at that place. A list of
  more than 30 haks has a **Filter** field above it. Open the list with a click, and type: the field has the keys. Only the haks whose names hold every word that you
  typed stay, and case does not matter. In the field:
  - Enter adds the first of the haks that stay.
  - Down goes to the list itself. Letters that you type there still go
    to the field.
  - Escape clears the field. A second Escape closes the list.

**Add Haks and Talk Table…** (Custom Content) attaches downloaded
content in one step:

1. Choose the haks and a talk table, wherever they are. Or choose the
   archive that they were downloaded as: a `.zip`, `.7z`, or `.rar`
   (RAR 4 or 5). Moonglow takes the haks and the talk table from the
   archive, wherever they are in it. You do not have to unpack it
   first. You must unpack these archives first, and Moonglow says so:
   an archive with a password, and one volume of a set
   (`name.part1.rar`).
2. Put the haks in order, with the highest priority first.
3. Moonglow copies the haks into the user folder's `hak`, and the talk
   table into its `tlk`. Before it replaces different files of the same
   names, it asks. It lists the haks at the top of the module's list
   and names the talk table.

A window shows how far the copy is, by its bytes, and has **Cancel**.
If you cancel, nothing is copied, and the module is as it was. This is
because Moonglow writes each file beside its place, and moves the files
to their places only when all of them are written. Undo takes back the
module's changes. The copies stay. `mg attach` does the same from the
command line.

A custom talk table (`.tlk`) gives the strings numbered from 16,777,216
up. The game looks for the table in the module's haks first, then in
the module, then in the user folder's `tlk`. Moonglow also looks in the
game's `data/tlk`, where the premium campaigns keep their tables. The
table's feminine table, `<name>f.tlk`, is looked for in the same way.
If the game cannot find the table that the module names, the game will
not load the module. Verify reports this. Name the table without
`.tlk`, in lower case: on Linux, the file's name must match exactly.
The table's name is its file's bytes, as a hak's name is. Moonglow
shows and writes it in the same way.

### What the module uses of its haks

`mg haks MODULE --usage` says, hak by hak, which of the hak's resources
the module reaches and which nothing reaches. Use it to cut a release
(or a player's download) to what is used.

In Moonglow, **Check for Conflicts…** (Module Properties › Custom
Content) runs the Hak Pak Conflict Analysis as a job. It shows the
analysis as a tab of the Bottom Dock. The tab has these views:
**Conflicts (n)**, **Overrides (n)**, **All (n)**, and **Haks (n)**.
Its **What the Module Uses** button adds a view with the same report as
`--usage`. Moonglow works out this view as a job, on the module as it
is, unsaved changes too. **Copy Report** copies the whole report as
text. Click a column head to sort by that column. After a click in the
table, the arrow keys move the choice, and Ctrl+C copies the row.
**Close Report** closes the tab.

The report has one line for each hak, and one line for all of them:

```
tdod_p_n2e	129 of 4882 used (80.4 MB of 650.1 MB); 4753 unused, 0 shadowed, 0 not judged
```

With `--json`, the report gives every resource used, with the module
resource whose walk reached it first (`from`). It also gives the lists
of the resources that are unused, shadowed, and not judged.

The walk starts at every resource of the module. It follows what each
resource names, wherever that is in the load order (for example, a
hak's blueprint or the game's script). Then it follows what that names
in turn:

- **References**, as Verify follows them: scripts (the compiled script
  and its source), conversations, blueprints (also a placed object's
  blueprint), sounds, tilesets, areas, portraits (every size), and a
  script's `#include`s.
- **A script's strings**: a string that is the name of a script,
  blueprint, conversation, sound, music, 2DA, model, or texture reaches
  that resource. The walk does not read what the string is passed to.
  Thus a string that happens to spell a name counts. The walk reads the
  compiled script as well as its source. Thus a hak's script that comes
  without its source counts too.
- **What a script names by a number**:
  - a visual effect (`EffectVisualEffect`, `EffectBeam`): its models,
    its sounds, and its `progfx.2da` effects;
  - an area of effect (`EffectAreaOfEffect`): its scripts, models, and
    sounds in `vfx_persistent.2da`, and its visual effect;
  - a spell (`ActionCastSpellAtObject` and the other functions that cast
    one): its icon, impact script, visuals, and sounds;
  - an item property's spell (`ItemPropertyCastSpell`): its icon and
    its spell;
  - an item property's weapon glow (`ItemPropertyVisualEffect`): its
    model on every kind of weapon;
  - an appearance (`SetCreatureAppearanceType`): the creature's look.

  The walk reads the number from the compiled script. There, the
  compiler has put in the value of every constant (`VFX_IMP_HEALING_S`,
  or a `const` of an include). The walk cannot read a number that the
  script works out as it runs (a variable, a sum). It counts such a
  call instead. The report says how many calls the walk followed and
  how many it did not follow. With `--json`, the report names each
  script and function that it did not follow (`by_number`).
- **An area**:
  - its tileset (the `.set` and its palette);
  - of the tiles, those that the area places, each with its model,
    walkmesh, and map image;
  - the texture that a tile's replacement puts on its model
    (replacetexture.2da, where the model has a `replace_tex`);
  - the tileset's grass and environment map;
  - the models of the tileset's edge tiles, which the game draws past
    the area's edge. These are every model of `<tileset>_edge.2da`,
    whichever of them the area's edge takes;
  - the skybox's models, the loading screen, the ambient sounds, and
    the music (with its stingers).
- **An object, as the area view draws it**:
  - a placeable's or a door's model and sounds (placeableobjsnds.2da);
  - a creature's body (the head, the body parts, the wings, the tail,
    and what it wears), its portrait, and its sound set (the `.ssf` and
    its sounds);
  - a creature's footsteps and combat sounds (footstepsounds.2da,
    appearancesndset.2da, and the weaponsounds.2da sounds of its claws
    and of each weapon that strikes it);
  - an item's models and their inventory icons (for an armor, the
    layers of its parts, for a man and for a woman);
  - a weapon's hits, and the model of its **Visual Effect** property;
  - an armor's parts and cloaks for every gender, part-based race, and
    phenotype that has a model of them, because anyone can wear them.

  A part's model comes with the texture that the game draws on it. This
  texture is not always the one that its mesh names. It is the PLT of
  the part's own name: for example, `pme0_chest009.plt` on an elf's
  chest whose mesh names the human's texture, or on a head whose mesh
  names no texture. A cloak's model comes with its `cloakmodel.2da`
  texture. This is also true where the cloak lies in an area.
- **A model's own files**: walkmeshes, textures (the DDS or TGA that the
  game picks, and a PLT), materials and TXIs and what they name, its
  emitters' models, and the models of its supermodels. The textures of
  a supermodel are not followed, because the game does not draw the
  meshes of a supermodel.
- **The scripts that the game runs from its 2DAs**, as the module sees
  them (for example, a hak's `spells.2da` over the game's). These are a
  spell's impact script, the three scripts of an area of effect
  (`vfx_persistent.2da`), the scripts of states (`statescripts.2da`),
  and the scripts of traps, diseases, and poisons (the columns that
  [Unused](09-build-and-test.md#what-counts-as-used) reads). The walk
  reaches them from the table.
- **The 2DAs that the game reads by itself**: a hak's copy of a table
  that the game has (classes.2da, spells.2da…) is used. A table that a
  used 2DA names in a cell is used too (for example, a class's feat and
  skill tables, or an item property's subtypes).
- **What the game shows of a table's rows by itself**, with no script
  that names the row. Once the table is used, these are used:
  - every row's icon in feat.2da, masterfeats.2da, skills.2da,
    classes.2da, domains.2da, racialtypes.2da, effecticons.2da, and
    iprp_spells.2da;
  - in spells.2da, every spell's icon, its conjuring, casting, and
    projectile models, and their sounds.

  Thus the icons and visuals of a hak's new feats and spells are used
  with its `feat.2da` and `spells.2da`. This is not so for
  appearance.2da or placeables.2da: there, a row is used by the object
  that has it.
- **What players choose at character creation**, for the player races
  (racialtypes.2da's `PlayerRace`):
  - each gender;
  - the phenotypes that the creation screen offers
    (ruleset.2da's `CHARGEN_ENABLED_PHENOTYPES`: normal and large,
    unless a hak changes it);
  - every head;
  - the body parts that the screen offers: part 1 of each, and part 2 of
    the chest, biceps, forearms, and shins (its tattoos). Part 2 is the
    same for every race, and the walk reads it from no table. Each part
    comes with its texture, as above;
  - the portraits of those races;
  - the players' voice sets (soundset.2da's type 0).

Each hak resource is then one of these:

- **used**: the walk reached it, and this hak's copy is the one that
  the game loads;
- **shadowed**: a hak higher in the list, or the module, has it, so the
  game never loads this copy;
- **not judged**;
- **unused**.

Not judged are these resources:

- what the game reads by itself, other than its 2DAs: a 2DA of a hak's
  own that nothing names (a script or a server extension can read it),
  GUI, fonts, shaders that a material does not name, palettes, and NUI
  windows;
- a hak's replacements of the game's own resources other than 2DAs,
  which the game's own content can use.

The walk does not follow a number that a script works out as it runs
(above) at all. A hak's body parts past those that the creation screen
offers (a chest 3, a phenotype that the screen does not offer) are used
only where the module's creatures or items wear them. A body part that
a script gives (`SetCreatureBodyPart`) shows as unused. A script's
string that spells a name counts as a use of that name, whatever the
string is for. Thus a release cut keeps too much rather than too
little. The walk takes the game as a player has it: it leaves out the
user's `override` and `development` folders, and it finds the haks
where the game finds them. On The Domains of Dread's module and 143
haks (29.5 GB), the walk takes about 5 seconds.

### The talk table editor

**Tools › Talk Table** edits the module's talk table. The **Edit…**
button beside Custom TLK does the same. The editor's header holds these
commands, in this order:

- **Find** and **Go to**;
- **Add Line**, **Remove Last Line**, and **Save**;
- **Find References**;
- at its right, **Only lines with text**, **Export** (CSV and JSON),
  and **More**. More holds **Import CSV…**, **Import JSON…**, **Open
  File…**, **New File…**, and, where another table is shown,
  **Module's Table**;
- then **OK** and **Cancel**, or **Close** for a table that you only
  look at.

In a narrow editor, the commands first lose their words, then go into
More. Find and Go to go last.

The chosen line's fields are in the Right Dock's **String** panel. What
names the line is in its **References** panel. The table's own facts
are in its **Talk Table** panel. Where the editor floats, these panels
are in its window's right pane. In a window under 1400 points, the
three panels are in one tab bar.

- **The lines** are listed under a header row: StrRef, Text, the
  feminine text where there is a feminine table, and Sound. The lines
  are listed by the StrRef that the game knows them by (16777216 and
  up). Moonglow lays out only the lines in sight. Thus a table of a
  hundred thousand lines scrolls as one of ten lines does.
  **Find** finds lines by words or by StrRef. The StrRef is the table's
  own number: a custom table's numbers start at 16777216, and
  `dialog.tlk`'s numbers start at 0. In a long table, Find looks
  through the lines one part at a time. Meanwhile the window goes on,
  and the list shows the lines found so far. If you type meanwhile,
  Find starts again. **Go to** takes a StrRef or a line's number. When
  you press Enter, the list goes to that line, among all the others,
  and the line is chosen.
- **Choosing a line:** click anywhere on its row. From then on, the
  keys are the list's keys:
  - Up and Down (and Page Up, Page Down, Home, and End) choose a line.
  - Enter or a double-click goes to the line's text in String.
  - Escape leaves the list.

  The Status Bar names these keys, and says how many lines the table
  has.
- **String** shows the chosen line's **Text**, its **Sound**, and the
  sound's **Length (s)**. With a feminine table, it shows **Text
  (masculine)** and **Feminine** in place of Text. You type into each
  field, and Moonglow sets the value as you type. Each burst of typing
  is one step of Undo. A burst ends when you leave the field, choose
  another line, or use Undo or Redo. A text longer than its box scrolls
  in the box. The copy button in the panel's header copies the line's
  StrRef, to put in a 2DA or a script. What you type stays with its
  line. If you choose another line, add a line, or remove the last
  line, the field that you typed in goes with its own line.
- **References**: its **Find References to Line N** lists where the
  module names the chosen line. **Find References** in the header does
  the same, and so does a number typed in the field of the References
  tab. The list has these places:
  - the strings of the module's blueprints, areas, conversations, and
    journal;
  - a palette's category;
  - a soundset's entries;
  - the module's 2DA cells, in the columns known to hold a line;
  - a script's call with the number written in it
    (`GetStringByStrRef(16777300)`, `SpeakStringByStrRef`,
    `FloatingTextStrRefOnCreature`, the second argument of
    `SendMessageToPCByStrRef`, `SetTlkOverride`…). References does not
    follow a number kept in a variable or a constant.

  Each place is a link that opens it. The list also has the cells of
  the tables in the module's haks that name the line. References looks
  on a thread of its own. The window goes on meanwhile, and if you
  choose another line, the look stops.
- **Talk Table** says how many lines the table has, its language,
  whether it has a feminine table, and its file. A nasher project can
  keep the table in several languages. There, the language box chooses
  the language that you edit. You can change it only with no unsaved
  changes.
- **Add Line** adds one line at the end. **Remove Last Line** removes
  only the last line, because removing another line would renumber the
  lines after it.
- **Undo** and **Redo** are the Top Bar's commands (and Ctrl+Z and
  Ctrl+Y). They act on the table after you last worked in the editor or
  its panels, with the pointer over them, or with the list's keys. The
  table is a file of its own. Elsewhere, Undo is the module's Undo: see
  Undo and redo in [The main window](02-main-window.md#tabs-and-windows).
- **Export › Export CSV…** writes the lines to a file for a spreadsheet
  or a translator. For each line, the file has its StrRef, its text
  (and its feminine text), its sound, and its sound length. **More ›
  Import CSV…** reads such a file back. Each row sets the line of its
  StrRef. The line keeps what the file has no column for. Rows past the
  table's end add lines. Nothing changes unless Moonglow can read every
  row. One Undo takes back the import.
- **Export JSON…** and **Import JSON…** do the same with the JSON that
  neverwinter.nim's `nwn_tlk` writes and that a nasher repository keeps.
  The file has the table's language and the lines that have text or a
  sound. Each line has its `id` (the line's number in the table).
  Moonglow writes them as `nwn_tlk --pretty` writes them. (You edit a
  nasher project's own table where it is: see [nasher
  projects](#nasher-projects-version-control).) An import sets the lines
  that the file has and leaves the other lines. In this format, the
  feminine table is a file of its own, and the import does not touch
  it. A line's sound length is `soundLen`, as `nwn_tlk` has it. Moonglow
  also reads a file that names it `soundLength`. From a terminal, use
  `mg tlk-export` and `mg tlk-import`.
- **Only lines with text** leaves the empty lines out of the list. This
  is for a table with reserved ranges. The selected line stays
  selected. When you switch the option off again, the list is at that
  line, with the empty lines after it, ready to fill.
- **Open File…** edits a `.tlk` file anywhere. It also opens the file's
  feminine table, if a file with the same name and an `f` after it is
  beside it. **New File…** makes an empty file. Both work with or
  without an open module. **Module's Table** goes back to the table
  that the module names.
- **Saving**: **Save** saves the table. Saving the module saves it too.
  **OK** saves the table and closes the editor. **Cancel** closes the
  editor.

**Closing the tab** with lines that you changed in the editor and did
not save asks first, as a hak's tab or a 2DA's tab does: **Save**,
**Don't Save**, or **Cancel**. The question comes once, whichever way
the tab closes:

- its ×;
- Ctrl+W;
- the tab menu's Close, Close Others, and Close All;
- the floating window's close button;
- the header's Cancel or Close.

It also comes while `dialog.tlk` is shown over the table. Then the
question names the table behind it, and Save saves that table. For the
module's own table, the question says that **Save** puts its lines into
the module, and that the module's Save writes them. **Don't Save** takes
back the lines changed in the editor. The question does not ask about
lines typed only for the module's fields in other editors (for example,
a blueprint's name). These lines stay, and the module's Undo takes them
back. When you close the module, open another module, or quit, only the
module's own question is asked. That question counts the talk table's
lines.

With no talk table, the editor says so. The Talk Table panel's
**Module's Table** section then makes one:

1. Type its name in **New talk table**.
2. If you want a feminine table, check **With a feminine table**.
3. Click **Create**. Moonglow makes the table in the user folder's
   `tlk` and names it in Module Properties.

The table's name is 1 to 16 letters, digits, `_`, and `-`, kept in
lower case. This is true of every name that Moonglow makes for a
resource (a new tileset, a hak's file, a line's sound), here or from a
plugin. The game takes more (any 16 characters), but the name is also
a file's name, on every system.

A table kept in the module (a `.tlk` among its files) is edited there
and saved into the module. Its Save puts it into the module, and the
module's Save writes it. These tables are shown read-only: a table in a
hak, a table that the game ships (a premium campaign's, in
`data/tlk`), and a Workshop item's table. String says where the table
is. Change such a table where it is built. A nasher project's table
kept as JSON is edited in its file.

**The game's own `dialog.tlk`** opens read-only in the Talk Table tab.
To open it, use its row in the Resources panel (`dialog.tlk`, in the
layer `lang:en`, the language that the game data is read in), or
"dialog.tlk" in Quick Open. If the tab is already open, it comes forward
and shows `dialog.tlk`. The module's table waits behind it as you left
it: its unsaved lines, its Undo steps, its chosen line, and what you
typed. **Module's Table** in the header's More brings it back. If a
file opened with Open File… waits behind it with unsaved changes,
Module's Table brings that file back instead, as its tooltip says.
Every other way to the talk table shows the module's table: Tools ›
Talk Table, Module Properties' Edit… or New…, and a 2DA cell's Talk
Table.

While `dialog.tlk` is shown:

- Undo and Redo are the module's own, never the waiting table's.
- The module's Save (Ctrl+S) still writes the waiting table's unsaved
  lines.
- Closing the tab first asks about these lines, as above. The dot on
  the tab's title is the sign that there are some.
- A Find References look that is under way in the module's table
  continues. Its result is there when you go back.
- The Talk Table panel names the table shown.

That table is the table that the game data reads: the installation's
`lang/<language>/data/ dialog.tlk`. It is the masculine table, because
Moonglow shows a line by the masculine table, as Aurora does. It is not
a copy in the user folder or in `override`. Its lines are numbered by
their own StrRefs, from 0, as 2DAs and the game's files name them (line
18608 is StrRef 18608). Nothing changes it:

- Add Line, Remove Last Line, Save, and the imports are off.
- String's fields are read-only. You can select and copy their text.
- The end of the header has Close alone.
- The Status Bar says "112228 lines, read-only".

Find, Go to, Only lines with text, and the exports work as they do in
the module's table, by the table's own numbers. References looks
through the module and its haks, not through the game's own 2DAs, and
the panel says so. With the table in front, Undo is the module's Undo:
the table has no steps of its own. Moonglow makes one copy of its
112,228 lines when the table is shown. It shares that copy from then
on, and lets it go when the tab shows another table or closes. The tab
does not remember `dialog.tlk` across a restart, as it does not
remember a file opened with Open File…. A hak's own resource named
`dialog.tlk` is listed in the Resources panel beside it. It opens as
the hak's resources do, because the game reads its talk table only from
the installation. Where the module has no talk table of its own, its
Talk Table panel also holds Module's Table.

**Move to Talk Table** is in the String Edit window (the **…** beside a
name or a description). It adds the text to the talk table as a new
line. It puts the line's StrRef in the string in place of the text.
Moonglow adds the line when you click the window's **OK**. Cancel adds
nothing. This is for translations, and for text that a server sends
many times. The line is the next free line of the project's lines for
typed text (below). Without these lines, it is at the table's end. The
command is not offered for a string that also has text in another
language. This is because the game shows any text of a string's own
before its talk-table line, to every player. Remove the other
language's text first.

### Text typed into the talk table

Aurora writes the text that you type into a name or a description into
the file. A persistent world that is translated, or one that keeps its
text in one place, wants the text in the talk table instead. You can
turn this on with **Tools › Options › Language › Put text typed into
the talk table** (off by default), or with the project's `[talk] typed
= true` (below). Then the text that you type becomes a line of the
module's custom talk table, and the field names the line by its StrRef:

- **Which fields:** the names and descriptions on every Properties tab
  (blueprints, placed objects, areas, Module Properties, and the
  journal), a creature's random name, and a conversation line's text,
  typed in the editor or in Input Text. String Edit keeps every
  language's text as it is written. (Its **Move to Talk Table** moves
  one text.) The GFF editor, imports, pastes, wizards, and plugins also
  keep the text as it is written.
- **What it becomes:** a new line with the text, at the next free line
  of your lines (below). Where the module has a feminine table, the
  feminine table gets the same text, or the string's own feminine text.
  The field's StrRef is the line's StrRef (16777216 and up). The
  field's own text in the table's language goes, because the game reads
  the line. The log says which line. Several objects edited together
  take one line. Text that you type again later becomes a new line. A
  line keeps its text, so that an item that a player carries never
  starts to say something else. To change a line everywhere that it is
  named, use the talk table editor.
- **A text that the table already has:** Moonglow asks. The answers are
  **Use Line N** (the field names that line), **Add a Line**, or **Keep
  in the File** (Aurora's way, for this text). Tools › Options ›
  Language can set Use that line or Add a line without asking. The
  question stops the editor until you answer it. Escape keeps the text
  in the file. If a second such text is set meanwhile, Moonglow asks
  about it after the first.
- **Undo** takes back the field and its line together. Redo puts both
  back. If you changed a line in the talk table editor since, Undo
  leaves the line as it is. If the line of a Redo has had another text
  given to it since, Redo says so and does nothing. The talk table
  editor's Cancel drops its own changes, and keeps the lines typed for
  the module's fields.
- **Saving:** the table is saved with the module. If it cannot be saved
  (its file cannot be written), the module is not saved either, and the
  log says why: the module's fields would name lines that the table
  does not have.
- **Kept in the file**: in these cases, the text stays in the file, and
  the log has a note once:
  - the module has no custom talk table, or its table is a hak's;
  - a nasher project keeps the table in several languages (a line in
    one language would be empty in the others);
  - the text is typed in another language (Tools › Options › Language)
    than the table's;
  - the string also has text in another language, because the game
    shows any text of a string's own before its talk-table line, to
    every player (`engine_tlk`);
  - your lines are all used.

**A team's word:** `[talk] typed = true` in the project's file turns
the option on for everyone who opens the module, whatever their own
switch says. `typed = false` turns it off. Tools › Options › Language
shows the project's word, with its switch grayed for that module. It
keeps the builder's own switch for modules whose project does not say.
A builder cannot turn the option off for themselves where the project
turns it on. Thus a team's text is all in the talk table, as the team
asked. (Names that one builder wrote into the file would be the names
that a translation misses.)

**Your lines** belong to the project, in its [project
file](#the-project-file-moonglowtoml):

```toml
[talk]
typed = true                        # on for everyone (else each builder's Options)
lines = "100000-149999"             # the lines typed text takes (0 is StrRef 16777216)
map = "tlk/strings.strrefs.json"    # mg tlk-alloc's map: the lines it gives keys are never taken
[talk.builders]                     # each builder's own part, by their builder code
ab = "100000-109999"
cd = "110000-119999"
```

**Module Properties › Custom Content › Typed text lines** sets `lines`.
Moonglow writes it into the project's file, and keeps the rest of the
file as written. The field also says which builders have parts of their
own, and gives the next free line with how many lines are left. Without
`lines`, a line is added at the table's end. The next free line is the
first of your lines that is past the table's end or empty, and that
[`mg tlk-alloc`](11-command-line.md#strings-by-name)'s map does not
name. A builder with a part of their own takes lines only from that
part. A builder without a part takes lines from `lines`, past every
builder's part. Thus two builders of one project, each typing in their
own checkout, never give one line two texts. Also, `mg tlk-alloc`
passes over the project's lines for typed text.

**Verify** (`talk-range`) warns in these cases:

- a tenth of your lines is left (it is an error when none is left);
- the map's lines lie inside the range;
- two builders' parts share lines;
- the other builders have parts and you have none.

**Resources in haks**: if the module and a hak have the same resource,
the hak's resource wins in the game. Moonglow warns in the log when you
add such a resource, or a resource that replaces one of the game's own
(Tools › Options › General). The same warnings come however the
resource arrives: made in an editor, imported, copied from the palette,
or renamed. An import that brings many such resources names the first
few, and says how many more there are.

## The hak editor

**Tools › Haks** opens a hak with **New Hak**, with **Open Hak…** (a
`.hak` or an `.erf`), or with **Build Hak from Folder…**. Build Hak
from Folder makes a new hak from a folder's files, subfolders included.
You can then look it over and save it.

- **The header:**
  - **Add Files…** and **Add Folder…** (their icons, at the left);
  - **Remove (N)** (the selected resources);
  - **Extract…** and **Extract All…**;
  - **Find**, by name, or by type with a dot (`.mdl`). Ctrl+F with the
    pointer over the editor also goes to Find;
  - **Compile Models**, **Save**, and **Save As…**;
  - **More**: Update from Folder, **Link to Source…** and **Update
    Source** ([below](#a-haks-source)), **Rename…** of the one resource
    selected, and **Edit Table** of a selected 2DA;
  - at the header's end, **OK** and **Cancel**.

  Where the editor is narrow, the buttons first show their icons alone
  (their names are in their tooltips), then move into More. Find, Save,
  and Save As… go last.
- **The notice** under the header says what to know before you save:
  - that the hak is one of the game's own (Save As… keeps your changes
    in a copy);
  - resources that would start past 2 GiB, which the game cannot read.
- **The table** lists every resource with its type's icon, its name, its
  type ("Model", "Texture", "Table"…), its size, and, for files just
  added, the file that it comes from. A click on a column's head sorts
  by that column. Its arrow says which way. A second click sorts the
  other way. Size sorts the largest first.
  - Click to select. Ctrl+click adds to the selection. Shift+click
    selects from the one clicked last to this one.
  - Right-click for **View**, **Edit Table** (a 2DA), **Open in
    Moonglow Viewer** (a model, a walkmesh, a texture, or a blueprint,
    as the hak has it now: see [Open in Moonglow
    Viewer](02-main-window.md#open-in-moonglow-viewer)), **Rename…**,
    **Extract…**, and **Remove**. If the row is selected, **Extract…**
    and **Remove** apply to all the selected rows. If it is not
    selected, they apply to that row only.
  - The table gets the keys when you click it, reach it with F6, or
    press Down from **Find** (which chooses its first row). Then Up,
    Down, Page Up, Page Down, Home, and End choose a resource, and Enter
    views it. The table is outlined while it has the keys.
  - The selection stays with its resources through a sort, a Find, an
    addition, and a removal.

  The Status Bar shows the hak's count and size, and how many resources
  are selected. With the pointer over the editor, it also shows the
  editor's clicks.
- **Preview** (the Right Dock) shows the chosen resource. This is the
  resource clicked (or Ctrl+clicked) last, if it is selected. Otherwise
  it is the start of a Shift+click run. Otherwise it is the first of the
  selected resources by name. The Preview shows:
  - a picture (a TGA or DDS; a PLT in the first color of each layer),
    with its size. Moonglow reads a large picture while the window goes
    on, and shows "Reading the picture…" meanwhile;
  - a sound, with **Play** and **Stop**. A `.bmu` that holds a WAVE is
    marked as one that the game does not play. The sound stops when you
    choose another resource, when another Play starts anywhere, or when
    the Preview is no longer shown: closed, folded, another tab or
    module in front, or the hak closed;
  - a 2DA's rows and columns, as the resource browser shows them;
  - a GFF's fields;
  - a text file's text;
  - else, the resource's first bytes.

  The Preview shows pictures and sounds with the viewers that the
  read-only tab uses for them. A model is drawn in 3D, paused until you click its **Play**. Its facts
  are under it: compiled or text, size, nodes, faces, vertices,
  textures, animations, and supermodel. Where the game reads this hak's
  copy (the hak is one of the module's haks, saved as it is), Moonglow
  draws the model as the game reads it. Then the header's **Open the
  Model in a Tab** shows the model in a tab of its own. Otherwise (a hak
  that the module does not list, or a hak changed and not saved),
  Moonglow draws the model from the hak as it is now. It takes the
  model's supermodels and textures from the hak first, then from the
  module's haks, the module, and the game. A model that cannot be read
  shows as its text, or says why. The header's **Close the Preview**
  puts the resource away until you choose another one. **View** or a
  double-click shows it again, and the Right Dock unfolds on the
  Preview.
- **Details** is under the Preview. In a window under 1400 points wide,
  it is in one tab bar with the Preview. Details shows:
  - the hak's **File**;
  - its **Contents** ("2706 resources, 183.8 MB");
  - what it was **Built from**, with **Update from Folder**;
  - its **Description**, the hak's own note for people. The game does
    not show it. Moonglow sets it when you leave the field, save, close
    the hak, or bring another hak to the front. Setting it is one step
    to undo. While it is typed and not yet set, Undo sets it and takes
    it back, and there is nothing to redo.
- **The Outliner** (the Left Dock, also with no module open) lists the
  hak's types with how many of each, the most first. Types with the
  same count are in the order of the type's number. A click on a type
  finds it: Find gets `.mdl`, for example, the table lists that type
  alone, and the type's row is marked. A second click on it puts back
  what Find held before. This is also true after you choose another
  type first. If you type over Find meanwhile, Find is yours, and
  nothing is put back over it. The Outliner's keys are Up, Down, Page
  Up, Page Down, Home, and End, Enter to find the type, and letters to
  go to a type by its extension.
- **Compile Models** compiles the hak's models that are kept as text
  (ASCII). It compiles each model against its supermodel from this hak,
  from the open module's haks, or from the game. It is one step to
  undo. A hak of many models takes a while. The window shows how far it
  is, and Cancel leaves the hak as it was. A model stays as text, and
  the log says why, if it does not compile, if it has errors that Verify
  Module would name, or if its supermodel is not found. (`mg pack
  --compile-models` does the same for a folder.) The game also reads
  models as text. Compiling makes them smaller and quicker to load.
- **Update from Folder** (in More, and in Details): a hak built with
  Build Hak from Folder remembers the folder. Once the hak is saved, it
  remembers the folder from one session to the next. Update from Folder
  takes the folder's files again in place of the hak's, as the files
  are now. This is one step to undo. If the hak has a resource that the
  folder has no file of (a file added by hand, or from another folder),
  Moonglow takes it out, and the log names it. **Undo** puts it back.
- **Adding:** **Add Files…** and **Add Folder…** add files. If the hak
  already has some of them, the editor asks first, and lists them, as
  Aurora's hak editor does. The answers are **Replace** them, **Skip
  Those** and add the rest, or **Cancel**. A file that the game could
  not read by its name is left out, and the log says why. This is a
  name over 16 characters (other hak tools silently cut it short), or a
  type that the game does not know. Hidden files, `Thumbs.db`, and
  `desktop.ini` are skipped.
- **Extracting:** **Extract…** and **Extract All…** write resources as
  files into a folder. If the folder already has some of the files (for
  example, the folder that the hak was built from, with its files edited
  since), the editor asks first, and lists them. The answers are
  **Replace** them, **Skip Those** and write the rest, or **Cancel**.
  While the files are written, a window shows how far it is, with
  **Cancel**. The files written by then stay.
- **Undo** and **Redo** are the Top Bar's commands (and their keys).
  They act on the hak's steps, not the module's, when the pointer is
  over the editor, its Preview, Details, or the Outliner, or when the
  table holds the keys.
- **Saving:** **Save** writes the hak beside the old one, one resource
  at a time. Then it moves the new hak over the old one. Thus a hak of
  gigabytes does not have to fit in memory, and a failed save leaves
  the old hak whole.
  - The hak editor's Save and Save As… show how far the save is, with
    **Cancel**. Cancel leaves the old hak as it was. The editor's
    **OK**, and the **Save** of the question that a closed tab asks, do
    the same. They close the tab once the hak is written.
  - A hak that could not be written stays open and says why, under the
    editor and in the question. Causes are a file added that has gone
    from the disk since, or a folder that cannot be written to. The
    editor's **OK** then asks the question: **Save** again once the
    cause is put right, **Don't Save**, or **Cancel**. If you undo the
    addition, or **Remove** what was added, the hak also says no more
    about it.
  - Closing Moonglow's window, File › Exit, and File › Close ask about
    each changed hak by its name, and then go on.
  - The hak editor itself reads all of a hak past 2 GiB. To split such a
    hak in two, extract the resources past the mark, or remove the
    others and use **Save As…**.
  - Saving the module saves the open haks too (Ctrl+S is the module's
    Save). Moonglow writes the module at once, and then each changed
    hak, in turn, with the same window and **Cancel**.
  - What the save was for waits for the haks. Test Module (and a
    project's pack), File › Exit, File › Close, or opening another
    module go on once the haks are written. The plugins hear of the save
    then.
  - A hak that could not be written, or whose save was canceled, stops
    the save there. Its question is asked, and says why where the save
    failed. **Don't Save** goes on.

### A hak's source

A team can keep a hak's files in a nasher project, as it keeps the
module's files. Then the hak editor's **Save** updates that source too,
as the module's Save updates the module's source. (GitHub issue 60.)

The link is in the project file, `[haks]`, so the whole team has it.
The hak editor uses it when the hak is open together with the module
whose project file has the link.

- **Link to Source…** (in More) asks for the source folder. The folder
  must be inside the module's project, and its `nasher.cfg` must have a
  target whose file is the hak's file name (`cep_custom.hak`). Only a
  `.hak` can have a link. A module kept in one file (`.mod`) cannot
  keep links, because `[haks]` belongs to a module folder or a nasher
  project. Moonglow
  writes the link into the project file, and keeps the rest of the file
  as written. To give another target, write `target` into the link
  yourself.
- **Save** writes the hak as before. The game, Test Module, and the
  other tools read the hak. Then Moonglow updates the source with what
  the save changed. It writes the files of the resources that you added
  or changed, and removes the files of the resources that you took out.
  New files go where the target's rules put them.
- Moonglow compares the hak with the hak as you opened it, or as you
  last saved it. It takes only what changed since then. A file changed
  in the source since then (a pull, an edit by hand) stays as it is. If
  a resource changed in the editor and also in the source, the editor's
  version goes into the source.
- Moonglow reads only the resources that changed, not the whole hak.
  It reads them into memory, so after Update from Folder or a large
  addition this can be much data. It also reads every file of the
  source project, to compare them. The save's window says when it
  updates the source. A save that changed no resource (only the
  description) does not read the source.
- The log says how many files were written and removed.
- If the source cannot be updated (for example, its `nasher.cfg` has
  no target for the hak), the hak stays saved. The log says why, and the
  notice under the header says that the source was not updated.
  **Update Source** (in More) tries again. The next Save also takes
  what the failed update did not. **OK** does not close the tab then.
  If you close the hak, what the source did not take is lost: use
  `mg update-project` with `--base`, or update the source by hand.
- If Moonglow cannot read back what the save changed (for example,
  another program changed the hak's file on disk), the hak stays saved
  and the source takes nothing. The log and the notice say so. Then
  **Update Source** unpacks the whole hak, as saved, into the source:
  the source gets each resource of the hak, and Moonglow removes the
  source's files of resources that are not in the hak. Files that the
  source changed after the last save are replaced. The notice stays
  until this unpack succeeds.
- Undo does not take a source update back. Use your version control.
- A hak that has no link saves as before.

[`mg update-project`](11-command-line.md) follows the same link from
the command line.
  - If you ask for a second save while a hak is written, Moonglow
    refuses it, and the log says why.
- **Reloading:** when you save a hak that the module uses, Moonglow
  reads it again.
- **The game's own haks** (in its `data/hk`) are not written. This is
  also true when you open them through a folder that is a link into the
  game's folder. **Save As…** keeps your changes in a copy.
- **In a window of its own**, the hak brings its Preview and Details at
  the window's right, and its types at the window's left. Where the
  window is narrow, the types fold to a strip.

Closing a hak with unsaved changes asks first: **Save**, **Don't
Save**, or **Cancel**.
## The 2DA editor

You edit a 2DA where it lives. Moonglow never changes the game's own
tables:

- **A table of one of the module's haks:** open the table in the
  resource browser (the Left Dock's Resources tab, or Tools › Resource
  Browser; type its name in the Name field). Then choose **Edit… › The
  Table of *name*.hak**. The hak opens in the hak editor, and its table
  opens in the 2DA editor. (If the hak is already open in the hak
  editor, you can also right-click the `.2da` there and choose **Edit
  Table**.) Save puts the table into the hak. This is a step of the
  hak's own Undo. The hak's own **Save** writes the file. **Tools ›
  Reload Resources** then shows the change to the module. The game's
  own haks are not offered.
- **The module's table, or a copy of any table that the game reads:**
  **Edit…** in the resource browser also offers the module's own table
  as it is. It also offers a copy: in the module, in a hak that is open
  in the hak editor, or in a file. A copy is not there until you save
  it.
- **A project's or a folder's tables, and a file anywhere:** **Tools ›
  2DA File…** lists the module's own 2DAs and every `.2da` file of its
  nasher project or module folder, whatever folder each file is in.
  This includes a hak's sources kept in the repository. The list has a
  name field to find them by. Enter opens the first table listed.
  **Browse…** there takes a file anywhere else (for example, in an
  `override` or `development` folder). With no module open, Moonglow
  asks for the file at once.

The tab of a table that you edit in a hak names the hak, as the tab of
a read-only copy names its layer: `appearance.2da from hak:myhak`. For a
hak that you did not save yet, the tab says `from New hak`. The tooltip
of the tab says the hak's file: `appearance.2da in the hak myhak.hak`.
Thus you can tell apart two tables of one name that you edit in two
haks. If two haks that you edit tables in have one file name (for
example, `x.hak` in two folders), the tooltip also says the folder of
the hak. For a hak that you did not save yet, it says `not saved yet`.
The tab of a table of the module, or of a file, shows the name of the
table alone.

The table is a grid. As it scrolls, the column names stay at the top,
and the rows' numbers stay at the left. Over the grid is the editor's
header:

- at the left, **Save**, **Add Row** with its count beside it, **Empty
  Row**, **Delete Row**, and **Add Column…**, as icons;
- then **Find** and **Go to**, and, where there are some, **N cells are
  wrong**;
- at the right, **Values as names** (where a description names values)
  and **Strings as text**, as icon toggles;
- then **More**, which holds **Save As File…**, **Take Rows…**,
  **Compact**, **Show Hidden Columns**, and **Reset All Widths**;
- **OK** and **Cancel**, at its right end.

In a narrow window, the header's buttons first lose their words, then
go into More. Find, Go to, and Save go last of all. OK and Cancel never
do.

The selected cell is in the Right Dock's **Cell** panel. The row's
users are in its **References** panel, under Cell. In a window under
1400 points wide, the two panels are in one tab bar. The table's
columns are in the **Outliner**, under the Left Dock's tabs. With no
module open, the Left Dock holds the Outliner alone, and its fold
button is at the end of the Outliner's header. A table can open in a
window of its own (Open editors: As Floating Windows). Such a table
keeps these panels in its window. Cell and References are at its
right. The columns are at its left, where the window has the room
beside the grid. Otherwise, the columns fold to a strip at the grid's
left, and the strip's icon unfolds them over the grid.

The Status Bar says these things:

- how many cells are selected, where more than one is selected;
- the table's rows and columns;
- where the table is kept (in the module, in a hak, in a file);
- the grid's keys while the grid has them: **Enter** Type, **Shift +
  Click** Select to, **Delete** Empty, **Ctrl + C** Copy, **Ctrl + V**
  Paste, **Tab** Next column, **F5** Bookmark, **Esc** Leave grid.

The grid has its keys while its table is the editor in front of the
window, the one that you pressed last. A press in another editor (in
the main window, or in a floating editor's window), in a dock's panel,
or in a dialog takes the keys away. A click on a cell gives them back.
The cell with the keys is filled in the accent color and ringed. Cells
chosen with it are tinted. The column's name over it is in the accent
color. The row of that cell is banded across the grid, in a shade of its
own between hairlines, and its number at the left is brighter. While
several cells are chosen, the band stays on the row of the cell with the
keys.

- **A click** selects a cell. A double-click, Enter, or F2 starts to
  type into it. A letter or a digit that you type starts to type in the
  cell's place, as in a spreadsheet. While you type, Enter keeps what
  you typed and goes to the row below. Escape leaves the cell as it
  was. Delete empties the cell (`****`). The arrow keys, Tab, Page Up,
  Page Down, Home, and End move from cell to cell.
- **Several cells** are selected as a rectangle. Select them in one of
  these ways:
  - Shift and the arrow keys;
  - Shift and a click;
  - a drag over the cells. If you drag past the grid's edge, the grid
    scrolls on in that direction.

  Delete empties all of them in one step.
- **Ctrl+C** copies what is selected. **Ctrl+X** copies it and also
  empties it. **Ctrl+V** pastes cells from the selection's first cell
  on. The text has a line for each row and tabs between cells, as a
  spreadsheet copies them. Thus rows go from one table to another (or
  to and from a spreadsheet). Where the paste runs past the table's end,
  rows are added at the end. Where the table has fewer columns than what
  you paste, Moonglow takes the first columns that fit. While **Find**
  narrows the rows, a paste goes into the rows shown, one line for each
  row, from the cursor's row on. What was cut from these rows goes back
  into them, and the rows between them are left alone. A paste with more
  lines than there are rows shown from there is not pasted, and says so.
  Clear Find first.
- **Add Row** puts an empty row at the end, or as many rows as the
  number beside it says, in one step. The count is for padding,
  up to the row where your own rows begin. No row is put between other
  rows.
- **Empty Row** empties the selected row. The row stays, and the rows
  after it keep their numbers. **Delete Row** takes the row away. Every
  row after it then has a number one lower. Other tables, blueprints,
  areas, and scripts know a row by its number, and Moonglow changes
  nothing to follow the change. Thus delete a row that other rows come
  after only in a table whose rows nothing names yet. **Find References
  to Row** shows the tables, blueprints, areas, and scripts that name
  the row. Otherwise, empty the row.
- **A column's width**: drag the edge at the right of its name to set
  it. Over that edge, the pointer turns into a double arrow. A
  double-click there makes the column as wide as its widest cell of
  every row, not only of the rows that a Find shows, as a spreadsheet
  does. Moonglow keeps widths between runs, for the table where it is:
  - the module's `appearance.2da` by its name. The game's own table,
    read in the resource browser, shows the columns as wide;
  - a hak's table by the hak and its name;
  - a file's table by its folder.

  Thus two haks' `custom.2da` keep widths of their own. A table with no
  widths of its own takes the widths of its name. **Reset Width** and
  **Reset All Widths**, on a column's right-click menu, put one column
  or every column back to the width that it began with. The resource
  browser's **From** column (the layer that a row comes from) is
  widened as the others are.
- **Hide Column**, on the same menu, takes a column out of sight while
  the table is open. Its cells are kept and saved, and the arrow keys
  pass over it. The column's **eye** in the Outliner does the same, and
  also shows the column again. **Show Hidden Columns** brings every
  hidden column back. It is in the header's More, and says how many
  there are: "Show Hidden Columns (2)". The eye on the Outliner's header
  does the same.
- **Add Column…** adds one column at the end. To move a column, drag
  its name onto another column's name (a line shows where it will go).
  Or use **Move Left** and **Move Right** in the menu that a right-click
  on its name opens. Its cells go with it. The same menu renames the
  column, or removes it with its cells. Undo puts it back where it was.
- **Undo** and **Redo** are the Top Bar's and Edit's commands, with
  their keys (Ctrl+Z, Ctrl+Y, Ctrl+Shift+Z, or those set in Tools ›
  Options › Keyboard). They undo and redo the table's steps in these cases:
  with the pointer over the editor or its Cell and References panels;
  or with the keys in its grid, in its Cell panel, or in its columns in
  the Outliner (after a click there). A step is a paste, a typed cell,
  or a value set in the Cell panel, not the module's last change. The
  editor has no Undo and Redo of its own.
- **Find** narrows the rows to those with the text in any cell. Ctrl+F
  with the pointer over the table goes to Find. Escape clears it. **Go
  to** takes a row's number. Enter goes there.
- **Bookmarks** mark rows to come back to.
  - A click on a row's number at the left, or **F5** in the grid,
    bookmarks the row, or takes its bookmark off.
  - A bookmarked row has the bookmark mark before its number, in the
    accent color, as in the script editor's margin.
  - With the keys in the grid, **Ctrl+F2** goes to the next bookmarked
    row, and **Ctrl+Shift+F2** to the one before. They go round from
    the last to the first. A Find that hides the row is cleared. Tools ›
    Options › Keyboard sets other keys, under 2DA Editor.
  - A bookmark stays on its row, not on its number. These carry it
    along: a row deleted above it, a row deleted and put back by Undo,
    rows added and taken back, and Redo. If you delete a bookmarked row,
    its bookmark goes with it, until Undo brings both back.
  - Moonglow keeps bookmarks while it runs, for each table. A table
    closed and opened again still has them. Bookmarks are never saved:
    the next run begins with none.
  - A table read in the resource browser, which cannot be changed, is
    bookmarked in the same way, with the same keys. But it has no list
    of bookmarks.
- **The Outliner** lists the table's bookmarks over its columns, in a
  group of their own: **Bookmarks** and how many there are. Where there
  are none, the group is a quiet row with 0. Each row has the row's
  number and its label, and a click goes to that row. Its keys are the
  columns' keys (after a click there):
  - Up and Down go from row to row, and on to the columns. Up from the
    first column comes back to the bookmarks.
  - Right and Left open and close the group.
  - Enter goes to the row.
  - Home goes to the group's row, and End to the last column.
- **The Outliner** lists the columns in their order. Each column has its
  kind's icon and words ("any of 7 flags", "a talk-table string's
  number") and its eye. A click on a column goes to its cell in the
  selected row, and gives the list the keys:
  - Up, Down, Page Up, Page Down, Home, and End move along the columns.
  - Enter goes to a column.
  - Letters that you type go to a column by its name.
  - Escape gives the keys back.
  - F6 stops there.

  The seam over the Outliner is kept apart from the seam beside an area
  or a conversation.

**Cells are checked as you type**, as Verify Module checks a hak's
tables. These cells are outlined in red:

- a cell that names a row of another table that is not there or is
  blank (a feat's required feat, a spell's feat, a package's class, a
  class's requirement by its kind, and the like);
- a cell that names a table that is not there (a class's feat list;
  with the game's data);
- a cell that names a talk-table string that is not there.

Such a cell says why under the pointer. A cell that has the value that
the game's own copy has is not outlined, even if it is wrong there too:
it is the game's. For example, seven appearances name footstep 30 of 18.
The count in the header goes to each wrong cell in turn.

**The Cell panel** shows the selected cell by what its column holds.
Where several cells are selected, it shows the cell with the keys,
filled and ringed, as the board draws it. Delete, Ctrl+C, and Ctrl+V in
the grid act on all of the selected cells.

Its **Value** is the cell's text, which you type in. Enter, Tab, or a
click elsewhere sets it, as one step. Escape lets it go. What you typed
is kept with its cell. Thus, if a row above it is taken away (by an
Undo, or by a change made elsewhere), what you typed goes to the cell's
new place. If the cell itself is gone, Moonglow lets go of what you
typed. It never puts it in the cell that took its number.

If you typed a name where a list requires its value, the Cell panel
can offer the correction. For example, if the name `Cone` stands for
`1`, click **Set to 1**. One Undo puts `Cone` back. For flags, you can
give several names together, such as `Red | Blue`. Each must name a
nonzero flag. Moonglow looks for the spelling you used first. If it
cannot find it, it ignores the case of the letters A to Z and offers a
correction only if the matches agree. It leaves numbers, unknown names,
and missing references for you to correct.

The panel also shows the column's name, its kind in words, and its
choosers:

- A list's values and a flags column's flags are one list of rows, each
  with its value. The list is in a frame a few rows high that scrolls,
  so a list of hundreds of values keeps the panel short. Tab stops on
  the list once. Then Up, Down, Page Up, Page Down, Home, and End move
  along it. Letters that you type go to a value by its name. Space or
  Enter (or a click) chooses a value or checks a flag.
- A talk-table string is shown as its text. **Strings as text** shows
  strings in this way in the grid too.
- A row of another table is shown as that row's name, with a list to
  choose another row from.
- A model (an appearance's `RACE`, a placeable's `ModelName`, a door's
  model) is shown as whether the game has it and which layer it is read
  from. Or the panel says that there is no model of that name in the
  game, its haks, or the module. **Choose Model…** lists the models
  that the game reads, found by a part of the name. A model that you
  click goes in the cell. (Moonglow checks the model for the chosen
  cell, not for every row, because the game's own tables name models
  that it never shipped.)
- A talk-table string's cell has **Choose String…**. It lists the
  strings of the module's talk table and of the game's `dialog.tlk`,
  found by a part of their text, with the module's strings first. A
  string that you click goes in the cell. The cell also has **New
  Line…**. It puts in the cell the number (16777216 and on) of a new
  line of the module's own talk table, which holds the text that you
  typed. The line is added when the table is saved (its OK, or the
  module's Save), if a cell still names it. Cancel with Don't Save adds
  no line. Until then, the cell shows the line by its text. Once the
  talk table has the line, it saves it with its own Save or with the
  module's Save.

**Find References to Row** lists these places:

- the cells, in every table that the game reads, of the columns known
  to name a row of this table;
- the module's own places that name the row:
  - the fields of its blueprints, areas, and placed objects that hold a
    row of the table: a creature's appearance, classes, feats, spells,
    and skills; an item's base item, and its properties' subtypes and
    values; a placeable's or a door's appearance; an area's music and
    load screen;
  - its scripts' lines that name the row. A line can name it by a
    constant of `nwscript` that stands for the row (`SPELL_FIREBALL`
    for row 58 of `spells.2da`, `FEAT_`, `CLASS_TYPE_`,
    `APPEARANCE_TYPE_`, `VFX_`…). Or it can name it by `Get2DAString`
    of the table at the row (its number written, or a constant).

A click on one of the module's places goes there. These are the places
that would be left pointing at nothing if the row were emptied. A
script that works out a row as it runs is not found. The list is in
the **References** panel, and the panel's header names the row. It
looks on a thread of its own. Meanwhile it says **Looking through the
game's tables and the module…**, and the window goes on. It stops if
another row is chosen or the table changes. It lists **In the game's
tables** and **In the module**, each with its count, or it says that
nothing names the row.

**Take Rows…** is for a table that hides another copy of itself (for
example, your hak's `appearance.2da` over another hak's, or over the
game's). It lists the rows that the other copy has and yours lacks, and
the rows that it has differently. The other copy can have a copy below
it. Against such a copy, Take Rows tells the rows that only the other
copy changed apart from the rows that you both changed.

- Check rows one by one. Or check all rows of a kind with the **New**
  box (the rows that yours lacks) and the **Differ** box (the rows that
  it has differently).
- **Clear Selections** unchecks them all.
- A row that you both changed has **Cells…**. Under the list, it shows
  each cell that differs, with whose change it is: **changed there**,
  **changed here**, or **changed in both**. Check the cells to take
  from the other copy. The rest stay as yours has them.
- **Take** brings in each checked row whole, and each cell checked
  alone, as one step.

Saving lays out the table as its file was:

- Columns are in line, as wide as in the file, and wider where a cell
  needs it. Or, with **Compact** checked, there is one space between
  cells. A compact file is smaller, and the game has less to pass over
  as it reads it. Columns in line are easier to read and to copy from.
- Its rows' labels are as the file has them. The game passes over
  them: a builder's `Sword` stays `Sword`. A row that you add is
  numbered.
- There are tabs between cells where the file had tabs.
- The file keeps its line ends.

The Compact box begins as the file was: one space or one tab between
its cells is compact. Checking the box is a change to save, and the
table is then laid out anew. A row of empty cells at the end is a row,
as the game counts it, and Moonglow writes it. Blank lines after the
last row are not rows. `mg 2da-diff -o` and its edit file also write a
table in this way, as table A (or B, for an update) is laid out.

**A table changed where it was read from** while it is open is read
again, as it is now, if nothing in the editor is unsaved. Such a change
can be the module's Undo that takes back its save, the hak's table
replaced, or the file changed by another program. If something is
unsaved, the editor says so over the table, and Save writes the
editor's table over the other one.

At the header's right end are **OK** and **Cancel**. OK saves the table
and closes its tab. Cancel closes it without saving (also what was set
in its Cell panel). If there are unsaved changes, Cancel asks first
(**Save**, **Don't Save**, or **Cancel**), as the tab's close button
does. A table's changes are its own, and the module's Undo does not
bring them back.

### A table's description

A table of your own (a spawn table, a treasure table, a table that an
AI reads) can say what its columns hold, in a text file beside it:
`loot.2da.toml` beside `loot.2da`. The table stays what it is: a cell
keeps its value. The description gives the value its name, a list to
choose it from, and a check.

![A described table: values by name, cells that are wrong, a flags cell checked](../images/2da-table-described.png)

```toml
rows = "spells"                 # each row says more of the same row of spells.2da

[columns.Level]
kind = "int"                    # a whole number
min = -1
max = 10
note = "The spell's level"      # shown with the column

[columns.DamageType]
kind = "flags"                  # several values at once: bits of the cell
constants = "nwscript"          # the constants of this script...
prefix = "DAMAGE_TYPE_"         # ...whose names begin so

[columns.Shape]
kind = "list"                   # one of these values
values = { Sphere = 0, Wall = 1, Cone = "0x03" }
other = true                    # or a value typed by hand

[columns.ClassRequired]
kind = "row"                    # a row's number
table = "classes"

[columns.Name]
kind = "strref"                 # a talk-table string's number

[columns.Script]
kind = "script"                 # a script's name, one ExecuteScript runs

[[rules]]                       # a cell that must be filled...
when = { column = "Effect", is = "CURE" }
require = "Cures"               # ...where another says so
```

| Kind | The cell holds | Wrong when |
| --- | --- | --- |
| `text` (or no kind) | anything | never |
| `int`, with `min` and `max` if you want them | a whole number, in decimal or with `0x` | it is not a whole number, or it is out of the range |
| `float`, the same | a number with a fraction | it is not a number, or it is out of the range |
| `list` | one of the values | it is none of the values (unless `other = true`) |
| `flags` | any of the values together, each value a bit | a bit that no value has is set, or it is not a number |
| `row`, with `table` | a row's number in that table | the table has no such row |
| `strref` | a talk-table string's number | there is no such string |
| `script` | a script's name. A script reads the cell (`Get2DAString`) and runs it, so [Unused](09-build-and-test.md#what-counts-as-used) counts the scripts that the module's table names as used | it cannot be the name of a resource |

- **A list's values** are written `values = { NAME = 1, OTHER = 2 }`. A
  value written in the table's own way goes in quotes: `"0x0010"`. Or
  the values are read from a script: `constants` names the script, and
  `prefix` gives what the names begin with.
  - You can use both. A value you write takes precedence over a script
    constant of the same name.
  - Moonglow sorts each run of whole numbers by value. Text and
    fractions keep their places between runs.
  - The script is one of your project's scripts (in any folder of the
    project) or one of the game's.
  - Moonglow reads its constants when the table is opened, so the list
    is never behind the script.
  - Moonglow also reads the scripts that it includes (`#include`).
    Their constants are listed with the script's own.
  - Moonglow works out a constant made of other constants, of its
    script or of a script that it includes (`A | B`, `1 << 3`).
  - It leaves out a global that a function gives as the script runs
    (`int X = GetX();`; no `const` can be such a global, because the
    compiler refuses it), and says so.
  - You can give both written values and a script. The written values
    come first.
  - A cell with several flags shows each flag by its name. It does not
    also show one name for all of them together.
- **`rows`** says that the table's rows are another table's rows, row
  for row (for example, the AI's facts about each spell beside
  `spells.2da`). The other table's row is shown with the cell. A row
  past the other table's last row is wrong.
- **A rule** wants one cell filled where another cell holds a value
  (the value's name or the value itself).
- A table that the description names is your project's own table, if
  the project has one of that name. Moonglow reads it as it is open in
  the 2DA editor, if it is open, or else as its file has it. Otherwise
  it is the game's table. The project is the folder above the table
  that has a `nasher.cfg` or a `.git`. If there is none, it is the
  table's own folder. The editor reads the project's folders on a
  thread of its own when it reads the description. It says so over the
  table, and goes on meanwhile, because a repository can have a hundred
  thousand files.
- **`tables`** makes one description a family's description. For
  example, `tables = ["loot_*"]` in a description file of the folder
  (`loot.2da.toml`, or any `*.2da.toml`) describes every table there
  whose name matches, and that has no description of its own. `*`
  matches any run of letters, and `?` matches one letter. Of two
  families, the one that names the table more closely is used
  (`loot_gold*` before `loot_*`).
- **The game's own tables**: Moonglow comes with descriptions of
  `spells.2da` and `baseitems.2da`, from nwn.wiki's pages on them.
  - The `spells.2da` description has its schools, ranges, metamagic and
    target types, the talent categories, the rows that its master and
    sub-radial spells name, and more.
  - The `baseitems.2da` description has the slots that an item is worn
    in, its model type, how it is wielded, its damage type and size,
    the store panel, the feats that it needs, and more.

  A copy of such a table with no description of yours (one that you
  edit in the module, a hak, or a file) is held to the description, and
  its lists and flags are shown by name. A cell that has the value that
  the game's own copy has is the game's, and it is not said to be
  wrong.

In the 2DA editor, a described table says so under its buttons. Also:

- Cells that are wrong by the description are marked like the other
  wrong cells, and counted on the button that goes to the next one.
- A list's column and a flags column show the name of each value
  (**Values as names**, on by default). The value is in the cell's
  tooltip, and it is what typing in the cell edits.
- You choose the selected cell from its list, check it from its flags,
  or choose it from the other table's rows by name. A cell with no flags
  checked is empty. The value is written as the cell wrote it, in
  hexadecimal or decimal.
- **Find** looks through the names shown as well as the values.
- The file is read again when it changes, so you can write the
  description and the table side by side.
- The description can get a column or a rule wrong (a `kind` mistyped,
  a list without values). The editor then says the mistake under the
  buttons by its line (`line 12: column Damage: "flag" is no kind…`)
  and leaves that column or rule out. It describes the other columns
  all the same. Verify Module and `mg 2da-check` read the description
  in the same way. They say each mistake by its line (`2da-described`
  warns once for each), and they check the columns that read well all
  the same. A plugin's `mg.twoda.describe` stops at the first mistake.

Where Moonglow looks for the description:

| The table | Its description |
| --- | --- |
| A file opened in the editor | beside the file |
| The module's, in a nasher project or a module folder | beside the table's file |
| The module's, in a `.mod` file | beside the `.mod` file |
| A hak's, in a hak built from a folder | beside the table's file in that folder |
| A hak's, otherwise | beside the hak's file |

In each of those folders, a family's description (`tables`) stands for
the description of a table that has none of its own.

**Verify Module** (and `mg verify`) holds the module's described tables
to their descriptions, as the check `2da-described`. It does the same
for its haks' tables (the copy that the game reads). A hak table's
description is beside the hak's file. Otherwise, it is beside the one
table of that name in the module's project (the folder that the hak is
built from) that has one. From a terminal, `mg 2da-check` does this for
every described table of a folder, also for a hak's sources
([Command-line tools](11-command-line.md)). A plugin reads a
description with `mg.twoda.describe` ([the plugin
API](17-plugin-api.md)).

## Import and export

- **File › Export…** writes chosen resources to an `.erf` archive.
  - Its file dialog opens in the user folder's `erf` folder (where
    `nwn.ini` puts it), as Aurora's does. From then on, it opens in the
    folder of the archive that you last exported or imported. Export as
    Blueprint and Import… share this folder. Moonglow remembers it
    between sessions.
  - Two options are offered. One adds the module resources that the
    chosen resources use (for an area, its blueprints, scripts, and
    conversations; for a conversation, its scripts…). The other moves
    creatures out of the module's own factions into the standard
    factions.
  - To export a resource, right-click it in the tree (**Export ›
    Export…**). To export several together, choose them with Ctrl and
    Shift. A placed object's **Export as Blueprint…** writes it as a
    blueprint of its own ([Areas](04-areas.md)).
  - An area's `.are` takes its `.git` and `.gic` with it, whether or
    not the option for the resources it uses is on. Without them,
    Import would bring in the area with nothing placed in it.
  - The window lists the module kind by kind: areas, conversations,
    scripts, the blueprints, and then the rest by extension. **Kind**
    lists one kind alone. **Filter** lists the resources whose names
    hold what you typed. **Select the N Listed** and **Clear Them**
    check and uncheck what Kind and Filter leave in the list. The
    window's foot has **Export N…** and **Export N as Files…** (N is the
    number of resources checked), and **Cancel**.
  - If you choose an archive that is already there, Moonglow asks what
    Aurora's Export asks, with buttons named for what they do.
    **Append** adds the resources to the archive. Resources of the same
    names are replaced, and the rest and its description stay. This is
    Aurora's Yes. **Overwrite** replaces the file. This is Aurora's No.
    **Cancel** writes nothing.
  - **Always do this** makes the answer the value of Tools › Options ›
    General › **Exporting to an archive there**. Moonglow then appends
    or overwrites without asking, and the log says which. To ask again,
    set it back to Ask there.
  - The file dialog can ask about replacing the file first. This
    question comes after it.
- **File › Export Changed Resources…** opens the same window, with the
  resources changed since the module was opened checked. This is for a
  builder who works in a copy of the module and sends the team what
  they changed.
  - It counts what changed in this run of Moonglow, from opening the
    module (or making it) until it is closed or another module is
    opened, with saves or without. A resource saved an hour ago is
    still one that you changed.
  - What counts is the content, by any route: an editor, the
    module-wide tools, Import, a new or copied resource, a plugin, a
    file changed outside and read again, or what a save makes (such as
    a compiled script or a custom palette). An edit undone, or a field
    set back by hand, does not count.
  - An area's `.git` and `.gic`, and a script's compiled script, are
    checked with it.
  - `module.ifo` is listed unchecked when it changed (adding an area
    changes it). Imported into another module, it would replace that
    module's own areas, haks, and start.
  - You cannot export resources that were removed. The window says how
    many there are.
  - A line at the top says what is checked ("12 resources changed since
    the module was opened"). Uncheck some or check more, then use
    **Export N…** or **Export N as Files…** as always.
  - **Include the resources they use** starts off here, because what
    they use did not change.
  - The command is grayed while nothing has changed.
  - The window's **Select Changed** checks the same resources in an
    Export window that you opened any other way.
  - A warning names the scripts and 2DAs that are open with unsaved
    changes. An export takes them as they were last saved.
- **An export says what it was made from.** After the description, the
  archive holds a stamp:
  - the module's git commit, if the module is in a git checkout (a
    nasher project's folder, a module folder, or the folder of a
    `.mod`), and whether its files had changes not committed;
  - Moonglow's version;
  - the module's name and tag.

  In the description:

  ```
  Moonglow-Export: 2.0.0
  Base: git 5f96447… with uncommitted changes
  Module: The Domains of Dread (TDOD)
  ```

  A builder's `.mod` outside any checkout (for example, a download of
  the team's module) can name its base itself. It does this with a
  module variable `moonglow_base` (a string, on the module), which
  holds the commit that the download was made from. The team's download
  script writes this variable. The stamp is then `Base: git 5f96447…
  (the module's moonglow_base)`, and Import compares it as it compares a
  checkout's commit. A `.mod`'s own variable comes before the checkout
  that it lies in: a download put in a clone is the download's. A
  module folder's or a project's checkout comes before its variable.

  The game and Aurora pass over an archive's description (Aurora's
  Import shows it), so the archive imports in them as any other archive
  does. `mg export` stamps its archives in the same way. Import says
  when the base is older than the module. To bring the archive in on a
  branch from that base, and to merge it, is work for git (as the
  warning says).
- **Export as Files…** writes resources as loose files, `name.ext`, into
  a folder that you choose, as they are now in the toolset, saved or
  not. It is the Export window's **Export N as Files…**, and **Export ›
  Export as Files…** on a resource's right-click menu in the module
  tree. A script goes with its compiled script (`.ncs`, and `.ndb` if it
  has one). An area goes with its `.git` and `.gic`. From the window,
  **Include the resources they use** applies too.
- **Export Files…** writes the files that the game draws an object with
  into a folder that you choose. It is over the picture of a placeable,
  door, item, or creature in its editor, and in the model viewer. The
  files are:
  - its models and their walkmeshes (`.pwk`, `.dwk`);
  - textures, materials, and their settings (`.mtr`, `.txi`);
  - the models that its emitters throw, and the model that its
    animations come from.

  Moonglow takes them from the haks and from wherever else in the load
  order they are. Thus you do not have to dig through haks to hand a
  broken placeable to whoever mends it. A blueprint's own file goes
  with them. For a placed object, this is the blueprint that it was
  placed from. Its row of the table that its look is chosen by also
  goes with them: a placeable's row of `placeables.2da`, a door's of
  `genericdoors.2da` or `doortypes.2da`, a creature's of
  `appearance.2da`, an item's of `baseitems.2da`. The row is written as
  a 2DA of that one row, numbered as it is in the table:
  `placeables.2da-row-312.txt`. It is named so that nothing takes it
  for the table.

  A tile's view (a double-click on a tile's picture in the palette) has
  Export Files too. It writes the tile's walkmesh (`.wok`) with its
  model. The game's own files are left out, unless all of the object is
  the game's. The log lists each file and the hak that it came from. It
  also names what the model names that the load order has nowhere (a
  texture that the game draws the model without). If the folder already
  has files of those names, Moonglow asks first: replace them, skip
  those, or cancel.

  **Export › Export Model Files…** on an area's right-click menu in the
  module tree does the same for the area. It writes the area's `.are`
  and `.git`, its tileset (`.set`), its tiles' models, walkmeshes,
  minimap pictures, and replacement textures, the tileset's edge tiles
  (the tile border), its skybox and loading screen, and the models of
  every creature, door, placeable, and item placed in it. `mg
  model-files` does both from a terminal.
- **Copy to Scratch Folder** writes the resources into the scratch
  folder. It is in the same right-click menu's **Export**. In the
  script editor and the area view, it is **To Scratch**. The scratch
  folder is a folder that you choose the first time. Moonglow keeps it
  from then on, and Tools › Options › Folders changes it.
  - Make it the game's or a server's `development` folder. The game
    loads that folder before the module's own resources. Then compile a
    script, send it to scratch, and a running server or game has the
    fix. (Aurora users pick such files out of its `temp0` folder.
    Moonglow keeps a module in memory, so it hands the files over
    instead.)
  - A script changed since it was compiled is compiled first, wherever
    it is sent from, and the log names it.
  - A script that no longer compiles goes to the scratch folder as its
    source alone, as the script editor's To Scratch sends it. If an
    earlier copy left a compiled script (and debug file) of its name
    there, Moonglow removes them, because the game would still run
    them. The log names both. (Export as Files to a folder that you
    choose sends the script with the compiled script that the module
    has, and the log says that the script no longer compiles.)
- A module opened as a folder (**File › Open Folder…**) or kept as a
  nasher project already has its resources as files.
- **File › Import…** adds an `.erf`'s resources to the module.
  - For the resources that the module already has, you choose which to
    overwrite. None is overwritten until you check it. **Select All**
    checks every one, and **Select None** clears them, as Aurora's
    Overwrite page has them. The count beside them says how many will
    be overwritten.
  - The window resizes by its edges and corners, and the list takes the
    room, for an archive of hundreds of resources.
  - It also lists what the imported resources refer to that neither the
    module nor the game has.
  - An archive that Moonglow exported says what it was made from. If
    the module's git checkout is now at another commit, the window (and
    the log) warns. The archive was made from **older work**: the module
    is that many commits further on, and if you copy the archive in, it
    undoes what changed since. Import it on a branch from the commit
    that it names, and merge. Or it was made from **other work**, or
    from a commit that the checkout does not have. The window also says
    when the archive was made with changes that were not committed.
  - `mg import` says the same.
- **File › Import Files…** and **File › Import Folder…** bring loose
  files into the module: scripts, blueprints, conversations, areas, the
  journal, 2DAs, whatever a module holds. Each file becomes a resource
  by its name and extension (`guard.utc`), as **Export as Files** writes
  them. A builder asked for this: change a few files elsewhere (in
  nasher, another toolset, or a text editor), and bring them back
  without packing the module anew.
  - Import Folder takes the files of the folder and of the folders in
    it. It passes over what file managers leave there, such as
    `Thumbs.db` and files whose names begin with a dot.
  - Both commands open the window that Import… opens. The resources
    that the module already has are listed to check (none until you
    check it; **Select All**, **Select None**). What the files refer to
    that neither the module nor the game has is listed. The new areas
    join the module's area list. The import is one step to undo.
  - A name in capitals is the same resource as the name in lower case,
    because the game finds either. If the module has the resource,
    Moonglow replaces it under the module's spelling.
  - The file dialogs start in the folder that Export as Files last wrote
    to.
- **Files dropped onto the window** from the desktop's file manager are
  imported as Import Files takes them, into the open module. While you
  drag them over the window, it says what dropping them does.
  - An `.erf` dropped on its own is imported as Import… imports it.
  - A `.mod` dropped on its own opens as the module. Moonglow first asks
    about unsaved work.
  - A hak opens in the hak editor.
  - With no module open, nothing is imported, and the log says so.
  - On Linux under Wayland, winit, the windowing library that Moonglow
    is built on, is not yet given dropped files. Run Moonglow as
    `WAYLAND_DISPLAY= moonglow` to get its X11 window, which is given
    them.
- **What is not imported is listed with the reason**, and the rest comes
  in. These are not imported:
  - a name that is no ResRef (more than 16 characters, a space, a dot,
    or a letter outside ASCII);
  - an extension of no type that the game reads;
  - a GFF file that does not read, or whose header gives it another type
    than its extension (for example, a `.uti` that holds a creature; an
    archive's resources are checked in this way too);
  - a file that does not read;
  - both files of a resource given twice (a folder and its copy: you
    must say which one you mean);
  - archives (`.erf`, `.hak`, `.mod`; Import… takes an `.erf`);
  - backups (`.bak`);
  - a talk table;
  - `module.ifo`. This file is the module itself: its areas, haks, talk
    table, and start, which you edit in Module Properties. Every module
    folder has one, and a folder imported whole would lay another
    module's file over yours.
- **A script that comes without its compiled script** (`.ncs`) is
  compiled as it is imported. The module's scripts that include it are
  compiled too, because their compiled scripts are now older. This
  happens as for a script saved here, in the same step to undo. The
  window says which scripts are compiled. The log names any that did
  not compile, and the game runs the compiled script that the module
  had. This follows **Automatically Compile Scripts on Save** (Tools ›
  Options › Script Editor). If it is off, the scripts are not compiled,
  and the window and the log say so. (Build › Compile All Scripts
  compiles them.) More than two dozen scripts at once are compiled in
  the background after the import. A script that comes with its `.ncs`
  keeps the `.ncs` that it brings, as an archive's script does.
- **An area's files that come without the others** are named. An `.are`
  without its `.git` (neither among the files nor in the module) comes
  in with nothing placed in it. A `.git` or `.gic` without the area's
  `.are` belongs to no area.
- **An editor with unsaved changes**: the changes in a blueprint's, an
  area's, or a conversation's editor are already the module's. The
  import replaces them as its one step, and Undo takes that back. A
  script's or a 2DA's editor keeps its unsaved text apart. The window
  marks such a resource "(open, with unsaved changes)". If you check
  it, the window warns that the editor keeps your changes, and that
  saving them writes over what was imported. The log says this again.
  This is also true for Import….
- **A name that is no file's name**: an `.erf`'s resource whose name has
  a `/`, a `\`, or a `:` in it (made by another tool) is left out. It is
  listed with the rest that is not imported, as a loose file of such a
  name is. A module kept as files could not keep it.
- `mg import MODULE PATH…` does the same from a terminal: an `.erf`
  alone, or files and folders ([Command-line tools](11-command-line.md)).

## Areas

**Wizards › Area Wizard…** makes an area from a name, a tileset, and a
size, in three steps, as Aurora's wizard does. The steps are listed at
the left, and each page's name is over it. Where the window is narrow,
the list drops out.

1. **Name and Tileset**: the **Name**, the **Tileset** list, and, where
   the project hides tilesets, **Show hidden tilesets**. The Tileset
   list opens with the first tileset chosen, where Aurora chooses none.
   **Next >** is on once there is a name and a tileset. A double-click
   on a tileset goes on to the next step, as **Next >** does.
2. **Size**: **Tiny**, **Small**, **Medium**, and **Large** (2, 4, 8,
   and 16 tiles in each direction). Or type the rows and columns under
   them, 2 to 32 each.
3. **Finish**: a line that says what Moonglow will make, and the check
   boxes **Open Area Properties** and **Open area in the Area Viewer**.

The foot has **< Back** (what you entered stays), **Next >**,
**Finish**, and **Cancel**. **Finish** is on only at the last step,
where it is the main button. Before that step, **Next >** is the main
button. Enter presses the main button. Escape cancels. The wizard always
opens on its first step. Moonglow makes the ResRef from the name, after
[your builder code](#your-builder-code) if you have one. The first step
then shows the ResRef under the name. **Edit › Resize Area…** and
**Rotate Area…** change the area shown last, as in Aurora. See
[Areas](04-areas.md).
