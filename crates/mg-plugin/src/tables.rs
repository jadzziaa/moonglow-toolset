//! 2DAs and talk tables as values a plugin reads, changes and writes out:
//! `mg.twoda` and `mg.tlk`. A generator makes its tables with these
//! instead of putting a 2DA's text together by hand.

use std::cell::{Cell, RefCell, RefMut};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use mg_2da::TwoDa;
use mg_module::Module;
use mg_module::doctor::{ColumnKind, TalkTables};
use mg_module::table_desc::{Description, Kind};
use mg_tlk::{Tlk, TlkEntry};
use mlua::{Lua, ObjectLike, Table, Value as LuaValue};

use crate::runtime::{Budget, Charge, Shared, codepage, fail};

type This = LuaValue;

/// What these objects have, for the list of the API's names.
pub(crate) const NAMES: [&str; 11] = [
    "twoda:set",
    "twoda:add_row",
    "twoda:add_column",
    "twoda:write",
    "tlk.lines",
    "tlk.language",
    "tlk:set_language",
    "tlk:get",
    "tlk:set",
    "tlk:add",
    "tlk:write",
];

/// A cell's text from what a plugin gives: text, or a number written as
/// the game's tables write one. Nil is an empty cell.
fn cell<T>(
    value: &LuaValue,
    use_text: impl FnOnce(Option<&str>) -> mlua::Result<T>,
) -> mlua::Result<T> {
    match value {
        LuaValue::Nil => use_text(None),
        LuaValue::String(s) => {
            let s = s.to_str()?;
            use_text((s.as_ref() != "****").then_some(&s))
        }
        LuaValue::Integer(n) => use_text(Some(&n.to_string())),
        LuaValue::Number(n) if n.fract() == 0.0 && n.abs() < 1e15 => {
            use_text(Some(&(*n as i64).to_string()))
        }
        LuaValue::Number(n) => use_text(Some(&n.to_string())),
        LuaValue::Boolean(b) => use_text(Some(if *b { "1" } else { "0" })),
        _ => fail("a cell is text, a number or nil"),
    }
}

fn writable_cell(text: Option<&str>) -> mlua::Result<usize> {
    if let Some(text) = text {
        TwoDa::holds(text).or_else(fail)?;
    }
    Ok(text.map_or(0, str::len))
}

/// Each method can outlive the object it came from. Keep the charge and
/// the table in the same allocation, including for a reader kept by itself.
struct Grid {
    data: RefCell<Arc<TwoDa>>,
    charge: Charge,
    own: Cell<bool>,
    file: Option<Vec<u8>>,
}

impl Grid {
    /// Reserve a private copy of the game's table only for the first
    /// successful change. A bad value or a refused row leaves it shared.
    fn prepare(&self) -> mlua::Result<Charge> {
        self.charge.reserve(if self.own.get() { 0 } else { table_size(&self.data.borrow()) })
    }

    fn edit(&self, reserved: Charge) -> RefMut<'_, TwoDa> {
        self.charge.absorb(reserved);
        self.own.set(true);
        RefMut::map(self.data.borrow_mut(), Arc::make_mut)
    }
}

const CELL: usize = std::mem::size_of::<Option<String>>();

/// Count empty cells too, including those that pad a short row. The
/// original bytes kept by `write` have a separate charge.
fn table_size(table: &TwoDa) -> usize {
    let width = table.columns().len();
    let mut size = table.columns().iter().map(|s| TwoDa::column_size(s)).sum::<usize>();
    size += table.default.as_ref().map_or(0, String::len);
    size += table.len() * (CELL + width * CELL);
    for row in 0..table.len() {
        for col in 0..width {
            size += table.cell(row, col).map_or(0, str::len);
        }
    }
    size
}

/// A 2DA as plugins have it: what `ctx.game:table` and `mg.twoda` give.
/// It is the plugin's own: changing it changes nothing else (a table of
/// the game's is copied when first changed). `file`: the file it was read
/// from, which `write` keeps the layout of (as it is, where the table is
/// unchanged).
///
/// What the host holds of it counts to the job's `held`: the file's copy
/// from the start, the table from when it is the plugin's own (made by
/// it, or first changed), and what is added to it since.
pub(crate) fn twoda(
    lua: &Lua,
    held: &Rc<Budget>,
    table: Arc<TwoDa>,
    file: Option<&[u8]>,
) -> mlua::Result<Table> {
    let own = Arc::strong_count(&table) == 1;
    let charge = held.hold(file.map_or(0, <[u8]>::len))?;
    if own {
        charge.more(table_size(&table))?;
    }
    grid_table(lua, table, file, charge, own)
}

