//! The tags of a module's objects, as `GetObjectByTag` sees them: each
//! area's and each placed object's (a static placeable's too: the server
//! keeps it as an object, `engine_static_placeables`). A tag on two
//! objects gives a script one of them (the one placed later, of two in an
//! area), so a copy pasted with its original's tag takes its place.
//!
//! What a paste or a copy made twice ([`clashes`]), a tag of the module's
//! own made from another (`TAG_2`, [`retag`]), and a store's tag from the
//! project's pattern ([`store_tag`]).

use std::collections::{HashMap, HashSet};

use mg_core::{ResRef, ResType};
use mg_gff::Struct;
use mg_resman::ResKey;
use mg_rules::ObjectKind;

use crate::Module;
use crate::project_file::{PasteWarning, Scope, TagRules};

/// The longest tag Aurora takes.
pub const MAX_TAG: usize = 32;

/// An object with a tag: an area, or an object placed in one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Tagged {
    Area(ResRef),
    Object { area: ResRef, kind: ObjectKind, index: usize },
}

impl Tagged {
    /// The resource it is in: the area's ARE, or its GIT.
    pub fn key(self) -> ResKey {
        match self {
            Tagged::Area(area) => ResKey::new(area, ResType::ARE),
            Tagged::Object { area, .. } => ResKey::new(area, ResType::GIT),
        }
    }

    /// The area it is (an area's own tag) or is placed in.
    pub fn area(self) -> ResRef {
        match self {
            Tagged::Area(area) | Tagged::Object { area, .. } => area,
        }
    }

    /// In a few words: `area inn`, `placeable 3 in inn`.
    pub fn describe(self) -> String {
        match self {
            Tagged::Area(area) => format!("area {area}"),
            Tagged::Object { area, kind, index } => {
                format!("{} {index} in {area}", format!("{kind:?}").to_lowercase())
            }
        }
    }
}

/// The module's objects by tag.
#[derive(Debug, Clone, Default)]
pub struct TagIndex {
    by_tag: HashMap<Vec<u8>, Vec<Tagged>>,
}

impl TagIndex {
    /// An area's own tag (from its ARE's root).
    pub fn add_area(&mut self, area: ResRef, are: &Struct) {
        if let Some(tag) = are.string("Tag").filter(|t| !t.is_empty()) {
            self.by_tag.entry(tag.to_vec()).or_default().push(Tagged::Area(area));
        }
    }

    /// The objects placed in an area (from its GIT's root).
    pub fn add_git(&mut self, area: ResRef, git: &Struct) {
        for kind in ObjectKind::ALL {
            for (index, o) in git.list(kind.list()).unwrap_or(&[]).iter().enumerate() {
                if let Some(tag) = o.string("Tag").filter(|t| !t.is_empty()) {
                    let at = Tagged::Object { area, kind, index };
                    self.by_tag.entry(tag.to_vec()).or_default().push(at);
                }
            }
        }
    }

    /// Every area's and placed object's tag in the module as saved.
    pub fn of_module(m: &Module) -> TagIndex {
        let mut index = TagIndex::default();
        let mut keys: Vec<ResKey> = m
            .keys()
            .filter(|k| matches!(k.restype, ResType::ARE | ResType::GIT))
            .copied()
            .collect();
        keys.sort();
        for key in keys {
            let Some(Ok(g)) = m.gff(&key) else { continue };
            match key.restype {
                ResType::ARE => index.add_area(key.resref, &g.root),
                _ => index.add_git(key.resref, &g.root),
            }
        }
        index
    }

    /// Another index's objects added after this one's (a tag's places in
    /// the order the two have them).
    pub fn absorb(&mut self, other: &TagIndex) {
        for (tag, places) in &other.by_tag {
            self.by_tag.entry(tag.clone()).or_default().extend_from_slice(places);
        }
    }

    /// The objects with the tag (exactly so: the game's lookups compare
    /// tags as they are).
    pub fn places(&self, tag: &[u8]) -> &[Tagged] {
        self.by_tag.get(tag).map_or(&[], Vec::as_slice)
    }

    pub fn count(&self, tag: &[u8]) -> usize {
        self.places(tag).len()
    }

    /// The tags of the objects `keep` takes (a kind's: a tag picker's
    /// list), each once.
    pub fn tags_where(&self, keep: impl Fn(Tagged) -> bool) -> Vec<&[u8]> {
        let mut out: Vec<&[u8]> = (self.by_tag.iter())
            .filter(|(_, places)| places.iter().any(|p| keep(*p)))
            .map(|(tag, _)| tag.as_slice())
            .collect();
        out.sort_unstable();
        out
    }

