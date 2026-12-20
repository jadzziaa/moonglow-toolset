//! Dispatch to the same functions a Luau handler calls. The program has
//! neither a Lua evaluator nor a way to look up arbitrary globals.
use mlua::{Function, Lua, MultiValue, Table, Value};
use serde_json::Value as Json;

use super::{Shared, Values, fail};

fn invoke(data: &mut Values, f: Function, args: Vec<Value>) -> mlua::Result<Json> {
    let mut results = f.call::<MultiValue>(MultiValue::from_vec(args))?;
    match results.len() {
        0 => Ok(Json::Null),
        1 => data.send(results.pop_front().unwrap_or(Value::Nil)),
        _ => results
            .into_iter()
            .map(|v| data.send(v))
            .collect::<mlua::Result<Vec<_>>>()
            .map(Json::Array),
    }
}

pub(super) fn call(
    lua: &Lua,
    ctx: &Table,
    data: &mut Values,
    sh: &Shared,
    method: &str,
    params: &Json,
) -> mlua::Result<Json> {
    if sh.stopped() {
        return fail("the job stopped");
    }
    let Some(params) = params.as_array() else { return fail("the parameters must be an array") };
    let unknown = || format!("no such program method: {method}");
    if method == "ctx.event:next" {
        if !params.is_empty() {
            return fail("ctx.event:next takes no arguments");
        }
        let Some(next) = ctx.raw_get::<Option<Function>>("_next_event")? else {
            return fail("ctx.event:next is for a resource event");
        };
        let event = next.call::<Option<Table>>(())?;
        // Keep the last resource current for a closing warning or refusal.
        if let Some(next) = &event {
            ctx.set("event", next.clone())?;
        }
        return super::event_params(data, event);
    }
    if method.starts_with("ctx.event.")
        && matches!(method, "ctx.event.old" | "ctx.event.new" | "ctx.event.changed")
    {
        if !params.is_empty() {
            return fail("the event field takes no arguments");
        }
        let event: Table = ctx.get("event")?;
        return data.send(event.get(&method["ctx.event.".len()..])?);
    }
    if params.len() > 1024 {
        return fail("too many arguments for one call");
    }
    // Some encoders write a whole double as an integer. An explicit
    // floating-point constructor supplies the missing type information.
    let mut args = if matches!(method, "mg.float" | "mg.double")
        && let [number] = params.as_slice()
        && let Some(f) = number.as_f64()
    {
        vec![Value::Number(f)]
    } else {
        params.iter().map(|v| data.receive(lua, v)).collect::<mlua::Result<Vec<_>>>()?
    };
    if let Some((group, name)) = method.split_once(':') {
        if let Some(owner) = group.strip_prefix("ctx.") {
            if !matches!(
                owner,
                "module"
                    | "game"
                    | "project"
                    | "settings"
                    | "edit"
                    | "hak"
                    | "terrain"
                    | "event"
                    | "log"
                    | "ui"
            ) || name.is_empty()
                || !name.bytes().all(|c| c.is_ascii_lowercase() || c == b'_')
            {
                return fail(unknown());
            }
            let receiver: Table = ctx.raw_get(owner)?;
            let f = receiver.get::<Function>(name)?;
            args.insert(0, Value::Table(receiver));
            if method == "ctx.ui:form" {
                return data.send_map(f.call::<Value>(MultiValue::from_vec(args))?);
            }
            return invoke(data, f, args);
        }

        // Methods of objects returned by the API take a reference first.
        let Some(Value::Table(t)) = args.first() else { return fail(unknown()) };
        if params[0].get("$ref").is_none() || !member(group, name) {
            return fail(unknown());
        }
        let f = t.get::<Function>(name)?;
        if method == "area:batch" {
            if args.len() != 2 {
                return fail("area:batch takes one list of strokes");
            }
            let area = t.clone();
            let batch = strokes(lua, data, area, &params[1])?;
            args[1] = Value::Function(batch);
        }
        return invoke(data, f, args);
    }

    let f = match method {
        "ctx.progress" | "ctx.fix" => ctx.raw_get::<Function>(&method[4..])?,
        "mg.image" | "mg.path" | "mg.struct_id" | "mg.byte" | "mg.char" | "mg.word"
        | "mg.short" | "mg.dword" | "mg.int" | "mg.dword64" | "mg.int64" | "mg.float"
        | "mg.double" | "mg.string" | "mg.resref" | "mg.locstring" | "mg.twoda.describe"
        | "mg.twoda.kinds" | "mg.twoda.new" | "mg.twoda.parse" | "mg.tlk.new" | "mg.tlk.parse"
        | "mg.vars.describe" | "mg.vars.described" | "mg.nwsync.status" => {
            let mg: Table = lua.named_registry_value("mg.api")?;
            match method[3..].split_once('.') {
                Some((sub, name)) => mg.raw_get::<Table>(sub)?.raw_get::<Function>(name)?,
                None => mg.raw_get::<Function>(&method[3..])?,
            }
        }
        _ => return fail(unknown()),
    };
    invoke(data, f, args)
}

fn member(group: &str, name: &str) -> bool {
    match group {
        "twoda" => matches!(name, "get" | "set" | "add_row" | "add_column" | "write"),
        "d" => matches!(name, "name" | "faults"),
        "tlk" => matches!(name, "set_language" | "get" | "set" | "add" | "write"),
        "fix" => matches!(
            name,
            "set"
                | "remove"
                | "insert"
                | "remove_item"
                | "write"
                | "write_bytes"
                | "write_gff"
                | "delete"
        ),
        "folder" => matches!(name, "files" | "bytes" | "text" | "write" | "to_hak"),
        "image" => name == "pixel",
        "area" => matches!(
            name,
            "batch"
                | "corner"
                | "tile"
                | "paint"
                | "raise"
                | "set_height"
                | "place_group"
                | "cross"
                | "erase"
                | "set_tile"
        ),
        _ => false,
    }
}

/// A batch of strokes is a list of [method, ...arguments] arrays on one
/// area. Reuse the API's batch, including discarding every stroke on error.
fn strokes(lua: &Lua, data: &Values, area: Table, params: &Json) -> mlua::Result<Function> {
    let Some(items) = params.as_array() else { return fail("expected a list of strokes") };
    let mut calls = Vec::new();
    for item in items {
        let Some((name, args)) = item.as_array().and_then(|v| v.split_first()) else {
            return fail("a stroke is a method followed by its arguments");
        };
        let Some(name) = name
            .as_str()
            .filter(|k| member("area", k) && !matches!(*k, "batch" | "tile" | "corner"))
        else {
            return fail("unknown stroke in area:batch");
        };
        if args.len() > 32 {
            return fail("too many arguments for a stroke");
        }
        let mut values = vec![Value::Table(area.clone())];
        for arg in args {
            values.push(data.receive(lua, arg)?);
        }
        calls.push((area.raw_get::<Function>(name)?, values));
    }
    lua.create_function(move |_, ()| {
        for (f, args) in &calls {
            f.call::<()>(MultiValue::from_vec(args.clone()))?;
        }
        Ok(())
    })
}
