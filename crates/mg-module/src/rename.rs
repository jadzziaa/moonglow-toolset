//! Where a resource or a tag is used in a module, and renaming a resource
//! everywhere: the resource (with its companions: a script's compiled code,
//! an area's instances and comments), every reference to it, its own name
//! fields, `#include` lines and, if asked, the strings in scripts that spell
//! its name.

use mg_core::{Codepage, Language, ResRef, ResType};
use mg_gff::{Gff, GffPath, Step, Struct, Value};
use mg_resman::{ResKey, ResMan};
use mg_rules::ObjectKind;
use mg_script::lex::{TokenKind, tokenize};

use crate::Module;
use crate::refs::{Location, RefKind, Reference, rewrite_references};

/// The reference kinds that point at a resource of this type; empty if
/// nothing refers to such resources by name (they can't be renamed here).
pub fn kinds(restype: ResType) -> Vec<RefKind> {
    match restype {
        ResType::NSS | ResType::NCS | ResType::NDB => vec![RefKind::Script, RefKind::Include],
        ResType::DLG => vec![RefKind::Conversation],
        ResType::ARE | ResType::GIT | ResType::GIC => vec![RefKind::Area],
        t => ObjectKind::from_restype(t)
            .map(|k| RefKind::Blueprint(k.restype()))
            .into_iter()
            .collect(),
    }
}

/// The resources renamed together with one of this type.
fn family(restype: ResType) -> &'static [ResType] {
    match restype {
        ResType::NSS | ResType::NCS | ResType::NDB => &[ResType::NSS, ResType::NCS, ResType::NDB],
        ResType::ARE | ResType::GIT | ResType::GIC => &[ResType::ARE, ResType::GIT, ResType::GIC],
        ResType::DLG => &[ResType::DLG],
        t => ObjectKind::from_restype(t).map_or(&[], ObjectKind::restypes),
    }
}

/// Whether resources of this type can be renamed everywhere.
pub fn renamable(restype: ResType) -> bool {
    !kinds(restype).is_empty()
}

/// One place that names a resource or a tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Usage {
    /// The resource that names it.
    pub from: ResKey,
    /// Where in it: a GFF path (`/Creature List[3]/ScriptSpawn`), in a
    /// script `line N`, in a 2DA `row R, COLUMN`, in a sound set `entry
    /// N`.
    pub path: Location,
    /// Where, for people: `area001 › creature GUARD › OnSpawn`.
    pub place: String,
}

impl Usage {
    /// The line, for a usage in a script.
    pub fn line(&self) -> Option<usize> {
        match self.path {
            Location::Line(n) => Some(n),
            _ => None,
        }
    }

    /// For a placed object: the GIT list it is in and its index there.
    pub fn instance(&self) -> Option<(&str, usize)> {
        if self.from.restype != ResType::GIT {
            return None;
        }
        self.path.gff()?.first()?.item()
    }
}

/// A string in a script that spells a name (`"guard_spawn"`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mention {
    pub script: ResKey,
    pub line: usize,
    /// The line, trimmed.
    pub text: String,
}

/// Where the resource `target` is used in the module: every reference of
/// the kinds that point at its type (in GFF resources and `#include`
/// lines), each with a readable place, in resource order: one question of
/// a [`UsageIndex`] of the resources that can hold a reference, read for
/// it (a window keeps its index from one question to the next).
pub fn usages(module: &Module, target: ResKey) -> Vec<Usage> {
    UsageIndex::of_where(module, &|k| k.restype == ResType::NSS || k.restype.is_gff())
        .usages(target)
}

/// The module's references, kept from one question to the next
/// ([`usages`] reads every resource each time: 0.8 s in a persistent
/// world). A resource is read again only when the module holds other
/// bytes for it, so the first question costs what [`usages`] does and the
/// next ones what changed since.
#[derive(Debug, Clone, Default)]
pub struct UsageIndex {
    /// Each resource as read.
    seen: std::collections::HashMap<ResKey, Read>,
    /// How many resources the last [`refresh`](Self::refresh) read.
    pub read: usize,
    /// The tags' maps, made when [`links_into`](Self::links_into) first
    /// asks after a change to what the index holds (Delete's question
    /// asks it for each area).
    tag_areas: std::sync::OnceLock<TagMaps>,
}

/// What [`UsageIndex::links_into`] asks of the tags, made once for the
/// index.
#[derive(Debug, Clone, Default)]
struct TagMaps {
    /// How many areas' GITs have an object of each tag of its own.
    areas: std::collections::HashMap<Vec<u8>, u32>,
    /// The transitions (a `LinkedTo` field) by the tag they name: the
    /// resource, and which of its `tags` (in their order).
    leads: std::collections::HashMap<Vec<u8>, Vec<(ResKey, usize)>>,
}

/// What one resource holds that a question may ask for.
#[derive(Debug, Clone)]
struct Read {
    /// Its bytes as read.
    data: std::sync::Arc<[u8]>,
    refs: Vec<Reference>,
    /// A GFF's fields that name a tag ([`TAG_FIELDS`]): where, and the tag.
    tags: Vec<(GffPath, Vec<u8>)>,
    /// A script's string literals: where each begins (inside the quotes).
    strings: Vec<(usize, usize)>,
    /// The talk-table lines it names: a GFF's localized strings that have
    /// a StrRef, and a 2DA's cells in the columns known to hold one
    /// (`doctor::STRREF_COLUMNS`); where, and the StrRef.
    strrefs: Vec<(Location, u32)>,
}

impl Read {
    fn of(key: ResKey, data: &std::sync::Arc<[u8]>) -> Read {
        let mut read = Read {
            data: data.clone(),
            refs: Vec::new(),
            tags: Vec::new(),
            strings: Vec::new(),
            strrefs: Vec::new(),
        };
        if key.restype == ResType::NSS {
            read.refs = crate::refs::script_includes(key, data);
            let tokens = tokenize(data);
            read.strings = (tokens.iter())
                .filter(|t| matches!(t.kind, TokenKind::String { terminated: true }))
                .map(|t| (t.span.start + 1, t.span.end - 1))
                .collect();
            read.strrefs = script_strrefs(data, &tokens);
        } else if key.restype.is_gff()
            && let Ok(gff) = Gff::read(data)
        {
            read.refs = crate::refs::gff_references(key, &gff);
            tag_fields(&gff.root, &mut read.tags);
            strref_fields(&gff.root, key.restype, &mut read.strrefs);
        } else if key.restype == ResType::SSF
            && let Ok(ssf) = mg_ssf::Ssf::read(data)
        {
            for (i, e) in ssf.entries.iter().enumerate().filter(|(_, e)| !e.strref.is_none()) {
                read.strrefs.push((Location::Entry(i), e.strref.0));
            }
        } else if key.restype == ResType::TWODA
            && let Ok(table) = mg_2da::TwoDa::parse(data, mg_core::Codepage::default())
        {
            let name = key.resref.to_lowercase().to_string();
            for (_, column) in crate::doctor::STRREF_COLUMNS.iter().filter(|(t, _)| *t == name) {
                for row in 0..table.len() {
                    let cell = table.get(row, column).and_then(mg_2da::parse_int);
                    if let Some(n) = cell.and_then(|n| u32::try_from(n).ok()) {
                        let at = Location::Cell { row, column: column.to_string() };
                        read.strrefs.push((at, n));
                    }
                }
            }
        }
        read
    }
}

/// Fields that hold a talk-table line as a plain number, by the file type
/// they are in: a palette's category's (`STRREF`, which names it; a
/// custom palette's may be the module's own table's). `CatName`, a
/// dword of a few shipped palettes' `Cat` lists, is not known to be one.
pub const STRREF_FIELDS: [(ResType, &str); 1] = [(ResType::ITP, "STRREF")];

/// The functions of `nwscript.nss` that take a talk-table line, and which
/// of their arguments it is (from 0).
pub const STRREF_FUNCTIONS: [(&str, usize); 9] = [
    ("GetStringByStrRef", 0),
    ("ActionSpeakStringByStrRef", 0),
    ("SpeakStringByStrRef", 0),
    ("FloatingTextStrRefOnCreature", 0),
    ("SendMessageToPCByStrRef", 1),
    ("GetStrRefSoundDuration", 0),
    ("GetDialogSoundLength", 0),
    ("PlaySoundByStrRef", 0),
    ("SetTlkOverride", 0),
];

/// The localized strings of `s` that name a talk-table line, and its
/// fields that hold one as a number ([`STRREF_FIELDS`], of a file of
/// type `t`), with their paths.
fn strref_fields(s: &Struct, t: ResType, out: &mut Vec<(Location, u32)>) {
    let plain: Vec<&str> = STRREF_FIELDS.iter().filter(|(ft, _)| *ft == t).map(|f| f.1).collect();
    let found = |f: &mg_gff::FieldAt<'_>| match f.value {
        Value::LocString(v) if !v.strref.is_none() => Some(v.strref.0),
        v if plain.contains(&f.label) => {
            let n = u32::try_from(v.as_integer()?).ok()?;
            (n != u32::MAX).then_some(n)
        }
        _ => None,
    };
    s.walk_fields(&mut |f| {
        if let Some(n) = found(f) {
            out.push((Location::Gff(f.path.clone()), n));
        }
    });
}

/// The talk-table lines a script names by number: an integer written as
/// the argument of one of [`STRREF_FUNCTIONS`] that takes one
/// (`GetStringByStrRef(16777300)`), at `line N`. A number held in a
/// variable or a constant isn't followed.
fn script_strrefs(src: &[u8], tokens: &[mg_script::lex::Token]) -> Vec<(Location, u32)> {
    let text = |t: &mg_script::lex::Token| &src[t.span.clone()];
    let tokens: Vec<&mg_script::lex::Token> =
        tokens.iter().filter(|t| t.kind.is_significant()).collect();
    let mut lines = None;
    let mut out = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        if t.kind != TokenKind::Ident {
            continue;
        }
        let Some(&(_, arg)) = STRREF_FUNCTIONS.iter().find(|(f, _)| f.as_bytes() == text(t)) else {
            continue;
        };
        if tokens.get(i + 1).is_none_or(|t| text(t) != b"(") {
            continue;
        }
        // The argument's tokens: from after the `(` (or its comma) to the
        // next comma or `)` at the call's own depth.
        let (mut depth, mut at, mut start) = (0usize, 0usize, i + 2);
        let mut found = None;
        for (j, t) in tokens.iter().enumerate().skip(i + 2) {
            match text(t) {
                b"(" | b"[" | b"{" => depth += 1,
                b")" | b"]" | b"}" if depth > 0 => depth -= 1,
                b"," | b")" if depth == 0 => {
                    if at == arg {
                        found = Some(&tokens[start..j]);
                        break;
                    }
                    if text(t) == b")" {
                        break;
                    }
                    at += 1;
                    start = j + 1;
                }
                _ => {}
            }
        }
        let Some([number]) = found else { continue };
        if number.kind != TokenKind::Int {
            continue;
        }
        let Some(n) = std::str::from_utf8(text(number)).ok().and_then(parse_int) else { continue };
        let lines = lines.get_or_insert_with(|| line_starts(src));
        let line = lines.partition_point(|&s| s <= number.span.start);
        out.push((Location::Line(line), n));
    }
    out
}

