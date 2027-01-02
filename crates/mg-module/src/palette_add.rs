//! Add to Palette (the area viewer's context menu): a placed object made
//! into a new custom blueprint, as Aurora does it (captured:
//! `aurora_palette_add.rs`).
//!
//! - The new resref of a creature or an item is its blueprint's without a
//!   leading `nw_`, numbered as [`new_resref`] says (`nw_wswls001` →
//!   `wswls003`, `w2guard` → `w2guard002`); of a placeable, door, trigger,
//!   sound or waypoint, its blueprint's without a reserved prefix, as it
//!   is where that is free, else numbered as [`situated_resref_named`]
//!   says (`nw_waypoint001` → `waypoint001`, `mgp_utd` → `mgp_utd001`).
//! - The blueprint is the object's fields less where it stands (position,
//!   orientation, visual transforms, outlines, spawn points), with the
//!   palette category and comment of the blueprint it was placed from, and
//!   its portrait's row when that blueprint named a portrait resref.
//! - Each item it holds (inventory, equipment, store pages) becomes a new
//!   item blueprint the same way; the new blueprint holds them by resref.
//! - The placed object, and the items it holds, then name their new
//!   blueprints.

use mg_core::{ResRef, ResType};
use mg_gff::{Gff, Struct, Value};
use mg_resman::ResKey;
use mg_rules::{GameData, ObjectKind};

use crate::project_file::Naming;

/// What Add to Palette makes.
#[derive(Debug, Clone, PartialEq)]
pub struct Added {
    /// The new blueprints: the object's first, then the items it holds.
    pub blueprints: Vec<(ResKey, Gff)>,
    /// The placed object, now naming its new blueprint (and its items
    /// theirs).
    pub instance: Struct,
}

/// The first `most` characters of `text` (all of it where it has no
/// more): where a new resref's stem is cut. By characters, not bytes: a
/// resref's byte above 0x7F is written as a character of two, and a cut
/// by bytes could fall inside it.
pub fn first_chars(text: &str, most: usize) -> &str {
    text.char_indices().nth(most).map_or(text, |(at, _)| &text[..at])
}

/// A new blueprint resref for a copy of `template`, a creature's or an
/// item's, as Aurora's Add to Palette names it: the template without a
/// leading `nw_` and its trailing number (within 13 characters); from that
/// number (0 without one, standing for the bare name), the first not in
/// use (with or without the `nw_`), plus one (`nw_wswls001`, with no
/// `nw_wswls002`: `wswls003`; `w2guard`, which is there: `w2guard002`;
/// `w2guard002`: `w2guard004`), or the next free after it (captured
/// 2026-10-29 and 2026-10-30, `captures/wave2/add-palette.mod`).
pub fn new_resref(template: &str, taken: &dyn Fn(&str) -> bool) -> Option<ResRef> {
    new_resref_named(template, &Naming::default(), taken)
}

/// [`new_resref`] by a project's naming: the builder's code in the team's
/// pattern around the stem (`ab_wswls003`), the stem cut to fit.
pub fn new_resref_named(
    template: &str,
    naming: &Naming,
    taken: &dyn Fn(&str) -> bool,
) -> Option<ResRef> {
    let lower = template.to_ascii_lowercase();
    let (prefix, base) = match lower.strip_prefix("nw_") {
        Some(rest) => ("nw_", rest),
        None => ("", lower.as_str()),
    };
    let base = naming.strip(base);
    let stem = base.trim_end_matches(|c: char| c.is_ascii_digit());
    let mut n: u32 = base[stem.len()..].parse().unwrap_or(0);
    let stem = first_chars(stem, 13);
    let stem = if stem.is_empty() { "blueprint" } else { stem };
    let named = |n: u32| naming.fit(stem, &format!("{n:03}"));
    let used = |n: u32| match n {
        // The bare name: the template itself, where it is there.
        0 => taken(&format!("{prefix}{stem}")) || taken(stem) || taken(&naming.fit(stem, "")),
        _ => {
            taken(&format!("{prefix}{stem}{n:03}"))
                || taken(&format!("{stem}{n:03}"))
                || taken(&named(n))
        }
    };
    while n < 999 && used(n) {
        n += 1;
    }
    naming.numbered(stem, n.saturating_add(1), taken)
}

