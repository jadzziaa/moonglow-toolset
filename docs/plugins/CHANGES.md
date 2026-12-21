---
type: Changelog
title: Plugin API changes
description: What changed in each version of the plugin API, and what a plugin written for the version before has to change.
tags: [plugins, api, changelog]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-21T11:30:39Z }
---

# Plugin API changes

A plugin's manifest names the API it was written for (`api = "0.2"`).
Moonglow runs a plugin only if it has that API; while the API is at 0.x,
each version may change what the one before had. This file lists each
version's changes and what a plugin written for the version before has
to change.

## 0.18

Plugins written for 0.17 or earlier still run. `mg.api` is `"0.18"`.

A Luau plugin can declare one `[preview]` and register it with
`mg.preview(id, handler)`. Its handler reads one object's fields, the
plugin's settings and 2DA tables. It returns material values for the
view. The values never go into the module. The preview runs in a fresh
sandbox with fewer calls and a smaller budget than a command. An
external program cannot declare a preview.

See [Material previews](../manual/17-plugin-api.md#material-previews) for
the exact result, order and limits, and [shape-preview](examples/shape-preview)
for a working plugin.

## 0.17

Plugins written for 0.16 or earlier still run. A program plugin
declares `api = "0.17"`. The Luau names stay the same. `mg.api`
is `"0.17"`.

- **A plugin can be a program of its own.** The manifest's `[plugin]`
  takes `runtime = "external"`, `program` (a file of the plugin's
  folder), and `interpreter` (a bare name such as `python3`, found on the
  `PATH`). An external plugin has `program` in place of `entry`. It
  declares `[command]`, `[check]`, `[event]`, and `[setting]` as a script
  does, and the manifest refuses `[exporter]`, `[importer]`, `[wizard]`,
  `[panel]`, and `[layer]`. A manifest that names an `api` before 0.17
  and has one of the three keys is an error.

  ```ini
  [plugin]
  id = "example.program-tags"
  api = "0.17"
  runtime = "external"
  program = "tags.py"
  interpreter = "python3"
  ```

- **The program speaks JSON-RPC 2.0** over its standard input and
  output, framed with `Content-Length` headers. Moonglow sends one
  request, `run`, and the program calls the API by the names of the
  reference and answers `run` with what a handler returns. A job has one
  process. [Writing plugins](../manual/16-writing-plugins.md#programs)
  tells how to write one, and the
  [API reference](../manual/17-plugin-api.md#programs) has the
  protocol, the encoding of values, and the limits.
- **A program runs with the user's rights outside the Luau sandbox.**
  Moonglow starts one only after an answer for that program alone, for
  its files, its interpreter, and its location. The answer to a project's
  script plugins (Allow All), an enabled plugin id, the same files in
  another place, `--yes`, and `--allow-project-plugins` allow nothing.
  `mg` allows one program for one run with
  `--allow-external ID=sha256:DIGEST`, and a project's program for good
  with `mg plugin allow PROJECT ID --external`. `mg plugin list` shows
  the digest.
- **A job succeeds only if** the program answers `run`, sends nothing
  more, and ends by itself with exit status 0. If it fails, the job
  changes nothing.
- **A save refusal stands even if the handler then fails or times
  out.** This also applies to Luau plugins written for earlier
  versions. A failure on its own still gives a warning. Moonglow
  discards any fixes the failed handler offered.
- **Typed 64-bit integers keep all their digits.** Luau and external
  programs can pass decimal text to `mg.dword64` and `mg.int64` and
  use the result in an edit, including a whole GFF document.
- **Give each column once in `twoda:add_row`.** A row that gives both
  `Name` and `name` now fails. Earlier versions kept whichever value
  they read last, and the order could vary. This applies to earlier API
  versions too.
- **The 512 MB limit counts table edits and descriptions more closely.**
  Each copy of a value counts. A method kept on its own still holds its
  table or description. A table can fit even when writing it with all
  its columns aligned would take too much room.

`mg plugin check`,
`mg plugin pack`, and the install of an archive read an external
plugin's manifest and files and never start its program.

## 0.16

Plugins written for 0.15 and earlier keep working. Set `api = "0.16"`
to use the new argument to `d:faults`, where `d` is a description from
`mg.twoda.describe`.

- `d:faults(t, lengths, true)` checks string numbers in the described
  columns against the job's talk tables. Give `nil` for `lengths` if you
  have no row counts to pass. Omit the last argument or give `false`
  to check the numbers without looking them up, as before.

## 0.15

Only an addition: a plugin written for 0.14 or before runs as it is,
and has nothing to change. A plugin that uses it says `api = "0.15"`.

- **`mg.vars.describe` and `mg.vars.described`** give the new keys of
  `variables.toml`: `form` (true where the variable has a field on
  the Project Variables page of Properties), `tag` (the kind of object
  whose tag the variable is), `resref` (the resource type that it
  names), and `label` (the name of its field). `type` can be
  `"bool"`, an Int of 0 or 1.

  ```lua
  local d = mg.vars.describe("return_point")
  if d and d.tag == "waypoint" then ... end
  ```

- **A panel can be a page of Properties**: `place = "properties"` and
  `for = "door, placeable"` (the kinds of object, as a command's `for`
  names them) on its `[panel]`. The handler gets what the Properties
  show as `ctx.selection` and `ctx.open` (with `together`), runs
  again after each edit, and its fields' and buttons' commands run on
  what the page shows. The page is not in Plugins › Panels. The example
  `lock-notes` is one.

  ```ini
  [panel]
  id = "lock"
  title = "Lock Notes"
  place = "properties"
  for = "door, placeable"
  ```

## 0.14

Only an addition: a plugin written for 0.13 or before runs as it is,
and has nothing to change. A plugin that uses it says `api = "0.14"`.
The Domains of Dread asked for it.

- **`ctx.project:set_claim(area, column, value)`**: sets one cell of
  the project's claims table, in the row of `area`, as Claim This
  Area writes it. Text or a number is written as text; nil writes
  `****`. It gives true, or nil and the reason. Only a command can
  call it (anywhere else it is an error), so `mg verify` cannot write
  the table; `mg plugin run` writes it with `--yes`. The first call
  of a job asks the user. It does not add rows, and does not set the
  `Area` column. Undo does not take it back.

  ```lua
  local ok, why = ctx.project:set_claim("kz_square", "World", "barovia")
  ```

## 0.13

In Moonglow 5.14.0. Only additions: a plugin written for 0.12 or
before runs as it is, and has nothing to change. A plugin that uses
what is new says `api = "0.13"`. The Domains of Dread asked for them.

- **`ctx.project:claims()`** and **`ctx.project:claim(area)`**: the
  project's claims table (`[claims] file`), as the Claims Table window
  reads it. `claims()` is nil where the project names no table, or
  where the table cannot be read (a table with git conflict markers
  cannot be read); else its `file`, its `columns` in order, and its
  `rows`. Each row has every cell by column name (a team's own
  columns too; `****` is nil), `merged`, and `holder` (the code of the
  builder that holds the area). `claim(area)` is one area's row. A check, a command, and an
  event can read them, in the window, under `mg plugin run`, and
  under `mg verify`.

  ```lua
  local row = ctx.project:claim("kz_square")
  if row and row.merged then ctx.log:warn("kz_square is merged") end
  ```

- **`ctx.module:haks()`**: the module's haks in its order, each with
  where Moonglow finds it (`from`: `"user"`, `"workshop"`,
  `"game"`, or `"nwsync"`) and, for a hak file, its `path`,
  `size`, and `modified`. A hak found nowhere has `found = false`.
  `"nwsync"` is only for a hak that the origins file of the NWSync
  manifest names. Without an origins file, a hak that is not on disk
  has `found = false`.
- **`ctx.ui:status(text)`**: the plugin's own line in the status bar,
  marked with its name, until it is set again or `ctx.ui:status(nil)`
  removes it. `mg` logs it. It does nothing in a panel or a layer.
- The `module-opened` event is unchanged. The manual now names it as
  the hook for a project's opening. A project's `[commands] on_open`
  (a Moonglow feature, not an API one) runs one of its commands after
  it.

## 0.12

In Moonglow 5.11.0. Only additions: a plugin written for 0.11 or
before runs as it is, and has nothing to change. A plugin that uses
what is new says `api = "0.12"`.

- **Layers**: `[layer]` in the manifest and `mg.layer(id, handler)`.
  The handler gets an area's resref and returns models (or rows of
  `visualeffects.2da`), each at a point or on a placed object, which
  Moonglow draws in the area's view while the plugin is enabled.
  Nothing of it is saved, checked or picked. A plugin's tests hold what
  it returns (`layer`, `area` and `shows`).

  ```lua
  mg.layer("marks", function(ctx, area)
    return { { model = "plc_a01", at = { 15, 25, 0 }, turn = 90 } }
  end)
  ```

- **`ctx.ui:copy(text)`** puts text on the clipboard, in a command the
  user ran.

## 0.11

In Moonglow 5.5.0. Only an addition: a plugin written for 0.10 or
before runs as it is, and has nothing to change. A plugin that uses
what is new says `api = "0.11"`.

- **`mg.nwsync.status()`**, so that a team's plugin can tell whether
  the module's haks come from an NWSync server and in what state that
  content is: nil where the project names no source; else a table of
  the source (never the sign-in, only `signed_in`), whether your own
  file turns it off (`off`), the manifest in the game data (`manifest`,
  `from`, `arrived`, `resources`), the haks it holds and those found
  nowhere (`haks`, `by_origins`, `haks_missing`), your files on disk
  newer than it (`newer_on_disk`), how much of its data is here as last
  looked (`survey`, as `mg nwsync-status --json` names it), and a Sync
  or a clean-up of the cache under way (`syncing`, `cleaning`). It is
  what the window already knows: nothing is read or downloaded.

  ```lua
  local s = mg.nwsync.status()
  if s and s.survey and s.survey.missing > 0 then
    ctx.log:warn(`{s.survey.missing} data files are not downloaded yet`)
  end
  ```

## 0.10

In Moonglow 5.4.0. Only an addition: a plugin written for 0.9 or
before runs as it is, and has nothing to change. A plugin that uses
what is new says `api = "0.10"`.

- **Seeds for `ctx.terrain`**, so that an area painted by a plugin can
  be made again tile for tile. `ctx.terrain:seed(n)` begins the job's
  random choices again from `n` (the tiles and lights chosen from then
  on, `new_area`'s too); `ctx.terrain:open(area, { seed = n })` gives
  that area random choices of its own, whatever else the job does. The
  same calls in the same order on the same tiles choose the same tiles
  again. Without a seed, each run chooses anew, as before.

  ```lua
  ctx.terrain:seed(1234)
  local area = ctx.terrain:open("market", { seed = 7 })
  area:paint(2, 3, "Grass")
  ```

## 0.9

In Moonglow 3.18.0. Only an addition: a plugin written for 0.8 or
before runs as it is, and has nothing to change. A plugin that uses
what is new says `api = "0.9"`, so that an older Moonglow refuses it
with the reason rather than failing in its panel.

- A panel's **fields**: an element `{ type = "field", kind = …, id,
  label, value, … }`, a form's field in a panel (`kind` is what a form's
  field's `type` is: `"text"`, `"number"`, `"check"`, `"choice"`,
  `"color"`; `value` is what it shows; `min`, `max`, `choices` and a
  color's `variable` as a form's). Moonglow keeps each field's value, by
  its id, while the panel is drawn again: the field takes the `value`
  the handler gives when it is not the one it gave the last time, and
  otherwise keeps what the user set. A color's `variable` draws the
  color on the placed objects selected while its picker is open, as a
  form's does. With `command`, one of the plugin's commands, the field
  runs it when the user sets it: a color when its picker closes, text
  when it is left, a number when it is let go, a check or a choice at
  once. The example `tint-panel` is a panel whose color field shows the
  tint of the placeable selected and sets it.

  ```lua
  mg.panel("tint", function(ctx)
    return {
      { type = "field", kind = "color", id = "tint", label = "Tint",
        value = "#2a4d8f", variable = "tdod_tint", command = "set-tint" },
    }
  end)
  ```

- `ctx.values`: a command run from a panel (its button, a list's item,
  a field set) gets the panel's fields' values, by field id, as a form's
  come back. Run from anywhere else (a menu, a key, a fix, `mg plugin
  run`), and in every other handler, it is an empty table. A plugin's
  own test gives a command's with `values = { … }`.
- A choice's options (a form's and a panel's) may be `{ text =
  "Crimson", color = "#a01010" }`: a swatch of the color is drawn before
  the text, in the list and in the box. Its value is still the text.
- The window of a plugin's job (its questions and forms) is headed by
  the command's title alone (`Tint`, not `Pick tint: Tint`; the plugin's
  name shows on hover), and no longer dims the window behind it.

Since Moonglow 4.0.0, still as API 0.9, a plugin meets limits and
refusals it did not before ([Limits](../manual/17-plugin-api.md#limits)).
A plugin that stayed within what the manual said has nothing to change;
one that leaned on what follows fails where it used to go on:

- What Moonglow holds for a job besides the plugin's own 256 MB (the
  tables and talk tables it makes, the pictures it has decoded, its
  edits and the files it wants written) may be 512 MB: the call that
  would go past that fails, and the job with it unless it catches the
  error. What the plugin has let go of does not count.
- `folder:files()` fails on a folder of more than 20,000 files; it
  returned the first 20,000 without a word.
- `ctx.edit:write`, `write_bytes` and `write_gff` refuse a new resource
  whose name no file can have (`a/b.nss`): a folder module or a nasher
  project could not be saved with it. A resource the module has already
  is written as before.
- A number that is not finite (`0/0`, `math.huge`) is refused where a
  plugin or its user gives one: a form's `default`, `min` and `max` (and
  a `min` above its `max`), an answer of `mg plugin run --answer`, a
  float field set with `ctx.edit:set` past a float's range, a pixel's
  place in `image:pixel`.
- `mg.image` refuses a picture of more than 64 million pixels by its
  header, before decoding it, and `ctx.game:bytes` reads no more than
  64 MB of a file put into a hak with `folder:to_hak`, as `folder:bytes`
  does.
- A plugin's folder of more than 16 MB or 500 files is refused before
  any of it is read, and `mg plugin check`, `mg plugin pack` and an
  archive about to be installed give a plugin's code 5 seconds to load.
- `ctx.edit:set` of a ResRef field keeps a letter outside ASCII as the
  module's codepage has it (`café_01`), and `ctx.module:gff`, `text` and
  the like take a resource's name as such a field reads (`œuvre.dlg`, a
  Polish module's letters) as well as the way `ctx.module:resources()`
  lists it.
- A choice (a form's field, a panel's) has at most 2,000 options, each
  of at most 1,000 characters; one of more, or with a longer option, is
  refused with the reason (the form is not shown, the panel shows the
  error). An option's text is its value, so it is not cut.
- A number field starts within its `min` and `max`: what it is given
  outside them (or 0, given nothing, with a `min` above it) is held to
  them. A panel's number field no longer runs its `command` when the
  panel is drawn with such a value.
- A panel's button or item that names a place (`on`, `open`) acts only
  on the module the panel was drawn from. Clicked after the module
  changed (and before the panel was drawn again), it does nothing, the
  log says so, and the panel is drawn again; a panel whose manifest
  says `refresh = "edits"` is seldom caught so. A button that names no
  place runs on what is selected, as before.

What an installed plugin's events were allowed (a folder, a yes to
write) is kept for its code, by a digest of its files, as a project's
plugin's is: an author who edits an installed plugin's files by hand,
under the same version, is asked its questions again. What an earlier
Moonglow kept by the plugin's id and version is kept for its code as it
is at its first event, once; a user who upgrades is not asked again for
plugins nobody touched.

## 0.8

In Moonglow 3.16.0. Only an addition: a plugin written for 0.7 or
before runs as it is. A plugin that uses a color field says
`api = "0.8"`, so that an older Moonglow refuses it with the reason
rather than failing at the form.

- A form's field (`ctx.ui:form`, a wizard's page) may be a **color**:
  `type = "color"`, its `default` and its value `"#rrggbb"`. Its swatch
  opens the picker the Properties windows have (paste a color into it,
  copy one out). With `variable`, the name of a string variable, the
  placed objects the command was run on are drawn in the area with that
  variable set to the color while it is being picked, as the Variables
  page draws a tint being picked; nothing is set until the plugin sets
  it. `mg plugin run` takes one as `--answer ID=#rrggbb`. The example
  `pick-tint` is a right-click command that picks a placeable's
  `tdod_tint`.

  ```lua
  local answers = ctx.ui:form({
    title = "Tint",
    fields = {
      { id = "tint", label = "Color", type = "color", default = "#2a4d8f", variable = "tdod_tint" },
    },
  })
  ```

## 0.7

In Moonglow 3.14.0. Only an addition: a plugin written for 0.6 or
before runs as it is. A plugin that puts its commands in submenus says
`api = "0.7"`; a manifest with `menu` and an earlier `api` is refused,
with the reason.

- Submenus: a `[command]`'s `menu` names the submenu it is in, nested
  with `›` (or `>`) between the names, in every menu the command is in
  (its right-click menus and the Plugins menu). Each submenu is made
  once, where the first command naming it is, its commands in the
  manifest's order; a command without `menu` stays in the menu itself.
  The Command Palette, Options › Keyboard, the Plugins window and `mg
  plugin list` name the command by its whole path (`Make › Crafting ›
  Workbench…`), and `mg plugin list --json` gives it as `menu`.

  ```ini
  [command]
  id = "workbench"
  title = "Workbench…"
  for = "placeable"
  menu = "Make › Crafting"
  ```

## 0.6

In Moonglow 3.3.0. Only additions: a plugin written for 0.5 or before
runs as it is. A plugin that uses what is new says `api = "0.6"`; a
manifest with any of the new sections and an earlier `api` is refused,
with the reason. The design is the proposal's "API 0.6".

- Exporters: `[exporter]` (`id`, `title`, `hint`, `to = "file"` or
  `"folder"`, `extension`, `for`) and `mg.exporter(id, function(ctx,
  out))`, in File › Export: the user chooses the file or the folder
  first, and the exporter writes it with `out:write(bytes)` (a folder's
  files with `out:write(name, bytes)`; `out.name` is its name). It only
  reads; one that edits, or writes a hak or elsewhere, fails. With
  `for`, it exports what is selected, and is offered only then. `mg
  plugin export MODULE PLUGIN ID OUT`.
- Importers: `[importer]` (`id`, `title`, `hint`, `from = "file"` or
  `"folder"`, `extensions`) and `mg.importer(id, function(ctx, source))`,
  in File › Import: `source` is the file or the folder the user chose,
  as `ctx.ui:open_file` and `open_folder` give them; its edits are one
  step of Undo, named by what it returns or "Import" and its title. `mg
  plugin import MODULE PLUGIN ID SOURCE`.
- Wizards: `[wizard]` (`id`, `title`, `hint`) and `mg.wizard(id, {
  pages = { … }, finish = function(ctx, answers) })`, in the Wizards
  menu: pages asked in turn with Back, Next and Finish (each a table, or
  a function of the answers so far, nil to skip it; `check` keeps a page
  with what is wrong), `answers` by field id, the edits at Finish as one
  step of Undo, Cancel making nothing. `mg plugin wizard MODULE PLUGIN
  ID`, its pages answered by `--answers FILE` (JSON) and `--answer`;
  `mg plugin run` takes `--answers` too.
- Panels: `[panel]` (`id`, `title`, `hint`, `refresh = "edits,
  selection"`) and `mg.panel(id, function(ctx) return { … } end)`, a pane
  of Plugins › Panels showing the elements it returns (`heading`,
  `text`, `value`, `separator`, `button` running one of the plugin's
  commands, `list` of items that open what they name or run a command),
  drawn by Moonglow; run beside the window, within 250 ms, at most 2,000
  elements; it only reads. Not in `mg`.
- A plugin's own tests: `export`, `import`, `wizard` and `panel`, with
  `to` and `content` (an export's file and what it has) and `shows`
  (what a panel shows). `mg plugin list` lists the new kinds.
- The host: `Question::Page` and `Answer::Page` (a wizard's page and its
  answer), and `Host::interactive` (whether a page's check that objects
  asks again, or ends the wizard).

## 0.5

In Moonglow 3.3.0. Only additions: a plugin written for 0.4 or before
runs as it is. A plugin that uses what is new says `api = "0.5"`; a
manifest that declares what 0.5 added and says an earlier API is
refused, with the reason.

- `area:batch(f)`: an area's strokes made at once. Its tiles are read
  once, `f`'s strokes made on them (what it reads back is what they
  left), and the tiles that changed go in when it returns, as one edit
  of the area's tile list; if it fails, none of them. A stroke that
  changes many tiles outside a batch is one edit of the list too.
- Settings of three more kinds, `float` (a number with a fraction,
  with `min` and `max`), `list` (texts; with `choices`, each one of
  them) and `color` (`"#rrggbb"`); a `string` held to a `pattern` (a
  regular expression its whole text matches); a `path` whose form picks
  a folder (`pick = "folder"`). `ctx.settings` reads a float as a
  number and a list as a table of texts, and `ctx.settings:set` takes
  them so. A manifest with any of these and an earlier `api` is refused.
- A command's `for` (and an event's) takes a kind's placed objects
  alone (`"placed creature"`) or its blueprints alone (`"creature
  blueprint"`), where `"creature"` is both; `tile`, the tiles selected
  in an area's view (an entry's `kind` `"tile"`, with `index`, `x` and
  `y`); and another resource's type (`nss`, `dlg`…). The commands are
  also in the menus of a palette's category and a module tree's group
  (run on every one of them), a Properties window's tab, the script
  editor, and the rows of Find References and Advanced Search; an
  area's are in the area view's menu with objects selected too (**The
  Area**). From the Plugins menu, a command runs on what is chosen in
  the pane last clicked in. `ctx.open.together` lists those edited
  together in one Properties window. `mg plugin run --select` takes a
  tile as `tavern.are/Tile_List[5]`.