    /// The objects with the tag in one area (the area itself among them).
    pub fn count_in(&self, tag: &[u8], area: ResRef) -> usize {
        self.places(tag).iter().filter(|p| p.area() == area).count()
    }

    /// The tags on more than one object, in order.
    pub fn duplicates(&self) -> Vec<(&[u8], &[Tagged])> {
        let mut out: Vec<(&[u8], &[Tagged])> = self
            .by_tag
            .iter()
            .filter(|(_, at)| at.len() > 1)
            .map(|(t, at)| (t.as_slice(), at.as_slice()))
            .collect();
        out.sort();
        out
    }

    /// The tags on more than one object of one area, by area, in order:
    /// each tag's places in that area.
    pub fn duplicates_in_areas(&self) -> Vec<(&[u8], Vec<Tagged>)> {
        let mut out = Vec::new();
        for (tag, places) in self.duplicates() {
            let mut areas: Vec<ResRef> = places.iter().map(|p| p.area()).collect();
            areas.sort();
            areas.dedup();
            for area in areas {
                let here: Vec<Tagged> =
                    places.iter().copied().filter(|p| p.area() == area).collect();
                if here.len() > 1 {
                    out.push((tag, here));
                }
            }
        }
        out
    }

    /// The tags the project wants unique that are not (`[tags] unique`:
    /// on more than one object of the module; `unique_in_area`: of one
    /// area, each area's said apart), in order.
    pub fn breaches<'a>(&'a self, rules: &'a TagRules) -> Vec<Breach<'a>> {
        if !rules.any_unique() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for (tag, places) in self.duplicates() {
            let text = String::from_utf8_lossy(tag);
            if let Some((pattern, Scope::Module)) = rules.unique_for(&text) {
                out.push(Breach { tag, pattern, scope: Scope::Module, places: places.to_vec() });
            }
        }
        for (tag, places) in self.duplicates_in_areas() {
            let text = String::from_utf8_lossy(tag);
            if let Some((pattern, Scope::Area)) = rules.unique_for(&text) {
                out.push(Breach { tag, pattern, scope: Scope::Area, places });
            }
        }
        out.sort_by(|a, b| (a.tag, &a.places).cmp(&(b.tag, &b.places)));
        out
    }
}

/// Read-only tag multiplicity lookup, implemented by both [`TagIndex`]
/// and [`TagView`].
pub trait TagCounts {
    fn count(&self, tag: &[u8]) -> usize;
    fn count_in(&self, tag: &[u8], area: ResRef) -> usize;
}

impl TagCounts for TagIndex {
    fn count(&self, tag: &[u8]) -> usize {
        TagIndex::count(self, tag)
    }

    fn count_in(&self, tag: &[u8], area: ResRef) -> usize {
        TagIndex::count_in(self, tag, area)
    }
}

/// Borrowed view of cached untouched areas (`base`) combined with
/// unsaved open editor documents (`overlay`), avoiding cloning the
/// whole-module index when querying counts.
#[derive(Debug, Clone)]
pub struct TagView<'a> {
    base: &'a TagIndex,
    overlay: TagIndex,
}

impl TagView<'_> {
    pub fn count(&self, tag: &[u8]) -> usize {
        self.base.count(tag) + self.overlay.count(tag)
    }

    pub fn count_in(&self, tag: &[u8], area: ResRef) -> usize {
        self.base.count_in(tag, area) + self.overlay.count_in(tag, area)
    }

    /// [`TagIndex::tags_where`] of both, sorted, each tag once.
    pub fn tags_where(&self, keep: impl Fn(Tagged) -> bool) -> Vec<&[u8]> {
        let mut out = self.base.tags_where(&keep);
        out.extend(self.overlay.tags_where(&keep));
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Materializes a standalone [`TagIndex`] with places ordered identically
    /// to [`TagIndex::of_module`].
    pub fn to_index(&self) -> TagIndex {
        let mut out = self.base.clone();
        for (tag, places) in &self.overlay.by_tag {
            use std::collections::hash_map::Entry;
            match out.by_tag.entry(tag.clone()) {
                Entry::Vacant(v) => {
                    v.insert(places.clone());
                }
                Entry::Occupied(mut o) => {
                    let list = o.get_mut();
                    list.extend_from_slice(places);
                    list.sort_by_key(|p| (p.area(), *p));
                }
            }
        }
        out
    }
}

impl TagCounts for TagView<'_> {
    fn count(&self, tag: &[u8]) -> usize {
        TagView::count(self, tag)
    }

    fn count_in(&self, tag: &[u8], area: ResRef) -> usize {
        TagView::count_in(self, tag, area)
    }
}

