//! JSON values at the boundary of one program job. Methods stay in the
//! host. The program gets a handle it can pass back, plus readable fields.
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use mlua::{Lua, Table, Value};
use serde_json::{Value as Json, json};

use crate::runtime::fail;

/// Installed in the private machine of a program job only.
pub(crate) struct ForProgram;

pub(crate) fn number(lua: &Lua, value: i128) -> mlua::Result<Value> {
    // Preserve the Luau API. For a program, convert wide fields before
    // they go through the machine's double-precision numbers.
    if value.unsigned_abs() > u128::from(PRECISE) && lua.app_data_ref::<ForProgram>().is_some() {
        Ok(Value::String(lua.create_string(value.to_string())?))
    } else {
        Ok(Value::Number(value as f64))
    }
}

/// A map can be empty or have just language keys 1 and 2. Either
/// way it must stay a JSON object. Keep the marker private to the job.
pub(crate) fn mark_map(lua: &Lua, table: &Table) -> mlua::Result<()> {
    let meta = lua.create_table()?;
    meta.raw_set("__program_map", true)?;
    table.set_metatable(Some(meta))
}

/// The raw GFF document has the same wide fields as the plain one,
/// nested in lists and structs. A field name is just a name here,
/// even if it spells a reserved key of the protocol.
pub(crate) fn raw(lua: &Lua, json: &Json) -> mlua::Result<Value> {
    use mlua::LuaSerdeExt as _;

    match json {
        Json::Object(fields) => {
            let t = lua.create_table_with_capacity(0, fields.len())?;
            if fields.is_empty() {
                mark_map(lua, &t)?;
            }
            for (name, value) in fields {
                t.raw_set(name.as_str(), raw(lua, value)?)?;
            }
            Ok(Value::Table(t))
        }
        Json::Array(values) => {
            let t = lua.create_table_with_capacity(values.len(), 0)?;
            for (i, value) in values.iter().enumerate() {
                t.raw_seti(i + 1, raw(lua, value)?)?;
            }
            Ok(Value::Table(t))
        }
        Json::Number(n) if n.is_u64() || n.is_i64() => {
            let v = n.as_u64().map(i128::from).or_else(|| n.as_i64().map(i128::from));
            number(lua, v.expect("an integer"))
        }
        _ => lua.to_value(json),
    }
}

// A world check can offer a fix for every resource. The Lua
// allocator's separate memory limit also applies to these tables.
const MAX_HANDLES: usize = 65_536;
const DEPTH: usize = 64;
const PRECISE: u64 = (1 << 53) - 1;
const RESERVED: [&str; 5] = ["$ref", "$bytes", "$object", "$struct", "$keys"];

#[derive(Default)]
pub(super) struct Values {
    handles: Vec<Table>,
}

impl Values {
    pub(super) fn receive(&self, lua: &Lua, value: &Json) -> mlua::Result<Value> {
        self.decode(lua, value, DEPTH)
    }

