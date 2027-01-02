use super::*;

fn mdl(name: &str, textures: &[&str]) -> Vec<u8> {
    let mut text = format!(
        "newmodel {name}\nsetsupermodel {name} NULL\nclassification character\n\
         setanimationscale 1\nbeginmodelgeom {name}\nnode dummy {name}\n  parent NULL\nendnode\n"
    );
    for (i, bitmap) in textures.iter().enumerate() {
        text += &format!(
            "node trimesh face{i}\n  parent {name}\n  bitmap {bitmap}\n\
             verts 3\n    0 0 0\n    1 0 0\n    0 1 0\n  faces 1\n    0 1 2 1 0 0 0 0\nendnode\n"
        );
    }
    (text + &format!("endmodelgeom {name}\ndonemodel {name}\n")).into_bytes()
}

fn plt() -> Vec<u8> {
    mg_image::plt::Plt::new(1, 1, vec![[128, 1]]).write()
}

fn run(m: &Module, mut rm: ResMan, skip: &[&str]) -> Vec<Finding> {
    rm.add(priority::MODULE, "module", LayerClass::Erf, m.container());
    let skip = Skip::parse(skip).unwrap();
    examine_groups(m, &rm, TalkTables::default(), &skip, &mut Timings::default(), None)
        .into_iter()
        .filter(|f| f.check == "head-plt")
        .collect()
}

#[test]
fn one_warning_for_a_head_even_if_unused_or_worn_more_than_once() {
    let mut m = Module::new();
    let name = "pmh0_head245";
    let head = key(name, ResType::MDL);
    let bitmap = "PmH0_HeAd298";
    m.set(head, mdl(name, &[bitmap, bitmap]));
    m.set(key(bitmap, ResType::PLT), plt());

    let found = run(&m, ResMan::new(), &[]);
    let [f] = &found[..] else { panic!("expected one warning for the unused head, got {found:?}") };
    assert_eq!(f.severity, Severity::Warning);
    assert_eq!(f.source, "module");
    assert_eq!(f.resource, head);
    assert!(f.at.contains("face0"), "{f:?}");
    for word in ["pmh0_head298.plt", "pmh0_head245.plt", "copy", "game"] {
        assert!(f.message.contains(word), "{f:?}");
    }

    m.set(
        key("appearance", ResType::TWODA),
        b"2DA V2.0\n\n LABEL RACE MODELTYPE\n0 Human H P\n".to_vec(),
    );
    m.set(key("pmh0", ResType::MDL), mdl("pmh0", &[]));
    let mut utc = Gff::new(*b"UTC ");
    utc.root.set("Appearance_Type", Value::Word(0));
    utc.root.set("Appearance_Head", Value::Byte(245));
    m.set_gff(key("wearer", ResType::UTC), &utc).unwrap();
    let mut git = Gff::new(*b"GIT ");
    git.root.set("Creature List", Value::List(vec![utc.root.clone(), utc.root]));
    m.set_gff(key("area", ResType::GIT), &git).unwrap();
    assert_eq!(run(&m, ResMan::new(), &[]), found);
    assert_eq!(run(&m, ResMan::new(), &["mdl-text", "objects"]), found);
    for skip in ["models", "head-plt", "pmh0_head245.mdl"] {
        assert!(run(&m, ResMan::new(), &[skip]).is_empty(), "{skip}");
    }

    m.set(key(name, ResType::PLT), plt());
    assert!(run(&m, ResMan::new(), &[]).is_empty());
}

