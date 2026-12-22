//! Scale, as Adjust Location's: a placed creature's, and a placeable's and
//! an item's, placed or a blueprint (`CreateObject` reads those two's
//! blueprints, the findings' "Which blueprints' visual transforms are
//! read").

use std::sync::Arc;

use egui::Ui;
use glam::Vec3;
use mg_core::ResType;
use mg_edit::{Edit, GffPath};
use mg_gff::{Struct, Value};
use mg_resman::ResKey;
use mg_uikit::{Icon, IconButton};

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
    let scales = selection(f, ui.ctx());
    let mut label = shown.label(ui);
    // (The project's own tip, where it has one, is already on the name.)
    if shown.tip.is_none() {
        label = label.on_hover_text(DRAWN);
    }
    ui.add_enabled_ui(scales.fixed < scales.count, |ui| {
        field(f, ui, &shown.name, label.id, scales)
    });
    true
}

/// The row's key in `[fields]`: it sets ScaleX, ScaleY, and ScaleZ (or
/// the older VisualTransform's), so it is a row of several fields.
const ROW: &str = "row:Scale";

/// The axes' names, as their fields in the file and in the row.
const AXES: [&str; 3] = ["ScaleX", "ScaleY", "ScaleZ"];

/// The room the slider, the lock, and the three numbers take on one line.
const ONE_LINE: f32 = 540.0;

/// What the row's names say on hover.
const DRAWN: &str = "The game uses ScaleX for all three axes";

/// The row and its note need only the transforms, not copies of every
/// selected object's fields and inventory. Read the others once per edit.
#[derive(Clone, Copy)]
struct Scales {
    first: Vec3,
    count: usize,
    fixed: usize,
    shaped: usize,
    locked: bool,
    mixed: [bool; 3],
}

impl Scales {
    fn new(first: Vec3) -> Self {
        Self { first, count: 0, fixed: 0, shaped: 0, locked: true, mixed: [false; 3] }
    }

    fn add(&mut self, fixed: bool, transform: Option<mg_area::VisualTransform>) {
        self.count += 1;
        self.fixed += usize::from(fixed);
        self.shaped += usize::from(fixed && transform.is_some_and(|v| !v.is_identity()));
        let scale = transform.map_or(Vec3::ONE, |v| v.scale);
        self.locked &= scale.x == scale.y && scale.y == scale.z;
        for axis in 0..3 {
            self.mixed[axis] |= scale[axis] != self.first[axis];
        }
    }
}

fn selection(f: &mut Form<'_>, ctx: &egui::Context) -> Scales {
    let first = mg_area::VisualTransform::read(&f.root);
    let fixed = is_static(&f.root);
    let mut scales = Scales::new(first.map_or(Vec3::ONE, |v| v.scale));
    scales.add(fixed, first);
    if f.also.is_empty() {
        return scales;
    }
    let id = f.id("scale-selection");
    let Some(ws) = f.app.ws.as_mut() else { return scales };
    super::kept_for(ctx, id, &f.also, &(ws.identity(), ws.revision(), first, fixed), || {
        for (key, path) in f.also.iter() {
            if let Some(at) = ws.doc(key).ok().and_then(|g| path.get(&g.root)) {
                scales.add(is_static(at), mg_area::VisualTransform::read(at));
            }
        }
        scales
    })
}

/// What an object's scales `now` become with `axis` set to `value`:
/// all three with the lock on.
fn with_axis(mut now: Vec3, axis: usize, value: f32, locked: bool) -> Vec3 {
    if locked {
        return Vec3::splat(value);
    }
    now[axis] = value;
    now
}

/// What setting `axis` to `value` writes on the object `s`, its
/// blueprint (a placed object's) `blueprint`: `None` for a static
/// placeable, which takes no transform.
fn set_on(
    s: &Struct,
    axis: usize,
    value: f32,
    locked: bool,
    blueprint: impl FnOnce() -> Option<Struct>,
) -> Option<Vec<(&'static str, Option<Value>)>> {
    if is_static(s) {
        return None;
    }
    let to = with_axis(mg_area::edit::scale_axes_of(s), axis, value, locked);
    // (Set to 1 over a blueprint that isn't: an entry at rest stays.)
    let blueprint = if to == Vec3::ONE { blueprint() } else { None };
    Some(mg_area::edit::scale_axes_fields_over(s, to, blueprint.as_ref()))
}