/// The module's tags kept area by area, so that a paste in a persistent
/// world of hundreds of areas doesn't parse every area not open again:
/// an area's ARE or GIT is read once for each copy of its bytes the
/// module holds (another once it is set again: [`Module::shared`]).
/// Documents an editor holds (`loaded`, which may differ from the
/// module's bytes) are read from there each time, as they cost no parse.
#[derive(Debug, Default)]
pub struct TagCache {
    parts: HashMap<ResKey, (std::sync::Arc<[u8]>, TagIndex)>,
    base: Option<TagIndex>,
    /// How many resources were parsed for their tags (for tests).
    pub parsed: usize,
}

impl TagCache {
    /// Borrowed view of every area's and placed object's tag in the module
    /// as it is now: `loaded` gives the documents an editor holds (unsaved
    /// edits in them), the module's cached bytes the others'.
    pub fn view<'a, 'b>(
        &'a mut self,
        m: &Module,
        loaded: impl Fn(&ResKey) -> Option<&'b Struct>,
    ) -> TagView<'a> {
        let mut keys: Vec<ResKey> = m
            .keys()
            .filter(|k| matches!(k.restype, ResType::ARE | ResType::GIT))
            .copied()
            .collect();
        keys.sort();
        // (Those gone, or held by an editor now, are let go.)
        let before_parts = self.parts.len();
        self.parts.retain(|k, _| m.contains(k) && loaded(k).is_none());
        let mut dirty = self.parts.len() != before_parts;
        let mut overlay = TagIndex::default();
        let add = |key: ResKey, index: &mut TagIndex, root: &Struct| match key.restype {
            ResType::ARE => index.add_area(key.resref, root),
            _ => index.add_git(key.resref, root),
        };
        let mut base_keys = Vec::new();
        for key in keys {
            if let Some(root) = loaded(&key) {
                add(key, &mut overlay, root);
                continue;
            }
            let Some(bytes) = m.shared(&key) else { continue };
            let kept = self.parts.get(&key).filter(|(b, _)| std::sync::Arc::ptr_eq(b, bytes));
            if kept.is_none() {
                self.parsed += 1;
                let mut part = TagIndex::default();
                if let Ok(g) = mg_gff::Gff::read(bytes) {
                    add(key, &mut part, &g.root);
                }
                self.parts.insert(key, (bytes.clone(), part));
                dirty = true;
            }
            base_keys.push(key);
        }
        if dirty || self.base.is_none() {
            let mut base = TagIndex::default();
            for key in base_keys {
                base.absorb(&self.parts[&key].1);
            }
            self.base = Some(base);
        }
        TagView { base: self.base.as_ref().expect("built"), overlay }
    }

    /// Every area's and placed object's tag in the module as it is now:
    /// `loaded` gives the documents an editor holds (unsaved edits in
    /// them), the module's bytes the others'.
    pub fn index<'a>(
        &mut self,
        m: &Module,
        loaded: impl Fn(&ResKey) -> Option<&'a Struct>,
    ) -> TagIndex {
        self.view(m, loaded).to_index()
    }
}

/// A tag the project wants unique on more than one object (of the
/// module, or of one area): [`TagIndex::breaches`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Breach<'a> {
    pub tag: &'a [u8],
    /// The project's pattern that wants it unique.
    pub pattern: &'a str,
    pub scope: Scope,
    /// Its places (of the area, for [`Scope::Area`]), in order.
    pub places: Vec<Tagged>,
}

/// A tag a paste or a copy put on more than one object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clash {
    /// The tag for people, read as UTF-8 (a caller that knows the
    /// module's codepage reads `raw` with it, and says that).
    pub tag: String,
    /// The tag as the module has it, in its codepage: what an object's
    /// tag, or a script's string, is compared with. `tag` is not: a tag
    /// with a letter outside ASCII (`Señor`) reads otherwise in UTF-8.
    pub raw: Vec<u8>,
    /// How many objects of the module have it now (of `area`, where the
    /// project wants it unique in each area).
    pub count: usize,
    /// The project's pattern it matches, of those that must be unique.
    pub unique: Option<String>,
    /// The area it is twice in, where the project wants it unique in each
    /// area (`unique_in_area`) and counts it there.
    pub area: Option<ResRef>,
}

impl Clash {
    /// "TAG is now on two objects", for people.
    pub fn sentence(&self) -> String {
        let n = match self.count {
            2 => "two".to_string(),
            3 => "three".to_string(),
            n => n.to_string(),
        };
        match (&self.unique, self.area) {
            (Some(p), Some(area)) => format!(
                "{} is now on {n} objects in {area} (the project wants {p} unique in each area)",
                self.tag
            ),
            (Some(p), None) => {
                format!("{} is now on {n} objects (the project wants {p} unique)", self.tag)
            }
            (None, _) => format!("{} is now on {n} objects", self.tag),
        }
    }
}

