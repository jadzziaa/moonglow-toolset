local mg = require("@moonglow")

-- What stands where a tile is drawn: the game's invisible object.
local TAG = "tile_magic"
local BLUEPRINT = "plc_invisobj"
local APPEARANCE = 157

-- The script for an area's OnEnter: the same for every module, it reads
-- what each placeable's variables say. How the game draws a tile as an
-- effect (its light, and which way the offset turns) is the game's.
local SCRIPT = "tm_spawn.nss"
local FIRST_LINE = "// Tile magic (Moonglow's example plugin tile-magic): an area's OnEnter."
local SOURCE = FIRST_LINE
    .. [[

// On the first entry, puts the tile of each "tile_magic" placeable of the
// area on it, as a permanent visual effect. One without a tm_row (no row of
// visualeffects.2da has its tile) is left alone.
void main()
{
    if (GetLocalInt(OBJECT_SELF, "tm_spawned")) return;
    SetLocalInt(OBJECT_SELF, "tm_spawned", TRUE);
    object o = GetFirstObjectInArea(OBJECT_SELF);
    while (GetIsObjectValid(o))
    {
        int row = GetLocalInt(o, "tm_row");
        if (GetTag(o) == "tile_magic" && row > 0)
        {
            vector at = Vector(GetLocalFloat(o, "tm_x"), GetLocalFloat(o, "tm_y"),
                GetLocalFloat(o, "tm_z"));
            effect tile = EffectVisualEffect(row, FALSE, GetLocalFloat(o, "tm_scale"), at);
            ApplyEffectToObject(DURATION_TYPE_PERMANENT, tile, o);
        }
        o = GetNextObjectInArea(OBJECT_SELF);
    }
}
]]

-- A placeable's variables, by name, from its struct as `gff` gives it.
local function variables(object): { [string]: any }
    local found = {}
    for _, v in object.VarTable or {} do
        found[v.Name] = v.Value
    end
    return found
end

-- The placed objects of the selection that are tile magic's.
local function carriers(ctx)
    local chosen = {}
    local areas = {}
    for _, s in ctx.selection do
        if s.kind == "placeable" and s.area and s.tag == TAG then
            areas[s.resource] = areas[s.resource] or ctx.module:gff(s.resource)
            local object = areas[s.resource]["Placeable List"][s.index + 1]
            table.insert(chosen, { entry = s, object = object, vars = variables(object) })
        end
    end
    return chosen
end

local function tilesets(ctx): { string }
    local names = {}
    for _, name in ctx.game:resources("set") do
        table.insert(names, (string.gsub(name, "%.set$", "")))
    end
    return names
end

-- The model of a tileset's tile, in lower case, or nil.
local function tile_model(ctx, set: string, tile: number): string?
    local name = string.lower(set) .. ".set"
    if not ctx.game:has(name) then
        return nil
    end
    local text = ctx.game:text(name)
    local _, at = string.find(text, `[TILE{tile}]`, 1, true)
    if not at then
        return nil
    end
    local section = string.sub(text, at + 1, (string.find(text, "\n[", at, true)))
    local model = string.match(section, "\nModel=([%w_%-]+)")
    return model and string.lower(model)
end

-- The tileset and the tile of a model: the game names a tile's model after
-- its tileset ("tno01_e21_03"), so that tileset is looked in alone.
local function tile_of(ctx, model: string): (string, number?)
    local set = string.match(model, "^([^_]+)_") or ""
    if not ctx.game:has(set .. ".set") then
        return set, nil
    end
    local number: number? = nil
    for line in string.gmatch(ctx.game:text(set .. ".set"), "[^\r\n]+") do
        number = tonumber(string.match(line, "^%[TILE(%d+)%]")) or number
        local named = string.match(line, "^Model=([%w_%-]+)")
        if named and string.lower(named) == model then
            return set, number
        end
    end
    return set, nil
end

-- The lowest row of visualeffects.2da that puts the model at an object's
-- foot for as long as the effect lasts, or nil.
local function row_of(ctx, model: string): number?
    local fx = ctx.game:table("visualeffects")
    for row = 0, fx.rows - 1 do
        local named = fx:get(row, "Imp_Root_M_Node")
        if named and string.lower(named) == model and fx:get(row, "Type_FD") == "D" then
            return row
        end
    end
    return nil
end

