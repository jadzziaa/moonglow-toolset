-- Put an integer named shape_row on the creature. Row numbers start at 0.
-- The project's shader reads shapeA (a vec4) and shapeIndex (an int).
local mg = require("@moonglow")

mg.preview("shape", function(ctx, target)
    for _, variable in target.fields.VarTable or {} do
        if variable.Name == "shape_row" and variable.Type == 1 then
            local row = variable.Value
            local profiles = ctx.game:table("shapeprofiles")
            if type(row) ~= "number" or row < 0 or row >= profiles.rows then return {} end
            local width = tonumber(profiles:get(row, "Width"))
            local height = tonumber(profiles:get(row, "Height"))
            if not width or not height then return {} end
            return {
                { material = ctx.settings.material, name = "shapeA", float = {width, 1, height, 0} },
                { all = true, name = "shapeIndex", int = row },
            }
        end
    end
    return {}
end)
