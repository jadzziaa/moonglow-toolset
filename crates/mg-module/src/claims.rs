//! Who is building which area: the team's claims table, named by the
//! project file (`[claims] file`), and what Moonglow makes of it.
//!
//! The table is a 2DA in the checkout, as The Domains of Dread's hand-back
//! proposal has it (`builders/claims.2da`): a row an area, by its ResRef,
//! with the builder's code that holds it, whether it is merged (in the
//! game: its Tag and ResRef are kept from then on), when it was last
//! claimed or released, and the Tag it was merged with.
//!
//! ```text
//! 2DA V2.0
//!
//!     Area             Builder  Status   Date        Tag
//! 0   kz_square        ab       claimed  2026-10-22  KZ_SQUARE
//! 1   kz_abbey_gate    ****     merged   2026-10-01  KZ_ABBEY_GATE
//! 2   kz_bridge        cd       merged   2026-10-20  KZ_BRIDGE
//! ```
//!
//! `Area` and `Builder` are needed; `Status`, `Date` and `Tag` are read
//! where the table has them, and any other column (a team's `World`) is
//! kept as it is. Claim and Release change one row's line, or add one at
//! the end, and leave every other line as written: two builders changing
//! two rows the table has make two changes git merges by itself. Two who
//! each add a row add it at the same place, under the same number, which
//! git calls a conflict: both lines kept resolve it, as the table is read
//! by its `Area` column and not by its rows' numbers, and [`merge`] (`mg
//! merge-claims`, git's merge driver) merges the table by area itself.

use std::path::{Path, PathBuf};

use mg_core::ResRef;

use crate::project_file::Patterns;

/// Length of a leading `\r\n` or `\n` line ending in `s` (`0` if none).
fn line_ending_len(s: &str) -> usize {
    if s.starts_with("\r\n") {
        2
    } else if s.starts_with('\n') {
        1
    } else {
        0
    }
}

/// The columns a table Moonglow makes has.
pub const COLUMNS: [&str; 5] = ["Area", "Builder", "Status", "Date", "Tag"];

/// What an area another builder holds is to the builder who opens it
/// (`[claims] others`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Others {
    /// It can be edited: the area says whose it is, and saving a change to
    /// it asks first.
    #[default]
    Warn,
    /// No change to it is taken.
    ReadOnly,
}

/// What an area no one holds is (`[claims] unclaimed`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Unclaimed {
    /// Anyone's to edit, as without a table.
    #[default]
    Edit,
    /// It says so, and saving a change to it asks first.
    Warn,
}

/// The project's `[claims]`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ClaimRules {
    /// The table, from the project's root, as the file writes it (none:
    /// no claims are kept).
    pub file: Option<String>,
    pub others: Others,
    pub unclaimed: Unclaimed,
    /// Areas whose Tag and ResRef are kept, besides those the table says
    /// are merged.
    pub protected: Patterns,
}

impl ClaimRules {
    /// The table's path, for a project's root.
    pub fn path_in(&self, root: &Path) -> Option<PathBuf> {
        self.file.as_deref().map(|f| root.join(f))
    }
}

/// One area's row.
#[derive(Debug, Clone, PartialEq)]
pub struct Claim {
    pub area: ResRef,
    /// The builder's code that holds it (lower case), if one does.
    pub builder: Option<String>,
    /// As written (`claimed`, `free`, `merged`), lower case.
    pub status: Option<String>,
    pub date: Option<String>,
    /// The Tag it was merged with.
    pub tag: Option<String>,
    /// Its row in the table.
    pub row: usize,
    /// Every cell of its row, by [`Claims::columns`] (`****` and an
    /// empty cell `None`): a team's own columns too.
    pub cells: Vec<Option<String>>,
}

impl Claim {
    /// Whether the area is in the game (`merged`): its Tag and ResRef keep
    /// players' positions and first visits.
    pub fn merged(&self) -> bool {
        self.status.as_deref() == Some("merged")
    }

    /// Who holds it and since when, in a few words: `cd since 2026-10-20`.
    pub fn holder(&self) -> Option<String> {
        let code = self.builder.as_deref()?;
        Some(match &self.date {
            Some(d) => format!("{code} since {d}"),
            None => code.to_string(),
        })
    }
}

/// The table as read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Claims {
    /// The table's column names, in its order, as written.
    pub columns: Vec<String>,
    pub rows: Vec<Claim>,
}

impl Claims {
    /// The row of an area (the first, should it have two).
    pub fn of(&self, area: ResRef) -> Option<&Claim> {
        self.rows.iter().find(|c| c.area == area)
    }

    /// The areas a builder's code holds (in the table's order).
    pub fn held_by(&self, code: &str) -> Vec<ResRef> {
        let code = code.to_ascii_lowercase();
        self.rows.iter().filter(|c| c.builder.as_deref() == Some(&code)).map(|c| c.area).collect()
    }

    /// What to tell a builder choosing `code`, if it holds claims: two
    /// builders with one code share their claims, and their new ResRefs'
    /// names (`file`: the table, as the project names it).
    pub fn code_taken(&self, code: &str, file: &str) -> Option<String> {
        let held = self.held_by(code);
        let first = held.first()?;
        let more = match held.len() {
            1 => String::new(),
            2 => format!(" and {}", held[1]),
            n => format!(" and {} others", n - 1),
        };
        Some(format!(
            "{code} holds claims in {file} ({first}{more}): if that is another builder's code, \
             choose your own, or the two of you share those areas and the names of new resources"
        ))
    }

    /// Reads a table's text: what it doesn't understand is a warning
    /// (`claims.2da:5: …`); a text that is no 2DA, or lacks `Area` or
    /// `Builder`, an error.
    pub fn parse(name: &str, text: &str, warnings: &mut Vec<String>) -> Result<Claims, String> {
        let table = Table::read(text).map_err(|e| format!("{name}: {e}"))?;
        for (i, c) in table.names.iter().enumerate() {
            if !c.is_empty() && table.names[..i].iter().any(|n| n.eq_ignore_ascii_case(c)) {
                warnings.push(format!(
                    "{name}: two columns are named {c}: the first is read, this one is not"
                ));
            }
        }
        let mut rows = Vec::new();
        for (row, cells) in table.rows.iter().enumerate() {
            let line = table.data_line(row).map_or(0, |l| l + 1);
            let at = |c: Option<usize>| c.and_then(|c| cells.get(c).cloned().flatten());
            let Some(area) = at(Some(table.area)) else {
                // (A row of nothing: one left blank, or released by hand.)
                if cells.iter().any(Option::is_some) {
                    warnings.push(format!("{name}:{line}: a row without an Area"));
                }
                continue;
            };
            let area = match ResRef::from_str(&area) {
                Ok(r) => r,
                Err(e) => {
                    warnings.push(format!("{name}:{line}: {e}"));
                    continue;
                }
            };
            let builder = at(Some(table.builder)).map(|b| b.to_ascii_lowercase());
            let status = at(table.status).map(|s| s.to_ascii_lowercase());
            if let Some(s) = &status
                && !["claimed", "free", "merged"].contains(&s.as_str())
            {
                warnings.push(format!(
                    "{name}:{line}: Status \"{s}\" is none of claimed, free and merged (taken as \
                     not merged)"
                ));
            }
            if rows.iter().any(|c: &Claim| c.area == area) {
                warnings.push(format!("{name}:{line}: {area} has a row above: that one is read"));
            }
            rows.push(Claim {
                area,
                builder,
                status,
                date: at(table.date),
                tag: at(table.tag),
                row,
                cells: cells.clone(),
            });
        }
        Ok(Claims { columns: table.names.clone(), rows })
    }
}

