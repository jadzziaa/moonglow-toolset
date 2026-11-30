//! A body part's text skin whose bones are the skeleton's: bound by their
//! names, as the game binds it.

use std::sync::Arc;

use glam::Mat4;
use mg_mdl::{MeshExtra, Model, NodeKind, Skin};

/// `part`'s model with its text skins that name no node of it
/// ([`Skin::named`]) bound to the skeleton it hangs from, in the form of
/// one compiled against it (bones by their place in a depth-first walk of
/// the skeleton's tree, a bind pose for each of its nodes), which
/// [`crate::compose`] draws following it. The model itself where it has no
/// such skin.
///
/// The game binds an ASCII body part's skin so at its first draw, by the
/// engine's code (nwn-mdl-spec MDL-SKIN-010 to -014: names match case
/// aside, `root` the first; a weight whose name matches nothing is
/// dropped, the rest not evened out, so a vertex left with none is not
/// drawn). Seen in the client by a builder, drawn and following the walk;
/// that it bends by its bones, and that the pose it is bound in is the
/// rest pose (taken here), no client run of ours has shown. A head is
/// bound to its own tree (MDL-SKIN-012) and an item is no body part: both
/// are left as they are.
pub(crate) fn bound(model: Arc<Model>, part: &crate::Part, skeleton: &Model) -> Arc<Model> {
    let named = |s: &Skin| s.bones.is_empty() && s.inverse_bind.is_empty() && s.named.is_some();
    let has = model.nodes.iter().any(
        |n| matches!(n.mesh().map(|m| (m.render, &m.extra)), Some((true, MeshExtra::Skin(s))) if named(s)),
    );
    if !has || part.item || part.model.to_ascii_lowercase().contains("_head") {
        return model;
    }
    let Some(hangs) = part
        .attach
        .as_deref()
        .and_then(|name| skeleton.nodes.iter().position(|n| n.name.eq_ignore_ascii_case(name)))
    else {
        return model;
    };
    let order = skeleton.tree_order();
    let place = |name: &str| match name {
        "root" => Some(0),
        _ => order.iter().position(|&n| skeleton.nodes[n].name.eq_ignore_ascii_case(name)),
    };
    let base = mg_render::rest_pose(skeleton);
    let rest = mg_render::rest_pose(&model);
    let mut on = (*model).clone();
    for (n, here) in on.nodes.iter_mut().zip(rest) {
        let NodeKind::Mesh(m) = &mut n.kind else { continue };
        let MeshExtra::Skin(s) = &mut m.extra else { continue };
        if !m.render || !named(s) {
            continue;
        }
        let Some(by_name) = s.named.take() else { continue };
        let mut bones: Vec<usize> = Vec::new();
        let slots: Vec<Option<u16>> = (by_name.names.iter())
            .map(|name| {
                bones.push(place(name)?);
                Some((bones.len() - 1) as u16)
            })
            .collect();
        if bones.is_empty() {
            continue;
        }
        let of = |w: (u16, f32)| match slots.get(usize::from(w.0)) {
            Some(&Some(b)) => (b, w.1),
            _ => (0, 0.0),
        };
        s.weights = by_name.weights.iter().map(|ws| ws.map(of)).collect();
        // (Where the skin is from each of the skeleton's nodes, at rest.)
        let skin: Mat4 = base[hangs] * here;
        let bind = |&n: &usize| {
            let (_, q, t) = (base[n].inverse() * skin).to_scale_rotation_translation();
            (q.to_array(), t.to_array())
        };
        s.inverse_bind = order.iter().map(bind).collect();
        s.bones = bones;
    }
    Arc::new(on)
}

#[cfg(test)]
mod tests {
    use glam::{Mat4, Vec3};
    use mg_render::Gpu;

    use super::*;
    use crate::compose::Composed;
    use crate::{Part, Preview};

