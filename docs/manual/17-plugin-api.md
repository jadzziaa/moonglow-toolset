---
type: Manual Page
title: Plugin API reference
description: Reference of the plugin API - mg, mg.nwsync (the module's NWSync content and its state), findings and their fixes (ctx.fix), exporters, importers, wizards, panels (their fields, and panels as pages of Properties) and layers (models added to an area's view), ctx.selection, ctx.open and ctx.values, ctx.event (the events, a resource's own around a save, objects placed or pasted, resources made, and what a handler may edit), ctx.module (its haks and where each is found), ctx.game, ctx.edit, ctx.hak, ctx.terrain, ctx.project (the claims table), logging, progress and UI (files and folders the user chooses, a status line), pictures, ctx.plugin, ctx.settings, Luau, limits and what the API does not have yet, including the external program protocol. Includes JSON-RPC calls, values and limits for external programs.
tags: [manual, plugins, api]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-21T11:44:59Z }
sources:
  - { id: preview-api, resource: crates/mg-plugin/src/preview.rs }
  - { id: preview-host, resource: crates/mg-ui/src/preview_values/mod.rs }
  - { id: preview-cache, resource: crates/mg-ui/src/preview_values/cache.rs }
  - { id: preview-example, resource: docs/plugins/examples/shape-preview/main.luau }
---

# Plugin API reference

This chapter lists everything that a plugin's code can use, for plugin
API 0.18. The API is experimental. A later release may change it. The
API's [change list](https://github.com/jadzziaa/moonglow-toolset/tree/develop/docs/plugins)
lists each change.
[Writing plugins](16-writing-plugins.md) tells how plugins work and how
to write one.