/// A cell of a hak's 2DA that names a talk-table line ([`hak_strrefs`])
/// or a script ([`hak_scripts`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HakCell {
    /// The hak (its name, without `.hak`).
    pub hak: String,
    pub table: ResKey,
    /// `row 3, Name`.
    pub cell: String,
}

impl HakCell {
    /// For people: `tdod_2da › classes.2da › row 3, Name`.
    pub fn place(&self) -> String {
        format!("{} › {} › {}", self.hak, self.table, self.cell)
    }
}

/// Where the module's haks' 2DAs name the talk-table line `strref`, in the
/// columns known to hold one (`doctor::STRREF_COLUMNS`): each hak's own
/// copy of a table, the one the game reads and those under it, in the
/// haks' order. `resman` is the module's game data (its haks among its
/// layers, `hak:NAME`).
pub fn hak_strrefs(resman: &ResMan, strref: u32) -> Vec<HakCell> {
    let haks =
        resman.layers().iter().enumerate().filter(|(_, l)| mg_resman::priority::is_hak(l.priority));
    let mut tables: Vec<&str> = crate::doctor::STRREF_COLUMNS.iter().map(|(t, _)| *t).collect();
    tables.dedup();
    let mut out = Vec::new();
    for (i, layer) in haks {
        let hak = layer.label.strip_prefix("hak:").unwrap_or(&layer.label).to_string();
        for name in &tables {
            let Some(key) = ResKey::parse(name, ResType::TWODA) else { continue };
            let Ok(data) = resman.get_in(i, &key) else { continue };
            let Ok(table) = mg_2da::TwoDa::parse(&data, Codepage::default()) else { continue };
            let columns = crate::doctor::STRREF_COLUMNS.iter().filter(|(t, _)| t == name);
            for (_, column) in columns {
                let Some(col) = table.column(column) else { continue };
                for row in 0..table.len() {
                    let cell = table.cell(row, col).and_then(mg_2da::parse_int);
                    if cell.and_then(|n| u32::try_from(n).ok()) == Some(strref) {
                        let cell = format!("row {row}, {column}");
                        out.push(HakCell { hak: hak.clone(), table: key, cell });
                    }
                }
            }
        }
    }
    out
}

/// Where the module's haks' 2DAs name the script `script`, in the columns
/// the game runs a script from (`doctor::SCRIPT_COLUMNS`: a spell's impact
/// script, a trap's...): each hak's own copy of a table, in the haks'
/// order. A rename of a module's script can't rewrite them ([`rename`]
/// rewrites the module's own tables): asked after one of the old name,
/// they are the cells that still name it. `resman` is the module's game
/// data (its haks among its layers, `hak:NAME`).
pub fn hak_scripts(resman: &ResMan, script: ResRef) -> Vec<HakCell> {
    let haks =
        resman.layers().iter().enumerate().filter(|(_, l)| mg_resman::priority::is_hak(l.priority));
    let mut tables: Vec<&str> = crate::doctor::SCRIPT_COLUMNS.iter().map(|(t, _)| *t).collect();
    tables.dedup();
    let name = script.to_string();
    let mut out = Vec::new();
    for (i, layer) in haks {
        let hak = layer.label.strip_prefix("hak:").unwrap_or(&layer.label).to_string();
        for table_name in &tables {
            let Some(key) = ResKey::parse(table_name, ResType::TWODA) else { continue };
            let Ok(data) = resman.get_in(i, &key) else { continue };
            let Ok(table) = mg_2da::TwoDa::parse(&data, Codepage::default()) else { continue };
            let columns = crate::doctor::SCRIPT_COLUMNS.iter().filter(|(t, _)| t == table_name);
            for (_, column) in columns {
                let Some(col) = table.column(column) else { continue };
                for row in 0..table.len() {
                    if table.cell(row, col).is_some_and(|c| c.trim().eq_ignore_ascii_case(&name)) {
                        let cell = format!("row {row}, {column}");
                        out.push(HakCell { hak: hak.clone(), table: key, cell });
                    }
                }
            }
        }
    }
    out
}

/// What a rename says of the cells of the haks' tables that still name a
/// script by its old name ([`hak_scripts`]), for both front ends: nothing
/// where there are none.
pub fn hak_scripts_warning(old: ResRef, cells: &[HakCell]) -> Option<String> {
    let (first, rest) = cells.split_first()?;
    let places: Vec<String> =
        std::iter::once(first).chain(rest).take(5).map(HakCell::place).collect();
    let more = match cells.len().saturating_sub(places.len()) {
        0 => String::new(),
        n => format!(" and {n} more"),
    };
    Some(format!(
        "{} of the haks' tables still {} {old} ({}{more}); the game will run nothing there until \
         the hak's table names the new script",
        if rest.is_empty() { "A cell".to_string() } else { format!("{} cells", cells.len()) },
        if rest.is_empty() { "names" } else { "name" },
        places.join(", ")
    ))
}

/// A script's integer literal: decimal, `0x`, `0b` or `0o`.
fn parse_int(s: &str) -> Option<u32> {
    let (digits, radix) = match s.get(..2).map(str::to_ascii_lowercase).as_deref() {
        Some("0x") => (&s[2..], 16),
        Some("0b") => (&s[2..], 2),
        Some("0o") => (&s[2..], 8),
        _ => (s, 10),
    };
    u32::from_str_radix(digits, radix).ok()
}

/// The fields of `s` that name a tag, with their paths.
fn tag_fields(s: &Struct, out: &mut Vec<(GffPath, Vec<u8>)>) {
    s.walk_fields(&mut |f| {
        if let Value::String(v) = f.value
            && TAG_FIELDS.contains(&f.label)
        {
            out.push((f.path.clone(), v.clone()));
        }
    });
}

impl UsageIndex {
    /// Reads the resources that are new or changed since the last time
    /// (on every core), and forgets those that are gone.
    pub fn refresh(&mut self, module: &Module) {
        self.refresh_at_most(module, usize::MAX);
    }

    /// [`refresh`](Self::refresh) where at most `most` resources are new
    /// or changed (what a window reads between two frames); else nothing
    /// is read, and `false` says so (read them elsewhere: on another
    /// thread, from a copy of the module).
    pub fn refresh_at_most(&mut self, module: &Module, most: usize) -> bool {
        self.refresh_where(module, most, &|_| true)
    }

    /// The index of the resources of `module` that `keep` takes, read
    /// now: what one question needs ([`usages`], [`tag_usages`] and
    /// [`mentions`] ask one each).
    fn of_where(module: &Module, keep: &dyn Fn(&ResKey) -> bool) -> UsageIndex {
        let mut index = UsageIndex::default();
        index.refresh_where(module, usize::MAX, keep);
        index
    }

    fn refresh_where(
        &mut self,
        module: &Module,
        most: usize,
        keep: &dyn Fn(&ResKey) -> bool,
    ) -> bool {
        use rayon::prelude::*;
        let held = self.seen.len();
        self.seen.retain(|k, _| module.contains(k) && keep(k));
        if self.seen.len() != held {
            self.tag_areas = Default::default();
        }
        let mut changed = Vec::new();
        for key in module.keys().filter(|k| keep(k)) {
            let Some(data) = module.shared(key) else { continue };
            match self.seen.get_mut(key) {
                Some(was) if std::sync::Arc::ptr_eq(&was.data, data) => continue,
                // (Set again with the same bytes, as a flush of the
                // documents open does: nothing to read.)
                Some(was) if *was.data == **data => {
                    was.data = data.clone();
                    continue;
                }
                _ => {}
            }
            changed.push((*key, data));
            if changed.len() > most {
                return false;
            }
        }
        self.read = changed.len();
        if !changed.is_empty() {
            self.tag_areas = Default::default();
        }
        let read: Vec<(ResKey, Read)> =
            changed.into_par_iter().map(|(key, data)| (key, Read::of(key, data))).collect();
        self.seen.extend(read);
        true
    }

    /// The transitions (doors' and triggers' `LinkedTo`) of other areas,
    /// and anything else outside `area` that names a destination by tag,
    /// that lead to an object of `area` no other area has the tag of:
    /// where a transition goes nowhere once the area is deleted. From
    /// what [`refresh`](Self::refresh) read.
    pub fn links_into(&self, area: ResRef) -> Vec<Usage> {
        let git = ResKey::new(area, ResType::GIT);
        // (An object's own: a field of a struct the root holds.)
        let own = |path: &GffPath| matches!(&path.0[..], [_, Step::Field(l)] if l == "Tag");
        let Some(read) = self.seen.get(&git) else { return Vec::new() };
        let mut tags: std::collections::HashSet<&[u8]> = (read.tags.iter())
            .filter(|(path, tag)| own(path) && !tag.is_empty())
            .map(|(_, tag)| &tag[..])
            .collect();
        // (A tag another area's object has too: a transition to it still
        // goes there. Each tag's areas are counted once for the index, not
        // walked for each area asked of.)
        let maps = self.tag_areas.get_or_init(|| {
            let mut maps = TagMaps::default();
            for (key, r) in self.seen.iter() {
                if key.restype == ResType::GIT {
                    let own_tags: std::collections::HashSet<&[u8]> = (r.tags.iter())
                        .filter(|(path, tag)| own(path) && !tag.is_empty())
                        .map(|(_, tag)| &tag[..])
                        .collect();
                    for tag in own_tags {
                        *maps.areas.entry(tag.to_vec()).or_default() += 1;
                    }
                }
                for (i, (path, tag)) in r.tags.iter().enumerate() {
                    if matches!(path.0.last(), Some(Step::Field(l)) if l == "LinkedTo") {
                        maps.leads.entry(tag.clone()).or_default().push((*key, i));
                    }
                }
            }
            maps
        });
        tags.retain(|tag| maps.areas.get(*tag).is_none_or(|n| *n <= 1));
        // (Looked up by the tags it names, not found by walking every
        // resource's tags for each area asked of.)
        let mut leads: Vec<(ResKey, usize)> = (tags.iter())
            .filter_map(|tag| maps.leads.get(*tag))
            .flatten()
            .filter(|(k, _)| {
                k.resref != area || !matches!(k.restype, ResType::ARE | ResType::GIT | ResType::GIC)
            })
            .copied()
            .collect();
        leads.sort();
        leads.dedup();
        let mut out = Vec::new();
        let mut gff: Option<(ResKey, Option<Gff>)> = None;
        for (key, i) in leads {
            let read = &self.seen[&key];
            if gff.as_ref().is_none_or(|(k, _)| *k != key) {
                gff = Some((key, Gff::read(&read.data).ok()));
            }
            let path = &read.tags[i].0;
            let place = describe(key, gff.as_ref().and_then(|(_, g)| g.as_ref()), path);
            out.push(Usage { from: key, path: Location::Gff(path.clone()), place });
        }
        out
    }

