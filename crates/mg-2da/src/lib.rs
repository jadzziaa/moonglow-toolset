//! 2DA V2.0 tables: the game's rules data (appearances, classes, feats,
//! placeables, item properties, ...).
//!
//! Parsing is lenient in the same ways as the game and neverwinter.nim: the
//! `DEFAULT:` line and blank lines are optional, row labels are ignored (rows
//! are numbered by position), short rows are padded with empty cells, extra
//! cells are dropped, `****` and `""` mean empty, double quotes group text with
//! spaces (column names too), and blank lines at the end are not rows.
//!
//! ```
//! let t = mg_2da::TwoDa::parse(b"2DA V2.0\n\n   LABEL  COST\n0  Sword  10\n1  \"Big Axe\" ****\n", Default::default()).unwrap();
//! assert_eq!(t.get(1, "label"), Some("Big Axe"));
//! assert_eq!(t.get_int(0, "Cost"), Some(10));
//! assert_eq!(t.get(1, "COST"), None);
//! ```

pub mod diff;

use std::borrow::Cow;
use std::collections::HashMap;

use mg_core::Codepage;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TwoDaError {
    #[error("not a 2DA V2.0 file")]
    NotTwoDa,
    #[error("the column header line is missing")]
    NoColumns,
    #[error("column {0:?} is not unique")]
    DuplicateColumn(String),
    #[error("a cell value or column name contains a double quote, which 2DA cannot express")]
    Unquotable,
    #[error("a cell value or column name contains a line break, which 2DA cannot express")]
    LineBreak,
    #[error("{place}: the character {character:?} is not in the codepage the table is written in")]
    Unencodable { place: String, character: char },
    #[error(
        "the table's short rows would be padded with more than {0} empty cells (a header of \
         many columns over many short lines)"
    )]
    TooManyCells(usize),
    #[error("not enough memory to write this 2DA")]
    TooLarge,
}

/// A cap on the empty cells short rows are padded with: a header of 200,000
/// columns over 300,000 one-cell lines, a megabyte of text, would make 60
/// billion cells. Real tables pad a few cells per byte at most; the cap
/// allows [`FACTOR`](Self::FACTOR) per byte of the file plus
/// [`SLACK`](Self::SLACK).
struct PaddingBudget {
    left: usize,
    limit: usize,
}

impl PaddingBudget {
    const FACTOR: usize = 8;
    const SLACK: usize = 1 << 20;

    fn for_input(len: usize) -> Self {
        let limit = len.saturating_mul(Self::FACTOR).saturating_add(Self::SLACK);
        PaddingBudget { left: limit, limit }
    }

    fn take(&mut self, cells: usize) -> Result<(), TwoDaError> {
        self.left = self.left.checked_sub(cells).ok_or(TwoDaError::TooManyCells(self.limit))?;
        Ok(())
    }
}

/// A 2DA table. Cells are `None` when empty (`****`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TwoDa {
    pub default: Option<String>,
    columns: Vec<String>,
    lookup: HashMap<String, usize>,
    pub rows: Vec<Vec<Option<String>>>,
}

/// The game separates fields with spaces and tabs. Other whitespace,
/// including a no-break space at the end of a line, belongs to the field.
const BLANKS: [char; 2] = [' ', '\t'];

fn trim(line: &str) -> &str {
    line.trim_matches(BLANKS)
}

/// The cells of a trimmed line as they are written, quotes and all, each
/// with its offset in the line. Blanks part them, but not inside quotes; a
/// quote that is never closed runs to the end of the line.
fn tokens(line: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut rest = line;
    std::iter::from_fn(move || {
        rest = rest.trim_start_matches([' ', '\t']);
        let start = line.len() - rest.len();
        let mut quoted = false;
        let end = rest.bytes().position(|b| {
            quoted ^= b == b'"';
            !quoted && matches!(b, b' ' | b'\t')
        });
        let (token, after) = rest.split_at(end.unwrap_or(rest.len()));
        rest = after;
        (!token.is_empty()).then_some((start, token))
    })
}

fn unquote(token: &str) -> Cow<'_, str> {
    if token.contains('"') { Cow::Owned(token.replace('"', "")) } else { Cow::Borrowed(token) }
}

/// Only data cells and the default treat "" and **** as empty. In the
/// header both are names, and dropping either shifts the remaining cells.
fn value(token: &str) -> Option<String> {
    let text = unquote(token);
    (!text.is_empty() && text != "****").then(|| text.into_owned())
}

/// A table's text in its parts, each line trimmed.
struct Parts<'a, R> {
    /// What follows `DEFAULT:`.
    default: Option<&'a str>,
    /// How far in the line of the column names begins.
    indent: usize,
    names: &'a str,
    rows: R,
}

fn parts(text: &str) -> Result<Parts<'_, impl Iterator<Item = &str>>, TwoDaError> {
    let mut rest =
        text.trim_start_matches(BLANKS).strip_prefix("2DA V2.0").ok_or(TwoDaError::NotTwoDa)?;
    // The engine starts after the signature and accepts CR, LF and CRLF.
    let mut lines = std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let Some(end) = rest.find(['\r', '\n']) else {
            return Some(std::mem::take(&mut rest));
        };
        let line = &rest[..end];
        let cr = rest.as_bytes()[end] == b'\r';
        rest = &rest[end + 1..];
        if cr {
            rest = rest.strip_prefix('\n').unwrap_or(rest);
        }
        Some(line)
    });
    let mut next = || lines.find(|l| !trim(l).is_empty()).ok_or(TwoDaError::NoColumns);
    let first = next()?;
    let mut fields = tokens(first).map(|(_, s)| s);
    let (default, names) =
        if fields.next().is_some_and(|s| unquote(s).eq_ignore_ascii_case("DEFAULT:")) {
            (fields.next(), next()?)
        } else {
            (None, first)
        };
    let indent = names.len() - names.trim_start_matches(BLANKS).len();
    let rows = lines.map(trim).skip_while(|l| l.is_empty());
    Ok(Parts { default, indent, names: trim(names), rows })
}

/// Rows with more cells than the table has columns (after the row label),
/// as `(row, cells)`: the game and [`TwoDa::parse`] drop the extra cells,
/// and Aurora fails on them. Usually two rows run together.
pub fn overlong_rows(data: &[u8], codepage: Codepage) -> Vec<(usize, usize)> {
    let text = codepage.decode(data);
    let Ok(Parts { names, rows, .. }) = parts(&text) else { return Vec::new() };
    let width = tokens(names).count();
    rows.enumerate()
        .filter_map(|(row, line)| {
            let cells = tokens(line).count().saturating_sub(1);
            (cells > width).then_some((row, cells))
        })
        .collect()
}

