//! Blueprint previews from the base game: their structure, and each drawn
//! offscreen (`target/test-output/previews/` to look at).

use std::sync::Arc;

use glam::{Mat4, Vec3};
use mg_core::{ResRef, ResType};
use mg_gff::Gff;
use mg_mdl::Model;
use mg_preview::compose::Composed;
use mg_preview::{
    CreatureLook, DressedLook, ItemLook, Preview, VisualTransform, creature, creature_look, door,
    dressed_look, item, placeable, slot,
};
use mg_render::{AreaLight, Camera, Gpu, Renderer, Scene};
use mg_resman::GameInstall;
use mg_rules::GameData;
use mg_rules::items::{ArmorChannel, set_armor_part_color};

fn gpu() -> Option<Gpu> {
    mg_testkit::gpu::hold();
    static BASE: std::sync::OnceLock<Option<Gpu>> = std::sync::OnceLock::new();
    let base = BASE.get_or_init(|| {
        let g = Gpu::headless();
        if g.is_none() {
            eprintln!("skipped: no GPU adapter");
        }
        g
    });
    base.as_ref().map(Gpu::fresh)
}

fn shared_game(root: &std::path::Path, user: Option<std::path::PathBuf>) -> GameData {
    static TLK: mg_testkit::Shared<(std::path::PathBuf, String), Arc<mg_tlk::Tlk>> =
        mg_testkit::Shared::new();
    let install = GameInstall::new(root, user, "en");
    let rm = mg_testkit::shared_resman(&install).unwrap();
    let key = (install.root.clone(), install.language.clone());
    let tlk = TLK.get(&key, || Arc::new(GameData::open_tlk(&install).unwrap()));
    GameData::with_shared_tlk(rm, tlk)
}

fn game() -> Option<GameData> {
    let root = match mg_testkit::nwn_root() {
        Some(r) => r,
        None if mg_testkit::corpus_required() => {
            panic!("MOONGLOW_REQUIRE_CORPUS is set but no game install was found (set NWN_ROOT)")
        }
        None => return None,
    };
    Some(shared_game(&root, None))
}

fn blueprint(game: &GameData, name: &str, t: ResType) -> Gff {
    Gff::read(&game.resman.get_named(name, t).unwrap_or_else(|_| panic!("{name}"))).unwrap()
}

fn items(game: &GameData) -> impl Fn(ResRef) -> Option<Gff> + '_ {
    move |r| {
        let data = game.resman.get_named(r.as_str()?, ResType::UTI).ok()?;
        Gff::read(&data).ok()
    }
}

fn models(p: &Preview) -> Vec<&str> {
    std::iter::once(p.base.model.as_str()).chain(p.parts.iter().map(|x| x.model.as_str())).collect()
}

#[test]
fn appended_material_values_reach_the_object_s_own_parts() {
    use mg_image::mtr::{MaterialValue, Param};
    use mg_preview::append_material_values;

    let Some(game) = game() else { return };
    let values = [1, 2].map(|i| MaterialValue {
        material: None,
        name: "season".into(),
        value: Param::Int(i),
    });
    let utc = blueprint(&game, "nw_hen_bod_05", ResType::UTC);
    let mut original = creature(&game, &utc.root, &items(&game)).unwrap();
    append_material_values(&mut original, &values[..1]);
    let mut shown = original.clone();
    append_material_values(&mut shown, &values[1..]);
    assert_eq!(original.base.material_values, values[..1]);
    assert_eq!(shown.base.material_values, values);
    let part = |name: &str| shown.parts.iter().find(|p| p.model.starts_with(name)).unwrap();
    assert_eq!(part("pmg0_head").material_values, values);
    assert_eq!(part("pmg0_robe").material_values, values);
    assert!(part("pmg0_cloak_").material_values.is_empty());
    let held = shown.parts.iter().find(|p| p.attach.as_deref() == Some("rhand")).unwrap();
    assert!(held.material_values.is_empty());

    for name in ["nw_wswls001", "nw_aarcl001"] {
        let mut p = item(&game, &blueprint(&game, name, ResType::UTI).root).unwrap();
        append_material_values(&mut p, &values);
        assert!(!p.parts.is_empty());
        for part in std::iter::once(&p.base).chain(&p.parts) {
            assert_eq!(part.material_values, values, "{}", part.model);
        }
    }
}

#[test]
fn creatures_by_appearance() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    // A human woman: her skeleton, a bare body (every part but the belt and
    // shoulders, the right foot included) and the head asked for.
    let look = CreatureLook { gender: 1, head: 3, colors: [5, 6, 7, 8], ..CreatureLook::new(6) };
    let p = creature_look(&game, &look).unwrap();
    let names = models(&p);
    eprintln!("appearance 6, female: {names:?}");
    assert_eq!(p.base.model, "pfh0");
    for part in ["footr", "footl", "chest", "pelvis", "handr", "neck"] {
        assert!(names.contains(&format!("pfh0_{part}001").as_str()), "{part}");
    }
    assert!(!names.iter().any(|n| n.contains("belt") || n.contains("sho")));
    let head = p.parts.iter().find(|x| x.model == "pfh0_head003").unwrap();
    assert_eq!(head.attach.as_deref(), Some("head_g"));
    assert_eq!(head.colors.unwrap()[..2], [5, 6]);
    // Wings when asked.
    let winged = CreatureLook { wings: 1, ..CreatureLook::new(0) };
    let p = creature_look(&game, &winged).unwrap();
    assert!(p.parts.iter().any(|x| x.attach.as_deref() == Some("wings")));
    // A single-model creature: its model alone.
    let badger = creature_look(&game, &CreatureLook::new(8)).unwrap();
    assert_eq!(models(&badger), ["c_badger"]);
    assert!(creature_look(&game, &CreatureLook::new(60_000)).is_err());
}

/// A robe whose `parts_robe` row says `HIDEHEAD` 1 leaves the head on,
/// as the client draws it (`creatures_look` with `MG_PARTS=Robe=3`, the
/// row set to 1 in the override: the head drawn as with 0; issue #42, a
/// Vault hak's robes that hid the head in Moonglow alone).
#[test]
fn a_robe_s_hidehead_leaves_the_head_on() {
    let root = mg_testkit::corpus!();
    let base = shared_game(&root, None);
    let table = base.resman.get_named("parts_robe", ResType::TWODA).unwrap();
    let mut lines: Vec<String> =
        String::from_utf8_lossy(&table).lines().map(str::to_owned).collect();
    // Robe 4's row: every HIDE column 1, the head's (the last) among them.
    let row = lines.iter().position(|l| l.split_whitespace().next() == Some("4")).unwrap();
    let mut cells: Vec<String> = lines[row].split_whitespace().map(str::to_owned).collect();
    *cells.last_mut().unwrap() = "1".into();
    lines[row] = cells.join(" ");
    let user = mg_testkit::scratch_dir("preview-hidehead");
    std::fs::create_dir_all(user.join("override")).unwrap();
    std::fs::write(user.join("override/parts_robe.2da"), lines.join("\n") + "\n").unwrap();
    let game = shared_game(&root, Some(user));
    let hidehead = game.table("parts_robe").unwrap();
    assert_eq!(hidehead.get(4, "HIDEHEAD").map(str::trim), Some("1"));
    // A gnome in robe 4.
    let utc = blueprint(&game, "nw_hen_bod_05", ResType::UTC);
    let p = creature(&game, &utc.root, &items(&game)).unwrap();
    assert!(p.parts.iter().any(|x| x.model == "pmg0_robe004"));
    assert!(p.parts.iter().any(|x| x.model.starts_with("pmg0_head")), "{:?}", models(&p));
}

#[test]
fn blueprints_assemble() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    // A gnome in a robed armour with a cloak and a crossbow.
    let utc = blueprint(&game, "nw_hen_bod_05", ResType::UTC);
    let p = creature(&game, &utc.root, &items(&game)).unwrap();
    eprintln!("nw_hen_bod_05: {:?}", models(&p));
    assert_eq!(p.base.model, "pmg0");
    assert_eq!(p.idle.as_deref(), Some("pause1"));
    // Robe 4 hides the chest, legs and pelvis; feet, hands and head stay.
    assert!(p.parts.iter().any(|x| x.model == "pmg0_robe004" && x.animated));
    assert!(!p.parts.iter().any(|x| x.model.starts_with("pmg0_chest")));
    assert!(p.parts.iter().any(|x| x.model.starts_with("pmg0_head")));
    assert!(p.parts.iter().any(|x| x.model.starts_with("pmg0_cloak_") && x.animated));
    assert!(p.parts.iter().any(|x| x.attach.as_deref() == Some("rhand")));
    // Its own skin colour on the body parts.
    let head = p.parts.iter().find(|x| x.model.starts_with("pmg0_head")).unwrap();
    let skin = utc.root.integer("Color_Skin").unwrap() as u8;
    assert_eq!(head.colors.unwrap()[0], skin);

    // Items: a longsword's three parts, a helmet with colours, armour worn.
    let sword = item(&game, &blueprint(&game, "nw_wswls001", ResType::UTI).root).unwrap();
    assert_eq!(models(&sword), ["wswls_b_061", "wswls_m_011", "wswls_t_011"]);
    let helm = item(&game, &blueprint(&game, "nw_arhe001", ResType::UTI).root).unwrap();
    assert_eq!(helm.base.model, "helm_001");
    assert!(helm.base.colors.is_some());
    let armor = item(&game, &blueprint(&game, "nw_aarcl001", ResType::UTI).root).unwrap();
    assert_eq!(armor.base.model, "pmh0");
    assert!(armor.parts.iter().any(|x| x.model == "pmh0_chest016"));
    // A part's own colors (EE) are on that part alone: the torso's cloth 1
    // (PLT layer 4) and the right foot's metal 2 (layer 3).
    let mut uti = blueprint(&game, "nw_aarcl001", ResType::UTI).root;
    let cloth = uti.integer("Cloth1Color").unwrap() as u8;
    set_armor_part_color(&mut uti, 7, ArmorChannel::Cloth1, Some(33));
    set_armor_part_color(&mut uti, 0, ArmorChannel::Metal2, Some(171));
    let armor = item(&game, &uti).unwrap();
    let colors = |model: &str| {
        armor.parts.iter().find(|x| x.model.starts_with(model)).unwrap().colors.unwrap()
    };
    assert_eq!(colors("pmh0_chest")[4], 33);
    assert_eq!(colors("pmh0_footr")[3], 171);
    assert_eq!(colors("pmh0_footl")[3], uti.integer("Metal2Color").unwrap() as u8);
    assert_eq!(colors("pmh0_pelvis")[4], cloth);

    // A placeable and doors.
    let armoire = placeable(&game, &blueprint(&game, "plc_armoire", ResType::UTP).root).unwrap();
    assert_eq!(armoire.base.model, "plc_a01");
    assert_eq!(armoire.idle.as_deref(), Some("default"));
    // A door blueprint is generic (Appearance 0: genericdoors row 0); placed
    // in a tileset's door slot it takes a doortypes row.
    let mut utd = blueprint(&game, "nw_door_ttr_01", ResType::UTD).root;
    assert_eq!(door(&game, &utd).unwrap().base.model, "t_door01");
    utd.set("Appearance", mg_gff::Value::Dword(1));
    let door_types = game.table("doortypes").unwrap();
    let d = door(&game, &utd).unwrap();
    assert_eq!(d.base.model, door_types.get(1, "Model").unwrap().to_ascii_lowercase());
}

/// `of_object`, the one preview of an object the area view, a blueprint's
/// view and `mg model-files` make, is each kind's own with its
/// replacements, an item as it is shown alone or as it lies placed.
#[test]
fn an_object_s_preview_is_its_kind_s() {
    use mg_preview::{Shown, of_object, replaced};
    use mg_rules::ObjectKind as K;
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let items = items(&game);
    let of = |kind, s: &mg_gff::Struct, shown| of_object(&game, kind, s, &items, shown).unwrap();
    let alone = Shown::Alone { female: false };
    let utc = blueprint(&game, "nw_hen_bod_05", ResType::UTC).root;
    assert_eq!(of(K::Creature, &utc, alone).unwrap(), creature(&game, &utc, &items).unwrap());
    let utp = blueprint(&game, "plc_armoire", ResType::UTP).root;
    assert_eq!(of(K::Placeable, &utp, alone).unwrap(), placeable(&game, &utp).unwrap());
    let utd = blueprint(&game, "nw_door_ttr_01", ResType::UTD).root;
    assert_eq!(of(K::Door, &utd, Shown::Placed).unwrap(), door(&game, &utd).unwrap());
    // (The game's waypoint blueprints have no appearance, and no flag.)
    let mut utw = blueprint(&game, "nw_waypoint001", ResType::UTW).root;
    assert!(of(K::Waypoint, &utw, alone).is_err());
    utw.set("Appearance", mg_gff::Value::Byte(2));
    assert_eq!(of(K::Waypoint, &utw, alone).unwrap().base.model, "gi_waypoint02");
    // Armor: a body wearing it alone, a woman's where asked; the game's
    // armor lying on the ground placed.
    let uti = blueprint(&game, "nw_aarcl001", ResType::UTI).root;
    assert_eq!(of(K::Item, &uti, alone).unwrap().base.model, "pmh0");
    let on_her = of(K::Item, &uti, Shown::Alone { female: true }).unwrap();
    assert_eq!(on_her.base.model, "pfh0");
    let lying = of(K::Item, &uti, Shown::Placed).unwrap();
    assert!(lying.base.model.starts_with("gi_armor0"), "{lying:?}");
    // The replacements are applied.
    let mut replacing = utp.clone();
    let mut entry = mg_gff::Struct::new(0);
    let old = placeable(&game, &utp).unwrap();
    let texture = mg_preview::replaceable::textures(&game, &old).into_iter().next().unwrap();
    entry.set("OldTexture", mg_gff::Value::resref(ResRef::from_str(&texture.name).unwrap()));
    entry.set("NewTexture", mg_gff::Value::resref(ResRef::from_str("chrome1").unwrap()));
    let mut outer = mg_gff::Struct::new(0);
    outer.set("TextureReplaceLi", mg_gff::Value::List(vec![entry]));
    replacing.set("TextureReplace", mg_gff::Value::Struct(outer));
    let replaced_one = of(K::Placeable, &replacing, alone).unwrap();
    assert_eq!(replaced_one, replaced(&game, old, &replacing));
    assert_ne!(replaced_one, placeable(&game, &utp).unwrap(), "a texture replaced");
    // Encounters and triggers have no model.
    assert!(of_object(&game, K::Trigger, &utp, &items, alone).is_none());
}

/// An item the creature may not wear is not drawn on it, as the game
/// takes it off as it loads the creature (`engine_equipped_items.rs`): a
/// commoner in the cloak the client showed taken off (limited to bards,
/// sorcerers and wizards), and in the same cloak without its properties,
/// which it wears. An armor's own preview is a body that wears it
/// whatever. Both drawn to `target/test-output/previews-worn/commoner_cloak_*.png`.
#[test]
fn what_a_creature_may_not_wear_is_not_drawn() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    // (A human's body of parts with the commoner's class, feats, race and
    // alignment: the commoner's own appearance is a model of its own,
    // which wears no cloak.)
    let own = blueprint(&game, "nw_commale", ResType::UTC).root;
    let mut commoner = CreatureLook::new(6).to_utc();
    for label in ["ClassList", "FeatList", "Race", "GoodEvil", "LawfulChaotic"] {
        commoner.set(label, own.get(label).unwrap().clone());
    }
    let wearing = |cloak: &mg_gff::Struct| {
        let mut utc = commoner.clone();
        let mut worn = cloak.clone();
        worn.id = 0x40;
        utc.set("Equip_ItemList", mg_gff::Value::List(vec![worn]));
        utc
    };
    let limited = blueprint(&game, "nw_aarcl013", ResType::UTI).root;
    let mut plain = limited.clone();
    plain.set("PropertiesList", mg_gff::Value::List(Vec::new()));
    let cloaked = |p: &Preview| p.parts.iter().any(|x| x.model.contains("_cloak_"));
    let worn = creature(&game, &wearing(&plain), &|_| None).unwrap();
    let off = creature(&game, &wearing(&limited), &|_| None).unwrap();
    assert!(cloaked(&worn), "{:?}", models(&worn));
    assert!(!cloaked(&off), "{:?}", models(&off));
    // Heavy armor on the armor's own body, which has no proficiency.
    let plate = blueprint(&game, "nw_aarcl007", ResType::UTI).root;
    assert!(item(&game, &plate).unwrap().parts.iter().any(|x| x.model.contains("chest")));

    let Some(gpu) = gpu() else { return };
    let rm = &game.resman;
    let load = |name: &str| -> Option<Arc<Model>> {
        let data = rm.get_named(name, ResType::MDL).ok()?;
        Model::read(&data).ok().map(Arc::new)
    };
    let dir = mg_testkit::scratch_dir("previews-worn");
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    for (name, preview) in [("worn", &worn), ("off", &off)] {
        let c = Composed::new(&gpu, preview, &load).unwrap();
        let (min, max) = c.bounds();
        let radius = ((max - min).length() * 0.5).max(0.1);
        // (From behind: the cloak hangs there.)
        let camera = Camera::orbit(
            (min + max) * 0.5,
            radius / 20f32.to_radians().sin() * 1.1,
            (-90f32).to_radians(),
            15f32.to_radians(),
        );
        let scene = Scene {
            instances: c.instances(c.idle.as_deref(), 0.5, Mat4::IDENTITY),
            area: AreaLight::default(),
            background: [0.2, 0.25, 0.3],
            ..Default::default()
        };
        let img = r.render_image(&gpu, rm, &scene, &camera, 256, 256);
        let file = std::fs::File::create(dir.join(format!("commoner_cloak_{name}.png"))).unwrap();
        let mut enc = png::Encoder::new(std::io::BufWriter::new(file), img.width, img.height);
        enc.set_color(png::ColorType::Rgba);
        enc.write_header().unwrap().write_image_data(&img.data).unwrap();
    }
}

