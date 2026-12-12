//! An area read again (the game data changed: Reload Resources, a
//! command's haks closed and opened again) is drawn as it was first drawn
//! with the game's shaders, once nothing is under way.

use crate::common::*;

/// The mean color of a square at the area view's middle.
fn middle(h: &Harness<'_, Moonglow>, img: &image::RgbaImage, area: ResRef) -> [u64; 3] {
    let rect = h.state().area_views[&area].rect;
    let (cx, cy) = (rect.center().x as u32, rect.center().y as u32);
    let mut sum = [0u64; 3];
    for y in cy - 60..cy + 60 {
        for x in cx - 60..cx + 60 {
            let p = img.get_pixel(x, y);
            (0..3).for_each(|c| sum[c] += u64::from(p[c]));
        }
    }
    sum.map(|s| s / 14400)
}

/// Whether two colors are within `by` of each other in each channel.
fn near(a: &[u64; 3], b: &[u64; 3], by: u64) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(*b) <= by)
}

/// The game's `inc_lighting`, its area's ambient light tripled and raised:
/// the game's programs then draw the area far brighter than Moonglow's own
/// shader, which takes their place while they are made.
fn bright_lighting(root: &std::path::Path) -> Vec<u8> {
    let game = game_data(root);
    let key = ResKey::parse("inc_lighting", ResType::from_extension("shd").unwrap()).unwrap();
    let text = String::from_utf8(game.resman.get(&key).unwrap().to_vec()).unwrap();
    let from = "AmbientLight = lightAreaAmbient;";
    assert!(text.contains(from), "the game's inc_lighting sets the ambient light otherwise");
    text.replace(from, "AmbientLight = lightAreaAmbient * 3.0 + vec3(0.3);").into_bytes()
}

/// An area on a hak whose `inc_lighting` changes the game's lighting is
/// drawn with the game's shaders, then read again (the game data
/// changed) while the game's programs are held back: the view draws it
/// with Moonglow's own shader meanwhile. Once the programs are made, the
/// picture is drawn again with them at once, not at its animations' next
/// step: with nothing under way, the view shows what it showed at first.
/// (Kept to that step, the window's work looked done while Moonglow's
/// picture was shown: a command's haks closed and opened again on The
/// Domains of Dread's tileset measured a mean of (64, 59, 59) first and
/// (83, 76, 73), Moonglow's, after.) Pictures in
/// `target/test-output/area-reread/`.
#[test]
fn an_area_read_again_is_drawn_with_the_game_s_programs_once_they_are_made() {
    struct Unhold;
    impl Drop for Unhold {
        fn drop(&mut self) {
            mg_render::guard::hold_programs(false);
        }
    }
    let Some(root) = mg_testkit::nwn_root() else { return };
    // (The programs held back: no other test renders meanwhile.)
    mg_testkit::gpu::alone();
    let _unhold = Unhold;
    let dir = mg_testkit::scratch_dir("ui-area-reread-user");
    let user = user_folder(&dir, &["override", "hak"]);
    let mut hak = mg_erf::ErfWriter::new(*b"HAK ");
    let shd = ResType::from_extension("shd").unwrap();
    hak.add(ResRef::from_str("inc_lighting").unwrap(), shd, bright_lighting(&root)).unwrap();
    std::fs::write(user.join("hak/mg_reread_bright.hak"), hak.to_bytes().unwrap()).unwrap();
    let prepare = |m: &mut mg_module::Module, _: &mg_rules::GameData, _: ResRef| {
        let key = ResKey::parse("module", ResType::IFO).unwrap();
        let mut ifo = m.gff(&key).unwrap().unwrap();
        let list = mg_module::attach::hak_list(&ifo.root, &["mg_reread_bright".to_string()]);
        ifo.root.set("Mod_HakList", list);
        m.set_gff(key, &ifo).unwrap();
    };
    let out = mg_testkit::test_output().join("area-reread");
    std::fs::create_dir_all(&out).unwrap();
    with_game_shaders(true, || {
        let Some((mut h, area)) =
            area_harness_with("reread-bright", "ttr01", None, 4, Some(user.clone()), &prepare)
        else {
            return;
        };
        settle(&mut h);
        game_shaders_ready(&mut h);
        settle(&mut h);
        let first = h.render().expect("render");
        first.save(out.join("first.png")).unwrap();
        let was = middle(&h, &first, area);

        // Read again, the game's programs held back: Moonglow's own shader
        // draws the area meanwhile.
        mg_render::guard::hold_programs(true);
        std::fs::write(user.join("override/mg_reread.2da"), "2DA V2.0\n\n   Label\n0  x\n")
            .unwrap();
        h.state_mut().actions.push(mg_ui::Action::ReloadResources);
        // (Until the frame just run drew the area waiting for the programs
        // and nothing else: the window's other work done.)
        let programs_alone = Some("textures being read or programs made for a picture");
        let started = std::time::Instant::now();
        loop {
            let pictures = h.state().area_views[&area].pictures;
            h.step();
            let drew = h.state().area_views[&area].pictures > pictures;
            let drawn = &h.state().viewport.as_ref().unwrap().renderer.drawn;
            let alone = h.state().under_way() == programs_alone && drawn.textures_pending == 0;
            if drew && drawn.game_pending > 0 && alone {
                break;
            }
            assert!(started.elapsed().as_secs() < 60, "never drawn waiting: {drawn:?}");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(h.state().log.entries.iter().any(|(_, m)| m == "Reloaded override"));
        let waiting = h.render().expect("render");
        waiting.save(out.join("waiting.png")).unwrap();
        let meanwhile = middle(&h, &waiting, area);
        // (The test tells the two apart: the hak's lighting is the game's
        // programs' alone.)
        assert!(!near(&was, &meanwhile, 6), "first {was:?}, waiting {meanwhile:?}");

        // Made, and nothing under way: drawn with them, as at first (in
        // the next frame, the picture drawn a frame before).
        mg_render::guard::hold_programs(false);
        h.state_mut().viewport.as_mut().unwrap().renderer.wait_for_game_programs();
        settle(&mut h);
        let after = h.render().expect("render");
        after.save(out.join("after.png")).unwrap();
        let again = middle(&h, &after, area);
        eprintln!("first {was:?}, waiting {meanwhile:?}, after {again:?}");
        assert!(near(&was, &again, 2), "first {was:?}, waiting {meanwhile:?}, after {again:?}");
    });
}