    /// A skeleton turned and offset so that a wrong bind shows: the part
    /// hangs from `torso_g`, 1 m up, turned 90 degrees about z; its walk
    /// lifts `neck_g` by 1 m and leaves the rest.
    const SKELETON: &str = "newmodel base\nsetsupermodel base NULL\nclassification character\n\
        beginmodelgeom base\nnode dummy base\n  parent NULL\nendnode\n\
        node dummy pelvis_g\n  parent base\n  position 0 0 0.5\nendnode\n\
        node dummy torso_g\n  parent pelvis_g\n  position 0 0 0.5\n  \
        orientation 0 0 1 1.5707964\nendnode\n\
        node dummy Neck_G\n  parent torso_g\n  position 0 0 0.5\nendnode\n\
        endmodelgeom base\n\
        newanim walk base\n  length 1\n  transtime 0\n  animroot base\n\
        node dummy base\n  parent NULL\nendnode\n\
        node dummy neck_g\n  parent base\n  positionkey 2\n    0 0 0 1.5\n    1 0 0 1.5\nendnode\n\
        doneanim walk base\ndonemodel base\n";

    /// A part of one face and one dummy of its own (`part_b`), its three
    /// vertices weighted as the rows say, in the part at (0, 0, 0),
    /// (1, 0, 0) and (0, 0, 1).
    fn part_text(name: &str, rows: [&str; 3]) -> String {
        format!(
            "newmodel {name}\nsetsupermodel {name} NULL\nclassification character\n\
             beginmodelgeom {name}\nnode dummy {name}\n  parent NULL\nendnode\n\
             node dummy part_b\n  parent {name}\nendnode\n\
             node skin part_s\n  parent {name}\n  bitmap part\n\
             verts 3\n    0 0 0\n    1 0 0\n    0 0 1\n\
             tverts 3\n    0 0 0\n    1 0 0\n    0 1 0\n\
             faces 1\n    0 1 2 1 0 1 2 0\n\
             weights 3\n    {}\n    {}\n    {}\n\
             endnode\nendmodelgeom {name}\ndonemodel {name}\n",
            rows[0], rows[1], rows[2]
        )
    }

    const CHEST: &str = "pmh0_chest001";

    fn text(name: &str, rows: [&str; 3]) -> Model {
        Model::read(part_text(name, rows).as_bytes()).unwrap()
    }

    fn compiled(name: &str, rows: [&str; 3]) -> Model {
        let t = part_text(name, rows);
        let binary = mg_mdl::compile::compile(t.as_bytes(), &Default::default()).unwrap().binary;
        Model::read(&binary).unwrap()
    }

    /// The part's drawn faces' corners, in the creature's space, at
    /// `animation`'s start: empty where nothing is drawn.
    fn drawn(gpu: &Gpu, part: Part, model: Model, animation: Option<&str>) -> Option<(Vec3, Vec3)> {
        let base = Arc::new(Model::read(SKELETON.as_bytes()).unwrap());
        let model = Arc::new(model);
        let load =
            |name: &str| if name == "base" { Some(base.clone()) } else { Some(model.clone()) };
        let preview = Preview { parts: vec![part], ..Preview::model("base") };
        let c = Composed::new(gpu, &preview, &load).unwrap();
        let of = |m: &mg_render::GpuModel| m.meshes.iter().map(|m| m.index_count).sum::<u32>();
        let i = c.instances(animation, 0.0, Mat4::IDENTITY).into_iter().find(|i| of(&i.model) > 0);
        i.map(|_| c.bounds_in(animation, 0.0))
    }

    fn chest(name: &str) -> Part {
        Part { attach: Some("torso_g".into()), ..Part::new(name) }
    }

    fn gpu() -> Option<Gpu> {
        mg_testkit::gpu::hold();
        let gpu = Gpu::headless();
        if gpu.is_none() {
            eprintln!("skipped: no GPU");
        }
        gpu
    }

    fn near(got: Option<(Vec3, Vec3)>, min: [f32; 3], max: [f32; 3]) {
        let (a, b) = got.expect("drawn");
        let (min, max) = (Vec3::from(min), Vec3::from(max));
        assert!(a.abs_diff_eq(min, 1e-4) && b.abs_diff_eq(max, 1e-4), "{a} {b}");
    }