fn grid_table(
    lua: &Lua,
    table: Arc<TwoDa>,
    file: Option<&[u8]>,
    charge: Charge,
    own: bool,
) -> mlua::Result<Table> {
    let file = file.map(<[u8]>::to_vec);
    let out = lua.create_table()?;
    out.set("rows", table.len())?;
    out.set("columns", lua.create_sequence_from(table.columns().iter().map(String::as_str))?)?;
    let shared = Rc::new(Grid { data: RefCell::new(table), charge, own: Cell::new(own), file });
    let t = shared.clone();
    out.set(
        "get",
        lua.create_function(move |_, (_, row, column): (This, usize, String)| {
            Ok(t.data.borrow().get(row, &column).map(str::to_string))
        })?,
    )?;
    let t = shared.clone();
    out.set(
        "set",
        lua.create_function(move |_, (_, row, column, value): (This, usize, String, LuaValue)| {
            let data = t.data.borrow();
            let Some(at) = data.column(&column) else {
                return fail(format!("the table has no column {column}"));
            };
            if row >= data.len() {
                return fail(format!("the table has no row {row} (add_row adds one)"));
            }
            let old = data.cell(row, at).map_or(0, str::len);
            drop(data);
            cell(&value, |text| {
                let len = writable_cell(text)?;
                let copy = t.prepare()?;
                if t.own.get() {
                    t.charge.replace(old, len)?;
                } else {
                    copy.replace(old, len)?;
                }
                t.edit(copy).set(row, at, text.map(str::to_owned)).or_else(fail)
            })
        })?,
    )?;
    let t = shared.clone();
    out.set(
        "add_row",
        lua.create_function(move |_, (this, cells): (Table, Option<Table>)| {
            let data = t.data.borrow();
            let reserved = t.prepare()?;
            reserved.more(CELL * (1 + data.columns().len()))?;
            let mut row = vec![None; data.columns().len()];
            let mut given = vec![false; row.len()];
            for pair in cells.iter().flat_map(|c| c.pairs::<mlua::LuaString, LuaValue>()) {
                let (column, value) = pair?;
                let column = column.to_str()?;
                let Some(at) = data.column(&column) else {
                    return fail(format!("the table has no column {column}"));
                };
                if std::mem::replace(&mut given[at], true) {
                    return fail(format!("the row gives column {column} twice"));
                }
                cell(&value, |text| {
                    reserved.more(writable_cell(text)?)?;
                    row[at] = text.map(str::to_owned);
                    Ok(())
                })?;
            }
            let at = data.len();
            drop(data);
            this.raw_set("rows", at + 1)?;
            t.edit(reserved).rows.push(row);
            Ok(at)
        })?,
    )?;
    let t = shared.clone();
    out.set(
        "add_column",
        lua.create_function(move |lua, (this, name): (Table, mlua::LuaString)| {
            let data = t.data.borrow();
            let name = name.to_str()?;
            if data.column(&name).is_some() {
                return fail(format!("the table has a column {name}"));
            }
            let reserved = t.prepare()?;
            reserved.more(TwoDa::column_size(&name) + CELL * data.len())?;
            let names = lua.create_sequence_from(
                data.columns().iter().map(String::as_str).chain([name.as_ref()]),
            )?;
            drop(data);
            this.raw_set("columns", names)?;
            t.edit(reserved).add_column(&name).or_else(fail)
        })?,
    )?;
    let t = shared;
    out.set(
        "write",
        lua.create_function(move |lua, _: This| {
            let data = t.data.borrow();
            let cp = codepage();
            let file = t.file.as_deref();
            // Even one wide cell can make a realigned copy much larger
            // than the file we actually return. Edits may have been undone.
            if let Some(original) = file {
                let _reading = t.charge.reserve(TwoDa::parse_size(original, cp).or_else(fail)?)?;
                if TwoDa::parse(original, cp).is_ok_and(|parsed| &parsed == data.as_ref()) {
                    return lua.create_string(original);
                }
            }
            // The assembled text and its encoding can coexist. The
            // comparison with the original has already given its space back.
            let _writing = t.charge.reserve(data.write_size(cp, file).saturating_mul(2))?;
            let bytes = match file {
                Some(file) => data.to_bytes_in_layout(cp, file),
                None => data.to_bytes(cp),
            };
            lua.create_string(bytes.or_else(fail)?)
        })?,
    )?;
    Ok(out)
}

fn parse_grid(held: &Rc<Budget>, data: &[u8]) -> mlua::Result<(TwoDa, Charge)> {
    let size = TwoDa::parse_size(data, codepage()).or_else(fail)?;
    let charge = held.hold(size)?;
    let table = TwoDa::parse(data, codepage()).or_else(fail)?;
    charge.replace(size, table_size(&table))?;
    Ok((table, charge))
}

fn new_grid(lua: &Lua, held: &Rc<Budget>, columns: Table) -> mlua::Result<Table> {
    // Several columns may be the same Luau string. Count each copy before
    // making it, including the second copy in the column lookup.
    let charge = held.hold(0)?;
    let mut names = Vec::new();
    for name in columns.sequence_values::<mlua::LuaString>() {
        let name = name?;
        let name = name.to_str()?;
        charge.more(TwoDa::column_size(&name))?;
        names.push(name.to_string());
    }
    let data = TwoDa::new(names).or_else(fail)?;
    grid_table(lua, Arc::new(data), None, charge, true)
}

