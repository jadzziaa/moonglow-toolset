//! Read-only material values for one blueprint or placed object (API 0.18).

use std::cell::Cell;
use std::io::Read;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use mg_2da::TwoDa;
use mg_core::{Codepage, ResRef, ResType};
use mg_gff::{Struct, Value};
use mg_image::mtr::{MaterialValue, Param};
use mg_resman::ResKey;
use mg_rules::ObjectKind;

use mlua::{ErrorContext, Lua, Table, Value as LuaValue};

use crate::runtime::{self, Shared, Source, fail};
use crate::{Host, Plugin, PluginError, SettingValue, Settings};

/// The time allowed from loading the entry through reading the result.
pub const PREVIEW_BUDGET: Duration = Duration::from_millis(50);
/// Bytes for the Luau machine and the data charged to the job together.
pub const PREVIEW_LIMIT: usize = 8 << 20;

/// Resolve a 2DA in load order. The host can track reads, including misses.
pub type PreviewTable = Rc<dyn Fn(ResRef) -> Result<Option<Arc<[u8]>>, String>>;

/// A snapshot of the object being drawn. No workspace or object handles.
#[derive(Clone)]
pub struct PreviewInput {
    pub kind: ObjectKind,
    /// A blueprint, or the area's GIT for a placed object.
    pub resource: ResKey,
    /// Absent for a blueprint.
    pub area: Option<ResRef>,
    pub selected: bool,
    pub fields: Arc<Struct>,
    pub settings: Settings,
    pub codepage: Codepage,
    pub table: PreviewTable,
}

impl std::fmt::Debug for PreviewInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PreviewInput")
            .field("kind", &self.kind)
            .field("resource", &self.resource)
            .field("area", &self.area)
            .field("selected", &self.selected)
            .finish_non_exhaustive()
    }
}

/// Estimate the size of a snapshot before cloning it. Stop at the preview
/// budget or 64 levels of child structs, returning None in either case.
pub fn preview_field_bytes(fields: &Struct) -> Option<usize> {
    fn visit(s: &Struct, left: &mut usize, depth: usize) -> Option<()> {
        if depth > 64 {
            return None;
        }
        *left = left.checked_sub(size_of::<Struct>() + size_of_val(s.fields.as_slice()))?;
        for field in &s.fields {
            match &field.value {
                Value::String(b) | Value::ResRef(b) | Value::Void(b) => {
                    *left = left.checked_sub(b.len())?;
                }
                Value::LocString(s) => {
                    *left = left.checked_sub(size_of_val(s.strings.as_slice()))?;
                    for (_, b) in &s.strings {
                        *left = left.checked_sub(b.len())?;
                    }
                }
                Value::Struct(child) => visit(child, left, depth + 1)?,
                Value::List(list) => {
                    for child in list {
                        visit(child, left, depth + 1)?;
                    }
                }
                _ => {}
            }
        }
        Some(())
    }
    let mut left = PREVIEW_LIMIT;
    visit(fields, &mut left, 0)?;
    Some(PREVIEW_LIMIT - left)
}

/// A single job never gives its reservations back. Counting every 2DA
/// read bounds churn as well as tables kept alive by a borrowed method.
pub(crate) struct Limit {
    left: Cell<usize>,
    reads: Cell<usize>,
}

impl Limit {
    fn charge(&self, lua: &Lua, bytes: usize) -> mlua::Result<()> {
        let Some(left) = self.left.get().checked_sub(bytes).filter(|n| *n > lua.used_memory())
        else {
            return fail("the preview exceeds its 8 MiB limit");
        };
        lua.set_memory_limit(left)?;
        self.left.set(left);
        Ok(())
    }

