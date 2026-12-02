---
type: Manual Page
title: Modules
description: Modules - opening and saving, where things are used and renaming, find and replace, advanced search, nasher projects, merging in git (mg merge-gff as the merge driver), the project file (moonglow.toml), your builder code, described variables (variables.toml), claimed and protected areas (the claims table), the project's commands (File › Project, update and submit), recovering unsaved work, Module Properties, haks and talk tables, the hak editor, the 2DA editor, import and export.
tags: [manual, modules, haks, nasher]
generated: { by: claude-code/claude-opus-5-5, at: 2026-12-02T20:51:59Z }
---

# Modules

## Opening and saving

Moonglow opens modules as `.mod` archives, folders (a module unpacked into
a directory), nasher projects (see below) and the game's campaign files
(`.nwm`, read as modules).

- **File › Open Module…** (Ctrl+O), **File › Open Folder…** (a module
  folder or a nasher project), **File › Recent Modules**, or a module named
  on the command line (`moonglow path/to/module.mod`; with `--user-dir
  FOLDER`, another user folder for that run). **A module opens with the
  tabs it had when it was closed**: its areas, scripts, blueprints,
  conversations, placed objects' Properties, the editors of files of
  their own (a hak, a 2DA, a tileset: by their files), Module
  Properties, the Faction and Journal editors, the Talk Table, Advanced
  Search, the Options, the Plugins tab, the User Manual, References (its
  search made again), the Appearance Gallery, a tile's view and a hak's
  copy of a resource, in the same order and places (the main pane, a
  pane split off the main pane, the windows, each where it was, with the
  same tabs, and split into the same panes), each pane's tab in front
  still in front, and the one that had the keys has them again. Each
  shows what it showed: an area's view its camera where it was, a script its scroll,
  cursor and bookmarks (numbered or not; those past its end, if it
  changed since, are let go), the talk table its line, a conversation
  its selected line, bookmarks and folded
  branches (if the conversation is as it was: changed since, outside
  Moonglow, they would be on other lines, and are let go), a Properties
  tab (and the Options) its page, a model view its camera, a hak its
  selected resources, a 2DA its selected cell, a tileset its page, tile
  and group, Advanced Search its conditions (what they found is not
  searched for again: press **Find**). A placed object's Properties are
  found again by the object (its tag, its blueprint and where it
  stands), so that an area changed outside Moonglow since gives the
  same object's, or none. A tab whose area, script, file or other resource is gone is
  passed over (said in the debug log). The tabs are kept in Moonglow's
  data folder (`open-tabs`, a file a module, by its path; a module
  folder's and a nasher project's by its folder), never in the module;
  they are written as they change and a second after a window was
  moved or resized, so that a crash loses neither (what the views show
  is written with them, and when the module is closed or Moonglow
  quits). Only the area in front is read and drawn at first: those
  behind it are when you choose their tabs. A module opened from its
  recovery copy (Recover Unsaved Work) opens with its tabs too. With
  none kept (the first time, or with Tools › Options › General's **Open a
  module with the tabs it had when it was closed** off), a module opens
  on the area you opened last in it; the first time, or when that area
  is gone, on the first the module tree lists (Tools › Options › General
  switches this off too).
- **A folder is opened with File › Open Folder…** (or the welcome page's
  button): Open Module…'s file dialog picks files, and on Linux it
  cannot choose a folder (its Open stays grayed out on one).
