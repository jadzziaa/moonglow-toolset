//! Game data as the toolset sees it: the resource manager plus talk tables,
//! with 2DA tables parsed once and cached, strings resolved through
//! `dialog.tlk` or the module's custom TLK, and the generic "choices from a
//! 2DA" lists that fill the editors' dropdowns.
//!
//! Accessors for individual tables (appearance, baseitems, item property cost
//! tables, ...) live next to the editors that use them and build on
//! [`GameData::table`] and [`GameData::choices`].

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock, RwLock};

static NEXT_GAME_DATA_ID: AtomicU64 = AtomicU64::new(1);

use mg_2da::TwoDa;
use mg_core::{Codepage, Gender, Language, LocString, ResRef, ResType, StrRef};
use mg_resman::{GameInstall, ResError, ResKey, ResMan};
use mg_tlk::Tlk;
use thiserror::Error;

pub mod appearance;
pub mod bodies;
pub mod challenge;
pub mod combat;
pub mod creatures;
pub mod grass;
pub mod item_wizard;
pub mod items;
pub mod levelup;
pub mod lights;
pub mod models;
pub mod names;
pub mod objects;
pub mod placeables;
pub mod placement;
pub mod rows;
pub mod spell_warnings;
pub mod tint;

/// Where the game reads the texture it draws of a name, and its type: a
/// DDS before a TGA in each class of layers ([`ResMan::texture_layer`]),
/// or, for a texture whose TXI has the rippling procedure and is not shiny
/// water ([`mg_image::txi::Txi::reads_tga_first`]), its TGA wherever it is
/// ([`ResMan::texture_layer_tga_first`]). Seen in the client:
/// `procedure_dds_beside_tga` (builder report BR87).
pub fn drawn_texture_layer(rm: &mg_resman::ResMan, resref: ResRef) -> Option<(ResType, usize)> {
    let txi = rm.get(&ResKey::new(resref, ResType::TXI)).ok();
    if txi.is_some_and(|d| mg_image::txi::Txi::parse(&d).reads_tga_first()) {
        rm.texture_layer_tga_first(resref)
    } else {
        rm.texture_layer(resref)
    }
}
pub use challenge::Challenge;
pub use combat::Combat;
pub use creatures::{ClassSpells, CreatureSheet, CreatureStats};
pub use items::{ItemProperty, ItemValue};
pub use objects::ObjectKind;
pub use spell_warnings::{SpellSlots, SpellWarning};

// Numbers a file gives (a GFF field of any integer type, a 2DA's cell),
// brought into what holds them here without `as`: one that does not fit
// is the nearest that does, never the number its low bits spell, which is
// another row's.

/// A row of a table (or a count): 0 for a negative number, the largest
/// for one past a `u32`.
pub(crate) fn row(v: i64) -> u32 {
    u32::try_from(v.max(0)).unwrap_or(u32::MAX)
}

/// A WORD's worth: the largest (a row no table has) for a number outside
/// it.
pub(crate) fn word(v: i64) -> u16 {
    u16::try_from(v).unwrap_or(u16::MAX)
}

/// A BYTE's worth: the largest for a number outside it.
pub(crate) fn byte(v: i64) -> u8 {
    u8::try_from(v).unwrap_or(u8::MAX)
}

/// A number held to `lo..=hi`, a field's range.
pub(crate) fn held(v: i64, lo: i32, hi: i32) -> i32 {
    v.clamp(i64::from(lo), i64::from(hi)) as i32
}

#[derive(Debug, Error)]
pub enum RulesError {
    #[error(transparent)]
    Res(#[from] ResError),
    #[error("{name}.2da: {message}")]
    TwoDa { name: String, message: String },
    #[error("{path}: {message}")]
    Tlk { path: String, message: String },
    #[error("{0:?} is not a valid resource name")]
    BadName(String),
}

/// One entry of a dropdown built from a 2DA: the row and the text shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub row: usize,
    pub text: String,
}

/// Choices in the order of their names, whatever their case and accents
/// (`Árboles` beside `arboles`: [`mg_core::text::sort_key`]; rows of one
/// name in the table's order): long lists are found by name, not by where
/// the table has them.
pub fn by_name(mut choices: Vec<Choice>) -> Vec<Choice> {
    choices.sort_by_cached_key(name_key);
    choices
}

/// Where each of `choices` comes in [`by_name`]'s order: the indexes of
/// `choices`, sorted (a list kept as it is, shown sorted).
pub fn name_order(choices: &[Choice]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..choices.len()).collect();
    order.sort_by_cached_key(|&i| name_key(&choices[i]));
    order
}

fn name_key(c: &Choice) -> ((String, String), usize) {
    (mg_core::text::sort_key(&c.text), c.row)
}

/// [`by_name`] for choices named by a path of groups (`Oficios / Herrero`,
/// parts joined by `separator`): by the first group, then within it, so
/// that a group's own come together under it.
pub fn by_path(mut choices: Vec<Choice>, separator: &str) -> Vec<Choice> {
    choices.sort_by_cached_key(|c| {
        let parts: Vec<_> = c.text.split(separator).map(mg_core::text::sort_key).collect();
        (parts, c.row)
    });
    choices
}

/// What a list of choices shows for `row`: its text, else the number in
/// parentheses (a row the list does not have: deleted from the table, or
/// a value no row stands for).
pub fn choice_text(choices: &[Choice], row: i64) -> String {
    choices
        .iter()
        .find(|c| c.row as i64 == row)
        .map_or_else(|| format!("({row})"), |c| c.text.clone())
}

/// Lists of at most this many choices keep the table's order, which means
/// something there (speeds from slow to fast, difficulties from easy to
/// hard); longer ones are shown by name.
pub const ORDERED_CHOICES: usize = 12;

/// Which columns of a 2DA name its rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChoiceColumns<'a> {
    /// A StrRef column with the display name (e.g. `STRING_REF`, `Name`).
    pub name: Option<&'a str>,
    /// A text column used when the name is missing (e.g. `LABEL`).
    pub label: Option<&'a str>,
}

type ChoiceKey = (ResRef, Option<usize>, Option<usize>);

/// The custom talk-table lines a kept list read as it was made, sorted:
/// what [`GameData::update_custom_tlk`] keeps it by.
pub(crate) type Lines = Box<[u32]>;

/// A kept list and the custom talk-table lines it read.
type Kept<T> = (Arc<Vec<T>>, Lines);

thread_local! {
    /// The custom talk-table lines read so far while a kept list is made
    /// ([`reading_lines`]), none while none is.
    static LINES_READ: std::cell::RefCell<Option<Vec<u32>>> = const { std::cell::RefCell::new(None) };
}

/// Notes custom talk-table lines as read, for the list being made, if one is.
pub(crate) fn note_lines(lines: &[u32]) {
    if lines.is_empty() {
        return;
    }
    LINES_READ.with(|read| {
        if let Some(read) = read.borrow_mut().as_mut() {
            read.extend_from_slice(lines);
        }
    });
}

/// Makes a list to keep, with the custom talk-table lines it read (a
/// line read and not there counts too: added, it names the row). Those
/// are noted for a list being made around it as well (the list by name
/// is made from the one in the table's order).
pub(crate) fn reading_lines<T>(make: impl FnOnce() -> T) -> (T, Lines) {
    let outer = LINES_READ.with(|read| read.borrow_mut().replace(Vec::new()));
    let made = make();
    let mut lines = LINES_READ
        .with(|read| std::mem::replace(&mut *read.borrow_mut(), outer))
        .unwrap_or_default();
    lines.sort_unstable();
    lines.dedup();
    note_lines(&lines);
    (made, lines.into_boxed_slice())
}

/// The lines of `mine` that differ from `theirs`'s, as far as both go:
/// looked through on several threads where there are many (a world's
/// table of 50,000 lines took 4.8 ms on one, its lines' texts each read
/// from memory).
fn differing(mine: &[mg_tlk::TlkEntry], theirs: &[mg_tlk::TlkEntry]) -> Vec<u32> {
    const ALONE: usize = 4_096;
    let len = mine.len().min(theirs.len());
    let of = |from: usize, to: usize| -> Vec<u32> {
        (from..to).filter(|&l| mine[l] != theirs[l]).map(|l| l as u32).collect()
    };
    if len < 2 * ALONE {
        return of(0, len);
    }
    // (Asked only then: it reads the system's files.)
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8);
    if threads < 2 {
        return of(0, len);
    }
    let step = len.div_ceil(threads);
    std::thread::scope(|scope| {
        // (Every part is started before the first is waited for: they run
        // side by side.)
        #[allow(clippy::needless_collect)]
        let parts: Vec<_> = (0..len)
            .step_by(step)
            .map(|from| scope.spawn(move || of(from, (from + step).min(len))))
            .collect();
        parts.into_iter().flat_map(|p| p.join().expect("a comparison panicked")).collect()
    })
}