- A fix that asks: `ctx.fix(label, { command = "retag", on = s? })`,
  a finding's fix whose button runs one of the plugin's commands on what
  the finding is about (`on`, or the finding's resource), which asks with
  its form. It records no edits; `mg verify --fix` does not make it.
- Events: `resource-created` fires for the Script Wizard, New Script
  (`by = "new-script"`), a new NUI window (`"new-nui"`) and an import
  (`"import"`), and an event's `for` takes a resource's type (`nss`);
  Save As asks the `resource-saving` handlers as Save does;
  `ctx.event.changed` gives a script's (a text's) lines that differ;
  the time at-once handlers have is set in Manage Plugins; `mg set` and
  `mg apply` take `--strict`, and `mg rename`, `replace`, `areas`,
  `update-instances` and `import` run the project's plugins' save events.
- A plugin's tests: `haks` and `written` hold what a job writes
  outside the module (nothing is written); `mg plugin test` takes a
  folder of plugins; `mg plugin check` reads the test files; Manage
  Plugins runs them (Run Tests).
- Settings of scope `user` are kept in Moonglow's own folder
  (`plugin-settings.json`), which `mg` reads and keeps too: with `mg
  plugin run` a plugin reads the values the user set in the window, and
  what it sets of that scope is kept.

## 0.4