/// A part whose model names a texture that doesn't exist takes the texture
/// of its own name, as the game does: `pfh0_belt063` names `beltmerged`.
#[test]
fn a_part_naming_a_missing_texture_takes_its_own() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let mut look = CreatureLook::new(6);
    look.gender = 1;
    let mut utc = look.to_utc();
    utc.set("BodyPart_Belt", mg_gff::Value::Byte(63));
    let p = creature(&game, &utc, &|_| None).unwrap();
    let belt = p.parts.iter().find(|x| x.model == "pfh0_belt063").expect("the belt");
    assert_eq!(belt.textures.get("beltmerged").map(String::as_str), Some("pfh0_belt063"));
    // No part of the base game's human bodies is left without a texture
    // that one of its own name (or its fallbacks') would give it; one that
    // exists is replaced only by the part's own (a right foot's mesh names
    // the left's).
    let has = |name: &str| {
        [ResType::PLT, ResType::DDS, ResType::TGA]
            .iter()
            .any(|&t| game.resman.get_named(name, t).is_ok())
    };
    for part in &p.parts {
        for (old, new) in &part.textures {
            assert!(has(new), "{}: {old} -> {new}", part.model);
            assert!(!has(old) || *new == part.model, "{}: {old} -> {new}", part.model);
        }
    }
}

/// A part hangs from a node of the base model: where the base has no such
/// node (a phenotype with another body, as the Vault's bariaur, which has
/// no pelvis or legs), the part isn't drawn, rather than drawn at the feet.
#[test]
fn a_part_whose_node_the_base_lacks_is_not_drawn() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let Some(gpu) = gpu() else { return };
    let rm = &game.resman;
    let load = |name: &str| -> Option<Arc<Model>> {
        let data = rm.get_named(name, ResType::MDL).ok()?;
        Model::read(&data).ok().map(Arc::new)
    };
    let mut p = creature(&game, &CreatureLook::new(6).to_utc(), &|_| None).unwrap();
    let whole = Composed::new(&gpu, &p, &load).unwrap().part_count();
    let pelvis = p.parts.iter_mut().find(|x| x.model.contains("pelvis")).expect("a pelvis");
    pelvis.attach = Some("no_such_node".into());
    let c = Composed::new(&gpu, &p, &load).unwrap();
    assert_eq!(c.part_count(), whole - 1, "the pelvis is left out");
    assert!(c.missing.is_empty(), "and isn't a missing model: {:?}", c.missing);
}

#[test]
fn previews_render() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let Some(gpu) = gpu() else { return };
    let rm = &game.resman;
    let load = |name: &str| -> Option<Arc<Model>> {
        let data = rm.get_named(name, ResType::MDL).ok()?;
        Model::read(&data).ok().map(Arc::new)
    };
    let dir = mg_testkit::scratch_dir("previews");
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    let item_of = items(&game);
    // Creatures and bodies face +Y: seen from the front; held items from
    // the side.
    // An armor whose torso has colors of its own (EE).
    let mut parts = blueprint(&game, "nw_aarcl001", ResType::UTI).root;
    for (channel, color) in [
        (ArmorChannel::Cloth1, 88),
        (ArmorChannel::Cloth2, 88),
        (ArmorChannel::Leather1, 46),
        (ArmorChannel::Leather2, 46),
    ] {
        set_armor_part_color(&mut parts, 7, channel, Some(color));
    }
    let mut drawings = std::collections::HashMap::new();
    let cases: Vec<(&str, Preview)> = vec![
        (
            "nw_hen_bod_05",
            creature(&game, &blueprint(&game, "nw_hen_bod_05", ResType::UTC).root, &item_of)
                .unwrap(),
        ),
        (
            "nw_halfdra002",
            creature(&game, &blueprint(&game, "nw_halfdra002", ResType::UTC).root, &item_of)
                .unwrap(),
        ),
        ("nw_aarcl001", item(&game, &blueprint(&game, "nw_aarcl001", ResType::UTI).root).unwrap()),
        ("part_colors", item(&game, &parts).unwrap()),
        ("nw_wswls001", item(&game, &blueprint(&game, "nw_wswls001", ResType::UTI).root).unwrap()),
        ("nw_arhe001", item(&game, &blueprint(&game, "nw_arhe001", ResType::UTI).root).unwrap()),
        (
            "plc_armoire",
            placeable(&game, &blueprint(&game, "plc_armoire", ResType::UTP).root).unwrap(),
        ),
    ];
    for (name, preview) in cases {
        let c = Composed::new(&gpu, &preview, &load).expect(name);
        assert!(c.missing.is_empty(), "{name}: missing {:?}", c.missing);
        let (min, max) = c.bounds();
        let centre = (min + max) * 0.5;
        let radius = ((max - min).length() * 0.5).max(0.1);
        let yaw = if preview.base.model.starts_with('p') { 90f32 } else { 20.0 };
        let camera = Camera::orbit(
            centre,
            radius / 20f32.to_radians().sin() * 1.1,
            yaw.to_radians(),
            15f32.to_radians(),
        );
        let scene = Scene {
            instances: c.instances(c.idle.as_deref(), 0.5, Mat4::IDENTITY),
            lights: c.point_lights(Mat4::IDENTITY),
            area: AreaLight::default(),
            background: [0.2, 0.25, 0.3],
            ..Default::default()
        };
        let img = r.render_image(&gpu, rm, &scene, &camera, 256, 256);
        let file = std::fs::File::create(dir.join(format!("{name}.png"))).unwrap();
        let mut enc = png::Encoder::new(std::io::BufWriter::new(file), img.width, img.height);
        enc.set_color(png::ColorType::Rgba);
        enc.write_header().unwrap().write_image_data(&img.data).unwrap();
        let bg = [51u8, 64, 77];
        let drawn = img
            .data
            .chunks(4)
            .filter(|p| p[..3].iter().zip(bg).any(|(a, b)| a.abs_diff(b) > 3))
            .count();
        eprintln!("{name}: {} instances, {drawn} pixels drawn", scene.instances.len());
        assert!(drawn > 2000, "{name}: little drawn");
        drawings.insert(name, img.data);
    }
    // The torso's own colors show: its pixels differ, the rest are the same.
    let (plain, own) = (&drawings["nw_aarcl001"], &drawings["part_colors"]);
    let differ = plain.chunks(4).zip(own.chunks(4)).filter(|(a, b)| a != b).count();
    eprintln!("part colors: {differ} pixels differ");
    assert!(differ > 300 && differ < 256 * 256 / 8, "{differ} pixels differ");
}

/// With the game's shaders on (the Shaders switch), blueprint previews are
/// drawn by the stock lit programs: a creature in its robe and cloak
/// (skinned, PLT colors), a weapon, a placeable; each as Moonglow's own
/// shader draws it, within a few levels of 255 on average.
#[test]
fn previews_draw_with_the_game_s_shaders() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let Some(gpu) = gpu() else { return };
    let rm = &game.resman;
    let load = |name: &str| -> Option<Arc<Model>> {
        let data = rm.get_named(name, ResType::MDL).ok()?;
        Model::read(&data).ok().map(Arc::new)
    };
    let dir = mg_testkit::scratch_dir("previews-game-shaders");
    let item_of = items(&game);
    let cases: Vec<(&str, Preview)> = vec![
        (
            "nw_hen_bod_05",
            creature(&game, &blueprint(&game, "nw_hen_bod_05", ResType::UTC).root, &item_of)
                .unwrap(),
        ),
        ("nw_wswls001", item(&game, &blueprint(&game, "nw_wswls001", ResType::UTI).root).unwrap()),
        (
            "plc_armoire",
            placeable(&game, &blueprint(&game, "plc_armoire", ResType::UTP).root).unwrap(),
        ),
    ];
    for (name, preview) in cases {
        let c = Composed::new(&gpu, &preview, &load).expect(name);
        let (min, max) = c.bounds();
        let radius = ((max - min).length() * 0.5).max(0.1);
        let camera = Camera::orbit(
            (min + max) * 0.5,
            radius / 20f32.to_radians().sin() * 1.1,
            40f32.to_radians(),
            15f32.to_radians(),
        );
        let scene = Scene {
            instances: c.instances(c.idle.as_deref(), 0.5, Mat4::IDENTITY),
            lights: c.point_lights(Mat4::IDENTITY),
            area: AreaLight::default(),
            background: [0.2, 0.25, 0.3],
            ..Default::default()
        };
        let mut pictures = Vec::new();
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
        for on in [false, true] {
            r.game_shaders = on;
            let img = r.render_image(&gpu, rm, &scene, &camera, 256, 256);
            if on {
                assert_eq!(r.game_shader_failures(), &[], "{name}");
                assert!(r.drawn.game > 0, "{name}: {:?}", r.drawn);
            }
            let file = format!("{name}_{}.png", if on { "game" } else { "own" });
            let out = std::fs::File::create(dir.join(file)).unwrap();
            let mut enc = png::Encoder::new(std::io::BufWriter::new(out), img.width, img.height);
            enc.set_color(png::ColorType::Rgba);
            enc.write_header().unwrap().write_image_data(&img.data).unwrap();
            pictures.push(img.data);
        }
        let n = pictures[0].len() / 4;
        let sum: u64 = (pictures[0].chunks(4).zip(pictures[1].chunks(4)))
            .map(|(a, b)| (0..3).map(|i| u64::from(a[i].abs_diff(b[i]))).sum::<u64>())
            .sum();
        let mean = sum as f64 / (3 * n) as f64;
        eprintln!("{name}: the game's shaders differ by {mean:.2} of 255 on average");
        assert!(mean < 4.0, "{name}: {mean}");
    }
}

/// Under armor, a body part shows the creature's own where the armor's
/// is bare skin (part 1), and the armor's where it covers it (GitHub issue
/// 5: a jackalwere's legs and paws were a human's under its armor).
#[test]
fn a_creature_s_own_parts_show_where_its_armor_is_bare() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let mut utc = CreatureLook::new(6).to_utc();
    utc.set("BodyPart_RBicep", mg_gff::Value::Byte(2));
    let mut worn = mg_gff::Struct::new(2);
    worn.set("EquippedRes", mg_gff::Value::resref("worn".parse().unwrap()));
    utc.set("Equip_ItemList", mg_gff::Value::List(vec![worn]));
    let armor = |_: ResRef| -> Option<Gff> {
        let mut g = Gff::new(*b"UTI ");
        g.root.set("BaseItem", mg_gff::Value::Int(16));
        for (field, _) in mg_rules::items::ARMOR_PARTS {
            let n = if field == "ArmorPart_Torso" { 5 } else { 1 };
            g.root.set(field, mg_gff::Value::Byte(n));
        }
        g.root.set("ArmorPart_Robe", mg_gff::Value::Byte(0));
        Some(g)
    };
    let preview = creature(&game, &utc, &armor).unwrap();
    let models = models(&preview);
    assert!(models.contains(&"pmh0_bicepr002"), "the creature's own arm: {models:?}");
    assert!(models.contains(&"pmh0_bicepl001"), "{models:?}");
    assert!(models.contains(&"pmh0_chest005"), "the armor's chest: {models:?}");
    // Where the creature has no part of its own (no field: a commoner made
    // a human), the armor's bare skin shows none, as in the client
    // (`client_render.rs`'s `reading_part_scopes`: no arms).
    utc.remove("BodyPart_RBicep");
    utc.remove("BodyPart_LBicep");
    let bare = creature(&game, &utc, &armor).unwrap();
    let models = self::models(&bare);
    assert!(
        !models.iter().any(|m| m.starts_with("pmh0_bicep")),
        "no arms where neither has one: {models:?}"
    );
    assert!(models.contains(&"pmh0_chest005"), "{models:?}");
}

/// A helmet whose model isn't there is drawn as its base item's
/// `DefaultModel` (the bag) in the head's place, as the client draws it
/// (`client_render.rs`'s `reading_missing_helmet_model`); one that is
/// there, as itself.
#[test]
fn a_helmet_without_its_model_is_the_bag() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let mut utc = CreatureLook::new(6).to_utc();
    let mut worn = mg_gff::Struct::new(1);
    worn.set("EquippedRes", mg_gff::Value::resref("worn".parse().unwrap()));
    utc.set("Equip_ItemList", mg_gff::Value::List(vec![worn]));
    for (part, want) in [(2u8, "helm_002"), (250, "it_bag")] {
        let helmet = |_: ResRef| -> Option<Gff> {
            let mut g = Gff::new(*b"UTI ");
            g.root.set("BaseItem", mg_gff::Value::Int(17));
            g.root.set("ModelPart1", mg_gff::Value::Byte(part));
            Some(g)
        };
        let preview = creature(&game, &utc, &helmet).unwrap();
        let models = models(&preview);
        assert!(models.contains(&want), "helmet {part}: {models:?}");
        assert!(!models.iter().any(|m| m.contains("_head")), "no head under it: {models:?}");
        let p = preview.parts.iter().find(|p| p.model == want).unwrap();
        assert_eq!(p.attach.as_deref(), Some("head_g"));
    }
}

/// A creature holding an item that names no model at all (a base item
/// row with no `ItemClass`, as a hak's row not yet filled in, or one whose
/// hak is not installed) is drawn without it, as it is drawn without a
/// helmet or a cloak whose model is nowhere: the whole creature was left
/// undrawn for its weapon (the review's M13; what the game draws of such
/// an item was not read from the client).
#[test]
fn a_creature_holding_what_has_no_model_is_drawn_without_it() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let mut utc = CreatureLook::new(6).to_utc();
    let held = |slot: u32, name: &str| {
        let mut s = mg_gff::Struct::new(slot);
        s.set("EquippedRes", mg_gff::Value::resref(name.parse().unwrap()));
        s
    };
    utc.set(
        "Equip_ItemList",
        mg_gff::Value::List(vec![held(0x10, "nothing"), held(0x20, "torch")]),
    );
    // (baseitems.2da row 84 is padding: no item class, no default model.)
    let items = |r: ResRef| -> Option<Gff> {
        let mut g = Gff::new(*b"UTI ");
        let torch = r.to_string() == "torch";
        g.root.set("BaseItem", mg_gff::Value::Int(if torch { 15 } else { 84 }));
        for part in ["ModelPart1", "ModelPart2", "ModelPart3"] {
            g.root.set(part, mg_gff::Value::Byte(1));
        }
        Some(g)
    };
    let preview = creature(&game, &utc, &items).unwrap();
    assert_eq!(preview.base.model, "pmh0");
    assert!(models(&preview).contains(&"pmh0_chest001"), "{:?}", models(&preview));
    let at =
        |node: &str| preview.parts.iter().filter(|p| p.attach.as_deref() == Some(node)).count();
    assert_eq!((at("rhand"), at("lhand")), (0, 1), "the other hand's torch is drawn");
}

/// The game's torch (`nw_it_torch001`: base item 15, Light bright and
/// yellow) held in a commoner's left hand raises his arm (`torchl`, his
/// skeleton's supermodels') and lights around him as the client does
/// (`part_emitters_torch_light`): `fx_light_clr`'s `Yello_20m`, the color
/// 1.75, 1.5, 1 to 13.3 m, ahead of and above his `headconjure`, casting
/// shadows. Without it, neither.
#[test]
fn the_game_s_torch_raises_the_arm_and_lights() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let utc = blueprint(&game, "nw_commale", ResType::UTC).root;
    let mut held = utc.clone();
    let mut torch = mg_gff::Struct::new(0x20);
    torch.set("EquippedRes", mg_gff::Value::resref("nw_it_torch001".parse().unwrap()));
    held.set("Equip_ItemList", mg_gff::Value::List(vec![torch]));
    let preview = creature(&game, &held, &items(&game)).unwrap();
    assert_eq!(preview.overlay.as_deref(), Some(mg_preview::TORCH_OVERLAY));
    let light = &preview.effect_lights[..];
    assert_eq!(light.len(), 1, "{light:?}");
    assert_eq!(
        (light[0].model.as_str(), light[0].animation.as_str()),
        ("fx_light_clr", "Yello_20m")
    );
    assert!(light[0].shadows);
    let bare = creature(&game, &utc, &items(&game)).unwrap();
    assert_eq!((bare.overlay, bare.effect_lights.len()), (None, 0));
    let Some(gpu) = gpu() else { return };
    let rm = &game.resman;
    let load = |name: &str| -> Option<Arc<Model>> {
        Model::read(&rm.get_named(name, ResType::MDL).ok()?).ok().map(Arc::new)
    };
    let c = Composed::new(&gpu, &preview, &load).unwrap();
    assert!(c.animations().iter().any(|a| a == "torchl"), "{:?}", c.animations());
    let lights = c.point_lights(Mat4::IDENTITY);
    let lit = lights.iter().find(|l| (l.cutoff - 13.3 * 2.0 * 1.75).abs() < 1e-3);
    let l = lit.unwrap_or_else(|| panic!("{lights:?}"));
    assert!(l.color.abs_diff_eq((Vec3::new(1.0, 1.5 / 1.75, 1.0 / 1.75)).powf(2.2), 1e-4));
    assert!(l.casts_shadows && l.position.z > 2.5 && l.position.y > 0.4, "{l:?}");
    // His left hand up, above his head's base, as the client holds it.
    let drawn = c.instances(c.idle.as_deref(), 0.0, Mat4::IDENTITY);
    let plain = Composed::new(&gpu, &Preview { overlay: None, ..preview.clone() }, &load).unwrap();
    let down = plain.instances(plain.idle.as_deref(), 0.0, Mat4::IDENTITY);
    let lhand = c.base().model.nodes.iter().position(|n| n.name == "lhand").unwrap();
    let z = |i: &[mg_render::Instance]| i[0].pose.as_ref().unwrap()[lhand].w_axis.z;
    assert!(z(&drawn) > 1.6 && z(&down) < 1.0, "{} {}", z(&drawn), z(&down));
}