/// `mg.twoda`: tables made and read. The job's game data lets
/// `kinds` know a table by the column that names it too.
pub(crate) fn twoda_api(lua: &Lua, held: &Rc<Budget>, sh: &Rc<Shared>) -> mlua::Result<Table> {
    let api = lua.create_table()?;
    let game = sh.game.clone();
    let h = held.clone();
    api.set(
        "parse",
        lua.create_function(move |lua, bytes: mlua::LuaString| {
            let file = bytes.as_bytes();
            let (table, charge) = parse_grid(&h, &file)?;
            charge.more(file.len())?;
            grid_table(lua, Arc::new(table), Some(&file), charge, true)
        })?,
    )?;
    let h = held.clone();
    api.set("new", lua.create_function(move |lua, columns: Table| new_grid(lua, &h, columns))?)?;
    api.set(
        "kinds",
        lua.create_function(move |lua, name: String| {
            let name = name.trim_end_matches(".2da");
            let read = |n: &str| game.as_deref().and_then(|g| g.table(n).ok());
            let out = column_map(lua)?;
            for (column, kind) in mg_module::doctor::column_kinds_as_named(name, &read) {
                let kind = match kind {
                    ColumnKind::StrRef => LuaValue::String(lua.create_string("strref")?),
                    ColumnKind::Model => LuaValue::String(lua.create_string("model")?),
                    ColumnKind::Row(table) => {
                        LuaValue::String(lua.create_string(format!("row:{table}"))?)
                    }
                    ColumnKind::Table => LuaValue::String(lua.create_string("table")?),
                    ColumnKind::Script => LuaValue::String(lua.create_string("script")?),
                    // (The table by another column's value.)
                    ColumnKind::RowBy { by, tables } => {
                        let t = lua.create_table()?;
                        t.set("by", by)?;
                        let rows = lua.create_table()?;
                        for (value, table) in tables {
                            rows.set(*value, *table)?;
                        }
                        t.set("rows", rows)?;
                        LuaValue::Table(t)
                    }
                };
                out.set(column, kind)?;
            }
            Ok(out)
        })?,
    )?;
    // A job can replace module.ifo, but its game still has the original
    // talk tables. Hold the matching IFO without copying or parsing it.
    let info = sh.ws.borrow().module.shared(&Module::info_key()).cloned();
    let game = sh.game.clone();
    let counts = std::cell::OnceCell::new();
    let tables = Rc::new(move || {
        *counts.get_or_init(|| {
            let mut original = Module::new();
            if let Some(bytes) = &info {
                original.set(Module::info_key(), bytes.clone());
            }
            talk_tables(&original, game.as_deref())
        })
    });
    let h = held.clone();
    api.set(
        "describe",
        lua.create_function(move |lua, args: (String, Option<Table>)| {
            describe(lua, h.clone(), tables.clone(), args)
        })?,
    )?;
    Ok(api)
}

/// Empty column maps have the same JSON type as populated ones.
fn column_map(lua: &Lua) -> mlua::Result<Table> {
    use crate::external::values;
    let map = lua.create_table()?;
    if lua.app_data_ref::<values::ForProgram>().is_some() {
        values::mark_map(lua, &map)?;
    }
    Ok(map)
}

/// Each method can outlive the description it came from, as a [`Grid`]'s can.
struct Described {
    data: Description,
    _charge: Charge,
}

/// A description read within what the job may still hold. The sources
/// copied for it count while it is read: once for each name, since each
/// column that lists a script's constants lets go of its copies.
fn parse_description(
    held: &Rc<Budget>,
    text: &str,
    scripts: Option<&Table>,
) -> mlua::Result<Described> {
    let (charge, copies) = (held.hold(0)?, held.hold(0)?);
    // (The read knows only messages, and passes over an include it isn't
    // given: what the budget said is kept for the job.)
    let refused = Cell::new(None);
    let refuse = |e: mlua::Error| {
        let message = e.to_string();
        refused.set(Some(e));
        message
    };
    let read = RefCell::new(HashMap::<String, usize>::new());
    let script = |name: &str| -> Option<Vec<u8>> {
        let source: mlua::LuaString = scripts?.get(name).ok()?;
        let source = source.as_bytes();
        let mut read = read.borrow_mut();
        let counted = read.entry(name.to_string()).or_default();
        copies.more(source.len().saturating_sub(*counted)).map_err(refuse).ok()?;
        *counted = source.len().max(*counted);
        Some(source.to_vec())
    };
    let data =
        Description::parse_within(text, &script, &|bytes| charge.more(bytes).map_err(refuse));
    if let Some(e) = refused.take() {
        return Err(e);
    }
    Ok(Described { data: data.or_else(fail)?, _charge: charge })
}