In Moonglow 2.1.0. In short: a plugin learns what the user is
working on (the selection, what is open) and is offered in the menus of
what it is for; it comes with a project; it keeps settings; a check
offers fixes; a plugin has tests of its own; and it acts on what the
user does: before a save (warning of it or refusing it), and on what a
paste, a placing or a wizard makes (editing it within the same step of
Undo).

Only additions: a
plugin written for 0.1, 0.2 or 0.3 runs as it is (its `ctx` has the new
fields too, `selection`, `open` and `settings`, and a check's `fix`;
nothing it had changed, but for a finding's `fix`, below). A plugin that
uses what is new says `api = "0.4"`; a manifest that gives a command a
`for`, declares a `[setting]`, or an `[event]` on one of the new
events, and says an earlier API is refused, with the reason.

- `ctx.selection`: what a command is run on, a list of entries that each
  say what it is (`kind`: `"placeable"`, `"area"`…; `blueprint`;
  `module`), where it is (`resource` and `path`, as `ctx.edit` takes
  them; `area`, `index`) and its `tag` and `resref`. From a right-click
  menu, what was clicked; from the Plugins menu, the Command Palette or
  a key, the objects selected in the area view in front or else the
  blueprints selected in the palette. Empty in checks and events.
- `ctx.open`: the area or editor in front, as such an entry, or nil.
- A command's `for` in the manifest (`for = "placeable, creature"`, or
  `"area"`): the command is in the right-click menus of those kinds, in
  the area view, the module tree and the palettes, above the
  Variables and Properties that end a menu. A command with no `for` is
  in the Plugins menu alone, as before; one with it is there too.
