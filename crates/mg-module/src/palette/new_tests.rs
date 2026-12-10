//! New Palette: a type's skeleton made from nothing, from the game's
//! categories or from a skeleton file, and the module's blueprints whose
//! category it lacks moved into its first category (the owner's T5).

use mg_core::{Gender, Language, LocString, ResRef, ResType};
use mg_gff::{Gff, Struct, Value};
use mg_resman::{LayerClass, MemContainer, ResKey, ResMan, priority};
use mg_rules::GameData;

use super::*;
use crate::Module;

const KIND: BlueprintKind = BlueprintKind::Placeable;
/// The game's categories: two, named by talk-table strings 1 and 2.
const CHESTS: u8 = 6;
const RUINS: u8 = 9;
/// A category the builder added to the module's own skeleton.
const CAMPS: u8 = 30;

fn key(name: &str) -> ResKey {
    ResKey::parse(name, ResType::UTP).unwrap()
}

fn node(fields: Vec<(&str, Value)>) -> Struct {
    let mut s = Struct::new(0);
    for (label, value) in fields {
        s.set(label, value);
    }
    s
}

/// A placeable blueprint in `category`.
fn placeable(resref: &str, name: &str, category: u8) -> Vec<u8> {
    let mut g = Gff::new(*b"UTP ");
    let text = LocString::from_text(Language::ENGLISH, Gender::Male, name.as_bytes().to_vec());
    g.root.set("LocName", Value::LocString(text));
    g.root.set("Tag", Value::String(resref.to_uppercase().into_bytes()));
    g.root.set("TemplateResRef", Value::resref(ResRef::from_str(resref).unwrap()));
    g.root.set("PaletteID", Value::Byte(category));
    g.to_bytes().unwrap()
}

fn category(strref: u32, id: u8) -> Struct {
    node(vec![("STRREF", Value::Dword(strref)), ("ID", Value::Byte(id))])
}

fn skeleton(main: Vec<Struct>) -> Gff {
    let mut g = Gff::new(*b"ITP ");
    g.root.set("MAIN", Value::List(main));
    g
}

/// The game: its placeable skeleton (Ruins and Chests, out of order) and a
/// hak with one placeable in Chests.
fn game() -> GameData {
    let mut tlk = mg_tlk::Tlk::new(Language::ENGLISH);
    for text in ["", "Ruins", "Chests"] {
        tlk.entries.push(mg_tlk::TlkEntry::text(text));
    }
    let mut base = MemContainer::new();
    for kind in BlueprintKind::ALL {
        base.insert(kind.skeleton_key(), skeleton(Vec::new()).to_bytes().unwrap());
    }
    let mut placeables = skeleton(vec![category(1, RUINS), category(2, CHESTS)]);
    placeables.root.set("RESTYPE", Value::Word(ResType::UTP.0));
    base.insert(KIND.skeleton_key(), placeables.to_bytes().unwrap());
    let mut hak = MemContainer::new();
    hak.insert(key("hk_chest"), placeable("hk_chest", "Hak Chest", CHESTS));
    let mut resman = ResMan::new();
    resman.add(priority::KEY, "base", LayerClass::Key, base);
    resman.add(priority::HAK_USER, "hak", LayerClass::Erf, hak);
    GameData::new(resman, tlk)
}

/// The module: its own skeleton (the game's two and Camps), blueprints in
/// each, one hidden (255), and its custom palette built from them.
fn module(game: &GameData) -> Module {
    let mut m = Module::new();
    let mut own = skeleton(vec![category(1, RUINS), category(2, CHESTS)]);
    let camps = node(vec![("NAME", Value::String(b"Camps".to_vec())), ("ID", Value::Byte(CAMPS))]);
    own.root.list_mut("MAIN").unwrap().push(camps);
    m.set_gff(KIND.skeleton_key(), &own).unwrap();
    m.set(key("md_chest"), placeable("md_chest", "Module Chest", CHESTS));
    m.set(key("md_ruin"), placeable("md_ruin", "Module Ruin", RUINS));
    m.set(key("md_camp"), placeable("md_camp", "Module Camp", CAMPS));
    m.set(key("md_hidden"), placeable("md_hidden", "Hidden", 255));
    rebuild_custom_palettes(&mut m, game).unwrap();
    m
}

fn keys(names: &[&str]) -> Vec<ResKey> {
    let mut out: Vec<ResKey> = names.iter().map(|n| key(n)).collect();
    out.sort();
    out
}

fn sorted(mut v: Vec<ResKey>) -> Vec<ResKey> {
    v.sort();
    v
}

/// The module with `made` applied, as New Palette's Make applies it: the
/// skeleton, and the blueprints moved into its first category.
fn applied(m: &Module, made: &NewPalette) -> Module {
    let mut now = m.clone();
    now.set(KIND.skeleton_key(), made.skeleton.clone());
    let (to, _) = made.first.clone().unwrap();
    for k in &made.moves {
        let mut g = now.gff(k).unwrap().unwrap();
        g.root.set(KIND.palette_field(), Value::Byte(to));
        now.set_gff(*k, &g).unwrap();
    }
    now
}

