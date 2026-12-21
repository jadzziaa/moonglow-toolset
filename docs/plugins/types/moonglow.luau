--!strict
-- The types of Moonglow's plugin API, version 0.18, for editors that check
-- Luau (luau-lsp): point the alias "moonglow" at this file in a `.luaurc`
-- in or above your plugin's folder, and `require("@moonglow")` is typed
-- and completed:
--
--     { "aliases": { "moonglow": "./types/moonglow" } }
--
-- Moonglow itself never reads this file (it serves "@moonglow" itself):
-- the functions here do nothing. A plugin that is a program of its own
-- (`runtime = "external"`, API 0.17) has no Luau and no use for it.

-- A value with its type, as `mg gff` writes fields: { type = "int", value = 3 }.
export type Value = { type: string, value: any }

-- A struct read with `gff`: its fields by label. Numbers and text are
-- plain; a list is its items from 1; a localized string is its texts by
-- language number, with `strref`.
export type Struct = { [string]: any }

export type Finding = {
    resource: string,
    at: string?,
    message: string,
    severity: ("warning" | "error")?,
    -- Its fix, made with ctx.fix (API 0.4).
    fix: Fix?,
}

-- A choice's option: its text, or (API 0.9) its text and the color of
-- the swatch drawn before it. The field's value is the text.
export type ChoiceOption = string | { text: string, color: string? }

export type FormField = {
    id: string,
    label: string?,
    type: ("text" | "number" | "check" | "choice" | "color")?,
    default: any?,
    min: number?,
    max: number?,
    choices: { ChoiceOption }?,
    -- A color's (API 0.8): the string variable the objects are drawn with
    -- while it is picked.
    variable: string?,
}

export type Form = { title: string?, fields: { FormField } }

export type Reader = {
    resources: (self: Reader, kind: string?) -> { string },
    has: (self: Reader, name: string) -> boolean,
    raw: (self: Reader, name: string, path: string?) -> Struct,
}

-- One of the game's 2DA tables. Rows count from 0, as in the file; a cell
-- that is empty (****) is nil.
export type TwoDa = {
    rows: number,
    columns: { string },
    get: (self: TwoDa, row: number, column: string) -> string?,
    set: (self: TwoDa, row: number, column: string, value: (string | number)?) -> (),
    add_row: (self: TwoDa, cells: { [string]: string | number }?) -> number,
    add_column: (self: TwoDa, name: string) -> (),
    write: (self: TwoDa) -> string,
}

export type TlkLine = { text: string, sound: string?, sound_length: number? }

export type Tlk = {
    lines: number,
    -- Its language's two-letter code ("en", "fr", "de", "it", "es", "pl").
    language: string,
    set_language: (self: Tlk, code: string) -> (),
    get: (self: Tlk, line: number) -> TlkLine?,
    set: (self: Tlk, line: number, value: (string | TlkLine)?) -> (),
    add: (self: Tlk, value: string | TlkLine) -> number,
    write: (self: Tlk) -> string,
}

-- The module: its resources, and a name for a new one as the window
-- proposes it (the builder's code in the team's pattern, the first free).
export type Module = Reader & {
    gff: (self: Module, name: string) -> Struct,
    text: (self: Module, name: string) -> string,
    bytes: (self: Module, name: string) -> string,
    new_name: (self: Module, name: string, kind: string) -> string,
    -- The module's haks in its order, each where it is found (API 0.13);
    -- nil without a game install.
    haks: (self: Module) -> { ModuleHak }?,
}

-- One of the module's haks (API 0.13): where it is found ("user",
-- "workshop", "game" or "nwsync", which the manifest's origins file
-- names), and its file on disk.
export type ModuleHak = {
    name: string,
    found: boolean,
    from: string?,
    path: string?,
    size: number?,
    modified: number?,
}

-- A row of the claims table (API 0.13): every cell by column name
-- (`****` is nil), whether the area is merged, and the builder's code
-- that holds it.
export type ClaimRow = { [string]: any } & {
    merged: boolean,
    holder: string?,
}

