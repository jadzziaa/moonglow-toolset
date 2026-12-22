//! A table's description: what the columns of a builder's own 2DA hold,
//! said in a file of text beside it (`name.2da.toml`), so that the table
//! is checked against it and its cells are chosen from lists.
//!
//! The table stays the truth: a cell keeps its value (`0x0010`), and the
//! description says the value's name (`DAMAGE_TYPE_ACID`). A list is
//! written in the file or read from a script's constants, which it then
//! cannot fall behind.
//!
//! ```toml
//! rows = "spells"                 # each row says more of spells.2da's row
//!
//! [columns.Level]
//! kind = "int"
//! min = -1
//! max = 10
//!
//! [columns.DamageType]
//! kind = "flags"                  # several of the values at once
//! constants = "nwscript"          # the script's constants...
//! prefix = "DAMAGE_TYPE_"         # ...whose names begin so
//!
//! [columns.Shape]
//! kind = "list"                   # one of the values
//! values = { Sphere = 0, Cone = 1 }
//! other = true                    # or a value typed by hand
//!
//! [columns.Class]
//! kind = "row"
//! table = "classes"
//!
//! [[rules]]                       # filled where another cell says so
//! when = { column = "Effect", is = "CURE" }
//! require = "Cures"
//! ```
//!
//! One description may be a family's: `tables = ["loot_*"]` in a file of
//! the folder (`loot.2da.toml`, or any `*.2da.toml`) describes each table
//! there whose name is so and has no description of its own. And Moonglow
//! brings descriptions of some of the game's own tables
//! ([`game_description`]), for a copy of one that has none.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use mg_2da::TwoDa;

use crate::doctor::{CellFault, TalkTables, strref_problem};

/// A value a list or a set of flags has, and its name.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub name: String,
    /// The value as a cell holds it.
    pub value: String,
}

/// What a described column holds.
#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    /// Anything.
    Text,
    Int {
        min: Option<i64>,
        max: Option<i64>,
    },
    Float {
        min: Option<f64>,
        max: Option<f64>,
    },
    /// One of the entries (or, `other`, a value of the builder's own).
    List {
        entries: Vec<Entry>,
        other: bool,
    },
    /// Any of the entries at once: their values are bits of the cell's.
    Flags {
        entries: Vec<Entry>,
    },
    /// A row's number in the table named (without `.2da`).
    Row(String),
    /// A talk-table string's number.
    StrRef,
    /// A script's name (one `ExecuteScript` runs by the cell's value): the
    /// Unused report counts the scripts the module's table names as used.
    Script,
}

/// A described column.
#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    pub kind: Kind,
    /// What the file says of it, shown with the column.
    pub note: Option<String>,
}

impl Column {
    /// Roughly the bytes it takes in a description, without its name's text.
    fn size(&self) -> usize {
        let kind = match &self.kind {
            Kind::List { entries, .. } | Kind::Flags { entries } => {
                entries.capacity() * size_of::<Entry>()
                    + entries.iter().map(|e| e.name.len() + e.value.len()).sum::<usize>()
            }
            Kind::Row(table) => table.len(),
            _ => 0,
        };
        size_of::<(String, Column)>() + kind + self.note.as_ref().map_or(0, String::len)
    }
}

/// A rule between cells: where `column` is `is` (a name or a value),
/// `require` is filled.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub column: String,
    pub is: String,
    pub require: String,
}

/// A table's description.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Description {
    /// The names of the tables it describes, beside its own (`loot_*`: a
    /// family's; `*` any run of letters, `?` one): empty, the table of
    /// its file's name alone.
    pub tables: Vec<String>,
    /// The table (without `.2da`) each of whose rows this table's row of
    /// the same number says more of.
    pub rows: Option<String>,
    pub columns: Vec<(String, Column)>,
    pub rules: Vec<Rule>,
    /// What was not understood, which leaves the rest as it reads: a
    /// script's constant that is not a plain number, a key unknown.
    pub notes: Vec<String>,
    /// Of [`Description::read`], the columns and rules it could not read
    /// and left out (each also among `notes`, by its line): what Verify
    /// and `mg 2da-check` report one by one. Always empty from
    /// [`Description::parse`], which stops at the first.
    pub mistakes: Vec<String>,
}

/// The description file of the table at `table` (`name.2da` gives
/// `name.2da.toml`, beside it).
pub fn path_beside(table: &Path) -> PathBuf {
    let mut name = table.file_name().map(|n| n.to_os_string()).unwrap_or_default();
    name.push(".toml");
    table.with_file_name(name)
}

/// Whether a table's name (without `.2da`) is one a description's
/// `tables` names: `*` any run of letters, `?` one, whatever their case.
pub fn names_table(pattern: &str, name: &str) -> bool {
    let p = mg_core::text::strip_suffix_ascii_ci(pattern.trim(), ".2da").as_bytes();
    let n = name.as_bytes();
    let (mut pi, mut ni) = (0usize, 0usize);
    let mut star: Option<(usize, usize)> = None;
    while ni < n.len() {
        if pi < p.len() && (p[pi] == b'?' || p[pi].eq_ignore_ascii_case(&n[ni])) {
            pi += 1;
            ni += 1;
        } else if pi < p.len() && p[pi] == b'*' {
            star = Some((pi, ni));
            pi += 1;
        } else if let Some((sp, mut sn)) = star {
            sn += 1;
            star = Some((sp, sn));
            pi = sp + 1;
            ni = sn;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == b'*' {
        pi += 1;
    }
    pi == p.len()
}

/// The names a description file says it describes (its `tables`), read
/// alone: no lists are read from scripts for it.
fn tables_of(file: &Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(file) else { return Vec::new() };
    let Ok(t) = text.parse::<toml::Table>() else { return Vec::new() };
    patterns(&t)
}

fn patterns(t: &toml::Table) -> Vec<String> {
    match t.get("tables") {
        Some(toml::Value::String(s)) => vec![s.clone()],
        Some(toml::Value::Array(a)) => {
            a.iter().filter_map(|v| v.as_str()).map(str::to_string).collect()
        }
        _ => Vec::new(),
    }
}

/// How closely a pattern names a table: its letters that are not `*` or
/// `?` (`loot_gold*` before `loot_*`).
fn closeness(pattern: &str) -> usize {
    pattern.chars().filter(|c| *c != '*' && *c != '?').count()
}

/// Of the description files `files` (each with the tables it names), the
/// one that describes the table `name`: the closest pattern, then the
/// first file by name.
fn family_of<'a>(name: &str, files: &'a [(PathBuf, Vec<String>)]) -> Option<&'a Path> {
    files
        .iter()
        .filter_map(|(file, names)| {
            let best = names.iter().filter(|p| names_table(p, name)).map(|p| closeness(p)).max()?;
            Some((best, file))
        })
        .max_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(a.1)))
        .map(|(_, f)| f.as_path())
}

/// The description files of a folder that name tables of a family
/// (`tables = […]`), each with the names.
fn families_in(dir: &Path) -> Vec<(PathBuf, Vec<String>)> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut out: Vec<(PathBuf, Vec<String>)> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.to_string_lossy().to_ascii_lowercase().ends_with(".2da.toml"))
        .map(|p| {
            let names = tables_of(&p);
            (p, names)
        })
        .filter(|(_, names)| !names.is_empty())
        .collect();
    out.sort();
    out
}

/// The description of the table at `table` (its file, or where its file
/// would be): `name.2da.toml` beside it, else a family's in its folder
/// (a `*.2da.toml` whose `tables` name it). `None`: neither is there.
pub fn find_for(table: &Path) -> Option<PathBuf> {
    Families::default().find(table)
}

/// Verify asks for many tables in each folder. Read the family patterns
/// once for that run, after checking for each table's own description.
#[derive(Default)]
pub(crate) struct Families(HashMap<PathBuf, Vec<(PathBuf, Vec<String>)>>);

impl Families {
    pub(crate) fn find(&mut self, table: &Path) -> Option<PathBuf> {
        let own = path_beside(table);
        if own.is_file() {
            return Some(own);
        }
        let name = table.file_stem()?.to_string_lossy();
        let dir = table.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        let files = self.0.entry(dir.to_path_buf()).or_insert_with(|| families_in(dir));
        family_of(&name, files).map(Path::to_path_buf)
    }
}

/// Where the module's table would be on disk, for its description: its
/// file (a nasher project's source, a module folder's file), or, for a
/// module kept in one file, beside that file.
pub fn table_in_module(module: &crate::Module, key: &mg_resman::ResKey) -> Option<PathBuf> {
    if let Some(file) = module.file_of(key) {
        return Some(file.to_path_buf());
    }
    match &module.location {
        Some(crate::ModuleLocation::Archive(path)) => Some(path.with_file_name(key.to_string())),
        _ => None,
    }
}

/// The description of one of the module's tables that is there
/// ([`find_for`] where [`table_in_module`] puts it).
pub fn description_in_module(module: &crate::Module, key: &mg_resman::ResKey) -> Option<PathBuf> {
    find_for(&table_in_module(module, key)?)
}

/// The description Moonglow brings of one of the game's own tables, by
/// its name (from nwn.wiki's pages on it): a table of that name with no
/// description of the builder's is held to it, its lists and flags shown
/// by name.
pub fn game_description(name: &str) -> Option<&'static str> {
    match mg_core::text::strip_suffix_ascii_ci(name, ".2da").to_ascii_lowercase().as_str() {
        "spells" => Some(include_str!("table_desc/spells.2da.toml")),
        "baseitems" => Some(include_str!("table_desc/baseitems.2da.toml")),
        _ => None,
    }
}

/// Where the description of one of a module's tables would be: beside
/// the table's file (a nasher project's source, a module folder's file),
/// or, for a module kept in one file, beside that file (`loot.2da.toml`
/// in the folder `my.mod` is in).
pub fn path_in_module(module: &crate::Module, key: &mg_resman::ResKey) -> Option<PathBuf> {
    Some(path_beside(&table_in_module(module, key)?))
}

