//! Scale, as Adjust Location's: a placed creature's, and a placeable's and
//! an item's, placed or a blueprint (`CreateObject` reads those two's
//! blueprints, the findings' "Which blueprints' visual transforms are
//! read").

use egui::Ui;
use mg_core::ResType;
use mg_edit::Edit;
use mg_gff::Struct;
use mg_resman::ResKey;

use super::Form;

/// Whether a placeable is static: the game draws it without a visual
/// transform, so Scale sets none on it. (No other object has the field.)
fn is_static(s: &Struct) -> bool {
    s.integer("Static").unwrap_or(0) != 0
}

/// Whether the object edited has the field: a placed creature, a placeable
/// or an item, placed or a blueprint. An item carried has none: what the
/// game does with its scale while it is held is not known.
pub(super) fn offered(f: &Form<'_>) -> bool {
    match f.restype() {
        ResType::UTC => f.is_instance(),
        ResType::UTP => true,
        ResType::UTI => super::held_item_at(&f.path).is_none(),
        _ => false,
    }
}

/// The field with its label, where the object has it ([`offered`]) and
/// the project shows it (`row:Scale`): whether it was drawn (the grid's
/// row to be ended).
pub(super) fn row(f: &mut Form<'_>, ui: &mut Ui) -> bool {
    // (A creature's blueprint has the row's key, which only a placed
    // creature draws.)
    f.known(ROW);
    if !offered(f) {
        return false;
    }
    let Some(shown) = f.field("Scale", ROW) else { return false };
    let all_static = f.list_targets().iter().all(|t| is_static(&t.at));
    shown.label(ui);
    ui.add_enabled_ui(!all_static, |ui| field(f, ui, &shown.name));
    true
}

/// The row's key in `[fields]`: it sets ScaleX, ScaleY, and ScaleZ (or
/// the older VisualTransform's), so it is a row of several fields.
const ROW: &str = "row:Scale";

/// The slider (the area's view shows a placed object's scale as it is
/// dragged) and the number, set on each of the objects edited together, the
/// rest of its own transform left. A static placeable takes none.
fn field(f: &mut Form<'_>, ui: &mut Ui, what: &str) {
    let targets = f.list_targets();
    let current = mg_area::edit::scale_of(&f.root);
    f.mark_if(ui, "Scale", targets.iter().any(|t| mg_area::edit::scale_of(&t.at) != current));
    let range = 0.01..=100.0f32;
    let mut asked = None;
    ui.horizontal(|ui| {
        let mut v = current;
        let number = 72.0 + ui.spacing().item_spacing.x;
        let rail = ui.spacing().slider_width.min(ui.available_width() - number).max(32.0);
        ui.spacing_mut().slider_width = rail;
        // (Short to tall, logarithmic: 1 in its middle. Another value the
        // number has shows at its end, and stays.)
        let slider = egui::Slider::new(&mut v, 0.25..=4.0)
            .logarithmic(true)
            .show_value(false)
            .clamping(egui::SliderClamping::Edits);
        let r = mg_uikit::slider(ui, slider);
        v = (v * 100.0).round() / 100.0;
        if r.dragged() {
            f.app.scaling = Some(crate::area_tools::Scaling {
                git: f.key,
                paths: f.targets().filter(|(k, _)| *k == f.key).map(|(_, p)| p.clone()).collect(),
                scale: v,
                frame: ui.ctx().cumulative_frame_nr(),
            });
            ui.ctx().request_repaint();
        }
        // (Its held value beside it: the number is the one to be set.)
        let shown = if r.dragged() { v } else { current };
        if r.drag_stopped() || (r.changed() && !r.dragged()) {
            asked = Some(v);
        }
        let spun =
            crate::widgets::spin_with(ui, shown, range, 0.1, |d| d.speed(0.01).max_decimals(2));
        asked = asked.or(spun);
    });
    // (In hundredths, as it shows: ten steps down from 2 came to 0.9999998,
    // not 1.)
    let Some(x) = asked.map(|x| (x * 100.0).round() / 100.0) else { return };
    let mut out = mg_edit::lists::Outcome::default();
    // (Set to 1 over a blueprint that isn't: an entry at rest stays.)
    let (restype, placed) = (f.restype(), f.is_instance());
    let field = mg_rules::ObjectKind::resref_field_of(restype);
    for t in targets.iter() {
        if is_static(&t.at) {
            out.left.push(format!("{}: static", t.name));
            continue;
        }
        let blueprint = (t.at.resref(field).filter(|r| placed && x == 1.0 && !r.is_empty()))
            .and_then(|r| {
                let key = ResKey::new(r, restype);
                crate::area_view::placing(f.app, |_, read| read(key)).flatten()
            });
        let fields = mg_area::edit::scale_fields_over(&t.at, x, blueprint.as_ref());
        out.changed += usize::from(!fields.is_empty());
        out.edits.extend(fields.into_iter().map(|(label, value)| Edit::SetField {
            key: t.key,
            path: t.path.clone(),
            label: label.into(),
            value,
        }));
    }
    f.apply_each(what, out, "Set on");
}

/// What the page says of the scale: a creature's blueprint has none, a
/// static placeable takes none, and a file may have axes the game doesn't
/// scale by.
pub(super) fn note(f: &mut Form<'_>, ui: &mut Ui) {
    let weak = |ui: &mut Ui, text: String| {
        ui.add(egui::Label::new(egui::RichText::new(text).weak()).wrap());
    };
    // (Hidden by the project: nothing said of it.)
    if f.field_rule(ROW).is_some_and(|r| r.hidden) {
        return;
    }
    if f.restype() == ResType::UTC && !f.is_instance() {
        weak(
            ui,
            "A creature's blueprint has no Scale: one created from it ignores it. A spawn \
             script can set it (SetObjectVisualTransform)."
                .into(),
        );
        return;
    }
    if !offered(f) {
        return;
    }
    let targets = f.list_targets();
    let fixed = targets.iter().filter(|t| is_static(&t.at));
    let shaped = |t: &&mg_edit::lists::Target| {
        mg_area::VisualTransform::read(&t.at).is_some_and(|v| !v.is_identity())
    };
    let (count, kept) = (fixed.clone().count(), fixed.filter(shaped).count());
    if let Some(said) =
        crate::area_tools::static_said(targets.len(), count, kept, "Uncheck Static to set one.")
    {
        weak(ui, said);
    }
    let Some(v) = mg_area::VisualTransform::read(&f.root) else { return };
    if (v.scale.y != v.scale.x || v.scale.z != v.scale.x) && !is_static(&f.root) {
        weak(
            ui,
            "Its file's ScaleY or ScaleZ differs from its ScaleX, which the game scales by. \
             They are kept until Scale is changed, which writes the three alike."
                .into(),
        );
    }
}