/// The layer a recording ([`GameData::record`]) names for the talk tables,
/// `dialog.tlk` and the module's (`custom.tlk`, whatever its file's name),
/// which no layer of the resources holds.
pub const TALK_TABLES: &str = "talk tables";

/// A number of all a talk table holds, the same in every build and on
/// every machine: a recording's of it, which a caller may keep on disk.
/// Every number goes in little endian and every text after its length, so
/// no two tables' bytes run together alike.
fn talk_hash(tlk: &Tlk) -> u64 {
    let mut h = mg_core::fnv::Fnv1a::new();
    h.write(&tlk.language.0.to_le_bytes());
    h.write(&(tlk.entries.len() as u64).to_le_bytes());
    for e in &tlk.entries {
        // (Every field named: one added is not left out unseen.)
        let mg_tlk::TlkEntry { flags, text, sound, volume_variance, pitch_variance, sound_length } =
            e;
        h.write(&flags.to_le_bytes());
        for bytes in [text, sound] {
            h.write(&(bytes.len() as u64).to_le_bytes());
            h.write(bytes);
        }
        h.write(&volume_variance.to_le_bytes());
        h.write(&pitch_variance.to_le_bytes());
        h.write(&sound_length.to_bits().to_le_bytes());
    }
    h.finish()
}

/// The custom talk-table lines that changed: those listed, and every one
/// from `from` on (where the table grew or shrank).
struct Changed {
    lines: Vec<u32>,
    from: u32,
}

impl Changed {
    fn names_any(&self, lines: &[u32]) -> bool {
        lines.last().is_some_and(|&last| last >= self.from)
            || lines.iter().any(|l| self.lines.binary_search(l).is_ok())
    }
}

/// An appearance list's kind of object, its length and a hash of its rows
/// (each row's number and name: `appearance::rows_hash`).
type MarkedKey = (ObjectKind, usize, u64);

/// What looking up a 2DA found, kept until [`GameData::invalidate`]. (A
/// read that failed on I/O is not kept: it may succeed next time.)
#[derive(Debug, Clone)]
enum Looked {
    Table(Arc<TwoDa>),
    Missing(ResKey),
    Unreadable(String),
}

/// The resource manager, talk tables and caches for one game install (and,
/// once opened, one module).
#[derive(Debug)]
pub struct GameData {
    pub resman: ResMan,
    pub language: Language,
    /// The talk tables, read through [`talk_table`](Self::talk_table)
    /// alone (a recording notes them there), each with its
    /// [`talk_hash`] once a recording asked for it.
    tlk: Arc<Tlk>,
    tlk_hash: OnceLock<u64>,
    custom_tlk: Option<Tlk>,
    custom_tlk_hash: OnceLock<u64>,
    /// Tables looked up so far, found or not: a missing table is asked for
    /// again and again (per candidate feat in a level-up).
    tables: RwLock<HashMap<ResRef, Looked>>,
    /// The choice lists made so far ([`choice_list`](Self::choice_list)),
    /// by table and the two columns' places in it.
    choices: RwLock<HashMap<ChoiceKey, Kept<Choice>>>,
    /// Appearance lists with their rows of no model marked
    /// ([`appearance_choices`](Self::appearance_choices)), by the kind of
    /// object and the list they were made from.
    marked: RwLock<HashMap<MarkedKey, Arc<Vec<Choice>>>>,
    /// Objects' appearances judged so far
    /// ([`appearance_problems`](Self::appearance_problems)), by the kind
    /// of object and the fields that bear on it.
    judged: RwLock<appearance::JudgedCache>,
    /// The item property lists made so far (`items.rs`): a table's named
    /// rows, by the table and by which of them and in what order; and the
    /// property types of each itemprops.2da column.
    named: RwLock<HashMap<String, Vec<items::NamedList>>>,
    property_types: RwLock<HashMap<i32, Kept<items::PropertyType>>>,
    /// The codepage of the game's text, once worked out (see
    /// [`codepage`](Self::codepage)).
    codepage: RwLock<Option<Codepage>>,
    id: u64,
    revision: AtomicU64,
}

/// The codepage of an `encoding.2da`: its `Codepoint` column is the
/// Unicode character of each byte, row by row, in hexadecimal (`0x11f`;
/// the game reads `305` as hexadecimal too, and of a number past the
/// Basic Multilingual Plane its low 16 bits). A row that is missing, blank
/// or no number keeps the character of `own` (Windows-1252 where `own` has
/// characters of more than one byte). `None` for a table that is not one,
/// or that changes nothing. (Settled in the game:
/// `mg-corpus-tests/tests/engine_encoding.rs`.)
pub fn encoding_table(table: &TwoDa, own: Codepage) -> Option<Codepage> {
    let column = table.column("Codepoint")?;
    let base = own.chars().or_else(|| Codepage::WINDOWS_1252.chars())?;
    let mut chars = base;
    for (row, c) in chars.iter_mut().enumerate() {
        let Some(cell) = table.cell(row, column) else { continue };
        let cell = cell.trim();
        let hex = cell.strip_prefix("0x").or_else(|| cell.strip_prefix("0X")).unwrap_or(cell);
        let number = u64::from_str_radix(hex, 16).ok().map(|n| (n & 0xFFFF) as u32);
        if let Some(read) = number.and_then(char::from_u32) {
            *c = read;
        }
    }
    (chars != base).then(|| Codepage::table(chars))
}

fn encoding_source(resman: &ResMan) -> (ResKey, Option<usize>) {
    let key = ResKey::new(ResRef::from_str("encoding").expect("a resref"), ResType::TWODA);
    let layer = (resman.copies(&key).into_iter())
        .find(|&i| resman.layers()[i].priority != mg_resman::priority::MODULE);
    (key, layer)
}

/// The codepage of the game's text with these resources: `own`, or the
/// table of an `encoding.2da` among them. (From a hak or below, not the
/// module file's own: the game does not read that one.)
pub fn encoding_of(resman: &ResMan, own: Codepage) -> Codepage {
    let (key, layer) = encoding_source(resman);
    layer
        .and_then(|i| resman.get_in(i, &key).ok())
        // (Read as the language's own text: it is plain numbers.)
        .and_then(|bytes| TwoDa::parse(&bytes, own).ok())
        .and_then(|table| encoding_table(&table, own))
        .unwrap_or(own)
}

/// The codepage of a module's text other than a localized string's (tags,
/// comments, scripts, a conversation's lines as written): the table of an
/// `encoding.2da` among `resman`'s layers, its missing rows the letters
/// of the game's `language`; Windows-1252 without one. What every reader
/// of a module's text goes by ([`GameData::codepage_of`] English is the
/// same): `mg`, the toolset and plugins. (A Polish game keeps its own
/// letters where a table has no row: `engine_encoding.rs`.)
pub fn text_codepage(resman: &ResMan, language: Language) -> Codepage {
    encoding_of(resman, language.codepage()).for_language(Language::ENGLISH)
}

/// A localized string's text as lists show it, with the game's data where
/// there is a game ([`GameData::shown_in`]: its talk table) and without
/// it where there is none ([`LocString::shown_in`], in `codepage`, the
/// game's or the module's own table). Every list of names reads them so:
/// `mg`, the module tree, the area lists.
pub fn shown(
    game: Option<&GameData>,
    s: &LocString,
    language: Language,
    codepage: Codepage,
) -> String {
    match game {
        Some(g) => g.shown_in(s, language),
        None => s.shown_in(language, codepage),
    }
}

/// The column of a name written out in a table, used where a row's
/// talk-table string is blank: ambientmusic.2da has it for music a hak
/// adds.
pub const DISPLAY_NAME: &str = "DisplayName";

impl GameData {
    /// Opens the base stack of an install and its `dialog.tlk`.
    pub fn open(install: &GameInstall) -> Result<GameData, RulesError> {
        let resman = ResMan::for_game(install)?;
        let tlk = Self::open_tlk(install)?;
        Ok(GameData::new(resman, tlk))
    }

    /// Reads an install's `dialog.tlk`.
    pub fn open_tlk(install: &GameInstall) -> Result<Tlk, RulesError> {
        let path = install.talk_table();
        let bytes = std::fs::read(&path).map_err(|e| RulesError::Tlk {
            path: path.display().to_string(),
            message: e.to_string(),
        })?;
        Tlk::read(&bytes).map_err(|e| RulesError::Tlk {
            path: path.display().to_string(),
            message: e.to_string(),
        })
    }

    /// Wraps an existing resource stack and talk table.
    pub fn new(resman: ResMan, tlk: Tlk) -> GameData {
        Self::with_shared_tlk(resman, Arc::new(tlk))
    }