-- The claims table (API 0.13).
export type Claims = {
    file: string,
    columns: { string },
    rows: { ClaimRow },
}

-- What the module's project says (API 0.13).
export type Project = {
    claims: (self: Project) -> Claims?,
    claim: (self: Project, area: string) -> ClaimRow?,
    -- Sets one cell of the claims table, in a command only (API 0.14):
    -- true, or nil and the reason it was not set.
    set_claim: (self: Project, area: string, column: string, value: (string | number)?) -> (boolean?, string?),
}

export type Game = Reader & {
    -- (A layer's label after the name: that layer's copy.)
    gff: (self: Game, name: string, layer: string?) -> Struct,
    text: (self: Game, name: string, layer: string?) -> string,
    bytes: (self: Game, name: string, layer: string?) -> string,
    table: (self: Game, name: string) -> TwoDa,
    string: (self: Game, strref: number) -> string?,
}

export type Edit = {
    set: (self: Edit, name: string, field: string, value: any, type: string?) -> (),
    remove: (self: Edit, name: string, field: string) -> (),
    insert: (self: Edit, name: string, list: string, item: Struct, index: number?) -> number,
    remove_item: (self: Edit, name: string, item: string) -> (),
    write: (self: Edit, name: string, text: string) -> (),
    write_bytes: (self: Edit, name: string, bytes: string) -> (),
    write_gff: (self: Edit, name: string, document: Struct) -> (),
    delete: (self: Edit, name: string) -> (),
}

-- A finding's fix, or a warning's (ctx.fix, in a check or a
-- resource-saving handler; API 0.4): ctx.edit's methods,
-- which record its edits and make none. The user makes them.
export type Fix = {
    label: string,
    set: (self: Fix, name: string, field: string, value: any, type: string?) -> (),
    remove: (self: Fix, name: string, field: string) -> (),
    insert: (self: Fix, name: string, list: string, item: Struct, index: number?) -> number,
    remove_item: (self: Fix, name: string, item: string) -> (),
    write: (self: Fix, name: string, text: string) -> (),
    write_bytes: (self: Fix, name: string, bytes: string) -> (),
    write_gff: (self: Fix, name: string, document: Struct) -> (),
    delete: (self: Fix, name: string) -> (),
}

export type Log = {
    info: (self: Log, text: string) -> (),
    warn: (self: Log, text: string) -> (),
    error: (self: Log, text: string) -> (),
}

-- A file of the user's that they chose: its name and its bytes.
export type File = {
    name: string,
    bytes: string,
}

-- A folder of the user's that they chose. Files are named by their path
-- in it, with "/" ("sub/file.txt"); nothing outside it is reached.
export type Folder = {
    name: string,
    files: (self: Folder) -> { string },
    bytes: (self: Folder, name: string) -> string,
    text: (self: Folder, name: string) -> string,
    to_hak: (self: Folder, hak: string, file: string, name: string?) -> (),
    write: (self: Folder, name: string, bytes: string) -> (),
}

export type Ui = {
    message: (self: Ui, text: string) -> (),
    confirm: (self: Ui, text: string) -> boolean,
    form: (self: Ui, form: Form) -> { [string]: any }?,
    open_file: (self: Ui, options: { title: string?, extensions: { string }? }?) -> File?,
    open_folder: (self: Ui, options: { title: string? }?) -> Folder?,
    -- Text to the clipboard, at most 1 MB, in a command (API 0.12).
    copy: (self: Ui, text: string) -> (),
    -- The plugin's line in the status bar, until set again; nil takes it
    -- away (API 0.13).
    status: (self: Ui, text: string?) -> (),
}

-- Resources for a hak of the user's hak folder (they are asked once for
-- each hak), and the module's list of haks.
export type Hak = {
    write: (self: Hak, hak: string, name: string, bytes: string) -> (),
    attach: (self: Hak, hak: string) -> (),
}

-- A picture decoded. Pixels count from 0, from the top left.
export type Image = {
    width: number,
    height: number,
    pixel: (self: Image, x: number, y: number) -> (number, number, number, number),
}