- `mg plugin run` takes `--select` (as often as needed: `guard.utc`,
  `tavern.are`, `tavern.git/Placeable List[3]`) and `--open`, and
  `mg plugin list` says what each command is for.
- Quick fixes: a finding's `fix`, made in a check with
  `ctx.fix(label)`, whose methods are `ctx.edit`'s and record edits
  without making them. Verify Module shows a button with the label
  beside the finding, and makes the edits only when it is clicked, as
  one step of Undo; `mg verify --fix CHECK` makes a check's fixes, and
  `mg verify --json` gives each finding's fix as an edit file. A
  finding's `fix` that is not one made with `ctx.fix` is now an error
  (before, a key the finding did not have was passed over).
- A plugin's own tests: files `tests/*.toml` in its folder, each naming
  a fixture module and the checks, commands and events to run on it,
  with what is to come of each; `mg plugin test DIR` runs them, with an
  exit and a summary for a build pipeline. `mg plugin pack` leaves
  `tests/` out of the archive. The `tag-conventions` example has both.
- Settings: a `[setting]` section in the manifest for each value the
  plugin keeps (`id`, `type`: `string`, `int`, `bool`, `choice` or
  `path`; `default`, `label`, `help`, `choices`, `min`, `max`; `scope`:
  `user`, kept in Moonglow's settings, `project`, in the project's
  `moonglow.toml` under `[plugins."<id>"]`, or `user-project`, in its
  `.moonglow/user.toml`). The plugin reads them as `ctx.settings.<id>`
  (and `for id, value in ctx.settings`) and sets one with
  `ctx.settings:set(id, value)` (nil: its default), which Moonglow keeps
  when the job is done; a check only reads them. Manage Plugins has a
  form for them (Settings…). `mg plugin run --setting ID=VALUE`, and a
  test's `settings` and `set` (`mg plugin test`). The `builder-tags`
  example uses them.