/// A torch-bearer's whole arm is `torchl`'s, as the client holds it
/// (`torch_arm_held_as_the_client_holds_it`, which found the torch's
/// model where this pose puts it and 160 pixels from where an upper arm
/// left to the idle would): on a bandit (`nw_bandit001`, `c_ynpc_h_m03`)
/// every node the overlay keys turns as its key says, his upper arm
/// (`lbicep_g`) too, and every other node as his idle (`pause1`) has it.
/// So his upper arm points ahead, about level, and his forearm up, the
/// hand above the shoulder and well ahead of it: what the client's
/// pictures from each side show.
#[test]
fn a_torch_bearer_s_whole_arm_is_the_overlay_s() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let mut utc = blueprint(&game, "nw_bandit001", ResType::UTC).root;
    let mut worn = utc.list("Equip_ItemList").map(<[_]>::to_vec).unwrap_or_default();
    let mut torch = mg_gff::Struct::new(0x20);
    torch.set("EquippedRes", mg_gff::Value::resref("nw_it_torch001".parse().unwrap()));
    worn.push(torch);
    utc.set("Equip_ItemList", mg_gff::Value::List(worn));
    let preview = creature(&game, &utc, &items(&game)).unwrap();
    assert_eq!(preview.base.model, "c_ynpc_h_m03");
    assert_eq!(preview.overlay.as_deref(), Some(mg_preview::TORCH_OVERLAY));
    let Some(gpu) = gpu() else { return };
    let rm = &game.resman;
    let load = |name: &str| -> Option<Arc<Model>> {
        Model::read(&rm.get_named(name, ResType::MDL).ok()?).ok().map(Arc::new)
    };
    let c = Composed::new(&gpu, &preview, &load).unwrap();
    assert_eq!(c.idle.as_deref(), Some("pause1"));
    let t = 0.5;
    let drawn = c.instances(c.idle.as_deref(), t, Mat4::IDENTITY);
    let pose = drawn[0].pose.as_ref().unwrap();
    let plain = Composed::new(&gpu, &Preview { overlay: None, ..preview.clone() }, &load).unwrap();
    let idling = plain.instances(plain.idle.as_deref(), t, Mat4::IDENTITY);
    let idle = idling[0].pose.as_ref().unwrap();
    let body = &c.base().model;
    let node = |name: &str| body.nodes.iter().position(|n| n.name == name).unwrap();
    // Each node's turn against its parent, from the pose.
    let turn = |pose: &[Mat4], i: usize| {
        let local = match body.nodes[i].parent {
            Some(p) => pose[p].inverse() * pose[i],
            None => pose[i],
        };
        local.to_scale_rotation_translation().1
    };
    // (The same turn: q and -q are one.)
    let same = |a: glam::Quat, b: glam::Quat| 1.0 - a.dot(b).abs() < 1e-5;
    let anims = load("a_ba_non_combat").unwrap();
    let over = anims.animations.iter().find(|a| a.name == "torchl").unwrap();
    let mut keyed = Vec::new();
    for n in &over.nodes {
        let Some(key) = n.controllers.iter().find(|k| k.name == "orientation") else { continue };
        let Some(i) = body.nodes.iter().position(|b| b.name.eq_ignore_ascii_case(&n.name)) else {
            // (A shoulder pad's bone and `lshould_g`: not this body's.)
            continue;
        };
        let q = glam::Quat::from_slice(key.row(0)).normalize();
        let got = turn(pose, i);
        assert!(same(got, q), "{}: {got:?}, keyed {q:?}", n.name);
        keyed.push(i);
    }
    let arm = ["lbicep_g", "lforearm_g", "lforearm", "lhand_g", "lhand"].map(node);
    keyed.sort_unstable();
    assert_eq!(keyed, {
        let mut a = arm.to_vec();
        a.sort_unstable();
        a
    });
    for (i, n) in body.nodes.iter().enumerate() {
        if !keyed.contains(&i) {
            let (a, b) = (turn(pose, i), turn(idle, i));
            assert!(same(a, b), "{}: {a:?}, idling {b:?}", n.name);
        }
    }
    // (The idle alone turns the upper arm a little: 12 degrees.)
    let lifted = turn(pose, arm[0]).angle_between(turn(idle, arm[0])).to_degrees();
    assert!(lifted > 60.0, "the upper arm, from its idle: {lifted}");
    // The creature faces +y: the upper arm ahead, the forearm up.
    let at = |name: &str| pose[node(name)].w_axis.truncate();
    let (shoulder, elbow, hand) = (at("lbicep_g"), at("lforearm_g"), at("lhand_g"));
    let (upper, fore) = ((elbow - shoulder).normalize(), (hand - elbow).normalize());
    eprintln!("shoulder {shoulder:?} elbow {elbow:?} hand {hand:?}; upper {upper:?} fore {fore:?}");
    assert!(upper.y > 0.8 && upper.z.abs() < 0.35, "the upper arm: {upper:?}");
    assert!(fore.z > 0.6, "the forearm: {fore:?}");
    assert!(hand.z > shoulder.z + 0.1 && hand.y > shoulder.y + 0.3, "{hand:?} {shoulder:?}");
    let down = idle[node("lhand_g")].w_axis.truncate();
    assert!(down.z < shoulder.z - 0.4, "idling, the hand hangs: {down:?}");
}

/// A cloak moves with the bones of the body wearing it: on an elf (whose
/// skeleton plays the human animations at 0.894 of their size, while her
/// cloak's model has no scale of its own) its bones are where hers are,
/// not at a human's height, over her face.
#[test]
fn a_cloak_sits_on_a_smaller_body_s_shoulders() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let Some(gpu) = gpu() else { return };
    let rm = &game.resman;
    let load = |name: &str| -> Option<Arc<Model>> {
        Model::read(&rm.get_named(name, ResType::MDL).ok()?).ok().map(Arc::new)
    };
    // An elf woman in the Great Cloak (cloakmodel.2da row 3).
    let mut look = CreatureLook::new(1);
    look.gender = 1;
    let mut utc = look.to_utc();
    let mut worn = mg_gff::Struct::new(0x40);
    worn.set("ModelPart1", mg_gff::Value::Byte(3));
    utc.set("Equip_ItemList", mg_gff::Value::List(vec![worn]));
    let preview = creature(&game, &utc, &|_| None).unwrap();
    let c = Composed::new(&gpu, &preview, &load).unwrap();
    let drawn = c.instances(c.idle.as_deref(), 0.5, Mat4::IDENTITY);
    let named = |name: &str| drawn.iter().find(|i| i.model.model.name.eq_ignore_ascii_case(name));
    let (body, cloak) = (named("pfe0").unwrap(), named("pfe0_cloak_002").expect("the cloak"));
    let at = |i: &mg_render::scene::Instance, node: &str| {
        let n = i.model.model.nodes.iter().position(|n| n.name.eq_ignore_ascii_case(node))?;
        Some(i.pose.as_ref()?[n].w_axis.truncate())
    };
    for node in ["rootdummy", "torso_g", "neck_g"] {
        let (Some(hers), Some(its)) = (at(body, node), at(cloak, node)) else { continue };
        assert!(hers.distance(its) < 0.01, "{node}: the body's at {hers}, the cloak's at {its}");
    }
    assert!(at(cloak, "rootdummy").is_some(), "the cloak has the body's bones");
}

/// A creature's box is around it as it stands (its pause), not around its
/// model at rest: a dragon at rest lies stretched out, and its box in an
/// area was several times the dragon drawn.
#[test]
fn a_dragon_s_box_is_around_its_pause_not_its_rest() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let Some(gpu) = gpu() else { return };
    let rm = &game.resman;
    let load = |name: &str| -> Option<Arc<Model>> {
        let data = rm.get_named(name, ResType::MDL).ok()?;
        Model::read(&data).ok().map(Arc::new)
    };
    let utc = blueprint(&game, "nw_drgred001", ResType::UTC);
    let p = creature(&game, &utc.root, &|_| None).unwrap();
    let c = Composed::new(&gpu, &p, &load).unwrap();
    let size = |(min, max): (glam::Vec3, glam::Vec3)| max - min;
    let (rest, pause) = (size(c.bounds()), size(c.bounds_in(c.idle.as_deref(), 0.0)));
    eprintln!("idle {:?}: at rest {rest:?}, in its pause {pause:?}", c.idle);
    assert!(c.idle.is_some());
    assert!(pause.y < rest.y * 0.8, "shorter than stretched out: {pause:?} against {rest:?}");
    // Its wings are skinned: folded in its pause, they are counted where
    // their bones put them, not spread as they were bound.
    assert!(pause.z < rest.z * 0.8, "lower than with wings spread: {pause:?} against {rest:?}");
    // And a click is tried against it as it stands, where its box is (it
    // was tried against its rest, which lies far out of the box): rays
    // straight down over both boxes, a grid of them.
    let stance = c.stance(c.idle.as_deref(), 0.0);
    let (posed_box, rest_box) = (c.bounds_of(&stance), c.bounds());
    let posed = c.prepare_pick(&stance);
    let still = c.prepare_pick(&c.stance(None, 0.0));
    assert_eq!(posed.bounds(), posed_box);
    assert_eq!(still.bounds(), rest_box);
    let (low, high) = (posed_box.0.min(rest_box.0), posed_box.1.max(rest_box.1));
    let inside = |p: glam::Vec3, (min, max): (glam::Vec3, glam::Vec3)| {
        p.x >= min.x - 0.01 && p.x <= max.x + 0.01 && p.y >= min.y - 0.01 && p.y <= max.y + 0.01
    };
    let (mut posed_hits, mut rest_outside) = (0, 0);
    for i in 0..40 {
        for j in 0..40 {
            let at = glam::Vec3::new(
                low.x + (high.x - low.x) * (i as f32 + 0.5) / 40.0,
                low.y + (high.y - low.y) * (j as f32 + 0.5) / 40.0,
                high.z + 1.0,
            );
            let down = glam::Vec3::NEG_Z;
            let hit = posed.ray_hit(at, down);
            let rest_hit = still.ray_hit(at, down);
            // Check against individual rays across both boxes without
            // skinning the whole model again at every point of the grid.
            if i % 8 == 4 && j % 8 == 4 {
                assert_eq!(hit, c.ray_hit_in(&stance, at, down));
                assert_eq!(rest_hit, c.ray_hit(at, down));
            }
            if hit.is_some() {
                posed_hits += 1;
                assert!(inside(at, posed_box), "a hit at {at:?} out of the box {posed_box:?}");
            }
            if rest_hit.is_some() && !inside(at, posed_box) {
                rest_outside += 1;
            }
        }
    }
    assert!(posed_hits > 20, "the dragon as it stands is met: {posed_hits}");
    assert!(rest_outside > 20, "at rest it lies out of the box: {rest_outside}");
}

/// Every surface a ray straight down crosses, with the way each faces: the
/// game's Table (placeables.2da row 97, `PLC_M05`) at its middle, its
/// tabletop's top facing up and its underside facing down, between 0.7
/// and 0.9 m (its tabletop node is at 0.8, its edges up to 0.9). Page Up
/// in the area view sets things on the first, not the second.
#[test]
fn a_ray_down_through_a_table_meets_its_top_facing_up() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let Some(gpu) = gpu() else { return };
    let rm = &game.resman;
    let load = |name: &str| -> Option<Arc<Model>> {
        let data = rm.get_named(name, ResType::MDL).ok()?;
        Model::read(&data).ok().map(Arc::new)
    };
    let mut utp = blueprint(&game, "plc_chest1", ResType::UTP).root;
    utp.set("Appearance", mg_gff::Value::Dword(97));
    let c = Composed::new(&gpu, &placeable(&game, &utp).unwrap(), &load).unwrap();
    let stance = c.stance(None, 0.0);
    let from = glam::Vec3::new(0.0, 0.0, 10.0);
    let crossings = c.ray_crossings_in(&stance, from, glam::Vec3::NEG_Z);
    let at = |t: f32| from.z - t;
    // (Flat ones: an edge's sides may be crossed too.)
    let flat: Vec<(f32, f32)> =
        crossings.iter().filter(|(_, n)| n.z.abs() >= 0.7).map(|&(t, n)| (at(t), n.z)).collect();
    let up: Vec<f32> = flat.iter().filter(|f| f.1 > 0.0).map(|f| f.0).collect();
    let down: Vec<f32> = flat.iter().filter(|f| f.1 < 0.0).map(|f| f.0).collect();
    assert_eq!(up.len(), 1, "one top: {flat:?}");
    assert!((0.8..0.9).contains(&up[0]), "the tabletop's top: {flat:?}");
    assert_eq!(down.len(), 1, "one underside: {flat:?}");
    assert!((0.7..up[0]).contains(&down[0]), "below the top: {flat:?}");
    // The nearest of them is the click's.
    let nearest = c.ray_hit_in(&stance, from, glam::Vec3::NEG_Z).unwrap();
    let first = crossings.iter().map(|c| c.0).fold(f32::MAX, f32::min);
    assert_eq!(nearest, first);
    // Cut through the tabletop. Its underside is still on the same model.
    let below = |t| at(t) < (up[0] + down[0]) * 0.5;
    let hit = c.ray_hit_in_where(&stance, from, glam::Vec3::NEG_Z, below);
    assert_eq!(hit.map(at), Some(down[0]));
    let kept = c.prepare_pick(&stance);
    assert_eq!(kept.ray_hit_where(from, glam::Vec3::NEG_Z, below), hit);
    assert_eq!(kept.ray_hit_where(from, glam::Vec3::NEG_Z, |_| false), None);
}

/// A look at creatures of custom content (GitHub issue 5): `MG_PROBE_USER`
/// a user directory with the haks, `MG_PROBE_HAKS` their names (top
/// first, comma-separated), `MG_PROBE_UTC` the blueprints' files.
#[test]
#[ignore = "a look at custom content"]
fn probe_custom_creatures() {
    let (Some(root), Ok(user)) = (mg_testkit::nwn_root(), std::env::var("MG_PROBE_USER")) else {
        return;
    };
    let install = GameInstall::new(&root, Some(std::path::PathBuf::from(user)), "en");
    let mut game = shared_game(&install.root, install.user_dir.clone());
    let haks = std::env::var("MG_PROBE_HAKS").unwrap_or_default();
    let haks: Vec<&str> = haks.split(',').filter(|h| !h.is_empty()).collect();
    game.resman.add_haks(&install, &haks).unwrap();
    let gpu = gpu().unwrap();
    let dir = mg_testkit::scratch_dir("probe-creatures");
    let files = std::env::var("MG_PROBE_UTC").unwrap_or_default();
    let folder =
        std::path::Path::new(files.split(',').next().unwrap()).parent().unwrap().to_owned();
    let rm = &game.resman;
    let load = |name: &str| -> Option<Arc<Model>> {
        Model::read(&rm.get_named(name, ResType::MDL).ok()?).ok().map(Arc::new)
    };
    let item_of = |r: ResRef| -> Option<Gff> {
        let local = folder.join(format!("{r}.uti"));
        let data = std::fs::read(local)
            .ok()
            .or_else(|| rm.get_named(r.as_str()?, ResType::UTI).ok().map(|d| d.into_owned()))?;
        Gff::read(&data).ok()
    };
    let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    for file in files.split(',') {
        // (A number: an appearance row, as a creature of it.)
        let preview = match file.parse::<u16>() {
            Ok(row) => {
                // (`MG_PROBE_GENDER`, and `MG_PROBE_CLOAK` a cloakmodel.2da row worn.)
                let env = |n: &str| std::env::var(n).ok().and_then(|v| v.parse::<u8>().ok());
                let mut look = CreatureLook::new(row);
                look.gender = env("MG_PROBE_GENDER").unwrap_or(0);
                let mut utc = look.to_utc();
                if let Some(cloak) = env("MG_PROBE_CLOAK") {
                    let mut worn = mg_gff::Struct::new(0x40);
                    worn.set("ModelPart1", mg_gff::Value::Byte(cloak));
                    utc.set("Equip_ItemList", mg_gff::Value::List(vec![worn]));
                }
                creature(&game, &utc, &item_of).unwrap()
            }
            Err(_) => {
                let utc = Gff::read(&std::fs::read(file).unwrap()).unwrap();
                creature(&game, &utc.root, &item_of).unwrap()
            }
        };
        eprintln!("  idle {:?}", preview.idle);
        eprintln!("{file}: {:?}", models(&preview));
        let c = Composed::new(&gpu, &preview, &load).unwrap();
        eprintln!("  missing {:?}", c.missing);
        let (min, max) = c.bounds();
        let centre = (min + max) * 0.5;
        let radius = ((max - min).length() * 0.5).max(0.1);
        let camera = Camera::orbit(
            centre,
            radius / 20f32.to_radians().sin() * 1.1,
            90f32.to_radians(),
            15f32.to_radians(),
        );
        let scene = Scene {
            instances: c.instances(c.idle.as_deref(), 0.5, Mat4::IDENTITY),
            lights: c.point_lights(Mat4::IDENTITY),
            area: AreaLight::default(),
            background: [0.2, 0.25, 0.3],
            ..Default::default()
        };
        let img = r.render_image(&gpu, rm, &scene, &camera, 384, 384);
        let name = std::path::Path::new(file).file_stem().unwrap().to_string_lossy().into_owned();
        let out = std::fs::File::create(dir.join(format!("{name}.png"))).unwrap();
        let mut enc = png::Encoder::new(std::io::BufWriter::new(out), img.width, img.height);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(&img.data).unwrap();
    }
}