/// An object just pasted or copied, as [`clashes`] weighs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MadeTag<'a> {
    pub tag: &'a [u8],
    /// The area it is (an area copied) or was made in.
    pub area: ResRef,
    /// A builder set the tag ([`is_custom_tag`]).
    pub custom: bool,
    /// A static placeable: scenery, never warned of.
    pub is_static: bool,
}

/// Whether a builder set an object's tag: it isn't its blueprint's own
/// (`blueprint`: the one its `TemplateResRef` names, as found in the
/// module, its haks or the game), or the blueprint isn't found (an area,
/// which has none, too).
pub fn is_custom_tag(object: &Struct, blueprint: Option<&Struct>) -> bool {
    blueprint.is_none_or(|b| {
        b.string("Tag").unwrap_or_default() != object.string("Tag").unwrap_or_default()
    })
}

/// What a made object's tag is to [`clashes`]: its tag, whether a builder
/// set it (against `blueprint`, the one it names as the module, its haks
/// or the game have it: [`is_custom_tag`]), and whether it is a static
/// placeable. `kind`: the kind of object placed (none: an area, whose own
/// tag is always set by a builder); `area`: the area it is (or is in).
pub fn weigh<'a>(
    object: &'a Struct,
    kind: Option<ObjectKind>,
    blueprint: Option<&Struct>,
    area: ResRef,
) -> Option<MadeTag<'a>> {
    let tag = object.string("Tag")?;
    let is_static =
        kind == Some(ObjectKind::Placeable) && object.integer("Static").unwrap_or(0) != 0;
    let custom = is_custom_tag(object, blueprint);
    Some(MadeTag { tag, area, custom, is_static })
}

/// The tags of `made` (those just pasted or copied) that are now on more
/// than one object of `index` (which has them), as `warning` says to warn
/// of them (the project's rule or the builder's option,
/// [`TagRules::paste_warning_or`]; `custom`: tags a builder set and those
/// that must be unique). A static placeable's never. A tag the project
/// wants unique in each area (`unique_in_area`) is counted in the area it
/// was made in: other areas' are as meant, and said only where the
/// project warns of any tag made twice ([`PasteWarning::Any`]), as any
/// other tag on several objects.
pub fn clashes(
    index: &(impl TagCounts + ?Sized),
    made: &[MadeTag],
    rules: &TagRules,
    warning: PasteWarning,
) -> Vec<Clash> {
    if warning == PasteWarning::Off {
        return Vec::new();
    }
    let mut seen: HashSet<(&[u8], Option<ResRef>)> = HashSet::new();
    let mut out = Vec::new();
    for m in made {
        let tag = m.tag;
        if tag.is_empty() || m.is_static || index.count(tag) < 2 {
            continue;
        }
        let text = String::from_utf8_lossy(tag).into_owned();
        let mut rule = rules.unique_for(&text);
        let (count, area) = match rule {
            // (Once in its area, but on other areas' objects too: as
            // meant, but where the project warns of any tag made twice.)
            Some((_, Scope::Area))
                if warning == PasteWarning::Any && index.count_in(tag, m.area) < 2 =>
            {
                rule = None;
                (index.count(tag), None)
            }
            Some((_, Scope::Area)) => (index.count_in(tag, m.area), Some(m.area)),
            _ => (index.count(tag), None),
        };
        if count < 2 || seen.contains(&(tag, area)) {
            continue;
        }
        let unique = rule.map(|(p, _)| p.to_string());
        let warned = match warning {
            PasteWarning::Any => true,
            PasteWarning::Custom => m.custom || unique.is_some(),
            PasteWarning::Unique => unique.is_some(),
            PasteWarning::Off => false,
        };
        if warned {
            seen.insert((tag, area));
            out.push(Clash { tag: text, raw: tag.to_vec(), count, unique, area });
        }
    }
    out
}