/// The custom palette's categories, each with the resrefs in it.
fn listed(g: &Gff) -> Vec<(Option<u8>, Vec<String>)> {
    let mut out = Vec::new();
    fn walk(list: &[Struct], out: &mut Vec<(Option<u8>, Vec<String>)>) {
        for n in list.iter().filter(|n| n.resref("RESREF").is_none()) {
            let children = n.list("LIST").unwrap_or(&[]);
            let resrefs = children.iter().filter_map(|c| c.resref("RESREF"));
            let id = n.integer("ID").and_then(|i| u8::try_from(i).ok());
            out.push((id, resrefs.map(|r| r.to_string()).collect()));
            walk(children, out);
        }
    }
    walk(g.root.list("MAIN").unwrap_or(&[]), &mut out);
    out
}

/// From nothing: one category, "Unsorted" (id 0, written out as the
/// game reads text), the skeleton saying its type; every blueprint of the
/// module in a category goes into it, the hidden one stays hidden, and
/// the hak's blueprint is not the module's to move.
#[test]
fn a_palette_from_nothing_takes_every_blueprint_into_its_one_category() {
    let game = game();
    let m = module(&game);
    let start = NewStart::Nothing("Unsorted".into());
    let made = new_palette(&m, &game, KIND, &start).unwrap();
    let g = Gff::read(&made.skeleton).unwrap();
    assert_eq!(g.root.integer("RESTYPE"), Some(i64::from(ResType::UTP.0)));
    assert_eq!(g.root.integer("NEXT_USEABLE_ID"), Some(1));
    let main = g.root.list("MAIN").unwrap();
    assert_eq!(main.len(), 1, "one category, no placeholder");
    assert_eq!(main[0].integer("ID"), Some(0));
    assert_eq!(main[0].string("NAME"), Some(&b"Unsorted"[..]));
    assert_eq!(made.first, Some((0, PaletteName::Text(b"Unsorted".to_vec()))));
    assert_eq!(sorted(made.moves.clone()), keys(&["md_camp", "md_chest", "md_ruin"]));
    assert!(made.leaving.is_empty());
    // A name the window was given instead.
    let named = new_palette(&m, &game, KIND, &NewStart::Nothing("Props".into())).unwrap();
    assert_eq!(named.first, Some((0, PaletteName::Text(b"Props".to_vec()))));
    let blank = new_palette(&m, &game, KIND, &NewStart::Nothing("  ".into()));
    assert_eq!(blank, Err("a category needs a name".into()));
}

/// From a file: its bytes kept as they are (a field of its own, its
/// order, its names), and only the blueprints whose category it lacks
/// moved, into its first category.
#[test]
fn a_palette_from_a_file_keeps_the_file_and_moves_only_what_it_lacks() {
    let game = game();
    let m = module(&game);
    let mut file = skeleton(vec![
        node(vec![("NAME", Value::String(b"Sorting".to_vec())), ("ID", Value::Byte(40))]),
        category(2, CHESTS),
    ]);
    file.root.set("XTRA", Value::Dword(7));
    file.root.set("RESTYPE", Value::Word(ResType::UTP.0));
    let bytes = file.to_bytes().unwrap();
    let made = new_palette(&m, &game, KIND, &NewStart::File(bytes.clone())).unwrap();
    assert_eq!(made.skeleton, bytes, "byte for byte");
    assert_eq!(made.first, Some((40, PaletteName::Text(b"Sorting".to_vec()))));
    assert_eq!(sorted(made.moves.clone()), keys(&["md_camp", "md_ruin"]), "not the chest");
}

/// From the game's categories: the game's skeleton by name (the module's
/// own aside); nothing moves, and the blueprints of the module's own
/// category are said to leave the palette.
#[test]
fn a_palette_from_the_game_s_categories_moves_none() {
    let game = game();
    let m = module(&game);
    let made = new_palette(&m, &game, KIND, &NewStart::Game).unwrap();
    let g = Gff::read(&made.skeleton).unwrap();
    assert_eq!(Palette::read(&g).ids(), vec![CHESTS, RUINS], "the game's, by name");
    assert!(made.moves.is_empty());
    assert_eq!(made.leaving, keys(&["md_camp"]));
    assert_eq!(made.first, Some((CHESTS, PaletteName::StrRef(2))));
}

