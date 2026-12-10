local mg = require("@moonglow")

-- The local variable the module's scripts read the note from.
local VARIABLE = "lock_note"

-- The doors and placeables to show and to change: on the page, what the
-- Properties show (each of several edited together); from a menu, what
-- the menu was opened on.
local function objects(ctx)
    local chosen = {}
    for _, s in ctx.selection do
        if s.kind == "door" or s.kind == "placeable" then
            table.insert(chosen, s)
        end
    end
    return chosen
end

-- An object as its resource has it: the module's, or the game's blueprint.
local function raw(ctx, s)
    if s.module == false then
        return ctx.game:raw(s.resource, s.path)
    end
    return ctx.module:raw(s.resource, s.path)
end

-- The object's variable of that name, or nil.
local function variable(object, name: string): string?
    for _, v in (if object.VarTable then object.VarTable.value else {}) do
        if v.Name.value == name then
            return tostring(v.Value.value)
        end
    end
    return nil
end

-- A field's value, or nil.
local function value(object, name: string)
    local f = object[name]
    return if f then f.value else nil
end

-- The page: the first object's lock, and its note in a field that sets
-- the note on each object when it is changed.
mg.panel("lock", function(ctx)
    local chosen = objects(ctx)
    if #chosen == 0 then
        return { { type = "text", text = "Open the Properties of a door or a placeable.", weak = true } }
    end
    local first = raw(ctx, chosen[1])
    local out: { any } = {}
    if #chosen > 1 then
        table.insert(out, { type = "text", text = `{#chosen} edited together: the first is shown`, weak = true })
    end
    local key = value(first, "KeyName")
    table.insert(out, { type = "value", label = "Locked", text = if value(first, "Locked") == 1 then "Yes" else "No" })
    table.insert(out, { type = "value", label = "Key", text = if key and key ~= "" then key else "None" })
    table.insert(out, { type = "value", label = "Key required", text = if value(first, "KeyRequired") == 1 then "Yes" else "No" })
    table.insert(out, { type = "value", label = "Unlock DC", text = tostring(value(first, "OpenLockDC") or 0) })
    table.insert(out, { type = "value", label = "Lock DC", text = tostring(value(first, "CloseLockDC") or 0) })
    table.insert(out, { type = "separator" })
    table.insert(out, {
        type = "field",
        kind = "text",
        id = "note",
        label = "Note",
        value = variable(first, VARIABLE) or "",
        command = "set-note",
    })
    table.insert(out, { type = "button", text = "Clear Note", hint = "Remove the note from the object", command = "clear-note" })
    return out
end)

-- Each object's note variable taken out (the last first, so the paths of
-- the others stay true).
local function clear(ctx, s)
    local vars = (raw(ctx, s).VarTable or { value = {} }).value
    for i = #vars, 1, -1 do
        if vars[i].Name.value == VARIABLE then
            ctx.edit:remove_item(s.resource, `{s.path}/VarTable[{i - 1}]`)
        end
    end
end

-- Run from the page, ctx.values has its fields' values: the note set on
-- each object (one replaced), or taken off where it is empty.
mg.command("set-note", function(ctx)
    local note = ctx.values.note
    if note == nil then
        ctx.ui:message("Type the note on the Lock Notes page of the Properties.")
        return
    end
    for _, s in objects(ctx) do
        clear(ctx, s)
        if note ~= "" then
            ctx.edit:insert(s.resource, `{s.path}/VarTable`, {
                __struct_id = 0,
                Name = mg.string(VARIABLE),
                Type = mg.dword(3),
                Value = mg.string(note),
            })
        end
    end
    return { label = "Set Lock Note" }
end)

mg.command("clear-note", function(ctx)
    for _, s in objects(ctx) do
        clear(ctx, s)
    end
    return { label = "Clear Lock Note" }
end)