/// Whose an area is, to the builder with `code`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Standing<'a> {
    /// The builder's own.
    Mine(&'a Claim),
    /// Another builder's.
    Others(&'a Claim),
    /// No one's (its row, where it has one).
    Free(Option<&'a Claim>),
}

impl<'a> Standing<'a> {
    pub fn of(claims: &'a Claims, area: ResRef, code: Option<&str>) -> Standing<'a> {
        match claims.of(area) {
            Some(c) => match c.builder.as_deref() {
                Some(b) if code.is_some_and(|mine| b.eq_ignore_ascii_case(mine)) => {
                    Standing::Mine(c)
                }
                Some(_) => Standing::Others(c),
                None => Standing::Free(Some(c)),
            },
            None => Standing::Free(None),
        }
    }

    pub fn claim(self) -> Option<&'a Claim> {
        match self {
            Standing::Mine(c) | Standing::Others(c) => Some(c),
            Standing::Free(c) => c,
        }
    }
}

/// Whose an area is, to a builder, without its row
/// ([`Standing`]'s kinds).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Whose {
    Mine,
    Others,
    Free,
}

impl Whose {
    /// As `mg claims` writes it: `yours`, `another's`, `free`.
    pub fn words(self) -> &'static str {
        match self {
            Whose::Mine => "yours",
            Whose::Others => "another's",
            Whose::Free => "free",
        }
    }
}

/// One area of the claims table and the module, listed
/// ([`crate::project_file::ProjectFile::claims_listing`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Listed {
    pub area: ResRef,
    pub whose: Whose,
    /// Its row, where it has one.
    pub claim: Option<Claim>,
    /// Its Tag and ResRef are kept (merged, or `[claims] protected`).
    pub protected: bool,
    /// The module has it (true where the module's areas weren't read).
    pub in_module: bool,
}

/// What a builder may do with an area.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Access {
    /// Edit it, as without a table.
    Edit,
    /// Edit it, warned first (before a save): why.
    Warn(String),
    /// Look at it only: why.
    ReadOnly(String),
}

/// What a change to an area's claim is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change<'a> {
    /// The builder `code` takes it.
    Claim(&'a str),
    /// The builder `code` lets it go.
    Release(&'a str),
    /// The builder `from` hands it to the builder `to`.
    Hand { from: &'a str, to: &'a str },
}

/// A table's text with an area claimed or released (`date` the day,
/// `YYYY-MM-DD`), every other line kept as written; a table made where
/// there is none (`text` empty). `force` takes another builder's claim
/// (or releases it, or hands it on): without it, that is refused, saying
/// whose it is.
pub fn change(
    text: &str,
    area: ResRef,
    change: Change,
    date: &str,
    force: bool,
) -> Result<String, String> {
    let made;
    let text = if text.trim().is_empty() {
        made = new_table();
        made.as_str()
    } else {
        text
    };
    let table = Table::read(text)?;
    let mut warnings = Vec::new();
    let claims = Claims::parse("", text, &mut warnings)?;
    let row = claims.of(area);
    let holder = row.and_then(|c| c.builder.as_deref());
    let merged = row.is_some_and(Claim::merged);
    let (builder, status) = match change {
        Change::Claim(code) => {
            let code = code.to_ascii_lowercase();
            if let Some(other) = holder.filter(|h| *h != code && !force) {
                return Err(format!(
                    "{area} is claimed by {other}{}: they release it first",
                    row.and_then(|c| c.date.as_deref())
                        .map_or(String::new(), |d| format!(" (since {d})"))
                ));
            }
            (Some(code), if merged { "merged" } else { "claimed" })
        }
        Change::Release(code) => {
            let code = code.to_ascii_lowercase();
            match holder {
                None => return Err(format!("{area} is not claimed")),
                Some(h) if h != code && !force => {
                    return Err(format!("{area} is claimed by {h}, not by {code}"));
                }
                _ => {}
            }
            (None, if merged { "merged" } else { "free" })
        }
        Change::Hand { from, to } => {
            let from = from.to_ascii_lowercase();
            let to = to.to_ascii_lowercase();
            match holder {
                None if !force => return Err(format!("{area} is not claimed")),
                Some(h) if h != from && !force => {
                    return Err(format!("{area} is claimed by {h}, not by {from}"));
                }
                _ => {}
            }
            (Some(to), if merged { "merged" } else { "claimed" })
        }
    };
    let mut set: Vec<(usize, Option<String>)> = vec![(table.builder, builder)];
    set.extend(table.status.map(|c| (c, Some(status.to_string()))));
    set.extend(table.date.map(|c| (c, Some(date.to_string()))));
    match row {
        Some(c) => table.with_row(c.row, &set),
        None => {
            set.push((table.area, Some(area.to_string().to_ascii_lowercase())));
            table.with_new_row(&set)
        }
    }
}

/// Claims or releases an area in the table at `path` (made, with its
/// folder, where there is none), today: [`change`] on the file.
pub fn write_change(path: &Path, area: ResRef, how: Change, force: bool) -> Result<(), String> {
    rewrite(path, |text| change(text, area, how, &mg_core::time::today(), force))
}

/// A table's text with one cell of an area's row set: column `column`
/// (its name, any case; of two so named, the first) to `value`, or to
/// `****` with `None`. Only that row's line is laid out again; every
/// other line is kept as written. Refused, saying why: a table that
/// can't be read (a merge conflict left in it among them), an area with
/// no row (no row is made), a column the table does not have, the Area
/// column, and a value of more than one line.
pub fn set_cell(
    text: &str,
    area: ResRef,
    column: &str,
    value: Option<&str>,
) -> Result<String, String> {
    let table = Table::read(text)?;
    let Some(c) = table.names.iter().position(|n| n.eq_ignore_ascii_case(column.trim())) else {
        return Err(format!("the table has no column {column:?}"));
    };
    if c == table.area {
        return Err("the Area column names the row: it is not set".into());
    }
    if value.is_some_and(|v| v.chars().any(char::is_control)) {
        return Err("a 2DA cell holds one line, with no tabs or control characters".into());
    }
    let wanted = area.to_string();
    let row = table.rows.iter().position(|cells| {
        cells
            .get(table.area)
            .and_then(Option::as_deref)
            .is_some_and(|a| a.eq_ignore_ascii_case(&wanted))
    });
    let Some(row) = row else {
        return Err(format!("{area} has no row in the table"));
    };
    table.with_row(row, &[(c, value.map(str::to_string))])
}

/// Sets one cell of an area's row in the table at `path`: [`set_cell`]
/// on the file, written whole, in its own encoding, as a claim is.
pub fn write_cell(
    path: &Path,
    area: ResRef,
    column: &str,
    value: Option<&str>,
) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("{}: there is no claims table", path.display()));
    }
    rewrite(path, |text| set_cell(text, area, column, value))
}

