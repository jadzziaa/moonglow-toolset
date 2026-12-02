//! Area Properties › Grass: the grass an area grows, by surface material
//! (surfacemat.2da row), as the game's `SetAreaGrassOverride` and
//! `SetAreaDefaultGrassDisabled` set it: the tileset's grass on grass
//! faces, or not, and grass of the area's own on any material. Stored
//! where the game reads it when the module loads, the GIT's
//! `AreaProperties` ([`mg_area::grass`]). Every change is an undoable
//! command; what a drag or a color picker is trying out is grown in the
//! area's view as it goes ([`tried`]), and set when it lets go.

use egui::Ui;
use mg_area::grass::{self, AreaGrass, GrassLook, GrassOverride};
use mg_core::{ResRef, ResType};
use mg_edit::{Command, Edit};
use mg_gff::Struct;
use mg_resman::ResKey;
use mg_rules::Choice;
use mg_uikit::Controls as _;
use mg_uikit::scrolling::NestedScroll as _;

use crate::{Action, Moonglow};

/// Where what the page is trying out is kept for the area's view: the
/// frame it was tried at and what grows then.
type Tried = (u64, Vec<(u32, GrassLook)>);

fn tried_id(area: ResRef) -> egui::Id {
    egui::Id::unique(("mg-grass-tried", area))
}

/// What the Grass page of `area`'s properties is trying out (a drag, a
/// color picker open), to be grown in its view instead of what the area
/// grows: what grows on each material then. `None` unless it was tried
/// this frame or the one before.
pub(crate) fn tried(ctx: &egui::Context, area: ResRef) -> Option<Vec<(u32, GrassLook)>> {
    let (at, growing) = ctx.data(|d| d.get_temp::<Tried>(tried_id(area)))?;
    (ctx.cumulative_pass_nr() <= at + 1).then_some(growing)
}

/// The surface materials, by row: surfacemat.2da's labels.
fn materials(app: &Moonglow) -> std::sync::Arc<Vec<Choice>> {
    crate::widgets::table_choices(app.game.as_deref(), "surfacemat", None, Some("Label"))
}

fn material_name(materials: &[Choice], row: u32) -> String {
    match materials.iter().find(|c| c.row == row as usize) {
        Some(c) => format!("{} ({row})", c.text),
        None => format!("Material {row}"),
    }
}

/// The tileset's grass (`[GRASS]`), read once for each tileset, until
/// the game data is read again (kept with what the palette made of it:
/// `PaletteView::forget_game_data`); `None` when the tileset grows none,
/// or cannot be read.
fn tileset_grass(app: &Moonglow, tileset: ResRef) -> Option<GrassLook> {
    if let Some(known) = app.palette.tileset_grass.borrow().get(&tileset) {
        return known.clone();
    }
    app.game.as_ref()?;
    let look = app.tileset(tileset).and_then(|t| GrassLook::of_tileset(&t));
    app.palette.tileset_grass.borrow_mut().insert(tileset, look.clone());
    look
}

/// How much of the area's tiles' walkmesh is of each surface material
/// (square meters, by surfacemat.2da row: [`grass::materials_of`]), read
/// once for each revision of the module.
fn materials_present(
    app: &mut Moonglow,
    ctx: &egui::Context,
    area: ResRef,
    tileset: ResRef,
) -> std::sync::Arc<std::collections::BTreeMap<u32, f32>> {
    type Known = (Option<u64>, std::sync::Arc<std::collections::BTreeMap<u32, f32>>);
    let id = egui::Id::unique(("mg-grass-materials", area));
    let revision = app.ws.as_ref().map(|w| w.revision());
    if let Some((at, known)) = ctx.data(|d| d.get_temp::<Known>(id))
        && at == revision
    {
        return known;
    }
    let are = app.ws.as_mut().and_then(|ws| ws.doc(&ResKey::new(area, ResType::ARE)).ok());
    let are = are.map(|d| d.root.clone());
    let present = (app.game.as_deref())
        .zip(are)
        .and_then(|(game, are)| {
            let set = mg_area::tileset(game, tileset).ok()?;
            Some(grass::materials_of(game, &set, &are))
        })
        .unwrap_or_default();
    let present = std::sync::Arc::new(present);
    ctx.data_mut(|d| d.insert_temp::<Known>(id, (revision, present.clone())));
    present
}