A plugin whose code is a program of its own (since API 0.17) does not use
`require`. It calls the names of this chapter as JSON messages. The
[Programs](#programs) section tells how.

A plugin's script gets the API with `require("@moonglow")`. This chapter
calls the API `mg`. The script registers handlers. A handler gets a
context (`ctx`) for the job that it runs for. If this chapter writes a
call with a colon, make the call with a colon (`ctx.module:gff(name)`).
If it writes a call with a dot, make the call with a dot. You may leave
out an argument with `?`.

Every function raises an error when it cannot do what it is asked. For
example: there is no such resource, a path leads nowhere, or a value
does not fit. An error that `pcall` does not catch ends the job. A
command then changes nothing, and Moonglow reports a check as failed.

## `mg`

| | |
| --- | --- |
| `mg.api` | The running version of Moonglow gives its plugin API as text, currently `"0.18"`. |
| `mg.command(id, handler)` | Registers the function for the command that the manifest declares as `id`. `handler(ctx)` makes its edits with `ctx.edit`. It may return what Undo calls the change, as `{ label = "…" }` or as the text alone. If it does not, Undo uses the command's title. |
| `mg.check(id, handler)` | Registers the function for the check that the manifest declares as `id`. `handler(ctx)` returns a list of findings (below), or nothing for no findings. A check that edits fails. |
| `mg.on(id, handler)` | Registers the function for the event that the manifest declares as `id` (`[event]`, with its `on` one of the events of [`ctx.event`](#ctxevent)). Moonglow calls `handler(ctx)` when the event happens, in the same way as a command's handler, with what happened as `ctx.event`. This gives `ctx.event.name`, and what the event is about. The handler may return what Undo calls its change. |
| `mg.exporter(id, handler)` | Registers the exporter that the manifest declares as `id` (`[exporter]`; since API 0.6). `handler(ctx, out)` writes with `out` (below), and only reads the module. It may return text, which the log shows. |
| `mg.importer(id, handler)` | Registers the importer that the manifest declares as `id` (`[importer]`; since API 0.6). `handler(ctx, source)` reads `source`: the `file` or the `folder` that the user chose (as `ctx.ui:open_file` and `ctx.ui:open_folder` give them). It edits with `ctx.edit`. It may return what Undo calls the change. If it does not, Undo uses "Import" and the importer's title. |
| `mg.wizard(id, wizard)` | Registers the wizard that the manifest declares as `id` (`[wizard]`; since API 0.6). `wizard` is `{ pages = { … }, finish = function(ctx, answers) … end }` (below). `finish` makes the edits. It may return what Undo calls them. If it does not, Undo uses the wizard's title. |
| `mg.panel(id, handler)` | Registers the panel that the manifest declares as `id` (`[panel]`; since API 0.6). `handler(ctx)` returns what the panel shows, as a list of elements (below). It only reads. |
| `mg.layer(id, handler)` | Registers the layer that the manifest declares as `id` (`[layer]`; since API 0.12). `handler(ctx, area)` gets the resref of an area. It returns what the area's view draws in addition, as a list of entries ([below](#layers)). It only reads. |
| `mg.preview(id, handler)` | Registers the one `[preview]` declared by a Luau plugin (API 0.18). `handler(ctx, target)` returns [material values](#material-previews) for one blueprint or placed object. |
| `mg.image(bytes, kind?)` | A decoded picture, as an `image` (below). It can be a PNG, a TGA, or a DDS. Moonglow tells them apart by how the bytes start, or by `kind` (`"png"`, `"tga"`, `"dds"`). |
| `mg.twoda` | Makes, reads, and writes 2DAs: `parse(bytes)`, `new(columns)`, and `kinds(name)` (below). |
| `mg.tlk` | Makes, reads, and writes talk tables: `parse(bytes)` and `new()` (below). |
| `mg.path(struct)` | Where a struct read with `gff` is, as a path for `ctx.edit`: `""` for the root, or for example `"/ClassList[0]"`. Nil for a table that is not such a struct. |
| `mg.struct_id(struct)` | The id of a struct (since Moonglow 2.2.0). For a struct read with `gff`, Moonglow keeps the id beside its table, as it keeps its path, and never among its fields. The id of an equipped item is its slot (`Equip_ItemList`). For a struct read with `raw`, the id is its `__struct_id`. Nil for a table that is neither. |
| `mg.vars` | The variables that the module's project describes (in its `variables.toml`): `describe(name)` and `described()` (below; since Moonglow 2.13.0). |
| `mg.nwsync` | The module's NWSync content: `status()` tells whether the module's haks come from an NWSync server, and the state of that content (below; since API 0.11). |

You register an id once. These are faults, and `mg plugin check` reports
them: to register an id that the manifest does not declare, and to not
register an id that the manifest declares.

A **finding** is a table:

| Field | |
| --- | --- |
| `resource` | The resource at fault, `name.ext`. Needed. |
| `message` | What is wrong. Needed. |
| `at` | Where in the resource the fault is: a field, a row. |
| `severity` | `"warning"` or `"error"`. If you leave it out, it is the check's severity, from the manifest. |
| `fix` | The finding's fix, made with `ctx.fix` (below; since API 0.4). Moonglow offers it beside the finding in the log, where Verify Module writes it (and in Problems). Moonglow makes the fix only when the user asks. |

### `mg.vars`

These are the [described variables](03-modules.md#described-variables)
of the module's project, as the Variables window and `mg vars` read them
(since Moonglow 2.13.0). `mg.vars.describe(name)` is the description of a
variable with that name. It is the description of that exact name. If
there is none, it is the description of the first pattern that takes the
name. Both the name and the pattern match only in their own case, as the game tells names apart. `mg.vars.describe(name)` is nil where no description names
the variable. `mg.vars.described()` is every description, in the file's
order. A description is a table:

| Field | |
| --- | --- |
| `name` | The name that it describes, or its pattern (`tdod_rental_*`). |
| `pattern` | Whether it is a pattern. |
| `file`, `line` | Where the description is written: `variables.toml` (or the own file of a `.mod`, `krezk.variables.toml`), and its line. |
| `type` | `"int"`, `"bool"` (since API 0.15: an Int of 0 or 1), `"float"`, `"string"`, `"object"`, or `"location"`. Nil for any type. |
| `on` | What the variable goes on: a list of kinds (`"placeable"`, `"area"`, `"module"`…). Empty for anything. |
| `help` | Its help, or nil. |
| `values` | Its values, each `{ value, note }`. These are the values written, the constants of a script, and the rows of a table. They are read as the Variables window reads them (from the project's scripts and tables, the module's, and the game's). |
| `rows` | For an Int whose values are the rows of a table: how many rows the table has. Else nil. |
| `problem` | What part of its values could not be read (a script or a table that is not there), or nil. |
| `other` | A value of the builder's own is correct too. |
| `min`, `max` | Its bounds, or nil. |
| `runtime` | The scripts set it while the server runs. It is never kept in a file. |
| `requires` | The variables that it needs beside it on the same object: a list of names. Empty for none. |
| `default` | The value that the scripts use where it is not set, as text, or nil. |
| `form` | The variable has a field on the Project Variables page of Properties (since API 0.15). |
| `tag` | For a String that is a tag: the kind of object whose tag it is (`"waypoint"`, `"area"`…), or nil (since API 0.15). |
| `resref` | For a String that names a resource: the resource type, as its file ends (`"dlg"`, `"nss"`…), or nil (since API 0.15). |
| `label` | The name of its field on the Project Variables page, or nil for the variable's own name (since API 0.15). |

### `mg.nwsync`

This tells whether the module's haks and talk table come from an NWSync
server (the `[nwsync] source` of its project;
[NWSync content instead of
haks](09-build-and-test.md#nwsync-content-instead-of-haks)), and the
state of that content (since API 0.11). `mg.nwsync.status()` is a table
of what is known about that content when the job began. It is nil where
the module's project names no NWSync source. To make the table, Moonglow
reads nothing from disk and asks no server. The table is what the window
already knows (what the NWSync Content window shows), so it costs nothing
to call. It never holds the sign-in to a private server. It only tells
whether there is one. The table:

| Field | |
| --- | --- |
| `off` | True where your own `.moonglow/user.toml` turns off the team's server (`source = ""`). Then the haks are read from disk, `source` is the team's server, and the other fields are empty, false, or nil. |
| `source` | The server's address (`"https://nwsync.example.org"`), or a repository folder as a `file://` address, as the project names it. |
| `signed_in` | Whether a sign-in for this source is set (a token, or a user and a password, in `.moonglow/user.toml`). The sign-in itself is never given. |
| `manifest` | The SHA-1 of the manifest in the game data, as 40 hexadecimal digits. Nil where there is none (none downloaded yet, or no game data). |
| `from` | Where that manifest was read from: `"cache"` (Moonglow's cache) or `"game_storage"` (the game's own NWSync storage), as `mg nwsync-status --json` names it. Nil without a manifest. |
| `arrived` | When the manifest came here, in seconds since 1970 (UTC; `os.date` reads it). This is the time that the game registered it, or the time that Moonglow's cache kept it. Your files that are newer than this time are used over the manifest. Nil where neither says, or without a manifest. |
| `resources` | How many resources the manifest's layer holds. Nil without a manifest. |
| `haks` | The module's haks that are not on disk and that the manifest holds, by name, in the module's order (from 1). |
| `by_origins` | Whether the server's origins file said which haks the manifest holds. False where the server publishes no origins file. Then Moonglow takes every hak that is not on disk to be in the manifest. |
| `haks_missing` | The module's haks that are neither on disk nor in the manifest (by its origins file). They are missing, as the log says. |
| `newer_on_disk` | Your files on disk that are newer than the manifest, and are used over it, by their file names: `"castle.hak"`, `"world.tlk"`. |
| `survey` | How much of the manifest's data is here, as the NWSync Content window found it when it last looked. Nil until that window has looked. It has `resources`, `data_files`, `in_game_storage`, `in_cache`, `missing` (the data files not downloaded yet), and `missing_bytes`, named as the `survey` of `mg nwsync-status --json` names them. |
| `syncing` | Whether a Sync is in progress. |
| `cleaning` | Whether a clean-up of the cache (or the look at what it would remove) is in progress. |

The table is a copy. It does not change while the job runs. If a Sync
ends meanwhile, the next job sees that. With `mg plugin run`, the
manifest is the one that `mg` puts into the game data. This applies also
where `mg` finds no game installation, because the manifest is read from
the game's storage in the user folder, or from Moonglow's cache. Neither
of them needs the game. With `mg plugin run`, `survey` is nil, and
nothing is in progress.

```lua
local s = mg.nwsync.status()
if s == nil then
  ctx.log:info("The module's haks don't come from NWSync")
elseif s.off then
  ctx.log:info(`NWSync is turned off for you: {s.source}`)
elseif s.manifest == nil then
  ctx.log:warn(`No manifest of {s.source} is here yet: sync it in Build › NWSync Content`)
else
  ctx.log:info(`Manifest {string.sub(s.manifest, 1, 8)}, {s.resources} resources, from {s.from}`)
  for _, file in s.newer_on_disk do
    ctx.log:info(`{file} on disk is newer than the manifest: used over it`)
  end
  if s.survey and s.survey.missing > 0 then
    ctx.log:warn(`{s.survey.missing} data files are not downloaded yet`)
  end
  if s.syncing then
    ctx.log:info("A Sync is under way")
  end
end
```

### `ctx.fix`

The handler of a check gets `ctx.fix` too. So does a `resource-saving`
handler, whose warnings and refusals may carry a fix (since API 0.4).
The handlers of a command and of other events do not get it.

| | |
| --- | --- |
| `ctx.fix(label, asks?)` | A fix to give a finding (`fix = …`), or a warning or a refusal of a save (`ctx.event:warn(text, fix)`). `label` is what the fix's button says ("Upper-case this tag"). Call it with a dot. With `asks` (for a finding only; since API 0.5), `{ command = "retag", on = s? }`, it is a fix that asks. Its button runs the plugin's command `command` (one that its manifest declares) on `on`. `on` is an entry with `resource` and `path`, as an entry of `ctx.selection` has. If you leave it out, the command runs on the finding's resource. The command's form asks what the command needs. A fix that asks records no edits. |
| `fix.label` | The fix's label. |
| `fix:set`, `fix:remove`, `fix:insert`, `fix:remove_item`, `fix:write`, `fix:write_bytes`, `fix:write_gff`, `fix:delete` | As the methods of `ctx.edit` (below), with the same arguments. Each records an edit of the fix. Nothing is changed. The user makes the fix (with the button of Verify, or `mg verify --fix`), as one step of Undo named by its label. |

Each fix starts from the module as the check reads it, and its edits
apply only to the fix. The check's reads (`ctx.module`) and the other
fixes do not see them. The later edits of a fix see its earlier edits. A
fix with no edits is no fix. Moonglow makes a fix only while the
resources that it changes are as the check read them, or were changed
since only by fixes of the same Verify that set fields. Otherwise,
Moonglow tells the user to verify again. A fix that edits asks the user
nothing. A fix that asks runs a command. The command's edits are their
own step of Undo, as the edits of a command are (since API 0.5). Undo of
a fix offers its button again (since Moonglow 3.3.0).

### Typed values

A typed value is a value with its type. Use one for a field that has no
type yet, or wherever you write a typed value (a list's item, a whole
GFF). Each function returns `{ type = "…", value = … }`, the form that
`mg gff` writes.

| | Type | Takes |
| --- | --- | --- |
| `mg.byte(n)` | `byte` | 0 to 255 |
| `mg.char(n)` | `char` | -128 to 127 |
| `mg.word(n)` | `word` | 0 to 65,535 |
| `mg.short(n)` | `short` | -32,768 to 32,767 |
| `mg.dword(n)` | `dword` | 0 to 4,294,967,295 |
| `mg.int(n)` | `int` | -2,147,483,648 to 2,147,483,647 |
| `mg.dword64(n)` | `dword64` | 0 to 2⁶⁴-1 |
| `mg.int64(n)` | `int64` | -2⁶³ to 2⁶³-1 |
| `mg.float(n)` | `float` | a number |
| `mg.double(n)` | `double` | a number |
| `mg.string(text)` | `cexostring` | text |
| `mg.resref(name)` | `resref` | the name of a resource, up to 16 characters |
| `mg.locstring(text)` | `cexolocstring` | text, or a table of texts |

- A Luau number holds whole numbers exactly only up to 2⁵³. Give a
  larger `dword64` or `int64` as text
  (`mg.dword64("18446744073709551615")`).
- Give the name of a resource without its extension.
- `mg.locstring` takes text (the English text), or a table of texts by
  language number with `strref`. This is the shape in which `gff` reads
  one.
- There is no function for a struct, a list, or a `void` (bytes). Write
  those as tables: `{ type = "list", value = { … } }`,
  `{ type = "struct", value = { … }, __struct_id = 0 }`.

## Exporters, importers, wizards and panels

A plugin may add these things in addition to commands, checks, and
events (since API 0.6).
[Writing plugins](16-writing-plugins.md#exporters-and-importers) shows
each in an example. Each handler gets `ctx` as the handler of a command
does, with what is selected and what is open.

An **exporter** runs when the user chooses its entry of File › Export.
Before it runs, the user chooses where it writes, in the save dialog.
For an exporter whose manifest says `to = "folder"`, the user chooses in
the folder dialog. That choice is the user's permission, and Moonglow
asks nothing more about it. The exporter's `out`:

| | |
| --- | --- |
| `out.name` | The name of the file, or of the folder, that the user chose. |
| `out:write(bytes)` | For a file: the whole file. A second call replaces what the first call gave. For a folder, `out:write(name, bytes)`: a file of the folder, by name. The name is a name alone, not a path, and it cannot begin with a dot. The file replaces a file of that name there. |

Moonglow writes what the exporter wrote when the handler has returned.
If the handler fails, Moonglow does not write it. An exporter only reads.
An exporter that edits the module, writes a hak, or writes into another
folder fails. Undo has nothing to take back, because the module does not
change, and the files are not the module's. An exporter whose manifest
says what it is `for` exports what is selected (`ctx.selection`).
Moonglow offers it only when everything that is selected is of those
kinds.

An **importer** runs when the user chooses its entry of File › Import.
Before it runs, the user chooses what it reads. This is a file with one
of the `extensions` that its manifest names, or, with `from = "folder"`,
a folder. Moonglow refuses a file of another kind before the importer's
code runs. The importer's edits are one step of Undo. A hak that it
writes (`ctx.hak`, `folder:to_hak`) goes with them, as for a command.

A **wizard** asks its `pages` one at a time, in the window of its job.
Each page has **< Back** (grayed on the first page), **Next >** (on the
last page, **Finish**), and **Cancel**. A page is a table, or a function
`(ctx,
answers) -> page?` that makes a page from what was answered so far. If
the function returns nil, the wizard skips the page. Where every page
after the one shown is skipped, the Next of the page shown finishes. A
page:

| Field | |
| --- | --- |
| `id` | The page's name, for the errors. |
| `title` | What the page is called, above it. If you leave it out, the wizard's title. |
| `text` | What the page says above its fields. |
| `fields` | The page's fields, as a form's fields (`ctx.ui:form`). |
| `check` | `function(ctx, answers)`, called on Next. If it returns text, the text is what is wrong, and the page stays with that text shown. If it returns nil, the wizard goes on. |

`answers` is one table of the values of every page, by field id. Thus
the id of each field must be its own across the pages. An id on two
pages is an error. Back keeps what was typed: a page shown again starts
with what was given on it. The pages, their functions, and their checks
only read. One that edits fails. `finish(ctx, answers)` edits, as a
command does, and all of its edits are one step of Undo. Cancel, or
closing the window, makes nothing.

A **panel** is a tab of its own, or a window, as Options › General ›
Open editors says. Plugins › Panels shows it. It shows what its handler
returns: a list of elements. Each element is a table with its `type`, or
text alone (a `text`). Moonglow draws the elements. The panel never
draws.

| Element | Fields |
| --- | --- |
| `heading` | `text` |
| `text` | `text`; `weak` (true: of less weight) or `color` (`"warning"`, `"error"`) |
| `value` | `label` and `text`, shown side by side (`Areas` `12`) |
| `separator` | none |
| `button` | `text`, `hint`, `command` (one of the plugin's commands, by its id), and `on` (an entry, or a list of entries; if you leave it out, what is selected when the user clicks the button) |
| `list` | `items`: each is text, or a table with `text`, `hint`, `open` (an entry: a click opens it, an object in its area, a resource in its editor), and `command` and `on` (a click runs the command) |
| `field` | A form's field (since API 0.9): `id`, `label`, `kind` (`"text"`, `"number"`, `"check"`, `"choice"`, or `"color"`, as the `type` of a form's field), `value` (what it shows), `min`, `max`, `choices`, `variable` (as a form's), and `command` (one of the plugin's commands, which runs when the user sets the field) |

An entry is as `ctx.selection` has one (`{ resource = "tavern.git",
path = "/Creature List[0]" }`), or its text (`"tavern.git/Creature
List[0]"`, `"guard.utc"`). An entry is a place in the module as the
handler read it. A button or an item can name such a place (`on`,
`open`). If the user clicks it after the module changed and before the
panel was drawn again, it does nothing, because the object at that place
may be another object by then. The log says so, and Moonglow draws the
panel again. A panel that names places says `refresh = "edits"` in its
manifest, so that it is seldom out of date.

A panel's **field** stays as the user leaves it. Moonglow keeps its
value, by its id, across the runs of the handler. The handler can give a
`value` that is not the one that it gave the last time (for example, the
tint of another placeable that is now selected). Then the field takes
that value. Otherwise, what the user set stays. (The `value` of a panel
field does the job of a form's `default`. A field that is given a
`default` is an error.) The id of each field must be its own in the
panel. A field with a `command` runs that command when the user sets the
field to another value:

- a color, when its picker closes (or when a color is pasted on its
  swatch);
- text, when the user leaves the field (or presses Enter);
- a number, when the user releases it;
- a check or a choice, at once.

Typing in the [Filter field](#ctxlog-ctxprogress-ctxui) of a choice
does not run its command. The command runs when the user selects a
different option.

The command runs as the command of a button does, on what was selected
when the user began to use the field. It is one step of Undo. The
`variable` of a color field draws the color on the selected placed
objects while its picker is open, as a form's color field does. Nothing
is set until the field's command sets it. Every command that the panel
runs (the command of a button, of a list item, or of a field) gets the
values of all the panel's fields in `ctx.values`, by field id, as the
values of a form come back.

```lua
mg.panel("tint", function(ctx)
  return {
    { type = "field", kind = "color", id = "tint", label = "Tint",
      value = "#2a4d8f", variable = "tdod_tint", command = "set-tint" },
  }
end)

mg.command("set-tint", function(ctx)
  local tint = ctx.values.tint   -- "#rrggbb"; nil when not run from the panel
end)
```

The handler runs:

- when the panel opens;
- when the user uses its **Refresh**;
- after a job of its plugin's ends (a command, an import, a wizard);
- as its manifest's `refresh` says: after each change of the module
  (`"edits"`: an edit, Undo, Redo), and when what is selected changes
  (`"selection"`). For edits one after another, such as the steps of a
  drag, Moonglow draws the panel once, when they have stopped for 200
  milliseconds.

The handler runs beside the window, not in a frame. The panel shows what
the handler returned last until the next run is done, one render at a
time. A panel only reads:

- Nothing is asked: `ctx.ui:confirm` is false, a form is nil, and no
  file is given.
- It cannot set a setting or write outside the module.
- What it logs goes nowhere.

Its buttons run commands, which ask and edit as commands do. The handler
has 250 milliseconds. Past that time, Moonglow stops it, and the panel
says so. A panel shows at most 2,000 elements (each item of a list
counts) and 1,000 characters for each text. Moonglow cuts the rest, and
the panel says so. A panel is not in `mg`, because `mg` has no window to
show it in. A plugin's own tests hold what the panel shows (`shows`; a
field's text is its label and the value that it is given,
`Tint: #2a4d8f`). They give a command the values that a panel would give
(`values`). The example `tint-panel` (in `docs/plugins/examples`) is a
panel whose color field follows the selected placeable and sets its
tint.

A panel with `place = "properties"` in its manifest is a **page of
Properties** (since API 0.15), for the kinds of object that its `for`
names. Its handler gets what the Properties show as `ctx.selection`,
and the first of them as `ctx.open` (with `together` for several
objects edited together). It runs as a panel with `refresh = "edits"`
runs, and also when the page shows other objects. The commands of its
fields and buttons run on what the page shows, with the same `ctx.open`.
An error, or a run past 250 milliseconds, shows in place of the page's
elements.

### Layers

A **layer** (since API 0.12) adds models to an area's view. Its handler
returns a list of entries. Each entry is a table:

| Field | |
| --- | --- |
| `model` | A model, by its resref. |
| `vfx` | In place of `model`: a row of `visualeffects.2da`. On an object, the row's models hang where the game's effect hangs them. At a point, the row must have one model. |
| `at` | Where the model is: `{ x, y, z }` in the area, in meters (`z` is 0 if you leave it out). |
| `on` | In place of `at`: a placed object of the area, as a `ctx.selection` entry or its text (`"tavern.git/Placeable List[0]"`). The model stands there, turned as the object is turned. |
| `turn` | Degrees, counterclockwise, added to the object's facing (0 if you leave it out). |
| `scale` | More than 0, up to 20 (1 if you leave it out). |
| `offset` | `{ x, y, z }` in meters, along the object's own sides (none if you leave it out). |

The handler runs when the area opens and after a job of its plugin's
ends. With `refresh = "edits"`, it also runs after each change of the
module, once edits have stopped for 200 milliseconds. It runs beside the
window. It runs once for an area, however many views show the area. The
view draws what the handler returned last until the next run is done.
The handler has 250 milliseconds. Past that time, Moonglow stops it, the
last list stays, and the bar over the view says so.

Moonglow draws a layer while its plugin is enabled. The bar over the
view says what is drawn, and it has a **Show** that hides the layer. A
layer only reads, as a panel does. Nothing of a layer is the module's.
It is not picked, listed in the Outliner, walked on, on the minimap,
checked, saved, or undone. Of the layer's models, the view draws the
meshes, standing still: no lights, animation, particles, or grass.
Moonglow does not promise how the game lights the same model.

Moonglow leaves out an entry that cannot be used, and names it in the
log. For example: a point farther than 10 km, a scale out of range, a
name that no resource can have, or an object that is not there.

A layer has at most 250 entries. The layers of an area together draw at
most 500 models (each model of a row counts) and 250,000 triangles. They
are counted in the order of the plugins and of the entries. Moonglow
leaves out the rest, each entry whole. The bar and the log name the
limit and the count: `50 of 300
left out: a layer has at most 250 entries`. From the area's first entry
that does not fit, Moonglow draws nothing after it. A layer that
**Show** hides still counts. A list that the handler returns again takes
the place of the list before.

When you choose a model, try the layer with **Shaders** both on and
off. The cost depends on the meshes and on how many Moonglow can
draw together. In a December 2026 test on a Radeon RX 6950 XT,
500 goblins and 500 tiles each added 10,000 meshes. With **Shaders**
on, the tiles added about a third more CPU time than the goblins.
A view can fall below 144 frames a second even within the limits.

## Material previews

Since API 0.18, a Luau plugin may declare one
[`[preview]`](16-writing-plugins.md#material-previews). It registers one
function with the same id using `mg.preview(id, handler)`. Moonglow calls
it for creatures, doors, items and nonstatic placeables of the declared
kinds, including objects outside the selection. It runs for area views
and blueprint and instance previews with **Shaders** on. A fallback
shader cannot display custom parameters.

### What a preview can read

The handler receives two frozen tables. Their contents are read-only all
the way down. The first, `ctx`, has just two members.

- `ctx.settings` has the plugin's declared settings by id, with defaults
  for unset values. There is no setter.
- `ctx.game:table(name)` reads a 2DA by bare name in the active resource
  order. It gives `rows`, `columns` and `:get(row, column)` as for a
  [2DA](#ctxgame). Rows start at zero. A missing cell gives nil.
  A missing or unreadable table raises an error. Use `pcall` if the
  table is optional. Moonglow tracks the lookup even on a miss.

The second table, `target`, identifies the object being drawn.

- `target.kind` is `"creature"`, `"door"`, `"item"` or `"placeable"`.
- `target.source` is `"blueprint"` or `"instance"`. A blueprint's
  `target.resource` is its file name, such as `"guard.utc"`, and
  `target.area` is nil. For a placed object they are the area's GIT
  file name and resref, such as `"gate.git"` and `"gate"`.
- `target.selected` is a boolean.
- `target.fields` holds this object's [plain GFF values](#plain-values),
  including lists and nested structs. It carries no editing paths.

The entry script, imports and handler all run with the same restrictions.
`require("@moonglow")` gives `mg.api` and the registration functions.
Other handlers can register, but Moonglow calls only the preview.
There is no `print`, log, prompt, project access, module reader or editor.

### What to return

Return one array of up to 64 records, numbered from 1 with no gaps.
An empty array `{}` withdraws this provider's values. Each record has
exactly three keys.

1. Give `material`, a bare MTR name of 1 to 16 ASCII letters, digits,
   underscores or hyphens, or give `all = true`.
2. Give `name`, the parameter name in 1 to 128 UTF-8 bytes, without
   control characters or leading or trailing whitespace.
3. Give `int`, a whole number from −2147483648 through 2147483647, or
   `float`, an array of exactly four finite numbers in the 32-bit float
   range. A scalar float uniform reads the first component.

Strings do not count as numbers. A malformed record invalidates the
whole result. See [the example](16-writing-plugins.md#material-previews).

### How the view uses the values

The ordinary material values, including saved `ShaderParams`, come first.
Providers follow in ascending plugin id order, each in the order of its
rows. The last matching row wins. Material and parameter names ignore
ASCII case. A named row can supply a parameter missing from the MTR.
An `all` row applies only to materials that originally declare the
parameter, even if an earlier row added it elsewhere.

A creature's values do not carry over to its equipment. An item viewed
on its own gets its own values. A preview changes only the drawing.
Saving, exporting, Undo, collision and the game keep their usual behavior.
It has no effect on raw models, palette thumbnails or command-line renders.

Each call runs in a fresh sandbox. The time budget is 50 milliseconds
from loading the entry through validation of the result. The 8 MiB budget
covers Luau and estimates for source, the field snapshot, settings, table
bytes and parsed cells, and the returned values. Each lookup counts again,
up to 64 per call including misses. A snapshot can have up to 64 levels of
child structs. A failed or canceled call contributes no values.

### When the handler runs

Views of the same object share the result. Editing its fields, changing
its selection, or editing a 2DA the handler read refreshes the preview.
This includes Undo and Redo. Changing plugin settings, reloading plugins
or changing the resource order can also refresh it. Redrawing an unchanged
object does not run the handler again.

Moonglow runs one preview job at a time outside the drawing thread. It
queues up to 256 jobs and keeps up to 4,096 results across plugins and
objects, with a 32 MiB cache budget. Model views, selected objects and
objects in sight get priority. While a result is pending, deferred or
unavailable, the view uses the object's usual appearance with any other
current results. See [Shader values in previews](15-plugins.md#shader-values-in-previews)
to check the status or retry a failure.

## `ctx.selection`, `ctx.open`

These tell what a command was run on, and what is open in the window
(since API 0.4). The plugin reads them as it reads `ctx.module`, and
Moonglow asks nothing. They only say which of the module's objects the
user means, and a plugin reads the whole module anyway.

| | |
| --- | --- |
| `ctx.selection` | What the command is run on: a list of entries (below), from 1. From a right-click menu (for a command whose manifest says what it is `for`), it is what the menu was opened on. That can be: the objects selected in the area view (a right-click on an object selects it, as for every command of that menu); the blueprints chosen in a palette (Ctrl+click chooses several); the object or blueprint of a row of the module tree (or of each of the rows chosen); an area; the tiles selected in an area's view (since API 0.5); every blueprint of a palette's category, or every resource of a group of the module tree (since 0.5); what a Properties window edits (from its tab's menu; since 0.5); the open script (from the script editor's menu; since 0.5); or what a row of Find References or of Advanced Search is on (the checked rows, if the row is one of them; since 0.5). From the Plugins menu, Quick Open, or a key, it is what is chosen in the pane that was clicked last. That pane is the module tree, a palette, or an area's view (its objects, or in tile mode its tiles; since 0.5). An editor can bring a panel to the docks of the main window, or to the panes of its own window where it floats. Such a panel counts as that editor's pane. The Palette panel and the Preview panel count as the palette's pane. The other panels of an area count as the area's view. A press in a panel of an editor with no pane of its own leaves the pane as it was. If nothing is chosen there, it is the objects selected in the area view in front. If there are none, it is the blueprints selected in the palette. Else it is none. It is empty in a check and in the handler of an event. |
| `ctx.values` | The values of the fields of the panel that the command was run from (the command of a button, a list item, or a field; since API 0.9), by field id, as the values of a form come back. A value is text, a number, true or false, the text of a choice, or a color as `"#rrggbb"`. It is an empty table for a command run from anywhere else (a menu, a key, a fix, `mg plugin run`), and in every other handler. |
| `ctx.open` | The area or the editor in front (in the middle of the window, or in the pane with the focus), as an entry. It is nil if there is none. An area's view and its Properties are the area. The Properties section of the Right Dock beside it is the area too (what that section shows is `ctx.selection`), except for a page of Properties that a plugin adds (since API 0.15), whose `ctx.open` is the object that the page shows. The Properties of an object or of a blueprint are the object or the blueprint. Another editor is its resource, with its type as `kind` (`"nss"`, `"dlg"`). The resource browser can open a copy as one layer has it (an overridden copy, read-only). Such a copy is that resource, with its type as `kind`, and its `layer`. If several things are edited together in one Properties window, it is the first, with `together` that lists them all (since API 0.5). |

An entry:

| Field | |
| --- | --- |
| `selected.kind` | What the entry is: `"creature"`, `"door"`, `"encounter"`, `"item"`, `"placeable"`, `"sound"`, `"store"`, `"trigger"`, or `"waypoint"` (placed, or a blueprint), `"area"`, `"tile"` (since API 0.5), or the type of another resource (`"nss"`). |
| `selected.resource` | The resource that the entry is in. For a placed object, it is the GIT of its area (`"tavern.git"`). For a blueprint, it is the blueprint (`"guard.utc"`). For an area, it is its ARE (`"tavern.are"`). |
| `selected.path` | Where the entry is in the resource (see [Paths](#paths)): `"/Placeable List[3]"` for a placed object, and `""` for an entry that is the resource's root. A field of it is `s.path .. "/Tag"`, and `ctx.module:raw(s.resource, s.path)` reads it. |
| `selected.blueprint` | True for a blueprint. False for a placed object and for an area. |
| `selected.module` | Whether the entry is the module's. It is false for a blueprint of the game's (of a standard palette), which `ctx.game` reads and no edit can change. |
| `selected.area` | The resref of the area, for a placed object and for an area. Else nil. |
| `selected.index` | The place of a placed object in its list, or of a tile in the `Tile_List` of its area, from 0 as in its path. Else nil. |
| `selected.x`, `selected.y` | The column and the row of a tile, from 0 at the area's south-west, as `ctx.terrain` counts cells (since API 0.5). Else nil. |
| `selected.together` | For a `ctx.open` that is edited together with others in one Properties window: every one of them as an entry, itself first (since API 0.5). Else nil. |
| `selected.tag` | Its tag, as the job's copy of the module has it (nil if it has none). |
| `selected.resref` | The resref of a blueprint or of an area. For a placed object, the blueprint that it was made from (its `TemplateResRef`). |
| `selected.layer` | For the copy of a layer (`ctx.open` only), the layer's label, by which `ctx.game:bytes(s.resource, s.layer)` reads it. Else nil. Its `module` is false, and its `tag` is the tag of that copy. |

The entries are what was selected when the job began. The job's own
edits do not change them. For example, if `ctx.edit:remove_item` deletes
a placed object, the objects after it move one place lower in their
list, but the entries do not change.

## `ctx.event`

This is what happened, in the handler of an event (`mg.on`). The
`[event]` of the manifest names the event (`on`). It may make the event
narrower:

- `types`, for the events of a save: the types of resource (`"are, git"`);
- `for`, for objects placed or pasted and for resources made: kinds of
  object, or `area` (as the `for` of a command).

Moonglow does not call a handler for what it is not for. If no handler of the plugin is for what happened, none of the plugin's code runs.

| Event | When | Called | Its edits |
| --- | --- | --- | --- |
| `module-opened` | a module is opened (the project-open hook) | once | one step of Undo, after |
| `module-saved` | the module was saved | once | one step of Undo, after the save (the module has unsaved changes again) |
| `resource-saving` (0.4) | a save is about to write | for each resource that the save writes | none: the handler warns, refuses, or offers fixes |
| `resource-saved` (0.4) | a save wrote | for each resource that the save wrote | none |
| `object-placed` (0.4) | objects are placed in an area: from a palette, the Placeable Gallery, a light, Create Waypoint, or the store of Setup Store | once | in the placing's own step of Undo |
| `object-pasted` (0.4) | objects are pasted into an area (a prefab too) | once | in the paste's own step of Undo |
| `resource-created` (0.4) | resources are made by: a wizard (area, creature, item, placeable, door…, and since Moonglow 3.3.0 the Script Wizard); Add to Palette; Setup Store; a copy (Edit Copy… in the module tree or a palette); and since 3.3.0 New Script, a new NUI window, and an import (Import, a NUI window imported) | for each resource made | in the making's own step of Undo |

| | |
| --- | --- |
| `ctx.event.name` | The event's name (`"resource-saving"`). |
| `ctx.event.resources` | For `module-saved`: the names of the resources that are not as they were at the last save (or as they were when the module was opened). For `resource-saving` and `resource-saved`: every resource that the save writes. |
| `ctx.event.resource` | The resource that the handler is called for (`"tavern.are"`): of a save, or made. |
| `ctx.event.kind` | What that resource is: `"area"`, `"creature"`… (as the `kind` of a selection). Else its type (`"nss"`, `"dlg"`). |
| `ctx.event.old` | For a save: the resource as it was. A GFF is given as plain values (as `ctx.module:gff` reads one), and another resource as text. It is nil for a resource that the save writes for the first time. "As it was" means as its file was last read or saved. For a module kept in one file, it means as the resource was when the module was last saved or opened. Moonglow reads it when the handler first uses it. |
| `ctx.event.new` | For a save: the resource as the save writes it (the unsaved text of the script editors too), in the same forms. It is nil for a resource that the save deletes. `ctx.module` reads the whole module in the same way. |
| `ctx.event.changed` | For a save: for a GFF that was there and still is, what differs, as lines (`/Tag: cexostring "TAVERN" != cexostring "INN"`, at most 100). For a script or another text (since Moonglow 3.3.0), the lines between the lines at the start and at the end that are the same. Each line is given as taken out or put in, by its number (`3: -     int a = 1;`, `3: +     int a = 2;`, at most 100). Else nil. |
| `ctx.event.made` | For `resource-created`: every resource that the user's action made (an area by its ARE, a script by its source). |
| `ctx.event.objects` | For `object-placed` and `object-pasted`: the objects (of the kinds that `for` names). Each is an entry as in `ctx.selection` (`resource`, `path`, `kind`, `index`, `tag`, `resref`…). |
| `ctx.event.area` | The resref of the objects' area. |
| `ctx.event.by` | What made the objects or the resources: `"wizard"`, `"add-to-palette"`, `"setup-store"`, `"copy"`, `"new-script"`, `"new-nui"`, `"import"`, `"palette"`, `"gallery"`, `"light"`, `"create-waypoint"`, or `"paste"`. |
| `ctx.event:warn(text, fix?)` | For `resource-saving`: a warning about the resource. Before anything is written, the user sees the warning, with its fix (made with `ctx.fix`) as a button. The user chooses Save Anyway or Cancel. |
| `ctx.event:refuse(text, fix?)` | For `resource-saving`: the save stops before anything is written. Moonglow tells the user why, with the fix if there is one. |

**Edits: on the user's word.** A plugin changes the module only on the
user's word. That decides what the handler of an event may do. A paste,
or the Finish of a wizard, is the user's own action. What a plugin's
handler adds to it is part of that action. The log says so ("House rules:
object-pasted changed 1 resource with Paste (one Undo takes both
back)"), and one step of Undo takes back both together. A save is not an
edit. It writes what the user sees. A plugin that changed the module
under the save would write what nobody saw. Thus, around a save, a
plugin only reads. A `resource-saving` or `resource-saved` handler that
edits fails, as a handler that sets a setting before a save does. The
handler offers what it would change as a fix. Moonglow makes the fix
only if the user clicks it. A fix made from the Before Saving window is
a step of Undo of its own. Moonglow then asks about the save again. This time, the plugins read the module as it now is.

**In what order.** Moonglow's own work comes first: the builder code in a
new ResRef, and the project's script and tag for Setup Store (from the
project's `moonglow.toml`). The plugins' handlers then see what Moonglow
made. They run in the order of the Plugins tab, and each one sees the
edits of the handlers before it. The warning about a tag that a paste
doubled comes last, and it sees what the plugins did. If a plugin made
the tag of the copy its own, the tag is not doubled.

**At once.** `resource-saving`, `object-placed`, `object-pasted`, and
`resource-created` run at once, within what the user does. A save waits
for them, and a paste goes in with their edits. The handlers of each
plugin for one event have 5 seconds (for all the resources of a save
together). Since Moonglow 3.3.0, the **Time within a save or a paste**
of the Plugins tab sets another time. Past that time, Moonglow stops the
handler. Nobody is asked anything: `ctx.ui:confirm` is false, a form is
nil, and no file or folder is given. Nothing is written outside the
module. A handler that writes a hak or into a folder fails. If a handler
fails or runs out of time, the log says so. Moonglow leaves out its
edits, and the paste or the making goes on as Moonglow made it. Before a
save, a failure gives a warning ("could not check the save"). A refusal
already given still stops the save, even if the handler fails afterward.
Moonglow discards all fixes from the failed job. `module-opened`,
`module-saved`, and `resource-saved` run afterwards, as jobs, as a
command does.

**The project-open hook.** `module-opened` is the event for a project
that opens: a plugin that has to act each time that the team's module
opens (a look at the claims table, a status line) registers a handler
for it. A project can also run one of its own commands as its module
opens (`[commands] on_open`; [A command as the module
opens](03-modules.md#a-command-as-the-module-opens)). That command runs
after the `module-opened` jobs.

**What fires none:**

- What a plugin makes itself (`ctx.terrain:new_area` or
  `ctx.edit:write_gff` in its command). What one plugin makes is not an
  event for another plugin, because otherwise plugins would answer each
  other.
- The saves of what is not a resource of the module (the own editor of a
  hak, a talk table, or a 2DA file).
- The Save of a script. It puts the text into the module, and the save of
  the module is asked about.
- Build Module and `mg watch`. They write a build and a development
  folder, not the module.
- The own work of `mg`, except for a save.

Save As (to another place) is asked about as Save is (since Moonglow
3.3.0).

**With `mg`.** `mg set` and `mg apply` run the `resource-saving` and
`resource-saved` handlers of the plugins that `--plugins` names. They
also run those of the project's own plugins, as the builder allowed
them. A refusal is an error, and nothing is written. A warning is shown,
and the save goes on (the `said` of the JSON has each warning). With
`--strict`, a warning stops the save too. `mg rename`, `mg replace`,
`mg areas`, `mg update-instances`, `mg import`, `mg verify
--fix`, and the save of `mg plugin run` run the handlers of the project's
own plugins in the same way (since Moonglow 3.3.0). `mg` makes nothing
by a wizard or a paste, so there the other events fire only by hand.
`mg plugin run --event` runs the handler of any event:

- `--changed` names the resources (of a save, or made);
- `--was MODULE` gives the module as it was before a save;
- `--select` gives the objects placed or pasted;
- `--by` gives what made them.

## `ctx.module`

This is the module, as the job's private copy. It has the job's own edits
so far. It does not have anything that changes in the window while the
job runs.

| | |
| --- | --- |
| `ctx.module:resources(kind?)` | The names (`name.ext`) of the module's resources, sorted. With `kind` (`"utc"`, `"nss"`…), the names of the resources of one type. A byte of a name outside ASCII is listed as the character of its number. Where a function asks for a name (`gff`, `text`, `ctx.edit`), it takes that spelling. It also takes the name as a ResRef field reads it, in the module's codepage. |
| `ctx.module:has(name)` | Whether the module has the resource. |
| `ctx.module:gff(name)` | A GFF resource as a table of plain values (below). |
| `ctx.module:raw(name, path?)` | A GFF resource with the type of every field, as `mg gff` writes it. Fields are `{ type = "…", value = … }`, structs have `__struct_id`, and the root has `__data_type`. With `path`, only the struct at that path. |
| `ctx.module:text(name)` | A resource as text (a script, a 2DA), converted from the module's codepage. |
| `ctx.module:bytes(name)` | A resource as it is, as a string of bytes. |
| `ctx.module:haks()` | The module's haks (its `Mod_HakList`), in the module's order, from 1 (since API 0.13). Each is a table: `name`, as the module names it; `found`, true or false; `from`, where Moonglow finds it; and, for a hak file on disk, `path`, `size` (bytes), and `modified` (seconds since 1970, UTC). `from` is `"user"` (your `hak` folder), `"workshop"` (a Steam Workshop item), `"game"` (the game's own `data/hk` folder), or `"nwsync"` (the origins file of the module's NWSync manifest says that the manifest holds it, and no hak file is on disk). Moonglow looks in these places in this order, as the game does. A hak from NWSync content has no `path`, `size`, or `modified`. A hak found nowhere has `found = false` and its `name` only. A manifest without an origins file does not say which haks it holds, so a hak that is not on disk has `found = false` then, although the game can take its resources from the manifest. Verify does not report such a hak as missing. `from` says where the hak's file is: a hak file on disk says its folder even where the module's NWSync content also holds that hak. The table is a copy, made as the job begins. Nil where Moonglow has no game installation to look in, and in a plugin's own tests. |
| `ctx.module:new_name(name, kind)` | A name (`name.ext`) for a new resource of a kind (`"utc"`, `"dlg"`, `"are"`…). Moonglow makes it from `name` (`"Gate Guard"`) as the window makes one. It puts the builder's code where the project's pattern puts it (Edit › Builder Code, `[resrefs] pattern`). It gives the first name that the module does not have (`ab_gateguard.utc`, `ab_gateguard001.utc`). It numbers the name of an area as the Area Wizard numbers them. Write the resource with `ctx.edit`. Since Moonglow 2.13.0. |

### Plain values

This is what `gff` returns for each type of field:

| Field | Value |
| --- | --- |
| `byte`, `char`, `word`, `short`, `dword`, `int`, `float`, `double` | a number |
| `dword64`, `int64` | a number in Luau, which may round above 2⁵³ even in `raw`. For programs see [Values](#values) |
| `cexostring`, `resref` | a string |
| `cexolocstring` | a table: its texts by language number (0 English, 2 French, 4 German, 6 Italian, 8 Spanish, 10 Polish; add 1 for the feminine form), and `strref` when it has a talk-table reference |
| `void` | a string of bytes |
| struct | a table of its fields |
| list | a table of its items (structs), from 1 |

A field that is absent is nil. The tables are copies. The format allows
two fields with one label, but no sane file has them. Such fields show as
one field. `raw` has the same limit.

## `ctx.game`

This is what the game would load for this module: the game's own
resources, with the module's haks over them, and the module's custom talk
table.

| | |
| --- | --- |
| `ctx.game:resources(kind?)` | The names of everything that the game can load. There are tens of thousands, so give a `kind`. |
| `ctx.game:has(name)` | Whether the game has the resource. |
| `ctx.game:gff(name, layer?)` | As `ctx.module:gff`, for a resource of the game (for example, a stock blueprint). With a `layer`, it gives that layer's copy, even when a higher layer overrides it. A `layer` is a layer's label, as `selected.layer` and `mg layers` give it: `"key:nwn_base"`, `"hak:castle"`. |
| `ctx.game:raw(name, path?)` | As `ctx.module:raw`. |
| `ctx.game:text(name, layer?)` | As `ctx.module:text` (for example, `nwscript.nss`). With a `layer`, that layer's copy, as for `gff`. |
| `ctx.game:bytes(name, layer?)` | As `ctx.module:bytes`. With a `layer`, that layer's copy, as for `gff`. |
| `ctx.game:table(name)` | A 2DA by its name without extension (`"classes"`), as a `twoda` (below). |
| `ctx.game:string(strref)` | A talk-table string. For a reference with the custom flag, it comes from the custom talk table. Nil if there is no such string. |

A `twoda`:

| | |
| --- | --- |
| `twoda.rows` | How many rows it has. |
| `twoda.columns` | The names of its columns, as a list. |
| `twoda:get(row, column)` | The text of a cell. Rows count from 0, as in the file. Columns are named without regard to case. Nil for an empty cell (`****`), and for a row or a column that the table does not have. |

A `twoda` is the plugin's own. The plugin can change a `twoda` from
`ctx.game:table` and write it out, and the game's table stays as it is.
`mg.twoda.parse` reads a `twoda` from the bytes of a file
(`ctx.game:bytes("feat.2da")`, or a file from a folder that the user
chose). `mg.twoda.new({ "Label", "Name" })` makes an empty one:

| | |
| --- | --- |
| `twoda:set(row, column, value?)` | Sets a cell to text or a number. Nil empties the cell. The row and the column must be there. |
| `twoda:add_row(cells?)` | Adds a row at the end and returns its number. `cells` are its values by column (`{ Label = "x", Cost = 5 }`). Give each column once. For example, `Label` and `label` name the same column. The other cells are empty. |
| `twoda:add_column(name)` | Adds a column at the end, with empty cells. |
| `twoda:write()` | The table as the bytes of a file, for `ctx.hak:write`. A table read from a file (`ctx.game:table`, `mg.twoda.parse`) is laid out as that file is: the file itself where the table is unchanged, its columns at least as wide as in the file, and its line ends (since Moonglow 2.13.0). A table made with `mg.twoda.new` is laid out as the game's own tables are. |

`mg.twoda.kinds(name)` says what the columns of one of the game's tables
hold, where Verify Module checks them. It gives a table by column name.
Each value is one of these:

- `"strref"`: the number of a talk-table string (`kinds("feat").FEAT`).
- `"model"`: the name of a model (`kinds("placeables").ModelName`).
- `"row:"` and the name of a table: the number of a row in that table
  (`kinds("feat").MASTERFEAT` is
  `"row:masterfeats"`; since Moonglow 1.21.2).
- `"table"`: the name of another table, without `.2da`
  (`kinds("classes").FeatsTable`; since Moonglow 2.13.0).
- `"script"`: a script that the game runs
  (`kinds("spells").ImpactScript`, `kinds("vfx_persistent").ONENTER`, and
  the scripts of `statescripts`, `traps`, `disease`, and `poison`).
- For a column whose cells name a row of a table that the value of
  another column chooses (the requirements of a class, the `ReqParam1`
  of `cls_pres_*` by its `ReqType`; since 2.13.0), a table
  `{ by = "ReqType", rows = { FEAT = "feat", SKILL = "skills", … } }`.
  A value that is not in `rows` names no row.

A table that `kinds` knows nothing about gives an empty table. `kinds`
knows the lists that a class, a race, or a package names by how the
game's own lists are named (`cls_feat_*`, `cls_skill_*`, `cls_pres_*`,
`race_feat_*`, `packft*`, `packsk*`, `packsp*`). With the game's data, it
also knows them by the column that names them, whatever their names
(since Moonglow 2.13.0). With the game's data, it also knows the tables that an item
property names, by the column that names them (`SubTypeResRef` of
`itempropdef.2da`, `Name` of `iprp_costtable.2da`, and `TableResRef` of
`iprp_paramtable.2da`). It knows these tables only by that column, not
by their names. In
those tables, `Name` is a string. Of the item properties' own table,
`itempropdef.2da`, the columns `Name`, `GameStrRef`, and `Description`
are strings. Its `CostTableResRef` and `Param1ResRef` are rows of
`iprp_costtable.2da` and `iprp_paramtable.2da`. The tables that a class
names for its bonus feats, spells, saves, attack bonus, and ability gains
hold only numbers: `kinds` has nothing to say about them. A cell that
names a row holds `****` or a negative number for no row. The `FeatID`
of a spell keeps the feat in its low 16 bits.

`mg.twoda.describe(text, scripts)` reads
[a table's description](03-modules.md#a-tables-description) from the
text of its `name.2da.toml` (since Moonglow 1.23.0). A description can
take a list from the constants of a script. For each such script,
`scripts` gives the script's source by its name (`{ my_inc = source }`).
It gives:

| | |
| --- | --- |
| `d.rows` | The table whose rows the rows of the described table are, if the description says. |
| `d.columns` | The kind of each described column, by name: `"text"`, `"int"`, `"float"`, `"list"`, `"flags"`, `"strref"`, `"script"`, or `"row:"` and the name of a table. |
| `d.notes` | What the description said that was not understood. |
| `d:name(column, value)` | The name of a value in a list, or the names of the flags that it has. Nil where it has none. |
| `d:faults(twoda, lengths?, strings?)` | The cells that disagree with the description, each `{ row, column, value, message }`. Give the row counts of the tables you want to check in `lengths` (for example, `{ classes = 42 }`). Set `strings` to `true` to check string numbers against the talk tables (since API 0.16). |

For example, `d:faults(t, nil, true)` checks the `strref` columns against
the game's and the module's talk tables. A number past the last string
is a fault. So is a custom string number if the module names no custom
talk table. Moonglow skips the count for a named table it could not
load and for a game with no strings loaded. It checks the tables the
job started with. If your plugin is making its own strings, leave
`strings` out or give `false`. Moonglow still checks that each number
is valid as a number.

A `tlk` comes from `mg.tlk.parse(bytes)` or from `mg.tlk.new(language?)`
(since Moonglow
2.13.0). `language` is the two-letter code of a language, `"fr"`. If
there is none, the table is English. Lines count from 0, as in the file.
Line 0 of a custom table is the game's string 16777216. Moonglow writes a
table's text in the codepage of its language (Windows-1250 for Polish).
Thus a letter that the language's codepage does not have fails. A
feminine table is a file of its own, as the game keeps it
(`dialogf.tlk`, `mytablef.tlk`). Read and write it as another `tlk`.

| | |
| --- | --- |
| `tlk.lines` | How many lines it has. |
| `tlk.language` | The two-letter code of its language (`"en"`, `"fr"`, `"de"`, `"it"`, `"es"`, `"pl"`), as its file says (since Moonglow 2.13.0). |
| `tlk:set_language(code)` | Makes it a table of another language (since Moonglow 2.13.0). |
| `tlk:get(line)` | A line as `{ text, sound, sound_length }`. Nil for no line. |
| `tlk:set(line, value?)` | Sets a line. The table grows to hold it. The value is its text, or a table with `text`, `sound`, and `sound_length`. `sound` is 1 to 16 letters, digits, `_`, and `-`, as the talk-table editor takes one, and Moonglow keeps it in lower case. Nil empties the line. |
| `tlk:add(value)` | Adds a line at the end and returns its number. |
| `tlk:write()` | The table as the bytes of a file. |

Without a game installation, `has` is false, `string` is nil, and the
rest fail. A plugin only reads `ctx.game`. A plugin changes the module,
never the game's data or a hak.

In a plugin's own tests
([Writing plugins](16-writing-plugins.md#a-plugins-own-tests)),
`ctx.game` is the test's game data. That is the game that `mg` finds, the
game at the test's `root`, or no game with `root = false` (since
Moonglow 2.3.0). Over it is the test's game folder. If the test reads a
resource that is not there, the test's result names it. Where the test
fails, it is given as a possible reason. Where the test passes all the
same (because the plugin read it in a `pcall`), it is given as a note
(since 2.3.0). A test with no game that calls `ctx.game:resources()` is
told that the list is only the fixture's resources and its game
folder's. With no game folder, the list is the fixture's alone: with no
game and no game folder, `ctx.game` is the fixture (since Moonglow
2.13.0). `ctx.game:string` reads the game folder's `dialog.tlk` and the
module's custom talk table (since 2.13.0).

## `ctx.edit`

These are a command's changes. Moonglow applies each one to the job's
copy at once, and records it. When the handler returns, Moonglow applies
the recorded edits to the module as one undoable step.

| | |
| --- | --- |
| `ctx.edit:set(name, field, value, type?)` | Sets a field of a GFF resource. `field` is its path. `value` is a plain value, written as the type that the field has. For a field that the resource does not have, the value is written as `type` (`"byte"`, `"int"`, `"cexostring"`…) if it is given. Otherwise, it is written as the type that the game's files give a field of that name at the root of that kind of resource. If there is no such type, it is an error. A typed value (`mg.int(3)`) is written as it says. Text for a `cexolocstring` sets its English text and keeps the rest. A table (texts by language number, `strref`) replaces all of it. |
| `ctx.edit:remove(name, field)` | Removes a field. |
| `ctx.edit:insert(name, list, item, index?)` | Adds an item to the list at the path `list`. The item is a struct as `raw` writes one (`{ __struct_id = 2, Class = mg.int(4) }`). It goes at `index` (0 is first), or at the end. Returns the index that it is at. |
| `ctx.edit:remove_item(name, item)` | Removes the item of a list, by its path (`"/ClassList[0]"`). |
| `ctx.edit:write(name, text)` | Writes a resource as text (a new resource, or in place of what was there), converted to the module's codepage. The name of a new resource must be one that a file can have (no `/`, `\`, or `:`). This applies here and in the two functions below. |
| `ctx.edit:write_bytes(name, bytes)` | Writes a resource as the bytes given. |
| `ctx.edit:write_gff(name, document)` | Writes a GFF resource from its `raw` form (with `__data_type`). |
| `ctx.edit:delete(name)` | Removes a resource from the module. |

When you insert or remove a top-level object in an area's `.git` list,
Moonglow adjusts the corresponding list in an existing `.gic` file.
Read the list again before editing another object's comment by index.
For example, after removing waypoint 0, the former waypoint 1 has its
comment at `/WaypointList[0]/Comment`. If your plugin already edits
both lists, pair each insertion or removal with the same operation at
the same explicit index in the other file before changing the list again.
When replacing entire files, supply both files with their rows in the
same order.

### Paths

A path leads from a resource's root to a struct or a field. It has
labels after `/`, and a list's item as `Label[index]`. **Items count
from 0**: `/ClassList[0]/ClassLevel`, `/Creature List[3]/Tag`. For a
field of the root, you may leave out the leading `/` (`Tag`). In a
label, write `/` as `~1`, `[` as `~2`, `]` as `~3`, and `~` as `~0`.
Write a label that is empty as `~e`. These are the paths of `mg set` and
of edit files ([Command-line tools](11-command-line.md)).

## `ctx.hak`

These are resources for a hak in the hak folder of the user's
Neverwinter Nights folder. A plugin can also write a file to a folder
the user chose (`folder:write`) or set a cell of the project's claims
table (`ctx.project:set_claim`). The first time a job writes to a hak,
Moonglow asks the user whether to allow it. A refusal ends the job. Moonglow
writes the hak when the command's handler has returned, before its
edits go in:

- Moonglow adds resources to a hak that is there. It replaces resources
  of the same name, and it keeps a copy of the hak beside it as
  `name.hak.bak`.
- Moonglow makes a hak that is not there.

The hak goes with the edits (since Moonglow 3.3.0):

- If the edits fail, Moonglow takes the hak back.
- Their Undo takes the hak back. The hak is then as it was, or it is gone
  if the job made it.
- Redo writes the hak again.

A command that edits nothing has no Undo, and its hak stays. A check
cannot write a hak.

| | |
| --- | --- |
| `ctx.hak:write(hak, name, bytes)` | Puts a resource into the hak named `hak` (letters, digits, `_`, and `-`; you may leave out `.hak`), as `name`. `name` is `name.ext`: at most 16 letters, digits, `_`, and `-`, and a type that the game reads. |
| `ctx.hak:attach(hak)` | Lists the hak at the top of the module's haks. This is an edit of the module, and it is undone with the command. |

A folder that the user chose copies a file straight into a hak, however
large the file is (`folder:to_hak`, below). In a job, `ctx.game` reads
what the job has put into a hak as if the hak were there already, and
`ctx.terrain` takes a tileset from it.

## `ctx.terrain`

This makes areas, and paints their terrain as the brushes of the area
editor paint it. The plugin says what a corner is. Moonglow chooses the
tiles that fit, as it does under the pointer. `ctx.terrain` needs a game
installation.

| | |
| --- | --- |
| `ctx.terrain:tilesets()` | The tilesets that the game offers (with the module's haks), as the Area Wizard lists them: a list of `{ resref = "ttr01", name = "Rural" }`. |
| `ctx.terrain:new_area(spec)` | Makes an area as the Area Wizard does: its three files, and its place in the module's list. `spec` is `{ name = "…", tileset = "ttr01", width = 8, height = 8 }`. The sizes are in tiles, from 2 to 32. Returns the area's resref. |
| `ctx.terrain:open(area, options?)` | The terrain of an area, by the area's resref, as an `area` (below). It fails for an area whose tiles are not all of the tileset. `options` is `{ seed = 42 }` (since API 0.10). Then the area's tiles and lights are chosen with random choices of its own, begun from that seed (a whole number), whatever else the job does. |
| `ctx.terrain:seed(n)` | Begins the job's random choices again from `n`, a whole number (since API 0.10). This applies to the tiles and lights chosen from then on, in `new_area` and in every area opened without a seed of its own. |

An `area`. Cells (tiles) and corners count from the area's south-west,
from 0. Cell (x, y) has the corners (x, y) to (x + 1, y + 1). Thus an
area `width` cells across has corners 0 to `width`.

| | |
| --- | --- |
| `area.resref` | The area's resref. |
| `area.tileset` | The resref of its tileset. |
| `area.width`, `area.height` | Its size, in tiles. |
| `area.step` | How high a step of height is, in meters (the tileset's `Transition`). |
| `area.terrains` | The names of the tileset's terrains, as a list. |
| `area.crossers` | The names of the tileset's crossers (roads, streams, walls), as a list. |
| `area.groups` | The tileset's groups, as a list of `{ name = "…", rows = 2, columns = 3 }`. |
| `area:corner(x, y)` | Two values: the terrain of a corner (its name) and its height in steps. |
| `area:tile(x, y)` | The tile of a cell: `{ id = 12, orientation = 1, height = 0 }`, as the ARE has it. |
| `area:paint(x, y, terrain)` | The terrain brush on a corner. It sets the corner's terrain, changes the corners around it as the tileset's rules have it, and chooses new tiles. Returns true, or false when no tile fits there. Then nothing changes, as under the brush. |
| `area:raise(x, y, steps?)` | Raise on a corner, `steps` times (once if you leave it out; a negative number lowers). The corners around it follow, so that no two neighbors are more than a step apart. Returns false when a step was refused. The steps before it stay. |
| `area:set_height(x, y, height)` | Raises or lowers a corner until it is `height` steps high. Returns false when it could not get there. |
| `area:place_group(group, x, y, turns?)` | Puts a group of the tileset (by name) with its first tile in cell (x, y), turned `turns` quarter turns, as when you place it from the palette. Returns false when it does not fit. Over part of another group, it removes that group whole. |
| `area:cross(crosser, path)` | Draws a crosser through cells, as the crosser brush does when you drag it through them. `path` is a list of cells, each beside the one before (`{ { 1, 5 }, { 1, 6 }, { 2, 6 } }`). The crosser goes on the edges between them, all or none. Returns false when a cell on the way has no tile for it. There, the brush (as Aurora's does) would lay the rest. |
| `area:erase(x, y)` | The Eraser on a cell. The cell's crossers go, and a group or a feature that has a tile there goes whole. Returns false when refused. |
| `area:set_tile(x, y, id, orientation?, height?)` | Puts one tile into a cell as it is given, whether it fits its neighbors or not. Verify's `tile-seam` names a tile that does not fit a neighbor, so `mg verify` checks what a plugin put in. |
| `area:batch(f)` | Calls `f()` with the area's strokes held (since API 0.5). The area's tiles are read once, and each stroke is made on them as `f` goes. `corner` and `tile` read what the strokes left. `ctx.module` reads the area as it was until `f` returns. When `f` returns, the tiles that changed go in, as one edit of the area's tile list. If `f` fails, none of them go in. A `set_tile` in `f` first puts in the strokes before it. Returns what `f` returns. |

Moonglow chooses tiles at random among those that fit, as the area editor
does. Thus two runs paint the same ground with different tiles. With a
seed (`ctx.terrain:seed`, or the `seed` of `open`), the same calls, made
in the same order on the same tiles, choose the same tiles and lights
again. Thus you can make an area again exactly. Without a seed, each run
chooses anew. New tiles get lights from the area's lighting scheme. They
bring and take the doors that their tiles have.

## `ctx.log`, `ctx.progress`, `ctx.ui`

| | |
| --- | --- |
| `ctx.ui:open_file(options?)` | Asks the user for a file to read. Returns a `file` (below), or nil if the user chose none. `options` is `{ title = "…", extensions = { "png", "tga" } }`: what the file is for, and the kinds of file that the plugin reads. |
| `ctx.ui:open_folder(options?)` | Asks the user for a folder. The plugin can read the files of the folder, and, with the user's permission, write into it (`folder:write`). Returns a `folder` (below), or nil. `options` is `{ title = "…" }`. |
| `ctx.log:info(text)` | A line in the log, under the plugin's name. |
| `ctx.log:warn(text)` | A warning in the log. |
| `ctx.log:error(text)` | An error in the log. The job goes on. To stop the job, raise an error: `error("…")`. |
| `ctx.progress(done, total, note?)` | How far the job is, for its window: `done` of `total`, and what the job is at. Call it with a dot. |
| `ctx.ui:message(text)` | Shows text, and waits until the user has read it. |
| `ctx.ui:confirm(text)` | Asks yes or no. Returns true for yes. |
| `ctx.ui:form(form)` | Asks for values. `form` is `{ title = "…", fields = { … } }`. Returns a table of the values by field id, or nil if the user closed the form without OK. |
| `ctx.ui:copy(text)` | Puts text on the clipboard (since API 0.12): at most 1 MB, and only in a command that the user ran. Anywhere else, it is an error. `mg plugin run` logs the text. |
| `ctx.ui:status(text?)` | Sets the plugin's line in the status bar (since API 0.13). The line starts with the plugin's name. It stays until the plugin sets it again, or calls `ctx.ui:status(nil)` to remove it. Each plugin has one line. A command, an event, and a check can set it. Moonglow makes the text one line (a line break becomes a space), and keeps at most 200 characters. The line goes when the module closes or the plugin is disabled. A job that continues after its module closes cannot set it again. In a panel and in a layer, `ctx.ui:status` does nothing. `mg` logs the line. |

A form's **field** is a table:

| Field | |
| --- | --- |
| `id` | The key that the field's value comes back under. Needed, and different for each field. |
| `label` | What the field is called in the form. If you leave it out, the id. |
| `type` | `"text"` (as when you leave it out), `"number"`, `"check"`, `"choice"`, or (since API 0.8) `"color"`. |
| `default` | What the field starts with: text, a number, true or false, one of the choices, or a color as `"#rrggbb"` (white when you leave it out). |
| `min`, `max` | The limits of a number. What the field starts with is held to them. If you give no `default` and a `min` above 0, the field starts at its `min`. |
| `choices` | The options of a choice. A choice needs them. Each option is text, or (since API 0.9) `{ text = "Crimson", color = "#a01010" }`. That is its text, with a swatch of that color drawn before it, in the list and in the box. The choice's value is the text chosen. A choice can have at most 2,000 options, each of at most 1,000 characters. Moonglow refuses a choice with more options, or with a longer option. |
| `variable` | For a color (API 0.8): the name of a string variable. While the user picks the color (while its picker is open), Moonglow draws in the area the placed objects that the command was run on, with that variable set to the color. It draws them as the picker of the Variables page does (The Domains of Dread's `tdod_tint`). The field sets nothing. The plugin sets what it chose when the form comes back. |

In a form or a panel, a choice with more than 30 options has a **Filter**
field. This includes choices with color swatches. Type any part of the
displayed text. For example, `hz_ogre` finds `Ogre Chief (hz_ogre)`.
The filter ignores case and accents.

Press Enter to select the first match. To select a different match,
use the arrow keys and press Enter. Escape clears the filter. With the
filter empty, Escape closes the list. The plugin receives the full text
of the selected option.

A color's value is `"#rrggbb"`, in lower case. It is the color that the
swatch's picker (the picker that the Properties windows have) was left
at.

```lua
local answers = ctx.ui:form({
  title = "Tint",
  fields = {
    { id = "tint", label = "Color", type = "color", default = "#2a4d8f", variable = "tdod_tint" },
  },
})
-- answers.tint is "#rrggbb", or answers is nil: closed without OK.
```

The example plugin `pick-tint` (in `docs/plugins/examples`) is such a
command, in the right-click menu of a placed placeable. It starts from
the placeable's own `tdod_tint`, and sets what was picked.

A `file` and a `folder` are what the user chose, and nothing else of the
user's disk. A file in a folder is named by its path from the folder,
with `/` (`"textures/grass.tga"`). A name that leads out of the folder
fails. Moonglow does not read a file of more than 64 MB.

| | |
| --- | --- |
| `file.name` | The file's name, without its folder. |
| `file.bytes` | What is in the file, as a string of bytes. |
| `folder.name` | The folder's name. |
| `folder:files()` | The names of its files and of the files in its folders, sorted. Moonglow does not list a folder of more than 20,000 files: the call fails. |
| `folder:bytes(name)` | The bytes of a file. |
| `folder:text(name)` | A file as text: UTF-8 if it is UTF-8, else from the module's codepage (Windows-1252, unless a hak of the module has an `encoding.2da`). |
| `folder:write(name, bytes)` | Writes a file into the folder, when the handler has returned. The file is written as `name` (a name alone, not a path, and not a name that begins with a dot), in place of a file of that name there. The first time that a job writes into a folder, Moonglow asks the user whether to allow it. A refusal ends the job. Undo does not take the file back. A check cannot write. |
| `folder:to_hak(hak, file, name?)` | Puts a file of the folder into a hak as `ctx.hak:write` does, without reading it into the plugin's memory. The file goes in as `name`, or under its own name. It may be larger than a plugin reads. Then `ctx.game:has` says that it is there, and `ctx.game:bytes` fails as `folder:bytes` does. |

An `image`, from `mg.image`:

| | |
| --- | --- |
| `image.width`, `image.height` | Its size in pixels. |
| `image:pixel(x, y)` | Four values: the red, green, blue, and alpha of a pixel, each 0 to 255. Pixels count from 0, from the top left. A gray picture has the same red, green, and blue. 16 bits for each channel are rounded to the nearest value of 8 bits, as the picture of a NUI window is read. |

With `mg`:

- An exporter writes where `mg plugin export` says.
- An importer reads what `mg plugin import` names.
- The pages of a wizard take their defaults, `--answers` (a JSON file of
  values by field id), and `--answer` values. Its pages go on in turn. If
  the check of a page objects, that is an error, with what the check
  said ([Writing plugins](16-writing-plugins.md#exporters-and-importers)).

Where there is nobody to ask (a check; `mg plugin run`):

- A message is logged.
- `confirm` is false (true with `--yes`).
- A form is nil in a check. With `mg`, it takes its defaults and
  `--answer` values.
- A file or a folder is nil in a check. With `mg`, it is the next
  `--file PATH` given.
- Moonglow refuses to write a hak in a check. With `mg`, it refuses
  unless `--yes` is given. The haks go to `--hak-dir`, or to the `hak`
  folder of the user folder.
- With `mg`, `ctx.selection` is what `--select` names (each
  `tavern.git/Placeable List[3]`, `guard.utc`, or `tavern.are`).
  `ctx.open` is what `--open` names. A layer's copy is named by its name
  and the layer's label, `nw_chest.utp@key:nwn_base`. If you do not give
  `--select`, `ctx.selection` is empty. If you do not give `--open`,
  `ctx.open` is nil.

## `ctx.project`

This is what the module's project says (since API 0.13). Moonglow reads
it as the window reads it, when the project's files change. It is the
same in a check, a command, and an event, and with `mg plugin run` and
`mg verify`. Only a command can write to it, with `set_claim` (since API
0.14).

| | |
| --- | --- |
| `ctx.project:claims()` | The project's claims table (`[claims] file`; [Claimed areas](03-modules.md#claimed-areas)), as the Claims Table window reads it. A table: `file`, the table's file as the project names it (`"builders/claims.2da"`); `columns`, the names of all its columns, in order; and `rows`, its rows, from 1. Nil where the project names no claims table, or where Moonglow cannot read the table (the log says why). A table that has the markers of a git merge conflict (`<<<<<<<`, `=======`, `>>>>>>>`) cannot be read: resolve the conflict first. A table that is not there yet has no rows. |
| `ctx.project:claim(area)` | The row of one area, by its resref. Nil where the table has no row for it, or where there is no table. |
| `ctx.project:set_claim(area, column, value?)` | Sets one cell of the claims table: the cell in the row of `area` (a resref) and in `column` (its name; letter case is not important). Since API 0.14. `value` is text or a number, which Moonglow writes as text. Nil, or the text `****`, writes `****`, an empty cell. It gives true, or nil and the reason when it cannot set the cell. See [Setting a claim](#setting-a-claim). |

A **row** has a cell for each column, by the column's name as the table
writes it (`Area`, `Builder`, and a team's own columns, such as
`World`). A cell is text. A cell of `****` is nil. If two columns have the same name (letter case is not important), the row has the cell of the first column only, and the log warns of the two columns. `claim(area)` also finds the area in the first column named `Area`. A row also has two
values that Moonglow adds:

| | |
| --- | --- |
| `merged` | True where the area's `Status` is `merged`. |
| `holder` | The code of the builder that holds the area (the `Builder` cell, in lower case). Nil where no builder holds it. |

If a column is named `merged` or `holder`, Moonglow's value takes
its place in the row. `columns` still names it.

```lua
mg.check("unmerged-world", function(ctx)
  local found = {}
  for _, row in ipairs((ctx.project:claims() or { rows = {} }).rows) do
    if row.World and not row.merged then
      table.insert(found, {
        resource = row.Area .. ".are",
        message = `{row.Area} is in world {row.World}, held by {row.holder or "nobody"}`,
      })
    end
  end
  return found
end)
```

### Setting a claim

`ctx.project:set_claim` writes to the claims table on disk, as
**Claim This Area** does. Only a command can call it. In a check, an
event, a panel, a layer, or the console, it is an error. `mg verify` runs checks
only, so it cannot write to the table.

The first time that a job calls `set_claim`, Moonglow asks the user
whether the plugin can write to the claims table. If the user refuses,
the job ends there. A cell that `set_claim` cannot set (see below) gives
nil and the reason before Moonglow asks. `mg plugin run` writes to the table only with
`--yes`. With `--dry-run`, it says what it would set.

`set_claim` does not set the cell, and gives nil and the reason, when:

- the project names no claims table, or the table's file is not there;
- the table has the markers of a git merge conflict;
- the table has no row for the area (`set_claim` does not add rows);
- the table has no column of that name;
- the column is the `Area` column, which names the row;
- the value has a double quote, a line break, a tab, or another control
  character.

A column named `merged` or `holder` can be set where the table has
it. Moonglow's own `merged` and `holder` values are not columns.

The job reads the change back at once: `claim(area)` and `claims()`
give the new cell. Moonglow writes the table when the command returns,
after the command's edits go in. It writes again only the lines of the
rows that changed, and keeps the file's encoding and line ends. If the
edits do not go in, Moonglow does not write the table. A cell that the
job sets more than once is written once, with the last value. Undo does not
take a change to the table back, as it does not take back **Claim This
Area**. The log says each cell that Moonglow set.

```lua
-- The areas chosen (or the areas of the objects chosen) go to a world.
mg.command("assign-world", function(ctx)
  for _, sel in ipairs(ctx.selection) do
    local area = sel.area or sel.resource:match("^(.+)%.are$")
    if area then
      local ok, why = ctx.project:set_claim(area, "World", "barovia")
      if not ok then ctx.log:warn(why) end
    end
  end
end)
```

## `ctx.plugin`

| | |
| --- | --- |
| `ctx.plugin.id` | The plugin's id, from its manifest. |
| `ctx.plugin.name` | The plugin's name. |
| `ctx.plugin.version` | The plugin's version. |

## `ctx.settings`

These are the plugin's settings, as its manifest declares them
(`[setting]`; since API 0.4). They give the values as Moonglow keeps
them, by the scope of each, or their defaults
([Writing plugins](16-writing-plugins.md#settings)).

| | |
| --- | --- |
| `ctx.settings.<id>` | The value of a setting: text (a `string`, a `choice`, a `path`, a `color` as `"#rrggbb"`), a whole number (an `int`), a number (a `float`), true or false (a `bool`), or a list of texts (a `list`, from 1; a copy). An id that the manifest does not declare is an error. `float`, `list`, and `color` are since API 0.5. |
| `for id, value in ctx.settings` | Each setting and its value, in the manifest's order. |
| `ctx.settings:set(id, value?)` | Sets a setting. `value` must be of its kind (a whole number does for a `float`, and a table of texts for a `list`), in its limits, among its choices, and must match its pattern. Otherwise, it is an error. Nil sets the default. The job reads the value back at once. When the job is done, Moonglow keeps the value where its scope says. If the job fails, Moonglow does not keep it. A setting of scope `project` or `user-project` cannot be set without a project (a module kept in one file has no project). You cannot set a setting in a check, or in the console. |

`ctx.settings.x = …` is an error: set a setting with `set`. With `mg
plugin run`, a setting of scope `user` has the value that Moonglow keeps
(in the `plugin-settings.json` of its own folder, shared with the window;
since Moonglow 3.3.0), or the value of `--setting ID=VALUE`. Moonglow
keeps there what the plugin sets of that scope. The settings of the
project's scopes are read from the project's files, and kept in them.

## Luau

| | |
| --- | --- |
| `require(name)` | `"@moonglow"` gives the API. Any other name gives a script of the plugin's own folder, by its name without `.luau` (`"rules"`, `"lib/names"`). The script runs once for each job, and `require` gives what it returns. |
| `print(...)` | Writes its arguments to the log, as `ctx.log:info` does. Unavailable in a preview. |

The rest is [Luau's library](https://luau.org/library): `string`,
`table`, `math`, `utf8`, `bit32`, `buffer`, `vector`, `coroutine`,
`os.clock`, `os.time`, `os.date`, `os.difftime`, and the globals
(`pairs`, `pcall`, `tostring`, `tonumber`, `error`, `assert`, `type`…).
There is no `io`, no `package`, and nothing else of `os`. A plugin
reaches files only through what the user chooses (`ctx.ui:open_file`,
`ctx.ui:open_folder`) and allows (`ctx.hak`, `folder:write`,
`ctx.project:set_claim`). This holds for a script. A program has the
rights of the user ([Programs](#programs)).

## Programs

Since API 0.17, a plugin's code can be a program of its own instead of a
Luau script. The manifest says `runtime = "external"`, `program`, and
optionally `interpreter` ([Writing plugins](16-writing-plugins.md#programs)).
Moonglow starts the program for one job and talks to it over the
program's standard input and output. The program calls the API by the
names of this chapter and answers with what a handler returns.

A program is **not sandboxed**. It runs as the user with the user's
rights, and it may read, change, and delete the user's files, use the
network, and start other programs. Moonglow starts it only after an
answer for that program alone, which covers its plugin files, its
interpreter's path and target, and its location ([Plugins](15-plugins.md#external-programs)).
No script, setting, project file, or bulk flag gives that answer.

### One job, one process

- Moonglow writes the files that the answer covers into a new folder of
  its own scratch space, which only the user can enter on Unix, and runs
  the program from there. A file that was not in the answer is not there.
  The folder is removed when the job ends.
- With an `interpreter`, Moonglow runs the interpreter with the program's
  file as its only argument. Without one, it runs the file itself. On Unix
  Moonglow makes the file executable in the copy. On Windows the file must
  be an `.exe`.
- Moonglow removes `APPIMAGE`, `APPDIR`, `ARGV0`, and `OWD` from the
  program's environment and leaves the rest as it is.
- Standard input and output carry messages. Standard error carries text
  for the log.
- The job works on the same private copy of the module as a script's job.
  Edits go in as one step of Undo, all or none.

### Messages

A message is JSON-RPC 2.0, framed as the language server protocol frames
it. It is a header line `Content-Length: N`, an empty line, and N bytes of
UTF-8 JSON. The program may send a `Content-Type` line too, and Moonglow
ignores it. A header name may have any case. Any other line before the
empty line fails the job, so a program must never print anything else to
standard output. A header is at most 4 KiB, and a body is at most 32 MiB in
both directions.

Moonglow sends one `run` request with `id` 1. The `params` object
contains the following fields.

| Field | |
| --- | --- |
| `api` | The API of the Moonglow that is running, as `mg.api`. |
| `kind` | `"command"`, `"check"`, or `"event"`. |
| `id` | The id of the command, the check, or the event in the manifest. |
| `plugin` | `{ id, name, version }`, as `ctx.plugin` has them. |
| `settings` | Each setting of the manifest by id, as `ctx.settings.<id>` has it. |
| `values` | As `ctx.values`. |
| `selection` | As `ctx.selection`, a list of entries. |
| `open` | As `ctx.open`, or null. |
| `event` | In an event, what happened, as `ctx.event` has it, without the methods and without `old`, `new`, and `changed` (below). Else null. |

The program calls the API with a request that has an `id` (a number or
text, its own choice), a `method`, and `params`, an array that may be
left out. A call without an `id` is an error that fails the job, and so
are a batch and a notification. The program sends one call and waits for
the reply before it sends the next. Moonglow answers with the `id` and
either a `result` or an `error`. An error has a `code` of -32000 and a
`message`, which is the text that a script's error would carry. The
program may go on after an error. A method that Moonglow does not know
gets the message `no such program method: NAME`.

```json
{ "jsonrpc": "2.0", "id": "call", "method": "ctx.module:gff", "params": ["guard.utc"] }
```

The program answers `run` with a message that has `id` 1 and a `result`,
or an `error` with a `message` that fails the job with that text. The
result is what a handler returns. A command's result is nothing, text, or
`{ "label": "…" }`, which names the change for Undo. A check's result is
the list of findings, with a `fix` that is the value that `ctx.fix` gave.
An event's result is nothing, text, or a label.

The [example plugin `program-tags`](https://github.com/jadzziaa/moonglow-toolset/tree/develop/docs/plugins/examples/program-tags)
is a whole program in Python.

### What a program can call

- **Methods of the context.** `ctx.module:gff`, and every other method
  of `ctx.module`, `ctx.game`, `ctx.project`, `ctx.settings`, `ctx.edit`,
  `ctx.hak`, `ctx.terrain`, `ctx.event`, `ctx.log`, and `ctx.ui`, by the
  names of this chapter with a colon. The arguments are those of the
  Luau call, without the receiver.
- **Two functions of the context.** `ctx.progress` and `ctx.fix`, with
  the arguments of the Luau call.
- **Functions of `mg`.** `mg.image`, `mg.path`, `mg.struct_id`, the typed
  values (`mg.byte`, `mg.char`, `mg.word`, `mg.short`, `mg.dword`,
  `mg.int`, `mg.dword64`, `mg.int64`, `mg.float`, `mg.double`,
  `mg.string`, `mg.resref`, `mg.locstring`), `mg.twoda.describe`,
  `mg.twoda.kinds`, `mg.twoda.new`, `mg.twoda.parse`, `mg.tlk.new`,
  `mg.tlk.parse`, `mg.vars.describe`, `mg.vars.described`, and
  `mg.nwsync.status`.
- **Methods of a value that came back with a `$ref`.** Name the method
  with its owner and a colon, and put the value first in `params`.
  The available methods are `twoda:get`, `twoda:set`, `twoda:add_row`, `twoda:add_column`,
  `twoda:write`, `d:name`, `d:faults`, `tlk:set_language`, `tlk:get`,
  `tlk:set`, `tlk:add`, `tlk:write`, `fix:set`, `fix:remove`,
  `fix:insert`, `fix:remove_item`, `fix:write`, `fix:write_bytes`,
  `fix:write_gff`, `fix:delete`, `folder:files`, `folder:bytes`,
  `folder:text`, `folder:write`, `folder:to_hak`, `image:pixel`,
  `area:batch`, `area:corner`, `area:tile`,
  `area:paint`, `area:raise`, `area:set_height`, `area:place_group`,
  `area:cross`, `area:erase`, and `area:set_tile`. The first argument
  may be the whole value as the program got it.
- **The event's lazy parts.** `ctx.event.old`, `ctx.event.new`, and
  `ctx.event.changed` take no arguments and give what the same field has
  in a script. Moonglow reads them when the program asks.

A `file` that `ctx.ui:open_file` gives has its `name` and its `bytes` as
fields, and they come in the reply. The `out` of an exporter has no
methods here.

A JSON message holds no function, so what takes one has another form.
`area:batch` takes a list of strokes in place of the function. A stroke is
an array of an area method's name and its arguments, and the method is one
of `paint`, `raise`, `set_height`, `place_group`, `cross`, `erase`, and
`set_tile`, with at most 32 arguments. Moonglow makes the strokes as a
script's batch does, and if one fails, none of them goes in.

The program has no `mg.command`, `mg.check`, `mg.on`, or the other
registrations. The manifest names its handlers, and Moonglow checks
the permission before it starts the program for one of them. It has no
`require`. It has no exporters, importers, wizards,
panels, or layers, because the manifest of a program refuses those
sections.

### Values

Check the first result of `ctx.project:set_claim`. Success gives
`[true, null]` and a refusal gives `[null, "reason"]`. Both arrays
are nonempty. `area:corner` returns two values and `image:pixel`
returns four.

| Luau | JSON |
| --- | --- |
| nil | `null` |
| true or false | `true` or `false` |
| a whole number up to 2⁵³ − 1 | a number |
| a 64-bit field beyond that | text (`"9007199254740993"`) |
| a float or double | a finite number, even when its value is whole |
| several results | an array in return order, with `null` for each nil |
| text that is UTF-8 and holds no zero byte | a string |
| other bytes | `{ "$bytes": "AP8=" }` with base64 of the bytes |
| a list, from 1 | an array |
| a table with string keys | an object |
| a table with whole-number keys (a text by language number) | an object with each key as text, and `"$keys": [0, 4]` that lists those keys |
| a struct that `gff` read | an object with its fields and `"$struct": { "path": "/ClassList[0]", "id": 2 }` |
| a table with functions (a 2DA, a talk table, a folder, a picture, an area, a fix) | an object with its fields and `"$ref": N`, a handle |

- In both `gff` and `raw`, Moonglow sends a 64-bit integer outside
  −(2⁵³ − 1) to 2⁵³ − 1 as decimal text. Pass it back as text too.
  Moonglow rejects a JSON integer outside that range unless you specify
  a floating-point type. Some encoders write `1e16` as `10000000000000000`.
  For such values, call `mg.float` or `mg.double` and pass its result
  to the edit. A typed float or double in a raw document also works.
- A localized string from `gff` is an object, even if it has no text
  (`{}`) or a single text for language number 1
  (`{"1":"Guard","$keys":[1]}`). To add a text, add its number to
  `$keys` too. A talk-table reference goes in `strref`. In `raw`,
  language numbers are string keys and the reference is `id`.
- A call such as `ctx.module:bytes` can give either a string or a
  `$bytes` object, depending on the bytes.
- Use `null` for a missing argument. A list such as a check's findings
  cannot contain a `null` item.
- `$bytes` takes base64 with no other key in the object. The program
  sends a struct back whole, with its `$struct`, and then `mg.path`,
  `mg.struct_id`, and the paths of `ctx.edit` work on it.
- The names `$ref`, `$bytes`, `$object`, `$struct`, and `$keys` are
  Moonglow's. A table that has a field of one of those names comes as
  `{ "$object": { … } }`, and a program sends such a table the same way.
- A handle is good in the job that made it. At most 65,536 are made in a
  job. Pass it back to call a method. Fields alongside `$ref` are a
  snapshot. Changing them does not change the object, and they do not
  update when you call a method. For example, use `twoda:get` to read
  a cell you just changed.
- A function that a table holds is left out of the object.
- A value is at most 64 levels deep, a call has at most 1,024 arguments,
  and what Moonglow converts to send is at most 32 MiB. A larger result
  comes back to the program as an error that says so.

### Events

Moonglow starts one program for an event, and the program answers `run`
once. `run` gives `event` as an object of the fields that `ctx.event`
has, as listed in [`ctx.event`](#ctxevent). `old`, `new`, and `changed`
are not in it. The program calls `ctx.event.old`, `ctx.event.new`, or
`ctx.event.changed`, and Moonglow reads the resource when it is asked.
`ctx.event:warn` and `ctx.event:refuse` are called as methods of
`ctx.event`.

`resource-saving`, `resource-saved`, and `resource-created` happen for
each resource, and a script's handler runs once for each. A program runs
once for all. `event` is the first resource that the manifest's `types`
or `for` takes. `ctx.event.count` gives the number of resources for
this program. `ctx.event.index` starts at 1. `resources` has every resource of the
save, and `made` has every resource that was made, in this first object
only. The program calls `ctx.event:next` with no arguments to get the next
one. It is an object of the same fields, with the next `index` and no
`resources` or `made`. After that call, `ctx.event.old`, `ctx.event.new`,
`ctx.event.changed`, `ctx.event:warn`, and `ctx.event:refuse` are for that
resource. After the last one it gives `null` and the last resource stays
current. Returning before you reach the last resource fails the job
unless you already refused the save. Other events have no `count` or
`index` and cannot call `ctx.event:next`.

### How a job ends

Answer `run` once with a result. Moonglow closes the program's input
when it receives the answer. Send nothing more and exit with status 0.

An error reply, a broken message, extra output, a timeout or a failed
exit discards the job's edits and fixes. Any refusal already given stays
in force. A failure to start is also a failed job. The error includes
the last line of standard error if there is one.

Standard error goes to the log as warnings, line by line, at most 256 KiB
for a job. Moonglow notes how many more bytes it left out.

### Limits of a program

- After its answer, or after it closes its output, a program has 10
  seconds to end.
- A job in `mg` (a check, a command, an event, or a test) has 120 seconds
  from when the program starts. A handler that runs during a save or
  paste has 5 seconds in `mg` and the time set in Manage Plugins in
  the window. The limit covers all the resources in that event. The window sets no time for a
  command or a check, and Cancel stops it. A job stopped for its time says
  so.
- Cancel, the end of the time, and a signal that `mg` gets (Ctrl+C or
  TERM) stop the program. On Unix Moonglow sends TERM to its process
  group, and kills the group if it is still there after 2 seconds. On
  Windows it tries to end the tree of processes. A process that the program put
  outside its group stays out of reach, and Moonglow waits at most a
  second for the pipes it holds. Moonglow removes the scratch folder, and a
  stopped job changes nothing.
- The memory limits of a script ([Limits](#limits)) hold for what Moonglow
  makes for the program's calls. Nothing limits the program's own use of
  memory, time, or files.

## Limits

A [material preview](#material-previews) has its own time and memory limits.
For other jobs the following limits apply.

- A job has 256 MB of memory. Past that, the job fails. This is for a
  script. A program has the limits of [Programs](#programs).
- Moonglow can hold up to 512 MB more for a job. This includes tables,
  table descriptions, talk tables, decoded pictures, edits, files to
  write and changes to the claims table. The count includes room to read
  or write a table and to list the problems in it. A call that would go
  over the limit fails. The job fails too unless it catches the error.
  A failed row edit leaves the row as it was.
- A script can use the space again after the table and its methods have
  been collected. Keeping just `t.get` keeps the table. A program's
  references last for the job. The count estimates the space for these
  items. It does not measure the memory used by the whole application.
- Moonglow does not decode a picture of more than 64 million pixels
  (`mg.image`).
- The handlers of an event that runs at once, within what the user does
  (a save, a paste, the Finish of a wizard), have 5 seconds. Manage
  Plugins sets another time. Past that time, Moonglow stops the handlers
  ([`ctx.event`](#ctxevent)).
- Where Moonglow only checks a plugin (`mg plugin check`,
  `mg plugin pack`, an archive about to be installed), its code has 5
  seconds to load.
- A job's time counts from when its code starts to load. What Moonglow
  does before (reading the plugin, setting up where it runs) is not the
  plugin's time. A job stopped for its time says so. An error that the
  code raised in time is reported as itself.
- Moonglow stops a job when the user cancels. No `pcall` catches that.
- Moonglow keeps nothing between jobs except the plugin's settings
  (`ctx.settings:set`). A plugin runs when the user chooses its command,
  when its check runs with Verify Module or when Moonglow needs a
  declared event, panel, layer or material preview.
- Text must fit the module's codepage (Windows-1252, unless a hak of the
  module has an `encoding.2da`).

<a name="what-the-api-doesnt-have"></a>

## What the API does not have

The plugin API has no methods for the actions below. An external
program can use its own access to the file system outside the API.

- react to a change of the selection (except through a panel's
  `refresh` or a material preview's `target.selected`);
- react to an area that opens, or to a field typed into (except through
  the `command` of a panel's field);
- warn about a paste, or refuse one;
- add their own editors;
- draw in the area view beyond [layers](#layers) and
  [material previews](#material-previews), or draw in a panel;
- be offered to open a file by its type;
- change what is selected;
- write files other than haks, the files of a folder that the user
  chose, and cells of the project's claims table;
- read a file by the path in a setting, or
- grant another plugin permission to run an external program. Only
  the user can give that permission.

What you would use them for is welcome on the
[issue tracker](https://github.com/jadzziaa/moonglow-toolset/issues).