/// A tag of `tag`'s with a number, `TAG_2`, `TAG_3`… (one ending in
/// `_N` counts on from N), the first `taken` says no object has, within
/// [`MAX_TAG`] characters.
pub fn retag(tag: &str, taken: &dyn Fn(&str) -> bool) -> String {
    // (A number's width kept: `Patrol_01`, as Create Set numbers, goes on
    // to `Patrol_02`.)
    let (stem, from, width) = match tag.rsplit_once('_') {
        Some((stem, n))
            if !stem.is_empty() && !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) =>
        {
            match n.parse::<u32>().ok().and_then(|v| v.checked_add(1)) {
                Some(next) => (stem, next, n.len()),
                None => (stem, 2, 1),
            }
        }
        _ => (tag, 2, 1),
    };
    let min_stem = stem.chars().next().map_or(0, char::len_utf8);
    let max_width = MAX_TAG.saturating_sub(1 + min_stem).max(1);
    let width = width.min(max_width).max(1);
    let search = |start: u32, w: usize| -> Option<String> {
        let limit = start.saturating_add(100_000);
        for n in start..=limit {
            let end = format!("_{n:0w$}");
            let room = MAX_TAG.saturating_sub(end.len());
            if end.len() > MAX_TAG || (!stem.is_empty() && room < min_stem) {
                break;
            }
            let mut cut = stem.len().min(room);
            while !stem.is_char_boundary(cut) {
                cut -= 1;
            }
            let candidate = format!("{}{end}", &stem[..cut]);
            if !taken(&candidate) {
                return Some(candidate);
            }
        }
        None
    };
    search(from, width).or_else(|| search(2, 1)).unwrap_or_else(|| {
        let mut cut = tag.len().min(MAX_TAG);
        while !tag.is_char_boundary(cut) {
            cut -= 1;
        }
        tag[..cut].to_string()
    })
}

/// Whether a new object's tag (its bytes, as the module has them) in
/// `area` would be another's, as the project counts it: in the area, for
/// a tag it wants unique in each area (`unique_in_area`: other areas' are
/// as meant); else in the module.
pub fn taken_in<'a>(
    index: &'a (impl TagCounts + ?Sized),
    rules: &'a TagRules,
    area: ResRef,
) -> impl Fn(&[u8]) -> bool + 'a {
    move |tag: &[u8]| match rules.unique_for(&String::from_utf8_lossy(tag)) {
        Some((_, Scope::Area)) => index.count_in(tag, area) > 0,
        _ => index.count(tag) > 0,
    }
}