/// The folders a build fills, which the walk passes over.
const BUILT: [&str; 6] = ["target", "node_modules", "build", "dist", "bin", "obj"];

/// The files of a folder (a repository, a project) and of those in it,
/// for what a description names: a script by its name, a table by its.
#[derive(Debug, Clone, Default)]
pub struct Beside {
    files: Vec<PathBuf>,
}

impl Beside {
    /// The folder a table's description looks in for what it names: the
    /// repository or project the table is in (the nearest folder above it
    /// with a `nasher.cfg` or a `.git`), else the table's own folder.
    pub fn root_of(table: &Path) -> PathBuf {
        let own = table.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        let own = own.canonicalize().unwrap_or_else(|_| own.to_path_buf());
        let root = own
            .ancestors()
            .find(|d| d.join("nasher.cfg").is_file() || d.join(".git").exists())
            .unwrap_or(&own);
        // (A table in a folder the walk passes over, a build's or one
        // whose name begins with a dot: its own folder, which is walked.)
        let passed_over = own.strip_prefix(root).is_ok_and(|inside| {
            inside.components().any(|c| {
                let name = c.as_os_str().to_string_lossy();
                name.starts_with('.') || BUILT.iter().any(|b| name.eq_ignore_ascii_case(b))
            })
        });
        if passed_over { own.clone() } else { root.to_path_buf() }
    }

    /// The files under `root`: not those of folders whose names begin
    /// with a dot, nor of the folders a build fills (`target`,
    /// `node_modules`, `build`, `dist`, `bin`, `obj`), which hold no
    /// sources and may be very large.
    pub fn of(root: &Path) -> Beside {
        let mut files = Vec::new();
        let mut dirs = vec![root.to_path_buf()];
        while let Some(dir) = dirs.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if name.starts_with('.') {
                    continue;
                }
                match e.file_type() {
                    Ok(t) if t.is_dir() => {
                        if !BUILT.iter().any(|b| name.eq_ignore_ascii_case(b)) {
                            dirs.push(e.path());
                        }
                    }
                    Ok(_) if mg_resman::is_file_or_link_to_one(&e) => files.push(e.path()),
                    _ => {}
                }
            }
        }
        files.sort();
        Beside { files }
    }

    /// Every file walked.
    pub fn files(&self) -> &[PathBuf] {
        &self.files
    }

    /// A table of the folder's file, by its name: where it is.
    pub fn table_file(&self, name: &str) -> Option<&Path> {
        self.named(name, "2da")
    }

    /// A table of the folder, by its name.
    pub fn table(&self, name: &str, codepage: mg_core::Codepage) -> Option<TwoDa> {
        let data = std::fs::read(self.named(name, "2da")?).ok()?;
        TwoDa::parse(&data, codepage).ok()
    }

    fn named(&self, name: &str, extension: &str) -> Option<&Path> {
        let file = format!("{name}.{extension}");
        self.files
            .iter()
            .find(|p| {
                p.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(&file))
            })
            .map(PathBuf::as_path)
    }

    /// A script's source, by its name.
    pub fn script(&self, name: &str) -> Option<Vec<u8>> {
        std::fs::read(self.named(name, "nss")?).ok()
    }

    /// How many rows a table of the folder has, by its name.
    pub fn rows_of(&self, name: &str, codepage: mg_core::Codepage) -> Option<usize> {
        self.table(name, codepage).map(|t| t.len())
    }

    /// The tables of the folder that have a description: each with its
    /// description's file (beside it, or a family's in its folder).
    pub fn described(&self) -> Vec<(PathBuf, PathBuf)> {
        let mut families: std::collections::HashMap<PathBuf, Vec<(PathBuf, Vec<String>)>> =
            Default::default();
        let mut out: Vec<(PathBuf, PathBuf)> = Vec::new();
        for p in self
            .files
            .iter()
            .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("2da")))
        {
            let own = path_beside(p);
            if self.files.binary_search(&own).is_ok() {
                out.push((p.clone(), own));
                continue;
            }
            let dir = p.parent().unwrap_or(Path::new(".")).to_path_buf();
            let in_dir = families.entry(dir.clone()).or_insert_with(|| {
                self.files
                    .iter()
                    .filter(|f| f.parent() == Some(dir.as_path()))
                    .filter(|f| f.to_string_lossy().to_ascii_lowercase().ends_with(".2da.toml"))
                    .map(|f| (f.clone(), tables_of(f)))
                    .filter(|(_, names)| !names.is_empty())
                    .collect()
            });
            let name = p.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if let Some(family) = family_of(&name, in_dir) {
                out.push((p.clone(), family.to_path_buf()));
            }
        }
        // The walk is sorted and each table contributes at most one pair.
        out
    }
}

/// A script's constants whose names begin with `prefix`, each with its
/// value: a number as written, or what an expression of whole numbers and
/// the script's other constants comes to (`A | B`, `1 << 3`); with `text`,
/// a string constant's text too. And how many could not be worked out (a
/// function's result).
///
/// The scripts it includes are read too (`script` reads one by its name):
/// their constants are listed with its own, and a constant made of theirs
/// is worked out.
pub(crate) fn constants_in(
    source: &[u8],
    prefix: &str,
    text: bool,
    script: &dyn Fn(&str) -> Option<Arc<[u8]>>,
) -> (Vec<Entry>, usize) {
    // The script and those it includes, each once, those included first
    // (as the compiler reads them).
    fn gather(
        source: &[u8],
        script: &dyn Fn(&str) -> Option<Arc<[u8]>>,
        seen: &mut HashSet<String>,
        out: &mut Vec<mg_script::outline::Outline>,
    ) {
        let outline = mg_script::outline::outline(source);
        for include in &outline.includes {
            let name =
                mg_core::text::strip_suffix_ascii_ci(&include.name, ".nss").to_ascii_lowercase();
            if seen.len() > 64 || !seen.insert(name.clone()) {
                continue;
            }
            if let Some(included) = script(&name) {
                gather(&included, script, seen, out);
            }
        }
        out.push(outline);
    }
    let mut outlines = Vec::new();
    gather(source, script, &mut HashSet::new(), &mut outlines);
    // (Each once: a script that includes itself, or one included twice.)
    let mut globals: Vec<&mg_script::outline::Global> = Vec::new();
    let mut seen_globals: HashSet<&str> = HashSet::new();
    for g in outlines.iter().flat_map(|o| o.globals.iter()) {
        if seen_globals.insert(g.name.as_str()) {
            globals.push(g);
        }
    }
    // (A constant may be made of others of its script, or of one it
    // includes: `A | B`.)
    let given = |g: &&&mg_script::outline::Global| g.is_const || g.value.is_some();
    let mut known: HashMap<&str, i64> = HashMap::new();
    for g in globals.iter().filter(given) {
        if let Some(v) = g.value.as_deref().and_then(|v| evaluate(v, &known)) {
            known.insert(g.name.as_str(), v);
        }
    }
    let (mut entries, mut unread) = (Vec::new(), 0);
    let mut seen_entries: HashSet<&str> = HashSet::new();
    // (Constants, and the globals given a value: the game's own
    // `nwscript` declares its constants so, `int DAMAGE_TYPE_ACID =
    // 16;`.)
    for g in globals.iter().filter(given).filter(|g| g.name.starts_with(prefix)) {
        // A number as written, a text or a fraction as it is, or what an
        // expression of whole numbers comes to.
        let written = g.value.as_deref().map(str::trim);
        let quoted = written
            .filter(|v| text && g.ty == "string" && v.len() >= 2)
            .and_then(|v| v.strip_prefix('"')?.strip_suffix('"'))
            .map(str::to_string);
        let written = written.map(|v| v.trim_matches('"').to_string());
        let plain = written.filter(|v| whole(v).is_some() || v.parse::<f64>().is_ok());
        let value =
            quoted.or(plain).or_else(|| known.get(g.name.as_str()).map(ToString::to_string));
        match value {
            Some(value) if seen_entries.insert(g.name.as_str()) => {
                entries.push(Entry { name: g.name.clone(), value });
            }
            Some(_) => {}
            None => unread += 1,
        }
    }
    (entries, unread)
}

/// A cell's or a value's number: an integer as the game reads one (a
/// sign, decimal or `0x`), with nothing after it. (Wider than the game's
/// own 32 bits, so that a flag of the highest bit, `0x80000000`, is the
/// bit and not a negative number.)
pub fn whole(text: &str) -> Option<i64> {
    let s = text.trim();
    let (negative, digits) = match s.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, s.strip_prefix('+').unwrap_or(s)),
    };
    let v = match digits.get(..2) {
        Some("0x" | "0X") => i64::from_str_radix(&digits[2..], 16).ok()?,
        _ if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) => {
            digits.parse::<i64>().ok()?
        }
        _ => return None,
    };
    Some(if negative { -v } else { v })
}