#[test]
fn a_compiled_head_keeps_its_mesh_names_but_rechecks_the_load_order() {
    let name = "PFE15_Head1000";
    let donor = "pmh0_head001";
    let binary =
        mg_mdl::compile::compile(&mdl(name, &[donor]), &Default::default()).unwrap().binary;
    let mut hak = MemContainer::new();
    hak.insert(key(name, ResType::MDL), binary);
    let mut rm = ResMan::new();
    let reads = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    rm.add(priority::HAK_USER, "hak:heads", LayerClass::Erf, Watched(hak, reads.clone()));
    rm.layer_mut("hak:heads").unwrap().fingerprint = 1;
    let cache = Cache::new(mg_testkit::scratch_dir("doctor-head-plt"));
    let check = |rm: &ResMan| {
        examine_groups(
            &Module::new(),
            rm,
            TalkTables::default(),
            &Skip::NONE,
            &mut Timings::default(),
            Some(&cache),
        )
        .into_iter()
        .filter(|f| f.check == "head-plt")
        .collect::<Vec<_>>()
    };
    assert!(check(&rm).is_empty());
    assert!(reads.lock().unwrap().contains(&key(name, ResType::MDL)));
    reads.lock().unwrap().clear();
    let mut game = MemContainer::new();
    game.insert(key(donor, ResType::PLT), plt());
    // A different gender or race cannot supply the phenotype-zero fallback.
    for other in ["pme0_head1000", "pfh0_head1000"] {
        game.insert(key(other, ResType::PLT), plt());
    }
    rm.add(priority::KEY, "game", LayerClass::Key, game);
    let found = check(&rm);
    let [f] = &found[..] else { panic!("{found:?}") };
    assert_eq!(f.source, "hak:heads");
    assert_eq!(f.resource, key(name, ResType::MDL));
    assert!(f.message.to_ascii_lowercase().contains("pfe15_head1000.plt"));
    let mut fallback = MemContainer::new();
    fallback.insert(key("pfe0_head1000", ResType::PLT), plt());
    rm.add(priority::MODULE, "module", LayerClass::Erf, fallback);
    assert!(check(&rm).is_empty());
    rm.remove("module");
    assert_eq!(check(&rm), found);
    assert!(run(&Module::new(), rm, &["hak:heads"]).is_empty());
    assert!(reads.lock().unwrap().is_empty());
}

#[test]
fn the_mesh_must_rely_on_a_plt_for_color() {
    let mut m = Module::new();
    let name = "pmh0_head245";
    let donor = "pmh0_head298";
    let head = key(name, ResType::MDL);
    m.set(key(donor, ResType::PLT), plt());
    m.set(key("paint", ResType::MTR), b"texture0 red\n".to_vec());
    let color = mg_image::tga::write(&mg_image::Rgba::new(1, 1), false);
    m.set(key("red", ResType::TGA), color.clone());
    let material = "pmh0_head298\n  materialname paint";
    m.set(head, mdl(name, &[material, "pmh0_head298\n  render 0"]));
    assert!(run(&m, ResMan::new(), &[]).is_empty());
    m.set(head, mdl(name, &[material, donor]));
    let found = run(&m, ResMan::new(), &[]);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].at, "mesh face1");

    m.set(key(donor, ResType::MTR), b"texture0 red\n".to_vec());
    assert!(run(&m, ResMan::new(), &[]).is_empty());
    m.set(key(donor, ResType::MTR), b"texture1 red\n".to_vec());
    assert_eq!(run(&m, ResMan::new(), &[]), found);
    m.remove(&key(donor, ResType::MTR));
    m.set(key(donor, ResType::TGA), color);
    assert!(run(&m, ResMan::new(), &[]).is_empty());
    // A gray TGA beside a PLT (as on stock dwarf heads) loses to it.
    m.set(key(donor, ResType::TGA), vec![0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 8, 0, 60]);
    assert_eq!(run(&m, ResMan::new(), &[]), found);
    m.set(key(donor, ResType::DDS), standard_dds(0x2_0000, 8));
    assert_eq!(run(&m, ResMan::new(), &[]), found);
    m.set(key(donor, ResType::DDS), standard_dds(0x41, 32));
    assert!(run(&m, ResMan::new(), &[]).is_empty());
}

#[test]
fn only_a_winning_custom_head_that_names_another_heads_plt() {
    let mut m = Module::new();
    let name = "pmh0_head245";
    let donor = "pmh0_head298";
    m.set(key(donor, ResType::PLT), plt());
    for ordinary in ["pmh0_chest245", "pmh0_head", "pmh0_head000", "pmh0_head245_n", "head245"] {
        m.set(key(ordinary, ResType::MDL), mdl(ordinary, &[donor]));
    }
    m.set(key(name, ResType::MDL), mdl(name, &["hair", "pmh0_chest245", "pmh0_head123"]));
    m.set(key("hair", ResType::PLT), plt());
    m.set(key("pmh0_chest245", ResType::PLT), plt());
    let mut game = MemContainer::new();
    game.insert(key("pmh0_head001", ResType::MDL), mdl("pmh0_head001", &[donor]));
    let mut rm = ResMan::new();
    rm.add(priority::KEY, "game", LayerClass::Key, game);
    assert!(run(&m, rm, &[]).is_empty());

    let mut higher = MemContainer::new();
    higher.insert(key(name, ResType::MDL), mdl(name, &["hair"]));
    m.set(key(name, ResType::MDL), mdl(name, &[donor]));
    let mut rm = ResMan::new();
    rm.add(priority::HAK_USER, "hak:heads", LayerClass::Erf, higher);
    assert!(run(&m, rm, &[]).is_empty());
}
