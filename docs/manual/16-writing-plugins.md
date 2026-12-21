---
type: Manual Page
title: Writing plugins
description: Writing plugins - a first plugin, how a plugin runs (events too, a resource's own around a save and the after-create hook), the manifest, reading and editing the module, commands on what is selected, the game's data, talking to the user, settings (ctx.settings, their scopes and where each is kept), files and haks outside the module, areas and terrain, exporters and importers, wizards, panels (and panels as pages of Properties), checks and the fixes of their findings, several files, trying and testing (a plugin's own tests, mg plugin test), editor types, versions, sharing, and a project's own plugins, and writing an external program. Covers both Luau and a separate program written in Python.
tags: [manual, plugins, luau]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-21T11:31:07Z }
---

# Writing plugins

A plugin is a folder with a manifest and scripts. The manifest is
`plugin.cfg`. It says who the plugin is and what it adds. The scripts are
in [Luau](https://luau.org). Luau is a small, fast variant of Lua with
optional types. This chapter builds one plugin and explains how plugins
work. The [Plugin API reference](17-plugin-api.md) lists everything that
a plugin can call. [Plugins](15-plugins.md) tells what plugins are to the
people who use them.

You need a text editor and Moonglow. You do not compile or build
anything.

Since API 0.17, a plugin's code can be a program of its own instead of
Luau. A program is not sandboxed, and the person who installs it is asked
before it runs. Most plugins stay scripts. [Programs](#programs), below,
tells when to choose a program and how to write one.

The plugin API is **experimental** (version 0.18). It may change in a
later release. The Versions section, below, says what that means for a
plugin.

## A first plugin

Open **Plugins › Manage Plugins**. This opens the **Plugins** tab. On
that tab, press **Open Folder**. In the plugins folder, make a folder
`hello`. Put two files in it. The first file is the manifest,
`plugin.cfg`:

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

The second file is the code, `main.luau`:

```lua
local mg = require("@moonglow")

mg.command("count", function(ctx)
    local creatures = ctx.module:resources("utc")
    ctx.log:info(`The module has {#creatures} creature blueprints`)
end)
```

Go back to the Plugins tab and press **Reload**. Check **Hello**. Open a
module, then choose **Plugins › Count Creatures**. The log tells you how
many creature blueprints there are. The log is the **Log** tab of the
Bottom Dock.

This is what happened. The manifest declared a command, so Moonglow
could list the command without running anything. When you chose the
command, Moonglow ran `main.luau`. That script registered a function for
the command's id with `mg.command`. Then Moonglow called that function
with `ctx`. `ctx` is the plugin's whole view of the world.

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

Press **Reload**, and run the command. You can run it from the Plugins
menu, from Quick Open, or with Ctrl+Alt+H. The command asks you first.
Then it shows its progress, and the log says what it changed.
**Edit › Undo Stamp creature comments** takes back all of the changes at
once.

This plugin is the `hello` example. Moonglow's tests run it and the other
examples
([examples](https://github.com/jadzziaa/moonglow-toolset/tree/develop/docs/plugins/examples)).
Thus the examples work with the Moonglow that they come with.

## How a plugin runs

**A fresh start for every job.** Each time a command or a check runs,
Moonglow starts a new Luau machine. It runs the plugin's `main.luau` from
the top, and it calls the one handler that it needs. Moonglow keeps
nothing from one run to the next. A global that one run sets is gone in
the next run. Thus `main.luau` should do little more than register
handlers.

**A private copy of the module.** The job works on a snapshot of the
module as it was when the job began. Moonglow applies an edit to that
copy at once, and records the edit. Thus the code reads back what it
wrote. An edit that cannot be made fails on the line that makes it.
Moonglow does not touch the module that you see while the job runs.

**Edits are data.** When a command's handler returns, Moonglow takes the
recorded edits. It applies them to the real module in the same way that
it applies a change from an editor: as one undoable step, all or none.
If the handler fails or is canceled, Moonglow discards the edits, and
nothing changes. A plugin has no other way to change anything.

**A sandbox.** This is for a script. A program is not sandboxed
([Programs](#programs)). The code of a script has [Luau's own libraries](https://luau.org/library)
and `ctx`. The libraries are `string`, `table`, `math`, `utf8`, `bit32`,
`buffer`, `vector`, and `coroutine`, and of `os`, only the clock and the
date. The code cannot open files of its own choice. It has no network,
and it cannot run other programs. The code cannot replace the libraries.
The user gives the plugin what it reaches outside the module. To read,
the user chooses a file or a folder for it. To write, the user allows it
to write to a hak or to that folder
([Outside the module](#outside-the-module)). `print` writes to the log.
A [material preview](#material-previews) has no `print` and a smaller budget.
An ordinary job may use 256 MB of memory. Moonglow holds up to 512 MB more for the
job: for its tables, pictures, edits, and files to write
([Limits](17-plugin-api.md#limits)).
**Cancel** stops the job between any two steps, even in a loop that
never ends. `pcall` does not catch that stop.

**Events.** A plugin may also act by itself. For this, the manifest has
an `[event]`, and the code registers a handler with
`mg.on(id, handler)`. Moonglow calls the handler in the same way as a
command's handler, with what happened as `ctx.event`
([the events](17-plugin-api.md#ctxevent), and what each event says).
There are two kinds of events.

*After something happened:* a module opened or saved (`module-opened`,
`module-saved`). Since API 0.4, there is also an event for each resource
that a save wrote (`resource-saved`). The handler runs as a job of its
own when Moonglow is free. `module-saved` gets `resources`: the names of
the resources that are not as they were at the last save (or as they
were when the module was opened). The edits of a `module-saved` handler
go in as one undoable step after the save. Thus the module then has
unsaved changes again, so an event that edits should have little to
say. `resource-saved` only reads. Such a handler may ask for a folder
(`ctx.ui:open_folder`) or for permission to write (to a hak or to a
folder). Then Moonglow asks the user once. It keeps the answer for that
plugin's events while the plugin's code stays as it is. An edit of the
plugin's files asks again, as a new version does. A form is asked every
time.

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
  (`resource-saving`);
- when objects are placed or pasted (`object-placed`, `object-pasted`);
- when a wizard, Add to Palette, Setup Store, or a copy makes a resource
  (`resource-created`).

These handlers run at once, and a save waits for them. They have 5
seconds, and there is nobody to ask. Before a save, a handler only
reads, as a check does. It reads each resource as it was
(`ctx.event.old`) and as it will be (`ctx.event.new`). It warns
(`ctx.event:warn`) or refuses (`ctx.event:refuse`), and it can give a
fix that it makes with `ctx.fix`. The user sees what the handler said
before anything is written. For a warning, the user gets Save Anyway or
Cancel. For a refusal, there is no save. The fix is a button. On what
was placed, pasted, or made, a handler may edit at once. Its edits go in
with the user's own action, after Moonglow's own work (the builder code
in a ResRef, the project's rules for a store). One Undo takes back the
paste and what the plugin did to it, together. A plugin edits only on
the user's word. A paste is the user's action, and what a plugin adds to
it is part of that action. A save is not an edit, so a plugin never
changes what is being saved ([why](17-plugin-api.md#ctxevent)).

The `house-rules` example has one of each. Before a save,
it holds each area that the save would write to the team's rules. Its
manifest says `on = "resource-saving"` and `types = "are"`:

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

Its other handlers give a pasted waypoint a tag of its own
(`on = "object-pasted"`, `for = "waypoint"`). They give a new area the
team's land (`on = "resource-created"`, `for = "area"`). Both are part of
what the user did. Events happen in the window. For a save, they also
happen with `mg
set` and `mg apply` (`--plugins`). `mg plugin run --event` runs the
handler of any event by hand.

**Checks only read.** A check gets the same `ctx`. If a check makes an
edit, the check fails. Nobody is there to answer a check's questions,
because the check runs among many checks during Verify Module. Thus
`ctx.ui:confirm` says no, and `ctx.ui:form` returns nothing.

## The manifest

`plugin.cfg` is written in the same way as `nasher.cfg`. It has sections
in brackets and `key = "value"` lines. A comment starts with `;` or `#`.
Moonglow reads the manifest without running the plugin, to list what the
plugin adds.

`[plugin]`, once:

| Key | |
| --- | --- |
| `id` | Needed. The plugin's name for programs. It is the same wherever the plugin is installed: `author.plugin-name`, in lower-case letters, digits, `.`, `-`, and `_`. Moonglow keeps the settings and the keys under it, so do not change it between versions. |
| `name` | Needed. The plugin's name for people. |
| `version` | Needed. The plugin's own version, as you number it. |
| `api` | Required. Use `"0.18"` for the current plugin API. A plugin that uses nothing added since an earlier API can give that earlier one (`"0.17"`, `"0.16"`, `"0.15"`, `"0.14"`, `"0.13"`, `"0.12"`, `"0.11"`, `"0.10"`, `"0.9"`, `"0.8"`, `"0.7"`, `"0.6"`, `"0.5"`, `"0.4"`, `"0.3"`, `"0.2"`, `"0.1"`). The plugin then runs in older versions of Moonglow too. |
| `license` | Needed. The plugin's license, as an [SPDX](https://spdx.org/licenses/) name. Moonglow is GPL-3.0, and a plugin runs inside it. Thus choose a license that is compatible with the GPL (`GPL-3.0-or-later`, `MIT`, `Apache-2.0`…). |
| `description` | One or two sentences on what the plugin does. The Plugins tab shows it. |
| `author` | Who wrote the plugin. Repeat the line for each author. |
| `entry` | The script that registers the handlers. If you do not give one, it is `main.luau`. It is a file of the plugin's folder. A program plugin gives `program` in its place, and `entry` is then an error. |
| `runtime` | Choose `"luau"` (the default) or `"external"` for a separate program. See [Programs](#programs). Requires API 0.17. |
| `program` | For `runtime = "external"`. Needed there. The file of the plugin's folder that Moonglow runs, as a path with `/` (`"tags.py"`, `"bin/tool"`). |
| `interpreter` | For `runtime = "external"`. What runs the file, as a bare name that Moonglow finds on the `PATH` (`"python3"`). Leave it out for a file that is an executable itself. |

`[command]`, once for each command:

| Key | |
| --- | --- |
| `id` | Needed. The id that the code registers the command under. |
| `title` | Needed. The command's name in the Plugins menu. Write it as menu commands are written (`Fix Creature Tags`). Put `…` at the end if the command asks something before it acts. |
| `hint` | What the command's tooltip says. |
| `key` | A key that the command has until the user chooses another: `Ctrl+Alt+T`. Give `Ctrl`, `Alt`, `Shift`, and a key's name. Ctrl is Cmd on macOS. If something else already has the key, Options › Keyboard reports a conflict. Thus choose an unusual key, or none. |
| `for` | What the command is for (since API 0.4). It can be kinds of object: `creature`, `door`, `encounter`, `item`, `placeable`, `sound`, `store`, `trigger`, `waypoint`, and `area`. Give them as a list (`"placeable, creature"`) or one to a line. Since API 0.5, it can also be the placed objects of a kind alone (`"placed creature"`) or the blueprints of a kind alone (`"creature blueprint"`). It can also be `tile`, and the type of another resource (`nss`, `dlg`, `ifo`, `fac`, `jrl`, `2da`, `gui`, `jui`). The command is then in the right-click menus of those things too, and it runs on what was clicked ([Commands on what is selected](#commands-on-what-is-selected)). |
| `menu` | The submenu that the command is in (since API 0.7). This applies in every menu that the command is in: the right-click menus and the Plugins menu. Give a name, `"Make"`. For nested submenus, put `›` (or `>`) between the names: `"Make › Crafting"`. Moonglow makes each submenu once, where the first command that names it is. The submenu holds the commands that name it, in the manifest's order. The title is then the command's name in the submenu (`Workbench…`). Quick Open, Options › Keyboard, and `mg plugin list` name the command by the whole path, `Make › Crafting › Workbench`. Thus you can still find the command by its name. If you leave out `menu`, the command is in the menu itself, as before. |

`[check]`, once for each check:

| Key | |
| --- | --- |
| `id` | Needed. The id that the code registers the check under. Findings carry `plugin-id/check-id`. |
| `title` | Needed. What the check holds to be true (`Creature tags are upper case`). |
| `severity` | `"warning"` (as when you leave it out) or `"error"`. It says how bad the check's findings are, unless a finding says otherwise. |

`[event]`, once for each thing that the plugin does by itself:

| Key | |
| --- | --- |
| `id` | Needed. The id that the code registers the handler under (`mg.on`). |
| `on` | Needed. What the handler waits for: `"module-opened"` or `"module-saved"`. Since API 0.4, it can also be `"resource-saving"`, `"resource-saved"`, `"object-placed"`, `"object-pasted"`, or `"resource-created"` ([the events](17-plugin-api.md#ctxevent)). |
| `types` | For `resource-saving` and `resource-saved` (API 0.4): the types of resource that the handler is for, as a list (`"are, git"`). If you leave it out, the handler is for every type. |
| `for` | For `object-placed`, `object-pasted`, and `resource-created` (API 0.4): the kinds of object, or `area`, that the handler is for. Give them as for a command's `for`. If you leave it out, the handler is for every kind. Since API 0.5, it can be `"placed creature"` for objects placed or pasted. For what is made, it can be `"creature blueprint"` or the type of a resource (`nss`). |

`[setting]`, once for each value that the plugin keeps (since API 0.4;
[Settings](#settings)):

| Key | |
| --- | --- |
| `id` | Needed. The setting's name as the plugin reads it, `ctx.settings.<id>`. Use lower-case letters, digits, and `_`, and start with a letter. The id cannot be `set`. |
| `type` | `"string"` (as when you leave it out), `"int"` (a whole number), `"float"` (a number with a fraction), `"bool"`, `"choice"`, `"list"` (texts), `"color"` (`#rrggbb`), or `"path"` (the path of a file or a folder, as text). `float`, `list`, and `color` are since API 0.5. |
| `default` | The setting's value until a value is set. It can be text, a number, `true` or `false`, one of the choices, the texts of a list separated by commas (`"door, placeable"`), or a color (`"#336699"`). If you leave it out, the default is empty text, 0 (or `min`), false, the first choice, an empty list, or black. |
| `label` | What the settings form calls the setting. If you leave it out, the form uses the id. |
| `help` | What the form's tooltip says about the setting. |
| `scope` | Where the setting's value is kept, and who shares it: `"user"` (as when you leave it out), `"project"`, or `"user-project"` (below). |
| `choices` | The options of a choice, as a list: `"creatures, placeables"`. A choice needs it. For a list (since API 0.5), it gives what each of the list's texts may be. If you leave it out, a list's texts may be any text. |
| `min`, `max` | The limits of an int or a float. |
| `pattern` | For a string (since API 0.5): a regular expression that the whole of the text matches (`"[A-Z]{2,4}_"`). As you type a value, the form says so where the value does not match. |
| `pick` | For a path (since API 0.5): `"file"` (as when you leave it out) or `"folder"`. It says what the form's Choose… picks. |

`[exporter]`, once for each exporter (since API 0.6; [Exporters and
importers](#exporters-and-importers)):

| Key | |
| --- | --- |
| `id` | Needed. The id that the code registers the exporter under (`mg.exporter`). |
| `title` | Needed. The exporter's name in File › Export (`Creatures as CSV…`). |
| `hint` | What the exporter's tooltip says. |
| `to` | `"file"` (as when you leave it out) or `"folder"`: what the user chooses for the exporter to write. |
| `extension` | For a file: the file's extension, without the dot (`"csv"`). It is the save dialog's filter, and it is in the name that the dialog suggests. If you leave it out, any extension. |
| `for` | What the exporter exports. Name the kinds as a command's `for` names them. The exporter then exports what is selected. Moonglow offers it only when everything that is selected is of those kinds. If you leave it out, the exporter exports the module. |

`[importer]`, once for each importer (since API 0.6):

| Key | |
| --- | --- |
| `id` | Needed. The id that the code registers the importer under (`mg.importer`). |
| `title` | Needed. The importer's name in File › Import (`Creatures from CSV…`). |
| `hint` | What the importer's tooltip says. |
| `from` | `"file"` (as when you leave it out) or `"folder"`: what the user chooses for the importer to read. |
| `extensions` | For a file: the extensions of the files that the importer reads, as a list (`"csv, txt"`). It is the open dialog's filter. Moonglow refuses a file with another extension. If you leave it out, any extension. |

`[wizard]`, once for each wizard (since API 0.6; [Wizards](#wizards)):

| Key | |
| --- | --- |
| `id` | Needed. The id that the code registers the wizard under (`mg.wizard`). |
| `title` | Needed. The wizard's name in the Wizards menu (`Shop Wizard…`). |
| `hint` | What the wizard's tooltip says. |

`[panel]`, once for each panel (since API 0.6; [Panels](#panels)):

| Key | |
| --- | --- |
| `id` | Needed. The id that the code registers the panel under (`mg.panel`). |
| `title` | Needed. The panel's name in Plugins › Panels, and the title of its tab (or of its window). |
| `hint` | What the panel's tooltip says. |
| `refresh` | When Moonglow draws the panel again, besides when the panel opens, when you use its Refresh, and after a job of the plugin's. Moonglow can draw it again on `"edits"` (each change of the module), on `"selection"` (each change of what is selected), or on both (`"edits, selection"`). If you leave it out, on neither. A page of Properties does not use `refresh`: Moonglow draws it again after each edit and when it shows another object. |
| `place` | Where the panel is (since API 0.15): `"dock"` (a tab or a window of its own, which Plugins › Panels opens; this is the default) or `"properties"` (a page of Properties, [A page of Properties](#a-page-of-properties)). Another value is an error. |
| `for` | For a panel with `place = "properties"` (since API 0.15): the kinds of object whose Properties have the page, as the `for` of a command names them (`"door, placeable"`; `"placed door"` for placed doors only; `"door blueprint"` for door blueprints only). If you leave it out, every kind of object has the page. An area, a tile, or a resource type is an error. `for` on a panel without `place = "properties"` is an error too, because a tab of its own is not for a kind of object. |

`[layer]`, once for each layer (since API 0.12; [Layers](#layers)):

| Key | |
| --- | --- |
| `id` | Needed. The id that the code registers the layer under (`mg.layer`). |
| `title` | Needed. What the bar over the area's view calls the layer. |
| `hint` | What the layer's tooltip says. |
| `refresh` | When the layer runs again, besides when the area opens and after a job of the plugin's. With `"edits"`, it runs again on each change of the module. If you leave it out, it runs at no other time. |

`[preview]`, at most once (since API 0.18, [Material previews](#material-previews))

| Key | |
| --- | --- |
| `id` | Required. The name the script gives to `mg.preview`. |
| `kinds` | Required. One or more of `creature`, `door`, `item` and `placeable`, each once. Use a quoted list such as `"creature, door"`. |

A program plugin has `[command]`, `[check]`, `[event]`, and `[setting]`
as a script has them. It has no `[exporter]`, `[importer]`, `[wizard]`,
`[panel]`, `[layer]`, or `[preview]`. Any of these makes its manifest invalid.
`runtime`, `program`, and `interpreter` are errors under an `api` before
`"0.17"`.

A key or a section that Moonglow does not know is an error. Most likely,
it is misspelled. A command that is declared but not registered is also
an error, and so is a command that is registered but not declared.
`mg plugin check` reports all of these errors.

## Reading the module

Resources are named as files are: `guard.utc`, `on_spawn.nss`.

```lua
ctx.module:resources()         -- every resource's name, sorted
ctx.module:resources("utc")    -- those of one type
ctx.module:has("guard.utc")    -- true or false
```

`ctx.module:gff(name)` reads a GFF resource as a table of plain values.
A GFF resource is, for example, a blueprint, an area, or the module's
`module.ifo`:

```lua
local guard = ctx.module:gff("guard.utc")
guard.Tag                      -- "GATE_GUARD": text
guard.Str                      -- 14: a number
guard.ClassList[1].ClassLevel  -- a list's items, counted from 1
guard.FirstName[0]             -- a name's English text
guard.FirstName.strref         -- its talk-table reference, if it has one
guard.Nothing                  -- nil: no such field
```

- Every number field is a Luau number. Text and resource names are
  strings. A struct is a table. A list is its items.
- A localized string is a table of its texts by language number. 0 is
  English, 2 is French, and 4 is German… Add 1 for the feminine form.
  The table has `strref` if the string has a talk-table reference.
- The table is a copy: if you change it, nothing else changes. You make
  edits with `ctx.edit`.
- Moonglow keeps a struct's id beside its table, not in it. Read it with
  `mg.struct_id(s)` (since Moonglow 2.2.0). The id of an equipped item is
  its slot (`for _, e in
  guard.Equip_ItemList do local slot = mg.struct_id(e) … end`). Thus the
  table holds only the item's fields, whatever their labels are. A copy
  of the item for `ctx.edit:insert` gets the id as `__struct_id =
  mg.struct_id(e)`.
- Field names are those of the file format (`Tag`, `ClassList`,
  `ScriptSpawn`), as `mg gff` prints them. The console shows the fields
  of a resource: `return ctx.module:gff("guard.utc")`.

`ctx.module:raw(name)` reads the same resource with the type of every
field, as `mg gff` prints it (`{ type = "cexostring", value = "GATE_GUARD" }`).
Use it when the type matters. `ctx.module:text(name)` reads a script or
any other text. `ctx.module:bytes(name)` reads anything as it is.

## Commands on what is selected

Since API 0.4, a command can act on what the user points at. In the
command's manifest, say what the command is for. The command is then in
the right-click menus of those kinds, and also in the Plugins menu:

```ini
[command]
id = "set-local"
title = "Set Local Variable…"
for = "creature, door, encounter, item, placeable, sound, store, trigger, waypoint"
```

- A kind of object (`placeable`) means the objects of that kind that are
  placed in an area, and their blueprints. The command is then in these
  menus:
  - the area view's menu on those objects (all the objects that are
    selected must be of the kinds that the command is for);
  - the module tree's rows of an area's objects and of blueprints;
  - a palette's rows.

  Since API 0.5, `placed placeable` means the placed objects alone, and
  `placeable blueprint` means the blueprints alone. `area` means an area:
  the module tree's row of the area, and the area view's menu. If objects
  are selected, the command is in that menu's submenu **The Area**.
- Since API 0.5, these are also possible:
  - `tile`: the tiles selected in an area's view, in its tile menu. Each
    entry has `x`, `y`, and `index`.
  - The type of a resource (`nss`): the script editor's menu and the menu
    of its tab.
  - A palette's category and a group of the module tree (`Creatures`).
    Their menus run the command on every item in them.
  - A tab of a Properties window, for what the window edits. If the
    window edits several things together, the command runs on each.
  - The rows of Find References and of Advanced Search. There, the
    command runs on the checked rows, if the row clicked is one of them.
- In each menu, the commands of the plugins come together. They come
  after the menu's own commands, and before Delete and Properties. In a
  palette, they come before Delete and Remove from Palette. Variables and
  Properties end a menu, as in Aurora.
- The handler gets what the menu was opened on as `ctx.selection`. This
  is every object selected in the area view, or every blueprint chosen in
  a palette (Ctrl+click chooses several), or the one row. If the user
  chooses the command from the Plugins menu, from Quick Open, or with a
  key, the handler gets what is chosen in the pane that was clicked last
  (the module tree, a palette, an area's view). If nothing is chosen
  there, it gets the objects selected in the area view. If there are
  none, it gets the blueprints selected in the palette. If that is
  nothing, the command should say so.

Each entry of `ctx.selection` says what it is and where it is, in the
form that `ctx.edit` takes. For a placed object, `resource` is the
area's GIT, and `path` is the object's place in it,
`/Placeable List[3]`. For a blueprint or for the area itself,
`resource` is the blueprint or the area, and `path` is `""`. Thus one
handler serves a placed object and a blueprint in the same way:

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

`ctx.open` is the area or the editor in front. It is an entry of the
same shape, or nil. A command for the area in view can use it. If
several things are edited together (a Properties window of several
blueprints), `ctx.open` is the first, and `ctx.open.together` lists them
all. The [reference](17-plugin-api.md#ctxselection-ctxopen) lists every
field. The example plugin `set-local` (in `docs/plugins/examples`) sets a
local variable on what was clicked, and counts the objects of an area.
With `mg
plugin run`, `--select guard.utc --select "tavern.git/Placeable List[3]"`
gives the selection. For a tile, use
`--select "tavern.are/Tile_List[5]"`. `--open tavern.are` gives what is
open.

A plugin reads the selection in the same way as it reads the module:
Moonglow asks no question. The plugin's edits are one undoable step, as
the edits of any command are.

## Editing

```lua
ctx.edit:set("guard.utc", "Tag", "GATE_GUARD")
ctx.edit:set("guard.utc", "/ClassList[0]/ClassLevel", 5)
ctx.edit:remove("guard.utc", "Comment")
```

You name a field by its **path** from the resource's root. For a field
of the root, the path is the field's label alone. Otherwise, the path is
labels joined with `/`, and a list's item is `List[index]`. **In a path,
items count from 0**, as in the file and in `mg set`. In the tables that
`gff` returns, items count from 1, as everything in Luau does. To avoid
the arithmetic, ask a struct that you have read where it is:

```lua
local class = guard.ClassList[1]
ctx.edit:set("guard.utc", mg.path(class) .. "/ClassLevel", class.ClassLevel + 1)
```

**Types.** `set` writes a plain value as the type that the field has. A
field that the resource does not have takes the type that the game's
files give that field. A field that Moonglow has never seen needs its
type from you. You can give it in either of these ways:

```lua
ctx.edit:set("guard.utc", "Rank", 3, "byte")
ctx.edit:set("guard.utc", "Rank", mg.byte(3))
```

These are errors, not silent truncations: a number that does not fit the
type, text where a number goes, and a name that is too long for a
resource name.

**Names and descriptions.** Text that you set on a localized string
becomes its English text. Its talk-table reference and its other
languages stay. To set all of the string, give a table:
`{ strref = 1234 }`, `{ [0] = "Guard", [4] =
"Wache" }`.

**Lists.** You add an item as a struct written in the way that `mg gff`
writes one: its fields as typed values, and `__struct_id` for its id. You
remove an item by its path:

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

When you edit in the window, Moonglow keeps some values in step (an
item's cost, a creature's hit points and challenge rating). It keeps them
in step after a plugin's edits in the window too. Moonglow writes
everything else as given. Thus a plugin that renames the resource of a
blueprint must also set its `TemplateResRef`, as the file format has it.

Text in a module is in the Windows-1252 codepage. If one of the module's
haks has its own table of letters (`encoding.2da`), the text is in that
table. Luau strings are UTF-8. Moonglow converts in both directions.
Text with a character that the codepage does not have is an error.

## The game's data

`ctx.game` reads what the game would load, with the module's haks and
custom talk table. It has the same `resources`, `has`, `gff`, `raw`,
`text`, and `bytes` as `ctx.module`. It also has these:

```lua
local classes = ctx.game:table("classes")   -- a 2DA, by name
classes.rows                                -- how many rows
classes.columns                             -- its columns' names
classes:get(6, "Label")                     -- "Paladin"; rows count from 0
classes:get(6, "Nothing")                   -- nil: no such column, or ****
ctx.game:string(12)                         -- a talk-table string, or nil
```

A cell is text, as in the file. Use `tonumber` for numbers. Without a
game installation (which is possible with `mg`), there is nothing to
read. Then `ctx.game:has` is false, `ctx.game:string` is nil, and the
others fail.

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

Ask before the first edit. A command that is going to change nothing
should leave no step for Undo. With `mg plugin run`, there is nobody to
ask:

- A message goes to the output.
- `confirm` is no, unless `--yes` is given.
- A form takes its defaults and `--answer ID=VALUE`. Thus give every
  field a sensible default.
- A file or a folder that the plugin asks for is the next `--file PATH`
  on the command line.
- Haks are written (with `--yes`) into `--hak-dir`, or into the `hak`
  folder of the user folder.

A command's handler may return what Undo calls its change:
`return { label = "Upper-case creature tags" }`. Without a label, Undo
uses the command's title.

## Settings

A plugin keeps values of its own as **settings** (plugin API 0.4). For
example: a team's prefix, the builder's code, or how strict a check is.
The manifest declares each setting (`[setting]`). Moonglow keeps the
values of the settings. It shows them in a form (**Settings…** beside the
plugin on the Plugins tab), and it gives them to every job. The
`builder-tags` example has five settings:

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

The **scope** of each setting says where its value is kept, and who
shares it:

| Scope | Whose | Kept in |
| --- | --- | --- |
| `user` | The user's value, for every module | Moonglow's own folder (`plugin-settings.json`). The window and `mg` share it (since Moonglow 3.3.0). `mg plugin run` reads and keeps the values too. |
| `project` | The team's value, for the project | The project's `moonglow.toml`, `[plugins."<plugin id>"]`. It is committed with the project, so every builder has it. |
| `user-project` | The user's own value, for the project | The project's `.moonglow/user.toml`, `[plugins."<plugin id>"]`. It is never committed. |

The two project scopes need a project: a module folder or a nasher
project. The values are kept in the files of that project. If a module
is kept in one file (`.mod`), these settings read their defaults, and you
cannot set them. A team can write its values into `moonglow.toml` by
hand, as [the project file](03-modules.md#the-project-file-moonglowtoml)
shows.

The plugin reads the settings as `ctx.settings`, each by its id.
`for id, value
in ctx.settings` goes through them in the manifest's order. A value is
one of these:

- text (a string, a choice, a path, or a color as `"#rrggbb"`);
- a whole number (an int);
- a number (a float);
- true or false;
- a list of texts (a list, counted from 1).

```lua
local function wanted(ctx): string
    local s = ctx.settings
    if s.code ~= "" then
        return `{s.prefix}{s.code}_`
    end
    return s.prefix
end
```

A command or an event may set a setting with
`ctx.settings:set(id, value)`. A nil value sets it back to its default.
Moonglow holds the value to the setting's kind and limits at once, and
the job reads the value back. When the job is done, Moonglow keeps the
value where its scope says. If the job fails, Moonglow does not keep it.
A check only reads the settings.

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

A kept value can be not of its setting's kind (`max_length = "long"`),
or it can be kept in the other file. Then the log says so when the
project is opened, and the setting has its default. A kept value can
also be for a setting that the plugin does not declare (one of an older
version). Then the log says so, and Moonglow leaves the value where it
is. The settings form says so too, and it has **Tidy Up**. **Tidy Up**
takes out the values that are not of their kind or that are of no
setting. It moves the values that are in the other file to where their
scope keeps them. `mg plugin tidy PROJECT` does the same from a
terminal. Moonglow leaves alone the tables of plugins that are not
installed (they are another builder's). Moonglow writes only the values
that it sets or tidies. It keeps the rest of each file as it is written.

A `path` is text to the plugin. The form has a button to choose the path
(a file, or a folder with `pick = "folder"`). But the plugin reads no
file by it, because of the sandbox: a team's value comes with the
checkout, not from the user. To ask for a file, the plugin uses
`ctx.ui:open_file`.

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

A plugin writes three kinds of file: a hak in the user's hak folder, a
file in a folder that the user chose, and a cell of the project's claims
table (from a command only). It writes only when the user has said that
it may. Moonglow asks the user
the first time that the job writes to each hak. If the user refuses, the
job ends there.

```lua
ctx.hak:write("my_tiles", "tiles.set", text)        -- a resource, from bytes
folder:to_hak("my_tiles", "textures/grass.tga")     -- a file of the folder, copied
ctx.hak:attach("my_tiles")                          -- the module lists the hak
```

A plugin may also write files into a folder that the user chose, when
the user has said that it may. Moonglow asks the first time that the job
writes into each folder.

```lua
local out = ctx.ui:open_folder({ title = "Where the generated tables go" })
out:write("feat.2da", table:write())                -- a file of that folder, by its name
```

Moonglow writes the files when the handler returns. They replace the
files of the same names. Moonglow keeps no copy, and Undo does not take
them back. A name is only a name. It cannot be a path into a folder of
the folder. It cannot point to anything above the folder, and it cannot
be a hidden file.

Moonglow writes the hak when the handler returns, before the handler's
edits go in, because the edits may name the hak. Moonglow adds resources
to a hak that is already there, and it keeps a copy of the old hak as
`my_tiles.hak.bak`. The hak goes with the command's edits (since
Moonglow 3.3.0):

- If the edits cannot go in, Moonglow takes the hak back at once.
- Undo takes the hak back with the edits. The hak is then as it was, or
  it is gone if the command made it.
- Redo writes the hak again.
- If the hak was changed since (the hak editor saved it, or another
  command wrote it), Moonglow leaves it as it is, and the log says so.

A command that writes a hak and edits nothing has no step of Undo. Thus
say what it writes in its title or in its form.

A command can also set a cell of the project's claims table
(`ctx.project:set_claim`, since API 0.14). Moonglow asks the user the
first time that the job calls it. If the user refuses, the job ends
there. Moonglow writes the cells when the command's edits go in. Undo
does not take them back, as it does not take back **Claim This Area**
([Setting a claim](17-plugin-api.md#setting-a-claim)).

```lua
local ok, why = ctx.project:set_claim("kz_square", "World", "barovia")
```
`folder:to_hak` copies a file of any size. `ctx.hak:write` is for what
the plugin computed. Past 64 MB of such data, for all of a job's haks
together, what the plugin writes waits in a scratch file, not in memory,
until Moonglow writes the hak.

## Areas and terrain

`ctx.terrain` makes areas and paints them in the same way as the area
editor. The plugin says what the ground is at each corner, and Moonglow
chooses tiles that fit.

```lua
local resref = ctx.terrain:new_area({ name = "High Field", tileset = "ttr01", width = 8, height = 8 })
local area = ctx.terrain:open(resref)       -- or an area the module has
area.terrains                               -- { "Grass", "Water", "Trees", … }
area:corner(3, 3)                           -- "Grass", 0: its terrain and height
area:paint(1, 1, "Water")                   -- the terrain brush on a corner
area:set_height(5, 5, 2)                    -- raised until it is two steps high
area:place_group("Farm House", 2, 2)        -- a group, as from the palette
```

Corners count from the south-west, from 0 to the area's width and
height. A cell has the corners at its own number and at the next
number. Where the area editor would refuse the brush, each of these
functions returns false and changes nothing. That is where no tile of
the tileset fits. Heights are whole steps, each step `area.step` meters.
Neighbors are never more than one step apart. Thus if you raise one
corner by two steps, the corners around it go up by one step.

Each stroke reads the area's tiles and puts in the tiles that it chose.
A plugin that paints much of an area does it in a batch (since API 0.5).
A batch reads the tiles once. When its function returns, it puts in the
tiles that changed, as a handful of edits, not thousands:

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

A job can use a tileset that it is putting into a hak at once, before
the hak exists. The `tileset-import` example takes a folder of tileset
files (as NWN Mapper exports them). It puts them into a hak, and makes
an area of one of the tileset's groups.

## Exporters and importers

An exporter writes a file, or files into a folder, that the user
chooses. Since API 0.6, File › Export is a menu of Moonglow's own
Export… and the exporters of the enabled plugins. The user chooses where
to write in the save dialog, before any of the plugin's code runs. That
choice is the user's permission. The exporter writes there with
`out:write`, and Moonglow asks it nothing more. An exporter only reads
the module. Moonglow writes its files when it has returned, and Undo has
nothing to take back. The `creature-sheet` example writes the module's
creature blueprints as the rows of a spreadsheet, through a CSV writer
of its own (`csv.luau`):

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

Its `selected-csv` has `for = "creature blueprint"` in the manifest. It
exports what is selected instead (`ctx.selection`), and File › Export
offers it only then. An exporter with `to = "folder"` writes each file by
name: `out:write("guard.txt", text)`.

An importer reads a file, or a folder, that the user chooses in File ›
Import, and it edits. Its edits are one step of Undo. A file that it
reads is `{ name, bytes }`, as `ctx.ui:open_file` gives one. A folder is
as `ctx.ui:open_folder` gives one. The example's importer reads such a
sheet back:

```lua
mg.importer("creatures-csv", function(ctx, file)
    local rows = csv.read(file.bytes)
    local header = table.remove(rows, 1) or {}
```

It sets the tag and the name of each row on the blueprint of the row's
resref. It returns `{ label = "Import 2 creatures" }` for Undo.

From the command line:

- `mg plugin export MODULE PLUGIN ID OUT` writes OUT. For an exporter to
  a folder, OUT is a folder, and the command makes it if it is not there.
- `mg plugin import
  MODULE PLUGIN ID SOURCE` reads SOURCE and saves.

Both work as `mg plugin run` does (`--select`, `--answer`, `--setting`,
`--yes`, `--hak-dir`, `--dry-run`).

## Wizards

A wizard asks page by page, with **< Back**, **Next >**, and **Finish**
(since API 0.6). Each page sees what the pages before it were given. The
wizard edits at the end. It is in the Wizards menu, under Moonglow's own
wizards. It runs as a job whose window shows its pages. The
`store-wizard` example makes a store. It has these pages:

- A page for the store's name and kind. Its `check` keeps the user on
  the page until the store has a name.
- A page of prices made from the kind chosen. This page is a function of
  the answers so far.
- For a smith or an alchemist, a page of what the store buys. A general
  store skips this page, because its function returns nil.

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

Its Finish makes the blueprint with `ctx.edit:write_gff`. The name comes
from `ctx.module:new_name`:

```lua
    finish = function(ctx, answers)
        local name = ctx.module:new_name(answers.name, "utm")
```

`answers` holds the values of every page by field id. Thus the id of
each field must be its own across the pages. Back keeps what was typed.
The pages and their checks only read, and Cancel makes nothing.
`mg plugin wizard MODULE
PLUGIN ID` answers each page from `--answers FILE` and from
`--answer ID=VALUE`. The file is a JSON object of values by field id,
`{ "name": "Iron Hand", "kind": "Smith" }`. The other fields take their
defaults. If the check of a page objects, that is an error, and nothing
is saved.

## Panels

A panel is a tab of its own, or a window of its own, as Options ›
General › Open editors opens editors. Either one may be docked beside
the area. Plugins › Panels shows and hides the panel (since API 0.6).
The panel's code returns what the panel shows, as a list of elements.
The elements are headings, text, values, separators, buttons that run
the plugin's commands, and lists whose items open what they name.
Moonglow draws them. The code runs when the panel opens, when you use its
Refresh, after a job of the plugin's ends, and as the manifest's
`refresh` says. The manifest of the `module-overview` example has

```ini
[panel]
id = "overview"
title = "Module Overview"
hint = "What the module has, and what is selected"
refresh = "edits, selection"
```

Its code shows the module's counts and its areas (a click opens each
area). It also shows the tags of what is selected, with a button for the
tags that are not upper case:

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

A button runs one of the plugin's own commands (one that its manifest
declares), on what is selected or on its `on`. The command edits, with
its own step of Undo, and Moonglow draws the panel again after it. A
panel only reads. It runs beside the window, never in a frame. Moonglow
shows what the panel returned last until it returns again. Moonglow
gives it 250 milliseconds, and shows at most 2,000 elements
([the reference](17-plugin-api.md#exporters-importers-wizards-and-panels)).
A panel is not in `mg`. Its tests (`panel = "overview"`, `shows = […]`)
run with `mg plugin test`.

### Fields

A panel may have fields, as a form has (since API 0.9). These fields
stay open. For example, you pick a tint beside the area, and the field
follows what is selected. A form, in contrast, closes on OK. The
`tint-panel` example shows the tint (The Domains of Dread's `tdod_tint`)
of the placeable that is selected:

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

A field's `type` is `"field"`. Its `kind` is what the `type` of a form's
field is (`"text"`, `"number"`, `"check"`, `"choice"`, `"color"`). Its
`value` is what it shows. Moonglow keeps what the user sets in the
field, by its id, while it draws the panel again. The handler may give
another `value` than the last time (for example, another placeable is
selected, of another tint). Then the field takes that value. While the
color picker is open, Moonglow draws the selected placeables with
`variable` set to the color, as a form's color field draws them. When the
user sets the field (here, when the picker closes on another color), the
field's `command` runs. It gets the value of every field in
`ctx.values`, by id:

```lua
mg.command("set-tint", function(ctx)
    local chosen = placeables(ctx)
    if not ctx.values.tint then
```

If the command runs from anywhere else (the Plugins menu, a key),
`ctx.values` is empty. The command's edits are their own step of Undo.
Moonglow draws the panel again after the command, and the panel shows
the tint as it is now. The options of a choice may carry a color. Then
Moonglow draws a swatch before each option (`{ text = "Crimson",
color = "#a01010" }`). This applies to a form's choice too. The choice's
value is still the text. A test of a command gives it the panel's
values with `values = { tint =
"#ff8000" }`.


### A page of Properties

A panel can be a page of Properties (since API 0.15). Give it
`place = "properties"`, and with `for` the kinds of object that have
the page. The page comes after the Variables page (and after the Project
Variables page) on the rail, in the editor's window and in the
Properties panel of the Right Dock. The example `lock-notes` has

```ini
[panel]
id = "lock"
title = "Lock Notes"
hint = "The lock of the door or placeable, and its note"
place = "properties"
for = "door, placeable"
```

The handler is the handler of a panel (`mg.panel`), and it returns the
same elements. These are the differences:

- `ctx.selection` is what the Properties show: the object or the
  blueprint, or each of the objects that you edit together.
  `ctx.open` is the first, with `together` when there are several.
  This is so in the Properties panel of the Right Dock too, where
  `ctx.open` is otherwise the area.
- Moonglow runs the handler when the page is shown, when the page shows
  other objects, when you use its Refresh, after a job of its plugin's,
  and after each change of the module (as `refresh = "edits"` does).
- A command of a field or a button runs on what the page shows, with
  the same `ctx.open`, and with the fields' values in `ctx.values`.
  Each command is one step of Undo. The Cancel of the window does not
  take it back.
- When the handler fails, or runs out of its 250 milliseconds, the page
  shows the error in place of the elements. The other pages work as
  before.
- Plugins › Panels does not show the panel, and the panel has no tab of
  its own.

The page's name on the rail is the panel's `title`. If another page of
the form has that name (one of Moonglow's own pages, or a page of
another plugin), Moonglow adds the plugin's name in parentheses. A
plugin's own tests hold a page as they hold a panel: `select` gives
what the Properties show.
## Layers

A layer adds models to an area's view (since API 0.12). It shows what a
script would put there in the game, in the place where the area is
built. The example `tile-magic` draws other tiles over an area. Each
tile is on an invisible placeable whose variables say which tile it is.
Its manifest has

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

Moonglow draws the models while the plugin is enabled. A bar over the
view says how many models there are. The bar has a **Show** that hides
them in that view. A layer only reads, and it runs beside the window, as
a panel does. It has 250 milliseconds, and it runs once edits have
stopped. Nothing of the layer is in the area. It is not saved, undone,
picked, checked, walked on, or on the minimap. The view draws only the
meshes of the layer's models: no lights, animation, particles, or grass.
Moonglow does not promise how the game lights the same models. Past 250
entries (and past 500 models or 250,000 triangles in all the layers of
the area), Moonglow leaves the rest out of the view. The bar and the log
name the limit and the count. The game's script still puts every tile
there. [The reference](17-plugin-api.md#layers) says what an entry may
be, and why the limits are what they are.

What the game shows comes from what the plugin's commands write. **Add
Tile Magic…** is in the tile menu. It asks for a tileset, a tile, a
scale, and a height. It puts a carrier in the middle of each selected
tile. The carrier is the game's `plc_invisobj`, tagged `tile_magic`, with
the variables `tm_model`, `tm_row`, `tm_scale`, `tm_x`, `tm_y`, and
`tm_z`. The plugin's panel changes the selected carriers. `tm_row` is
the lowest row of `visualeffects.2da` that has the tile's model on a
medium object's root for as long as the effect lasts. If a tile has no
such row, Moonglow draws it in the view, and the log says that the game
needs a row for it in a hak. The plugin makes no such row.

**Write Tile Magic's Spawn Script** writes `tm_spawn`, for the area's
**OnEnter**. On the first entry, the script puts the effect of each
carrier on that carrier. The plugin never sets an area's OnEnter. If an
area with carriers has another script there, the command says so and
writes nothing. The command overwrites no `tm_spawn` of yours.
**Copy Tile Magic's Spawn Script** puts the script on the clipboard
(`ctx.ui:copy`). In the headless server, the effects are there after the
first entry. These are not tested: how a client draws a tile as an
effect, and whether the tile is there after a save or for a player who
joins later.

## Material previews

A script in your module might change a creature's shape when it spawns.
Moonglow does not run that script. A Luau plugin can repeat the calculation
for the view without saving the result in the creature's `ShaderParams`.

Try the [shape-preview example](https://github.com/jadzziaa/moonglow-toolset/tree/develop/docs/plugins/examples/shape-preview). In
`plugin.cfg`, the plugin names API `"0.18"` and declares one provider.

```ini
[preview]
id = "shape"
kinds = "creature"
```

The example reads an integer variable named `shape_row` from the creature.
For a small test, give it the value `1` and put this `shapeprofiles.2da` in
the module's resource order.

```text
2DA V2.0

  Width Height
0 1     1
1 1.1   0.9
```

The script registers `mg.preview("shape", function(ctx, target) ... end)`.
It reads `target.fields.VarTable`, looks up the row with
`ctx.game:table("shapeprofiles")` and returns two values. For row 1 the
result with the default material is equivalent to the following.

```lua
return {
    { material = "body_mtr", name = "shapeA", float = {1.1, 1, 0.9, 0} },
    { all = true, name = "shapeIndex", int = 1 },
}
```

Set **Material** to the name of your creature's MTR without its extension.
Use a shader that reads those parameters, or change the names in the script
to ones your shader uses. Turn **Shaders** on. Compare a blueprint with
two placed copies that have different `shape_row` values. The plugin reads
each copy's own fields. Removing the variable makes the handler return
`{}`, which withdraws its values.

A plugin can have commands too. Keep calls that need command access inside
the command handler. Even the entry script and its imports have only the
registration functions and `mg.api` during a preview. The
[reference](17-plugin-api.md#material-previews) covers the read-only
context, how providers combine and the limits on a preview.

## Checks

A check returns its findings. Each finding names a resource:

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

`at` says where in the resource the finding is (a field, a row).
`severity` (`"warning"` or `"error"`) overrides the severity that the
manifest gives the check. A check that finds nothing returns an empty
list.

Some rules are needed by both a check and a command: the check finds,
and the command fixes. Put such a rule in a function that both of them
call. The `tag-conventions` example does that.

### A fix for a finding

A finding may carry a **fix** (since API 0.4). A fix is edits that put
the finding right. Moonglow offers it as a button beside the finding, in
the log (where Verify Module writes it) and in Problems. Moonglow makes
the edits only when the user clicks the button. `ctx.fix(label)` makes a
fix. Its `label` is what the button says. The fix has the methods of
`ctx.edit` (`set`, `remove`, `insert`, `remove_item`, `write`…). These
methods record the edits and make none. The `tag-conventions` example
gives each finding the fix of its own tag:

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

- A fix starts from the module as the check reads it, and the check
  continues to read the module so. Neither the check nor another fix sees
  what one fix records. In a fix, an edit sees the edits before it (for
  example, an item is inserted, then a field of it is set).
- A fix that records no edits is no fix: the finding has no button.
- Moonglow makes the fix as one step of Undo, named by its label.
  Moonglow makes it only while what it changes is as Verify found it.
  After other changes to those resources, Moonglow tells the user to
  verify again. Fixes of one Verify that only set fields can be made one
  after another in one resource.
- Give the label words that say what the fix does to this finding
  ("Retag this store", "Set tdod_lit").
- A fix that needs a choice asks (since API 0.5).
  `ctx.fix("Retag…", {
  command = "retag" })` is a button that runs the plugin's command
  `retag` on the finding's resource. For an object placed in an area,
  give `on = s`, an entry of the selection's shape. The command asks with
  its form. The fix records no edits of its own.
- Undo of a fix offers its button again. **Fix All** is beside the first
  of a check's fixes. It makes every one of them as one step of Undo.
- On the command line, `mg verify --fix CHECK` makes the fixes of a
  check. `--dry-run` says what it would make. `mg verify --json` gives
  the fix of each finding as an edit file
  ([Command-line tools](11-command-line.md)). A fix that asks is not made
  there, because there is nobody to ask. Run its command with
  `mg plugin run`.

## Programs

Since API 0.17, a plugin's code can be a program of its own. The program
can be in Python, Nim, a shell script, or any language that reads and
writes its standard input and output. It brings its own libraries and its
own debugger. It has the commands, checks, events, and settings of a
script plugin, and it calls the same API.

**Choose a program only when you need one.** A script is sandboxed. A
program has the rights of the user. It can read, change, and delete the user's files, use
the network, and start other programs, so Moonglow asks the user about
that program alone, in a question of its own. A plugin that names an
interpreter needs it on the user's machine. In the Flatpak, the
interpreter must be available inside the sandbox. A program cannot make
an exporter, an importer, a wizard, a panel, or a layer. If a script can do the work, write a script.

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

The rules for the two files are strict, because Moonglow runs what they
name.

- `program` is a path of the plugin's folder with `/`, at most 200
  characters. Each part has only ASCII letters, digits, `.`, `_`, and `-`.
  A part does not start with `.` or `-`, does not end with `.`, is not
  `tests`, and is not a name that Windows keeps for a device (`con`,
  `nul`, `com1`). Without an `interpreter` the file is not a `.bat` or a
  `.cmd`.
- `interpreter` is a bare name of at most 64 characters (`python3`,
  `node`). Moonglow looks for it in the directories of the `PATH` that are
  absolute paths, never in the plugin's folder or the project. It is not a
  command interpreter (`cmd`, `command`, a batch file), has no path, and
  takes no arguments. On Windows Moonglow adds `.exe`. Moonglow runs the
  interpreter with the program's file as the one argument.
  Windows installations of Python often provide only `python.exe`.
  Use `interpreter = "python"` for that installation. A plugin that
  names `python3` needs a working `python3.exe` on the Windows `PATH`.
  Moonglow asks permission for the interpreter it finds.
- With no `interpreter`, the file is an executable itself. A file that
  starts with `#!` is refused, and the error asks for an interpreter. On
  Windows the file must be an `.exe`.

### What Moonglow starts

Moonglow starts a new process for each job. Before that, it writes the
plugin's files into a new folder of its own and runs the program from
there. The folder has the files that the user's answer covers, which are
the plugin's files without hidden files, links, and the top-level `tests`
folder, and no other file. The program must not expect a file of the
plugin's folder that is one of those left out. The working directory is
the new folder. Moonglow removes the folder when the job ends.

The process reads requests on its standard input, writes messages to its
standard output, and writes text for the log to its standard error. Each
line of standard error is a warning in the log (up to 256 KiB for a job).
Anything else on standard output, even a stray `print`, fails the job.
Moonglow also removes `APPIMAGE`, `APPDIR`, `ARGV0`, and `OWD` from the
environment.

### The protocol

The program exchanges JSON-RPC 2.0 messages with Moonglow. Each
message has a `Content-Length` header as in the Language Server Protocol.
The [reference](17-plugin-api.md#programs) describes the fields and
limits for each step.

1. Moonglow sends `run` with `id` 1. Its `params` has `api`, `kind`
   (`"command"`, `"check"`, or `"event"`), `id` (the command's, the
   check's, or the event's), `plugin`, `settings`, `values`, `selection`,
   `open`, and `event`.
2. The program calls the API. A call is a request with an `id` of its
   own, the `method` as the reference names it (`"ctx.module:gff"`,
   `"ctx.edit:set"`), and `params`, an array. Moonglow runs the call as a
   script's call, and replies with the `result` or an `error`. The program
   sends one call, waits for the reply, and then sends the next.
3. The program answers `run` with what a handler returns. A command
   returns nothing, text, or `{ "label": "…" }`. A check returns its
   findings, each with the fix that `ctx.fix` made. After the answer the
   program sends nothing and ends by itself with exit status 0. Moonglow
   closes its input at the answer, so a program that reads to the end
   ends.

The complete example handles both a check and a command. It reads
`run` and finds creature tags that need to be in uppercase. The check
offers a fix for each finding. The command edits the tags.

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

Four things about it matter in any language.

- **Calls and replies go one at a time.** There is no batch and no
  notification, and no call goes out while another waits.
- **A reply can be an error.** The API raises an error where a script
  would, and the program gets it as an `error` that it may handle. A
  method that Moonglow does not know gets one too.
- **Values have a JSON form.** Text that is not UTF-8 goes as
  `{ "$bytes": "…" }` (base64). An object that has methods comes with a
  `$ref` handle, which the program passes back as the first argument of
  the method (`"fix:set"`). A struct that `gff` read comes with `$struct`,
  and the program passes it back whole to keep its path. A 64-bit number
  beyond 2⁵³ − 1 goes as text. A function cannot go at all, so
  `area:batch` takes a list of strokes. The [reference](17-plugin-api.md#programs)
  has the table.
- **Events are lazy and come once.** A program for `resource-saving`,
  `resource-saved`, or `resource-created` runs once for every resource of
  the save. `event` is the first resource, with `count` and `index`, and
  the program calls `ctx.event:next` to get each next one. `old`, `new`,
  and `changed` are read with `ctx.event.old`, `ctx.event.new`, and
  `ctx.event.changed` when it needs them. Read every resource unless you
  refuse the save. Returning early without a refusal fails the job.

### What a program cannot do

A program cannot register a handler or use `require`. It has
no panel, layer, exporter, importer, or wizard, and it cannot call a
method with a function as an argument. Its job works on the private copy
of the module as a script's job does, so its edits are data that Moonglow
applies as one step of Undo, all or none. What the program does by itself
(files it writes, the network, other programs) is not an edit and Undo
does not take it back.

Answer `run` once, send nothing more and exit with status 0 within
10 seconds. If the job fails, Moonglow discards the proposed edits and
fixes. A refusal already given still stops the save. When available, the
error includes the last line from standard error.

In the window a user can cancel a command or check. A program started
by `mg` has 120 seconds. Handlers that run during a save or paste have a
shorter limit, 5 seconds by default. Moonglow starts counting when it
starts the program. See [Limits of a program](17-plugin-api.md#limits-of-a-program).

### Trying a program

- **`mg plugin check DIR`** reads the manifest and the test files. It
  never starts the program.
- **`mg plugin list DIR`** says that the plugin is a program, which
  interpreter it found, and the digest of its files.
- **`mg plugin test DIR --allow-external ID=sha256:DIGEST`** runs the
  tests, which start the program. The pin allows that plugin, as it is
  now, for that run and for no other. The digest changes with every edit
  of a plugin file, so read it again with `mg plugin list`. Without a pin,
  Moonglow refuses to run the tests and says so. `mg plugin run` takes the same option.
- **Run Tests** on the Plugins tab is dimmed until the user allows the
  program.

The tests are `tests/*.toml`, as for a script, and `tests/` is not part
of the files that a user allows.

## More than one file

`require("rules")` runs `rules.luau` of the plugin's folder, once, and
gives what that script returns. `require("lib/names")` reads from a
folder in the plugin's folder. Nothing outside the plugin's folder can be
required, except `"@moonglow"`, which is the API.

```lua
-- rules.luau
local rules = {}
function rules.wanted(tag: string): string
    return string.upper(tag)
end
return rules
```

## Trying and testing

- **The console** (on the Plugins tab) runs a few lines on the open
  module, with `mg` and `ctx` at hand. It is the quickest way to try a
  call.
- **Reload** on the Plugins tab reads the manifest again. Moonglow reads
  the code again each time a command runs. Thus if you changed only
  `main.luau`, just run the command again.
- **An error** names the script and the line, in the log. Nothing was
  changed.
- **`mg plugin check DIR`** checks a plugin without a module. It checks
  that the manifest reads, that the code loads, and that each one
  registers what the other declares. It is a good first step in a
  plugin's own tests. You can give it an archive
  (`mg plugin check hello.zip`). Then it checks what the installer would
  check, and it checks the code as it is in the archive. Do that before
  you send an archive to anybody. The code has 5 seconds to load. After
  that time, the check fails, and it says that it ran out of time.
- **`mg plugin run MODULE DIR COMMAND --dry-run`** prints the edits that
  a command would make, as an edit file
  ([Command-line tools](11-command-line.md)). It changes nothing. Run it
  on a copy of a module, and compare the result with what you expect.
- **`mg plugin test DIR`** runs the plugin's own tests, below. For a
  program, see [Programs](#programs).
- While you work on a plugin in the plugins folder, Install from File
  leaves the plugin's folder alone. Install from File only ever replaces
  what it installed.

Try a new plugin on a copy of your module first.

### A plugin's own tests

A plugin's tests are files `tests/*.toml` in its folder (plugin API 0.4).
Each file names a **fixture**: a small module made for the tests. The
file lists what to run on the fixture and what the result must be.
`mg plugin test DIR` runs all the tests. It writes:

- one line for each test (`ok`, or `FAIL` and what was not as wanted);
- a summary;
- an exit status that fails if one test fails (or if there are no
  tests). Thus a build pipeline can run it.

DIR may be a folder of plugins. Then the tests of each plugin run, and
their lines are under the plugin's id (since Moonglow 3.3.0).
`mg plugin
check` reads the test files too, without running them. It reports a
file that does not read, a test of a check, command, or event that the
manifest does not have, and a fixture that is not there. On the Plugins
tab (Plugins › Manage Plugins), **Run Tests** is beside a plugin with
tests. It runs the tests, and the log says what the result of each test
was. The `tag-conventions` example has one file, `tests/tags.toml`:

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

(`builtin.toml` runs one of Moonglow's own checks. See below.)

The test of an event names what happened. The tests of the `house-rules`
example are in `tests/events.toml`. They hold its save's handler to a
module as it was (`was`, a second fixture whose cellar had another tag).
They hold its paste's handler to the object that was pasted:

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

`module` is the fixture, from the test file's folder. It can be a module
folder, a `.mod`, or a nasher project. The example's fixture is a nasher
project (`tests/module/`, with its resources as JSON in `src/`). Such a
project reads well in a review. `mg init` makes one from a module. A
test may name its own `module`. `mg plugin test DIR --module FIXTURE`
runs every test on another fixture. Moonglow reads the fixture and never
writes it. Each test starts from the fixture as it is on disk.

**The game's data that a test reads** (`ctx.game`) is built in layers:

- At the bottom is the game, where `mg` finds a game (as `mg plugin run`
  does).
- Over it are the fixture's haks and the fixture.
- Over those is the test's **own game folder**, where there is one. This
  is the files of a folder `game/` beside the test file (2DAs,
  blueprints, scripts; since Moonglow 2.2.0).

Moonglow reads these files as it reads the game's development folder:
over the game, the haks, and the module. Thus a test gets the same
`parts_chest.2da` on every machine. A test that reads only what is there
runs with no game at all, for example in a build pipeline.
`game = "folder"` in the file (or in one test) names another folder,
from the test file's folder.

The game folder may also bring the game's talk tables and the fixture's
haks (since Moonglow 2.13.0):

- A `dialog.tlk` is read in place of the game's. This applies to
  `ctx.game:string`, and to the checks that count its strings.
- A talk table with the name that the fixture's `Mod_CustomTlk` gives is
  the fixture's custom talk table. It is read in place of the one that the
  game would find in your `tlk/` folder. Moonglow also finds a nasher
  project's own custom talk table, in `src/`.
- A hak that the fixture lists, in the folder's `hak/`, is read in place
  of the one in your hak folder.

With no game, a hak that the fixture lists and that the folder does not
have is reported in a note of a test of Moonglow's checks. (The reads of
a plugin's own code say what they did not have. See below.)

```text
tests/
  checks.toml      module = "module"
  game/            parts_chest.2da, skills.2da: what the checks read of the game
    dialog.tlk     the game's strings, mine.tlk the fixture's
    hak/           mine_2da.hak: the fixture's haks
  module/          the fixture
```

A test may also name a game, `root = "~/games/nwn-ee"`. This is the
game's folder, as `mg --root` takes it. The path is absolute, from the
test file's folder, or from your home folder with `~/`. Give it in the
file for all the tests, or in one test. Moonglow then reads that game in
place of the one that `mg` finds. If a root is not a game, the test
fails, and it says how to name no game. **`root = false`** reads no game
at all (since Moonglow 2.3.0). The test's game data is then its own game
folder and the fixture alone, on every machine, whatever game `mg`
finds. This is the same as `mg --root` of an empty folder.
`root = true` is the game that `mg` finds, as when you leave out
`root`. Use it for a test in a file that says `root = false`, so that
the test reads the game.

A test can fail after it read something from the game that its game data
does not have. Then the test says which resource, and where to put it:
`the game's data has no
parts_chest.2da, which it read (there is no game install, nor the test's
game folder, game): put it in game, or name a game with root = "…"`.
A test can also pass all the same, if its plugin read the game in a
`pcall` and made do without the resource. Since Moonglow 2.3.0, a note
tells the test's author so. The test stays passed. The note is under the
test's line (`note`), in the JSON (`notes`, and `noted`, how many tests
have a note), and in the summary (`5 passed (1
with notes)`):

```text
ok	checks.toml › armor: the good module has none
note	checks.toml › armor: the good module has none: it passed without parts_chest.2da, which it read and the game's data has not (the test reads no game, root = false, nor the test's game folder, game): to test it with it, put it in game, or name a game with root = "…"
```

A plugin can list the game's resources (`ctx.game:resources()`) with no
game. Then Moonglow tells it that the list is only the fixture's
resources and its game folder's. With no game folder either, the list is
the fixture's resources alone.

**Moonglow's own checks** (those of Verify: `tag-unique`, `var-runtime`,
and the others that `mg verify --json` names; since Moonglow 2.3.0) run
on a fixture with `builtin = "id"` in place of `check`. Thus a project's
rules are tested beside the plugin's rules. A test runs several of them
with a list, `builtin = ["var-runtime", "tag-unique"]`. It runs every one
with `builtin =
"all"` (since Moonglow 2.13.0). Their findings are held together, in the
order that Verify lists them (errors first). A fixture can be a project,
with `moonglow.toml` and `variables.toml` beside its `nasher.cfg`, or in
a module folder. Moonglow then checks it by its project file, as Verify
checks the project. If part of the project file is not understood, that
is a note of each such test. The findings, their fixes (those of Verify,
such as the Retag of `tag-unique`), and `left` are held as the findings
of a plugin's check are. A builtin check has no `select`, `open`,
`answers`, `yes`, `files`, `settings`, `log`, or `error`. This is the
`tests/builtin.toml` of the `tag-conventions` example. Its fixture is a
project whose `moonglow.toml` wants the gate's tags to be unique
(`[tags] unique = ["GATE_*"]`):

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

`builtin` is a key of its own. It is not a `check` that falls back on
the checks of Moonglow. Thus a test says which check it runs, whatever
checks the plugin declares, now or later.

Some checks count talk-table strings (`2da-strref`, `custom-tlk`,
`2da-described`). They count them by the test's talk tables: the game's,
or those of the test's game folder. There can be none (no game, and no
`dialog.tlk` in the game folder). Then these checks say nothing about
strings that they cannot count. They also say nothing about a custom talk
table that the test's data does not have, because the game may well find
it in your `tlk/` folder. Moonglow tells the test so:

- in a note, for a test that runs these checks as part of more (`"all"`);
- as a problem, for a test that names `2da-strref`, or names
  `custom-tlk` while its table is not there. Such a test cannot test what
  it is for.

A test (`[[test]]`) has a `name` and runs one thing:

| Key | |
| --- | --- |
| `check`, `command` or `event` | The id of what the test runs, as the manifest declares it. |
| `layer`, `area` | The id of a layer, and the area that the layer runs for, by the area's resref (since API 0.12). |
| `export`, `import`, `wizard` or `panel` | The id of an exporter, an importer, a wizard, or a panel (since API 0.6). An import reads the first of `files`. A wizard's pages are answered from `answers` by field id, and each page goes on to the next. If the check of a page objects, the test fails with what the check said, for `error`. |
| `to` | For an export: the name of the file or the folder that the export writes to (`out.name`), from the test file's folder. Nothing is written. |
| `builtin` | One of Moonglow's own checks, by its id (`tag-unique`), in place of the plugin's check (since Moonglow 2.3.0). It can also be several, in a list, or `"all"` (since Moonglow 2.13.0). |
| `select`, `open` | What a command runs on, and what is open (`ctx.selection`, `ctx.open`). Name them as `mg plugin run --select` names them: `guard.utc`, `tavern.are`, `tavern.git/Placeable List[0]`. For objects placed or pasted, `select` gives the objects (`ctx.event.objects`). |
| `answers` | The values of a form, by field id (`answers = { sell = 200 }`). The other fields take their defaults. |
| `values` | For a command: its `ctx.values`, as the fields of the panel that it runs from would give them (`values = { tint = "#ff8000" }`; since API 0.9). |
| `yes` | The answer to `ctx.ui:confirm`, and to the questions that ask to write into a hak, into a folder, or to the claims table. If you leave it out, the answer is no, and a job that writes is refused. |
| `files` | The files and folders that the plugin gets where it asks for one, in order, from the test file's folder. |
| `changed` | The resources of an event: those that a module saved changed, those that a save writes, or those that were made (`resource-created`, which needs them). If you give none: all of the fixture's resources (for a save with `was`: those that differ). |
| `was` | For a resource saving or saved: the module as it was before, a fixture from the test file's folder. Its resources are the old ones (`ctx.event.old`). The save writes the resources that differ. If you leave it out: each resource as it is. |
| `by` | What made the objects or resources (`ctx.event.by`). |
| `settings` | The plugin's settings for the run (`settings = { code = "ab" }`). They are over what the fixture's project files hold and over the defaults. |
| `game`, `root` | The test's own folder of game resources, and the game that it reads, as the file's `game` and `root` (above) give them, for this test alone (since Moonglow 2.2.0; `root = false` and `true` since 2.3.0). |

The test also says what the result must be. You may leave out each of
these keys:

| Key | |
| --- | --- |
| `[[test.finding]]` | The check's findings, all of them, in order. Each has `resource`. As you want, it also has `message` (the whole message), `at`, `severity`, and `fix` (the label of its fix; `""` for none). |
| `findings` | How many findings there are, where their list is not given. |
| `fix` | Make the fixes of this label (as the buttons of Verify would), then hold the module to the keys below. |
| `left` | How many findings the check makes once the fixes are made. The check runs on the module as fixed, and the game's data has the fixes too (since Moonglow 2.13.0). Thus a fixed 2DA of the module's is read so through `ctx.game`, and by Moonglow's checks. |
| `[[test.field]]` | A field after the edits: `resource`, `field` (its path, as `ctx.edit` takes it), and `value` (text, a number, or the English text of a localized string), or `absent = true`. `field` may be a list's item (`Equip_ItemList[2]`, `/VarTable[0]`; since Moonglow 2.2.0). The item must then be there, or, with `absent = true`, it must not be there. An item has no `value`. |
| `edits`, `resources` | How many edits there were, and which resources they change. |
| `haks` | What the job puts into haks, by hak, with every resource, in any order (since Moonglow 3.3.0): `haks = { tiles = ["tiles.set", "grass.tga"] }`. Nothing is written. |
| `written` | The files that the job writes into folders that the user chose (`folder:write`, or the `out:write` of an export), by their names, every one, in any order (since 3.3.0). Nothing is written. |
| `content` | For an export: what the files that it writes contain, by name. Each text is part of the file (`content = { "creatures.csv" = ["guard,gate_guard"] }`; since API 0.6). |
| `shows` | For a panel: texts that it shows, each part of one of its texts. A value's text is as `Areas: 1`. A button's text and a list item's text also count (since API 0.6). A field's text is its label and the value that it is given, `Tint: #2a4d8f` (since API 0.9). For a layer: each text is part of one of its entries (`model plc_a01 at 15 25 0 turn 90 scale 1`, `vfx 347 on /Placeable List[1] turn 0 scale 1`) or part of what it left out (`left out: entry 3: …`; since API 0.12). |
| `log` | Lines that the log must have. Each is part of one line. |
| `error` | The job fails, and it says this (part of what it says). |
| `set` | The settings that the command or event sets (`ctx.settings:set`), each with the value that it ends with: `set = { code = "cd" }`. |
| `warned`, `refused` | What a `resource-saving` handler says: its warnings and its refusals, all of them, in order. Each is part of one message, as `name.ext: text` (`"cellar.are: its tag was OLD_CELLAR"`). `[]` means none. |

Without a game, and with no game folder of its own, the `ctx.game` of a
test is the fixture alone. This is as Moonglow's `ctx.game` is the game
with the module over it. Thus a pipeline with no game runs the tests of
a plugin that reads only the module (through `ctx.module` or
`ctx.game`). It also runs the tests that bring what they read of the
game. Tests simulate writes to haks and folders. To check what a plugin
would write, include the `haks` and `written` keys respectively.
`mg plugin pack` leaves the `tests` folder out of
the archive, because the tests and their fixtures are the author's.

## Types in your editor

Luau can check types. An editor with the
[Luau language server](https://github.com/JohnnyMorganz/luau-lsp)
completes `ctx.` and flags a misspelled call. Moonglow's source has the
types of the API in
[`docs/plugins/types/moonglow.luau`](https://github.com/jadzziaa/moonglow-toolset/tree/develop/docs/plugins/types).
Put `moonglow.luau` in a folder named `types`. Beside `types`, make a
file named `.luaurc` with the alias below. Put your plugin in this
folder or a subfolder.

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

The manifest's `api` names the plugin API that the plugin was written
for. While the API is at 0.x, a new version may change it. Moonglow
accepts its current API version and earlier supported versions. It
reports an error if the manifest requires a newer version.
[`docs/plugins/CHANGES.md`](https://github.com/jadzziaa/moonglow-toolset/tree/develop/docs/plugins)
lists the changes of the API, with what a plugin has to change.
`mg.api` is the API version of the Moonglow that is running.

## Sharing

You share a plugin as an archive of its folder:

```text
mg plugin pack hello
```

This writes `example.hello-0.1.0.zip` (the plugin's id and version).
`-o FILE` gives it another name. The command checks the plugin first, as
`mg plugin check` does. It leaves out hidden files (`.git`, `.luaurc`).
The person who gets the file installs it with
**Plugins › Install Plugin from File**.

A zip made in any other way installs too, if it has what the installer
looks for:

- `plugin.cfg` at the top of the archive, or in the one folder at its
  top. This is what you get when you zip the folder. It is also what a
  repository's download gives when the plugin is at the top of the
  repository.
- Several plugins in one archive (since Moonglow 3.3.0). Each is in a
  folder at the top of the archive (`tags/plugin.cfg`,
  `names/plugin.cfg`), or in the folders of the one folder at its top (a
  repository's download of `plugins/tags`, `plugins/names`). Each has
  its own id. The installer installs each into its own folder. If one
  plugin is at fault, the installer refuses the archive. The archive can
  have at most 50 plugins, and at most 64 MB unpacked in all.
- At most 500 files and 16 MB unpacked for each plugin. A plugin is
  scripts and a little data.
- File names that every system can have: no `:`, `*`, `?`, `"`, `<`,
  `>`, or `|`. No name may end in a dot or a space. No name may be one of
  the device names of Windows (`aux.luau`). No two names may differ only
  in case.
- No links and nothing encrypted. Files are compressed in the usual way
  (deflate), or not at all.

The installer installs the plugin into a folder named by its `id`. Thus
keep `id` the same in every version, so that a new version replaces the
old one, and raise `version`. Say in the plugin's notes which Moonglow it
needs. Choose a license under which others can use it.

A program plugin goes in the same kind of archive. Installing it runs
nothing, and the plugin stays off. Moonglow asks the user about that
program alone, and asks again when its files, its version, its
interpreter, or its location change. A new version therefore asks again.
Say in the notes which interpreter the program needs. The archive does
not hold one.

### With a project

A team's plugin can come with the team's project instead. Its folder is
in the project's `plugins/` folder, committed with the rest. That folder
is beside `nasher.cfg`, or it is the folder that `moonglow.toml` names:
`[plugins] folder = "tools/plugins"`. Every builder who checks out the
project has the plugin, in step with the module, with nothing to install.
Moonglow asks each builder before the plugin runs: the first time, and
again whenever the plugin's files change. For a program plugin, the
question comes after the one for the project's scripts, and it is a
question of its own for each program ([Plugins](15-plugins.md#external-programs)). It keeps the answer in
Moonglow's own folder, never in the project
([Plugins](15-plugins.md#a-projects-own-plugins)). Thus a plugin cannot
come pre-allowed with the checkout. The plugin's `tests/` stay with it,
and a change to them does not ask anybody again.

In a build pipeline, nobody is asked.
`mg verify PROJECT --allow-project-plugins` runs the checks of every
script plugin of the project. It never runs a program. The builder who
runs the pipeline allows a project's program once with
`mg plugin allow PROJECT ID --external`. `mg plugin test plugins/NAME` runs a plugin's
tests. Keep the plugin's `id` the same. Give a version that you want
builders to see when Moonglow asks them.