    pub(crate) fn script(&self, lua: &Lua, files: &Source, path: &str) -> mlua::Result<String> {
        let read = |dir: &std::path::Path| -> std::io::Result<String> {
            let script = dir.join(path).canonicalize()?;
            if !script.starts_with(dir.canonicalize()?) || !script.is_file() {
                return Err(std::io::Error::other("expected a file in the plugin folder"));
            }
            let mut text = String::new();
            std::fs::File::open(script)?
                .take(self.left.get() as u64 + 1)
                .read_to_string(&mut text)?;
            Ok(text)
        };
        match files {
            Source::Memory(files) => {
                let Some(bytes) = files.get(path) else {
                    return fail(format!("{path}: no such file"));
                };
                self.charge(lua, bytes.len())?;
                std::str::from_utf8(bytes).map(str::to_owned).or_else(fail)
            }
            Source::Folder(dir) => {
                let text = read(dir).or_else(|e| fail(format!("{path}: {e}")))?;
                self.charge(lua, text.len())?;
                Ok(text)
            }
            Source::Nothing => fail("no preview source"),
        }
    }
}

fn check(sh: &Shared) -> mlua::Result<()> {
    if sh.stopped() { fail("preview stopped") } else { Ok(()) }
}

/// The reader has no edit or write methods. Its own fields and the
/// column list are read-only too.
fn game(
    lua: &Lua,
    sh: Rc<Shared>,
    limit: Rc<Limit>,
    lookup: PreviewTable,
    cp: Codepage,
) -> mlua::Result<Table> {
    let game = lua.create_table()?;
    game.set(
        "table",
        lua.create_function(move |lua, (_, name): (LuaValue, LuaValue)| {
            check(&sh)?;
            let LuaValue::String(name) = name else { return fail("a 2DA needs a name") };
            let name = name.to_str()?;
            let key = ResRef::new_name(&name).or_else(fail)?;
            if limit.reads.get() >= 64 {
                return fail("a preview can read at most 64 tables");
            }
            limit.reads.set(limit.reads.get() + 1);
            let found = lookup(key);
            check(&sh)?;
            let Some(bytes) = found.or_else(|e| fail(format!("{key}.2da: {e}")))? else {
                return fail(format!("{key}.2da was not found"));
            };
            limit.charge(lua, bytes.len())?;
            let size =
                TwoDa::parse_size(&bytes, cp).or_else(|e| fail(format!("{key}.2da: {e}")))?;
            limit.charge(lua, size)?;
            check(&sh)?;
            let table = TwoDa::parse(&bytes, cp).or_else(|e| fail(format!("{key}.2da: {e}")))?;
            check(&sh)?;
            let out = lua.create_table()?;
            out.set("rows", table.len())?;
            let columns = lua.create_sequence_from(table.columns().iter().map(String::as_str))?;
            columns.set_readonly(true);
            out.set("columns", columns)?;
            out.set(
                "get",
                lua.create_function(
                    move |lua, (_, row, column): (LuaValue, usize, mlua::LuaString)| {
                        let column = column.to_str()?;
                        table.get(row, &column).map(|s| lua.create_string(s)).transpose()
                    },
                )?,
            )?;
            out.set_readonly(true);
            Ok(out)
        })?,
    )?;
    game.set_readonly(true);
    Ok(game)
}

fn context(
    lua: &Lua,
    plugin: &Plugin,
    input: &PreviewInput,
    sh: &Rc<Shared>,
    limit: &Rc<Limit>,
) -> mlua::Result<Table> {
    let ctx = lua.create_table()?;
    let settings = lua.create_table()?;
    for d in &plugin.manifest.settings {
        let v = input.settings.values.get(&d.id).unwrap_or(&d.default);
        let bytes = match v {
            SettingValue::List(items) => {
                size_of_val(items.as_slice()) + items.iter().map(String::len).sum::<usize>()
            }
            SettingValue::Text(t) => t.len(),
            _ => 0,
        };
        limit.charge(lua, d.id.len() + size_of_val(v) + bytes)?;
        let value = runtime::setting_value(lua, v)?;
        if let LuaValue::Table(t) = &value {
            t.set_readonly(true);
        }
        settings.raw_set(d.id.as_str(), value)?;
    }
    settings.set_readonly(true);
    ctx.set("settings", settings)?;
    ctx.set("game", game(lua, sh.clone(), limit.clone(), input.table.clone(), input.codepage)?)?;
    ctx.set_readonly(true);
    Ok(ctx)
}