/// A cloak of a base item of a module's own lies as that base item's
/// `DefaultModel`, the game's model of a cloak dropped being its own
/// cloaks' alone (seen in the client: `reading_custom_cloak_base_item` in
/// `client_render.rs`): two copies of the cloak's row, one naming a torch
/// and one the bag.
#[test]
fn a_cloak_of_a_base_item_of_its_own_lies_as_its_model() {
    let root = mg_testkit::corpus!();
    let base = shared_game(&root, None);
    let table = base.resman.get_named("baseitems", ResType::TWODA).unwrap();
    let mut table = String::from_utf8_lossy(&table).into_owned();
    let row: Vec<String> = table
        .lines()
        .find(|l| l.split_whitespace().next() == Some("80"))
        .unwrap()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    let header: Vec<&str> = table.lines().nth(2).unwrap().split_whitespace().collect();
    let column = header.iter().position(|c| *c == "DefaultModel").unwrap() + 1;
    let next = table.lines().count() - 3;
    if !table.ends_with('\n') {
        table.push('\n');
    }
    for (i, model) in ["it_torch_000", "it_bag"].into_iter().enumerate() {
        let mut new = row.clone();
        new[0] = (next + i).to_string();
        new[column] = model.into();
        table += &(new.join(" ") + "\n");
    }
    let user = mg_testkit::scratch_dir("preview_custom_cloak");
    std::fs::create_dir_all(user.join("override")).unwrap();
    std::fs::write(user.join("override/baseitems.2da"), table).unwrap();
    let game = shared_game(&root, Some(user));
    let mut cloak = blueprint(&game, "nw_maarcl055", ResType::UTI).root;
    let mut lying = |base_item: usize| {
        cloak.set("BaseItem", mg_gff::Value::Int(base_item as i32));
        let p = mg_preview::item_placed(&game, &cloak).unwrap();
        models(&p).into_iter().map(str::to_string).collect::<Vec<_>>()
    };
    assert_eq!(lying(80), ["gi_cloak01"], "the game's own");
    assert_eq!(lying(next), ["it_torch_000"], "its DefaultModel");
    assert_eq!(lying(next + 1), ["it_bag"], "the bag it names");
}

/// Armour and a cloak lying in an area are the game's models of them
/// dropped, not what a wearer shows (a builder's area showed a man
/// standing where a tunic lay, and a cloak hanging from nothing); a sword
/// lies there as itself.
#[test]
fn what_is_only_worn_lies_in_an_area_as_aurora_shows_it() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let placed = |name: &str| {
        let uti = blueprint(&game, name, ResType::UTI);
        mg_preview::item_placed(&game, &uti.root).unwrap()
    };
    // Armor: the game's model of armor dropped, by its weight (cloth,
    // leather, chain, plate), no body.
    let dropped =
        |name: &str| models(&placed(name)).into_iter().map(str::to_string).collect::<Vec<_>>();
    // (As Aurora lays one of each torso ACBONUS, 0 to 8: captured
    // 2026-10-30.)
    assert_eq!(dropped("nw_cloth001"), ["gi_armor01"]);
    assert_eq!(dropped("nw_aarcl009"), ["gi_armor01"], "padded (1): the tunic");
    assert_eq!(dropped("nw_aarcl001"), ["gi_armor04"], "leather (2)");
    assert_eq!(dropped("nw_aarcl002"), ["gi_armor04"], "3");
    assert_eq!(dropped("nw_aarcl012"), ["gi_armor03"], "4");
    assert_eq!(dropped("nw_aarcl004"), ["gi_armor03"], "chain (5)");
    assert_eq!(dropped("nw_aarcl011"), ["gi_armor02"], "6");
    assert_eq!(dropped("nw_aarcl007"), ["gi_armor02"], "full plate (8)");
    // A cloak: the game's model of a cloak dropped, folded, in the
    // cloak's colors.
    let cloak = placed("nw_aarcl013");
    assert_eq!(models(&cloak), ["gi_cloak01"]);
    let colors = cloak.base.colors.expect("the cloak's colors");
    assert_eq!((colors[4], colors[5], colors[6]), (92, 99, 58), "cloth 1, cloth 2, leather 1");
    // With an environment map, as worn (cloakmodel.2da's `default`): a
    // palette's alpha shows it, a shiny color's. Without one the alpha
    // was drawn see-through (a builder saw the floor through a cloak
    // Aurora draws solid and shiny). Armor dropped has the items' one.
    // (`default`: the area's, as the game binds it; `chrome1` with none.)
    assert_eq!(cloak.base.env_map.as_deref(), Some("default"));
    assert_eq!(placed("nw_aarcl004").base.env_map.as_deref(), Some("chrome1"));
    // As it is worn: a body's parts.
    let worn = item(&game, &blueprint(&game, "nw_aarcl001", ResType::UTI).root).unwrap();
    assert!(models(&worn).len() > 5);
    // A sword is its own model, there too.
    let sword = blueprint(&game, "nw_wswls001", ResType::UTI);
    let lying = mg_preview::item_placed(&game, &sword.root).unwrap();
    assert_eq!(models(&lying), models(&item(&game, &sword.root).unwrap()));
    // Its own models reflect the area's map (`default`), lying and held:
    // a small shield lying in `tin01` shows its copper map in the client
    // (`batch6_item_env_map_own_model`), and one held reflects the area's
    // map too (`chrome1_helmet_reflection_look` with `MG_CHROME_HELD`).
    let shield = blueprint(&game, "nw_ashsw001", ResType::UTI);
    let lying = mg_preview::item_placed(&game, &shield.root).unwrap();
    assert_eq!(lying.base.env_map.as_deref(), Some("default"));
    let held = item(&game, &shield.root).unwrap();
    assert_eq!(held.base.env_map.as_deref(), Some("default"));
    // How each is turned where it lies: baseitems.2da's RotateOnGround.
    let turn =
        |name: &str| mg_preview::ground_turn(&game, &blueprint(&game, name, ResType::UTI).root);
    assert_eq!(turn("nw_wswls001"), 1, "a sword on its flat");
    assert_eq!(turn("nw_it_mpotion001"), 2, "a potion stood up");
    assert_eq!(turn("nw_aarcl001"), 0, "armor as its model is");
    assert_eq!(turn("nw_aarcl013"), 0, "a cloak as its model is");
}

/// A body part is drawn with its own texture where it has one, though its
/// mesh names another part's: the game's thigh 3 names thigh 2's, and was
/// drawn in thigh 2's (GitHub issue 5: "shows part 2").
#[test]
fn a_body_part_wears_its_own_texture_whatever_its_mesh_names() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let mut armor = blueprint(&game, "nw_aarcl001", ResType::UTI);
    for label in ["ArmorPart_LThigh", "ArmorPart_RThigh"] {
        armor.root.set(label, mg_gff::Value::Byte(3));
        let wide = mg_rules::items::wide_label(label);
        if armor.root.get(&wide).is_some() {
            armor.root.set(&wide, mg_gff::Value::Word(3));
        }
    }
    let worn = item(&game, &armor.root).unwrap();
    let thigh = worn.parts.iter().find(|p| p.model == "pmh0_legl003").expect("the left thigh");
    assert_eq!(thigh.textures.get("pmh0_legl002").map(String::as_str), Some("pmh0_legl003"));
    let right = worn.parts.iter().find(|p| p.model == "pmh0_legr003").expect("the right thigh");
    assert!(right.textures.values().all(|t| t == "pmh0_legr003"), "{:?}", right.textures);
}

/// An armor's part 0 is no part: where it is worn, the wearer's own part
/// shows (the client draws a bare arm and leg under armor whose left
/// parts are 0: `creatures_look` with `MG_WORN=1
/// MG_PARTS=LBicep=0,LFArm=0,...`), and where the wearer has none either,
/// nothing does (a builder's report: 0 couldn't be chosen).
#[test]
fn an_armor_s_part_0_leaves_its_wearer_s_own() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let mut armor = blueprint(&game, "nw_aarcl001", ResType::UTI);
    let before = mg_rules::items::part_number(&armor.root, "ArmorPart_LBicep").unwrap();
    assert!(before > 1, "the armor's own bicep to start with");
    armor.root.set("ArmorPart_LBicep", mg_gff::Value::Byte(0));
    let wide = mg_rules::items::wide_label("ArmorPart_LBicep");
    if armor.root.get(&wide).is_some() {
        armor.root.set(&wide, mg_gff::Value::Word(0));
    }
    // On its own, worn by the preview's body: the body's bare arm.
    let worn = item(&game, &armor.root).unwrap();
    let alone = models(&worn);
    assert!(alone.contains(&"pmh0_bicepl001"), "the body's own bicep: {alone:?}");
    assert!(!alone.contains(&format!("pmh0_bicepl{before:03}").as_str()), "{alone:?}");
    assert!(!alone.iter().any(|m| m.ends_with("bicepl000")), "no part 0 model: {alone:?}");
    // On a creature whose own left bicep is 0 as well: nothing there.
    let mut utc = CreatureLook::new(6).to_utc();
    utc.set("BodyPart_LBicep", mg_gff::Value::Byte(0));
    let mut slot = mg_gff::Struct::new(2);
    slot.set("EquippedRes", mg_gff::Value::resref("worn".parse().unwrap()));
    utc.set("Equip_ItemList", mg_gff::Value::List(vec![slot]));
    let on = creature(&game, &utc, &|_| Some(armor.clone())).unwrap();
    let models = models(&on);
    assert!(!models.iter().any(|m| m.contains("bicepl")), "no left bicep: {models:?}");
    assert!(models.iter().any(|m| m.contains("bicepr")), "the right one: {models:?}");
}

/// A head of 0 is no head, and so is no `Appearance_Head` at all: the
/// client draws the neck alone for both (`client_render.rs`'s
/// `heads_look`; a builder's report on 2.0.0 had head 1 drawn for 0).
#[test]
fn a_head_of_0_is_no_head() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let heads = |utc: &mg_gff::Struct| -> Vec<String> {
        let c = creature(&game, utc, &|_| None).unwrap();
        models(&c).into_iter().filter(|m| m.contains("_head")).map(str::to_string).collect()
    };
    let mut utc = CreatureLook::new(6).to_utc();
    assert_eq!(heads(&utc), ["pmh0_head001"]);
    utc.set("Appearance_Head", mg_gff::Value::Byte(2));
    assert_eq!(heads(&utc), ["pmh0_head002"]);
    utc.set("Appearance_Head", mg_gff::Value::Byte(0));
    assert!(heads(&utc).is_empty(), "head 0: {:?}", heads(&utc));
    utc.fields.retain(|f| f.label.to_string_lossy() != "Appearance_Head");
    assert!(heads(&utc).is_empty(), "no field: {:?}", heads(&utc));
    // The EE twin's 0 too, over a byte field's 1.
    utc.set("Appearance_Head", mg_gff::Value::Byte(1));
    utc.set(&mg_rules::items::wide_label("Appearance_Head"), mg_gff::Value::Word(0));
    assert!(heads(&utc).is_empty(), "the twin's 0: {:?}", heads(&utc));
}

/// An elf's chest 3 names the human's chest 4 and has no texture of its
/// own name: the game draws it in the human's chest 3 (seen in the client,
/// `creatures_look` with `MG_PARTS=Torso=3`).
#[test]
fn a_race_s_body_part_wears_the_human_s_texture_of_its_name() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let mut utc = CreatureLook::new(1).to_utc();
    utc.set("BodyPart_Torso", mg_gff::Value::Byte(3));
    let elf = creature(&game, &utc, &|_| None).unwrap();
    let chest = elf.parts.iter().find(|p| p.model == "pme0_chest003").expect("the chest");
    assert_eq!(chest.textures.get("pmh0_chest004").map(String::as_str), Some("pmh0_chest003"));
}

/// A material of a part's own name that names no `texture0` (normal and
/// specular maps alone, as a hak's give its parts) is no texture of that
/// name: the part takes the human's PLT of its name as without it
/// (GitHub issue 37: the game draws `pfa0_bicepl001`, whose mesh names
/// such a material, in `pfh0_bicepl001.plt`; Moonglow drew it white).
/// The left bicep's mesh names the human's texture, the right one's its
/// own material.
#[test]
fn a_part_s_material_without_texture0_takes_the_human_s_plt() {
    let root = mg_testkit::corpus!();
    let user = mg_testkit::scratch_dir("preview_part_material");
    let over = user.join("override");
    std::fs::create_dir_all(&over).unwrap();
    for side in ["l", "r"] {
        std::fs::write(
            over.join(format!("pme0_bicep{side}001.mtr")),
            "renderhint NormalAndSpecMapped\ntexture1 pmh0_bicepl001_n\n",
        )
        .unwrap();
    }
    let name = "pme0_bicepr001";
    std::fs::write(
        over.join(format!("{name}.mdl")),
        format!(
            "newmodel {name}\nsetsupermodel {name} NULL\nclassification character\n\
             beginmodelgeom {name}\nnode dummy {name}\n  parent NULL\nendnode\n\
             node trimesh bicep\n  parent {name}\n  ambient 1 1 1\n  diffuse 1 1 1\n  \
             bitmap {name}\n  verts 3\n    0 0 0\n    1 0 0\n    0 1 0\n  faces 1\n    \
             0 1 2 1 0 0 0 0\nendnode\nendmodelgeom {name}\ndonemodel {name}\n"
        ),
    )
    .unwrap();
    let game = shared_game(&root, Some(user));
    let mut utc = CreatureLook::new(1).to_utc();
    for side in ["LBicep", "RBicep"] {
        utc.set(&format!("BodyPart_{side}"), mg_gff::Value::Byte(1));
    }
    let elf = creature(&game, &utc, &|_| None).unwrap();
    let drawn = |model: &str, bitmap: &str| {
        let part = elf.parts.iter().find(|p| p.model == model).unwrap_or_else(|| panic!("{model}"));
        part.textures.get(bitmap).cloned().unwrap_or_else(|| bitmap.to_string())
    };
    assert_eq!(drawn("pme0_bicepl001", "pmh0_bicepl001"), "pmh0_bicepl001");
    assert_eq!(drawn("pme0_bicepr001", "pme0_bicepr001"), "pmh0_bicepr001");
}

/// A part model of one mesh per texture of `bitmaps`.
fn part_model(name: &str, bitmaps: &[&str]) -> String {
    let mut s = format!(
        "newmodel {name}\nsetsupermodel {name} NULL\nclassification character\n\
         beginmodelgeom {name}\nnode dummy {name}\n  parent NULL\nendnode\n"
    );
    for (i, b) in bitmaps.iter().enumerate() {
        s += &format!(
            "node trimesh m{i}\n  parent {name}\n  ambient 1 1 1\n  diffuse 1 1 1\n  \
             bitmap {b}\n  verts 3\n    0 0 0\n    1 0 0\n    0 1 0\n  faces 1\n    \
             0 1 2 1 0 0 0 0\nendnode\n"
        );
    }
    s + &format!("endmodelgeom {name}\ndonemodel {name}\n")
}