local function say_row(ctx, model: string, row: number?)
    if row then
        ctx.log:info(`{model} is row {row} of visualeffects.2da`)
    else
        ctx.log:warn(
            `{model} has no row in visualeffects.2da: it is drawn here, and the game needs a row `
                .. `for it in a hak`
        )
    end
end

local function var(name: string, kind: number, value)
    return { __struct_id = 0, Name = mg.string(name), Type = mg.dword(kind), Value = value }
end

-- The variables of a tile, those of them that there are.
local function tile_vars(model: string, row: number?)
    local vars = { var("tm_model", 3, mg.string(model)) }
    if row then
        table.insert(vars, var("tm_row", 1, mg.int(row)))
    end
    return vars
end

local function place_vars(scale: number, x: number, y: number, z: number)
    return {
        var("tm_scale", 2, mg.float(scale)),
        var("tm_x", 2, mg.float(x)),
        var("tm_y", 2, mg.float(y)),
        var("tm_z", 2, mg.float(z)),
    }
end

-- The variables `vars` put on a carrier in place of those named `names`.
local function set_vars(ctx, carrier, names: { string }, vars)
    local entry = carrier.entry
    local had = carrier.object.VarTable or {}
    for i = #had, 1, -1 do
        if table.find(names, had[i].Name) then
            ctx.edit:remove_item(entry.resource, `{entry.path}/VarTable[{i - 1}]`)
        end
    end
    for _, v in vars do
        ctx.edit:insert(entry.resource, `{entry.path}/VarTable`, v)
    end
end

-- All of them: Moonglow cuts what is past the limits, and says so.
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