impl TwoDa {
    /// A table with the given columns and no rows.
    pub fn new(columns: Vec<String>) -> Result<TwoDa, TwoDaError> {
        let mut t = TwoDa::default();
        t.set_columns(columns)?;
        Ok(t)
    }

    /// Bytes for the column and its case-insensitive lookup key.
    pub fn column_size(name: &str) -> usize {
        size_of::<String>() + size_of::<(String, usize)>() + 2 * name.len()
    }

    /// Estimate the storage for a parse before building the rows or the
    /// column index. Count all cells, even the ones added to short rows.
    /// The text allowance includes row labels and separators, and the last
    /// blank lines count until the parser drops them.
    pub fn parse_size(data: &[u8], codepage: Codepage) -> Result<usize, TwoDaError> {
        let text = codepage.decode(data);
        let Parts { default, names, rows, .. } = parts(&text)?;
        let mut bytes = default.map_or(0, str::len);
        let mut row = size_of::<Vec<Option<String>>>();
        for (_, name) in tokens(names) {
            bytes = bytes.saturating_add(Self::column_size(&unquote(name)));
            row = row.saturating_add(size_of::<Option<String>>());
        }
        for line in rows {
            bytes = bytes.saturating_add(row).saturating_add(line.len());
        }
        Ok(bytes)
    }

    /// Parses a table; text is decoded with `codepage`.
    pub fn parse(data: &[u8], codepage: Codepage) -> Result<TwoDa, TwoDaError> {
        let text = codepage.decode(data);
        let Parts { default, names, rows, .. } = parts(&text)?;
        let default = default.and_then(value);
        let columns: Vec<_> = tokens(names).map(|(_, name)| unquote(name).into_owned()).collect();
        if columns.is_empty() {
            return Err(TwoDaError::NoColumns);
        }
        let mut t = TwoDa::new(columns)?;
        t.default = default;
        let width = t.columns.len();
        let mut padding = PaddingBudget::for_input(data.len());
        // (How many rows there are up to the last line with a label: a
        // row of empty cells at the end is a row, the blank lines after
        // it are not.)
        let mut labeled = 0;
        for line in rows {
            // The first cell is the row label, which the game ignores.
            // Each cell takes at least one byte in the line. Make room for
            // the rest only once the short row has passed the padding check.
            let mut row = Vec::with_capacity(width.min(line.len()));
            row.extend(tokens(line).skip(1).take(width).map(|(_, token)| value(token)));
            let missing = width - row.len();
            padding.take(missing)?;
            row.reserve_exact(missing);
            row.resize(width, None);
            t.rows.push(row);
            if !line.is_empty() {
                labeled = t.rows.len();
            }
        }
        t.rows.truncate(labeled);
        Ok(t)
    }

    pub fn columns(&self) -> &[String] {
        &self.columns
    }

    /// Replaces the column names (rows are not changed).
    pub fn set_columns(&mut self, columns: Vec<String>) -> Result<(), TwoDaError> {
        let mut lookup = HashMap::with_capacity(columns.len());
        for (i, c) in columns.iter().enumerate() {
            Self::holds(c)?;
            if lookup.insert(c.to_ascii_lowercase(), i).is_some() {
                return Err(TwoDaError::DuplicateColumn(c.clone()));
            }
        }
        self.columns = columns;
        self.lookup = lookup;
        Ok(())
    }