/// The row's lock, a view's own state (nothing of it is in the file), as
/// it was last drawn: the frame, and the other objects edited then.
#[derive(Clone)]
struct Lock {
    frame: u64,
    also: Arc<Vec<(ResKey, GffPath)>>,
    on: bool,
}

/// The slider of `ScaleX` (the area's view shows a placed object's scale as
/// it is dragged) with the lock, and the three numbers, set on each of the
/// objects edited together, the rest of its own transform left. A static
/// placeable takes none.
fn field(f: &mut Form<'_>, ui: &mut Ui, what: &str, name: egui::Id, scales: Scales) {
    let current = scales.first;
    // (Kept while the row stays drawn for the same objects: opened again,
    // it takes what their scales say.)
    let id = f.id("scale-lock");
    let frame = ui.ctx().cumulative_frame_nr();
    let mut locked = ui
        .data(|d| d.get_temp::<Lock>(id))
        .filter(|l| l.frame + 1 >= frame && l.also == f.also)
        .map_or(scales.locked, |l| l.on);
    let range = 0.01..=100.0f32;
    // (The axis set, and its value.)
    let mut asked = None;
    let mut held = None;
    // (One line where there is room, which keeps an item's page as short as
    // it was; else the numbers under the slider, one under another. By what
    // is in sight: a grid's cell is as wide as it was last drawn.)
    let wide = ui.clip_rect().right() - ui.cursor().left() >= ONE_LINE;
    let body = |ui: &mut Ui| {
        ui.horizontal(|ui| {
            let mut v = current.x;
            let button = ui.spacing().interact_size.y + ui.spacing().item_spacing.x;
            let rail = ui.spacing().slider_width.min(ui.available_width() - button).max(32.0);
            ui.spacing_mut().slider_width = rail;
            // (Short to tall, logarithmic: 1 in its middle. Another value the
            // number has shows at its end, and stays.)
            let slider = egui::Slider::new(&mut v, 0.25..=4.0)
                .logarithmic(true)
                .show_value(false)
                .clamping(egui::SliderClamping::Edits);
            // (Named by the row, which is not on its line for the kit to see.)
            let r = mg_uikit::slider(ui, slider).labelled_by(name);
            v = (v * 100.0).round() / 100.0;
            if r.dragged() {
                f.app.scaling = Some(crate::area_tools::Scaling {
                    git: f.key,
                    paths: f
                        .targets()
                        .filter(|(k, _)| *k == f.key)
                        .map(|(_, p)| p.clone())
                        .collect(),
                    scale: v,
                    frame: ui.ctx().cumulative_frame_nr(),
                });
                ui.ctx().request_repaint();
            }
            if r.drag_stopped() || (r.changed() && !r.dragged()) {
                asked = Some((0, v));
            }
            let icon = if locked { Icon::Lock } else { Icon::Unlock };
            let lock = IconButton::new(icon, "Lock Scale").icon_only(true).selectable(locked);
            if ui.add(lock).on_hover_text("Lock Scale: set the three scales together").clicked() {
                locked = !locked;
            }
            // (Its held value in ScaleX's number: the one to be set.)
            held = r.dragged().then_some(v);
        });
        // (Room for the "≠" between a name and its number.)
        let between = if f.several() { 19.0 } else { ui.spacing().item_spacing.x };
        let mut number = |f: &mut Form<'_>, ui: &mut Ui, axis: usize| {
            let name = AXES[axis];
            crate::widgets::field_label(ui, name).on_hover_text(DRAWN);
            f.mark_if(ui, name, scales.mixed[axis]);
            let drawn = held.filter(|_| axis == 0 || locked);
            let shown = drawn.unwrap_or(current[axis]);
            let spun = crate::widgets::spin_with(ui, shown, range.clone(), 0.1, |d| {
                d.speed(0.01).max_decimals(2)
            });
            asked = asked.or(spun.map(|x| (axis, x)));
        };
        if wide {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = between;
                for axis in 0..AXES.len() {
                    number(f, ui, axis);
                    ui.add_space(4.0);
                }
            });
        } else {
            let gaps = [between, ui.spacing().item_spacing.y];
            egui::Grid::new(id.with("axes")).num_columns(2).spacing(gaps).show(ui, |ui| {
                for axis in 0..AXES.len() {
                    number(f, ui, axis);
                    ui.end_row();
                }
            });
        }
    };
    match wide {
        true => ui.horizontal(body),
        false => ui.vertical(body),
    };
    ui.data_mut(|d| d.insert_temp(id, Lock { frame, also: f.also.clone(), on: locked }));
    // (In hundredths, as it shows: ten steps down from 2 came to 0.9999998,
    // not 1.)
    let Some((axis, x)) = asked.map(|(a, x)| (a, (x * 100.0).round() / 100.0)) else { return };
    let mut out = mg_edit::lists::Outcome::default();
    let (restype, placed) = (f.restype(), f.is_instance());
    let resref = mg_rules::ObjectKind::resref_field_of(restype);
    for t in f.list_targets().iter() {
        let blueprint = || {
            let r = t.at.resref(resref).filter(|r| placed && !r.is_empty())?;
            let key = ResKey::new(r, restype);
            crate::area_view::placing(f.app, |_, read| read(key)).flatten()
        };
        let Some(fields) = set_on(&t.at, axis, x, locked, blueprint) else {
            out.left.push(format!("{}: static", t.name));
            continue;
        };
        out.changed += usize::from(!fields.is_empty());
        out.edits.extend(fields.into_iter().map(|(label, value)| Edit::SetField {
            key: t.key,
            path: t.path.clone(),
            label: label.into(),
            value,
        }));
    }
    // (The step is named by the row, and by the axis where it is set alone.)
    let what = match locked {
        true => what.to_string(),
        false => format!("{what} {}", &AXES[axis]["Scale".len()..]),
    };
    f.apply_each(&what, out, "Set on");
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
    let scales = selection(f, ui.ctx());
    if let Some(said) = crate::area_tools::static_said(
        scales.count,
        scales.fixed,
        scales.shaped,
        "Uncheck Static to set one.",
    ) {
        weak(ui, said);
    }
    let Some(v) = mg_area::VisualTransform::read(&f.root) else { return };
    if (v.scale.y != v.scale.x || v.scale.z != v.scale.x) && !is_static(&f.root) {
        weak(
            ui,
            "Its ScaleY or ScaleZ differs from its ScaleX. The game draws ScaleX on all three \
             axes."
                .into(),
        );
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use mg_gff::{Struct, Value};

    use super::*;

    fn scaled(x: f32, y: f32, z: f32) -> Struct {
        let v = mg_area::VisualTransform { scale: Vec3::new(x, y, z), ..Default::default() };
        let mut s = Struct::new(0);
        s.set("VisTransformList", mg_area::edit::visual_transform_list(v));
        s
    }

    fn set(s: &Struct, axis: usize, value: f32, locked: bool) -> Struct {
        let mut out = s.clone();
        for (label, value) in set_on(s, axis, value, locked, || None).expect("not static") {
            match value {
                Some(value) => out.set(label, value),
                None => _ = out.remove(label),
            }
        }
        out
    }

    #[test]
    fn the_lock_and_mixed_axes_include_every_object() {
        let mut s = Scales::new(Vec3::splat(2.0));
        let add =
            |s: &mut Scales, a, b, c| s.add(true, mg_area::VisualTransform::read(&scaled(a, b, c)));
        add(&mut s, 2.0, 2.0, 2.0);
        assert!(s.locked);
        assert_eq!(s.mixed, [false; 3]);
        add(&mut s, 2.0, 2.0, 1.0);
        assert!(!s.locked);
        assert_eq!(s.mixed, [false, false, true]);
        assert_eq!((s.fixed, s.shaped), (2, 2));
        let mut s = Scales::new(Vec3::ONE);
        s.add(false, None);
        add(&mut s, 2.0, 2.0, 2.0);
        assert!(s.locked, "each object's own three axes agree");
        assert_eq!(s.mixed, [true; 3]);
        assert_eq!((s.count, s.fixed, s.shaped), (2, 1, 1));
    }

    #[test]
    fn locked_sets_the_three_and_unlocked_one() {
        let s = scaled(1.5, 1.5, 2.0);
        let axes = |s: &Struct| mg_area::edit::scale_axes_of(s).to_array();
        for axis in 0..3 {
            assert_eq!(axes(&set(&s, axis, 3.0, true)), [3.0; 3]);
        }
        assert_eq!(axes(&set(&s, 0, 3.0, false)), [3.0, 1.5, 2.0]);
        assert_eq!(axes(&set(&s, 1, 3.0, false)), [1.5, 3.0, 2.0]);
        assert_eq!(axes(&set(&s, 2, 3.0, false)), [1.5, 1.5, 3.0]);
        // A value ScaleX has already still evens the others.
        assert_eq!(axes(&set(&s, 2, 1.5, true)), [1.5; 3]);
        assert_eq!(set_on(&s, 0, 1.5, false, || None), Some(Vec::new()), "it has it");
        // All at 1, nothing of it is left. One axis not at 1 keeps it.
        assert!(!set(&s, 0, 1.0, true).contains("VisTransformList"));
        let one = set(&scaled(1.0, 1.0, 2.0), 0, 1.0, false);
        assert_eq!(axes(&one), [1.0, 1.0, 2.0]);
        assert!(!set(&one, 2, 1.0, false).contains("VisTransformList"));
    }

    #[test]
    fn an_axis_set_alone_leaves_all_else_of_the_entry() {
        let mut s = scaled(1.5, 1.5, 1.5);
        let mut list = s.list("VisTransformList").unwrap().to_vec();
        let mut lerp = Struct::new(0);
        lerp.set("TimerType", Value::Int(1));
        lerp.set("ValueTo", Value::Float(1.5));
        lerp.set("LerpType", Value::Int(2));
        lerp.set("LerpDuration", Value::Float(4.0));
        list[0].set("ScaleX", Value::Struct(lerp));
        let axis = list[0].get("ScaleZ").unwrap().clone();
        list[0].set("RotateY", axis);
        list[0].set("SomethingElse", Value::Int(7));
        let mut head = list[0].clone();
        head.set("Scope", Value::Int(254));
        list.push(head);
        s.set("VisTransformList", Value::List(list.clone()));
        let after = set(&s, 1, 3.0, false);
        let now = after.list("VisTransformList").unwrap();
        assert_eq!(now[1], list[1], "the head's own");
        for field in &list[0].fields {
            let label = field.label.to_string();
            if label != "ScaleY" {
                assert_eq!(now[0].get(&label), Some(&field.value), "{label}");
            }
        }
        assert_eq!(now[0].child("ScaleY").and_then(|a| a.float("ValueTo")), Some(3.0));
    }

    #[test]
    fn a_static_placeable_takes_none() {
        let mut s = scaled(1.0, 2.0, 3.0);
        s.set("Static", Value::Byte(1));
        for locked in [true, false] {
            assert_eq!(set_on(&s, 0, 2.0, locked, || None), None);
        }
    }

    #[test]
    fn all_at_1_over_a_scaled_blueprint_keeps_an_entry_at_rest() {
        let blueprint = scaled(2.0, 2.0, 2.0);
        let s = scaled(1.0, 1.0, 2.0);
        let fields = set_on(&s, 2, 1.0, false, || Some(blueprint)).unwrap();
        assert!(matches!(&fields[0].1, Some(Value::List(l)) if l.len() == 1), "{fields:?}");
    }
}