/// What a constant's expression comes to: whole numbers and the names
/// in `known`, with `| & ^ ~ << >> + - *` and brackets, as NWScript
/// reads them. `None` for anything else, and for one nested deeper than
/// 64 brackets and signs (no constant is; a crafted one of thousands
/// overflowed the stack).
fn evaluate(text: &str, known: &HashMap<&str, i64>) -> Option<i64> {
    const MOST_NESTED: usize = 64;
    #[derive(Clone, Debug, PartialEq)]
    enum Tok {
        Num(i64),
        Op(&'static str),
    }
    const OPS: [&str; 11] = ["<<", ">>", "|", "&", "^", "~", "+", "-", "*", "(", ")"];
    let mut toks = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        if let Some(op) = OPS.iter().find(|op| rest.starts_with(**op)) {
            toks.push(Tok::Op(op));
            rest = rest[op.len()..].trim_start();
            continue;
        }
        let end =
            rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(rest.len());
        if end == 0 {
            return None;
        }
        let word = &rest[..end];
        let value = whole(word).or_else(|| known.get(word).copied())?;
        toks.push(Tok::Num(value));
        rest = rest[end..].trim_start();
    }
    // Lowest first: | ^ & shifts, + and -, *, then a sign or ~ and brackets.
    // (`nested`: the brackets and signs it is within, which a constant
    // of a crafted script may have thousands of, each a call deeper.)
    fn level(toks: &[Tok], at: &mut usize, depth: usize, nested: usize) -> Option<i64> {
        if nested > MOST_NESTED {
            return None;
        }
        const LEVELS: [&[&str]; 6] = [&["|"], &["^"], &["&"], &["<<", ">>"], &["+", "-"], &["*"]];
        if depth == LEVELS.len() {
            return match toks.get(*at)? {
                Tok::Num(v) => {
                    *at += 1;
                    Some(*v)
                }
                Tok::Op("(") => {
                    *at += 1;
                    let v = level(toks, at, 0, nested + 1)?;
                    (toks.get(*at) == Some(&Tok::Op(")"))).then(|| *at += 1)?;
                    Some(v)
                }
                Tok::Op(op @ ("-" | "~" | "+")) => {
                    *at += 1;
                    let v = level(toks, at, depth, nested + 1)?;
                    Some(match *op {
                        "-" => v.checked_neg()?,
                        "~" => !v & 0xFFFF_FFFF,
                        _ => v,
                    })
                }
                Tok::Op(_) => None,
            };
        }
        let mut left = level(toks, at, depth + 1, nested)?;
        while let Some(Tok::Op(op)) = toks.get(*at)
            && LEVELS[depth].contains(op)
        {
            *at += 1;
            let right = level(toks, at, depth + 1, nested)?;
            left = match *op {
                "|" => left | right,
                "^" => left ^ right,
                "&" => left & right,
                "<<" => left.checked_shl(u32::try_from(right).ok()?)?,
                ">>" => left.checked_shr(u32::try_from(right).ok()?)?,
                "+" => left.checked_add(right)?,
                "-" => left.checked_sub(right)?,
                _ => left.checked_mul(right)?,
            };
        }
        Some(left)
    }
    let mut at = 0;
    let value = level(&toks, &mut at, 0, 0)?;
    (at == toks.len()).then_some(value)
}

/// Whether a cell is an entry's value: as numbers where both are, else as
/// text whatever its case.
fn same(cell: &str, value: &str) -> bool {
    match (whole(cell), whole(value)) {
        (Some(a), Some(b)) => a == b,
        _ => match (cell.trim().parse::<f64>(), value.trim().parse::<f64>()) {
            (Ok(a), Ok(b)) => a == b,
            _ => cell.trim().eq_ignore_ascii_case(value.trim()),
        },
    }
}

/// The entry `name` names: the one spelled so, else, its ASCII case aside,
/// the first of those that have it where all of them have one value. None
/// for no entry, and for names of different values (`Fire` and `FIRE` are
/// two, and `fire` is neither's).
fn entry_named<'e>(entries: &'e [Entry], name: &str) -> Option<&'e Entry> {
    let pick = |is: &dyn Fn(&Entry) -> bool| {
        let mut found = entries.iter().filter(|e| is(e));
        let first = found.next()?;
        found.all(|e| same(&e.value, &first.value)).then_some(first)
    };
    if name.is_empty() || whole(name).is_some() || name.parse::<f64>().is_ok() {
        return None;
    }
    pick(&|e| e.name == name).or_else(|| pick(&|e| e.name.eq_ignore_ascii_case(name)))
}

impl Kind {
    /// The entries of a list or of flags.
    pub fn entries(&self) -> &[Entry] {
        match self {
            Kind::List { entries, .. } | Kind::Flags { entries } => entries,
            _ => &[],
        }
    }

    /// A cell's value by name: a list's entry, or the flags it has (those
    /// no entry names, as a number).
    pub fn named(&self, cell: &str) -> Option<String> {
        match self {
            Kind::List { entries, .. } => {
                entries.iter().find(|e| same(cell, &e.value)).map(|e| e.name.clone())
            }
            Kind::Flags { entries } => {
                let bits = whole(cell)?;
                let (set, rest) = flags_of(entries, bits);
                // (A name for several flags together is left out where
                // each of them is named: `A | B`, not `A | B | BOTH`.)
                let value = |e: &Entry| whole(&e.value).unwrap_or(0);
                let singles = set
                    .iter()
                    .map(|e| value(e))
                    .filter(|v| v.count_ones() == 1)
                    .fold(0, |a, v| a | v);
                let mut names: Vec<String> = set
                    .iter()
                    .filter(|e| value(e).count_ones() == 1 || value(e) & !singles != 0)
                    .map(|e| e.name.clone())
                    .collect();
                if rest != 0 {
                    names.push(format!("{rest:#X}"));
                }
                (!names.is_empty()).then(|| names.join(" | "))
            }
            _ => None,
        }
    }

    /// A cell for a set of flags (`None`: no flag, an empty cell), written
    /// as the cell was (`was`), or else as the entries' own values are:
    /// hexadecimal as wide, or decimal.
    pub fn flags_cell(&self, bits: i64, was: Option<&str>) -> Option<String> {
        if bits == 0 {
            return None;
        }
        let is_hex = |v: &&str| v.starts_with("0x") || v.starts_with("0X");
        let width = match was.map(str::trim).filter(|v| whole(v).is_some()) {
            Some(was) => Some(was).filter(is_hex).map(|v| v.len() - 2),
            None => self
                .entries()
                .iter()
                .map(|e| e.value.trim())
                .filter(is_hex)
                .map(|v| v.len() - 2)
                .max(),
        };
        match width {
            Some(width) => Some(format!("0x{bits:0width$X}")),
            None => Some(bits.to_string()),
        }
    }

    /// The value a cell holds a name in place of, where that is all that is
    /// wrong with it: a list's name (that of an entry, its case aside where
    /// no other entry of another value has it) or the names of flags
    /// joined by `|` (each one flag, none of them zero), as the column writes
    /// its values (`flags_cell`). `None` for a cell that is not wrong, for any
    /// number (a float too), for a list of values of the builder's own, for
    /// a name the column lacks or two entries of different values share, and
    /// where the value would leave the cell wrong.
    pub fn name_fix(&self, cell: &str) -> Option<String> {
        if !matches!(self, Kind::List { other: false, .. } | Kind::Flags { .. }) {
            return None;
        }
        cell_fault(self, cell, None, TalkTables::default())?;
        let fix = match self {
            Kind::Flags { entries } => {
                let mut bits = 0;
                for part in cell.split('|') {
                    let flag = entry_named(entries, part.trim())?;
                    bits |= whole(&flag.value).filter(|v| *v != 0)?;
                }
                self.flags_cell(bits, Some(cell))?
            }
            _ => entry_named(self.entries(), cell.trim())?.value.clone(),
        };
        cell_fault(self, &fix, None, TalkTables::default()).is_none().then_some(fix)
    }

    /// In a few words, for a column's tip.
    pub fn words(&self) -> String {
        let range = |min: Option<String>, max: Option<String>| match (min, max) {
            (Some(a), Some(b)) => format!(" from {a} to {b}"),
            (Some(a), None) => format!(" of {a} or more"),
            (None, Some(b)) => format!(" of {b} or less"),
            (None, None) => String::new(),
        };
        match self {
            Kind::Text => "text".to_string(),
            Kind::Int { min, max } => {
                format!("a number{}", range(min.map(|v| v.to_string()), max.map(|v| v.to_string())))
            }
            Kind::Float { min, max } => format!(
                "a number with a fraction{}",
                range(min.map(|v| v.to_string()), max.map(|v| v.to_string()))
            ),
            Kind::List { entries, other: false } => format!("one of {} values", entries.len()),
            Kind::List { entries, other: true } => {
                format!("one of {} values, or another", entries.len())
            }
            Kind::Flags { entries } => format!("any of {} flags", entries.len()),
            Kind::Row(table) => format!("a row of {table}.2da"),
            Kind::StrRef => "a talk-table string's number".to_string(),
            Kind::Script => "a script's name".to_string(),
        }
    }
}

/// The entries whose bits are all in `bits` (a flag of several bits where
/// each is set, and none of its bits another's alone), and the bits no
/// entry has.
pub fn flags_of(entries: &[Entry], bits: i64) -> (Vec<&Entry>, i64) {
    let mut rest = bits;
    let mut set = Vec::new();
    for e in entries {
        let Some(v) = whole(&e.value).filter(|v| *v != 0) else { continue };
        if bits & v == v {
            set.push(e);
            rest &= !v;
        }
    }
    (set, rest)
}

fn text(table: &toml::Table, key: &str) -> Option<String> {
    table.get(key).and_then(|v| v.as_str()).map(str::to_string)
}

/// A value of the file as a cell holds it: a number as written in the
/// table's own way is given as text (`"0x0010"`), an integer as itself.
fn cell_text(v: &toml::Value) -> Option<String> {
    match v {
        toml::Value::String(s) => Some(s.clone()),
        toml::Value::Integer(i) => Some(i.to_string()),
        toml::Value::Float(f) => Some(f.to_string()),
        toml::Value::Boolean(b) => Some(u8::from(*b).to_string()),
        _ => None,
    }
}

/// Where a description's parts are written, for the lines its messages
/// name.
struct Lines<'s> {
    source: &'s str,
    file: Option<toml::Spanned<toml::de::DeTable<'s>>>,
}