    /// The index of a column (case-insensitive). (Asked for on every
    /// cell read: a name of up to 64 bytes is lowered on the stack.)
    pub fn column(&self, name: &str) -> Option<usize> {
        let mut buf = [0u8; 64];
        let Some(lowered) = buf.get_mut(..name.len()) else {
            return self.lookup.get(&name.to_ascii_lowercase()).copied();
        };
        lowered.copy_from_slice(name.as_bytes());
        lowered.make_ascii_lowercase();
        // (ASCII lowered, UTF-8 stays UTF-8.)
        let lowered = std::str::from_utf8(lowered).ok()?;
        self.lookup.get(lowered).copied()
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// A cell by column index; `None` for empty cells and out-of-range rows.
    pub fn cell(&self, row: usize, column: usize) -> Option<&str> {
        self.rows.get(row)?.get(column)?.as_deref()
    }

    /// A cell by column name; `None` for empty cells, unknown columns and
    /// out-of-range rows. (The table's `DEFAULT:` is not applied; see
    /// [`TwoDa::get_or_default`].)
    pub fn get(&self, row: usize, column: &str) -> Option<&str> {
        self.cell(row, self.column(column)?)
    }

    /// Like [`TwoDa::get`], falling back to the table's `DEFAULT:` value.
    pub fn get_or_default(&self, row: usize, column: &str) -> Option<&str> {
        self.get(row, column).or(self.default.as_deref())
    }

    /// A cell as an integer, parsed as the game does (see [`parse_int`]).
    pub fn get_int(&self, row: usize, column: &str) -> Option<i32> {
        self.get(row, column).and_then(parse_int)
    }

    /// Whether a cell (or the header, for a column's name, when the table
    /// is written) can hold `value`: an error for a double quote (a
    /// cell is quoted with them, and nothing escapes one) and for a line
    /// break (a row is a line: the rest of the value would be the next
    /// row, and every row after it one further down).
    pub fn holds(value: &str) -> Result<(), TwoDaError> {
        if value.contains('"') {
            Err(TwoDaError::Unquotable)
        } else if value.contains(['\n', '\r']) {
            Err(TwoDaError::LineBreak)
        } else {
            Ok(())
        }
    }

    /// Sets the cell at (`row`, `column`): `None`, or `****`, empties it.
    /// An error for a value a 2DA cannot hold ([`TwoDa::holds`]: a double
    /// quote, a line break); nothing for a cell the table does not have.
    pub fn set(
        &mut self,
        row: usize,
        column: usize,
        value: Option<String>,
    ) -> Result<(), TwoDaError> {
        let value = value.filter(|v| v != "****");
        if let Some(v) = &value {
            TwoDa::holds(v)?;
        }
        if let Some(cell) = self.rows.get_mut(row).and_then(|r| r.get_mut(column)) {
            *cell = value;
        }
        Ok(())
    }

    /// Adds a row of empty cells at the end; its number.
    pub fn add_row(&mut self) -> usize {
        self.rows.push(vec![None; self.columns.len()]);
        self.rows.len() - 1
    }

    /// Adds a column at the end, its cells empty.
    pub fn add_column(&mut self, name: &str) -> Result<(), TwoDaError> {
        let mut columns = self.columns.clone();
        columns.push(name.to_string());
        self.set_columns(columns)?;
        for row in &mut self.rows {
            // One column in a wide table must not double every row.
            row.reserve_exact(1);
            row.push(None);
        }
        Ok(())
    }

    /// Takes a column out, with its cells (a row's cell, where the row has
    /// one); `None` for a column the table does not have.
    pub fn remove_column(&mut self, column: usize) -> Option<Vec<Option<String>>> {
        if column >= self.columns.len() {
            return None;
        }
        let mut columns = self.columns.clone();
        columns.remove(column);
        self.set_columns(columns).ok()?;
        let cells = self.rows.iter_mut().map(|r| (column < r.len()).then(|| r.remove(column)));
        Some(cells.map(Option::flatten).collect())
    }

    /// Puts a column in at `column` (the end, past it), with its cells: one
    /// for each row, the rows beyond `cells` empty.
    pub fn insert_column(
        &mut self,
        column: usize,
        name: &str,
        cells: Vec<Option<String>>,
    ) -> Result<(), TwoDaError> {
        let at = column.min(self.columns.len());
        let mut columns = self.columns.clone();
        columns.insert(at, name.to_string());
        self.set_columns(columns)?;
        let mut cells = cells.into_iter();
        for row in &mut self.rows {
            let cell = cells.next().flatten();
            row.insert(at.min(row.len()), cell);
        }
        Ok(())
    }

    /// Moves a column to another place among the columns, with its cells:
    /// the columns between move one place the other way. Nothing for a
    /// place the table does not have.
    pub fn move_column(&mut self, from: usize, to: usize) -> bool {
        let count = self.columns.len();
        if from >= count || to >= count || from == to {
            return false;
        }
        let mut columns = self.columns.clone();
        let name = columns.remove(from);
        columns.insert(to, name);
        if self.set_columns(columns).is_err() {
            return false;
        }
        for row in &mut self.rows {
            // (A row with fewer cells than columns is given the rest.)
            row.resize(count.max(row.len()), None);
            let cell = row.remove(from);
            row.insert(to, cell);
        }
        true
    }

    /// Gives a column another name (an error for one the table has).
    pub fn rename_column(&mut self, column: usize, name: &str) -> Result<(), TwoDaError> {
        let mut columns = self.columns.clone();
        if let Some(c) = columns.get_mut(column) {
            *c = name.to_string();
        }
        self.set_columns(columns)
    }

    /// Empties every cell of a row, which stays (the rows after it keep
    /// their numbers: a row is never taken out of a table).
    pub fn clear_row(&mut self, row: usize) {
        if let Some(r) = self.rows.get_mut(row) {
            r.iter_mut().for_each(|c| *c = None);
        }
    }

    /// A cell as a float, parsed as the game does (see [`parse_float`]).
    pub fn get_float(&self, row: usize, column: &str) -> Option<f32> {
        self.get(row, column).and_then(parse_float)
    }

    /// Serializes the table with aligned columns and CRLF line ends, as the
    /// game's own files are laid out.
    pub fn to_bytes(&self, codepage: Codepage) -> Result<Vec<u8>, TwoDaError> {
        self.to_bytes_as(codepage, Layout::Aligned)
    }

    /// Serializes the table as `layout` says: its columns in line, or one
    /// space between cells (a smaller file, with less for the game to
    /// pass over as it reads).
    pub fn to_bytes_as(&self, codepage: Codepage, layout: Layout) -> Result<Vec<u8>, TwoDaError> {
        self.write(codepage, layout, &Widths::default())
    }

    /// Serializes the table as the file it was read from (`original`) is
    /// laid out: that file itself where the table is as it reads; else in
    /// its layout, its columns at least as wide as they are there, its rows'
    /// numbers too, with its line ends.
    pub fn to_bytes_like(
        &self,
        codepage: Codepage,
        original: &[u8],
    ) -> Result<Vec<u8>, TwoDaError> {
        if TwoDa::parse(original, codepage).is_ok_and(|t| t == *self) {
            return Ok(original.to_vec());
        }
        self.to_bytes_in_layout(codepage, original)
    }

    /// Write with the widths, row labels and line ends of another file.
    /// Use [`Self::to_bytes_like`] to keep the original bytes when the
    /// table may still match that file.
    pub fn to_bytes_in_layout(
        &self,
        codepage: Codepage,
        original: &[u8],
    ) -> Result<Vec<u8>, TwoDaError> {
        let layout = Layout::of(original);
        let widths = Widths::of(original, codepage);
        self.write(codepage, layout, &widths)
    }

    /// Space for the text assembled for [`Self::to_bytes`] or
    /// [`Self::to_bytes_like`]. This includes spaces added to every row
    /// because of a single wide cell. It can exceed the encoded size.
    pub fn write_size(&self, codepage: Codepage, original: Option<&[u8]>) -> usize {
        let layout = original.map(Layout::of).unwrap_or_default();
        let had = original.map(|f| Widths::of(f, codepage)).unwrap_or_default();
        self.measure(layout, &had).bytes.max(original.map_or(0, <[u8]>::len))
    }

    // Measure the same fields that write will append. Count columns in
    // characters for alignment, and any further UTF-8 bytes for storage.
    fn measure(&self, layout: Layout, had: &Widths) -> Measure {
        let aligned = layout == Layout::Aligned;
        let mut size = Measure {
            label: if aligned { had.numbers.max(3) } else { 0 },
            widths: self
                .columns
                .iter()
                .map(|name| if aligned { had.column(name).unwrap_or(0) } else { 0 })
                .collect(),
            bytes: 12
                + self
                    .default
                    .as_ref()
                    .map_or_else(|| 8 * usize::from(self.needs_default_line()), |s| 11 + s.len()),
        };
        let lines = self.len() + 1;
        size.add(lines.saturating_mul(2));
        for line in 0..lines {
            let (label, fields) = self.line(had, line);
            if aligned {
                let chars = label.chars().count();
                size.label = size.label.max(chars + 2);
                size.add(label.len() - chars);
            } else {
                size.add(label.len());
            }
            let count = fields.len();
            for (i, (text, quoted)) in fields.enumerate() {
                let quotes = if quoted { 2 } else { 0 };
                if aligned && i + 1 < count && i < size.widths.len() {
                    let chars = text.chars().count();
                    size.widths[i] = size.widths[i].max(chars + quotes + 1);
                    size.add(text.len() - chars);
                } else {
                    size.add(text.len() + quotes + usize::from(!aligned));
                }
            }
        }
        size.add(lines.saturating_mul(size.label));
        for i in 0..size.widths.len() {
            size.add(lines.saturating_mul(size.widths[i]));
        }
        size
    }

    /// The names line (no label) or a numbered row, with the marks for
    /// quoting. The text stays in the table, even for a very wide cell.
    fn line<'a>(
        &'a self,
        had: &'a Widths,
        line: usize,
    ) -> (Cow<'a, str>, impl ExactSizeIterator<Item = (&'a str, bool)>) {
        let row = line.checked_sub(1);
        let label = row.map_or(Cow::Borrowed(""), |i| had.label(i));
        let count = row.map_or(self.columns.len(), |i| self.rows[i].len());
        let fields = (0..count).map(move |i| match row {
            // (With no default, the first name must not read as its line.)
            None => {
                let name = self.columns[i].as_str();
                let default = i == 0 && self.default.is_none() && name.starts_with("DEFAULT:");
                (name, default || needs_quotes(name))
            }
            Some(r) => match &self.rows[r][i] {
                None => ("****", false),
                Some(s) => (s.as_str(), needs_quotes(s)),
            },
        });
        (label, fields)
    }

    // Even quoted, DEFAULT: as the first name is the game's default
    // directive. An empty directive before it makes it a column name.
    fn needs_default_line(&self) -> bool {
        self.columns.first().is_some_and(|c| c.eq_ignore_ascii_case("DEFAULT:"))
    }

    fn write(
        &self,
        codepage: Codepage,
        layout: Layout,
        had: &Widths,
    ) -> Result<Vec<u8>, TwoDaError> {
        if self.columns.is_empty() {
            return Err(TwoDaError::NoColumns);
        }
        let measured = self.measure(layout, had);
        let mut out = String::new();
        out.try_reserve_exact(measured.bytes).map_err(|_| TwoDaError::TooLarge)?;
        let sep = if had.tabs { '\t' } else { ' ' };
        let end = if had.lf { "\n" } else { "\r\n" };
        out += "2DA V2.0";
        out += end;
        if let Some(s) = &self.default {
            Self::holds(s)?;
            out += "DEFAULT: ";
            append(&mut out, s, needs_quotes(s));
        } else if self.needs_default_line() {
            out += "DEFAULT:";
        }
        out += end;
        for line in 0..=self.len() {
            let (label, fields) = self.line(had, line);
            let start = out.len();
            out += &label;
            if layout == Layout::Aligned {
                pad(&mut out, &label, measured.label);
            }
            let count = fields.len();
            for (i, (text, quoted)) in fields.enumerate() {
                if line != 0 {
                    Self::holds(text)?;
                }
                if layout == Layout::Compact {
                    out.push(sep);
                }
                append(&mut out, text, quoted);
                if layout == Layout::Aligned && i + 1 < count {
                    let width = measured.widths.get(i).copied().unwrap_or(0);
                    pad(&mut out, text, width.saturating_sub(if quoted { 2 } else { 0 }));
                }
            }
            if layout == Layout::Aligned {
                out.truncate(start + out[start..].trim_end_matches(' ').len());
            }
            out += end;
        }
        debug_assert!(out.len() <= measured.bytes);
        match codepage.encode(&out) {
            Some(std::borrow::Cow::Borrowed(_)) => Ok(out.into_bytes()),
            Some(std::borrow::Cow::Owned(bytes)) => Ok(bytes),
            None => Err(self.unencodable(codepage)),
        }
    }

    /// The first of the table's texts with a character `codepage` lacks
    /// (looked for once the whole table failed to encode): where it is
    /// and the character, for the builder to find it.
    fn unencodable(&self, codepage: Codepage) -> TwoDaError {
        let lacking = |text: &str| {
            let mut buf = [0u8; 4];
            text.chars().find(|c| codepage.encode(c.encode_utf8(&mut buf)).is_none())
        };
        let columns = self.columns.iter().map(|c| (format!("the column name {c}"), c.as_str()));
        let default = self.default.iter().map(|d| ("the DEFAULT: value".to_string(), d.as_str()));
        let cells = self.rows.iter().enumerate().flat_map(|(r, row)| {
            row.iter().enumerate().filter_map(move |(c, cell)| {
                let column = self.columns.get(c).map_or("?", String::as_str);
                Some((format!("row {r}, column {column}"), cell.as_deref()?))
            })
        });
        columns
            .chain(default)
            .chain(cells)
            .find_map(|(place, text)| {
                lacking(text).map(|character| TwoDaError::Unencodable { place, character })
            })
            // (Nothing of the table's: not reached, the rest being ASCII.)
            .unwrap_or(TwoDaError::Unencodable { place: "the table".into(), character: '?' })
    }
}

