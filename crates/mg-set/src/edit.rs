//! Editing a tileset file in place: the file is kept as its lines, and an
//! edit changes only the lines it is about (a value where it stands, a key
//! added at the end of its section, a section added after the last of its
//! kind), so comments, order, spacing, case and line ends stay as they
//! were, and an untouched file is written back byte for byte.
//!
//! [`SetFile`] edits keys and sections; the functions below it add the
//! tileset's things (terrains, crossers, tiles, groups) keeping the counts
//! in step.

use crate::ini::{Ini, header, pair};

/// A tileset file as lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetFile {
    lines: Vec<String>,
    /// One flag per line, including the end to use if a last line
    /// without a separator becomes an interior line.
    crlf: Vec<bool>,
    default_crlf: bool,
    trailing: bool,
}

/// A reversible edit. Only the lines between the common prefix and
/// suffix are kept, with their own separators.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    at: usize,
    now: usize,
    old: SetFile,
}

impl Step {
    /// Apply the edit and return its inverse.
    pub fn take(self, file: &mut SetFile) -> Step {
        let at = self.at.min(file.lines.len());
        let range = at..at.saturating_add(self.now).min(file.lines.len());
        let now = self.old.lines.len();
        let old = SetFile {
            lines: file.lines.splice(range.clone(), self.old.lines).collect(),
            crlf: file.crlf.splice(range, self.old.crlf).collect(),
            default_crlf: std::mem::replace(&mut file.default_crlf, self.old.default_crlf),
            trailing: std::mem::replace(&mut file.trailing, self.old.trailing),
        };
        Step { at, now, old }
    }
}

/// A section's family: its name without its number (`TILE12` and
/// `TILE12DOOR0` are `TILE` and `TILEDOOR`), for placing new sections.
fn family(name: &str) -> String {
    name.chars().filter(|c| !c.is_ascii_digit()).collect::<String>().to_ascii_uppercase()
}

impl SetFile {
    pub fn parse(text: &str) -> SetFile {
        let default_crlf = text.contains("\r\n");
        let trailing = text.ends_with('\n');
        let (mut lines, mut crlf): (Vec<_>, Vec<_>) = text
            .split_inclusive('\n')
            .map(|line| match line.strip_suffix('\n') {
                Some(s) => (s.strip_suffix('\r').unwrap_or(s).to_string(), s.ends_with('\r')),
                None => (line.to_string(), default_crlf),
            })
            .unzip();
        if text.is_empty() {
            lines.push(String::new());
            crlf.push(default_crlf);
        }
        SetFile { lines, crlf, default_crlf, trailing }
    }

    /// An empty file using `\r\n`, as the game's are.
    pub fn new() -> SetFile {
        SetFile { lines: Vec::new(), crlf: Vec::new(), default_crlf: true, trailing: true }
    }

    pub fn text(&self) -> String {
        let mut s = String::with_capacity(self.lines.iter().map(|l| l.len() + 2).sum());
        for (i, (line, &crlf)) in self.lines.iter().zip(&self.crlf).enumerate() {
            s.push_str(line);
            if i + 1 < self.lines.len() || self.trailing {
                s.push_str(if crlf { "\r\n" } else { "\n" });
            }
        }
        if self.lines.is_empty() && self.trailing {
            s.push_str(if self.default_crlf { "\r\n" } else { "\n" });
        }
        s
    }

    /// The file as the reader sees it.
    pub fn ini(&self) -> Ini {
        Ini::from_lines(self.lines.iter().flat_map(|line| line.split('\n')))
    }

    /// Its lines, without their ends.
    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    /// Replace lines, keeping the separators on the overlapping lines.
    /// For exact undo of structural changes use [`SetFile::change`].
    pub fn splice_lines(&mut self, at: usize, remove: usize, with: Vec<String>) -> Vec<String> {
        let at = at.min(self.lines.len());
        let end = at.saturating_add(remove).min(self.lines.len());
        let same = with.len().min(end - at);
        self.crlf.splice(at + same..end, std::iter::repeat_n(self.default_crlf, with.len() - same));
        self.lines.splice(at..end, with).collect()
    }

    /// Record a structural change as one undo step. Use [`SetFile::set_with_undo`]
    /// to edit one key without copying or comparing the whole file.
    pub fn change(&mut self, f: impl FnOnce(&mut SetFile)) -> Option<Step> {
        let mut before = self.clone();
        f(self);
        let a = before.lines.iter().zip(&before.crlf);
        let b = self.lines.iter().zip(&self.crlf);
        let at = a.clone().zip(b.clone()).take_while(|(x, y)| x == y).count();
        let most = a.len().min(b.len()) - at;
        let tail = a.rev().zip(b.rev()).take(most).take_while(|(x, y)| x == y).count();
        let range = at..before.lines.len() - tail;
        let now = self.lines.len() - at - tail;
        if range.is_empty()
            && now == 0
            && before.default_crlf == self.default_crlf
            && before.trailing == self.trailing
        {
            return None;
        }
        let old = SetFile {
            lines: before.lines.drain(range.clone()).collect(),
            crlf: before.crlf.drain(range).collect(),
            ..before
        };
        Some(Step { at, now, old })
    }

    /// Set one key and keep only the replaced line, if any, for undo.
    pub fn set_with_undo(&mut self, section: &str, key: &str, value: &str) -> Option<Step> {
        let (at, now, lines) = self.set_in_place(section, key, value)?;
        // An existing key keeps its separator. Insertion replaced no lines.
        let old = SetFile {
            crlf: self.crlf[at..at + lines.len()].to_vec(),
            lines,
            default_crlf: self.default_crlf,
            trailing: self.trailing,
        };
        Some(Step { at, now, old })
    }