/// A grass texture's picture (four tufts, two by two), small, beside its
/// name, on a light ground (the tufts are dark, and see-through between);
/// an empty frame where it is found nowhere.
fn texture_picture(app: &mut Moonglow, ui: &mut Ui, texture: &str) {
    let size = egui::vec2(32.0, 32.0);
    let picture = app.loader().and_then(|mut l| l.thumbnail(ui.ctx(), texture, 64));
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
    let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
    match picture {
        Some(p) => {
            ui.painter().rect_filled(rect, 2.0, egui::Color32::from_gray(205));
            egui::Image::new(&p.texture).alt_text(texture).paint_at(ui, rect);
            response.on_hover_text(format!("{texture}: four tufts, two by two"));
        }
        None => {
            ui.painter().rect_stroke(rect, 2.0, stroke, egui::StrokeKind::Inside);
            response.on_hover_text(format!("{texture}: found nowhere"));
        }
    }
}

/// The GITs' `AreaProperties` alone (what the edits look at: not the
/// objects, copied every frame), by GIT, of those that have it.
pub(crate) fn properties(app: &mut Moonglow, areas: &[ResRef]) -> Vec<(ResKey, Struct)> {
    let Some(ws) = app.ws.as_mut() else { return Vec::new() };
    areas
        .iter()
        .filter_map(|a| {
            let key = ResKey::new(*a, ResType::GIT);
            let root = &ws.doc(&key).ok()?.root;
            let field =
                root.fields.iter().find(|f| f.label.as_bytes() == grass::PROPERTIES.as_bytes());
            Some((key, Struct { id: root.id, fields: vec![field?.clone()] }))
        })
        .collect()
}

/// Applies the edits `edit` makes of each GIT (its key and its
/// properties), as one command.
fn apply(
    app: &mut Moonglow,
    gits: &[(ResKey, Struct)],
    what: &str,
    edit: impl Fn(ResKey, &Struct) -> Vec<Edit>,
) {
    let edits: Vec<Edit> = gits.iter().flat_map(|(k, root)| edit(*k, root)).collect();
    if !edits.is_empty() {
        app.actions.push(Action::Apply(Command::new(what, edits)));
    }
}

