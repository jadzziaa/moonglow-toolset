---
type: Manual Page
title: Modules
description: How to open, save, search, and share modules (nasher projects, git merges, and moonglow.toml), then work with haks, talk tables, 2DAs, and import and export.
tags: [manual, modules, haks, nasher]
generated: { by: codex/gpt-6.3-astra, at: 2027-01-02T10:40:45Z }
sources:
  - id: object-identities
    resource: crates/mg-ui/src/module_props.rs, crates/mg-ui/src/nwsync_view.rs
    title: Module UUID when publishing with NWSync
  - id: hak-lookup
    resource: crates/mg-resman/src/install.rs, crates/mg-module/src/haks.rs, crates/mg-ui/src/dock_reports.rs
    title: File access errors in the log and hak report
  - id: export-dependencies
    resource: crates/mg-ui/src/options.rs, crates/mg-ui/src/lib.rs, crates/mg-ui/src/transfer.rs
    title: Default and per-export choices for referenced resources
  - id: nasher-json
    resource: crates/mg-gff/src/json.rs, apps/mg/src/merge.rs, crates/mg-corpus-tests/tests/nasher.rs
    title: nasher 1.2.3 JSON numbers and merges with older project files
  - id: file-drops
    resource: crates/mg-ui/src/transfer/drops.rs
    title: File drops in the main window and detached editors
  - id: hak-add
    resource: crates/mg-ui/src/hak_view.rs
    title: Add Files and replacement choices in the hak editor
  - id: conversation-merge
    resource: crates/mg-module/src/merge/align.rs, apps/mg/tests/merge_gff.rs
  - id: folder-save
    resource: crates/mg-ui/src/lib.rs, Action::SaveAsFolderDialog and Action::SaveAt
  - id: folder-destination
    resource: crates/mg-module/src/folder.rs, check_new_destination
verified:
  - { by: codex/gpt-6.3-astra, at: 2026-12-28T05:33:10Z }
---

# Modules

## Opening and saving

You can open a `.mod` archive, an unpacked module folder, a
[nasher project](#nasher-projects-version-control), or a game campaign
(`.nwm`) as a module.

- For a file, choose **File › Open Module…** (Ctrl+O).
- For a module folder or nasher project, choose **File › Open Folder…**
  or **Open Folder…** on the welcome page. On Linux, **Open** in the file
  dialog stays disabled if you select a folder.
- To return to a module, choose **File › Recent Modules**.
- From the command line, use `moonglow path/to/module.mod`. Add
  `--user-dir FOLDER` to use a different user folder for this run.

**Moonglow restores the following tabs when you reopen a module.**

- Areas, scripts, blueprints, conversations, and placed objects' Properties.
- Editors of files outside the module (a hak, a 2DA, or a tileset), opened again by their files, and a hak's copy of a resource.
- Module Properties, the Faction and Journal editors, the Talk Table, and Advanced Search.
- Options, Plugins, the User Manual, the Appearance Gallery, and the tile view.
- References, which searches again.

Moonglow restores the tab order and positions in the main pane, split panes,
and separate windows. Each window returns to its previous position. Each pane
shows its last active tab, and the same tab regains keyboard focus.

Each tab shows what it showed before:

- An area's view and a model view keep their cameras.
- A script keeps its scroll position, cursor, and bookmarks (numbered or not). Bookmarks past the end of a changed script are dropped.
- A conversation keeps its selected line, bookmarks, and folded branches. If it changed outside Moonglow, they would be on other lines, so Moonglow drops them.
- The talk table keeps its line, a hak its selected resources, a 2DA its selected cell, and a tileset its page, tile, and group.
- A Properties tab and the Options keep their page.
- Advanced Search keeps its conditions but does not search again: press **Find**.

Moonglow finds a placed object's Properties again by the object's tag, blueprint, and position. If the area changed outside Moonglow, you get the same object's Properties or no tab. A tab whose area, script, file, or other resource is gone does not open, and the debug log says so.

The tabs are kept in Moonglow's data folder, never in the module, in an `open-tabs` file for each module (found by the module's path, or a module folder's or nasher project's folder). Moonglow writes them, with what the views show, when they change, a second after you move or resize a window, and when you close the module or quit. A crash loses neither.

At first, Moonglow reads and draws only the area in front. It reads the others when you choose their tabs. A module opened from its recovery copy (Recover Unsaved Work) opens with its tabs too.

If there are no tabs to restore, Moonglow opens the last area you used.
If that area is gone or this is your first visit, it opens the first area
in the module tree. Two settings in **Tools › Options › General** control
this behavior. Clear **Open a module with the tabs it had when it was closed**
to skip the tabs. Clear **Open a module on the area opened last**
to skip the automatic area selection.

### A `.mod` with its folder beside it

This is a pair such as `modules/mymodule.mod` and `modules/mymodule/`, where the folder is the `.mod` unpacked, as Aurora keeps a module directory. When you open such a `.mod`, Moonglow asks, in Aurora's words: "A directory with the same name has been found. Do you want to open this directory as a module?"

- **Open Directory** opens the folder.
- **Open .mod File** opens the `.mod`.