impl<'s> Lines<'s> {
    fn new(source: &'s str) -> Lines<'s> {
        Lines { source, file: toml::de::DeTable::parse(source).ok() }
    }

    /// The line of the key at `path` (`columns`, a column's name, a key
    /// of it), or of as much of the path as is there.
    fn key(&self, path: &[&str]) -> usize {
        let mut line = 1;
        let mut table = self.file.as_ref().map(|f| f.get_ref());
        for part in path {
            let Some(t) = table else { break };
            let Some((k, v)) = t.iter().find(|(k, _)| k.get_ref() == *part) else { break };
            line = crate::project_file::line_of(self.source, k.span().start);
            table = match v.get_ref() {
                toml::de::DeValue::Table(t) => Some(t),
                _ => None,
            };
        }
        line
    }

    /// The line of rule `i` (from 0).
    fn rule(&self, i: usize) -> usize {
        let rules = (self.file.as_ref())
            .and_then(|f| f.get_ref().iter().find(|(k, _)| k.get_ref() == "rules"));
        let at = rules.and_then(|(_, v)| match v.get_ref() {
            toml::de::DeValue::Array(a) => a.get(i).map(|r| r.span().start),
            _ => None,
        });
        at.map_or_else(|| self.key(&["rules"]), |at| crate::project_file::line_of(self.source, at))
    }
}

/// How a description's mistakes are taken: the first an error
/// ([`Description::parse`]), or each a note and the rest read
/// ([`Description::read`]); either way by its line.
struct Said<'s> {
    keep: bool,
    lines: Lines<'s>,
    /// Asked for room before a part is kept ([`Description::parse_within`]).
    hold: &'s dyn Fn(usize) -> Result<(), String>,
}

impl Said<'_> {
    /// A column or a rule that cannot be read.
    fn mistake(&self, d: &mut Description, line: usize, message: String) -> Result<(), String> {
        let message = format!("line {line}: {message}");
        if !self.keep {
            return Err(message);
        }
        d.notes.push(message.clone());
        d.mistakes.push(message);
        Ok(())
    }

    /// What is not understood and leaves the rest as it reads.
    fn note(&self, notes: &mut Vec<String>, line: usize, message: String) -> Result<(), String> {
        let message = if self.keep { format!("line {line}: {message}") } else { message };
        (self.hold)(size_of::<String>() + message.len())?;
        notes.push(message);
        Ok(())
    }
}

/// A column's mistake: the key of it that is wrong (none: the column
/// itself), and what is.
type Mistake = (&'static str, String);

impl Description {
    /// Reads a description. `script` reads a script's source by name
    /// (without `.nss`), for the lists that are a script's constants. A
    /// column or a rule that cannot be read is an error, by its line
    /// (`line 12: column Damage: "flag" is no kind…`), and nothing is
    /// described: what a check of the tables wants.
    pub fn parse(
        source: &str,
        script: &dyn Fn(&str) -> Option<Vec<u8>>,
    ) -> Result<Description, String> {
        Self::read_as(source, script, false, &|_| Ok(()))
    }

    /// [`Description::parse`] for a caller with only so much room: `hold`
    /// is asked for roughly the bytes of each part before the description
    /// keeps it (a script's constants again for each column that lists
    /// them), and its error ends the read. What is let go of by the end
    /// (the file and the scripts as parsed) is not asked for.
    pub fn parse_within(
        source: &str,
        script: &dyn Fn(&str) -> Option<Vec<u8>>,
        hold: &dyn Fn(usize) -> Result<(), String>,
    ) -> Result<Description, String> {
        Self::read_as(source, script, false, hold)
    }

    /// [`Description::parse`] for the builder at work on the table: a
    /// column or a rule that cannot be read is a note by its line and is
    /// left out, and the rest of the description is read (one `kind`
    /// mistyped among forty columns left none of them described). Only a
    /// file that is no TOML at all is an error. Every note begins with
    /// its line.
    pub fn read(
        source: &str,
        script: &dyn Fn(&str) -> Option<Vec<u8>>,
    ) -> Result<Description, String> {
        Self::read_as(source, script, true, &|_| Ok(()))
    }

    fn read_as(
        source: &str,
        script: &dyn Fn(&str) -> Option<Vec<u8>>,
        keep: bool,
        hold: &dyn Fn(usize) -> Result<(), String>,
    ) -> Result<Description, String> {
        let file: toml::Table = source.parse().map_err(|e| format!("{e}"))?;
        let said = Said { keep, lines: Lines::new(source), hold };
        let mut d = Description { rows: text(&file, "rows"), ..Default::default() };
        d.tables = patterns(&file);
        hold(
            size_of::<Description>()
                + d.rows.as_ref().map_or(0, String::len)
                + d.tables.iter().map(|t| size_of::<String>() + t.len()).sum::<usize>(),
        )?;
        for key in file.keys() {
            if !["rows", "columns", "rules", "tables"].contains(&key.as_str()) {
                let line = said.lines.key(&[key]);
                said.note(&mut d.notes, line, format!("\"{key}\" is not a key this reads"))?;
            }
        }
        let none = toml::Table::new();
        let columns = match file.get("columns") {
            Some(toml::Value::Table(t)) => t,
            Some(_) => {
                let message = "\"columns\" is not a table of columns".to_string();
                said.mistake(&mut d, said.lines.key(&["columns"]), message)?;
                &none
            }
            None => &none,
        };
        for (name, column) in columns {
            let Some(c) = column.as_table() else {
                let message = format!("column {name}: not a table ([columns.{name}])");
                said.mistake(&mut d, said.lines.key(&["columns", name]), message)?;
                continue;
            };
            match d.kind(name, c, script, &said) {
                Ok(kind) => {
                    let column = Column { kind, note: text(c, "note") };
                    hold(name.len() + column.size())?;
                    d.columns.push((name.clone(), column));
                }
                Err((key, message)) => {
                    let line = said.lines.key(&["columns", name, key]);
                    said.mistake(&mut d, line, message)?;
                }
            }
        }
        let rules: &[toml::Value] = match file.get("rules") {
            Some(toml::Value::Array(a)) => a,
            Some(_) => {
                let message = "\"rules\" is not a list ([[rules]])".to_string();
                said.mistake(&mut d, said.lines.key(&["rules"]), message)?;
                &[]
            }
            None => &[],
        };
        for (i, rule) in rules.iter().enumerate() {
            let at = i + 1;
            let when = rule.get("when").and_then(|w| w.as_table());
            let column = when.and_then(|w| text(w, "column"));
            let is = when.and_then(|w| w.get("is")).and_then(cell_text);
            let require = rule.get("require").and_then(|r| r.as_str());
            match (column, is, require) {
                (Some(column), Some(is), Some(require)) => {
                    hold(size_of::<Rule>() + column.len() + is.len() + require.len())?;
                    d.rules.push(Rule { column, is, require: require.to_string() });
                }
                _ => {
                    let message = format!(
                        "rule {at}: it reads `when = {{ column = \"…\", is = \"…\" }}` and \
                         `require = \"…\"`"
                    );
                    said.mistake(&mut d, said.lines.rule(i), message)?;
                }
            }
        }
        Ok(d)
    }

    fn kind(
        &mut self,
        name: &str,
        c: &toml::Table,
        script: &dyn Fn(&str) -> Option<Vec<u8>>,
        said: &Said,
    ) -> Result<Kind, Mistake> {
        let int = |key: &str| c.get(key).and_then(|v| v.as_integer());
        let float = |key: &str| {
            c.get(key).and_then(|v| v.as_float().or_else(|| v.as_integer().map(|i| i as f64)))
        };
        let kind = text(c, "kind").unwrap_or_else(|| "text".to_string());
        Ok(match kind.as_str() {
            "text" => Kind::Text,
            "int" => Kind::Int { min: int("min"), max: int("max") },
            "float" => Kind::Float { min: float("min"), max: float("max") },
            "strref" => Kind::StrRef,
            "script" => Kind::Script,
            "row" => match text(c, "table") {
                Some(table) => Kind::Row(
                    mg_core::text::strip_suffix_ascii_ci(&table, ".2da").to_ascii_lowercase(),
                ),
                None => {
                    let message = format!("column {name}: a row of which table? (table = \"…\")");
                    return Err(("kind", message));
                }
            },
            "list" | "flags" => {
                let entries = self.entries(name, c, script, said)?;
                if entries.is_empty() {
                    let message = format!(
                        "column {name}: no values (values = {{ NAME = 1 }}, or constants = \
                         \"script\" with prefix = \"…\")"
                    );
                    return Err(("kind", message));
                }
                match kind.as_str() {
                    "list" => Kind::List {
                        entries,
                        other: c.get("other").and_then(|v| v.as_bool()).unwrap_or(false),
                    },
                    _ => {
                        if let Some(e) = entries.iter().find(|e| whole(&e.value).is_none()) {
                            let message = format!(
                                "column {name}: the flag {} is not a whole number ({})",
                                e.name, e.value
                            );
                            return Err(("values", message));
                        }
                        Kind::Flags { entries }
                    }
                }
            }
            other => {
                let message = format!(
                    "column {name}: \"{other}\" is no kind (text, int, float, list, flags, row, \
                     strref)"
                );
                return Err(("kind", message));
            }
        })
    }

    /// A list's or flags' entries: those written, then a script's
    /// constants; ordered by value where the values are numbers.
    fn entries(
        &mut self,
        name: &str,
        c: &toml::Table,
        script: &dyn Fn(&str) -> Option<Vec<u8>>,
        said: &Said,
    ) -> Result<Vec<Entry>, Mistake> {
        let mut entries: Vec<Entry> = Vec::new();
        match c.get("values") {
            Some(toml::Value::Table(values)) => {
                for (n, v) in values {
                    let Some(value) = cell_text(v) else {
                        let message = format!("column {name}: the value of {n} is not a value");
                        return Err(("values", message));
                    };
                    entries.push(Entry { name: n.clone(), value });
                }
            }
            Some(_) => {
                let message =
                    format!("column {name}: values are written {{ NAME = 1, OTHER = 2 }}");
                return Err(("values", message));
            }
            None => {}
        }
        if let Some(from) = text(c, "constants") {
            let prefix = text(c, "prefix").unwrap_or_default();
            let from = mg_core::text::strip_suffix_ascii_ci(&from, ".nss");
            let Some(source) = script(from) else {
                return Err((
                    "constants",
                    format!("column {name}: the script {from} was not found"),
                ));
            };
            let (found, unread) =
                constants_in(&source, &prefix, false, &|n| script(n).map(Arc::from));
            // The script already gives each name once. Look only in the
            // written values for names that would replace one of those.
            let explicit = c.get("values").and_then(toml::Value::as_table);
            entries.extend(
                found
                    .into_iter()
                    .filter(|e| explicit.is_none_or(|values| !values.contains_key(&e.name))),
            );
            if unread > 0 {
                let message = format!(
                    "column {name}: {unread} of {from}'s values that begin {prefix} are not \
                     numbers that can be worked out (a global given by a function as the \
                     script runs: no const can be, the compiler refuses it), and are left out"
                );
                let line = said.lines.key(&["columns", name, "constants"]);
                said.note(&mut self.notes, line, message).map_err(|e| ("constants", e))?;
            }
        }
        // A label or a fraction keeps its place in the list. Sort only
        // runs of whole numbers, including names tied on the same value.
        // Comparing text equal to every integer isn't a total order.
        for numbers in entries.split_mut(|e| whole(&e.value).is_none()) {
            numbers.sort_unstable_by(|a, b| {
                whole(&a.value).cmp(&whole(&b.value)).then_with(|| a.name.cmp(&b.name))
            });
        }
        Ok(entries)
    }

    /// A column's description, whatever the case of its name.
    pub fn column(&self, name: &str) -> Option<&Column> {
        self.columns.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, c)| c)
    }

    /// What is wrong in the cells of `t` by this description: a value no
    /// list has, a flag no entry names, a number that is none or out of
    /// its range, a row that is not there (`rows_of`: how many rows a
    /// table has), a string that is not there, a cell empty where a rule
    /// wants it filled; and a row past the end of the table whose rows
    /// these are.
    pub fn faults(
        &self,
        t: &TwoDa,
        rows_of: &dyn Fn(&str) -> Option<usize>,
        tlk: TalkTables,
    ) -> Vec<CellFault> {
        let Ok(out) =
            self.faults_within(t, rows_of, tlk, |_| Ok::<_, std::convert::Infallible>(()));
        out
    }

    /// Like [`Self::faults`], asking for room before retaining each report.
    /// Many rules can each report a fault on every row of a small table.
    pub fn faults_within<E>(
        &self,
        t: &TwoDa,
        rows_of: &dyn Fn(&str) -> Option<usize>,
        tlk: TalkTables,
        hold: impl FnMut(usize) -> Result<(), E>,
    ) -> Result<Vec<CellFault>, E> {
        self.faults_in(t, 0..t.len(), rows_of, tlk, hold)
    }

    /// Like [`Self::faults`], checking only the given row indices.
    pub fn faults_rows(
        &self,
        t: &TwoDa,
        rows: &[usize],
        rows_of: &dyn Fn(&str) -> Option<usize>,
        tlk: TalkTables,
    ) -> Vec<CellFault> {
        let rows = rows.iter().copied().filter(|&r| r < t.len());
        let Ok(out) =
            self.faults_in(t, rows, rows_of, tlk, |_| Ok::<_, std::convert::Infallible>(()));
        out
    }

    fn faults_in<E>(
        &self,
        t: &TwoDa,
        rows: impl Iterator<Item = usize> + Clone,
        rows_of: &dyn Fn(&str) -> Option<usize>,
        tlk: TalkTables,
        mut hold: impl FnMut(usize) -> Result<(), E>,
    ) -> Result<Vec<CellFault>, E> {
        let mut out = Vec::new();
        let mut report = |f: CellFault| {
            hold(size_of::<CellFault>() + f.message.len())?;
            out.push(f);
            Ok::<(), E>(())
        };
        for (name, column) in &self.columns {
            let Some(at) = t.column(name) else { continue };
            let length = match &column.kind {
                Kind::Row(table) => rows_of(table),
                _ => None,
            };
            for row in rows.clone() {
                let Some(cell) = t.cell(row, at) else { continue };
                if let Some(message) = cell_fault(&column.kind, cell, length, tlk) {
                    report(CellFault { row, column: at, message })?;
                }
            }
        }
        for rule in &self.rules {
            let (Some(when), Some(require)) = (t.column(&rule.column), t.column(&rule.require))
            else {
                continue;
            };
            let kind = self.column(&rule.column).map(|c| &c.kind);
            for row in rows.clone() {
                let Some(cell) = t.cell(row, when) else { continue };
                let named = kind.and_then(|k| k.named(cell));
                let is = same(cell, &rule.is)
                    || named.is_some_and(|n| n.split(" | ").any(|n| n == rule.is));
                if is && t.cell(row, require).is_none() {
                    let message =
                        format!("empty, where {} is {}: it is to be filled", rule.column, rule.is);
                    report(CellFault { row, column: require, message })?;
                }
            }
        }
        if let Some(table) = &self.rows
            && let Some(length) = rows_of(table)
        {
            for row in rows {
                if row < length {
                    continue;
                }
                // (An empty row past the end is padding.)
                if let Some(column) = (0..t.columns().len()).find(|c| t.cell(row, *c).is_some()) {
                    let message = format!(
                        "this table's rows are {table}.2da's, which has {length}: there is \
                         no row {row} there"
                    );
                    report(CellFault { row, column, message })?;
                }
            }
        }
        out.sort_by_key(|f| (f.row, f.column));
        Ok(out)
    }

    /// The columns described that the table does not have.
    pub fn missing_columns(&self, t: &TwoDa) -> Vec<&str> {
        let named = self.columns.iter().map(|(n, _)| n.as_str());
        let ruled = self.rules.iter().flat_map(|r| [r.column.as_str(), r.require.as_str()]);
        let mut out: Vec<&str> = Vec::new();
        for name in named.chain(ruled).filter(|n| t.column(n).is_none()) {
            if !out.contains(&name) {
                out.push(name);
            }
        }
        out
    }
}