/// A store's tag from the project's pattern (`{area}` the area's tag,
/// `{n}` the first number that makes it the only one), else, where the
/// tag is taken, [`retag`]ged.
pub fn store_tag(pattern: &str, area_tag: &str, taken: &dyn Fn(&str) -> bool) -> String {
    let base = pattern.replace("{area}", area_tag);
    if base.contains("{n}") {
        for n in 1u32..100_000 {
            let candidate = base.replace("{n}", &n.to_string());
            if candidate.len() > MAX_TAG {
                break; // (Too long for its number: as a pattern without one.)
            }
            if !taken(&candidate) {
                return candidate;
            }
        }
    }
    let mut tag = base.replace("{n}", "");
    let mut cut = tag.len().min(MAX_TAG);
    while !tag.is_char_boundary(cut) {
        cut -= 1;
    }
    tag.truncate(cut);
    if taken(&tag) { retag(&tag, taken) } else { tag }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project_file::Patterns;
    use mg_gff::Value;

    fn r(s: &str) -> ResRef {
        ResRef::from_str(s).unwrap()
    }

    fn tagged(tag: &str) -> Struct {
        let mut s = Struct::new(0);
        s.set("Tag", Value::String(tag.as_bytes().to_vec()));
        s
    }

    fn index() -> TagIndex {
        let mut git = Struct::new(0);
        git.set(
            "Placeable List",
            Value::List(vec![tagged("LAMP"), tagged("LAMP"), tagged(""), tagged("CHEST")]),
        );
        git.set("WaypointList", Value::List(vec![tagged("TDOD_START_KREZK"), tagged("INN")]));
        let mut i = TagIndex::default();
        i.add_git(r("inn"), &git);
        i.add_area(r("inn"), &tagged("INN"));
        i
    }

    #[test]
    fn objects_and_areas_are_found_by_their_tags() {
        let i = index();
        assert_eq!(i.count(b"LAMP"), 2);
        assert_eq!(i.count(b""), 0, "no tag is no tag");
        assert_eq!(i.count(b"lamp"), 0, "tags are compared as they are");
        assert_eq!(
            i.places(b"INN"),
            [
                Tagged::Object { area: r("inn"), kind: ObjectKind::Waypoint, index: 1 },
                Tagged::Area(r("inn"))
            ]
        );
        assert_eq!(i.places(b"INN")[0].describe(), "waypoint 1 in inn");
        let dups: Vec<&[u8]> = i.duplicates().into_iter().map(|d| d.0).collect();
        assert_eq!(dups, [&b"INN"[..], b"LAMP"]);
    }

    fn made(tag: &[u8], custom: bool, is_static: bool) -> MadeTag<'_> {
        MadeTag { tag, area: r("inn"), custom, is_static }
    }

    /// A tag with a letter outside ASCII is kept as the module has it
    /// (`Señor` in Windows-1252 is no UTF-8): what is compared with the
    /// objects' tags is its bytes, not the text made of them for people
    /// (the review of November 2026, D17).
    #[test]
    fn a_clash_keeps_its_tag_as_the_module_has_it() {
        let senor = b"Se\xF1or";
        let mut git = Struct::new(0);
        let object = |tag: &[u8]| {
            let mut s = Struct::new(0);
            s.set("Tag", Value::String(tag.to_vec()));
            s
        };
        git.set("Placeable List", Value::List(vec![object(senor), object(senor)]));
        let mut i = TagIndex::default();
        i.add_git(r("inn"), &git);
        let rules = TagRules::default();
        let got = clashes(&i, &[made(senor, true, false)], &rules, rules.paste_warning_or(true));
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].raw.as_slice(), got[0].count), (&senor[..], 2));
        assert_ne!(got[0].tag.as_bytes(), senor, "read as UTF-8, it is another text");
    }

    #[test]
    fn a_paste_says_what_it_made_twice_as_the_project_wants() {
        let i = index();
        let mut rules = TagRules::default();
        // The default: tags a builder set; a blueprint's own is quiet.
        let quiet = [made(b"LAMP", false, false), made(b"CHEST", true, false)];
        assert!(
            clashes(&i, &quiet, &rules, rules.paste_warning_or(true)).is_empty(),
            "LAMP is its blueprint's, CHEST once"
        );
        let made_custom = [made(b"LAMP", false, false), made(b"LAMP", true, false)];
        let got = clashes(&i, &made_custom, &rules, rules.paste_warning_or(true));
        let lamp =
            Clash { tag: "LAMP".into(), raw: b"LAMP".to_vec(), count: 2, unique: None, area: None };
        assert_eq!(got, [lamp]);
        assert_eq!(got[0].sentence(), "LAMP is now on two objects");
        // The builder's option off (Options › General), the project saying
        // nothing and wanting no tag unique: none.
        assert!(clashes(&i, &made_custom, &rules, rules.paste_warning_or(false)).is_empty());
        // A static placeable never.
        assert!(
            clashes(&i, &[made(b"LAMP", true, true)], &rules, rules.paste_warning_or(true))
                .is_empty()
        );
        rules.paste_warning = Some(PasteWarning::Any);
        assert_eq!(
            clashes(&i, &[made(b"LAMP", false, false)], &rules, rules.paste_warning_or(true)).len(),
            1
        );
        assert!(
            clashes(&i, &[made(b"LAMP", false, true)], &rules, rules.paste_warning_or(true))
                .is_empty()
        );
        let made: [MadeTag; 4] = [
            made(b"LAMP", false, false),
            made(b"LAMP", false, false),
            made(b"CHEST", false, false),
            made(b"TDOD_START_KREZK", false, false),
        ];
        let mut more = i.clone();
        more.add_git(r("cave"), &{
            let mut g = Struct::new(0);
            g.set("WaypointList", Value::List(vec![tagged("TDOD_START_KREZK")]));
            g
        });
        rules.unique = Patterns::new(&["TDOD_START_*"]).unwrap();
        // The unique ones always, the blueprint's own tag or not.
        rules.paste_warning = Some(PasteWarning::Custom);
        assert_eq!(clashes(&more, &made, &rules, rules.paste_warning_or(true)).len(), 1);
        rules.paste_warning = Some(PasteWarning::Unique);
        let got = clashes(&more, &made, &rules, rules.paste_warning_or(true));
        assert_eq!(got.len(), 1);
        assert_eq!(
            got[0].sentence(),
            "TDOD_START_KREZK is now on two objects (the project wants TDOD_START_* unique)"
        );
        rules.paste_warning = Some(PasteWarning::Off);
        assert!(clashes(&more, &made, &rules, rules.paste_warning_or(true)).is_empty());
    }

    /// The Domains of Dread's notes on their setup, 5: a store's tag is
    /// looked for in its own area, so another area may have one too.
    #[test]
    fn a_tag_unique_in_each_area_is_counted_in_its_own() {
        let store = |tag: &str| {
            let mut g = Struct::new(0);
            g.set("StoreList", Value::List(vec![tagged(tag)]));
            g
        };
        let mut i = index();
        i.add_git(r("cave"), &store("KZ_STORE_1"));
        i.add_git(r("mill"), &store("KZ_STORE_1"));
        let mut rules = TagRules {
            unique: Patterns::new(&["KZ_*"]).unwrap(),
            unique_in_area: Patterns::new(&["*_STORE_*"]).unwrap(),
            paste_warning: Some(PasteWarning::Unique),
        };
        assert_eq!(i.count_in(b"KZ_STORE_1", r("cave")), 1);
        // Two areas, one each: as meant, though KZ_* takes the tag in too.
        assert_eq!(rules.unique_for("KZ_STORE_1"), Some(("*_STORE_*", Scope::Area)));
        assert!(i.breaches(&rules).is_empty());
        let in_mill =
            MadeTag { tag: b"KZ_STORE_1", area: r("mill"), custom: true, is_static: false };
        assert!(clashes(&i, &[in_mill], &rules, rules.paste_warning_or(true)).is_empty());
        rules.paste_warning = Some(PasteWarning::Custom);
        assert!(
            clashes(&i, &[in_mill], &rules, rules.paste_warning_or(true)).is_empty(),
            "other areas' are as meant"
        );
        // Where the project warns of any tag made twice, it is one: said
        // as any other is (the Domains of Dread's setup on 2.1.0).
        rules.paste_warning = Some(PasteWarning::Any);
        assert_eq!(
            clashes(&i, &[in_mill], &rules, rules.paste_warning_or(true)),
            [Clash {
                tag: "KZ_STORE_1".into(),
                raw: b"KZ_STORE_1".to_vec(),
                count: 2,
                unique: None,
                area: None
            }]
        );
        // A second in the mill: said, with the area.
        i.add_git(r("mill"), &store("KZ_STORE_1"));
        let got = clashes(&i, &[in_mill, in_mill], &rules, rules.paste_warning_or(true));
        assert_eq!(
            got,
            [Clash {
                tag: "KZ_STORE_1".into(),
                raw: b"KZ_STORE_1".to_vec(),
                count: 2,
                unique: Some("*_STORE_*".into()),
                area: Some(r("mill"))
            }]
        );
        assert_eq!(
            got[0].sentence(),
            "KZ_STORE_1 is now on two objects in mill (the project wants *_STORE_* unique in each \
             area)"
        );
        let b = i.breaches(&rules);
        assert_eq!(b.len(), 1, "{b:?}");
        assert_eq!((b[0].pattern, b[0].scope), ("*_STORE_*", Scope::Area));
        let at: Vec<String> = b[0].places.iter().map(|p| p.describe()).collect();
        assert_eq!(at, ["store 0 in mill", "store 0 in mill"]);
        // Module-wide, a pattern of `unique` alone: every area's together.
        rules.unique_in_area = Patterns::default();
        let b = i.breaches(&rules);
        assert_eq!(b.len(), 1);
        assert_eq!((b[0].scope, b[0].places.len()), (Scope::Module, 3));
        let got = clashes(&i, &[in_mill], &rules, rules.paste_warning_or(true));
        assert_eq!((got[0].count, got[0].area), (3, None));
        assert!(TagIndex::default().breaches(&TagRules::default()).is_empty());
    }

    /// A paste reads the module's areas from what it kept of them: only
    /// an area whose bytes changed is parsed again, and an area an editor
    /// holds is read from its document (unsaved edits too).
    #[test]
    fn the_tag_cache_parses_only_what_changed() {
        let git = |tags: &[&str]| {
            let mut g = mg_gff::Gff::new(*b"GIT ");
            let list = tags.iter().map(|t| tagged(t)).collect();
            g.root.set("Placeable List", Value::List(list));
            g.to_bytes().unwrap()
        };
        let are = |tag: &str| {
            let mut g = mg_gff::Gff::new(*b"ARE ");
            g.root = tagged(tag);
            g.to_bytes().unwrap()
        };
        let mut m = Module::new();
        for (area, objects) in [("cave", ["LAMP", "ROCK"]), ("inn", ["LAMP", "BED"])] {
            m.set(ResKey::new(r(area), ResType::ARE), are(&area.to_uppercase()));
            m.set(ResKey::new(r(area), ResType::GIT), git(&objects));
        }
        let none = |_: &ResKey| None;
        let mut cache = TagCache::default();
        let first = cache.index(&m, none);
        assert_eq!(cache.parsed, 4);
        assert_eq!(first.count(b"LAMP"), 2);
        assert_eq!(first.places(b"LAMP"), TagIndex::of_module(&m).places(b"LAMP"), "in order");
        // Nothing changed: nothing parsed.
        assert_eq!(cache.index(&m, none).count(b"LAMP"), 2);
        assert_eq!(cache.parsed, 4);
        // One area's objects set again: that one alone.
        m.set(ResKey::new(r("inn"), ResType::GIT), git(&["BED"]));
        let after = cache.index(&m, none);
        assert_eq!(cache.parsed, 5);
        assert_eq!(after.count(b"LAMP"), 1);
        // An area an editor holds: its document, as edited.
        let held = tagged("CAVE_NOW");
        let key = ResKey::new(r("cave"), ResType::ARE);
        let got = cache.index(&m, |k: &ResKey| (*k == key).then_some(&held));
        assert_eq!((got.count(b"CAVE"), got.count(b"CAVE_NOW")), (0, 1));
        assert_eq!(cache.parsed, 5);
        // Let go again: read from the module's bytes once more.
        assert_eq!(cache.index(&m, none).count(b"CAVE"), 1);
        assert_eq!(cache.parsed, 6);
        // An area removed is gone from the index.
        m.remove(&ResKey::new(r("inn"), ResType::GIT));
        assert_eq!(cache.index(&m, none).count(b"BED"), 0);
    }

    #[test]
    fn a_retag_is_the_tag_with_the_first_free_number() {
        let taken = |t: &str| ["LAMP", "LAMP_2", "STORE_7"].contains(&t);
        assert_eq!(retag("LAMP", &taken), "LAMP_3");
        assert_eq!(retag("STORE_7", &taken), "STORE_8");
        assert_eq!(retag("CHEST", &taken), "CHEST_2");
        assert_eq!(retag("_9", &taken), "_9_2", "no stem: the whole tag is it");
        let set = |t: &str| ["Patrol_01", "Patrol_02"].contains(&t);
        assert_eq!(retag("Patrol_01", &set), "Patrol_03", "Create Set's width kept");
        assert_eq!(retag("WP_099", &set), "WP_100");
        let long = "A".repeat(40);
        let got = retag(&long, &|_| false);
        assert_eq!(got.len(), MAX_TAG);
        assert!(got.ends_with("A_2"));
        assert_eq!(retag("ÉÉÉÉÉÉÉÉÉÉÉÉÉÉÉÉ", &|_| false).len(), 32, "cut at a letter's edge");
    }

    #[test]
    fn a_store_s_tag_follows_the_pattern_and_is_the_only_one() {
        let taken = |t: &str| ["KREZK_STORE_1", "SHOP"].contains(&t);
        assert_eq!(store_tag("{area}_STORE_{n}", "KREZK", &taken), "KREZK_STORE_2");
        assert_eq!(store_tag("{area}_STORE", "KREZK", &taken), "KREZK_STORE");
        assert_eq!(store_tag("SHOP", "KREZK", &taken), "SHOP_2");
        let long = "X".repeat(40);
        assert_eq!(store_tag("{area}{n}", &long, &|_| false).len(), MAX_TAG);
        let first = "X".repeat(32);
        assert_eq!(store_tag("{area}{n}", &long, &|t| t == first), format!("{}_2", "X".repeat(30)));
    }

    /// `{n}` of a tag the project wants unique in each area is the first
    /// number free in the area; of any other tag, in the module.
    #[test]
    fn a_store_s_number_is_free_in_its_area_where_the_project_counts_it_there() {
        let store = |tags: &[&str]| {
            let mut g = Struct::new(0);
            g.set("StoreList", Value::List(tags.iter().map(|t| tagged(t)).collect()));
            g
        };
        let mut i = TagIndex::default();
        i.add_git(r("cave"), &store(&["KZ_STORE_1", "KZ_STORE_2"]));
        i.add_git(r("mill"), &store(&["KZ_STORE_1"]));
        let mut rules = TagRules {
            unique_in_area: Patterns::new(&["*_STORE_*"]).unwrap(),
            ..TagRules::default()
        };
        let taken = |area: &str| {
            let counted = taken_in(&i, &rules, r(area));
            move |t: &str| counted(t.as_bytes())
        };
        assert_eq!(store_tag("KZ_STORE_{n}", "", &taken("mill")), "KZ_STORE_2");
        assert_eq!(store_tag("KZ_STORE_{n}", "", &taken("inn")), "KZ_STORE_1", "the inn has none");
        // Unique in the module (or not named): counted in the module.
        rules.unique_in_area = Patterns::default();
        rules.unique = Patterns::new(&["KZ_*"]).unwrap();
        let counted = taken_in(&i, &rules, r("inn"));
        assert_eq!(store_tag("KZ_STORE_{n}", "", &|t| counted(t.as_bytes())), "KZ_STORE_3");
        let rules = TagRules::default();
        let counted = taken_in(&i, &rules, r("inn"));
        assert_eq!(store_tag("KZ_STORE_{n}", "", &|t| counted(t.as_bytes())), "KZ_STORE_3");
    }

    #[test]
    fn retag_handles_u32_max_long_padding_and_saturated_predicates() {
        assert_eq!(retag("foo_4294967295", &|_| false), "foo_2");
        let near_max = retag("foo_4294967294", &|t| t == "foo_4294967295");
        assert_eq!(near_max, "foo_2");

        let long_pad = format!("a_{}1", "0".repeat(30));
        let next = retag(&long_pad, &|_| false);
        assert!(next.len() <= MAX_TAG);
        assert!(next.starts_with("a_"), "stem preserved: {next}");

        let fallback = retag(&"z".repeat(40), &|_| true);
        assert_eq!(fallback.len(), MAX_TAG);
    }
}