Moonglow asks wherever you open the `.mod` (Open Module…, Recent Modules, or the command line), and Recent Modules remembers your choice. **A .mod with its folder beside it** (Tools › Options › General) can ask, always open the folder (as Aurora's Always open module directories does), or always open the `.mod`.

Moonglow saves to the folder you opened. The game and server need a
`.mod`, so Moonglow also writes one by default, as Aurora does.
To turn this off, clear **Write a .mod beside a module folder on save**
in **Tools › Options › General**.

Moonglow matches names regardless of case, even on Linux. For example,
it finds `Mymodule/` beside `mymodule.mod` and saves that folder to that file.

On the welcome page, Recent Modules end a folder's name in `/`. Each entry names the containing folder (`mymodule/ in modules`, `mymodule.mod in modules`) and when you last opened it. Hover over an entry to see the whole path, as in the File menu.

`mg` opens the `.mod` you give it, as the server does, and says that it leaves the folder beside it as it is.
### Saving

**File › Save** (Ctrl+S) writes the module where it came from, as an archive or a folder.

- **File › Save As Folder…** saves the module as loose files, even straight from the New Module wizard. Create a folder in the picker or select an empty one (a name such as `Castle.v2` works). That folder becomes the open module, and Ctrl+S saves there.
- **Save As…** writes a `.mod` elsewhere. A name without an extension still saves a folder if the file picker accepts it, but some systems add `.mod` automatically.
- Both **Save As Folder…** and **Save As…** with no extension need a new or empty folder for a copy. By default, saving `Castle.v2/` also writes `Castle.v2.mod` beside it. Moonglow stops before saving if that archive, its temporary file, or a backup it would use already exists. Choose another name or turn off **Write a .mod beside a module folder on save** (**Tools › Options › General**).
- These checks apply to copies. **Save** updates the open folder and its companion archive as usual when that option is on. Choosing the open folder in **Save As Folder…** works like **Save**.
- For a new module, Moonglow offers `<name>.mod` in the user folder's `modules` folder, where the game (and Test Module) finds it.

**Saving is safe.** Moonglow writes a module archive to a temporary file and then moves it into place, so a failure never leaves a half-written module. The previous version stays beside it (`mymodule.mod.bak`). With **Create backups of modules** (Tools › Options › General), each save also keeps the module as it was in `<name>.BackupMod`.

**File › Close** closes the module. It asks first if there are unsaved changes, and so does quitting.

Moonglow keeps everything it does not understand: fields with no editor, unknown resources, and unusual orderings. An untouched module, and anything you only looked at (an opened area, a Properties tab, or the areas Update Instances checked), saves as it was. In a module folder you keep in git, a save changes only the files you edited. A field that you undo or set back by hand leaves its file as it was.

### Changes made outside Moonglow

With **Reload haks, override and development when they change** (Tools › Options › Folders) on, Moonglow reads what another program changes while the module is open.

- **A `.mod` saved by another program** (Aurora, or a build) is read again resource by resource. Changed, added, and removed resources come into the module, and the log names them. With reloading off, Moonglow does not look at the file, and Save writes over it.
- **A module folder** is worked on in place, as in Aurora, so you can keep its scripts open in your own editor. Files that another program saves, adds, or deletes are read a moment later, in the background, as a nasher project's are. The log names them.

If you have unsaved changes to a resource that also changed outside, **Changed Outside Moonglow** asks which to keep (in a `.mod` it names them as `castle.mod/area001.are`). Until you answer, Moonglow keeps yours and Save writes nothing over the file. In a folder it also says which files.

In a module folder:

- A save never writes over an outside change to a file you did not change. It does not remove files new to the folder.
- With **Automatically Compile Scripts on Save** (Tools › Options › Script Editor), Moonglow compiles each script it reads again, and the scripts that include it, a few at a time while you work. The Status Bar says *Compiling scripts changed outside Moonglow…*. An external compiler runs once for all of them, as Compile All does, and the log says so.
- A module with no unsaved changes before has none after. Moonglow writes the compiled scripts beside their sources at once. (A nasher project keeps no compiled scripts: they are made when it packs.)
- `mg` commands that save a module folder follow the same rules.
- A blueprint copied into the folder (for example one another builder sent) shows in its custom palette as soon as Moonglow reads it, as after Aurora's Refresh Palette. A blueprint deleted or changed there has its palette entry removed or corrected. The next save writes this.
- The script editor's external editor opens the folder's own file.
- Each resource is one file with a lower-case name (`bread.uti`). Moonglow reads another spelling such as Aurora's `bread.UTI` and renames it at the next save. If both exist, the one changed last is the resource, and the save leaves only that file.

## Where things are used, and renaming

**Find References** shows every place where the module names a script, area, conversation, or blueprint. It is in the right-click menus of the module tree and palettes, in the script editor's header (**Used By**), and at **Edit › Find References…**.

- In a large module, the first question reads all of it, while the window keeps working and the tab says that it is reading. Later questions (a resource or a tag) read only what changed.
- A number that is not a resource's name is taken as a talk-table line's StrRef. You get the module's names, descriptions, conversation lines, and 2DAs that name that line.
- **Tags work too.** Type a tag in the tab's field to find the objects with it, and the transitions, locked doors, and conversation lines (journal categories) that name it.
- **Strings in scripts** that spell the name are listed separately, for example `ExecuteScript("guard_spawn", …)` or `CreateObject(…, "guard", …)`. A script can make names at run time, so a name can be used where no list shows it.

**Places are readable**, for example `keep › creature GUARD › OnSpawn` or `guard_talk › NPC line 3 “Halt!” › action`.

- Click a place to go there: the area with the object selected, the conversation line, or the script line.
- Right-click a place (or press Shift+F10 with the keyboard on it) for **Copy** and **Copy All**, then a plugin's commands. **Copy** copies the place, then the resource and field that name it, as one line. **Copy All** copies every place in the list. Ctrl+C copies the place the keyboard is on.

**Rename…** (same menus, and the References tab) renames a resource and everything that names it, as one step that **Undo** takes back.

- A script's compiled code, and an area's objects and comments, move with the resource.
- These change to the new name:
  - Objects' and areas' events.
  - Conversation lines.
  - The module's area list and start area.
  - Objects placed from a blueprint.
  - Inventories and stores.
  - `#include` lines.
  - Script names in the module's own 2DAs: the columns the game runs a script from (a `spells.2da`'s ImpactScript, a `traps.2da`'s TrapScript), and those a table's [description](#a-tables-description) says hold a script.
- **The haks' tables** are not the module's, so Moonglow does not change them. If a hak's cell still names a renamed script, the log says which (hak, table, row, and column). The game runs nothing there until the hak's table names the new script.
- Check **Also change … in scripts** to change strings in scripts too. Review them in Find References first: a string can also be a tag or something else. Neverwinter Chess, for example, compares tags to `"pawn_b"`, which is also its pawns' blueprint name. The log names the strings that still spell the old name.
- Moonglow recompiles the scripts whose text changed, and every script that includes them.

## Find and Replace Text

**Edit › Find and Replace Text…** (Ctrl+H) opens the Bottom Dock on **Search Results**. The form is the panel's header, and the results are listed under it. Its first row has **Find what**, **Replace with**, **Match case**, **Whole words**, and **Regular expression**. Its second row has a check box for each place to look in.

The form searches text that players read, in every language of each string:

- The module's **Names** and **Descriptions**.
- **Conversations** and the **Journal**.
- **Other text** (map notes and such).

Check these on the same row to search what builders and scripts read:

- **Tags** (objects' and areas').
- **ResRefs**: the fields that name a script, blueprint, or conversation. A resource's own name is not included: **Rename…** changes it with everything that names it.
- **Variables**: names and string values.
- **Other fields**: other text fields, such as a door's Linked To, a key's tag, and comments.

To search:

- Choose the kinds, case, and whole words. Without Match case, the search ignores accents as it ignores case: `arbol` finds `Árbol`.
- With **Regular expression**, Find what is an expression (`kz_\d+`, `^wp_(gate|well)_1$`, `(inn|tavern)`), and Replace with can name its groups (`WP_${1}_EXIT`, `$2`). Without Match case, the letters A to Z match either case, but accents are not ignored. An invalid expression is reported and not searched.
- Enter in a field searches and gives the keys to the list. Shift+Tab returns to the field. Escape in a field closes the Bottom Dock.
- The search is a job, with progress and **Cancel**. Closing the module clears the hits but keeps the form.

In the results, listed by place as in Find References:

- Click a string to choose it. The arrow keys, Page Up, Page Down, Home, and End move the choice.
- Space checks or unchecks it. Uncheck each string to leave as it is.
- Enter, a double-click, or the place link opens the string.
- If something a string was found in changes, the panel says that the module changed since. Click **Find** again before you replace.

**Replace** changes the checked strings as one step, **Undo** takes it back, and the panel lists what is left. The form has **Find** (the main button) and **Replace in N** (the number checked, off at 0). While the list is current, the count reads "N strings, M times" ("1 string, 1 time").

Moonglow leaves a ResRef alone if the new text is not a resource's name (more than 16 letters, digits, and `_`), and a tag if it would be longer than 32. The log says so. A new tag that another object has is reported, as for a paste ([Duplicate tags](04-areas.md#duplicate-tags)).

Text from the game's talk table (a string number with no module text) is not searched, because it is not the module's to change. Scripts have **Find in Files**. To find objects by what they hold (a number, an item property, a class), use **Advanced Search**. `mg replace` does the same from the command line (`--only tags,resrefs`, `--regex`).

## Advanced Search

**Edit › Advanced Search…** finds the module's blueprints, placed objects, areas, and conversations by what they hold, not by tag or name. It opens as a tab that docks like any other and keeps its results while you visit them. **Look for** chooses what, and **Find** searches.

The conditions:

- **Variables:** by name. `*` matches any letters (`*Deidad*` finds `sDeidad` and `nDeidadBonus`), ignoring case. A type and value narrow the search.
- **Item properties:** a property (Skill Bonus), and if you choose them its subtype (Hide), value (+5), and parameter, with the game's names.
- **Creatures by class, feat, spell or skill:**
  - A class, showing each creature's level in it. **Levels** limits to a range of levels, such as 4 to 10.
  - A feat.
  - A spell that the creature knows, has memorized, or uses as a special ability. **As class** limits to creatures that know or memorized it as that class (a cleric's Heal, not a druid's). A special ability belongs to no class.
  - A skill with at least a given number of ranks.
- **Appearances:** creatures, placeables, tileset doors, generic doors, waypoints, or items' base types.
- **Scripts attached:** by name, with `*`. Searches objects' and areas' events, the module's events, and conversation conditions and actions.
- **Any field:** by label (with `*`), value, or both.
  - A value is text contained in strings, resrefs, and names and descriptions in every language.
  - With **Number** checked, the value is a number. `103` finds every integer field holding exactly 103 (an appearance, a portrait, or a conversation's link). `1.5` finds a float holding 1.5. A range `5..10` (or `5..`, `..10`) finds every number field in it.

**And…** adds a condition of any kind. A result must have one object that meets all of them ("Fighters with Alertness": Creatures by class plus by feat).

- An object meets a condition if it holds what the condition finds, or is held by it: fighters carrying an item with a property, items held by fighters, or creatures in an area with a variable.
- Things on no object, such as conversation lines, meet the conditions in the same resource (a conversation with a script on one line and a text on another).
- The window says what each condition found (`Class: Fighter, level 5 · Feat: Alertness`).

With several conditions, **Find objects** offers:

- **meeting all of the conditions**, as above.
- **meeting any of the conditions**, which lists what each finds, resource by resource. Rows read **Or**, the button **Or…**, and a place found by two conditions is listed once with both matches.

Select **Not** beside a condition to exclude its matches. For example, you can find fighters
without Alertness. The exclusion works in both directions. You can leave
out fighters or blueprints that carry an item with a given property, or
creatures in an area with a given variable.

You can combine **Not** with **meeting any of the conditions** to find fighters or rogues without
Alertness. The first condition sets the search target and has no **Not**.
Aurora's Find Instance offers neither choice.

**Look at** limits the search to one kind of object (items include those in inventories, equipment, and stores), or to blueprints or placed objects.

**Regular expressions** makes the names and texts you ask for (a variable's name and value, a script's name, a field's label and text) regular expressions instead of `*` patterns. They match anywhere unless anchored (`^tdod_(rent|own)`, `^Tag$`), and A to Z match either case.

The lists come from the game's 2DAs and the module's haks. With no game data loaded, choose rows by number.

**The haks' and the game's blueprints too** also searches the blueprints that the haks and the game have and the module does not. These are the ones that the standard palette offers, each as the game reads it: a hak's blueprint replaces the game's one of the same name.

- They are listed after the module's, with their layer (`(hak:cep2_top_v28)`, `(key:nwn_base)`).
- They are read-only and never checked. A click opens the copy to look at.
- A module blueprint that carries a found game item is the module's, and you can change it (`crate.utp › carries nw_it_gem001.uti`). So is an encounter that spawns a found game creature.
- The option costs little: the game's 6,500 or so blueprints add some 30 ms. It lists much, so it is off by default.

**Results** are listed by place, such as `keep › creature GUARD_01 › item OLD_SWORD`, `sword.uti`, or `keep (area)`, with what matched (`Skill Bonus: Hide +5`, `sDeidad (string) = "Ezra"`).

- Click a result to go there.
- Right-click for **Copy** (its place and match, one line), **Copy All** (every result, checked or not), and a plugin's commands. With the keyboard on a result's place (Tab), Shift+F10 opens that menu and Ctrl+C copies it.
- A found item blueprint is also listed where creatures, placeables, or stores carry it, including bags in bags (`chest.utp › carries sword.uti`, `crate.utp › carries pouch.uti › carries sword.uti`).
- A found creature blueprint is also listed in the encounters that spawn it (`camp.ute › spawns boss.utc`, `keep › encounter CAMP_01 › spawns boss.utc`). Changing one of these changes the creature blueprint.

`mg search` does the same from the command line ([Command-line tools](11-command-line.md)). It takes a condition of each kind at once, class levels and number ranges, `--any`, `--not`, a spell's class (`--spell-class`), and `--haks-and-game`.

### Changing what you found

Each module result is checked. Uncheck those to leave out (**Check All**, **Check None**).

**Change the N checked** unfolds and makes one change to each object. Choose it in **Change**, then **Change N Found** makes it as one step that Undo takes back:

- **Set a variable**: adds it, or replaces its type and value. An area's variable goes to its GIT, where the game reads it.
- **Remove a variable**.
- **Set an event's script**: on the events the objects have. For a found conversation script, sets that script.
- **Set a field** by label. Enter the value in the field's format.
  Moonglow sets the field where the search found it, such as a class's
  level. Otherwise it sets the object's own field. An appearance search
  suggests an appearance field.

  The game uses a default for missing fields. Moonglow skips those
  objects and reports them unless you select **Add where missing**.
  It then adds the field with the game's type where the object supports
  it, such as Useable on a placed chest. Areas lack that field.
- **Add a feat** and **Remove a feat**.
- **Add a class** (at a level) and **Remove a class**.
- **Add an item property** and **Remove an item property**: choose type, subtype, value, and parameter as for a condition. Remove takes a property matching the parts you chose, or any property if you chose none.
- **Add an item** and **Remove an item**, by the item blueprint's resref. Add puts one at each inventory's first free place (in a store, on the page of its kind). Remove takes every one from a backpack, placeable, or store.

Lists follow the rules of [lists edited together](05-blueprints.md): an entry is added only where missing, a class only where there is room (a creature's last class is never removed), and a property only where the base item takes it. Moonglow says what it could not change (no such event or field, a door asked for a feat, a creature that has the feat). Then the search runs again.

**Edit the N checked together** unfolds, with a button for each group:

- Blueprints of one type open in one tab, as the palette's Edit Together does.
- Placed objects of one kind open in one tab, as the area's Edit Together does, even across areas (**Edit 12 creatures in 5 areas Together**). A field you set is set on each object in its own area, in one step that Undo and the window's Cancel take back.
- Items held by placed objects (inventory or equipped) and sold by stores open together the same way (**Edit 3 held items in 2 areas Together**). Item blueprints, items lying in an area, and items inside a held bag are not included.
- Conversations open one at a time. Change sets a script or field on each line found.
- **Choose N Areas…** (**Choose 1 Area…** for one) opens Edit Areas Together in the Right Dock, with the areas of the checked results checked.

The results show the module as it was when you searched. It can change after that (an object is deleted, you use Undo, or a file is read again). Then a change, an Edit Together, or a click on a place first runs the search again. It checks every result and says "The module changed since this was found…". It does nothing else. Look at the new list and ask again.

## nasher projects (version control)

A `.mod` is one binary file, so git cannot show what changed in it or merge two people's work. Many teams keep a module as a [nasher](https://github.com/squattingmonk/nasher) project instead: a folder of text files, one for each resource (`module.ifo.json`, `area001.git.json`, `my_script.nss`), described by a `nasher.cfg` file. Moonglow opens such a project and saves into it directly, so you never unpack or pack between the toolset and git.

**To open a project**, use **File › Open Folder…** and choose the folder with `nasher.cfg`. Moonglow edits the default target if it packs a module, else a target that does. A `nasher.cfg` that is not all UTF-8 (a description typed in Windows-1252) opens too, as nasher reads it. If Moonglow adds a line to it, every other byte stays.

**Save** writes only the resources you changed. New files go where the project's rules put them. Deleting a resource removes its file.

Moonglow writes a new file even if `include` in `nasher.cfg` does not take it in, and says so in the log. nasher would not pack that file, and reopening the project would not read it. Add its extension to the include (for a NUI window, `jui` and `txt`).

### Files the include leaves out

Moonglow tells you about files in the source folders that it would read, that the edited target's include leaves out, and that no other target packs (for example a NUI window's `.txt` only beside its `.jui`). When you open a project, or a file moves to a folder the include does not cover, the log counts them by type, and **Problems** lists each under **nasher Sources**.

Files another target packs are not listed, so you can keep a hak's files beside the module's scripts. The module's own kinds are the exception, so that a NUI window moved out of the module's sources does not go unnoticed: `jui`, its `txt`, `nss`, `ncs`, files nasher keeps as JSON, and `2da` if the module target packs 2DAs. The log and **Problems** then name the target that packs the file.

**Add Left-Out Files** (beside **nasher Sources** in Problems, or **Build › Add Left-Out Files to nasher.cfg**) adds an `include` line for the files' kinds beside the include they lie under (`include = "src/**/*.{jui,txt}"`). Moonglow then reads the files, and nasher packs them.

- It never takes in a file another target packs. Where one line would, it adds a line per folder or per file.
- The line goes into the edited target's sources, or the package's sources if the target has no includes of its own.
- If no line would take the files in, nothing is written, and the log says so.

To quiet files you leave out on purpose, add an `exclude` to the module target's sources:

  ```toml
  [target]
  name = "default"
  file = "mymodule.mod"

    [target.sources]
    include = "src/**/*.{nss,json}"
    exclude = "src/art/**"
  ```

Put it in the target's own `[target.sources]`, not in `[package.sources]`: a hak target with no `exclude` takes the package's and would leave those files out of the hak. A target's own `exclude` replaces those from the package or parent, so write those lines too.

### Unreadable and duplicate files

- A file Moonglow cannot read (for example JSON broken by conflict markers) stays out of the module, and the log says so. The rest opens. A save never writes over it. Repair or delete it, and a repaired file is read as added.
- One resource under two spellings (`bread.UTI.json`, as Aurora names a new item, beside `bread.uti.json`): the resource is the file nasher packs. nasher renames the non-lower-case spelling over the other, whichever is newer. Moonglow reads that file and says so, and the next save leaves it as `bread.uti.json`. (A module folder takes the file changed last, [above](#opening-and-saving). Aurora's folders never hold both.)
- One resource in two folders of the project: nasher packs one of them in no fixed order. Moonglow reads the first it finds, names the other, and leaves both for you to choose.

### Changes made elsewhere

While the project is open, Moonglow tracks files that an editor,
`git checkout`, or `git pull` adds, changes, or removes. It uses inotify
on Linux, FSEvents on macOS, and ReadDirectoryChangesW on Windows.
With **Reload haks, override and development when they change** on
(**Tools › Options › Folders**), Moonglow reloads only those files
shortly after the change. The log lists them and open editors update.

- If the system cannot tell Moonglow (no watches are left, or a folder cannot be watched), Moonglow checks every file every few seconds. Even when it can, it checks all files every half minute, to catch a missed change (for example on a network share, written by another machine).
- A file moved within the project is read from its new place.
- These changes are not unsaved work. If the undo history had changes to such a file, Moonglow clears the history, because Undo could not take them back from the new file.
- After a large pull, Moonglow waits for the changes to stop. It reads
  the files in the background and applies them together. The Status Bar
  shows *Reading files changed outside Moonglow…*. On a project with
  21,000 files, nearly 1,000 changes took 2 s from the start of the pull.
  Every frame met the 144 fps budget. With 2,870 changes, the pull took
  about 5 s and one or two frames ran a few milliseconds over.
- A file saved, or deleted and put back, while Moonglow reads it is left for the next look. A file written again meanwhile is read again then.

If you have unsaved changes to a file that also changed elsewhere, Moonglow keeps yours and **Changed Outside Moonglow** asks:

- **Keep Moonglow's** (the main button): the next Save writes your changes over the file.
- **Take the Files'**: your changes are lost.
- **Later**: leaves the question for now.

A field you are typing in is set first when the files arrive, so it counts as your change. **Moonglow never overwrites outside changes without asking:** until you answer (and when reloading is off), a save that would replace or delete a file changed on disk since it was read writes nothing, and the log names the files.

Areas added on another branch join the module's area list when you open the project.

### Creating and building projects

**File › Save As nasher Project…** starts a project from any module in an empty folder. It writes a `nasher.cfg` as `nasher init` does, with everything under `src/`, taking in scripts, GFF files as JSON, NUI windows, and the module's other files (2DAs, pictures, and compiled scripts without source).

**Build › Pack** *file* writes the module the project builds, as `nasher pack` does.

- **Test Module** (F9) packs into the game's `modules` folder and starts the game on it.
- Models kept as text go in as text, as nasher packs them, unless the project file says `[pack] compile_models = true` ([below](#the-project-file-moonglowtoml)). Then they go in compiled, and the sources stay text.

### Talk tables in a project

A talk table kept in the project is the module's talk table. nasher keeps a custom talk table as JSON (the form of `nwn_tlk`, as `nasher unpack` writes it) in a target of its own that packs a `.tlk`:

  ```ini
  [target]
  name = "tlk"
  file = "mytlk.tlk"
    [target.sources]
    include = "src/tlk/mytlk.tlk.json"
  ```

- The target packs `<name>.tlk.json` from its sources. The module target's sources leave it out (`exclude = "**/*.tlk.json"`), as nasher's example does.
- If the module names the table (Custom TLK in Module Properties), Moonglow reads it from the project, not the tlk folder (where `nasher install` puts its output). The module's strings show their text from it, and the [talk table editor](#the-talk-table-editor) edits it.
- **Save** writes it back as `nwn_tlk` does. A table untouched, or edited and taken back, is the same file to the byte.
- A table in several languages has a target per language (`file = "de/mytlk.tlk"`, with the JSON's `language` German). It opens in the game's language, and the editor chooses another.
- A feminine table is its own target (`mytlkf.tlk`, from `mytlkf.tlk.json`), in the same language.
- Moonglow uses the project's `tlkFlags` as nasher does (`--nwn-encoding`, `--pretty`), including the multibyte codepages `cp949`, `cp936`, `cp932`, and `cp950`.
- A project with `tlkFormat = "csv"` keeps `<name>.tlk.csv`, as `nasher unpack` writes it. Moonglow reads, edits, and saves it as `nwn_tlk` writes CSV. CSV keeps no language, so the table is English. nasher's pack refuses a CSV source ("csv is not a supported source type"), but Moonglow builds the table from it.
- A line's sound length is kept without a sound, as `nwn_tlk` keeps it.
- `mg build PROJECT --target tlk` makes the `.tlk` as nasher does. `mg serve`, `mg test`, and `mg watch --serve` make it for the server. When the file changes, `mg watch` rebuilds and restarts the server.
- If the table changes outside Moonglow while open (a `git pull`), the editor reads it again. With unsaved changes, Moonglow keeps yours, and the log says so.

A table you make in the talk table editor (New Talk Table) goes into the project as `<name>.tlk.json`, where the project's rules put `<name>.tlk`, with its own target in `nasher.cfg` (and one for the feminine table). If the module target's sources would take the table in, Moonglow gives them `exclude = "**/*.tlk.json"`. Without such an exclude, nasher (and Build › Pack and `mg build`) packs the table into the module, converted as `nwn_tlk` does.

### Compiled scripts, locks, and precision

Compiled scripts are build output: a project keeps only `.nss` files, and Moonglow compiles them when it packs. A compiled script without source (from an old module) is kept as a `.ncs` file, and the log names it. Save As nasher Project takes such files in and nasher packs them as they are (`nasher unpack` loses them). When the source is in the module, the next save removes the `.ncs`.

A lock (the area view's **Lock**) is a selection aid the game ignores, so a project's area files do not carry it and locking never shows in a diff.

- Locks are kept in Moonglow's data folder (`locks/`, one file per project) and put back when you open the project or reread a changed area.
- A lock finds its object by its place in the area's list, blueprint, tag, and position. If another program (or `mg`) moved or renumbered it, the lock finds it where it can. Otherwise the object loses its lock.
- A lock stays on your machine, so a teammate's checkout has none.
- An area file written by an earlier Moonglow can already carry locks. Each object still locked keeps its lock in the file until you unlock it.
- A `.mod` and a module folder keep locks in their files, as before.

nasher rounds numbers to 4 decimal places by default (`truncateFloats`). An object's position can differ from the `.mod` by up to a ten-thousandth of a meter. In the game, you might see up to one degree of turn. Moonglow reads the decimal places, codepage, and area list settings from `.nasher/user.cfg`.

Moonglow writes JSON numbers like nasher 1.2.3. The first time you edit a resource from an older project, `git diff` may show `95.97790000000001` shortened to `95.9779` or `-0.0` changed to `0.0`. Building the project leaves the source files alone.

### NWNT projects

A project's settings can say `gffFormat = "nwnt"` (nasher with WilliamDraco's `nwn_nwnt` as `gffUtil`). It then keeps GFF files as NWNT, one line per field (`Creature List[].Tag$CExoString = GUARD`).

- Moonglow reads and saves these as it does JSON. It writes each `.nwnt` as `nasher unpack` does, so untouched files stay the same: fields sorted, floats to the project's places, line breaks in text as `\n`, CRLF line ends, and no `Mod_ID` or area `Version`.
- New resources get a `.nwnt` file. An existing JSON file (from before the format changed) stays JSON.
- Save As nasher Project takes in `.nwnt` in place of `.json` when the settings it saves under (the global `user.cfg`, or one in the folder's `.nasher`) say NWNT.

Moonglow cannot write these as NWNT, and the save fails and names the field:

- a label with a dot (`nwn_nwnt` reads it as part of a struct). The game's files have none.
- text with a typed backslash before `n` or `r` (`C:\new`, or `\n` meant for a script), because NWNT writes a line break that way.

Change the text, or keep GFF as JSON. A field with no label (BioWare's tileset palettes have one, so a copied palette can) is written, read, and packed by Moonglow, but `nwn_nwnt` cannot read it back, so `nasher pack` fails on that file.

`mg init` and `mg build` do the same from a terminal or build pipeline ([Command-line tools](11-command-line.md)).

## Merging in git

Git merges text by line. If two builders place objects or add areas,
their edits can conflict on the same lines of `.git.json` or
`module.ifo.json`. Git cannot merge binary GFF files such as `.are`,
`.git`, and `.utc` from a `.mod`.

`mg merge-gff` merges by object, area, and field. Set it up as a
*merge driver* so Git runs it whenever it merges the files you choose.

**Set it up once per clone.** Commit this in the repository's `.gitattributes`:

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

Then name the driver in each clone's settings, once (git takes no commands from a cloned repository):

```sh
git config merge.mg-gff.name "Moonglow GFF merge"
git config merge.mg-gff.driver "mg merge-gff %O %A %B --path %P"
```

- `mg` must be on the PATH, or named by its whole path. The Windows installer does not add it: name `mg.exe` in Moonglow's folder.
- A project's command (such as a team's update script) gets that path as `MOONGLOW_MG` and can name the driver with `git -c merge.mg-gff.driver="'$MOONGLOW_MG' merge-gff %O %A %B --path %P"`.
- `git config --global` sets it up for all your repositories.

Then `git merge`, `git pull`, `git rebase`, and `git cherry-pick` use the driver.

### How the driver merges

A value changed on one side is taken. The same change on both sides is no conflict. Different changes on both sides are a **conflict**.

**An area's placed objects** (creatures, doors, placeables, waypoints, triggers, encounters, sounds, stores, and items on the ground) merge object by object. Objects added on either side are kept. One removed on a side and unchanged on the other is removed. Removed on one and changed on the other is a conflict. Edits on both sides merge field by field.

GFF gives objects no id, so the driver matches them by these tests in order:

1. Same in every field.
2. Same `ObjectId`, where both have one.
3. Same blueprint (`TemplateResRef`), tag, and position.
4. The only object left with its blueprint and tag (so a moved object still matches).
5. The only object left with its blueprint and position (so a retagged one does too).

An object both moved *and* retagged counts as removed plus added. If the other side changed it, that is a conflict, not a lost edit. Blueprint alone never matches: one side might remove an object and place another of the same blueprint elsewhere, and the change would land on the wrong one.

**Other data:**

- **The module's area list** is a union: the base's areas, minus removals, plus each side's new ones.
- **Localized strings** merge by language, so your English and their French of a name are both kept. Only a language both changed conflicts.
- **Lists merged by identity:**
  - Variables by name and type (an int and a string of one name are two variables, as in the game).
  - Haks and cached scripts by name.
  - A creature's feats, classes, and spells by what they are.
  - Equipped items by slot.
  - Journal quests by tag, and their entries by number.
  - Faction standings by faction pair.
- **Inventories** merge by item (blueprint and grid place). Items put in different places are both kept, and overlaps are not checked. A store's panes merge by pane, an encounter's creatures by blueprint, item properties by property and subtype, and special abilities by spell.
- **Every other list** (tiles, skills) merges by place. Items added at one place on both sides conflict.

If only one side changed a list, the driver takes it in that order.
For an item-by-item merge, it keeps the order if only one side moved the original items.
It inserts each new item after its predecessor, ours first if both sides
chose the same spot.

Two different orders for the original items cause an order **conflict**
(`CONFLICT /Mod_HakList/(order)`). This applies to all lists because
order can matter to the game. For example, it sets hak priority.
Use `--prefer` to choose one side's order.

**Conversation lines** (NPC entries and PC replies) are numbered by their place, and links use the numbers.

- If both sides changed the lines differently, the driver checks that each original line still has the same parent, from the top down. Speaker and complete text (talk table number and all translations) must identify exactly one line among siblings. Two identical replies can be ambiguous even if the reply count is unchanged.
- If both builders edited only text, edits merge by line number and language. All links and other line fields must be unchanged, with no identical siblings. Two edits to the same translation conflict.
- Moving a reply between branches can leave link numbers unchanged. An edited line that takes another original line's complete text and speaker is treated as a possible move, even under another parent. Two branches that already offered **Continue** can still have their replies translated separately.
- Replacing a line with entirely new wording looks like rewriting it. If only text changed, it is treated as a rewrite, so check the translations.
- Matched lines merge field by field, and links by the line they lead to. New lines keep your numbers, and theirs are numbered after yours with links updated. Even with `--prefer ours`, their additions stay in a successful merge.
- A second merge, rebase, or Aurora save can renumber a line. To match it, the driver also needs list positions as struct IDs and a word count agreeing with the file's stored text (talk-table words can prevent a match). On-screen reply order can differ from storage order.
- When a match is uncertain, the lines form one **conflict** at
  `/(lines)`. A script added to a reply by number could land on the
  wrong reply after another builder rewrites a greeting and adds replies.
  Use `--prefer` to take one side's lines and links together. Apply the
  remaining changes by hand. End scripts and delays merge separately.
  If only one side changed lines, the driver takes those lines, including
  deletions.

### Results and conflicts

The driver writes the result to your file (`%A`) in its original format.
GFF stays binary. For JSON and NWNT, the driver follows `nasher unpack`
for key order, decimal places, and codepage. It looks for a nasher project
above `--path` or your file, then in the working folder (the repository
root for Git). Use `--project DIR` to specify another project.

When all three files are JSON, the driver treats `-0.0` and `0.0` as the
same value. A teammate can move an object while you change its tag, even
if your editor also changes the sign of zero.

If the result matches your file, the driver leaves its bytes intact.
If it matches theirs, you get their file.

**On a conflict**, the command exits with an error, leaves your file as it was, and prints each conflict with its path, for example `CONFLICT /Placeable List[plc_chest "CHEST" at 10, 4.5]/Tag: "CHEST" -> ours "RED", theirs "BLUE"`. Git marks the file unmerged.

Beside your file it writes a **conflict file** with `.conflicts` added (`src/area1.git.json.conflicts`), which does not end in `.json` so nasher does not take it as a resource. It holds the edits that turn your version into the merge, in the form `mg apply` reads ([Edit files](11-command-line.md#setting-fields-and-edit-files)): first their non-conflicting changes, then their side of each conflict. Each edit's `note` says which:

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

- Applied as is, it takes their side of every conflict.
- To keep your side of a conflict, remove that conflict's edits and keep the others in order.
- Overlapping conflicts form a group (for example both reordered a list and both changed a value in it, so the order edits move items). The note says `conflicts 1 and 2 of 2`. Remove all of a group's edits, or none.

Then apply the file to the project (the folder with `nasher.cfg`) or module folder, and tell git it is merged:

```sh
mg apply . src/area1.git.json.conflicts
git add src/area1.git.json
rm src/area1.git.json.conflicts
```

"Ours" and "theirs" are git's terms. In `git merge` or `git pull`, ours is your branch and theirs the branch merged in. In `git rebase`, ours is the branch you rebase onto and theirs is your own commits. With `--json`, `conflict_file` names the conflict file, and each conflict's `edits` lists its edits by position in it (0 is first).

To take one side for every conflict instead, use git's three copies:

```sh
git show :1:src/area1.git.json > base.json
git show :2:src/area1.git.json > ours.json
git show :3:src/area1.git.json > theirs.json
mg merge-gff base.json ours.json theirs.json --prefer theirs -o src/area1.git.json
git add src/area1.git.json
```

Or take one side's whole file (`git checkout --ours FILE` or `--theirs`), or make the change in Moonglow. The command needs no game installation, and `--json` prints conflicts for a script or bot.

### The claims table driver

For [Claimed areas](#claimed-areas), `mg merge-claims` merges the table
by area.
All three tables need the same columns. If two new claims share the last
row number, the driver keeps yours and renumbers theirs. It takes any
one-sided change, including a release, handoff, merge, or removal.

Different changes to one area conflict, even if both builders reclaim it.
For `CONFLICT kz_square: … -> ours …, theirs …`, choose `--prefer ours`
or `--prefer theirs`.

Set it up like the GFF driver, with the table's path from the project file's `[claims] file`:

```
# .gitattributes
claims/claims.2da merge=mg-claims
```

```sh
git config merge.mg-claims.name "Moonglow claims table merge"
git config merge.mg-claims.driver "mg merge-claims %O %A %B --path %P"
```

## The project file (moonglow.toml)

A team keeps its Moonglow rules with its module, in version control, in a `moonglow.toml` file: beside `nasher.cfg` in a nasher project, or at the root of a module folder. Moonglow reads it when the module opens and again when it changes, even with Tools › Options › Folders' reloading off, and says so in the log. An open window (Setup Store) follows the new rules.

A `.mod` shares its folder with other modules, so its files use its name.
For `krezk.mod`, use `krezk.moonglow.toml` and `krezk.variables.toml`.

Moonglow reports and ignores `[claims]`, `[commands]`, `[plugins]`,
`[haks]`, `[builder]`, `.moonglow/user.toml`, and the `upload`,
`cache`, and sign-in settings in `[nwsync]`. It uses `source`, `manifest`, and `keep`
from `[nwsync]`. Share the settings file with the module so others can
open it with its NWSync content in Moonglow's cache.

Without the file, Moonglow behaves as for any module.

The file, like `.moonglow/user.toml`, is UTF-8. Moonglow also reads one with a stray character in another encoding (a comment saved as Windows-1252) and the log names the line. But features that write to it (Mark as Used, a plugin's setting, your builder code, typed-text lines) refuse until you save it as UTF-8, so that the character is not lost.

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

Names are matched by globs, ignoring case: `*` any characters, `?` one character, `[abc]` one of those, `{a,b}` either.

| Key | What it does | Without it |
| --- | --- | --- |
| `[make_static] keep_variables` | A placeable with such a variable stays dynamic. `[]` means variables do not keep it dynamic. | Any variable keeps it dynamic. |
| `[make_static] keep_tags` | A placeable with such a tag stays dynamic. A tag named as text by a module script already keeps it dynamic, so list tags that a script builds or names only in compiled form. | None. |
| `[make_static] keep_resrefs` | A placeable from such a blueprint (`TemplateResRef`) stays dynamic. | None. |
| `[tags] unique` | Tags allowed on only one area or placed object. Verify Module warns (`tag-unique`). | None. |
| `[tags] unique_in_area` | Tags allowed on one object per area (an area's own tag counts in that area), as for a store a script finds as the nearest with that tag. Verify Module warns (`tag-unique`) on two in one area, and a paste counts them in the target area. These rules override `unique`: with `unique = ["KZ_*"]` and `unique_in_area = ["*_STORE_*"]`, `KZ_SQUARE_STORE_1` can be once in each area. | None. |
| `[tags] paste_warning` | Which duplicate tags a change reports. A change is a paste, copy, typed tag, placed object, or `mg set`. `"custom"` reports tags that a builder set (not the blueprint's) and those in `unique` and `unique_in_area`. `"any"` reports any. `"unique"` reports only those in the two lists. `"off"` reports none. A static placeable's tag is never reported. A `unique_in_area` tag is reported only when it is twice in one area (with `"any"`, also across areas). If set, this has priority over Tools › Options › General › Show duplicate tags warning. | The builder's option: `"custom"` when it is on, `"unique"` when it is off (the default). |
| `[store] open_script` | Script the shopkeeper's reply runs to open the store. Moonglow writes no script. | An `openstoreNNN` script that calls `OpenStore`. |
| `[store] tag` | The store's tag. `{area}` is the area's tag, `{n}` the first number no object has (for a `unique_in_area` tag, none in the area). | With `[store]`, the blueprint's tag, numbered if taken. Without it, the blueprint's tag, as Aurora. |
| `[store] blueprint` | The store blueprint chosen at first. | None. |
| `[store] keeper_variable` | A String variable set on the shopkeeper to the store's tag. | None. |
| `[resrefs] pattern` | How proposed ResRefs are made. `{name}` occurs once. `{code}` (builder code) and `{kind}` (text by `kinds`) at most once each. The rest is letters, digits, and `_` (`"{name}_{code}"`, `"t{code}{name}"`). Without `{code}`, it is the team's prefix for everyone, with a code or not (`"tdod_{name}"`, `"tdod_{kind}{name}"`). | `"{code}_{name}"`, where a builder has a code. |
| `[resrefs] kinds` | The `{kind}` text by resource kind: `area`, `creature`, `door`, `encounter`, `item`, `placeable`, `sound`, `store`, `trigger`, `waypoint`, `script`, `conversation` (`{ creature = "n_", item = "i_" }`). Unnamed kinds have none. | No `{kind}` text. |
| `[used] scripts`, `conversations`, `blueprints` | What [Unused](09-build-and-test.md#what-counts-as-used) (Build Module, `mg verify --unused`) counts as used though nothing names it: a script `ExecuteScript` runs by a runtime-built name (`"j_ai_" + sMode`), a blueprint `CreateObject` makes that way (any type, by ResRef), or a conversation started that way. Names and globs follow Verify's leave-outs (`*`, `?`, `[abc]`, `[a-z]`, `[!abc]`, `{a,b}`, case ignored) on the ResRef. Build Module's **Mark as Used** and **Counted as Used**, and `mg used`, write this key and keep the rest of the file. Aurora never touches it. | None. |
| `[verify] skip` | What [Verify](09-build-and-test.md#verify-module) leaves out for everyone. The words are those of **Options › Verify**'s **Also leave out** and `mg verify --skip`: groups, checks, reference categories, haks, folders, resources, hak globs (`"hak:cep2*"`), and resource globs (`"ashto_*.mdl"`, `"[tz]cn01.set"`). A resource glob matches the whole name with its extension, and case is ignored. Use it for known-bad hak content that the module does not use. Each builder's own Options (or `--skip`) still apply too. The summary line and the JSON's `skipped` say where each came from (`from the project`). A word that Verify cannot read is not used, and warns with its line when the module opens and on each Verify. A word that leaves nothing out warns on Verify. This is the team's section: in `.moonglow/user.toml` it warns. Moonglow 5.18.0 warns "[verify] is not a section Moonglow reads" and reads the rest. | Only what each builder leaves out. |
| `[tilesets] hidden` | Tilesets (resref or glob, as `["zcn01", "z*"]`, case ignored) left out of the [Area Wizard](04-areas.md) and Change Tileset lists, for versions the team does not want picked (the game's set, its EE facelift, or a hak's copy). They stay in the load order, and areas on them work and are named as usual. **Show hidden tilesets** (off at open) lists them. Change Tileset always lists the area's own. | All listed. |
| `[pack] compile_models` | **Build › Pack** (and `mg build`) compiles ASCII `.mdl` models into the target file, as **Compile Models** does, each against its supermodel from the project, haks, or game. A model that cannot compile (errors, or no supermodel) goes in as text, and the log says why. Sources stay text. | Models go in as text. |
| `[lights] generated` | [Custom Light](04-areas.md#lights-of-any-color-and-reach) (lights of any color and reach, as a model and `placeables.2da` row in a hak) on or off for everyone, overriding Tools › Options › Area. | Each builder's Tools › Options › Area (off by default). |
| `[lights] hak` | Hak Custom Light offers first (name, `.hak` optional), if one of the module's. | The builder chooses. |
| `[lights] first_row` | Lowest `placeables.2da` row a light takes, above rows other haks may add. Maximum 65535 (the game's last). Past it, Moonglow warns and makes no light. | End of the table. |
| `[bake] rows` | Rows [Bake Walkmesh to Transform](#baked-walkmeshes) takes (`"16500-16999"`), maximum 65535. A bake skips rows the game's table already has. | The command is not offered. |
| `[bake] hak` | Hak (`.hak` optional) for baked `.mdl` and `.pwk`, in your user folder's `hak`. The first bake puts it at the top of the hak list. | The command is not offered. |
| `[bake] names` | Start of baked model names: letters, digits, `_`, at most 12, then four digits. | `"mgbk_"` |
| `[bake] rows_file` | Rows file beside the project file (inside the project), read by the build. | `"baked_rows.toml"` |
| `[talk] typed` | [Text typed](#text-typed-into-the-talk-table) goes into the talk table (`true`) or stays in the field (`false`) for everyone, overriding Tools › Options › Language. Options shows the project's value and keeps your switch for other modules. | Each builder's option (off by default). |
| `[talk] lines` | Custom talk table lines for [typed text](#text-typed-into-the-talk-table) (`"100000-149999"` or `[100000, 149999]`). Line 0 is StrRef 16777216. Also set from Module Properties › Custom Content. | End of the table. |
| `[talk] map` | `mg tlk-alloc`'s map, from the project root, inside the project. Lines it gives keys (in use or retired) are never taken. | None. |
| `[talk.builders]` | Each builder's part of the lines, by code (`ab = "100000-109999"`). One without a part takes from `lines`, past all parts. | All take from `lines`. |
| `[claims] file` | The team's [claims table](#claimed-areas), from the project root, inside the project. | No claims. |
| `[claims] others` | For another builder's area: `"warn"` (Moonglow says so, and a save asks before writing a change) or `"read-only"` (no changes). | `"warn"` |
| `[claims] unclaimed` | For an unclaimed area: `"edit"` (as without a table) or `"warn"` (as another builder's). | `"edit"` |
| `[claims] protected` | Areas (ResRefs, globs) whose Tag and ResRef are [kept](#protected-areas), besides the merged ones. | None. |
| `[haks]` | Each hak's [source](#a-haks-source): a nasher project folder inside the project, by hak name. A quoted folder (`"."` is the root), or `{ path = "…", target = "…" }`. Without `target`, the target whose file is the hak's name. | No links. |
| `[commands]` | The [project's commands](#the-projects-commands), by name (letters, digits, `_`, `-`): text, or `{ run = "…", windows = "…", unix = "…", label = "…" }`. `windows` and `unix` replace `run` there, and `label` is the menu name. `on_open` is not a command: it names one that [runs as the module opens](#a-command-as-the-module-opens). | None. |
| `[nwsync] upload` | Command [Upload](09-build-and-test.md#uploading-to-the-web-server) (Build › Publish to NWSync) runs to send the folder to the web server, once per part (`{part}` is `data`, `manifests`, or `latest`, and `{folder}` is the folder), from the folder. Text, or `{ run = "…", windows = "…", unix = "…", input = true }`. Moonglow asks before first running it, as for project commands. `.moonglow/user.toml` overrides the team. | The one in Options › Folders. |
| `[nwsync] source` | The NWSync server for the haks and talk table, as nwserver's `-nwsyncurl` (`"https://nwsync.example.org"`), or a [repository folder](09-build-and-test.md#nwsync-content-instead-of-haks): `"file:///srv/nwsync"` (on Windows `"file:///D:/nwsync"`), a whole path, or `"../nwsync"`. Paths starting `./` or `../` are from the project folder (for a `.mod`, its folder). Moonglow reads the content [without the hak files](09-build-and-test.md#nwsync-content-instead-of-haks), from it, the game's NWSync storage, and its cache, ahead of disk haks. `.moonglow/user.toml` overrides, and it can be beside a `.mod` (`krezk.moonglow.toml`). | Haks from disk only. |
| `[nwsync] manifest` | Which manifest: `"latest"` (the server's newest, or the newest on this machine if the server cannot be asked) or a SHA-1 to stay on. `.moonglow/user.toml` overrides. | `"latest"` |
| `[nwsync] cache` | Download folder (whole path). A persistent world's first download can be gigabytes. Read only from `.moonglow/user.toml`, so neither the team's nor a `.mod`'s file chooses where Moonglow writes. A `.mod` uses Moonglow's cache. | `nwsync` in Moonglow's cache folder (`~/.cache/moonglow`, `%LOCALAPPDATA%\Moonglow\cache`, `~/Library/Caches/Moonglow`). |
| `[nwsync] token`, or `user` and `password` | Sign-in to a [private NWSync server](09-build-and-test.md#a-private-server): token (`Authorization: Bearer`) or user and password (`Basic`). Read only from `.moonglow/user.toml`. In the team's file or beside a `.mod` it is refused (file and line named), never sent, and never shown. | None. |
| `[nwsync] host` | The one server the sign-in goes to (`"nwsync.example.org"`): no other host, port, or scheme. No plain `http://` except to this computer. Read only from `.moonglow/user.toml`. | The host of `source` in `.moonglow/user.toml`. Without either, no sign-in is sent, and Moonglow says so. |
| `[nwsync] keep` | Recently used manifests a [cache clean-up](09-build-and-test.md#cleaning-up-the-cache) keeps, besides the module's own. `.moonglow/user.toml` overrides, also beside a `.mod`. | 3 |
| `[nwnx] use` | Servers Moonglow runs (`mg serve`, `mg test`, `mg watch --serve`, [Test Module](09-build-and-test.md#test-module-with-nwnx)) load [NWNX](11-command-line.md#nwnx) for every builder with a `home`. A builder's `use = false` (in `.moonglow/user.toml`, which overrides) turns it off. Linux only: elsewhere the server runs without NWNX, and the Log says so once. | No NWNX. |
| `[nwnx] home` | NWNX's folder on this machine (with `Binaries/`, holding `NWNX_Core.so` and plugins, and `NWScript/`): a whole path, `~/`, or from the project root. The team value is a default, and `.moonglow/user.toml` overrides. | NWNX off. |
| `[nwnx] env` | File of `NAME=value` server settings (`NWNX_CORE_SKIP_ALL=y`, `NWNX_UTIL_SKIP=n`…), from the project root. Moonglow adds `LD_PRELOAD` and `NWNX_CORE_LOAD_PATH`. `.moonglow/user.toml` overrides. | NWNX defaults (all plugins load). |
| `[plugins] folder` | The project's own plugins folder, inside the project ([A project's own plugins](15-plugins.md#a-projects-own-plugins)). | `plugins` |
| `[plugins."<plugin id>"]` | A plugin's `project`-scope settings, by name (quoted because the id has dots). The Plugins tab's Settings… and the plugin write them here, keeping the rest of the file. | The settings' defaults. |
| `[palette.<id>]` | A [palette grouping](#palette-groupings), another Group by view. Any number. | Only category and Source. |
| `[palette] stock` | The game's own blueprints: `"show"`, `"mark"` (**game** mark), or `"hide"` (out of palettes and search, and Verify warns on placed ones, `stock-blueprint`). See [The game's own blueprints](05-blueprints.md#the-games-own-blueprints-stock). | `"show"` |
| `[fields.<type>]` | The team's [names, tooltips, and hidden fields](#field-names) for the `door`, `placeable`, and `creature` editors, by GFF label. | Moonglow's names, all shown. |

See [Make Placeables Static](04-areas.md#static-placeables-many-at-once), [Duplicate tags](04-areas.md#duplicate-tags), [Setup Store](04-areas.md#setup-store), [claimed areas](#claimed-areas), and [the project's commands](#the-projects-commands).

Moonglow and `mg` report unknown keys, unknown sections, and wrong
value types by file and line, as in `moonglow.toml:12: "colour" is not a key of [store]`.
They read the rest. If TOML syntax is invalid, Moonglow ignores the
file until you fix the indicated line.

Keep the claims table, talk map, grouping `from`, and bake rows inside
the project. Moonglow reports absolute paths and paths with `..` and
refuses to read or write them.

### Your own settings and plugin permissions

Keep your `[builder] code` and `user-project` plugin settings
(`[plugins."<plugin id>"]`) in `.moonglow/user.toml`. Moonglow creates
`.moonglow` with `*` in its `.gitignore` and warns if you made the folder
without one. It reports and ignores team sections in your file and
`[builder]` in the shared file.

Moonglow stores the project commands you [allowed](#the-projects-commands)
outside the project files.

```toml
# .moonglow/user.toml
[plugins."tdod.rules"]
code = "ab"
```

**Which of the project's plugins can run is never in the project's files**, because a repository could ship answers that "allow" its own plugins before anyone was asked. Moonglow keeps your answers in its own folder ([A project's own plugins](15-plugins.md#a-projects-own-plugins)). A `[project_plugins]` section in either file is reported and allows nothing. No setting does.

### Baked walkmeshes

[Bake Walkmesh to Transform](04-areas.md#selecting-and-arranging-objects) (an area's Position menu, or `mg bake-walkmesh`) gives a placed placeable a walkmesh that follows its visual transform. It copies the model into the project's hak and adds a `placeables.2da` row.

The highest hak with `placeables.2da` wins, so Moonglow does not write the table. It writes the rows into the project's **rows file**, and the project's own build adds them to the table it writes (as a team's library build adds its palette lists). Edit the rows file in Moonglow, not by hand:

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
- `copy_of` is the row whose every column it copies.
- `model` is its `ModelName`.
- `label` is its `Label`. Spaces are kept, quoted as 2DAs quote them.

If the whole file cannot be read, Moonglow says why by line and bakes nothing. Until the build adds a row, the game has none. Moonglow draws such a placeable as the build will make it, and Verify says so. A module cannot carry the table: the engine reads `placeables.2da` only from a hak or `override`.

**Verify Module** (and `mg verify`) compares the bake with the game's table:

| Check | Finds | |
| --- | --- | --- |
| `bake-rules` | What is wrong with `[bake]` (a range past row 65535, or a missing key) or with its rows file. Also, rows of the range that the game's `placeables.2da` holds already. A bake passes over those rows. | Warnings. A rows file that cannot be read is an error. |
| `bake-row-pending` | A row of the rows file that the `placeables.2da` of the module's haks does not have (the build has not added it yet), or has with another model. | A warning. |
| `bake-unused` | A row of the rows file that no placeable of the module (placed, or a blueprint) uses now. Also, a baked model in the hak that no row names. | A warning. A save offers to clean them up. |

### Palette groupings

A **grouping** shows a palette's blueprints under groups of the team's own, besides their categories. TDoD, for example, groups placeables by what they are (Tables, Seats, Food) and by theme.

- The palette's [Group by](05-blueprints.md#grouped-another-way-group-by) offers each grouping in the palettes it is for.
- Moonglow copies nothing and changes no palette file. The game, the DM's Creator, and Aurora show the palette's own categories.
- Each grouping is a table `[palette.<id>]` (the id is the key), with its groups as `[[palette.<id>.group]]` in the order shown. Any number of each.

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

The `from` file holds groups by name, each a list of ResRefs. A bare ResRef counts in every palette the group is offered in, and one with a type (`dd_x.uti`) only in that type's palette. A group named only in the file is also a group, after those in `moonglow.toml` in file order. A group named in both gets the list besides its rules. A group can hold several types.

```toml
# palette_kinds.toml: written by the library build; edit its rules, not this file
"Tables" = ["dd_n2e_table2", "dd_vil_tbl01"]
"Animals" = ["dd_cat01.utp", "dd_wolf01.utc"]
```

A blueprint goes under every group whose words, patterns, or list take it, else under **Other**. What Moonglow does not understand is reported in the log by file and line, and by Verify (`palette-rules`). Examples are a key, a type, a bad regular expression, a missing or non-TOML `from` file, and an entry that is not a ResRef. The grouping works without it. Verify also notes:

- A group no blueprint of its palettes falls in, in the standard or custom palette (`palette-group-empty`).
- Blueprints a `from` file lists that are nowhere in the module, its haks, or the game (`palette-list-missing`).

`mg find MODULE --palette-group Kind/Tables` lists a group's blueprints (`Kind/Other` lists the ungrouped), with palette and category. Every project also has the built-in **Source** grouping (Game, Haks, Module, Override). Do not give a grouping the id `source` or title Source unless you want yours in its place.

The plain `[palette]` table holds one key, `stock`, for the game's own blueprints:

```toml
[palette]
stock = "hide"      # "show" (the default), "mark", or "hide"
```

`"mark"` puts a **game** mark beside each. `"hide"` leaves them out of the palettes, and Verify warns about each object placed from one (`stock-blueprint`). Another value is a Verify note (`palette-rules`), and they show. Do not use `stock` as a grouping id (`[palette.stock]` is a note too). See [The game's own blueprints](05-blueprints.md#the-games-own-blueprints-stock).

A module can lack a custom palette file (a nasher project's `src` often does). Moonglow then compares groupings with what the palette pane's Custom shows: the module's own blueprints, as Build's Palettes would list them. (`mg find` lists the module's haks' blueprints there too.)

### Field names

A team can rename fields of the door, placeable, and creature editors, give them tooltips, or hide them (for example, name the Fortitude a team uses as door armor class "Armor class"). Editors then show the team's words ([The project's names for fields](05-blueprints.md#the-projects-names-for-fields)).

- Tables are `[fields.door]`, `[fields.placeable]`, and `[fields.creature]`, applying to blueprints and placed objects of that type.
- The key is the field's GFF label as **Advanced › Edit GFF** shows it (`Fort`, `OpenLockDC`). Case matters.
- The value is a table with these keys:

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

A table can name any field that the editor draws as a row:

- The names, tag, appearance, and category.
- The lock, trap, and transition fields.
- The scripts, the Advanced page's fields, the description, and the comment.
- A creature's statistics, colors and body parts, alignment, and associates.

It can also name a field in a struct, a list and its columns, or a row of several fields (next section).

Some rows set two fields. Name the first, and its name, tooltip, and visibility apply to both: `HP` (with `CurrentHP`), a creature's `HitPoints` (with `CurrentHitPoints`), and a door's `GenericType_New` (with the older `GenericType`). A creature's alignment presets show while `GoodEvil` or `LawfulChaotic` shows.

#### Fields in a struct, lists, and rows of several fields

A key can also be a path or a row name, quoted because it has a slash or colon:

- **A field in a struct:** struct label, slash, field label, as **Edit GFF** shows them (`"MiscVisuals/MouseCursor"`).
- **A list:** its label (`ClassList`). `label` titles its page or section, and `hidden = true` hides it, keeping the entries in the file (copy and paste keep them).
- **A column of a list:** list label, slash, column label (`"ClassList/Class"`), with no entry number. It applies to every entry. `label` is the column heading, and `tooltip` is on it.
- **A row of several fields:** `row:` and Moonglow's row name (`"row:Scale"`).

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

A row showing one field is named by path. A row showing two or more needs a row name, because no one field is the row: highlight color has red, green, and blue, and scale has three (or the older `VisualTransform`). A row that keeps a second field in step (`HP` with `CurrentHP`) keeps the first field's key.

These are the paths, lists, and row names each editor shows. A column that cannot be hidden (without it you cannot add an entry, or the list is useless) gives a note for `hidden = true`, and its `label` and `tooltip` apply.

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

A page hides only when all its lists are hidden (a creature's Inventory page needs both `Equip_ItemList` and `ItemList`), and Moonglow always shows one page. A table cannot name a class's spells (listed in each class entry), the columns of the Feats page and inventory, or the columns of the texture, animation, and shader tables.

Moonglow also reads these tables beside a `.mod` (`krezk.moonglow.toml`), as palette groupings: they are words to show and run nothing. They are not read from `.moonglow/user.toml`, being the team's. What it cannot use is reported by file and line in the log and `mg verify`'s notes, and the rest is read:

- A type other than `door`, `placeable`, or `creature`.
- A label, path, or row name the editor does not show (if only the case is wrong, the note gives the right key).
- A path with an entry number (`"ClassList/0/Class"`), with the column path given.
- An unquoted dotted path (`MiscVisuals.MouseCursor`), which TOML reads as nested tables, with the path to write given.
- `hidden = true` on a column that cannot be hidden.
- A key other than `label`, `tooltip`, or `hidden`, a wrong-kind value, or an empty name.

### Your builder code

Two builders' wizards can both propose `merchants001`, making one file of two in version control. A builder code prefixes proposed ResRefs: `ab_merchants001` and `cd_merchants001`.

**Edit › Builder Code…** sets it (or `mg builder-code PROJECT CODE`, [Command-line tools](11-command-line.md)):

- Letters, digits, and `_`, at most 8, kept in lower case. The window shows what it makes of a name, and **No Code** removes it.
- It is written into `.moonglow/user.toml`, keeping the rest. It works with a module folder or nasher project, not a `.mod`.
- If your code holds claims in the project's [claims table](#claimed-areas) (probably another builder's), Moonglow says so as you type it, and in the log (or `mg builder-code` says so) after you set it. Two builders with one code share claims and new resource names.

```toml
# .moonglow/user.toml
[builder]
code = "ab"
```

- A name that would make the ResRef too long is cut, keeping the code (16 characters: `ab_areatransi001`).
- A name already starting with your code does not get it twice (a copy of `ab_chicken001` is `ab_chicken002`). Another builder's code stays part of the name.
- The team's `[resrefs] pattern` places the code.
- Without a code, ResRefs come from names alone, as Aurora makes them, unless the team's pattern has no `{code}`: then it is the team's prefix for everyone (`tdod_{name}`, or `tdod_{kind}{name}` with `[resrefs] kinds`, such as `tdod_n_guard` for a creature).

The pattern is used by:

- The Area Wizard (which shows the ResRef under the name), the Creature Wizard, and every blueprint wizard (ResRef field hint).
- **Reuse › Add to Palette** (`ab_wswls003` for a placed `nw_wswls001`).
- **Setup Store**'s conversation and script (`ab_store001`, `ab_openstore001`).
- **Edit Copy…** in the module tree and palette (`ab_nw_chicken001`).
- The Script Wizard's names (`ab_sc_001`, `ab_at_001`).
- **New Script…**, **New Conversation…**, **New NUI Window…**, and **Add Popup Text…**, whose names start with the code, with the cursor where the name goes (after `ab_`, or before `_ab` with `{name}_{code}`).
- **Import Conversation**'s conversation, named after its file (`ab_night_watch`).
- Plugins asking with `ctx.module:new_name` ([Plugin API](17-plugin-api.md)). `ctx.terrain:new_area` names areas as the Area Wizard does.

What you type is taken as typed, in those names (you can erase the code for a script that must have its own name) and in a wizard's ResRef field. If a typed ResRef lacks the code, the wizard offers a button that adds it (**Use ab_shop**). If the module already has it, the Creature Wizard makes the next free ResRef from it, with the code (`ab_guard`).

### Described variables

Scripts read local variables by name and type, and a mistake fails silently. A variable read as another type has that type's empty value: an Int read as a String is `""`, and a String read as an Int is 0. A name matches only in its own case (`tdod_lit` is not `TDOD_LIT`), as the game's server shows.

A team describes its variables in `variables.toml` beside `moonglow.toml` (or without one). Beside a `.mod` it is `krezk.variables.toml`, as a table's columns are described beside the table. It gives each variable's type, values, object kinds, requirements, default, and help.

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
| `[name]` | A variable of that name (case matters), up to 1024 characters, which is what Aurora's Variables window takes (the game reads longer). A glob (`["tdod_rental_*"]`, quoted, with `*`, `?`, `[abc]`, and `{a,b}`) describes every matching variable without its own entry, and can be any length. | |
| `type` | `"int"`, `"bool"`, `"float"`, `"string"`, `"object"`, or `"location"`. A bool is an Int 0 or 1, as the game keeps it. It has no `values`, `min`, or `max`, and its `default` is 0 or 1. | Any type (the log says so). |
| `on` | Object kinds: `module`, `area`, `creature`, `door`, `encounter`, `item`, `placeable`, `sound`, `store`, `trigger`, `waypoint`, for blueprints, placed objects, and held items alike. | Anything. |
| `values` | `["herb", "ore"]`, or values with meanings, `{ forge = "Smithing" }`. | Any. |
| `constants`, `prefix` | Values are a script's constants starting with the prefix (`constants = "tdod_kind_inc"`, `prefix = "TDOD_KIND_"`). The script is the project's (any folder), else the module's, else the game's. | |
| `table`, `column` | Values are rows of the project's, module's, haks', or game's table. An Int's value is a row number (named by `Label`). A String's is a `column` cell, or the row's `Label` without `column`. | |
| `other = true` | An unlisted value is also correct. | Only listed values. |
| `min`, `max` | An Int's or Float's range. | Any. |
| `help` | A line of help shown with the variable. | |
| `form = true` | A field on the **Project Variables** page (below), for one variable of Int, bool, Float, or String type. `form` on a pattern, a `runtime` variable, an Object, a Location, or a variable without a type is ignored, with a log note. | Only on the Variables page. |
| `label` | The field's name on that page (`label = "Breakable"`). | The variable's name. |
| `tag = "waypoint"` | A String that is the tag of a module object of that kind (`area`, `creature`, `door`, `encounter`, `item`, `placeable`, `sound`, `store`, `trigger`, or `waypoint`). Its field lists those tags. | Any text. |
| `resref = "dlg"` | A String naming a resource of that file type (`dlg`, `nss`, `utc`...). The field has the **…** resource picker. `tag` with `resref`, or either with `values`, `constants`, or `table`, is a note, and the first of values, `tag`, `resref` applies. | Any text. |
| `runtime = true` | Set by scripts while the server runs (state or a test hook), never kept in a file. `undescribed` does not report it, the Variables window does not offer it, and Verify says where one is kept. | Kept in module files. |
| `requires` | Variables needed beside it on the same object (`requires = ["tdod_rental_door"]`). Without them it does nothing the scripts want. | Not needed. |
| `default` | The value scripts take when unset (a number for Int or Float). A Variables window row of that name takes it. | |
| `[[rules]]` (anywhere, with `variable`, `is`, `require`) | Where `variable` is `is` (or set at all, without `is`), `require` must be set on the same object, like a table rule. | |
| `undescribed` (top) | Name globs that are the project's. A matching, undescribed variable is reported with the nearest described name or builder glob (a typo). | Not reported. |

What Moonglow does not understand is logged by line, as for `moonglow.toml`, and the rest is read. It rereads the file when it changes.

#### The Variables page and window

These show an object's, blueprint's, area's, or module's variables. The page is the list in place. The window opens from the Advanced page's **Variables (N)…**.

- Typing a name offers the described variables for that object (with type and object kinds), then pattern names (`tdod_rental_*`) by their fixed start (`tdod_rental_`), to type on. Click an offer, or use **Down**, **Up**, and **Enter** (which then takes the offer, not OK). **Escape** closes the offer, not the window.
- A chosen (or fully typed) variable takes its type, and you pick a value from its values (more than 30, such as table rows, get a Filter field). Help is the name's tooltip. A name with a `default` takes it as value.
- Under the list, the window says what the description finds wrong: a wrong type, an unlisted value, the wrong kind of object, the wrong case, an undescribed name like the project's, or a name that only the scripts set.
- It also says what a variable needs beside it that the object lacks (*tdod_rental needs tdod_rental_door beside it*).
- OK (or leaving the field on the page) writes it as you have it anyway.

#### The Project Variables page

An object, blueprint, area, or the module has this page when a variable with `form = true` goes on it. A variable without `on` goes on every kind of object, as in the Variables window. The page is on the rail after Variables, and is absent when no variable applies.

- Each variable is one row, in the file's order, named by its `label` or else its name. Point at the name to read its description and `help`.
- The field depends on the description:
  - A bool has a check box.
  - `values`, `constants`, or `table` give a list.
  - An Int or Float has a number box, with its range (`1 to 60`) beside it, which the box enforces.
  - `tag` gives a text box and a list of tags. You can type another tag.
  - `resref` gives a resource box with **…**.
  - A plain String has a text box.
- An unset variable shows **Not set**, with its `default` (or nothing) in gray. The scripts use the default when it is unset.
- Setting a value adds the variable with its described type. **Clear** removes it. Each change is one Undo step, named for the field ("Undo Breakable", "Undo Clear Breakable").
- If the object has the name with another type, the row says so and shows Not set. Setting it replaces the variable with one of the described type.
- With several objects, the field shows the first object's value, with a "≠" mark if they differ. What you set goes to each, and each keeps its other variables.
- An area's variables are in its GIT, where the game reads them.
- The Variables page still lists every variable.

#### Checking variables

**Verify Module** (and `mg verify`) compares every module variable with the descriptions:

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
| `var-runtime` | A variable described as the scripts' own (`runtime = true`) that is kept in the module. It is there from the start, on every server. (A test's hook set in this way fixes every roll.) A glob of the scripts' can take a variable whose name is near a name of its own entry, or near a name that a builder's glob takes. Then the check gives that name or glob, as `var-name` does. Examples: `tdod_lore_txt`, which `["tdod_lore_*"]` takes: `tdod_lore_text?`. `tdod_rentl_term`: `tdod_rental_*?`. Verify's **Remove the variable** removes it. | An error: Verify fails. |

An entry's own name describes it, else the first matching glob, so put builders' globs before the scripts' globs. A scripts' glob can take a builder's typo, which `var-runtime` then reports with the nearby builder name or glob. A plugin's tests can run these checks and `tag-unique` on a fixture project (`builtin = "var-runtime"`, [Writing plugins](16-writing-plugins.md#a-plugins-own-tests)).

- `mg vars MODULE` lists descriptions with values from scripts' constants and table rows (game, project, and haks). `--on placeable` limits to placeables.
- `mg vars MODULE --undescribed` lists instead the undescribed variables, with types, what and where they are on, and the near description (another case, or the nearest `undescribed` name, probably a typo).
- `mg areas --var NAME=VALUE` gives a described variable its type ([Command-line tools](11-command-line.md)).
- A plugin reads descriptions with `mg.vars.describe(name)` ([Plugin API](17-plugin-api.md#mg)).

### Claimed areas

Two builders changing one area at once make a conflict version control cannot merge. A team using git can keep a **claims table**, a 2DA file in the checkout saying who is building which area (so the team's checks can read it). Name it in `moonglow.toml` (`[claims] file`):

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

`Area` and `Builder` are required. Moonglow reads the others if present and keeps a team's own columns (such as a `World` column marking game-world areas). A row it cannot read is logged by line, as for the project file.

With your code set (**Edit › Builder Code…**):

- The module tree marks claimed areas: a check and your code (yours), a lock and their code in warning color (another's), or a pin (merged). Hover shows who claimed it and since when.
- Another builder's area (and, with `unclaimed = "warn"`, an unclaimed one) says so above its view and Properties, with **Claim This Area** beside it.
- With `others = "read-only"`, Moonglow takes no change to another's area from any window, a rename elsewhere that would change it, or a plugin. The area view's tools are off and its forms gray ([Areas](04-areas.md#claimed-and-protected-areas)). Other changes are refused, and the log says why.
- With warnings (the default), you can change it, and a save that writes the change asks first (**Areas Not Yours**: **Save Anyway**, or Cancel to leave it unsaved), as does a save of a warned unclaimed area. If the table is reread while the question is open (a pull, with reloading on), the list follows it, and if none is left, the save continues.

**Claim This Area** and **Release Claim** are in the area's menu in the module tree and on its tab.

- They write your row, creating the table and its folder if needed, changing one line or adding one at the end, so git merges two builders' changes to existing claims by itself.
- Two new claims at once add lines with the same number, which git calls a conflict. Keep both (numbers need not be in sequence, since Moonglow reads by Area), or use [`mg merge-claims`](#merging-in-git) as the merge driver.
- Commit the table with your work so others see it.
- Another builder's claim is theirs to release. Without a builder code, Claim is off.

Choose **Edit › Claims Table…** to open **Claims Table** in the Bottom
Dock. It lists the areas in the table and module, who claimed each and
when, which are merged or protected, and which the module lacks.

Click **Area**, **Whose**, or **Notes** to sort. Click again to reverse.
Click in the table, then use the arrow keys to move and Ctrl+C to copy
a row. Choose **Close Report** on the tab bar or in the command palette
to close the tab. The actions depend on who owns the claim.

- **Claim** a free area.
- **Release** or **Hand To…** one of yours (type another builder's code).
- **Take Over…** another's. Moonglow asks first, because their unmerged changes would be the conflict version control cannot merge. Ask them.

Each writes the table as the menus do. After a take over or hand on, tell the other builder, as Moonglow reminds you.

From the command line ([Command-line tools](11-command-line.md)):

- `mg claims PROJECT` lists every area and whose it is.
- `mg claims PROJECT claim AREA…`, `release AREA…`, and `hand AREA… --to CODE` do what the menus and tab do.
- `--force` takes, releases, or hands on another's claim, for the person who keeps the table.
- `merged AREA…` marks areas merged, with their current Tags.
- Several areas change all or none: if one is another's or not in the module, the table is unchanged.

### Protected areas

The game keeps a character's position by area Tag and first visits by area ResRef, so changing either on a live area loses them for everyone who has been there. An area is protected if the claims table says it is merged or `[claims] protected` names it.

Moonglow asks (**Protected Area**) before its Tag changes (Area Properties or any window), before **Rename…**, and before it is deleted. The main button does the action (**Change It Anyway**…), followed by **Make a Copy Instead…** and **Cancel**. A copy under a new ResRef and Tag is a new area and loses nothing. **Change It Anyway** (or Rename, or Delete) covers that one change.

- After **Rename It Anyway** opens the Rename window, closing it without renaming means the next rename or Tag change asks again. A Tag changed while the window is open also asks.
- One step can change several protected areas (Advanced Search's **Set a field** on Tags). The window names each, and **Change Them Anyway** covers those named.

**Verify Module** (and `mg verify`) compares merged areas with the table:

| Check | Finds | |
| --- | --- | --- |
| `claims-merged` | An area that the table says is merged and that the module does not have (renamed or deleted). | An error: Verify fails. |
| `claims-tag` | A merged area whose Tag is not the Tag that the table records. | An error: Verify fails. |
| `talk-range` | The [lines for typed text](#text-typed-into-the-talk-table) nearly used (a warning) or all used (an error). Also: `mg tlk-alloc`'s lines inside them, builders' parts that share lines, and a builder without a part where others have one. | Warnings, and an error. |

### The project's commands

A team with a git checkout keeps scripts to bring in others' work and give back its own (an update and a submit that commit, pull, merge, and push). `moonglow.toml` names them in `[commands]`, and **File › Project** runs them without closing Moonglow:

```toml
[commands]
update = { run = "bin/update", key = "Ctrl+Shift+U" }
submit = { run = "bin/submit", windows = "bin\\submit.cmd", label = "Submit for Review", writes = false }
```

A command is its text or a table of these keys:

- `run`, or `windows` and `unix` for those systems.
- `label`: menu name. Else the key name (`run_tests` as Run tests).
- `key`: its keys, as Tools › Options › Keyboard writes them.
- `releases_haks = false`: haks stay open while it runs, for a command that changes module files but no hak (an update that merges with git). The module is reread after, and if `module.ifo`'s hak list changed, the listed haks are then opened. Without it, haks are closed so the command can write over them.
- `writes = false`: writes no module files (a submit). Haks stay open.
- `input = true`: reads what you type (step 4).
- `view_picture = true`: gets [a picture of the area view](#a-picture-of-the-area-view).

The commands are also in **Quick Open** under Project, and in **Tools › Options › Keyboard** under Project Commands, where your keys replace `key`, kept by command name, so a team's `update` keeps its key across projects.

Choosing a command does this:

1. **Saves the module**, asking as on close (Save, Don't Save, Cancel), and about [areas not yours](#claimed-areas).
2. **Asks you to allow it**, the first time and whenever its text changes. **Run a Project Command?** shows what runs and where.
   - A project's files can name any program, which runs as you and can do all you can. Allow it only if you trust where the project came from.
   - Moonglow keeps allowances in its settings (your configuration folder), by project folder full path, command name, and exact text, never in project files. An `[allowed_commands]` in `moonglow.toml` or `.moonglow/user.toml` is ignored with a log note. The project in another folder asks again.
   - A command runs on module open only if `on_open` names it ([below](#a-command-as-the-module-opens)), after the same question.
   - The question does not block editing. If you change something while it is open, **Allow and Run** asks about it (Save, Don't Save, Cancel) first. It closes with its project.
3. **Releases the project files.** Moonglow stops the file watch and
   closes the module's haks so the command can replace them on Windows.
   It holds no other project files open. Area views keep their pictures
   until Moonglow reads the areas again.

   If a job still uses the game data, the haks stay open and the log
   tells you why. With `writes = false` or `releases_haks = false`,
   haks stay open and Moonglow skips the redraw.
4. **Runs it** in the project folder by the system's shell (`sh -c` on Linux and macOS, `cmd /S /C` on Windows), so a command starting with a quoted program (`"%MOONGLOW_MG%" tlk-alloc "my module"`) runs as written.
   - It sets `MOONGLOW_PROJECT` (folder), `MOONGLOW_BUILDER` (your code, if any), and `MOONGLOW_MG` (the full path of Moonglow's `mg`, `mg.exe` on Windows, whose installer does not add it to `PATH`, for scripts such as a merge driver with `mg merge-gff`). With `view_picture = true` it may also get `MOONGLOW_VIEW_PNG`.
   - Output goes to the log (errors in warning color) and the running window, which follows the last line. An unfinished line (`Continue? [y/N] `) shows at once.
   - **Cancel** stops the command and what it started (such as a `git`). Linux and macOS ask the process group to end and force it after two seconds. Windows stops the process tree.
   - It is over when its shell ends. A program it leaves running (`mg watch . &`, a server) continues, unread after the first second.
   - The log says done or the exit code. **File › Project › Command Output** shows the last output afterwards (the last 20,000 lines, the log keeping the rest), how it ended, and **Copy**.
   - **What you type:** with `input = true`, a line under the output takes text, sent by Enter or **Send**. The sent text follows the question line, grayed (`> y`), and is not logged. **Hide** shows dots and keeps a password out of the output. **End Input** closes input for a command that reads to the end.
   - Other commands have input closed, so a question gets an empty answer at once. Programs that ask on the terminal (`ssh` passphrase, `sudo`) cannot be answered. Moonglow sets `GIT_TERMINAL_PROMPT=0` (unless you set it), so git says it cannot rather than waiting. A password program given to git (`GIT_ASKPASS`, a credential helper) is asked.
5. **Rereads the project's files**, reopening closed haks, and reading changes as [outside changes](#nasher-projects-version-control) (files you changed too wait in **Changed Outside Moonglow**), including the project file and claims table.

The menu is off for a module without commands (a `.mod`, or a project naming none), and a command with no text for this system is off.

#### A picture of the area view

With `view_picture = true`, a command gets a picture of the area view (a submit script can attach it to its pull request):

```toml
[commands]
submit = { run = "bin/submit", writes = false, view_picture = true }
```

- Before running (and before closing haks), Moonglow writes the area view you looked at last, as drawn (camera, objects, lighting, selection boxes), to a PNG.
- It waits for a view still loading models or textures. After 20 seconds the command runs without the picture and the log warns, so no half-drawn picture is made.
- The picture has the view's pixel size, scaled down with the same shape if wider than 1,920.
- `MOONGLOW_VIEW_PNG` is its full path, in Moonglow's scratch cache folder, rewritten each time and removed after a week.
- It is not set if no area view is open, including a view's tab left behind another for a while (show the area's tab first), or if the picture fails (the log warns).
- Without `view_picture = true`, it is never set.

Test for it with `if [ -n "${MOONGLOW_VIEW_PNG:-}" ]; then …; fi` in `sh`, or `if defined MOONGLOW_VIEW_PNG ( … )` in `cmd`.

#### A command as the module opens

`on_open` names a command that runs each time you open the project's module, such as bringing in others' work:

```toml
[commands]
on_open = "update"
update = "bin/update"
```

- It names a command, it is not one. An unknown name is logged, and nothing runs.
- It runs after the module opens and after plugins' `module-opened` jobs. The module stays open even if it fails (the log says so).
- It takes the usual steps, asking you to allow it (saying it runs on open) the first time and when its text changes. **Cancel** means no run, a log note, and asking again next time.
- After you allow it, it runs on every open without asking until its text changes. Allowing it here also allows it from the menu, but allowing from the menu does not allow it to run on open, so adding `on_open` to an already allowed command asks again.
- It runs once per opening. Rereading changed files does not rerun it.
- It runs only when you open the module: not when Tools › Options changes the game or user folder and reopens it, nor when you recover unsaved work. `mg` never runs it.

## Recovering unsaved work

Moonglow checks for unsaved changes every 5 minutes. In **Tools › Options › General**, you can change the interval or turn recovery off.

- Each window keeps its own recovery copy in Moonglow's data folder. Saving, undoing all changes, or closing without saving removes that window's copy.
- After a crash, **Recover Unsaved Work** shows each copy and its time. Choose **Recover** to open it with its tabs as an unsaved module. Save it where you want.
- **Later** keeps the copy for the next start. You can open and save the same module in the meantime.
- Choose **Discard**, then **Confirm Discard** to delete the copy permanently. **Keep** cancels the deletion.
- If the copy lost its location note, Moonglow lists it by file name and opens it as a new module.
- As in Aurora, open conversations are also backed up as `<name>.bak` every 5 minutes.

## Module Properties

**Edit › Module Properties** (or click the top of the module tree) opens the properties as a tab with Aurora's pages and a Variables page. A rail of icons at the left names pages in tooltips. Pages share one scroll, as a blueprint's do ([the editors](05-blueprints.md#the-editors)), and a rail click brings a page to the top. The header shows the module's name, with **OK** and **Cancel** at its right.

- **Basic**: name, tag (up to 32 characters, as every tag), start area, and start location (moving the start marker in the area viewer moves it).
- **Events**: event scripts, each with Edit.
- **Advanced**: starting date and hour, minutes per hour, dawn and dusk hours, experience scale, starting movie, UUID, and **Variables (N)…** (the Variables window).
  Set **UUID** here to reuse the same module ID when you [publish the module to NWSync](09-build-and-test.md#publish-to-nwsync). If you leave it blank, each publication gets a new ID. Scripts use `GetModule()` to find the module.
- **Variables**: the module's variables, edited in place as on a blueprint ([Described variables](#described-variables)).
- **Project Variables**: described variables as fields, when `variables.toml` gives the module one.
- **Description**.
- **Custom Content**: the haks, highest priority first (the higher wins), and the custom talk table. A new order applies at once, is logged, and follows Undo and Redo.

Player-visible text (names, descriptions) is localized. The field shows the language chosen in Tools › Options › Language, and **…** opens **String Edit** for each language and gender, or a talk-table reference. As on blueprints (and the journal), what you typed is kept when you leave the page by pointer or key.

## Haks and custom talk tables

Custom Content haks are searched before the game's files, in order, as the game does, so their tilesets, models, 2DA tables, and blueprints appear in the area viewer, palettes, and editors. Haks are looked for in the user folder's `hak`, then the game's `data/hk`. A change to the list (add, remove, reorder, or undo) takes effect at once.

### While the game data is in use

Moonglow refreshes game data when you open, edit, or close a module,
change the hak list or talk table, or choose **Tools › Reload Resources**.
It also refreshes the data before a build or check.

If an area or job still uses the data, Moonglow waits a few seconds.
It keeps the change and applies it as soon as the data is free.
The Status Bar shows *Waiting for the game data to be free…*. Look for "The game
data is still in use" and "The game data is free again" in the log.

If you open another module in the meantime, Moonglow loads only that
module's haks, in order, and redraws its areas. A
[project command](#the-projects-commands) that would close haks leaves
them open and reports this in the log.

### Languages without game letters

A hak's `encoding.2da` gives the Unicode character for each of the 256 bytes of game text, shipped with matching fonts (a Turkish module maps the bytes of "ð" and "þ" to "ğ" and "ş"). Moonglow reads it as the game does:

- Names, tags, descriptions, conversations, journal, scripts, and talk table show its letters.
- A typed letter is saved as its byte. One with no byte becomes "?", or is refused where a field says so.

Put the table in a listed hak or the user folder's `override`.
The game ignores a copy in the module. For missing rows or a missing
table, Moonglow uses the game language's encoding (Windows-1252, or
Windows-1250 for Polish).

Plugin text follows the table. With the game installation available to
locate the hak, so do `mg set`, `apply`, `find`, `info`, `areas`, `replace`,
`dialog-export`, `dialog-import`, the name `nwsync` publishes, and `gff`
and `lsp` with `--module`. On a lone file, `mg gff` uses Windows-1252.
nasher sources follow `--nwn-encoding` in `nasher.cfg`.

### The hak list

Custom Content numbers haks from the top, and for a shared name the higher hak wins.

- If a hak is **not found**, check the **Log** or choose **Check for Conflicts… › Haks**.
  If Moonglow cannot check a file, the message gives the system error and the path.
  `mg haks MODULE` shows the same message.
  For haks in another folder, check the [`HAK=` alias](10-options.md#game-installation) in `nwn.ini`.
  The game needs each hak on the list to load the module.
- A module from before the hak list (1.69) names one hak in `Mod_Hak`. With no list, Moonglow and `mg` use that field, and the empty list says which. Adding a hak starts the list, which replaces the field, so add the field's hak too.
- A hak name is its file's name, byte for byte, and the game converts nothing. A non-ASCII letter (`ñ`) is one byte (0xF1) from Windows and two (UTF-8) on Linux, which the game treats as different haks. Moonglow and `mg` show the bytes as Windows-1252, so a Linux file `mg_ñhak` is listed `mg_Ã±hak`. Add hak… and Add Haks and Talk Table… write the chosen file's bytes. ASCII names load everywhere.
- The game does not fold case. On Linux `MG_PLAIN` is not `mg_plain.hak`, and the module will not load. Moonglow marks it **not found: the file is mg_plain.hak**, and `mg haks`, Verify, and the log say so: rename the file, or remove the name and add the file. Windows and (usually) macOS ignore case, so there is no warning there, but the module can fail on a Linux server: use lower case.
- A hak or talk table named with a folder separator, colon, or control character (`../x`, `C:\haks\x`) names nothing in the hak or `tlk` folders. Moonglow and `mg` open nothing for it wherever it would lead, and say why.

Editing the list:

- Click a row to choose it, Ctrl+click to add or remove, Shift+click for a range.
- Move chosen rows by dragging (name or dots), the arrows below, or Alt+Up and Alt+Down. They move together, and dragging near a top or bottom edge scrolls faster the nearer you are.
- **Remove** (or Delete) takes them off.
- After a click in the list, with the pointer over it, Up and Down choose rows (Shift extends), Home and End go to the ends.
- Each move or removal is one Undo step.
- **Add hak…** lists unused haks from your hak folders. Click one to
  add it at the bottom, or press Down to open the list, use the arrows,
  and press Enter. With more than 30 haks, type in **Filter** to match
  every word in any case. Enter adds the first match. Down moves into
  the list, where typing still filters it. Escape clears the filter,
  then closes the list.

**Add Haks and Talk Table…** attaches downloaded content:

1. Choose haks and a talk table, or the `.zip`, `.7z`, or `.rar` archive (RAR 4 or 5) they came in, from which Moonglow takes them. You must first unpack an archive with a password, or one volume of a set (`name.part1.rar`), and Moonglow says so.
2. Order the haks, highest priority first.
3. Moonglow copies haks to the user folder's `hak` and the talk table to `tlk` (asking before replacing different files of the same names), puts the haks at the top of the list, and names the table.

A window shows progress by bytes with **Cancel**, which copies nothing and leaves the module as it was, because files are written beside their places and moved only when all are written. Undo takes back the module changes but the copies stay. `mg attach` does this from the command line.

Custom talk tables (`.tlk`) start at StrRef 16,777,216. The game searches
the module's haks, the module, then the user folder's `tlk`. Moonglow
also checks the game's `data/tlk` for premium campaigns. The same order
applies to `<name>f.tlk`, the feminine table.

Use lowercase and omit `.tlk`. As with haks, the name uses the file
name's bytes. Linux requires an exact match. A missing named table
prevents the game from loading the module. Verify reports it.

### What the module uses of its haks

`mg haks MODULE --usage` says, per hak, which resources the module reaches and which it does not, so you can cut a release (or player download) to what is used.

In **Module Properties › Custom Content**, choose **Check for Conflicts…**
to run Hak Pak Conflict Analysis. The Bottom Dock shows **Conflicts (n)**,
**Overrides (n)**, **All (n)**, and **Haks (n)**. **What the Module Uses**
adds the `--usage` report, including unsaved edits.

Click a column heading to sort. Click in the report to use the arrows
and Ctrl+C. **Copy Report** copies all rows. **Close Report** closes
the tab. The report has one row per hak and a total.

```
tdod_p_n2e	129 of 4882 used (80.4 MB of 650.1 MB); 4753 unused, 0 shadowed, 0 not judged
```

`--json` gives every used resource with the module resource that reached it first (`from`), and the unused, shadowed, and not judged lists.

The walk starts at every module resource and follows what each names, anywhere in the load order (a hak's blueprint, the game's script), then what that names:

- **References** as Verify follows them: scripts (compiled and source), conversations, blueprints (also a placed object's), sounds, tilesets, areas, portraits (every size), and `#include`s.
- **A script's strings** naming a script, blueprint, conversation, sound, music, 2DA, model, or texture, whatever it is passed to (so a coincidence counts). The compiled script is read too, so a sourceless hak script counts.
- **Numbers in scripts**, read from the compiled script, where constants are filled in (`VFX_IMP_HEALING_S`, or an include's `const`):
  - A visual effect (`EffectVisualEffect`, `EffectBeam`): models, sounds, `progfx.2da` effects.
  - An area of effect (`EffectAreaOfEffect`): `vfx_persistent.2da` scripts, models, sounds, and visual effect.
  - A spell (`ActionCastSpellAtObject` and other casting functions): icon, impact script, visuals, sounds.
  - An item property spell (`ItemPropertyCastSpell`): icon and spell.
  - An item property glow (`ItemPropertyVisualEffect`): its model on every weapon kind.
  - An appearance (`SetCreatureAppearanceType`): the creature's look.

  A number computed at run time (a variable, a sum) cannot be read. The report counts calls followed and not, and `--json` names each not followed (`by_number`).
- **An area:**
  - Its tileset (`.set` and palette).
  - The tiles that it places, each with model, walkmesh, and map image.
  - Textures from a tile's replacement (replacetexture.2da, where the model has `replace_tex`).
  - The grass and environment map.
  - Every model of `<tileset>_edge.2da` (the edge tiles drawn past the area).
  - Skybox models, loading screen, ambient sounds, and music with stingers.
- **Objects as drawn:**
  - A placeable's or door's model and sounds (placeableobjsnds.2da).
  - A creature's body (head, parts, wings, tail, and worn items), portrait, and sound set (`.ssf` and its sounds).
  - A creature's footstep and combat sounds: footstepsounds.2da, appearancesndset.2da, and weaponsounds.2da for its claws and each weapon that strikes it.
  - An item's models and icons (for armor, the part layers for both sexes), and a weapon's hits and **Visual Effect** model.
  - An armor's parts and cloaks for every gender, part-based race, and phenotype that has a model, because anyone can wear them.
  - A part's model comes with the texture that the game draws, which is not always the mesh's. It is the PLT of the part's own name, such as `pme0_chest009.plt` on an elf whose mesh names the human's texture, or on a head whose mesh names none.
  - A cloak's model comes with its `cloakmodel.2da` texture, also where the cloak lies in an area.
- **A model's files**: walkmeshes, textures (the DDS or TGA the game picks, and PLT), materials and TXIs and what they name, emitter models, and supermodels' models (not their textures, since supermodel meshes are not drawn).
- **Scripts the game runs from 2DAs** (the module's view, such as a hak's `spells.2da`): spell impact scripts, the three area-of-effect scripts (`vfx_persistent.2da`), state scripts (`statescripts.2da`), and trap, disease, and poison scripts (the columns [Unused](09-build-and-test.md#what-counts-as-used) reads).
- **2DAs the game reads itself**: a hak copy of a game table (classes.2da, spells.2da…) is used, as is a table a used 2DA names in a cell (class feat and skill tables, item property subtypes).
- **Rows the game shows by itself** once the table is used: every icon in feat.2da, masterfeats.2da, skills.2da, classes.2da, domains.2da, racialtypes.2da, effecticons.2da, and iprp_spells.2da, and in spells.2da every icon, conjuring, casting, and projectile model, and sound. So a hak's new feats and spells carry their icons and visuals with its `feat.2da` and `spells.2da`. appearance.2da and placeables.2da rows are used only by objects that have them.
- **Character creation choices** for player races (`PlayerRace` in racialtypes.2da):
  - Each gender and every head.
  - The offered phenotypes (`CHARGEN_ENABLED_PHENOTYPES` in ruleset.2da, normally normal and large).
  - The offered body parts: part 1 of each, and part 2 of the chest, biceps, forearms, and shins (the tattoos). Part 2 is the same for every race and is read from no table. Each part comes with its texture.
  - The races' portraits, and the player voice sets (type 0 in soundset.2da).

Each hak resource is **used** (reached, and this copy loads), **shadowed** (a higher hak or the module has it), **not judged**, or **unused**. Not judged are these:

- What the game reads by itself besides 2DAs: a hak's own unnamed 2DA (a script or server extension could read it), GUI, fonts, shaders that no material names, palettes, and NUI windows.
- A hak's replacements of game resources other than 2DAs.

The walk has these limits:

- It does not follow numbers that a script works out as it runs.
- Body parts beyond those of creation (chest 3, or a phenotype that creation does not offer) count only when the module's creatures or items wear them. A part given by `SetCreatureBodyPart` shows as unused.
- A matching string counts whatever it is for. Thus a release cut keeps too much rather than too little.
- It takes the game as a player has it. It leaves out `override` and `development`, and finds haks where the game does.

On The Domains of Dread's module and 143 haks (29.5 GB), it takes about 5 seconds.

### The talk table editor

Open **Tools › Talk Table** or **Edit…** beside Custom TLK.
The header starts with **Find**, **Go to**, **Add Line**, **Remove Last Line**,
**Save**, and **Find References**. It ends with **Only lines with text**,
**Export** (CSV or JSON), **More**, and **OK** and **Cancel** (**Close**
for read-only tables).

Use **More** for **Import CSV…**, **Import JSON…**, **Open File…**,
**New File…**, and **Module's Table** when another table is open.
In narrow windows, buttons lose their labels, then move into **More**.
**Find** and **Go to** move last.

The chosen line's fields are in the Right Dock's **String** panel, its users in **References**, and table facts in **Talk Table**. A floating editor has them in its right pane, and under 1400 points they share one tab bar.

**The lines** are listed under StrRef, Text, the feminine text (if any), and Sound, by the StrRef the game uses (16777216 and up). Only lines in sight are laid out, so 100,000 lines scroll like ten.

- **Find** takes words or a StrRef (the table's own numbers: a custom table starts at 16777216, `dialog.tlk` at 0). In a long table it searches in parts while you work, listing finds so far, and restarts if you type. **Go to** takes a StrRef or line number and Enter chooses that line in the full list.
- Click a row to choose it. Then the list has the keys: Up, Down, Page Up, Page Down, Home, and End choose, Enter or a double-click goes to the line's text in String, and Escape leaves. The Status Bar names the keys and counts the lines.

**String** shows **Text**, **Sound**, and **Length (s)** (with a feminine table, **Text (masculine)** and **Feminine**). Values are set as you type, each burst one Undo step (a burst ends when you leave the field, choose another line, or use Undo or Redo). Long text scrolls. The header's copy button copies the StrRef for a 2DA or script. Typing stays with its line even if you change lines or add or remove one.

**References** (**Find References to Line N**, **Find References** in the header, or a number typed in the References tab) lists where the module names the line:

- Strings of blueprints, areas, conversations, and journal.
- A palette category, a soundset's entries, and module 2DA cells in columns known to hold a line.
- Script calls with the number written in (`GetStringByStrRef(16777300)`, `SpeakStringByStrRef`, `FloatingTextStrRefOnCreature`, the second argument of `SendMessageToPCByStrRef`, `SetTlkOverride`…), not numbers in variables or constants.
- Cells of tables in the module's haks.

Each place is a link. It searches on its own thread, and stops if you choose another line.

**Talk Table** shows the line count, language, feminine table, and file. A nasher project can keep several languages: the language box chooses which to edit, only with no unsaved changes.

Editing and files:

- **Add Line** adds at the end. **Remove Last Line** removes only the last, so no lines are renumbered.
- **Undo** and **Redo** (Top Bar, Ctrl+Z, Ctrl+Y) act on the table after you last worked in the editor or its panels, with the pointer over them or with the list's keys, because the table is its own file. Elsewhere they are the module's ([Undo and redo](02-main-window.md#tabs-and-windows)).
- **Export › Export CSV…** writes each line's StrRef, text (and feminine), sound, and sound length for a spreadsheet or translator. **More › Import CSV…** reads it back: each row sets its StrRef's line, which keeps what the file lacks, and rows past the end add lines. Nothing changes unless every row can be read. One Undo takes it back.
- **Export JSON…** and **Import JSON…** use neverwinter.nim `nwn_tlk`'s JSON, as a nasher repository keeps (written as `nwn_tlk --pretty` writes it): the language and lines with text or sound, each with its `id` (line number). An import sets those lines and leaves others. The feminine table is a separate file, untouched. Sound length is `soundLen` (`soundLength` is also read). `mg tlk-export` and `mg tlk-import` do this. Edit a [nasher project's](#nasher-projects-version-control) table where it is.
- **Only lines with text** hides empty lines (for reserved ranges). The selection stays, and turning it off shows that line with the empty ones after it.
- **Open File…** edits any `.tlk` (with a same-named feminine file ending in `f` beside it), and **New File…** makes one, with or without a module open. **Module's Table** returns to the module's.
- **Save** saves the table, as does saving the module. **OK** saves and closes. **Cancel** closes.

If you close the tab with unsaved edits, choose **Save**, **Don't Save**,
or **Cancel**. As with hak and 2DA tabs, Moonglow asks once, even if `dialog.tlk` hides the table.
The question names the table to save. This applies to ×, Ctrl+W,
**Close**, **Close Others**, **Close All**, the floating window's close
button, and the header's **Cancel** or **Close**.

For the module's table, **Save** puts the lines in the module. Save the
module to write them to disk. **Don't Save** undoes only table edits.
Lines from other editors, such as a blueprint name, stay until you use
the module's **Undo**. If you switch modules, close the module, or quit,
the module's save question includes the table.

With no talk table, the Talk Table panel's **Module's Table** section makes one:

1. Type its name in **New talk table**.
2. Check **With a feminine table** if you want one.
3. Click **Create**. It is made in the user folder's `tlk` and named in Module Properties.

A name is 1 to 16 letters, digits, `_`, and `-`, lower case, as for every resource Moonglow names (a new tileset, hak file, or line sound, here or from a plugin). The game takes any 16 characters, but the name is also a file name.

A `.tlk` kept in the module is edited and saved into the module (the module's Save writes it). A table in a hak, a game table (a premium campaign's in `data/tlk`), or a Workshop item's is read-only: String says where it is, and you change it where it is built. A nasher project's JSON table is edited in its file.

#### The game's dialog.tlk

Open `dialog.tlk` from its Resources row (`lang:en` for English) or
Quick Open. The read-only table comes to the front. Moonglow keeps the
module's unsaved lines, Undo steps, selection, and typing behind it.

Choose **Module's Table** in **More** to go back. If a file from **Open File…**
has unsaved edits, that file returns instead, as the tooltip explains.
**Tools › Talk Table**, **Edit…** or **New…** in Module Properties, and
**Talk Table** from a 2DA cell always show the module's table.

Moonglow reads the masculine `lang/<language>/data/dialog.tlk` from the
installation, as Aurora does. It ignores user-folder and `override`
copies. Lines start at 0 and match StrRefs (line 18608 is StrRef 18608).

You can search, go to a line, filter for text, copy from String fields,
and export. You cannot add or remove lines, save, or import. The header
ends with **Close**. The Status Bar shows the count, such as
"112228 lines, read-only".

- Undo and Redo are the module's (the table has no steps). Ctrl+S still writes the waiting table's unsaved lines, and closing asks about them first (the dot on the title shows there are some).
- A waiting table's Find References search continues. The Talk Table panel names the shown table.
- References searches the module and its haks, not the game's 2DAs, and says so.
- One copy of the 112,228 lines is made when shown and released when the tab shows another or closes. `dialog.tlk`, like an Open File… file, is not remembered across restarts.
- A hak's `dialog.tlk` is listed beside it and opens as hak resources do, because the game reads its talk table only from the installation.
- A module without its own table also gets Module's Table in the panel.

#### Move to Talk Table

In String Edit (**…** beside a name or description), choose
**Move to Talk Table** for translations or text the server sends often.
**OK** adds the text to the next free typed-text line or the end of the
table and puts its StrRef in the string. **Cancel** adds nothing.

If the string has text in another language, remove it first to see the
command. The game gives the string's own text priority over its talk
table line for every player.

### Text typed into the talk table

Aurora writes typed names and descriptions into the file. A translated persistent world, or one keeping text in one place, wants them in the talk table. Turn on **Tools › Options › Language › Put text typed into the talk table** (off by default), or `[talk] typed = true` in the project. Typed text then becomes a custom talk table line, and the field names it by StrRef.

- **Fields:** names and descriptions on every Properties tab (blueprints, placed objects, areas, Module Properties, journal), a creature's random name, and a conversation line typed in the editor or Input Text. String Edit keeps each language as written (use **Move to Talk Table**), as do the GFF editor, imports, pastes, wizards, and plugins.
- **The line:** the text goes to your next free line, and the field takes its StrRef (16777216 and up). A feminine table gets the same text, or the string's feminine text. The field's own text in that language is removed, because the game reads the line. The log says which line.
- Objects edited together share one line. Retyping makes a new line. A line keeps its text, so an item that a player carries never changes what it says. To change a line everywhere, use the talk table editor.
- **Text already in the table:** Moonglow asks: **Use Line N**, **Add a Line**, or **Keep in the File** (as Aurora, for this text). Tools › Options › Language can set Use that line or Add a line without asking. The question blocks the editor. Escape keeps the text in the file, and a second such text is asked after.
- **Undo** and Redo take the field and line together. A line changed since in the talk table editor is left, and Redo refuses if its line now has other text. The talk table editor's Cancel keeps lines typed for module fields.
- **Saving:** the table saves with the module. If it cannot be written, the module is not saved either, and the log says why, so fields never name missing lines.
- **Text stays in the file**, with one log note, in these cases:
  - The module has no custom table, or its table is a hak's.
  - A nasher project keeps several languages (the line would be empty in the others).
  - You type in another language than the table's (Tools › Options › Language).
  - The string has text in another language (the game would show it instead, `engine_tlk`).
  - Your lines are used up.

**A team's word:** `[talk] typed = true` turns it on for everyone regardless of their switch, and `typed = false` off, so a team's text is all in the table (names one builder wrote in the file would be missed by a translation). Options shows the project's value, grayed for that module, and keeps your switch for other projects.

**Your lines** are set in the [project file](#the-project-file-moonglowtoml):

```toml
[talk]
typed = true                        # on for everyone (else each builder's Options)
lines = "100000-149999"             # the lines typed text takes (0 is StrRef 16777216)
map = "tlk/strings.strrefs.json"    # mg tlk-alloc's map: the lines it gives keys are never taken
[talk.builders]                     # each builder's own part, by their builder code
ab = "100000-109999"
cd = "110000-119999"
```

**Module Properties › Custom Content › Typed text lines** changes only
`lines` in the project file. It shows assignments, the next free line,
and the remaining count.

Moonglow uses your assigned range. If you have none, it uses `lines`
outside all assignments, or the end of the table if `lines` is absent.
It takes the first empty line or one past the end, skipping lines that
the [`mg tlk-alloc`](11-command-line.md#strings-by-name) map or **Redo**
reserves. `mg tlk-alloc` skips typed-text lines.

**Verify** (`talk-range`) warns when a tenth of your lines is left (an error when none is). It also warns when the map's lines are inside the range, when builders' parts overlap, and when others have parts and you have none.

**Resources in haks:** if the module and a hak share a resource, the hak's wins. Moonglow warns in the log when a resource you add (made, imported, copied from the palette, or renamed) is one, or replaces a game resource (Tools › Options › General). A large import names the first few and counts the rest.

## The hak editor

**Tools › Haks** offers **New Hak**, **Open Hak…** (`.hak` or `.erf`), and **Build Hak from Folder…** (a new hak from a folder's files, subfolders included, to check and save).

The header holds:

- **Add Files…** and **Add Folder…** (icons, left), **Remove (N)**, **Extract…**, and **Extract All…**.
- **Find**, by name or by type with a dot (`.mdl`) (Ctrl+F with the pointer over the editor).
- **Compile Models**, **Save**, and **Save As…**.
- **More**: Update from Folder, **Link to Source…**, **Update Source** ([below](#a-haks-source)), **Rename…** (one selected), and **Edit Table** (a 2DA).
- **OK** and **Cancel** at the end.

A narrow editor drops button words (tooltips keep them), then moves buttons into More (Find, Save, Save As… last). The notice under the header warns before saving: a game's own hak (Save As… keeps changes in a copy), or resources starting past 2 GiB, which the game cannot read.

### The table and panels

The table lists each resource with its type's icon, name, type ("Model", "Texture", "Table"…), and size. Files just added also show their source file. Click a column head to sort by it. An arrow shows the direction, and a second click reverses it. Size sorts the largest first.

- Click, Ctrl+click, and Shift+click select.
- Right-click for **View**, **Edit Table** (a 2DA), **Open in Moonglow Viewer**, **Rename…**, **Extract…**, and **Remove**. **Open in Moonglow Viewer** takes a model, walkmesh, texture, or blueprint as the hak has it now ([Open in Moonglow Viewer](02-main-window.md#open-in-moonglow-viewer)).
- If the row you right-click is selected, **Extract…** and **Remove** act on all selected rows. Otherwise, they act on that row only.
- The table gets the keys when you click it, reach it with F6, or press Down from **Find** (which chooses the first row). Then Up, Down, Page Up, Page Down, Home, and End choose a resource, and Enter views it. The table is outlined while it has the keys.
- The selection stays with its resources through a sort, a Find, an addition, and a removal.

The Status Bar shows the hak's count and size, and how many resources are selected. With the pointer over the editor, it also shows the editor's clicks.

**Preview** (in the Right Dock) shows one resource: the one you clicked (or Ctrl+clicked) last, if it is selected. Otherwise it shows the start of a Shift+click run, else the first selected resource by name. It shows:

- A picture (a TGA or DDS, or a PLT in each layer's first color) with its size. A large picture is read in the background, with "Reading the picture…".
- A sound with **Play** and **Stop**. A `.bmu` that holds a WAVE is marked as one the game does not play.
- A 2DA's rows and columns, a GFF's fields, or a text file's text, as the resource browser shows them.
- Else, the resource's first bytes.

A sound stops when you choose another resource or press another Play, or when the Preview is no longer shown (closed, folded, behind another tab or module, or the hak closed). Pictures and sounds use the same viewers as the read-only tab.

A model is drawn in 3D, paused until you click **Play**. Under it are its facts: compiled or text, size, nodes, faces, vertices, textures, animations, and supermodel.

- If the game reads this copy (the module lists the hak, and it is saved), the model is drawn as the game reads it, and **Open the Model in a Tab** opens it.
- Otherwise, it is drawn from the hak as it is now. Supermodels and textures come from the hak first, then the module's haks, the module, and the game.
- A model that cannot be read shows as text, or says why.

**Close the Preview** puts the resource away until you choose another. **View** or a double-click shows it again, and the Right Dock unfolds on the Preview.

**Details** is under the Preview, and shares its tab bar under 1400 points wide. It shows:

- The hak's **File**.
- Its **Contents** ("2706 resources, 183.8 MB").
- What it was **Built from**, with **Update from Folder**.
- Its **Description**, a note for people that the game does not show.

The description is set when you leave the field, save, close the hak, or bring another hak forward. Setting it is one Undo step. While you still type, Undo sets it and takes it back, with nothing to redo.

The **Outliner** (in the Left Dock, also with no module open) lists the hak's types with their counts, the most numerous first. Types with equal counts are in type-number order.

- Click a type to find it: Find gets `.mdl`, for example, and the type's row is marked.
- Click it again to restore what Find held before, also after you chose other types. If you typed over Find, your text stays.
- The keys are Up, Down, Page Up, Page Down, Home, End, Enter, and the letters of an extension.

### Changing a hak

You can drop resource files directly into a hak editor, even without an
open module. This works in a tab, a floating window, or a separate desktop
window.

1. Drag the files over the hak editor or its active tab.
2. Check the destination in the hint.
3. Drop the files.
4. If **Add Dropped Files** opens, select the destination.
5. If you selected a destination, click **Continue**.

The editor adds the files as **Add Files…** does. One **Undo** reverses
the batch. **Save** writes the hak and updates any linked source.
To add a folder to a hak, use **Add Folder…**.

- **Compile Models** compiles text (ASCII) models, each against its supermodel from the hak, the module's haks, or the game, as one Undo step, with progress and Cancel (which leaves the hak). A model that fails, has errors Verify Module names, or lacks a supermodel stays text, and the log says why. `mg pack --compile-models` does this for a folder. The game reads text too, but compiled is smaller and quicker.
- **Update from Folder** (More and Details): a hak built from a folder remembers it (across sessions once saved) and takes its current files again, as one step. Resources with no file in the folder are removed and named in the log, and **Undo** restores them.
- **Adding:** if the hak has some files already, the editor lists them and asks **Replace**, **Skip Those** (add the rest), or **Cancel**, as Aurora does. Files the game could not read by name are left out and logged (over 16 characters, which other tools silently cut, or an unknown type). Hidden files, `Thumbs.db`, and `desktop.ini` are skipped.
- **Extracting:** **Extract…** and **Extract All…** write to a folder.
  **Replace** overwrites the listed files. **Skip Those** keeps them and
  writes the rest. Moonglow skips and logs files that appear after the check.
  **Cancel** stops extraction and keeps files already written.

- **Undo** and **Redo** act on the hak's steps when the pointer is over the editor, Preview, Details, or Outliner, or the table has the keys.
- Closing a hak with unsaved changes asks **Save**, **Don't Save**, or **Cancel**.

### Saving a hak

Moonglow writes the hak one resource at a time, then moves the finished file into place. **Save**, **Save As…**, **OK**, and **Save** when closing the tab show progress. **Cancel** stops the write. **OK** and the closing prompt close the tab after a successful save.

- If the hak changed on disk, reopen it to see the changes. To keep your edits, use **Save As…** in another location while the resources you need are still available.
- If a file you added is missing or the folder is read-only, the hak stays open. Check the message under the editor. Fix the problem and choose **Save** again. You can also undo the addition. **OK** offers **Save**, **Don't Save**, and **Cancel**.
- **File › Close**, **File › Exit**, and closing the window ask about each changed hak by name.
- **Ctrl+S** saves the module, then writes each changed hak that has a writable location. Wait for the write to finish before saving again. **Test Module**, project packing, closing, and opening another module wait for the haks. Plugins hear about the module save afterward. A failed or canceled hak save leaves the module saved. Choose **Don't Save** to continue without saving the hak.
- Close the hak editor before you let a plugin or **Tidy Up** write the same hak.
- Moonglow rereads a hak the module uses after a save. For the game's own haks in `data/hk`, even through a folder link, use **Save As…** to make a copy elsewhere.
- The editor reads haks larger than 2 GiB. To split one, extract the resources past the mark, or remove them and use **Save As…**.
- In a separate window, Preview and Details appear on the right and types on the left. In a narrow window, types appear in a strip.

### A hak's source

A team can keep a hak's files in a nasher project, and the hak editor's **Save** then updates that source too, as the module's Save does. (GitHub issue 60.) The link is in the project file (`[haks]`), so the team shares it, and applies when the hak is open with that module.

- **Link to Source…** (in More) asks for the source folder, inside the module's project, whose `nasher.cfg` has a target with the hak's file name (`cep_custom.hak`). Only a `.hak` can link, and a `.mod` module cannot keep links. The link is written into the project file, keeping the rest. To use another target, add `target` to the link by hand.
- **Save** writes the hak as before (the game, Test Module, and tools read it), then writes the files of added or changed resources and removes those of deleted ones, new files going where the target's rules put them.
- Only changes since the hak was opened or last saved are taken. A source file changed meanwhile (a pull or hand edit) stays, unless the resource changed in the editor too, and then the editor's version wins.
- It reads only the changed resources into memory, which can be much data after Update from Folder or a big addition. It also reads every source file, to compare. The save window says when it updates the source. A description-only save does not read the source. The log counts files written and removed.
- If the source cannot be updated (no target for the hak), the hak stays saved, the log says why, and the notice says the source was not updated. **Update Source** (More) retries, and the next Save also takes what failed. **OK** does not close then. If you close the hak, those changes are lost to the source: use `mg update-project` with `--base`, or edit the source.
- If the old hak is unreadable, saving a copy may leave the source unchanged. To keep the link, save under the same file name in another folder. Check the notice before using **Update Source**. When it offers a full update, it replaces source edits with the saved hak's contents and removes files for resources the hak no longer contains. The notice stays until the update succeeds.
- Undo does not take back a source update: use version control.

A hak without a link saves as before. [`mg update-project`](11-command-line.md) follows the same link.

## The 2DA editor

You edit a 2DA where it lives, and Moonglow never changes the game's own tables:

- **A module hak's table.** Find it by Name in **Tools › Resource Browser**
  or the Left Dock's Resources tab. Choose **Edit… › The Table of *name*.hak**.
  This opens both editors. In an open hak, right-click the `.2da` and
  choose **Edit Table**. Save the table to add a hak Undo step.
  Use **Save** in the hak editor to write the file. Choose **Tools › Reload Resources** to update the
  module. You cannot use this command on game haks.
- **The module's table, or a copy of any table the game reads:** **Edit…** offers the module's own, or a copy in the module, an open hak, or a file. A copy exists only once saved.
- **Project, folder, or other files:** **Tools › 2DA File…** lists the module's 2DAs and every `.2da` of its nasher project or module folder (including hak sources in the repository), with a name field (Enter opens the first). **Browse…** takes any file (such as in `override` or `development`). With no module, it asks for the file at once.

A table edited in a hak has tab `appearance.2da from hak:myhak` (`from New hak` for an unsaved hak) and tooltip `appearance.2da in the hak myhak.hak`, plus the folder when two edited haks share a file name (`x.hak`), or `not saved yet`. Module and file tables show only the name.

### The grid and header

The column names stay at the top, and the row numbers stay at the left. The header holds these, from the left:

- **Save**, **Add Row** (with its count), **Empty Row**, **Delete Row**, and **Add Column…**, as icons.
- **Find**, **Go to**, and **N cells are wrong** (if there are some).
- **Values as names** (where a description names values) and **Strings as text**, as toggles.
- **More**, with **Save As File…**, **Take Rows…**, **Compact**, **Show Hidden Columns**, and **Reset All Widths**.
- **OK** and **Cancel**.

In a narrow window, the buttons first lose their words, then move into More. Find, Go to, and Save go last. OK and Cancel never move.

**OK** saves the table and closes its tab. **Cancel** closes it without saving, and also drops what you set in the Cell panel. With unsaved changes, Cancel first asks (**Save**, **Don't Save**, or **Cancel**), as the close button does. A table's changes are its own. The module's Undo does not bring them back.

The other parts of the editor are in these places:

- The selected cell is in the Right Dock's **Cell** panel.
- The row's users are in its **References** panel, under Cell. Under 1400 points wide, the two panels share one tab bar.
- The columns are in the **Outliner**, under the Left Dock's tabs. With no module open, the Left Dock holds the Outliner alone, and its fold button is on the Outliner's header.
- A floating table window (Open editors: As Floating Windows) keeps Cell and References at its right and the columns at its left. In a narrow window, the columns fold to a strip, and the strip's icon unfolds them.

The Status Bar shows how many cells are selected (if more than one), the rows and columns, and where the table is kept. While the grid has the keys, it also shows them: **Enter** Type, **Shift + Click** Select to, **Delete** Empty, **Ctrl + C** Copy, **Ctrl + V** Paste, **Tab** Next column, **F5** Bookmark, **Esc** Leave grid.

Click a cell to give the grid the keyboard. A click in another editor,
a floating editor, a dock panel, or a dialog takes it away.

The active cell has a ring and an accent fill. Its column name uses the
accent color. A band and a brighter number mark its row. If you select
more cells, they get a tint and the band stays on the active row.

- A click selects a cell. A double-click, Enter, or F2 starts to type in it. A letter or digit replaces the cell, as in a spreadsheet. Enter keeps the text and goes down, and Escape restores the cell. Delete empties it (`****`). The arrows, Tab, Page Up, Page Down, Home, and End move.
- Select a rectangle with Shift and the arrows, a Shift+click, or a drag. A drag past the edge scrolls the grid. Delete empties the selection in one step.
- **Ctrl+C** copies, **Ctrl+X** cuts, and **Ctrl+V** pastes from the first selected cell. The text has a line for each row and tabs between cells, as a spreadsheet copies them, so rows can move between tables. A paste past the end adds rows. Extra columns are dropped.
- While **Find** narrows the rows, a paste fills the rows shown, from the cursor's row down, and leaves the rows between them alone. Thus cut rows go back where they were. A paste with more lines than the rows shown is refused. Clear Find first.
- **Add Row** adds empty rows at the end, as many as the count says, in one step. Use the count to pad up to your own rows. No row is inserted between others.
- **Empty Row** keeps the row, and the numbers stay.
- **Delete Row** lowers every later row's number by one. Nothing that names rows (tables, blueprints, areas, and scripts) is updated. Delete only where nothing names the later rows. **Find References to Row** shows what does. Otherwise, empty the row.
- **Column widths:** drag the right edge of a column name. Double-click that edge to fit the widest cell of all rows.
- Moonglow keeps widths between runs, by where the table is: the module's `appearance.2da` by name, a hak's table by hak and name, and a file's table by folder. Thus two `custom.2da` can differ. A table with no widths of its own takes the widths of its name. The game's `appearance.2da` in the resource browser also shows the module's widths.
- Right-click a column for **Reset Width** and **Reset All Widths**. The resource browser's **From** column widens in the same way.
- **Hide Column** (right-click), or a column's **eye** in the Outliner, hides it while the table is open. Its cells are kept and saved, and the arrow keys skip it. **Show Hidden Columns** (in More, "Show Hidden Columns (2)") or the eye on the Outliner's header shows all again.
- **Add Column…** adds a column at the end. To move a column, drag its name onto another (a line shows where it goes). Or use **Move Left** and **Move Right** in its right-click menu. The menu also renames or removes it, and Undo puts it back.
- **Undo** and **Redo** (Top Bar, Edit, Ctrl+Z, Ctrl+Y, Ctrl+Shift+Z, or your Tools › Options › Keyboard keys) act on the table's steps: a paste, a typed cell, or a value set in Cell. They do so with the pointer over the editor, Cell, or References, or with the keys in the grid, Cell, or the Outliner's columns.
- **Find** (Ctrl+F over the table) shows only the rows with the text in any cell. Escape clears it. **Go to** takes a row number, and Enter goes there.

### Bookmarks and the Outliner

Bookmarks mark rows to come back to.

- Click a row's number, or press **F5** in the grid, to add or remove a bookmark. A bookmarked row has a mark before its number, in the accent color, as in the script editor's margin.
- **Ctrl+F2** goes to the next bookmarked row, and **Ctrl+Shift+F2** to the previous one. They wrap around. A Find that hides the row is cleared. Set other keys in Tools › Options › Keyboard, under 2DA Editor.
- A bookmark stays on its row when rows above it are deleted, when Undo puts a deleted row back, when added rows are taken back, and on Redo. A deleted row takes its bookmark with it until Undo.
- Moonglow keeps bookmarks while it runs, and never saves them.
- A read-only table in the resource browser takes bookmarks in the same way, but has no list of them.

The **Outliner** shows the **Bookmarks** group first, with its count. With none, it is a quiet row with 0. Each bookmark shows its row number and label, and a click goes there.

The columns follow. Each shows its kind's icon and words ("any of 7 flags", "a talk-table string's number") and its eye. A click on a column goes to its cell in the selected row and gives the list the keys:

- Up, Down, Page Up, Page Down, Home, and End move along the list, and Enter goes to the column.
- Letters go to a column by name. Escape gives the keys back. F6 stops there.
- Among the bookmarks, Up and Down also run on into the columns, and Up from the first column goes back. Right and Left open and close the group. Home goes to the group's row, and End to the last column.

The seam over the Outliner is kept apart from the seam beside an area or conversation.

### Cell checks and the Cell panel

Cells are checked as you type, as Verify Module checks a hak's tables. A cell is outlined in red for:

- A row of another table that is missing or blank (a required feat, a spell's feat, a package's class, or a class requirement).
- A table that is missing (a class's feat list, with the game's data).
- A talk-table string that is missing.

Point at the cell to see why. A cell with the same value as the game's own copy is not outlined, even if it is wrong there too. For example, seven appearances name footstep 30 of 18. The count in the header goes to each wrong cell in turn.

The **Cell** panel shows the selected cell by what its column holds. With several cells selected, it shows the cell with the keys, while Delete, Ctrl+C, and Ctrl+V act on all of them.

**Value** is the cell's text. Enter, Tab, or a click elsewhere sets it as one step, and Escape drops it. What you typed follows its cell if rows above it go (by Undo or an outside change). If the cell is gone, the text is dropped. It is never put in another cell.

If you typed a name where a value is required, the panel can offer a fix. For example, where `Cone` stands for `1`, click **Set to 1**. One Undo restores `Cone`. For flags, you can give several names (`Red | Blue`), each a nonzero flag. Moonglow tries your spelling first, then ignores the case of A to Z if the matches agree. It leaves numbers, unknown names, and missing references for you.

The panel also shows the column's name, kind, and choosers:

- A list's values and a flags column's flags are one short, scrolling list of rows, each with its value. Tab stops on it once. Up, Down, Page Up, Page Down, Home, End, and letters move in it. Space, Enter, or a click chooses a value or checks a flag.
- A talk-table string shows its text (**Strings as text** does this in the grid too). **Choose String…** lists strings from the module's table and `dialog.tlk` that hold part of the text you give, the module's first.
- **New Line…** puts a new module table line number (16777216 and up) in the cell, holding your text. The line is added when the table is saved (OK or the module's Save), if a cell still names it. Cancel with Don't Save adds none. Until then, the cell shows the line by its text. After that, the talk table's Save or the module's Save saves it.
- A row of another table shows its name, with a list to choose from.
- A model (an appearance's `RACE`, a placeable's `ModelName`, or a door's model) shows whether the game has it and in which layer. Or it says that the game, its haks, and the module have no such model. **Choose Model…** lists models by part of a name. Moonglow checks only the chosen cell, because the game's own tables name models that it never shipped.

**Find References to Row** (in the **References** panel, whose header names the row) lists these:

- Cells in every table that the game reads, in the columns known to name a row of this table.
- Fields of the module's blueprints, areas, and placed objects that hold the row: appearance, classes, feats, spells, skills, base item, an item property's subtype and value, a placeable's or door's appearance, and an area's music and load screen.
- Script lines that name the row, by an `nwscript` constant (`SPELL_FIREBALL` for row 58 of `spells.2da`, `FEAT_`, `CLASS_TYPE_`, `APPEARANCE_TYPE_`, `VFX_`…) or by `Get2DAString` at the row (with a number or a constant).

Click a module reference to go there. If you clear the row, those
references lose their target. The search misses row numbers that a
script calculates at run time.

While **Looking through the game's tables and the module…** appears,
you can keep working. A row change or table edit stops the search.
**In the game's tables** and **In the module** show counts. The panel
also tells you if nothing refers to the row.

### Take Rows and saving

**Take Rows…** compares a table with another copy it hides (your hak's `appearance.2da` over another hak's or the game's): rows you lack and rows that differ. If that copy has one below it, rows only it changed are told apart from rows you both changed.

- Check rows, or all of a kind with **New** and **Differ**. **Clear Selections** unchecks.
- For a row you both changed, **Cells…** shows each differing cell (**changed there**, **changed here**, or **changed in both**). Check cells to take.
- **Take** brings checked rows and cells in one step.

Saving keeps the file's layout:

- Columns stay aligned, as wide as before (wider if a cell needs it). With **Compact**, there is one space between cells instead. A compact file is smaller and quicker for the game to read, and aligned columns are easier to read and copy.
- Tabs stay where the file had them, and line ends stay.
- Row labels stay (the game ignores them, so `Sword` stays `Sword`). Added rows are numbered.

Compact starts as the file was: one space or one tab between cells counts as compact. Checking it is a change to save. A trailing row of empty cells counts as a row and is written, unlike blank lines. `mg 2da-diff -o` and its edit file also lay out as table A (or B, for an update).

If another program changes a table file, you replace a table in the hak editor, or you undo a table save in the module, the editor reloads the table when you have no unsaved edits. Otherwise it warns you above the table. If **Save** first detects the change, it stops. Choose **Save** again to replace the newer table, or **Save As File…** to keep both.

### A table's description

Your own table (spawn, treasure, or AI data) can describe its columns in a text file beside it, `loot.2da.toml` for `loot.2da`. The table is unchanged: the description gives values names, choice lists, and checks.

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

**List values.** Use `values = { NAME = 1, OTHER = 2 }`, a `constants`
script with `prefix`, or both. Quote a literal such as `"0x0010"`.
Explicit values come first and override constants by name. Runs of
integers sort by value. Text and fractions keep their places.

When the table opens, Moonglow reads the project script from any folder
or uses the game script. It reads `#include` files and evaluates constant
expressions such as `A | B` and `1 << 3`. It skips and reports globals
that call functions, such as `int X = GetX();`.
These cannot be `const`. A cell with several flags shows each name.

- **`rows`** says the table parallels another row for row (AI facts beside `spells.2da`). The other row is shown with the cell, and a row past its end is wrong.
- **A rule** requires a cell when another holds a value (name or value).
- A named table is your project's (as open in the editor, else its file), else the game's. The project is the folder above with `nasher.cfg` or `.git`, else the table's folder. It is read on its own thread (the editor says so), as a repository can have 100,000 files.
- **`tables`** makes a family description: `tables = ["loot_*"]` in a `loot.2da.toml` or any `*.2da.toml` describes every matching table there without its own (`*` any run, `?` one letter). The closer pattern wins (`loot_gold*` over `loot_*`).
- Moonglow ships descriptions of `spells.2da` and `baseitems.2da` from nwn.wiki: schools, ranges, metamagic and target types, talent categories, master and sub-radial spell rows, worn slots, model type, wielding, damage type and size, store panel, required feats, and more. A copy of these with none of yours is held to them with names shown, and values equal to the game's are not marked wrong.

The editor identifies a described table below the buttons and counts
and marks invalid cells. **Values as names** shows list and flag names
by default. Point to a cell or edit it to see the value. **Find** searches
both. Choose a list entry, select flags, or pick a row by name.
Clear all flags to empty the cell. Numbers keep their decimal or hex form.

Moonglow reloads the description as you edit it. It reports errors such
as an unknown `kind` or a list without values by line
(`line 12: column Damage: "flag" is no kind…`) and skips the faulty
column or rule. **Verify Module** and `mg 2da-check` report each problem
once (`2da-described`) and check the rest. A plugin's `mg.twoda.describe`
stops at the first error.

Where the description is:

| The table | Its description |
| --- | --- |
| A file opened in the editor | beside the file |
| The module's, in a nasher project or a module folder | beside the table's file |
| The module's, in a `.mod` file | beside the `.mod` file |
| A hak's, in a hak built from a folder | beside the table's file in that folder |
| A hak's, otherwise | beside the hak's file |

A family description (`tables`) covers tables without their own.
**Verify Module** and `mg verify` check the module and hak tables the
game reads (`2da-described`). For a hak, Moonglow looks beside the hak
file, then in the module project for a single matching table with a
description beside it.

`mg 2da-check` checks all described tables in a folder, including hak
sources ([Command-line tools](11-command-line.md)). Plugins use
`mg.twoda.describe` ([the plugin API](17-plugin-api.md)).

## Import and export

### Exporting

**File › Export…** writes selected resources to an `.erf` archive.
The first export opens the `erf` folder set in `nwn.ini`. Later,
Export, Export as Blueprint, and Import share the last folder you
used, even after a restart.

1. Choose the resources to export. The list shows areas, conversations,
   scripts, and blueprints first, then other resources by extension.
   Use **Kind** and **Filter** to narrow it. **Select the N Listed**
   and **Clear Them** affect only the visible list.
2. **Include the resources they use** adds referenced resources from the
   module, such as an area's blueprints and scripts. Clear it to leave
   those out unless you selected them. You can also move creatures from
   module factions to standard factions.
3. Check the count at the bottom. Choose **Export N…** for an archive
   or **Export N as Files…** for separate files. **Cancel** closes
   the window.

To start with **Include the resources they use** off, go to **Tools ›
Options › General › Saving and Exporting** and clear **Export referenced
resources by default**. You can change the choice for a single export.

In the module tree, select resources with Ctrl or Shift, then right-click
and choose **Export › Export…**. For a placed object, use **Export as
Blueprint…** ([Areas](04-areas.md)). An area's `.are` always includes
its `.git` and `.gic` so the area has its contents when imported.

#### Exporting to an existing archive

The file dialog may ask to replace the file first. Moonglow then
offers three choices.

| Choice | Result |
| --- | --- |
| **Append** (Yes in Aurora) | Add the selected resources and **replace matching names**. Keep everything else, including the description. |
| **Overwrite** (No in Aurora) | Replace the entire archive. |
| **Cancel** | Leave the archive unchanged. |

**Always do this** saves your choice. The log reports it each time.
To see the question again, set **Tools › Options › General › Exporting
to an archive there** to **Ask**.

#### Exporting changes

Use **File › Export Changed Resources…** to send your changes to
another builder. It opens Export with the changes selected. **Select
Changed** does the same in an open Export window. The command is
disabled if nothing changed.

Moonglow compares content with the module as you opened or created it.
The comparison lasts until you close the module or open another one.
It includes saved and unsaved edits, imports, new and copied resources,
module-wide changes, plugin edits, outside changes loaded into the
module, and generated files such as compiled scripts and custom palettes.
Undoing an edit or restoring the original content removes it from the list.

Check the count at the top, such as "12 resources changed since the
module was opened". Adjust the selection before exporting.

- A selected area includes its `.git` and `.gic`. A selected script
  includes its compiled copy.
- **Review `module.ifo` before including it.** It starts unchecked,
  even if adding an area changed it. Importing it would replace the
  other module's area list, haks, and start location.
- Removed resources count separately. You cannot export them.
- **Include the resources they use** starts off for **Export Changed
  Resources…**, regardless of your setting for regular exports.
- A warning lists open scripts and 2DAs with unsaved changes.
  Export uses the last saved versions.

#### Identifying the source module

After the archive description, Moonglow records the following details.

- The Git commit, if the module is in a checkout (a nasher project, a module folder, or a `.mod`'s folder), and whether files were uncommitted.
- Moonglow's version.
- The module's name and tag.

  ```
  Moonglow-Export: 2.0.0
  Base: git 5f96447… with uncommitted changes
  Module: The Domains of Dread (TDOD)
  ```

A download script can put the source commit in the module string
variable `moonglow_base`. The stamp then reads
`Base: git 5f96447… (the module's moonglow_base)`. For a `.mod`, the
variable takes priority over the checkout. For a folder or project,
the checkout takes priority.

`mg export` also stamps the description. Aurora shows it on Import.
Neither Aurora nor the game uses it. If the base predates the module,
Moonglow warns you on Import. To merge with Git, import on a branch
from that base, then merge that branch.

**Export as Files…** writes the current `name.ext` files, including unsaved
edits. Choose **Export N as Files…** in the Export window or **Export › Export
as Files…** in the module tree. Scripts include their `.ncs` and any `.ndb`.
Areas include their `.git` and `.gic`. The window also offers **Include the
resources they use**.

These commands and **Copy to Scratch Folder** replace writable files of the
same name without asking. They stop at a symbolic link or read-only file.
If two names share a file through a hard link, only the exported name changes.

**Export Files…** writes the files that the game draws an object with into a folder. It is over the picture of a placeable, door, item, or creature in its editor, and in the model viewer. You can then hand a broken placeable to its fixer without digging through haks. It writes:

- Models and walkmeshes (`.pwk`, `.dwk`), textures, materials, and their settings (`.mtr`, `.txi`).
- The models that its emitters throw, and the model that its animations come from. All come from wherever in the load order they are.
- The blueprint (for a placed object, the one it was placed from).
- The table row that chooses its look, as a 2DA of that one row, with its number (`placeables.2da-row-312.txt`, so that nothing takes it for the table). This is `placeables.2da` for a placeable, `genericdoors.2da` or `doortypes.2da` for a door, `appearance.2da` for a creature, and `baseitems.2da` for an item.

A tile view (double-click a tile in the palette) also writes the walkmesh (`.wok`) with its model. The game's own files are left out, unless the whole object is the game's. The log lists each file and its hak, and names textures that the model names but that exist nowhere. If files already exist, Moonglow asks: replace, skip, or cancel.

**Export › Export Model Files…** on an area writes its `.are` and `.git`, tileset (`.set`), tile models, walkmeshes, minimaps and replacement textures, edge tiles, skybox and loading screen, and every placed creature, door, placeable, and item model. `mg model-files` does both.

**Copy to Scratch Folder** in the same **Export** menu and **To Scratch** in
the script editor and area view use a folder you choose once. Change it in
Tools › Options › Folders. If you choose the game or server's `development`
folder, its files load before the module's. You can test a script change in
a running game or server. Aurora users may know `temp0`. Moonglow keeps the
module in memory.

Moonglow compiles changed scripts first and logs the result. If compilation
fails, **To Scratch** sends only the source and removes stale compiled and
debug files with the same name so the game cannot run old code. **Export as
Files** includes the module's last compiled script and logs the failure.

A module opened as a folder or nasher project already has its resources as files.

### Importing

Choose the source under **File**.

- **Import…** reads an `.erf` archive.
- **Import Files…** reads loose files by name and extension, such as
  `guard.utc`. You can edit scripts, blueprints, conversations, areas,
  the journal, or 2DAs in other tools and bring them back without
  repacking.
- **Import Folder…** also reads subfolders. It skips dot files and
  file manager data such as `Thumbs.db`. Both loose-file dialogs
  start in the last **Export as Files** folder.

In the resizable Import window, check the existing resources you want
to **replace**. None start checked. Use **Select All** or **Select
None** and review the overwrite count. A name that differs only in
capitalization identifies the same resource. Moonglow keeps the
module's spelling.

The window lists references missing from both the module and the game.
New areas join the area list. One **Undo** reverses the import.

**Check the archive's origin**. For an archive made by Moonglow, the
window, log, and `mg import` warn about a different Git revision.
**Older work** tells you how many commits your checkout has advanced.
Importing over your files can undo those changes. Import on a branch
from the named commit, then merge it. The warning can also identify
**other work**, an unknown commit, or uncommitted changes.

**Files dropped on the window.** The hint shows the destination.

- Drop loose files on [a hak editor](#changing-a-hak) to add them to that hak.
- Drop loose files elsewhere to review them in **Import Resources** for the open module.
- A folder goes to the open module. Without an open module, a module folder or a nasher project opens on its own.
- A single `.hak` opens in the hak editor. A single `.mod` or `.nwm` opens as a module.
- A single `.erf` goes to **Import…** for the open module.

If Moonglow cannot tell which editor received the files, **Add Dropped Files**
lists the destinations. **Cancel** leaves all files unchanged.

On Linux, winit does not receive drops under Wayland. For an X11 window,
run `WAYLAND_DISPLAY= moonglow`.

**What is not imported is listed with the reason** and the rest comes in. Not imported:

- A name that is no ResRef (over 16 characters, a space, a dot, or a non-ASCII letter), or an extension the game reads no type for.
- An unreadable file, an unreadable GFF, or a GFF whose header type differs from its extension (a `.uti` holding a creature, checked in archives too).
- Both files of a resource given twice (you must pick).
- Archives (`.erf`, `.hak`, `.mod`, though Import… takes an `.erf`), backups (`.bak`), and a talk table.
- `module.ifo`: it is the module itself (areas, haks, talk table, start, edited in Module Properties), and importing a whole folder would lay another module's over yours.
- An `.erf` resource whose name has `/`, `\`, or `:`, which a file-based module could not keep.

Also:

- **A script without its `.ncs`** compiles on import along with module
  scripts that include it, in the same Undo step. The window lists them.
  The log reports failures and the game keeps the old compiled script.
  For more than 24 scripts,
  Moonglow compiles in the background. An imported `.ncs` stays
  with its script, as in an archive.

  If **Automatically Compile Scripts on Save** is off in **Tools › Options › Script Editor**,
  the window and log report the skip. Use **Build › Compile All Scripts**.
- **Area files without the others** are named: an `.are` without a `.git` (among the files or in the module) comes in empty, and a `.git` or `.gic` without its `.are` belongs to no area.
- **Editors with unsaved changes:** a blueprint, area, or conversation editor's changes are already the module's, so the import replaces them as its step (Undo restores). A script or 2DA editor keeps its unsaved text apart: the window marks the resource "(open, with unsaved changes)", and if checked warns that saving the editor writes over the import (the log repeats it). The same applies to Import….

`mg import MODULE PATH…` does the same: an `.erf` alone, or files and folders ([Command-line tools](11-command-line.md)).

## Areas

**Wizards › Area Wizard…** makes an area from a name, tileset, and size in three steps, as Aurora does. Steps are listed at the left (hidden if narrow), with each page's name above.

1. **Name and Tileset**: **Name**, the **Tileset** list (first tileset chosen, where Aurora chooses none), and **Show hidden tilesets** where the project hides some. **Next >** needs both, and double-clicking a tileset is **Next >**.
2. **Size**: **Tiny**, **Small**, **Medium**, or **Large** (2, 4, 8, or 16 tiles each way), or rows and columns of 2 to 32.
3. **Finish**: what will be made, with **Open Area Properties** and **Open area in the Area Viewer**.

The foot has **< Back** (keeps entries), **Next >**, **Finish** (on only at the last step, where it is the main button, else Next > is), and **Cancel**. Enter presses the main button, Escape cancels, and it opens on step one. The ResRef comes from the name, after [your builder code](#your-builder-code) if any, shown under the name. **Edit › Resize Area…** and **Rotate Area…** change the last shown area, as in Aurora. See [Areas](04-areas.md).