    /// The resources a rename of `target` has to read ([`rename_among`]):
    /// those that name it (the ones [`usages`](Self::usages) lists) and,
    /// with `literals`, the scripts with a string that spells its name, in
    /// order. From what [`refresh`](Self::refresh) read, with no resource
    /// read again: ask an index refreshed for the module as it is.
    pub fn holders(&self, target: ResKey, literals: bool) -> Vec<ResKey> {
        let kinds = kinds(target.restype);
        let name = target.resref.to_string();
        let names = |r: &Reference| kinds.contains(&r.kind) && r.target == target.resref;
        let spells = |read: &Read| {
            let spelled = |&(a, b): &(usize, usize)| {
                read.data.get(a..b).is_some_and(|s| s.eq_ignore_ascii_case(name.as_bytes()))
            };
            literals && read.strings.iter().any(spelled)
        };
        let mut keys: Vec<ResKey> = (self.seen.iter())
            .filter(|(_, read)| read.refs.iter().any(names) || spells(read))
            .map(|(k, _)| *k)
            .collect();
        keys.sort();
        keys
    }

    /// [`usages`] of `target`, from what [`refresh`](Self::refresh) read.
    pub fn usages(&self, target: ResKey) -> Vec<Usage> {
        let kinds = kinds(target.restype);
        let hit = |r: &&Reference| kinds.contains(&r.kind) && r.target == target.resref;
        let mut keys: Vec<&ResKey> = self
            .seen
            .iter()
            .filter(|(_, read)| read.refs.iter().any(|r| hit(&r)))
            .map(|(k, _)| k)
            .collect();
        keys.sort();
        let mut out = Vec::new();
        for key in keys {
            let read = &self.seen[key];
            let gff = if key.restype.is_gff() { Gff::read(&read.data).ok() } else { None };
            for r in read.refs.iter().filter(hit) {
                let place = place_of(*key, gff.as_ref(), &r.path);
                out.push(Usage { from: *key, path: r.path.clone(), place });
            }
        }
        out
    }

    /// The module's blueprints whose own tag (their root's `Tag`) is
    /// `tag`, in order: what is placed from any of them has it. From what
    /// [`refresh`](Self::refresh) read.
    pub fn blueprints_tagged(&self, tag: &[u8]) -> Vec<ResKey> {
        if tag.is_empty() {
            return Vec::new();
        }
        let mut out: Vec<ResKey> = (self.seen.iter())
            .filter(|(k, _)| ObjectKind::from_restype(k.restype).is_some())
            .filter(|(_, r)| {
                let own = |path: &GffPath| matches!(&path.0[..], [Step::Field(l)] if l == "Tag");
                r.tags.iter().any(|(path, t)| own(path) && t == tag)
            })
            .map(|(k, _)| *k)
            .collect();
        out.sort();
        out
    }

    /// [`tag_usages`] of `tag`, from what [`refresh`](Self::refresh) read.
    /// (A tag that is ASCII: one with other letters is asked for as the
    /// module has it, [`tag_usages_of`](Self::tag_usages_of).)
    pub fn tag_usages(&self, tag: &str) -> Vec<Usage> {
        self.tag_usages_of(tag.as_bytes())
    }

    /// Where the module names the tag `tag`, given as the module's files
    /// have it (in the module's codepage: `Señor` is `Se\xF1or` in
    /// Windows-1252, and its UTF-8 bytes are found nowhere).
    pub fn tag_usages_of(&self, tag: &[u8]) -> Vec<Usage> {
        if tag.is_empty() {
            return Vec::new();
        }
        let hit = |t: &&(GffPath, Vec<u8>)| t.1 == tag;
        let mut keys: Vec<&ResKey> = self
            .seen
            .iter()
            .filter(|(_, r)| r.tags.iter().any(|t| hit(&t)))
            .map(|(k, _)| k)
            .collect();
        keys.sort();
        let mut out = Vec::new();
        for key in keys {
            let read = &self.seen[key];
            let gff = Gff::read(&read.data).ok();
            for (path, _) in read.tags.iter().filter(hit) {
                let place = describe(*key, gff.as_ref(), path);
                out.push(Usage { from: *key, path: Location::Gff(path.clone()), place });
            }
        }
        out
    }

    /// Where the module names the talk-table line `strref` (the number as
    /// the files have it: a custom table's lines from 16777216): in a
    /// localized string of a GFF resource, or in a 2DA of the module in a
    /// column known to hold StrRefs. From what
    /// [`refresh`](Self::refresh) read; the haks' 2DAs are not the
    /// module's, and not looked in.
    pub fn strref_usages(&self, strref: u32) -> Vec<Usage> {
        let hit = |t: &&(Location, u32)| t.1 == strref;
        let mut keys: Vec<&ResKey> = (self.seen.iter())
            .filter(|(_, r)| r.strrefs.iter().any(|t| hit(&t)))
            .map(|(k, _)| k)
            .collect();
        keys.sort();
        let mut out = Vec::new();
        for key in keys {
            let read = &self.seen[key];
            let gff = if key.restype.is_gff() { Gff::read(&read.data).ok() } else { None };
            for (path, _) in read.strrefs.iter().filter(hit) {
                let place = match (&gff, path) {
                    (Some(_), Location::Gff(p)) => describe(*key, gff.as_ref(), p),
                    _ => format!("{key} › {path}"),
                };
                out.push(Usage { from: *key, path: path.clone(), place });
            }
        }
        out
    }

    /// [`strref_usages`](Self::strref_usages) of `strref` in `module`, read
    /// one resource at a time and `stop` asked between them (the talk
    /// table editor's References panel, on a thread of its own): `None`
    /// where it was stopped. What it finds is what an index of the module
    /// finds.
    pub fn strref_usages_until(
        module: &Module,
        strref: u32,
        stop: &dyn Fn() -> bool,
    ) -> Option<Vec<Usage>> {
        let mut keys: Vec<ResKey> = module.keys().copied().collect();
        keys.sort();
        let mut out = Vec::new();
        for key in keys {
            if stop() {
                return None;
            }
            let Some(data) = module.shared(&key) else { continue };
            if key.restype == ResType::NSS {
                // Every function in `STRREF_FUNCTIONS` contains one of these 6-byte prefixes.
                let may_reference =
                    data.windows(6).any(|w| matches!(w, b"StrRef" | b"SetTlk" | b"GetDia"));
                if !may_reference {
                    continue;
                }
                let tokens = tokenize(data);
                for (path, n) in script_strrefs(data, &tokens) {
                    if n == strref {
                        let place = format!("{key} › {path}");
                        out.push(Usage { from: key, path, place });
                    }
                }
            } else if key.restype.is_gff() {
                let Ok(gff) = Gff::read(data) else { continue };
                let mut fields = Vec::new();
                strref_fields(&gff.root, key.restype, &mut fields);
                for (path, n) in fields {
                    if n == strref
                        && let Location::Gff(p) = path
                    {
                        let place = describe(key, Some(&gff), &p);
                        out.push(Usage { from: key, path: Location::Gff(p), place });
                    }
                }
            } else if key.restype == ResType::SSF {
                let Ok(ssf) = mg_ssf::Ssf::read(data) else { continue };
                for (i, e) in ssf.entries.iter().enumerate() {
                    if !e.strref.is_none() && e.strref.0 == strref {
                        let path = Location::Entry(i);
                        let place = format!("{key} › {path}");
                        out.push(Usage { from: key, path, place });
                    }
                }
            } else if key.restype == ResType::TWODA {
                let lower = key.resref.to_lowercase();
                let name = lower
                    .as_str()
                    .map(std::borrow::Cow::Borrowed)
                    .unwrap_or_else(|| std::borrow::Cow::Owned(lower.to_string_lossy()));
                let mut cols = crate::doctor::STRREF_COLUMNS
                    .iter()
                    .filter(|(t, _)| *t == name.as_ref())
                    .peekable();
                if cols.peek().is_none() {
                    continue;
                }
                let Ok(table) = mg_2da::TwoDa::parse(data, mg_core::Codepage::default()) else {
                    continue;
                };
                for (_, column) in cols {
                    let Some(col) = table.column(column) else { continue };
                    for row in 0..table.len() {
                        let cell = table.cell(row, col).and_then(mg_2da::parse_int);
                        if cell.and_then(|n| u32::try_from(n).ok()) == Some(strref) {
                            let path = Location::Cell { row, column: (*column).to_string() };
                            let place = format!("{key} › {path}");
                            out.push(Usage { from: key, path, place });
                        }
                    }
                }
            }
        }
        Some(out)
    }

    /// [`mentions`] of `name`, from what [`refresh`](Self::refresh) read.
    pub fn mentions(&self, name: &str, ignore_case: bool, codepage: Codepage) -> Vec<Mention> {
        self.mentions_of(name.as_bytes(), ignore_case, codepage)
    }

    /// The scripts' strings that spell `name`, given as the scripts'
    /// files have it (a tag with a letter outside ASCII, in their
    /// codepage); `codepage` reads the lines shown.
    pub fn mentions_of(&self, name: &[u8], ignore_case: bool, codepage: Codepage) -> Vec<Mention> {
        let mut keys: Vec<&ResKey> =
            self.seen.iter().filter(|(_, r)| !r.strings.is_empty()).map(|(k, _)| k).collect();
        keys.sort();
        let mut out = Vec::new();
        for key in keys {
            let read = &self.seen[key];
            let src = &read.data[..];
            let mut lines = None;
            for &(a, b) in &read.strings {
                let s = &src[a..b];
                let same = match ignore_case {
                    true => s.eq_ignore_ascii_case(name),
                    false => s == name,
                };
                if same {
                    let lines = lines.get_or_insert_with(|| line_starts(src));
                    out.push(mention_at(*key, src, lines, a, codepage));
                }
            }
        }
        out
    }
}

/// Where each line of a source begins.
pub(crate) fn line_starts(src: &[u8]) -> Vec<usize> {
    std::iter::once(0)
        .chain(src.iter().enumerate().filter(|(_, b)| **b == b'\n').map(|(i, _)| i + 1))
        .collect()
}

/// The mention of a string that begins at `start` of a script's source
/// (`lines`: [`line_starts`] of it, found once for all its mentions):
/// only its own line is read, in `codepage` (scripts have none of their
/// own: the game reads their strings in its language's, Windows-1250 for
/// Polish).
pub(crate) fn mention_at(
    script: ResKey,
    src: &[u8],
    lines: &[usize],
    start: usize,
    codepage: Codepage,
) -> Mention {
    let line = lines.partition_point(|&s| s <= start);
    let from = lines[line - 1];
    let to = lines.get(line).map_or(src.len(), |&next| next - 1);
    let text = codepage.decode(&src[from..to]).trim().to_string();
    Mention { script, line, text }
}

/// GFF string fields that name a tag: an object's own, a transition's
/// destination, a lock's key, a conversation line's journal category.
const TAG_FIELDS: [&str; 4] = ["Tag", "LinkedTo", "KeyName", "Quest"];

