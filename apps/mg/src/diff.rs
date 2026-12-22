//! `mg 2da-diff` and `mg tlk-diff`: what differs between two tables by
//! row and column (or line), and the two merged when both were made from a
//! third.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use mg_2da::TwoDa;
use mg_2da::diff::{Prefer, diff as diff_tables, merge as merge_tables};
use mg_core::Codepage;
use mg_resman::ResKey;
use serde_json::{Value, json};

use crate::Output;

pub(crate) struct Args<'a> {
    pub a: &'a Path,
    pub b: &'a Path,
    pub base: Option<&'a PathBuf>,
    pub output: Option<&'a PathBuf>,
    /// The second way out: an edit file (2DA) or a file of lines (TLK).
    pub changes: Option<&'a PathBuf>,
    pub prefer: Option<&'a str>,
    pub resource: Option<&'a str>,
}

impl Args<'_> {
    fn check_outputs(&self) -> Result<()> {
        if self.base.is_none() && (self.output.is_some() || self.prefer.is_some()) {
            bail!("-o and --prefer need a common table specified with --base");
        }
        // The writer replaces a directory entry. Resolve links in the
        // parent, even when the output itself does not yet exist.
        let target = |p: &Path| -> Result<PathBuf> {
            let p = std::path::absolute(p)?;
            let (dir, name) = p.parent().zip(p.file_name()).context("Give an output file name")?;
            Ok(dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf()).join(name))
        };
        if let (Some(a), Some(b)) = (self.output, self.changes)
            && target(a)? == target(b)?
        {
            bail!("Choose different files for the merged table and the changes");
        }
        Ok(())
    }
}

fn table(path: &Path, cp: Codepage, keep_bytes: bool) -> Result<(TwoDa, Vec<u8>)> {
    let data = std::fs::read(path).with_context(|| path.display().to_string())?;
    let parsed = TwoDa::parse(&data, cp).with_context(|| path.display().to_string())?;
    Ok((parsed, if keep_bytes { data } else { Vec::new() }))
}

fn write_json(path: &Path, value: &Value) -> Result<()> {
    let mut data = serde_json::to_vec_pretty(value)?;
    data.push(b'\n');
    crate::write_bytes_whole(path, &data)
}

pub(crate) fn shown_cell(cell: Option<&str>) -> String {
    match cell {
        None => "****".into(),
        Some(v) if v.is_empty() || v.contains([' ', '\t']) => format!("\"{v}\""),
        Some(v) => v.to_string(),
    }
}

pub(crate) fn truncate_ellipsis(mut s: String, max_chars: usize) -> String {
    let mut chars = s.char_indices();
    if let Some((end, _)) = chars.nth(max_chars.saturating_sub(1))
        && chars.next().is_some()
    {
        s.truncate(end);
        s.push('…');
    }
    s
}

fn parse_ab_prefer<T>(prefer: Option<&str>, a: T, b: T) -> Result<T> {
    match prefer {
        None | Some("a") => Ok(a),
        Some("b") => Ok(b),
        Some(other) => bail!("--prefer a or b, not {other}"),
    }
}

pub(crate) fn mark_unsettled(
    out: &mut Output,
    conflicts: usize,
    prefer_given: bool,
    set_written_null: bool,
    note: impl FnOnce() -> String,
) -> bool {
    let unsettled = conflicts > 0 && !prefer_given;
    out.json["merged"] = json!(!unsettled);
    if unsettled {
        out.failed = true;
        if set_written_null {
            out.json["written"] = json!(null);
        }
        out.note(note());
    }
    unsettled
}

fn shown(cell: &Option<String>) -> String {
    shown_cell(cell.as_deref())
}

/// A row as people know it: its number and its label, if the table has
/// one.
fn row_name(tables: &[&TwoDa], row: usize) -> String {
    let label = tables.iter().find_map(|t| t.get(row, "label").or_else(|| t.get(row, "name")));
    match label {
        Some(label) => format!("row {row} ({label})"),
        None => format!("row {row}"),
    }
}