    /// Wraps an existing resource stack and a shared read-only `dialog.tlk`.
    pub fn with_shared_tlk(resman: ResMan, tlk: Arc<Tlk>) -> GameData {
        GameData {
            resman,
            language: tlk.language,
            tlk,
            tlk_hash: OnceLock::new(),
            custom_tlk: None,
            custom_tlk_hash: OnceLock::new(),
            tables: RwLock::new(HashMap::new()),
            choices: RwLock::new(HashMap::new()),
            marked: RwLock::new(HashMap::new()),
            judged: RwLock::default(),
            named: RwLock::new(HashMap::new()),
            property_types: RwLock::new(HashMap::new()),
            codepage: RwLock::new(None),
            id: NEXT_GAME_DATA_ID.fetch_add(1, Ordering::Relaxed),
            revision: AtomicU64::new(0),
        }
    }

    /// Starts a recording of what is read from the game's resources
    /// ([`ResMan::record`]): what a picture or a list was made from, for
    /// a cache keyed by it. A table kept from before notes its read
    /// again, and the lists made from tables (choices, appearances,
    /// properties) are made again while it is under way. The codepage
    /// notes its source even when cached. A talk table read is noted whole,
    /// by a number of all it holds, in the layer [`TALK_TABLES`]:
    /// `dialog.tlk`, and the module's as `custom.tlk` (a miss where the
    /// module has none). A choice by language notes just the language
    /// number as `language.txt` in that same layer.
    ///
    /// This covers reads through the game data and its resource manager.
    /// A caller must account for its other inputs, including arguments,
    /// its own module, files sought on disk outside the resource manager
    /// and results it kept without reading their sources here.
    pub fn record(&self) -> mg_resman::Recording<'_> {
        self.resman.record()
    }

    /// Unique instance identity and mutation counter for external cache invalidation.
    pub fn generation(&self) -> (u64, u64) {
        (self.id, self.revision.load(Ordering::Relaxed))
    }

    /// Sets (or clears) the module's custom talk table.
    pub fn set_custom_tlk(&mut self, tlk: Option<Tlk>) {
        self.custom_tlk = tlk;
        self.custom_tlk_hash = OnceLock::new();
        // (The lists name rows by its strings.)
        self.choices.get_mut().expect("choice cache poisoned").clear();
        self.marked.get_mut().expect("marked cache poisoned").clear();
        self.named.get_mut().expect("named cache poisoned").clear();
        self.property_types.get_mut().expect("property type cache poisoned").clear();
        self.revision.fetch_add(1, Ordering::Relaxed);
    }

    /// Brings the module's custom talk table up to `tlk`, the table as
    /// its editor holds it now, a few lines of it changed: only the lines
    /// that differ are copied (and those past its end added, those past
    /// `tlk`'s taken off), where setting it anew copied every line's text
    /// and sound for each text typed, 50,000 of them to change one. What
    /// is made from its strings is forgotten where it read a line that
    /// differed (one typed text made the Creature editor's pages name
    /// every list again, 11 ms), as [`set_custom_tlk`](Self::set_custom_tlk)
    /// forgets all of it. With no custom
    /// table yet, or one of another language, `tlk` is copied whole.
    /// Whether anything changed.
    pub fn update_custom_tlk(&mut self, tlk: &Tlk) -> bool {
        let Some(own) = self.custom_tlk.as_mut().filter(|own| own.language == tlk.language) else {
            self.set_custom_tlk(Some(tlk.clone()));
            return true;
        };
        let (old, new) = (own.entries.len(), tlk.entries.len());
        let from = if old == new { u32::MAX } else { old.min(new) as u32 };
        own.entries.truncate(new);
        let lines = differing(&own.entries, &tlk.entries);
        for &line in &lines {
            own.entries[line as usize].clone_from(&tlk.entries[line as usize]);
        }
        own.entries.extend_from_slice(&tlk.entries[old.min(new)..]);
        let changed = Changed { lines, from };
        if changed.lines.is_empty() && old == new {
            return false;
        }
        self.custom_tlk_hash = OnceLock::new();
        // (The lists name rows by its strings: those that read a line that
        // changed are made again. A list marked by appearance is kept by
        // its texts, so a list made again is another's.)
        let kept = |lines: &Lines| !changed.names_any(lines);
        self.choices.get_mut().expect("choice cache poisoned").retain(|_, (_, l)| kept(l));
        self.property_types
            .get_mut()
            .expect("property type cache poisoned")
            .retain(|_, (_, l)| kept(l));
        for lists in self.named.get_mut().expect("named cache poisoned").values_mut() {
            lists.retain(|(_, _, l)| kept(l));
        }
        self.revision.fetch_add(1, Ordering::Relaxed);
        true
    }

    /// The module's custom talk table, if it has one.
    pub fn custom_tlk(&self) -> Option<&Tlk> {
        self.talk_table(true)
    }

    /// The module's talk table (`custom`) or `dialog.tlk`, noted in the
    /// recordings under way ([`record`](Self::record)).
    fn talk_table(&self, custom: bool) -> Option<&Tlk> {
        let (name, tlk, hash) = if custom {
            ("custom", self.custom_tlk.as_ref(), &self.custom_tlk_hash)
        } else {
            ("dialog", Some(&*self.tlk), &self.tlk_hash)
        };
        // (The whole table is gone through once, and only for a recording.)
        if self.resman.recording() {
            let key = ResKey::new(ResRef::from_str(name).expect("a resref"), ResType::TLK);
            let hash = tlk.map(|t| *hash.get_or_init(|| talk_hash(t)));
            self.resman.note_memory(&key, TALK_TABLES, hash);
        }
        tlk
    }

    /// Puts another `dialog.tlk` in place of the one read (a plugin's
    /// test brings its own), the language its own.
    pub fn set_tlk(&mut self, tlk: Tlk) {
        self.language = tlk.language;
        self.tlk = Arc::new(tlk);
        self.tlk_hash = OnceLock::new();
        self.invalidate();
    }

    /// `dialog.tlk`.
    pub fn tlk(&self) -> &Tlk {
        self.talk_table(false).expect("dialog.tlk is always there")
    }

    /// Forgets cached tables (call after the resource stack changes, e.g.
    /// when a module's haks change).
    pub fn invalidate(&self) {
        self.tables.write().expect("table cache poisoned").clear();
        self.choices.write().expect("choice cache poisoned").clear();
        self.marked.write().expect("marked cache poisoned").clear();
        self.judged.write().expect("judged cache poisoned").clear();
        self.named.write().expect("named cache poisoned").clear();
        self.property_types.write().expect("property type cache poisoned").clear();
        *self.codepage.write().expect("codepage poisoned") = None;
        self.revision.fetch_add(1, Ordering::Relaxed);
    }

    /// The language of the game. Use this in a recorded lookup, even
    /// when the text comes from a field rather than a talk table.
    pub fn language(&self) -> Language {
        if self.resman.recording() {
            let key = ResKey::parse("language", ResType::TXT).expect("a resref");
            self.resman.note_memory(&key, TALK_TABLES, Some(u64::from(self.language.0)));
        }
        self.language
    }

    /// The codepage of the game's text: the language's, or the table of a
    /// module's `encoding.2da` (EE 1.87: the character each of the 256
    /// bytes stands for, shipped with fonts to match, for a language the
    /// game has no codepage for). It is read from the module's haks (or
    /// what lies below them), as the game reads it. Worked out once, and
    /// again after
    /// [`invalidate`](Self::invalidate).
    pub fn codepage(&self) -> Codepage {
        if let Some(c) = *self.codepage.read().expect("codepage poisoned") {
            if self.resman.recording() {
                self.language();
                // A choice list can ask for the codepage on every row.
                // Record the lookup without parsing the same file again.
                let (key, layer) = encoding_source(&self.resman);
                if let Some(i) = layer {
                    self.resman.note_read_in(i, &key);
                }
            }
            return c;
        }
        let codepage = encoding_of(&self.resman, self.language().codepage());
        *self.codepage.write().expect("codepage poisoned") = Some(codepage);
        codepage
    }

    /// The codepage of a language's text in this game (see
    /// [`Codepage::for_language`]).
    pub fn codepage_of(&self, language: Language) -> Codepage {
        self.codepage().for_language(language)
    }

    /// The codepage of the module's text other than a localized string's
    /// ([`text_codepage`]).
    pub fn text_codepage(&self) -> Codepage {
        self.codepage_of(Language::ENGLISH)
    }

    /// A 2DA by name (without extension), parsed once and cached (and a
    /// table missing or unreadable is looked for once, until
    /// [`invalidate`](Self::invalidate)).
    pub fn table(&self, name: &str) -> Result<Arc<TwoDa>, RulesError> {
        let resref = ResRef::from_str(name).map_err(|_| RulesError::BadName(name.into()))?;
        let looked = |l: &Looked| match l {
            Looked::Table(t) => Ok(t.clone()),
            Looked::Missing(key) => Err(RulesError::Res(ResError::NotFound(*key))),
            Looked::Unreadable(message) => {
                Err(RulesError::TwoDa { name: name.into(), message: message.clone() })
            }
        };
        let key = ResKey::new(resref, ResType::TWODA);
        if let Some(l) = self.tables.read().expect("table cache poisoned").get(&resref) {
            if self.resman.recording() {
                // (And the encoding table it was read by.)
                self.resman.note_read(&key);
                if !matches!(l, Looked::Missing(_)) {
                    self.codepage();
                }
            }
            return looked(l);
        }
        let found = match self.resman.get(&key) {
            Ok(bytes) => match TwoDa::parse(&bytes, self.codepage()) {
                Ok(table) => Looked::Table(Arc::new(table)),
                Err(e) => Looked::Unreadable(e.to_string()),
            },
            Err(ResError::NotFound(key)) => Looked::Missing(key),
            Err(e) => return Err(e.into()),
        };
        let result = looked(&found);
        self.tables.write().expect("table cache poisoned").insert(resref, found);
        result
    }

    /// The text of a talk-table reference: from the custom TLK if the StrRef
    /// has the custom flag, else from `dialog.tlk`. `None` for
    /// [`StrRef::NONE`], rows past the end and rows without text.
    pub fn string(&self, strref: StrRef) -> Option<String> {
        if strref.is_none() {
            return None;
        }
        if strref.is_custom() {
            note_lines(&[strref.index()]);
        }
        let tlk = self.talk_table(strref.is_custom())?;
        tlk.text_in(strref, self.codepage())
    }

    /// The text a localized string shows in the toolset's language: the
    /// embedded variant if there is one with text, else the talk-table
    /// string, else its text in another language (English first), as
    /// Aurora shows a name written in English alone.
    pub fn locstring(&self, s: &LocString) -> Option<String> {
        let game = self.codepage();
        let own = s.text_in(self.language, Gender::Male, game);
        let has_own = own.is_some();
        own.map(|t| t.into_owned())
            .filter(|t| !t.is_empty())
            .or_else(|| self.string(s.strref).filter(|t| !t.is_empty()))
            // (Then as without the game: another language's, or a variant
            // that is there and empty, which is still its text.)
            .or_else(|| Some(s.shown_in(self.language, game)).filter(|t| !t.is_empty() || has_own))
    }

    /// A localized string's text in `language` (the toolset's: the one
    /// edited) where it has its own there, else as the game shows it
    /// ([`locstring`](Self::locstring)), else in another language: what a
    /// list, a tree or a title shows (empty where it has none).
    pub fn shown_in(&self, s: &LocString, language: Language) -> String {
        let game = self.codepage();
        let own = s.text_in(language, Gender::Male, game).filter(|t| !t.is_empty());
        own.map(|t| t.into_owned())
            .or_else(|| self.locstring(s).filter(|t| !t.is_empty()))
            .unwrap_or_else(|| s.shown_in(language, game))
    }

    /// [`locstring`](Self::locstring)'s text as the bytes it has in the
    /// files (the string's own, or the talk table's): what goes on to
    /// another file is not decoded and encoded again, so a name's color
    /// token keeps every byte, and text kept in another codepage than its
    /// language's stays as it is.
    pub fn locstring_bytes(&self, s: &LocString) -> Option<Vec<u8>> {
        let language = self.language();
        let own = || s.get(language, Gender::Male);
        let table = || {
            if s.strref.is_none() {
                return None;
            }
            let tlk = self.talk_table(s.strref.is_custom())?;
            tlk.get(s.strref).map(|e| e.text.as_slice())
        };
        // (As `elsewhere`: English first, else the language first by number.)
        let elsewhere = || s.elsewhere_bytes(language).map(|(_, b)| b);
        own()
            .filter(|b| !b.is_empty())
            .or_else(|| table().filter(|b| !b.is_empty()))
            .or_else(elsewhere)
            .or_else(own)
            .map(<[u8]>::to_vec)
    }

    /// The rows of a 2DA as dropdown choices: each row's name (a StrRef
    /// column resolved through the talk tables), else its label; rows with
    /// neither are skipped, as the toolset skips blank rows.
    pub fn choices(&self, table: &str, cols: ChoiceColumns<'_>) -> Result<Vec<Choice>, RulesError> {
        self.choice_list(table, cols).map(|c| c.to_vec())
    }

    /// [`choices`](Self::choices) without a copy: the list is made once for
    /// a table and its columns (editors ask for theirs every frame), and
    /// again after the tables are forgotten or the module's talk table is
    /// another.
    pub fn choice_list(
        &self,
        table: &str,
        cols: ChoiceColumns<'_>,
    ) -> Result<Arc<Vec<Choice>>, RulesError> {
        let t = self.table(table)?;
        let name_col = cols.name.and_then(|c| t.column(c));
        let label_col = cols.label.and_then(|c| t.column(c));
        let resref = ResRef::from_str(table).map_err(|_| RulesError::BadName(table.into()))?;
        let key = (resref, name_col, label_col);
        // (Made again while a recording is under way: it notes the talk
        // tables its rows are named by.)
        if !self.resman.recording()
            && let Some((made, lines)) =
                self.choices.read().expect("choice cache poisoned").get(&key)
        {
            note_lines(lines);
            return Ok(made.clone());
        }
        // A name written out in the table, for a row without a talk-table
        // string (ambientmusic.2da's `DisplayName`, for custom music).
        let display_col = t.column(DISPLAY_NAME);
        let (out, lines) = reading_lines(|| {
            (0..t.len())
                .filter_map(|row| {
                    let text = self.named_row(&t, row, name_col, display_col, label_col)?;
                    Some(Choice { row, text })
                })
                .collect::<Vec<Choice>>()
        });
        // (Made again under a recording, with the list kept.)
        let mut kept = self.choices.write().expect("choice cache poisoned");
        Ok(kept.entry(key).or_insert_with(|| (Arc::new(out), lines)).0.clone())
    }
}