struct Measure {
    label: usize,
    widths: Vec<usize>,
    bytes: usize,
}

impl Measure {
    fn add(&mut self, n: usize) {
        self.bytes = self.bytes.saturating_add(n);
    }
}

fn append(out: &mut String, s: &str, quoted: bool) {
    if quoted {
        out.push('"');
    }
    out.push_str(s);
    if quoted {
        out.push('"');
    }
}

// A file width can exceed the field widths accepted by format!.
fn pad(out: &mut String, s: &str, width: usize) {
    out.extend(std::iter::repeat_n(' ', width.saturating_sub(s.chars().count())));
}

fn needs_quotes(s: &str) -> bool {
    s.is_empty() || s.contains(BLANKS)
}

/// How wide a file's columns are: by the offsets of their names on the
/// line that names them (the width up to the next name), the rows'
/// numbers as wide as the space before the first; and whether its lines
/// end with LF alone.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Widths {
    columns: Vec<(String, usize)>,
    numbers: usize,
    lf: bool,
    /// The rows' labels as the file has them, in order (the game passes
    /// over them). Keep balanced quotes, including those around spaces.
    labels: Vec<Option<String>>,
    /// The rows' cells are set apart by tabs (one between each).
    tabs: bool,
}

impl Widths {
    fn label(&self, index: usize) -> Cow<'_, str> {
        match self.labels.get(index) {
            Some(Some(label)) => Cow::Borrowed(label),
            _ => Cow::Owned(index.to_string()),
        }
    }

    fn of(data: &[u8], codepage: Codepage) -> Widths {
        let text = codepage.decode(data);
        let lf = !text.contains("\r\n") && text.contains('\n');
        let Ok(Parts { indent, names: header, rows, .. }) = parts(&text) else {
            return Widths { lf, ..Widths::default() };
        };
        let names: Vec<(usize, &str)> = tokens(header).collect();
        let columns = (names.iter().zip(names.iter().skip(1)))
            .map(|(&(at, name), &(next, _))| {
                (unquote(name).into_owned(), header[at..next].chars().count())
            })
            .collect();
        let (mut tabbed, mut padded) = (false, false);
        let labels = rows
            .map(|line| {
                tabbed |= has_unquoted_tab(line);
                padded |= has_unquoted_padding_pair(line);
                let (_, label) = tokens(line).next()?;
                label.matches('"').count().is_multiple_of(2).then(|| label.to_owned())
            })
            .collect();
        Widths { columns, numbers: indent, lf, labels, tabs: tabbed && !padded }
    }

    /// A column's width, its name's and the space after it, where the file
    /// read had one (the last has none: nothing comes after it).
    fn column(&self, name: &str) -> Option<usize> {
        self.columns.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, w)| *w)
    }
}