/// Use B as read for an update, A's layout for a merge. Both outputs
/// take the same bytes, even when the merged table replaces an input.
fn write_table(args: &Args<'_>, data: Vec<u8>, cp: Codepage) -> Result<()> {
    let key = if args.changes.is_some() {
        let name = args.resource.or_else(|| args.b.file_name()?.to_str()).unwrap_or_default();
        Some(
            ResKey::from_filename(name)
                .filter(|k| k.restype == mg_core::ResType::TWODA)
                .with_context(|| {
                    format!("Use a table name such as classes.2da for --resource (got {name:?})")
                })?,
        )
    } else {
        None
    };
    if let Some(path) = args.output {
        crate::write_bytes_whole(path, &data)?;
    }
    if let (Some(path), Some(key)) = (args.changes, key) {
        let verb = if args.base.is_some() { "Merge" } else { "Update" };
        let edit = mg_edit::Edit::SetResource { key, data: Some(data) };
        let command = mg_edit::Command::new(format!("{verb} {key}"), vec![edit]);
        write_json(path, &mg_edit::wire::command_to_json(&command, cp)?)?;
    }
    Ok(())
}

pub(crate) fn twoda(args: &Args<'_>, cp: Codepage) -> Result<Output> {
    args.check_outputs()?;
    let write = args.output.is_some() || args.changes.is_some();
    let (a, a_bytes) = table(args.a, cp, write && args.base.is_some())?;
    let (b, b_bytes) = table(args.b, cp, write && args.base.is_none())?;

    let cells = |d: &mg_2da::diff::Diff| -> Vec<Value> {
        (d.cells.iter())
            .map(|c| json!({ "row": c.row, "column": c.column, "from": c.from, "to": c.to }))
            .collect()
    };
    let as_json = |d: &mg_2da::diff::Diff| {
        json!({
            "columns_added": d.columns_added, "columns_removed": d.columns_removed,
            "rows_added": [d.rows_added.start, d.rows_added.end],
            "rows_removed": [d.rows_removed.start, d.rows_removed.end],
            "default": d.default.as_ref().map(|(from, to)| json!({ "from": from, "to": to })),
            "cells": cells(d),
        })
    };
    let lines = |out: &mut Output, d: &mg_2da::diff::Diff, tables: &[&TwoDa], mark: &str| {
        for c in &d.columns_added {
            out.line(format!("{mark}+ column {c}"));
        }
        for c in &d.columns_removed {
            out.line(format!("{mark}- column {c}"));
        }
        if !d.rows_added.is_empty() {
            out.line(format!("{mark}+ rows {} to {}", d.rows_added.start, d.rows_added.end - 1));
        }
        if !d.rows_removed.is_empty() {
            out.line(format!(
                "{mark}- rows {} to {}",
                d.rows_removed.start,
                d.rows_removed.end - 1
            ));
        }
        if let Some((from, to)) = &d.default {
            out.line(format!("{mark}  DEFAULT: {} -> {}", shown(from), shown(to)));
        }
        for c in &d.cells {
            let (row, from, to) = (row_name(tables, c.row), shown(&c.from), shown(&c.to));
            out.line(format!("{mark}  {row} {}: {from} -> {to}", c.column));
        }
    };
    let Some(base) = args.base else {
        let d = diff_tables(&a, &b);
        let mut out = Output::new(as_json(&d));
        out.json["same"] = json!(d.is_empty());
        lines(&mut out, &d, &[&b, &a], "");
        if args.changes.is_some() {
            write_table(args, b_bytes, cp)?;
        }

        out.note(match d.is_empty() {
            true => "the tables are the same".to_string(),
            false => format!("{} cells differ", d.cells.len()),
        });
        return Ok(out);
    };
    let base = table(base, cp, false)?.0;
    let prefer = parse_ab_prefer(args.prefer, Prefer::Ours, Prefer::Theirs)?;
    let merged = merge_tables(&base, &a, &b, prefer);
    let (ours, theirs) = (diff_tables(&base, &a), diff_tables(&base, &b));
    let mut out = Output::new(json!({
        "a": as_json(&ours), "b": as_json(&theirs),
        "conflicts": merged.conflicts.iter().map(|c| json!({
            "row": c.row, "column": c.column, "base": c.base, "a": c.ours, "b": c.theirs,
        })).collect::<Vec<_>>(),
    }));
    lines(&mut out, &ours, &[&a, &base], "A ");
    lines(&mut out, &theirs, &[&b, &base], "B ");
    for c in &merged.conflicts {
        out.line(format!(
            "CONFLICT {} {}: {} -> A {}, B {}",
            row_name(&[&a, &b, &base], c.row),
            c.column,
            shown(&c.base),
            shown(&c.ours),
            shown(&c.theirs)
        ));
    }
    if mark_unsettled(&mut out, merged.conflicts.len(), args.prefer.is_some(), false, || {
        format!(
            "{} cells were changed by both, each to something else: nothing written (--prefer \
             a or b takes one side's)",
            merged.conflicts.len()
        )
    }) {
        return Ok(out);
    }
    if write {
        let bytes = if merged.table == a {
            a_bytes
        } else {
            merged.table.to_bytes_in_layout(cp, &a_bytes)?
        };
        write_table(args, bytes, cp)?;
    }

    out.note(format!(
        "merged: {} cells from A, {} from B, {} changed by both",
        ours.cells.len(),
        theirs.cells.len(),
        merged.conflicts.len()
    ));
    Ok(out)
}