- A project's own plugins: plugins in a project's `plugins/` (or the
  folder its `moonglow.toml` names, `[plugins] folder`) come with its
  checkout and run once the builder allows them, asked when the project
  is opened; the answer holds for the plugin's content (a digest of its
  files, which it runs from), so a changed one is asked about again, and
  is kept in Moonglow's own folder, never in the project (a checkout
  can't come with its plugins allowed). No change to a plugin's code: one
  of a project is written as any other. `mg verify` runs a project's
  plugins as the builder allowed them, or every one with
  `--allow-project-plugins`; `mg plugin list --project` lists them and
  `mg plugin allow` answers for them.
- A resource's own events: `on = "resource-saving"` (before a save,
  for each resource it would write: `ctx.event.resource`, its `kind`,
  `old` and `new` as plain values or text, `changed` as lines; the
  handler warns, `ctx.event:warn(text, fix?)`, which the user is asked
  about before anything is written, or refuses, `ctx.event:refuse(text,
  fix?)`, which stops the save; a fix is one made with `ctx.fix`) and
  `"resource-saved"` (after, for each resource written). Around a save
  a plugin only reads: a handler of either that edits fails. A manifest
  narrows them to types of resource with `types = "are, git"`.
- Objects placed or pasted: `on = "object-placed"` and
  `"object-pasted"` (`ctx.event.objects`, entries as a selection's;
  `ctx.event.area`, `ctx.event.by`), narrowed with `for` as a command
  is. Their edits are part of the placing's or the paste's own step of
  Undo.