/// What a body part is drawn with where its mesh names another texture,
/// row by row of the client's reading (`part_textures_look` in
/// mg-corpus-tests' `client_render.rs`; a builder's report on 4.0: a part
/// drawn in the texture its mesh names, where the game draws its PLT).
/// Where the part has a PLT of its own name, or of the first of its
/// fallbacks that has one (a head's stop at its race's phenotype 0), every
/// mesh is drawn with that name; a texture of its own name that is a TGA
/// alone replaces nothing, and a mesh naming a material with a `texture0`
/// keeps it; robes are parts as any. (Which of a TGA and a PLT of
/// one name is drawn is the renderer's: `mg_render`'s
/// `only_a_plt_takes_an_instance_s_colors`.)
#[test]
fn a_part_with_a_plt_of_its_name_is_drawn_in_it_whatever_its_meshes_name() {
    let root = mg_testkit::corpus!();
    let user = mg_testkit::scratch_dir("preview_part_textures");
    let over = user.join("override");
    std::fs::create_dir_all(&over).unwrap();
    let put = |file: &str, data: &[u8]| std::fs::write(over.join(file), data).unwrap();
    for t in ["mg_red.tga", "mg_green.tga", "pmh0_chest299.tga"] {
        put(t, b"tga");
    }
    put("mg_pltx.plt", b"plt");
    // (Materials: one with a texture0, one with a normal map alone.)
    put("mg_mtrb.mtr", b"texture0 mg_pink\n");
    put("mg_mtrm.mtr", b"renderhint NormalAndSpecMapped\ntexture1 mg_nrm\n");
    // (Robes: a man's, and an elf's with only the man's PLT.)
    put("pmh0_robe232.mdl", part_model("pmh0_robe232", &["mg_red"]).as_bytes());
    put("pmh0_robe232.plt", b"plt");
    put("pme0_robe233.mdl", part_model("pme0_robe233", &["mg_red"]).as_bytes());
    put("pmh0_robe233.plt", b"plt");
    // (Row by row: the part's number, its skeleton, its meshes' textures,
    // `own` the part's own name, and the files of its own name, `pmh0`
    // where only the human man's has them.)
    let rows: [(u16, &str, &[&str], &[&str]); 12] = [
        (201, "pmh0", &["mg_red"], &["plt"]),
        (202, "pmh0", &["mg_pltx"], &["plt"]),
        (203, "pmh0", &["own", "mg_green"], &["plt"]),
        (204, "pmh0", &["mg_red"], &[]),
        (206, "pmh0", &["own"], &["tga", "plt"]),
        (207, "pmh0", &["pmh0_chest299"], &["plt"]),
        (210, "pmh0", &["mg_red"], &["tga"]),
        (211, "pmh0", &["mg_red", "mg_green"], &["plt"]),
        (212, "pmh0", &["mg_red"], &["tga", "plt"]),
        (223, "pmh0", &["pmh0_chest299"], &["tga"]),
        (205, "pme0", &["mg_red"], &["pmh0.plt"]),
        (209, "pme0", &["own", "mg_green"], &["pmh0.plt"]),
    ];
    let extra: [(u16, &str, &[&str], &[&str]); 5] = [
        (226, "pmh0", &["mg_mtrb"], &["plt"]),
        (240, "pmh0", &["mg_mtrm"], &["plt"]),
        (205, "pmh2", &["mg_red"], &[]),
        (224, "pme0", &["mg_red"], &["tga", "pmh0.plt"]),
        (219, "pfh0", &["mg_red"], &["pmh0.plt"]),
    ];
    for (n, skeleton, meshes, own) in rows.iter().chain(&extra) {
        for part in ["chest", "head"] {
            let name = format!("{skeleton}_{part}{n}");
            let bitmaps: Vec<&str> =
                meshes.iter().map(|m| if *m == "own" { name.as_str() } else { m }).collect();
            put(&format!("{name}.mdl"), part_model(&name, &bitmaps).as_bytes());
            for file in *own {
                match file.split_once('.') {
                    Some((other, ext)) => put(&format!("{other}_{part}{n}.{ext}"), ext.as_bytes()),
                    None => put(&format!("{name}.{file}"), file.as_bytes()),
                }
            }
        }
    }
    let game = shared_game(&root, Some(user));
    // What each mesh of the creature's chest and head is drawn with.
    let drawn = |appearance: u16, gender: u8, phenotype: u8, n: u16| -> [Vec<String>; 2] {
        let look = CreatureLook { gender, phenotype, ..CreatureLook::new(appearance) };
        let mut utc = look.to_utc();
        utc.set("BodyPart_Torso", mg_gff::Value::Byte(n as u8));
        utc.set("Appearance_Head", mg_gff::Value::Byte(n as u8));
        let c = creature(&game, &utc, &|_| None).unwrap();
        ["chest", "head"].map(|part| {
            let p = c
                .parts
                .iter()
                .find(|p| p.model.ends_with(&format!("_{part}{n}")))
                .unwrap_or_else(|| panic!("{part} {n}: {:?}", models(&c)));
            let model = game.resman.get_named(&p.model, ResType::MDL).unwrap();
            let model = Model::read(&model).unwrap();
            model
                .nodes
                .iter()
                .filter_map(|node| match &node.kind {
                    mg_mdl::NodeKind::Mesh(m) => m.textures[0].clone(),
                    _ => None,
                })
                .map(|b| p.textures.get(&b).cloned().unwrap_or(b))
                .collect()
        })
    };
    let man = |n| drawn(6, 0, 0, n);
    let both =
        |name: &str| [vec![name.replace("PART", "chest")], vec![name.replace("PART", "head")]];
    // The report: a mesh naming a texture of no part's name, a PLT of the
    // part's name: the PLT; a PLT of no part's name, the same.
    assert_eq!(man(201), both("pmh0_PART201"));
    assert_eq!(man(202), both("pmh0_PART202"));
    // A head's hair, a gem: the second mesh too.
    let own = |n| ["chest", "head"].map(|p| vec![format!("pmh0_{p}{n}"); 2]);
    assert_eq!(man(203), own(203));
    assert_eq!(man(211), own(211));
    // Another part's TGA: the PLT.
    assert_eq!(man(207), both("pmh0_PART207"));
    // No PLT of the part's name: what the mesh names, though a TGA of the
    // part's name is there.
    assert_eq!(man(204), both("mg_red"));
    assert_eq!(man(210), both("mg_red"));
    assert_eq!(man(223), both("pmh0_chest299"));
    // A TGA and a PLT of the part's name: its name (the renderer draws the
    // TGA), whatever the mesh names.
    assert_eq!(man(206), both("pmh0_PART206"));
    assert_eq!(man(212), both("pmh0_PART212"));
    // An elf's chest without a PLT of its name takes the human's, its own
    // TGA alone not counting; its head does not, and keeps what its mesh
    // names, a mesh of its own name that is missing too.
    let elf = |n| drawn(1, 0, 0, n);
    assert_eq!(elf(205), [vec!["pmh0_chest205".to_string()], vec!["mg_red".to_string()]]);
    assert_eq!(elf(224), [vec!["pmh0_chest224".to_string()], vec!["mg_red".to_string()]]);
    let [chest, head] = elf(209);
    assert_eq!(chest, ["pmh0_chest209"; 2]);
    assert_eq!(head, ["pme0_head209", "mg_green"]);
    // Phenotype 2's chest and head take phenotype 0's; a woman's chest the
    // man's, her head not.
    assert_eq!(drawn(6, 0, 2, 205), both("pmh0_PART205"));
    assert_eq!(
        drawn(6, 1, 0, 219),
        [vec!["pmh0_chest219".to_string()], vec!["mg_red".to_string()]]
    );
    // A mesh naming a material with a texture0 keeps it; one whose
    // material has no texture0 (a normal map alone) takes the PLT.
    assert_eq!(man(226), both("mg_mtrb"));
    assert_eq!(man(240), both("pmh0_PART240"));
    // A robe as any part: its PLT, the human man's for an elf's.
    let robe = |appearance: u16, n: u16| -> Vec<String> {
        let mut armor = blueprint(&game, "nw_cloth001", ResType::UTI);
        armor.root.set("ArmorPart_Robe", mg_gff::Value::Byte(n as u8));
        let mut utc = CreatureLook::new(appearance).to_utc();
        let mut slot = mg_gff::Struct::new(2);
        slot.set("EquippedRes", mg_gff::Value::resref("worn".parse().unwrap()));
        utc.set("Equip_ItemList", mg_gff::Value::List(vec![slot]));
        let c = creature(&game, &utc, &|_| Some(armor.clone())).unwrap();
        let p = c
            .parts
            .iter()
            .find(|p| p.model.ends_with(&format!("_robe{n}")))
            .unwrap_or_else(|| panic!("robe {n}: {:?}", models(&c)));
        vec![p.textures.get("mg_red").cloned().unwrap_or_else(|| "mg_red".into())]
    };
    assert_eq!(robe(6, 232), ["pmh0_robe232"]);
    assert_eq!(robe(1, 233), ["pmh0_robe233"]);
}

/// What a helmet is drawn with where its mesh names another texture, as
/// an item and worn, row by row of the client's reading
/// (`part_textures_look`'s helmet rows; GitHub issue 45: the game's hood,
/// `helm_033`, whose mesh names `helm`, a texture that is nowhere, was
/// drawn untextured, where the game draws it in its PLT). Where the
/// helmet has a PLT of its own name, every mesh is drawn with that name,
/// as a body part's; a TGA of its name alone replaces nothing, and a mesh
/// naming a material with a `texture0` keeps it, beside a mesh drawn in
/// the PLT.
#[test]
fn a_helmet_with_a_plt_of_its_name_is_drawn_in_it_whatever_its_meshes_name() {
    let root = mg_testkit::corpus!();
    let user = mg_testkit::scratch_dir("preview_helmet_textures");
    let over = user.join("override");
    std::fs::create_dir_all(&over).unwrap();
    let put = |file: &str, data: &[u8]| std::fs::write(over.join(file), data).unwrap();
    put("mg_red.tga", b"tga");
    put("helm_248.plt", b"plt");
    // (Two meshes: a material with a texture0 and a TGA of no part's
    // name; a TGA and a PLT of the helmet's name.)
    put("helm_242.mdl", part_model("helm_242", &["mg_mtrb", "mg_red"]).as_bytes());
    put("helm_242.plt", b"plt");
    put("helm_243.mdl", part_model("helm_243", &["mg_red"]).as_bytes());
    put("helm_243.tga", b"tga");
    put("helm_243.plt", b"plt");
    put("mg_mtrb.mtr", b"texture0 mg_pink\n");
    // (The helmet's number, its mesh's texture, the files of its name.)
    let rows: [(u8, &str, &[&str]); 7] = [
        (251, "mg_none", &["plt"]),
        (252, "helm_248", &["plt"]),
        (253, "mg_red", &["plt"]),
        (254, "mg_none", &[]),
        (245, "NULL", &["plt"]),
        (246, "mg_mtrb", &["plt"]),
        (247, "mg_none", &["tga"]),
    ];
    for (n, mesh, own) in rows {
        let name = format!("helm_{n}");
        put(&format!("{name}.mdl"), part_model(&name, &[mesh]).as_bytes());
        for ext in own {
            put(&format!("{name}.{ext}"), ext.as_bytes());
        }
    }
    let game = shared_game(&root, Some(user));
    // What the helmet's meshes are drawn with, as an item and worn by a
    // man (`NULL`: a mesh that names none).
    let meshes = |n: u8| -> [Vec<String>; 2] {
        let mut helmet = blueprint(&game, "nw_arhe001", ResType::UTI).root;
        helmet.set("ModelPart1", mg_gff::Value::Byte(n));
        if helmet.get("xModelPart1").is_some() {
            helmet.set("xModelPart1", mg_gff::Value::Word(u16::from(n)));
        }
        let name = format!("helm_{n:03}");
        let model = game.resman.get_named(&name, ResType::MDL).unwrap();
        let model = Model::read(&model).unwrap();
        let names: Vec<String> = model
            .nodes
            .iter()
            .filter_map(|node| match &node.kind {
                mg_mdl::NodeKind::Mesh(m) => Some(m.textures[0].clone().unwrap_or_default()),
                _ => None,
            })
            .map(|t| t.to_ascii_lowercase())
            .collect();
        let of = |p: &Preview| -> Vec<String> {
            let part = std::iter::once(&p.base)
                .chain(&p.parts)
                .find(|part| part.model == name)
                .unwrap_or_else(|| panic!("{name}: {:?}", models(p)));
            names
                .iter()
                .map(|mesh| {
                    let t = part.textures.get(mesh).cloned().unwrap_or_else(|| mesh.clone());
                    if t.is_empty() { "NULL".into() } else { t }
                })
                .collect()
        };
        let mut utc = CreatureLook::new(6).to_utc();
        let mut slot = mg_gff::Struct::new(1);
        slot.set("EquippedRes", mg_gff::Value::resref("worn".parse().unwrap()));
        utc.set("Equip_ItemList", mg_gff::Value::List(vec![slot]));
        let worn = helmet.clone();
        let worn = creature(&game, &utc, &move |_| {
            let mut g = Gff::new(*b"UTI ");
            g.root = worn.clone();
            Some(g)
        })
        .unwrap();
        [of(&item(&game, &helmet).unwrap()), of(&worn)]
    };
    let drawn = |n: u8| -> [String; 2] { meshes(n).map(|m| m.concat()) };
    let both = |name: &str| [name.to_string(), name.to_string()];
    // A mesh naming a texture that is nowhere, another helmet's PLT, a TGA
    // of no part's name, or none: the helmet's own PLT.
    assert_eq!(drawn(251), both("helm_251"));
    assert_eq!(drawn(252), both("helm_252"));
    assert_eq!(drawn(253), both("helm_253"));
    assert_eq!(drawn(245), both("helm_245"));
    // No PLT of its name: what the mesh names, a TGA of its name alone
    // not counting.
    assert_eq!(drawn(254), both("mg_none"));
    assert_eq!(drawn(247), both("mg_none"));
    // A material with a texture0 is kept, beside a mesh in the PLT (rows 1
    // and $).
    assert_eq!(drawn(246), both("mg_mtrb"));
    let kept = vec!["mg_mtrb".to_string(), "helm_242".to_string()];
    assert_eq!(meshes(242), [kept.clone(), kept]);
    // A TGA and a PLT of its name: its name (the renderer draws the TGA,
    // as the client does: rows E and &).
    assert_eq!(drawn(243), both("helm_243"));
    // The game's own: the hood (`helm_033`, its mesh naming `helm`), and
    // `helm_006`, its mesh naming `helm_003`'s PLT.
    assert_eq!(drawn(33), both("helm_033"));
    assert_eq!(drawn(6), both("helm_006"));
}

/// An authored ASCII model: a small square, the dummies `nodes` (name,
/// position) and the lights `lights` (position, colour, radius,
/// multiplier).
fn lamp_model(
    name: &str,
    nodes: &[(&str, [f32; 3])],
    lights: &[([f32; 3], [f32; 3], f32, f32)],
) -> Model {
    let mut s = format!(
        "newmodel {name}\nsetsupermodel {name} NULL\nclassification placeable\n\
         beginmodelgeom {name}\nnode dummy {name}\n  parent NULL\nendnode\n\
         node trimesh square\n  parent {name}\n  ambient 1 1 1\n  diffuse 1 1 1\n  \
         bitmap NULL\n  verts 3\n    0 0 0\n    1 0 0\n    0 1 0\n  faces 1\n    \
         0 1 2 1 0 0 0 0\nendnode\n"
    );
    for (n, [x, y, z]) in nodes {
        s += &format!("node dummy {n}\n  parent {name}\n  position {x} {y} {z}\nendnode\n");
    }
    for (i, ([x, y, z], [r, g, b], radius, multiplier)) in lights.iter().enumerate() {
        s += &format!(
            "node light lamp{i}\n  parent {name}\n  position {x} {y} {z}\n  color {r} {g} {b}\n  \
             radius {radius}\n  multiplier {multiplier}\n  lightpriority 3\nendnode\n"
        );
    }
    s += &format!("endmodelgeom {name}\ndonemodel {name}\n");
    Model::read(s.as_bytes()).unwrap()
}

/// An object casts the lights of its models (Troubletcat's and Heed's
/// reports: a builder's lamps showed in Aurora and the game, not in the
/// area view): its appearance's light (placeables.2da `LightColor`), the
/// light nodes of its base model and those of a part hung from the base,
/// where the base's node holds it; `row_lights` is the appearance's alone.
#[test]
fn an_object_casts_its_models_lights() {
    let Some(gpu) = gpu() else { return };
    let base = Arc::new(lamp_model(
        "mg_lampbase",
        &[("hand", [0.5, 0.0, 1.0])],
        &[([0.0, 0.0, 2.0], [1.0, 0.0, 0.0], 3.0, 1.0)],
    ));
    let torch =
        Arc::new(lamp_model("mg_torch", &[], &[([0.0, 0.0, 0.5], [0.0, 1.0, 0.0], 2.0, 2.0)]));
    let load = |name: &str| match name {
        "mg_lampbase" => Some(base.clone()),
        "mg_torch" => Some(torch.clone()),
        _ => None,
    };
    let mut p = Preview::model("mg_lampbase");
    let mut part = Preview::model("mg_torch").base;
    part.attach = Some("hand".into());
    p.parts.push(part);
    p.lights.push(mg_preview::PreviewLight {
        offset: glam::Vec3::new(0.0, 0.0, 1.0),
        color: glam::Vec3::ONE,
        ..mg_preview::PreviewLight::SHIPPED
    });
    let c = Composed::new(&gpu, &p, &load).unwrap();
    assert_eq!(c.lamp_count(), 2);
    let at = Mat4::from_translation(glam::Vec3::new(10.0, 0.0, 0.0));
    let lights = c.point_lights(at);
    let found = |x: f32, z: f32| {
        lights
            .iter()
            .find(|l| l.position.distance(glam::Vec3::new(x, 0.0, z)) < 1e-4)
            .unwrap_or_else(|| panic!("a light at ({x}, 0, {z}) in {lights:#?}"))
    };
    assert_eq!(lights.len(), 3);
    assert_eq!(found(10.0, 1.0).cutoff, 20.0, "the appearance's");
    let red = found(10.0, 2.0);
    assert_eq!((red.color, red.cutoff, red.priority), (glam::Vec3::X, 6.0, 3), "the base's");
    let green = found(10.5, 1.5);
    assert_eq!((green.color, green.cutoff), (glam::Vec3::Y, 8.0), "the torch's, in the hand");
    assert_eq!(c.row_lights(at).len(), 1);
}

/// A light node's keys play with the animation it stands in (the deferred
/// list's flicker: the client plays a dynamic placeable's `default`, a
/// light's colour keyed red, blue, red over 2 s, the floor lit with it,
/// `reading_static_placeable_default_animation`): `point_lights_at` takes
/// the keys at the time asked for, `point_lights` the light as it stands;
/// and a mesh's self-illumination keyed in its idle animation plays.
#[test]
fn a_light_node_s_keys_play_with_its_animation() {
    let Some(gpu) = gpu() else { return };
    let text = "newmodel mg_flicker\nsetsupermodel mg_flicker NULL\nclassification placeable\n\
                beginmodelgeom mg_flicker\nnode dummy mg_flicker\n  parent NULL\nendnode\n\
                node trimesh square\n  parent mg_flicker\n  bitmap NULL\n  verts 3\n    0 0 0\n    \
                1 0 0\n    0 1 0\n  faces 1\n    0 1 2 1 0 0 0 0\nendnode\n\
                node light lamp\n  parent mg_flicker\n  position 0 0 2\n  color 1 0 0\n  \
                radius 5\n  multiplier 1\nendnode\nendmodelgeom mg_flicker\n\
                newanim default mg_flicker\n  length 2\n  transtime 0\n  animroot mg_flicker\n\
                node dummy mg_flicker\n  parent NULL\nendnode\n\
                node light lamp\n  parent mg_flicker\n  colorkey 3\n    0 1 0 0\n    1 0 0 1\n    \
                2 1 0 0\nendnode\nnode trimesh square\n  parent mg_flicker\n  \
                selfillumcolorkey 3\n    0 1 0 0\n    1 0 0 1\n    2 1 0 0\nendnode\n\
                doneanim default mg_flicker\ndonemodel mg_flicker\n";
    let model = Arc::new(Model::read(text.as_bytes()).unwrap());
    let load = |name: &str| (name == "mg_flicker").then(|| model.clone());
    let mut p = Preview::model("mg_flicker");
    p.idle = Some("default".into());
    let c = Composed::new(&gpu, &p, &load).unwrap();
    let color = |lights: Vec<mg_render::PointLight>| {
        assert_eq!(lights.len(), 1, "{lights:#?}");
        lights[0].color
    };
    let at = |t: f32| color(c.point_lights_at(Some("default"), t, Mat4::IDENTITY));
    assert_eq!(color(c.point_lights(Mat4::IDENTITY)), glam::Vec3::X, "as it stands");
    assert_eq!(at(0.0), glam::Vec3::X);
    assert_eq!(at(1.0), glam::Vec3::Z, "blue a second in");
    let between = at(0.5);
    assert!(between.x > 0.0 && between.z > 0.0 && between.y == 0.0, "{between}");
    // (No animation: as it stands.)
    assert_eq!(color(c.point_lights_at(None, 1.0, Mat4::IDENTITY)), glam::Vec3::X);
    // The mesh's self-illumination, keyed alike, plays with the pose.
    let glow = |t: f32| {
        let drawn = c.instances(Some("default"), t, Mat4::IDENTITY);
        drawn[0].state.as_ref().and_then(|s| s.meshes[0].selfillum)
    };
    assert_eq!(glow(0.0), Some(glam::Vec3::X));
    assert_eq!(glow(1.0), Some(glam::Vec3::Z));
    assert_eq!(c.instances(None, 1.0, Mat4::IDENTITY)[0].state, None);
}