fn talk(path: &Path) -> Result<mg_tlk::Tlk> {
    let data = std::fs::read(path).with_context(|| path.display().to_string())?;
    mg_tlk::Tlk::read(&data).with_context(|| path.display().to_string())
}

fn line_json(e: &Option<mg_tlk::TlkEntry>, cp: Codepage) -> Value {
    match e {
        None => Value::Null,
        Some(e) => json!({
            "text": cp.decode(&e.text),
            "sound": e.sound_resref().map(|r| r.to_string()),
            "sound_length": e.sound_length,
        }),
    }
}

fn line_shown(e: &Option<mg_tlk::TlkEntry>, cp: Codepage) -> String {
    match e {
        None => "(none)".into(),
        Some(e) => {
            let text = truncate_ellipsis(cp.decode(&e.text).replace('\n', "\\n"), 70);
            match e.sound_resref() {
                Some(sound) => format!("\"{text}\" [{sound}]"),
                None => format!("\"{text}\""),
            }
        }
    }
}

/// The lines as a file `mg tlk-import` reads: each with what it is to be.
fn lines_file(table: &mg_tlk::Tlk, changes: &[mg_tlk::diff::Change]) -> Value {
    let empty = mg_tlk::TlkEntry::default();
    let cp = table.language.codepage();
    let entries: Vec<Value> = changes
        .iter()
        .map(|c| {
            let e = c.to.as_ref().unwrap_or(&empty);
            let mut o = serde_json::Map::new();
            o.insert("id".into(), json!(c.line));
            o.insert("text".into(), json!(cp.decode(&e.text)));
            if let Some(sound) = e.sound_resref() {
                o.insert("sound".into(), json!(sound.to_string()));
            }
            if e.sound_length != 0.0 {
                o.insert("soundLen".into(), json!(e.sound_length));
            }
            Value::Object(o)
        })
        .collect();
    json!({ "language": table.language.0, "entries": entries })
}

/// A comparison can span two languages. Decode each side with its
/// own table's codepage, including the JSON used for an import.
fn compare(
    out: &mut Output,
    a: &mg_tlk::Tlk,
    b: &mg_tlk::Tlk,
    side: &str,
) -> Vec<mg_tlk::diff::Change> {
    let d = mg_tlk::diff::diff(a, b);
    let (from, to) = (a.language.codepage(), b.language.codepage());
    let mark = if side.is_empty() { String::new() } else { format!("{side} ") };
    let mut lines = Vec::with_capacity(d.len());
    for c in &d {
        let (old, new) = (line_shown(&c.from, from), line_shown(&c.to, to));
        out.line(format!("{mark}line {}: {old} -> {new}", c.line));
        lines.push(
            json!({"line": c.line, "from": line_json(&c.from, from), "to": line_json(&c.to, to)}),
        );
    }
    let field = if side.is_empty() { "lines".into() } else { side.to_ascii_lowercase() };
    out.json[field] = Value::Array(lines);
    d
}