/// What a file must be: a skeleton of the type, with a category, and no
/// blueprints; a broken or cut file is an error, not a panic.
#[test]
fn a_skeleton_file_is_checked() {
    let game = game();
    let m = module(&game);
    let check = |g: &Gff| checked_skeleton(&g.to_bytes().unwrap(), KIND).map(|_| ());
    let mut other = skeleton(vec![category(2, CHESTS)]);
    other.root.set("RESTYPE", Value::Word(ResType::UTC.0));
    assert_eq!(check(&other), Err("a skeleton of another type (utc, not utp)".into()));
    let palcus = m.gff(&KIND.custom_key()).unwrap().unwrap();
    assert!(check(&palcus).unwrap_err().contains("with blueprints in it"));
    assert_eq!(check(&skeleton(Vec::new())), Err("a skeleton with no category".into()));
    let mut no_main = Gff::new(*b"ITP ");
    no_main.root.set("RESTYPE", Value::Word(ResType::UTP.0));
    assert!(check(&no_main).unwrap_err().contains("no MAIN"));
    let utp = Gff::read(&placeable("x", "X", 1)).unwrap();
    assert_eq!(check(&utp), Err("not a palette file (ITP)".into()));
    let good = skeleton(vec![category(2, CHESTS)]).to_bytes().unwrap();
    for n in 0..good.len() {
        let _ = checked_skeleton(&good[..n], KIND);
    }
    assert!(checked_skeleton(&good[..good.len() / 2], KIND).is_err());
    assert!(new_palette(&m, &game, KIND, &NewStart::File(b"nonsense".to_vec())).is_err());
}

/// A skeleton file picked from disk: a `.itp` itself, a module's (a `.mod`
/// or a module folder) and a hak's, each read as it is; one without the
/// type's skeleton says so.
#[test]
fn a_skeleton_file_is_read_from_an_itp_a_module_or_a_hak() {
    let dir = mg_testkit::scratch_dir("palette-new-skeleton-file");
    let mut file = skeleton(vec![category(2, CHESTS)]);
    file.root.set("XTRA", Value::Dword(7));
    let bytes = file.to_bytes().unwrap();
    let itp = dir.join("mine.itp");
    std::fs::write(&itp, &bytes).unwrap();
    assert_eq!(skeleton_file(&itp, KIND), Ok(bytes.clone()));
    let mut other = Module::new();
    other.set_info(&Gff::new(*b"IFO ")).unwrap();
    other.set(KIND.skeleton_key(), bytes.clone());
    let archive = dir.join("other.mod");
    other.save_as(&crate::ModuleLocation::Archive(archive.clone())).unwrap();
    assert_eq!(skeleton_file(&archive, KIND), Ok(bytes.clone()));
    let folder = dir.join("other");
    other.save_as(&crate::ModuleLocation::Folder(folder.clone())).unwrap();
    assert_eq!(skeleton_file(&folder, KIND), Ok(bytes.clone()));
    // A hak: an ERF archive like any other.
    let hak = dir.join("pack.hak");
    let mut h = mg_erf::ErfWriter::new(*b"HAK ");
    h.add(KIND.skeleton_key().resref, ResType::ITP, bytes.clone()).unwrap();
    std::fs::write(&hak, h.to_bytes().unwrap()).unwrap();
    assert_eq!(skeleton_file(&hak, KIND), Ok(bytes.clone()));
    let lacking = skeleton_file(&hak, BlueprintKind::Door).unwrap_err();
    assert!(lacking.ends_with("has no doorpal.itp"), "{lacking}");
    assert!(skeleton_file(&dir.join("none.itp"), KIND).is_err());
}

/// Made and saved: the custom palette is the new skeleton's one category,
/// with the moved blueprints' entries in it; the entries of categories
/// that are gone (the hak's blueprint among them) go with them. Another
/// New Palette from nothing over it moves nothing.
#[test]
fn a_palette_from_nothing_saved_lists_the_moved_blueprints() {
    let game = game();
    let m = module(&game);
    let made = new_palette(&m, &game, KIND, &NewStart::Nothing("Unsorted".into())).unwrap();
    let mut now = applied(&m, &made);
    update_custom_palettes(&mut now, &m, &game).unwrap();
    let palette = now.gff(&KIND.custom_key()).unwrap().unwrap();
    let names = vec!["md_camp".to_string(), "md_chest".into(), "md_ruin".into()];
    assert_eq!(listed(&palette), vec![(Some(0), names.clone())]);
    // Build makes the same.
    let built = rebuild_custom_palette(&now, &game, KIND).unwrap();
    assert_eq!(listed(&built), vec![(Some(0), names)]);
    let again = new_palette(&now, &game, KIND, &NewStart::Nothing("Unsorted".into())).unwrap();
    assert!(again.moves.is_empty());
    // The game's categories taken back: the module's skeleton goes, and
    // the moved blueprints (in category 0, which the game lacks) leave
    // the palette, as Use the Game's Categories says.
    let mut back = now.clone();
    back.remove(&KIND.skeleton_key());
    update_custom_palettes(&mut back, &now, &game).unwrap();
    let palette = back.gff(&KIND.custom_key()).unwrap().unwrap();
    assert!(listed(&palette).iter().all(|(_, r)| r.iter().all(|r| !r.starts_with("md_"))));
}