/// A claims table's text: UTF-8 where it is that, else Windows-1252 (a
/// table saved by a Windows editor: "José" read as UTF-8 was written back
/// as "Jos\u{fffd}" for good).
pub fn decode(bytes: &[u8]) -> (std::borrow::Cow<'_, str>, bool) {
    match std::str::from_utf8(bytes) {
        Ok(text) => (text.into(), true),
        Err(_) => (mg_core::Codepage::WINDOWS_1252.decode(bytes), false),
    }
}

/// The table at `path` (none: empty) made over by `f`, in its own
/// encoding, written whole through a temporary file: the team's table is
/// never left cut short.
fn rewrite(path: &Path, f: impl FnOnce(&str) -> Result<String, String>) -> Result<(), String> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let (text, utf8) = decode(&bytes);
    let out = f(&text)?;
    let out =
        if utf8 { out.into_bytes() } else { mg_core::Codepage::WINDOWS_1252.encode_lossy(&out) };
    crate::write_replacing(path, &out).map_err(|e| format!("{}: {e}", path.display()))
}

/// Which side a conflict of [`merge`] takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Ours,
    Theirs,
}

/// An area both sides changed, each its own way: its row's cells as each
/// has it (`None`: no row), laid out as text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflict {
    pub area: String,
    pub base: Option<String>,
    pub ours: Option<String>,
    pub theirs: Option<String>,
}

/// What [`merge`] made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Merge {
    /// Ours with what theirs changed (and, of a conflict, the side
    /// preferred).
    pub text: String,
    pub conflicts: Vec<Conflict>,
}

/// Two claims tables made from `base` merged, row by row by their Area
/// (git's merge driver: `mg merge-claims`). What one side changed of an
/// area's row (claimed, released, handed on, merged, taken out) is taken;
/// both sides' new areas are kept, theirs added after ours, numbered on;
/// an area both changed, each its own way, or both added differently, is
/// a conflict, which `prefer` settles. Ours's lines are kept as written
/// where theirs changed nothing of them, theirs's laid out under ours's
/// columns. The three tables are to have the same columns. (Two builders
/// each adding a claim add a line under the same number at the same
/// place, which git's own merge can't settle.)
pub fn merge(base: &str, ours: &str, theirs: &str, prefer: Side) -> Result<Merge, String> {
    let empty = new_table();
    let base_made = base.trim().is_empty();
    let base = if base_made { empty.as_str() } else { base };
    let (b, o, t) = (Table::read(base)?, Table::read(ours)?, Table::read(theirs)?);
    let same = |x: &Table<'_>| {
        x.names.len() == o.names.len()
            && x.names.iter().zip(&o.names).all(|(a, b)| a.eq_ignore_ascii_case(b))
    };
    // (A base made up, for a table both sides added, has the usual
    // columns: taken as theirs's.)
    if !same(&t) || (!base_made && !same(&b)) {
        return Err("the tables' columns differ: merge them by hand".into());
    }
    let (bs, os, ts) = (b.by_area(), o.by_area(), t.by_area());
    let bm: std::collections::HashMap<&str, &Vec<Option<String>>> =
        bs.iter().map(|(a, c)| (a.as_str(), *c)).collect();
    let om: std::collections::HashMap<&str, &Vec<Option<String>>> =
        os.iter().map(|(a, c)| (a.as_str(), *c)).collect();
    let tm: std::collections::HashMap<&str, &Vec<Option<String>>> =
        ts.iter().map(|(a, c)| (a.as_str(), *c)).collect();
    let shown = |table: &Table<'_>, cells: Option<&Vec<Option<String>>>| {
        cells.and_then(|c| table.line_of("", c).ok()).map(|l| l.trim().to_string())
    };
    // What theirs did to each area, in theirs's order, then the areas it
    // took out.
    let ts_areas: std::collections::HashSet<&str> = ts.iter().map(|(a, _)| a.as_str()).collect();
    let mut areas: Vec<String> = ts.iter().map(|(a, _)| a.clone()).collect();
    areas.extend(bs.iter().filter(|(a, _)| !ts_areas.contains(a.as_str())).map(|(a, _)| a.clone()));
    let mut text = ours.to_string();
    let mut conflicts = Vec::new();
    for area in areas {
        let k = area.as_str();
        let bc = if base_made { None } else { bm.get(k).copied() };
        let oc = om.get(k).copied();
        let tc = tm.get(k).copied();
        if tc == bc || oc == tc {
            continue;
        }
        if oc != bc {
            conflicts.push(Conflict {
                area: area.clone(),
                base: shown(&b, bc),
                ours: shown(&o, oc),
                theirs: shown(&t, tc),
            });
            if prefer == Side::Ours {
                continue;
            }
        }
        let now = Table::read(&text)?;
        let row = now.rows.iter().position(|c| {
            c.get(now.area).cloned().flatten().is_some_and(|a| a.eq_ignore_ascii_case(&area))
        });
        let all = |cells: &[Option<String>]| -> Vec<(usize, Option<String>)> {
            cells.iter().cloned().enumerate().collect()
        };
        text = match (row, tc) {
            (Some(r), Some(cells)) => now.with_row(r, &all(cells))?,
            (None, Some(cells)) => now.with_new_row(&all(cells))?,
            (Some(r), None) => now.without_row(r)?,
            (None, None) => continue,
        };
    }
    Ok(Merge { text, conflicts })
}

/// A table's text with an area marked merged (in the game from now on),
/// with the Tag it was merged with, its holder kept (a row added where it
/// has none), every other line kept as written.
pub fn merged(text: &str, area: ResRef, tag: &str, date: &str) -> Result<String, String> {
    let made;
    let text = if text.trim().is_empty() {
        made = new_table();
        made.as_str()
    } else {
        text
    };
    let table = Table::read(text)?;
    let mut warnings = Vec::new();
    let claims = Claims::parse("", text, &mut warnings)?;
    let Some(status) = table.status else { return Err("the table has no Status column".into()) };
    let mut set = vec![(status, Some("merged".to_string()))];
    set.extend(table.tag.map(|c| (c, Some(tag.to_string()))));
    set.extend(table.date.map(|c| (c, Some(date.to_string()))));
    match claims.of(area) {
        Some(c) => table.with_row(c.row, &set),
        None => {
            set.push((table.area, Some(area.to_string().to_ascii_lowercase())));
            table.with_new_row(&set)
        }
    }
}