pub(crate) fn tlk(args: &Args<'_>) -> Result<Output> {
    args.check_outputs()?;
    let (a, b) = (talk(args.a)?, talk(args.b)?);
    let mut out = Output::new(json!({}));
    let Some(base) = args.base else {
        let d = compare(&mut out, &a, &b, "");
        out.json["same"] = json!(d.is_empty());
        if let Some(file) = args.changes {
            write_json(file, &lines_file(&b, &d))?;
        }
        out.note(match d.is_empty() {
            true => "the tables are the same".to_string(),
            false => format!("{} lines differ", d.len()),
        });
        return Ok(out);
    };
    let base = talk(base)?;
    let prefer_theirs = parse_ab_prefer(args.prefer, false, true)?;
    let (merged, conflicts) = mg_tlk::diff::merge(&base, &a, &b, prefer_theirs);
    if a.language != b.language || a.language != base.language {
        out.note("The tables use different languages. The merge keeps A's language and copies the original bytes of each line.");
    }
    let ours = compare(&mut out, &base, &a, "A").len();
    let theirs = compare(&mut out, &base, &b, "B").len();
    let (old, left, right) =
        (base.language.codepage(), a.language.codepage(), b.language.codepage());
    out.json["conflicts"] = Value::Array(
        conflicts
            .iter()
            .map(|c| {
                json!({
                    "line": c.line, "base": line_json(&c.base, old),
                    "a": line_json(&c.ours, left), "b": line_json(&c.theirs, right),
                })
            })
            .collect(),
    );
    for c in &conflicts {
        out.line(format!(
            "CONFLICT line {}: {} -> A {}, B {}",
            c.line,
            line_shown(&c.base, old),
            line_shown(&c.ours, left),
            line_shown(&c.theirs, right)
        ));
    }
    if mark_unsettled(&mut out, conflicts.len(), args.prefer.is_some(), false, || {
        format!(
            "{} lines were changed by both, each to something else: nothing written (--prefer a \
             or b takes one side's)",
            conflicts.len()
        )
    }) {
        return Ok(out);
    }
    if let Some(file) = args.output {
        crate::write_bytes_whole(file, &merged.to_bytes()?)?;
    }
    if let Some(file) = args.changes {
        write_json(file, &lines_file(&merged, &mg_tlk::diff::diff(&base, &merged)))?;
    }
    out.note(format!(
        "merged: {ours} lines from A, {theirs} from B, {} changed by both",
        conflicts.len()
    ));
    Ok(out)
}

/// A talk table's count of strings, from its file: a `.tlk`, or a
/// nasher project's `.tlk.json`.
fn talk_table_count(path: &Path, cp: Codepage) -> Result<usize> {
    let data = std::fs::read(path).with_context(|| path.display().to_string())?;
    let name = path.to_string_lossy().to_ascii_lowercase();
    let tlk = match name.ends_with(".json") {
        true => mg_tlk::json::from_json(&data, cp).map_err(|e| anyhow::anyhow!(e)),
        false => mg_tlk::Tlk::read(&data).map_err(|e| anyhow::anyhow!(e.to_string())),
    };
    Ok(tlk.with_context(|| path.display().to_string())?.entries.len())
}