/// **Illuminated** off (`LightState` 0) leaves out a placeable's
/// appearance light, as the client does; absent or 1, it is there
/// (`model_light_uniforms` in `client_render.rs`). And a static placeable
/// doesn't reflect its appearance's environment map (`Reflection`), as in
/// the client (`area_env_map_look`); one that isn't static does, and its
/// `default` is the game's `chrome1`, not the area's map (in a `tin01`
/// interior the client's mirror is silver, not copper).
#[test]
fn a_placeable_s_light_and_reflection_follow_the_client() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let utp = |appearance: u32, light_state: Option<u8>, is_static: u8| {
        let mut bp = mg_gff::Struct::new(0);
        bp.set("Appearance", mg_gff::Value::Dword(appearance));
        bp.set("Static", mg_gff::Value::Byte(is_static));
        if let Some(v) = light_state {
            bp.set("LightState", mg_gff::Value::Byte(v));
        }
        bp
    };
    // "Light, White": lightcolor.2da row 1, kept when off (the area view
    // shows it, dark).
    let lights = |s| placeable(&game, &s).unwrap().lights.iter().map(|l| l.on).collect::<Vec<_>>();
    assert_eq!(lights(utp(15112, None, 1)), [true], "absent: on");
    assert_eq!(lights(utp(15112, Some(1), 1)), [true]);
    assert_eq!(lights(utp(15112, Some(0), 1)), [false], "off");
    assert_eq!(lights(utp(15112, Some(0), 0)), [false], "off, not static");
    assert!(lights(utp(0, None, 1)).is_empty(), "the armoire has none");
    // The big mirror: Reflection `default`.
    let env = |s| placeable(&game, &s).unwrap().base.env_map;
    assert_eq!(env(utp(428, None, 0)).as_deref(), Some("chrome1"), "the game's, not the area's");
    assert_eq!(env(utp(428, None, 1)), None, "static");
    // The large treasure: a named map, as it is.
    assert_eq!(env(utp(191, None, 0)).as_deref(), Some("plc_g_env"));
    // Only the mirror's stands for its `default`, which a texture's own
    // `envmaptexture default` passes over for the area's.
    let default = |s| placeable(&game, &s).unwrap().base.env_map_default;
    assert!(default(utp(428, None, 0)));
    assert!(!default(utp(191, None, 0)) && !default(utp(0, None, 0)));
}

/// A placed composite item's part scopes transform its models as the
/// client's (`client_render.rs`'s `reading_item_part_scopes`): 255 the
/// whole item, 254 its middle (a sword's guard), 253 its top (the blade);
/// 252 and 251 none of them.
#[test]
fn an_item_s_part_scopes_transform_its_parts() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let sword = Gff::read(&game.resman.get_named("nw_wswls001", ResType::UTI).unwrap()).unwrap();
    let which = |scope: i32| -> Vec<String> {
        let mut uti = sword.root.clone();
        let mut entry = mg_gff::Struct::new(6);
        entry.set("Scope", mg_gff::Value::Int(scope));
        let mut axis = mg_gff::Struct::new(0);
        axis.set("ValueTo", mg_gff::Value::Float(2.0));
        entry.set("ScaleX", mg_gff::Value::Struct(axis));
        uti.set("VisTransformList", mg_gff::Value::List(vec![entry]));
        let p = item(&game, &uti).unwrap();
        std::iter::once(&p.base)
            .chain(&p.parts)
            .filter(|part| part.local.is_some())
            .map(|part| part.model.clone())
            .collect()
    };
    assert_eq!(which(255).len(), 3, "the whole sword");
    assert_eq!(which(254), vec!["wswls_m_011".to_string()]);
    assert_eq!(which(253), vec!["wswls_t_011".to_string()]);
    assert!(which(252).is_empty() && which(251).is_empty());
}

/// A model with no mesh to draw, a fog of particles alone (a builder's
/// custom fog), is boxed by what its emitters' particles fill, so that the
/// viewer frames it: its emitter's area (3 m square about it, a metre and
/// a half each way), as far up as its particles fly in their life (0.5
/// m/s for 4 s), and half their size round it; where it had a 2 m box
/// about the origin, whatever its emitters.
#[test]
fn a_model_of_emitters_alone_is_boxed_by_its_particles() {
    let Some(gpu) = gpu() else { return };
    let text = "newmodel mg_fog\nsetsupermodel mg_fog NULL\nclassification EFFECT\n\
                beginmodelgeom mg_fog\nnode dummy mg_fog\n  parent NULL\nendnode\n\
                node emitter fog\n  parent mg_fog\n  position 2 0 1\n  xsize 300\n  \
                ysize 300\n  velocity 0.5\n  lifeExp 4\n  sizeStart 1\n  sizeEnd 1\n  \
                birthrate 1\n  update Fountain\n  render Normal\n  blend Normal\nendnode\n\
                endmodelgeom mg_fog\ndonemodel mg_fog\n";
    let model = Arc::new(Model::read(text.as_bytes()).unwrap());
    let load = |name: &str| (name == "mg_fog").then(|| model.clone());
    let c = Composed::new(&gpu, &Preview::model("mg_fog"), &load).unwrap();
    let (min, max) = c.bounds();
    let near = |a: glam::Vec3, b: glam::Vec3| (a - b).abs().max_element() < 0.01;
    assert!(near(min, glam::Vec3::new(0.0, -2.0, 0.5)), "{min}");
    assert!(near(max, glam::Vec3::new(4.0, 2.0, 3.5)), "{max}");
}

/// A builder's FFXIV-style bodies (a builder's report, 2026-11-04, "custom
/// phenotype appearances aren't working as they should"), from the files
/// they sent, where they are on this machine (`mg_testkit::builder_files`;
/// skipped without them, and never committed): races Q (appearance 15100,
/// `pmq0`) and V (15101, `pmv0`), male, phenotype 0, bare. Each is drawn
/// (its parts hang from the skeleton's FFXIV bones and are skins bound to
/// it), stands in its idle (`pause1`, two supermodels up: its arms down,
/// narrower than the A-pose it rests in), finds the animations of its whole
/// chain of supermodels, and with the game's shaders is tinted by its
/// custom shaders' palette (`texture7` to `texture10`), not left white.
/// The pictures go to `target/test-output/builder-body/`. By hand:
/// `cargo test -p mg-preview --test previews builder -- --ignored`.
#[test]
#[ignore = "a builder's files"]
fn a_builder_s_custom_skeleton_body_draws_as_the_client_does() {
    let Some(files) = mg_testkit::builder_files("dafena-males/x") else {
        eprintln!("skipped: the builder's files are not on this machine");
        return;
    };
    let Some(mut game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    game.resman.add(
        mg_resman::priority::HAK_USER,
        "hak:builder",
        mg_resman::LayerClass::Directory,
        mg_resman::DirContainer::open(&files),
    );
    game.invalidate();
    let Some(gpu) = gpu() else { return };
    let rm = &game.resman;
    let load = |name: &str| -> Option<Arc<Model>> {
        Model::read(&rm.get_named(name, ResType::MDL).ok()?).ok().map(Arc::new)
    };
    let dir = mg_testkit::scratch_dir("builder-body");
    // (Each skeleton's chain as far as the files have it: `pmq0`'s ends at
    // `pmq0_ba3_f1`, which they lack, after 21 models; `pmv0`'s is 25 long.
    // Where the walk stopped at 17, 127 and 168.)
    for (row, base, anims) in [(15100u16, "pmq0", 165), (15101, "pmv0", 175)] {
        let preview = creature(&game, &CreatureLook::new(row).to_utc(), &|_| None).unwrap();
        assert_eq!(preview.base.model, base);
        let c = Composed::new(&gpu, &preview, &load).unwrap();
        assert!(c.missing.is_empty(), "{base}: missing {:?}", c.missing);
        assert_eq!(c.animations().len(), anims, "{base}: its whole chain's");
        let width = |animation: Option<&str>| {
            let points = c.points_in(&c.stance(animation, 0.5));
            assert!(points.len() > 1000, "{base}: {} vertices drawn", points.len());
            let (lo, hi) =
                points.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.x), hi.max(p.x)));
            hi - lo
        };
        let (rest, idle) = (width(None), width(c.idle.as_deref()));
        eprintln!(
            "{base}: {} animations, {rest:.2} m wide at rest, {idle:.2} standing",
            c.animations().len()
        );
        assert!(rest > 1.3 && idle < 0.9 * rest, "{base}: {rest} at rest, {idle} standing");
        let (min, max) = c.bounds();
        let camera = Camera::orbit(
            (min + max) * 0.5,
            ((max - min).length() * 0.5) / 20f32.to_radians().sin() * 1.1,
            90f32.to_radians(),
            15f32.to_radians(),
        );
        let scene = Scene {
            instances: c.instances(c.idle.as_deref(), 0.5, Mat4::IDENTITY),
            lights: c.point_lights(Mat4::IDENTITY),
            area: AreaLight::default(),
            background: [0.2, 0.25, 0.3],
            ..Default::default()
        };
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
        r.game_shaders = true;
        let img = r.render_image(&gpu, rm, &scene, &camera, 384, 384);
        assert_eq!(r.game_shader_failures(), &[], "{base}");
        let out = std::fs::File::create(dir.join(format!("{base}.png"))).unwrap();
        let mut enc = png::Encoder::new(std::io::BufWriter::new(out), img.width, img.height);
        enc.set_color(png::ColorType::Rgba);
        enc.write_header().unwrap().write_image_data(&img.data).unwrap();
        // Tinted: the body's pixels warmer (skin) than gray, on average.
        let bg = [51u8, 64, 77];
        let body: Vec<&[u8]> = img
            .data
            .chunks(4)
            .filter(|p| p[..3].iter().zip(bg).any(|(a, b)| a.abs_diff(b) > 3))
            .collect();
        let mean = |i: usize| body.iter().map(|p| f64::from(p[i])).sum::<f64>() / body.len() as f64;
        eprintln!("{base}: red {:.0}, blue {:.0}", mean(0), mean(2));
        assert!(mean(0) > mean(2) + 25.0, "{base}: drawn gray, not tinted");
    }
}

/// Run by hand: the models other than body parts that have a PLT of their
/// own name (helmets, the game's `gi_cloak01`), and of them those whose
/// meshes name something else, which the client draws in that PLT
/// (`creature::helmet_textures`; GitHub issue 45). Over the game, and
/// the haks of each folder `MOONGLOW_HAKS` names. Prints a line a model,
/// what its meshes name and whether each is a PLT, a TGA or DDS, or
/// nowhere (`NULL`: a mesh that names none); a material with a
/// `texture0` is left out, as the client keeps it. Seen (2026-11-13): the
/// game, 36 such models (35 helmets and `gi_cloak01`), 11 helmets whose
/// meshes name something else; with The Domains of Dread's 151 haks, 195
/// and 78, all helmets.
/// `MOONGLOW_HAKS=… cargo test -p mg-preview --test previews models_with_a_plt -- --ignored --nocapture`.
#[test]
#[ignore]
fn models_with_a_plt_of_their_own_name() {
    let root = mg_testkit::corpus!();
    let user = mg_testkit::scratch_dir("models_with_own_plt");
    std::fs::create_dir_all(user.join("hak")).unwrap();
    let mut haks = Vec::new();
    for dir in mg_testkit::builder_hak_dirs() {
        for f in mg_testkit::files_with_ext(&dir, "hak") {
            let to = user.join("hak").join(f.file_name().unwrap());
            mg_testkit::link_or_copy(&std::fs::canonicalize(&f).unwrap(), &to).unwrap();
            haks.push(f.file_stem().unwrap().to_string_lossy().into_owned());
        }
    }
    let install = GameInstall::new(&root, Some(user), "en");
    let mut game = shared_game(&install.root, install.user_dir.clone());
    let missing = game.resman.add_haks(&install, &haks).unwrap();
    assert!(missing.is_empty(), "{missing:?}");
    let rm = &game.resman;
    let has = |n: &str, t: ResType| mg_resman::ResKey::parse(n, t).is_some_and(|k| rm.contains(&k));
    let texture0 = |n: &str| {
        rm.get_named(n, ResType::MTR)
            .is_ok_and(|d| mg_image::mtr::Mtr::parse(&d).textures[0].is_some())
    };
    let (mut own, mut otherwise) = (Vec::new(), Vec::new());
    for (k, _) in rm.entries() {
        let name = k.resref.to_string().to_ascii_lowercase();
        if k.restype != ResType::MDL
            || mg_rules::models::part_name(&name).is_some()
            || !has(&name, ResType::PLT)
        {
            continue;
        }
        own.push(name.clone());
        let Some(model) = rm.get(&k).ok().and_then(|d| Model::read(&d).ok()) else { continue };
        let mut named: Vec<String> = model
            .nodes
            .iter()
            .filter_map(|n| match &n.kind {
                mg_mdl::NodeKind::Mesh(m) if m.render => Some(m.textures[0].clone()),
                _ => None,
            })
            .filter_map(|t| match t.map(|t| t.to_ascii_lowercase()) {
                None => Some("NULL".to_string()),
                Some(t) if t == name || texture0(&t) => None,
                Some(t) => {
                    let found = if has(&t, ResType::PLT) {
                        "PLT"
                    } else if has(&t, ResType::TGA) || has(&t, ResType::DDS) {
                        "TGA/DDS"
                    } else {
                        "nowhere"
                    };
                    Some(format!("{t} ({found})"))
                }
            })
            .collect();
        named.sort();
        named.dedup();
        if !named.is_empty() {
            otherwise.push(format!("{name}: {}", named.join(", ")));
        }
    }
    own.sort();
    otherwise.sort();
    let helmets = |v: &[String]| v.iter().filter(|m| m.starts_with("helm_")).count();
    println!("{} models with a PLT of their own name ({} helmets)", own.len(), helmets(&own));
    for m in own.iter().filter(|m| !m.starts_with("helm_")) {
        println!("  not a helmet: {m}");
    }
    println!("{} of them name something else ({} helmets):", otherwise.len(), helmets(&otherwise));
    for line in &otherwise {
        println!("  {line}");
    }
}

/// A creature's looks given as values (`DressedLook`, a game client's,
/// told them by the server) and the same looks as a creature's fields,
/// written by hand each, make the same preview: an armored human woman
/// with a helmet, a cloak, a sword with its visual transform and a shield,
/// her head turned, a part of her armor in a color of its own, a part
/// number past 255 in its EE twin.
#[test]
fn a_look_given_as_values_is_the_look_read_from_its_fields() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    use mg_gff::{Struct, Value};
    use mg_rules::items::set_armor_part_color;
    let axis = |v: f32| {
        let mut a = Struct::new(0);
        a.set("ValueTo", Value::Float(v));
        Value::Struct(a)
    };
    let scoped = |scope: i32, label: &str, v: f32| {
        let mut e = Struct::new(6);
        e.set("Scope", Value::Int(scope));
        e.set(label, axis(v));
        Value::List(vec![e])
    };
    // The fields.
    let mut utc = CreatureLook { gender: 1, head: 3, ..CreatureLook::new(6) }.to_utc();
    utc.set("Color_Skin", Value::Byte(5));
    utc.set("Color_Hair", Value::Byte(6));
    utc.set("VisTransformList", scoped(254, "RotateX", 20.0));
    let mut armor = Struct::new(slot::CHEST);
    armor.set("BaseItem", Value::Int(16));
    for (field, _) in mg_rules::items::ARMOR_PARTS {
        armor.set(field, Value::Byte(1));
    }
    armor.set("ArmorPart_Torso", Value::Byte(12));
    armor.set("ArmorPart_Robe", Value::Byte(0));
    armor.set("ArmorPart_LBicep", Value::Byte(255));
    armor.set("xArmorPart_LBice", Value::Word(1));
    armor.set("Cloth1Color", Value::Byte(20));
    armor.set("Metal1Color", Value::Byte(30));
    set_armor_part_color(&mut armor, 7, ArmorChannel::Cloth1, Some(33));
    let mut helmet = Struct::new(slot::HEAD);
    helmet.set("BaseItem", Value::Int(17));
    helmet.set("ModelPart1", Value::Byte(1));
    helmet.set("Metal2Color", Value::Byte(44));
    let mut cloak = Struct::new(slot::CLOAK);
    cloak.set("BaseItem", Value::Int(80));
    cloak.set("ModelPart1", Value::Byte(1));
    let mut sword = Struct::new(slot::RIGHT_HAND);
    sword.set("BaseItem", Value::Int(1));
    for (field, n) in [("ModelPart1", 61), ("ModelPart2", 11), ("ModelPart3", 11)] {
        sword.set(field, Value::Byte(n));
    }
    sword.set("VisTransformList", scoped(255, "TranslateZ", 0.25));
    let mut shield = Struct::new(slot::LEFT_HAND);
    shield.set("BaseItem", Value::Int(14));
    shield.set("ModelPart1", Value::Byte(11));
    let worn = vec![armor, helmet, cloak, sword, shield];
    // (The feats the items need, or the game takes them off her.)
    let mut feats = Vec::new();
    for it in &worn {
        if let Some(mg_rules::items::WearProblem::Feats(f)) = game.wear_problem(&utc, it) {
            feats.extend(f);
        }
    }
    let feat_list = feats
        .into_iter()
        .map(|f| {
            let mut s = Struct::new(1);
            s.set("Feat", Value::Word(f));
            s
        })
        .collect();
    utc.set("FeatList", Value::List(feat_list));
    utc.set("Equip_ItemList", Value::List(worn));

    // The values.
    let mut armor = ItemLook { base_item: 16, armor_parts: [1; 19], ..ItemLook::default() };
    armor.armor_parts[7] = 12;
    armor.armor_parts[18] = 0;
    armor.colors[ArmorChannel::Cloth1 as usize] = Some(20);
    armor.colors[ArmorChannel::Metal1 as usize] = Some(30);
    armor.part_colors[7][ArmorChannel::Cloth1 as usize] = Some(33);
    let mut helmet = ItemLook { base_item: 17, model_parts: [1, 0, 0], ..ItemLook::default() };
    helmet.colors[ArmorChannel::Metal2 as usize] = Some(44);
    let up = VisualTransform { translate: [0.0, 0.0, 0.25], ..VisualTransform::default() };
    let look = DressedLook {
        colors: [5, 6, 0, 0],
        head_transform: Some(VisualTransform {
            rotate: [20.0, 0.0, 0.0],
            ..VisualTransform::default()
        }),
        armor: Some(armor),
        helmet: Some(helmet),
        cloak: Some(ItemLook { base_item: 80, model_parts: [1, 0, 0], ..ItemLook::default() }),
        right_hand: Some(ItemLook {
            base_item: 1,
            model_parts: [61, 11, 11],
            scopes: [Some(up), None, None],
            ..ItemLook::default()
        }),
        left_hand: Some(ItemLook { base_item: 14, model_parts: [11, 0, 0], ..ItemLook::default() }),
        ..DressedLook::from(CreatureLook { gender: 1, head: 3, ..CreatureLook::new(6) })
    };

    assert_eq!(DressedLook::from_utc_as_the_game(&game, &utc, &|_| None), look);
    let from_fields = creature(&game, &utc, &|_| None).unwrap();
    let from_values = dressed_look(&game, &look).unwrap();
    assert_eq!(from_fields, from_values);
    // She is dressed as written: the sword in her right hand, moved up,
    // the shield on her left forearm, the helmet in her head's place,
    // turned as it is, the cloak, the torso in its own cloth.
    let p = &from_values;
    let at = |node: &str| p.parts.iter().find(|x| x.attach.as_deref() == Some(node));
    assert!(at("rhand").and_then(|x| x.local).is_some(), "{:?}", models(p));
    assert!(at("lforearm").is_some(), "{:?}", models(p));
    let helm = p.parts.iter().find(|x| x.model == "helm_001").expect("the helmet");
    assert!(helm.local.is_some() && helm.colors.unwrap()[3] == 44);
    assert!(p.parts.iter().any(|x| x.model.starts_with("pfh0_cloak_")), "{:?}", models(p));
    let torso = p.parts.iter().find(|x| x.model == "pfh0_chest012").expect("the torso");
    assert_eq!(torso.colors.unwrap()[4], 33);
    let pelvis = p.parts.iter().find(|x| x.model.starts_with("pfh0_pelvis")).unwrap();
    assert_eq!(pelvis.colors.unwrap()[4], 20);
    // Given as values, what she wears is drawn whatever her feats: the
    // values are what is shown.
    utc.remove("FeatList");
    assert_ne!(DressedLook::from_utc_as_the_game(&game, &utc, &|_| None), look);
    assert_eq!(DressedLook::from_utc(&utc, &|_| None), look);
}