/// [`merged`] on the table at `path`, today.
pub fn write_merged(path: &Path, area: ResRef, tag: &str) -> Result<(), String> {
    rewrite(path, |text| merged(text, area, tag, &mg_core::time::today()))
}

/// The text of a table with no rows yet.
fn new_table() -> String {
    // (Room for a 16-character ResRef, a code of 8, a status, a date.)
    let mut header = String::new();
    for (name, at) in COLUMNS.iter().zip([4, 21, 30, 39, 51]) {
        while header.len() < at {
            header.push(' ');
        }
        header.push_str(name);
    }
    format!("2DA V2.0\n\n{header}\n")
}

/// A 2DA's text, read as the game reads it, with where each row's line is.
struct Table<'t> {
    text: &'t str,
    /// Each line's start and end (without its line ending).
    lines: Vec<(usize, usize)>,
    /// The header's line, and where each column's name begins in it.
    header: usize,
    starts: Vec<usize>,
    /// The columns' names.
    names: Vec<String>,
    /// The first row's line.
    first: usize,
    rows: Vec<Vec<Option<String>>>,
    area: usize,
    builder: usize,
    status: Option<usize>,
    date: Option<usize>,
    tag: Option<usize>,
    newline: &'static str,
}

/// Whether a line is one that git writes into a file it could not merge
/// (`<<<<<<< ours`, `|||||||`, `=======`, `>>>>>>> theirs`).
fn conflict_marker(line: &str) -> bool {
    let line = line.trim_end();
    line == "======="
        || ["<<<<<<<", "|||||||", ">>>>>>>"].iter().any(|m| {
            line.strip_prefix(m).is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
        })
}

/// A 2DA line's cells, as the game splits it, with where each begins.
fn cells_of(line: &str) -> Vec<(usize, Option<String>)> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let (mut quoted, mut in_cell, mut began) = (false, false, 0);
    for (i, c) in line.char_indices() {
        match c {
            '"' => {
                if !in_cell {
                    began = i;
                }
                quoted = !quoted;
                in_cell = true;
            }
            ' ' | '\t' if !quoted => {
                if in_cell {
                    let v = std::mem::take(&mut cur);
                    out.push((began, (!v.is_empty() && v != "****").then_some(v)));
                    in_cell = false;
                }
            }
            _ => {
                if !in_cell {
                    began = i;
                }
                cur.push(c);
                in_cell = true;
            }
        }
    }
    if in_cell {
        out.push((began, (!cur.is_empty() && cur != "****").then_some(cur)));
    }
    out
}