fn cell_fault(kind: &Kind, cell: &str, length: Option<usize>, tlk: TalkTables) -> Option<String> {
    let outside = |low: bool, high: bool| match (low, high) {
        (true, _) => Some("below"),
        (_, true) => Some("above"),
        _ => None,
    };
    match kind {
        Kind::Text => None,
        Kind::Int { min, max } => match whole(cell) {
            None => Some(format!("\"{cell}\" is not a whole number")),
            Some(v) => outside(min.is_some_and(|m| v < m), max.is_some_and(|m| v > m))
                .map(|side| format!("{v} is {side} what the column takes ({})", kind.words())),
        },
        Kind::Float { min, max } => match cell.trim().parse::<f64>() {
            Err(_) => Some(format!("\"{cell}\" is not a number")),
            Ok(v) => outside(min.is_some_and(|m| v < m), max.is_some_and(|m| v > m))
                .map(|side| format!("{v} is {side} what the column takes ({})", kind.words())),
        },
        Kind::List { other: true, .. } => None,
        Kind::List { entries, .. } => (!entries.iter().any(|e| same(cell, &e.value)))
            .then(|| format!("\"{cell}\" is none of the column's {} values", entries.len())),
        Kind::Flags { entries } => match whole(cell) {
            None => Some(format!("\"{cell}\" is not a set of flags (a whole number)")),
            Some(bits) => {
                let (_, rest) = flags_of(entries, bits);
                (rest != 0).then(|| format!("{rest:#X} is no flag of the column's"))
            }
        },
        Kind::Row(table) => match whole(cell) {
            None => Some(format!("\"{cell}\" is not a row's number")),
            Some(v) => length
                .filter(|l| v < 0 || v as usize >= *l)
                .map(|l| format!("row {v} of {table}.2da doesn't exist: it has {l} rows")),
        },
        Kind::StrRef => match whole(cell).and_then(|v| u32::try_from(v).ok()) {
            None => Some(format!("\"{cell}\" is not a string's number")),
            Some(v) => strref_problem(v, tlk).map(|p| format!("string {v} doesn't exist: {p}")),
        },
        Kind::Script => mg_core::ResRef::from_str(cell.trim()).is_err().then(|| {
            format!("\"{cell}\" is not a script's name (16 letters, digits and _ at most)")
        }),
    }
}

#[cfg(test)]
mod tests {
    use mg_core::Codepage;

    use super::*;

    const DESCRIPTION: &str = r#"
rows = "spells"
author = "someone"

[columns.Level]
kind = "int"
min = -1
max = 10
note = "The spell's level, or -1"

[columns.Damage]
kind = "flags"
constants = "my_consts"
prefix = "DAMAGE_"

[columns.Shape]
kind = "list"
values = { Sphere = 0, Cone = 1, Cube = "0x02" }

[columns.Radius]
kind = "list"
values = { Small = 1.67, Large = 5 }
other = true

[columns.Class]
kind = "row"
table = "classes.2da"

[columns.Effect]
kind = "list"
values = { NONE = 0, CURE = 4 }

[[rules]]
when = { column = "Effect", is = "CURE" }
require = "Cures"
"#;

    const SCRIPT: &str = "// constants\nconst int DAMAGE_ACID = 0x0010;\nconst int DAMAGE_COLD \
                          = 0x0020;\nconst int DAMAGE_BOTH = DAMAGE_ACID | DAMAGE_COLD;\nconst \
                          int OTHER_THING = 1;\nint DAMAGE_FIRE = 0x0100;\nint DAMAGE_UNSET;\nconst int DAMAGE_ODD \
                          = Unknown();\n";

    fn script(name: &str) -> Option<Vec<u8>> {
        (name == "my_consts").then(|| SCRIPT.as_bytes().to_vec())
    }