/// Every creature of the game read into values (`DressedLook`) is drawn as
/// its blueprint is, and its values written as fields read back as
/// themselves: nothing a preview reads is lost between the two.
#[test]
fn the_game_s_creatures_as_values() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let mut names = game.resman.list(ResType::UTC);
    names.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
    let one_in = 4;
    let names = mg_testkit::sweep(names, one_in);
    let (mut drawn, mut dressed) = (0, 0);
    for name in &names {
        let Some(n) = name.as_str() else { continue };
        let Ok(data) = game.resman.get_named(n, ResType::UTC) else { continue };
        let Ok(gff) = Gff::read(&data) else { continue };
        let look = DressedLook::from_utc_as_the_game(&game, &gff.root, &items(&game));
        assert_eq!(DressedLook::from_utc(&look.to_utc(), &|_| None), look, "{n}");
        let blueprint = creature(&game, &gff.root, &items(&game));
        let values = dressed_look(&game, &look);
        assert_eq!(blueprint.as_ref().ok(), values.as_ref().ok(), "{n}");
        drawn += usize::from(values.is_ok());
        dressed += usize::from(look.armor.is_some() || look.right_hand.is_some());
    }
    eprintln!("{drawn} of {} creatures drawn, {dressed} dressed", names.len());
    assert!(drawn >= mg_testkit::at_least(1500, one_in), "{drawn}");
    assert!(dressed >= mg_testkit::at_least(300, one_in), "{dressed}");
}

/// What posing stock creatures costs a frame (the animated objects
/// proposal's M0, `docs/animated-objects-proposal.md`): 50, 150 and 300 of
/// the game's creature blueprints (spread evenly over every one, so part-
/// based bodies, robes, cloaks and monsters as the game has them), each
/// standing in its idle at a phase of its own (each creature's clock its
/// own, as the client keeps them: the proposal's question 3), posed every
/// frame through [`Composed::instances`] and drawn at the development
/// machine's screen (3440 by 1440, 4x MSAA, the game's shaders), at 144
/// frames a second (a budget of 6.94 ms). Prints the posing's median and
/// worst tenth, per creature, the draws' encoding and the GPU's time.
/// `POSE_COUNTS=50,150,300` (the default) sets the counts, `POSE_FRAMES`
/// the frames timed (300), `POSE_SETS=bodies` or `=game` one set alone,
/// `POSE_SHOTS=<folder>` saves each count's last picture and
/// `POSE_DRAWN=1` prints what each count's last frame drew (its meshes,
/// draws and lights chosen). The path a game client drives (`Live`,
/// `step_seen`, `scene_live`) is timed by mg-corpus-tests'
/// `live_creatures_cost_a_frame`. Needs the game and a GPU; run in release, under the quiet
/// lock: `cargo test --release -p mg-preview --test previews
/// posing_stock_creatures -- --ignored --nocapture`.
#[test]
#[ignore = "a timing, run by hand"]
fn posing_stock_creatures_costs_a_frame() {
    use std::time::{Duration, Instant};
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let Some(gpu) = gpu() else { return };
    let rm = &game.resman;
    let cache =
        std::sync::Mutex::new(std::collections::HashMap::<String, Option<Arc<Model>>>::new());
    let load = |name: &str| -> Option<Arc<Model>> {
        let key = name.to_ascii_lowercase();
        if let Some(m) = cache.lock().unwrap().get(&key) {
            return m.clone();
        }
        let m =
            rm.get_named(&key, ResType::MDL).ok().and_then(|d| Model::read(&d).ok()).map(Arc::new);
        cache.lock().unwrap().insert(key, m.clone());
        m
    };
    let counts: Vec<usize> = std::env::var("POSE_COUNTS")
        .unwrap_or_else(|_| "50,150,300".into())
        .split(',')
        .filter_map(|c| c.trim().parse().ok())
        .collect();
    let frames: usize =
        std::env::var("POSE_FRAMES").ok().and_then(|f| f.parse().ok()).unwrap_or(300);
    let most = counts.iter().copied().max().unwrap_or(0);
    // The game's creatures, by name, every so many taken: as many as the
    // most asked, spread over them all.
    let mut names = rm.list(ResType::UTC);
    names.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
    let item_of = items(&game);
    // (Their previews first: which have parts, a body of parts or worn
    // robes and cloaks, without loading a model.)
    let t = Instant::now();
    let previews: Vec<(String, Preview)> = names
        .iter()
        .filter_map(|name| {
            let n = name.as_str()?;
            let gff = Gff::read(&rm.get_named(n, ResType::UTC).ok()?).ok()?;
            Some((n.to_string(), creature(&game, &gff.root, &item_of).ok()?))
        })
        .collect();
    let spread = |of: Vec<&(String, Preview)>| -> Vec<Composed> {
        let step = (of.len() / most.max(1)).max(1);
        (of.into_iter().step_by(step))
            .filter_map(|(_, p)| Composed::new(&gpu, p, &load))
            .take(most)
            .collect()
    };
    let sets = [
        ("the game's creatures", spread(previews.iter().collect())),
        ("bodies of parts", spread(previews.iter().filter(|(_, p)| !p.parts.is_empty()).collect())),
    ];
    println!(
        "{} creatures' previews of {}, composed in {:.1?}: {} of them with parts",
        previews.len(),
        names.len(),
        t.elapsed(),
        previews.iter().filter(|(_, p)| !p.parts.is_empty()).count(),
    );
    // What binding an animation to a body's nodes costs of its posing: the
    // bases of the bodies of parts posed in their idles as `instances`
    // poses them (bound by name at each call, `anim::pose_scaled`), and
    // with the bindings made once (`anim::Binding`, `anim::Playing`).
    {
        use mg_render::anim::{Binding, Playing, pose_scaled};
        let bases: Vec<(Arc<Model>, Arc<Model>, String, f32)> = sets[1]
            .1
            .iter()
            .filter_map(|c| {
                let model = c.base().model.clone();
                let idle = c.idle.clone()?;
                let anims = mg_mdl::animations_scaled(&model, &load);
                let (_, owner, scale) =
                    anims.into_iter().find(|(n, ..)| n.eq_ignore_ascii_case(&idle))?;
                Some((model, owner, idle, scale))
            })
            .collect();
        let bound: Vec<Binding> = bases
            .iter()
            .map(|(m, o, name, scale)| {
                Binding::all_scaled(m, [(o.animation(name).unwrap(), *scale)]).remove(0)
            })
            .collect();
        let rounds = 100;
        let t = Instant::now();
        for r in 0..rounds {
            for (i, (m, o, name, scale)) in bases.iter().enumerate() {
                let a = o.animation(name).unwrap();
                std::hint::black_box(pose_scaled(m, a, r as f32 / 144.0 + i as f32 * 0.37, *scale));
            }
        }
        let unbound = t.elapsed();
        let t = Instant::now();
        for r in 0..rounds {
            for (i, ((m, o, name, _), b)) in bases.iter().zip(&bound).enumerate() {
                let a = o.animation(name).unwrap();
                let at = r as f32 / 144.0 + i as f32 * 0.37;
                std::hint::black_box(Playing::new(m, &[(a, b)], at).pose(m));
            }
        }
        let once = t.elapsed();
        let each = |d: Duration| d.as_secs_f64() * 1e6 / (rounds * bases.len().max(1)) as f64;
        println!(
            "  {} bases of bodies of parts posed in their idles: {:.1} us each bound at each \
             call, {:.1} us with the binding made once",
            bases.len(),
            each(unbound),
            each(once)
        );
    }
    let (width, height) = (3440, 1440);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let fps = 144.0f64;
    // (`POSE_SETS=bodies` or `=game`: one set alone.)
    let only = std::env::var("POSE_SETS").unwrap_or_default();
    let timed = sets.iter().filter(|(what, _)| only.is_empty() || what.contains(only.as_str()));
    for ((what, composed), &count) in timed.flat_map(|s| counts.iter().map(move |c| (s, c))) {
        // (Every so many of the most, so that each count is as mixed.)
        let every = (composed.len() / count.max(1)).max(1);
        let chosen: Vec<&Composed> = composed.iter().step_by(every).take(count).collect();
        let n = chosen.len();
        let side = (n as f32).sqrt().ceil() as usize;
        let spacing = 2.5f32;
        let place = |i: usize| {
            let (x, y) = ((i % side) as f32 * spacing, (i / side) as f32 * spacing);
            Mat4::from_translation(Vec3::new(x, y, 0.0))
        };
        let middle = Vec3::new(side as f32 * spacing / 2.0, side as f32 * spacing / 2.0, 1.0);
        let camera = Camera::orbit(
            middle,
            side as f32 * spacing * 1.1 + 6.0,
            -std::f32::consts::FRAC_PI_2,
            0.85,
        );
        let mut renderer = Renderer::new(&gpu, format, 4);
        renderer.game_shaders = true;
        let targets = mg_render::Targets::new(&gpu, format, 4, width, height);
        let (mut pose, mut encode, mut whole, mut instances_made) =
            (Vec::new(), Vec::new(), Vec::new(), 0);
        let mut gpu_times = Vec::new();
        let mut time = 0.0f32;
        let mut last: Option<wgpu::SubmissionIndex> = None;
        for frame in 0..frames + 4 {
            time += (1.0 / fps) as f32;
            let t0 = Instant::now();
            let mut instances = Vec::new();
            for (i, c) in chosen.iter().enumerate() {
                // (A phase of its own: a creature's clock starts when it is
                // listed.)
                let at = time + i as f32 * 0.37;
                instances.extend(c.instances(c.idle.as_deref(), at, place(i)));
            }
            let t1 = Instant::now();
            instances_made = instances.len();
            let scene = Scene {
                instances,
                area: AreaLight::default(),
                background: [0.2, 0.25, 0.3],
                ..Default::default()
            };
            // (One frame drawn while the next is posed and encoded, as the
            // app paces them.)
            if let Some(index) = last.take() {
                let w = Instant::now();
                let _ = gpu.device.poll(wgpu::PollType::Wait {
                    submission_index: Some(index),
                    timeout: Some(Duration::from_secs(10)),
                });
                if frame > 4 {
                    gpu_times.push(w.elapsed());
                }
            }
            let t2 = Instant::now();
            renderer.render_targets(&gpu, rm, &scene, &camera, &targets);
            let t3 = Instant::now();
            last = Some(gpu.queue.submit([]));
            if frame >= 4 {
                pose.push(t1 - t0);
                encode.push(t3 - t2);
                whole.push(t3 - t0);
            }
        }
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        let ms = |d: Duration| d.as_secs_f64() * 1000.0;
        let at = |mut v: Vec<Duration>, q: f64| {
            v.sort();
            v.get(((v.len() as f64 - 1.0) * q) as usize).copied().unwrap_or_default()
        };
        let median = at(pose.clone(), 0.5);
        println!(
            "  {what}, {n:3} ({instances_made} instances, {} with parts): posed {:6.2} ms (worst tenth {:6.2}; \
             {:5.1} us a creature), draws encoded {:6.2} ms, waited for the GPU {:6.2} ms, \
             the frame {:6.2} ms; budget 6.94 ms",
            chosen.iter().filter(|c| c.part_count() > 0).count(),
            ms(median),
            ms(at(pose, 0.9)),
            ms(median) * 1000.0 / n.max(1) as f64,
            ms(at(encode, 0.5)),
            ms(at(gpu_times, 0.5)),
            ms(at(whole, 0.5)),
        );
        if std::env::var("POSE_DRAWN").is_ok() {
            eprintln!("  {:?}", renderer.drawn);
        }
        if let Ok(dir) = std::env::var("POSE_SHOTS") {
            let img = gpu.read_rgba(&targets.color);
            std::fs::create_dir_all(&dir).unwrap();
            let file = std::fs::File::create(
                std::path::Path::new(&dir).join(format!("{}-{n}.png", what.replace(' ', "-"))),
            )
            .unwrap();
            let mut enc = png::Encoder::new(std::io::BufWriter::new(file), img.width, img.height);
            enc.set_color(png::ColorType::Rgba);
            enc.write_header().unwrap().write_image_data(&img.data).unwrap();
        }
    }
}

/// A bow worn in the right hand's slot is held in the left hand, and a
/// crossbow in the right raises that arm (`xbowr`), as the client holds
/// them (`batch10_held_skin`'s `ranged`); a sling stays in the right hand.
#[test]
fn a_bow_is_held_in_the_left_hand_and_a_crossbow_raised() {
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let holding = |base_item: i32| {
        let mut utc = CreatureLook::new(6).to_utc();
        let mut s = mg_gff::Struct::new(0x10);
        s.set("EquippedRes", mg_gff::Value::resref("held".parse().unwrap()));
        utc.set("Equip_ItemList", mg_gff::Value::List(vec![s]));
        // (The weapon proficiencies, or the game takes the item off.)
        let feats = [32u16, 44, 45, 46].map(|f| {
            let mut e = mg_gff::Struct::new(1);
            e.set("Feat", mg_gff::Value::Word(f));
            e
        });
        utc.set("FeatList", mg_gff::Value::List(feats.to_vec()));
        let items = move |_: ResRef| -> Option<Gff> {
            let mut g = Gff::new(*b"UTI ");
            g.root.set("BaseItem", mg_gff::Value::Int(base_item));
            for part in ["ModelPart1", "ModelPart2", "ModelPart3"] {
                g.root.set(part, mg_gff::Value::Byte(11));
            }
            Some(g)
        };
        let preview = creature(&game, &utc, &items).unwrap();
        let hands: Vec<String> =
            preview.parts.iter().filter(|p| p.item).filter_map(|p| p.attach.clone()).collect();
        (hands, preview.overlay)
    };
    let (bow, over) = holding(8);
    assert_eq!((bow, over), (vec!["lhand".to_string(); 3], None), "a longbow");
    let (xbow, over) = holding(6);
    assert_eq!(
        (xbow, over.as_deref()),
        (vec!["rhand".to_string(); 3], Some(mg_preview::CROSSBOW_OVERLAY)),
        "a heavy crossbow"
    );
    let (sling, over) = holding(61);
    assert_eq!((sling, over), (vec!["rhand".to_string()], None), "a sling");
}