- The after-create hook: `on = "resource-created"`, for each resource a
  wizard (area, creature, item, placeable, door…), Add to Palette, Setup
  Store or a copy makes (`ctx.event.resource`, `kind`, `made`, `by`),
  narrowed with `for`; it may edit what was made at once, in the same
  step of Undo, after Moonglow's own work (the builder code, the
  project's store rules).
- The events that run within what the user does (all but those after a
  save, and `module-opened`) have a time budget of 5 seconds a plugin,
  nobody to ask and nothing written outside the module; one that fails
  is said and left out (before a save, a warning: never a refusal).
- `ctx.event.resources` is also every resource a save writes, for a
  resource saving or saved.
- With `mg`: `mg set` and `mg apply` take `--plugins` and run the save's
  events (a refusal is an error, nothing written); `mg plugin run
  --event` runs the new events' handlers (`--was`, `--select`, `--by`);
  a plugin's tests take `was`, `by`, `select` for an event, and hold a
  save's handler to what it says (`warned`, `refused`); `mg plugin list`
  says what each event does. The `house-rules` example has all three.
- From the Domains of Dread's builder proposal (A1 to A6, and A8).

Since Moonglow 2.2.0, still as API 0.4 (only additions: a plugin that
says `api = "0.4"` runs as it did):