    fn table(text: &str) -> TwoDa {
        TwoDa::parse(format!("2DA V2.0\n\n{text}").as_bytes(), Codepage::default()).unwrap()
    }

    /// What a description asks room for, in all, and in how many parts.
    fn held(text: &str) -> (usize, usize) {
        let asked = std::cell::Cell::new((0, 0));
        let hold = |n: usize| -> Result<(), String> {
            let (bytes, parts) = asked.get();
            asked.set((bytes + n, parts + 1));
            Ok(())
        };
        let d = Description::parse_within(text, &script, &hold).unwrap();
        assert_eq!(d, Description::parse(text, &script).unwrap());
        asked.get()
    }

    #[test]
    fn each_part_of_a_description_asks_for_its_room() {
        for text in [
            "rows = '@'",
            "tables = '@'",
            "tables = ['a', '@']",
            "@ = 1",
            "[columns.@]",
            "[columns.A]\nnote = '@'",
            "[columns.A]\nkind = 'row'\ntable = '@'",
            "[columns.A]\nkind = 'list'\nvalues = { @ = 1 }",
            "[columns.A]\nkind = 'list'\nvalues = { a = '@' }",
            "[[rules]]\nwhen = { column = '@', is = 'b' }\nrequire = 'c'",
            "[[rules]]\nwhen = { column = 'a', is = '@' }\nrequire = 'c'",
            "[[rules]]\nwhen = { column = 'a', is = 'b' }\nrequire = '@'",
        ] {
            let of = |n: usize| held(&text.replace('@', &"x".repeat(n))).0;
            assert_eq!(of(100) - of(1), 99, "{text}");
        }
        // Refused at any part, nothing is described.
        let (_, parts) = held(DESCRIPTION);
        for most in 0..=parts {
            let left = std::cell::Cell::new(most);
            let hold = |_: usize| -> Result<(), String> {
                left.set(left.get().checked_sub(1).ok_or("no room")?);
                Ok(())
            };
            let read = Description::parse_within(DESCRIPTION, &script, &hold);
            assert_eq!(read.is_ok(), most == parts, "{most} of {parts}");
            assert!(read.err().is_none_or(|e| e.contains("no room")));
        }
    }

    #[test]
    fn a_mixed_list_orders_whole_numbers_on_either_side_of_text() {
        // Treating text as equal to every number gave the sorter a
        // contradictory order. This list panicked while being read.
        let values =
            [46, 13, 48, 91, 6, 89, 8, 47, -1, 17, 72, 83, 2, 81, 88, 91, 62, 81, 84, -1, 94];
        let mut text = String::from("[columns.A]\nkind = 'list'\n[columns.A.values]\n");
        for (i, v) in values.iter().enumerate() {
            let value = if *v == -1 { "'other'".to_string() } else { v.to_string() };
            text.push_str(&format!("N{i:02} = {value}\n"));
        }
        let d = Description::parse(&text, &|_| None).unwrap();
        let entries = d.column("A").unwrap().kind.entries();
        let order: Vec<_> = entries.iter().map(|e| e.name[1..].parse::<usize>().unwrap()).collect();
        assert_eq!(
            order,
            [4, 6, 1, 0, 7, 2, 5, 3, 8, 12, 9, 16, 10, 13, 17, 11, 18, 14, 15, 19, 20]
        );
    }

    #[test]
    fn a_list_s_own_value_takes_precedence_over_a_script_s_constant() {
        let text = "[columns.A]\nkind = 'list'\nconstants = 'my_consts'\nprefix = 'DAMAGE_'\n\
                    values = { DAMAGE_ACID = 99, NEW = 1 }";
        let d = Description::parse(text, &script).unwrap();
        let entries = d.column("A").unwrap().kind.entries();
        let acid: Vec<_> = entries.iter().filter(|e| e.name == "DAMAGE_ACID").collect();
        assert_eq!(acid.len(), 1);
        assert_eq!(acid[0].value, "99");
        assert!(entries.iter().any(|e| e.name == "DAMAGE_BOTH" && e.value == "48"));
        assert!(entries.iter().any(|e| e.name == "NEW" && e.value == "1"));
    }

    #[test]
    fn a_description_is_read_with_its_lists() {
        let d = Description::parse(DESCRIPTION, &script).unwrap();
        assert_eq!(d.rows.as_deref(), Some("spells"));
        assert_eq!(d.column("level").unwrap().kind, Kind::Int { min: Some(-1), max: Some(10) });
        assert_eq!(d.column("Level").unwrap().note.as_deref(), Some("The spell's level, or -1"));
        // A script's constants by their prefix: the plain numbers of them.
        let damage = &d.column("Damage").unwrap().kind;
        let names: Vec<&str> = damage.entries().iter().map(|e| e.name.as_str()).collect();
        // (One made of two others comes to their sum; one that cannot be
        // worked out is left out, and said.)
        assert_eq!(names, ["DAMAGE_ACID", "DAMAGE_COLD", "DAMAGE_BOTH", "DAMAGE_FIRE"]);
        assert_eq!(damage.entries()[2].value, "48");
        let known = HashMap::from([("A", 0x10), ("B", 3)]);
        assert_eq!(evaluate("A | 1 << B", &known), Some(0x18));
        assert_eq!(evaluate("(A + 2) * -B", &known), Some(-54));
        assert_eq!(evaluate("~0 & A", &known), Some(0x10));
        assert_eq!((evaluate("A | C", &known), evaluate("A |", &known)), (None, None));
        assert_eq!((evaluate("GetX()", &known), evaluate("(A", &known)), (None, None));
        // Brackets and signs without end (a crafted script's constant, read
        // on a worker's small stack): no value, and no stack overflow.
        let deep = |open: &str, close: &str, n: usize| {
            let empty = HashMap::new();
            evaluate(&format!("{}1{}", open.repeat(n), close.repeat(n)), &empty)
        };
        assert_eq!(
            (deep("(", ")", 60), deep("-", "", 60), deep("~", "", 2)),
            (Some(1), Some(1), Some(1))
        );
        let small = std::thread::Builder::new().stack_size(256 * 1024);
        let run = small.spawn(move || {
            let empty = HashMap::new();
            [
                deep("(", ")", 100_000),
                deep("-", "", 100_000),
                evaluate(&"(".repeat(100_000), &empty),
            ]
        });
        assert_eq!(run.unwrap().join().unwrap(), [None, None, None]);
        assert_eq!(damage.named("0x0030").as_deref(), Some("DAMAGE_ACID | DAMAGE_COLD"));
        assert_eq!(damage.named("0x0050").as_deref(), Some("DAMAGE_ACID | 0x40"));
        assert_eq!(damage.flags_cell(0x30, None).as_deref(), Some("0x0030"));
        assert_eq!(damage.flags_cell(0x30, Some("16")).as_deref(), Some("48"), "as it was");
        assert_eq!(damage.flags_cell(0x30, Some("0x10")).as_deref(), Some("0x30"));
        assert_eq!(damage.flags_cell(0x30, Some("#N/A")).as_deref(), Some("0x0030"));
        assert_eq!(damage.flags_cell(0, None), None);
        // (The highest of 32 bits is a bit, and "0x" alone is no number.)
        assert_eq!((whole("0x80000000"), whole("2147483648")), (Some(1 << 31), Some(1 << 31)));
        assert_eq!(
            (whole("-3"), whole("0x"), whole("12a"), whole("")),
            (Some(-3), None, None, None)
        );
        assert_eq!(d.column("Class").unwrap().kind, Kind::Row("classes".into()));
        assert_eq!(d.column("Shape").unwrap().kind.named("2").as_deref(), Some("Cube"));
        // What it did not understand is said, and the rest reads.
        assert_eq!(d.notes.len(), 2, "{:?}", d.notes);
        assert!(d.notes[0].contains("author") && d.notes[1].contains("1 of my_consts"));
        // A flag of several bits is named where each is set.
        assert_eq!(
            damage.named("0x0130").as_deref(),
            Some("DAMAGE_ACID | DAMAGE_COLD | DAMAGE_FIRE"),
            "not DAMAGE_BOTH too"
        );
        assert_eq!(path_beside(Path::new("src/2da/a.2da")), Path::new("src/2da/a.2da.toml"));
    }

    #[test]
    fn a_table_is_held_to_its_description() {
        let d = Description::parse(DESCRIPTION, &script).unwrap();
        let t = table(
            "  Label Level Damage Shape Radius Class Effect Cures\n\
             0 a     3     0x0010 1     1.67   2     0      ****\n\
             1 b     11    0x0040 7     30     40    4      ****\n\
             2 c     #N/A  #N/A   #N/A  3.5    x     4      0x10\n\
             3 d     ****  ****   ****  ****   ****  ****   ****\n\
             4 e     1     ****   ****  ****   ****  ****   ****\n",
        );
        let rows_of = |name: &str| match name {
            "classes" => Some(11),
            "spells" => Some(4),
            _ => None,
        };
        let faults = d.faults(&t, &rows_of, TalkTables::default());
        let said: Vec<(usize, &str, &str)> = faults
            .iter()
            .map(|f| (f.row, t.columns()[f.column].as_str(), f.message.as_str()))
            .collect();
        let has = |row, column: &str, part: &str| {
            assert!(
                said.iter().any(|(r, c, m)| (*r, *c) == (row, column) && m.contains(part)),
                "row {row} {column}: {part} in {said:#?}"
            );
        };
        assert!(!said.iter().any(|(r, ..)| *r == 0 || *r == 3), "{said:#?}");
        has(1, "Level", "11 is above");
        has(1, "Damage", "0x40 is no flag");
        has(1, "Shape", "none of the column's 3 values");
        has(1, "Class", "row 40 of classes.2da doesn't exist");
        has(1, "Cures", "where Effect is CURE");
        has(2, "Level", "not a whole number");
        has(2, "Damage", "not a set of flags");
        has(2, "Shape", "none of");
        has(2, "Class", "not a row's number");
        has(4, "Label", "no row 4 there");
        assert_eq!(faults.len(), 10, "{said:#?}");
        assert_eq!(d.missing_columns(&table("  Label Level\n0 a 1\n")).len(), 6);
    }