fn target(lua: &Lua, input: &PreviewInput) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    t.set("kind", input.kind.name())?;
    t.set("source", if input.area.is_some() { "instance" } else { "blueprint" })?;
    t.set("resource", input.resource.to_string())?;
    t.set("area", input.area.map(|a| a.to_string()))?;
    t.set("selected", input.selected)?;
    t.set("fields", runtime::fields(lua, &input.fields, None)?)?;
    t.set_readonly(true);
    Ok(t)
}

/// Accept only raw, consecutive positive indices. Neither # nor a
/// sequence iterator detects a hole followed by more values.
fn array(t: &Table, max: usize) -> mlua::Result<usize> {
    let mut count = 0;
    let mut last = 0;
    for pair in t.pairs::<LuaValue, LuaValue>() {
        let (key, _) = pair?;
        let Some(i) = key.as_usize().filter(|&i| i > 0 && i <= max) else {
            return fail(format!("expected only indices 1 through {max}"));
        };
        last = last.max(i);
        count += 1;
    }
    if last != count {
        return fail("expected a dense array without gaps");
    }
    Ok(count)
}

fn record(t: Table) -> mlua::Result<MaterialValue> {
    for pair in t.pairs::<LuaValue, LuaValue>() {
        let (key, _) = pair?;
        if !matches!(
            key.as_string().map(|s| s.as_bytes()).as_deref(),
            Some(b"material" | b"all" | b"name" | b"int" | b"float")
        ) {
            return fail("expected only material, all, name, int and float keys");
        }
    }
    let material = match (t.raw_get("material")?, t.raw_get("all")?) {
        (LuaValue::Nil, LuaValue::Boolean(true)) => None,
        (LuaValue::String(s), LuaValue::Nil) => Some(
            ResRef::new_name(&s.to_str()?).or_else(|e| fail(format!("material: {e}")))?.to_string(),
        ),
        _ => return fail("give one material or all = true"),
    };
    let LuaValue::String(name) = t.raw_get("name")? else {
        return fail("name must be text");
    };
    let name = name.to_str()?;
    if name.is_empty()
        || name.len() > 128
        || name.trim() != &*name
        || name.chars().any(char::is_control)
    {
        return fail("name must be 1 to 128 bytes without outer whitespace or control characters");
    }
    let value = match (t.raw_get("int")?, t.raw_get("float")?) {
        (LuaValue::Nil, LuaValue::Table(v)) => {
            if array(&v, 4)? != 4 {
                return fail("float needs four numbers");
            }
            let mut parts = Vec::with_capacity(4);
            for i in 1..=4 {
                let f = match v.raw_get(i)? {
                    LuaValue::Integer(n) => n as f32,
                    LuaValue::Number(n) if (n as f32).is_finite() => n as f32,
                    _ => return fail(format!("float[{i}] must be a finite 32-bit number")),
                };
                parts.push(f);
            }
            Param::Float(parts)
        }
        (int, LuaValue::Nil) if !int.is_nil() => {
            // Luau preserves the sign of -0.0 as a Number. Require an
            // exact conversion for either numeric representation.
            let n = int.as_i32().or_else(|| {
                let x = int.as_number()?;
                (f64::from(x as i32) == x).then_some(x as i32)
            });
            let Some(n) = n else { return fail("int must be a signed 32-bit integer") };
            Param::Int(n)
        }
        _ => return fail("give exactly one int or float"),
    };
    Ok(MaterialValue { material, name: name.to_ascii_lowercase(), value })
}

