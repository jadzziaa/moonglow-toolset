//! A head can look textured in the preview and silver in the game. See
//! `part_textures_look` in the client tests, rows O and _.

use mg_rules::models::{PartName, part_name};

use super::{Check, Doctor, Facts, ResKey, ResMan, ResRef, ResType, Severity};
use crate::verify_cache::HeadMesh;

/// Only names the body part lookup can produce, including EE's wide numbers.
fn head(name: &str) -> Option<PartName<'_>> {
    let part = part_name(name)?;
    let (kind, digits) = part.part.split_at_checked(4)?;
    if !kind.eq_ignore_ascii_case("head") {
        return None;
    }
    let n = digits.parse::<u16>().ok()?;
    (n > 0 && digits == format!("{n:03}")).then_some(part)
}

/// Like `mg_preview`'s read_plt_fallbacks, a head can take its own PLT
/// from phenotype zero of the same race and gender, never another's.
fn needs_plt(rm: &ResMan, model: ResRef) -> bool {
    let Some(part) = model.as_str().and_then(head) else { return false };
    if rm.contains(&ResKey::new(model, ResType::PLT)) {
        return false;
    }
    if part.phenotype != "0" {
        let base = format!("p{}{}0_{}", part.gender, part.race, part.part);
        if ResKey::parse(&base, ResType::PLT).is_some_and(|key| rm.contains(&key)) {
            return false;
        }
    }
    true
}

fn meshes(d: &mut Doctor, key: ResKey, layer: usize) -> Option<Box<[HeadMesh]>> {
    if let Some(known) = d.known(layer, &key).and_then(|f| f.head.clone()) {
        return Some(known);
    }
    let data = d.rm.get_in(layer, &key).ok()?;
    let model = mg_mdl::Model::read(&data).ok()?;
    let found: Box<[_]> = model
        .nodes
        .iter()
        .filter_map(|node| {
            let mesh = node.mesh().filter(|m| m.render && !m.faces.is_empty())?;
            let bitmap = mesh.textures[0].as_deref()?;
            head(bitmap)?;
            Some((node.name.clone(), bitmap.to_string(), mesh.material.clone()))
        })
        .collect();
    // The later check of a creature's parts can reuse the successful read.
    if let Ok(mut read) = d.models_read.lock() {
        read.insert(key, None);
    }
    d.learn(layer, key, Facts { head: Some(found.clone()), read: Some(None), ..Facts::default() });
    Some(found)
}

/// A material that supplies the color image keeps it. Of a PLT and a
/// plain image of one name the PLT wins only over a grayscale image.
fn uses_plt(rm: &ResMan, bitmap: &str, material: Option<&str>) -> bool {
    let Some(name) = ResRef::cut(bitmap) else { return false };
    if !rm.contains(&ResKey::new(name, ResType::PLT)) {
        return false;
    }
    let has_color = |r| {
        rm.get(&ResKey::new(r, ResType::MTR))
            .is_ok_and(|data| mg_image::mtr::Mtr::parse(&data).textures[0].is_some())
    };
    if has_color(name) || material.and_then(ResRef::cut).is_some_and(has_color) {
        return false;
    }
    let Some((ty, layer)) = mg_rules::drawn_texture_layer(rm, name) else { return true };
    let Ok(start) = rm.get_start_in(layer, &ResKey::new(name, ty), 128) else { return false };
    match ty {
        ResType::TGA => mg_image::tga::is_gray(&start),
        ResType::DDS => mg_image::dds::is_gray(&start),
        _ => false,
    }
}

/// Once per winning custom model, even if several meshes or creatures
/// use it, or it hasn't been assigned to a creature yet.
pub(super) fn check(d: &mut Doctor, source: &str, key: ResKey, layer: usize) {
    if !needs_plt(d.rm, key.resref) {
        return;
    }
    let Some(meshes) = meshes(d, key, layer) else { return };
    for (node, bitmap, material) in &meshes {
        if uses_plt(d.rm, bitmap, material.as_deref()) {
            d.push(
                Severity::Warning,
                Check::HeadPlt,
                source,
                key,
                format!("mesh {node}"),
                format!(
                    "This mesh names {bitmap}.plt. The head has no matching PLT and can look \
                     silver in the game. If the texture fits the whole head, add a copy as {}.plt.",
                    key.resref
                ),
            );
            break;
        }
    }
}