    fn decode(&self, lua: &Lua, value: &Json, depth: usize) -> mlua::Result<Value> {
        if depth == 0 {
            return fail("program argument nested too deeply");
        }
        Ok(match value {
            Json::Null => Value::Nil,
            Json::Bool(b) => Value::Boolean(*b),
            Json::String(s) => Value::String(lua.create_string(s)?),
            Json::Number(n) => {
                if let Some(i) = n.as_i64().filter(|i| i.unsigned_abs() <= PRECISE) {
                    Value::Integer(i)
                } else if n.is_u64() || n.is_i64() {
                    return fail("pass a 64-bit field outside the exact integer range as a string");
                } else {
                    let Some(f) = n.as_f64().filter(|f| f.is_finite()) else {
                        return fail("invalid program number");
                    };
                    Value::Number(f)
                }
            }
            Json::Array(items) => {
                let t = lua.create_table_with_capacity(items.len(), 0)?;
                for (i, item) in items.iter().enumerate() {
                    // In a Lua sequence nil ends the list. Reject a hole
                    // instead of silently losing the rest of the findings.
                    if item.is_null() {
                        return fail("a program list cannot have a null item");
                    }
                    t.raw_seti(i + 1, self.decode(lua, item, depth - 1)?)?;
                }
                Value::Table(t)
            }
            Json::Object(obj) => {
                if let Some(reference) = obj.get("$ref") {
                    let t = reference
                        .as_u64()
                        .and_then(|id| usize::try_from(id).ok())
                        .and_then(|id| id.checked_sub(1))
                        .and_then(|i| self.handles.get(i));
                    return match t {
                        Some(table) => Ok(Value::Table(table.clone())),
                        None => fail("no such program handle in this job"),
                    };
                }
                if let Some(bytes) = obj.get("$bytes") {
                    let Some(text) = bytes.as_str().filter(|_| obj.len() == 1) else {
                        return fail("expected base64 bytes");
                    };
                    let Ok(data) = BASE64.decode(text) else { return fail("invalid base64 bytes") };
                    return Ok(Value::String(lua.create_string(data)?));
                }
                let fields = match obj.get("$object") {
                    None => obj,
                    Some(Json::Object(map))
                        if obj
                            .keys()
                            .all(|k| matches!(k.as_str(), "$object" | "$struct" | "$keys")) =>
                    {
                        map
                    }
                    _ => return fail("expected a single escaped object"),
                };
                let t = lua.create_table_with_capacity(0, fields.len())?;
                for (k, v) in fields {
                    if !obj.contains_key("$object") && matches!(k.as_str(), "$struct" | "$keys") {
                        continue;
                    }
                    // As in mg.float and mg.double, the explicit field type
                    // allows a whole real outside the exact integer range.
                    let field = if k == "value"
                        && fields.len() == 2
                        && matches!(
                            fields.get("type").and_then(Json::as_str),
                            Some("float" | "double")
                        )
                        && let Some(f) = v.as_f64()
                    {
                        Value::Number(f)
                    } else {
                        self.decode(lua, v, depth - 1)?
                    };
                    t.raw_set(k.as_str(), field)?;
                }
                // JSON object keys are strings. Localized strings and some
                // other results have numeric keys too, including zero.
                if let Some(keys) = obj.get("$keys") {
                    let Some(keys) = keys.as_array() else {
                        return fail("expected a list of numeric keys");
                    };
                    for key in keys {
                        let Some(i) = key.as_i64().filter(|n| n.unsigned_abs() <= PRECISE) else {
                            return fail("invalid numeric key");
                        };
                        let label = i.to_string();
                        let v = t.raw_get::<Value>(label.as_str())?;
                        if v.is_nil() {
                            return fail("missing or repeated numeric key");
                        }
                        t.raw_set(label.as_str(), Value::Nil)?;
                        t.raw_set(i, v)?;
                    }
                }
                if let Some(info) = obj.get("$struct") {
                    let (Some(path), Some(id)) = (
                        info["path"].as_str(),
                        info["id"].as_u64().and_then(|i| u32::try_from(i).ok()),
                    ) else {
                        return fail("expected a struct id and path");
                    };
                    let meta = lua.create_table()?;
                    meta.raw_set("path", path)?;
                    meta.raw_set("struct_id", f64::from(id))?;
                    t.set_metatable(Some(meta))?;
                }
                Value::Table(t)
            }
        })
    }

    /// A form has named fields even if it has no values. Other empty
    /// tables, such as an empty selection, are lists. Cancel stays null.
    pub(super) fn send_map(&mut self, value: Value) -> mlua::Result<Json> {
        match self.send(value)? {
            Json::Array(a) if a.is_empty() => Ok(Json::Object(Default::default())),
            value => Ok(value),
        }
    }

    pub(super) fn send(&mut self, value: Value) -> mlua::Result<Json> {
        // Bound intermediate conversion too, before serializing a frame.
        self.encode(value, DEPTH, &mut (32 * 1024 * 1024))
    }