- `mg.struct_id(struct)`: a struct's id, of a table read with `gff`
  (where it is kept beside the table, as its path is, so that its
  fields are all the table holds) or with `raw` (its `__struct_id`). An
  equipped item's is its slot, which needed `raw` before.
- A test's `[[test.field]]` may name a list's item (`Equip_ItemList[2]`):
  there, or gone with `absent = true`.
- A plugin's tests bring their own game data: a folder `game/` beside
  the test file (or the one `game = "…"` names, in the file or a test),
  whose files `ctx.game` reads over the game's, as the game's development
  folder is; a test that reads only those runs with no game. `root =
  "…"` names the game a test reads, in place of the one `mg` finds. A
  test that fails having read something its game data has not says which,
  and where to put it.
- From the Domains of Dread's notes on setting up their project.

Since Moonglow 2.3.0, still as API 0.4 (only additions: a plugin that
says `api = "0.4"` runs as it did, and its tests read as they did):

- A test's `root = false` (in the file, or in one test) reads no game:
  its game data is its game folder and the fixture alone, whatever game
  `mg` finds; `root = true` reads that one, over a file's `false`. A
  root that is no game names `root = false` in its error.
- A test that passes having read from the game what its game data has
  not (in a `pcall`) is told so in a note: under its line, in the JSON
  (`notes`, `noted`) and the summary; it stays passed. A test with no
  game that lists the game's resources (`ctx.game:resources()`) is
  told the list is only the fixture's and its game folder's.
- `builtin = "id"` in a test runs one of Moonglow's own checks
  (`var-runtime`, `tag-unique`…) on the fixture, by the fixture's
  project file, held as a plugin's check is (`[[test.finding]]`, `fix`,
  `left`, `[[test.field]]`). The `tag-conventions` example has one.
- From the Domains of Dread's notes on 2.2.0.

Since Moonglow 2.13.0, still as API 0.4 (only additions: a plugin that
says `api = "0.4"` runs as it did; of its tests, those that held what
changed, below, to what it was):

- `mg.vars.describe(name)` and `mg.vars.described()`: the variables the
  module's project describes (`variables.toml`), each a table (`name`,
  `pattern`, `type`, `on`, `values`, `help`, `runtime`…), as the
  Variables window and `mg vars` read them.
- `ctx.module:new_name(name, kind)`: a name for a new resource as the
  window proposes one, with the builder's code in the project's pattern,
  the first free (`ab_gateguard.utc`).
- A test's `builtin` takes a list of Moonglow's checks, or `"all"`.
- A test's game folder may bring a `dialog.tlk`, the fixture's custom
  talk table and, in its `hak/`, the fixture's haks; with no talk table
  to count by, `2da-strref`, `custom-tlk` and `2da-described` say
  nothing of strings they can't count (a test that names one of the
  first two is told it can't test it, one that runs them as part of
  more, in a note).
- With no game and no game folder, a test's `ctx.game` is the fixture
  (it was empty), as Moonglow's is the game with the module over it.