    /// The manual's example is a description that reads, every kind of it.
    #[test]
    fn the_manual_s_example_reads() {
        // (A checkout may have given the file other line ends.)
        let manual = include_str!("../../../docs/manual/03-modules.md").replace("\r\n", "\n");
        let from = manual.find("### A table's description").expect("the manual's part");
        let block = &manual[from..];
        let start = block.find("```toml\n").expect("its example") + "```toml\n".len();
        let example = &block[start..start + block[start..].find("```").unwrap()];
        let nwscript =
            |name: &str| (name == "nwscript").then(|| b"int DAMAGE_TYPE_ACID = 16;\n".to_vec());
        let d = Description::parse(example, &nwscript).unwrap();
        assert!(d.notes.is_empty(), "{:?}", d.notes);
        assert_eq!((d.rows.as_deref(), d.columns.len(), d.rules.len()), (Some("spells"), 6, 1));
        let kinds: Vec<String> = d.columns.iter().map(|(_, c)| c.kind.words()).collect();
        for word in ["a number from -1 to 10", "any of 1 flags", "or another", "classes.2da"] {
            assert!(kinds.iter().any(|k| k.contains(word)), "{word} in {kinds:?}");
        }
        assert_eq!(d.column("Name").unwrap().kind, Kind::StrRef);
        assert_eq!(d.column("Script").unwrap().kind, Kind::Script);
    }

    /// A constant made of another script's that the script includes is
    /// worked out, and the included script's constants are listed too; a
    /// global given by a function is left out, and said so.
    #[test]
    fn constants_of_included_scripts_are_worked_out() {
        let scripts = |name: &str| match name {
            "my_flags" => Some(
                b"#include \"my_base\"\nconst int FLAG_BOTH = BASE_A | BASE_B;\nint FLAG_RUN = \
                  Foo();\n#include \"my_flags\"\n"
                    .to_vec(),
            ),
            "my_base" => Some(b"const int BASE_A = 1;\nconst int BASE_B = 0x4;\n".to_vec()),
            _ => None,
        };
        let d = Description::parse(
            "[columns.F]\nkind = \"flags\"\nconstants = \"my_flags\"\nprefix = \"\"\n",
            &scripts,
        )
        .unwrap();
        let entries = d.column("F").unwrap().kind.entries();
        let named: Vec<(&str, &str)> =
            entries.iter().map(|e| (e.name.as_str(), e.value.as_str())).collect();
        assert_eq!(named, [("BASE_A", "1"), ("BASE_B", "0x4"), ("FLAG_BOTH", "5")]);
        assert_eq!(d.notes.len(), 1, "{:?}", d.notes);
        assert!(d.notes[0].contains("1 of my_flags's values") && d.notes[0].contains("function"));
    }

    /// One description for a family of tables (`tables = ["loot_*"]`), in
    /// the folder: a table's own description comes before it, and the
    /// closest name before another family's.
    #[test]
    fn a_family_s_description_is_found_for_its_tables() {
        assert!(names_table("loot_*", "LOOT_gold") && names_table("loot_?", "loot_a"));
        assert!(!names_table("loot_*", "loo") && !names_table("loot_?", "loot_ab"));
        assert!(names_table("spells.2da", "spells") && names_table("*", "x"));
        let dir = mg_testkit::scratch_dir("table-desc-family");
        let write = |name: &str, text: &str| std::fs::write(dir.join(name), text).unwrap();
        write("loot.2da.toml", "tables = [\"loot_*\"]\n[columns.Gold]\nkind = \"int\"\n");
        write("gold.2da.toml", "tables = \"loot_gold*\"\n[columns.Gold]\nkind = \"int\"\n");
        write("loot_own.2da.toml", "[columns.Gold]\nkind = \"text\"\n");
        for t in ["loot_a", "loot_gold1", "loot_own", "spells"] {
            write(&format!("{t}.2da"), "2DA V2.0\n\n   Gold\n0  1\n");
        }
        let found = |t: &str| find_for(&dir.join(format!("{t}.2da")));
        assert_eq!(found("loot_a"), Some(dir.join("loot.2da.toml")));
        assert_eq!(found("loot_gold1"), Some(dir.join("gold.2da.toml")), "the closest");
        assert_eq!(found("loot_own"), Some(dir.join("loot_own.2da.toml")), "its own");
        assert_eq!(found("spells"), None);
        let d = Description::parse(
            &std::fs::read_to_string(dir.join("loot.2da.toml")).unwrap(),
            &script,
        )
        .unwrap();
        assert_eq!((d.tables.as_slice(), d.notes.len()), (&["loot_*".to_string()][..], 0));
        // A folder's described tables, the family's among them.
        let described: Vec<String> = Beside::of(&dir)
            .described()
            .iter()
            .map(|(t, d)| {
                let name = |p: &PathBuf| p.file_name().unwrap().to_string_lossy().into_owned();
                format!("{} {}", name(t), name(d))
            })
            .collect();
        assert_eq!(
            described,
            [
                "loot_a.2da loot.2da.toml",
                "loot_gold1.2da gold.2da.toml",
                "loot_own.2da loot_own.2da.toml"
            ]
        );
    }

    /// Moonglow's descriptions of the game's own tables read, with no
    /// script (`nwscript`'s constants are written out in them).
    #[test]
    fn the_game_s_tables_moonglow_describes_read() {
        // (Read with no script: they need no game install.)
        let text = game_description("Spells.2da").expect("spells is described");
        let d = Description::parse(text, &|_| None).unwrap();
        assert!(d.notes.is_empty(), "{:?}", d.notes);
        assert_eq!(d.column("School").unwrap().kind.named("V").as_deref(), Some("Evocation"));
        assert_eq!(
            d.column("MetaMagic").unwrap().kind.named("0x09").as_deref(),
            Some("Empower | Quicken")
        );
        assert_eq!(d.column("Name").unwrap().kind, Kind::StrRef);
        let d = Description::parse(game_description("baseitems").unwrap(), &|_| None).unwrap();
        assert!(d.notes.is_empty(), "{:?}", d.notes);
        let slots = &d.column("EquipableSlots").unwrap().kind;
        assert_eq!(
            slots.named("0x1C030").as_deref(),
            Some("Main hand | Off-hand | Left claw | Right claw | Bite")
        );
        assert!(game_description("feat").is_none());
    }

    #[test]
    fn a_description_that_cannot_be_read_says_where() {
        let bad = |text: &str| Description::parse(text, &script).unwrap_err();
        assert!(bad("[columns.A]\nkind = \"bits\"").contains("column A: \"bits\" is no kind"));
        assert!(bad("[columns.A]\nkind = \"row\"").contains("which table"));
        assert!(bad("[columns.A]\nkind = \"list\"").contains("no values"));
        assert!(
            bad("[columns.A]\nkind = \"flags\"\nconstants = \"nowhere\"").contains("not found")
        );
        assert!(
            bad("[columns.A]\nkind = \"flags\"\nvalues = { X = \"a\" }").contains("not a whole")
        );
        assert!(bad("[[rules]]\nrequire = \"A\"").contains("rule 1"));
        assert!(!bad("[columns").is_empty());
        // By its line: the key that is wrong, else the column's or the
        // rule's own.
        assert!(bad("# mine\n[columns.A]\nnote = \"x\"\nkind = \"bits\"").starts_with("line 4: "));
        assert!(
            bad("[columns.A]\nkind = \"int\"\n\n[columns.B]\nkind = \"row\"")
                .starts_with("line 5: ")
        );
        assert!(
            bad("[columns.A]\nkind = \"list\"\nconstants = \"nowhere\"").starts_with("line 3: ")
        );
        assert!(bad("[columns]\nA = 3\n").starts_with("line 2: column A: not a table"));
        let rules = "[[rules]]\nwhen = { column = \"A\", is = 1 }\nrequire = \"B\"\n\n[[rules]]\n\
                     require = \"A\"\n";
        let line: usize = bad(rules)["line ".len()..].split(':').next().unwrap().parse().unwrap();
        assert!((5..=6).contains(&line), "{}", bad(rules));
    }