impl<'t> Table<'t> {
    fn read(text: &'t str) -> Result<Table<'t>, String> {
        let mut lines = Vec::new();
        let mut at = 0;
        for piece in text.split_inclusive('\n') {
            let body = piece.trim_end_matches(['\n', '\r']);
            lines.push((at, at + body.len()));
            at += piece.len();
        }
        let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
        let line = |i: usize| -> &str { lines.get(i).map_or("", |&(a, b)| &text[a..b]) };
        // (A merge left unresolved: its two sides' rows are no table.)
        if let Some(at) = (0..lines.len()).find(|&i| conflict_marker(line(i))) {
            return Err(format!(
                "it has a merge conflict (line {}): resolve it, then the table is read",
                at + 1
            ));
        }
        if line(0).trim() != "2DA V2.0" {
            return Err("not a 2DA (its first line is not 2DA V2.0)".into());
        }
        let mut i = 1;
        while i < lines.len() && line(i).trim().is_empty() {
            i += 1;
        }
        if line(i).trim().starts_with("DEFAULT:") {
            i += 1;
            while i < lines.len() && line(i).trim().is_empty() {
                i += 1;
            }
        }
        if i >= lines.len() {
            return Err("no column names".into());
        }
        let header = i;
        let names = cells_of(line(header));
        let starts: Vec<usize> = names.iter().map(|(s, _)| *s).collect();
        let names: Vec<String> = names.into_iter().map(|(_, n)| n.unwrap_or_default()).collect();
        let column = |n: &str| names.iter().position(|c| c.eq_ignore_ascii_case(n));
        let (Some(area), Some(builder)) = (column("Area"), column("Builder")) else {
            return Err("its columns are to have Area and Builder".into());
        };
        let (status, date, tag) = (column("Status"), column("Date"), column("Tag"));
        let mut first = header + 1;
        while first < lines.len() && line(first).trim().is_empty() {
            first += 1;
        }
        let mut rows: Vec<Vec<Option<String>>> = (first..lines.len())
            .map(|l| {
                let mut cells: Vec<Option<String>> =
                    cells_of(line(l)).into_iter().skip(1).map(|(_, v)| v).collect();
                cells.resize(names.len(), None);
                cells
            })
            .collect();
        while rows.last().is_some_and(|r| r.iter().all(Option::is_none)) {
            rows.pop();
        }
        Ok(Table {
            text,
            header,
            starts,
            names,
            first,
            rows,
            area,
            builder,
            status,
            date,
            tag,
            newline,
            lines,
        })
    }

    /// The line (from 0) a row is on.
    fn data_line(&self, row: usize) -> Option<usize> {
        let l = self.first + row;
        (l < self.lines.len()).then_some(l)
    }

    /// A row's line, its label and cells laid out under the column names.
    fn line_of(&self, label: &str, cells: &[Option<String>]) -> Result<String, String> {
        let mut out = String::from(label);
        for (i, c) in cells.iter().enumerate() {
            let cell = match c {
                None => "****".to_string(),
                Some(v) if v.contains('"') => {
                    return Err(format!("{v}: a 2DA cell can't hold a double quote"));
                }
                Some(v) if v.is_empty() || v.contains([' ', '\t']) => format!("\"{v}\""),
                Some(v) => v.clone(),
            };
            // (Under its name, where the line has come no further.)
            let start = self.starts.get(i).copied().unwrap_or(0);
            let header_line = &self.text[self.lines[self.header].0..self.lines[self.header].1];
            let column = header_line[..start.min(header_line.len())].chars().count();
            let mut width = out.chars().count();
            if width < column {
                out.extend(std::iter::repeat_n(' ', column - width));
                width = column;
            }
            if width > 0 && !out.ends_with([' ', '\t']) {
                out.push(' ');
            }
            out.push_str(&cell);
        }
        Ok(out)
    }

    /// The text with row `row`'s cells `set`, its line laid out again.
    fn with_row(&self, row: usize, set: &[(usize, Option<String>)]) -> Result<String, String> {
        let mut cells = self.rows.get(row).cloned().ok_or("no such row")?;
        for (c, v) in set {
            if let Some(cell) = cells.get_mut(*c) {
                *cell = v.clone();
            }
        }
        let l = self.data_line(row).ok_or("no such row")?;
        let (a, b) = self.lines[l];
        let label = cells_of(&self.text[a..b])
            .first()
            .and_then(|(_, v)| v.clone())
            .unwrap_or_else(|| row.to_string());
        let line = self.line_of(&label, &cells)?;
        Ok(format!("{}{line}{}", &self.text[..a], &self.text[b..]))
    }

    /// The text without row `row`'s line.
    fn without_row(&self, row: usize) -> Result<String, String> {
        let l = self.data_line(row).ok_or("no such row")?;
        let (a, b) = self.lines[l];
        let ending = line_ending_len(&self.text[b..]);
        Ok(format!("{}{}", &self.text[..a], &self.text[b + ending..]))
    }

    /// Each row with an Area, by its Area (lower case): the first of an
    /// area's rows, as [`Claims::parse`] reads it.
    fn by_area(&self) -> Vec<(String, &Vec<Option<String>>)> {
        let mut seen = std::collections::HashSet::new();
        let mut out: Vec<(String, &Vec<Option<String>>)> = Vec::new();
        for cells in &self.rows {
            let Some(Some(area)) = cells.get(self.area) else { continue };
            let area = area.to_ascii_lowercase();
            if seen.insert(area.clone()) {
                out.push((area, cells));
            }
        }
        out
    }

    /// The text with a row added after the last (its cells `set`, the rest
    /// empty).
    fn with_new_row(&self, set: &[(usize, Option<String>)]) -> Result<String, String> {
        let mut cells = vec![None; self.starts.len()];
        for (c, v) in set {
            if let Some(cell) = cells.get_mut(*c) {
                *cell = v.clone();
            }
        }
        let n = self.rows.len();
        let line = self.line_of(&n.to_string(), &cells)?;
        // After the last row (or the column names), before blank lines.
        let after = match n {
            0 => self.header,
            n => self.data_line(n - 1).unwrap_or(self.header),
        };
        let end = self.lines[after].1;
        let ending = line_ending_len(&self.text[end..]);
        let (head, tail) = self.text.split_at(end + ending);
        let lead = if ending == 0 { self.newline } else { "" };
        Ok(format!("{head}{lead}{line}{}{tail}", self.newline))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = "2DA V2.0\n\n    Area             Builder  Status   Date        Tag            World\n\
                         0   kz_square        ab       claimed  2026-10-22  KZ_SQUARE      1\n\
                         1   kz_abbey_gate    ****     merged   2026-10-01  KZ_ABBEY_GATE  1\n\
                         2   kz_bridge        cd       merged   2026-10-20  KZ_BRIDGE      ****\n";

    fn r(s: &str) -> ResRef {
        ResRef::from_str(s).unwrap()
    }

    fn read(text: &str) -> (Claims, Vec<String>) {
        let mut w = Vec::new();
        (Claims::parse("claims.2da", text, &mut w).unwrap(), w)
    }

    #[test]
    fn the_table_reads_as_the_game_reads_it() {
        let (c, w) = read(TABLE);
        assert_eq!(w, Vec::<String>::new());
        assert_eq!(c.rows.len(), 3);
        let square = c.of(r("KZ_SQUARE")).unwrap();
        assert_eq!(square.builder.as_deref(), Some("ab"));
        assert!(!square.merged());
        assert_eq!(square.holder().as_deref(), Some("ab since 2026-10-22"));
        let gate = c.of(r("kz_abbey_gate")).unwrap();
        assert!(gate.merged() && gate.builder.is_none());
        assert_eq!(gate.tag.as_deref(), Some("KZ_ABBEY_GATE"));
        // The game's own reading agrees, cell for cell.
        let game = mg_2da::TwoDa::parse(TABLE.as_bytes(), mg_core::Codepage::WINDOWS_1252).unwrap();
        for claim in &c.rows {
            assert_eq!(
                game.get(claim.row, "Area").map(str::to_ascii_lowercase),
                Some(claim.area.to_string().to_ascii_lowercase())
            );
            assert_eq!(game.get(claim.row, "Builder").map(String::from), claim.builder);
            assert_eq!(game.get(claim.row, "Tag").map(String::from), claim.tag);
        }
        // Every column, the team's World too, and each cell in it.
        assert_eq!(c.columns, ["Area", "Builder", "Status", "Date", "Tag", "World"]);
        for claim in &c.rows {
            for (i, column) in c.columns.iter().enumerate() {
                assert_eq!(game.get(claim.row, column).map(String::from), claim.cells[i]);
            }
        }
        assert_eq!(c.rows[2].cells[5], None, "****");
    }

    /// A table saved by a Windows editor (Windows-1252, a builder named
    /// José) keeps its bytes where a claim is written into it, and no
    /// temporary file is left beside it.
    #[test]
    fn a_windows_table_keeps_its_letters() {
        let dir = mg_testkit::scratch_dir("mg-claims-1252");
        let path = dir.join("claims.2da");
        let text = TABLE.replace("cd       merged", "José     merged");
        let bytes = mg_core::Codepage::WINDOWS_1252.encode_lossy(&text);
        assert!(std::str::from_utf8(&bytes).is_err());
        std::fs::write(&path, &bytes).unwrap();
        write_change(&path, r("kz_new"), Change::Claim("ab"), false).unwrap();
        let after = std::fs::read(&path).unwrap();
        assert!(after.windows(4).any(|w| w == b"Jos\xe9"), "{}", String::from_utf8_lossy(&after));
        assert!(String::from_utf8_lossy(&after).contains("kz_new"));
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    }

    #[test]
    fn whose_an_area_is() {
        let (c, _) = read(TABLE);
        assert!(matches!(Standing::of(&c, r("kz_square"), Some("ab")), Standing::Mine(_)));
        assert!(matches!(Standing::of(&c, r("kz_square"), Some("cd")), Standing::Others(_)));
        assert!(matches!(Standing::of(&c, r("kz_square"), None), Standing::Others(_)));
        assert!(matches!(
            Standing::of(&c, r("kz_abbey_gate"), Some("ab")),
            Standing::Free(Some(_))
        ));
        assert!(matches!(Standing::of(&c, r("elsewhere"), Some("ab")), Standing::Free(None)));
    }

    /// A code that holds claims is said to the builder choosing it.
    #[test]
    fn a_code_that_holds_claims_is_said() {
        let (c, _) = read(TABLE);
        assert_eq!(c.held_by("CD"), [r("kz_bridge")]);
        assert!(c.held_by("ef").is_empty());
        assert_eq!(c.code_taken("ef", "claims.2da"), None);
        assert_eq!(
            c.code_taken("cd", "builders/claims.2da").unwrap(),
            "cd holds claims in builders/claims.2da (kz_bridge): if that is another builder's \
             code, choose your own, or the two of you share those areas and the names of new \
             resources"
        );
        let more = change(TABLE, r("kz_mill"), Change::Claim("cd"), "x", false).unwrap();
        let (c, _) = read(&more);
        assert!(
            c.code_taken("cd", "t")
                .unwrap()
                .starts_with("cd holds claims in t (kz_bridge and kz_mill)")
        );
    }

    /// A claim handed on: the holder's alone, unless forced, its line
    /// changed alone.
    #[test]
    fn a_claim_is_handed_on_by_its_holder() {
        let hand = |from, to, force| {
            change(TABLE, r("kz_square"), Change::Hand { from, to }, "2026-10-29", force)
        };
        let out = hand("ab", "ef", false).unwrap();
        let (c, _) = read(&out);
        assert_eq!(c.of(r("kz_square")).unwrap().builder.as_deref(), Some("ef"));
        assert_eq!(c.of(r("kz_square")).unwrap().date.as_deref(), Some("2026-10-29"));
        assert_eq!(out.lines().filter(|l| !TABLE.contains(l)).count(), 1, "{out}");
        assert_eq!(hand("cd", "ef", false).unwrap_err(), "kz_square is claimed by ab, not by cd");
        assert!(hand("cd", "ef", true).is_ok(), "forced");
        let free =
            change(TABLE, r("kz_abbey_gate"), Change::Hand { from: "ab", to: "ef" }, "x", false);
        assert_eq!(free.unwrap_err(), "kz_abbey_gate is not claimed");
        // A merged area stays merged.
        let out = change(TABLE, r("kz_bridge"), Change::Hand { from: "cd", to: "ab" }, "x", false);
        let (c, _) = read(&out.unwrap());
        let row = c.of(r("kz_bridge")).unwrap();
        assert_eq!((row.builder.as_deref(), row.merged()), (Some("ab"), true));
    }

    #[test]
    fn a_claim_changes_its_row_s_line_only() {
        let out =
            change(TABLE, r("kz_abbey_gate"), Change::Claim("ef"), "2026-10-23", false).unwrap();
        let before: Vec<&str> = TABLE.lines().collect();
        let after: Vec<&str> = out.lines().collect();
        assert_eq!(before.len(), after.len());
        let differ: Vec<usize> = (0..before.len()).filter(|&i| before[i] != after[i]).collect();
        assert_eq!(differ, [4]);
        assert_eq!(
            after[4], "1   kz_abbey_gate    ef       merged   2026-10-23  KZ_ABBEY_GATE  1",
            "laid out under the column names, merged kept, World kept"
        );
        let (c, w) = read(&out);
        assert!(w.is_empty(), "{w:?}");
        assert_eq!(c.of(r("kz_abbey_gate")).unwrap().builder.as_deref(), Some("ef"));
        // Released: ****, merged kept; a new area's is free.
        let out =
            change(&out, r("kz_abbey_gate"), Change::Release("ef"), "2026-10-24", false).unwrap();
        assert_eq!(
            out.lines().nth(4).unwrap(),
            "1   kz_abbey_gate    ****     merged   2026-10-24  KZ_ABBEY_GATE  1"
        );
        let out =
            change(TABLE, r("kz_square"), Change::Release("ab"), "2026-10-24", false).unwrap();
        assert_eq!(
            out.lines().nth(3).unwrap(),
            "0   kz_square        ****     free     2026-10-24  KZ_SQUARE      1"
        );
    }

    #[test]
    fn a_new_area_is_a_row_at_the_end() {
        let out = change(TABLE, r("KZ_Mill"), Change::Claim("ab"), "2026-10-23", false).unwrap();
        assert_eq!(&out[..TABLE.len()], TABLE, "every line above kept");
        assert_eq!(
            &out[TABLE.len()..],
            "3   kz_mill          ab       claimed  2026-10-23  ****           ****\n"
        );
        // No table yet: one is made.
        let made = change("", r("kz_mill"), Change::Claim("ab"), "2026-10-23", false).unwrap();
        let (c, w) = read(&made);
        assert!(w.is_empty());
        assert_eq!(c.rows[0].area, r("kz_mill"));
        assert_eq!(c.rows[0].status.as_deref(), Some("claimed"));
        let game = mg_2da::TwoDa::parse(made.as_bytes(), mg_core::Codepage::WINDOWS_1252).unwrap();
        assert_eq!(game.columns(), COLUMNS);
        assert_eq!(game.get(0, "Builder"), Some("ab"));
        // A file without a last line ending, with CRLF, and blank lines
        // after the rows: the row goes after the last, in its endings.
        let crlf = "2DA V2.0\r\n\r\n Area Builder\r\n0 a ab\r\n\r\n";
        let out = change(crlf, r("b"), Change::Claim("cd"), "x", false).unwrap();
        assert_eq!(out, "2DA V2.0\r\n\r\n Area Builder\r\n0 a ab\r\n1 b   cd\r\n\r\n");
        let bare = "2DA V2.0\n\n Area Builder\n0 a ab";
        let out = change(bare, r("b"), Change::Claim("cd"), "x", false).unwrap();
        assert_eq!(out, "2DA V2.0\n\n Area Builder\n0 a ab\n1 b   cd\n");
    }

    #[test]
    fn another_s_claim_is_refused_unless_forced() {
        let e = change(TABLE, r("kz_bridge"), Change::Claim("ab"), "x", false).unwrap_err();
        assert_eq!(e, "kz_bridge is claimed by cd (since 2026-10-20): they release it first");
        let e = change(TABLE, r("kz_bridge"), Change::Release("ab"), "x", false).unwrap_err();
        assert_eq!(e, "kz_bridge is claimed by cd, not by ab");
        let e = change(TABLE, r("kz_abbey_gate"), Change::Release("ab"), "x", false).unwrap_err();
        assert_eq!(e, "kz_abbey_gate is not claimed");
        let out = change(TABLE, r("kz_bridge"), Change::Claim("ab"), "x", true).unwrap();
        assert_eq!(read(&out).0.of(r("kz_bridge")).unwrap().builder.as_deref(), Some("ab"));
        // Claimed again by the one who holds it: the date moves.
        let out = change(TABLE, r("kz_square"), Change::Claim("ab"), "2027-01-01", false).unwrap();
        assert_eq!(read(&out).0.of(r("kz_square")).unwrap().date.as_deref(), Some("2027-01-01"));
    }

    #[test]
    fn what_the_table_does_not_understand_is_said() {
        let (_, w) =
            read("2DA V2.0\n\n Area Builder Status\n0 a ab merged\n1 a cd done\n2 **** x\n");
        assert_eq!(
            w,
            [
                "claims.2da:5: Status \"done\" is none of claimed, free and merged (taken as not \
                 merged)",
                "claims.2da:5: a has a row above: that one is read",
                "claims.2da:6: a row without an Area",
            ]
        );
        let mut w = Vec::new();
        let e = Claims::parse("claims.2da", "2DA V2.0\n\n Area Who\n", &mut w).unwrap_err();
        assert_eq!(e, "claims.2da: its columns are to have Area and Builder");
        assert!(Claims::parse("claims.2da", "area builder\n", &mut w).is_err());
        // A quoted cell, and one too long for a ResRef.
        let (c, w) =
            read("2DA V2.0\n\n Area Builder Date\n0 a ab \"22 Oct\"\n1 much_too_long_a_name x\n");
        assert_eq!(c.rows[0].date.as_deref(), Some("22 Oct"));
        assert_eq!(w.len(), 1);
        assert!(w[0].starts_with("claims.2da:5: "), "{w:?}");
    }

    /// A table git could not merge (its conflict's markers left in) is
    /// refused, not read with a row `<<<<<<<`: for the claims read, the
    /// Claims Table, and a claim written into it.
    #[test]
    fn a_table_with_a_merge_conflict_is_refused() {
        let text = "2DA V2.0\n\n Area Builder\n<<<<<<< HEAD\n0 a ab\n=======\n0 a cd\n\
                    >>>>>>> theirs\n";
        let mut w = Vec::new();
        let e = Claims::parse("claims.2da", text, &mut w).unwrap_err();
        assert_eq!(
            e,
            "claims.2da: it has a merge conflict (line 4): resolve it, then the table is read"
        );
        let area = ResRef::from_str("a").unwrap();
        assert!(change(text, area, Change::Claim("ab"), "2026-12-03", false).is_err());
        assert!(merged(text, area, "A", "2026-12-03").is_err());
        // (A cell of seven `=`s among others is no marker.)
        let (c, _) = read("2DA V2.0\n\n Area Builder Note\n0 a ab =======\n");
        assert_eq!(c.rows[0].cells[2].as_deref(), Some("======="));
    }

    /// Two columns of one name (case aside): the first is read, and the
    /// table is said to have them.
    #[test]
    fn two_columns_of_one_name_are_said() {
        let (c, w) = read("2DA V2.0\n\n Area Builder area\n0 a ab b\n");
        assert_eq!(c.rows[0].area.to_string(), "a");
        assert_eq!(
            w,
            ["claims.2da: two columns are named area: the first is read, this one is not"]
        );
    }

    #[test]
    fn merged_keeps_the_holder_and_records_the_tag() {
        let out = merged(TABLE, r("kz_square"), "KZ_SQ", "2026-10-30").unwrap();
        assert_eq!(
            out.lines().nth(3).unwrap(),
            "0   kz_square        ab       merged   2026-10-30  KZ_SQ          1"
        );
        let out = merged(TABLE, r("kz_mill"), "KZ_MILL", "2026-10-30").unwrap();
        assert_eq!(
            out.lines().last().unwrap(),
            "3   kz_mill          ****     merged   2026-10-30  KZ_MILL        ****"
        );
        let e = merged("2DA V2.0\n\n Area Builder\n", r("a"), "A", "x").unwrap_err();
        assert_eq!(e, "the table has no Status column");
    }

    /// What each side changed, merged by area: two new claims (git's own
    /// merge calls them a conflict, both a line under number 3 at the
    /// end) are both kept, numbered on; one side's change to an area
    /// taken; ours's lines kept as written.
    #[test]
    fn two_new_claims_and_a_release_merge_by_area() {
        let claim = |text: &str, area: &str, how| change(text, r(area), how, "2026-11-06", false);
        let ours = claim(TABLE, "kz_inn", Change::Claim("ab")).unwrap();
        let theirs = claim(TABLE, "kz_mill", Change::Claim("cd")).unwrap();
        let theirs = claim(&theirs, "kz_square", Change::Release("ab")).unwrap();
        let m = merge(TABLE, &ours, &theirs, Side::Ours).unwrap();
        assert_eq!(m.conflicts, []);
        let (c, w) = read(&m.text);
        assert_eq!(w, Vec::<String>::new());
        assert_eq!(c.of(r("kz_inn")).unwrap().builder.as_deref(), Some("ab"));
        assert_eq!(c.of(r("kz_mill")).unwrap().builder.as_deref(), Some("cd"));
        assert_eq!(c.of(r("kz_square")).unwrap().holder(), None, "released by theirs");
        let lines: Vec<&str> = m.text.lines().collect();
        assert!(lines[6].starts_with("3   kz_inn"), "{}", m.text);
        assert!(lines[7].starts_with("4   kz_mill"), "{}", m.text);
        // Ours's lines as written but the one theirs changed.
        for (a, b) in TABLE.lines().zip(&lines).skip(4) {
            assert_eq!(a, *b);
        }
        // The other way round: the same areas, theirs's new one after ours's.
        let back = merge(TABLE, &theirs, &ours, Side::Ours).unwrap();
        let (c, _) = read(&back.text);
        assert_eq!(c.rows.len(), 5);
        assert!(back.text.lines().nth(7).unwrap().starts_with("4   kz_inn"), "{}", back.text);
    }

    /// An area both sides changed, each its own way (or both added it
    /// differently), is a conflict, which the side preferred settles; the
    /// same change on both is none.
    #[test]
    fn an_area_both_changed_is_a_conflict_unless_alike() {
        let claim = |text: &str, area: &str, how| change(text, r(area), how, "2026-11-06", true);
        let ours = claim(TABLE, "kz_square", Change::Hand { from: "ab", to: "ef" }).unwrap();
        let theirs = claim(TABLE, "kz_square", Change::Release("ab")).unwrap();
        let m = merge(TABLE, &ours, &theirs, Side::Ours).unwrap();
        assert_eq!(m.conflicts.len(), 1);
        assert_eq!(m.conflicts[0].area, "kz_square");
        assert!(m.conflicts[0].ours.as_deref().unwrap().contains("ef"), "{:?}", m.conflicts);
        assert_eq!(m.text, ours, "ours kept");
        let m = merge(TABLE, &ours, &theirs, Side::Theirs).unwrap();
        assert_eq!(m.text, theirs, "theirs taken");
        assert_eq!(merge(TABLE, &ours, &ours, Side::Ours).unwrap().conflicts, []);
        // Both added it, to two builders.
        let ours = claim(TABLE, "kz_inn", Change::Claim("ab")).unwrap();
        let theirs = claim(TABLE, "kz_inn", Change::Claim("cd")).unwrap();
        let m = merge(TABLE, &ours, &theirs, Side::Ours).unwrap();
        assert_eq!((m.conflicts.len(), m.conflicts[0].base.clone()), (1, None));
    }

    /// A row theirs took out goes, unless ours changed it; a table both
    /// sides added (no base) is their union; line endings are ours's; the
    /// tables' columns are to be the same.
    #[test]
    fn rows_taken_out_tables_added_and_columns_differing() {
        let gone = TABLE.replace(
            "2   kz_bridge        cd       merged   2026-10-20  KZ_BRIDGE      ****\n",
            "",
        );
        let m = merge(TABLE, TABLE, &gone, Side::Ours).unwrap();
        assert_eq!(m.text, gone);
        let ours = change(TABLE, r("kz_bridge"), Change::Claim("ab"), "2026-11-06", true).unwrap();
        assert_eq!(merge(TABLE, &ours, &gone, Side::Ours).unwrap().conflicts.len(), 1);
        // Added by both.
        let ours = change("", r("kz_inn"), Change::Claim("ab"), "2026-11-06", false).unwrap();
        let theirs = change("", r("kz_mill"), Change::Claim("cd"), "2026-11-06", false).unwrap();
        let m = merge("", &ours, &theirs, Side::Ours).unwrap();
        let (c, _) = read(&m.text);
        assert_eq!(
            c.rows.iter().map(|c| c.area.to_string()).collect::<Vec<_>>(),
            ["kz_inn", "kz_mill"]
        );
        // CRLF kept.
        let crlf = |t: &str| t.replace('\n', "\r\n");
        let ours =
            change(&crlf(TABLE), r("kz_inn"), Change::Claim("ab"), "2026-11-06", false).unwrap();
        let theirs =
            change(&crlf(TABLE), r("kz_mill"), Change::Claim("cd"), "2026-11-06", false).unwrap();
        let m = merge(&crlf(TABLE), &ours, &theirs, Side::Ours).unwrap();
        assert!(!m.text.replace("\r\n", "").contains('\n'), "{:?}", m.text);
        assert!(m.text.contains("kz_mill"));
        // Columns differing.
        let fewer = TABLE.replace("Tag            World", "Tag");
        assert!(merge(TABLE, TABLE, &fewer, Side::Ours).unwrap_err().contains("columns differ"));
    }

    #[test]
    fn every_cut_of_a_table_reads_without_a_panic() {
        for end in (0..=TABLE.len()).filter(|&i| TABLE.is_char_boundary(i)) {
            let text = &TABLE[..end];
            let mut w = Vec::new();
            let _ = Claims::parse("claims.2da", text, &mut w);
            let _ = change(text, r("kz_mill"), Change::Claim("ab"), "x", false);
            let _ = change(text, r("kz_square"), Change::Release("ab"), "x", true);
            let _ = merged(text, r("kz_square"), "T", "x");
        }
        let mut w = Vec::new();
        let _ = Claims::parse("claims.2da", "2DA V2.0\n\"\n\"\"\"", &mut w);
    }

    #[test]
    fn uppercase_builder_codes_match_and_store_lowercased() {
        let claimed =
            change(TABLE, r("kz_mill"), Change::Claim("XY"), "2026-11-23", false).unwrap();
        let (c, _) = read(&claimed);
        assert!(matches!(Standing::of(&c, r("kz_mill"), Some("XY")), Standing::Mine(_)));
        assert_eq!(c.of(r("kz_mill")).unwrap().builder.as_deref(), Some("xy"));

        // Re-claiming, handing off, and releasing with uppercase codes all succeed.
        let again =
            change(&claimed, r("kz_mill"), Change::Claim("XY"), "2026-11-23", false).unwrap();
        let handed = change(
            &again,
            r("kz_mill"),
            Change::Hand { from: "XY", to: "CD" },
            "2026-11-23",
            false,
        )
        .unwrap();
        let (c2, _) = read(&handed);
        assert_eq!(c2.of(r("kz_mill")).unwrap().builder.as_deref(), Some("cd"));
        let released =
            change(&handed, r("kz_mill"), Change::Release("CD"), "2026-11-23", false).unwrap();
        let (c3, _) = read(&released);
        assert_eq!(c3.of(r("kz_mill")).unwrap().builder, None);
    }

    /// One cell of an area's row: written in place of the old value, the
    /// line laid out under the column names, every other line as it
    /// was; nil writes `****`; a value with a space is quoted. Refused: no
    /// row, no such column, the Area column, a merge conflict.
    #[test]
    fn set_cell_writes_one_cell_of_a_row() {
        let text = "2DA V2.0\n\n   Area      Builder Status  World\n0  area_a    ab      claimed ****\n1  area_b    ****    free    0\n";
        let a: ResRef = "area_a".parse().unwrap();
        let b: ResRef = "AREA_B".parse().unwrap();
        let out = set_cell(text, a, "world", Some("1")).unwrap();
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines[3], "0  area_a    ab      claimed 1");
        assert_eq!(lines[4], "1  area_b    ****    free    0", "the other row as it was");
        assert_eq!(&lines[..3], &text.lines().take(3).collect::<Vec<_>>()[..]);
        let out = set_cell(text, b, "World", None).unwrap();
        assert_eq!(out.lines().nth(4), Some("1  area_b    ****    free    ****"));
        let out = set_cell(text, b, "Status", Some("on hold")).unwrap();
        assert_eq!(out.lines().nth(4), Some("1  area_b    ****    \"on hold\" 0"));
        let c: ResRef = "area_c".parse().unwrap();
        assert!(set_cell(text, c, "World", Some("1")).unwrap_err().contains("no row"));
        assert!(set_cell(text, a, "Height", Some("1")).unwrap_err().contains("no column"));
        assert!(set_cell(text, a, "Area", Some("x")).unwrap_err().contains("Area column"));
        assert!(set_cell(text, a, "World", Some("a\nb")).is_err(), "one line");
        assert!(set_cell(text, a, "World", Some("\"")).is_err(), "no double quote");
        // An empty or a blank value is quoted, so the row keeps its cells;
        // `****` is the empty cell.
        for (value, cell) in [("", "\"\""), ("  ", "\"  \""), ("****", "****")] {
            let out = set_cell(text, b, "Builder", Some(value)).unwrap();
            let row = out.lines().nth(4).unwrap();
            assert!(row.starts_with(&format!("1  area_b    {cell} ")), "{row}");
            let table = Table::read(&out).unwrap();
            assert_eq!(table.rows[1].len(), 4, "{row}");
            assert_eq!(table.rows[1][3].as_deref(), Some("0"), "the World cell kept: {row}");
        }
        let conflicted = text.replacen("1  area_b", "<<<<<<< ours\n1  area_b", 1);
        assert!(
            set_cell(&conflicted, a, "World", Some("1")).unwrap_err().contains("merge conflict")
        );
        // (On a file: in its own line endings, the rest kept.)
        let dir = mg_testkit::scratch_dir("claims-set-cell");
        let path = dir.join("claims.2da");
        std::fs::write(&path, text.replace('\n', "\r\n")).unwrap();
        write_cell(&path, a, "World", Some("1")).unwrap();
        let back = std::fs::read_to_string(&path).unwrap();
        assert!(back.contains("0  area_a    ab      claimed 1\r\n"), "{back:?}");
        assert!(
            write_cell(&dir.join("none.2da"), a, "World", None).is_err(),
            "no table, none made"
        );
    }
}