    /// The line range of a section's body (after its header), if it is
    /// there.
    fn body(&self, section: &str) -> Option<(usize, usize)> {
        let start = self
            .lines
            .iter()
            .position(|l| header(l).is_some_and(|h| h.eq_ignore_ascii_case(section)))?;
        let end = self.lines[start + 1..]
            .iter()
            .position(|l| header(l).is_some())
            .map_or(self.lines.len(), |i| start + 1 + i);
        Some((start + 1, end))
    }

    /// A tile's door sections (`[TILE<tile>DOOR<d>]`) that are there: each
    /// door's number and its section's name, by number.
    fn door_sections(&self, tile: usize) -> Vec<(usize, String)> {
        let prefix = format!("TILE{tile}DOOR");
        let mut doors: Vec<(usize, String)> = self
            .lines
            .iter()
            .filter_map(|l| {
                let name = header(l)?;
                let d = name.to_ascii_uppercase().strip_prefix(&prefix)?.parse().ok()?;
                Some((d, name.to_string()))
            })
            .collect();
        doors.sort();
        doors.dedup_by_key(|(d, _)| *d);
        doors
    }

    pub fn has_section(&self, section: &str) -> bool {
        self.body(section).is_some()
    }

    /// A key's value in a section.
    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        let (a, b) = self.body(section)?;
        self.lines[a..b]
            .iter()
            .filter_map(|l| pair(l))
            .find_map(|(k, v)| k.trim().eq_ignore_ascii_case(key).then(|| v.trim()))
    }

    /// A section's keys and values, in order.
    pub fn entries(&self, section: &str) -> Vec<(String, String)> {
        let Some((a, b)) = self.body(section) else { return Vec::new() };
        self.lines[a..b]
            .iter()
            .filter_map(|l| pair(l))
            .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
            .collect()
    }

    /// Where a new line goes at the end of a section: after its last
    /// non-blank line.
    fn end_of(&self, a: usize, b: usize) -> usize {
        (a..b).rev().find(|&i| !self.lines[i].trim().is_empty()).map_or(a, |i| i + 1)
    }

    /// Sets a key's value: where it stands, else at the end of the section
    /// (the section is added if missing).
    pub fn set(&mut self, section: &str, key: &str, value: &str) {
        let _ = self.set_in_place(section, key, value);
    }

    /// Sets `key` in `section` to `value` in place (adding `section` if
    /// missing), returning `(at, now, old)` when the file changed: the `old`
    /// lines replaced at `at..` by `now` lines afterward. Returns `None` when
    /// `key` already had that exact written value.
    pub fn set_in_place(
        &mut self,
        section: &str,
        key: &str,
        value: &str,
    ) -> Option<(usize, usize, Vec<String>)> {
        let Some((a, b)) = self.body(section) else {
            let at = self.add_section_index(section);
            let before = self.lines.len();
            self.insert_section(at, section, &[(key.to_string(), value.to_string())]);
            return Some((at, self.lines.len() - before, Vec::new()));
        };
        for (offset, line) in self.lines[a..b].iter().enumerate() {
            if let Some((written, _)) = pair(line)
                && written.trim().eq_ignore_ascii_case(key)
            {
                let i = a + offset;
                let next = format!("{written}={value}");
                if *line == next {
                    return None;
                }
                let old = std::mem::replace(&mut self.lines[i], next);
                return Some((i, 1, vec![old]));
            }
        }
        let at = self.end_of(a, b);
        self.splice_lines(at, 0, vec![format!("{key}={value}")]);
        Some((at, 1, Vec::new()))
    }

    /// Takes a key out of a section.
    pub fn remove_key(&mut self, section: &str, key: &str) {
        if let Some((a, b)) = self.body(section)
            && let Some(i) = (a..b).find(|&i| {
                pair(&self.lines[i]).is_some_and(|(k, _)| k.trim().eq_ignore_ascii_case(key))
            })
        {
            self.splice_lines(i, 1, Vec::new());
        }
    }

    fn add_section_index(&self, name: &str) -> usize {
        let fam = family(name);
        let last = self
            .lines
            .iter()
            .filter_map(|l| header(l).filter(|h| family(h) == fam))
            .next_back()
            .map(str::to_string);
        match last {
            Some(h) => {
                let (a, b) = self.body(&h).expect("found");
                self.end_of(a, b)
            }
            None => self.end_of(0, self.lines.len()),
        }
    }

    /// Adds a section after the last of its family (`[TILE12]` after the
    /// last `[TILEn]`), else at the end, with a blank line before it.
    pub fn add_section(&mut self, name: &str, entries: &[(String, String)]) {
        let at = self.add_section_index(name);
        self.insert_section(at, name, entries);
    }

    /// Adds a section right after section `after`, else as
    /// [`SetFile::add_section`] does.
    pub fn add_section_after(&mut self, after: &str, name: &str, entries: &[(String, String)]) {
        match self.body(after) {
            Some((a, b)) => {
                let at = self.end_of(a, b);
                self.insert_section(at, name, entries);
            }
            None => self.add_section(name, entries),
        }
    }

    fn insert_section(&mut self, at: usize, name: &str, entries: &[(String, String)]) {
        let mut new = if at == 0 { Vec::new() } else { vec![String::new()] };
        new.push(format!("[{name}]"));
        new.extend(entries.iter().map(|(k, v)| format!("{k}={v}")));
        self.splice_lines(at, 0, new);
    }

    /// Sets a section's keys where it is there (one past a count, which
    /// the game doesn't read), else adds it after section `after`.
    fn put_section(&mut self, name: &str, entries: &[(String, String)], after: &str) {
        if self.has_section(name) {
            for (k, v) in entries {
                self.set(name, k, v);
            }
        } else {
            self.add_section_after(after, name, entries);
        }
    }

    /// A tile's doors as the game reads them: its door sections numbered
    /// below its `Doors` count (which in custom tilesets may be no count
    /// at all), each door's number and section, by number.
    pub fn doors(&self, tile: usize) -> Vec<(usize, String)> {
        let declared = self.number(&format!("TILE{tile}"), "Doors");
        let mut doors = self.door_sections(tile);
        doors.retain(|(d, _)| *d < declared);
        doors
    }

    /// Takes a section out, with the blank lines before it.
    pub fn remove_section(&mut self, name: &str) {
        let Some((a, b)) = self.body(name) else { return };
        let mut start = a - 1;
        while start > 0 && self.lines[start - 1].trim().is_empty() {
            start -= 1;
        }
        // Keep one blank line between the sections around it.
        let keep_blank = start < a - 1 && b < self.lines.len();
        self.splice_lines(
            start,
            b - start,
            if keep_blank { vec![String::new()] } else { Vec::new() },
        );
    }

    /// How many items of a list the file really has, by its sections
    /// `item<n>` (`TILE`): one past the last there is (below the reader's
    /// bound, eight a section the file has and 4,096, so a stray
    /// `[TILE2147483646]` is none), holes among them counted. An item
    /// added or removed at the end is numbered by it, not by the list's
    /// `Count=`, which may be anything (`1869573190`, or less than the
    /// sections there are, where numbering by it would make a section
    /// twice); the count is written back as the new number says.
    fn listed(&self, item: &str) -> usize {
        self.last_section(item, usize::MAX)
    }

    /// [`SetFile::listed`] of the sections below the list's `Count=`, as
    /// the reader reads them: a section past the count is not an item
    /// (painting rules, whose own edits reuse one there).
    fn listed_by_count(&self, list: &str, item: &str) -> usize {
        self.last_section(item, self.number(list, "Count"))
    }

    fn last_section(&self, item: &str, below: usize) -> usize {
        let names: Vec<String> =
            self.lines.iter().filter_map(|l| header(l)).map(str::to_ascii_uppercase).collect();
        let most = names.len() * 8 + 4096;
        let last = (names.iter())
            .filter_map(|h| h.strip_prefix(item)?.parse::<usize>().ok())
            .filter(|&i| i < below.min(most))
            .max();
        last.map_or(0, |i| i + 1)
    }

    /// A count as the reader reads it ([`Section::int`](crate::ini::Section::int),
    /// the game's way: what follows the digits is ignored, so `Count=250;`
    /// is 250 here too), none or a negative one as 0.
    fn number(&self, section: &str, key: &str) -> usize {
        let n = self.get(section, key).and_then(mg_core::num::parse_decimal);
        n.unwrap_or(0).max(0) as usize
    }
}