/// How a table's file is laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Layout {
    /// Columns in line, padded with spaces: the game's own files.
    #[default]
    Aligned,
    /// One space between cells.
    Compact,
}

impl Layout {
    /// How a file is laid out: compact where no row has two blanks
    /// together between its cells (one space or one tab between each).
    pub fn of(data: &[u8]) -> Layout {
        let padded = data
            .split(|b| *b == b'\n')
            .skip(3)
            .any(|line| has_unquoted_blank_run(line.trim_ascii()));
        let rows = data.split(|b| *b == b'\n').skip(3).any(|l| !l.trim_ascii().is_empty());
        if rows && !padded { Layout::Compact } else { Layout::Aligned }
    }
}

/// Whether `f(previous, byte)` holds for a byte of `bytes` outside double
/// quotes (the previous byte none at a quote's either side).
fn scan_unquoted_blanks(bytes: &[u8], mut f: impl FnMut(Option<u8>, u8) -> bool) -> bool {
    let mut quoted = false;
    let mut prev: Option<u8> = None;
    for &b in bytes {
        if b == b'"' {
            quoted = !quoted;
            prev = None;
            continue;
        }
        if !quoted {
            if f(prev, b) {
                return true;
            }
            prev = Some(b);
        }
    }
    false
}

/// Whether a line has two blanks (spaces or tabs) in a row outside quotes.
fn has_unquoted_blank_run(line: &[u8]) -> bool {
    scan_unquoted_blanks(line, |prev, cur| {
        matches!(prev, Some(b' ' | b'\t')) && matches!(cur, b' ' | b'\t')
    })
}

/// Whether a line has a tab outside quotes.
fn has_unquoted_tab(line: &str) -> bool {
    scan_unquoted_blanks(line.as_bytes(), |_, cur| cur == b'\t')
}

/// Whether a line is padded outside quotes: two spaces, or a space and a
/// tab either way round.
fn has_unquoted_padding_pair(line: &str) -> bool {
    scan_unquoted_blanks(line.as_bytes(), |prev, cur| {
        matches!((prev, cur), (Some(b' '), b' ' | b'\t') | (Some(b'\t'), b' '))
    })
}

/// Parses an integer cell like the game: optional sign, then decimal digits
/// or a `0x` hexadecimal number; trailing garbage is ignored. `None` if no
/// digits.
pub fn parse_int(s: &str) -> Option<i32> {
    let s = s.trim();
    let (neg, rest) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let (radix, digits) = match rest.get(..2) {
        Some("0x" | "0X") => (16, &rest[2..]),
        _ => (10, rest),
    };
    let end = digits.find(|c: char| !c.is_digit(radix)).unwrap_or(digits.len());
    if end == 0 {
        return None;
    }
    let v = i64::from_str_radix(&digits[..end], radix).ok()?;
    let v = if neg { -v } else { v };
    // Hex values up to 0xFFFFFFFF are bit patterns (e.g. slot masks).
    i32::try_from(v).ok().or_else(|| u32::try_from(v).ok().map(|u| u as i32))
}

