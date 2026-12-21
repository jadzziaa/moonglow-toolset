//! Material providers in the actual area and model views. Two creatures
//! share a mesh and the same material. The first takes an integer, the
//! second a vector. Neither value may cross to the other or into a file.

use std::fs;
use std::time::Instant;

use crate::common::*;
use mg_gff::Value;
use mg_module::instances::{Placement, Placing, instance};
use mg_ui::model_view::Source;

fn guard() -> ResKey {
    ResKey::parse("guard", ResType::UTC).unwrap()
}

fn setup(module: &mut Module, game: &mg_rules::GameData, area: ResRef) {
    let key = ResKey::new(area, ResType::GIT);
    let mut git = module.gff(&key).unwrap().unwrap();
    let mut utc = Gff::read(&game.resman.get_named("nw_ogre01", ResType::UTC).unwrap()).unwrap();
    utc.root.set("Equip_ItemList", Value::List(vec![]));
    module.set_gff(guard(), &utc).unwrap();
    let placing = Placing { game, item: &|_| None };
    let actors = [18.0, 22.0].map(|x| {
        let at = Placement { position: [x, 20.0, 0.0], rotation: 270f32.to_radians() };
        let mut object = instance(&placing, ResType::UTC, &utc.root, at, &[]).unwrap();
        let tag = if x < 20.0 { "left" } else { "right" };
        object.set("Tag", Value::String(tag.as_bytes().to_vec()));
        object
    });
    git.root.set("Creature List", Value::List(actors.into()));
    module.set_gff(key, &git).unwrap();
}

fn picture(h: &mut Harness<'_, Moonglow>, area: ResRef, colors: [[u8; 3]; 2]) {
    game_shaders_ready(h);
    let start = Instant::now();
    while h.state().under_way().is_some() {
        assert!(start.elapsed().as_secs() < 60, "{:?}", h.state().plugins.preview_status);
        h.step();
    }
    let image = h.render().unwrap();
    for (x, color) in [18.0, 22.0].into_iter().zip(colors) {
        let p = screen(h, area, glam::Vec3::new(x, 20.0, 1.5));
        let x = (p.x * h.ctx.pixels_per_point()).round() as u32;
        let y = (p.y * h.ctx.pixels_per_point()).round() as u32;
        let crop = image::imageops::crop_imm(&image, x - 50, y - 70, 100, 140).to_image();
        let matches = crop
            .pixels()
            .filter(|p| p.0[..3].iter().zip(color).all(|(a, b)| a.abs_diff(b) < 12))
            .count();
        assert!(matches > 250, "expected {color:?} at ({x}, {y}), got {matches} pixels");
    }
}

#[test]
fn each_actor_and_their_blueprint_get_only_their_own_display_values() {
    with_game_shaders(true, || {
        let dir = mg_testkit::scratch_dir("ui-material-providers");
        let user = user_folder(&dir, &["override"]);
        let files = user.join("override");
        fs::write(
            files.join("c_ogrea.mtr"),
            "\
customshadervs vslit
customshaderfs mglook
parameter int Choice 0
parameter float Colorway 1 0 1 1
",
        )
        .unwrap();
        fs::write(
            files.join("mglook.shd"),
            "\
#define SHADER_TYPE 2
uniform int Choice;
uniform vec4 Colorway;
void main() {
    gl_FragColor = Choice == 1 ? vec4(0.0, 1.0, 1.0, 1.0) : Colorway;
}
",
        )
        .unwrap();
        let Some((mut h, area)) =
            area_harness_with("material-providers", "ttr01", None, 4, Some(user), &setup)
        else {
            return;
        };
        let orbit = h.state_mut().area_views.get_mut(&area).unwrap().orbit.as_mut().unwrap();
        orbit.target = glam::Vec3::new(20.0, 20.0, 1.5);
        (orbit.distance, orbit.pitch, orbit.yaw) = (15.0, 0.56, (-90f32).to_radians());
        let default = [255, 0, 255];
        let cyan = [0, 255, 255];
        let yellow = [255, 255, 0];
        picture(&mut h, area, [default, default]);
        let ws = h.state().ws.as_ref().unwrap();
        let history = |w: &mg_edit::Workspace| {
            (w.revision(), w.undo_depth(), w.redo_depth(), w.module.is_dirty())
        };
        let before = history(ws);
        let original = ws.module.get(&guard()).unwrap().to_vec();
        let git = ResKey::new(area, ResType::GIT);
        let placed = ws.module.get(&git).unwrap().to_vec();
        let plugin = dir.join("plugins/color");
        fs::create_dir_all(&plugin).unwrap();
        fs::write(
            plugin.join("plugin.cfg"),
            "[plugin]\nid = test.color\nname = Colors\nversion = 1.0.0\napi = 0.18\nlicense = MIT\n\
             [preview]\nid = look\nkinds = creature\n",
        )
        .unwrap();
        fs::write(
            plugin.join("main.luau"),
            r#"
local mg = require("@moonglow")
mg.preview("look", function(ctx,t)
    if t.source == "blueprint" then
        return {{all=true, name="colorway", float={0,1,0,1}}}
    elseif t.selected then
        return {}
    elseif t.fields.Tag == "left" then
        return {{material="C_OGREA", name="choice", int=1}}
    end
    return {{all=true, name="Colorway", float={1,1,0,1}}}
end)
"#,
        )
        .unwrap();
        let app = h.state_mut();
        app.plugin_dir = Some(dir.join("plugins"));
        app.load_plugins();
        app.enable_plugin("test.color", true);
        picture(&mut h, area, [cyan, yellow]);
        let usage = h.state().preview_value_usage();
        assert_eq!(usage.0, 2);
        picture(&mut h, area, [cyan, yellow]);
        assert_eq!(h.state().preview_value_usage(), usage);
        h.state_mut().area_views.get_mut(&area).unwrap().selection =
            vec![(mg_area::ObjectKind::Creature, 0)];
        picture(&mut h, area, [default, yellow]);
        assert_eq!(h.state().preview_value_usage().0, 3);
        h.state_mut().settings.disabled_plugin_previews.push("test.color".into());
        picture(&mut h, area, [default, default]);

        let source = Source::Resource(guard());
        let app = h.state_mut();
        app.settings.disabled_plugin_previews.clear();
        app.actions.push(mg_ui::Action::OpenTab(Tab::Model(guard())));
        let start = Instant::now();
        loop {
            h.step();
            if let Some(view) = h.state_mut().model_views.get_mut(&source) {
                view.playing = false;
                if view.holds_targets() && h.state().under_way().is_none() {
                    break;
                }
            }
            assert!(start.elapsed().as_secs() < 60);
        }
        let app = h.state_mut();
        let preview = app.model_views[&source].preview().unwrap();
        let value = preview.base.material_values.last().unwrap();
        assert_eq!(value.value, mg_image::mtr::Param::Float(vec![0.0, 1.0, 0.0, 1.0]));
        let out = dir.join("export");
        fs::create_dir(&out).unwrap();
        app.dialogs = Box::new(NoDialogs { folders: vec![out.clone()], ..Default::default() });
        mg_ui::model_view::export_files(app, &source);
        assert_eq!(fs::read(out.join(guard().to_string())).unwrap(), original);
        let ws = app.ws.as_ref().unwrap();
        assert_eq!(ws.module.get(&git).unwrap(), placed);
        assert_eq!(history(ws), before);
    });
}