impl Default for SetFile {
    fn default() -> Self {
        SetFile::new()
    }
}

fn pairs(entries: &[(&str, String)]) -> Vec<(String, String)> {
    entries.iter().map(|(k, v)| (k.to_string(), v.clone())).collect()
}

/// Adds a terrain (`crosser`: a crosser) with a name and a talk-table
/// string; returns its index.
pub fn add_type(f: &mut SetFile, crosser: bool, name: &str, strref: Option<u32>) -> usize {
    let (list, each) =
        if crosser { ("CROSSER TYPES", "CROSSER") } else { ("TERRAIN TYPES", "TERRAIN") };
    let n = f.listed(each);
    f.set(list, "Count", &(n + 1).to_string());
    let mut entries = vec![("Name", name.to_string())];
    if let Some(s) = strref {
        entries.push(("StrRef", s.to_string()));
    }
    f.add_section(&format!("{each}{n}"), &pairs(&entries));
    n
}

/// Renames terrain `index` (`crosser`: crosser `index`) to `to`, and every
/// place the file names it with it, each value where it stands: the tiles'
/// corners (a crosser: their edges), the general Border, Default and Floor
/// (a terrain's), and the painting rules' Placed, Adjacent and Changed.
/// Names are matched without case, as the game reads them. Returns how
/// many values besides its own name were changed; `None` when there is no
/// such terrain or crosser. (`to` is the caller's to check: not empty, no
/// spaces, no other type's name.) Areas name tiles by number, not
/// terrains, so they need nothing; a palette (`.itp`) names terrains and
/// crossers by name, and follows apart.
pub fn rename_type(f: &mut SetFile, crosser: bool, index: usize, to: &str) -> Option<usize> {
    let own = format!("{}{index}", if crosser { "CROSSER" } else { "TERRAIN" });
    let from = f.get(&own, "Name")?.to_string();
    f.set(&own, "Name", to);
    // Which sections name it, and in which keys: the tiles' (not their
    // doors'), the rules', the general ones.
    let numbered = |name: &str, prefix: &str| {
        name.to_ascii_uppercase()
            .strip_prefix(prefix)
            .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
    };
    let tile_keys: &[&str] = if crosser { &crate::EDGES } else { &crate::CORNERS };
    // (Rules and the general names are of terrains.)
    let rule_keys: &[&str] = if crosser { &[] } else { &["Placed", "Adjacent", "Changed"] };
    let general_keys: &[&str] = if crosser { &[] } else { &["Border", "Default", "Floor"] };
    // One pass over the lines (a large tileset has thousands of tiles):
    // in each section, the first line of each key, as `get` reads it.
    let mut changed = 0;
    let mut keys: &[&str] = &[];
    let mut seen: Vec<&str> = Vec::new();
    for line in &mut f.lines {
        if let Some(section) = header(line) {
            keys = if numbered(section, "TILE") {
                tile_keys
            } else if numbered(section, "PRIMARY RULE") || numbered(section, "SECONDARY RULE") {
                rule_keys
            } else if section.eq_ignore_ascii_case("GENERAL") {
                general_keys
            } else {
                &[]
            };
            seen.clear();
            continue;
        }
        let Some((written, value)) = pair(line) else { continue };
        let Some(key) = keys.iter().find(|x| x.eq_ignore_ascii_case(written.trim())) else {
            continue;
        };
        if seen.contains(key) {
            continue;
        }
        seen.push(key);
        if value.trim().eq_ignore_ascii_case(&from) {
            *line = format!("{written}={to}");
            changed += 1;
        }
    }
    Some(changed)
}