/// Armor and a cloak on each player race's body, man and woman, are drawn
/// with that body's own models (a half-elf's are the human's); on a human
/// of phenotype 0 they are what they were before there was a choice; and
/// phenotype 2 takes its own models.
#[test]
fn armor_and_cloaks_are_worn_by_the_body_chosen() {
    use mg_preview::{Wearer, item_on, item_worn};
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let armor = blueprint(&game, "nw_aarcl001", ResType::UTI).root;
    let cloak = blueprint(&game, "nw_maarcl055", ResType::UTI).root;
    let bodies = game.player_bodies();
    let mut appearances: Vec<usize> = bodies.iter().map(|b| b.row).collect();
    appearances.sort();
    assert_eq!(appearances, [0, 1, 2, 3, 4, 5, 6], "{bodies:?}");
    let letters = ["d", "e", "g", "a", "h", "o", "h"];
    for (appearance, letter) in appearances.into_iter().zip(letters) {
        for female in [false, true] {
            let g = if female { "f" } else { "m" };
            let phenotypes = game.body_phenotypes(appearance as u16, female);
            for ph in phenotypes.iter().map(|c| c.row).filter(|ph| [0, 2].contains(ph)) {
                let wearer = Wearer::new(appearance as u16, female, ph as u8);
                let p = item_worn(&game, &armor, &wearer).unwrap();
                let skeleton = format!("p{g}{letter}{ph}");
                assert_eq!(p.base.model, skeleton, "{wearer:?}");
                let race = format!("p{g}{letter}");
                assert!(p.parts.len() > 10, "{wearer:?}");
                assert!(p.parts.iter().all(|part| part.model.starts_with(&race)), "{wearer:?}");
                let chest = format!("{skeleton}_chest");
                assert!(p.parts.iter().any(|part| part.model.starts_with(&chest)), "{wearer:?}");
                let p = item_worn(&game, &cloak, &wearer).unwrap();
                assert!(p.base.model.starts_with(&race), "{}", p.base.model);
                assert!(p.base.model.contains("_cloak_"), "{}", p.base.model);
            }
        }
    }
    for female in [false, true] {
        for item in [&armor, &cloak] {
            let human = item_worn(&game, item, &Wearer::human(female)).unwrap();
            assert_eq!(human, item_on(&game, item, female).unwrap());
        }
    }
    // Phenotype 2 of a human has its own skeleton.
    let large = item_worn(&game, &armor, &Wearer::new(6, false, 2)).unwrap();
    assert_eq!(large.base.model, "pmh2");
}

/// One of an armor's parts alone is on the body chosen too.
#[test]
fn a_part_alone_is_worn_by_the_body_chosen() {
    use mg_preview::{Wearer, armor_part, armor_part_worn};
    let Some(game) = game() else {
        eprintln!("skipped: no game install");
        return;
    };
    let armor = blueprint(&game, "nw_aarcl001", ResType::UTI).root;
    let dwarf = armor_part_worn(&game, &armor, &Wearer::new(0, false, 0), &["chest"]).unwrap();
    assert_eq!(dwarf.parts.len(), 1);
    assert!(dwarf.parts[0].model.starts_with("pmd0_chest"), "{}", dwarf.parts[0].model);
    let human = armor_part_worn(&game, &armor, &Wearer::human(true), &["chest"]).unwrap();
    assert_eq!(human, armor_part(&game, &armor, true, &["chest"]).unwrap());
}

/// The models missing for a body, from tables and names of our own: an
/// armor's parts and robe, what the robe hides and the bare parts left
/// out, a phenotype's default taken; a cloak, and the human woman's shown
/// as the man's. What is missing is not drawn.
#[test]
fn the_models_missing_for_a_body_are_named() {
    use mg_gff::{Struct, Value};
    use mg_preview::{Wearer, item_worn, missing_models};
    let mut mem = mg_resman::MemContainer::new();
    let mut put = |name: &str, t: ResType, text: &str| {
        mem.insert(mg_resman::ResKey::parse(name, t).unwrap(), text.as_bytes().to_vec());
    };
    let table = |rows: &str| format!("2DA V2.0\n\n{rows}");
    let tables = [
        (
            "baseitems",
            "  label ItemClass ModelType DefaultModel\n0 cloak cloak 1 ****\n1 armor AArCl 3 ****\n",
        ),
        (
            "appearance",
            "  LABEL RACE MODELTYPE\n0 Dwarf D P\n1 a A S\n2 a A S\n3 a A S\n\
          4 a A S\n5 a A S\n6 Human H P\n",
        ),
        ("gender", "  NAME GENDER\n0 Male M\n1 Female F\n"),
        ("phenotype", "  Label DefaultPhenoType\n0 Normal 0\n1 Own 0\n2 Alone 2\n"),
        ("parts_robe", "  COSTMODIFIER HIDECHEST\n0 0 0\n1 0 0\n2 0 1\n3 0 0\n"),
        ("parts_chest", "  COSTMODIFIER ACBONUS\n0 0 0\n1 0 0\n"),
        ("cloakmodel", "  LABEL MODEL TEXTURE\n0 a 1 1\n1 b 2 1\n2 c 3 1\n"),
        ("capart", "  NAME MDLNAME NODENAME\n0 Torso chest torso_g\n1 Legl legl lthigh_g\n"),
    ];
    for (name, rows) in tables {
        put(name, ResType::TWODA, &table(rows));
    }
    for model in [
        "pmh0",
        "pmd0",
        "pmd1",
        "pmd2",
        "pfh0",
        "pmh0_chest005",
        "pmd0_legl007",
        "pmh0_legl007",
        "pmd2_chest005",
        "pmh0_cloak_001",
        "pmd0_cloak_001",
        "pfh0_cloak_001",
        "pmh0_cloak_002",
    ] {
        put(model, ResType::MDL, "");
    }
    let mut rm = mg_resman::ResMan::new();
    rm.add(mg_resman::priority::KEY, "mem", mg_resman::LayerClass::Key, mem);
    let game = GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH));
    let armor = |chest: u8, thigh: u8, robe: u8| {
        let mut s = Struct::new(0);
        s.set("BaseItem", Value::Int(1));
        s.set("ArmorPart_Torso", Value::Byte(chest));
        s.set("ArmorPart_LThigh", Value::Byte(thigh));
        s.set("ArmorPart_Robe", Value::Byte(robe));
        s
    };
    let cloak = |row: u8| {
        let mut s = Struct::new(0);
        s.set("BaseItem", Value::Int(0));
        s.set("ModelPart1", Value::Byte(row));
        s
    };
    let (human, dwarf) = (Wearer::human(false), Wearer::new(0, false, 0));
    let named = |item: &Struct, w: &Wearer| -> Vec<(&'static str, i64, bool)> {
        missing_models(&game, item, w)
            .into_iter()
            .map(|m| (m.piece, m.number, m.as_a_man_s))
            .collect()
    };
    assert_eq!(named(&armor(5, 7, 0), &human), []);
    assert_eq!(named(&armor(5, 7, 0), &dwarf), [("chest", 5, false)]);
    assert_eq!(named(&armor(1, 0, 0), &dwarf), [], "bare skin and nothing");
    // Phenotype 1 has no parts of its own: its default's are its parts.
    let own = Wearer::new(0, false, 1);
    assert_eq!(named(&armor(5, 7, 0), &own), [("chest", 5, false)]);
    let alone = Wearer::new(0, false, 2);
    assert_eq!(named(&armor(5, 7, 0), &alone), [("legl", 7, false)]);
    // A robe no body has, and one that hides the chest with it.
    assert_eq!(named(&armor(5, 0, 1), &dwarf), [("chest", 5, false), ("robe", 1, false)]);
    assert_eq!(named(&armor(5, 0, 2), &dwarf), [("robe", 2, false)]);
    // An appearance that is no body of parts: nothing to say.
    assert_eq!(named(&armor(5, 7, 0), &Wearer::new(3, false, 0)), []);
    // Cloaks.
    assert_eq!(named(&cloak(0), &dwarf), []);
    assert_eq!(named(&cloak(1), &human), []);
    assert_eq!(named(&cloak(1), &dwarf), [("cloak", 2, false)]);
    assert_eq!(named(&cloak(1), &Wearer::human(true)), [("cloak", 2, true)]);
    assert_eq!(named(&cloak(2), &human), [("cloak", 3, false)]);
    assert_eq!(named(&cloak(0), &Wearer::human(true)), []);
    // Drawn so: a dwarf's armor without its chest, no cloak at all.
    let drawn = item_worn(&game, &armor(5, 7, 0), &dwarf).unwrap();
    let models: Vec<&str> = drawn.parts.iter().map(|p| p.model.as_str()).collect();
    assert!(models.contains(&"pmd0_legl007"), "{models:?}");
    assert!(!models.iter().any(|m| m.contains("chest")), "{models:?}");
    let none = item_worn(&game, &cloak(1), &dwarf).unwrap_err().to_string();
    assert!(none.starts_with("No model made for this body: cloak "), "{none}");
    assert_eq!(
        item_worn(&game, &cloak(1), &Wearer::human(true)).unwrap().base.model,
        "pmh0_cloak_002"
    );
}

/// A texture replacement (`TextureReplace`, `ReplaceObjectTexture`) on a
/// mesh with a material is drawn as the game draws it: GitHub issue 59's
/// seventeen cards, measured in the unmodified Linux client by the
/// reporter (ASCII and compiled models alike), each card here a placeable
/// model of one flat 1 m square, `selfillumcolor 1 1 1`, its `bitmap` a
/// red TGA of its own name. A "same" card has an MTR named like its
/// bitmap, a "separate" card names another with `materialname`. The
/// replacement is the object's saved field. The game's rule, read in the
/// client by the reporter: the new name is asked for as a material first
/// (its material is then the mesh's: l, m, o); else only the mesh's own
/// bitmap is renamed, and a material's `texture0` wins over it (f, g; h
/// renames a name the mesh does not have). A `materialname` material is
/// lost after any replacement on the object (i, j, k, n, p): measured,
/// not traced in the client. Drawn with Moonglow's own shader and (with
/// the game installed) the game's; pictures in
/// `target/test-output/texture-replace-cards/`.
#[test]
fn texture_replacements_on_materials_look_as_in_the_game() {
    use mg_gff::{Struct, Value};
    use mg_render::Camera;
    #[derive(Clone, Copy)]
    enum Mat {
        None,
        /// An MTR named like the bitmap, its `texture0` the bitmap itself.
        SameOwn,
        /// An MTR named like the bitmap, its `texture0` blue.
        SameBlue,
        /// A `materialname` MTR, its `texture0` blue.
        SeparateBlue,
    }
    // (Old: `BITMAP` the card's bitmap, `MAT` its material's name.)
    // (A card, its material, its replacement (old, new) and the game's color.)
    type Card = (char, Mat, Option<(&'static str, &'static str)>, &'static str);
    let cards: [Card; 17] = [
        ('a', Mat::None, None, "red"),
        ('b', Mat::SameOwn, None, "red"),
        ('c', Mat::SameBlue, None, "blue"),
        ('d', Mat::SeparateBlue, None, "blue"),
        ('e', Mat::None, Some(("BITMAP", "mgt_green")), "green"),
        ('f', Mat::SameOwn, Some(("BITMAP", "mgt_green")), "red"),
        ('g', Mat::SameBlue, Some(("BITMAP", "mgt_green")), "blue"),
        ('h', Mat::SameBlue, Some(("mgt_blue", "mgt_green")), "blue"),
        ('i', Mat::SeparateBlue, Some(("BITMAP", "mgt_green")), "green"),
        ('j', Mat::SeparateBlue, Some(("mgt_blue", "mgt_green")), "red"),
        ('k', Mat::SeparateBlue, Some(("MAT", "mgt_green")), "red"),
        ('l', Mat::None, Some(("BITMAP", "mgt_yellow")), "yellow"),
        ('m', Mat::SameOwn, Some(("BITMAP", "mgt_yellow")), "yellow"),
        ('n', Mat::SeparateBlue, Some(("MAT", "mgt_yellow")), "red"),
        ('o', Mat::SeparateBlue, Some(("BITMAP", "mgt_yellow")), "yellow"),
        ('p', Mat::SeparateBlue, Some(("mgt_nothing", "mgt_green")), "red"),
        ('q', Mat::SameBlue, Some(("mgt_nothing", "mgt_green")), "blue"),
    ];
    // The cards' files, written as the reporter made them.
    let dir = mg_testkit::scratch_dir("texture-replace-cards-data");
    let tga = |name: &str, rgb: [u8; 3]| {
        let data = [rgb[0], rgb[1], rgb[2], 255].repeat(16);
        let image = mg_image::Rgba { width: 4, height: 4, data };
        std::fs::write(dir.join(format!("{name}.tga")), mg_image::write_tga(&image)).unwrap();
    };
    tga("mgt_green", [0, 255, 0]);
    tga("mgt_blue", [0, 0, 255]);
    // (The yellow MTR has no TGA of its own name.)
    tga("mgt_yel", [255, 255, 0]);
    std::fs::write(dir.join("mgt_yellow.mtr"), "texture0 mgt_yel\n").unwrap();
    for (c, mat, _, _) in &cards {
        let (model, bitmap, separate) =
            (format!("mgc_{c}"), format!("mgb_{c}"), format!("mgm_{c}"));
        tga(&bitmap, [255, 0, 0]);
        let mut lines = format!("  bitmap {bitmap}\n");
        match mat {
            Mat::None => {}
            Mat::SameOwn => {
                std::fs::write(dir.join(format!("{bitmap}.mtr")), format!("texture0 {bitmap}\n"))
                    .unwrap();
            }
            Mat::SameBlue => {
                std::fs::write(dir.join(format!("{bitmap}.mtr")), "texture0 mgt_blue\n").unwrap();
            }
            Mat::SeparateBlue => {
                std::fs::write(dir.join(format!("{separate}.mtr")), "texture0 mgt_blue\n").unwrap();
                lines += &format!("  materialname {separate}\n");
            }
        }
        let mdl = format!(
            "newmodel {model}\nsetsupermodel {model} NULL\nclassification placeable\n\
             beginmodelgeom {model}\nnode dummy {model}\n  parent NULL\nendnode\n\
             node trimesh card\n  parent {model}\n  ambient 1 1 1\n  diffuse 1 1 1\n  \
             selfillumcolor 1 1 1\n{lines}  verts 4\n    0 0 0\n    1 0 0\n    1 1 0\n    \
             0 1 0\n  tverts 4\n    0 0 0\n    1 0 0\n    1 1 0\n    0 1 0\n  faces 2\n    \
             0 1 2 1 0 1 2 0\n    0 2 3 1 0 2 3 0\nendnode\nendmodelgeom {model}\n\
             donemodel {model}\n"
        );
        std::fs::write(dir.join(format!("{model}.mdl")), mdl).unwrap();
    }
    let Some(gpu) = gpu() else { return };
    // (Over the game's install where there is one, for its shaders.)
    let installed = mg_testkit::nwn_root();
    let mut rm = match &installed {
        Some(root) => mg_testkit::shared_resman(&GameInstall::new(root, None, "en")).unwrap(),
        None => mg_resman::ResMan::new(),
    };
    rm.add(
        mg_resman::priority::OVERRIDE,
        "cards",
        mg_resman::LayerClass::Directory,
        mg_resman::DirContainer::open(&dir),
    );
    let game = GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH));
    let rm = &game.resman;
    let load = |name: &str| -> Option<Arc<Model>> {
        let data = rm.get_named(name, ResType::MDL).ok()?;
        Model::read(&data).ok().map(Arc::new)
    };
    let gap = 1.5;
    let mut instances = Vec::new();
    for (i, (c, _, replace, _)) in cards.iter().enumerate() {
        let mut object = Struct::new(0);
        if let Some((old, new)) = replace {
            let old = match *old {
                "BITMAP" => format!("mgb_{c}"),
                "MAT" => format!("mgm_{c}"),
                o => o.to_string(),
            };
            let mut entry = Struct::new(0);
            entry.set("OldTexture", Value::resref(ResRef::from_str(&old).unwrap()));
            entry.set("NewTexture", Value::resref(ResRef::from_str(new).unwrap()));
            let mut outer = Struct::new(0);
            outer.set("TextureReplaceLi", Value::List(vec![entry]));
            object.set("TextureReplace", Value::Struct(outer));
        }
        let preview = mg_preview::replaced(&game, Preview::model(&format!("mgc_{c}")), &object);
        let composed = Composed::new(&gpu, &preview, &load).expect("card");
        let at = Mat4::from_translation(Vec3::new(i as f32 * gap, 0.0, 0.0));
        instances.extend(composed.instances(None, 0.0, at));
    }
    let scene = Scene {
        instances,
        area: AreaLight { ambient: Vec3::ZERO, ..Default::default() },
        background: [0.2, 0.2, 0.2],
        ..Default::default()
    };
    let middle = Vec3::new(16.0 * gap * 0.5 + 0.5, 0.5, 0.0);
    let camera = Camera {
        eye: middle + Vec3::new(0.0, -2.0, 30.0),
        target: middle,
        fov_y: 0.1,
        near: 1.0,
        far: 100.0,
    };
    let (w, h) = (17 * 40, 80);
    let to_pixel = |p: Vec3| {
        let c = (camera.projection(w as f32 / h as f32) * camera.view()).project_point3(p);
        (((c.x + 1.0) * 0.5 * w as f32) as u32, ((1.0 - c.y) * 0.5 * h as f32) as u32)
    };
    let out = mg_testkit::output_dir("texture-replace-cards");
    let color = |p: [u8; 4]| match (p[0] > 160, p[1] > 160, p[2] > 160) {
        (true, false, false) => "red",
        (false, true, false) => "green",
        (false, false, true) => "blue",
        (true, true, false) => "yellow",
        _ => "other",
    };
    let mut failures = Vec::new();
    for shaders in [false, true] {
        if shaders && installed.is_none() {
            eprintln!("skipped: the game's shaders, no game install");
            continue;
        }
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 1);
        r.game_shaders = shaders;
        let img = r.render_image(&gpu, rm, &scene, &camera, w, h);
        if shaders {
            assert_eq!(r.game_shader_failures(), &[]);
            assert!(r.drawn.game > 0, "{:?}", r.drawn);
        }
        let path = out.join(format!("cards_{}.png", if shaders { "game" } else { "own" }));
        let file = std::fs::File::create(&path).unwrap();
        let mut enc = png::Encoder::new(std::io::BufWriter::new(file), img.width, img.height);
        enc.set_color(png::ColorType::Rgba);
        enc.write_header().unwrap().write_image_data(&img.data).unwrap();
        for (i, (c, _, _, want)) in cards.iter().enumerate() {
            let (x, y) = to_pixel(Vec3::new(i as f32 * gap + 0.5, 0.5, 0.0));
            let got = color(img.pixel(x, y));
            eprintln!("shaders {shaders}: card {c}: {got} (the game's {want})");
            if got != *want {
                failures.push(format!("shaders {shaders}: card {c} {got}, the game's {want}"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