/// A new blueprint resref for a copy of `template`, a placeable's, door's,
/// trigger's, sound's or waypoint's, as Aurora's Add to Palette names it
/// (captured 2026-10-30, `captures/wave2/add-palette.mod`): the template
/// without one reserved prefix (`nw_`, `plc_`, `x0_`...), as it is where
/// that name is free (`nw_waypoint001` → `waypoint001`, `x0_skullpole` →
/// `skullpole`, `x3_plc_rubble1` → `plc_rubble1` → `rubble1`); else
/// numbered as Edit Copy numbers ([`copy_resref_named`]: `mgp_utd` →
/// `mgp_utd001`, `skullpole` → `skullpole001`, `rubble1` → `rubble002`).
pub fn situated_resref_named(
    template: &str,
    naming: &Naming,
    taken: &dyn Fn(&str) -> bool,
) -> Option<ResRef> {
    let lower = template.to_ascii_lowercase();
    let bare = naming.strip(without_reserved_prefix(&lower));
    if !bare.is_empty() {
        let own = naming.fit(bare, "");
        if !taken(&own)
            && let Some(r) = ResRef::from_str(&own).ok().filter(|r| !r.is_empty())
        {
            return Some(r);
        }
    }
    copy_resref_named(bare, naming, taken)
}

/// `name` without the one reserved prefix it begins with, if any: `nw_`,
/// `plc_` or `x` and a digit and `_` (the namespaces Aurora warns of).
fn without_reserved_prefix(name: &str) -> &str {
    if let Some(rest) = name.strip_prefix("nw_").or_else(|| name.strip_prefix("plc_")) {
        return rest;
    }
    let b = name.as_bytes();
    if b.len() > 3 && b[0] == b'x' && b[1].is_ascii_digit() && b[2] == b'_' {
        return &name[3..];
    }
    name
}

/// A resref for a blueprint's Edit Copy, as Aurora's offers one (captured
/// 2026-10-29: `nw_w1copy007` in the module gave `w1copy008`): the
/// template without a leading `nw_` and its trailing number (within 13
/// characters), numbered from the template's number plus one (1 without
/// one), the first free. (Add to Palette goes past the numbers in use
/// first: [`new_resref`].)
pub fn copy_resref_named(
    template: &str,
    naming: &Naming,
    taken: &dyn Fn(&str) -> bool,
) -> Option<ResRef> {
    let lower = template.to_ascii_lowercase();
    let base = naming.strip(lower.strip_prefix("nw_").unwrap_or(&lower));
    let stem = base.trim_end_matches(|c: char| c.is_ascii_digit());
    let n: u32 = base[stem.len()..].parse().unwrap_or(0);
    let stem = first_chars(stem, 13);
    let stem = if stem.is_empty() { "blueprint" } else { stem };
    naming.numbered(stem, n.saturating_add(1), taken)
}

/// The fields a placed object has and its blueprint does not: where it
/// stands ([`crate::placement::fields_of`]), Moonglow's own marks of
/// the placed object (its lock and an outline's own color), and a sound's
/// `GeneratedType`, an encounter's spawn points and the others' visual
/// transform.
fn placement_fields(t: ResType) -> Vec<&'static str> {
    let Some(kind) = ObjectKind::from_restype(t) else { return Vec::new() };
    let mut out = crate::placement::fields_of(kind);
    out.extend([
        mg_rules::placement::LOCKED,
        mg_rules::placement::OUTLINE_COLOR,
        mg_rules::placement::LIFTED,
    ]);
    match kind {
        ObjectKind::Sound => out.push("GeneratedType"),
        ObjectKind::Encounter => out.push("SpawnPointList"),
        ObjectKind::Trigger => {}
        _ => out.extend(crate::placement::VISUAL_TRANSFORM_FIELDS),
    }
    out
}