/// Where a tag is used: objects, blueprints and areas with that tag, and
/// the transitions, locks and conversation lines that name it (compared
/// exactly, as the game's tag lookups do): a question of a
/// [`UsageIndex`] of the GFF resources, read for it.
pub fn tag_usages(module: &Module, tag: &str) -> Vec<Usage> {
    tag_usages_of(module, tag.as_bytes())
}

/// [`tag_usages`] of a tag given as the module's files have it, in the
/// module's codepage ([`UsageIndex::tag_usages_of`]): how a tag with a
/// letter outside ASCII is asked for.
pub fn tag_usages_of(module: &Module, tag: &[u8]) -> Vec<Usage> {
    if tag.is_empty() {
        return Vec::new();
    }
    UsageIndex::of_where(module, &|k| k.restype.is_gff()).tag_usages_of(tag)
}

/// The strings in the module's scripts that spell `name`: ignoring case for
/// a resource name (the game looks resources up so), exactly for a tag;
/// each with its line read in the scripts' `codepage`. A question of a
/// [`UsageIndex`] of the scripts, read for it.
pub fn mentions(
    module: &Module,
    name: &str,
    ignore_case: bool,
    codepage: Codepage,
) -> Vec<Mention> {
    mentions_of(module, name.as_bytes(), ignore_case, codepage)
}

/// [`mentions`] of a name given as the scripts' files have it, in their
/// codepage ([`UsageIndex::mentions_of`]).
pub fn mentions_of(
    module: &Module,
    name: &[u8],
    ignore_case: bool,
    codepage: Codepage,
) -> Vec<Mention> {
    UsageIndex::of_where(module, &|k| k.restype == ResType::NSS).mentions_of(
        name,
        ignore_case,
        codepage,
    )
}

/// The spans (inside the quotes) of a source's plain string literals equal
/// to `name`.
fn string_literals(src: &[u8], name: &str, ignore_case: bool) -> Vec<(usize, usize)> {
    tokenize(src)
        .into_iter()
        .filter(|t| matches!(t.kind, TokenKind::String { terminated: true }))
        .map(|t| (t.span.start + 1, t.span.end - 1))
        .filter(|&(a, b)| {
            let s = &src[a..b];
            if ignore_case { s.eq_ignore_ascii_case(name.as_bytes()) } else { s == name.as_bytes() }
        })
        .collect()
}

/// A location's place, for people: a GFF field's as [`describe`] says it,
/// else the resource and the location (`caller.nss › line 3`).
pub fn place_of(key: ResKey, gff: Option<&Gff>, at: &Location) -> String {
    match at {
        Location::Gff(path) => describe(key, gff, path),
        other => format!("{key} › {other}"),
    }
}

/// A path's place, for people (as findings say it: their `at`).
pub fn describe(key: ResKey, gff: Option<&Gff>, path: &GffPath) -> String {
    let name = key.resref.to_string();
    let field = |label: &str| -> String {
        match label.strip_prefix("Script") {
            Some(rest) if !rest.is_empty() => format!("On{rest}"),
            _ => label.to_string(),
        }
    };
    let steps = &path.0;
    let last = path.label();
    let string = |s: &Struct, label: &str| -> Option<String> {
        match s.get(label)? {
            Value::String(v) => Some(String::from_utf8_lossy(v).into_owned()),
            _ => None,
        }
    };
    match key.restype {
        ResType::IFO => {
            let what = match steps.first() {
                Some(s) if s.label().starts_with("Mod_Area_list") => "area list".to_string(),
                Some(Step::Field(l)) if l == "Mod_Entry_Area" => "start area".to_string(),
                Some(s) if s.label().starts_with("Mod_CacheNSSList") => {
                    "cached scripts".to_string()
                }
                Some(Step::Field(l)) => l.trim_start_matches("Mod_").to_string(),
                Some(Step::Item(l, i)) => format!("{}[{i}]", l.trim_start_matches("Mod_")),
                None => String::new(),
            };
            format!("Module › {what}")
        }
        ResType::GIT => {
            let Some((list, index)) = steps.first().and_then(Step::item) else {
                return format!("{name} › {}", field(last));
            };
            let kind = ObjectKind::from_list(list).map_or("object", ObjectKind::name);
            let tag = gff
                .and_then(|g| match g.root.get(list) {
                    Some(Value::List(items)) => items.get(index),
                    _ => None,
                })
                .and_then(|s| string(s, "Tag"))
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| format!("#{}", index + 1));
            let inner = if steps.len() > 2 {
                format!(
                    "{} {}",
                    match steps[1].label() {
                        "ItemList" | "Equip_ItemList" => "inventory",
                        "CreatureList" => "creatures",
                        other => other,
                    },
                    field(last)
                )
            } else {
                field(last)
            };
            format!("{name} › {kind} {tag} › {inner}")
        }
        ResType::ARE => format!("{name} (area) › {}", field(last)),
        ResType::DLG => {
            let Some((list, index)) = steps.first().and_then(Step::item) else {
                return format!("{name} › {}", field(last));
            };
            let who = match list {
                "EntryList" => "NPC line",
                "ReplyList" => "PC line",
                "StartingList" => "start",
                _ => list,
            };
            let text = gff
                .and_then(|g| match g.root.get(list) {
                    Some(Value::List(items)) => items.get(index),
                    _ => None,
                })
                .and_then(|s| s.locstring("Text"))
                .map(|t| t.shown_in(Language::ENGLISH, mg_core::Codepage::WINDOWS_1252))
                .filter(|t| !t.is_empty())
                .map(|t| {
                    let t: String = t.chars().take(40).collect();
                    format!(" “{t}”")
                })
                .unwrap_or_default();
            let what = match last {
                "Active" => "condition".to_string(),
                "Script" => "action".to_string(),
                other => field(other),
            };
            let link = if steps.len() > 2 { " (link)" } else { "" };
            format!("{name} › {who} {}{text}{link} › {what}", index + 1)
        }
        _ => format!("{key} › {}", field(last)),
    }
}

/// Why a rename can't be done.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RenameError {
    #[error("{0} can't be renamed")]
    NotRenamable(ResKey),
    #[error("{0} is not in the module")]
    Missing(ResKey),
    #[error("{0} already exists")]
    Exists(ResKey),
    #[error("the new name is the old one")]
    SameName,
    #[error("{0}: {1}")]
    Resource(ResKey, String),
}

/// What a rename changed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenameReport {
    /// The resources written (renamed ones under their new names).
    pub changed: Vec<ResKey>,
    /// References rewritten.
    pub references: usize,
    /// `#include` lines and script strings rewritten.
    pub in_scripts: usize,
    /// Cells of the module's own 2DAs that named a renamed script,
    /// rewritten ([`crate::verify::script_columns`]).
    pub in_tables: usize,
    /// Scripts whose source changed; their compiled code was removed, to be
    /// compiled again.
    pub recompile: Vec<ResKey>,
    /// Those of them that had a debug file (`.ndb`): to be compiled with
    /// one again. A renamed script that had one is among them, changed or
    /// not: its debug file names it as it was.
    pub debug: Vec<ResKey>,
}

/// Compiles what a rename left without compiled code
/// ([`RenameReport::recompile`]): those that had a debug file with one
/// again, then the module's scripts without compiled code, by `external`
/// when it is given and with debug files when `debug` asks, as the
/// module's other builds. What each compile gave. (The toolset's Rename
/// and `mg rename` each had a copy, which took the built-in compiler.)
pub fn recompile(
    module: &mut Module,
    resman: &ResMan,
    report: &RenameReport,
    external: Option<&crate::external_compiler::ExternalCompiler>,
    debug: bool,
) -> Vec<crate::build::ScriptResult> {
    use crate::build::{ScriptSelection, compile_named_with, compile_scripts_with};
    let mut results = compile_named_with(module, resman, &report.debug, external, true);
    results.extend(compile_scripts_with(
        module,
        resman,
        ScriptSelection::Uncompiled,
        external,
        debug,
    ));
    results
}

/// Renames `from` (with its family: a script's `.ncs` and `.ndb`, an area's
/// `.git` and `.gic`) to `to` and points everything in the module that names
/// it at the new name: references, its own name fields (an area's `ResRef`,
/// a blueprint's `TemplateResRef`, a store's `ResRef`), `#include` lines,
/// a script's name in the cells of the module's own 2DAs that hold one
/// ([`crate::verify::script_columns`]; the haks' tables are not the
/// module's: [`hak_scripts`] finds what is left in them) and, with
/// `literals`, script strings spelling the old name.
pub fn rename(
    module: &mut Module,
    from: ResKey,
    to: ResRef,
    literals: bool,
) -> Result<RenameReport, RenameError> {
    rename_among(module, from, to, literals, None)
}