-- An area's terrain. Cells and corners count from the south-west, from 0:
-- an area `width` cells across has corners 0 to `width`.
export type Area = {
    resref: string,
    tileset: string,
    width: number,
    height: number,
    step: number,
    terrains: { string },
    crossers: { string },
    groups: { { name: string, rows: number, columns: number } },
    corner: (self: Area, x: number, y: number) -> (string, number),
    tile: (self: Area, x: number, y: number) -> { id: number, orientation: number, height: number },
    paint: (self: Area, x: number, y: number, terrain: string) -> boolean,
    raise: (self: Area, x: number, y: number, steps: number?) -> boolean,
    set_height: (self: Area, x: number, y: number, height: number) -> boolean,
    place_group: (self: Area, group: string, x: number, y: number, turns: number?) -> boolean,
    cross: (self: Area, crosser: string, path: { { number } }) -> boolean,
    erase: (self: Area, x: number, y: number) -> boolean,
    set_tile: (self: Area, x: number, y: number, id: number, orientation: number?, height: number?) -> (),
    -- Its strokes made at once (API 0.5): the tiles read once, put in when f returns.
    batch: (self: Area, f: () -> ...any) -> ...any,
}

export type Terrain = {
    tilesets: (self: Terrain) -> { { resref: string, name: string } },
    new_area: (self: Terrain, spec: { name: string, tileset: string, width: number, height: number }) -> string,
    -- A seed (API 0.10): the area's tiles and lights chosen by its own
    -- random choices, begun from it.
    open: (self: Terrain, area: string, options: { seed: number? }?) -> Area,
    -- The job's random choices begun again from n (API 0.10).
    seed: (self: Terrain, n: number) -> (),
}

-- Something selected or open in the window (API 0.4): what it is, and
-- where (the resource and path that ctx.edit takes: a field of it is
-- `path .. "/Tag"`).
export type Selected = {
    -- "creature", "placeable"... (placed, or a blueprint), "area", "tile"; for
    -- another editor open, or a layer's copy, its resource's type ("nss",
    -- "dlg").
    kind: string,
    resource: string,
    -- Where in the resource: "/Placeable List[3]"; "" for its root.
    path: string,
    -- A blueprint (of a palette, or the module tree), not a placed object.
    blueprint: boolean,
    -- In the module (false: one of the game's blueprints).
    module: boolean,
    -- The area's resref, for a placed object and an area.
    area: string?,
    -- A placed object's place in its list, or a tile's in Tile_List, from 0.
    index: number?,
    -- A tile's column and row, from 0 at the south-west (API 0.5).
    x: number?,
    y: number?,
    -- ctx.open edited together with others: each, itself first (API 0.5).
    together: { Selected }?,
    tag: string?,
    -- A blueprint's or an area's own; a placed object's blueprint.
    resref: string?,
    -- A layer's copy (ctx.open only: an overridden copy the resource
    -- browser opened): the layer's label ("key:nwn_base", "hak:castle").
    layer: string?,
}

-- The plugin's settings (API 0.4), as its manifest declares them
-- ([setting]): each read by its id (ctx.settings.code), and gone through
-- with `for id, value in ctx.settings`. A value is text (a string, a
-- choice, a path, a color as "#rrggbb"), a whole number (an int), a
-- number (a float; API 0.5), true or false (a bool), or a list of texts
-- (a list; API 0.5).
export type Settings = {
    -- Sets one, for Moonglow to keep where its scope says when the job is
    -- done (nil: back to its default). Not in a check.
    set: (self: Settings, id: string, value: (string | number | boolean | { string })?) -> (),
    [string]: string | number | boolean | { string },
}