/// Where a held item sits (kept in the holder's list entry).
const HELD: [&str; 5] = ["Repos_PosX", "Repos_Posy", "Dropable", "Pickpocketable", "Infinite"];

/// Makes `instance` (a placed object of blueprint type `restype`) into a
/// new custom blueprint, with its items. `original` finds the blueprint a
/// resref names (the module's, else the game's); `taken` says whether a
/// resource name is in use; `naming` how new resrefs are made (by the
/// builder's code, in a project with one).
pub fn add_to_palette(
    game: &GameData,
    restype: ResType,
    instance: &Struct,
    original: &dyn Fn(ResKey) -> Option<Struct>,
    taken: &dyn Fn(&ResKey) -> bool,
    naming: &Naming,
) -> Option<Added> {
    let mut blueprints: Vec<(ResKey, Gff)> = Vec::new();
    let mut new_instance = instance.clone();
    let template_field = ObjectKind::resref_field_of(restype);
    let resref = {
        let used = |name: &str, blueprints: &[(ResKey, Gff)]| {
            let key = ResKey::parse(name, restype);
            key.is_some_and(|k| taken(&k) || blueprints.iter().any(|(b, _)| *b == k))
        };
        let template = instance.resref(template_field).map(|r| r.to_string()).unwrap_or_default();
        let used = |n: &str| used(n, &blueprints);
        match restype {
            ResType::UTP | ResType::UTD | ResType::UTT | ResType::UTS | ResType::UTW => {
                situated_resref_named(&template, naming, &used)?
            }
            // (Encounters and stores were not measured.)
            _ => new_resref_named(&template, naming, &used)?,
        }
    };
    let from = instance
        .resref(template_field)
        .filter(|r| !r.is_empty())
        .and_then(|r| original(ResKey::new(r, restype)));
    let mut bp = blueprint_fields(game, restype, instance, from.as_ref(), resref);

    // The items it holds, each a new item blueprint.
    let item_blueprint = |item: &Struct, blueprints: &mut Vec<(ResKey, Gff)>| -> Option<ResRef> {
        let template = item.resref("TemplateResRef").map(|r| r.to_string()).unwrap_or_default();
        // (The object's own new name is taken too: an item may hold one
        // of its own blueprint.)
        let own = ResKey::new(resref, restype);
        let used = |name: &str| {
            let key = ResKey::parse(name, ResType::UTI);
            key.is_some_and(|k| k == own || taken(&k) || blueprints.iter().any(|(b, _)| *b == k))
        };
        let r = new_resref_named(&template, naming, &used)?;
        let from = item
            .resref("TemplateResRef")
            .filter(|t| !t.is_empty())
            .and_then(|t| original(ResKey::new(t, ResType::UTI)));
        let mut fields = blueprint_fields(game, ResType::UTI, item, from.as_ref(), r);
        for label in HELD {
            fields.remove(label);
        }
        let mut g = Gff::new(*b"UTI ");
        g.root = fields;
        blueprints.push((ResKey::new(r, ResType::UTI), g));
        Some(r)
    };
    let mut items = Vec::new();
    // Inventories: the object's own, and each store page's.
    let holders: Vec<(Option<usize>, &str)> = match restype {
        ResType::UTM => (0..instance.list("StoreList").map_or(0, <[_]>::len))
            .map(|i| (Some(i), "ItemList"))
            .collect(),
        _ => vec![(None, "ItemList")],
    };
    for (page, list) in holders {
        let held = match page {
            Some(p) => instance.list("StoreList").and_then(|l| l.get(p)).and_then(|s| s.list(list)),
            None => instance.list(list),
        };
        let Some(held) = held.map(<[Struct]>::to_vec) else { continue };
        let mut entries = Vec::new();
        let mut renamed = Vec::new();
        for (i, item) in held.iter().enumerate() {
            let r = item_blueprint(item, &mut items)?;
            let mut entry = Struct::new(i as u32);
            entry.set("InventoryRes", Value::resref(r));
            for label in HELD {
                if let Some(v) = item.get(label) {
                    entry.set(label, v.clone());
                }
            }
            entries.push(entry);
            let mut now = item.clone();
            now.set("TemplateResRef", Value::resref(r));
            renamed.push(now);
        }
        match page {
            Some(p) => {
                if let Some(pages) = bp.list_mut("StoreList") {
                    pages[p].set(list, Value::List(entries));
                }
                if let Some(pages) = new_instance.list_mut("StoreList") {
                    pages[p].set(list, Value::List(renamed));
                }
            }
            None => {
                bp.set(list, Value::List(entries));
                new_instance.set(list, Value::List(renamed));
            }
        }
    }
    // Equipment: held by resref in each slot, with what is said of it there
    // (`Dropable`, `Pickpocketable`), as the backpack's.
    if let Some(equipped) = instance.list("Equip_ItemList").map(<[Struct]>::to_vec) {
        let mut entries = Vec::new();
        let mut renamed = Vec::new();
        for item in &equipped {
            let r = item_blueprint(item, &mut items)?;
            let mut entry = Struct::new(item.id);
            entry.set("EquippedRes", Value::resref(r));
            for label in ["Dropable", "Pickpocketable"] {
                if let Some(v) = item.get(label) {
                    entry.set(label, v.clone());
                }
            }
            entries.push(entry);
            let mut now = item.clone();
            now.set("TemplateResRef", Value::resref(r));
            renamed.push(now);
        }
        bp.set("Equip_ItemList", Value::List(entries));
        new_instance.set("Equip_ItemList", Value::List(renamed));
    }
    // The palette's fields go last, as Aurora writes them.
    let (palette_field, comment) =
        if restype == ResType::UTM { ("ID", "Comment") } else { ("PaletteID", "Comment") };
    for label in [palette_field, comment] {
        if let Some(v) = bp.remove(label) {
            bp.set(label, v);
        }
    }
    new_instance.set(template_field, Value::resref(resref));
    let mut g = Gff::new(file_type(restype));
    g.root = bp;
    blueprints.push((ResKey::new(resref, restype), g));
    blueprints.rotate_right(1);
    blueprints.extend(items);
    Some(Added { blueprints, instance: new_instance })
}