- **A `.mod` with its folder beside it** (`modules/mymodule.mod` and
  `modules/mymodule/`: a module directory, as Aurora keeps one, the
  `.mod` unpacked into a folder of its name) asks which to open, in
  Aurora's words ("A directory with the same name has been found. Do
  you want to open this directory as a module?"): **Open Directory**
  opens the folder, **Open .mod File** the `.mod`. It asks wherever the
  `.mod` is opened (Open Module…, Recent Modules, the command line), and
  Recent Modules remembers which was opened. Tools › Options › General's **A
  .mod with its folder beside it** asks, or always opens the folder (as
  Aurora's Always open module directories does), or always the `.mod`.
  The folder opened is saved into, and with **Write a .mod beside a
  module folder on save** (Tools › Options › General, on) written as the `.mod`
  too, as Aurora does: the game and its server load the `.mod`, never
  the folder. The folder is found by its name in any case, as Aurora
  finds it on Windows (`Mymodule/` beside `mymodule.mod` on Linux), and
  is saved as that `.mod`. The welcome page's Recent Modules end a
  folder's name in `/` and name the folder each is in (`mymodule/ in
  modules`, `mymodule.mod in modules`) and when it was opened last; the whole path is on hover, as
  in the File menu. `mg` opens the `.mod` it is given, as the server
  does, and says that the folder beside it is left as it is.
- **File › Save** (Ctrl+S) writes the module where it came from, as an
  archive or a folder. **Save As…** writes it as a `.mod` elsewhere (a
  name with no extension: a module folder). A folder that holds
  resources that aren't the module's is not saved into, and nothing in
  it is deleted: choose an empty folder or the module's own. A new
  module is offered as `<name>.mod` in the user folder's `modules`, where
  the game (and Test Module) finds it.
- **A `.mod` saved by another program while it is open** (Aurora, a
  build) is read again (Tools › Options › Folders: **Reload haks, override and development when they change**), resource by
  resource, as a module folder's files are: what changed in it, was
  added or removed comes into the module, the log names it, and where
  you have unsaved changes to the same resource, **Changed Outside
  Moonglow** asks which to keep (its resources named as
  `castle.mod/area001.are`). Until you answer, Save doesn't write over
  the file. (With reloading off it isn't looked at, and Save writes over it.)
- In a module folder a resource is one file, named in lower case
  (`bread.uti`). A file Aurora named otherwise (`bread.UTI`) is read all
  the same and renamed at the next save; where a folder has both, the
  one changed last is the resource, and the save leaves that one file.
- **A module folder is worked on in place**, as in Aurora: keep its
  scripts open in an editor of your own while the module is open here.
  Files saved, added or deleted in the folder by another program are
  read again a moment after they are written (Tools › Options › Folders: **Reload haks, override and development when they change**; in the background, as a nasher project's are), and the log
  says which. A save never writes over them: a file changed outside
  that you did not change here stays as the other program left it, and
  a file new to the folder is not removed. Where a file was changed
  outside and here both, yours is kept, Save writes nothing and says
  which files, and **Changed Outside Moonglow** asks which to keep. A
  script read again is compiled if **Automatically Compile Scripts on
  Save** is on (Tools › Options › Script Editor), as one saved here is, and so
  are the scripts that include it, a few at a time while you go on
  working, however many a checkout changed (the Status Bar says
  *Compiling scripts changed outside Moonglow…*; with an external
  compiler, which is run once for them all, they are compiled as Compile
  All is, and the log says so). A module that had no unsaved
  changes has none after: the compiled scripts are written beside their
  sources at once (a nasher project keeps none: they are made when it
  packs). Commands of `mg` that save a module folder keep to the same
  rules: what another program changed in it meanwhile is left as it is.
  A blueprint copied into the
  folder (one another builder sent) shows in its custom palette as soon
  as it is read, as after Aurora's Refresh Palette, and one deleted or
  changed there has its entry taken out or made right (written at the
  next save). The script editor's external editor
  opens the folder's own file.
- Saving is safe. A module archive is written to a temporary file, then
  put in place, so a failure never leaves a half-written module. The
  previous version is kept beside it (`mymodule.mod.bak`). With **Create
  backups of modules** (Tools › Options › General), each save also keeps the
  module as it was in `<name>.BackupMod`.
- **File › Close** closes the module, asking first if there are unsaved
  changes; so does quitting.

Moonglow keeps everything in a module it does not understand: fields with
no editor, unknown resources, unusual orderings. An untouched module saves
as it was, and so does anything you only looked at, such as an area you
opened, a Properties tab, or the areas Update Instances checked. In a
module folder kept in git, a save changes only the files you actually
edited, and an edit undone (or a field set back by hand) leaves its file
as it was.

## Where things are used, and renaming

**Find References** shows everywhere the module names a script, area,
conversation or blueprint (the first question in a large module reads
all of it, while the window goes on: the tab says it is reading; the
next ones, for a resource or a tag, only what changed since). A number typed there that is no resource's name is a talk-table
line's StrRef: the module's names, descriptions, conversation lines and
2DAs that name that line are listed. It's in the right-click menus of the module
tree and palettes, the script editor's header (**Used By**) and **Edit › Find
References…**.
- **Places are readable**, such as `keep › creature GUARD › OnSpawn` or
  `guard_talk › NPC line 3 “Halt!” › action`. Click one to go there: the
  area with the object selected, the conversation line, the script line.
  Right-click one (or Shift+F10 with the keyboard on it) for a plugin's
  commands for it, then **Copy** (the place, then the resource and field
  that name it, as one line) and **Copy All** (every place listed); Ctrl+C
  copies the one the keyboard is on.
- **Tags work too.** Type a tag in the tab's field to find the objects with
  it, and the transitions, locked doors and conversation lines (journal
  categories) that name it.
- **Strings in scripts** that spell the name are listed separately, such as
  `ExecuteScript("guard_spawn", …)` or `CreateObject(…, "guard", …)`. A
  script may build names at run time, so a name can be used where no list
  shows it.

**Rename…** (in the same menus, or the References tab) renames a
resource and everything that names it, as one step that **Undo** takes
back:
- **What moves with it:** a script's compiled code, and an area's objects
  and comments.
- **What follows the new name:** objects' and areas' events, conversation
  lines, the module's area list and start area, objects placed from a
  blueprint, inventories and stores, `#include` lines, and a script's
  name in the module's own 2DAs: the columns the game runs a script from
  (a `spells.2da`'s ImpactScript, a `traps.2da`'s TrapScript) and those
  a table's [description](#a-tables-description) says hold a script.
- **The haks' tables** are not the module's to change: where a cell of
  one still names a renamed script, the log says which (the hak, the
  table, the row and column), and the game runs nothing there until the
  hak's table names the new script.
- **Strings in scripts** change too if you check **Also change … in
  scripts**. Check them in Find References first: a string may also be a
  tag or something else (Neverwinter Chess compares tags to `"pawn_b"`, its
  pawns' blueprint name). The log names strings left spelling the old
  name.
- **Recompiling:** scripts whose text changed, and every script that
  includes them, are compiled again.

## Find and Replace Text

**Edit › Find and Replace Text…** (Ctrl+H) opens the Bottom Dock on
**Search Results**, with the form as the panel's header and what it finds
listed under it. Its first row has **Find what**, **Replace with**,
**Match case**, **Whole words** and **Regular expression**; its second
has a check box for each place it looks in. It finds text players read: the module's
**Names**, **Descriptions**, **Conversations**, the **Journal** and
**Other text** (map notes and such), in every language each string
has. Checked on the same row, it looks in the fields builders and
scripts read too:
**Tags** (objects' and areas'), **ResRefs** (the fields that name a
script, a blueprint, a conversation: not a resource's own name, which
**Rename…** changes with all that names it), **Variables** (their names
and string values) and **Other fields** (the other text fields: a
door's Linked To, a key's tag, comments).
- **What's searched:** choose the kinds, whether case matters and whether
  only whole words count. Without Match case, accents are set aside as
  case is: `arbol` finds `Árbol`.
- **Regular expression:** Find what is a regular expression
  (`kz_\d+`, `^wp_(gate|well)_1$`, `(inn|tavern)`), and Replace with
  may name what its groups found (`WP_${1}_EXIT`, `$2`). Without Match
  case, the letters A to Z match in either case (accents aren't set
  aside). One that isn't a regular expression is said, and not looked
  for.
- **What a field holds:** a ResRef is left as it is where the new text
  isn't a resource's name (more than 16 letters, digits and `_`), a tag
  where it would be longer than 32, and said in the log; a tag made
  another object's is said as a paste's is ([Duplicate
  tags](04-areas.md#duplicate-tags)).
- **What's found** is listed by place, as in Find References. Click a
  string to choose it (the arrow keys, Page Up, Page Down, Home and End
  move the choice); Space checks or unchecks it, and uncheck any to leave
  alone; Enter or a double click, or the place link, opens it. When
  something it was found in is changed after the search, the panel says
  the module changed since: **Find** again before replacing. Enter in a
  field searches and gives the list the keys (Shift+Tab goes back to the
  field); Escape in a field closes the Bottom Dock. The search
  is a job, with progress and **Cancel**. Closing the module lets the
  hits go; the form stays.
- **Replace** changes the checked strings as one step that **Undo** takes
  back, then lists what's left. The panel says how many there are as
  "N strings, M times" ("1 string, 1 time"), while the list is current,
  and the form has **Find** (the main button) and **Replace in N**, N the
  checked hits (off at 0).

Text from the game's talk table (a string number with no text of the
module's own) isn't searched: it isn't the module's to change. Scripts
have their own **Find in Files**; objects by what they hold (a number,
an item property, a class) are found by **Advanced Search** (below).
`mg replace` does the same from the command line (`--only tags,resrefs`,
`--regex`).

## Advanced Search

**Edit › Advanced Search…** finds the module's blueprints, placed
objects, areas and conversations by what they hold, not by their tag or
name. It opens as a tab of its own, which docks beside the others as
any tab does and keeps what it found while you go to each. **Look
for** chooses what to look for, and **Find** looks:
- **Variables:** by name, `*` matching any run of letters (`*Deidad*`
  finds `sDeidad` and `nDeidadBonus`), case ignored; and, if given, by
  type and value.
- **Item properties:** a property (Skill Bonus), and if chosen its
  subtype (Hide), value (+5) and parameter, named as the game names them.
- **Creatures by class, feat, spell or skill:** a class (with the
  level each has; **Levels** keeps it to creatures with so many levels
  in it, 4 to 10), a feat, a spell known, memorized or used as a special
  ability (**As class** keeps it to those that know or have memorized
  it as that class: a cleric's Heal, not a druid's; a special ability is
  no class's), a skill with at least so many ranks.
- **Appearances:** of creatures, placeables, tileset doors, generic
  doors, waypoints, or items' base types.
- **Scripts attached:** by name, `*` as in variables: objects' and
  areas' events, the module's, conversation lines' conditions and
  actions.
- **Any field:** by label (`*` as in variables), by value, or both. A
  value is text that strings, resrefs and every language of names and
  descriptions contain, or with **Number** checked a number: `103` finds
  every field of an integer type holding 103 exactly, an appearance, a
  portrait or a conversation's link alike; `1.5` a float holding 1.5;
  a range, `5..10` (or `5..`, `..10`), every number field in it.

**And…** adds another condition, of any of these kinds: what is found
is kept where the same object meets them all, as "Fighters with
Alertness" (Creatures by class, and Creatures by feat). An object holding
what a condition finds, or held by it, counts as meeting it too:
fighters carrying an item with a property, items held by fighters,
creatures in an area with a variable. What is on no object, a
conversation's lines, meets them in the same resource: a conversation
with a script on one line and a text on another. What each condition
found is told after the first's (`Class: Fighter, level 5 · Feat:
Alertness`).

With more than one condition, **Find objects** chooses **meeting all of
the conditions** (as above) or **meeting any of the conditions**: then
the window lists what each condition finds, resource by resource, and
the rows read **Or** (the button **Or…**); a place two conditions find
is listed once, with both matches told. Check **Not** beside a condition
(its row then reads **Not**) to leave out the objects that meet it:
exactly those an And of it would keep. "Fighters, not with Alertness"
are the fighters without the feat; an object holding what a Not finds,
or held by it, is left out too (fighters not carrying an item with a
property; creatures not in an area with a variable; a blueprint not
carrying such an item). With any, a Not still leaves out: "Fighters or
rogues, not with Alertness". The first condition is what is looked
for (it has no Not). The Aurora toolset's Find Instance has neither:
this is Moonglow's own.

**Look at** keeps the search to one kind of object (Items include
those in inventories, equipment and stores) and to blueprints or placed
objects. **Regular expressions** makes the names and texts asked for (a
variable's name and value, a script's name, a field's label and text)
regular expressions in place of `*` patterns: found anywhere in the
name unless anchored (`^tdod_(rent|own)`, `^Tag$`), the letters A to Z
in either case. The lists come from the game's 2DAs and the module's haks; with
no game data loaded, choose rows by number.

**The haks' and the game's blueprints too** searches, beside the
module's, the blueprints its haks and the game have that the module has
none of (each as the game reads it: a hak's over the game's of the same
name), as the standard palette offers them. They are listed after the
module's, each with the layer it is read from (`(hak:cep2_top_v28)`,
`(key:nwn_base)`), and are read-only: never checked, so neither changed
nor edited together; a click opens the copy to look at. A module's
blueprint that carries a game's item found, or an encounter that spawns
a game's creature found, is the module's (`crate.utp › carries
nw_it_gem001.uti`), and is changed as any other. It costs little (the
game's 6,500 or so blueprints add some 30 ms to a
search) but lists much: it is off unless checked.

What's found is listed by place, as in Find References: `keep ›
creature GUARD_01 › item OLD_SWORD`, `sword.uti`, `keep (area)`, with
what matched beside it (`Skill Bonus: Hide +5`, `sDeidad (string) =
"Ezra"`). Click one to go there; right-click it for **Copy** (its place
and what matched, as one line) and **Copy All** (every one listed, checked
or not), after a plugin's commands for it; with the keyboard on its
place (Tab), Shift+F10 opens that menu and Ctrl+C copies it. A creature, placeable or store
blueprint's inventory names its items' blueprints: an item blueprint
found is also listed where they carry it (`chest.utp › carries
sword.uti`), through bags in bags too (`crate.utp › carries pouch.uti
› carries sword.uti`). A creature blueprint found is also listed in
the encounters that spawn it, an encounter blueprint's creatures and a
placed encounter's (`camp.ute › spawns boss.utc`, `keep › encounter
CAMP_01 › spawns boss.utc`); a change made to one of those is made to
the creature blueprint. The command line has the same, a condition of
each kind at once, class levels and number ranges too, `--any` and
`--not`, a spell's class (`--spell-class`) and the haks' and the
game's blueprints (`--haks-and-game`):
`mg search` ([Command-line tools](11-command-line.md)).

Each one found in the module is checked; uncheck those to leave out (**Check All**,
**Check None**). Then:
- **Change the N checked** (it unfolds) makes one change to each object,
  chosen in **Change** and made by **Change N Found**, in one step that
  Undo takes back: **Set a variable** (added, or its type and value
  replaced; an area's goes to its GIT, where the game reads it),
  **Remove a variable**, **Set an event's script** (the events the
  objects found have; a conversation line's script where one was found)
  or **Set a field** (by label, its value typed as the field reads it:
  the field found where it was found, as a class's level, else the
  object's own; an appearance's field is offered after a search of
  appearances; with **Add where missing** checked, also added to each
  object without it whose kind of object has that field in the game's
  files, of the type they give it: a placed chest's Useable, not an
  area's. The game reads a field missing as its default, so it is off
  unless checked, and an object without the field is then left and
  said), **Add a feat** and **Remove a feat**, **Add a class**
  (at a level) and **Remove a class**, **Add an item property** and
  **Remove an item property** (its type, subtype, value and parameter
  chosen as a condition's; removed where an item's matches the parts
  chosen, any where none is), **Add an item** and **Remove an item**
  (by its blueprint's resref: one at each inventory's first free place,
  a store's on the page of its kind; every one taken from a backpack, a
  placeable or a store). The lists follow the rules of [lists edited
  together](05-blueprints.md): an entry is added where it lacks, a
  class where there is room and never a creature's last one taken, a
  property where the base item takes it. What couldn't be changed (an
  object without that event or field, a door asked for a feat, a
  creature with the feat already) is said, and the search runs again.
- **Edit the N checked together** (it unfolds, a button for each group)
  opens blueprints of one type in one tab, as the palette's Edit
  Together does, and objects of one kind placed in the areas in one tab,
  as the area's does: in one area or several (**Edit 12 creatures in 5
  areas Together**), a field set there set on each in its own area, in
  one step that Undo and the window's Cancel take back. The items placed
  objects hold (in an inventory or equipped) and stores sell open
  together the same way (**Edit 3 held items in 2 areas Together**),
  apart from the item blueprints and the items lying in an area, whose
  pages are not theirs (an item inside a bag held is not among them).
  Conversations open one at a time: Change sets a script or a field on
  each line found. **Choose N Areas…** (**Choose 1 Area…** for one) opens
  the Edit Areas Together section of the Right Dock with the areas of what is checked (areas found, or
  those the objects found are placed in) checked.

What was found is a list of places as the module was then. Once the
module has changed (an object deleted, an Undo, a file read again from
outside), a change, an Edit Together or a click on a place first finds
again, checks everything found and says so ("The module changed since
this was found…"), and does nothing else: look the new list over, then
ask again.

## nasher projects (version control)

A `.mod` is one binary file, so version control (git) can't show what
changed in it or merge two people's work. Many teams keep their module as
a [nasher](https://github.com/squattingmonk/nasher) project instead: a
folder of text files, one per resource (`module.ifo.json`,
`area001.git.json`, `my_script.nss`), described by a `nasher.cfg`.
Moonglow opens such a project and saves into it directly, with no
unpacking or packing between the toolset and git.

- **Open a project:** **File › Open Folder…** and choose the project's
  folder (the one with `nasher.cfg`). Moonglow edits the target that packs
  a module (the default target if it does). A `nasher.cfg` that is not
  UTF-8 throughout (a description typed in Windows-1252) opens too, as
  nasher reads it, and a line Moonglow adds to it leaves every other
  byte of it as it was.
- **Save** writes only the files of the resources you changed, exactly as
  `nasher unpack` would, so `git diff` shows your changes and nothing
  else:
  - new resources go where the project's rules put them;
  - deleted ones lose their files;
  - other files in the folder are left alone.

  A new file the project's sources (`include` in `nasher.cfg`) don't take
  in is written all the same, and the log says so: nasher would not pack
  it, and the project would not read it back when opened again. Add its
  extension to the include (a NUI window's `jui` and `txt`, say).
- **Files the include leaves out are named.** Opening a project, and when
  a file is moved to a folder the include doesn't look in, the log lists
  the files in the source folders that Moonglow would read and the
  include leaves out (a NUI window's `.txt` only beside its `.jui`; what
  an `exclude` leaves out is left be). **Build › Add Left-Out Files to
  nasher.cfg** adds a line for their kinds beside the include they lie
  under (`include = "src/**/*.{jui,txt}"`), and they are read: nasher
  packs them from then on too. The line goes into the sources of the
  target you edit (the package's, where the target has no includes of
  its own); where it would not take the files in, nothing is written
  and the log says so.
- **A file that can't be read** (JSON broken by a merge's conflict
  markers, say) is left out of the module, and the log says so: the rest
  of the project opens. Mend or delete it; a save never writes over it,
  and once mended it is read as a file added.
- **One resource under two spellings** in a folder (`bread.UTI.json`, as
  Aurora names a new item, beside `bread.uti.json`) is the one nasher
  packs: its pack renames the spelling that isn't lower case over the
  other, whichever is newer. Moonglow reads that one, the log says so,
  and the next save leaves it alone, as `bread.uti.json`. (A module
  folder takes the file changed last, [above](#opening-and-saving):
  Aurora's own folders never hold both.) The same resource in two
  folders of the project is
  packed by nasher from one of them, in no fixed order: Moonglow reads
  the first it finds, names the other, and leaves both for you to keep
  one.
- **Changes made elsewhere are picked up while the project is open.**
  Moonglow is told by the system (inotify on Linux, FSEvents on macOS,
  ReadDirectoryChangesW on Windows) which source files another program
  changed, added or deleted (an editor, a `git checkout` that discards
  a change, a `git pull`), and reads those alone a moment after they are
  written (Tools › Options › Folders: **Reload haks, override and development when they change**): the log names them,
  and open editors show them. Where the system can't tell it (no watches
  left, a folder it can't watch), it looks at every file every few
  seconds instead; told, it still looks at them all every half minute,
  for a change the system missed (a network share's, written on another
  machine). A file
  moved within the project is read from where it is now. It is
  not unsaved work. If the undo history had changes to one of them, the
  history is cleared (Undo could not take them back from the new file).
- **A large pull doesn't hold the window.** Moonglow waits for a burst
  of changes to end (a moment with nothing more written), then reads the
  changed files in the background while you go on working; the Status
  Bar says *Reading files changed outside Moonglow…* while it does, and
  they come into the module all at once when they have been read. On a
  project of 21,000 files, a pull of nearly a thousand is in 2 s from
  its start without a frame of the window over the 144 fps budget, and
  one of 2,870 in about 5 s, a frame or two a few milliseconds over it. A file you save while it is being read, or one
  deleted and put back meanwhile, is left for the next look, and one
  written again meanwhile is read again then.
- **Where you have unsaved changes to a file that also changed
  elsewhere**, Moonglow keeps yours and the **Changed Outside Moonglow**
  window asks: **Keep Moonglow's** (the main button; the next Save writes yours over the
  file), **Take the Files'** (yours are lost) or **Later**, which leaves it for now. A field you
  are typing in when the files come in sets what you typed first, so
  that it is one of your changes, kept and asked about.
- **Changes made elsewhere are never overwritten unasked.** Until you
  answer (and with reloading off), a save that would replace or delete a
  file changed on disk since it was read writes nothing, and the log
  names the files.
- **Areas added on another branch** join the module's area list when you
  open the project.
- **Start a project from any module** with **File › Save As nasher
  Project…**, choosing an empty folder. Moonglow writes a `nasher.cfg` as
  `nasher init` does, with everything under `src/`, its sources taking in
  scripts, GFF files as JSON, NUI windows, and the module's other kinds
  of file (2DAs, pictures, compiled scripts without their source).
- **Build › Pack** *file* writes the module the project builds, as `nasher
  pack` does. **Test Module** (F9) packs it into the game's `modules`
  folder and starts the game on it. Models kept as text go in as text,
  as nasher packs them, unless the project file says `[pack]
  compile_models = true` ([below](#the-project-file-moonglowtoml)): then
  they go in compiled, the sources staying text.
- **A talk table kept in the project** is the module's. nasher keeps a
  custom talk table as JSON (`nwn_tlk`'s, as `nasher unpack` writes it)
  in a target of its own, one that packs a `.tlk`:

  ```ini
  [target]
  name = "tlk"
  file = "mytlk.tlk"
    [target.sources]
    include = "src/tlk/mytlk.tlk.json"
  ```

  The target packs `<name>.tlk.json` from its sources, and the module
  target's sources leave it out (`exclude = "**/*.tlk.json"`), as
  nasher's own example has it. Where the module names that table
  (Custom TLK in Module Properties), Moonglow reads it from the project,
  not from the tlk folder (where `nasher install` puts what it makes of
  it): the strings the module names show its text, the [talk table
  editor](#the-talk-table-editor) edits it, and **Save** writes it back
  as `nwn_tlk` writes it (a table untouched, or edited and taken back,
  is the file it was, to the byte). A table kept in several languages,
  a target each (`file = "de/mytlk.tlk"`, its JSON's `language` German),
  opens in the game's language, and the editor chooses another. A
  feminine table is a target of its own (`mytlkf.tlk`, of
  `mytlkf.tlk.json`), in the same language. The
  project's `tlkFlags` are used as nasher uses them (`--nwn-encoding`,
  `--pretty`; the codepages of more than a byte a character, `cp949`,
  `cp936`, `cp932` and `cp950`, too). A project that keeps its tables as
  CSV (`tlkFormat = "csv"`) has `<name>.tlk.csv`, as `nasher unpack`
  writes it, read, edited and saved back as `nwn_tlk` writes CSV (which
  keeps no language: such a table is English's); nasher's own pack
  refuses a CSV source ("csv is not a supported source type"), and
  Moonglow makes the table of it all the same. A line's sound length is
  kept without a sound, as `nwn_tlk` keeps one. `mg build PROJECT
  --target tlk` makes the `.tlk` as nasher does, and `mg serve`, `mg
  test` and `mg watch --serve` make it for the server from the project
  (`mg watch` builds again, and starts the server again, when the
  table's file changes). Changed outside Moonglow while it is open (a
  `git pull`), the table is read again in the editor; with unsaved
  changes there, yours are kept and the log says so.
- **A new talk table** made in the talk table editor (New Talk Table)
  goes into the project: `<name>.tlk.json` where the project's rules put
  `<name>.tlk`, with a target of its own in `nasher.cfg` (and the
  feminine table's), and the module target's sources given `exclude =
  "**/*.tlk.json"` where they would take it in.
- **A module target that takes a table's JSON in** (no such exclude):
  nasher packs the table into the module, converted as `nwn_tlk`
  converts it, and so do Build › Pack and `mg build`.
- **Compiled scripts are build output.** A project keeps scripts as `.nss`
  only, and Moonglow compiles them when it packs. A compiled script
  without its source (an old module's, whose source is lost) is kept as
  it is, a `.ncs` file in the project: Save As nasher Project's
  `nasher.cfg` takes `.ncs` files in, and nasher packs them as they are
  (`nasher unpack` loses them). The log names them. Once its source is
  in the module, its `.ncs` file goes at the next save.
- **Locked objects stay out of the files.** A lock (the area view's
  **Lock**) is a selection aid the game ignores, so a project's area files
  don't carry it, and locking never shows in a diff. Moonglow keeps a
  project's locks in its own data folder (`locks/`, a file a project) and
  puts them back on the objects when the project is opened, and when an
  area changed elsewhere is read again. Each lock finds its object by its
  place in the area's list, its blueprint, tag and position: an object
  moved or renumbered by another program (or `mg`) is found where it can
  be, and loses its lock where it can't. A lock lives on the machine it
  was made on; a teammate's checkout has none. An area file that carries
  the lock already (written by an earlier Moonglow) keeps it on each
  object that stays locked; unlocking that object takes it out of the
  file. A `.mod` and a module folder keep their locks in their files, as
  before.

nasher rounds the module's numbers to 4 decimal places (its
`truncateFloats` setting), so objects in a project may sit up to a
ten-thousandth of a meter from where they were in a `.mod`. In the game
that can show as a turn of up to a degree. Moonglow uses the project's
own settings (`.nasher/user.cfg`): the number of places, the codepage and
whether the area list is kept up to date.

**NWNT projects.** A project whose settings say `gffFormat = "nwnt"`
(nasher with WilliamDraco's `nwn_nwnt` as its `gffUtil`) keeps its GFF
files as NWNT, a line a field (`Creature List[].Tag$CExoString =
GUARD`), rather than JSON. Moonglow reads and saves those as it does
JSON: each `.nwnt` file is written as `nasher unpack` writes it (fields
sorted, floats to the project's places, line breaks in text as `\n`,
lines ending in CRLF, without the module's `Mod_ID` and an area's
`Version`), so an untouched file stays as it is, and a new resource (an
area, a blueprint) gets a `.nwnt` file. A JSON file the project still
has (from before it changed format) is read and saved as JSON. Save As
nasher Project takes in `.nwnt` files instead of `.json` where the
settings it is saved under (the global `user.cfg`, or one already in the
folder's `.nasher`) say NWNT. A field whose label has a dot in it can't
be written as NWNT (`nwn_nwnt` reads the dot as a struct's); the game's
own files have none. Nor can text with a typed backslash before `n` or
`r` (`C:\new`, or `\n` meant for a script to expand): NWNT writes a line
break that way, so the text would read back with one. Saving such a file
fails and names the field; change the text, or keep the project's GFF
files as JSON. A field with no label at all (BioWare's own
tileset palettes have one, so a palette copied from the game's may) is
written, read and packed by Moonglow, but `nwn_nwnt` can't read it
back, so `nasher pack` fails on that file.

`mg init` and `mg build` do the same from a terminal or a build pipeline
(see [Command-line tools](11-command-line.md)).

## Merging in git

Git merges text line by line, and that goes wrong for a module's files.
Two builders who each place an object in one area, or each add an area,
change the same lines of the area's `.git.json` or of
`module.ifo.json`, and git calls that a conflict. A `.mod`'s own GFF
files (`.are`, `.git`, `.utc`…) are binary, and git can't merge them at
all. `mg merge-gff` merges these files by what is in them: object by
object, area by area, field by field. Git can run it as a *merge
driver*: in every merge, on every file you assign it to.

**Set it up once per clone.** Put this in the repository's
`.gitattributes` (it is committed, so every builder has it):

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

The driver itself is named in each clone's own settings (git doesn't
take commands from a repository it clones), once:

```sh
git config merge.mg-gff.name "Moonglow GFF merge"
git config merge.mg-gff.driver "mg merge-gff %O %A %B --path %P"
```

(`mg` must be on the PATH, or named with its whole path: on Windows,
whose installer doesn't put it on the PATH, `mg.exe` in Moonglow's
folder. A project's command, such as a team's update script, is given
that path as `MOONGLOW_MG`, and can name the driver for its own merges
with `git -c merge.mg-gff.driver="'$MOONGLOW_MG' merge-gff %O %A %B
--path %P"`. `git config --global` sets it up for all your repositories
at once.) Then `git
merge`, `git pull`, `git rebase` and `git cherry-pick` merge these files
with it.

**What it does with each kind of change:**

- A value one side changed is taken. Both changed it the same way: fine.
  Both changed it, each to something else: a **conflict**.
- **An area's placed objects** (creatures, doors, placeables, waypoints,
  triggers, encounters, sounds, stores, items on the ground) are merged
  object by object. Objects added by both sides are all kept. An object
  one side removed and the other left alone is removed. One side removed
  and the other changed it: a conflict. Both edited one object: merged
  field by field. GFF gives an object no id, so an object is recognized
  by these, in order:
  1. it is the same in every field;
  2. the same `ObjectId`, where both have one;
  3. the same blueprint (`TemplateResRef`), tag and position;
  4. the only object left with its blueprint and tag (so a moved object is
     still that object);
  5. the only object left with its blueprint and position (so a retagged
     object is too).

  An object both moved *and* retagged on one side is taken as removed
  and another added; if the other side changed it, that is a conflict,
  not a lost edit. (Matching it by its blueprint alone would put the
  other side's change on a different object where one side removed an
  object and placed another of the blueprint elsewhere.)
- **The module's area list** is a union: the areas the base had, without
  those a side removed, and each side's new ones.
- **Localized strings** (names, descriptions) merge language by
  language: your English and their French of one name are both kept, and
  a conflict is the one language both changed.
- **Variables** merge by name and type (an int and a string of one name
  are two variables, as the game keeps them), **haks** and cached scripts
  by name, a creature's feats, classes and spells by what they are,
  equipped items by slot, a journal's quests by tag and their entries by
  number, a faction file's standings by the pair of factions.
- **Inventories** merge item by item, an item being its blueprint and
  its place in the grid (two items put in different places are both
  kept; where they overlap is not looked at), a store's panes by pane,
  an encounter's creatures by blueprint, an item's properties by
  property and subtype, a creature's special abilities by spell.
- **A conversation's lines** (NPC entries and PC replies) are numbered by
  their place in their list, and its links name them by number.
  Moonglow's Conversation Editor adds a line at the end of its list, so
  two builders who add lines to one conversation both keep theirs: their
  lines are numbered after yours, and their links with them (links to a
  line owned elsewhere too). A line's links merge link by link, a link
  being the line it leads to; lines both changed merge field by field;
  the word count both changed is the sum of the two changes. A side that
  deleted a line (which renumbers every line after it), moved a line
  under another, or numbered the lines in another order has lines at
  numbers that were other lines': merged by number with a side that
  changed lines too, a change would land on the wrong line. That is one
  **conflict** of all the lines, `CONFLICT /(lines): EntryList 3,
  ReplyList 4, StartingList 1 -> ours EntryList 3, ReplyList 3,
  StartingList 1, theirs …`, settled with one side's lines whole
  (`--prefer`); what isn't lines (the end scripts, the delays) merges
  as ever. A side that deleted lines merges with one that changed none.
  Aurora numbers a conversation's lines anew each time it saves one, so
  a line added there renumbers others, and merging it with another
  builder's lines is that conflict. So is the next merge of two
  branches that both go on adding lines after one merged the other's:
  the merged branch has the other's lines at numbers after its own,
  which the other branch doesn't, and a rebase of several commits that
  add lines onto a branch that added lines too meets the same at its
  second commit. Merge such a conversation by hand, in Moonglow (or
  take one side's lines with `--prefer` and add the other's again).
- **Every other list** (tiles, skills) is merged by place: an item is
  its number in the list, and two items added at one place are a
  conflict.
- A list only one side changed is that side's list as it is, order and
  all. Where both changed one of those merged item by item, the order
  one side gave the base's items is kept, and each side's new items go
  after the item they follow on that side (ours first, where both put
  one after the same item). Both moving the base's items, each its own
  way, is a **conflict** of the list's order (`CONFLICT /Mod_HakList/(order)`),
  for every list: the order of some is the game's (the hak list's
  decides which hak wins). `--prefer` takes that side's order.

**The merge is written over your file (`%A`) in its own form.** A GFF is
written as a GFF, and JSON and NWNT as `nasher unpack` writes them: keys
sorted, floats rounded to the project's places, text in its codepage.
Those are read from the nasher project the file is in (above `--path`,
else above your file), else from the one the working folder is in (git
runs the driver at the repository's top); `--project DIR` names the
project where it is somewhere else. A merge that equals your file leaves
it untouched, byte for byte; one that equals theirs is their file.

**On a conflict** the command exits with an error and leaves your file
as it was. It prints each conflict with its path, for example `CONFLICT
/Placeable List[plc_chest "CHEST" at 10, 4.5]/Tag: "CHEST" -> ours
"RED", theirs "BLUE"`. Git then marks the file as unmerged and leaves
your version in it.

Beside it the command writes a **conflict file**, the file's name with
`.conflicts` added (`src/area1.git.json.conflicts`; not `.json`, so
that a nasher project doesn't take it for a resource): the edits that
make your version the merge, in the form `mg apply` reads ([Edit
files](11-command-line.md#setting-fields-and-edit-files)). First
come their changes that conflict with nothing, then their side of each
conflict, and each edit says which in its `note`:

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

Applied as it is, it takes their side of every conflict. To keep yours
of one, take that conflict's edits out of the file, and keep the rest in
their order. Conflicts whose edits overlap (both sides reordered a list
and both changed a value in it: the order's edits put items in other
places) are one group, said in its note (`conflicts 1 and 2 of 2`):
take both out or neither.
Then apply it to the project (the folder with `nasher.cfg`) or the
module folder, and tell git the file is merged:

```sh
mg apply . src/area1.git.json.conflicts
git add src/area1.git.json
rm src/area1.git.json.conflicts
```

"Ours" and "theirs" are git's: in a `git merge` or `git pull`, ours
is the branch you are on and theirs the one merged into it; in a `git
rebase`, ours is the branch you rebase onto and theirs your own
commits. With `--json`, `conflict_file` names the file and each
conflict's `edits` lists its edits by their place in it (0 first).

Or take one side's for every conflict in that file from git's three
copies:

```sh
git show :1:src/area1.git.json > base.json
git show :2:src/area1.git.json > ours.json
git show :3:src/area1.git.json > theirs.json
mg merge-gff base.json ours.json theirs.json --prefer theirs -o src/area1.git.json
git add src/area1.git.json
```

or take one side's file whole (`git checkout --ours FILE` or `--theirs`),
or open the module in Moonglow and make the change there.

The command needs no game install, and `--json` prints the conflicts for
a script or a bot.

**The claims table** ([Claimed areas](#claimed-areas)) has a driver of
its own, `mg merge-claims`, which merges it area by area: two builders
who each claim a new area add a line under the same number at its end,
which git calls a conflict, and the driver keeps both (yours first,
theirs numbered on after it). What one side changed of an area's row
(claimed, released, handed on, merged, taken out) is taken; an area both
changed, each its own way (or both claimed anew, for two builders), is a
conflict, said as `CONFLICT kz_square: … -> ours …, theirs …`, which
`--prefer ours` or `--prefer theirs` settles as above. The three tables
are to have the same columns. Set it up as the GFF driver, with the
table's path from the project file's `[claims] file`:

```
# .gitattributes
claims/claims.2da merge=mg-claims
```

```sh
git config merge.mg-claims.name "Moonglow claims table merge"
git config merge.mg-claims.driver "mg merge-claims %O %A %B --path %P"
```

## The project file (moonglow.toml)

A team's rules for Moonglow are kept with its module, in version
control: a `moonglow.toml` beside `nasher.cfg` in a nasher project, or
at the root of a module folder. Moonglow reads it when the module opens,
and again when it changes (with Tools › Options › Folders' reloading switch off too),
and the log says so; a window open then (Setup Store) follows the rules
as they are now. A module kept in one file (`.mod`) keeps its own
beside it, named by it, as its folder holds other modules too:
`krezk.moonglow.toml` (and `krezk.variables.toml`, below) beside
`krezk.mod`. There, what is a checkout's or a
builder's own is not read (the log says so): `[claims]`, `[commands]`,
`[plugins]`, `[builder]`, `[nwsync]`'s `upload`, `cache` and sign-in, and
`.moonglow/user.toml` are a module folder's or a nasher project's. The
rest of `[nwsync]` is read there (`source`, `manifest`, `keep`), so a
`.mod` handed out with its file beside it opens with its NWSync
server's content, kept in Moonglow's own cache. Without the file,
Moonglow does what it does for any module.

The file is UTF-8 text, as is `.moonglow/user.toml`. One with a
character typed in another encoding (a comment saved as Windows-1252,
say) is read all the same, and the log names the line. What writes
into the file (Mark as Used, a plugin's setting, your builder code,
the lines for typed text) refuses to until it is saved as UTF-8:
written back as it was read, that character would be lost for good.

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

[commands]                          # File › Project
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
```

Names are matched by globs, whatever their case: `*` any characters,
`?` one, `[abc]` one of them, `{a,b}` either.

| Key | What it does | Without it |
| --- | --- | --- |
| `[make_static] keep_variables` | a placeable with a variable these name stays dynamic; `[]`: variables don't keep one | any variable keeps it |
| `[make_static] keep_tags` | a placeable whose tag these name stays dynamic (one whose tag a script of the module names as text stays dynamic anyway: these are for the tags a script makes up, or names only in a compiled script) | none |
| `[make_static] keep_resrefs` | a placeable placed from a blueprint these name (its `TemplateResRef`) stays dynamic | none |
| `[tags] unique` | tags that must be on one area or placed object only: Verify Module warns of two (`tag-unique`) | none |
| `[tags] unique_in_area` | tags that must be on one object of each area only (an area's own tag counts as in it), as a store's tag is when a script looks for the nearest of it: another area may have one too. Verify Module warns of two in one area (`tag-unique`), and a paste counts them in the area it pasted into. A tag these name is held to them alone, though a glob of `unique` names it too (`unique = ["KZ_*"]` with `unique_in_area = ["*_STORE_*"]`: `KZ_SQUARE_STORE_1` once in each area). | none |
| `[tags] paste_warning` | which tags a change (a paste, a copy, a tag typed, an object placed, `mg set`) says it put on more than one object: `"custom"` (those a builder set, not the object's blueprint's own tag, and those of `unique` and `unique_in_area`), `"any"`, `"unique"` (those of `unique` and `unique_in_area` only) or `"off"`; never a static placeable's, and one of `unique_in_area` only when it is twice in one area (or, with `"any"`, in other areas too). Set, it wins over the builder's Tools › Options › General › Show duplicate tags warning | as the builder's option says: `"custom"` with it on, `"unique"` with it off (the default) |
| `[store] open_script` | the script the shopkeeper's reply runs to open the store; none is written | an `openstoreNNN` that calls `OpenStore` |
| `[store] tag` | the store's tag: `{area}` the area's tag, `{n}` the first number no object has (no object of the area, for a tag of `unique_in_area`) | the blueprint's tag, with a number where another object has it (with a `[store]` section; Aurora's, the blueprint's, without one) |
| `[store] blueprint` | the store blueprint chosen at first | none chosen |
| `[store] keeper_variable` | a String variable set on the shopkeeper to the store's tag | none |
| `[resrefs] pattern` | how the ResRefs Moonglow proposes are made: `{name}` once, `{code}` (the builder's code) and `{kind}` (the kind's text, by `kinds`) at most once each, the rest letters, digits and `_` (`"{name}_{code}"`, `"t{code}{name}"`). Without `{code}` it is the team's prefix, for everyone, with a code or not (`"tdod_{name}"`, `"tdod_{kind}{name}"`) | `"{code}_{name}"`, where a builder has a code |
| `[resrefs] kinds` | the text `{kind}` stands for, by the kind of resource: `area`, `creature`, `door`, `encounter`, `item`, `placeable`, `sound`, `store`, `trigger`, `waypoint`, `script`, `conversation` (`{ creature = "n_", item = "i_" }`); a kind not named has none. | no `{kind}` text |
| `[used] scripts`, `conversations`, `blueprints` | what [Unused](09-build-and-test.md#what-counts-as-used) (Build Module, `mg verify --unused`) counts as used though nothing in the module names it: a script `ExecuteScript` runs by a name made as it runs (`"j_ai_" + sMode`), a blueprint `CreateObject` makes so (any type, by its ResRef), a conversation so started. Build Module's **Mark as Used** and **Counted as Used** write it, and `mg used`; the rest of the file is kept as written. Aurora never touches the file | none |
| `[tilesets] hidden` | tilesets, by resref or glob (`["zcn01", "z*"]`, whatever their case), that the [Area Wizard](04-areas.md) and Change Tileset leave out of their lists: another version of a set the team would rather builders didn't pick (the game's, its EE facelift, a hak's copy). They stay in the game's load order, and an area on one opens, draws and is named as any other; **Show hidden tilesets** in either window lists them all the same (off as it opens), and Change Tileset always lists the area's own. | every tileset listed |
| `[pack] compile_models` | a nasher project's **Build › Pack** (and `mg build`) compiles the models kept as text (ASCII `.mdl`) into the target's file on the way in, as **Compile Models** does a hak's: each against its supermodel from the project, its haks or the game; one that can't be (errors in its text, its supermodel found nowhere) goes in as the text it is, and the log says why. The project's sources stay text | the models go in as text |
| `[lights] generated` | [Custom Light](04-areas.md#lights-of-any-color-and-reach) (lights of any color and reach, as a model and a placeables.2da row written into a hak) is on (`true`) or off (`false`) for everyone working on the module, whatever their Tools › Options › Area say | each builder's Tools › Options › Area (off by default) |
| `[lights] hak` | the hak (its name; `.hak` may be left out) Custom Light offers first, where it is one of the module's | none: the builder chooses |
| `[lights] first_row` | the least placeables.2da row a light takes, past the rows another hak may add later; at most 65535 (the last row the game can carry: past it is a warning, and no light is made) | the end of the table |
| `[bake] rows` | the placeables.2da rows [Bake Walkmesh to Transform](#baked-walkmeshes) takes (`"16500-16999"`), at most 65535 (the last row the game can carry); a bake never takes a row the game's table holds already | the command isn't offered |
| `[bake] hak` | the hak (its name; `.hak` may be left out) the baked models (`.mdl`, `.pwk`) go into, in your user folder's `hak`; the first bake puts it at the top of the module's hak list | the command isn't offered |
| `[bake] names` | what baked models' names begin with (letters, digits and `_`, at most 12: four digits follow) | `"mgbk_"` |
| `[bake] rows_file` | the rows file, beside the project file (inside the project), which the project's build reads | `"baked_rows.toml"` |
| `[talk] typed` | [text typed](#text-typed-into-the-talk-table) goes into the talk table (`true`) or stays the field's own (`false`) for everyone who opens the module, whatever their Tools › Options › Language say; Options shows the project's word and keeps the builder's own switch for other modules | each builder's Tools › Options › Language (off by default) |
| `[talk] lines` | the custom talk table's lines [text typed](#text-typed-into-the-talk-table) takes (`"100000-149999"`, or `[100000, 149999]`; line 0 is StrRef 16777216), set from Module Properties › Custom Content too | the table's end |
| `[talk] map` | `mg tlk-alloc`'s map, from the project's root, inside it: the lines it gives keys (in use or retired) are never taken | none |
| `[talk.builders]` | each builder's own part of the lines, by their code (`ab = "100000-109999"`); a builder without one takes from `lines` past every builder's part | everyone takes from `lines` |
| `[claims] file` | the team's [claims table](#claimed-areas), from the project's root, inside it | no claims |
| `[claims] others` | an area another builder claimed: `"warn"` (it says so, and a save asks before it writes a change to it) or `"read-only"` (no change to it is taken) | `"warn"` |
| `[claims] unclaimed` | an area no one claimed: `"edit"` (as without a table) or `"warn"` (as another's) | `"edit"` |
| `[claims] protected` | areas (ResRefs, globs) whose Tag and ResRef are [kept](#protected-areas), besides those the table says are merged | none |
| `[commands]` | the project's [commands](#the-projects-commands), each by its name (letters, digits, `_`, `-`): its text, or `{ run = "…", windows = "…", unix = "…", label = "…" }` (`windows` and `unix` in place of `run` on those systems; `label` its name in the menu) | none |
| `[nwsync] upload` | the command [Upload](09-build-and-test.md#uploading-to-the-web-server) (Build › Publish to NWSync) runs to send the NWSync folder to the web server, once for each part in turn (`{part}`: `data`, `manifests`, `latest`; `{folder}` the folder), in the folder: its text, or `{ run = "…", windows = "…", unix = "…", input = true }`. Asked about before it first runs, as the commands are. In `.moonglow/user.toml` too, where it wins over the team's | the one in Options › Folders |
| `[nwsync] source` | the NWSync server players download the module's haks and talk table from, as nwserver's `-nwsyncurl` gives it (`"https://nwsync.example.org"`), or a [repository folder](09-build-and-test.md#nwsync-content-instead-of-haks) (`"file:///srv/nwsync"`, on Windows with its drive, `"file:///D:/nwsync"`; a whole path; or `"../nwsync"`: a path starting `./` or `../` is from the project's folder, a `.mod`'s from its folder): Moonglow reads that content from it, [without the hak files](09-build-and-test.md#nwsync-content-instead-of-haks), from the game's own NWSync storage and Moonglow's cache, over the haks on disk. In `.moonglow/user.toml` too, where it wins over the team's, and beside a `.mod` (`krezk.moonglow.toml`) | the haks are read from disk alone |
| `[nwsync] manifest` | which of the server's manifests: `"latest"` (the newest the server names, or the newest here when it can't be asked), or one manifest's SHA-1, to stay on it. In `.moonglow/user.toml` too, where it wins | `"latest"` |
| `[nwsync] cache` | the folder Moonglow downloads NWSync data into (a whole path; a first download of a persistent world's content can be gigabytes). From `.moonglow/user.toml` alone: the team's file can't choose where Moonglow writes, nor a `.mod`'s file beside it (a `.mod` has no `.moonglow/user.toml`: Moonglow's own cache is used) | `nwsync` in Moonglow's cache folder (`~/.cache/moonglow`, `%LOCALAPPDATA%\Moonglow\cache`, `~/Library/Caches/Moonglow`) |
| `[nwsync] token`, or `user` and `password` | the sign-in to a [private NWSync server](09-build-and-test.md#a-private-server): a token (`Authorization: Bearer`), or a user and password (`Basic`). From `.moonglow/user.toml` alone: in the team's file (or beside a `.mod`) it is refused, with the file and line, and never sent. Never shown | none |
| `[nwsync] host` | the server the sign-in is sent to (`"nwsync.example.org"`), alone: no other host, port or scheme, and no plain `http://` but to this computer. From `.moonglow/user.toml` alone | the host of `source` in `.moonglow/user.toml`; without either, no sign-in is sent (said) |
| `[nwsync] keep` | how many manifests last used a clean-up of Moonglow's NWSync cache keeps besides the module's own ([Cleaning up the cache](09-build-and-test.md#cleaning-up-the-cache)). In `.moonglow/user.toml` too, where it wins, and beside a `.mod` | 3 |
| `[nwnx] use` | the servers Moonglow runs for the module (`mg serve`, `mg test`, `mg watch --serve`, [Test Module](09-build-and-test.md#test-module-with-nwnx)) load [NWNX](11-command-line.md#nwnx) (`true`), for every builder who has a `home` set; a builder's own `use = false` (in `.moonglow/user.toml`, which wins) turns it off for them. Linux only: on Windows and macOS the server runs without it, and the Log says so once | NWNX is not used |
| `[nwnx] home` | NWNX's folder on this machine, the one with `Binaries/` (`NWNX_Core.so` and the plugins) and `NWScript/`: a whole path, `~/` from your home, or from the project's root. The team's is a default; yours, in `.moonglow/user.toml`, wins | none: NWNX is off |
| `[nwnx] env` | a file of `NAME=value` lines for the server (NWNX's settings: `NWNX_CORE_SKIP_ALL=y`, `NWNX_UTIL_SKIP=n`…), from the project's root; Moonglow adds `LD_PRELOAD` and `NWNX_CORE_LOAD_PATH` itself. In `.moonglow/user.toml` too, where it wins | NWNX's own defaults (every plugin loads) |
| `[plugins] folder` | the folder of the project's own plugins, from the project's root, inside it ([A project's own plugins](15-plugins.md#a-projects-own-plugins)) | `plugins` |
| `[plugins."<plugin id>"]` | the values of a plugin's settings of scope `project`, by setting (the id in quotes: it has dots in it). The Plugins tab's Settings… and the plugin itself write them here, the rest of the file as written | the settings' defaults |
| `[palette.<id>]` | a [palette grouping](#palette-groupings): another way the palettes show their blueprints (Group by), any number of them | the palettes by category alone |

See [Make Placeables Static](04-areas.md#static-placeables-many-at-once),
[Duplicate tags](04-areas.md#duplicate-tags), [Setup
Store](04-areas.md#setup-store), [claimed areas](#claimed-areas) and
[the project's commands](#the-projects-commands).

**What the file doesn't understand** is said in the log (and by `mg`) by
file and line, and the rest is read: a key or a section it doesn't know,
a value of the wrong kind (`moonglow.toml:12: "colour" is not a key of
[store]`). A file that is no TOML at all is an error, by line, and its
rules are left out until it is mended. A file the project file names
(the claims table, the talk table's map, a grouping's `from`, the
bake's rows file) is to be inside the project: an absolute path or one
with `..` is said the same way, and that file is neither read nor
written.

**Each builder's own settings** go in `.moonglow/user.toml` in the same
folder, never in the file the team shares. Moonglow makes the folder
with a `.gitignore` in it holding `*`, so that it stays out of version
control without a line in the project's own (the log warns of a
`.moonglow` made by hand without one). It holds `[builder] code`, your
builder code (below), and the values of plugins' settings of scope
`user-project` (`[plugins."<plugin id>"]`, as in the team's file). A
team's section put there, or `[builder]` put in the team's file, is said
and left out. Which of the project's commands you allowed to run is
never kept in the project's files ([below](#the-projects-commands)).

```toml
# .moonglow/user.toml
[plugins."tdod.rules"]
code = "ab"
```

**Which of the project's own plugins may run is never in its files.**
A project's files come with its checkout, and a repository could carry
answers of its own, its plugins "allowed" before anyone was asked. What
you answer is kept in Moonglow's own folder
([A project's own plugins](15-plugins.md#a-projects-own-plugins)); a
`[project_plugins]` section in either file is said in the log, and
nothing in it allows anything. No setting allows anything either.

### Baked walkmeshes

[Bake Walkmesh to Transform](04-areas.md#selecting-and-arranging-objects)
(an area's Position menu, and `mg bake-walkmesh`) gives a placed
placeable a walkmesh that follows its visual transform, by a copy of its
model in the project's hak and a `placeables.2da` row. `placeables.2da`
is one table, and the highest hak that has one wins, so Moonglow doesn't
write it: the rows go into the project's **rows file**, and the
project's own build adds them to the table it writes (a team's library
build, as it adds its palette lists). Moonglow writes the file; edit it
in Moonglow, not by hand:

```toml
# baked_rows.toml: written by Moonglow Toolset (Bake Walkmesh to Transform); the project's
# build adds each row to the placeables.2da it writes. Edit it in Moonglow, not by hand.

[[row]]
row = 50000
copy_of = 1234
model = "mgbk_0001"
label = "Baked: Boulder 03 at 0.25"
```

Each `[[row]]` is a row to add: `row` its number, `copy_of` the row it
copies (every column of it), `model` its `ModelName` and `label` its
`Label` (spaces kept, quoted as 2DAs quote them). A file Moonglow can't
read whole is said by line, and nothing is baked until it reads. Until
the build has added a row, the game has no such row: Moonglow draws a
placeable of it as the build will make it, and Verify says so. A module
can't carry the table itself: the engine reads no `placeables.2da` of a
module's own (only a hak's, or the override's).

**Verify Module** (and `mg verify`) holds the bake to the game's table:

| Check | Finds | |
| --- | --- | --- |
| `bake-rules` | what is wrong with `[bake]` (a range past row 65535, a key missing) or its rows file; and rows of the range the game's `placeables.2da` holds already, which a bake passes over | warnings; a rows file that can't be read, an error |
| `bake-row-pending` | a row of the rows file the `placeables.2da` of the module's haks lacks (the build hasn't added it yet), or has with another model | a warning |
| `bake-unused` | a row of the rows file no placeable of the module (placed, or a blueprint) uses any longer, and a baked model in the hak no row names | a warning (a save offers to tidy them) |

### Palette groupings

A **grouping** shows a palette's blueprints under groups of the team's
own, beside their categories: TDoD's placeables by what each one is
(Tables, Seats, Food) as well as by theme. The palette's
[Group by](05-blueprints.md#grouped-another-way-group-by) offers each
grouping in the palettes it is for. Nothing is copied and no palette
file changes: the game, the DM's Creator and Aurora show the palette's own categories. Each grouping is a table `[palette.<id>]` (its id the key),
its groups `[[palette.<id>.group]]` in the order they are shown, any
number of each:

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
| `title` | the grouping's name in Group by | its id, as a title (`kind`: Kind) |
| `types` | the blueprint types (extensions) whose palettes offer it; one it leaves out shows its categories alone | every type |
| `words_of` | a regular expression whose first group in brackets is the part of a name its words are taken from: with names like `Tavern: Table 2 (N2E)`, the part after the colon, before the brackets (so that "after HAM", the pack a fern was made after, isn't a ham). A name it doesn't match gives its words whole | the whole name |
| `from` | a file beside `moonglow.toml` (inside the project) of lists a tool writes (below), read with it and again when it changes | none |
| `order` | `"name"`: the groups by name, those of the rules and those of the list alike, case and accents aside, as the palettes sort names (Other still last) | `"file"`: the groups `moonglow.toml` gives first, in its order, then those only the list names, in its |
| `group` `name` | the group's name (not `Other`, which holds the blueprints no group takes) | (a group needs one) |
| `group` `types` | the grouping's palettes the group is offered in, narrower than the grouping's | all of the grouping's |
| `group` `names` | whole words of a blueprint's name, case and accents ignored, as the palette shows the name (a talk-table name as the talk table has it); several words match in that order, side by side (`"dining table"`) | none |
| `group` `resrefs` | ResRef patterns (`*` any run, case ignored) | none |

The `from` file holds groups by name, each a list of ResRefs: one alone
is that blueprint in every palette the group is offered in, one with its
type (`dd_x.uti`) in that one only. A group the file names that
`moonglow.toml` doesn't is a group too, after those `moonglow.toml`
names, in the file's order; one it names is given its list beside its
rules. A group may hold blueprints of several types.

```toml
# palette_kinds.toml: written by the library build; edit its rules, not this file
"Tables" = ["dd_n2e_table2", "dd_vil_tbl01"]
"Animals" = ["dd_cat01.utp", "dd_wolf01.utc"]
```

A blueprint goes under every group whose words, patterns or list take
it, and under **Other** where none does. What isn't understood (a key,
a type, an expression that isn't one, a `from` file missing or no TOML,
an entry that is no ResRef) is said in the log by file and line and by
Verify (`palette-rules`), and the grouping works without it. Verify
also notes a group no blueprint of its palettes falls in, the standard
or the custom (`palette-group-empty`), and blueprints a `from` file
lists that are nowhere, in the module, its haks or the game
(`palette-list-missing`). `mg find MODULE --palette-group Kind/Tables`
lists a group's blueprints (`Kind/Other` those of no group), with the
palette and category each is in. A module with no custom palette file
(a nasher project's `src` often has none) is held to what the palette
pane's Custom shows then: its own blueprints, as Build's Palettes would
list them (`mg find` lists its haks' there too).

### Your builder code

Two builders whose wizards both propose `merchants001` make one file of
two in version control. With a builder code, the ResRefs Moonglow
proposes for new resources begin with yours: `ab_merchants001` for one
builder, `cd_merchants001` for the other. **Edit › Builder Code…** sets
it (letters, digits and `_`, at most 8, kept in lower case), shows what
it makes of a name, and writes it into `.moonglow/user.toml`, keeping
the rest of that file as it is written; **No Code** takes it out. It
is there for a module folder or a nasher project, not a module kept in
one file (`.mod`). From a terminal, `mg builder-code PROJECT CODE` does
the same ([Command-line tools](11-command-line.md)). In a project that
keeps a [claims table](#claimed-areas), a code you choose that holds
claims there (another builder's, likely) is said, in the window as you
type it and in the log (or by `mg builder-code`) once set: two builders
with one code share their claims and the names of their new resources.

```toml
# .moonglow/user.toml
[builder]
code = "ab"
```

Where a name would make the ResRef too long, the name is cut and the
code kept (16 characters: `ab_areatransi001`). A name that begins with
your code already doesn't get it twice: a copy of `ab_chicken001` is
`ab_chicken002`; another builder's code is kept as part of the name. The
team's `[resrefs] pattern` says where the code goes. Without a code,
ResRefs are made from names alone, as Aurora makes them, unless the
team's pattern has no `{code}`: then it is the team's own prefix, for
everyone (`tdod_{name}`, or by kind, `tdod_{kind}{name}` with `[resrefs]
kinds`: `tdod_n_guard` for a creature). The pattern is used by:

- the Area Wizard (which then shows the ResRef under the name), the
  Creature Wizard and every blueprint wizard (the ResRef field's hint);
- **Reuse › Add to Palette** (`ab_wswls003` for a placed `nw_wswls001`);
- **Setup Store**'s conversation and script (`ab_store001`,
  `ab_openstore001`);
- **Copy…** and **Edit Copy…** (`ab_nw_chicken001`);
- the Script Wizard's names (`ab_sc_001`, `ab_at_001`);
- **New Script…**, **New Conversation…**, **New NUI Window…** and **Add
  Popup Text…**, whose name starts with the code, the cursor where the
  name goes (after `ab_`, or before `_ab` with a pattern `{name}_{code}`);
- **Import Conversation**'s conversation, named after its file
  (`ab_night_watch`);
- plugins, which ask for a name with `ctx.module:new_name`
  ([Plugin API](17-plugin-api.md)); `ctx.terrain:new_area`'s area is the
  Area Wizard's.

What is typed is taken as typed: a name in those windows (the code can
be erased, for a script that must have a name of its own) and a ResRef
typed in a wizard's ResRef field. Where a typed ResRef hasn't the code,
the wizard offers a button that puts it in (**Use ab_shop**), and the
Creature Wizard, where the module has the ResRef typed already, makes
the next free one from it with the code (`ab_guard`).

### Described variables

A module's scripts read local variables by name and type, and a wrong
one fails without a word: a variable read as another type is that
type's empty value (an Int read as a String is `""`, a String read as
an Int is 0), and a name is matched in its case only (`tdod_lit` is not
`TDOD_LIT`), as the game's server shows. A team describes its
variables in `variables.toml`, beside its `moonglow.toml` (or alone;
beside a `.mod`, the module's own, `krezk.variables.toml`),
as a table's columns are described beside it: each variable's type, the
values it takes, the objects it goes on, what it needs beside it, its
default and a line of help.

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
```

| Key | What it says | Without it |
| --- | --- | --- |
| `[name]` | a variable of that name (in its case), up to 1024 characters (what Aurora's Variables window takes; the game reads longer ones); a glob (`["tdod_rental_*"]`, in quotes, with `*`, `?`, `[abc]` and `{a,b}` alternatives) describes every variable it names that has no description of its own, and is as long as it needs | |
| `type` | `"int"`, `"float"`, `"string"`, `"object"` or `"location"` | any type (said in the log) |
| `on` | what it goes on: `module`, `area`, `creature`, `door`, `encounter`, `item`, `placeable`, `sound`, `store`, `trigger`, `waypoint` (blueprints, placed objects and the items they hold alike) | anything |
| `values` | the values it takes: `["herb", "ore"]`, or each with what it means, `{ forge = "Smithing" }` | any |
| `constants`, `prefix` | its values are a script's constants whose names begin so (`constants = "tdod_kind_inc"`, `prefix = "TDOD_KIND_"`): the project's script of that name (any folder of it), the module's, else the game's | |
| `table`, `column` | its values are a table's rows (the project's table of that name, the module's, its haks' or the game's): an Int's is a row's number (named by its `Label`), a String's a cell of `column`, or without one the row's own `Label` | |
| `other = true` | a value not listed is right too (the list is a help) | only those listed |
| `min`, `max` | an Int's or a Float's range | any |
| `help` | a line of help, shown with it | |
| `runtime = true` | the scripts set it while the server runs (their state, a test's hook), and it is never kept in a file: no `undescribed` says it, the Variables window doesn't offer it, and Verify says where one is kept | kept in the module's files |
| `requires` | the variables it needs beside it, on the same object (`requires = ["tdod_rental_door"]`): one set without them does nothing the scripts want | not needed |
| `default` | the value the scripts take where it isn't set (an Int's or a Float's a number): a row named so in the Variables window takes it as its value | |
| `[[rules]]` (anywhere, each `variable`, `is` and `require`) | where `variable` is set to `is` (or set at all, without `is`), `require` is to be set on the same object too, as a table's rules have a cell filled where another says so | |
| `undescribed` (at the top) | names (globs) that are the project's: a variable so named and described nowhere is said, with the described name (or a builder's glob) nearest it (a typo) | not said |

What the file doesn't understand is said in the log by line, as for
`moonglow.toml`, and the rest is read; it is read again when it
changes.

**In a Variables page and the Variables window** (an object's, a
blueprint's, an area's, the module's: the page is the list in place,
the window the one the Advanced page's **Variables (N)…** opens), the name
being typed offers the described variables that go
on that object, each with its type and what it goes on, then the
patterns' (`tdod_rental_*`) by what their names begin with
(`tdod_rental_`), to type on from. A click takes one, or **Down** and
**Up** move to it and **Enter** takes it (Enter is the offer's then, not
the window's OK); **Escape** closes the offer and leaves the window
open. One chosen (or
typed whole) takes its type, a value is chosen from its values (a list
of more than 30, a table's rows, has a Filter field over it), and its
help is the name's tip. Under the list, the window says what the
description finds wrong (another type, a value not listed, the wrong
kind of object, a name in another case or like the project's and
described nowhere, one only the scripts set) and what a variable needs
beside it that the object hasn't (*tdod_rental needs tdod_rental_door
beside it*); a name typed as one with a `default` takes it as its
value. The window's OK (or, on the page, leaving the field) writes it
all the same, as you have it.

**Verify Module** (and `mg verify`) holds every variable of the module
to the descriptions:

| Check | Finds | |
| --- | --- | --- |
| `var-type` | a described variable of another type: the scripts read that type's empty value | an error: Verify fails |
| `var-value` | a value none of its values (a value in another case is named: the scripts compare as written), out of its range, or no row of its table | a warning |
| `var-object` | a variable on another kind of object than it says | a warning |
| `var-name` | a described name in another case, and (with `undescribed`) a variable named as the project's that is described nowhere | a warning |
| `var-requires` | a variable set without one it needs beside it on the same object: its `requires`, or a rule's `require` where its value is the rule's `is` | a warning |
| `var-script` | a variable kept in a file as another type than every one of the module's scripts reads (or sets) it as, by its name written out (`GetLocalInt(oPC, "tdod_lit")`, not a name a script builds): the script reads that type's empty value, the script and line named. A variable described with a type is held to that instead (`var-type`); it is checked with no `variables.toml` too | a warning |
| `var-runtime` | a variable described as the scripts' own (`runtime = true`) kept in the module: there from the start, on every server (a test's hook set so fixes every roll). One that a glob of the scripts' takes and that is near a name of its own entry, or a name a builder's glob takes, is said with that name or glob, as `var-name` says one (`tdod_lore_txt`, which `["tdod_lore_*"]` takes: `tdod_lore_text?`; `tdod_rentl_term`: `tdod_rental_*?`). Verify's **Remove the variable** takes it out | an error: Verify fails |

A file's own glob of the scripts' may take a builder's typo: a name is
described by its own entry, else by the first glob that matches it, so
put the builders' globs before the scripts'. A typo of a builder's name
that a glob of the scripts' takes is said as `var-runtime`, with the
builder's name (or glob) it is near.

A plugin's tests can run these checks, and `tag-unique`, on a fixture
that is a project of its own: `builtin = "var-runtime"`
([Writing plugins](16-writing-plugins.md#a-plugins-own-tests)).

`mg vars MODULE` lists the descriptions, with the values a script's
constants and a table's rows give (the game's, the project's and the
module's haks'; `--on placeable`: those that go
on one); `mg vars MODULE --undescribed` lists, in their place, the
module's variables that no description names, each with its types, what
it is on and where, and the description it is near (one in another
case, or the nearest name of those `undescribed` takes: a typo, most
likely); `mg areas --var NAME=VALUE` gives a
described variable its described type ([Command-line
tools](11-command-line.md)). A plugin reads the descriptions with
`mg.vars.describe(name)` ([Plugin API](17-plugin-api.md#mg)).

### Claimed areas

Two builders who change one area at once make the one conflict version
control can't merge for them. A team that keeps its module in git can
keep a **claims table**, a file of the checkout that says who is building
which area, and name it in `moonglow.toml` (`[claims] file`). It is a
2DA, so the team's checks can read it too:

```text
2DA V2.0

    Area             Builder  Status   Date        Tag
0   kz_square        ab       claimed  2026-10-22  ****
1   kz_abbey_gate    ****     merged   2026-10-01  KZ_ABBEY_GATE
2   kz_bridge        cd       merged   2026-10-20  KZ_BRIDGE
```

| Column | What it says |
| --- | --- |
| `Area` | the area's ResRef |
| `Builder` | the [builder code](#your-builder-code) of the one who claimed it; `****`: no one |
| `Status` | `merged` once the area is in the game (its Tag and ResRef are then [kept](#protected-areas)); `claimed` or `free` otherwise |
| `Date` | when it was last claimed or released |
| `Tag` | the Tag it was merged with ([Verify](#protected-areas) holds it to it) |

`Area` and `Builder` are needed; the others are read where the table has
them, and a column of the team's own (a `World` marking the areas of the
game world) is kept as it is. A row the table can't read is said in the
log by line, as the project file's are.

**In the window**, with your code set (**Edit › Builder Code…**):

- the module tree marks each claimed area: a check and your code for
  yours, a lock and the other's code for another's (in the warning
  color), a pin for a merged one; on hover, who claimed it and since when;
- an area another builder claimed says so above its view and its
  Properties, as does an unclaimed one in a project that warns of those
  (`unclaimed = "warn"`), with **Claim This Area** beside it;
- where the project keeps others' areas read-only (`others =
  "read-only"`), no change to one is taken (from any window, a rename
  elsewhere that would change it, or a plugin): its view's tools are
  off and its forms gray ([Areas](04-areas.md#claimed-and-protected-areas)),
  and a change made another way is refused, the log saying why;
- where it warns (the default), you may change it, and a save that
  would write a change to it asks first (**Areas Not Yours**: **Save
  Anyway**, or Cancel to leave it unsaved), as does one of an unclaimed
  area in a project that warns of those. The table read again while it
  asks (a pull, with Tools › Options › Folders' reloading switch on), its list follows
  it, and with none left the save goes on.

**Claim This Area** and **Release Claim**, in the area's menu in the
module tree and on its tab, write your row into the table (made, with
its folder, if it isn't there yet): one line changed or added at the
end, every other line as it was, so that two builders changing claims
the table has make changes git merges by itself. Two who each add a
claim at once add a line at the same place, under the same number, which
git calls a conflict: keep both lines (their numbers needn't follow on:
Moonglow reads the table by its Area column), or let
[`mg merge-claims`](#merging-in-git) merge the table, as git's merge
driver, which does so itself. Commit the table with
your work so that the others see it. An area another builder claimed is
theirs to release. Without a builder code, Claim is there and off.

**Edit › Claims Table…** shows the table whole: every area of it and
of the module, whose each is and since when, merged or protected, and
those the module doesn't have. It is a tab of the Bottom Dock, **Claims Table**, in front when you open it. Click a column head (Area, Whose, Notes) to sort by it, and again to sort the other way; after a click in the table, the arrow keys move the choice and Ctrl+C copies the row. **Close Report**, at the end of the dock's tab bar (also in the command palette), closes it. Beside each, what you may do: **Claim**
a free one, **Release** or **Hand To…** one of yours (another builder's
code, typed: the claim is theirs then), and **Take Over…** another's,
asked first (their changes to it not yet merged would be the conflict
version control can't merge: ask them first). Each writes the table as
the menus do; one taken over or handed on says to tell them.

`mg claims PROJECT` lists every area of the table and the module and
whose each is; `mg claims PROJECT claim AREA…`, `release AREA…` and
`hand AREA… --to CODE` do what the menus and the Claims Table tab do (`--force`
takes, releases or hands on another's claim, for the one who keeps the
table), and `merged AREA…` marks areas merged, with their Tags as the
module has them ([Command-line tools](11-command-line.md)). Several
areas named are changed all or none: one that is another builder's, or
is no area of the module, leaves the table as it was.

### Protected areas

The game keeps a character's position by its area's Tag, and its first
visits by the area's ResRef. Once an area is in the game, a new Tag or
ResRef loses both for everyone who has been there. An area the claims
table says is merged, or one `[claims] protected` names, is protected:
before its Tag changes (Area Properties, or any other window), before it
is renamed (**Rename…**) or deleted, Moonglow asks (**Protected Area**),
and offers, after the action's own button (**Change It Anyway**…, first,
the main one), **Make a Copy Instead…** and **Cancel**: a copy under a new ResRef and Tag is
a new area, and loses nothing. **Change It Anyway** (or Rename, or
Delete) goes ahead, for that one change: **Rename It Anyway** opens the
Rename window, and closed without renaming, the area's next rename or
change of its Tag is asked about again (as is a Tag changed while the
Rename window is open). One step that changes several protected areas
(Advanced Search's **Set a field** on the Tags of what it found) names
each of them in the window, and **Change Them Anyway** is the answer
for those it named.

**Verify Module** (and `mg verify`) holds the merged areas to the table:

| Check | Finds | |
| --- | --- | --- |
| `claims-merged` | an area the table says is merged that the module doesn't have (renamed or deleted) | an error: Verify fails |
| `claims-tag` | a merged area whose Tag is not the one the table records | an error: Verify fails |
| `talk-range` | the [lines for typed text](#text-typed-into-the-talk-table) nearly used (a warning) or all used (an error), `mg tlk-alloc`'s lines inside them, builders' parts that share lines, a builder without a part where others have one | warnings, and an error |

### The project's commands

A team whose module is a git checkout keeps its own scripts for bringing
in the others' work and handing its own back (an update and a submit,
which commit, pull, merge and push). `moonglow.toml` names them in
`[commands]`, and **File › Project** runs them, in place of closing
Moonglow to run them in a terminal:

```toml
[commands]
update = { run = "bin/update", key = "Ctrl+Shift+U" }
submit = { run = "bin/submit", windows = "bin\\submit.cmd", label = "Submit for Review", writes = false }
```

A command is its text, or a table of `run` (or `windows` and `unix`,
each for its systems), `label` (its name in the menu; else its name in
the file, `run_tests` as Run tests), `key` (the keys it asks for, as
Tools › Options › Keyboard writes them), `writes = false` (it writes none of
the module's files, as a submit: the haks stay open while it runs) and
`input = true` (it reads what you type: see step 4 below). The
commands are in **Quick Open** too, under Project, and in
**Tools › Options › Keyboard** under Project Commands, where the keys you choose
take the place of `key` (kept by the command's name, so a team's
`update` keeps its key from one project to the next).

Choosing one:

1. **Saves the module first**, asking as on closing (Save, Don't Save,
   Cancel), and about [areas not yours](#claimed-areas) as any save does.
2. **Asks you to allow it**, the first time and whenever its text
   changes: **Run a Project Command?** shows what it runs and where. A
   project's files can name any program, and it runs as you, with
   everything you may do: allow it only if you trust where the project
   came from. What you allowed is kept in Moonglow's own settings (in
   your configuration folder), each command by the project folder's
   full path, its name and its exact text: never in the project's
   files, which a repository could carry. An `[allowed_commands]` found
   in `moonglow.toml` or `.moonglow/user.toml` is not read (the log
   says so). The same project in another folder asks again. A command
   never runs when a module opens. The question doesn't stop the
   editor: what you change while it is open is asked about (Save, Don't
   Save, Cancel) when you choose **Allow and Run**, before the command
   runs, and the question closes with its project.
3. **Lets the project's files go**: it stops looking at them for changes
   made outside, and closes the module's haks, so that the command may
   write over any of them (Windows refuses to replace a file another
   program has open). Moonglow keeps no other file of the project open.
   Where the game data is still in use, the haks stay open, and the log
   says so.
   A command with `writes = false` leaves the haks open, so the open
   areas aren't drawn again after it.
4. **Runs it** in the project's folder, by the system's shell (`sh -c` on
   Linux and macOS, `cmd /S /C` on Windows, so that a text beginning
   with a quoted program, `"%MOONGLOW_MG%" tlk-alloc "my module"`, runs
   as written), with `MOONGLOW_PROJECT` (the
   folder), `MOONGLOW_BUILDER` (your code, where you have one) and
   `MOONGLOW_MG` set. `MOONGLOW_MG` is the whole path of the `mg` that
   came with Moonglow (`mg.exe` in its folder on Windows, whose installer
   doesn't put it on `PATH`), for a script that runs it: a Git merge
   driver it names, such as `mg merge-gff`.
   Its output comes into the log as it is written (its errors in the
   warning color), and into the window that shows while it runs, which
   keeps to its last line as more comes; a line it has begun and not
   ended (a question, `Continue? [y/N] `) shows there at once.
   **Cancel** stops it, and what it started (a `git` it runs, the
   shell's process group on Linux and macOS, asked to end and then made
   to after two seconds; the shell's tree of processes on Windows). A
   command is over when its shell ends: a program its script leaves
   running (`mg watch . &`, a server) runs on, and what it says after
   the first second is no longer read. The
   log says how it ended: done, or its exit code. **File › Project ›
   Command Output** shows the last command's output afterwards, all of
   it (its last 20,000 lines; the log keeps the rest), how it ended,
   and **Copy**.

   **What is typed.** A command whose table says `input = true`
   reads what you type: a line under its output takes it, and Enter or
   **Send** gives it to the command, as a terminal does (the question's
   line ends there, and what you sent shows after it, grayed, `> y`;
   it isn't put in the log). **Hide** shows dots for a password and
   keeps it out of the output. **End Input** closes the command's input,
   for one that reads to the end of it. Any other command has its input
   closed: a question it asks of its input gets an empty answer at once
   rather than waiting. A program that asks on the terminal itself
   (`ssh`'s passphrase, `sudo`) can't be answered from Moonglow, and
   git is told not to ask there (`GIT_TERMINAL_PROMPT=0`, unless you set
   it yourself), so that it says it can't rather than wait until
   canceled; a password program it is given (`GIT_ASKPASS`, a
   credential helper) is asked.
5. **Reads the project's files again**: the haks are opened again (where
   they were closed), and
   what the command changed is read as any [change made
   outside](#nasher-projects-version-control) is (a file you had changed too waits in
   **Changed Outside Moonglow**), with the project file and the claims
   table.

The menu is there and off for a module without commands (a `.mod`, or a
project whose `moonglow.toml` names none); a command without a text for
this system is there and off.

## Recovering unsaved work

While a module has unsaved changes, Moonglow writes a recovery copy of it
every 5 minutes (Tools › Options › General sets how often, or turns it off). The
copies live in Moonglow's own data folder, never next to the module or in
the game's folders, and are removed when you save or discard the changes.
If Moonglow (or the computer) stops first, the next start offers the copy
in **Recover Unsaved Work**: open it as an unsaved module (with the tabs
it had), then save it where you want. (A copy whose note of where its
module lives was lost with the power is offered too, by its file's name:
recovered, it is a module never saved.) Each copy is a row with when
it was written and **Recover** and **Discard**; Discard deletes nothing
yet but turns the row's buttons into **Confirm Discard**, which deletes
the copy for good, and **Keep**, which leaves it. A copy belongs to the window
that writes it for as long as that Moonglow runs: a second Moonglow
started meanwhile does not offer it, and keeps a copy of its own if it
has the same module open. As in Aurora, open conversations are also backed up as
`<name>.bak` every 5 minutes.

## Module Properties

**Edit › Module Properties** (or the top of the module tree) is a tab
with Aurora's pages and a Variables page, a rail of icons at its left
(each named in its tooltip), the pages standing one after another on
one scroll as a blueprint's do ([the editors](05-blueprints.md#the-editors)):
a page clicked on the rail comes to the top. **OK** and **Cancel** are
at the right end of its header, which shows the module's name.

- **Basic**: name, tag (up to 32 characters, as every tag), and the
  start area and location (the start location marker in the area viewer
  moves it).
- **Events**: the module's event scripts, each with Edit to open it.
- **Advanced**: the starting date and hour, minutes per hour, dawn and
  dusk hours, the experience scale, the starting movie, and **Variables
  (N)…**, which opens the Variables window.
- **Variables**: the module's variables, listed in place and edited
  there, as a blueprint's Variables page is ([Described
  variables](#described-variables)).
- **Description**: the module's description.
- **Custom Content**: the haks the module uses, highest priority first
  (where two have the same resource, the higher one wins; changes apply
  when the module is reopened), and its custom talk table.

Text fields players see (names, descriptions) are localized strings. The
field shows the language chosen in Tools › Options › Language. The **…** button
opens **String Edit**, where each language and gender has its own text, or
a talk-table reference. The fields work as a blueprint's do (what is typed
is kept when the page is left, by the pointer or a key), and so do the
journal's.

## Haks and custom talk tables

Haks listed in Custom Content are searched before the game's own files, in
their order, as the game does: their tilesets, models, 2DA tables and
blueprints appear in the area viewer, the palettes and the editors. Haks
are looked for in the user folder's `hak`, then the game's `data/hk`. A
change to the list (adding, removing, reordering, an undo) takes effect at
once.

**While the game data is still in use.** The haks and the module itself
are layers of the game data, which Moonglow changes when a module is
opened or closed, after edits, before a build or a check, when the hak
list or the custom talk table changes, and on **Tools › Reload
Resources**. Where something still reads the game data at that moment
(an area still being read, a job that is running), Moonglow waits a few
seconds at most. If it is still in use after that, the change is kept
and made as soon as the game data is free. The log says what waits ("The
game data is still in use (read on another thread, or by a job): the
module's haks and resources will be updated once it is free"), the
Status Bar says *Waiting for the game data to be free…* until then, and
the log says "The game data is free again: … updated" once the change is
made. A module closed and another opened meanwhile gets its own haks,
in their order, and none of the last module's: its areas are drawn again
with them. A [project command](#the-projects-commands) that would close
the haks before it runs leaves them open instead, and the log says so.

**A language the game has no letters for.** A hak can have an
`encoding.2da`: a table of the Unicode character each of the 256 bytes of
the game's text stands for, shipped with fonts drawn to match (a Turkish
module gives the bytes of "ð" and "þ" to "ğ" and "ş"). Moonglow reads the
table as the game does and shows and writes the module's text by it:
names, tags, descriptions, conversations, the journal, scripts and the
talk table show the table's letters, and a letter you type is saved as
its byte. A letter the table has no byte for is a "?" (or is refused,
where a field says so). The table must be in a hak on the list: the game
does not read one kept in the module itself. A module without one is
read as ever (Windows-1252; Polish text Windows-1250). Plugins' text
follows the table too, and so does the command line where it is given a
module (`mg set`, `apply`, `find`, `info`, `areas`, `replace`, `dialog-export`, `dialog-import`,
the name `nwsync` publishes, and `gff` and `lsp` with `--module`):
it needs the game install to find the hak. `mg gff` on a file of its own,
without `--module`, is Windows-1252, and a nasher project's sources are
written as its `nasher.cfg` says (`--nwn-encoding`), as nasher's own tools
write them. The game reads a table from the user folder's `override`
too, and so does Moonglow; where a table has no row for a byte, the
letter is the game's language's (a Polish game's Windows-1250).

**The hak list** (Custom Content) has the module's haks numbered from the
top: where two haks have a resource of the same name, the game takes the
one from the hak higher in the list. A hak that is in none of the hak
folders is marked **not found**: the game will not load the module until
it is there, or taken off the list. A module from before the list (1.69)
names a single hak in its own field, `Mod_Hak`: Moonglow and `mg` use
it where the module has no list, and the empty list says which it is. A
hak added starts the list, which is then read in its place, so add that
hak to it too. A hak's name is its file's name, byte for byte: the game
opens the file whose name has the bytes the module names it by, and
converts nothing. A name with a letter outside ASCII (`ñ`) is a byte the
module wrote on Windows (0xF1) and two bytes in a file named on Linux
(UTF-8): to the game, two haks. Moonglow and `mg` show each name's bytes
as Windows-1252, as the game reads them, so a hak whose file was named
`mg_ñhak` on Linux is listed as `mg_Ã±hak`; Add hak… and Add Haks and
Talk Table… write the bytes of the file chosen. Haks named in ASCII
alone load the same everywhere. Nor does the game fold case: on Linux
`MG_PLAIN` is not `mg_plain.hak`, and the module won't load. Moonglow
marks such a row **not found: the file is mg_plain.hak**, and `mg haks`,
Verify and the log say which file is there: rename the file to the
module's name, or take the name off the list and add the file. Windows'
file system (and macOS's, as it usually is) takes a name in another case
for the same file, so there the game finds it, and Moonglow doesn't warn;
a module made there may still not load on a Linux server, so name haks in
lower case. A hak or a talk table named with a folder separator, a colon
or a control character (`../x`, `C:\haks\x`) names no file in the hak or
`tlk` folders: Moonglow and `mg` open nothing for it, wherever such a
path would lead, and say that it is not found and why.
- **Choose** a row with a click; Ctrl + click adds or takes out a row,
  Shift + click chooses from the last one clicked to this one.
- **Move** what is chosen by dragging a row (by its name or the dots
  before it) to where the line shows, with the arrows under the list, or
  with Alt + Up and Alt + Down. Rows chosen together move together. A
  row dragged to the top or bottom edge of a list longer than its frame
  scrolls it, faster the nearer the edge.
- **Remove** takes the rows chosen off the list; so does Delete.
- **The keys** work after a click in the list, with the pointer over it:
  Up and Down choose the row above or below (with Shift, more), Home and
  End the first and the last.
- Each move or removal is one step to undo.
- **Add hak…** lists the haks in your hak folders the module doesn't
  use; a click on one adds it at the bottom. Once it is opened with the
  keys (Down, after a click on its box), Up and Down move along it and
  Enter adds the hak there. A list of more than 30 has a **Filter**
  field above it: open it with a click and type, and only the haks
  whose names hold every word typed stay (case aside). Enter adds the
  first of them, Down goes to the list itself (letters typed there
  still go to the field), and Escape clears the field, then closes the
  list.

**Add Haks and Talk Table…** (Custom Content) attaches downloaded content
in one step. Choose the haks and a talk table wherever they are, or the
archive they were downloaded as, a `.zip`, `.7z` or `.rar` (RAR 4 or 5):
its haks and talk table are taken from it, wherever in it they are, and
there is no need to unpack it first. An archive with a password, or one
volume of a set (`name.part1.rar`), is unpacked first: Moonglow says
so. Put the haks in order (highest priority first). Moonglow copies
them into the user folder's `hak` and `tlk` (asking before replacing
different files of the same names), lists the haks at the top of the
module's list and names the talk table. A window shows how far the copy
is, by its bytes, with **Cancel**: canceled, nothing is copied (each
file is written beside its place and moved there only once all of them
are) and the module is as it was. Undo takes back the module's changes; the copies stay.
`mg attach` does the same from the command line.

A custom talk table (`.tlk`) gives the strings numbered from 16,777,216
up. The game looks for it in the module's haks, then the module, then the
user folder's `tlk` (Moonglow also looks in the game's `data/tlk`, where
the premium campaigns keep theirs). Its feminine table, `<name>f.tlk`, is
looked for the same way. If the game can't find the table the module
names, it won't load the module; Verify reports it. Name it without
`.tlk`, in lower case: on Linux the file's name must match exactly. Its
name is its file's bytes, as a hak's is, and Moonglow shows and writes it
the same way.

### What the module uses of its haks

`mg haks MODULE --usage` says, hak by hak, which of its resources the
module reaches and which nothing does: for cutting a release (or a
player's download) to what is used. In Moonglow, **Check for
Conflicts…** (Module Properties › Custom Content) runs the Hak Pak
Conflict Analysis as a job and shows it as a tab of the Bottom Dock. The
tab has the views **Conflicts (n)**, **Overrides (n)**, **All (n)** and
**Haks (n)**; its **What the Module Uses** button adds a view with the same
(worked out as a job, on the module as it is, unsaved
changes too), and **Copy Report** copies the whole report as text.
Click a column head to sort; after a click in the table, the arrow keys
move the choice and Ctrl+C copies the row. **Close Report** closes the
tab. A line a hak, and one for them all:

```
tdod_p_n2e	129 of 4882 used (80.4 MB of 650.1 MB); 4753 unused, 0 shadowed, 0 not judged
```

With `--json`, every resource used with the module resource whose walk
reached it first (`from`), and the lists of those unused, shadowed and
not judged. The walk starts at every resource of the module and follows
what each names, wherever in the load order that is (a hak's blueprint,
the game's script), and what that names in turn:

- **References**, as Verify follows them: scripts (the compiled script
  and its source), conversations, blueprints (a placed object's too),
  sounds, tilesets, areas, portraits (every size), and a script's
  `#include`s.
- **A script's strings**: a string that is the name of a script,
  blueprint, conversation, sound, music, 2DA, model or texture reaches
  it. What the string is passed to isn't read, so a string that happens
  to spell a name counts. The compiled script is read as well as its
  source, so a hak's script that comes without its source counts too.
- **What a script names by a number**: a visual effect
  (`EffectVisualEffect`, `EffectBeam`: its models, sounds and
  `progfx.2da` effects), an area of effect (`EffectAreaOfEffect`: its
  scripts, models and sounds in `vfx_persistent.2da`, and its visual
  effect), a spell (`ActionCastSpellAtObject` and the
  others that cast one: its icon, impact script, visuals and sounds),
  an item property's spell (`ItemPropertyCastSpell`: its icon and its
  spell) or weapon glow (`ItemPropertyVisualEffect`: its model on every
  kind of weapon) and an appearance (`SetCreatureAppearanceType`: the
  creature's look). The number is read from the compiled script, where
  the compiler has put in every constant's value (`VFX_IMP_HEALING_S`,
  a `const` of an include): a number the script works out as it runs (a
  variable, a sum) can't be, and is counted instead. The report says how
  many calls were followed and how many weren't, and `--json` names each
  script and function not followed (`by_number`).
- **An area**: its tileset (the `.set` and its palette), and of the
  tiles, those the area places, each with its model, walkmesh and map
  image, and the texture a tile's replacement puts on its model
  (replacetexture.2da, where the model has a `replace_tex`); the
  tileset's grass and environment map, and its edge tiles' models, which
  the game draws past the area's edge (every model of
  `<tileset>_edge.2da`, whichever of them the area's edge takes); the
  skybox's models, the loading screen, the ambient sounds and the music
  (with its stingers).
- **An object, as the area view draws it**: a placeable's or door's
  model and sounds (placeableobjsnds.2da); a creature's body (head, body
  parts, wings, tail, what it wears), its portrait and sound set (the
  `.ssf` and its sounds), its footsteps and combat sounds
  (footstepsounds.2da, appearancesndset.2da and the weaponsounds.2da
  sounds of its claws and of each weapon striking it); an item's models
  and their inventory icons (an armor's, its parts' layers, a man's and
  a woman's), a weapon's hits and the model of its **Visual Effect**
  property; armor's parts and cloaks for every gender, part-based race
  and phenotype that has a model of them, as anyone may wear them. A
  part's model comes with the texture the game draws on it, which need
  not be the one its mesh names: the PLT of the part's own name
  (`pme0_chest009.plt` on an elf's chest whose mesh names the human's,
  or on a head whose mesh names none), and a cloak's `cloakmodel.2da`
  texture, also where the cloak lies in an area.
- **A model's own files**: walkmeshes, textures (the DDS or TGA the game
  picks, and a PLT), materials and TXIs and what they name, its
  emitters' models and its supermodels.
- **The scripts the game runs from its 2DAs**, as the module sees them
  (a hak's `spells.2da` over the game's): a spell's impact script, an
  area of effect's three (`vfx_persistent.2da`), the scripts of states
  (`statescripts.2da`), traps', diseases' and poisons' (the columns
  [Unused](09-build-and-test.md#what-counts-as-used) reads), reached from the table.
- **The 2DAs the game reads by itself**: a hak's copy of a table the
  game has (classes.2da, spells.2da…) is used, and so is a table a used
  2DA names in a cell (a class's feat and skill tables, an item
  property's subtypes).
- **What the game shows of a table's rows by itself**, with no script
  naming the row: once the table is used, every row's icon in feat.2da,
  masterfeats.2da, skills.2da, classes.2da, domains.2da, racialtypes.2da,
  effecticons.2da and iprp_spells.2da, and in spells.2da every spell's
  icon, its conjuring, casting and projectile models and their sounds.
  So a hak's new feats' and spells' icons and visuals are used with its
  `feat.2da` and `spells.2da`. (Not appearance.2da or placeables.2da:
  a row there is used by the object that has it.)
- **What players choose at character creation**: for the player races
  (racialtypes.2da's `PlayerRace`), each gender and the phenotypes the
  creation screen offers (ruleset.2da's `CHARGEN_ENABLED_PHENOTYPES`:
  normal and large, unless a hak changes it), every head and the body
  parts the screen offers: part 1 of each, and part 2 of the chest,
  biceps, forearms and shins (its tattoos; the same for every race, and
  read from no table), each with its texture as above; those races' portraits and the players' voice
  sets (soundset.2da's type 0).

Each hak resource is then **used** (reached, and this hak's copy is the
one the game loads), **shadowed** (a hak higher in the list, or the
module, has it: this copy is never loaded), **not judged** or
**unused**. Not judged are what the game reads by itself other than its
2DAs (a 2DA of a hak's own that nothing names, which a script or a
server extension may read; GUI, fonts, shaders a material doesn't
name, palettes, NUI windows) and a hak's replacements of the game's own
resources other than 2DAs, which the game's own content may use. Not
followed at all: a number a script works out as it runs (above). A
hak's body parts past those the creation screen offers (a chest 3, a
phenotype it doesn't offer) are used only where the module's creatures
or items wear them: one a script gives (`SetCreatureBodyPart`) shows as
unused. A script's string that spells a name counts as a use
of it, whatever the string is for: a release cut keeps too much rather
than too little. The game is taken as a player has
it: the user's `override` and `development` folders are left out, the
haks are found where the game finds them. On The Domains of Dread's
module and 143 haks (29.5 GB) it takes about 5 seconds.

### The talk table editor

**Tools › Talk Table** (or **Edit…** beside Custom TLK) edits the
module's talk table. Its header holds **Find** and **Go to**, then **Add
Line**, **Remove Last Line** and **Save**, then **Find References**; at
its right **Only lines with text**, **Export** (CSV and JSON) and **More**
(**Import CSV…**, **Import JSON…**, **Open File…**, **New File…** and,
where another table is shown, **Module's Table**); then **OK** and
**Cancel**, or **Close** for a table only looked at. In a narrow editor
the commands lose their words, then go into More, Find and Go to last.

The chosen line's fields are the Right Dock's **String** panel, what
names it its **References** panel and the table's own facts its **Talk
Table** panel (in its window's right pane where the editor floats; in one
tab bar of the three in a window under 1400 points):
- **The lines** are listed under a header row (StrRef, Text, the
  feminine text where there's a feminine table, Sound) by the StrRef the
  game knows them by (16777216 and up), only the lines in sight laid out:
  a table of a hundred thousand lines scrolls as one of ten. **Find**
  finds lines by words or by StrRef (the table's own numbers: a custom
  table's from 16777216, `dialog.tlk`'s from 0); in a long table it looks through
  them a part at a time, the window going on, the lines found so far
  listed, and what you type meanwhile begins it again. **Go to** takes a
  StrRef or a line's number: press Enter and the list goes to that line,
  among all the others, and it is chosen.
- **Choosing a line:** click anywhere on its row. The keys are the
  list's from then: Up and Down (Page Up and Page Down, Home and End)
  choose a line, Enter or a double click goes to its text in String, and
  Escape leaves the list. The Status Bar says them, and how many lines the
  table has.
- **String** shows the chosen line's **Text** (**Text (masculine)** and
  **Feminine** with a feminine table), its **Sound** and the sound's
  **Length (s)**, each typed in and set as you type: each burst of typing
  is one step of Undo, a burst ending where you leave the field, choose
  another line, or Undo or Redo. A text longer than its box scrolls in it. The copy
  button at the panel's header copies the line's StrRef, to put in a 2DA
  or a script. What you type stays with its line: choose another line, add
  one or remove the last, and the field you typed in goes with its own
  line.
- **References**: its **Find References to Line N** (or **Find
  References** in the header) lists where the module names the chosen
  line, as does a number typed in the References
  tab's field: its blueprints', areas', conversations' and journal's
  strings, a palette's category, a soundset's entries, its 2DAs' cells in
  the columns known to hold a line, and a script's call with the number
  written in it (`GetStringByStrRef(16777300)`, `SpeakStringByStrRef`,
  `FloatingTextStrRefOnCreature`, `SendMessageToPCByStrRef`'s second
  argument, `SetTlkOverride`…; a number kept in a variable or a constant
  isn't followed), each a link that opens it, and the cells of the
  module's haks' tables that name it. It looks on a thread of its own:
  the window goes on, and choosing another line stops it.
- **Talk Table** says how many lines the table has, its language (where
  a nasher project keeps it in several languages, the box there chooses
  the one edited, with no unsaved changes), whether it has a feminine
  table and its file.
- **Add Line** adds one at the end. **Remove Last Line** removes only the
  last, since removing another would renumber the lines after it.
- **Undo** and **Redo** are the Top Bar's (and Ctrl+Z and Ctrl+Y) after you
  last worked in the editor or its panels, with the pointer over them, or
  with the list's keys. (The table is a file of its own: elsewhere, Undo
  is the module's: see Undo and redo in
  [The main window](02-main-window.md#tabs-and-windows).)
- **Export › Export CSV…** writes the lines to a file for a spreadsheet or
  a translator: each line's StrRef, text (and feminine text), sound and
  sound length. **More › Import CSV…** reads such a file back: each row
  sets the line of its StrRef, which keeps what the file has no column
  for; rows past the table's end add lines. Nothing changes unless every
  row can be read, and one Undo takes the import back.
- **Export JSON…** and **Import JSON…** do the same with the JSON that
  neverwinter.nim's `nwn_tlk` writes and a nasher repository keeps: the
  table's language and the lines that have text or a sound, each with
  its `id` (the line's number in the table), written as `nwn_tlk
  --pretty` writes them. (A nasher project's own table is edited where
  it is: see [nasher projects](#nasher-projects-version-control).) An
  import sets the lines the file has and
  leaves the others; the feminine table is a file of its own there and
  is not touched. (A line's sound length is `soundLen`, as `nwn_tlk` has
  it; a file that names it `soundLength` is read too.) From a terminal: `mg tlk-export` and `mg tlk-import`.
- **Only lines with text** leaves the empty lines out of the list, for a
  table with reserved ranges. The selected line stays selected: switch it
  off again and the list is at that line, with the empty ones after it
  to fill.
- **Open File…** edits a `.tlk` file anywhere (with its feminine table,
  if a file named with an `f` after its name is beside it) and **New
  File…** makes an empty one: with or without a module open. **Module's
  Table** goes back to the table the module names.
- **Saving**: **Save** saves the table, as does saving the module; **OK**
  saves it and closes the editor, **Cancel** closes it.

**Closing the tab** with lines changed in the editor and not saved asks
first, as a hak's or a 2DA's tab does: **Save**, **Don't Save** or
**Cancel**, once, whichever way it closes (its ×, Ctrl+W, the tab menu's
Close, Close Others and Close All, the floating window's close button,
and the header's Cancel or Close), also while `dialog.tlk` is shown over
the table (the question names the table behind it, which Save saves).
For the module's own table the question says
that **Save** puts its lines into the module, whose Save writes them;
**Don't Save** takes back the lines changed in the editor. Lines typed
for the module's fields in other editors alone (a blueprint's name) are
not asked about: they stay, and the module's Undo takes them back.
Closing the module, opening another and quitting ask the module's own
question alone, which counts the talk table's lines.

With no talk table, the editor says so, and the Talk Table panel's
**Module's Table** section makes one: type its name in **New talk
table**, check **With a feminine table** if you want one, and
**Create** makes it in the user folder's `tlk` and names it in Module
Properties. Its name,
as every name Moonglow makes for a resource (a new tileset, a hak's file,
a line's sound, here or from a plugin), is 1 to 16 letters, digits, `_`
and `-`, kept in lower case: the game takes more (any 16 characters), but
the name is a file's too, on every system. A table
kept in the module (a `.tlk` among its files) is edited there and saved
into it: its Save puts it into the module, and the module's Save writes
it. A table in a hak, or one the game ships (a premium campaign's, in
`data/tlk`) or a Workshop item's, is shown read-only (String says where it
is): change it where it is built.
A nasher project's table kept as JSON is edited in its file.

**The game's own `dialog.tlk`** opens read-only in the Talk Table tab: its
row in the Resources panel (`dialog.tlk`, in the layer `lang:en`, the
language the game data is read in) or "dialog.tlk" in Quick Open. With the
tab already open, it comes forward showing `dialog.tlk`; the module's table
waits behind it as you left it (its unsaved lines, Undo steps, chosen line
and what you typed), and **Module's Table** in the header's More brings it
back (where a file opened with Open File… waits behind it with unsaved
changes, it brings that file back instead, as its tip says). Every other
way to the talk table, Tools › Talk Table, Module Properties' Edit… or
New… and a 2DA cell's Talk Table, shows the module's table. While
`dialog.tlk` is shown, Undo and Redo are the module's own, never the
waiting table's; the module's Save (Ctrl+S) still writes the waiting
table's unsaved lines, and closing the tab asks of them first, as
above: the dot on the tab's title is the sign that some are there. A Find References look under way in the module's table carries on,
its result there on your return. The Talk Table panel names the table shown. It is
the table the game data reads: the install's `lang/<language>/data/
dialog.tlk` (the masculine one: Moonglow shows a line by the masculine
table, as Aurora does), not a copy in the user folder or `override`. Its
lines are numbered by their own StrRefs, from 0, as 2DAs and the game's
files name them (line 18608 is StrRef 18608). Nothing changes it: Add
Line, Remove Last Line, Save and the imports are off, String's fields
are read-only (their text can be chosen and copied), the header's end
has Close alone and the Status Bar says "112228 lines, read-only". Find,
Go to, Only lines with text and the exports work as in the module's
table, by its own numbers; References looks through the module and its
haks, not the game's own 2DAs (the panel says so). Undo with it in front
is the module's: the table has no steps of its own. One copy of its
112,228 lines is made as it is shown, shared from then on, and let go
of as the tab shows another table or closes; the tab does not remember
`dialog.tlk` across a restart (as it does not remember a file opened with
Open File…). A hak's own resource named `dialog.tlk` is listed
in the Resources panel beside it and opens as the hak's resources do:
the game reads its talk table from the install alone. Where the module has no talk table of its own, its
Talk Table panel holds Module's Table too.

**Move to Talk Table** in the String Edit window (the **…** beside a name
or description) adds the text to the talk table as a new line and puts its
StrRef in the string in place of the text; the line is added with the
window's **OK** (Cancel adds nothing). That's for translations, and
for text a server sends many times. The line is the next free one of the
project's lines for typed text (below), at the table's end without them.
It is not offered for a string with text in another language too: the
game shows any text of a string's own before its talk-table line, to
every player; remove the other language's text first.

### Text typed into the talk table

Aurora writes the text you type into a name or a description into the
file. A persistent world translated, or one that keeps its text in one
place, wants it in the talk table instead. With **Tools › Options › Language ›
Put text typed into the talk table** on (off by default), or the
project's `[talk] typed = true` (below), text typed becomes a line of
the module's custom talk table and the field names it by its StrRef:

- **Which fields:** every Properties tab's names and descriptions
  (blueprints, placed objects, areas, Module Properties, the journal), a
  creature's random name, and a conversation line's text, typed in the
  editor or in Input Text. String Edit keeps every language's text as it
  is written (its **Move to Talk Table** moves one), as do the GFF
  editor, imports, pastes, wizards and plugins.
- **What it becomes:** a new line with the text (and, where the module
  has a feminine table, the same text there, or the string's own
  feminine text), at the next free line of your lines (below). The
  field's StrRef is the line's (16777216 and up) and its own text in the
  table's language goes: the game reads the line. The log says which
  line. Several objects edited together take one line. Text typed again
  later is a new line: a line keeps its text, so that an item a player
  carries never comes to say another; change a line everywhere it is
  named in the talk table editor.
- **A text the table has already:** Moonglow asks: **Use Line N** (the
  field names that line), **Add a Line**, or **Keep in the File**
  (Aurora's way, for this text). Tools › Options › Language can say Use that
  line or Add a line without asking. The question stops the editor
  until it is answered (Escape keeps the text in the file), and a
  second such text set meanwhile is asked about after it.
- **Undo** takes the field and its line back together, and Redo puts
  both back. A line changed in the talk table editor since is left as it
  is; Redo whose line has been given another text since says so and
  does nothing. The talk table editor's Cancel drops its own changes and
  keeps the lines typed for the module's fields.
- **Saving:** the table is saved with the module. Where it can't be
  (its file can't be written), the module isn't saved either, and the
  log says why: its fields would name lines the table hasn't.
- **Kept in the file**, with a note in the log once: where the module has
  no custom talk table, or one of a hak's; where a nasher project keeps
  the table in several languages (a line in one would be empty in the
  others); text typed in another language (Tools › Options › Language) than the
  table's; a string with text in another language as well, since the
  game shows any text of a string's own before its talk-table line, to
  every player (`engine_tlk`); and where your lines are all used.

**A team's word:** `[talk] typed = true` in the project's file turns it
on for everyone who opens the module, whatever their own switch says,
and `typed = false` off; Tools › Options › Language shows the project's word,
its switch greyed for that module, and keeps the builder's own for
modules whose project doesn't say. A builder can't turn it off for
themselves where the project turns it on: a team's text is then all in
the talk table, as it asked (one builder's names written into the file
would be the ones a translation misses).

**Your lines** are the project's, in its [project file](#the-project-file-moonglowtoml):

```toml
[talk]
typed = true                        # on for everyone (else each builder's Options)
lines = "100000-149999"             # the lines typed text takes (0 is StrRef 16777216)
map = "tlk/strings.strrefs.json"    # mg tlk-alloc's map: the lines it gives keys are never taken
[talk.builders]                     # each builder's own part, by their builder code
ab = "100000-109999"
cd = "110000-119999"
```

**Module Properties › Custom Content › Typed text lines** sets `lines` (written
into the project's file, the rest of it kept as written), says which
builders have parts of their own, and the next free line with how many
are left. Without `lines`, a line is added at the table's end. The next
free line is the first of your lines that is past the table's end or
empty, and not one [`mg tlk-alloc`](11-command-line.md#strings-by-name)'s
map names. A builder with a part of their own takes from it alone; one
without takes from `lines` past every builder's part. So two builders of
one project, each typing in their own checkout, never give one line two
texts; and `mg tlk-alloc` passes over the project's lines for typed text.
**Verify** (`talk-range`) warns when a tenth of your lines is left (an
error when none is), when the map's lines lie inside the range, when two
builders' parts share lines, and when the others have parts and you have
none.

**Resources in haks**: when the module and a hak have the same resource,
the hak's wins in the game. Moonglow warns in the log when you add such a
resource, or one that replaces the game's own (Tools › Options › General). The same
warnings come however the resource arrives: made in an editor, imported,
copied from the palette or renamed. An import that brings many says the
first few and how many more.

## The hak editor

**Tools › Haks** opens a hak: **New Hak**, **Open Hak…** (a `.hak` or an
`.erf`), or **Build Hak from Folder…**, which makes a new hak from a
folder's files, subfolders included, to look over and save.

- **The header:** **Add Files…** and **Add Folder…** (their icons, at the
  left), **Remove (N)** (the resources selected), **Extract…**,
  **Extract All…**, **Find** (by name, or by type with a dot: `.mdl`;
  Ctrl+F with the pointer over the editor), **Compile Models**, **Save**,
  **Save As…**, **More** (Update from Folder, **Rename…** of the one
  selected, **Edit Table** of a 2DA selected) and, at its end, **OK** and
  **Cancel**. Where the editor is narrow, the buttons show their icons
  alone (their names in their tips), then move into More; Find, Save and
  Save As… last.
- **The notice** under the header says what to know before saving: a hak
  of the game's own (Save As… keeps your changes in a copy), and
  resources that would start past 2 GiB, which the game can't read.
- **The table:** every resource with its type's icon, its name, its type
  ("Model", "Texture", "Table"…), its size and, for files just added,
  the file it comes from. A click on a column's head sorts by it (its
  arrow says which way; again, the other way; Size runs largest first).
  Click to select, Ctrl+click to add to the selection, Shift+click to
  select from the one clicked last to this one; right-click for
  **View**, **Edit Table** (a 2DA), **Rename…**, **Extract…** and
  **Remove**. With the table clicked (or reached with F6, or with Down
  from **Find**, which chooses its first row), Up, Down,
  Page Up, Page Down, Home and End choose a resource and Enter views it,
  the table outlined while it has the keys;
  the selection stays with its resources through a sort, Find, an add and
  a remove. The Status Bar shows the hak's count and size, how many are
  selected and, with the pointer over the editor, its clicks.
- **Preview** (the Right Dock): the resource chosen: the one clicked (or
  Ctrl+clicked) last where it is selected, the start of a Shift+click run,
  else the first of those selected by name: a picture (a TGA or DDS;
  a PLT in each layer's first color) with its size (a large one read
  while the window goes on, "Reading the picture…" meanwhile), a sound
  with **Play** and **Stop** (a `.bmu` holding a WAVE is marked as one
  the game does not play; it stops when another resource is chosen,
  when another Play anywhere starts, or when the Preview is no longer
  shown: closed, folded, another tab or module in front, the hak
  closed), both with the viewers the read-only tab shows them with, a
  2DA's rows and columns as the resource browser shows them, a GFF's fields, a text file's text, else
  its first bytes. A model is drawn in 3D, paused until its **Play**,
  with its facts under it (compiled or text, size, nodes, faces,
  vertices, textures, animations, supermodel): where the game reads this
  hak's copy (the hak is one of the module's, saved as it is), as the
  game reads it, and the header's **Open the Model in a Tab** shows it in
  a tab of its own; otherwise (a hak the module doesn't list, or changed
  and not saved) from the hak as it is now, its supermodels and textures
  from the hak first, then from the module's haks, the module and the
  game. A model that can't be read shows as its text, or why. The
  header's **Close the Preview** puts the resource away until another is
  chosen; **View** or a double click shows it again (the Right Dock
  unfolded on the Preview).
- **Details** (under the Preview; in one tab bar with it in a window
  under 1400 points wide): the hak's **File**, its **Contents**
  ("2706 resources, 183.8 MB"), what it was **Built from** with **Update
  from Folder**, and its **Description**, the hak's own note for people
  (the game doesn't show it): set when you leave the field, save, close
  the hak or bring another hak to the front, one step to undo. While it
  is typed and not yet set, Undo sets it and takes it back, and there is
  nothing to redo.
- **The Outliner** (the Left Dock, also with no module open) lists the
  hak's types with how many of each, the most first (as many: by the
  type's number). A click on a type finds it (Find `.mdl`: the table
  lists that type alone, its row marked); a click on it again puts back
  what Find held before (also after choosing another type first). Typed
  over meanwhile, Find is yours: nothing is put back over it. Its keys: Up, Down, Page Up, Page Down, Home and
  End, Enter to find the type, letters to go to a type by its extension.
- **Compile Models** compiles the hak's models kept as text (ASCII),
  each against its supermodel from this hak, the open module's haks or
  the game, as one step to undo (a hak of many models takes a while:
  the window shows how far it is, and Cancel leaves the hak as it was). A
  model that doesn't compile, has errors Verify Module would name, or
  whose supermodel isn't found stays as text, and the log says why.
  (`mg pack --compile-models` does the same for a folder.) The game
  reads models as text too: compiling makes them smaller and quicker to
  load.
- **Update from Folder** (More, and Details): a hak built with Build Hak
  from Folder remembers the folder (from one session to the next, once
  saved): Update from Folder takes the folder's files again in place of
  the hak's, as they are now, as one step to undo. What the hak has and
  the folder has no file of (a file added by hand, or from another
  folder) is taken out, and the log names it: **Undo** puts it back.
- **Adding:** **Add Files…** and **Add Folder…** add files. Where the hak
  already has some of them, it asks first, listing them, as Aurora's hak
  editor does: **Replace** them, **Skip Those** and add the rest, or
  **Cancel**. A file the game couldn't read by its name is left out, and
  the log says why: a name over 16 characters (other hak tools silently
  cut it short), or a type the game doesn't know. Hidden files,
  `Thumbs.db` and `desktop.ini` are skipped.
- **Extracting:** **Extract…** and **Extract All…** write resources as
  files into a folder. Where the folder has some of the files already
  (the folder the hak was built from, its files edited since), it asks
  first, listing them: **Replace** them, **Skip Those** and write the
  rest, or **Cancel**. The files are written while a window shows how
  far it is, with **Cancel** (those written by then stay).
- **Undo** and **Redo** are the Top Bar's (and their keys), with the
  pointer over the editor, its Preview, Details or the Outliner, or the
  table holding the keys: the hak's steps, not the module's.
- **Saving:** **Save** writes the hak beside the old one, one resource at
  a time, then moves it over the old one. A hak of gigabytes needn't fit
  in memory, and a failed save leaves the old one whole. The hak
  editor's Save and Save As… show how far the save is, with **Cancel**,
  which leaves the old one as it was; so do its **OK** and the **Save**
  of the question a closed tab asks, which close the tab once the hak is
  written. One that could not be written (a file added that has gone
  from disk since, a folder that can't be written to) stays open and
  says why, under the editor and in the question, which its **OK** then
  asks: **Save** again once the cause is put right, **Don't Save**, or
  **Cancel** (Undo or **Remove** of what was added says no more of it
  either). Closing Moonglow's window, File › Exit and File › Close
  ask of each changed hak by its name, and then go on. The hak editor
  itself reads all of a hak past 2 GiB: extract the resources past the
  mark, or remove the others and use **Save As…**, to split it in two.
  Saving the module saves open haks too (Ctrl+S is the module's Save):
  the module is written at once, and each changed hak after it, in turn,
  with the same window and **Cancel**. What the save was for waits for
  the haks: Test Module (and a project's pack), File › Exit, File ›
  Close or opening another module go on once they are written, and the
  plugins hear of the save then. A hak that could not be written, or
  whose save was canceled, stops it there: its question is asked (saying
  why, where it failed), and **Don't Save** goes on. A second save asked
  for while a hak is written is refused, and the log says why.
- **Reloading:** saving a hak the module uses reads it again.
- **The game's own haks** (in its `data/hk`, also when opened through a
  folder that is a link into the game's) aren't written: **Save As…**
  keeps your changes in a copy.
- **In a window of its own**, the hak brings its Preview and Details at
  the window's right and its types at its left (folded to a strip where
  the window is narrow).

Closing a hak with unsaved changes asks first: **Save**, **Don't
Save** or **Cancel**.

## The 2DA editor

A 2DA is edited where it lives, and the game's own tables are never
changed:

- **A table of one of the module's haks:** open the table in the
  resource browser (the Left Dock's Resources tab, or Tools › Resource
  Browser; its name in the Name field) and choose
  **Edit… › The Table of *name*.hak**: the hak opens in the hak editor
  and its table in the 2DA editor. (Or, with the hak open in the hak
  editor already, right-click the `.2da` there and choose **Edit
  Table**.) Save puts the table into the hak (a step of the hak's own
  Undo); the hak's own **Save** writes the file, and **Tools › Reload
  Resources** shows the module the change. The game's own haks are not
  offered.
- **The module's table, or a copy of any table the game reads:**
  **Edit…** in the resource browser also offers the module's own table
  as it is, or a copy in the module, in a hak open in the hak editor, or
  in a file. A copy is not there until it is saved.
- **A project's or a folder's tables, and a file anywhere:** **Tools ›
  2DA File…** lists the module's own 2DAs and every `.2da` file of its
  nasher project or module folder, whatever folder each is in (a hak's
  sources kept in the repository too), with a name to find them by;
  Enter opens the first listed. **Browse…** there takes a file anywhere
  else (an `override` or `development` folder); with no module open, it
  is asked for at once.

The table is a grid: the column names stay at the top and the rows'
numbers at the left as it scrolls. Over it is the editor's header: at
the left **Save**, **Add Row** with its count beside it, **Empty Row**,
**Delete Row** and **Add Column…** as icons, then **Find** and **Go to**
and, where some are, **N cells are wrong**; at the right **Values as
names** (where a description names values) and **Strings as text** as
icon toggles; then **More**, which holds **Save As File…**, **Take
Rows…**, **Compact**, **Show Hidden Columns** and **Reset All Widths**;
and **OK** and **Cancel** at its right end. In a narrow window the
header's buttons lose their words and then go into More, Find, Go to and
Save last of all; OK and Cancel never do.

The selected cell is the Right Dock's **Cell** panel, the row's users its
**References** panel under it (one tab bar of the two in a window under
1400 points wide), and the table's columns are the **Outliner**'s, under
the Left Dock's tabs (with no module open, the Left Dock holds the
Outliner alone, its fold button at the end of the Outliner's header). A
table opened in a window of its own (Open
editors: As Floating Windows) keeps them in its window: Cell and
References at its right, the columns at its left where the window has
the room beside the grid, else folded to a strip at the grid's left
whose icon unfolds them over it. The Status Bar says how many cells are
selected (where more than one), the table's rows and columns and where
it is kept (in the module, in a hak, in a file), and the grid's keys
while it has them: **Enter** Type, **Shift + Click** Select to,
**Delete** Empty, **Ctrl + C** Copy, **Ctrl + V** Paste, **Tab** Next
column, **F5** Bookmark, **Esc** Leave grid. The grid has its keys while its table is the
editor in front of the window, the one pressed last: a press in another
editor (of the main window, or a floating editor's window), in a dock's
panel or in a dialog takes them away, and a click on a cell gives them
back. The cell with the keys is filled in the accent color and ringed;
cells chosen with it are tinted, and the column's name over it is in the
accent color. The row of that cell is banded across the grid, in a
shade of its own between hairlines, and its number at the left is
brighter; while several cells are chosen, the band stays on the
row of the one with the keys.

- **A click** selects a cell; a double click, Enter or F2 types into it,
  and a letter or digit typed begins typing in its place, as in a
  spreadsheet
  (Enter keeps what was typed and goes to the row below, Escape leaves
  the cell as it was); Delete empties it (`****`). The arrow keys, Tab,
  Page Up and Down, Home and End move from cell to cell.
- **Several cells** are selected as a rectangle: Shift and the arrow
  keys, Shift and a click, or a drag over the cells (past the grid's
  edge, it scrolls on that way). Delete empties them
  all in one step.
- **Ctrl+C** copies what is selected, **Ctrl+X** empties it too, and
  **Ctrl+V** pastes cells from the selection's first cell on: text with
  a line for each row and tabs between cells, as a spreadsheet copies
  them, so rows go from one table to another (or to and from a
  spreadsheet). Rows are added at the end where the paste runs past it;
  where the table has fewer columns than what is pasted, the first ones
  that fit are taken. While **Find** narrows the rows, a paste goes into
  the rows shown, a line each from the cursor's row on (what was cut
  from them goes back into them, and the rows between are left alone);
  one with more lines than there are rows shown from there is not
  pasted, and says so: clear Find first.
- **Add Row** puts an empty row at the end, or as many as the number
  beside it says (padding, up to the row your own begin at), in one
  step. No row is put between others.
- **Empty Row** empties the selected row, which stays: the rows after it
  keep their numbers. **Delete Row** takes it away, and every row after
  it is then one number lower. A row's number is what other tables,
  blueprints, areas and scripts know it by, and nothing is changed to
  follow: delete a row others come after only in a table whose rows
  nothing names yet (**Find References to Row** shows the tables,
  blueprints, areas and scripts that do), and empty it otherwise.
- **A column's width** is set by dragging the edge at the right of its
  name (the pointer turns into a double arrow over it); a double click
  there makes the column as wide as its widest cell of every row (not
  only those a Find shows), as a spreadsheet does. Widths are kept
  between runs, for the table where it is: the module's
  `appearance.2da` by its name (the game's own, read in the resource
  browser, shows the columns as wide), a hak's by the hak and its name
  and a file's by its folder, so two haks' `custom.2da` keep widths of
  their own (a table given none takes those of its name). **Reset
  Width** and **Reset All Widths**, on a column's right-click menu, put
  one column or every column back to the width it began with. The
  resource browser's **From** column (the layer a row comes from) is
  widened as the others are.
- **Hide Column**, on the same menu, takes a column out of sight while
  the table is open (its cells are kept and saved, and the arrow keys
  pass over it); the column's **eye** in the Outliner does the same, and
  shows it again. **Show Hidden Columns**, in the header's More (it says
  how many: "Show Hidden Columns (2)") or the eye on the Outliner's
  header, brings every one back.
- **Add Column…** adds one at the end. A column is moved by dragging
  its name onto another column's (a line shows where it will go), or by
  **Move Left** and **Move Right** in the menu a right click on its name
  opens; its cells go with it. The same menu renames the column or
  removes it, with its cells (Undo puts it back where it was).
- **Undo** and **Redo**, the Top Bar's and Edit's, and their keys
  (Ctrl+Z, Ctrl+Y, Ctrl+Shift+Z, or those set in Tools › Options › Keyboard),
  take the table's steps with the pointer over the editor or its Cell
  and References panels, or the keys in its grid, its Cell panel or its
  columns in the Outliner (after a click there): a paste, a typed cell
  or a value set in the Cell panel, not the module's last change. The
  editor has no Undo and Redo of its own.
- **Find** narrows the rows to those with the text in any cell (Ctrl+F
  with the pointer over the table goes to it, Escape clears it); **Go
  to** takes a row's number, Enter going there.
- **Bookmarks** mark rows to come back to. A click on a row's number at
  the left, or **F5** in the grid, bookmarks the row or takes its
  bookmark off; a bookmarked row has the bookmark mark, in the accent
  color as in the script editor's margin, before its number. With the keys in the grid, **Ctrl+F2** goes to the
  next bookmarked row and **Ctrl+Shift+F2** to the one before, round from the last to the first
  (a Find that hides the row is cleared; Tools › Options › Keyboard sets
  other keys, under 2DA Editor). A bookmark stays on its row, not on its
  number: a row deleted above it, a row deleted and put back by Undo,
  rows added and taken back, and Redo all carry it along, and a
  bookmarked row deleted takes its bookmark with it until Undo brings
  both back. Bookmarks are kept while Moonglow runs, for each table (a
  table closed and opened again has them), and are never saved: the
  next run begins with none. A table read in the resource browser,
  which cannot be changed, is bookmarked the same way, with the same
  keys, but has no list of them.
- **The Outliner** lists the table's bookmarks over its columns, in a
  group of their own, **Bookmarks** and how many (a quiet row with 0
  where there are none): each row's number and its label, and a click
  goes to that row. Its keys are the columns' (after a click there): Up
  and Down from row to row and on to the columns (Up from the first
  column comes back to the bookmarks), Right and Left open and close
  the group, Enter goes to the row, Home goes to the group's row and End
  to the last column.
- **The Outliner** lists the columns in their order, each with its
  kind's icon and words ("any of 7 flags", "a talk-table string's
  number") and its eye. A click on a column goes to its cell in the row
  selected and gives the list the keys: Up, Down, Page Up, Page Down,
  Home and End move along the columns, Enter goes to one, letters typed
  go to a column by its name, Escape hands the keys back; F6 stops
  there. The seam over it is kept apart from the one beside an area or a
  conversation.

**Cells are checked as you type**, as Verify Module checks a hak's
tables: a cell that names a row of another table which isn't there or
is blank (a feat's required feat, a spell's feat, a package's class, a
class's requirement by its kind, and the like), a table which isn't
there (a class's feat list; with the game's data), or a talk-table
string that isn't, is outlined in red and says why under the pointer
(a cell as the game's own copy has it, wrong there too, is the game's
and is not: seven appearances name footstep 30 of 18); the count in the header goes to each in turn.

**The Cell panel** shows the selected cell by what its column holds
(where several cells are selected, the one with the keys, filled and
ringed, as the board draws it; Delete, Ctrl+C and Ctrl+V in the grid act on all of
them). Its **Value** is the cell's text, typed in: Enter, Tab or a click
elsewhere sets it (one step), Escape lets it go; what is typed is kept
by its cell, so a row taken away above it (an Undo, a change made
elsewhere) carries it to the cell's new place, and where the cell itself
is gone it is let go of, never put in the cell that took its number.
Under it is the column's name and its kind in words, and its choosers:
a list's values and a flags column's flags as one list of rows, each
with its value, in a frame a few rows high that scrolls (a list of
hundreds of values keeps the panel short). Tab stops on the list once;
then Up, Down, Page Up, Page Down, Home and End move along it, letters
typed go to a value by its name, and Space or Enter (or a click)
chooses a value or checks a flag; a talk-table string as its text (**Strings as
text** shows them so in the grid too), a row of another table as that
row's name, with a list to choose another from, and a model (an
appearance's `RACE`, a
placeable's `ModelName`, a door's) as whether the game has it and
which layer it is read from, or that there is no model of the name in
the game, its haks or the module; **Choose Model…** lists the models the
game reads, found by a part of the name, and one clicked goes in the
cell. (A model is checked for the cell chosen, not for every row: the
game's own tables name models it never shipped.) A talk-table string's
cell has **Choose String…**, the strings of the module's talk table and
the game's `dialog.tlk` found by a part of their text (the module's
first; one clicked goes in the cell), and **New Line…**, which puts in
the cell the number (16777216 and on) of a new line of the module's own
talk table holding the text typed. The line is added as the table is
saved (its OK, or the module's Save), where a cell still names it:
Cancel with Don't Save adds none. Until then the cell shows it by its
text, and the talk table, once it has the line, saves it with its own
Save or the module's.

**Find References to Row** lists the cells, in every table the game
reads, of the columns known to name a row of this table, and the
module's own places that name it: the fields of its blueprints, areas
and placed objects that hold a row of the table (a creature's
appearance, classes, feats, spells and skills, an item's base item and
its properties' subtypes and values, a placeable's or a door's
appearance, an area's music and load screen), and its scripts' lines
that do, by a constant of `nwscript` that stands for the row
(`SPELL_FIREBALL` for row 58 of `spells.2da`, `FEAT_`, `CLASS_TYPE_`,
`APPEARANCE_TYPE_`, `VFX_`…) or by `Get2DAString` of the table at the
row (its number written, or a constant). A click on one of the module's
goes there. That is who would be left pointing at nothing if the row
were emptied; a script that works a row out as it runs is not found.
It is the **References** panel's (its header names the row): it looks
on a thread of its own, saying **Looking through the game's tables and
the module…** meanwhile while the window goes on, and stops where
another row is chosen or the table changes; it lists **In the game's
tables** and **In the module**, each with its count, or says that
nothing names the row.

**Take Rows…** is for a table that hides another copy of itself (your
hak's `appearance.2da` over another hak's, or over the game's). It lists
the rows the other copy has and yours lacks, and those it has
differently; against a copy that has one below it, it tells the rows
only the other changed from those you both changed. Check rows one by
one, or all of a kind with the **New** (those yours lacks) and
**Differ** (those it has differently) boxes; **Clear Selections**
unchecks them all. A row you both changed has **Cells…**: under the list,
each cell that differs, with whose change it is (**changed there**,
**changed here** or **changed in both**), to check the ones to take from
the other copy, leaving the rest as yours has them. **Take** brings each
checked row in whole, and each cell checked alone, as one step.

Saving lays the table out as its file was: columns in line as wide as
there (wider where a cell needs it), or, with **Compact** checked, with
one space between cells (a smaller file with less for the game to pass
over as it reads, where columns in line are easier to read and to copy
from); its rows' labels as the file has them (the game passes over
them: a builder's `Sword` stays `Sword`; a row added is numbered), tabs
between cells where the file had tabs, and its line ends. The box
begins as the file was (one space or one tab between its cells:
compact), and checking it is a change to save: the table is then laid
out anew. A row of empty cells at the end is a row, as the game counts
it, and is written; blank lines after the last row are not rows. `mg
2da-diff -o` and its edit file write a table so too, as table A (or B,
for an update) is laid out.

**A table changed where it was read from** while it is open (the
module's Undo taking its save back, the hak's table replaced, the file
changed by another program) is read again, as it is now, where nothing
in the editor is unsaved; with something unsaved, the editor says so
over the table, and Save writes the editor's table over the other.

At the header's right end are **OK** and **Cancel**: OK saves the table
and closes its tab; Cancel closes it without saving (what was set in
its Cell panel too), asking first where there are unsaved changes
(**Save**, **Don't Save** or **Cancel**), as the tab's close button
does (a table's changes are its own, and the module's Undo does not
bring them back).

### A table's description

A table of your own (a spawn table, a treasure table, a table an AI
reads) can say what its columns hold, in a file of text beside it:
`loot.2da.toml` beside `loot.2da`. The table stays what it is: a cell
keeps its value, and the description gives the value its name, a list
to choose it from, and a check.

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
| `int`, with `min` and `max` if you like | a whole number, decimal or `0x` | it is no whole number, or out of the range |
| `float`, the same | a number with a fraction | it is no number, or out of the range |
| `list` | one of the values | it is none of them (unless `other = true`) |
| `flags` | any of the values together, each a bit | a bit no value has is set, or it is no number |
| `row`, with `table` | a row's number in that table | the table has no such row |
| `strref` | a talk-table string's number | there is no such string |
| `script` | a script's name: a script reads the cell (`Get2DAString`) and runs it, so [Unused](09-build-and-test.md#what-counts-as-used) counts the scripts the module's table names as used | it can be no resource's name |

- **A list's values** are written `values = { NAME = 1, OTHER = 2 }`
  (a value in the table's own way of writing it goes in quotes:
  `"0x0010"`), or read from a script: `constants` names the script and
  `prefix` what the names begin with. The script is one of your project's
  (any folder of it) or the game's; its constants are read when the
  table is opened, so the list is never behind the script. The scripts
  it includes (`#include`) are read too: their constants are listed with
  its own. A constant made of others, of its script or of one it
  includes (`A | B`, `1 << 3`), is worked out; a global given by a
  function as the script runs (`int X = GetX();`: no `const` can be, the
  compiler refuses it) is left out, and said. Both may be given: the
  written values come first. A cell with several flags shows each by its
  name, and not a name for them all together too.
- **`rows`** says the table's rows are another table's, row for row (the
  AI's facts about each spell beside `spells.2da`): the other table's
  row is shown with the cell, and a row past the other's last is wrong.
- **A rule** wants one cell filled where another holds a value (its name
  or the value itself).
- A table the description names is your project's own if it has one of
  that name (as it is open in the 2DA editor, if it is, else as its file
  has it), else the game's. The project is the folder above the table
  that has a `nasher.cfg` or a `.git`; else the table's own folder. The
  editor reads the project's folders on a thread of its own when the
  description is read, saying so over the table, and goes on meanwhile:
  a repository may have a hundred thousand files.
- **`tables`** makes one description a family's: `tables = ["loot_*"]`
  in a description file of the folder (`loot.2da.toml`, or any
  `*.2da.toml`) describes every table there whose name is so (`*` any
  run of letters, `?` one) and that has no description of its own; of
  two families, the one that names it more closely (`loot_gold*` before
  `loot_*`).
- **The game's own tables**: Moonglow brings descriptions of
  `spells.2da` (its schools, ranges, metamagic and target types, the
  talent categories, the rows its master and sub-radial spells name…)
  and `baseitems.2da` (the slots an item is worn in, its model type,
  how it is wielded, its damage type and size, the store panel, the
  feats it needs…), from nwn.wiki's pages on them. A copy of it with no description of
  yours (one you edit in the module, a hak or a file) is held to it, and
  its lists and flags are shown by name; a cell as the game's own copy
  has it is the game's, and not said wrong.

In the 2DA editor, a described table says so under its buttons, and:

- cells that are wrong by the description are marked like the others,
  and counted on the button that goes to the next;
- a list's and a flags' column shows each value's name (**Values as
  names**, on by default; the value is in the cell's tip, and is what
  typing in the cell edits);
- the selected cell is chosen from its list, checked from its flags (a
  cell with none is empty; the value is written as the cell wrote it,
  hexadecimal or decimal) or chosen from the other table's rows by name;
- **Find** looks through the names shown as well as the values;
- the file is read again when it changes, so the description and the
  table can be written side by side;
- a column or a rule the description gets wrong (a `kind` mistyped, a
  list without values) is said under the buttons by its line (`line 12:
  column Damage: "flag" is no kind…`) and left out, and the other
  columns are described all the same. Verify Module and `mg 2da-check`
  read it the same way: each mistake is said by its line (`2da-described`
  warns once for each), and the columns that read well are checked all
  the same. A plugin's `mg.twoda.describe` stops at the first mistake.

Where the description is looked for:

| The table | Its description |
| --- | --- |
| A file opened in the editor | beside the file |
| The module's, in a nasher project or a module folder | beside the table's file |
| The module's, in a `.mod` file | beside the `.mod` file |
| A hak's, in a hak built from a folder | beside the table's file in that folder |
| A hak's, otherwise | beside the hak's file |

In each of those folders, a family's description (`tables`) stands for
a table that has none of its own.

**Verify Module** (and `mg verify`) holds the module's described tables
to their descriptions, as the check `2da-described`, and its haks' too
(the copy the game reads): a hak's table's description is beside the
hak's file, else beside the one table of that name in the module's
project (the folder the hak is built from) that has one. From a
terminal, `mg 2da-check` does it for every described table of a folder,
a hak's sources too ([Command-line tools](11-command-line.md)); a
plugin reads a description with `mg.twoda.describe`
([the plugin API](17-plugin-api.md)).

## Import and export

- **File › Export…** writes chosen resources to an `.erf` archive.
  Its file dialog opens in the user folder's `erf` folder (where
  `nwn.ini` puts it), as Aurora's does, and from then on in the folder
  of the archive last exported or imported (Export as Blueprint and
  Import… share it), which Moonglow remembers between sessions. Two options add the module resources they use (an area its blueprints,
  scripts and conversations, a conversation its scripts…), and move
  creatures out of the module's own factions into the standard ones.
  Right-click a resource in the tree to export it (**Export ›
  Export…**; several, chosen with Ctrl and Shift, together); a placed
  object's **Export as Blueprint…** writes it as a blueprint of its own
  ([Areas](04-areas.md)). An area's `.are` takes its `.git` and `.gic`
  with it, the resources it uses or not (without them, Import would bring
  the area with nothing placed in it). The window lists the
  module kind by kind (areas, conversations, scripts, the blueprints,
  then the rest by extension); **Kind** lists one kind alone, **Filter**
  those whose names hold what is typed, and **Select the N Listed** and
  **Clear Them** check and uncheck what the two leave. Its foot has
  **Export N…** and **Export N as Files…** (N the resources checked) and
  **Cancel**. Choosing an archive
  that is already there asks what Aurora's Export asks, with buttons
  named for what they do: **Append** adds the resources to it (those of
  the same names are replaced, the rest and its description stay;
  Aurora's Yes), **Overwrite** replaces the file (Aurora's No),
  **Cancel** writes nothing. **Always do this** makes the answer Tools ›
  Options › General › **Exporting to an archive there**, which then
  appends or overwrites without asking (the log says which); set it back
  to Ask there. (The file dialog may ask about replacing the file
  first; this question comes after it.)
- **File › Export Changed Resources…** opens the same window with the
  resources changed since the module was opened checked: for a builder
  who works in a copy of the module and sends the team what they
  changed. It counts what changed in this run of Moonglow, from opening
  the module (or making it) until it is closed or another opened, saves
  or not: a resource saved an hour ago is still one you changed. What
  counts is the content, by any route (an editor, the module-wide tools,
  Import, a new or copied resource, a plugin, a file changed outside and
  read again, what a save makes, such as a compiled script or a custom
  palette); an edit undone, or a field set back by hand, does not. An
  area's `.git` and `.gic` and a script's compiled script are checked
  with it. `module.ifo` is listed unchecked when it changed (adding an
  area changes it): imported into another module, it would replace that
  module's own areas, haks and start. Resources removed can't be
  exported; the window says how many. A line at the top says what is
  checked ("12 resources changed since the module was opened"); uncheck
  some or check more, then **Export N…** or **Export N as Files…** as
  always. **Include the resources they use** starts off here (what they
  use did not change). The command is grayed while nothing has changed.
  The window's **Select Changed** checks the same resources in an
  Export opened any other way. Scripts and 2DAs open with unsaved
  changes are named in a warning: an export takes them as they were last
  saved.
- **An export says what it was made from.** After the description, the
  archive holds a stamp: the module's git commit, if the module is in a
  git checkout (a nasher project's folder, a module folder, or the
  folder of a `.mod`), and whether its files had changes not committed;
  Moonglow's version; the module's name and tag. In the description:

  ```
  Moonglow-Export: 2.0.0
  Base: git 5f96447… with uncommitted changes
  Module: The Domains of Dread (TDOD)
  ```

  A builder's `.mod` outside any checkout (a download of the team's
  module) can name its base itself: a module variable `moonglow_base`
  (a string, on the module), holding the commit the download was made
  from, which the team's download script writes. It is stamped as `Base:
  git 5f96447… (the module's moonglow_base)`, and Import compares it as
  it compares a checkout's. A `.mod`'s own variable comes before the
  checkout it lies in (a download put in a clone is the download's); a
  module folder's or a project's checkout comes before its variable.

  The game and Aurora pass an archive's description by (Aurora's
  Import shows it), so the archive imports in them as any other. `mg export` stamps
  its archives the same way. Import says when the base is older than
  the module; bringing the archive in on a branch from that base, and
  merging, is git's (as the warning says).
- **Export as Files…** (the Export window's **Export N as Files…**, and
  **Export › Export as Files…** on a resource's right-click menu in the module tree) writes
  resources as loose files, `name.ext`, into a folder you choose: as they
  are now in the toolset, saved or not. A script goes with its compiled
  script (`.ncs`, and `.ndb` if it has one), an area with its `.git` and
  `.gic`. From the window, **Include the resources they use** applies too.
- **Export Files…** (over the picture of a placeable, door, item or
  creature in its editor, and in the model viewer) writes the files the
  game draws it with into a folder you choose: its models, their
  walkmeshes (`.pwk`, `.dwk`), textures, materials and their settings
  (`.mtr`, `.txi`), the models its emitters throw and the model its
  animations come from, taken from the haks and wherever else in the
  load order they are. No digging through haks to hand a broken
  placeable to whoever mends it. A blueprint's own file goes with them
  (a placed object's: the blueprint it was placed from), and its row of
  the table its look is chosen by (a placeable's of `placeables.2da`, a
  door's of `genericdoors.2da` or `doortypes.2da`, a creature's of
  `appearance.2da`, an item's of `baseitems.2da`), as a 2DA of that one
  row numbered as it is in the table: `placeables.2da-row-312.txt`,
  named so that it is never taken for the table. A tile's view (a double
  click on a tile's picture in the palette) has Export Files too, and
  writes its walkmesh (`.wok`) with its model. The game's own files are
  left out, unless all of it is the game's; the log lists each file and
  the hak it came from, and names what the model names and the load
  order has nowhere (a texture the game draws it without). Where the
  folder has files of those names already, it asks first: replace them,
  skip those, or cancel. **Export › Export Model Files…** on an area's
  right-click menu in the module tree does the same for the area: its
  `.are` and `.git`, its tileset (`.set`), its tiles' models, walkmeshes,
  minimap pictures and replacement textures, the tileset's edge tiles
  (the tile border), its skybox and loading screen, and the models of
  every creature, door, placeable and item placed in it. `mg
  model-files` does both from a terminal.
- **Copy to Scratch Folder** (the same right-click menu's **Export**; **To
  Scratch** in the script editor and the area view) writes them into the scratch
  folder: one you choose the first time, kept from then on (Tools ›
  Options › Folders changes it). Make it the game's or a server's
  `development` folder, which the game loads before the module's own
  resources: compile a script, send it to scratch, and a running server
  or game has the fix. (Aurora users pick such files out of its `temp0`
  folder; Moonglow keeps a module in memory, so it hands them over
  instead.) A script changed since it was compiled is compiled
  first, wherever it is sent from, and the log names it. One that no
  longer compiles goes to the scratch folder as its source alone, as the
  script editor's To Scratch sends it, and a compiled script (and debug
  file) of its name that an earlier copy left there is removed, for the
  game would still run it; the log names both. (Export as Files to a
  folder you choose sends it with the compiled script the module has,
  and the log says that it no longer compiles.)
- A module opened as a folder (**File › Open Folder…**) or kept as a
  nasher project has its resources as files already.
- **File › Import…** adds an `.erf`'s resources to the module; for those
  the module already has, you choose which to overwrite (none are, until
  checked): **Select All** checks every one and **Select None** clears
  them, as Aurora's Overwrite page has them, and the count beside says
  how many will be. The window resizes by its edges and corners, the
  list taking the room, for an archive of hundreds. It also lists
  what the imported resources refer to that neither the module nor the
  game has. An archive Moonglow exported says what it was made from, and
  where the module's git checkout is at another commit now, the window
  (and the log) warns: the archive was made from **older work** (the
  module is that many commits on: copied in, it undoes what changed
  since; import it on a branch from the commit it names and merge), from
  **other work**, or from a commit the checkout doesn't have; and it says
  when the archive was made with changes not committed. `mg import` says
  the same.
- **File › Import Files…** and **File › Import Folder…** bring loose
  files into the module: scripts, blueprints, conversations, areas, the
  journal, 2DAs, whatever a module holds, each a resource by its name and
  extension (`guard.utc`), as **Export as Files** writes them (asked for
  by a builder: change a few files elsewhere, in nasher, another toolset
  or a text editor, and bring them back without packing the module
  anew). Import Folder takes the files of the folder and of the folders
  in it (what file managers leave there, such as `Thumbs.db` and files
  whose names begin with a dot, passed over). Both open the window
  Import… opens: those the module has already are listed to check (none
  until checked; **Select All**, **Select None**), what the files refer to
  that neither the module nor the game has is listed, the new areas join
  the module's area list, and the import is one step to undo. A name in
  capitals is the same resource as in lower case, as the game finds
  either: one the module has is replaced under the module's spelling.
  The file dialogs start in the folder Export as Files last wrote to.
- **Files dropped onto the window** from the desktop's file manager are
  imported as Import Files takes them, into the module open; while they
  are dragged over the window, it says what dropping them does. An
  `.erf` dropped on its own is imported as Import… imports it; a `.mod`
  dropped on its own opens as the module (asking first about unsaved
  work), and a hak opens in the hak editor. With no module open, nothing
  is imported, and the log says so. (On Linux under Wayland, the windowing
  library Moonglow is built on, winit, isn't handed dropped files yet: run
  Moonglow as `WAYLAND_DISPLAY= moonglow` for its X11 window, which is.)
- **What isn't imported is listed with the reason**, and the rest comes
  in: a name that is no ResRef (more than 16 characters, a space, a dot,
  a letter outside ASCII), an extension of no type the game reads, a
  GFF file that doesn't read or whose header gives it another type than
  its extension (a `.uti` that holds a creature: an archive's are checked
  so too), a file that doesn't read, both files of a resource given twice
  (a folder and its copy: which is meant is yours to say), archives
  (`.erf`, `.hak`, `.mod`: Import… takes an `.erf`), backups (`.bak`), a
  talk table, and `module.ifo`. That last is the module itself, its
  areas, haks, talk table and start, edited in Module Properties: every
  module folder has one, and a folder imported whole would lay another
  module's over yours.
- **A script that comes without its compiled script** (`.ncs`) is
  compiled as it is imported, with the module's scripts that include it
  (theirs are older now), as a script saved here is, into the same step
  to undo; the window says which, and the log names any that didn't
  compile (the game runs the compiled script the module had). That
  follows **Automatically Compile Scripts on Save** (Tools › Options ›
  Script Editor): off, they aren't compiled, and the window and the log
  say so (Build › Compile All Scripts compiles them). More than two dozen
  at once are compiled in the background after the import. A script that
  comes with its `.ncs` keeps the one it brings, as an archive's does.
- **An area's files that come without the others** are said: an `.are`
  without its `.git` (neither among the files nor in the module) comes in
  with nothing placed in it, and a `.git` or `.gic` without the area's
  `.are` belongs to no area.
- **An editor with unsaved changes**: a blueprint's, an area's or a
  conversation's changes are the module's already, and the import
  replaces them as its one step, which Undo takes back. A script's or a
  2DA's editor keeps its unsaved text apart: the window marks such a
  resource "(open, with unsaved changes)" and, checked, warns that the
  editor keeps your changes and saving them writes over what was
  imported (the log says it again). This goes for Import… too.
- **A name that is no file's**: an `.erf`'s resource whose name has a
  `/`, a `\` or a `:` in it (another tool's making) is left out and
  listed with the rest that is not imported, as a loose file of such a
  name is. A module kept as files could not keep it.
- `mg import MODULE PATH…` does the same from a terminal: an `.erf`
  alone, or files and folders ([Command-line tools](11-command-line.md)).

## Areas

**Wizards › Area Wizard…** makes an area from a name, a tileset and a
size, in three steps as Aurora's does, listed at the left (the list
drops out where the window is narrow) with the page's name over each:

1. **Name and Tileset**: the **Name**, the **Tileset** list (it opens
   with the first tileset chosen, where Aurora chooses none) and, where
   the project hides tilesets, **Show hidden tilesets**. **Next >** is
   on once there is a name and a tileset. A double click on a tileset
   goes on to the next step, as **Next >** does.
2. **Size**: **Tiny**, **Small**, **Medium** and **Large** (2, 4, 8 and
   16 tiles each way), or the rows and columns typed under them, 2 to 32
   each.
3. **Finish**: a line saying what will be made, and the check boxes
   **Open Area Properties** and **Open area in the Area Viewer**.

The foot has **< Back** (what was entered stays), **Next >**, **Finish**
and **Cancel**. **Finish** is on at the last step only, where it is the
main button; before it, **Next >** is, and Enter presses the main
button. Escape cancels. The wizard always opens on its first step. The
ResRef is made from the name, after [your builder code](#your-builder-code)
where you have one (the first step then shows it under the name). **Edit › Resize Area…** and
**Rotate Area…** change the area shown last, as in Aurora. See
[Areas](04-areas.md).