/// The page: of `area`, and of `others` with it (each change is made to
/// each of them; an override, to the one each has for its material).
pub(crate) fn page(
    app: &mut Moonglow,
    ui: &mut Ui,
    area: ResRef,
    others: &[ResRef],
    kept: Option<&[(ResKey, Struct)]>,
) {
    let read;
    let gits = match kept {
        Some(gits) => gits,
        None => {
            let areas: Vec<ResRef> = std::iter::once(area).chain(others.iter().copied()).collect();
            read = properties(app, &areas);
            &read[..]
        }
    };
    let Some((_, first)) = gits.first() else {
        ui.label("This area has no grass settings (its GIT lacks AreaProperties).");
        return;
    };
    let current = AreaGrass::read(first);
    let tileset = app
        .ws
        .as_mut()
        .and_then(|ws| ws.doc(&ResKey::new(area, ResType::ARE)).ok())
        .and_then(|are| are.root.resref("Tileset"))
        .unwrap_or(ResRef::EMPTY);
    let own = tileset_grass(app, tileset);
    let materials = materials(app);
    let present = materials_present(app, ui.ctx(), area, tileset);
    // What is being tried out, in place of the stored values.
    let mut trying = current.clone();
    let mut tried = false;

    ui.label(
        "Grass grows on the tiles' walkmesh faces, by their surface material. The tileset's \
         grows on Grass faces; the area can turn it off, and grow grass of its own on any \
         material (on Grass in place of the tileset's).",
    );
    ui.add_space(6.0);
    crate::widgets::section_heading(ui, "The Tileset's Grass");
    match &own {
        Some(look) => {
            let mut grows = !current.default_disabled;
            if ui
                .check_box(&mut grows, "Grow the tileset's grass on Grass faces")
                .on_hover_text("Off: SetAreaDefaultGrassDisabled(TRUE) from the start")
                .changed()
            {
                let what = if grows { "Grow the tileset's grass" } else { "No tileset grass" };
                apply(app, gits, what, |k, root| grass::set_disabled(k, root, !grows));
            }
            ui.horizontal(|ui| {
                texture_picture(app, ui, &look.texture);
                ui.weak(format!(
                    "{tileset}: texture {}, density {}, height {} m",
                    look.texture, look.density, look.height
                ));
            });
            if current.for_material(grass::GRASS_MATERIAL).is_some() {
                ui.weak("The area's own grass on Grass grows in its place.");
            }
        }
        None => {
            ui.weak(format!("The tileset ({tileset}) grows no grass of its own."));
        }
    }
    ui.add_space(8.0);
    crate::widgets::section_heading(ui, "The Area's Own Grass");
    let mut shown: Vec<&GrassOverride> = current.overrides.iter().collect();
    shown.sort_by_key(|o| o.material);
    shown.dedup_by_key(|o| o.material);
    if shown.is_empty() {
        ui.weak("None: add grass to a surface material below.");
    }
    let taken: Vec<u32> = shown.iter().map(|o| o.material).collect();
    for o in shown {
        let o = current.for_material(o.material).unwrap_or(o);
        let id = ui.scope_id().with(("grass", o.material));
        egui::Frame::group(ui.style()).show(ui, |ui| {
            let mut changed = o.clone();
            let mut set = false;
            egui::Grid::new(id).num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                crate::widgets::field_label(ui, "Surface Material");
                ui.horizontal(|ui| {
                    // (A list of the table's rows, as everywhere: the
                    // arrow keys step through it. Those other surfaces
                    // have are left out.)
                    let free: Vec<Choice> = (materials.iter())
                        .filter(|c| c.row as u32 == o.material || !taken.contains(&(c.row as u32)))
                        .map(|c| Choice {
                            row: c.row,
                            text: material_name(&materials, c.row as u32),
                        })
                        .collect();
                    let list = crate::widgets::row_choice(
                        id.with("material"),
                        &free,
                        i64::from(o.material),
                    )
                    .shown(material_name(&materials, o.material));
                    let to =
                        list.show(ui).and_then(|v| u32::try_from(v).ok()).unwrap_or(o.material);
                    if to != o.material {
                        let (from, what) = (o.material, "Grass's surface material");
                        apply(app, gits, what, |k, root| grass::move_override(k, root, from, to));
                    }
                    if ui
                        .button("Remove")
                        .on_hover_text("This material grows no grass of the area's")
                        .clicked()
                    {
                        let m = o.material;
                        apply(app, gits, "Remove grass", |k, root| {
                            grass::remove_override(k, root, m)
                        });
                    }
                });
                ui.end_row();
                crate::widgets::field_label(ui, "Texture");
                let texture = ResRef::from_str(&o.look.texture).unwrap_or(ResRef::EMPTY);
                let picked = ui
                    .horizontal(|ui| {
                        texture_picture(app, ui, &o.look.texture);
                        crate::widgets::resref_field(
                            app,
                            ui,
                            id.with("texture"),
                            texture,
                            "Grass texture (four tufts, two by two)",
                            &[ResType::TGA, ResType::DDS],
                        )
                    })
                    .inner;
                if let Some(t) = picked.filter(|t| !t.is_empty()) {
                    changed.look.texture = t.to_string();
                    set = true;
                }
                ui.end_row();
                crate::widgets::field_label(ui, "Density");
                let (v, shown, _) = crate::widgets::drag_number_shown(ui, o.look.density, |d| {
                    d.range(0.0..=50.0).speed(0.05).max_decimals(2)
                });
                changed.look.density = v.unwrap_or(shown);
                set |= v.is_some();
                tried |= v.is_none() && shown != o.look.density;
                ui.end_row();
                crate::widgets::field_label(ui, "Height");
                let (v, shown, _) = crate::widgets::drag_number_shown(ui, o.look.height, |d| {
                    d.range(0.0..=10.0).speed(0.01).max_decimals(2).suffix(" m")
                });
                changed.look.height = v.unwrap_or(shown);
                set |= v.is_some();
                tried |= v.is_none() && shown != o.look.height;
                ui.end_row();
                for (text, which) in [("Ambient Color", 0), ("Diffuse Color", 1)] {
                    crate::widgets::field_label(ui, text);
                    let rgb = if which == 0 { o.look.ambient } else { o.look.diffuse };
                    let (now, open, done) = color(ui, id.with(text), rgb);
                    let slot = if which == 0 {
                        &mut changed.look.ambient
                    } else {
                        &mut changed.look.diffuse
                    };
                    *slot = now;
                    set |= done;
                    tried |= open && now != rgb;
                    ui.end_row();
                }
            });
            if !present.contains_key(&o.material) {
                ui.weak("No face of this area's tiles is of this material: nothing grows here.");
            }
            if set && changed != *o {
                apply(app, gits, "Grass", |k, root| grass::set_override(k, root, &changed));
            } else if changed != *o
                && let Some(slot) =
                    trying.overrides.iter_mut().rev().find(|t| t.material == o.material)
            {
                *slot = changed;
            }
        });
    }
    ui.horizontal(|ui| {
        let mut pick: Option<u32> = None;
        mg_uikit::menu_button(ui, "Add Grass to…", |ui| {
            let free: Vec<&Choice> =
                materials.iter().filter(|c| !taken.contains(&(c.row as u32))).collect();
            // The materials the area's tiles have first, the most of the
            // ground first; the others after.
            let mut on: Vec<(&Choice, f32)> =
                free.iter().filter_map(|c| Some((*c, *present.get(&(c.row as u32))?))).collect();
            on.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.row.cmp(&b.0.row)));
            let off: Vec<&Choice> =
                free.iter().copied().filter(|c| !present.contains_key(&(c.row as u32))).collect();
            mg_uikit::menu_rows(ui);
            egui::ScrollArea::vertical().max_height(360.0).show_nested(ui, |ui| {
                mg_uikit::menu_heading(ui, "On this area's tiles");
                if on.is_empty() {
                    mg_uikit::menu_note(ui, "(none left)");
                }
                for (c, square_meters) in &on {
                    let row = c.row as u32;
                    let b = ui.button(material_name(&materials, row)).on_hover_text(format!(
                        "{square_meters:.0} m\u{b2} of the area's walkmesh faces are of this \
                         material"
                    ));
                    if b.clicked() {
                        pick = Some(row);
                    }
                }
                mg_uikit::menu_separator(ui);
                mg_uikit::menu_heading(
                    ui,
                    "Not on this area's tiles (nothing grows until a tile has it)",
                );
                for c in off {
                    let row = c.row as u32;
                    let text = egui::RichText::new(material_name(&materials, row)).weak();
                    if ui.button(text).clicked() {
                        pick = Some(row);
                    }
                }
            });
        })
        .response
        .on_hover_text("The area's own grass on a surface material, starting from the tileset's");
        if let Some(m) = pick {
            let set = app.tileset(tileset);
            let o = GrassOverride::new(m, set.as_deref());
            apply(app, gits, "Add grass", |k, root| grass::set_override(k, root, &o));
        }
    });
    ui.add_space(8.0);
    ui.weak(
        "Kept in the area's GIT (AreaProperties: GrassDefDisabled, GrassOverrides), where the \
         game reads it when the module loads; scripts change it while the game runs with \
         SetAreaGrassOverride, RemoveAreaGrassOverride and SetAreaDefaultGrassDisabled.",
    );
    if tried {
        let growing = trying.growing_over(own);
        let now = ui.ctx().cumulative_pass_nr();
        ui.ctx().data_mut(|d| d.insert_temp::<Tried>(tried_id(area), (now, growing)));
    }
}