/// Adds a tile copied from tile `from` (with its door sections), the last
/// one; returns its index. Tiles are numbered by place: areas store the
/// numbers, so tiles are only added at the end.
pub fn duplicate_tile(f: &mut SetFile, from: usize) -> Option<usize> {
    let n = f.listed("TILE");
    let entries = f.entries(&format!("TILE{from}"));
    if entries.is_empty() {
        return None;
    }
    f.set("TILES", "Count", &(n + 1).to_string());
    f.add_section(&format!("TILE{n}"), &entries);
    // The door sections that are there, up to the count (which in custom
    // tilesets may be no count at all).
    let doors = f.number(&format!("TILE{from}"), "Doors");
    for (d, name) in f.door_sections(from) {
        let door = f.entries(&name);
        if d < doors && !door.is_empty() {
            f.add_section(&format!("TILE{n}DOOR{d}"), &door);
        }
    }
    Some(n)
}

/// Adds a tile at the end with a model and the same terrain at each
/// corner; returns its index.
pub fn add_tile(f: &mut SetFile, model: &str, terrain: &str) -> usize {
    let n = f.listed("TILE");
    f.set("TILES", "Count", &(n + 1).to_string());
    let mut entries = vec![
        ("Model".to_string(), model.to_string()),
        ("WalkMesh".to_string(), "msb01".to_string()),
    ];
    for corner in crate::CORNERS {
        entries.push((corner.to_string(), terrain.to_string()));
        entries.push((format!("{corner}Height"), "0".to_string()));
    }
    for edge in crate::EDGES {
        entries.push((edge.to_string(), String::new()));
    }
    for key in [
        "MainLight1",
        "MainLight2",
        "SourceLight1",
        "SourceLight2",
        "AnimLoop1",
        "AnimLoop2",
        "AnimLoop3",
        "Doors",
        "Sounds",
    ] {
        entries.push((key.to_string(), "0".to_string()));
    }
    entries.push(("PathNode".to_string(), "A".to_string()));
    entries.push(("Orientation".to_string(), "0".to_string()));
    entries.push(("ImageMap2D".to_string(), format!("mi_{model}")));
    f.add_section(&format!("TILE{n}"), &entries);
    n
}

/// A new tileset's file: its general settings, and no terrains, tiles or
/// groups yet.
pub fn skeleton(name: &str) -> SetFile {
    let mut f = SetFile::new();
    for (k, v) in [
        ("Name", name.to_uppercase()),
        ("Type", "SET".to_string()),
        ("Version", "V1.0".to_string()),
        ("Interior", "0".to_string()),
        ("HasHeightTransition", "0".to_string()),
        ("EnvMap", String::new()),
        ("Transition", "5".to_string()),
        ("DisplayName", "-1".to_string()),
        ("UnlocalizedName", name.to_string()),
        ("Border", String::new()),
        ("Default", String::new()),
        ("Floor", String::new()),
    ] {
        f.set("GENERAL", k, &v);
    }
    f.set("GRASS", "Grass", "0");
    for list in
        ["TERRAIN TYPES", "CROSSER TYPES", "PRIMARY RULES", "SECONDARY RULES", "TILES", "GROUPS"]
    {
        f.set(list, "Count", "0");
    }
    f
}

/// Takes away the last tile (and its door sections).
pub fn remove_last_tile(f: &mut SetFile) -> bool {
    let n = f.listed("TILE");
    let Some(last) = n.checked_sub(1) else { return false };
    for (_, name) in f.door_sections(last) {
        f.remove_section(&name);
    }
    f.remove_section(&format!("TILE{last}"));
    f.set("TILES", "Count", &last.to_string());
    true
}

/// Adds a group of `rows` × `columns` tiles (row by row from the bottom,
/// `None` for none); returns its index.
pub fn add_group(
    f: &mut SetFile,
    name: &str,
    rows: usize,
    columns: usize,
    tiles: &[Option<u32>],
) -> usize {
    let n = f.listed("GROUP");
    f.set("GROUPS", "Count", &(n + 1).to_string());
    let mut entries = vec![
        ("Name".to_string(), name.to_string()),
        ("Rows".to_string(), rows.to_string()),
        ("Columns".to_string(), columns.to_string()),
    ];
    for (i, t) in tiles.iter().enumerate() {
        entries.push((format!("Tile{i}"), t.map_or("-1".to_string(), |t| t.to_string())));
    }
    f.add_section(&format!("GROUP{n}"), &entries);
    n
}

/// Takes away the last group.
pub fn remove_last_group(f: &mut SetFile) -> bool {
    let n = f.listed("GROUP");
    let Some(last) = n.checked_sub(1) else { return false };
    f.remove_section(&format!("GROUP{last}"));
    f.set("GROUPS", "Count", &last.to_string());
    true
}

/// The list section and the sections' name of the primary painting rules
/// (`secondary`: the secondary).
pub fn rule_sections(secondary: bool) -> (&'static str, &'static str) {
    match secondary {
        false => ("PRIMARY RULES", "PRIMARY RULE"),
        true => ("SECONDARY RULES", "SECONDARY RULE"),
    }
}