- What is `left` after a test's fixes is found on the module as fixed
  through the game's data too (a fixed 2DA of the module's, read with
  `ctx.game:table`), not only through `ctx.module`.
- `mg.twoda.kinds` knows more: `"table"` (a column naming another
  table, `classes.FeatsTable`), a class's requirements (`cls_pres_*`'s
  `ReqParam1`, a table `{ by, rows }`: a row of the table its `ReqType`
  chooses), the item property tables (`itempropdef.2da`'s strings and
  rows, the `Name` of the tables it names), `appearance.FOOTSTEPTYPE`,
  and, with the game's data, a table by the column that names it.
- `twoda:write()` of a table read from a file keeps that file's layout
  (the file itself, where the table is unchanged).
- `mg.tlk.new(language?)`, `tlk.language` and `tlk:set_language(code)`:
  a talk table in another language than English, its text in that
  language's codepage.
- From the Domains of Dread's notes on 2.1.0 and 2.2.0, and their
  builder proposal (C1).

Moonglow 3.0.0, still as API 0.4 (only additions: a plugin that
says `api = "0.4"` runs as it did):

- An overridden copy the resource browser opened (a resource as a lower
  layer of the load order has it) is `ctx.open`, with its type as
  `kind` and its layer's label as `selected.layer` (it was nil); `mg
  plugin run --open name.ext@LAYER` names one.
- `ctx.game:gff`, `text` and `bytes` take a layer's label after the
  name, and read that layer's copy.
- From a builder's report on 2.0.0.

## 0.3

In Moonglow 1.21.0. Only additions: a plugin written for 0.1 or 0.2 runs
as it is. A plugin that uses what is new says `api = "0.3"`.

- `mg.twoda`: `parse` and `new` make a 2DA a plugin can change
  (`twoda:set`, `add_row`, `add_column`) and write out (`twoda:write`,
  laid out as the game's own tables are), and `kinds` says which columns
  of a table hold a talk-table string or a model, as Verify Module knows
  them. What `ctx.game:table` gives can be changed and written too: it
  is the plugin's own copy. Since Moonglow 1.21.2 `kinds` also says
  which columns name a row of another table (`"row:feat"`), still as
  API 0.3: a plugin that reads only `"strref"` and `"model"` is as it
  was. Since Moonglow 1.23.0 `mg.twoda.describe` reads a table's
  description (`name.2da.toml`) and holds a table to it, still as API
  0.3.
- `mg.tlk`: `parse` and `new` make a talk table to read, change and
  write (`tlk:get`, `set`, `add`, `write`).
- `folder:write`: files written into a folder the user chose
  (`ctx.ui:open_folder`), which they are asked to allow: into that
  folder only, by name.
- Events: an `[event]` section in the manifest (`on = "module-opened"`
  or `"module-saved"`) and `mg.on(id, handler)`; the handler runs as a
  command does, with what happened as `ctx.event`. In the window only;
  from Moonglow 1.21.3, `mg plugin run --event` runs one too.

## 0.2

In Moonglow 1.16.0. Only additions: a plugin written for 0.1 runs as it
is, and its manifest may go on saying `api = "0.1"`. A plugin that uses
what is new says `api = "0.2"`, so that a Moonglow without it refuses it
plainly.

- `ctx.ui:open_file` and `ctx.ui:open_folder`: a file or a folder the
  user chooses, to read (a folder's files, and nothing outside it).
- `ctx.hak:write` and a folder's `to_hak`: resources for a hak of the
  user's hak folder, which the user is asked to allow; `ctx.hak:attach`
  lists a hak in the module. What a job puts into a hak, `ctx.game`
  reads in that job.
- `ctx.terrain`: `tilesets`, `new_area` (an area as the Area Wizard
  makes it) and `open`, an area's terrain to read and paint as the area
  editor's brushes do: `corner`, `tile`, `paint`, `raise`, `set_height`,
  `place_group`, `set_tile`; and, from Moonglow 1.16.1, `cross` (roads,
  streams, walls), `erase` and the list `crossers`.
- `mg.image`: a PNG, TGA or DDS picture decoded, to read its pixels.
- `mg plugin run` takes `--file` (what the plugin gets where it asks for
  a file or folder) and `--hak-dir`.

## 0.1

The first version, in Moonglow 1.0.0. Experimental.

- A manifest, `plugin.cfg`: `[plugin]`, and a `[command]` or `[check]`
  for each thing added.
- `mg.command` and `mg.check` register handlers; typed values
  (`mg.int`…) and `mg.path`.
- A handler's `ctx`: `ctx.module` and `ctx.game` to read, `ctx.edit` for
  a command's changes (fields, list items, whole resources),
  `ctx.log`, `ctx.progress`, `ctx.ui` (message, confirm, form) and
  `ctx.plugin`.
- `require` for the plugin's own files.
