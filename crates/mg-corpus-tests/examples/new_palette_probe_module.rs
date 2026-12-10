//! Writes the probe of New Palette (the owner's T5) for the Aurora oracle,
//! made as Moonglow makes it (`mg_module::palette::new_palette`, then a
//! save's `update_custom_palettes`), into OUT (the captures' `newpal/`):
//! `cargo run -p mg-corpus-tests --example new_palette_probe_module OUT`.
//!
//! - `base.mod`: a module of one area (Field) whose placeables are
//!   `np_chest` ("Probe Chest", Containers & Switches, 6), `np_barrel`
//!   ("Probe Barrel", Military, 8) and `np_hidden` (255), with the game's
//!   categories and the hak `mgnewpal`, its custom palettes built.
//! - `mgnewpal.hak`: `hk_crate` ("Hak Crate", 6).
//! - `nothing.mod`: `base.mod` with a placeable palette from nothing
//!   ("Unsorted", 0): the chest and the barrel moved into it, saved.
//! - `village.itp` and `file.mod`: a skeleton file of two categories,
//!   "Village Props" (40) first and the game's Containers & Switches (6,
//!   its talk-table name), and `base.mod` with a palette from it: the
//!   barrel moved to Village Props, the chest left in 6, saved.
//!
//! Then, in Aurora (`tools/aurora/headless.sh`, `run-aurora.sh`,
//! `xdrive.py`, under the display lock), with `nothing.mod` and `file.mod`
//! as `np_nothing.mod` and `np_file.mod` in the oracle's `modules/` and
//! the hak in its `hak/`, for each:
//!
//! 1. Open it, open the area Field, the placeable palette's Custom tab,
//!    every category opened: `<name>-tree.png`.
//! 2. File › Save As `np_<name>_saveas`: `<name>-saveas.mod`.
//! 3. Right-click in the palette › Refresh Palette, every category
//!    opened: `<name>-refresh.png`; File › Save: `<name>-refresh.mod`.
//!
//! Each capture is the saved module copied from the oracle's `modules/`.
use mg_core::{Gender, Language, LocString, ResRef, ResType};
use mg_gff::{Gff, Struct, Value};
use mg_module::ModuleLocation;
use mg_module::new::{AreaSpec, add_area, new_module};
use mg_module::palette::{self, BlueprintKind, NewStart};
use mg_resman::{GameInstall, LayerClass, MemContainer, ResKey, priority};
use mg_rules::GameData;

const KIND: BlueprintKind = BlueprintKind::Placeable;

fn placeable(game: &GameData, resref: &str, name: &str, category: u8) -> (ResKey, Gff) {
    let chest = game.resman.get_named("plc_chest1", ResType::UTP).unwrap();
    let mut g = Gff::read(&chest).unwrap();
    let text = LocString::from_text(Language::ENGLISH, Gender::Male, name.as_bytes().to_vec());
    g.root.set("LocName", Value::LocString(text));
    g.root.set("Tag", Value::String(resref.to_uppercase().into_bytes()));
    g.root.set("TemplateResRef", Value::resref(ResRef::from_str(resref).unwrap()));
    g.root.set("PaletteID", Value::Byte(category));
    (ResKey::parse(resref, ResType::UTP).unwrap(), g)
}

/// The module with `start`'s palette made and applied, as New Palette's
/// Make does, then saved (its custom palettes brought up to date).
fn with_new_palette(
    base: &mg_module::Module,
    game: &GameData,
    start: &NewStart,
) -> mg_module::Module {
    let made = palette::new_palette(base, game, KIND, start).unwrap();
    let mut m = base.clone();
    m.set(KIND.skeleton_key(), made.skeleton.clone());
    let (to, _) = made.first.clone().unwrap();
    for k in &made.moves {
        let mut g = m.gff(k).unwrap().unwrap();
        g.root.set(KIND.palette_field(), Value::Byte(to));
        m.set_gff(*k, &g).unwrap();
    }
    palette::update_custom_palettes(&mut m, base, game).unwrap();
    m
}

fn main() {
    let out = std::path::PathBuf::from(std::env::args().nth(1).expect("output folder"));
    std::fs::create_dir_all(&out).unwrap();
    let root = mg_testkit::nwn_root().expect("game");
    let mut game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let mut rng = fastrand::Rng::with_seed(23);
    let mut m = new_module(&game, "New Palette Probe", &mut rng).unwrap();
    let tileset = ResRef::from_str("ttr01").unwrap();
    let spec = AreaSpec { name: "Field".into(), tileset, width: 4, height: 4 };
    add_area(&mut m, &game, &spec, &mut rng).unwrap();
    for (resref, name, category) in [
        ("np_chest", "Probe Chest", 6),
        ("np_barrel", "Probe Barrel", 8),
        ("np_hidden", "Probe Hidden", 255),
    ] {
        let (k, g) = placeable(&game, resref, name, category);
        m.set_gff(k, &g).unwrap();
    }
    // The hak, in the module's list and in the game's load order.
    let (hk, crate_) = placeable(&game, "hk_crate", "Hak Crate", 6);
    let mut hak = mg_erf::ErfWriter::new(*b"HAK ");
    let crate_bytes = crate_.to_bytes().unwrap();
    hak.add(hk.resref, ResType::UTP, crate_bytes.clone()).unwrap();
    std::fs::write(out.join("mgnewpal.hak"), hak.to_bytes().unwrap()).unwrap();
    let mut layer = MemContainer::new();
    layer.insert(hk, crate_bytes);
    game.resman.add(priority::HAK_USER, "mgnewpal", LayerClass::Erf, layer);
    let mut info = m.info().unwrap();
    let mut entry = Struct::new(8);
    entry.set("Mod_Hak", Value::String(b"mgnewpal".to_vec()));
    info.root.set("Mod_HakList", Value::List(vec![entry]));
    m.set_info(&info).unwrap();
    palette::rebuild_custom_palettes(&mut m, &game).unwrap();
    m.save_as(&ModuleLocation::Archive(out.join("base.mod"))).unwrap();

    let mut nothing = with_new_palette(&m, &game, &NewStart::Nothing("Unsorted".into()));
    nothing.save_as(&ModuleLocation::Archive(out.join("nothing.mod"))).unwrap();

    let mut file = Gff::new(*b"ITP ");
    let mut props = Struct::new(1);
    props.set("NAME", Value::String(b"Village Props".to_vec()));
    props.set("ID", Value::Byte(40));
    let mut containers = Struct::new(1);
    containers.set("STRREF", Value::Dword(6782));
    containers.set("ID", Value::Byte(6));
    file.root.set("MAIN", Value::List(vec![props, containers]));
    file.root.set("NEXT_USEABLE_ID", Value::Byte(41));
    file.root.set("RESTYPE", Value::Word(ResType::UTP.0));
    let bytes = file.to_bytes().unwrap();
    std::fs::write(out.join("village.itp"), &bytes).unwrap();
    let mut from_file = with_new_palette(&m, &game, &NewStart::File(bytes));
    from_file.save_as(&ModuleLocation::Archive(out.join("file.mod"))).unwrap();
    println!("made {}", out.display());
}
