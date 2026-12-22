---
type: Manual Page
title: Writing plugins
description: Build, test, and share plugins in Luau or as external programs.
tags: [manual, plugins, luau]
generated: { by: claude-code/claude-sonnet-5-6, at: 2026-12-22T05:45:33Z }
---

# Writing plugins

A plugin is a folder with a manifest and scripts. The manifest,
`plugin.cfg`, says who the plugin is and what it adds. The scripts are in
[Luau](https://luau.org), a small, fast variant of Lua with optional types.
This chapter builds one plugin and explains how plugins work. The
[Plugin API reference](17-plugin-api.md) lists everything that a plugin can
call. [Plugins](15-plugins.md) explains plugins to the people who use them.

You need a text editor and Moonglow. You do not compile or build anything.

Since API 0.17, a plugin's code can instead be its own program. A program is
not sandboxed, and the person who installs it is asked before it runs. Most
plugins stay scripts. [Programs](#programs) says when to choose a program
and how to write one.

The plugin API is **experimental** (version 0.18). It may change in a later
release. [Versions](#versions) says what that means for a plugin.

## A first plugin

1. Open **Plugins › Manage Plugins** to open the **Plugins** tab.
2. Press **Open Folder**.
3. In the plugins folder, make a folder `hello`.
4. Put the manifest, `plugin.cfg`, in it:

```ini
[plugin]
id = "example.hello"
name = "Hello"
version = "0.1.0"
api = "0.1"
license = "GPL-3.0-or-later"
description = "My first plugin: counts the module's creatures, and stamps them."
author = "Your Name"

[command]
id = "count"
title = "Count Creatures"
hint = "How many creature blueprints the module has"
```

5. Add the code, `main.luau`:

```lua
local mg = require("@moonglow")

mg.command("count", function(ctx)
    local creatures = ctx.module:resources("utc")
    ctx.log:info(`The module has {#creatures} creature blueprints`)
end)
```

6. Return to the Plugins tab, press **Reload**, and check **Hello**.
7. Open a module, then choose **Plugins › Count Creatures**. The **Log** tab
   of the Bottom Dock says how many creature blueprints there are.

The manifest declared a command, so Moonglow could list it without running
anything. When you chose it, Moonglow ran `main.luau`. That script
registered a function for the command's id with `mg.command`, and Moonglow
called it with `ctx`, the plugin's whole view of the world.

Now add a command that changes the module. Add this to `plugin.cfg`:

```ini
[command]
id = "stamp"
title = "Stamp Creatures…"
hint = "Write a note into every creature blueprint's comment"
key = "Ctrl+Alt+H"
```

Add this to `main.luau`:

```lua
mg.command("stamp", function(ctx)
    local creatures = ctx.module:resources("utc")
    if not ctx.ui:confirm(`Write a note into {#creatures} creatures' comments?`) then
        return
    end
    for i, name in creatures do
        ctx.progress(i, #creatures, name)
        local creature = ctx.module:gff(name)
        ctx.edit:set(name, "Comment", `{creature.Tag}: seen by Hello`)
    end
    return { label = "Stamp creature comments" }
end)
```

Press **Reload**, and run the command from the Plugins menu, from Quick
Open, or with Ctrl+Alt+H. It asks you first, shows its progress, and the log
says what it changed. **Edit › Undo Stamp creature comments** takes back all
the changes at once.

This plugin is the `hello` example. Moonglow's tests run it and the other
[examples](https://github.com/jadzziaa/moonglow-toolset/tree/develop/docs/plugins/examples),
so they work with the Moonglow that they come with.

## How a plugin runs

**A fresh start for every job.** Each command or check starts a new Luau
machine. Moonglow runs `main.luau` from the top and calls the one handler
that it needs. Nothing stays from one run to the next, so a global set in
one run is gone in the next. Thus `main.luau` should do little more than
register handlers.

**A private copy of the module.** The job works on a snapshot of the module
as it was when the job began. Moonglow applies each edit to that copy at
once and records it, so the code reads back what it wrote. An edit that
cannot be made fails on the line that makes it. The module that you see
does not change while the job runs.

**Edits are data.** When a command's handler returns, Moonglow applies the
recorded edits to the real module like an editor's change, as one undoable
step, all or none. If the handler fails or is canceled, Moonglow discards
the edits. A plugin has no other way to change anything.

**A sandbox.** Scripts are sandboxed, but [programs](#programs) are not. A
script has `ctx` and [Luau's own libraries](https://luau.org/library). These
are `string`, `table`, `math`, `utf8`, `bit32`, `buffer`, `vector`, and
`coroutine`, and from `os` only the clock and the date. The code cannot
replace them, open files of its own choice, use the network, or run other
programs. The user gives the plugin what it reaches outside the module. To
read, the user chooses a file or folder. To write, the user allows a hak or
that folder ([Outside the module](#outside-the-module)). `print` writes to
the log. A [material preview](#material-previews) has no `print` and a
smaller budget. An ordinary job may use 256 MB of memory, and Moonglow holds
up to 512 MB more for its tables, pictures, edits, and files to write
([Limits](17-plugin-api.md#limits)). **Cancel** stops the job between any
two steps, even in an endless loop, and `pcall` does not catch that stop.

**Events.** A plugin may also act by itself. Its manifest has an `[event]`,
and the code registers a handler with `mg.on(id, handler)`. Moonglow calls
it like a command's handler, with what happened as `ctx.event`
([the events](17-plugin-api.md#ctxevent)). There are two kinds of events.

*After something happened.* These are a module opened or saved
(`module-opened`, `module-saved`) and, since API 0.4, each resource that a
save wrote (`resource-saved`).

- The handler runs as its own job when Moonglow is free.
- `module-saved` gets `resources`, the names of the resources that differ
  from the last save (or from when the module was opened).
- A `module-saved` handler's edits go in as one undoable step after the
  save. The module then has unsaved changes again, so an event that edits
  should change little.
- `resource-saved` only reads. It may ask for a folder
  (`ctx.ui:open_folder`) or for permission to write to a hak or folder.
  Moonglow asks the user once and keeps the answer for the plugin's events
  while its code stays the same. An edit of its files asks again, as a new
  version does.
- A form is asked every time.

```lua
mg.on("emit", function(ctx)
    local out = ctx.ui:open_folder({ title = "The server's development folder" })
    if not out then return end
    for _, name in ctx.event.resources do
        if name:sub(-4) == ".utc" then
            out:write(name, ctx.module:bytes(name))
        end
    end
end)
```

*Within what the user does* (API 0.4):

- before a save, for each resource that the save would write
  (`resource-saving`)
- when objects are placed or pasted (`object-placed`, `object-pasted`)
- when a wizard, Add to Palette, Setup Store, or a copy makes a resource
  (`resource-created`)

These handlers run at once, and a save waits for them. They have 5 seconds,
and nobody can be asked.

- Before a save, a handler only reads, as a check does. It reads each
  resource as it was (`ctx.event.old`) and as it will be (`ctx.event.new`).
  It warns (`ctx.event:warn`) or refuses (`ctx.event:refuse`), and it can
  give a fix that it makes with `ctx.fix`.
- The user sees what the handler said before anything is written. A warning
  offers Save Anyway or Cancel. A refusal stops the save. A fix is a button.
- On what was placed, pasted, or made, a handler may edit at once. The edits
  go in with the user's action, after Moonglow's own work (the builder code
  in a ResRef, the project's rules for a store). One Undo takes back both.
- A plugin edits only on the user's word. A paste is the user's action, and
  what a plugin adds is part of it. A save is not an edit, so a plugin never
  changes what is being saved ([why](17-plugin-api.md#ctxevent)).

The `house-rules` example has one of each. Before a save, it holds each area
that the save would write to the team's rules. Its manifest says
`on = "resource-saving"` and `types = "are"`:

```lua
mg.on("area-tags", function(ctx)
    local e = ctx.event
    if e.new == nil then
        return -- (an area deleted)
    end
    local tag = e.new.Tag or ""
    local was = if e.old then e.old.Tag or "" else nil
    if was and was ~= tag then
        local back = ctx.fix(`Put back {was}`)
        back:set(e.resource, "Tag", was)
        local why = `its tag was {was}, now {tag}: players' places are kept by it`
        if ctx.settings.keep_tags then
            e:refuse(why, back)
        else
            e:warn(why, back)
        end
        return
    end
    if tag ~= string.upper(tag) then
        local fix = ctx.fix(`Make it {string.upper(tag)}`)
        fix:set(e.resource, "Tag", string.upper(tag))
        e:warn(`tag {tag} is not upper case`, fix)
    end
end)
```

Its other handlers give a pasted waypoint its own tag
(`on = "object-pasted"`, `for = "waypoint"`) and give a new area the team's
land (`on = "resource-created"`, `for = "area"`). Both are part of what the
user did. Events happen in the window. Save events also happen with
`mg set` and `mg apply` (`--plugins`). `mg plugin run --event` runs any
event's handler by hand.

**Checks only read.** A check gets the same `ctx`, and it fails if it makes
an edit. It runs among many checks during Verify Module, so nobody answers
its questions. `ctx.ui:confirm` says no, and `ctx.ui:form` returns nothing.

## The manifest

`plugin.cfg` is written like `nasher.cfg`, with sections in brackets and
`key = "value"` lines. A comment starts with `;` or `#`. Moonglow reads the
manifest without running the plugin, to list what the plugin adds.

`[plugin]`, once:

| Key | |
| --- | --- |
| `id` | Needed. The plugin's name for programs, `author.plugin-name`, in lower-case letters, digits, `.`, `-`, and `_`. It is the same wherever the plugin is installed. Moonglow keeps settings and keys under it, so do not change it between versions. |
| `name` | Needed. The plugin's name for people. |
| `version` | Needed. The plugin's own version, as you number it. |
| `api` | Required. Use `"0.18"` for the current plugin API. A plugin that uses nothing added since an earlier API can give that earlier one (`"0.17"`, `"0.16"`, `"0.15"`, `"0.14"`, `"0.13"`, `"0.12"`, `"0.11"`, `"0.10"`, `"0.9"`, `"0.8"`, `"0.7"`, `"0.6"`, `"0.5"`, `"0.4"`, `"0.3"`, `"0.2"`, `"0.1"`). It then also runs in older Moonglow versions. |
| `license` | Needed. An [SPDX](https://spdx.org/licenses/) license name. Moonglow is GPL-3.0 and runs plugins inside it, so choose a GPL-compatible license (`GPL-3.0-or-later`, `MIT`, `Apache-2.0`…). |
| `description` | One or two sentences on what the plugin does. The Plugins tab shows it. |
| `author` | Who wrote the plugin. Repeat the line for each author. |
| `entry` | The script, a file of the plugin's folder, that registers the handlers. The default is `main.luau`. A program plugin gives `program` instead, and `entry` is then an error. |
| `runtime` | `"luau"` (the default) or `"external"` for a separate program. See [Programs](#programs). Requires API 0.17. |
| `program` | Needed for `runtime = "external"`. The file of the plugin's folder that Moonglow runs, as a path with `/` (`"tags.py"`, `"bin/tool"`). |
| `interpreter` | For `runtime = "external"`. What runs the file, as a bare name that Moonglow finds on the `PATH` (`"python3"`). Leave it out if the file is an executable. |

`[command]`, once for each command:

| Key | |
| --- | --- |
| `id` | Needed. The id that the code registers the command under. |
| `title` | Needed. The name in the Plugins menu, written like a menu command (`Fix Creature Tags`). End it with `…` if the command asks something before it acts. |
| `hint` | The command's tooltip. |
| `key` | A key for the command until the user chooses another, such as `Ctrl+Alt+T`. Give `Ctrl`, `Alt`, `Shift`, and a key's name. Ctrl is Cmd on macOS. If the key is taken, Options › Keyboard reports a conflict, so choose an unusual key or none. |
| `for` | What the command is for (since API 0.4). Object kinds are `creature`, `door`, `encounter`, `item`, `placeable`, `sound`, `store`, `trigger`, `waypoint`, and `area`, as a list (`"placeable, creature"`) or one to a line. Since API 0.5, also placed objects alone (`"placed creature"`) or blueprints alone (`"creature blueprint"`), `tile`, or another resource type (`nss`, `dlg`, `ifo`, `fac`, `jrl`, `2da`, `gui`, `jui`). The command is then in those right-click menus and runs on what was clicked ([Commands on what is selected](#commands-on-what-is-selected)). |
| `menu` | The submenu for the command (since API 0.7), in the right-click menus and the Plugins menu. Give a name, `"Make"`, or nest with `›` (or `>`), `"Make › Crafting"`. Moonglow makes each submenu once, where the first command that names it is, and lists its commands in manifest order. The title is then the name in the submenu (`Workbench…`). Quick Open, Options › Keyboard, and `mg plugin list` use the whole path, `Make › Crafting › Workbench`, so you can still find the command by name. Without `menu`, the command is in the menu itself. |

`[check]`, once for each check:

| Key | |
| --- | --- |
| `id` | Needed. The id that the code registers the check under. Findings carry `plugin-id/check-id`. |
| `title` | Needed. What the check holds to be true (`Creature tags are upper case`). |
| `severity` | `"warning"` (the default) or `"error"`. The severity of the findings, unless a finding says otherwise. |

`[event]`, once for each thing that the plugin does by itself:

| Key | |
| --- | --- |
| `id` | Needed. The id that the code registers the handler under (`mg.on`). |
| `on` | Needed. What the handler waits for, `"module-opened"` or `"module-saved"`. Since API 0.4, also `"resource-saving"`, `"resource-saved"`, `"object-placed"`, `"object-pasted"`, or `"resource-created"` ([the events](17-plugin-api.md#ctxevent)). |
| `types` | For `resource-saving` and `resource-saved` (API 0.4). The resource types that the handler is for, as a list (`"are, git"`). The default is every type. |
| `for` | For `object-placed`, `object-pasted`, and `resource-created` (API 0.4). The object kinds, or `area`, that the handler is for, as for a command's `for`. The default is every kind. Since API 0.5, `"placed creature"` for objects placed or pasted, and `"creature blueprint"` or a resource type (`nss`) for what is made. |

`[setting]`, once for each value that the plugin keeps (since API 0.4,
[Settings](#settings)):

| Key | |
| --- | --- |
| `id` | Needed. The name that the plugin reads, `ctx.settings.<id>`. Lower-case letters, digits, and `_`, starting with a letter. It cannot be `set`. |
| `type` | `"string"` (the default), `"int"` (a whole number), `"float"` (a number with a fraction), `"bool"`, `"choice"`, `"list"` (texts), `"color"` (`#rrggbb`), or `"path"` (a file or folder path, as text). `float`, `list`, and `color` are since API 0.5. |
| `default` | The value until one is set. Text, a number, `true` or `false`, a choice, a list's texts separated by commas (`"door, placeable"`), or a color (`"#336699"`). Without it, the default is empty text, 0 (or `min`), false, the first choice, an empty list, or black. |
| `label` | The setting's name in the form. The default is the id. |
| `help` | The form's tooltip for the setting. |
| `scope` | Where the value is kept and who shares it, `"user"` (the default), `"project"`, or `"user-project"` (below). |
| `choices` | The options of a choice, as a list (`"creatures, placeables"`). A choice needs it. For a list (since API 0.5), what each text may be. Without it, any text. |
| `min`, `max` | The limits of an int or a float. |
| `pattern` | For a string (since API 0.5). A regular expression that the whole text matches (`"[A-Z]{2,4}_"`). The form says as you type where the value does not match. |
| `pick` | For a path (since API 0.5). `"file"` (the default) or `"folder"`, what the form's Choose… picks. |

`[exporter]`, once for each exporter (since API 0.6,
[Exporters and importers](#exporters-and-importers)):

| Key | |
| --- | --- |
| `id` | Needed. The id that the code registers the exporter under (`mg.exporter`). |
| `title` | Needed. The name in File › Export (`Creatures as CSV…`). |
| `hint` | The exporter's tooltip. |
| `to` | `"file"` (the default) or `"folder"`, what the user chooses for the exporter to write. |
| `extension` | For a file. Its extension without the dot (`"csv"`). It filters the save dialog and is in the suggested name. The default is any extension. |
| `for` | What the exporter exports, with kinds named as in a command's `for`. It then exports the selection, and Moonglow offers it only when everything selected is of those kinds. Without it, it exports the module. |

`[importer]`, once for each importer (since API 0.6):

| Key | |
| --- | --- |
| `id` | Needed. The id that the code registers the importer under (`mg.importer`). |
| `title` | Needed. The name in File › Import (`Creatures from CSV…`). |
| `hint` | The importer's tooltip. |
| `from` | `"file"` (the default) or `"folder"`, what the user chooses for the importer to read. |
| `extensions` | For a file. The extensions that the importer reads, as a list (`"csv, txt"`). It filters the open dialog. Moonglow refuses other extensions. The default is any extension. |

`[wizard]`, once for each wizard (since API 0.6, [Wizards](#wizards)):

| Key | |
| --- | --- |
| `id` | Needed. The id that the code registers the wizard under (`mg.wizard`). |
| `title` | Needed. The name in the Wizards menu (`Shop Wizard…`). |
| `hint` | The wizard's tooltip. |

`[panel]`, once for each panel (since API 0.6, [Panels](#panels)):

| Key | |
| --- | --- |
| `id` | Needed. The id that the code registers the panel under (`mg.panel`). |
| `title` | Needed. The name in Plugins › Panels, and the title of its tab (or window). |
| `hint` | The panel's tooltip. |
| `refresh` | When Moonglow also redraws the panel, besides when it opens, on its Refresh, and after a job of the plugin's. `"edits"` (each change of the module), `"selection"` (each change of the selection), or both (`"edits, selection"`). The default is neither. A page of Properties does not use `refresh`, because Moonglow redraws it after each edit and when it shows another object. |
| `place` | Where the panel is (since API 0.15). `"dock"` (a tab or window of its own, which Plugins › Panels opens, the default) or `"properties"` (a page of Properties, [A page of Properties](#a-page-of-properties)). Another value is an error. |
| `for` | For `place = "properties"` (since API 0.15). The object kinds whose Properties have the page, named as in a command's `for` (`"door, placeable"`, `"placed door"` for placed doors only, `"door blueprint"` for door blueprints only). The default is every kind of object. An area, tile, or resource type is an error. `for` without `place = "properties"` is also an error, because a tab is not for a kind of object. |

`[layer]`, once for each layer (since API 0.12, [Layers](#layers)):

| Key | |
| --- | --- |
| `id` | Needed. The id that the code registers the layer under (`mg.layer`). |
| `title` | Needed. What the bar over the area's view calls the layer. |
| `hint` | The layer's tooltip. |
| `refresh` | When the layer also runs, besides when the area opens and after a job of the plugin's. With `"edits"`, on each change of the module. The default is no other time. |

`[preview]`, at most once (since API 0.18, [Material previews](#material-previews))

| Key | |
| --- | --- |
| `id` | Required. The name that the script gives to `mg.preview`. |
| `kinds` | Required. One or more of `creature`, `door`, `item` and `placeable`, each once, as a quoted list such as `"creature, door"`. |

A program plugin has `[command]`, `[check]`, `[event]`, and `[setting]` as a
script does. It cannot have `[exporter]`, `[importer]`, `[wizard]`,
`[panel]`, `[layer]`, or `[preview]`, and any of them makes its manifest
invalid. `runtime`, `program`, and `interpreter` are errors under an `api`
before `"0.17"`.

An unknown key or section is an error, most likely a misspelling. So is a
command that is declared but not registered, or registered but not declared.
`mg plugin check` reports all of these.

## Reading the module

Resources are named like files, such as `guard.utc` and `on_spawn.nss`.

```lua
ctx.module:resources()         -- every resource's name, sorted
ctx.module:resources("utc")    -- those of one type
ctx.module:has("guard.utc")    -- true or false
```

`ctx.module:gff(name)` reads a GFF resource, such as a blueprint, an area, or
`module.ifo`, as a table of plain values:

```lua
local guard = ctx.module:gff("guard.utc")
guard.Tag                      -- "GATE_GUARD": text
guard.Str                      -- 14: a number
guard.ClassList[1].ClassLevel  -- a list's items, counted from 1
guard.FirstName[0]             -- a name's English text
guard.FirstName.strref         -- its talk-table reference, if it has one
guard.Nothing                  -- nil: no such field
```

- Every number field is a Luau number. Text and resource names are strings. A
  struct is a table, and a list is its items.
- A localized string is a table of texts by language number. 0 is English, 2
  is French, and 4 is German… Add 1 for the feminine form. `strref` is there
  if the string has a talk-table reference.
- The table is a copy, so changing it changes nothing. Edit with `ctx.edit`.
- Moonglow keeps a struct's id beside its table, not in it. Read it with
  `mg.struct_id(s)` (since Moonglow 2.2.0). An equipped item's id is its slot
  (`for _, e in guard.Equip_ItemList do local slot = mg.struct_id(e) … end`),
  so the table holds only the item's fields, whatever their labels. A copy
  for `ctx.edit:insert` gets the id as `__struct_id = mg.struct_id(e)`.
- Field names are the file format's (`Tag`, `ClassList`, `ScriptSpawn`), as
  `mg gff` prints them. To see a resource's fields, run
  `return ctx.module:gff("guard.utc")` in the console.

`ctx.module:raw(name)` reads the same resource with every field's type, as
`mg gff` prints it (`{ type = "cexostring", value = "GATE_GUARD" }`). Use it
when the type matters. `ctx.module:text(name)` reads a script or other text,
and `ctx.module:bytes(name)` reads anything as it is.

## Commands on what is selected

Since API 0.4, a command can act on what the user points at. Say what it is
for in its manifest. It is then in the right-click menus of those kinds and
in the Plugins menu:

```ini
[command]
id = "set-local"
title = "Set Local Variable…"
for = "creature, door, encounter, item, placeable, sound, store, trigger, waypoint"
```

- An object kind (`placeable`) means that kind's objects placed in areas and
  their blueprints. The command is in these menus:
  - the area view's menu on those objects (every selected object must be of
    a kind that the command is for)
  - the module tree's rows of an area's objects and of blueprints
  - a palette's rows
- Since API 0.5, `placed placeable` means placed objects alone, and
  `placeable blueprint` means blueprints alone. `area` means an area, on the
  module tree's area row and the area view's menu. With objects selected, the
  command is in that menu's submenu **The Area**.
- Since API 0.5, these are also possible:
  - `tile`, the tiles selected in an area view, in its tile menu. Each entry
    has `x`, `y`, and `index`.
  - A resource type (`nss`), in the script editor's menu and its tab's menu.
  - A palette's category and a module tree group (`Creatures`). Their menus
    run the command on every item in them.
  - A Properties window's tab, for what it edits. If it edits several things
    together, the command runs on each.
  - The rows of Find References and Advanced Search. If the row clicked is
    checked, the command runs on the checked rows.
- In each menu, plugin commands come together, after the menu's own commands
  and before Delete and Properties (in a palette, before Delete and Remove
  from Palette). Variables and Properties end a menu, as in Aurora.

The handler gets what the menu was opened on as `ctx.selection`, meaning
every object selected in the area view, every blueprint chosen in a palette
(Ctrl+click chooses several), or the one row. From the Plugins menu, Quick
Open, or a key, it gets the first of these that exists:

1. what is chosen in the pane clicked last (module tree, palette, area view)
2. the objects selected in the area view
3. the blueprints selected in the palette

If there is nothing, the command should say so.

Each entry of `ctx.selection` says what it is and where, in the form that
`ctx.edit` takes. For a placed object, `resource` is the area's GIT, and
`path` is the object's place in it, `/Placeable List[3]`. For a blueprint or
the area itself, `resource` is the blueprint or area, and `path` is `""`.
Thus one handler serves placed objects and blueprints alike:

```lua
mg.command("upper-tags", function(ctx)
    for _, s in ctx.selection do
        if s.module and s.tag then   -- (not one of the game's blueprints)
            ctx.edit:set(s.resource, s.path .. "/Tag", string.upper(s.tag))
            ctx.log:info(`{s.kind} {s.tag}: upper case`)
        end
    end
end)
```

`ctx.open` is the area or editor in front, an entry of the same shape, or
nil. A command for the area in view can use it. When several things are
edited together (a Properties window of several blueprints), `ctx.open` is
the first, and `ctx.open.together` lists them all. The
[reference](17-plugin-api.md#ctxselection-ctxopen) lists every field.

The example `set-local` (in `docs/plugins/examples`) sets a local variable on
what was clicked and counts an area's objects. With `mg plugin run`,
`--select guard.utc --select "tavern.git/Placeable List[3]"` gives the
selection. For a tile, use `--select "tavern.are/Tile_List[5]"`.
`--open tavern.are` gives what is open.

A plugin reads the selection like the module, with no question. Its edits are
one undoable step, as any command's are.

## Editing

```lua
ctx.edit:set("guard.utc", "Tag", "GATE_GUARD")
ctx.edit:set("guard.utc", "/ClassList[0]/ClassLevel", 5)
ctx.edit:remove("guard.utc", "Comment")
```

A field's **path** starts at the resource's root. A root field's path is its
label alone. Otherwise, join labels with `/`, and write a list item as
`List[index]`. **In a path, items count from 0**, as in the file and `mg set`.
In the tables that `gff` returns, items count from 1, as in Luau. To avoid the
arithmetic, ask a struct that you have read where it is:

```lua
local class = guard.ClassList[1]
ctx.edit:set("guard.utc", mg.path(class) .. "/ClassLevel", class.ClassLevel + 1)
```

**Types.** `set` writes a plain value as the field's type. A field that the
resource does not have takes the type that the game's files give it. A field
that Moonglow has never seen needs a type from you, in either of these ways:

```lua
ctx.edit:set("guard.utc", "Rank", 3, "byte")
ctx.edit:set("guard.utc", "Rank", mg.byte(3))
```

A number that does not fit the type, text where a number goes, and a resource
name that is too long are errors, not silent truncations.

**Names and descriptions.** Text set on a localized string becomes its
English text. Its talk-table reference and other languages stay. To set all of
the string, give a table such as `{ strref = 1234 }` or
`{ [0] = "Guard", [4] = "Wache" }`.

**Lists.** Add an item as a struct written the way `mg gff` writes one, with
fields as typed values and `__struct_id` as its id. Remove an item by its
path:

```lua
local at = ctx.edit:insert("guard.utc", "/ClassList", {
    __struct_id = 2,
    Class = mg.int(4),
    ClassLevel = mg.short(1),
})                                              -- at the end; `at` is its index
ctx.edit:remove_item("guard.utc", "/ClassList[0]")
```

**Whole resources.**

```lua
ctx.edit:write("on_spawn.nss", "void main() { }\n")    -- text
ctx.edit:write_bytes("map.tga", bytes)                  -- anything
ctx.edit:write_gff("copy.utc", ctx.module:raw("guard.utc"))
ctx.edit:delete("old_guard.utc")
```

As in the window's editors, Moonglow keeps some values in step (an item's
cost, a creature's hit points and challenge rating) after a plugin's edits in
the window too. It writes everything else as given. Thus a plugin that renames
a blueprint's resource must also set its `TemplateResRef`, as the file format
has it.

Module text is in the Windows-1252 codepage, or in the table of letters
(`encoding.2da`) of one of the module's haks. Luau strings are UTF-8, and
Moonglow converts both ways. A character that the codepage lacks is an error.

## The game's data

`ctx.game` reads what the game would load, with the module's haks and custom
talk table. It has the same `resources`, `has`, `gff`, `raw`, `text`, and
`bytes` as `ctx.module`, and also these:

```lua
local classes = ctx.game:table("classes")   -- a 2DA, by name
classes.rows                                -- how many rows
classes.columns                             -- its columns' names
classes:get(6, "Label")                     -- "Paladin"; rows count from 0
classes:get(6, "Nothing")                   -- nil: no such column, or ****
ctx.game:string(12)                         -- a talk-table string, or nil
```

A cell is text, as in the file, so use `tonumber` for numbers. With no game
installation (possible with `mg`), there is nothing to read. Then
`ctx.game:has` is false, `ctx.game:string` is nil, and the others fail.

## Talking to the user

```lua
ctx.log:info("…")     ctx.log:warn("…")     ctx.log:error("…")
ctx.progress(done, total, "what it is at")
ctx.ui:message("Something to read, with OK.")
if ctx.ui:confirm("Delete 12 unused scripts?") then … end
```

A form asks for several things at once:

```lua
local answers = ctx.ui:form({
    title = "Markup",
    fields = {
        { id = "sell", label = "Sells at (%)", type = "number", default = 150, min = 1, max = 1000 },
        { id = "only", label = "Only tags starting", type = "text", default = "" },
        { id = "stores", label = "Kind", type = "choice", choices = { "All", "Shops", "Inns" } },
        { id = "dry", label = "Only report", type = "check", default = false },
    },
})
if not answers then return end     -- closed without OK
answers.sell                       -- 150
```

Ask before the first edit. A command that will change nothing should leave no
Undo step. With `mg plugin run`, nobody can be asked:

- A message goes to the output.
- `confirm` is no, unless `--yes` is given.
- A form takes its defaults and `--answer ID=VALUE`, so give every field a
  sensible default.
- A file or folder that the plugin asks for is the next `--file PATH` on the
  command line.
- Haks are written (with `--yes`) into `--hak-dir`, or the user folder's
  `hak` folder.

A command's handler may return what Undo calls its change,
`return { label = "Upper-case creature tags" }`. Without a label, Undo uses
the command's title.

## Settings

Since plugin API 0.4, a plugin keeps **settings**, such as a team's prefix,
the builder's code, or how strict a check is. The manifest declares each one
(`[setting]`). Moonglow keeps the values, shows them in a form (**Settings…**
beside the plugin on the Plugins tab), and gives them to every job. The
`builder-tags` example has five:

```ini
[setting]
id = "prefix"
label = "Team prefix"
help = "What the tag of each of the module's own creatures and placeables begins with (none: not checked)"
scope = "project"

[setting]
id = "kinds"
type = "choice"
label = "Checked"
help = "Which blueprints the check holds to the prefix"
choices = "creatures and placeables, creatures, placeables"
scope = "project"

[setting]
id = "max_length"
type = "int"
label = "Longest tag"
help = "A prefixed tag is cut to this many characters"
min = 1
max = 32
default = 32
scope = "project"

[setting]
id = "code"
label = "Your code"
help = "Your builder code, which comes after the team's prefix in the tags you make (yours alone, for this project)"
scope = "user-project"

[setting]
id = "strict"
type = "bool"
label = "Report as errors"
help = "A tag without the prefix is an error, not a warning (yours, in every module)"
```

A setting's **scope** says where its value is kept and who shares it:

| Scope | Whose | Kept in |
| --- | --- | --- |
| `user` | The user's value, for every module | Moonglow's own folder (`plugin-settings.json`), shared by the window and `mg` (since Moonglow 3.3.0). `mg plugin run` reads and keeps the values too. |
| `project` | The team's value, for the project | The project's `moonglow.toml`, `[plugins."<plugin id>"]`. It is committed, so every builder has it. |
| `user-project` | The user's own value, for the project | The project's `.moonglow/user.toml`, `[plugins."<plugin id>"]`. It is never committed. |

The two project scopes need a project (a module folder or nasher project),
and the values are kept in its files. A module in one file (`.mod`) reads
their defaults, and you cannot set them. A team can write its values into
`moonglow.toml` by hand, as
[the project file](03-modules.md#the-project-file-moonglowtoml) shows.

The plugin reads them as `ctx.settings`, each by its id.
`for id, value in ctx.settings` goes through them in manifest order. A value
is one of these:

- text (a string, choice, path, or color as `"#rrggbb"`)
- a whole number (an int)
- a number (a float)
- true or false
- a list of texts, counted from 1

```lua
local function wanted(ctx): string
    local s = ctx.settings
    if s.code ~= "" then
        return `{s.prefix}{s.code}_`
    end
    return s.prefix
end
```

A command or event may set one with `ctx.settings:set(id, value)`. A nil value
resets it to its default. Moonglow checks the value's kind and limits at once,
and the job reads it back. It keeps the value in its scope when the job
finishes, but not if the job fails. A check only reads settings.

```lua
mg.command("remember-code", function(ctx)
    local answer = ctx.ui:form({
        title = "Your builder code",
        fields = { { id = "code", label = "Code", default = ctx.settings.code } },
    })
    if answer == nil then
        return
    end
    ctx.settings:set("code", answer.code)
    ctx.log:info(`Your builder code is {answer.code}`)
end)
```

The log reports these problems when the project opens:

- A kept value is not of its setting's kind (`max_length = "long"`), or is in
  the other file. The setting then has its default.
- A kept value is for a setting that the plugin does not declare (from an
  older version). Moonglow leaves it where it is.

The settings form reports them too, and **Tidy Up** removes values of the
wrong kind or of no setting, and moves values in the other file to their
scope's file. `mg plugin tidy PROJECT` does the same from a terminal. Moonglow
leaves the tables of plugins that are not installed, because they are another
builder's. It writes only the values that it sets or tidies, and keeps the
rest of each file as written.

A `path` is text to the plugin. The form has a button to choose it (a file,
or a folder with `pick = "folder"`). But the sandbox stops the plugin from
reading a file by it, because a team's value comes with the checkout, not from
the user. To ask for a file, use `ctx.ui:open_file`.

## Outside the module

A plugin opens no files. It asks, and the user chooses:

```lua
local file = ctx.ui:open_file({ title = "The height map", extensions = { "png", "tga" } })
if not file then return end                 -- they chose none
file.name                                   -- "hills.png"
local image = mg.image(file.bytes)          -- a PNG, TGA or DDS decoded
image.width, image.height
local r, g, b, a = image:pixel(0, 0)        -- 0 to 255, from the top left

local folder = ctx.ui:open_folder({ title = "The folder with the tileset's files" })
folder:files()                              -- { "tiles.set", "textures/grass.tga", … }
folder:text("tiles.set")                    -- a file of it; nothing outside it
```

A plugin writes three kinds of file:

- a hak in the user's hak folder
- a file in a folder that the user chose
- a cell of the project's claims table (from a command only)

It writes only when the user has said that it may. Moonglow asks the first
time that the job writes to each hak. If the user refuses, the job ends there.

```lua
ctx.hak:write("my_tiles", "tiles.set", text)        -- a resource, from bytes
folder:to_hak("my_tiles", "textures/grass.tga")     -- a file of the folder, copied
ctx.hak:attach("my_tiles")                          -- the module lists the hak
```

It may also write files into a folder that the user chose. Moonglow asks the
first time that the job writes into each folder.

```lua
local out = ctx.ui:open_folder({ title = "Where the generated tables go" })
out:write("feat.2da", table:write())                -- a file of that folder, by its name
```

Moonglow writes the files when the handler returns. They replace files of the
same names, with no copy and no Undo. A name is only a name. It cannot be a
path into a subfolder or above the folder, or a hidden file.

Moonglow writes the hak when the handler returns, before its edits go in,
because the edits may name the hak. It adds resources to an existing hak and
keeps the old hak as `my_tiles.hak.bak`. The hak goes with the command's
edits (since Moonglow 3.3.0):

- If the edits cannot go in, Moonglow takes the hak back at once.
- Undo takes the hak back with the edits, restoring it, or removing it if the
  command made it.
- Redo writes the hak again.
- If the hak changed since (the hak editor saved it, or another command wrote
  it), Moonglow leaves it and says so in the log.

A command that writes a hak and edits nothing has no Undo step, so say what it
writes in its title or form.

A command can also set a cell of the project's claims table
(`ctx.project:set_claim`, since API 0.14). Moonglow asks the first time that
the job calls it, and the job ends there if the user refuses. It writes the
cells when the command's edits go in. Undo does not take them back, as it does
not take back **Claim This Area**
([Setting a claim](17-plugin-api.md#setting-a-claim)).

```lua
local ok, why = ctx.project:set_claim("kz_square", "World", "barovia")
```

`folder:to_hak` copies a file of any size. `ctx.hak:write` is for what the
plugin computed. Past 64 MB of such data, for all of a job's haks together,
the data waits in a scratch file, not in memory, until Moonglow writes the
hak.

## Areas and terrain

`ctx.terrain` makes areas and paints them like the area editor. The plugin
says what the ground is at each corner, and Moonglow chooses tiles that fit.

```lua
local resref = ctx.terrain:new_area({ name = "High Field", tileset = "ttr01", width = 8, height = 8 })
local area = ctx.terrain:open(resref)       -- or an area the module has
area.terrains                               -- { "Grass", "Water", "Trees", … }
area:corner(3, 3)                           -- "Grass", 0: its terrain and height
area:paint(1, 1, "Water")                   -- the terrain brush on a corner
area:set_height(5, 5, 2)                    -- raised until it is two steps high
area:place_group("Farm House", 2, 2)        -- a group, as from the palette
```

- Corners count from the south-west, from 0 to the area's width and height. A
  cell has the corners at its own number and the next.
- Where no tile of the tileset fits, so that the area editor would refuse the
  brush, these functions return false and change nothing.
- Heights are whole steps of `area.step` meters. Neighbors are never more than
  one step apart, so raising one corner two steps raises the corners around it
  one step.

Each stroke reads the area's tiles and puts in the tiles that it chose. To
paint much of an area, use a batch (since API 0.5). It reads the tiles once
and, when its function returns, puts in the changed tiles as a handful of
edits, not thousands:

```lua
area:batch(function()
    for y = 0, area.height do
        for x = 0, area.width do
            area:paint(x, y, ground(x, y))  -- what it reads back is what the strokes left
        end
    end
end)
```

If the function fails, none of its strokes go in.

A job can use a tileset that it is putting into a hak at once, before the hak
exists. The `tileset-import` example takes a folder of tileset files (as NWN
Mapper exports them), puts them into a hak, and makes an area of one of the
tileset's groups.

## Exporters and importers

An exporter writes a file, or files into a folder, that the user chooses.
Since API 0.6, File › Export lists Moonglow's own Export… and the exporters of
enabled plugins. The user chooses where to write in the save dialog before any
plugin code runs, and that choice is the permission. The exporter writes with
`out:write`, and Moonglow asks nothing more. It only reads the module.
Moonglow writes its files when it returns, and there is nothing to Undo. The
`creature-sheet` example writes the module's creature blueprints as
spreadsheet rows through its own CSV writer (`csv.luau`):

```lua
mg.exporter("creatures-csv", function(ctx, out)
    local rows = { HEADER }
    local names = ctx.module:resources("utc")
    for i, name in names do
        ctx.progress(i, #names, name)
        table.insert(rows, row(name, ctx.module:gff(name)))
    end
    out:write(csv.write(rows))
    return `{#names} creatures written to {out.name}`
end)
```

Its `selected-csv` has `for = "creature blueprint"` in the manifest, so it
exports `ctx.selection`, and File › Export offers it only then. An exporter
with `to = "folder"` writes each file by name, as in
`out:write("guard.txt", text)`.

An importer reads a file or folder that the user chooses in File › Import, and
it edits, as one Undo step. A file that it reads is `{ name, bytes }`, as from
`ctx.ui:open_file`. A folder is as from `ctx.ui:open_folder`. The example's
importer reads such a sheet back:

```lua
mg.importer("creatures-csv", function(ctx, file)
    local rows = csv.read(file.bytes)
    local header = table.remove(rows, 1) or {}
```

It sets the tag and name on the blueprint of each row's resref and returns
`{ label = "Import 2 creatures" }` for Undo.

From the command line:

- `mg plugin export MODULE PLUGIN ID OUT` writes OUT. For a folder exporter,
  OUT is a folder, which the command makes if needed.
- `mg plugin import MODULE PLUGIN ID SOURCE` reads SOURCE and saves.

Both work like `mg plugin run` (`--select`, `--answer`, `--setting`, `--yes`,
`--hak-dir`, `--dry-run`).

## Wizards

A wizard asks page by page, with **< Back**, **Next >**, and **Finish** (since
API 0.6). Each page sees the answers from the pages before it. The wizard
edits at the end. It is in the Wizards menu, under Moonglow's own, and runs as
a job whose window shows its pages. The `store-wizard` example makes a store,
with these pages:

- The store's name and kind. Its `check` keeps the user on the page until the
  store has a name.
- Prices for the chosen kind. This page is a function of the answers so far.
- For a smith or alchemist, what the store buys. A general store skips this
  page, because its function returns nil.

```lua
mg.wizard("new-store", {
    pages = {
        {
            id = "store",
            title = "The store",
            text = "What the store is called, and what kind of goods it keeps.",
            fields = {
                { id = "name", label = "Name", default = "General Store" },
                { id = "kind", label = "Kind", type = "choice", choices = { "General", "Smith", "Alchemist" } },
            },
            check = function(ctx, answers)
                if string.match(answers.name, "^%s*$") then
                    return "A store needs a name."
                end
                return nil
            end,
        },
```

Its Finish makes the blueprint with `ctx.edit:write_gff`. The name comes from
`ctx.module:new_name`:

```lua
    finish = function(ctx, answers)
        local name = ctx.module:new_name(answers.name, "utm")
```

`answers` holds every page's values by field id, so field ids must be unique
across pages. Back keeps what was typed. Pages and checks only read, and
Cancel makes nothing.

`mg plugin wizard MODULE PLUGIN ID` answers each page from `--answers FILE`
and `--answer ID=VALUE`. The file is a JSON object of values by field id, such
as `{ "name": "Iron Hand", "kind": "Smith" }`. Other fields take their
defaults. If a page's check objects, that is an error, and nothing is saved.

## Panels

A panel is a tab or window of its own, opening as Options › General › Open
editors opens editors, and either can be docked beside the area (since API
0.6). Plugins › Panels shows and hides it. The panel's code returns a list of
elements that Moonglow draws. These are headings, text, values, separators,
buttons that run the plugin's commands, and lists whose items open what they
name. The code runs when the panel opens, on its Refresh, after the plugin's
jobs, and as the manifest's `refresh` says. The `module-overview` example's
manifest has

```ini
[panel]
id = "overview"
title = "Module Overview"
hint = "What the module has, and what is selected"
refresh = "edits, selection"
```

Its code shows the module's counts and areas (a click opens one) and the
selection's tags, with a button for tags that are not upper case:

```lua
mg.panel("overview", function(ctx)
    local areas = ctx.module:resources("are")
    local shown = {
        { type = "heading", text = "The module" },
        { type = "value", label = "Areas", text = tostring(#areas) },
```

```lua
        table.insert(shown, {
            type = "button",
            text = "Upper-Case Their Tags",
            hint = "Upper-Case Selected Tags, on what is selected",
            command = "upper-tags",
        })
```

A button runs one of the plugin's commands (one that its manifest declares) on
the selection or on its `on`. The command edits with its own Undo step, and
Moonglow redraws the panel. A panel only reads and runs beside the window,
never in a frame. Moonglow shows what it returned last until it returns again.
It has 250 milliseconds and shows at most 2,000 elements
([the reference](17-plugin-api.md#exporters-importers-wizards-and-panels)).
A panel is not in `mg`. Its tests (`panel = "overview"`, `shows = […]`) run
with `mg plugin test`.

### Fields

Since API 0.9, a panel may have fields, like a form's. They stay open, so you
can pick a tint beside the area while the field follows the selection. A form
closes on OK. The `tint-panel` example shows the tint (The Domains of Dread's
`tdod_tint`) of the selected placeable:

```ini
[panel]
id = "tint"
title = "Tint"
hint = "The tint of the placed placeables selected"
refresh = "edits, selection"
```

```lua
        {
            type = "field",
            kind = "color",
            id = "tint",
            label = "Tint",
            value = tint,
            variable = VARIABLE,
            command = "set-tint",
        },
```

A field's `type` is `"field"`, and its `kind` is a form field's `type`
(`"text"`, `"number"`, `"check"`, `"choice"`, `"color"`). It shows its
`value`.

- Moonglow keeps what the user sets, by field id, while it redraws the panel.
  If the handler gives a new `value` (another placeable with another tint is
  selected), the field takes it.
- While the color picker is open, Moonglow draws the selected placeables with
  `variable` set to the color, as for a form's color field.
- When the user sets the field (here, when the picker closes on another
  color), its `command` runs and gets every field's value in `ctx.values`, by
  id:

```lua
mg.command("set-tint", function(ctx)
    local chosen = placeables(ctx)
    if not ctx.values.tint then
```

Run from anywhere else (the Plugins menu, a key), `ctx.values` is empty. The
command's edits are their own Undo step, and Moonglow then redraws the panel
with the current tint.

A choice's options may carry a color, such as
`{ text = "Crimson", color = "#a01010" }`, and Moonglow draws a swatch before
each. This also applies to a form's choice, and the value is still the text. A
command's test gives the panel's values with
`values = { tint = "#ff8000" }`.

### A page of Properties

Since API 0.15, a panel can be a page of Properties. Give it
`place = "properties"`, and with `for` the object kinds that have the page.
The page comes after the Variables page (and the Project Variables page) on
the rail, in the editor window and the Right Dock's Properties panel. The
example `lock-notes` has

```ini
[panel]
id = "lock"
title = "Lock Notes"
hint = "The lock of the door or placeable, and its note"
place = "properties"
for = "door, placeable"
```

Its handler is a panel handler (`mg.panel`) returning the same elements, with
these differences:

- `ctx.selection` is what the Properties show (the object, the blueprint, or
  each object edited together). `ctx.open` is the first, with `together` when
  there are several. This also holds in the Right Dock's Properties panel,
  where `ctx.open` is otherwise the area.
- Moonglow runs the handler when the page is shown, when it shows other
  objects, on its Refresh, after the plugin's jobs, and after each module
  change (as `refresh = "edits"` does).
- A field's or button's command runs on what the page shows, with the same
  `ctx.open` and the fields' values in `ctx.values`. Each command is one Undo
  step, and the window's Cancel does not take it back.
- If the handler fails or exceeds its 250 milliseconds, the page shows the
  error instead of the elements. Other pages work as before.
- Plugins › Panels does not show it, and it has no tab of its own.

The page's name on the rail is the panel's `title`. If another page of the
form (Moonglow's or another plugin's) has that name, Moonglow adds the
plugin's name in parentheses. A plugin's tests check a page as they check a
panel, with `select` giving what the Properties show.

## Layers

A layer adds models to an area's view (since API 0.12), showing what a script
would put there in the game, where you build the area. The example
`tile-magic` draws other tiles over an area. Each tile is on an invisible
placeable whose variables say which tile it is. Its manifest has

```ini
[layer]
id = "tiles"
title = "Tile Magic"
hint = "The tiles on the tile_magic placeables, 250 at most: no lights, animation, particles or grass"
refresh = "edits"
```

Its code returns one entry for each placeable:

```lua
mg.layer("tiles", function(ctx, area)
    local git = area .. ".git"
    local shown = {}
    for i, object in ctx.module:gff(git)["Placeable List"] or {} do
        if object.Tag == TAG then
            local vars = variables(object)
            if vars.tm_model then
                table.insert(shown, {
                    model = vars.tm_model,
                    on = { resource = git, path = `/Placeable List[{i - 1}]` },
                    scale = vars.tm_scale or 1,
                    offset = { vars.tm_x or 0, vars.tm_y or 0, vars.tm_z or 0 },
                })
            end
        end
    end
    return shown
end)
```

- Moonglow draws the models while the plugin is enabled. A bar over the view
  counts them and has a **Show** that hides them in that view.
- A layer only reads and runs beside the window, like a panel. It has 250
  milliseconds and runs once edits have stopped.
- Nothing of the layer is in the area. It is not saved, undone, picked,
  checked, walked on, or on the minimap.
- The view draws only the meshes of the models, with no lights, animation,
  particles, or grass. Moonglow does not promise how the game lights them.
- Past 250 entries (and past 500 models or 250,000 triangles in all the
  area's layers), Moonglow leaves the rest out of the view. The bar and log
  name the limit and count. The game's script still puts every tile there.

[The reference](17-plugin-api.md#layers) says what an entry may be, and why
the limits are what they are.

What the game shows comes from what the plugin's commands write. **Add Tile
Magic…**, in the tile menu, asks for a tileset, a tile, a scale, and a height.
It puts a carrier in the middle of each selected tile. The carrier is the
game's `plc_invisobj`, tagged `tile_magic`, with the variables `tm_model`,
`tm_row`, `tm_scale`, `tm_x`, `tm_y`, and `tm_z`. The plugin's panel changes
the selected carriers. `tm_row` is the lowest row of `visualeffects.2da` that
has the tile's model on a medium object's root for as long as the effect
lasts. If a tile has no such row, Moonglow draws it in the view, and the log
says that the game needs a hak row for it. The plugin makes no such row.

**Write Tile Magic's Spawn Script** writes `tm_spawn`, for the area's
**OnEnter**. On the first entry, the script puts each carrier's effect on that
carrier. The plugin never sets an area's OnEnter. If an area with carriers has
another script there, the command says so and writes nothing. It overwrites no
`tm_spawn` of yours. **Copy Tile Magic's Spawn Script** puts the script on the
clipboard (`ctx.ui:copy`). In the headless server, the effects are there after
the first entry. Two things are untested. One is how a client draws a tile as
an effect. The other is whether the tile is there after a save or for a player
who joins later.

## Material previews

A module script might change a creature's shape when it spawns. Moonglow does
not run it. A Luau plugin can repeat the calculation for the view without
saving the result in the creature's `ShaderParams`.

Try the [shape-preview example](https://github.com/jadzziaa/moonglow-toolset/tree/develop/docs/plugins/examples/shape-preview).
In `plugin.cfg`, it names API `"0.18"` and declares one provider.

```ini
[preview]
id = "shape"
kinds = "creature"
```

It reads an integer variable `shape_row` from the creature. For a small test,
give it the value `1` and put this `shapeprofiles.2da` in the module's
resource order.

```text
2DA V2.0

  Width Height
0 1     1
1 1.1   0.9
```

The script registers `mg.preview("shape", function(ctx, target) ... end)`. It
reads `target.fields.VarTable`, looks up the row with
`ctx.game:table("shapeprofiles")`, and returns two values. For row 1 with the
default material, the result is equivalent to this:

```lua
return {
    { material = "body_mtr", name = "shapeA", float = {1.1, 1, 0.9, 0} },
    { all = true, name = "shapeIndex", int = 1 },
}
```

1. Set **Material** to your creature's MTR name without its extension.
2. Use a shader that reads those parameters, or change the script's names to
   ones that your shader uses.
3. Turn **Shaders** on.
4. Compare a blueprint with two placed copies that have different
   `shape_row` values.

The plugin reads each copy's own fields. Removing the variable makes the
handler return `{}`, which withdraws its values.

A plugin can have commands too. Keep calls that need command access inside the
command handler. During a preview, even the entry script and its imports have
only the registration functions and `mg.api`. The
[reference](17-plugin-api.md#material-previews) covers the read-only context,
how providers combine, and the limits.

## Checks

A check returns its findings, each naming a resource:

```lua
mg.check("tag-case", function(ctx)
    local findings = {}
    for _, name in ctx.module:resources("utc") do
        local tag = ctx.module:gff(name).Tag
        if tag ~= string.upper(tag) then
            table.insert(findings, {
                resource = name,
                at = "Tag",
                message = `tag "{tag}" is not upper case`,
            })
        end
    end
    return findings
end)
```

`at` says where in the resource the finding is (a field, a row). `severity`
(`"warning"` or `"error"`) overrides the manifest's severity. A check that
finds nothing returns an empty list.

If a check and a command need the same rule (the check finds, and the command
fixes), put it in a function that both call. The `tag-conventions` example
does that.

### A fix for a finding

A finding may carry a **fix** (since API 0.4), edits that put it right.
Moonglow offers it as a button beside the finding, in Problems and in the log
(where Verify Module writes it), and makes the edits only when the user clicks.
`ctx.fix(label)` makes a fix, and `label` is the button's text. A fix has the
methods of `ctx.edit` (`set`, `remove`, `insert`, `remove_item`, `write`…),
which record edits without making them. The `tag-conventions` example gives
each finding the fix for its own tag:

```lua
mg.check("tag-case", function(ctx)
    local findings = {}
    for _, name in ctx.module:resources("utc") do
        local tag = ctx.module:gff(name).Tag
        if tag ~= rules.wanted(tag) then
            local fix = ctx.fix("Upper-case this tag")
            fix:set(name, "Tag", rules.wanted(tag))
            table.insert(findings, {
                resource = name,
                at = "Tag",
                message = `tag "{tag}" is not upper case`,
                fix = fix,
            })
        end
    end
    return findings
end)
```

- A fix starts from the module as the check reads it, and the check goes on
  reading it that way. Neither the check nor other fixes see what one fix
  records. Within a fix, an edit sees the edits before it (insert an item,
  then set a field of it).
- A fix with no edits is no fix, and the finding has no button.
- Moonglow makes a fix as one Undo step, named by its label, only while what
  it changes is as Verify found it. After other changes to those resources,
  Moonglow tells the user to verify again. Fixes of one Verify that only set
  fields can be made one after another in one resource.
- Label the fix by what it does to this finding ("Retag this store", "Set
  tdod_lit").
- A fix that needs a choice asks (since API 0.5).
  `ctx.fix("Retag…", { command = "retag" })` is a button that runs the
  plugin's command `retag` on the finding's resource. For an object placed in
  an area, give `on = s`, an entry shaped like a selection entry. The command
  asks with its form, and the fix records no edits.
- Undo of a fix offers its button again. **Fix All**, beside a check's first
  fix, makes all of them as one Undo step.
- On the command line, `mg verify --fix CHECK` makes a check's fixes, and
  `--dry-run` says what it would make. `mg verify --json` gives each finding's
  fix as an edit file ([Command-line tools](11-command-line.md)). A fix that
  asks is not made there, because nobody can be asked. Run its command with
  `mg plugin run`.

## Programs

Since API 0.17, a plugin's code can be its own program, in Python, Nim, a
shell script, or any language that uses standard input and output. It brings
its own libraries and debugger. It has a script plugin's commands, checks,
events, and settings, and calls the same API.

**Choose a program only when you need one.** A script is sandboxed. A program
has the user's rights. It can read, change, and delete the user's files, use
the network, and start other programs, so Moonglow asks the user about each
program in its own question. A plugin that names an interpreter needs it on
the user's machine, and inside the sandbox in the Flatpak. A program cannot
make an exporter, importer, wizard, panel, or layer. If a script can do the
work, write a script.

### The manifest of a program

`runtime = "external"` and `program` replace `entry`. The example
`program-tags` runs the same check as `tag-conventions` in Python.

```ini
; Example of a separate program. It runs with your permissions.
[plugin]
id = "example.program-tags"
name = "Creature tags in Python"
version = "1.0.0"
api = "0.17"
license = "GPL-3.0-or-later"
description = "Use Python 3 to check creature tags and offer a fix for each. The command changes all the tags in one Undo step."
author = "Moonglow Toolset"
runtime = "external"
program = "tags.py"
interpreter = "python3"

[command]
id = "fix-tags"
title = "Fix Creature Tags with Python"

[check]
id = "tag-case"
title = "Creature tags are upper case"
```

The rules are strict, because Moonglow runs what these name.

- `program` is a path in the plugin's folder with `/`, at most 200
  characters. Each part has only ASCII letters, digits, `.`, `_`, and `-`. A
  part does not start with `.` or `-`, does not end with `.`, is not `tests`,
  and is not a Windows device name (`con`, `nul`, `com1`). Without an
  `interpreter`, the file is not a `.bat` or `.cmd`.
- `interpreter` is a bare name of at most 64 characters (`python3`, `node`).
  It has no path or arguments, and it is not a command interpreter (`cmd`,
  `command`, a batch file). Moonglow looks for it in the absolute-path
  directories of `PATH`, never in the plugin's folder or project. On Windows
  it adds `.exe`. It runs the interpreter with the program's file as the one
  argument. Windows installations of Python often provide only `python.exe`,
  so use `interpreter = "python"` there. A plugin that names `python3` needs a
  working `python3.exe` on the Windows `PATH`. Moonglow asks permission for
  the interpreter that it finds.
- With no `interpreter`, the file is an executable. A file that starts with
  `#!` is refused, and the error asks for an interpreter. On Windows the file
  must be an `.exe`.

### What Moonglow starts

Moonglow starts a new process for each job. First it writes the plugin's files
into a new folder of its own, runs the program there, and removes the folder
when the job ends. The folder is the working directory. It holds only the
files that the user's answer covers, which are the plugin's files without
hidden files, links, and the top-level `tests` folder. The program must not
expect any of those left out.

- The process reads requests on standard input and writes messages to standard
  output. Anything else on standard output, even a stray `print`, fails the
  job.
- Each line of standard error is a warning in the log (up to 256 KiB per job).
- Moonglow removes `APPIMAGE`, `APPDIR`, `ARGV0`, and `OWD` from the
  environment.

### The protocol

The program exchanges JSON-RPC 2.0 messages with Moonglow, each with a
`Content-Length` header as in the Language Server Protocol. The
[reference](17-plugin-api.md#programs) describes the fields and limits for
each step.

1. Moonglow sends `run` with `id` 1. Its `params` has `api`, `kind`
   (`"command"`, `"check"`, or `"event"`), `id` (of the command, check, or
   event), `plugin`, `settings`, `values`, `selection`, `open`, and `event`.
2. The program calls the API. A call is a request with its own `id`, the
   `method` as the reference names it (`"ctx.module:gff"`, `"ctx.edit:set"`),
   and `params`, an array. Moonglow runs it like a script's call and replies
   with `result` or `error`. The program sends one call, waits for the reply,
   and then sends the next.
3. The program answers `run` with what a handler returns. A command returns
   nothing, text, or `{ "label": "…" }`. A check returns its findings, each
   with the fix that `ctx.fix` made. Then the program sends nothing and exits
   with status 0. Moonglow closes its input at the answer, so a program that
   reads to the end ends.

The complete example handles a check and a command. It finds creature tags that
need upper case. The check offers a fix for each, and the command edits them.

```python
"""A Moonglow program plugin. Use stdout only for replies and API calls."""
import json
import sys


def read():
    stream = sys.stdin.buffer
    length = None
    for header in stream:
        if not header.strip():
            break
        name, _, value = header.partition(b":")
        if name.lower() == b"content-length":
            length = int(value)
    if length is None or not 0 < length <= 32 * 1024 * 1024:
        raise ValueError("expected a Moonglow request or response")
    return json.loads(stream.read(length))


def send(message):
    body = json.dumps({"jsonrpc": "2.0", **message}, allow_nan=False).encode()
    sys.stdout.buffer.write(b"Content-Length: %d\r\n\r\n" % len(body) + body)
    sys.stdout.buffer.flush()


def call(method, *params):
    # Only one call is outstanding at a time.
    send({"method": method, "id": "call", "params": params})
    reply = read()
    if "error" in reply:
        raise ValueError(reply["error"]["message"])
    return reply["result"]


def run(job):
    findings = []
    changed = 0
    for name in call("ctx.module:resources", "utc"):
        tag = call("ctx.module:gff", name).get("Tag", "")
        if tag == tag.upper():
            continue
        if job["kind"] == "command":
            call("ctx.edit:set", name, "Tag", tag.upper())
            changed += 1
        else:
            fix = call("ctx.fix", "Upper-case this tag")
            call("fix:set", fix, name, "Tag", tag.upper())
            findings.append({
                "resource": name,
                "at": "Tag",
                "message": 'tag "%s" is not upper case' % tag,
                "fix": fix,
            })
    if job["kind"] == "check":
        return findings
    call("ctx.log:info", "%d creature tags changed" % changed)
    return {"label": "Upper-case creature tags"}


if __name__ == "__main__":
    request = read()
    result = run(request["params"])
    send({"id": request["id"], "result": result})
```

Four things matter in any language.

- **Calls and replies go one at a time.** There is no batch or notification,
  and no call goes out while another waits.
- **A reply can be an error.** The API raises an error where a script's would,
  and the program gets it as an `error` that it may handle. So does an unknown
  method.
- **Values have a JSON form.** Text that is not UTF-8 goes as
  `{ "$bytes": "…" }` (base64). An object with methods comes with a `$ref`
  handle, which the program passes back as a method's first argument
  (`"fix:set"`). A struct that `gff` read comes with `$struct`, and the program
  passes it back whole to keep its path. A 64-bit number beyond 2⁵³ − 1 goes
  as text. A function cannot go at all, so `area:batch` takes a list of
  strokes. The [reference](17-plugin-api.md#programs) has the table.
- **Events are lazy and come once.** A program for `resource-saving`,
  `resource-saved`, or `resource-created` runs once for every resource of the
  save. `event` is the first, with `count` and `index`, and
  `ctx.event:next` gets each next one. `old`, `new`, and `changed` come from
  `ctx.event.old`, `ctx.event.new`, and `ctx.event.changed` when needed. Read
  every resource unless you refuse the save. Returning early without a refusal
  fails the job.

### What a program cannot do

A program cannot register a handler or use `require`. It has no panel, layer,
exporter, importer, or wizard, and it cannot call a method with a function
argument. Its job works on a private copy of the module like a script's, so its
edits are data that Moonglow applies as one Undo step, all or none. What it
does by itself (files, network, other programs) is not an edit, and Undo does
not take it back.

Answer `run` once, send nothing more, and exit with status 0 within 10
seconds. If the job fails, Moonglow discards the proposed edits and fixes. A
refusal already given still stops the save. When available, the error includes
the last line of standard error.

In the window, a user can cancel a command or check. A program started by `mg`
has 120 seconds. Handlers during a save or paste have 5 seconds by default.
Moonglow counts from when it starts the program. See
[Limits of a program](17-plugin-api.md#limits-of-a-program).

### Trying a program

- **`mg plugin check DIR`** reads the manifest and test files. It never starts
  the program.
- **`mg plugin list DIR`** says that the plugin is a program, the interpreter
  it found, and the digest of its files.
- **`mg plugin test DIR --allow-external ID=sha256:DIGEST`** runs the tests,
  which start the program. The pin allows that plugin, as it is now, for that
  run only. Every file edit changes the digest, so read it again with
  `mg plugin list`. Without a pin, Moonglow refuses to run the tests and says
  so. `mg plugin run` takes the same option.
- **Run Tests** on the Plugins tab is dimmed until the user allows the
  program.

The tests are `tests/*.toml`, as for a script. `tests/` is not part of the
files that a user allows.

## More than one file

`require("rules")` runs `rules.luau` from the plugin's folder once and returns
what it returns. `require("lib/names")` reads from a subfolder. Nothing outside
the plugin's folder can be required, except `"@moonglow"`, the API.

```lua
-- rules.luau
local rules = {}
function rules.wanted(tag: string): string
    return string.upper(tag)
end
return rules
```

## Trying and testing

- **The console** (on the Plugins tab) runs a few lines on the open module,
  with `mg` and `ctx`. It is the quickest way to try a call.
- **Reload** on the Plugins tab reads the manifest again. Moonglow reads the
  code again on each command run, so after changing only `main.luau`, just run
  the command.
- **An error** names the script and line in the log. Nothing changed.
- **`mg plugin check DIR`** checks a plugin without a module. The manifest must
  read, the code must load, and each must register what the other declares. It
  is a good first step in a plugin's tests. It also takes an archive
  (`mg plugin check hello.zip`), which it checks as the installer would, with
  its code as it is in the archive. Do that before you send one to anybody. The
  code has 5 seconds to load, or the check fails and says that it ran out of
  time.
- **`mg plugin run MODULE DIR COMMAND --dry-run`** prints the command's edits
  as an edit file ([Command-line tools](11-command-line.md)) and changes
  nothing. Run it on a copy of a module and compare the result with what you
  expect.
- **`mg plugin test DIR`** runs the plugin's own tests (below). For a program,
  see [Programs](#programs).
- While you work on a plugin in the plugins folder, Install from File leaves
  its folder alone, because it only replaces what it installed.

Try a new plugin on a copy of your module first.

### A plugin's own tests

Since plugin API 0.4, a plugin's tests are `tests/*.toml` files in its folder.
Each names a **fixture**, a small module made for the tests, and lists what to
run on it and what must result. `mg plugin test DIR` runs them all and writes:

- one line per test (`ok`, or `FAIL` and what was wrong)
- a summary
- an exit status that fails if a test fails (or if there are no tests), so a
  build pipeline can run it

If DIR is a folder of plugins, each plugin's tests run, with lines under the
plugin's id (since Moonglow 3.3.0). `mg plugin check` reads the test files
without running them. It reports a file that does not read, a test of a check,
command, or event that the manifest lacks, and a missing fixture. **Run
Tests**, beside a plugin with tests on the Plugins tab (Plugins › Manage
Plugins), runs them, and the log gives each result. The `tag-conventions`
example has `tests/tags.toml`:

```toml
module = "module"

[[test]]
name = "a lower-case tag is found, with its fix"
check = "tag-case"
[[test.finding]]
resource = "guard.utc"
at = "Tag"
message = 'tag "gate_guard" is not upper case'
severity = "warning"
fix = "Upper-case this tag"

[[test]]
name = "the fix upper-cases that tag, and the check finds no more"
check = "tag-case"
fix = "Upper-case this tag"
edits = 1
left = 0
[[test.field]]
resource = "guard.utc"
field = "Tag"
value = "GATE_GUARD"

[[test]]
name = "the command upper-cases every tag, in one step"
command = "fix-tags"
log = ["1 creature tags changed"]
resources = ["guard.utc"]
[[test.field]]
resource = "guard.utc"
field = "Tag"
value = "GATE_GUARD"
[[test.field]]
resource = "captain.utc"
field = "Tag"
value = "CAPTAIN"
```

```text
$ mg plugin test docs/plugins/examples/tag-conventions
ok	builtin.toml › Moonglow's tag-unique finds the gate's post twice
ok	builtin.toml › its fix retags the second post
ok	tags.toml › a lower-case tag is found, with its fix
ok	tags.toml › the fix upper-cases that tag, and the check finds no more
ok	tags.toml › the command upper-cases every tag, in one step
example.tag-conventions: 5 tests, 5 passed, 0 failed
```

(`builtin.toml` runs one of Moonglow's own checks, below.)

An event's test names what happened. The `house-rules` tests are in
`tests/events.toml`. They test its save handler against the module as it was
(`was`, a second fixture whose cellar had another tag), and its paste handler
against the pasted object:

```toml
[[test]]
name = "a save that changes an area's tag is refused, with a fix that puts it back"
event = "area-tags"
was = "was"
refused = ["cellar.are: its tag was OLD_CELLAR, now CELLAR"]
warned = []

[[test]]
name = "a pasted waypoint gets a tag of its own, with the paste"
event = "pasted-waypoints"
select = ["tavern.git/WaypointList[1]"]
by = "paste"
log = ["1 pasted waypoints have tags of their own"]
edits = 1
[[test.field]]
resource = "tavern.git"
field = "/WaypointList[1]/Tag"
value = "WP_DOOR_2"
```

`module` is the fixture, relative to the test file's folder. It can be a module
folder, a `.mod`, or a nasher project. The example's is a nasher project
(`tests/module/`, with resources as JSON in `src/`), which reads well in a
review. `mg init` makes one from a module. A test may name its own `module`,
and `mg plugin test DIR --module FIXTURE` runs every test on another fixture.
Moonglow never writes a fixture, and each test starts from it as it is on disk.

**The game's data that a test reads** (`ctx.game`) is built in layers:

1. the game, where `mg` finds one (as `mg plugin run` does)
2. over it, the fixture's haks and the fixture
3. over those, the test's **own game folder**, if it has one. This is the
   files of a `game/` folder beside the test file (2DAs, blueprints, scripts,
   since Moonglow 2.2.0).

Moonglow reads the game folder like the game's development folder, over the
game, haks, and module. Thus a test gets the same `parts_chest.2da` on every
machine, and a test that reads only what is there runs with no game, such as in
a build pipeline. `game = "folder"` in the file (or one test) names another
folder, relative to the test file's folder.

The game folder may also bring talk tables and the fixture's haks (since
Moonglow 2.13.0):

- A `dialog.tlk` replaces the game's, for `ctx.game:string` and the checks that
  count its strings.
- A talk table named by the fixture's `Mod_CustomTlk` is the fixture's custom
  talk table, read instead of one in your `tlk/` folder. Moonglow also finds a
  nasher project's own custom talk table in `src/`.
- A hak that the fixture lists, in the folder's `hak/`, is read instead of the
  one in your hak folder.

With no game, a listed hak that the folder lacks is reported in a note of a
test of Moonglow's checks. A plugin's own reads say what they did not have, as
below.

```text
tests/
  checks.toml      module = "module"
  game/            parts_chest.2da, skills.2da: what the checks read of the game
    dialog.tlk     the game's strings, mine.tlk the fixture's
    hak/           mine_2da.hak: the fixture's haks
  module/          the fixture
```

A test may also name a game with `root = "~/games/nwn-ee"`, the game folder as
`mg --root` takes it. The path is absolute, relative to the test file's folder,
or from your home with `~/`. Give it for the whole file or one test. Moonglow
then reads that game instead of the one that `mg` finds. If the root is not a
game, the test fails and says how to name no game.

- **`root = false`** reads no game (since Moonglow 2.3.0). The game data is the
  test's game folder and fixture alone, on every machine, like `mg --root` of
  an empty folder.
- `root = true` is the game that `mg` finds, as without `root`. Use it for a
  test in a file that says `root = false`, so that it reads the game.

A test that fails after reading something that its game data lacks says which
resource and where to put it, as in
`the game's data has no parts_chest.2da, which it read (there is no game install, nor the test's game folder, game): put it in game, or name a game with root = "…"`.
A test can also pass, if the plugin read in a `pcall` and did without. Since
Moonglow 2.3.0, a note then tells the author, and the test stays passed. The
note is under the test's line (`note`), in the JSON (`notes`, and `noted`, the
number of tests with a note), and in the summary (`5 passed (1 with notes)`):

```text
ok	checks.toml › armor: the good module has none
note	checks.toml › armor: the good module has none: it passed without parts_chest.2da, which it read and the game's data has not (the test reads no game, root = false, nor the test's game folder, game): to test it with it, put it in game, or name a game with root = "…"
```

A plugin can list the game's resources (`ctx.game:resources()`) with no game.
Moonglow then says that the list is only the fixture's and game folder's
resources. With no game folder either, it is the fixture's alone.

**Moonglow's own checks** (Verify's, such as `tag-unique`, `var-runtime`, and
others that `mg verify --json` names, since Moonglow 2.3.0) run on a fixture
with `builtin = "id"` in place of `check`. Thus a project's rules are tested
beside the plugin's.

- Run several with a list, `builtin = ["var-runtime", "tag-unique"]`, or all
  with `builtin = "all"` (since Moonglow 2.13.0). Their findings are held
  together in Verify's order (errors first).
- A fixture can be a project, with `moonglow.toml` and `variables.toml` beside
  its `nasher.cfg` or in a module folder. Moonglow then checks it by its project
  file, as Verify does. A part of the project file that is not understood is a
  note on each such test.
- Findings, fixes (Verify's, such as the Retag of `tag-unique`), and `left` are
  held as for a plugin's check.
- A builtin check has no `select`, `open`, `answers`, `yes`, `files`,
  `settings`, `log`, or `error`.

This is `tests/builtin.toml` of `tag-conventions`. Its fixture is a project
whose `moonglow.toml` wants unique gate tags (`[tags] unique = ["GATE_*"]`):

```toml
module = "project"
root = false

[[test]]
name = "Moonglow's tag-unique finds the gate's post twice"
builtin = "tag-unique"
[[test.finding]]
resource = "gate.git"
at = "waypoint 0 in gate, waypoint 1 in gate"
severity = "warning"
fix = "Retag the other as GATE_POST_2"

[[test]]
name = "its fix retags the second post"
builtin = "tag-unique"
fix = "Retag the other as GATE_POST_2"
left = 0
[[test.field]]
resource = "gate.git"
field = "/WaypointList[1]/Tag"
value = "GATE_POST_2"
```

`builtin` is its own key, not a `check` that falls back on Moonglow's checks.
Thus a test says which check it runs, whatever checks the plugin declares now
or later.

Some checks count talk-table strings (`2da-strref`, `custom-tlk`,
`2da-described`), using the test's talk tables (the game's or the game
folder's). With none (no game, no `dialog.tlk` there), they say nothing about
strings that they cannot count. They also say nothing about a custom talk table
that the test's data lacks, because the game may well find it in your `tlk/`
folder. Moonglow tells the test so:

- in a note, for a test that runs these among more (`"all"`)
- as a problem, for a test that names `2da-strref`, or names `custom-tlk` when
  its table is missing, because it cannot test what it is for

A test (`[[test]]`) has a `name` and runs one thing:

| Key | |
| --- | --- |
| `check`, `command` or `event` | The id of what the test runs, as the manifest declares it. |
| `layer`, `area` | A layer's id and the resref of the area that it runs for (since API 0.12). |
| `export`, `import`, `wizard` or `panel` | The id of an exporter, importer, wizard, or panel (since API 0.6). An import reads the first of `files`. A wizard's pages are answered from `answers` by field id, one after another. If a page's check objects, the test fails with what it said, for `error`. |
| `to` | For an export. The name of the file or folder that it writes to (`out.name`), from the test file's folder. Nothing is written. |
| `builtin` | One of Moonglow's checks by id (`tag-unique`), instead of the plugin's check (since Moonglow 2.3.0). It can also be a list or `"all"` (since Moonglow 2.13.0). |
| `select`, `open` | What a command runs on, and what is open (`ctx.selection`, `ctx.open`), named as for `mg plugin run --select` (`guard.utc`, `tavern.are`, `tavern.git/Placeable List[0]`). For objects placed or pasted, `select` gives them (`ctx.event.objects`). |
| `answers` | A form's values by field id (`answers = { sell = 200 }`). Other fields take their defaults. |
| `values` | For a command, its `ctx.values`, as its panel's fields would give them (`values = { tint = "#ff8000" }`, since API 0.9). |
| `yes` | The answer to `ctx.ui:confirm` and to the questions about writing into a hak, a folder, or the claims table. The default is no, and a job that writes is refused. |
| `files` | The files and folders that the plugin gets when it asks, in order, from the test file's folder. |
| `changed` | An event's resources, those that a saved module changed, a save writes, or were made (`resource-created` needs them). The default is all the fixture's resources (for a save with `was`, those that differ). |
| `was` | For a resource saving or saved, the module as it was, a fixture from the test file's folder. Its resources are the old ones (`ctx.event.old`), and the save writes those that differ. The default is each resource as it is. |
| `by` | What made the objects or resources (`ctx.event.by`). |
| `settings` | The run's plugin settings (`settings = { code = "ab" }`), over the fixture's project files and the defaults. |
| `game`, `root` | The test's game folder and game, like the file's `game` and `root` above, for this test only (since Moonglow 2.2.0, and `root = false` and `true` since 2.3.0). |

The test also says what must result. All of these keys are optional:

| Key | |
| --- | --- |
| `[[test.finding]]` | All the check's findings, in order. Each has `resource` and, as you want, `message` (the whole message), `at`, `severity`, and `fix` (its fix's label, `""` for none). |
| `findings` | The number of findings, where their list is not given. |
| `fix` | Make the fixes with this label (like Verify's buttons), then hold the module to the keys below. |
| `left` | The number of findings after the fixes. The check runs on the fixed module, and the game's data has the fixes too (since Moonglow 2.13.0), so a fixed module 2DA is read through `ctx.game` and by Moonglow's checks. |
| `[[test.field]]` | A field after the edits, with `resource`, `field` (its path, as `ctx.edit` takes it), and `value` (text, a number, or a localized string's English text), or `absent = true`. `field` may be a list item (`Equip_ItemList[2]`, `/VarTable[0]`, since Moonglow 2.2.0), which must exist, or not with `absent = true`. An item has no `value`. |
| `edits`, `resources` | The number of edits, and the resources that they change. |
| `haks` | What the job puts into haks, every resource, in any order, by hak (since Moonglow 3.3.0), such as `haks = { tiles = ["tiles.set", "grass.tga"] }`. Nothing is written. |
| `written` | Every file that the job writes into user-chosen folders (`folder:write`, or an export's `out:write`), by name, in any order (since 3.3.0). Nothing is written. |
| `content` | For an export, what its files contain, by name. Each text is part of the file (`content = { "creatures.csv" = ["guard,gate_guard"] }`, since API 0.6). |
| `shows` | For a panel, texts that it shows, each part of one of its texts. A value's text is like `Areas: 1`, and button and list item texts count (since API 0.6). A field's text is its label and given value, `Tint: #2a4d8f` (since API 0.9). For a layer, each text is part of an entry (`model plc_a01 at 15 25 0 turn 90 scale 1`, `vfx 347 on /Placeable List[1] turn 0 scale 1`) or of what it left out (`left out: entry 3: …`, since API 0.12). |
| `log` | Lines that the log must have, each part of one line. |
| `error` | The job fails, and says this (part of its message). |
| `set` | The settings that the command or event sets (`ctx.settings:set`), with their final values, such as `set = { code = "cd" }`. |
| `warned`, `refused` | All of a `resource-saving` handler's warnings and refusals, in order. Each is part of one message, as `name.ext: text` (`"cellar.are: its tag was OLD_CELLAR"`). `[]` means none. |

With no game and no game folder, a test's `ctx.game` is the fixture alone, as
Moonglow's `ctx.game` is the game with the module over it. Thus a pipeline
with no game runs the tests of a plugin that reads only the module (through
`ctx.module` or `ctx.game`), and the tests that bring what they read of the
game. Tests simulate writes to haks and folders. Use `haks` and `written` to
check what a plugin would write. `mg plugin pack` leaves `tests` out of the
archive, because tests and fixtures are the author's.

## Types in your editor

Luau can check types, and an editor with the
[Luau language server](https://github.com/JohnnyMorganz/luau-lsp) completes
`ctx.` and flags a misspelled call. Moonglow's source has the API types in
[`docs/plugins/types/moonglow.luau`](https://github.com/jadzziaa/moonglow-toolset/tree/develop/docs/plugins/types).

1. Put `moonglow.luau` in a folder named `types`.
2. Beside `types`, make a file `.luaurc` with the alias below.
3. Put your plugin in this folder or a subfolder.

```json
{ "aliases": { "moonglow": "./types/moonglow" } }
```

Moonglow never reads that file. It only tells the editor what
`require("@moonglow")` gives. A handler's `ctx` then has a type:

```lua
local mg = require("@moonglow")

mg.command("count", function(ctx: mg.Context)
    ctx.log:info("Count the resources")
end)
```

## Versions

The manifest's `api` names the plugin API that the plugin was written for.
While the API is at 0.x, a new version may change it. Moonglow accepts its
current API version and earlier supported ones, and reports an error if the
manifest needs a newer one.
[`docs/plugins/CHANGES.md`](https://github.com/jadzziaa/moonglow-toolset/tree/develop/docs/plugins)
lists the API changes and what a plugin has to change. `mg.api` is the running
Moonglow's API version.

## Sharing

Share a plugin as an archive of its folder:

```text
mg plugin pack hello
```

This writes `example.hello-0.1.0.zip` (id and version). `-o FILE` gives
another name. The command checks the plugin first, like `mg plugin check`, and
leaves out hidden files (`.git`, `.luaurc`). The recipient installs it with
**Plugins › Install Plugin from File**.

A zip made another way installs too, if it has what the installer looks for:

- `plugin.cfg` at the top of the archive or in the one folder at its top. You
  get this when you zip the folder, or download a repository with the plugin
  at its top.
- Several plugins in one archive (since Moonglow 3.3.0), each with its own id.
  Each is in a folder at the top (`tags/plugin.cfg`, `names/plugin.cfg`), or in
  folders of the one top folder (a repository download of `plugins/tags` and
  `plugins/names`). The installer puts each in its own folder, and one faulty
  plugin makes it refuse the archive. It allows at most 50 plugins and 64 MB
  unpacked in all.
- At most 500 files and 16 MB unpacked per plugin. A plugin is scripts and a
  little data.
- File names that every system allows. No `:`, `*`, `?`, `"`, `<`, `>`, or
  `|`. No name ends in a dot or space or is a Windows device name (`aux.luau`).
  No two names differ only in case.
- No links and nothing encrypted. Files use deflate compression or none.

The installer names the folder by the plugin's `id`, so keep `id` the same in
every version for a new one to replace the old, and raise `version`. Say in the
plugin's notes which Moonglow it needs. Choose a license that lets others use
it.

A program plugin goes in the same kind of archive. Installing it runs nothing,
and it stays off. Moonglow asks the user about that program alone, and asks
again when its files, version, interpreter, or location change, so a new
version asks again. Say in the notes which interpreter it needs. The archive
holds none.

### With a project

A team's plugin can instead come with the project. Put its folder in the
project's `plugins/` folder, committed with the rest. That folder is beside
`nasher.cfg`, or is the one that `moonglow.toml` names,
`[plugins] folder = "tools/plugins"`. Every builder who checks out the project
has the plugin, in step with the module, with nothing to install.

- Moonglow asks each builder before the plugin runs, the first time and again
  whenever its files change. A program plugin gets its own question after the
  one for the project's scripts
  ([Plugins](15-plugins.md#external-programs)).
- Moonglow keeps the answer in its own folder, never in the project
  ([Plugins](15-plugins.md#a-projects-own-plugins)), so a checkout cannot come
  with a plugin already allowed.
- The plugin's `tests/` stay with it, and changes to them ask nobody again.

In a build pipeline, nobody is asked. `mg verify PROJECT --allow-project-plugins`
runs the checks of every script plugin of the project and never a program. The
pipeline's builder allows a project's program once with
`mg plugin allow PROJECT ID --external`. `mg plugin test plugins/NAME` runs a
plugin's tests. Keep its `id` the same, and give the version that you want
builders to see when Moonglow asks them.