mg.command("add", function(ctx)
    local cells = {}
    for _, s in ctx.selection do
        if s.kind == "tile" then
            table.insert(cells, s)
        end
    end
    if #cells == 0 then
        ctx.ui:message("Select tiles in an area's view first.")
        return
    end
    local areas = {}
    local function are(s)
        areas[s.resource] = areas[s.resource] or ctx.module:gff(s.resource)
        return areas[s.resource]
    end
    local answers = ctx.ui:form({
        title = "Add Tile Magic",
        fields = {
            {
                id = "tileset",
                label = "Tileset",
                type = "choice",
                choices = tilesets(ctx),
                default = string.lower(are(cells[1]).Tileset),
            },
            { id = "tile", label = "Tile number", type = "number", default = 0, min = 0 },
            { id = "scale", label = "Scale", type = "number", default = 1, min = 0.01, max = 20 },
            { id = "height", label = "Height", type = "number", default = 0, min = -100, max = 100 },
        },
    })
    if not answers then
        return
    end
    local model = tile_model(ctx, answers.tileset, answers.tile)
    if not model then
        ctx.ui:message(`{answers.tileset} has no tile {answers.tile}.`)
        return
    end
    local row = row_of(ctx, model)
    for _, s in cells do
        local tiles = are(s)
        local set = ctx.game:text(string.lower(tiles.Tileset) .. ".set")
        local step = tonumber(string.match(set, "\nTransition=([%d%.]+)")) or 5
        local git = s.area .. ".git"
        local vars = tile_vars(model, row)
        table.move(place_vars(answers.scale, 0, 0, answers.height), 1, 4, #vars + 1, vars)
        ctx.edit:insert(git, "/Placeable List", {
            __struct_id = 9,
            TemplateResRef = mg.resref(BLUEPRINT),
            Tag = mg.string(TAG),
            LocName = mg.locstring("Tile magic"),
            Appearance = mg.dword(APPEARANCE),
            AnimationState = mg.byte(0),
            Static = mg.byte(0),
            Useable = mg.byte(0),
            Plot = mg.byte(1),
            HP = mg.short(15),
            CurrentHP = mg.short(15),
            X = mg.float(s.x * 10 + 5),
            Y = mg.float(s.y * 10 + 5),
            Z = mg.float(tiles.Tile_List[s.index + 1].Tile_Height * step),
            Bearing = mg.float(0),
            VarTable = { type = "list", value = vars },
        })
    end
    say_row(ctx, model, row)
    return { label = `Tile magic {model}` }
end)

mg.panel("carrier", function(ctx)
    local chosen = carriers(ctx)
    if #chosen == 0 then
        return { { type = "text", text = "Select tile magic placeables in an area.", weak = true } }
    end
    local vars = chosen[1].vars
    local model = vars.tm_model or ""
    local set, tile = tile_of(ctx, model)
    local function place(id: string, label: string, value: number, min: number, max: number)
        return {
            type = "field",
            kind = "number",
            id = id,
            label = label,
            value = math.round(value * 1000) / 1000,
            min = min,
            max = max,
            command = "set-place",
        }
    end
    return {
        { type = "value", label = "Placeables", text = tostring(#chosen) },
        { type = "value", label = "Model", text = model },
        if vars.tm_row
            then { type = "value", label = "Row", text = tostring(vars.tm_row) }
            else { type = "text", text = "No row of visualeffects.2da: not in the game.", color = "warning" },
        { type = "field", kind = "text", id = "tileset", label = "Tileset", value = set, command = "set-tile" },
        {
            type = "field",
            kind = "number",
            id = "tile",
            label = "Tile number",
            value = tile or 0,
            min = 0,
            max = 100000,
            command = "set-tile",
        },
        place("scale", "Scale", vars.tm_scale or 1, 0.01, 20),
        place("x", "Offset X", vars.tm_x or 0, -100, 100),
        place("y", "Offset Y", vars.tm_y or 0, -100, 100),
        place("z", "Offset Z", vars.tm_z or 0, -100, 100),
        { type = "text", text = "Its turn is the placeable's own.", weak = true },
    }
end)

mg.command("set-tile", function(ctx)
    local chosen = carriers(ctx)
    local values = ctx.values
    if #chosen == 0 or not values.tileset then
        ctx.ui:message("Set it in its panel: Plugins › Panels › Tile Magic.")
        return
    end
    local model = tile_model(ctx, values.tileset, values.tile)
    if not model then
        ctx.log:warn(`{values.tileset} has no tile {values.tile}`)
        return
    end
    local row = row_of(ctx, model)
    for _, c in chosen do
        set_vars(ctx, c, { "tm_model", "tm_row" }, tile_vars(model, row))
    end
    say_row(ctx, model, row)
    return { label = `Tile magic {model}` }
end)

mg.command("set-place", function(ctx)
    local chosen = carriers(ctx)
    local values = ctx.values
    if #chosen == 0 or not values.scale then
        ctx.ui:message("Set it in its panel: Plugins › Panels › Tile Magic.")
        return
    end
    for _, c in chosen do
        local vars = place_vars(values.scale, values.x, values.y, values.z)
        set_vars(ctx, c, { "tm_scale", "tm_x", "tm_y", "tm_z" }, vars)
    end
    return { label = "Tile magic's place" }
end)

-- Writes the script, and nothing else: the area's OnEnter is the user's to
-- set. Where one is set already nothing is written.
mg.command("write-script", function(ctx)
    local areas = {}
    for _, name in ctx.module:resources("git") do
        for _, object in ctx.module:gff(name)["Placeable List"] or {} do
            if object.Tag == TAG then
                table.insert(areas, (string.gsub(name, "%.git$", "")))
                break
            end
        end
    end
    local taken = false
    local unset = {}
    for _, area in areas do
        local script = string.lower(ctx.module:gff(area .. ".are").OnEnter or "")
        if script == "" then
            table.insert(unset, area)
        elseif script ~= "tm_spawn" then
            ctx.log:warn(
                `{area} has an OnEnter already ({script}): nothing is written, call tm_spawn's `
                    .. `lines from it (Copy Tile Magic's Spawn Script)`
            )
            taken = true
        end
    end
    if taken then
        return
    end
    if ctx.module:has(SCRIPT) then
        local text = string.gsub(ctx.module:text(SCRIPT), "\r\n", "\n")
        if string.match(text, "^[^\n]*") ~= FIRST_LINE then
            ctx.log:error(`{SCRIPT} is another script: it is not overwritten`)
            return
        end
        if text == SOURCE then
            ctx.log:info(`{SCRIPT} is there already`)
        else
            ctx.edit:write(SCRIPT, SOURCE)
        end
    else
        ctx.edit:write(SCRIPT, SOURCE)
    end
    for _, area in unset do
        ctx.log:info(`Set {area}'s OnEnter to tm_spawn, and compile the script`)
    end
    return { label = "Write tm_spawn" }
end)

mg.command("copy-script", function(ctx)
    ctx.ui:copy(SOURCE)
end)