/// Parses a float cell like C's `atof`: the longest valid prefix. `None` if
/// there is none. (One reader for every text file of the game's:
/// [`mg_core::num::parse_float`].)
pub fn parse_float(s: &str) -> Option<f32> {
    mg_core::num::parse_float(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "2DA V2.0\r\nDEFAULT: 7\r\n\r\n      LABEL     HOSTILE  Name\r\n0     Player    0        \"Two words\"\r\n1     Hostile   0x10\r\n  \r\n2 **** -5 x extra\r\n\r\n3\r\n";

    #[test]
    fn size_estimates_count_padding_and_labels() {
        let cp = Codepage::default();
        for sample in [
            SAMPLE,
            "2DA V2.0\n\n\tA\tB\nLé\t\"hello there\"\t****\n",
            "2DA V2.0\n\n \"A B\" C D\n0 É\n\n1\n\n\n",
        ] {
            let original = cp.encode(sample).unwrap();
            let mut t = TwoDa::parse(&original, cp).unwrap();
            let read = TwoDa::parse_size(&original, cp).unwrap();
            assert!(read >= (t.columns.len() + 1) * t.len() * size_of::<String>());
            let i = t.add_row();
            t.set(i, 0, Some("Été là".to_owned())).unwrap();
            assert!(t.write_size(cp, None) >= t.to_bytes(cp).unwrap().len());
            assert!(
                t.write_size(cp, Some(&original)) >= t.to_bytes_like(cp, &original).unwrap().len()
            );
        }
    }

    #[test]
    fn a_wide_table_needs_only_one_more_cell_per_row_for_a_new_column() {
        let width = 1025;
        let mut text = "2DA V2.0\n\n".to_owned();
        for i in 0..width {
            text += &format!(" c{i}");
        }
        text += "\n0";
        text += &" x".repeat(width);
        text += "\n1\n";
        let mut table = TwoDa::parse(text.as_bytes(), Codepage::default()).unwrap();
        table.add_row();
        assert!(table.rows.iter().all(|r| r.capacity() == width));
        table.add_column("Extra").unwrap();
        for row in &table.rows {
            assert_eq!(row.len(), width + 1);
            assert_eq!(row.capacity(), row.len());
            assert_eq!(row[width], None);
        }
    }

    #[test]
    fn a_wide_cell_pads_the_other_rows() {
        let cp = Codepage::default();
        let mut t = TwoDa::new(vec!["A".into(), "B".into()]).unwrap();
        t.add_row();
        t.add_row();
        t.set(0, 0, Some("x".repeat(70_000))).unwrap();
        let size = t.write_size(cp, None);
        let data = t.to_bytes(cp).unwrap();
        assert!(size >= data.len() && data.len() >= 210_000);
        assert_eq!(TwoDa::parse(&data, cp).unwrap(), t);
    }

    #[test]
    fn lenient_parse() {
        let t = TwoDa::parse(SAMPLE.as_bytes(), Codepage::default()).unwrap();
        assert_eq!(t.default.as_deref(), Some("7"));
        assert_eq!(t.columns(), ["LABEL", "HOSTILE", "Name"]);
        // Blank lines inside the table are rows, and so is a label alone at
        // its end (the game counts it: `engine_counts_an_empty_last_row`);
        // the blank line after the last row is not.
        assert_eq!(t.len(), 6);
        assert_eq!(t.get(0, "name"), Some("Two words"));
        assert_eq!(t.get_int(1, "HOSTILE"), Some(16));
        assert_eq!(t.get(1, "Name"), None);
        assert_eq!(t.rows[2], vec![None, None, None]);
        assert_eq!(t.get(3, "label"), None);
        assert_eq!(t.get_int(3, "Hostile"), Some(-5));
        assert_eq!(t.get(3, "Name"), Some("x"));
        assert_eq!(t.get_or_default(1, "Name"), Some("7"));
        assert_eq!(t.get(99, "Name"), None);
        assert_eq!(t.get(0, "nope"), None);
    }

    /// A header of many columns over many one-cell lines would pad to
    /// billions of cells: refused past the cap; a table of the same shape
    /// within it reads, padded.
    #[test]
    fn padding_short_rows_is_capped() {
        let table = |columns: usize, rows: usize| {
            let mut text = String::from("2DA V2.0\n\n");
            text.extend((0..columns).map(|c| format!("c{c} ")));
            text.push('\n');
            text.extend((0..rows).map(|r| format!("{r}\n")));
            text
        };
        let t = TwoDa::parse(table(1000, 10).as_bytes(), Codepage::default()).unwrap();
        assert_eq!((t.columns().len(), t.rows.len()), (1000, 10), "a label alone is a row");
        let t = TwoDa::parse(format!("{}9 x\n", table(1000, 10)).as_bytes(), Codepage::default());
        assert_eq!(t.unwrap().rows.iter().map(Vec::len).collect::<Vec<_>>(), [1000; 11]);
        let e = TwoDa::parse(table(20_000, 30_000).as_bytes(), Codepage::default()).unwrap_err();
        assert!(matches!(e, TwoDaError::TooManyCells(_)), "{e}");
    }

    /// Every prefix of a table reads as a table or is an error: never a
    /// panic.
    #[test]
    fn truncated_input_is_an_error_or_a_table() {
        for len in 0..SAMPLE.len() {
            let _ = TwoDa::parse(&SAMPLE.as_bytes()[..len], Codepage::default());
            let _ = overlong_rows(&SAMPLE.as_bytes()[..len], Codepage::default());
        }
    }

    #[test]
    fn header_without_blank_line() {
        let t = TwoDa::parse(b"2DA V2.0\n A B\n0 1 2\n", Codepage::default()).unwrap();
        assert_eq!(t.columns(), ["A", "B"]);
        assert_eq!(t.get(0, "b"), Some("2"));
    }

    /// A table written as the file it was read from: that file where it
    /// is unchanged, else with its widths, its rows' numbers and its line
    /// ends (a plugin's `twoda:write`).
    #[test]
    fn a_table_is_written_like_the_file_it_was_read_from() {
        let cp = Codepage::default();
        let wide =
            b"2DA V2.0\n\n      Label        Cost\n0     Sword        10\n1     Axe          5\n";
        let mut t = TwoDa::parse(wide, cp).unwrap();
        assert_eq!(t.to_bytes_like(cp, wide).unwrap(), wide.to_vec(), "as it was");
        t.set(1, 1, Some("7".into())).unwrap();
        let written = String::from_utf8(t.to_bytes_like(cp, wide).unwrap()).unwrap();
        assert_eq!(
            written,
            "2DA V2.0\n\n      Label        Cost\n0     Sword        10\n1     Axe          7\n"
        );
        // A cell wider than the file's column widens it; a new column is
        // as wide as its cells.
        t.set(0, 0, Some("Greatsword_of_Kings".into())).unwrap();
        t.add_column("Weight").unwrap();
        let written = String::from_utf8(t.to_bytes_like(cp, wide).unwrap()).unwrap();
        assert_eq!(
            written,
            "2DA V2.0\n\n      Label               Cost Weight\n\
             0     Greatsword_of_Kings 10   ****\n1     Axe                 7    ****\n"
        );
        // One space between cells stays so, with CRLF.
        let compact = b"2DA V2.0\r\n\r\n Label Cost\r\n0 Sword 10\r\n";
        let mut t = TwoDa::parse(compact, cp).unwrap();
        t.set(0, 1, Some("12".into())).unwrap();
        assert_eq!(
            t.to_bytes_like(cp, compact).unwrap(),
            b"2DA V2.0\r\n\r\n Label Cost\r\n0 Sword 12\r\n"
        );
    }

    /// The file's own row labels (the game passes over them), its tabs
    /// between cells and a row of empty cells at its end are kept when
    /// it is written again; blank lines after the last row are not rows.
    #[test]
    fn labels_tabs_and_an_empty_last_row_are_kept() {
        let cp = Codepage::default();
        let tabbed = b"2DA V2.0\n\n\tLabel\tCost\nsword\tSword\t10\nAXE\tAxe\t5\n2\t****\t****\n\n";
        let mut t = TwoDa::parse(tabbed, cp).unwrap();
        assert_eq!(t.len(), 3, "the empty row at the end is a row, the blank line not");
        t.set(1, 1, Some("7".into())).unwrap();
        let written = String::from_utf8(t.to_bytes_like(cp, tabbed).unwrap()).unwrap();
        assert_eq!(
            written,
            "2DA V2.0\n\n\tLabel\tCost\nsword\tSword\t10\nAXE\tAxe\t7\n2\t****\t****\n"
        );
        // A row added is numbered; aligned, the labels are padded.
        t.add_row();
        let aligned = b"2DA V2.0\n\n      Label  Cost\nsword  Sword  10\n";
        let written = String::from_utf8(t.to_bytes_like(cp, aligned).unwrap()).unwrap();
        assert_eq!(
            written,
            "2DA V2.0\n\n       Label  Cost\nsword  Sword  10\n1      Axe    7\n2      ****   ****\n\
             3      ****   ****\n"
        );
        assert_eq!(TwoDa::parse(written.as_bytes(), cp).unwrap(), t);
    }

    #[test]
    fn write_round_trip() {
        let t = TwoDa::parse(SAMPLE.as_bytes(), Codepage::default()).unwrap();
        let bytes = t.to_bytes(Codepage::default()).unwrap();
        assert_eq!(TwoDa::parse(&bytes, Codepage::default()).unwrap(), t);
    }

    #[test]
    fn numbers_like_the_game() {
        assert_eq!(parse_int("12abc"), Some(12));
        assert_eq!(parse_int("0x1C030"), Some(0x1C030));
        assert_eq!(parse_int("0xFFFFFFFF"), Some(-1));
        assert_eq!(parse_int("-3"), Some(-3));
        assert_eq!(parse_int("abc"), None);
        // (The rest of the floats' cases are mg_core::num's.)
        assert_eq!(parse_float("-.25"), Some(-0.25));
    }

    #[test]
    fn rejects_non_2da() {
        assert_eq!(TwoDa::parse(b"hello", Codepage::default()), Err(TwoDaError::NotTwoDa));
        assert_eq!(TwoDa::parse(b"2DA V2.0\n\n", Codepage::default()), Err(TwoDaError::NoColumns));
    }

    #[test]
    fn overlong_rows_are_found() {
        let t = b"2DA V2.0\n\n   LABEL Model\n0  a     m_a\n1  b     m_b 2 c m_c\n2  \"d e\" m_d\n";
        assert_eq!(overlong_rows(t, Codepage::default()), [(1, 5)]);
        assert!(overlong_rows(b"nope", Codepage::default()).is_empty());
    }

    #[test]
    fn cells_rows_and_columns_are_changed_in_place() {
        let mut t =
            TwoDa::parse(b"2DA V2.0\n\n  Label Cost\n0 a 1\n1 b 2\n", Codepage::default()).unwrap();
        t.set(1, 1, Some("5".into())).unwrap();
        t.set(0, 0, Some("****".into())).unwrap();
        assert_eq!((t.get(1, "Cost"), t.get(0, "Label")), (Some("5"), None));
        assert_eq!(t.set(0, 0, Some("a \"b\"".into())), Err(TwoDaError::Unquotable));
        // A character the codepage lacks is named with its cell, not
        // called a double quote.
        let mut wide = t.clone();
        wide.set(1, 0, Some("z\u{142}oty".into())).unwrap();
        let e = wide.to_bytes(Codepage::WINDOWS_1252).unwrap_err();
        let place = format!("row 1, column {}", wide.columns()[0]);
        assert_eq!(e, TwoDaError::Unencodable { place, character: '\u{142}' });
        assert!(e.to_string().contains("row 1, column") && e.to_string().contains("'\u{142}'"));
        assert!(wide.to_bytes(Codepage::WINDOWS_1250).is_ok());
        let mut named = t.clone();
        named.rename_column(0, "A\u{2192}B").unwrap();
        let e = named.to_bytes(Codepage::WINDOWS_1252).unwrap_err();
        assert!(e.to_string().starts_with("the column name A\u{2192}B: "), "{e}");
        assert_eq!(t.add_column("A\"B"), Err(TwoDaError::Unquotable));
        assert_eq!(t.rename_column(0, "A\nB"), Err(TwoDaError::LineBreak));
        // A line break would be the next row's beginning.
        for broken in ["a\nb", "a\r\nb", "a\r"] {
            assert_eq!(t.set(0, 0, Some(broken.into())), Err(TwoDaError::LineBreak), "{broken:?}");
        }
        let mut read = t.clone();
        read.rows[0][0] = Some("a\nb".into());
        assert_eq!(read.to_bytes(Codepage::default()), Err(TwoDaError::LineBreak));
        // (A cell that is not there: nothing.)
        t.set(9, 0, Some("x".into())).unwrap();
        assert_eq!(t.add_row(), 2);
        t.set(2, 0, Some("two words".into())).unwrap();
        t.add_column("Name").unwrap();
        assert_eq!(t.add_column("name"), Err(TwoDaError::DuplicateColumn("name".into())));
        t.set(2, 2, Some("7".into())).unwrap();
        t.clear_row(1);
        // One space between cells reads back as the same table, and a
        // file's own layout is known.
        let compact = t.to_bytes_as(Codepage::default(), Layout::Compact).unwrap();
        let aligned = t.to_bytes(Codepage::default()).unwrap();
        assert!(compact.len() < aligned.len());
        assert!(!String::from_utf8_lossy(&compact).lines().skip(2).any(|l| l.contains("  ")));
        assert_eq!(TwoDa::parse(&compact, Codepage::default()).unwrap(), t);
        assert_eq!(
            (Layout::of(&compact), Layout::of(&aligned)),
            (Layout::Compact, Layout::Aligned)
        );
        assert_eq!(Layout::of(b"2DA V2.0\n\n\tA\tB\n0\tx\ty\n"), Layout::Compact);
        assert_eq!(Layout::of(b"2DA V2.0\n\n  A B\n"), Layout::Aligned, "no rows: the game's way");
        // A column moved takes its cells along, and moved back is as it was.
        let before = t.clone();
        let (first, last) = (t.columns()[0].clone(), t.columns().len() - 1);
        let cell = t.cell(0, 0).map(str::to_string);
        assert!(t.move_column(0, last) && !t.move_column(0, 99) && !t.move_column(1, 1));
        assert_eq!((t.column(&first), t.cell(0, last).map(str::to_string)), (Some(last), cell));
        assert_eq!(t.columns()[0], before.columns()[1]);
        assert!(t.move_column(last, 0));
        assert_eq!(t, before);
        // A column taken out and put back where it was, and renamed.
        let before = t.clone();
        let first = t.columns()[0].clone();
        let cells = t.remove_column(0).unwrap();
        assert_eq!((t.columns().len(), cells.len()), (before.columns().len() - 1, t.len()));
        assert!(t.column(&first).is_none() && t.remove_column(99).is_none());
        t.insert_column(0, &first, cells).unwrap();
        assert_eq!(t, before);
        let second = t.columns()[1].clone();
        assert!(t.rename_column(0, &second).is_err(), "a name the table has");
        t.rename_column(0, "Other").unwrap();
        assert_eq!((t.column("other"), t.column(&first)), (Some(0), None));
        t.rename_column(0, &first).unwrap();
        assert_eq!(t.len(), 3, "a cleared row stays");
        let text = String::from_utf8(t.to_bytes(Codepage::default()).unwrap()).unwrap();
        let rows: Vec<&str> = text.lines().skip(3).map(str::trim).collect();
        assert_eq!(
            rows,
            ["0  ****        1    ****", "1  ****        **** ****", "2  \"two words\" **** 7"]
        );
        assert_eq!(TwoDa::parse(text.as_bytes(), Codepage::default()).unwrap(), t);
    }

    #[test]
    fn quoted_double_spaces_keep_compact_and_tab_delimited_layouts() {
        let compact = b"2DA V2.0\n\n Label Text\n0 Foo \"a  b\"\n";
        assert_eq!(Layout::of(compact), Layout::Compact);
        let mut t = TwoDa::parse(compact, Codepage::default()).unwrap();
        t.set(0, 0, Some("Bar".into())).unwrap();
        let rewritten = t.to_bytes_like(Codepage::default(), compact).unwrap();
        assert_eq!(Layout::of(&rewritten), Layout::Compact);

        let tabbed = b"2DA V2.0\n\n\tLabel\tText\n0\tFoo\t\"a  b\"\n";
        assert_eq!(Layout::of(tabbed), Layout::Compact);
        let mut t2 = TwoDa::parse(tabbed, Codepage::default()).unwrap();
        t2.set(0, 0, Some("Baz".into())).unwrap();
        let out =
            String::from_utf8(t2.to_bytes_like(Codepage::default(), tabbed).unwrap()).unwrap();
        assert!(out.contains("0\tBaz\t\"a  b\""), "{out:?}");
    }

    /// Column names are quoted where they need it, as cells are: a table
    /// edited and written, in any layout, reads back as it is.
    #[test]
    fn odd_column_names_read_back_after_an_edit() {
        let cp = Codepage::default();
        for (file, names) in [
            ("2DA V2.0\n\n   \"A B\"  C  D\n0  1      2  3\n", &["A B", "C", "D"][..]),
            ("2DA V2.0\n\n \"A\tB\" \"C\u{b}\"\n0 1 2\n", &["A\tB", "C\u{b}"]),
            // Quotes within a name, and one that is never closed.
            (
                "2DA V2.0\r\n\r\n \u{c9}\" t\"\u{e9} \"C  D\r\n0 1 2\r\n",
                &["\u{c9} t\u{e9}", "C  D"],
            ),
            // A first name that begins as the line of the default does.
            ("2DA V2.0\nDEFAULT:\n \"DEFAULT:\" B\n0 1 2\n", &["DEFAULT:", "B"]),
            ("2DA V2.0\nDEFAULT:\n DEFAULT:x B\n0 1 2\n", &["DEFAULT:x", "B"]),
            // Even an empty name occupies a column.
            ("2DA V2.0\n\n A **** \"\" B\n0 1 2 3 4\n", &["A", "****", "", "B"]),
        ] {
            let file = cp.encode(file).unwrap();
            let mut t = TwoDa::parse(&file, cp).unwrap();
            assert_eq!(t.columns(), names);
            t.set(0, 0, Some("new".into())).unwrap();
            for written in [
                t.to_bytes_like(cp, &file),
                t.to_bytes_as(cp, Layout::Compact),
                t.to_bytes_as(cp, Layout::Aligned),
            ] {
                let written = written.unwrap();
                assert_eq!(TwoDa::parse(&written, cp).as_ref(), Ok(&t), "{}", cp.decode(&written));
            }
        }
    }

    /// The layout is measured from the header the parse reads: a quoted
    /// name is one column, and only the first line is the default's.
    #[test]
    fn a_quoted_header_keeps_its_widths_and_labels() {
        let cp = Codepage::default();
        for file in [
            "2DA V2.0\n\n      \"A B\"     C     D\nx     1         2     3\ny     4         5     6\n",
            "2DA V2.0\nDEFAULT: 7\n    DEFAULT:x     B\nx   1             2\ny   3             4\n",
        ] {
            let mut t = TwoDa::parse(file.as_bytes(), cp).unwrap();
            t.set(1, 1, Some("9".into())).unwrap();
            let written = t.to_bytes_like(cp, file.as_bytes()).unwrap();
            let want = file.replace("5     6", "9     6").replace("     4\n", "     9\n");
            assert_eq!(String::from_utf8(written).unwrap(), want);
        }
    }

    /// Only spaces and tabs separate the cells. The engine also reads
    /// files with just a CR between lines.
    #[test]
    fn a_no_break_space_is_text() {
        let cp = Codepage::default();
        let file = b"2DA V2.0\n\n A\xa0B C\xa0\n0 1 2\xa0\n\xa0\n2 3 4 \xa0\n";
        let mut t = TwoDa::parse(file, cp).unwrap();
        assert_eq!(t.columns(), ["A\u{a0}B", "C\u{a0}"]);
        assert_eq!((t.len(), t.cell(0, 1), t.cell(1, 0)), (3, Some("2\u{a0}"), None));
        assert_eq!(overlong_rows(file, cp), [(2, 3)]);
        t.set(2, 0, Some("5".into())).unwrap();
        assert_eq!(
            t.to_bytes_like(cp, file).unwrap(),
            b"2DA V2.0\n\n A\xa0B C\xa0\n0 1 2\xa0\n\xa0 **** ****\n2 5 4\n"
        );
        assert_eq!(TwoDa::parse(&t.to_bytes(cp).unwrap(), cp).unwrap(), t);
        let t = TwoDa::parse(b"2DA V2.0\rdefault: 3\r A B\x0b\r0 1 2\x0c\r", cp).unwrap();
        assert_eq!((t.default.as_deref(), t.columns()[1].as_str()), (Some("3"), "B\x0b"));
        assert_eq!(t.cell(0, 1), Some("2\x0c"));
    }
}