/// A placed object's (or held item's) fields as a blueprint named `resref`
/// (the palette's fields from `from`, the blueprint it was placed from).
fn blueprint_fields(
    game: &GameData,
    restype: ResType,
    placed: &Struct,
    from: Option<&Struct>,
    resref: ResRef,
) -> Struct {
    let mut s = placed.clone();
    crate::uuids::unassign(restype, &mut s);
    s.id = 0;
    for label in placement_fields(restype) {
        s.remove(label);
    }
    let template_field = ObjectKind::resref_field_of(restype);
    s.set(template_field, Value::resref(resref));
    // A portrait the old blueprint named by resref: its row.
    if s.integer("PortraitId") == Some(0)
        && let Some(portrait) = from.and_then(|f| f.resref("Portrait")).filter(|p| !p.is_empty())
        && let Some(row) = portrait_row(game, &portrait.to_string())
    {
        s.set("PortraitId", Value::Word(row));
    }
    let (palette_field, palette_default) = if restype == ResType::UTM {
        ("ID", Value::Byte(0))
    } else {
        ("PaletteID", Value::Byte(0))
    };
    let palette = from.and_then(|f| f.get(palette_field)).cloned().unwrap_or(palette_default);
    s.set(palette_field, palette);
    let comment = from.and_then(|f| f.get("Comment")).cloned();
    s.set("Comment", comment.unwrap_or(Value::String(Vec::new())));
    s
}

/// portraits.2da's row for a portrait resref (`po_` and its base).
fn portrait_row(game: &GameData, portrait: &str) -> Option<u16> {
    let t = game.table("portraits").ok()?;
    let base = portrait.to_ascii_lowercase();
    let base = base.strip_prefix("po_").unwrap_or(&base);
    (0..t.len())
        .find(|&r| t.get(r, "BaseResRef").is_some_and(|b| b.trim().eq_ignore_ascii_case(base)))
        .and_then(|r| u16::try_from(r).ok())
}