/// `mg.twoda.describe(text, scripts)`: a table's description
/// ([`mg_module::table_desc`]) read from its file's text; `scripts` gives
/// the sources of the scripts whose constants it names, by name. Ask for
/// the job's talk table counts only on the first explicit string check.
fn describe(
    lua: &Lua,
    held: Rc<Budget>,
    tables: Rc<dyn Fn() -> TalkTables>,
    (text, scripts): (String, Option<Table>),
) -> mlua::Result<Table> {
    let shared = Rc::new(parse_description(&held, &text, scripts.as_ref())?);
    let description = &shared.data;
    let out = lua.create_table()?;
    out.set("rows", description.rows.as_deref())?;
    out.set("notes", lua.create_sequence_from(description.notes.iter().map(String::as_str))?)?;
    let columns = column_map(lua)?;
    for (name, column) in &description.columns {
        let kind = match &column.kind {
            Kind::Text => "text".to_string(),
            Kind::Int { .. } => "int".to_string(),
            Kind::Float { .. } => "float".to_string(),
            Kind::List { .. } => "list".to_string(),
            Kind::Flags { .. } => "flags".to_string(),
            Kind::Row(table) => format!("row:{table}"),
            Kind::StrRef => "strref".to_string(),
            Kind::Script => "script".to_string(),
        };
        columns.set(name.as_str(), kind)?;
    }
    out.set("columns", columns)?;
    let d = shared.clone();
    out.set(
        "name",
        lua.create_function(move |_, (_, column, value): (This, String, LuaValue)| {
            cell(&value, |v| Ok(v.and_then(|v| d.data.column(&column)?.kind.named(v))))
        })?,
    )?;
    let d = shared;
    out.set(
        "faults",
        lua.create_function(
            move |lua, (_, table, lengths, strings): (This, Table, Option<Table>, LuaValue)| {
                // (API 0.16: whether a string's number is held to the job's
                // talk tables. A number or a string is an error.)
                let strings = match strings {
                    LuaValue::Nil => false,
                    LuaValue::Boolean(b) => b,
                    other => {
                        return fail(format!(
                            "strings is true, false or nil, not a {}",
                            other.type_name()
                        ));
                    }
                };
                // (The table as it is now: what its `write` gives.)
                let bytes: mlua::LuaString = table.call_method("write", ())?;
                let (t, reading) = parse_grid(&held, &bytes.as_bytes())?;
                let rows_of = |name: &str| -> Option<usize> { lengths.as_ref()?.get(name).ok()? };
                let found = lua.create_table()?;
                // (Unasked, strings are not looked up: none is said to be missing.)
                let tlk = if strings { tables() } else { UNCOUNTED };
                for f in d.data.faults_within(&t, &rows_of, tlk, |n| reading.more(n))? {
                    let fault = lua.create_table()?;
                    fault.set("row", f.row)?;
                    fault.set("column", t.columns()[f.column].as_str())?;
                    fault.set("value", t.cell(f.row, f.column))?;
                    fault.set("message", f.message)?;
                    found.push(fault)?;
                }
                Ok(found)
            },
        )?,
    )?;
    Ok(out)
}

/// The talk tables no string is counted by: none is said to be missing.
const UNCOUNTED: TalkTables = TalkTables { base: 0, custom: Some(TalkTables::UNCOUNTED) };

/// The talk tables of the job's game and module, as the doctor counts
/// strings by them: `dialog.tlk`'s count (0 with no game or none read),
/// and the module's custom table's, if it names one: none when it names
/// none (a blank name is none), uncounted where the module's name can't be
/// read or its table isn't in the game's data.
fn talk_tables(module: &Module, game: Option<&mg_rules::GameData>) -> TalkTables {
    let base = game.map_or(0, |g| g.tlk().entries.len());
    let named = module.custom_tlk();
    let custom = match named {
        Ok(None) => None,
        Ok(Some(name)) if name.trim().is_empty() => None,
        Ok(Some(_)) => Some(
            (game.and_then(|g| g.custom_tlk())).map_or(TalkTables::UNCOUNTED, |t| t.entries.len()),
        ),
        Err(_) => Some(TalkTables::UNCOUNTED),
    };
    TalkTables { base, custom }
}

/// The codepage of a talk table's text: its language's, in the game's.
fn codepage_of(t: &Tlk) -> mg_core::Codepage {
    codepage().for_language(t.language)
}

/// A language as a plugin names it: its two-letter code (`"fr"`).
fn language(code: &str) -> mlua::Result<mg_core::Language> {
    mg_core::Language::from_short_code(code).map_or_else(
        || fail(format!("{code:?} is not a language of the game's (en, fr, de, it, es, pl)")),
        Ok,
    )
}

fn entry_table(lua: &Lua, e: &TlkEntry, cp: mg_core::Codepage) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    t.set("text", lua.create_string(cp.decode(&e.text).as_bytes())?)?;
    if let Some(sound) = e.sound_resref() {
        t.set("sound", sound.to_string())?;
    }
    if e.sound_length != 0.0 {
        t.set("sound_length", e.sound_length)?;
    }
    Ok(t)
}

/// A line from what a plugin gives: its text, or a table with `text`,
/// `sound` and `sound_length`. Nil is no line.
fn entry(value: &LuaValue, cp: mg_core::Codepage) -> mlua::Result<TlkEntry> {
    let encoded = |text: &str| match cp.encode(text) {
        Some(bytes) => Ok(bytes.into_owned()),
        None => fail("the text has letters the game's codepage lacks"),
    };
    Ok(match value {
        LuaValue::Nil => TlkEntry::default(),
        LuaValue::String(s) => TlkEntry::text(encoded(&s.to_str()?)?),
        LuaValue::Table(t) => {
            let text: Option<mlua::LuaString> = t.get("text")?;
            let text = text.as_ref().map(mlua::LuaString::to_str).transpose()?;
            let mut e = TlkEntry::text(encoded(text.as_deref().unwrap_or_default())?);
            if let Some(sound) = t.get::<Option<String>>("sound")?.filter(|s| !s.is_empty()) {
                // (The rule `mg tlk` and the talk-table editor hold a
                // line's sound to.)
                let made = match mg_core::ResRef::new_name(&sound) {
                    Ok(made) => made,
                    Err(e) => return fail(format!("{sound}: a sound's name: {e}")),
                };
                e.sound = made.as_bytes().to_vec();
                e.flags |= mg_tlk::FLAG_SOUND;
            }
            if let Some(length) = t.get::<Option<f32>>("sound_length")?.filter(|l| *l != 0.0) {
                e.sound_length = length;
                e.flags |= mg_tlk::FLAG_SOUND_LENGTH;
            }
            e
        }
        _ => return fail("a line is its text, a table with a text, or nil"),
    })
}

