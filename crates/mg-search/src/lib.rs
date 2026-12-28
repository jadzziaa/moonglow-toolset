//! Quick Open's resource index. A caller supplies the set of resource types
//! with a dedicated view. Searching and ranking have no GUI dependency.

use std::sync::Arc;

use mg_core::ResType;
use mg_core::text::{Needle, fold};
use mg_resman::ResKey;

mod narrowing;
pub use narrowing::Narrowing;

/// The most rows the popover shows; a last line says how many more.
pub const MOST: usize = 50;
/// What restricts the search to the commands, first in the field.
pub const COMMANDS: &str = ">";

/// How well a row matches, best first ([`tier_of`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tier {
    Exact,
    Prefix,
    WordStart,
    Substring,
    /// Every word, apart or in another order.
    Scattered,
    /// A command found only with its menu's name.
    WithMenu,
}

/// Which of a row's fields matched.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Field {
    Name,
    ResRef,
    /// The file's name: the ResRef and its extension.
    File,
}

/// How `field` holds `query` (both folded, the query's words joined by
/// one space): the whole field, its start, a word's start (after a
/// character that is no letter or digit), anywhere; `None` where it does
/// not hold it whole.
pub fn tier_of(field: &str, query: &str) -> Option<Tier> {
    if query.is_empty() {
        return None;
    }
    if field == query {
        return Some(Tier::Exact);
    }
    if field.starts_with(query) {
        return Some(Tier::Prefix);
    }
    let mut found = None;
    for (at, _) in field.match_indices(query) {
        if field[..at].chars().next_back().is_none_or(|c| !c.is_alphanumeric()) {
            return Some(Tier::WordStart);
        }
        found = Some(Tier::Substring);
    }
    found
}

/// What is typed, read: whether it looks among the commands alone (a
/// `>` first), and the rest.
pub fn parse(text: &str) -> (bool, &str) {
    let text = text.trim_start();
    match text.strip_prefix(COMMANDS) {
        Some(rest) => (true, rest.trim()),
        None => (false, text.trim()),
    }
}