/// [`rename`] that reads, for what names the resource, only `holders`:
/// the resources an index of the module's references says name it
/// ([`UsageIndex::holders`], asked with the same `literals` of an index
/// refreshed for `module` as it is). Without them every GFF resource and
/// script of the module is read, as [`rename`] does (0.8 s of a
/// persistent world, on one core: the window has the index, and the
/// command line has not). The module's own tables are read either way.
pub fn rename_among(
    module: &mut Module,
    from: ResKey,
    to: ResRef,
    literals: bool,
    holders: Option<&[ResKey]>,
) -> Result<RenameReport, RenameError> {
    let kinds = kinds(from.restype);
    if kinds.is_empty() {
        return Err(RenameError::NotRenamable(from));
    }
    if to == from.resref {
        return Err(RenameError::SameName);
    }
    let family = family(from.restype);
    let moving: Vec<ResType> =
        family.iter().copied().filter(|t| module.contains(&ResKey::new(from.resref, *t))).collect();
    if moving.is_empty() {
        return Err(RenameError::Missing(from));
    }
    if let Some(t) = family.iter().find(|t| module.contains(&ResKey::new(to, **t))) {
        return Err(RenameError::Exists(ResKey::new(to, *t)));
    }
    let mut report = RenameReport::default();
    let bad = |k: ResKey| move |e: String| RenameError::Resource(k, e);
    // (The resource itself is read under its new name, whatever names it.)
    let held: Option<std::collections::HashSet<ResKey>> = holders
        .map(|h| h.iter().copied().chain(family.iter().map(|t| ResKey::new(to, *t))).collect());
    let read = |k: &ResKey| held.as_ref().is_none_or(|h| h.contains(k));

    // The resources themselves, under the new name, with their own name.
    for t in moving {
        let (old, new) = (ResKey::new(from.resref, t), ResKey::new(to, t));
        let mut data = module.remove(&old).expect("present").to_vec();
        let own = match t {
            ResType::ARE => Some("ResRef"),
            t if t.is_gff() && kinds.iter().any(|k| matches!(k, RefKind::Blueprint(_))) => {
                Some(ObjectKind::resref_field_of(t))
            }
            _ => None,
        };
        if let Some(label) = own {
            let mut g = Gff::read(&data).map_err(|e| bad(old)(e.to_string()))?;
            if g.root.get(label).is_some() {
                g.root.set(label, Value::resref(to));
                data = g.to_bytes().map_err(|e| bad(old)(e.to_string()))?;
            }
        }
        module.set(new, data);
        report.changed.push(new);
    }

    // (What is in `report.changed` so far, to name each resource once:
    // looked for in the list itself, every resource a rename changed was
    // compared with all those before it.)
    let mut listed: std::collections::HashSet<ResKey> = report.changed.iter().copied().collect();

    // References in GFF resources.
    let keys: Vec<ResKey> = module.keys().copied().filter(&read).collect();
    for key in keys {
        if key.restype.is_gff() {
            let Some(Ok(mut g)) = module.gff(&key) else { continue };
            let n = rewrite_references(&mut g, &kinds, from.resref, to);
            if n > 0 {
                module.set_gff(key, &g).map_err(|e| bad(key)(e.to_string()))?;
                report.references += n;
                if listed.insert(key) {
                    report.changed.push(key);
                }
            }
        }
    }

    // A blueprint's entry in the custom palette: its ResRef, in its place.
    if let Some(kind) = ObjectKind::from_restype(from.restype) {
        let key = kind.custom_key();
        if let Some(Ok(mut g)) = module.gff(&key)
            && crate::palette::rename_entries(&mut g, from.resref, to)
        {
            module.set_gff(key, &g).map_err(|e| bad(key)(e.to_string()))?;
            report.changed.push(key);
        }
    }

    // A script's name in the module's own tables: the columns the game
    // runs a script from, and those a table's description says hold one
    // (a whole cell, in any case, as the game looks a script up).
    if kinds.contains(&RefKind::Script) {
        let (old, new) = (from.resref.to_string(), to.to_string());
        let mut tables: Vec<ResKey> = module.keys_of(ResType::TWODA).copied().collect();
        tables.sort();
        for key in tables {
            let columns = crate::verify::script_columns(module, &key);
            if columns.is_empty() {
                continue;
            }
            let data = module.get(&key).expect("present").to_vec();
            let codepage = Codepage::default();
            let Ok(mut table) = mg_2da::TwoDa::parse(&data, codepage) else { continue };
            let mut cells = 0;
            for column in &columns {
                let Some(c) = table.column(column) else { continue };
                for row in 0..table.len() {
                    let names = |cell: &str| cell.trim().eq_ignore_ascii_case(&old);
                    if table.get(row, column).is_some_and(names) {
                        table
                            .set(row, c, Some(new.clone()))
                            .map_err(|e| bad(key)(e.to_string()))?;
                        cells += 1;
                    }
                }
            }
            if cells > 0 {
                let written =
                    table.to_bytes_like(codepage, &data).map_err(|e| bad(key)(e.to_string()))?;
                module.set(key, written);
                report.in_tables += cells;
                report.changed.push(key);
            }
        }
    }

    // Script sources: #include lines, and strings if asked.
    let scripts: Vec<ResKey> = module.keys_of(ResType::NSS).copied().filter(&read).collect();
    for key in scripts {
        let src = module.get(&key).expect("present").to_vec();
        let mut spans = Vec::new();
        if kinds.contains(&RefKind::Include) {
            spans.extend(include_spans(&src, &from.resref.to_string()));
        }
        if literals {
            for s in string_literals(&src, &from.resref.to_string(), true) {
                if !spans.contains(&s) {
                    spans.push(s);
                }
            }
        }
        if spans.is_empty() {
            continue;
        }
        spans.sort();
        let new_name = to.to_string();
        let mut out = Vec::with_capacity(src.len());
        let mut at = 0;
        for (a, b) in &spans {
            out.extend_from_slice(&src[at..*a]);
            out.extend_from_slice(new_name.as_bytes());
            at = *b;
        }
        out.extend_from_slice(&src[at..]);
        module.set(key, out);
        report.in_scripts += spans.len();
        if listed.insert(key) {
            report.changed.push(key);
        }
        report.recompile.push(key);
    }
    // Scripts that include a changed one, however indirectly, compile
    // differently too.
    let more = crate::refs::includers(module, &report.recompile);
    report.recompile.extend(more);
    let renamed = ResKey::new(to, ResType::NSS);
    if from.restype == ResType::NSS
        && module.contains(&ResKey::new(to, ResType::NDB))
        && !report.recompile.contains(&renamed)
    {
        report.recompile.push(renamed);
    }
    report.debug = (report.recompile.iter())
        .filter(|k| module.contains(&ResKey::new(k.resref, ResType::NDB)))
        .copied()
        .collect();
    for key in &report.recompile {
        for t in [ResType::NCS, ResType::NDB] {
            module.remove(&ResKey::new(key.resref, t));
        }
    }
    report.recompile.sort();
    Ok(report)
}

/// The spans (inside the quotes) of the `#include "name"`s naming `name`,
/// as the compiler reads them (one commented out is left as it is:
/// [`mg_script::lex::includes`]).
fn include_spans(src: &[u8], name: &str) -> Vec<(usize, usize)> {
    (mg_script::lex::includes(src).into_iter())
        .filter(|at| src[at.name.clone()].eq_ignore_ascii_case(name.as_bytes()))
        .map(|at| (at.name.start, at.name.end))
        .collect()
}

#[cfg(test)]
mod tests {
    use mg_core::{Gender, LocString};
    use mg_schema::{StructExt, git, ifo};

    use super::*;

    fn rr(s: &str) -> ResRef {
        ResRef::from_str(s).unwrap()
    }
    fn key(n: &str, t: ResType) -> ResKey {
        ResKey::new(rr(n), t)
    }

    /// A module with an area whose creature spawns with `guard_spawn`, which
    /// includes `inc_guard`; a conversation runs `guard_spawn` too.
    fn module() -> Module {
        let mut m = Module::new();
        let mut info = Gff::new(*b"IFO ");
        let mut a = ifo::MOD_AREA_LIST.new_item();
        a.write(&ifo::mod_area_list::AREA_NAME, rr("keep"));
        info.root.items_mut(&ifo::MOD_AREA_LIST).push(a);
        info.root.write(&ifo::MOD_ENTRY_AREA, rr("keep"));
        m.set_info(&info).unwrap();
        let mut are = Gff::new(*b"ARE ");
        are.root.set("ResRef", Value::resref(rr("keep")));
        are.root.set("Tag", Value::String(b"KEEP".to_vec()));
        m.set_gff(key("keep", ResType::ARE), &are).unwrap();
        let mut g = Gff::new(*b"GIT ");
        let mut c = git::CREATURE_LIST.new_item();
        c.write(&git::creature_list::TEMPLATE_RES_REF, rr("guard"));
        c.write(&git::creature_list::SCRIPT_SPAWN, rr("guard_spawn"));
        c.set("Tag", Value::String(b"GUARD".to_vec()));
        g.root.items_mut(&git::CREATURE_LIST).push(c);
        let mut door = Struct::new(8);
        door.set("Tag", Value::String(b"GATE".to_vec()));
        door.set("LinkedTo", Value::String(b"GUARD".to_vec()));
        g.root.set("Door List", Value::List(vec![door]));
        m.set_gff(key("keep", ResType::GIT), &g).unwrap();
        m.set_gff(key("keep", ResType::GIC), &Gff::new(*b"GIC ")).unwrap();
        let mut utc = Gff::new(*b"UTC ");
        utc.root.set("TemplateResRef", Value::resref(rr("guard")));
        utc.root.set("ScriptSpawn", Value::resref(rr("guard_spawn")));
        m.set_gff(key("guard", ResType::UTC), &utc).unwrap();
        let mut dlg = Gff::new(*b"DLG ");
        let mut entry = Struct::new(0);
        entry.set(
            "Text",
            Value::LocString(LocString::from_text(Language::ENGLISH, Gender::Male, "Halt!")),
        );
        entry.set("Script", Value::resref(rr("guard_spawn")));
        dlg.root.set("EntryList", Value::List(vec![entry]));
        m.set_gff(key("guard_talk", ResType::DLG), &dlg).unwrap();
        m.set(
            key("guard_spawn", ResType::NSS),
            b"#include \"inc_guard\"\nvoid main() { Guard(); }\n".to_vec(),
        );
        m.set(key("guard_spawn", ResType::NCS), b"NCS V1.0".to_vec());
        m.set(key("inc_guard", ResType::NSS), b"void Guard() {}\n".to_vec());
        m.set(
            key("on_load", ResType::NSS),
            b"void main() {\n  // \"guard_spawn\" in a comment\n  ExecuteScript(\"GUARD_SPAWN\", OBJECT_SELF);\n  object o = GetObjectByTag(\"GUARD\");\n}\n"
                .to_vec(),
        );
        m
    }

    /// A mention is its line's number and text, read from that line
    /// alone; fields that name a tag or a talk-table line are found with
    /// their paths, through structs and lists.
    #[test]
    fn mentions_and_fields_have_their_places() {
        let src = b"a\r\n  x(\"one\"); y(\"one\");\r\nlast \"one\"";
        let lines = line_starts(src);
        let k = key("s", ResType::NSS);
        let at = |n: usize| src.windows(5).enumerate().filter(|(_, w)| w == b"\"one\"").nth(n);
        let m = |n: usize| mention_at(k, src, &lines, at(n).unwrap().0 + 1, Codepage::WINDOWS_1252);
        assert_eq!((m(0).line, m(0).text.as_str()), (2, "x(\"one\"); y(\"one\");"));
        assert_eq!((m(1).line, m(2).line, m(2).text.as_str()), (2, 3, "last \"one\""));
        let mut item = Struct::new(0);
        item.set("Tag", Value::String(b"T".to_vec()));
        item.set("Name", Value::LocString(mg_core::LocString::from_strref(mg_core::StrRef(7))));
        let mut root = Struct::new(0);
        root.set("List", Value::List(vec![Struct::new(0), item]));
        root.set("Tag", Value::String(b"R".to_vec()));
        let (mut tags, mut strrefs) = (Vec::new(), Vec::new());
        tag_fields(&root, &mut tags);
        strref_fields(&root, ResType::UTC, &mut strrefs);
        let tags: Vec<(String, Vec<u8>)> =
            tags.into_iter().map(|(p, t)| (p.to_string(), t)).collect();
        let strrefs: Vec<(String, u32)> =
            (strrefs.into_iter()).map(|(p, n)| (p.to_string(), n)).collect();
        assert_eq!(
            tags,
            [("/List[1]/Tag".to_string(), b"T".to_vec()), ("/Tag".into(), b"R".to_vec())]
        );
        assert_eq!(strrefs, [("/List[1]/Name".to_string(), 7)]);
    }