/// Adds a painting rule (`secondary`: a secondary one), the last: placing
/// a corner of `placed` next to one of `adjacent` turns that one into
/// `changed`, all at height 0. Returns its index.
pub fn add_rule(
    f: &mut SetFile,
    secondary: bool,
    placed: &str,
    adjacent: &str,
    changed: &str,
) -> usize {
    let (list, each) = rule_sections(secondary);
    let n = f.listed_by_count(list, each);
    f.set(list, "Count", &(n + 1).to_string());
    let entries = pairs(&[
        ("Placed", placed.to_string()),
        ("PlacedHeight", "0".to_string()),
        ("Adjacent", adjacent.to_string()),
        ("AdjacentHeight", "0".to_string()),
        ("Changed", changed.to_string()),
        ("ChangedHeight", "0".to_string()),
    ]);
    // (After the rule before it, the first after its list, as the game's
    // files have them.)
    let before = format!("{each}{}", n.wrapping_sub(1));
    let after = if n > 0 && f.has_section(&before) { before.as_str() } else { list };
    f.put_section(&format!("{each}{n}"), &entries, after);
    n
}

/// Takes away the last painting rule (`secondary`: the last secondary).
pub fn remove_last_rule(f: &mut SetFile, secondary: bool) -> bool {
    let (list, each) = rule_sections(secondary);
    let n = f.listed_by_count(list, each);
    let Some(last) = n.checked_sub(1) else { return false };
    f.remove_section(&format!("{each}{last}"));
    f.set(list, "Count", &last.to_string());
    true
}

/// Adds a door hook to tile `tile`, the last of its doors (after those the
/// game reads: [`SetFile::doors`]), of `doortypes.2da` row `door_type`,
/// at the tile's middle, unturned. Its `Doors` count follows. Returns the
/// door's number; `None` without such a tile.
pub fn add_door(f: &mut SetFile, tile: usize, door_type: i32) -> Option<usize> {
    let section = format!("TILE{tile}");
    if !f.has_section(&section) {
        return None;
    }
    let shown = f.doors(tile);
    let n = shown.last().map_or(0, |(d, _)| d + 1);
    f.set(&section, "Doors", &(n + 1).to_string());
    let entries = pairs(&[
        ("Type", door_type.to_string()),
        ("X", "0.0".to_string()),
        ("Y", "0.0".to_string()),
        ("Z", "0.0".to_string()),
        ("Orientation", "0.0".to_string()),
    ]);
    // (After the tile's last door, else the tile: not after another
    // tile's doors, the last of their family.)
    let name = format!("TILE{tile}DOOR{n}");
    let after = shown.last().map_or(section, |(_, s)| s.clone());
    f.put_section(&name, &entries, &after);
    Some(n)
}