-- What happened, for an event's handler (mg.on): its name, and what it is
-- of. Which fields there are depends on the event (API 0.4 for all but
-- module-opened's and module-saved's).
export type Event = {
    -- "module-opened", "module-saved", "resource-saving", "resource-saved",
    -- "object-placed", "object-pasted" or "resource-created".
    name: string,
    -- module-saved: the resources changed since the last save;
    -- resource-saving and resource-saved: all that the save writes.
    resources: { string }?,
    -- resource-saving, resource-saved, resource-created: the resource the
    -- handler is called for ("tavern.are"), and what it is ("area",
    -- "creature"..., else its type, "nss").
    resource: string?,
    kind: string?,
    -- resource-saving, resource-saved: the resource as it was and as it
    -- is (a GFF as ctx.module:gff reads one, another as text; nil: none),
    -- and for a GFF its differences, as lines ("/Tag: ... != ...").
    old: any,
    new: any,
    changed: { string }?,
    -- resource-created: every resource the user's action made.
    made: { string }?,
    -- object-placed, object-pasted: the objects (of the kinds the
    -- manifest's `for` names), and their area's resref.
    objects: { Selected }?,
    area: string?,
    -- What made them: "wizard", "add-to-palette", "setup-store", "copy",
    -- "palette", "gallery", "light", "create-waypoint", "paste".
    by: string?,
    -- resource-saving: a warning of the resource (the user is asked
    -- before the save goes on), or a refusal (the save stops), each with
    -- a fix made with ctx.fix that the user may make.
    warn: ((self: Event, text: string, fix: Fix?) -> ())?,
    refuse: ((self: Event, text: string, fix: Fix?) -> ())?,
}

export type Context = {
    -- What a command was run on (the objects selected in the area view,
    -- the blueprints in a palette, what was right-clicked); empty in a
    -- check and an event (API 0.4).
    selection: { Selected },
    -- The area or editor in front, if any (API 0.4).
    open: Selected?,
    -- The values of the panel's fields, by field id, for a command run
    -- from the panel (its button, or a field set); empty for a command run
    -- from anywhere else (API 0.9).
    values: { [string]: any },
    module: Module,
    game: Game,
    edit: Edit,
    hak: Hak,
    terrain: Terrain,
    -- What the module's project says (API 0.13).
    project: Project,
    log: Log,
    ui: Ui,
    progress: (done: number, total: number, note: string?) -> (),
    plugin: { id: string, name: string, version: string },
    -- The plugin's settings (API 0.4).
    settings: Settings,
    -- In an event's handler (mg.on): what happened.
    event: Event?,
    -- In a check's handler, and a resource-saving one's: a fix to give a
    -- finding or a warning (API 0.4).
    fix: ((label: string, asks: { command: string, on: { resource: string, path: string? }? }?) -> Fix)?,
}

-- Where an exporter writes (API 0.6): the file or the folder the user
-- chose, its name; `write` is the whole file (to a file), or a file of the
-- folder by name (to a folder).
export type Out = {
    name: string,
    write: ((self: Out, bytes: string) -> ()) & ((self: Out, name: string, bytes: string) -> ()),
}

-- A wizard's answers so far: every page's values, by field id.
export type Answers = { [string]: any }

-- A wizard's page (API 0.6): a form's fields, what it says above them,
-- and a check of what was given (text: what is wrong, and the page stays).
export type Page = {
    id: string?,
    title: string?,
    text: string?,
    fields: { FormField }?,
    check: ((ctx: Context, answers: Answers) -> string?)?,
}

export type Wizard = {
    -- Each a page, or a function that makes one from the answers so far
    -- (nil: the page is skipped).
    pages: { Page | (ctx: Context, answers: Answers) -> Page? },
    finish: (ctx: Context, answers: Answers) -> ...any,
}

-- An entry a panel's button or item names: as ctx.selection's, or its text
-- ("tavern.are", "tavern.git/Creature List[0]").
export type Entry = string | { resource: string, path: string? }

export type PanelItem = string | {
    text: string,
    hint: string?,
    open: Entry?,
    command: string?,
    on: (Entry | { Entry })?,
}

-- What a panel shows (API 0.6): each element a table with its type, or
-- text alone. A field (API 0.9) is a form's, its kind its `kind` and what
-- it shows its `value`; its `command` runs when the user sets it.
export type Element = string | {
    type: "heading" | "text" | "value" | "separator" | "button" | "list" | "field",
    text: string?,
    weak: boolean?,
    color: ("warning" | "error")?,
    label: string?,
    hint: string?,
    command: string?,
    on: (Entry | { Entry })?,
    items: { PanelItem }?,
    -- A field's (API 0.9).
    id: string?,
    kind: ("text" | "number" | "check" | "choice" | "color")?,
    value: any?,
    min: number?,
    max: number?,
    choices: { ChoiceOption }?,
    variable: string?,
}

-- What a layer adds to an area's view (API 0.12): a model or a row of
-- visualeffects.2da, at a point or on a placed object.
export type LayerEntry = {
    model: string?,
    vfx: number?,
    at: { number }?,
    on: Entry?,
    turn: number?,
    scale: number?,
    offset: { number }?,
}

-- A material preview (API 0.18). Every table the handler receives is frozen.
export type PreviewTable = {
    rows: number,
    columns: { string },
    get: (self: PreviewTable, row: number, column: string) -> string?,
}

export type PreviewGame = {
    table: (self: PreviewGame, name: string) -> PreviewTable,
}

export type PreviewContext = {
    settings: { [string]: string | number | boolean | { string } },
    game: PreviewGame,
}

export type PreviewTarget = {
    kind: "creature" | "door" | "item" | "placeable",
    source: "blueprint" | "instance",
    resource: string,
    area: string?,
    selected: boolean,
    fields: Struct,
}

-- Exactly one target and one value. A float has four components.
export type PreviewValue = { name: string }
    & ({ material: string } | { all: true })
    & ({ int: number } | { float: { number } })

local mg = {}

mg.api = "0.18"

-- A command's handler may return what Undo calls the change:
-- { label = "..." }, or the text alone.
function mg.command(id: string, handler: (ctx: Context) -> ...any) end
-- A check's handler returns its findings (none: an empty list, or nothing).
function mg.check(id: string, handler: (ctx: Context) -> { Finding }?) end

-- What the plugin does by itself on an event its manifest declares
-- ([event], on = "module-opened", "module-saved" and, since API 0.4,
-- "resource-saving", "resource-saved", "object-placed", "object-pasted"
-- or "resource-created"): ctx.event says what happened.
function mg.on(id: string, handler: (ctx: Context) -> ...any) end

-- An exporter (API 0.6): it reads, and writes only with out:write, where
-- the user chose. What it returns, as text, goes to the log.
function mg.exporter(id: string, handler: (ctx: Context, out: Out) -> ...any) end
-- An importer (API 0.6): source is the file, or the folder, the user chose.
-- It may return what Undo calls the change.
function mg.importer(id: string, handler: (ctx: Context, source: File | Folder) -> ...any) end
-- A wizard (API 0.6): its pages, asked in turn, and what its Finish does.
function mg.wizard(id: string, wizard: Wizard) end
-- A panel (API 0.6): what it shows, drawn by Moonglow; it only reads.
function mg.panel(id: string, handler: (ctx: Context) -> { Element }?) end
-- A layer (API 0.12): what it adds to the view of the area, by its resref;
-- it only reads.
function mg.layer(id: string, handler: (ctx: Context, area: string) -> { LayerEntry }?) end

-- Only reading the target, the plugin's settings and game tables.
function mg.preview(id: string, handler: (ctx: PreviewContext, target: PreviewTarget) -> { PreviewValue }) end

local function typed(type: string, value: any): Value
    return { type = type, value = value }
end

function mg.byte(value: number): Value return typed("byte", value) end
function mg.char(value: number): Value return typed("char", value) end
function mg.word(value: number): Value return typed("word", value) end
function mg.short(value: number): Value return typed("short", value) end
function mg.dword(value: number): Value return typed("dword", value) end
function mg.int(value: number): Value return typed("int", value) end
function mg.dword64(value: number | string): Value return typed("dword64", value) end
function mg.int64(value: number | string): Value return typed("int64", value) end
function mg.float(value: number): Value return typed("float", value) end
function mg.double(value: number): Value return typed("double", value) end
function mg.string(value: string): Value return typed("cexostring", value) end
function mg.resref(value: string): Value return typed("resref", value) end
-- Text (its English), or its texts by language number, with `strref`.
function mg.locstring(value: string | { [any]: any }): Value return typed("cexolocstring", value) end

-- A PNG, TGA or DDS picture decoded (`kind`: "png", "tga" or "dds", when
-- the bytes don't say).
function mg.image(bytes: string, kind: string?): Image
    return { width = 0, height = 0, pixel = function() return 0, 0, 0, 0 end }
end

-- Where a struct read with `gff` is, for the edits: "/ClassList[0]" ("" for
-- the root).
function mg.path(struct: Struct): string? return nil end

-- A struct's id (a list item's: an equipped item's slot, `Equip_ItemList`),
-- kept beside a table read with `gff`, never among its fields; a `raw`
-- struct's `__struct_id`. Nil for a table that is neither.
function mg.struct_id(struct: Struct | { [string]: any }): number? return nil end

-- A table's description (the text of its `name.2da.toml`): what each
-- column holds ("text", "int", "float", "list", "flags", "strref", or
-- "row:" and a table), a value's name, and what is wrong in a table.
export type Described = {
    rows: string?,
    columns: { [string]: string },
    notes: { string },
    name: (self: Described, column: string, value: string | number) -> string?,
    faults: (self: Described, table: TwoDa, lengths: { [string]: number }?, strings: boolean?) -> { { row: number, column: string, value: string?, message: string } },
}

-- 2DAs made, read (from a file's bytes) and written; `kinds` says which
-- columns of a table of the game's hold what ("strref", "model", or
-- "row:" and the table whose row it names, as "row:feat"); `describe`
-- reads a table's description, `scripts` the sources of the scripts
-- whose constants it names.
mg.twoda = {
    parse = function(bytes: string): TwoDa return nil :: any end,
    new = function(columns: { string }): TwoDa return nil :: any end,
    -- A column's kind, or for a row chosen by another column's value
    -- (a class's requirement), { by = column, rows = { value = table } }.
    kinds = function(name: string): { [string]: string | { by: string, rows: { [string]: string } } } return {} end,
    describe = function(text: string, scripts: { [string]: string }?): Described return nil :: any end,
}

-- A variable the module's project describes (`variables.toml`).
export type VarDescription = {
    name: string,
    pattern: boolean,
    file: string,
    line: number,
    type: string?,
    on: { string },
    help: string?,
    values: { { value: string, note: string? } },
    rows: number?,
    problem: string?,
    other: boolean,
    min: number?,
    max: number?,
    runtime: boolean,
    requires: { string },
    default: string?,
    -- Its field on Properties › Project Variables (API 0.15): shown
    -- there, the kind of object whose tag it is, the resource type it
    -- names, and the field's name.
    form: boolean,
    tag: string?,
    resref: string?,
    label: string?,
}

-- The project's described variables: a variable's description (of its
-- name, else the first pattern that takes it; nil for none), and all of
-- them, in the file's order.
mg.vars = {
    describe = function(name: string): VarDescription? return nil end,
    described = function(): { VarDescription } return {} end,
}

-- How much of a manifest's data is here, as last looked.
export type NwSyncSurvey = {
    resources: number,
    data_files: number,
    in_game_storage: number,
    in_cache: number,
    missing: number,
    missing_bytes: number,
}

-- The module's NWSync content as the job began (API 0.11). Never the
-- sign-in.
export type NwSyncStatus = {
    off: boolean,
    source: string,
    signed_in: boolean,
    manifest: string?,
    from: string?,
    arrived: number?,
    resources: number?,
    haks: { string },
    by_origins: boolean,
    haks_missing: { string },
    newer_on_disk: { string },
    survey: NwSyncSurvey?,
    syncing: boolean,
    cleaning: boolean,
}

-- The module's NWSync content (API 0.11): nil where its project names
-- no NWSync source.
mg.nwsync = {
    status = function(): NwSyncStatus? return nil end,
}

-- Talk tables made, read and written.
mg.tlk = {
    parse = function(bytes: string): Tlk return nil :: any end,
    new = function(language: string?): Tlk return nil :: any end,
}

return mg