/// The game's data with only `tables` (each a name and what follows a
/// 2DA's header), for the tests of what is worked out of them.
#[cfg(test)]
pub(crate) fn test_game(tables: &[(&str, &str)]) -> GameData {
    let mut mem = mg_resman::MemContainer::new();
    for (name, body) in tables {
        let text = format!("2DA V2.0\n\n{body}");
        mem.insert(ResKey::parse(name, ResType::TWODA).unwrap(), text.as_bytes());
    }
    let mut rm = ResMan::new();
    rm.add(mg_resman::priority::KEY, "mem", mg_resman::LayerClass::Key, mem);
    GameData::new(rm, Tlk::new(Language::ENGLISH))
}

#[cfg(test)]
mod tests {
    use mg_resman::{LayerClass, MemContainer, priority};
    use mg_tlk::TlkEntry;

    use super::*;

    /// The texture the game draws of a name: a rippling one's TGA wherever
    /// it is (under the override's DDS here), shiny water's and any
    /// other's DDS first in each class (`procedure_dds_beside_tga`).
    #[test]
    fn the_drawn_texture_of_a_rippling_name_is_its_tga() {
        use mg_resman::{LayerClass, MemContainer, priority};
        let key = |n: &str, t| ResKey::new(ResRef::from_str(n).unwrap(), t);
        let mut game = MemContainer::new();
        let mut over = MemContainer::new();
        for name in ["lava", "pool", "plain"] {
            game.insert(key(name, ResType::TGA), b"tga".to_vec());
            over.insert(key(name, ResType::DDS), b"dds".to_vec());
        }
        game.insert(key("lava", ResType::TXI), b"proceduretype arturo\n".to_vec());
        game.insert(
            key("pool", ResType::TXI),
            b"proceduretype arturo\nbumpmaptexture shinywater\n".to_vec(),
        );
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "key:nwn_base", LayerClass::Key, game);
        rm.add(priority::OVERRIDE, "override", LayerClass::Directory, over);
        let drawn = |n: &str| {
            let (t, i) = drawn_texture_layer(&rm, ResRef::from_str(n).unwrap()).unwrap();
            (t, rm.layers()[i].label.clone())
        };
        assert_eq!(drawn("lava"), (ResType::TGA, "key:nwn_base".into()));
        assert_eq!(drawn("pool"), (ResType::DDS, "override".into()));
        assert_eq!(drawn("plain"), (ResType::DDS, "override".into()));
        assert!(drawn_texture_layer(&rm, ResRef::from_str("none").unwrap()).is_none());
    }

    fn data() -> GameData {
        let mut mem = MemContainer::new();
        mem.insert(
            ResKey::parse("things", ResType::TWODA).unwrap(),
            &b"2DA V2.0\n\n  LABEL NAME\n0 Sword 1\n1 **** ****\n2 Axe 99\n3 Custom 16777216\n"[..],
        );
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "mem", LayerClass::Key, mem);
        let mut tlk = Tlk::new(Language::ENGLISH);
        tlk.entries.push(TlkEntry::text("Bad Strref"));
        tlk.entries.push(TlkEntry::text("Longsword"));
        let mut gd = GameData::new(rm, tlk);
        let mut custom = Tlk::new(Language::ENGLISH);
        custom.entries.push(TlkEntry::text("From the module"));
        gd.set_custom_tlk(Some(custom));
        gd
    }

    /// The game data of a talk table in `language` with one line of the
    /// bytes "Da\xf0\xb3", and an `encoding.2da` (byte 0xF0 is "ğ") in a
    /// hak, in the module file, or nowhere.
    fn encoded(language: Language, hak: bool, module: bool) -> GameData {
        // (Row 240 by its place, as the game reads it: 240 rows before.)
        let mut text = String::from("2DA V2.0\n\n  Codepoint\n");
        for row in 0..240 {
            text.push_str(&format!("{row} ****\n"));
        }
        text.push_str("240 0x11f\n");
        let key = ResKey::parse("encoding", ResType::TWODA).unwrap();
        let mut rm = ResMan::new();
        for (on, priority, label) in
            [(hak, priority::HAK_USER, "hak:x"), (module, priority::MODULE, "module")]
        {
            let mut mem = MemContainer::new();
            if on {
                mem.insert(key, text.as_bytes());
            }
            rm.add(priority, label, LayerClass::Erf, mem);
        }
        let mut tlk = Tlk::new(language);
        tlk.entries.push(TlkEntry::text(b"Da\xf0\xb3".to_vec()));
        GameData::new(rm, tlk)
    }

    #[test]
    fn a_hak_s_encoding_table_is_the_game_s_codepage() {
        let name = |text: &[u8]| LocString::from_text(Language::ENGLISH, Gender::Male, text);
        // Without one: the language's own, English and Polish.
        let gd = encoded(Language::ENGLISH, false, false);
        assert_eq!(gd.codepage(), Codepage::WINDOWS_1252);
        assert_eq!(gd.string(StrRef(0)).as_deref(), Some("Dað³"));
        assert_eq!(gd.locstring(&name(b"Da\xf0")).as_deref(), Some("Dað"));
        let gd = encoded(Language::POLISH, false, false);
        assert_eq!(gd.codepage(), Codepage::WINDOWS_1250);
        assert_eq!(gd.string(StrRef(0)).as_deref(), Some("Dađł"));
        // (A name in English is Windows-1252 in a Polish game too.)
        assert_eq!(gd.locstring(&name(b"Da\xf0")).as_deref(), Some("Dað"));
        // In the module file alone it is not read: the game doesn't.
        let gd = encoded(Language::ENGLISH, false, true);
        assert_eq!(gd.codepage(), Codepage::WINDOWS_1252);

        // In a hak: its letter, in the talk table and in a name; the other
        // bytes keep the letters of the game's language.
        let gd = encoded(Language::ENGLISH, true, true);
        assert!(gd.codepage().is_table());
        assert_eq!(gd.string(StrRef(0)).as_deref(), Some("Dağ³"));
        assert_eq!(gd.locstring(&name(b"Da\xf0")).as_deref(), Some("Dağ"));
        assert_eq!(gd.codepage().encode("Dağ").unwrap().as_ref(), b"Da\xf0");
        let gd = encoded(Language::POLISH, true, false);
        assert_eq!(gd.string(StrRef(0)).as_deref(), Some("Dağł"));
        assert_eq!(gd.codepage_of(Language::ENGLISH), gd.codepage());
        // The module's text by the one rule, with or without the game data
        // (as `mg` reads it): in a Polish game the rows the table lacks
        // keep Windows-1250's letters (ł), not Windows-1252's (³).
        for (language, hak) in [(Language::ENGLISH, true), (Language::POLISH, true)]
            .into_iter()
            .chain([(Language::ENGLISH, false), (Language::POLISH, false)])
        {
            let gd = encoded(language, hak, false);
            assert_eq!(text_codepage(&gd.resman, language), gd.text_codepage(), "{language:?}");
        }
        let text = text_codepage(&encoded(Language::POLISH, true, false).resman, Language::POLISH);
        assert_eq!(text.decode(b"Da\xf0\xb3"), "Dağł");
        // Without a table, a Polish game's tags are Windows-1252 too.
        let gd = encoded(Language::POLISH, false, false);
        assert_eq!(text_codepage(&gd.resman, Language::POLISH), Codepage::WINDOWS_1252);
        // A table in `override` counts as one in a hak (as the game reads it).
        let mut rm = ResMan::new();
        let mut mem = MemContainer::new();
        let more = "2DA V2.0\n\n  Codepoint\n".to_string()
            + &(0..240).map(|r| format!("{r} ****\n")).collect::<String>()
            + "240 0x11f\n";
        mem.insert(ResKey::parse("encoding", ResType::TWODA).unwrap(), more.as_bytes());
        rm.add(priority::OVERRIDE, "override", LayerClass::Directory, mem);
        assert_eq!(text_codepage(&rm, Language::ENGLISH).decode(b"\xf0"), "ğ");
        // Looked up anew when the layers change.
        let mut gd = encoded(Language::ENGLISH, true, false);
        assert!(gd.codepage().is_table());
        gd.resman.remove("hak:x");
        gd.invalidate();
        assert_eq!(gd.codepage(), Codepage::WINDOWS_1252);
    }

    /// A recording notes what a table and the codepage were read from,
    /// though both were kept from before it.
    #[test]
    fn kept_tables_and_the_codepage_note_their_reads_in_a_recording() {
        use mg_resman::Read;
        let gd = encoded(Language::ENGLISH, true, false);
        assert!(gd.codepage().is_table());
        assert!(gd.table("nothing").is_err());
        let r = gd.record();
        assert!(gd.codepage().is_table());
        assert!(gd.table("encoding").is_ok());
        assert!(gd.table("nothing").is_err());
        let reads = r.finish();
        let hits = |name: &str| {
            reads.iter().any(|r| {
                matches!(r, Read::Hit { key, layer, .. }
                    if key.to_string() == format!("{name}.2da") && layer == "hak:x")
            })
        };
        assert!(hits("encoding"), "{reads:?}");
        let missed =
            |r: &&Read| matches!(r, Read::Miss { key, .. } if key.to_string() == "nothing.2da");
        assert_eq!(reads.iter().filter(missed).count(), 1, "{reads:?}");
    }

    #[test]
    fn a_kept_table_notes_the_same_sources_even_when_missing() {
        for table in ["encoding", "nothing"] {
            let gd = encoded(Language::ENGLISH, true, false);
            let read = || {
                let r = gd.record();
                assert_eq!(gd.table(table).is_ok(), table == "encoding");
                r.finish()
            };
            let cold = read();
            assert_eq!(cold, read());
            if table == "nothing" {
                assert!(matches!(cold.as_slice(), [mg_resman::Read::Miss { .. }]));
            }
        }
    }

    #[test]
    fn the_language_of_embedded_text_is_a_dependency() {
        let mut text = LocString::from_strref(StrRef::NONE);
        text.set_text(Language::ENGLISH, Gender::Male, "Mine");
        text.set_text(Language::GERMAN, Gender::Male, "Mein");
        let read = |language, expected: &str| {
            let gd = encoded(language, false, false);
            let r = gd.record();
            assert_eq!(gd.locstring_bytes(&text).as_deref(), Some(expected.as_bytes()));
            let bytes = r.finish();
            let r = gd.record();
            assert_eq!(gd.locstring(&text).as_deref(), Some(expected));
            let decoded = r.finish();
            let r = gd.record();
            gd.codepage();
            (bytes, decoded, r.finish())
        };
        let en = read(Language::ENGLISH, "Mine");
        let de = read(Language::GERMAN, "Mein");
        assert_ne!(en.0, de.0);
        assert_ne!(en.1, de.1);
        assert_ne!(en.2, de.2);
    }

    /// What a recording of `read` notes of the talk tables: each one's
    /// name, and its number where it is there.
    fn talk_noted(gd: &GameData, read: impl FnOnce(&GameData)) -> Vec<(String, Option<u64>)> {
        use mg_resman::{Part, Read, Source};
        let r = gd.record();
        read(gd);
        let mut noted: Vec<_> = (r.finish().into_iter())
            .filter_map(|r| match r {
                Read::Hit { key, layer, source, above, part, .. }
                    if key.restype == ResType::TLK =>
                {
                    assert_eq!((layer.as_str(), above, part), (TALK_TABLES, 0, Part::Whole));
                    let Source::Memory { hash } = source else { panic!("{source:?}") };
                    Some((key.to_string(), Some(hash)))
                }
                Read::Miss { key, .. } if key.restype == ResType::TLK => {
                    Some((key.to_string(), None))
                }
                _ => None,
            })
            .collect();
        noted.sort();
        noted
    }

    /// A recording notes the talk table a string was read from, whole,
    /// however it was read; not one that was not read.
    #[test]
    fn a_recording_notes_the_talk_tables_read() {
        let gd = data();
        let dialog = [("dialog.tlk".to_string(), Some(talk_hash(&gd.tlk)))];
        let custom = [("custom.tlk".to_string(), Some(talk_hash(gd.custom_tlk.as_ref().unwrap())))];
        let by = LocString::from_strref;
        assert_eq!(talk_noted(&gd, |gd| drop(gd.string(StrRef(1)))), dialog);
        assert_eq!(talk_noted(&gd, |gd| drop(gd.string(StrRef::custom(0)))), custom);
        assert_eq!(talk_noted(&gd, |gd| assert_eq!(gd.tlk().entries.len(), 2)), dialog);
        assert_eq!(talk_noted(&gd, |gd| assert!(gd.custom_tlk().is_some())), custom);
        for (strref, noted) in [(StrRef(1), &dialog), (StrRef::custom(0), &custom)] {
            assert_eq!(talk_noted(&gd, |gd| assert!(gd.locstring(&by(strref)).is_some())), noted);
            let bytes = |gd: &GameData| assert!(gd.locstring_bytes(&by(strref)).is_some());
            assert_eq!(talk_noted(&gd, bytes), noted);
        }
        // A row past the end: the table was read, and has none.
        assert_eq!(talk_noted(&gd, |gd| assert_eq!(gd.string(StrRef(99)), None)), dialog);
        // No reference, or text of the string's own: no table read.
        let mut own = by(StrRef(1));
        own.set_text(Language::ENGLISH, Gender::Male, "Mine");
        let none = talk_noted(&gd, |gd| {
            assert_eq!(gd.string(StrRef::NONE), None);
            assert_eq!(gd.locstring(&by(StrRef::NONE)), None);
            assert_eq!(gd.locstring_bytes(&by(StrRef::NONE)), None);
            assert_eq!(gd.locstring(&own).as_deref(), Some("Mine"));
            assert_eq!(gd.locstring_bytes(&own).as_deref(), Some(&b"Mine"[..]));
            assert_eq!(gd.shown_in(&own, Language::ENGLISH), "Mine");
        });
        assert!(none.is_empty(), "{none:?}");
    }

    /// Without a recording no table is gone through for its number; with
    /// one, only a table read, and once.
    #[test]
    fn a_talk_table_s_number_is_made_for_a_recording_alone() {
        let gd = data();
        gd.string(StrRef(1));
        gd.string(StrRef::custom(0));
        assert!(gd.tlk().entries.len() + gd.custom_tlk().unwrap().entries.len() > 0);
        assert_eq!((gd.tlk_hash.get(), gd.custom_tlk_hash.get()), (None, None));
        talk_noted(&gd, |gd| drop(gd.string(StrRef(1))));
        assert_eq!(gd.tlk_hash.get(), Some(&talk_hash(&gd.tlk)));
        assert_eq!(gd.custom_tlk_hash.get(), None, "not read");
    }

    /// The module's talk table missing, set, brought up to date (or not
    /// changed) and taken away: what is noted follows it, and the same
    /// table is the same wherever it is.
    #[test]
    fn the_custom_talk_table_noted_follows_its_changes() {
        let mut gd = data();
        let noted = |gd: &GameData| {
            let mut noted = talk_noted(gd, |gd| drop(gd.string(StrRef::custom(0))));
            assert_eq!(noted.len(), 1, "{noted:?}");
            let (name, hash) = noted.remove(0);
            assert_eq!(name, "custom.tlk");
            hash
        };
        let first = gd.custom_tlk().unwrap().clone();
        gd.set_custom_tlk(None);
        assert_eq!(noted(&gd), None);
        gd.set_custom_tlk(Some(first.clone()));
        let set = noted(&gd);
        assert!(set.is_some());
        assert_eq!(noted(&data()), set, "another game data's");
        // Nothing changed: the number kept, the same.
        assert!(!gd.update_custom_tlk(&first));
        assert_eq!(gd.custom_tlk_hash.get().copied(), set);
        assert_eq!(noted(&gd), set);
        // A line changed that is not the one read; a line added; back.
        let mut more = first.clone();
        more.entries.push(TlkEntry::text("Added"));
        assert!(gd.update_custom_tlk(&more));
        let added = noted(&gd);
        more.entries[1] = TlkEntry::text("Typed");
        assert!(gd.update_custom_tlk(&more));
        let typed = noted(&gd);
        assert!(added != set && typed != set && typed != added);
        assert!(gd.update_custom_tlk(&first));
        assert_eq!(noted(&gd), set);
        // Another language's, the same lines; then none.
        assert!(gd.update_custom_tlk(&Tlk { language: Language::GERMAN, ..first }));
        assert_ne!(noted(&gd), set);
        gd.set_custom_tlk(None);
        assert_eq!(noted(&gd), None);
        // `dialog.tlk` put in place of another.
        let dialog = |gd: &GameData| talk_noted(gd, |gd| drop(gd.string(StrRef(1))));
        let before = dialog(&gd);
        let mut other = gd.tlk().clone();
        gd.set_tlk(other.clone());
        assert_eq!(dialog(&gd), before, "the same lines");
        other.entries[0] = TlkEntry::text("Another");
        gd.set_tlk(other);
        assert_ne!(dialog(&gd), before);
    }

    /// Lists kept from before a recording note the talk tables that name
    /// their rows, as lists made under it do, and stay the lists kept.
    #[test]
    fn a_recording_notes_the_talk_tables_a_kept_list_was_made_of() {
        let game = || {
            let mut gd = crate::test_game(&[
                ("baseitems", "label PropColumn\n0 sword 0\n"),
                ("itemprops", "c0\n0 1\n1 1\n"),
                (
                    "itempropdef",
                    "Name Label SubTypeResRef CostTableResRef Param1ResRef\n\
                     0 0 A things 0 ****\n1 16777216 B **** 0 ****\n",
                ),
                ("things", "Name Label\n0 0 A\n1 16777216 B\n"),
            ]);
            let table = |text: &str| Tlk {
                language: Language::ENGLISH,
                entries: vec![TlkEntry::text(text)],
            };
            gd.set_tlk(table("Stock"));
            gd.set_custom_tlk(Some(table("Custom")));
            gd
        };
        let cols = ChoiceColumns { name: Some("Name"), label: Some("Label") };
        type Make<'a> = &'a dyn Fn(&GameData) -> Vec<String>;
        let lists: [Make<'_>; 3] = [
            &|gd| gd.choices("things", cols).unwrap().into_iter().map(|c| c.text).collect(),
            &|gd| gd.available_properties(0).into_iter().map(|t| t.name).collect(),
            &|gd| {
                let t = gd.property_type(0).unwrap();
                gd.property_subtypes_by_name(&t, 0).iter().map(|c| c.text.clone()).collect()
            },
        ];
        for (n, list) in lists.iter().enumerate() {
            let all = |gd: &GameData| {
                let r = gd.record();
                let mut names = list(gd);
                names.sort();
                assert_eq!(names, ["Custom", "Stock"], "list {n}");
                r.finish()
            };
            let (cold, warm) = (game(), game());
            list(&warm);
            let reads = all(&cold);
            assert_eq!(all(&warm), reads, "list {n}");
            assert_eq!(all(&cold), reads, "list {n}");
            let tables = talk_noted(&warm, |gd| drop(list(gd)));
            let names: Vec<&str> = tables.iter().map(|(name, _)| name.as_str()).collect();
            assert_eq!(names, ["custom.tlk", "dialog.tlk"], "list {n}");
        }
        let gd = game();
        let kept = gd.choice_list("things", cols).unwrap();
        talk_noted(&gd, |gd| drop(gd.choice_list("things", cols)));
        assert!(Arc::ptr_eq(&kept, &gd.choice_list("things", cols).unwrap()));
    }

    /// A talk table's number: of every field and of where each text ends,
    /// and the same in every build (worked out from the bytes written).
    #[test]
    fn a_talk_table_s_number_is_of_all_it_holds() {
        let entry = TlkEntry {
            flags: 7,
            text: b"ab".to_vec(),
            sound: b"c".to_vec(),
            volume_variance: 1,
            pitch_variance: 2,
            sound_length: 0.0,
        };
        let table = |entries: Vec<TlkEntry>| Tlk { language: Language::ENGLISH, entries };
        let of = |e: TlkEntry| talk_hash(&table(vec![e]));
        let base = of(entry.clone());
        assert_eq!(of(entry.clone()), base);
        let mut bytes = Vec::new();
        bytes.extend([0, 0, 0, 0]);
        bytes.extend([1, 0, 0, 0, 0, 0, 0, 0]);
        bytes.extend([7, 0, 0, 0]);
        bytes.extend([2, 0, 0, 0, 0, 0, 0, 0, b'a', b'b']);
        bytes.extend([1, 0, 0, 0, 0, 0, 0, 0, b'c']);
        bytes.extend([1, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0]);
        let mut h = mg_core::fnv::Fnv1a::new();
        h.write(&bytes);
        assert_eq!(base, h.finish());

        let others = [
            TlkEntry { flags: 6, ..entry.clone() },
            TlkEntry { text: b"aB".to_vec(), ..entry.clone() },
            TlkEntry { sound: b"d".to_vec(), ..entry.clone() },
            TlkEntry { text: b"a".to_vec(), sound: b"bc".to_vec(), ..entry.clone() },
            TlkEntry { volume_variance: 3, ..entry.clone() },
            TlkEntry { pitch_variance: 3, ..entry.clone() },
            // (Equal as numbers, not the same bits.)
            TlkEntry { sound_length: -0.0, ..entry.clone() },
        ];
        let mut hashes: Vec<u64> = others.into_iter().map(of).collect();
        hashes.push(base);
        hashes.push(talk_hash(&table(vec![])));
        hashes.push(talk_hash(&table(vec![entry.clone(), TlkEntry::default()])));
        hashes.push(talk_hash(&table(vec![TlkEntry::default(), entry.clone()])));
        hashes.push(talk_hash(&Tlk { language: Language::GERMAN, entries: vec![entry] }));
        let all = hashes.len();
        hashes.sort_unstable();
        hashes.dedup();
        assert_eq!(hashes.len(), all);
    }

    #[test]
    fn an_encoding_table_s_cells() {
        let own = Codepage::WINDOWS_1252;
        let read = |rows: &str| {
            let text = format!("2DA V2.0\n\n  Codepoint\n{rows}");
            encoding_table(&TwoDa::parse(text.as_bytes(), own).unwrap(), own)
        };
        // Hexadecimal with or without its prefix; a number past 16 bits
        // is its low 16; a blank cell, no number and half of a surrogate
        // pair leave the byte as it is.
        let t = read("0 0x11f\n1 131\n2 0X15E\n3 0x1F600\n4 ****\n5 zz\n6 0xD800\n").unwrap();
        let chars = t.chars().unwrap();
        assert_eq!(chars[..4], ['ğ', 'ı', 'Ş', '\u{f600}']);
        assert_eq!(chars[4..], own.chars().unwrap()[4..]);
        // The game's own letters written out are no table at all, nor is
        // a table of another column.
        assert_eq!(read("0 0x0\n1 0x1\n"), None);
        let other = TwoDa::parse(b"2DA V2.0\n\n  Label\n0 0x11f\n", own).unwrap();
        assert_eq!(encoding_table(&other, own), None);
    }

    /// A table that is not there is looked for once, not on every call (a
    /// level-up asks per candidate feat); invalidating forgets it with the
    /// rest. A table that does not parse is likewise kept as an error.
    #[test]
    fn a_missing_table_is_looked_for_once() {
        let mut gd = data();
        let e = gd.table("later").unwrap_err();
        assert!(matches!(e, RulesError::Res(ResError::NotFound(_))), "{e}");
        let mut mem = MemContainer::new();
        mem.insert(ResKey::parse("later", ResType::TWODA).unwrap(), &b"2DA V2.0\n\n A\n0 1\n"[..]);
        mem.insert(ResKey::parse("broken", ResType::TWODA).unwrap(), &b"not a table"[..]);
        gd.resman.add(priority::KEY, "more", LayerClass::Key, mem);
        assert!(gd.table("later").is_err(), "the miss is kept");
        gd.invalidate();
        assert_eq!(gd.table("later").unwrap().get_int(0, "A"), Some(1));
        for _ in 0..2 {
            let e = gd.table("broken").unwrap_err();
            assert!(matches!(e, RulesError::TwoDa { .. }), "{e}");
        }
        assert_eq!(gd.table("things").unwrap().len(), 4);
    }

    #[test]
    fn strings_resolve_through_both_talk_tables() {
        let gd = data();
        assert_eq!(gd.string(StrRef(1)).as_deref(), Some("Longsword"));
        assert_eq!(gd.string(StrRef::custom(0)).as_deref(), Some("From the module"));
        assert_eq!(gd.string(StrRef(99)), None);
        assert_eq!(gd.string(StrRef::NONE), None);
        let mut ls = LocString::from_strref(StrRef(1));
        assert_eq!(gd.locstring(&ls).as_deref(), Some("Longsword"));
        ls.set_text(Language::ENGLISH, Gender::Male, "Mine");
        assert_eq!(gd.locstring(&ls).as_deref(), Some("Mine"));
    }

    #[test]
    fn choices_are_put_in_their_names_order() {
        let c = |row, text: &str| Choice { row, text: text.into() };
        let sorted =
            by_name(vec![c(0, "Toughness"), c(1, "alertness"), c(2, "Dodge"), c(3, "Dodge")]);
        assert_eq!(sorted, [c(1, "alertness"), c(2, "Dodge"), c(3, "Dodge"), c(0, "Toughness")]);
        // An accented first letter beside its letter, not after z (Sacha's
        // Spanish categories).
        let sorted =
            by_name(vec![c(0, "zarza"), c(1, "Árboles"), c(2, "arbustos"), c(3, "Bosque")]);
        assert_eq!(sorted, [c(1, "Árboles"), c(2, "arbustos"), c(3, "Bosque"), c(0, "zarza")]);
        // The same order as indexes, the list left as it is.
        let kept = vec![c(0, "zarza"), c(1, "Árboles"), c(2, "arbustos"), c(3, "Bosque")];
        assert_eq!(name_order(&kept), [1, 2, 3, 0]);
    }

    #[test]
    fn choices_named_by_a_path_are_put_in_order_group_by_group() {
        let c = |row, text: &str| Choice { row, text: text.into() };
        let sorted = by_path(
            vec![
                c(0, "Oficios / Herrero"),
                c(1, "Oficios, viejos"),
                c(2, "Oficios"),
                c(3, "Árboles / Pinos"),
                c(4, "Oficios / Alfarero"),
                c(5, "Zona"),
            ],
            " / ",
        );
        let rows: Vec<usize> = sorted.iter().map(|c| c.row).collect();
        // (By name alone, "Oficios, viejos" came between the group and its
        // own: a comma before the slash.)
        assert_eq!(rows, [3, 2, 4, 0, 1, 5]);
    }

    #[test]
    fn a_choice_shows_its_name_else_its_number() {
        let c = |row, text: &str| Choice { row, text: text.into() };
        let list = [c(0, "None"), c(4, "Dodge")];
        assert_eq!(choice_text(&list, 4), "Dodge");
        assert_eq!(choice_text(&list, 0), "None");
        assert_eq!(choice_text(&list, 2), "(2)", "a row the list lacks");
        assert_eq!(choice_text(&list, -1), "(-1)", "a value no row stands for");
        assert_eq!(choice_text(&[], 7), "(7)");
    }

    #[test]
    fn choices_use_names_then_labels_and_skip_blank_rows() {
        let gd = data();
        let c = gd
            .choices("things", ChoiceColumns { name: Some("name"), label: Some("label") })
            .unwrap();
        let got: Vec<(usize, &str)> = c.iter().map(|c| (c.row, c.text.as_str())).collect();
        assert_eq!(got, [(0, "Longsword"), (2, "Axe"), (3, "From the module")]);
        // Cached: the same Arc comes back.
        assert!(Arc::ptr_eq(&gd.table("things").unwrap(), &gd.table("THINGS").unwrap()));
        assert!(matches!(gd.table("missing"), Err(RulesError::Res(_))));
    }

    /// A hak's skyboxes.2da with padding and blank rows lists what Aurora
    /// lists (read on the oracle, BR95): a row with a label, with a sky or
    /// not; not a row whose label is `****` or `""` and that has no
    /// StrRef, whatever models it names.
    #[test]
    fn sky_box_choices_are_the_rows_aurora_lists() {
        let gd = test_game(&[(
            "skyboxes",
            "LABEL STRING_REF CYCLICAL DAWN DAY DUSK NIGHT\n\
             0 (None) **** **** **** **** **** ****\n\
             1 Grass_Clear **** 1 Skyda_001 Sky_001 Skyd_001 Skyn_001\n\
             2 **** **** **** **** **** **** ****\n\
             3 \"\" **** 1 Sky_001 Sky_001 Sky_001 Sky_001\n\
             4 Reserved **** **** **** **** **** ****\n\
             5 Short\n\
             6 **** **** 1 Sky_001 Sky_001 Sky_001 Sky_001\n\
             7 \"  \" **** 1 Sky_001 Sky_001 Sky_001 Sky_001\n\
             8\n",
        )]);
        let cols = ChoiceColumns { name: Some("STRING_REF"), label: Some("LABEL") };
        let c = gd.choices("skyboxes", cols).unwrap();
        let got: Vec<(usize, &str)> = c.iter().map(|c| (c.row, c.text.as_str())).collect();
        assert_eq!(got, [(0, "(None)"), (1, "Grass_Clear"), (4, "Reserved"), (5, "Short")]);
    }

    #[test]
    fn a_choice_list_is_made_once_and_again_when_what_it_reads_changes() {
        let mut gd = data();
        let cols = ChoiceColumns { name: Some("name"), label: Some("label") };
        let texts = |gd: &GameData, cols| -> Vec<String> {
            gd.choice_list("things", cols).unwrap().iter().map(|c| c.text.clone()).collect()
        };
        let first = gd.choice_list("things", cols).unwrap();
        assert!(Arc::ptr_eq(&first, &gd.choice_list("THINGS", cols).unwrap()));
        assert_eq!(texts(&gd, cols), ["Longsword", "Axe", "From the module"]);
        // Other columns: another list.
        let labels = ChoiceColumns { name: None, label: Some("label") };
        assert_eq!(texts(&gd, labels), ["Sword", "Axe", "Custom"]);
        // Another talk table of the module's: its strings.
        let mut custom = Tlk::new(Language::ENGLISH);
        custom.entries.push(TlkEntry::text("From another"));
        gd.set_custom_tlk(Some(custom));
        assert_eq!(texts(&gd, cols), ["Longsword", "Axe", "From another"]);
        // The table changed (a hak over it): read again once forgotten.
        let mut over = MemContainer::new();
        over.insert(
            ResKey::parse("things", ResType::TWODA).unwrap(),
            &b"2DA V2.0

  LABEL NAME
0 Mace ****
"[..],
        );
        gd.resman.add(priority::HAK_USER, "hak:x", LayerClass::Erf, over);
        assert_eq!(texts(&gd, cols), ["Longsword", "Axe", "From another"], "until forgotten");
        gd.invalidate();
        assert_eq!(texts(&gd, cols), ["Mace"]);
    }

    /// The custom talk table brought up to its editor's
    /// ([`GameData::update_custom_tlk`]) is that table, line for line: a
    /// line changed, lines added and lines taken off; the lines that are
    /// as they were are not copied (their text stays where it was), the
    /// lists made from its strings are made again only when a line
    /// differed, and the 2DAs read are kept.
    #[test]
    fn the_custom_talk_table_is_brought_up_to_date_line_by_line() {
        let mut gd = data();
        let cols = ChoiceColumns { name: Some("name"), label: Some("label") };
        let texts = |gd: &GameData| -> Vec<String> {
            gd.choice_list("things", cols).unwrap().iter().map(|c| c.text.clone()).collect()
        };
        let table = gd.table("things").unwrap();
        // The editor's table: the game data's, and 2,000 lines more.
        let mut theirs = gd.custom_tlk().unwrap().clone();
        for n in 1..2_000 {
            theirs.entries.push(TlkEntry::text(format!("Line {n}")));
        }
        assert!(gd.update_custom_tlk(&theirs));
        assert_eq!(gd.custom_tlk(), Some(&theirs));
        let list = gd.choice_list("things", cols).unwrap();
        let at = |gd: &GameData, row: usize| gd.custom_tlk().unwrap().entries[row].text.as_ptr();
        let (first, last) = (at(&gd, 0), at(&gd, 1_999));
        // Nothing changed: nothing forgotten, nothing copied.
        assert!(!gd.update_custom_tlk(&theirs));
        assert!(Arc::ptr_eq(&list, &gd.choice_list("things", cols).unwrap()));
        // One line typed over: that line alone, and the lists made again.
        theirs.entries[0] = TlkEntry::text("Typed since");
        assert!(gd.update_custom_tlk(&theirs));
        assert_eq!(gd.custom_tlk(), Some(&theirs));
        assert_eq!(gd.string(StrRef(0x0100_0000)).as_deref(), Some("Typed since"));
        assert_eq!(texts(&gd), ["Longsword", "Axe", "Typed since"]);
        assert_eq!(at(&gd, 1_999), last, "a line as it was is not copied");
        assert_ne!(at(&gd, 0), first);
        // Lines taken back off the end.
        theirs.entries.truncate(1);
        assert!(gd.update_custom_tlk(&theirs));
        assert_eq!(gd.custom_tlk(), Some(&theirs));
        assert_eq!(gd.string(StrRef(0x0100_0001)), None);
        // (The 2DAs read have none of its strings: kept.)
        assert!(Arc::ptr_eq(&table, &gd.table("things").unwrap()));
        // Another language's, or none before: the table whole.
        let mut other = Tlk::new(Language::GERMAN);
        other.entries.push(TlkEntry::text("Aus dem Modul"));
        assert!(gd.update_custom_tlk(&other));
        assert_eq!(gd.custom_tlk(), Some(&other));
        gd.set_custom_tlk(None);
        assert!(gd.update_custom_tlk(&theirs));
        assert_eq!(texts(&gd), ["Longsword", "Axe", "Typed since"]);
    }

    /// A line of the custom talk table changed, added or taken off makes
    /// again only the lists that read it (or asked for it and found
    /// nothing): a list of none of its lines is kept, as is one of other
    /// lines, and a list made inside another counts for that one too.
    #[test]
    fn only_the_lists_that_read_a_changed_line_are_made_again() {
        let mut gd = data();
        let named = ChoiceColumns { name: Some("name"), label: Some("label") };
        let labels = ChoiceColumns { name: None, label: Some("label") };
        let mut theirs = gd.custom_tlk().unwrap().clone();
        let (by_name, by_label) =
            (gd.choice_list("things", named).unwrap(), gd.choice_list("things", labels).unwrap());
        // A line added after the one the list reads: both kept.
        theirs.entries.push(TlkEntry::text("Added"));
        assert!(gd.update_custom_tlk(&theirs));
        assert!(Arc::ptr_eq(&by_name, &gd.choice_list("things", named).unwrap()));
        assert!(Arc::ptr_eq(&by_label, &gd.choice_list("things", labels).unwrap()));
        // The line it reads typed over: that list made again, with it.
        theirs.entries[0] = TlkEntry::text("Typed");
        assert!(gd.update_custom_tlk(&theirs));
        let again = gd.choice_list("things", named).unwrap();
        assert!(!Arc::ptr_eq(&by_name, &again));
        assert_eq!(again[2].text, "Typed");
        assert!(Arc::ptr_eq(&by_label, &gd.choice_list("things", labels).unwrap()));
        // A list made inside another: its lines are the outer one's too,
        // kept or made.
        let line = |n: u32| StrRef::custom(n);
        let ((_, inner), outer) = reading_lines(|| {
            gd.string(line(1));
            reading_lines(|| gd.choice_list("things", named).unwrap())
        });
        assert_eq!(*inner, [0]);
        assert_eq!(*outer, [0, 1]);
        // A line asked for and not there yet, then added: made again.
        let ((), asked) = reading_lines(|| assert_eq!(gd.string(line(5)), None));
        assert_eq!(*asked, [5]);
        let changed = Changed { lines: vec![], from: 2 };
        assert!(changed.names_any(&asked));
        assert!(!changed.names_any(&[0, 1]));
        // Lines taken off the end: a list of the lines left is kept.
        theirs.entries.truncate(1);
        assert!(gd.update_custom_tlk(&theirs));
        assert!(Arc::ptr_eq(&again, &gd.choice_list("things", named).unwrap()));
    }

    /// The lines that differ, of a table looked through on several threads
    /// as of one on one: every one, in order, the first and the last too.
    #[test]
    fn the_lines_that_differ_are_found_in_a_long_table_as_in_a_short_one() {
        for len in [10, 50_001] {
            let mine: Vec<TlkEntry> =
                (0..len).map(|n| TlkEntry::text(format!("Line {n}"))).collect();
            let mut theirs = mine.clone();
            let changed = [0, 1, len / 3, len / 2 + 1, len - 1];
            for &n in &changed {
                theirs[n].text.push(b'!');
            }
            theirs.push(TlkEntry::text("Past the end"));
            let found = differing(&mine, &theirs);
            let mut want: Vec<u32> = changed.iter().map(|&n| n as u32).collect();
            want.dedup();
            assert_eq!(found, want, "{len} lines");
        }
    }
}