/// Takes away tile `tile`'s last door hook (of those the game reads), its
/// `Doors` count following.
pub fn remove_last_door(f: &mut SetFile, tile: usize) -> bool {
    let mut doors = f.doors(tile);
    let Some((_, name)) = doors.pop() else { return false };
    f.remove_section(&name);
    // (Up to the door before it: a count past a section missing would
    // be a door the game is told of and hasn't.)
    let count = doors.last().map_or(0, |(d, _)| d + 1);
    f.set(&format!("TILE{tile}"), "Doors", &count.to_string());
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_spliced_and_given_back() {
        let mut f = SetFile::parse("[A]\r\nx=1\r\ny=2\r\n[B]\r\n");
        assert_eq!(f.lines(), ["[A]", "x=1", "y=2", "[B]"]);
        let out = f.splice_lines(1, 2, vec!["z=3".into()]);
        assert_eq!(out, ["x=1", "y=2"]);
        assert_eq!(f.text(), "[A]\r\nz=3\r\n[B]\r\n");
        // Put back; and past the end is the end.
        assert_eq!(f.splice_lines(1, 1, out), ["z=3"]);
        assert_eq!(f.text(), "[A]\r\nx=1\r\ny=2\r\n[B]\r\n");
        assert!(f.splice_lines(9, 5, vec!["[C]".into()]).is_empty());
        assert_eq!(f.lines().last().map(String::as_str), Some("[C]"));
    }

    const SAMPLE: &str = "; made by hand\r\n[GENERAL]\r\nName=ZZZ01\r\nTransition=5\r\n\r\n[TERRAIN TYPES]\r\nCount=1\r\n\r\n[TERRAIN0]\r\nName=Grass\r\n\r\n[TILES]\r\nCount=1\r\n\r\n[TILE0]\r\nModel=zzz01_a01_01\r\nDoors=1\r\n\r\n[TILE0DOOR0]\r\nType=1\r\n\r\n[GROUPS]\r\nCount=0\r\n";

    #[test]
    fn a_skeleton_reads_as_a_tileset() {
        let f = skeleton("zzz01");
        let t = crate::Tileset::parse(f.text().as_bytes(), mg_core::Codepage::default()).unwrap();
        assert_eq!((t.general.name.as_str(), t.tiles.len()), ("ZZZ01", 0));
        assert!(f.text().starts_with("[GENERAL]\r\nName=ZZZ01\r\n"), "{}", f.text());
    }

    /// A list's `Count=` that lies (junk, or short of its sections, or past
    /// them) numbers nothing: a tile, group or terrain added or removed at
    /// the end goes by the sections the file has (the last one there is,
    /// holes among them kept), never making a section twice, and the count
    /// is written back as that says. A file not touched is as it was. (A
    /// painting rule goes by the count: `rules_keep_their_counts_and_places`.)
    #[test]
    fn a_count_that_lies_numbers_nothing() {
        let read = |f: &SetFile| {
            crate::Tileset::parse(f.text().as_bytes(), mg_core::Codepage::default()).unwrap()
        };
        let junk = "[GENERAL]\nName=x\n[TERRAIN TYPES]\nCount=1869573190\n[TERRAIN0]\nName=G\n\
[TILES]\nCount=1869573190\n[TILE0]\nModel=a\n[TILE1]\nModel=b\n\
[GROUPS]\nCount=0\n[GROUP0]\nName=g\nRows=1\nColumns=1\nTile0=0\n";
        let mut f = SetFile::parse(junk);
        assert_eq!(f.text(), junk, "untouched, it is as it was");
        assert_eq!(add_tile(&mut f, "c", "G"), 2);
        assert_eq!(f.get("TILES", "Count"), Some("3"));
        assert!(!f.has_section("TILE1869573190"));
        assert_eq!(add_type(&mut f, false, "W", None), 1);
        assert_eq!(f.get("TERRAIN TYPES", "Count"), Some("2"));
        assert_eq!(add_group(&mut f, "h", 1, 1, &[Some(1)]), 1);
        assert_eq!(f.get("GROUPS", "Count"), Some("2"));
        assert_eq!(read(&f).tiles.len(), 3);
        assert_eq!(duplicate_tile(&mut f, 0), Some(3));
        assert!(remove_last_tile(&mut f) && !f.has_section("TILE3") && f.has_section("TILE2"));
        assert_eq!(f.get("TILES", "Count"), Some("3"));
        // Holes among the sections keep their numbers (areas store them):
        // the tile goes after the last section, and a stray section far past the
        // count is no list.
        let holes = "[TILES]\nCount=1\n[TILE0]\nModel=a\n[TILE3]\nModel=d\n\
[TILE2147483646]\nModel=far\n";
        let mut f = SetFile::parse(holes);
        assert_eq!(add_tile(&mut f, "e", "G"), 4);
        assert_eq!(f.get("TILES", "Count"), Some("5"));
        // A count short of its sections: the tile follows the last of them,
        // and no section is made twice.
        let short = "[TILES]\nCount=1\n[TILE0]\nModel=a\n[TILE1]\nModel=b\n[TILE2]\nModel=c\n\
[GROUPS]\nCount=0\n[GROUP0]\nName=g\n[TERRAIN TYPES]\nCount=0\n[TERRAIN0]\nName=G\n";
        let mut f = SetFile::parse(short);
        assert_eq!(add_tile(&mut f, "d", "G"), 3);
        assert_eq!(add_group(&mut f, "h", 1, 1, &[None]), 1);
        assert_eq!(add_type(&mut f, false, "W", None), 1);
        assert_eq!(duplicate_tile(&mut f, 0), Some(4));
        let text = f.text();
        let headers: Vec<&str> = text.lines().filter(|l| l.starts_with('[')).collect();
        let mut once = headers.clone();
        once.sort();
        once.dedup();
        assert_eq!(headers.len(), once.len(), "a section twice: {text}");
        assert_eq!(f.get("TILES", "Count"), Some("5"));
        assert!(remove_last_tile(&mut f) && f.get("TILES", "Count") == Some("4"));
        // No sections, whatever the count says.
        let mut f = SetFile::parse("[TILES]\nCount=7\n");
        assert_eq!(add_tile(&mut f, "e", "G"), 0);
        assert_eq!(f.get("TILES", "Count"), Some("1"));
        let mut f = SetFile::parse("[TILES]\nCount=7\n");
        assert!(!remove_last_tile(&mut f));
        // None of it panics on what is no file.
        for text in ["", "[", "[TILE99999999999999999999]\n", "[TILES]\nCount=-3\n[TILE-1]\n"] {
            let mut f = SetFile::parse(text);
            add_tile(&mut f, "e", "G");
        }
    }

    /// A count with something after its number (`Count=2;`, `Doors=1x`)
    /// is the number, as the reader and the game have it: a tile added is
    /// the third, not a second `[TILE0]` under `Count=1`.
    #[test]
    fn counts_are_read_as_the_reader_reads_them() {
        let text = "[GENERAL]\nName=x\n[TILES]\nCount=2;\n[TILE0]\nModel=a\nDoors=1x\n\
[TILE0DOOR0]\nType=3\n[TILE1]\nModel=b\nDoors=-1\n";
        let read = |f: &SetFile| {
            crate::Tileset::parse(f.text().as_bytes(), mg_core::Codepage::default()).unwrap()
        };
        let mut f = SetFile::parse(text);
        assert_eq!(read(&f).tiles.len(), 2);
        assert_eq!(f.doors(0), [(0, "TILE0DOOR0".to_string())]);
        assert!(f.doors(1).is_empty());
        assert_eq!(add_tile(&mut f, "c", "Grass"), 2);
        assert_eq!(f.get("TILES", "Count"), Some("3"));
        assert!(f.has_section("TILE2"));
        assert_eq!(duplicate_tile(&mut f, 0), Some(3));
        assert!(f.has_section("TILE3DOOR0"), "the door is copied with its tile");
        let t = read(&f);
        assert_eq!((t.tiles.len(), t.tiles[3].doors.len()), (4, 1));
        assert_eq!(t.tiles[2].model, "c");
    }

    #[test]
    fn untouched_is_the_same_and_edits_touch_their_lines() {
        let mut f = SetFile::parse(SAMPLE);
        assert_eq!(f.text(), SAMPLE);
        assert_eq!(SetFile::parse("[A]\nb=1").text(), "[A]\nb=1");
        let mixed = "[A]\r\nb=1\n; comment\r\n\n[B]\nz=2\r";
        let mut file = SetFile::parse(mixed);
        assert_eq!(file.text(), mixed);
        let key = file.set_with_undo("A", "b", "3").unwrap();
        assert_eq!((key.old.lines.len(), key.now), (1, 1));
        assert_eq!(file.text(), mixed.replace("b=1", "b=3"));
        let step = file
            .change(|f| {
                f.splice_lines(1, 2, vec!["temp".into()]);
            })
            .unwrap();
        assert_eq!((step.old.lines.len(), step.now), (2, 1));
        step.take(&mut file);
        assert_eq!(file.text(), mixed.replace("b=1", "b=3"));
        let single = file.change(|f| f.set("A", "b", "1")).unwrap();
        assert_eq!((single.old.lines.len(), single.now), (1, 1));
        assert_eq!(file.text(), mixed);
        // A change of separators alone is still an edit.
        let lf = mixed.replace("\r\n", "\n");
        let endings = file.change(|f| *f = SetFile::parse(&lf)).unwrap();
        let redo = endings.take(&mut file);
        assert_eq!(file.text(), mixed);
        redo.take(&mut file);
        assert_eq!(file.text(), lf);
        f.set("general", "transition", "7.5");
        assert!(f.text().contains("Transition=7.5\r\n"), "the key keeps its spelling");
        f.set("GENERAL", "Interior", "1");
        assert!(f.text().contains("Transition=7.5\r\nInterior=1\r\n\r\n[TERRAIN TYPES]"));
        assert_eq!(f.get("GENERAL", "interior"), Some("1"));
        f.remove_key("GENERAL", "Interior");
        f.set("GENERAL", "Transition", "5");
        assert_eq!(f.text(), SAMPLE);
    }

    #[test]
    fn a_renamed_terrain_or_crosser_is_followed_where_the_file_names_it() {
        let text = "[GENERAL]\r\nName=ZZZ01\r\nBorder=grass\r\nDefault=Grass\r\nFloor=Water\r\n\
\r\n[TERRAIN TYPES]\r\nCount=2\r\n\r\n[TERRAIN0]\r\nName=Grass\r\n\r\n[TERRAIN1]\r\nName=Water\r\n\
\r\n[CROSSER TYPES]\r\nCount=1\r\n\r\n[CROSSER0]\r\nName=Road\r\n\
\r\n[PRIMARY RULES]\r\nCount=1\r\n\r\n[PRIMARY RULE0]\r\nPlaced=Water\r\nAdjacent=GRASS\r\nChanged=Grass\r\n\
\r\n[TILES]\r\nCount=1\r\n\r\n[TILE0]\r\nModel=zzz01_a01_01\r\nTopLeft=Grass\r\nTopRight=Water\r\n\
BottomLeft=grass\r\nBottomRight=Grass\r\nTop=Road\r\nRight=\r\nBottom=road\r\nLeft=\r\nDoors=1\r\n\
\r\n[TILE0DOOR0]\r\nType=Grass\r\n";
        let mut f = SetFile::parse(text);
        assert_eq!(rename_type(&mut f, false, 0, "Meadow"), Some(7));
        let t = crate::Tileset::parse(f.text().as_bytes(), mg_core::Codepage::default()).unwrap();
        assert!(t.warnings.is_empty(), "every name found: {:?}", t.warnings);
        assert_eq!(t.terrains[0].name, "Meadow");
        let corners: Vec<&str> = t.tiles[0].corners.iter().map(|c| c.0.as_str()).collect();
        assert_eq!(corners, ["Meadow", "Water", "Meadow", "Meadow"]);
        let g = &t.general;
        assert_eq!(
            (g.border.as_str(), g.default.as_str(), g.floor.as_str()),
            ("Meadow", "Meadow", "Water")
        );
        let r = &t.primary_rules[0];
        assert_eq!(
            (r.placed.as_str(), r.adjacent.as_str(), r.changed.as_str()),
            ("Water", "Meadow", "Meadow")
        );
        // Only those lines: the door's, the other terrain's, the rest stay.
        let now = f.text();
        let changed: Vec<(&str, &str)> =
            text.lines().zip(now.lines()).filter(|(a, b)| a != b).collect();
        assert_eq!(changed.len(), 8, "{changed:?}");
        assert!(f.text().contains("[TILE0DOOR0]\r\nType=Grass"));
        // A crosser: the tiles' edges.
        assert_eq!(rename_type(&mut f, true, 0, "Path"), Some(2));
        assert_eq!((f.get("TILE0", "Top"), f.get("TILE0", "Bottom")), (Some("Path"), Some("Path")));
        assert_eq!(rename_type(&mut f, true, 3, "Nope"), None, "no such crosser");
    }

    /// Painting rules added and taken away keep their counts: the first
    /// right after its list, the next after it; one past the count (which
    /// the game doesn't read) is used again rather than made twice.
    #[test]
    fn rules_keep_their_counts_and_places() {
        let mut f = SetFile::parse(SAMPLE);
        f.set("PRIMARY RULES", "Count", "0");
        // (A rule the file has past its count.)
        f.add_section("PRIMARY RULE1", &pairs(&[("Placed", "Old".into())]));
        assert_eq!(add_rule(&mut f, false, "Water", "Grass", "Sand"), 0);
        assert_eq!(add_rule(&mut f, false, "Grass", "Water", "Sand"), 1);
        assert_eq!(add_rule(&mut f, true, "Grass", "Grass", "Grass"), 0);
        let t = crate::Tileset::parse(f.text().as_bytes(), mg_core::Codepage::default()).unwrap();
        let rule = |r: &crate::Rule| (r.placed.clone(), r.adjacent.clone(), r.changed.clone());
        assert_eq!(
            t.primary_rules.iter().map(rule).collect::<Vec<_>>(),
            [
                ("Water".into(), "Grass".into(), "Sand".into()),
                ("Grass".into(), "Water".into(), "Sand".into())
            ]
        );
        assert_eq!(t.secondary_rules.len(), 1);
        let now = f.text();
        assert_eq!(now.matches("[PRIMARY RULE1]").count(), 1, "{now}");
        assert!(
            now.contains("[PRIMARY RULES]\r\nCount=2\r\n\r\n[PRIMARY RULE0]\r\nPlaced=Water\r\n"),
            "{now}"
        );
        // (A secondary list the file lacked: added, its rule after it.)
        assert!(now.contains("[SECONDARY RULES]\r\nCount=1\r\n\r\n[SECONDARY RULE0]\r\n"), "{now}");
        assert!(remove_last_rule(&mut f, true) && remove_last_rule(&mut f, false));
        assert!(remove_last_rule(&mut f, false) && !remove_last_rule(&mut f, false));
        assert_eq!(f.get("PRIMARY RULES", "Count"), Some("0"));
        assert!(!f.has_section("PRIMARY RULE0") && !f.has_section("PRIMARY RULE1"));
    }

    /// A tile's door hooks added and taken away keep its `Doors` count: a
    /// door goes after the tile's own (not another tile's), and a count
    /// that is no count (a custom tileset's) becomes the doors there are.
    #[test]
    fn door_hooks_keep_their_tile_s_count() {
        let text = "[GENERAL]\r\nName=X\r\n\r\n[TILES]\r\nCount=2\r\n\r\n[TILE0]\r\nModel=a\r\nDoors=1\r\n\r\n[TILE0DOOR0]\r\n\
Type=1\r\n\r\n[TILE1]\r\nModel=b\r\nDoors=1869573190\r\n\r\n[TILE1DOOR0]\r\nType=2\r\n\r\n\
[TILE1DOOR2]\r\nType=3\r\n";
        let mut f = SetFile::parse(text);
        assert_eq!(add_door(&mut f, 0, 4), Some(1));
        let now = f.text();
        assert!(
            now.contains("[TILE0DOOR0]\r\nType=1\r\n\r\n[TILE0DOOR1]\r\nType=4\r\nX=0.0"),
            "{now}"
        );
        assert_eq!(f.get("TILE0", "Doors"), Some("2"));
        assert_eq!(add_door(&mut f, 1, 5), Some(3));
        assert_eq!(f.get("TILE1", "Doors"), Some("4"));
        let t = crate::Tileset::parse(f.text().as_bytes(), mg_core::Codepage::default()).unwrap();
        let types = |i: usize| t.tiles[i].doors.iter().map(|d| d.door_type).collect::<Vec<_>>();
        assert_eq!((types(0), types(1)), (vec![1, 4], vec![2, 3, 5]));
        assert_eq!(add_door(&mut f, 7, 1), None, "no such tile");
        // Taken away: the count is up to the door before.
        assert!(remove_last_door(&mut f, 1));
        assert!(remove_last_door(&mut f, 1));
        assert_eq!(f.get("TILE1", "Doors"), Some("1"), "DOOR1 is no section: up to DOOR0");
        assert!(remove_last_door(&mut f, 1) && !remove_last_door(&mut f, 1));
        assert_eq!(f.get("TILE1", "Doors"), Some("0"));
        assert!(remove_last_door(&mut f, 0));
        assert_eq!(f.doors(0), [(0, "TILE0DOOR0".to_string())]);
    }

    #[test]
    fn terrains_tiles_and_groups_keep_their_counts() {
        let mut f = SetFile::parse(SAMPLE);
        assert_eq!(add_type(&mut f, false, "Water", Some(2000)), 1);
        assert_eq!(add_type(&mut f, true, "Road", None), 0);
        assert_eq!(duplicate_tile(&mut f, 0), Some(1));
        assert_eq!(add_group(&mut f, "Pair", 1, 2, &[Some(0), None]), 0);
        let text = f.text();
        assert!(
            text.contains(
                "[TERRAIN0]\r\nName=Grass\r\n\r\n[TERRAIN1]\r\nName=Water\r\nStrRef=2000\r\n"
            ),
            "{text}"
        );
        assert!(text.contains("[TILE1]\r\nModel=zzz01_a01_01\r\nDoors=1\r\n"), "{text}");
        assert!(text.contains("[TILE1DOOR0]\r\nType=1"), "{text}");
        assert!(
            text.contains("[GROUP0]\r\nName=Pair\r\nRows=1\r\nColumns=2\r\nTile0=0\r\nTile1=-1"),
            "{text}"
        );
        let ini = f.ini();
        assert_eq!(ini.section("TILES").unwrap().int("Count"), Some(2));
        assert_eq!(ini.section("CROSSER TYPES").unwrap().int("Count"), Some(1));
        assert_eq!(add_tile(&mut f, "zzz01_a02_01", "Grass"), 2);
        assert_eq!(f.get("TILE2", "TopLeft"), Some("Grass"));
        assert!(remove_last_tile(&mut f));
        assert!(remove_last_tile(&mut f) && remove_last_group(&mut f));
        assert!(
            !f.has_section("TILE1") && !f.has_section("TILE1DOOR0") && !f.has_section("GROUP0")
        );
        assert_eq!(f.get("TILES", "Count"), Some("1"));
    }

    #[test]
    fn set_in_place_matches_set_and_reports_exact_splice() {
        let cases = [
            // Existing key (case-preserving left-hand side)
            ("GENERAL", "Name", "NEW01", false),
            // Exact no-op
            ("GENERAL", "Name", "ZZZ01", true),
            // Missing key in existing section
            ("TILE0", "PathNode", "pn0", false),
            // Missing section inside existing family
            ("TERRAIN1", "Name", "Water", false),
            // Missing section in a brand-new family
            ("BRANDNEW", "Key", "Value", false),
        ];
        for (section, key, value, noop) in cases {
            let mut a = SetFile::parse(SAMPLE);
            let mut b = a.clone();
            let before = a.lines().to_vec();
            a.set(section, key, value);
            let patch = b.set_in_place(section, key, value);
            assert_eq!(a.text(), b.text(), "[{section}] {key}={value}");
            if noop {
                assert!(patch.is_none(), "[{section}] {key} unchanged");
                continue;
            }
            let (at, now, old) = patch.expect("changed");
            b.splice_lines(at, now, old);
            assert_eq!(b.lines(), before.as_slice(), "undo [{section}] {key}={value}");
        }
    }
}