    /// For the builder at work on a table, one column mistyped among
    /// many is a note by its line and the rest is described (none was).
    #[test]
    fn a_description_read_for_its_builder_keeps_what_reads() {
        let text = "extra = 1\n\n[columns.Level]\nkind = \"int\"\nmin = 0\n\n[columns.Damage]\n\
                    kind = \"flag\"\n\n[columns.Shape]\nkind = \"list\"\nvalues = { Sphere = 0 }\n\n\
                    [[rules]]\nrequire = \"Level\"\n\n[[rules]]\nwhen = { column = \"Shape\", is = 0 }\n\
                    require = \"Level\"\n";
        assert!(
            Description::parse(text, &script).unwrap_err().starts_with("line 8: column Damage")
        );
        let d = Description::read(text, &script).unwrap();
        let names: Vec<&str> = d.columns.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["Level", "Shape"]);
        assert_eq!(d.column("level").unwrap().kind, Kind::Int { min: Some(0), max: None });
        assert_eq!(d.rules.len(), 1);
        assert_eq!(d.notes.len(), 3, "{:?}", d.notes);
        // (The two it could not read, apart from the one it did not understand.)
        assert_eq!(d.mistakes, d.notes[1..], "{:?}", d.mistakes);
        assert_eq!(d.notes[0], "line 1: \"extra\" is not a key this reads");
        assert!(
            d.notes[1].starts_with("line 8: column Damage: \"flag\" is no kind"),
            "{:?}",
            d.notes
        );
        assert!(
            d.notes[2].starts_with("line 1") && d.notes[2].contains(": rule 1: "),
            "{:?}",
            d.notes
        );
        // One with nothing wrong reads the same either way, and what is
        // no TOML is an error either way.
        let strict = Description::parse(DESCRIPTION, &script).unwrap();
        let kept = Description::read(DESCRIPTION, &script).unwrap();
        assert_eq!(
            (&kept.columns, &kept.rules, &kept.rows),
            (&strict.columns, &strict.rules, &strict.rows)
        );
        assert!(Description::read("[columns", &script).is_err());
        assert!(Description::read("columns = 3\nrules = 4\n", &script).unwrap().notes.len() == 2);
    }

    #[test]
    fn uppercase_extensions_strip_case_insensitively() {
        assert!(game_description("SPELLS.2DA").is_some());
        assert!(names_table("LOOT_*.2DA", "loot_a"));
        let script = |name: &str| {
            if name == "INC_FOO" || name == "inc_foo" {
                Some(b"#include \"INC_BAR.NSS\"\nconst int X = 1;\n".to_vec())
            } else if name == "inc_bar" {
                Some(b"const int Y = 2;\n".to_vec())
            } else {
                None
            }
        };
        let d = Description::read(
            "[columns.Kind]\nkind = \"list\"\nconstants = \"INC_FOO.NSS\"\n[columns.Ref]\nkind = \"row\"\ntable = \"CLS_FEAT.2DA\"\n",
            &script,
        )
        .unwrap();
        assert!(d.notes.is_empty(), "{:?}", d.notes);
        let ref_kind = d.columns.iter().find(|(n, _)| n == "Ref").map(|(_, c)| &c.kind);
        assert_eq!(ref_kind, Some(&Kind::Row("cls_feat".into())));
    }

    fn entries(pairs: &[(&str, &str)]) -> Vec<Entry> {
        pairs.iter().map(|(n, v)| Entry { name: n.to_string(), value: v.to_string() }).collect()
    }

    fn list(pairs: &[(&str, &str)]) -> Kind {
        Kind::List { entries: entries(pairs), other: false }
    }

    fn flags(pairs: &[(&str, &str)]) -> Kind {
        Kind::Flags { entries: entries(pairs) }
    }

    /// What `name_fix` offers for each cell, and that what it offers clears
    /// the fault it was offered for.
    #[track_caller]
    fn offered(kind: &Kind, cells: &[(&str, Option<&str>)]) {
        for (cell, want) in cells {
            let got = kind.name_fix(cell);
            assert_eq!(got.as_deref(), *want, "{cell:?}");
            if let Some(fix) = got {
                assert!(cell_fault(kind, cell, None, TalkTables::default()).is_some(), "{cell:?}");
                assert_eq!(cell_fault(kind, &fix, None, TalkTables::default()), None, "{fix:?}");
            }
        }
    }

    /// A list's cell that holds a name in place of its value (the Cell
    /// panel's "Set to 1"): the value as the list writes it, for a name
    /// spelled so, or whatever its ASCII case where the list has one value
    /// for it.
    #[test]
    fn a_list_s_name_is_offered_its_value() {
        let k = list(&[("Sphere", "0"), ("Cone", "1"), ("Cube", "0x02")]);
        offered(
            &k,
            &[
                ("Cone", Some("1")),
                ("Cube", Some("0x02")),
                ("  Cone ", Some("1")),
                ("cone", Some("1")),
                ("CUBE", Some("0x02")),
                ("sPhErE", Some("0")),
            ],
        );
        // A name the list lacks, an empty cell, a list with nothing in it.
        offered(
            &k,
            &[("Nope", None), ("Con", None), ("Cone Cube", None), ("", None), ("  ", None)],
        );
        offered(&list(&[]), &[("Cone", None)]);
        // A value the list has is no fault: nothing to fix.
        offered(&k, &[("1", None), ("0x01", None), ("0X02", None)]);
        // (A text value: the name offers it; the value as the cell has it
        // is right already.)
        offered(
            &list(&[("Hot", "Fire")]),
            &[("hot", Some("Fire")), ("Fire", None), ("FIRE", None)],
        );
    }

    /// Two spellings of a name that differ only in case are two values:
    /// the one written exactly is meant, and a third is not guessed; where
    /// both come to one value, either is it.
    #[test]
    fn a_name_two_cases_of_which_differ_is_not_guessed() {
        let k = list(&[("Fire", "3"), ("FIRE", "4"), ("Wall", "5"), ("WALL", "0x05")]);
        offered(
            &k,
            &[
                ("Fire", Some("3")),
                ("FIRE", Some("4")),
                ("fire", None),
                ("fIRE", None),
                ("Wall", Some("5")),
                ("WALL", Some("0x05")),
                // (Both are 5: the first's text.)
                ("wall", Some("5")),
            ],
        );
        let k = flags(&[("Fire", "1"), ("FIRE", "2"), ("Red", "4")]);
        offered(&k, &[("Fire", Some("1")), ("FIRE | red", Some("6")), ("fire | Red", None)]);
    }

    /// No number is a name: a cell of one, a float or a number beyond the
    /// list is the builder's to correct; a list that takes values of the
    /// builder's own has no fault to fix.
    #[test]
    fn a_number_is_never_replaced_by_a_name() {
        let k = list(&[("Sphere", "0"), ("Cone", "1"), ("Small", "1.67")]);
        offered(
            &k,
            &[
                ("7", None),
                ("-1", None),
                ("0x7", None),
                ("1.5", None),
                ("1e3", None),
                ("2.0", None),
            ],
        );
        let k = Kind::List { entries: entries(&[("Cone", "1")]), other: true };
        offered(&k, &[("Cone", None), ("cone", None), ("Anything", None)]);
        // The other kinds have no name to put by a value.
        let (int, row) = (Kind::Int { min: Some(0), max: Some(4) }, Kind::Row("classes".into()));
        offered(&int, &[("Two", None), ("9", None)]);
        offered(&row, &[("Two", None)]);
        offered(&Kind::Text, &[("Two", None)]);
    }

    /// Flags written by their names (`Red | Blue`): each part a flag of the
    /// column, the cell the flags together, as the cell's own way of
    /// writing them.
    #[test]
    fn flags_named_are_offered_as_their_bits_together() {
        // A numeric-looking name is ambiguous even between two other names.
        offered(
            &flags(&[("Red", "1"), ("4", "2"), ("3.0", "8")]),
            &[("Red | 4", None), ("Red | 3.0", None)],
        );
        let k = flags(&[
            ("None", "0"),
            ("Red", "0x01"),
            ("Green", "0x02"),
            ("Blue", "0x04"),
            ("Both", "0x03"),
        ]);
        offered(
            &k,
            &[
                ("Red | Blue", Some("0x05")),
                ("Red|Blue", Some("0x05")),
                ("red | BLUE", Some("0x05")),
                (" Green ", Some("0x02")),
                ("Blue | Red", Some("0x05")),
                ("Red | Red", Some("0x01")),
                ("Red | Both", Some("0x03")),
                ("Red|Green|Blue", Some("0x07")),
            ],
        );
        // A part that is no flag, an empty part, no part; zero, as a part
        // or alone (an empty cell is not the fix of a fault); a number.
        offered(
            &k,
            &[
                ("Red | Purple", None),
                ("Red |", None),
                ("| Red", None),
                ("Red || Blue", None),
                ("Purple", None),
                ("None", None),
                ("Red | None", None),
                ("", None),
                ("5", None),
                ("0x5", None),
                ("0x18", None),
                ("Red | 4", None),
            ],
        );
    }

    /// The sum is written as the column's flags are: hexadecimal as wide as
    /// the widest of them, else decimal; the highest bit is a bit.
    #[test]
    fn flags_named_are_written_as_the_column_writes_them() {
        let wide = flags(&[("Red", "0x0001"), ("Green", "0x0002"), ("Top", "0x80000000")]);
        offered(
            &wide,
            &[
                ("Red | Green", Some("0x00000003")),
                ("Top | Red", Some("0x80000001")),
                ("Top", Some("0x80000000")),
            ],
        );
        let plain = flags(&[("Red", "1"), ("Green", "2")]);
        offered(&plain, &[("Red | Green", Some("3")), ("green", Some("2"))]);
        let mixed = flags(&[("Red", "0x1"), ("Green", "2"), ("Blue", "0x0004")]);
        offered(&mixed, &[("Red | Green", Some("0x0003"))]);
    }

    /// A description's own fault is cleared by what it offers, in the table
    /// as `Description::faults` reads it.
    #[test]
    fn what_a_name_is_offered_is_no_fault_in_the_table() {
        let d = Description::parse(DESCRIPTION, &script).unwrap();
        let mut t = table("  Shape\n0 cone\n1 Cube\n2 nope\n");
        let rows_of = |_: &str| -> Option<usize> { None };
        let faults = |t: &TwoDa| d.faults(t, &rows_of, TalkTables::default());
        let kind = &d.column("Shape").unwrap().kind;
        let found = faults(&t);
        assert_eq!(
            found.iter().map(|f| (f.row, f.column)).collect::<Vec<_>>(),
            [(0, 0), (1, 0), (2, 0)]
        );
        let fixes: Vec<Option<String>> =
            found.iter().map(|f| kind.name_fix(t.cell(f.row, f.column).unwrap())).collect();
        assert_eq!(fixes, [Some("1".to_string()), Some("0x02".to_string()), None]);
        for (f, fix) in found.iter().zip(fixes) {
            if let Some(fix) = fix {
                t.set(f.row, f.column, Some(fix)).unwrap();
            }
        }
        let left: Vec<_> = faults(&t).iter().map(|f| (f.row, f.column)).collect();
        assert_eq!(left, [(2, 0)]);
    }
}