/// `mg 2da-check`: tables held to their descriptions. A custom string
/// (16777216 and on) is held to `talk` (a talk table's file), else to the
/// one talk table of the folder walked, if it has one; with neither, it
/// is not looked up (and said so).
pub(crate) fn check(
    paths: &[PathBuf],
    beside: Option<&Path>,
    talk: Option<&Path>,
    game: Option<&mg_rules::GameData>,
    cp: Codepage,
) -> Result<Output> {
    use mg_module::doctor::TalkTables;
    use mg_module::table_desc::{Beside, Description, find_for, game_description, path_beside};
    let base = game.map_or(0, |g| g.tlk().entries.len());
    let custom = match talk {
        Some(path) => Some(talk_table_count(path, cp)?),
        None => game.and_then(|g| g.custom_tlk().map(|t| t.entries.len())),
    };
    let mut tables = Vec::new();
    let (mut wrong, mut unread) = (0, 0);
    let mut out = Output::new(Value::Null);
    for path in paths {
        // A folder: its described tables; a table: its own description (or
        // its family's), else Moonglow's of the game's table of its name.
        let (root, found) = if path.is_dir() {
            (path.clone(), Beside::of(path).described())
        } else {
            let name = path.file_stem().map(|n| n.to_string_lossy().into_owned());
            let description = find_for(path)
                .or_else(|| game_description(name.as_deref()?).map(|_| PathBuf::new()));
            let Some(description) = description else {
                bail!(
                    "{} has no description ({}, or a family's in its folder)",
                    path.display(),
                    path_beside(path).display()
                );
            };
            (Beside::root_of(path), vec![(path.clone(), description)])
        };
        let files = Beside::of(beside.unwrap_or(&root));
        // The talk table its custom strings are held to: the one asked
        // for, the game's module's, else the folder's own if it has one.
        let custom = custom.or_else(|| {
            let tables: Vec<&PathBuf> = files
                .files()
                .iter()
                .filter(|p| {
                    let n = p.to_string_lossy().to_ascii_lowercase();
                    n.ends_with(".tlk") || n.ends_with(".tlk.json")
                })
                .collect();
            let [one] = tables[..] else { return None };
            let count = talk_table_count(one, cp).ok()?;
            out.note(format!("custom strings are held to {} ({count} strings)", one.display()));
            Some(count)
        });
        let tlk = TalkTables {
            base,
            // (None known: a custom string is not looked up.)
            custom: Some(custom.unwrap_or(TalkTables::UNCOUNTED)),
        };
        if custom.is_none() {
            out.note(
                "no talk table: custom strings (16777216 and on) are not looked up (--tlk FILE \
                 names one)",
            );
        }
        let script = |name: &str| {
            let key = ResKey::from_filename(&format!("{name}.nss"))?;
            files.script(name).or_else(|| Some(game?.resman.get(&key).ok()?.into_owned()))
        };
        let rows_of = |name: &str| {
            files.rows_of(name, cp).or_else(|| game?.table(name).ok().map(|t| t.len()))
        };
        for (table_path, description_path) in found {
            let name = table_path.display().to_string();
            let t = table(&table_path, cp, false)?.0;
            // (No file: Moonglow's description of the game's table.)
            let ours = description_path.as_os_str().is_empty();
            let stem = table_path.file_stem().map(|n| n.to_string_lossy().into_owned());
            let source = match ours {
                true => game_description(stem.as_deref().unwrap_or_default())
                    .unwrap_or_default()
                    .to_string(),
                false => std::fs::read_to_string(&description_path)
                    .with_context(|| description_path.display().to_string())?,
            };
            let description_path = match ours {
                true => PathBuf::from(format!(
                    "Moonglow's description of the game's {}.2da",
                    stem.as_deref().unwrap_or_default()
                )),
                false => description_path,
            };
            // (Read as the 2DA editor does: each column or rule that can't
            // be read is said by its line, and the others are checked.)
            let d = match Description::read(&source, &script) {
                Ok(d) => d,
                Err(e) => {
                    unread += 1;
                    out.line(format!("{}: not read: {e}", description_path.display()));
                    tables.push(json!({
                        "table": name,
                        "description": description_path.display().to_string(),
                        "error": e,
                    }));
                    continue;
                }
            };
            unread += d.mistakes.len();
            for mistake in &d.mistakes {
                out.line(format!("{}: not read: {mistake}", description_path.display()));
            }
            let mut faults = d.faults(&t, &rows_of, tlk);
            // (Moonglow's description of a game's table: a cell as the
            // game's own copy has it is the game's, not the builder's.)
            if ours && let Some(base) = stem.as_deref().and_then(|n| game?.table(n).ok()) {
                faults.retain(|f| {
                    let column = &t.columns()[f.column];
                    base.get(f.row, column) != t.cell(f.row, f.column)
                });
            }
            let missing = d.missing_columns(&t);
            wrong += faults.len();
            out.line(match faults.len() {
                0 => format!("{name}: {} rows, nothing wrong", t.len()),
                1 => format!("{name}: 1 cell is wrong"),
                n => format!("{name}: {n} cells are wrong"),
            });
            for f in &faults {
                let column = &t.columns()[f.column];
                out.line(format!("  {}, {column}: {}", row_name(&[&t], f.row), f.message));
            }
            let notes: Vec<&String> = d.notes.iter().filter(|n| !d.mistakes.contains(n)).collect();
            for note in &notes {
                out.note(format!("{}: {note}", description_path.display()));
            }
            if !missing.is_empty() {
                out.note(format!("{name} has no column {}", missing.join(", ")));
            }
            tables.push(json!({
                "table": name,
                "description": description_path.display().to_string(),
                "rows": t.len(),
                "faults": faults.iter().map(|f| json!({
                    "row": f.row,
                    "column": t.columns()[f.column],
                    "value": t.cell(f.row, f.column),
                    "message": f.message,
                })).collect::<Vec<_>>(),
                "missing_columns": missing,
                "mistakes": d.mistakes,
                "notes": notes,
            }));
        }
    }
    if tables.is_empty() {
        out.line("No table with a description (name.2da.toml beside name.2da)");
    }
    out.json = json!({ "tables": tables, "wrong": wrong, "unread": unread });
    out.failed = wrong > 0 || unread > 0;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::shown_cell;

    /// How a cell is shown in the text of a diff: a missing one as `****`,
    /// and one that is empty or holds a space or a tab (which would read as
    /// two cells) in quotes.
    #[test]
    fn a_cell_is_quoted_where_it_would_read_as_two() {
        assert_eq!(shown_cell(None), "****");
        assert_eq!(shown_cell(Some("")), "\"\"");
        assert_eq!(shown_cell(Some("a b")), "\"a b\"");
        assert_eq!(shown_cell(Some("a\tb")), "\"a\tb\"");
        assert_eq!(shown_cell(Some("plain")), "plain");
    }
}