struct Talk {
    data: RefCell<Tlk>,
    charge: Charge,
}

/// The bytes a line of a talk table takes, without its text.
const LINE: usize = std::mem::size_of::<TlkEntry>();

fn line_bytes(line: &TlkEntry) -> usize {
    line.text.len() + line.sound.len()
}

impl Talk {
    fn put(&self, this: Table, index: usize, entry: TlkEntry) -> mlua::Result<()> {
        if index >= mg_core::StrRef::CUSTOM_FLAG as usize {
            return fail(format!("{index} is past what a table holds"));
        }
        let mut data = self.data.borrow_mut();
        let end = data.entries.len().max(index + 1);
        let old = data.entries.get(index).map_or(0, line_bytes);
        let mut grow = end.saturating_sub(data.entries.capacity());
        let new = LINE * grow + line_bytes(&entry);
        let reserved = self.charge.reserve(new.saturating_sub(old))?;
        // Allow a run of adds to grow in chunks, charging even the
        // unused lines. A single edit can still take the last free line.
        if grow == 1 {
            let spare = (data.entries.len() / 2).min(1024);
            if spare != 0 && reserved.more(LINE * spare).is_ok() {
                grow += spare;
            }
        }
        this.raw_set("lines", end)?;
        self.charge.absorb(reserved);
        if new < old {
            self.charge.replace(old, new)?;
        }
        if data.entries.len() < end {
            if grow > 0 {
                let extra = data.entries.capacity() - data.entries.len() + grow;
                data.entries.reserve_exact(extra);
            }
            data.entries.resize(end, TlkEntry::default());
        }
        data.entries[index] = entry;
        Ok(())
    }
}

/// A talk table as plugins have it. Lines count from 0, as in the file (a
/// custom table's line 0 is the game's string 16777216).
///
/// What the host holds of it counts to the job's `held`.
fn tlk(lua: &Lua, charge: Charge, table: Tlk) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    out.set("lines", table.entries.len())?;
    out.set("language", table.language.short_code())?;
    let shared = Rc::new(Talk { data: RefCell::new(table), charge });
    let t = shared.clone();
    out.set(
        "set_language",
        lua.create_function(move |_, (this, code): (Table, String)| {
            let lang = language(&code)?;
            this.raw_set("language", code.to_ascii_lowercase())?;
            t.data.borrow_mut().language = lang;
            Ok(())
        })?,
    )?;
    let t = shared.clone();
    out.set(
        "get",
        lua.create_function(move |lua, (_, line): (This, usize)| {
            let t = t.data.borrow();
            match t.entries.get(line).filter(|e| **e != TlkEntry::default()) {
                Some(e) => Ok(Some(entry_table(lua, e, codepage_of(&t))?)),
                None => Ok(None),
            }
        })?,
    )?;
    let t = shared.clone();
    out.set(
        "set",
        lua.create_function(move |_, (this, line, value): (Table, usize, LuaValue)| {
            if line >= mg_core::StrRef::CUSTOM_FLAG as usize {
                return fail(format!("{line} is past what a table holds"));
            }
            let cp = codepage_of(&t.data.borrow());
            let e = entry(&value, cp)?;
            t.put(this, line, e)
        })?,
    )?;
    let t = shared.clone();
    out.set(
        "add",
        lua.create_function(move |_, (this, value): (Table, LuaValue)| {
            let cp = codepage_of(&t.data.borrow());
            let e = entry(&value, cp)?;
            let line = t.data.borrow().entries.len();
            t.put(this, line, e)?;
            Ok(line)
        })?,
    )?;
    let t = shared;
    out.set(
        "write",
        lua.create_function(move |lua, _: This| {
            let data = t.data.borrow();
            let _writing = t.charge.reserve(data.write_size().or_else(fail)?)?;
            lua.create_string(data.to_bytes().or_else(fail)?)
        })?,
    )?;
    Ok(out)
}