/// A blueprint type's GFF file type.
fn file_type(t: ResType) -> [u8; 4] {
    let ext = t.extension().unwrap_or_default().to_ascii_uppercase();
    let b = ext.as_bytes();
    [
        b.first().copied().unwrap_or(b' '),
        b.get(1).copied().unwrap_or(b' '),
        b.get(2).copied().unwrap_or(b' '),
        b' ',
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A template with a byte above 0x7F (a character of two bytes in its
    /// text) where the stem is cut: cut after the character, not in it.
    #[test]
    fn a_stem_is_cut_by_characters() {
        assert_eq!(first_chars("abcdefghijkl\u{e9}xy", 13), "abcdefghijkl\u{e9}");
        assert_eq!(first_chars("abc", 13), "abc");
        assert_eq!(first_chars("\u{e9}\u{e9}", 1), "\u{e9}");
        let free = |_: &str| false;
        let template = "abcdefghijkl\u{e9}x";
        let _ = new_resref(template, &free);
        let _ = copy_resref_named(template, &Naming::default(), &free);
        let _ = situated_resref_named(template, &Naming::default(), &free);
        assert_eq!(new_resref("abcdefghijklmnop", &free).unwrap().to_string(), "abcdefghijklm001");
    }

    /// A placed creature made a blueprint: its items' `Dropable` and
    /// `Pickpocketable` go into the blueprint's entries, equipped as in
    /// the backpack.
    #[test]
    fn a_creature_s_items_keep_their_flags_in_its_new_blueprint() {
        let game =
            GameData::new(mg_resman::ResMan::new(), mg_tlk::Tlk::new(mg_core::Language::ENGLISH));
        let item = |id: u32, template: &str, flag: &str| {
            let mut s = Struct::new(id);
            s.set("TemplateResRef", Value::resref(ResRef::from_str(template).unwrap()));
            s.set("BaseItem", Value::Int(1));
            s.set(flag, Value::Byte(1));
            s
        };
        let mut creature = Struct::new(4);
        creature.set("TemplateResRef", Value::resref(ResRef::from_str("bandit").unwrap()));
        creature.set("Equip_ItemList", Value::List(vec![item(16, "sword", "Dropable")]));
        let mut pack = item(0, "torch", "Pickpocketable");
        pack.set("Repos_PosX", Value::Word(0));
        pack.set("Repos_Posy", Value::Word(0));
        creature.set("ItemList", Value::List(vec![pack]));
        let naming = Naming::new("ab", crate::project_file::DEFAULT_PATTERN);
        let added =
            add_to_palette(&game, ResType::UTC, &creature, &|_| None, &|_| false, &naming).unwrap();
        let bp = &added.blueprints[0].1.root;
        let hand = &bp.list("Equip_ItemList").unwrap()[0];
        assert_eq!(hand.id, 16);
        assert_eq!(hand.get("Dropable"), Some(&Value::Byte(1)));
        assert!(hand.get("Pickpocketable").is_none(), "only what it had");
        let held = &bp.list("ItemList").unwrap()[0];
        assert_eq!(held.get("Pickpocketable"), Some(&Value::Byte(1)));
    }

    /// A placed object's visual transform, as EE's list or as the older
    /// struct, stays on the object: its new blueprint has neither.
    #[test]
    fn a_blueprint_made_of_an_object_leaves_both_visual_transforms_out() {
        let game =
            GameData::new(mg_resman::ResMan::new(), mg_tlk::Tlk::new(mg_core::Language::ENGLISH));
        let naming = Naming::new("ab", crate::project_file::DEFAULT_PATTERN);
        for t in [ResType::UTC, ResType::UTP, ResType::UTD, ResType::UTI] {
            let mut s = Struct::new(9);
            s.set("TemplateResRef", Value::resref(ResRef::from_str("thing").unwrap()));
            s.set("Tag", Value::String(b"THING".to_vec()));
            s.set("VisTransformList", Value::List(vec![Struct::new(6)]));
            s.set("VisualTransform", Value::Struct(Struct::new(6)));
            let added = add_to_palette(&game, t, &s, &|_| None, &|_| false, &naming).unwrap();
            let bp = &added.blueprints[0].1.root;
            assert_eq!(bp.string("Tag"), Some(&b"THING"[..]), "{t:?}");
            for label in ["VisTransformList", "VisualTransform"] {
                assert!(!bp.contains(label), "{t:?}: {label}");
                assert!(added.instance.contains(label), "{t:?}: the object keeps {label}");
            }
        }
    }

    /// Moonglow's own marks of a placed object (an encounter's outline
    /// color, the area editor's lock) stay on the object: its new
    /// blueprint has neither, so what is placed from it is not born with
    /// them.
    #[test]
    fn a_blueprint_made_of_an_object_leaves_its_outline_color_and_lock_out() {
        use mg_rules::placement::{LOCKED, OUTLINE_COLOR};
        let game =
            GameData::new(mg_resman::ResMan::new(), mg_tlk::Tlk::new(mg_core::Language::ENGLISH));
        let mut encounter = Struct::new(7);
        encounter.set("TemplateResRef", Value::resref(ResRef::from_str("goblins").unwrap()));
        encounter.set("Tag", Value::String(b"GOBLINS".to_vec()));
        encounter.set(OUTLINE_COLOR, Value::Dword(0x00FF_8020));
        encounter.set(LOCKED, Value::Byte(1));
        let added = add_to_palette(
            &game,
            ResType::UTE,
            &encounter,
            &|_| None,
            &|_| false,
            &Naming::default(),
        )
        .unwrap();
        let bp = &added.blueprints[0].1.root;
        assert!(bp.get(OUTLINE_COLOR).is_none(), "{bp:?}");
        assert!(bp.get(LOCKED).is_none(), "{bp:?}");
        assert_eq!(bp.string("Tag"), Some(&b"GOBLINS"[..]), "the rest kept");
        assert_eq!(added.instance.get(OUTLINE_COLOR), Some(&Value::Dword(0x00FF_8020)));
        assert_eq!(added.instance.get(LOCKED), Some(&Value::Byte(1)));
    }

    #[test]
    fn an_edit_copy_is_numbered_from_the_template_s_number() {
        let copy = |t: &str, taken: &dyn Fn(&str) -> bool| {
            copy_resref_named(t, &Naming::default(), taken).unwrap().to_string()
        };
        // Aurora's (captured): the template in the module, the next number.
        assert_eq!(copy("nw_w1copy007", &|n| n == "nw_w1copy007"), "w1copy008");
        assert_eq!(copy("nw_wp_tavern", &|_| false), "wp_tavern001");
        assert_eq!(copy("w1copy007", &|n| n == "w1copy008"), "w1copy009", "never one in use");
    }

    #[test]
    fn a_builder_s_code_begins_the_new_resref() {
        let ab = Naming::new("ab", crate::project_file::DEFAULT_PATTERN);
        let game = |n: &str| n == "nw_wswls001";
        let new = |t: &str, taken: &dyn Fn(&str) -> bool| {
            new_resref_named(t, &ab, taken).unwrap().to_string()
        };
        assert_eq!(new("nw_wswls001", &game), "ab_wswls003", "past the number, as Aurora");
        assert_eq!(new("ab_wswls002", &|n| n == "ab_wswls002"), "ab_wswls004");
        assert_eq!(new("averyveryverylongname", &|_| false), "ab_averyveryv001");
    }

    #[test]
    fn new_resrefs_as_aurora_names_them() {
        // Aurora's choices (captured): past the template's own number and
        // those after it in use, one more.
        let game = |n: &str| {
            n == "nw_wswls001"
                || (1..=23).any(|i| n == format!("nw_it_mpotion{i:03}"))
                || n == "mgp_utp001x"
        };
        assert_eq!(new_resref("nw_wswls001", &game).unwrap().to_string(), "wswls003");
        assert_eq!(new_resref("nw_it_mpotion001", &game).unwrap().to_string(), "it_mpotion025");
        assert_eq!(new_resref("mgp_utp", &game).unwrap().to_string(), "mgp_utp001");
        // Never a name in use.
        let taken = |n: &str| n == "mgp_utp001" || n == "mgp_utp002";
        assert_eq!(new_resref("mgp_utp", &taken).unwrap().to_string(), "mgp_utp003");
        let long = new_resref("averyveryverylongname", &|_| false).unwrap();
        assert_eq!(long.to_string(), "averyveryvery001");
        // A template with no number that is there counts as number 0
        // (captured 2026-10-30: `w2guard` gave `w2guard002`, `w2gem`
        // `w2gem002`, then `w2guard002` `w2guard004`).
        let module = |n: &str| ["w2guard", "w2gem"].contains(&n);
        assert_eq!(new_resref("w2guard", &module).unwrap().to_string(), "w2guard002");
        assert_eq!(new_resref("w2gem", &module).unwrap().to_string(), "w2gem002");
        let then = |n: &str| ["w2guard", "w2gem", "w2guard002"].contains(&n);
        assert_eq!(new_resref("w2guard002", &then).unwrap().to_string(), "w2guard004");
    }

    #[test]
    fn situated_blueprints_are_named_as_aurora_names_them() {
        // Aurora's Add to Palette of a placeable, door, trigger, sound or
        // waypoint (captured 2026-10-30, one session, in this order).
        let mut there: Vec<String> = ["w2chest", "mgp_utd", "mgq_utt", "batcriesflaps"]
            .into_iter()
            .chain(["nw_waypoint001", "x0_skullpole", "x3_plc_rubble1"])
            .map(String::from)
            .collect();
        let mut add = |template: &str| {
            let taken = |n: &str| there.iter().any(|t| t == n);
            let r = situated_resref_named(template, &Naming::default(), &taken).unwrap();
            there.push(r.to_string());
            r.to_string()
        };
        assert_eq!(add("w2chest"), "w2chest001");
        assert_eq!(add("w2chest001"), "w2chest002");
        assert_eq!(add("mgp_utd"), "mgp_utd001");
        assert_eq!(add("mgq_utt"), "mgq_utt001");
        assert_eq!(add("batcriesflaps"), "batcriesflaps001");
        assert_eq!(add("nw_waypoint001"), "waypoint001", "nw_ left off, as it is");
        assert_eq!(add("x0_skullpole"), "skullpole", "x0_ left off");
        assert_eq!(add("skullpole"), "skullpole001");
        assert_eq!(add("x3_plc_rubble1"), "plc_rubble1", "one prefix at a time");
        assert_eq!(add("plc_rubble1"), "rubble1");
        assert_eq!(add("rubble1"), "rubble002");
    }

    #[test]
    fn u32_max_suffix_does_not_overflow_and_exhausted_items_return_none() {
        let r = |s: &str| ResRef::from_str(s).unwrap();
        let naming = Naming::default();
        assert_eq!(new_resref_named("x4294967295", &naming, &|_| false), None);
        assert_eq!(copy_resref_named("x4294967295", &naming, &|_| false), None);
        assert_eq!(copy_resref_named("x9998", &naming, &|_| false), Some(r("x9999")));

        let game =
            GameData::new(mg_resman::ResMan::new(), mg_tlk::Tlk::new(mg_core::Language::ENGLISH));
        let mut held = Struct::new(0);
        held.set("TemplateResRef", Value::resref(r("x_item")));
        let mut chest = Struct::new(0);
        chest.set("TemplateResRef", Value::resref(r("chest")));
        chest.set("ItemList", Value::List(vec![held]));
        let taken = |k: &ResKey| k.restype == ResType::UTI;
        assert!(add_to_palette(&game, ResType::UTP, &chest, &|_| None, &taken, &naming).is_none());
    }
}