    /// Bones in the body only: at rest where a plain mesh would hang
    /// (`torso_g`'s place and turn), whichever bones; in the walk the
    /// vertex of the moved bone moves with it and the rest do not. Names
    /// match case aside, and a part hung from no `*_g` node (a builder's
    /// capart.2da) is bound alike.
    #[test]
    fn a_text_part_s_skin_of_the_body_s_bones_follows_them() {
        let Some(gpu) = gpu() else { return };
        let rest = ([0.0, 0.0, 1.0], [0.0, 1.0, 2.0]);
        for rows in [
            ["torso_g 1", "torso_g 1", "torso_g 1"],
            ["pelvis_g 1", "TORSO_G 0.5 pelvis_g 0.5", "neck_g 1"],
            ["root 1", "root 1", "Neck_G 1"],
        ] {
            near(drawn(&gpu, chest(CHEST), text(CHEST, rows), None), rest.0, rest.1);
        }
        let bent = text(CHEST, ["pelvis_g 1", "torso_g 1", "neck_g 1"]);
        near(
            drawn(&gpu, chest(CHEST), bent.clone(), Some("walk")),
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 3.0],
        );
        let still = text(CHEST, ["pelvis_g 1", "torso_g 1", "torso_g 1"]);
        near(drawn(&gpu, chest(CHEST), still, Some("walk")), rest.0, rest.1);
        let elsewhere = Part { attach: Some("base".into()), ..Part::new(CHEST) };
        near(drawn(&gpu, elsewhere, bent, None), [0.0, 0.0, 0.0], [1.0, 0.0, 1.0]);
    }

    /// Its own node's, one bone of each, or bones in neither: not drawn.
    #[test]
    fn a_text_part_s_skin_of_other_bones_is_not_drawn() {
        let Some(gpu) = gpu() else { return };
        for rows in [
            ["part_b 1", "part_b 1", "part_b 1"],
            ["part_b 1", "torso_g 1", "torso_g 1"],
            ["part_b 0.5 torso_g 0.5", "torso_g 1", "torso_g 1"],
            ["nowhere 1", "nowhere 1", "nowhere 1"],
        ] {
            let got = drawn(&gpu, chest(CHEST), text(CHEST, rows), None);
            assert!(got.is_none(), "{rows:?}: {got:?}");
        }
    }

    /// A face with a vertex no bone of the body weighs is not drawn; one
    /// whose vertices each have one is.
    #[test]
    fn a_text_part_s_face_with_a_vertex_unweighed_is_not_drawn() {
        let Some(gpu) = gpu() else { return };
        let unweighed = text(CHEST, ["torso_g 1", "torso_g 1", "nowhere 1"]);
        assert!(drawn(&gpu, chest(CHEST), unweighed, None).is_none());
        let some = text(CHEST, ["torso_g 1 nowhere 0", "torso_g 1", "torso_g 1"]);
        assert!(drawn(&gpu, chest(CHEST), some, None).is_some());
    }

    /// Alone (no skeleton), a head, an item, and where the base has not the
    /// node it hangs from: as they were, not drawn.
    #[test]
    fn a_text_skin_of_the_body_s_bones_is_not_drawn_elsewhere() {
        let Some(gpu) = gpu() else { return };
        let rows = ["torso_g 1", "torso_g 1", "torso_g 1"];
        let alone = mg_render::GpuModel::new(&gpu, Arc::new(text(CHEST, rows)));
        assert!(alone.meshes.iter().all(|m| m.index_count == 0), "alone");
        let head = "pmh0_head001";
        assert!(drawn(&gpu, chest(head), text(head, rows), None).is_none(), "a head");
        for node in ["torso_g", "pelvis_g"] {
            let item = Part { item: true, attach: Some(node.into()), ..Part::new(CHEST) };
            assert!(drawn(&gpu, item, text(CHEST, rows), None).is_none(), "an item at {node}");
        }
        let lost = Part { attach: Some("tail".into()), ..Part::new(CHEST) };
        assert!(drawn(&gpu, lost, text(CHEST, rows), None).is_none(), "no such node");
    }

    /// Compiled by itself, its bones the body's: no bone is kept, and it
    /// is not drawn (the client's: the findings' first row). One without
    /// such a skin is the same model, not a copy.
    #[test]
    fn a_compiled_part_s_skin_is_as_it_was() {
        let Some(gpu) = gpu() else { return };
        let rows = ["torso_g 1", "torso_g 1", "torso_g 1"];
        assert!(drawn(&gpu, chest(CHEST), compiled(CHEST, rows), None).is_none());
        let skeleton = Model::read(SKELETON.as_bytes()).unwrap();
        for model in [compiled(CHEST, rows), text(CHEST, ["part_b 1", "part_b 1", "part_b 1"])] {
            let model = Arc::new(model);
            assert!(Arc::ptr_eq(&bound(model.clone(), &chest(CHEST), &skeleton), &model));
        }
    }
}