/// `mg.tlk`: talk tables made and read.
pub(crate) fn tlk_api(lua: &Lua, held: &Rc<Budget>) -> mlua::Result<Table> {
    let api = lua.create_table()?;
    let h = held.clone();
    api.set(
        "parse",
        lua.create_function(move |lua, bytes: mlua::LuaString| {
            let file = bytes.as_bytes();
            let charge = h.hold(Tlk::read_size(&file).or_else(fail)?)?;
            tlk(lua, charge, Tlk::read(&file).or_else(fail)?)
        })?,
    )?;
    let h = held.clone();
    api.set(
        "new",
        lua.create_function(move |lua, code: Option<String>| {
            let l = code.as_deref().map_or(Ok(mg_core::Language::ENGLISH), language)?;
            tlk(lua, h.hold(0)?, Tlk::new(l))
        })?,
    )?;
    Ok(api)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tables(lua: &Lua, budget: &Rc<Budget>) {
        lua.globals().set("talk", tlk_api(lua, budget).unwrap()).unwrap();
        let grid = TwoDa::new(vec!["Name".into()]).unwrap();
        let t = twoda(lua, budget, Arc::new(grid), None).unwrap();
        lua.globals().set("grid", t).unwrap();
    }

    #[test]
    fn a_method_keeps_the_table_and_its_charge_together() {
        for (make, method) in [
            ("local t = talk.new() t:add('Hi')", "get"),
            ("local t = talk.new() t:add('Hi')", "set_language"),
            ("local t = talk.new() t:add('Hi')", "write"),
            ("local t = grid grid = nil t:add_row()", "get"),
            ("local t = grid grid = nil t:add_row()", "write"),
        ] {
            let lua = Lua::new();
            let budget = Rc::new(Budget::default());
            tables(&lua, &budget);
            lua.load(format!("{make} saved = t.{method} grid = nil")).exec().unwrap();
            lua.gc_collect().unwrap();
            assert!(budget.keep(crate::HELD_LIMIT).is_err(), "{make} {method}");
            lua.globals().set("saved", LuaValue::Nil).unwrap();
            lua.gc_collect().unwrap();
            budget.keep(crate::HELD_LIMIT).unwrap();
        }
    }

    #[test]
    fn replacing_text_returns_the_previous_text_s_bytes() {
        let lua = Lua::new();
        let budget = Rc::new(Budget::default());
        tables(&lua, &budget);
        lua.load("t = talk.new() t:add('abc') grid:add_row({Name = 'abc'})").exec().unwrap();
        // Leave room for just the text that is already there.
        budget.keep(budget.remaining()).unwrap();
        lua.load(
            r#"
            t:set(0, "xyz")
            grid:set(0, "Name", "xyz")
            assert(not pcall(function() t:set(0, "four") end))
            assert(not pcall(function() grid:set(0, "Name", "four") end))
            assert(t:get(0).text == "xyz" and grid:get(0, "Name") == "xyz")
            grid:set(0, "Name", nil)
            t:set(0, "longer")
        "#,
        )
        .exec()
        .unwrap();
    }

    #[test]
    fn a_bad_cell_does_not_leave_half_a_row() {
        let lua = Lua::new();
        tables(&lua, &Rc::new(Budget::default()));
        lua.load(
            r#"
            assert(not pcall(function() grid:add_row({Name = "two\nlines"}) end))
            assert(grid.rows == 0 and grid:add_row() == 0)
            assert(grid.rows == 1)
        "#,
        )
        .exec()
        .unwrap();
    }

    #[test]
    fn each_copy_of_a_string_must_fit_before_the_row_is_added() {
        let lua = Lua::new();
        let budget = Rc::new(Budget::default());
        let names = lua.create_sequence_from(["A", "B", "C"]).unwrap();
        lua.globals().set("t", new_grid(&lua, &budget, names).unwrap()).unwrap();
        let room = 4 * CELL + 2 * 1024;
        budget.keep(budget.remaining() - room).unwrap();
        lua.load(
            r#"
            s = string.rep("a", 1024)
            assert(not pcall(function() t:add_row({A=s,B=s,C=s}) end))
            assert(not pcall(function() t:add_row({A="****",a=s}) end))
            assert(t.rows == 0 and t:get(0, "A") == nil)
        "#,
        )
        .exec()
        .unwrap();
        assert_eq!(budget.remaining(), room);
        let names = lua.load("return {s, s, s}").eval().unwrap();
        assert!(matches!(new_grid(&lua, &budget, names), Err(mlua::Error::MemoryError(_))));
        assert_eq!(budget.remaining(), room);
        lua.load("assert(t:add_row({A=s, B=s}) == 0)").exec().unwrap();
        assert_eq!(budget.remaining(), 0);
    }

    #[test]
    fn a_borrowed_grid_is_charged_once_on_its_first_successful_change() {
        let lua = Lua::new();
        let budget = Rc::new(Budget::default());
        let file = b"2DA V2.0\nDEFAULT: 5\n Name\n0 x\n";
        let original = Arc::new(TwoDa::parse(file, codepage()).unwrap());
        let t = twoda(&lua, &budget, original.clone(), Some(file)).unwrap();
        lua.globals().set("t", t).unwrap();
        assert_eq!(budget.remaining(), crate::HELD_LIMIT - file.len());
        let room = table_size(&original);
        budget.keep(budget.remaining() - room).unwrap();
        lua.load(
            r#"
            assert(not pcall(function() t:set(0, "Name", "longer") end))
            assert(not pcall(function() t:add_row({Nonexistent="no"}) end))
            assert(t:get(0, "Name") == "x")
        "#,
        )
        .exec()
        .unwrap();
        assert_eq!(budget.remaining(), room);
        assert_eq!(Arc::strong_count(&original), 2);
        lua.load(r#"t:set(0, "Name", "y") t:set(0, "Name", "z")"#).exec().unwrap();
        assert_eq!(budget.remaining(), 0);
        assert_eq!(Arc::strong_count(&original), 1);
        assert_eq!(original.cell(0, 0), Some("x"));
    }

    #[test]
    fn frozen_metadata_never_leaves_a_change_behind() {
        let lua = Lua::new();
        let budget = Rc::new(Budget::default());
        tables(&lua, &budget);
        lua.load(
            r#"
            grid:add_row({Name="old"})
            table.freeze(grid)
            t = talk.new()
            t:add("old")
            table.freeze(t)
        "#,
        )
        .exec()
        .unwrap();
        let before = budget.remaining();
        lua.load(
            r#"
            assert(not pcall(function() grid:add_row() end))
            assert(not pcall(function() grid:add_column("More") end))
            -- Replacing a cell writes no metadata to the frozen Luau table.
            grid:set(0,"Name","new")
            assert(not pcall(function() t:add("another") end))
            assert(not pcall(function() t:set(0,"new") end))
            assert(not pcall(function() t:set_language("fr") end))
            assert(t:get(0).text == "old" and t:get(1) == nil)
            assert(talk.parse(t:write()).language == t.language)
            assert(grid:get(0,"Name") == "new" and grid:get(1,"Name") == nil)
            assert(not grid:write():find("More"))
        "#,
        )
        .exec()
        .unwrap();
        lua.gc_collect().unwrap();
        assert_eq!(budget.remaining(), before);
    }

    #[test]
    fn the_job_counts_padding_and_each_reference_to_a_line_of_text() {
        let lua = Lua::new();
        let budget = Rc::new(Budget::default());
        tables(&lua, &budget);
        let padded = b"2DA V2.0\n\n A B C D E\n0\n1\n2\n3\n4\n5\n";
        let mut t = Tlk::new(mg_core::Language::ENGLISH);
        t.entries.push(TlkEntry::text(vec![b'a'; 100]));
        t.entries.push(TlkEntry::default());
        let mut data = t.to_bytes().unwrap();
        data[88..92].copy_from_slice(&0u32.to_le_bytes());
        data[92..96].copy_from_slice(&100u32.to_le_bytes());
        assert_eq!(Tlk::read_size(&data).unwrap(), LINE * 2 + 200);
        lua.globals().set("file", lua.create_string(&data).unwrap()).unwrap();
        let room = LINE * 2 + 199;
        let other = budget.hold(budget.remaining() - room).unwrap();
        assert!(matches!(parse_grid(&budget, padded), Err(mlua::Error::MemoryError(_))));
        lua.load("assert(not pcall(talk.parse, file))").exec().unwrap();
        assert_eq!(budget.remaining(), room);
        drop(other);
        lua.load("t = talk.parse(file) assert(#t:get(1).text == 100)").exec().unwrap();
        let space = budget.remaining();
        lua.load("t:set(0, {text='new', sound='hello'})").exec().unwrap();
        assert_eq!(budget.remaining(), space + 100 - 3 - 5);
    }

    #[test]
    fn a_talk_table_charges_its_spare_lines_but_needs_none_to_grow() {
        let lua = Lua::new();
        let budget = Rc::new(Budget::default());
        tables(&lua, &budget);
        lua.load("t = talk.new() t:add('a') t:add('b')").exec().unwrap();
        let before = budget.remaining();
        lua.load("t:add('c')").exec().unwrap();
        assert_eq!(budget.remaining(), before - 2 * LINE - 1);
        lua.load("t:add('d')").exec().unwrap();
        assert_eq!(budget.remaining(), before - 2 * LINE - 2);
        let _other = budget.hold(budget.remaining() - LINE - 1).unwrap();
        lua.load("t:add('e') assert(t.lines == 5 and t:get(4).text == 'e')").exec().unwrap();
        assert_eq!(budget.remaining(), 0);
    }

    #[test]
    fn an_unchanged_file_needs_no_space_to_realign_its_columns() {
        let lua = Lua::new();
        let budget = Rc::new(Budget::default());
        let file = format!("2DA V2.0\n\n A B\n0  {} y\n{}", "x".repeat(1024), "1 x y\n".repeat(16));
        let (table, charge) = parse_grid(&budget, file.as_bytes()).unwrap();
        charge.more(file.len()).unwrap();
        let t = grid_table(&lua, Arc::new(table), Some(file.as_bytes()), charge, true).unwrap();
        lua.globals().set("grid", t).unwrap();
        lua.globals().set("file", file).unwrap();
        let _other = budget.hold(budget.remaining() - 4096).unwrap();
        lua.load(
            r#"
            assert(grid:write() == file)
            grid:set(1, "A", "z")
            assert(not pcall(function() grid:write() end))
            grid:set(1, "A", "x")
            assert(grid:write() == file)
        "#,
        )
        .exec()
        .unwrap();
        assert_eq!(budget.remaining(), 4096);
    }

    #[test]
    fn a_wide_cell_can_fit_when_writing_its_column_would_not() {
        let lua = Lua::new();
        let budget = Rc::new(Budget::default());
        tables(&lua, &budget);
        lua.load(
            r#"
            grid:add_column("Another")
            grid:add_row({Name=string.rep("x", 1024)})
            for _=1,10 do grid:add_row() end
        "#,
        )
        .exec()
        .unwrap();
        let reserved = budget.hold(budget.remaining() - 4096).unwrap();
        lua.load("assert(not pcall(function() grid:write() end))").exec().unwrap();
        assert_eq!(budget.remaining(), 4096);
        drop(reserved);
        lua.load("assert(#grid:write() > 11000)").exec().unwrap();
    }

    /// A description of `columns` lists, each of one script's constants,
    /// the scripts that go with it, and that script's length.
    fn lists(lua: &Lua, columns: usize) -> (String, Table, usize) {
        let text = (0..columns)
            .map(|c| format!("[columns.C{c}]\nkind = 'list'\nconstants = 'consts'\n"))
            .collect();
        let source: String = (10..40).map(|i| format!("const int A_{i} = {i};\n")).collect();
        let scripts = lua.create_table().unwrap();
        scripts.set("consts", source.as_str()).unwrap();
        (text, scripts, source.len())
    }

    #[test]
    fn each_column_counts_its_own_copy_of_a_script_s_constants() {
        let lua = Lua::new();
        let budget = Rc::new(Budget::default());
        let read = |columns| {
            let (text, scripts, _) = lists(&lua, columns);
            parse_description(&budget, &text, Some(&scripts))
        };
        let cost = |columns| {
            let before = budget.remaining();
            let _d = read(columns).unwrap();
            before - budget.remaining()
        };
        assert_eq!(cost(8) - cost(0), 8 * (cost(1) - cost(0)));
        assert!(cost(1) - cost(0) > 30 * 2 * size_of::<String>());
        let (four, source) = (cost(4), lists(&lua, 0).2);
        assert_eq!(budget.remaining(), crate::HELD_LIMIT);

        // Room for four of them, and for the script as they are read.
        budget.keep(budget.remaining() - four - source).unwrap();
        assert!(matches!(read(8), Err(mlua::Error::MemoryError(_))));
        assert_eq!(budget.remaining(), four + source);
        let d = read(4).unwrap();
        assert_eq!(budget.remaining(), source);
        drop(d);
        budget.keep(1).unwrap();
        assert!(matches!(read(4), Err(mlua::Error::MemoryError(_))));
        assert_eq!(budget.remaining(), four + source - 1);
    }

    #[test]
    fn an_included_script_without_room_is_not_passed_over() {
        let lua = Lua::new();
        let budget = Rc::new(Budget::default());
        let scripts = lua.create_table().unwrap();
        let main = "#include \"more\"\nconst int A = 1;\n";
        scripts.set("main", main).unwrap();
        scripts.set("more", format!("const int B = 2; //{}", "x".repeat(4096))).unwrap();
        let text = "[columns.C]\nkind = 'list'\nconstants = 'main'";
        budget.keep(budget.remaining() - 4096).unwrap();
        let read = || parse_description(&budget, text, Some(&scripts));
        assert!(matches!(read(), Err(mlua::Error::MemoryError(_))));
        assert_eq!(budget.remaining(), 4096);
        scripts.set("more", "const int B = 2;").unwrap();
        assert_eq!(read().unwrap().data.columns[0].1.kind.entries().len(), 2);
        assert_eq!(budget.remaining(), 4096);
    }

    #[test]
    fn a_description_s_method_keeps_its_charge_until_collected() {
        for (method, works) in [
            ("name", "assert(saved(nil, 'C0', '12') == 'A_12')"),
            (
                "faults",
                "local t = {write = function() return '2DA V2.0\\n\\n C0\\n0 99\\n' end}
                 assert(#saved(nil, t) == 1)",
            ),
        ] {
            let lua = Lua::new();
            let budget = Rc::new(Budget::default());
            budget.collect_with(&lua);
            let (text, scripts, source) = lists(&lua, 2);
            let make = || {
                let args = (text.clone(), Some(scripts.clone()));
                describe(&lua, budget.clone(), Rc::new(|| UNCOUNTED), args)
            };
            lua.globals().set("d", make().unwrap()).unwrap();
            let left = budget.remaining();
            assert!(left < crate::HELD_LIMIT);
            lua.load(format!("saved = d.{method} d = nil")).exec().unwrap();
            lua.gc_collect().unwrap();
            lua.load(works).exec().unwrap();
            assert_eq!(budget.remaining(), left, "{method}");

            // Room for the script alone: another fits only in place of the first.
            lua.gc_stop();
            budget.keep(left - source).unwrap();
            assert!(matches!(make(), Err(mlua::Error::MemoryError(_))), "{method}");
            assert_eq!(budget.remaining(), source, "{method}");
            lua.globals().set("saved", LuaValue::Nil).unwrap();
            let _d = make().unwrap();
            assert_eq!(budget.remaining(), source, "{method}");
        }
    }

    #[test]
    fn a_description_s_reports_must_fit_too() {
        let lua = Lua::new();
        let held = Rc::new(Budget::default());
        let text = "[[rules]]\nwhen = { column = 'A', is = 1 }\nrequire = 'B'\n".repeat(80);
        let d = describe(&lua, held.clone(), Rc::new(|| UNCOUNTED), (text, None)).unwrap();
        lua.globals().set("d", d).unwrap();
        lua.load("t = {write = function() return '2DA V2.0\\n A B\\n0 1 ****\\n1 1 ****\\n' end}")
            .exec()
            .unwrap();
        let free = held.remaining();
        let other = held.hold(free - 2048).unwrap();
        lua.load("assert(not pcall(function() d:faults(t) end))").exec().unwrap();
        assert_eq!(held.remaining(), 2048);
        drop(other);
        lua.load("assert(#d:faults(t) == 160)").exec().unwrap();
        assert_eq!(held.remaining(), free);
    }

    #[test]
    fn a_parse_can_use_space_collected_for_it() {
        let lua = Lua::new();
        let budget = Rc::new(Budget::default());
        budget.collect_with(&lua);
        tables(&lua, &budget);
        lua.gc_stop();
        lua.load("do local t = talk.new() t:add(string.rep('x', 16384)) end").exec().unwrap();
        budget.keep(budget.remaining()).unwrap();
        let (_grid, _held) = parse_grid(&budget, b"2DA V2.0\n\n A B\n0\n").unwrap();
        assert!(budget.remaining() > 16000);
    }
}