    #[test]
    fn usages_have_readable_places() {
        let m = module();
        let places: Vec<String> =
            usages(&m, key("guard_spawn", ResType::NSS)).into_iter().map(|u| u.place).collect();
        assert_eq!(
            places,
            [
                "guard.utc › OnSpawn",
                "guard_talk › NPC line 1 “Halt!” › action",
                "keep › creature GUARD › OnSpawn",
            ]
        );
        let inc = usages(&m, key("inc_guard", ResType::NSS));
        assert_eq!(inc.len(), 1);
        assert_eq!((inc[0].from, inc[0].line()), (key("guard_spawn", ResType::NSS), Some(1)));
        let area = usages(&m, key("keep", ResType::ARE));
        let places: Vec<&str> = area.iter().map(|u| u.place.as_str()).collect();
        assert_eq!(places, ["Module › area list", "Module › start area"]);
        let creature = usages(&m, key("guard", ResType::UTC));
        assert_eq!(creature[0].instance(), Some(("Creature List", 0)));

        let tags: Vec<String> = tag_usages(&m, "GUARD").into_iter().map(|u| u.place).collect();
        assert_eq!(tags, ["keep › creature GUARD › Tag", "keep › door GATE › LinkedTo"]);
        assert_eq!(mentions(&m, "GUARD", false, Codepage::WINDOWS_1252).len(), 1);
        let m2 = mentions(&m, "guard_spawn", true, Codepage::WINDOWS_1252);
        assert_eq!(m2.len(), 1, "comments don't count");
        assert_eq!(m2[0].line, 3);
    }

    /// A script's line is read in the scripts' codepage: a Polish script's
    /// "ą" (0xB9 in Windows-1250) is not "�", as UTF-8 read it.
    #[test]
    fn a_mention_s_line_is_read_in_the_scripts_codepage() {
        let mut m = Module::new();
        let src = b"void main() { SpeakString(\"Id\xb9\"); ExecuteScript(\"next_one\"); }\n";
        m.set(key("polish", ResType::NSS), src.to_vec());
        let polish = mentions(&m, "next_one", true, Codepage::WINDOWS_1250);
        assert_eq!(
            polish[0].text,
            "void main() { SpeakString(\"Idą\"); ExecuteScript(\"next_one\"); }"
        );
        let mut index = UsageIndex::default();
        index.refresh(&m);
        assert_eq!(index.mentions("next_one", true, Codepage::WINDOWS_1250), polish);
    }

    #[test]
    fn renaming_a_script_rewrites_references_and_asks_for_recompiling() {
        let mut m = module();
        let r = rename(&mut m, key("guard_spawn", ResType::NSS), rr("guard_wake"), true).unwrap();
        assert!(!m.contains(&key("guard_spawn", ResType::NSS)));
        assert!(m.contains(&key("guard_wake", ResType::NSS)));
        assert!(m.contains(&key("guard_wake", ResType::NCS)), "compiled code moves with it");
        assert_eq!(r.references, 3);
        assert_eq!(r.in_scripts, 1);
        assert_eq!(r.recompile, [key("on_load", ResType::NSS)]);
        assert!(!m.contains(&key("on_load", ResType::NCS)));
        let src =
            String::from_utf8(m.get(&key("on_load", ResType::NSS)).unwrap().to_vec()).unwrap();
        assert!(src.contains("ExecuteScript(\"guard_wake\"") && src.contains("// \"guard_spawn\""));
        assert!(usages(&m, key("guard_spawn", ResType::NSS)).is_empty());
        assert_eq!(usages(&m, key("guard_wake", ResType::NSS)).len(), 3);
        // The same again is refused; the old name is gone.
        assert_eq!(
            rename(&mut m, key("guard_spawn", ResType::NSS), rr("x"), false),
            Err(RenameError::Missing(key("guard_spawn", ResType::NSS)))
        );
    }

    /// What a rename changed is each resource once, in the order it was
    /// changed: the renamed ones, the GFF resources that named them, the
    /// scripts. A script that spells its own name is among the first and
    /// not named again; and a hundred creatures that run it are a hundred
    /// entries (each was looked for in the whole list so far, which a set
    /// answers now).
    #[test]
    fn what_a_rename_changed_names_each_resource_once() {
        let mut m = module();
        m.set(
            key("guard_spawn", ResType::NSS),
            b"void main() { ExecuteScript(\"guard_spawn\", OBJECT_SELF); }\n".to_vec(),
        );
        for i in 0..100 {
            let mut utc = Gff::new(*b"UTC ");
            utc.root.set("ScriptSpawn", Value::resref(rr("guard_spawn")));
            m.set_gff(key(&format!("extra{i:03}"), ResType::UTC), &utc).unwrap();
        }
        let r = rename(&mut m, key("guard_spawn", ResType::NSS), rr("guard_wake"), true).unwrap();
        let names: Vec<String> = r.changed.iter().map(ToString::to_string).collect();
        let distinct: std::collections::BTreeSet<&String> = names.iter().collect();
        assert_eq!(distinct.len(), names.len(), "{names:?}");
        assert_eq!(names.len(), 2 + 103 + 1, "{names:?}");
        let mut renamed = names[..2].to_vec();
        renamed.sort();
        assert_eq!(renamed, ["guard_wake.ncs", "guard_wake.nss"], "{names:?}");
        assert_eq!(names.last().map(String::as_str), Some("on_load.nss"));
        let mut referring = names[2..105].to_vec();
        referring.sort();
        let mut expected: Vec<String> = (0..100).map(|i| format!("extra{i:03}.utc")).collect();
        expected.extend(["guard.utc", "guard_talk.dlg", "keep.git"].map(String::from));
        expected.sort();
        assert_eq!(referring, expected);
    }

    /// A script's name in the module's own tables follows a rename: in the
    /// columns the game runs a script from (`spells.2da`'s ImpactScript)
    /// and in those a table's description says hold a script, a whole cell
    /// in any case; another column's cell and a longer name are left, and
    /// the table keeps its layout (the review's V4: the cells still named
    /// a script that was gone, and nothing said so).
    #[test]
    fn renaming_a_script_rewrites_the_module_s_own_tables() {
        let dir = mg_testkit::scratch_dir("rename-script-tables");
        let mut m = module();
        let spells = "2DA V2.0\r\n\r\n   Label  ImpactScript  Other\r\n0  Wake   GUARD_SPAWN   \
                      guard_spawn\r\n1  Sleep  guard_spawnx  ****\r\n";
        m.set(key("spells", ResType::TWODA), spells.as_bytes().to_vec());
        let modes = "2DA V2.0\n\n Label Script Mode\n0 Fight guard_spawn J_ONE\n";
        m.set(key("j_modes", ResType::TWODA), modes.as_bytes().to_vec());
        m.set(key("plain", ResType::TWODA), modes.as_bytes().to_vec());
        m.save_as(&crate::ModuleLocation::Folder(dir.clone())).unwrap();
        // (Its other column a list of the game's constants, which a rename
        // has no game data to read: the script column is still known.)
        std::fs::write(
            dir.join("j_modes.2da.toml"),
            "[columns.Script]\nkind = \"script\"\n[columns.Mode]\nkind = \"list\"\n\
             constants = \"nwscript\"\nprefix = \"J_\"\n",
        )
        .unwrap();
        let mut m = Module::open(&dir).unwrap();
        let r = rename(&mut m, key("guard_spawn", ResType::NSS), rr("guard_wake"), false).unwrap();
        assert_eq!(r.in_tables, 2);
        for table in ["spells", "j_modes"] {
            assert!(r.changed.contains(&key(table, ResType::TWODA)), "{table}: {:?}", r.changed);
        }
        let text = |name: &str| {
            String::from_utf8(m.get(&key(name, ResType::TWODA)).unwrap().to_vec()).unwrap()
        };
        assert_eq!(
            text("spells"),
            "2DA V2.0\r\n\r\n   Label  ImpactScript  Other\r\n0  Wake   guard_wake    \
             guard_spawn\r\n1  Sleep  guard_spawnx  ****\r\n"
        );
        assert_eq!(text("j_modes"), "2DA V2.0\n\n Label Script Mode\n0 Fight guard_wake J_ONE\n");
        assert_eq!(text("plain"), modes, "no description: its columns are not known");
        // A conversation's rename leaves the tables alone.
        let r = rename(&mut m, key("guard_talk", ResType::DLG), rr("guard_spawnx"), false);
        assert_eq!(r.map(|r| r.in_tables), Ok(0));
    }

    /// A rename given the resources the index says name the resource reads
    /// those alone, and gives the module and the report a rename that
    /// reads every resource gives: for a script (with and without its
    /// strings), a blueprint, an area and an include.
    #[test]
    fn a_rename_among_the_index_s_holders_is_the_rename() {
        let mut m = module();
        // (A script that names nothing: never among the holders.)
        m.set(key("idle", ResType::NSS), b"void main() {}\n".to_vec());
        let mut index = UsageIndex::default();
        index.refresh(&m);
        let spawn = key("guard_spawn", ResType::NSS);
        assert_eq!(
            index.holders(spawn, false),
            [
                key("guard", ResType::UTC),
                key("guard_talk", ResType::DLG),
                key("keep", ResType::GIT)
            ]
        );
        let with_strings = index.holders(spawn, true);
        assert!(with_strings.contains(&key("on_load", ResType::NSS)), "{with_strings:?}");
        let asked = [
            (spawn, false),
            (spawn, true),
            (key("guard", ResType::UTC), true),
            (key("keep", ResType::ARE), false),
            (key("inc_guard", ResType::NSS), false),
        ];
        for (from, literals) in asked {
            let (mut whole, mut among) = (m.clone(), m.clone());
            let holders = index.holders(from, literals);
            assert!(!holders.contains(&key("idle", ResType::NSS)), "{from}: {holders:?}");
            let a = rename(&mut whole, from, rr("renamed"), literals).unwrap();
            let b =
                rename_among(&mut among, from, rr("renamed"), literals, Some(&holders)).unwrap();
            assert_eq!(a, b, "{from}");
            assert!(a.references + a.in_scripts > 0, "{from}: something names it");
            let keys = |m: &Module| {
                let mut keys: Vec<ResKey> = m.keys().copied().collect();
                keys.sort();
                keys
            };
            assert_eq!(keys(&whole), keys(&among), "{from}");
            for k in keys(&whole) {
                assert_eq!(whole.get(&k), among.get(&k), "{from}: {k}");
            }
        }
    }