fn values(lua: &Lua, limit: &Limit, result: LuaValue) -> mlua::Result<Vec<MaterialValue>> {
    let LuaValue::Table(rows) = result else { return fail("return an array of preview values") };
    let n = array(&rows, 64)?;
    limit.charge(lua, n * size_of::<MaterialValue>())?;
    let mut out = Vec::with_capacity(n);
    for i in 1..=n {
        let LuaValue::Table(row) = rows.raw_get(i)? else {
            return fail(format!("row {i}: expected a record"));
        };
        let value = record(row).map_err(|e| e.context(format!("row {i}")))?;
        let floats = match &value.value {
            Param::Int(_) => 0,
            Param::Float(parts) => size_of_val(parts.as_slice()),
        };
        limit.charge(
            lua,
            floats + value.name.len() + value.material.as_ref().map_or(0, String::len),
        )?;
        out.push(value);
    }
    Ok(out)
}

/// Run one enabled Luau provider on the caller's snapshot. The caller
/// resolves plugin trust, settings and 2DA load order before dispatch.
pub fn run_preview(
    plugin: &Plugin,
    input: PreviewInput,
    host: Rc<dyn Host>,
) -> Result<Vec<MaterialValue>, PluginError> {
    let m = &plugin.manifest;
    let Some(decl) =
        m.preview.as_ref().filter(|d| !m.is_external() && d.kinds.contains(&input.kind))
    else {
        return Err(PluginError::Unknown {
            plugin: m.id.clone(),
            kind: "preview for",
            id: input.kind.name().to_string(),
        });
    };
    let who =
        format!("{} preview {:?} for {} {}", m.id, decl.id, input.kind.name(), input.resource);
    let sh = runtime::preview_job(plugin, input.codepage, &host);
    let run = || -> mlua::Result<Vec<MaterialValue>> {
        check(&sh)?;
        if input.resource.restype != input.area.map_or(input.kind.restype(), |_| ResType::GIT)
            || input.area.is_some_and(|a| a != input.resource.resref)
        {
            return fail("the preview resource does not match its target");
        }
        let Some(bytes) = preview_field_bytes(&input.fields) else {
            return fail("the preview fields exceed 8 MiB or 64 child levels");
        };
        let limit = Rc::new(Limit { left: Cell::new(PREVIEW_LIMIT - bytes), reads: Cell::new(0) });
        let lua = runtime::start_with(Some(&m.entry), &sh, Some(&limit))?;
        let f = runtime::handler(&lua, "mg.previews", "preview", &decl.id)?;
        check(&sh)?;
        let ctx = context(&lua, plugin, &input, &sh, &limit)?;
        let object = target(&lua, &input)?;
        check(&sh)?;
        let mut result: mlua::MultiValue = f.call((ctx, object))?;
        check(&sh)?;
        let Some(rows) = result.pop_front().filter(|_| result.is_empty()) else {
            return fail("return exactly one array of preview values");
        };
        let out = values(&lua, &limit, rows)?;
        check(&sh)?;
        Ok(out)
    };
    run().map_err(|e| {
        if host.cancelled() {
            return PluginError::Canceled(who);
        }
        let message = if sh.ran_out() {
            format!("{} a preview may take {} ms", crate::OUT_OF_TIME, PREVIEW_BUDGET.as_millis())
        } else {
            runtime::failure_with_limit(e, PREVIEW_LIMIT)
        };
        PluginError::Script { plugin: who, message }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_estimate_stops_before_cloning_oversize_or_deep_inputs() {
        let mut fields = Struct::default();
        fields.set("Bytes", Value::Void(Vec::new()));
        let overhead = preview_field_bytes(&fields).unwrap();
        fields.set("Bytes", Value::Void(vec![0; PREVIEW_LIMIT - overhead]));
        assert_eq!(preview_field_bytes(&fields), Some(PREVIEW_LIMIT));
        let mut root = Struct::default();
        root.set("Children", Value::List(vec![fields]));
        assert_eq!(preview_field_bytes(&root), None);

        let mut nested = Struct::default();
        for i in 0..65 {
            let mut parent = Struct::new(i);
            parent.set("Child", Value::Struct(nested));
            nested = parent;
            assert_eq!(preview_field_bytes(&nested).is_some(), i < 64);
        }
    }
}