    fn encode(&mut self, value: Value, depth: usize, left: &mut usize) -> mlua::Result<Json> {
        fn use_bytes(left: &mut usize, len: usize) -> mlua::Result<()> {
            if *left < len {
                return fail("the program result is too large");
            }
            *left -= len;
            Ok(())
        }
        if depth == 0 {
            return fail("program result nested too deeply");
        }
        use_bytes(left, 16)?;
        match value {
            Value::Nil => Ok(Json::Null),
            Value::Boolean(b) => Ok(Json::Bool(b)),
            Value::Integer(n) if n.unsigned_abs() <= PRECISE => Ok(json!(n)),
            // The machine reports a whole float as an integer too.
            // Wide GFF integers are already text (see `number`).
            // Keep a whole float a number in both directions.
            Value::Integer(n) => Ok(json!(n as f64)),
            Value::Number(n) if n.is_finite() => Ok(json!(n)),
            Value::String(s) => {
                let bytes = s.as_bytes();
                use_bytes(left, bytes.len())?;
                match std::str::from_utf8(&bytes) {
                    Ok(text) if !text.contains('\0') => Ok(json!(text)),
                    _ => Ok(json!({"$bytes":BASE64.encode(&*bytes)})),
                }
            }
            Value::Table(t) => {
                let mut properties = serde_json::Map::new();
                let mut indices = Vec::new();
                let mut handle =
                    t.metatable().is_some_and(|meta| meta.contains_key("__fix").unwrap_or(false));
                for pair in t.clone().pairs::<Value, Value>() {
                    let (key, v) = pair?;
                    if v.is_function() {
                        handle = true;
                        continue;
                    }
                    let v = self.encode(v, depth - 1, left)?;
                    match key {
                        Value::Integer(i) => indices.push((i, v)),
                        Value::String(k) => {
                            let k = k.to_str()?;
                            use_bytes(left, k.len())?;
                            properties.insert(k.to_string(), v);
                        }
                        _ => return fail("the program result has an unsupported key"),
                    }
                }
                let info = if let Some(meta) = t.metatable()
                    && let Some(id) = meta.raw_get::<Option<u32>>("struct_id")?
                {
                    let path = meta.raw_get::<String>("path")?;
                    use_bytes(left, path.len())?;
                    Some(json!({"path":path,"id":id}))
                } else {
                    None
                };
                let map = t
                    .metatable()
                    .is_some_and(|meta| meta.contains_key("__program_map").unwrap_or(false));
                if properties.is_empty() && !handle && info.is_none() && !map {
                    indices.sort_unstable_by_key(|item| item.0);
                    if indices.iter().enumerate().all(|(i, (n, _))| (i + 1) as i64 == *n) {
                        return Ok(Json::Array(indices.into_iter().map(|(_, v)| v).collect()));
                    }
                }
                let mut numeric = Vec::new();
                for (i, v) in indices {
                    numeric.push(i);
                    if properties.insert(i.to_string(), v).is_some() {
                        return fail("two fields of the program result have the same name");
                    }
                }
                if RESERVED.iter().any(|key| properties.contains_key(*key)) {
                    let mut obj = serde_json::Map::new();
                    obj.insert("$object".to_owned(), Json::Object(properties));
                    properties = obj;
                }
                if let Some(value) = info {
                    properties.insert("$struct".to_owned(), value);
                }
                if !numeric.is_empty() {
                    numeric.sort_unstable();
                    properties.insert("$keys".to_owned(), json!(numeric));
                }
                if handle {
                    if self.handles.len() >= MAX_HANDLES {
                        return fail("the program has too many live handles");
                    }
                    self.handles.push(t);
                    properties.insert("$ref".to_owned(), json!(self.handles.len()));
                }
                Ok(Json::Object(properties))
            }
            v => fail(format!("cannot send this {} to a program", v.type_name())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_keep_binary_text_fields_and_job_scoped_handles() {
        let lua = Lua::new();
        let mut data = Values::default();
        for value in [
            json!({"$bytes":"AP8="}),
            json!({"$object":{"$ref":"value"}}),
            json!({"0":"English","4":"Deutsch","strref":58,"$keys":[0,4]}),
            json!({"$struct":{"path":"","id":4294967295_u32}}),
            json!({"$struct":{"path":"/Thing[2]","id":5},"$object":{"$struct":"normal"}}),
            json!(["n",{"name":"Łódź","on":true},2.25,43]),
        ] {
            let v = data.receive(&lua, &value).unwrap();
            assert_eq!(data.send(v).unwrap(), value);
        }
        for value in [
            json!({"$bytes":"#"}),
            json!({"$ref":0}),
            json!({"$ref":11}),
            json!({"$object":false}),
            json!(1_u64 << 54),
            json!({"type":"dword64", "value": 1_u64 << 54}),
            json!({"type":"int64", "value": 9007199254740993_i64}),
            json!([{"message":"one"}, null, {"message":"three"}]),
        ] {
            assert!(data.receive(&lua, &value).is_err());
        }
        for number in [1e16, -1e16, (1_u64 << 56) as f64] {
            let json = data.send(Value::Integer(number as i64)).unwrap();
            assert!(json.is_f64());
            assert_eq!(data.receive(&lua, &json).unwrap(), Value::Number(number));
        }
        let t = lua.create_table().unwrap();
        t.set("name", "one").unwrap();
        t.set("read", lua.create_function(|_, _: Table| Ok(4)).unwrap()).unwrap();
        let msg = data.send(Value::Table(t.clone())).unwrap();
        assert_eq!(msg, json!({"$ref":1,"name":"one"}));
        assert!(Values::default().receive(&lua, &msg).is_err());
        assert_eq!(data.receive(&lua, &msg).unwrap(), Value::Table(t));
    }
}