/// A color (red, green and blue, 0 to 1) with a color picker: the color
/// shown (picked so far, while the picker is open), whether the picker is
/// open, and whether it closed on another color (to be set).
fn color(ui: &mut Ui, id: egui::Id, rgb: [f32; 3]) -> ([f32; 3], bool, bool) {
    let pending_id = id.with("pending");
    let pending: Option<[f32; 3]> = ui.data(|d| d.get_temp(pending_id));
    let shown = pending.unwrap_or(rgb);
    let mut bytes = shown.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8);
    let (changed, open) = ui
        .push_id(id, |ui| {
            let popup = ui.auto_id_with("popup");
            let changed = crate::color_button::edit_srgb(ui, &mut bytes).changed();
            (changed, egui::Popup::is_id_open(ui.ctx(), popup))
        })
        .inner;
    let picked = if changed { bytes.map(|b| f32::from(b) / 255.0) } else { shown };
    if changed {
        ui.data_mut(|d| d.insert_temp(pending_id, picked));
    }
    if !open && ui.data(|d| d.get_temp::<[f32; 3]>(pending_id)).is_some() {
        ui.data_mut(|d| d.remove::<[f32; 3]>(pending_id));
        return (picked, false, picked != rgb);
    }
    (picked, open, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The review's A15: the tileset's grass shown by Area Properties ›
    /// Grass was kept for the life of the process, by the tileset's name:
    /// with a tileset's `[GRASS]` changed and the resources read again,
    /// the page still said the old texture, density and height, and what
    /// a drag tried out in the view grew the old grass. It is kept with
    /// what the palette made of the game data, and forgotten with it.
    #[test]
    fn a_tileset_s_grass_is_forgotten_with_the_game_data() {
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        let set = ResRef::from_str("tst01").unwrap();
        let look = GrassLook {
            texture: "grass_old".into(),
            density: 8.0,
            height: 0.5,
            ambient: [1.0; 3],
            diffuse: [1.0; 3],
        };
        app.palette.tileset_grass.borrow_mut().insert(set, Some(look.clone()));
        assert_eq!(tileset_grass(&app, set), Some(look), "kept while the game data is");
        app.palette.forget_game_data();
        // (Read again: with no game here, there is none to read.)
        assert_eq!(tileset_grass(&app, set), None);
        assert!(app.palette.tileset_grass.borrow().is_empty());
    }
}