/// A query's text as [`tier_of`] takes it: folded, its words joined by
/// one space.
pub fn query_of(needle: &Needle) -> String {
    needle.as_str().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What is typed, read for the resources: its words (folded) and their
/// text as [`tier_of`] takes it, and the type a last word names, which
/// narrows the resources to that type: `.utc` (alone or after other
/// words), or an extension after another word (`hello nss`). A word that
/// holds a dot but names no type is looked for in the file's name as it
/// is (`hello.nss`).
#[derive(Clone, Debug, Default)]
pub struct Query {
    pub needle: Needle,
    pub text: String,
    pub restype: Option<ResType>,
}

impl Query {
    pub fn new(typed: &str) -> Query {
        let words: Vec<&str> = typed.split_whitespace().collect();
        let typed_as = |w: &str| ResType::from_extension(&w.to_ascii_lowercase());
        let (restype, rest) = match words.split_last() {
            Some((last, rest)) => match last.strip_prefix('.') {
                Some(ext) => match typed_as(ext) {
                    Some(t) => (Some(t), rest),
                    None => (None, &words[..]),
                },
                None if !rest.is_empty() => match typed_as(last) {
                    Some(t) => (Some(t), rest),
                    None => (None, &words[..]),
                },
                None => (None, &words[..]),
            },
            None => (None, &words[..]),
        };
        let needle = Needle::new(&rest.join(" "));
        Query { text: query_of(&needle), needle, restype }
    }
}

/// An area's or a blueprint's name, shown, and folded to be found by.
#[derive(Clone, Debug)]
struct Named {
    shown: String,
    fold: String,
}

/// A resource in the index: its key, its file name's place in its part's
/// text, its name where it has one (the module's areas and blueprints),
/// and the layer the game reads it from (the load order's).
#[derive(Clone, Debug)]
struct Entry {
    key: ResKey,
    named: Option<Box<Named>>,
    /// Where its file name (`resref.ext`) starts in its part's text, and
    /// how long its ResRef and its file name are.
    start: u32,
    resref_len: u8,
    file_len: u8,
    /// Which of its part's labels says where it comes from.
    layer: u16,
    /// It opens in an editor or a viewer of its own.
    viewed: bool,
}

/// A part of the index (the module's resources, or the load order's): its
/// entries, in [`rank`]'s order for unnamed resources (by ResRef; of one
/// ResRef, the one with a view of its own first, then by type), their
/// file names in one text, each ended by a line break, where what is
/// typed is looked for at once (a few hundred thousand resources are
/// searched within a keystroke's time), and the layers' labels.
#[derive(Debug, Default)]
pub struct Part {
    entries: Vec<Entry>,
    text: String,
    labels: Vec<Arc<str>>,
}

impl Part {
    /// The part of `keys` (each with the label it comes from, an index
    /// into `labels`).
    pub fn new(
        mut keys: Vec<(ResKey, u16)>,
        labels: Vec<Arc<str>>,
        has_own_view: fn(ResKey) -> bool,
    ) -> Part {
        let resref = |k: &ResKey| k.resref.to_string().to_ascii_lowercase();
        keys.sort_by_cached_key(|(k, _)| {
            (resref(k), !has_own_view(*k), k.restype.extension().unwrap_or_default())
        });
        let mut text = String::with_capacity(keys.len() * 16);
        let mut entries = Vec::with_capacity(keys.len());
        for (key, layer) in keys {
            let start = text.len() as u32;
            let r = resref(&key);
            text.push_str(&r);
            let resref_len = r.len() as u8;
            if let Some(ext) = key.restype.extension() {
                text.push('.');
                text.push_str(ext);
            }
            let file_len = (text.len() - start as usize) as u8;
            text.push('\n');
            let viewed = has_own_view(key);
            entries.push(Entry { key, named: None, start, resref_len, file_len, layer, viewed });
        }
        text.shrink_to_fit();
        Part { entries, text, labels }
    }

    /// Carry known names across a module edit until the editor refreshes them.
    pub fn rebuild(&mut self, keys: Vec<(ResKey, u16)>, has_own_view: fn(ResKey) -> bool) {
        let mut known: std::collections::HashMap<_, _> = std::mem::take(self)
            .entries
            .into_iter()
            .filter_map(|e| Some((e.key, e.named?)))
            .collect();
        *self = Self::new(keys, Vec::new(), has_own_view);
        for entry in &mut self.entries {
            entry.named = known.remove(&entry.key);
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn key(&self, i: usize) -> ResKey {
        self.entries[i].key
    }

    pub fn layer(&self, i: usize) -> &str {
        self.labels.get(usize::from(self.entries[i].layer)).map_or("", AsRef::as_ref)
    }

    /// About how many bytes it holds: its entries, their names and its
    /// text.
    pub fn bytes(&self) -> usize {
        let named: usize = (self.entries.iter())
            .filter_map(|e| e.named.as_ref())
            .map(|n| std::mem::size_of::<Named>() + n.shown.capacity() + n.fold.capacity())
            .sum();
        self.entries.capacity() * std::mem::size_of::<Entry>() + named + self.text.capacity()
    }

    /// Its file name (`m1q3_formosa_9.are`).
    pub fn file(&self, i: usize) -> &str {
        let e = &self.entries[i];
        &self.text[e.start as usize..e.start as usize + usize::from(e.file_len)]
    }

    /// Its ResRef as typed (ASCII, lower case).
    pub fn resref(&self, i: usize) -> &str {
        let e = &self.entries[i];
        &self.text[e.start as usize..e.start as usize + usize::from(e.resref_len)]
    }

    fn name_fold(&self, i: usize) -> &str {
        self.entries[i].named.as_ref().map_or("", |n| n.fold.as_str())
    }

    pub fn set_name(&mut self, i: usize, name: Option<String>) {
        let name = name.filter(|n| !n.trim().is_empty());
        self.entries[i].named = name.map(|shown| Box::new(Named { fold: fold(&shown), shown }));
    }

    pub fn name(&self, i: usize) -> Option<&str> {
        self.entries[i].named.as_ref().map(|n| n.shown.as_str())
    }

    /// Its name as the popover shows it: its own, else its file's.
    pub fn shown(&self, i: usize) -> String {
        self.name(i).map_or_else(|| self.file(i).to_string(), str::to_string)
    }

    /// Whether it is of the query's type and holds every word, in its
    /// name or its file's name (its ResRef with its extension).
    fn finds(&self, i: usize, q: &Query) -> bool {
        q.restype.is_none_or(|t| self.entries[i].key.restype == t)
            && q.needle.finds_in(&[self.name_fold(i), self.file(i)])
    }

    /// How it matches (it holds every word: [`Part::finds`]): the best of
    /// its name's, its ResRef's and its file name's, a name before a
    /// ResRef before a file name at one tier.
    fn score(&self, i: usize, q: &Query) -> (Tier, Field) {
        let name = self.name_fold(i);
        let fields =
            [(name, Field::Name), (self.resref(i), Field::ResRef), (self.file(i), Field::File)];
        let best = fields
            .iter()
            .filter(|(f, _)| !f.is_empty())
            .filter_map(|(f, field)| tier_of(f, &q.text).map(|t| (t, *field)))
            .min();
        best.unwrap_or_else(|| {
            let field = if !name.is_empty() && q.needle.finds_in(&[name]) {
                Field::Name
            } else if q.needle.finds_in(&[self.resref(i)]) {
                Field::ResRef
            } else {
                Field::File
            };
            (Tier::Scattered, field)
        })
    }

    /// How each entry's file name (and ResRef) holds a query of one word,
    /// from one search of the text ([`Part::hits`]): `None` for a query of
    /// several words or none.
    fn file_scores(&self, q: &Query) -> Option<Vec<Option<(Tier, Field)>>> {
        let word = q.text.as_str();
        if word.is_empty() || word.contains(' ') {
            return None;
        }
        let mut scores = vec![None; self.entries.len()];
        self.hits(&[word], word, |i, how| scores[i] = Some(how));
        Some(scores)
    }

    /// Where `key` is, if the part has it (its entries are in order of
    /// ResRef).
    pub fn position(&self, key: &ResKey) -> Option<usize> {
        let resref = key.resref.to_string().to_ascii_lowercase();
        let from = self.entries.partition_point(|e| {
            let at = e.start as usize;
            &self.text[at..at + usize::from(e.resref_len)] < resref.as_str()
        });
        (from..self.entries.len())
            .take_while(|&i| self.resref(i) == resref)
            .find(|&i| self.entries[i].key == *key)
    }

    /// How many entries (not `hidden`) are of the query's type and hold
    /// every word, and the best `most` of them in [`rank`]'s order, for a
    /// part of unnamed resources (the load order's): the text searched at
    /// once for the longest word, the others looked for in each one found.
    pub fn find(&self, q: &Query, hidden: &[u64], most: usize) -> (usize, Vec<u32>) {
        let words: Vec<&str> = q.text.split(' ').filter(|w| !w.is_empty()).collect();
        let off = |i: usize| hidden.get(i / 64).is_some_and(|w| w & (1 << (i % 64)) != 0);
        let typed = |i: usize| q.restype.is_none_or(|t| self.entries[i].key.restype == t);
        let key = |i: usize, (tier, field): (Tier, Field)| {
            let e = &self.entries[i];
            u64::from(!e.viewed) << 63
                | (tier as u64) << 59
                | (field as u64) << 56
                | u64::from(e.resref_len) << 40
                | i as u64
        };
        let mut keys: Vec<u64> = Vec::new();
        match words.iter().copied().max_by_key(|w| w.len()) {
            // (A type alone: every one of it.)
            None if q.restype.is_some() => {
                for i in 0..self.entries.len() {
                    if typed(i) && !off(i) {
                        keys.push(key(i, (Tier::Scattered, Field::ResRef)));
                    }
                }
            }
            None => return (0, Vec::new()),
            Some(longest) => self.hits(&words, longest, |i, how| {
                if typed(i) && !off(i) {
                    keys.push(key(i, how));
                }
            }),
        }
        let count = keys.len();
        if most == 0 {
            return (count, Vec::new());
        }
        if keys.len() > most {
            keys.select_nth_unstable(most - 1);
            keys.truncate(most);
        }
        keys.sort_unstable();
        (count, keys.into_iter().map(|k| (k & 0xff_ffff_ffff) as u32).collect())
    }

    /// Each entry that holds every word of `words` (`longest` among them)
    /// in its file name, once, with how it matches (the best of its hits).
    fn hits(&self, words: &[&str], longest: &str, mut each: impl FnMut(usize, (Tier, Field))) {
        let whole = words.len() == 1;
        let text = self.text.as_bytes();
        let finder = memchr::memmem::Finder::new(longest.as_bytes());
        // The entry the last hit was in, and how it matched.
        let mut current: Option<(usize, (Tier, Field))> = None;
        let mut at = 0;
        for p in finder.find_iter(text) {
            while at + 1 < self.entries.len() && self.entries[at + 1].start as usize <= p {
                at += 1;
            }
            let e = &self.entries[at];
            let offset = p - e.start as usize;
            let (resref, file) = (usize::from(e.resref_len), usize::from(e.file_len));
            if offset + longest.len() > file {
                continue;
            }
            let how = if !whole {
                // (Every word apart: in the ResRef alone, or the file name.)
                let in_resref = words.iter().all(|w| self.resref(at).contains(w));
                (Tier::Scattered, if in_resref { Field::ResRef } else { Field::File })
            } else {
                let (field, len) = if offset + longest.len() <= resref {
                    (Field::ResRef, resref)
                } else {
                    (Field::File, file)
                };
                let tier = if offset == 0 && longest.len() == len {
                    Tier::Exact
                } else if offset == 0 {
                    Tier::Prefix
                } else if !text[p - 1].is_ascii_alphanumeric() {
                    Tier::WordStart
                } else {
                    Tier::Substring
                };
                (tier, field)
            };
            match &mut current {
                Some((i, best)) if *i == at => *best = (*best).min(how),
                _ => {
                    if let Some((i, best)) = current.take() {
                        each(i, best);
                    }
                    if !whole && !words.iter().all(|w| self.file(at).contains(w)) {
                        continue;
                    }
                    current = Some((at, how));
                }
            }
        }
        if let Some((i, best)) = current {
            each(i, best);
        }
    }
}

/// A row's place in its group: whether it opens only as its bytes (those
/// with a view of their own first), tier, field, the name's length, the
/// name and the ResRef, and the type's extension (the order [`rank`]
/// sorts by).
type Rank<'a> = (bool, Tier, Field, usize, &'a str, &'a str, &'a str);

/// The entries of `part` (of `within`, where given: those an earlier,
/// shorter query found) that are of the query's type and hold every word.
pub fn matches(part: &Part, within: Option<&[u32]>, q: &Query) -> Vec<u32> {
    matches_with_scores(part, within, q).0
}

/// Keep all matches for the next keystroke and rank just the visible rows.
/// The two operations share the file scores from a single search.
pub fn ranked_matches(
    part: &Part,
    within: Option<&[u32]>,
    q: &Query,
    most: usize,
) -> (Vec<u32>, Vec<u32>) {
    let (all, scores) = matches_with_scores(part, within, q);
    let best = rank_with_scores(part, &all, q, most, scores);
    (all, best)
}

type MatchScores = (Vec<u32>, Option<Vec<Option<(Tier, Field)>>>);

fn matches_with_scores(part: &Part, within: Option<&[u32]>, q: &Query) -> MatchScores {
    if let Some(within) = within {
        let found = within.iter().copied().filter(|&i| part.finds(i as usize, q)).collect();
        return (found, None);
    }
    match part.file_scores(q) {
        // (One word: the file names searched at once, the names one by one.)
        Some(files) => {
            let typed = |i: usize| q.restype.is_none_or(|t| part.entries[i].key.restype == t);
            let found = (0..part.entries.len())
                .filter(|&i| {
                    typed(i) && (files[i].is_some() || part.name_fold(i).contains(q.text.as_str()))
                })
                .map(|i| i as u32)
                .collect();
            (found, Some(files))
        }
        None => {
            let found =
                (0..part.entries.len() as u32).filter(|&i| part.finds(i as usize, q)).collect();
            (found, None)
        }
    }
}

/// The best `most` of `found` (indices into `part`, all of which match),
/// sorted by match quality. Only the top results are sorted.
pub fn rank(part: &Part, found: &[u32], q: &Query, most: usize) -> Vec<u32> {
    rank_with_scores(part, found, q, most, None)
}

fn rank_with_scores(
    part: &Part,
    found: &[u32],
    q: &Query,
    most: usize,
    pre_files: Option<Vec<Option<(Tier, Field)>>>,
) -> Vec<u32> {
    if most == 0 {
        return Vec::new();
    }
    // (One word, and many found: the file names' tiers from one search.)
    let files = if found.len() > 256 { pre_files.or_else(|| part.file_scores(q)) } else { None };
    let mut ranked: Vec<(Rank<'_>, u32)> = found
        .iter()
        .map(|&i| {
            let at = i as usize;
            let e = &part.entries[at];
            let (tier, field) = match &files {
                Some(files) => {
                    let name = part.name_fold(at);
                    let by_name = (!name.is_empty())
                        .then(|| tier_of(name, &q.text).map(|t| (t, Field::Name)))
                        .flatten();
                    match (by_name, files[at]) {
                        (Some(a), Some(b)) => a.min(b),
                        (Some(a), None) | (None, Some(a)) => a,
                        (None, None) => part.score(at, q),
                    }
                }
                None => part.score(at, q),
            };
            let name = match part.name_fold(at) {
                "" => part.resref(at),
                name => name,
            };
            let ext = e.key.restype.extension().unwrap_or_default();
            ((!e.viewed, tier, field, name.chars().count(), name, part.resref(at), ext), i)
        })
        .collect();
    if ranked.len() > most {
        ranked.select_nth_unstable_by(most - 1, |a, b| a.0.cmp(&b.0));
        ranked.truncate(most);
    }
    ranked.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    ranked.into_iter().map(|(_, i)| i).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn key(name: &str, t: ResType) -> ResKey {
        ResKey::parse(name, t).unwrap()
    }

    /// A part of these resources, each with its name where given.
    fn part(list: &[(&str, ResType, Option<&str>)]) -> Part {
        let keys = list.iter().map(|(n, t, _)| (key(n, *t), 0)).collect();
        let mut part = Part::new(keys, vec![Arc::from("Game")], |key| key.restype != ResType::NCS);
        for (n, t, shown) in list {
            let at = part.position(&key(n, *t)).unwrap();
            part.set_name(at, shown.map(str::to_string));
        }
        part
    }

    /// The names of the best of `part` for `typed`, in order.
    fn ranked(part: &Part, typed: &str) -> Vec<String> {
        let q = Query::new(typed);
        let (_, best) = ranked_matches(part, None, &q, MOST);
        best.iter().map(|&i| part.shown(i as usize)).collect()
    }

    #[test]
    fn tiers_go_exact_prefix_word_start_substring() {
        assert_eq!(tier_of("formosa", "formosa"), Some(Tier::Exact));
        assert_eq!(tier_of("formosa_9", "formosa"), Some(Tier::Prefix));
        assert_eq!(tier_of("m1q3_formosa_9", "formosa"), Some(Tier::WordStart));
        assert_eq!(tier_of("the formosa", "formosa"), Some(Tier::WordStart));
        assert_eq!(tier_of("informosa", "formosa"), Some(Tier::Substring));
        // (A later word start counts where an earlier match is inside a word.)
        assert_eq!(tier_of("xformosa formosa", "formosa"), Some(Tier::WordStart));
        assert_eq!(tier_of("formosa", "formosb"), None);
        assert_eq!(tier_of("formosa", ""), None);
        assert!(Tier::Exact < Tier::Prefix && Tier::Prefix < Tier::WordStart);
        assert!(Tier::WordStart < Tier::Substring && Tier::Substring < Tier::Scattered);
        assert!(Tier::Scattered < Tier::WithMenu);
    }

    #[test]
    fn rows_rank_by_tier_then_name_before_resref_then_length() {
        let entries = part(&[
            ("informosa", ResType::NSS, None),
            ("m1q3_formosa_9", ResType::ARE, Some("Port of Formosa")),
            ("formosa_inn", ResType::ARE, None),
            ("formosa", ResType::DLG, None),
            ("abc", ResType::ARE, Some("Formosa Bay")),
            ("formosa_bay", ResType::UTC, Some("Sailor")),
            ("x", ResType::UTP, Some("Formosas")),
        ]);
        assert_eq!(
            ranked(&entries, "Formosa"),
            [
                // Exact (on the ResRef: no name equals it).
                "formosa.dlg",
                // Prefix: on a name, the shorter first, then on ResRefs.
                "Formosas",
                "Formosa Bay",
                "Sailor",
                "formosa_inn.are",
                // Word start ("Port of Formosa" by its name).
                "Port of Formosa",
                // Substring.
                "informosa.nss",
            ]
        );
    }

    #[test]
    fn a_name_match_comes_before_a_resref_match_of_one_tier() {
        let entries =
            part(&[("gate", ResType::UTD, Some("Door")), ("door", ResType::UTD, Some("Old"))]);
        // ("door" is a ResRef's exact match, and the other's name's.)
        assert_eq!(ranked(&entries, "door"), ["Door", "Old"]);
    }

    #[test]
    fn words_apart_rank_after_the_whole_and_find_across_fields() {
        let entries = part(&[
            ("sword01", ResType::UTI, Some("Iron Sword")),
            ("iron_sword", ResType::UTI, None),
            ("ironsword", ResType::UTI, Some("Plain")),
        ]);
        // ("Iron Sword" whole; then every word apart: the shorter first.)
        assert_eq!(ranked(&entries, "iron sword"), ["Iron Sword", "Plain", "iron_sword.uti"]);
        // (Apart all three, the name's match first.)
        assert_eq!(ranked(&entries, "sword iron"), ["Iron Sword", "Plain", "iron_sword.uti"]);
        // (Every word, one in the name and one in the ResRef.)
        assert_eq!(ranked(&entries, "plain ironsw"), ["Plain"]);
    }

    #[test]
    fn case_accents_and_other_scripts_fold() {
        let entries = part(&[
            ("a1", ResType::ARE, Some("Árbol Seco")),
            ("a2", ResType::ARE, Some("Деревня Колдуна")),
            ("a3", ResType::ARE, Some("Ёлка")),
        ]);
        assert_eq!(ranked(&entries, "arbol"), ["Árbol Seco"]);
        assert_eq!(ranked(&entries, "ARBOL SECO"), ["Árbol Seco"]);
        assert_eq!(ranked(&entries, "деревня"), ["Деревня Колдуна"]);
        assert_eq!(ranked(&entries, "КОЛДУНА"), ["Деревня Колдуна"]);
        assert_eq!(ranked(&entries, "елка"), ["Ёлка"]);
        // ResRefs are ASCII, typed in either case.
        assert_eq!(ranked(&entries, "A2"), ["Деревня Колдуна"]);
    }

    #[test]
    fn spaces_and_long_queries() {
        let entries = part(&[("inn", ResType::ARE, Some("The Inn"))]);
        let (only, typed) = parse("    ");
        assert!(!only && typed.is_empty());
        assert!(Needle::new(typed).is_empty());
        let long = "inn ".repeat(2000);
        assert_eq!(ranked(&entries, &long), ["The Inn"]);
        let longer = "x".repeat(10_000);
        assert!(ranked(&entries, &longer).is_empty());
    }

    #[test]
    fn a_greater_than_sign_looks_among_the_commands() {
        assert_eq!(parse(">build"), (true, "build"));
        assert_eq!(parse("  > build mod "), (true, "build mod"));
        assert_eq!(parse(">"), (true, ""));
        assert_eq!(parse("build"), (false, "build"));
        assert_eq!(parse("a>b"), (false, "a>b"));
    }

    #[test]
    fn no_more_than_the_most_are_ranked_and_they_are_the_best() {
        let names: Vec<String> = (0..500).map(|i| format!("zz_tree{i:03}")).collect();
        let mut list: Vec<(&str, ResType, Option<&str>)> =
            names.iter().map(|n| (n.as_str(), ResType::UTP, None)).collect();
        list.push(("tree", ResType::UTP, None));
        let entries = part(&list);
        let q = Query::new("tree");
        let found = matches(&entries, None, &q);
        assert_eq!(found.len(), 501);
        let best = rank(&entries, &found, &q, MOST);
        assert_eq!(best.len(), MOST);
        assert_eq!(entries.shown(best[0] as usize), "tree.utp");
        // (Then word starts, alphabetical: zz_tree000, 001...)
        assert_eq!(entries.shown(best[1] as usize), "zz_tree000.utp");
        assert_eq!(entries.shown(best[MOST - 1] as usize), "zz_tree048.utp");
        assert!(rank(&entries, &found, &q, 0).is_empty());
    }

    #[test]
    fn narrowing_from_an_earlier_query_finds_the_same() {
        let entries = part(&[
            ("formosa", ResType::ARE, None),
            ("form", ResType::NSS, None),
            ("fort", ResType::ARE, None),
            ("formula", ResType::NCS, None),
            ("deform", ResType::ARE, None),
        ]);
        let short = matches(&entries, None, &Query::new("for"));
        // (A type's word too: its extension is part of the file's name.)
        for longer in ["form", "form a", "form are", "for .ncs", "for n", "for nss"] {
            let long = Query::new(longer);
            let narrowed = matches(&entries, Some(&short), &long);
            assert_eq!(narrowed, matches(&entries, None, &long), "{longer}");
        }
    }

    /// The load order's search (one text, looked through at once) finds
    /// and ranks as the module's does, entry by entry, file names and
    /// types too.
    #[test]
    fn the_load_order_s_search_ranks_as_the_rule_does() {
        let names = [
            "formosa",
            "formosa_inn",
            "m1q3_formosa_9",
            "informosa",
            "xformosa_formosa",
            "zz_tree000",
            "tree",
            "nw_c2_default1",
            "a_b",
            "ab",
            "b_a",
            "deform",
            "nss_tool",
        ];
        let mut list = Vec::new();
        for n in names {
            for t in [ResType::NSS, ResType::NCS, ResType::UTP, ResType::TGA] {
                list.push((n, t, None));
            }
        }
        let game = part(&list);
        let typed = [
            "formosa",
            "for",
            "a",
            "b a",
            "tree",
            "nw c2",
            "zzz",
            "o",
            "ab",
            "formosa nss",
            ".ncs",
            "a.n",
            "default1.nss",
            "nss",
            "nss_tool.ncs",
            "tree tga",
            "s",
        ];
        for typed in typed {
            let q = Query::new(typed);
            let found = matches(&game, None, &q);
            // (All of them: a word's start later in a ResRef, as in
            // `xformosa_formosa`, ranks above a plain substring.)
            let all = game.entries.len();
            let by_rule = rank(&game, &found, &q, all);
            let (count, best) = game.find(&q, &[], all);
            assert_eq!(count, found.len(), "{typed}");
            assert_eq!(best, by_rule, "{typed}");
        }
        // (Those with a view of their own first, whatever their match: a
        // compiled script after every source, blueprint and texture (a
        // picture's viewer since M5's W6), in the match's order among
        // themselves.)
        let (_, best) = game.find(&Query::new("tree"), &[], 8);
        let files: Vec<&str> = best.iter().map(|&i| game.file(i as usize)).collect();
        let order = [
            "tree.nss",
            "tree.tga",
            "tree.utp",
            "zz_tree000.nss",
            "zz_tree000.tga",
            "zz_tree000.utp",
            "tree.ncs",
            "zz_tree000.ncs",
        ];
        assert_eq!(files, order);
        // (Hidden: the module has it.)
        let at = game.position(&key("tree", ResType::NSS)).unwrap();
        let mut hidden = vec![0u64; all_words(&game)];
        hidden[at / 64] |= 1 << (at % 64);
        let (count, best) = game.find(&Query::new("tree"), &hidden, 4);
        assert_eq!(count, 7, "eight less the one hidden");
        assert!(!best.contains(&(at as u32)));
    }

    fn all_words(part: &Part) -> usize {
        part.entries.len().div_ceil(64)
    }

    /// A file's name is found with its extension (`hello.nss`), and a
    /// last word naming a type narrows to it (`hello nss`, `.utc`): a file
    /// name's match ranks after a name's and a ResRef's of its tier.
    #[test]
    fn a_file_name_and_a_type_are_found() {
        let p = part(&[
            ("hello", ResType::NSS, None),
            ("hello", ResType::NCS, None),
            ("guard", ResType::UTC, Some("Guard")),
            ("hello_x", ResType::UTC, Some("Hello")),
        ]);
        assert_eq!(ranked(&p, "hello.nss"), ["hello.nss"]);
        assert_eq!(ranked(&p, "hello nss"), ["hello.nss"]);
        assert_eq!(ranked(&p, "hello .ncs"), ["hello.ncs"]);
        assert_eq!(ranked(&p, ".utc"), ["Guard", "Hello"]);
        assert_eq!(ranked(&p, "HELLO.NSS"), ["hello.nss"]);
        // (Its name equal: before a ResRef's equal, one with a view of its
        // own before a compiled script.)
        assert_eq!(ranked(&p, "hello"), ["Hello", "hello.nss", "hello.ncs"]);
        // (`nss` alone is a word, not a type: the file names that hold it.)
        assert_eq!(ranked(&p, "nss"), ["hello.nss"]);
        let q = Query::new("hello nss");
        assert_eq!((q.restype, q.text.as_str()), (Some(ResType::NSS), "hello"));
        let q = Query::new("hello zzz");
        assert_eq!((q.restype, q.text.as_str()), (None, "hello zzz"));
    }

    /// Against the Module panel's Filter (`tree.rs`: every word in the
    /// key's text, `hello.nss`, or the name) and the Resources panel's
    /// search (every word in the ResRef), case by case: what either finds,
    /// Quick Open finds; beyond them, a last word naming a type narrows.
    #[test]
    fn it_finds_what_the_module_and_resources_panels_find() {
        let p = part(&[
            ("hello", ResType::NSS, None),
            ("hello", ResType::NCS, None),
            ("inn", ResType::ARE, Some("The Inn")),
            ("cre_guard", ResType::UTC, Some("Guard Captain")),
        ]);
        let tree = |q: &str, i: usize| {
            let k = p.entries[i].key;
            let name = p.name(i).map(fold).unwrap_or_default();
            Needle::new(q).finds_in(&[&k.to_string().to_ascii_lowercase(), &name])
        };
        let resources =
            |q: &str, i: usize| Needle::new(q).finds(&p.entries[i].key.resref.to_string());
        let quick = |q: &str, i: usize| p.finds(i, &Query::new(q));
        // (What is typed, the file, and whether the Filter, the Resources
        // panel and Quick Open find it.)
        let cases: [(&str, &str, bool, bool, bool); 16] = [
            ("hello", "hello.nss", true, true, true),
            ("hello.nss", "hello.nss", true, false, true),
            ("HELLO.NSS", "hello.nss", true, false, true),
            ("hello nss", "hello.nss", true, false, true),
            ("hello nss", "hello.ncs", false, false, false),
            ("hello ncs", "hello.ncs", true, false, true),
            (".ncs", "hello.ncs", true, false, true),
            (".ncs", "hello.nss", false, false, false),
            ("nss", "hello.nss", true, false, true),
            ("the inn", "inn.are", true, false, true),
            ("inn", "inn.are", true, true, true),
            ("captain", "cre_guard.utc", true, false, true),
            ("guard captain", "cre_guard.utc", true, false, true),
            ("cre guard", "cre_guard.utc", true, true, true),
            ("utc", "cre_guard.utc", true, false, true),
            ("zzz", "inn.are", false, false, false),
        ];
        for (q, file, in_tree, in_resources, in_quick) in cases {
            let i = (0..p.entries.len()).find(|&i| p.file(i) == file).unwrap();
            assert_eq!(tree(q, i), in_tree, "the Filter, {q:?} on {file}");
            assert_eq!(resources(q, i), in_resources, "the Resources panel, {q:?} on {file}");
            assert_eq!(quick(q, i), in_quick, "Quick Open, {q:?} on {file}");
            assert!(!(in_tree || in_resources) || in_quick, "{q:?} on {file}: found by a panel");
        }
    }
    /// An entry is small: the load order's hundreds of thousands are held
    /// while a module stays open.
    #[test]
    fn an_entry_is_small() {
        assert!(std::mem::size_of::<Entry>() <= 40, "{}", std::mem::size_of::<Entry>());
    }
}