    /// The haks' tables are not the module's to rewrite: the cells that
    /// name a script are found, each hak's own copy, for the rename to say.
    #[test]
    fn the_haks_tables_cells_that_name_a_script_are_found() {
        use mg_resman::{LayerClass, MemContainer, priority};
        let table = |cell: &str| {
            format!("2DA V2.0\n\n   Label ImpactScript\n0  A {cell}\n1  B ****\n").into_bytes()
        };
        let spells = key("spells", ResType::TWODA);
        let (mut game, mut hak) = (MemContainer::new(), MemContainer::new());
        game.insert(spells, table("guard_spawn"));
        hak.insert(spells, table("Guard_Spawn"));
        hak.insert(
            key("traps", ResType::TWODA),
            b"2DA V2.0\n\n   Label TrapScript\n0  T guard_spawn2\n".to_vec(),
        );
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "key:nwn_base", LayerClass::Key, game);
        rm.add(priority::HAK_USER, "hak:kz_2da", LayerClass::Erf, hak);
        let found = hak_scripts(&rm, rr("guard_spawn"));
        let places: Vec<String> = found.iter().map(HakCell::place).collect();
        assert_eq!(places, ["kz_2da › spells.2da › row 0, ImpactScript"]);
        assert_eq!(
            hak_scripts_warning(rr("guard_spawn"), &found).unwrap(),
            "A cell of the haks' tables still names guard_spawn (kz_2da › spells.2da › row 0, \
             ImpactScript); the game will run nothing there until the hak's table names the new \
             script"
        );
        assert_eq!(hak_scripts_warning(rr("x"), &hak_scripts(&rm, rr("x"))), None);
    }

    /// The index answers as one read anew for the question does (the
    /// free functions), and reads again only what changed: a resource set
    /// anew, one added, one removed.
    #[test]
    fn the_index_answers_as_the_scan_and_reads_only_what_changed() {
        let mut m = module();
        let targets = [
            key("guard_spawn", ResType::NSS),
            key("inc_guard", ResType::NSS),
            key("keep", ResType::ARE),
            key("guard", ResType::UTC),
        ];
        let mut index = UsageIndex::default();
        let same = |index: &UsageIndex, m: &Module| {
            for t in targets {
                assert_eq!(index.usages(t), usages(m, t), "{t}");
                let name = t.resref.to_string();
                let cp = Codepage::WINDOWS_1252;
                assert_eq!(index.mentions(&name, true, cp), mentions(m, &name, true, cp), "{name}");
            }
            for tag in ["GUARD", "guard", "KEEP", ""] {
                assert_eq!(index.tag_usages(tag), tag_usages(m, tag), "{tag}");
                let cp = Codepage::WINDOWS_1252;
                assert_eq!(index.mentions(tag, false, cp), mentions(m, tag, false, cp), "{tag}");
            }
        };
        index.refresh(&m);
        assert_eq!(index.read, m.len());
        assert!(!index.usages(targets[0]).is_empty());
        assert!(!index.tag_usages("GUARD").is_empty());
        assert!(!index.mentions("guard_spawn", true, Codepage::WINDOWS_1252).is_empty());
        same(&index, &m);
        index.refresh(&m);
        assert_eq!(index.read, 0, "nothing changed");
        // A script that names the include no more; one that newly does.
        m.set(key("guard_spawn", ResType::NSS), b"void main() {}\n".to_vec());
        m.set(key("fresh", ResType::NSS), b"#include \"inc_guard\"\nvoid main() {}\n".to_vec());
        index.refresh(&m);
        assert_eq!(index.read, 2);
        same(&index, &m);
        m.remove(&key("fresh", ResType::NSS));
        index.refresh(&m);
        assert_eq!(index.read, 0);
        // Talk-table lines: a blueprint's name by StrRef, and a 2DA's
        // cell in a column that holds one; a text of its own is no line.
        let mut item = Gff::new(*b"UTI ");
        let named = mg_core::LocString { strref: mg_core::StrRef(16_777_220), strings: Vec::new() };
        item.root.set("LocalizedName", Value::LocString(named));
        let own = mg_core::LocString { strref: mg_core::StrRef::NONE, strings: Vec::new() };
        item.root.set("Description", Value::LocString(own));
        m.set_gff(key("sword", ResType::UTI), &item).unwrap();
        let table = b"2DA V2.0\n\n   Label StrRef ModelName\n0  Chair 16777220 plc_chair\n1  Stool 5 plc_stool\n";
        m.set(key("placeables", ResType::TWODA), table.to_vec());
        index.refresh(&m);
        let places: Vec<String> =
            index.strref_usages(16_777_220).into_iter().map(|u| u.place).collect();
        assert_eq!(places.len(), 2, "{places:?}");
        assert!(places[0].contains("placeables.2da") && places[0].contains("row 0, StrRef"));
        assert!(places[1].starts_with("sword"), "{places:?}");
        assert_eq!(index.strref_usages(5).len(), 1);
        assert!(index.strref_usages(u32::MAX).is_empty());
        // A palette's category by its STRREF (none: u32::MAX), a
        // soundset's entry, a script's call with the number written.
        let mut palette = Gff::new(*b"ITP ");
        let category = |strref: u32| {
            let mut s = Struct::new(0);
            s.set("STRREF", Value::Dword(strref));
            s.set("ID", Value::Byte(1));
            s
        };
        palette.root.set("MAIN", Value::List(vec![category(16_777_220), category(u32::MAX)]));
        m.set_gff(key("creaturepalcus", ResType::ITP), &palette).unwrap();
        let mut ssf = mg_ssf::Ssf { entries: Vec::new() };
        for strref in [mg_core::StrRef::NONE, mg_core::StrRef(16_777_220)] {
            ssf.entries.push(mg_ssf::SsfEntry { sound: b"vs_x".to_vec(), strref });
        }
        m.set(key("kz_guard", ResType::SSF), ssf.to_bytes().unwrap());
        let script = "void main()\n{\n    string s = GetStringByStrRef(16777220);\n    \
                      SendMessageToPCByStrRef(GetFirstPC(), 0x1000004);\n    \
                      SpeakStringByStrRef(nLine);\n    GetStringByStrRef(5 + 16777215);\n}\n";
        m.set(key("kz_talk", ResType::NSS), script.as_bytes().to_vec());
        index.refresh(&m);
        let places: Vec<String> =
            index.strref_usages(16_777_220).into_iter().map(|u| u.place).collect();
        assert_eq!(
            places,
            [
                "creaturepalcus.itp › STRREF",
                "kz_guard.ssf › entry 1",
                "kz_talk.nss › line 3",
                "kz_talk.nss › line 4",
                "placeables.2da › row 0, StrRef",
                "sword.uti › LocalizedName",
            ],
        );
        let talk =
            index.strref_usages(16_777_220).into_iter().find(|u| u.path == Location::Line(3));
        assert_eq!(talk.and_then(|u| u.line()), Some(3), "opened at its line");
        assert!(index.strref_usages(u32::MAX).is_empty(), "a category without one");
        // Set again with the bytes it had: not read again.
        let again = m.get(&key("inc_guard", ResType::NSS)).unwrap().to_vec();
        m.set(key("inc_guard", ResType::NSS), again);
        index.refresh(&m);
        assert_eq!(index.read, 0);
        same(&index, &m);
    }

    /// A script names a line where the number is written as the call's
    /// own argument (the second of SendMessageToPCByStrRef): not a
    /// variable's, a sum, another argument, a comment or a string.
    #[test]
    fn a_script_s_talk_table_lines_are_its_calls_numbers() {
        let src = "// GetStringByStrRef(7)\nvoid main() {\n\
                   GetStringByStrRef(7, GENDER_FEMALE); GetStringByStrRef( 8 );\n\
                   SendMessageToPCByStrRef(9, 10); FloatingTextStrRefOnCreature(11, o, F(12));\n\
                   string s = \"GetStringByStrRef(13)\"; GetStringByStrRef(x + 14);\n\
                   GetStringByStrRef(GetLocalInt(o, \"n\")); SetTlkOverride(0b101, \"x\");\n}\n";
        let found = script_strrefs(src.as_bytes(), &tokenize(src.as_bytes()));
        let lines: Vec<(String, u32)> = found.iter().map(|(l, n)| (l.to_string(), *n)).collect();
        let lines: Vec<(&str, u32)> = lines.iter().map(|(l, n)| (l.as_str(), *n)).collect();
        assert_eq!(
            lines,
            [("line 3", 7), ("line 3", 8), ("line 4", 10), ("line 4", 11), ("line 6", 5)]
        );
    }

    /// The haks' 2DAs: each hak's copy of a table, in the columns that
    /// hold a line; not the game's own, nor another column.
    #[test]
    fn the_haks_2das_name_their_lines() {
        use mg_resman::{LayerClass, MemContainer, priority};
        let table = |cell: &str| {
            format!("2DA V2.0\n\n   Label Name Description\n0  Kz {cell} 16777300\n").into_bytes()
        };
        let classes = key("classes", ResType::TWODA);
        let (mut game, mut upper, mut lower) =
            (MemContainer::new(), MemContainer::new(), MemContainer::new());
        game.insert(classes, table("16777300"));
        upper.insert(classes, table("16777300"));
        lower.insert(classes, table("16777301"));
        lower.insert(key("feat", ResType::TWODA), b"2DA V2.0\n\n   FEAT\n0  16777300\n".to_vec());
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "key:nwn_base", LayerClass::Key, game);
        rm.add(priority::HAK, "hak:kz_top", LayerClass::Erf, upper);
        rm.add(priority::HAK_USER, "hak:kz_low", LayerClass::Erf, lower);
        let found: Vec<String> = hak_strrefs(&rm, 16_777_300).iter().map(HakCell::place).collect();
        assert_eq!(
            found,
            ["kz_low › feat.2da › row 0, FEAT", "kz_top › classes.2da › row 0, Name"]
        );
        assert!(hak_strrefs(&rm, 5).is_empty());
    }

    /// What leads into an area by tag, from outside it: another area's
    /// door to its gate, not the area's own door, not an item's tag in a
    /// creature's inventory, and not a tag another area's object has too.
    #[test]
    fn the_transitions_into_an_area_are_those_from_outside_to_its_own_tags() {
        let mut m = module();
        let mut g = Gff::new(*b"GIT ");
        let door = |tag: &[u8], to: &[u8]| {
            let mut d = Struct::new(8);
            d.set("Tag", Value::String(tag.to_vec()));
            d.set("LinkedTo", Value::String(to.to_vec()));
            d
        };
        g.root.set(
            "Door List",
            Value::List(vec![door(b"OUT_1", b"GATE"), door(b"OUT_2", b"GUARD"), door(b"", b"")]),
        );
        let mut c = git::CREATURE_LIST.new_item();
        c.set("Tag", Value::String(b"OTHER".to_vec()));
        let mut item = Struct::new(0);
        item.set("Tag", Value::String(b"GUARD".to_vec()));
        c.set("ItemList", Value::List(vec![item]));
        g.root.items_mut(&git::CREATURE_LIST).push(c);
        m.set_gff(key("outside", ResType::GIT), &g).unwrap();
        let mut index = UsageIndex::default();
        index.refresh(&m);
        let places: Vec<(ResKey, String)> = index
            .links_into(rr("keep"))
            .into_iter()
            .map(|u| (u.from, u.path.to_string()))
            .collect();
        // (The keep's own door leads to its guard, and the outside's
        // second door to the guard too: GUARD is the guard's alone, the
        // item's tag in the inventory being no destination.)
        assert_eq!(
            places,
            [
                (key("outside", ResType::GIT), "/Door List[0]/LinkedTo".to_string()),
                (key("outside", ResType::GIT), "/Door List[1]/LinkedTo".to_string()),
            ]
        );
        // A gate in the other area too: a door to GATE still goes there.
        let mut both = Gff::read(m.get(&key("outside", ResType::GIT)).unwrap()).unwrap();
        both.root.list_mut("Door List").unwrap()[2].set("Tag", Value::String(b"GATE".to_vec()));
        m.set_gff(key("outside", ResType::GIT), &both).unwrap();
        index.refresh(&m);
        let paths: Vec<String> =
            index.links_into(rr("keep")).into_iter().map(|u| u.path.to_string()).collect();
        assert_eq!(paths, ["/Door List[1]/LinkedTo"]);
        assert!(index.links_into(rr("outside")).is_empty(), "OUT_1, OUT_2: nothing leads there");
        // A third area with a guard of its own, then gone again: the
        // count of each tag's areas follows what the index holds.
        let mut third = Gff::new(*b"GIT ");
        third.root.set("Door List", Value::List(vec![door(b"GUARD", b"")]));
        m.set_gff(key("third", ResType::GIT), &third).unwrap();
        index.refresh(&m);
        assert!(index.links_into(rr("keep")).is_empty(), "GATE and GUARD: both elsewhere too");
        m.remove(&key("third", ResType::GIT));
        index.refresh(&m);
        let paths: Vec<String> =
            index.links_into(rr("keep")).into_iter().map(|u| u.path.to_string()).collect();
        assert_eq!(paths, ["/Door List[1]/LinkedTo"]);
    }

    /// [`UsageIndex::links_into`] as it was made: the index's resources
    /// all walked for the transitions that name the tags.
    fn links_by_walking(index: &UsageIndex, area: ResRef) -> Vec<Usage> {
        let git = ResKey::new(area, ResType::GIT);
        let own = |path: &GffPath| matches!(&path.0[..], [_, Step::Field(l)] if l == "Tag");
        let Some(read) = index.seen.get(&git) else { return Vec::new() };
        let mut tags: std::collections::HashSet<&[u8]> = (read.tags.iter())
            .filter(|(path, tag)| own(path) && !tag.is_empty())
            .map(|(_, tag)| &tag[..])
            .collect();
        let others = |tag: &[u8]| {
            (index.seen.iter())
                .filter(|(k, r)| {
                    k.restype == ResType::GIT
                        && **k != git
                        && r.tags.iter().any(|(p, t)| own(p) && t == tag)
                })
                .count()
        };
        tags.retain(|tag| others(tag) == 0);
        let leads = |path: &GffPath, tag: &[u8]| {
            matches!(path.0.last(), Some(Step::Field(l)) if l == "LinkedTo") && tags.contains(&tag)
        };
        let mut keys: Vec<&ResKey> = (index.seen.iter())
            .filter(|(k, _)| {
                k.resref != area || !matches!(k.restype, ResType::ARE | ResType::GIT | ResType::GIC)
            })
            .filter(|(_, r)| r.tags.iter().any(|(p, t)| leads(p, t)))
            .map(|(k, _)| k)
            .collect();
        keys.sort();
        let mut out = Vec::new();
        for key in keys {
            let read = &index.seen[key];
            let gff = Gff::read(&read.data).ok();
            for (path, _) in read.tags.iter().filter(|(p, t)| leads(p, t)) {
                let place = describe(*key, gff.as_ref(), path);
                out.push(Usage { from: *key, path: Location::Gff(path.clone()), place });
            }
        }
        out
    }

    /// The map of the transitions by their destination tag finds what the
    /// walk of every resource's tags found, in the same order: doors and
    /// triggers, several to one tag, a tag two areas have, areas with
    /// neither.
    #[test]
    fn the_map_of_transitions_finds_what_the_walk_does() {
        let mut m = module();
        let leading = |list: &str, kind: u32, objects: &[(&str, &str)]| {
            let items: Vec<Struct> = (objects.iter())
                .map(|(tag, to)| {
                    let mut o = Struct::new(kind);
                    o.set("Tag", Value::String(tag.as_bytes().to_vec()));
                    o.set("LinkedTo", Value::String(to.as_bytes().to_vec()));
                    o
                })
                .collect();
            (list.to_string(), Value::List(items))
        };
        // Area N holds the tag Tn (a door), leads to T(N+1) and T(N+3) by
        // a door and a trigger; T5 is held by areas 5 and 6.
        for n in 0..9 {
            let mut g = Gff::new(*b"GIT ");
            let own = format!("T{n}");
            let mut doors = vec![(own.as_str(), ""), ("", "")];
            let one = format!("T{}", (n + 1) % 9);
            let two = format!("T{}", (n + 3) % 9);
            doors.push(("D", one.as_str()));
            doors.push(("D2", two.as_str()));
            let (l, v) = leading("Door List", 8, &doors);
            g.root.set(&l, v);
            let (l, v) = leading("TriggerList", 1, &[("TR", one.as_str()), ("TR2", "NOWHERE")]);
            g.root.set(&l, v);
            if n == 6 {
                let (l, v) = leading("Waypoint List", 5, &[("T5", "")]);
                g.root.set(&l, v);
            }
            m.set_gff(key(&format!("area{n}"), ResType::GIT), &g).unwrap();
        }
        let mut index = UsageIndex::default();
        index.refresh(&m);
        let mut total = 0;
        for n in 0..10 {
            let area = rr(&format!("area{n}"));
            let (map, walk) = (index.links_into(area), links_by_walking(&index, area));
            assert_eq!(map, walk, "area{n}");
            total += map.len();
        }
        assert!(total >= 8, "{total} transitions found: the world has them");
    }

    /// A window reads only a few resources where it asks: past that, it
    /// is told so and nothing is read.
    #[test]
    fn the_index_reads_at_most_what_it_is_given() {
        let m = module();
        let mut index = UsageIndex::default();
        assert!(!index.refresh_at_most(&m, 3));
        assert!(index.usages(key("guard_spawn", ResType::NSS)).is_empty(), "nothing read");
        assert!(index.refresh_at_most(&m, m.len()));
        assert_eq!(index.read, m.len());
        assert_eq!(index.usages(key("guard", ResType::UTC)).len(), 1);
        let mut m = m;
        m.set(key("fresh", ResType::NSS), b"void main() {}\n".to_vec());
        assert!(index.refresh_at_most(&m, 1), "one resource new");
        assert_eq!(index.read, 1);
    }

    #[test]
    fn scripts_that_had_a_debug_file_are_to_get_one_again() {
        // A script renamed and nothing else changed: it is compiled
        // again all the same, its debug file naming it as it was.
        let mut m = Module::new();
        m.set(key("lone", ResType::NSS), b"void main() { }\n".to_vec());
        m.set(key("lone", ResType::NCS), b"NCS V1.0".to_vec());
        m.set(key("lone", ResType::NDB), b"NDB V1.0".to_vec());
        m.set(key("plain", ResType::NSS), b"void main() { ExecuteScript(\"lone\"); }\n".to_vec());
        m.set(key("plain", ResType::NCS), b"NCS V1.0".to_vec());
        let r = rename(&mut m, key("lone", ResType::NSS), rr("alone"), true).unwrap();
        assert_eq!(r.recompile, [key("alone", ResType::NSS), key("plain", ResType::NSS)]);
        // (The one that names it had no debug file, and gets none.)
        assert_eq!(r.debug, [key("alone", ResType::NSS)]);
        assert!(
            !m.contains(&key("alone", ResType::NDB)) && !m.contains(&key("lone", ResType::NDB))
        );
    }

    #[test]
    fn changed_includes_recompile_their_includers() {
        let mut m = module();
        m.set(
            key("inc_guard", ResType::NSS),
            b"void Guard() { ExecuteScript(\"guard_spawn\", OBJECT_SELF); }\n".to_vec(),
        );
        m.set(key("top", ResType::NSS), b"#include \"guard_spawn\"\n".to_vec());
        m.set(key("top", ResType::NCS), b"NCS V1.0".to_vec());
        let r = rename(&mut m, key("guard_spawn", ResType::NSS), rr("guard_wake"), true).unwrap();
        // inc_guard's string changed; guard_wake includes it; top includes guard_wake.
        let names: Vec<String> = r.recompile.iter().map(|k| k.resref.to_string()).collect();
        assert_eq!(names, ["guard_wake", "inc_guard", "on_load", "top"]);
        assert!(
            !m.contains(&key("guard_wake", ResType::NCS)) && !m.contains(&key("top", ResType::NCS))
        );
    }

    #[test]
    fn renaming_an_include_rewrites_include_lines() {
        let mut m = module();
        let r = rename(&mut m, key("inc_guard", ResType::NSS), rr("inc_watch"), false).unwrap();
        assert_eq!(r.in_scripts, 1);
        let src = m.get(&key("guard_spawn", ResType::NSS)).unwrap();
        assert!(src.starts_with(b"#include \"inc_watch\"\n"));
        assert!(!m.contains(&key("guard_spawn", ResType::NCS)), "to be compiled again");

        // One commented out includes nothing, and is left as written, as
        // References and the compiler read it.
        let text = b"/*\n#include \"inc_watch\"\n*/\n#include \"inc_watch\" // and\n".to_vec();
        m.set(key("guard_old", ResType::NSS), text);
        rename(&mut m, key("inc_watch", ResType::NSS), rr("inc_ward"), false).unwrap();
        let src = m.get(&key("guard_old", ResType::NSS)).unwrap();
        assert_eq!(src, b"/*\n#include \"inc_watch\"\n*/\n#include \"inc_ward\" // and\n");
    }

    #[test]
    fn renaming_an_area_moves_its_files_and_the_module_follows() {
        let mut m = module();
        rename(&mut m, key("keep", ResType::GIT), rr("castle_keep"), false).unwrap();
        for t in [ResType::ARE, ResType::GIT, ResType::GIC] {
            assert!(m.contains(&key("castle_keep", t)) && !m.contains(&key("keep", t)));
        }
        assert_eq!(m.areas().unwrap(), [rr("castle_keep")]);
        let info = m.info().unwrap();
        assert_eq!(info.root.read(&ifo::MOD_ENTRY_AREA), rr("castle_keep"));
        let are = m.gff(&key("castle_keep", ResType::ARE)).unwrap().unwrap();
        assert_eq!(are.root.get("ResRef").and_then(Value::as_resref), Some(rr("castle_keep")));
    }

    #[test]
    fn renaming_a_blueprint_updates_instances_and_its_own_name() {
        let mut m = module();
        let r = rename(&mut m, key("guard", ResType::UTC), rr("gate_guard"), false).unwrap();
        assert_eq!(r.references, 1);
        let utc = m.gff(&key("gate_guard", ResType::UTC)).unwrap().unwrap();
        assert_eq!(
            utc.root.get("TemplateResRef").and_then(Value::as_resref),
            Some(rr("gate_guard"))
        );
        let g = m.gff(&key("keep", ResType::GIT)).unwrap().unwrap();
        assert_eq!(
            g.root.items(&git::CREATURE_LIST)[0].read(&git::creature_list::TEMPLATE_RES_REF),
            rr("gate_guard")
        );
        // Taken names and types without references are refused.
        assert_eq!(
            rename(&mut m, key("gate_guard", ResType::UTC), rr("gate_guard"), false),
            Err(RenameError::SameName)
        );
        m.set_gff(key("other", ResType::UTC), &Gff::new(*b"UTC ")).unwrap();
        assert!(matches!(
            rename(&mut m, key("other", ResType::UTC), rr("gate_guard"), false),
            Err(RenameError::Exists(_))
        ));
        assert!(matches!(
            rename(&mut m, key("module", ResType::IFO), rr("x"), false),
            Err(RenameError::NotRenamable(_))
        ));
    }
}
