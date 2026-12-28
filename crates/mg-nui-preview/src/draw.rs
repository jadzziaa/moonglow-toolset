//! Draw layers, selection handles and drag gestures.
use super::preview::{Props, TextStyle, draw_image, flag, num, rgba, string, text, val};
use super::*;
use egui::{Color32, Pos2, Rect, Stroke, Vec2, pos2, vec2};

pub const KINDS: &[&str] =
    &["Polyline", "Curve", "Circle", "Arc", "Text", "Image", "Line", "Rectangle"];

pub fn template(kind: usize) -> Value {
    let mut item = json!({
        "type":kind,"enabled":true,"color":{"r":220,"g":180,"b":80,"a":255},"fill":false,
        "line_thickness":2.0,"order":1,"render":0,"arrayBinds":false
    });
    match kind {
        0 => item["points"] = json!([10.0, 10.0, 80.0, 70.0, 140.0, 10.0]),
        1 | 6 => {
            item["a"] = json!({"x":10.0,"y":10.0});
            item["b"] = json!({"x":150.0,"y":80.0});
            if kind == 1 {
                item["ctrl0"] = json!({"x":70.0,"y":0.0});
                item["ctrl1"] = json!({"x":90.0,"y":100.0});
            }
        }
        3 => {
            item["c"] = json!({"x":80.0,"y":70.0});
            item["radius"] = json!(50.0);
            item["amin"] = json!(0.0);
            item["amax"] = json!(std::f32::consts::PI);
        }
        _ => {
            item["rect"] = json!({"x":10.0,"y":10.0,"w":140.0,"h":70.0});
        }
    }
    if kind == 4 {
        item["text"] = "Text".into();
        item["font"] = "".into();
    }
    if kind == 5 {
        // Stock NuiDrawListImage has no tint/fill/stroke arguments.
        item["color"] = Value::Null;
        item["fill"] = Value::Null;
        item["line_thickness"] = Value::Null;
        item["image"] = "".into();
        item["image_aspect"] = 0.into();
        item["image_halign"] = 0.into();
        item["image_valign"] = 0.into();
    }
    item
}

fn coord(v: &Value, s: &Settings, row: Option<usize>) -> Vec2 {
    vec2(num(&v["x"], s, row, 0.0), num(&v["y"], s, row, 0.0))
}

fn rect(v: &Value, s: &Settings, row: Option<usize>, origin: Pos2, scale: f32) -> Rect {
    Rect::from_min_size(
        origin + coord(v, s, row) * scale,
        vec2(num(&v["w"], s, row, 0.0), num(&v["h"], s, row, 0.0)) * scale,
    )
}

/// The most points of a polyline the preview draws: of one with more it
/// draws every nth, and the last.
const POLYLINE_POINTS: usize = 8192;

/// A polyline's points (`x, y, x, y…`) on the canvas, from `origin`: all
/// of them up to [`POLYLINE_POINTS`], and of more as many, evenly taken,
/// with the last. (A polyline of a million points, a bind's array a script
/// fills, was a path of a million every frame.)
fn polyline(points: &[Value], origin: Pos2, scale: f32) -> Vec<Pos2> {
    let pairs = points.as_chunks::<2>().0;
    let every = pairs.len().div_ceil(POLYLINE_POINTS).max(1);
    let last = pairs.len().saturating_sub(1);
    let number = |v: &Value| v.as_f64().unwrap_or(0.0) as f32;
    (pairs.iter().enumerate())
        .filter(|(i, _)| i % every == 0 || *i == last)
        .map(|(_, xy)| origin + vec2(number(&xy[0]), number(&xy[1])) * scale)
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub fn paint(
    p: &egui::Painter,
    host: &Value,
    bounds: Rect,
    scale: f32,
    s: &Settings,
    assets: &skin::Assets,
    row: Option<usize>,
    before: bool,
    mouse: [bool; 4],
) {
    let Some(items) = host["draw_list"].as_array() else { return };
    // Clip to control clips nothing in the client (NWN EE 8193.37: a scissored
    // rectangle draws past its spacer); the window it blanks is an error.
    let p = p.clone();
    for item in items {
        if (item["order"].as_i64().unwrap_or(1) < 0) != before {
            continue;
        }
        // Array binds hold one value per list row: resolve them directly at
        // `row.unwrap_or(0)` without cloning `item` or `Settings` (NWN EE
        // 8193.37, np_drawidx).
        let sub_row = (item["arrayBinds"] == true).then_some(row.unwrap_or(0));
        let row = sub_row.or(row);
        if !flag(&item["enabled"], s, row, true) {
            continue;
        }
        let visible = match item["render"].as_i64().unwrap_or(0) {
            0 => true,
            1 => !mouse[0],
            2 => mouse[0],
            3 => mouse[0] && mouse[1],
            4 => mouse[0] && mouse[2],
            5 => mouse[0] && mouse[3],
            _ => false,
        };
        if !visible {
            continue;
        }
        let color = rgba(val(&item["color"], s, row), Color32::WHITE);
        let stroke = Stroke::new(num(&item["line_thickness"], s, row, 1.0).max(0.0) * scale, color);
        let fill = if flag(&item["fill"], s, row, false) { color } else { Color32::TRANSPARENT };
        let point = |key: &str| bounds.min + coord(val(&item[key], s, row), s, sub_row) * scale;
        let r = rect(val(&item["rect"], s, row), s, sub_row, bounds.min, scale);
        let shape = |points: Vec<Pos2>, closed: bool| {
            p.add(egui::epaint::PathShape {
                points,
                closed,
                fill: if closed { fill } else { Color32::TRANSPARENT },
                stroke: stroke.into(),
            });
        };
        match item["type"].as_u64().unwrap_or(99) {
            0 => {
                if let Some(points) = val(&item["points"], s, row).as_array() {
                    shape(polyline(points, bounds.min, scale), fill != Color32::TRANSPARENT);
                }
            }
            1 => {
                let a = point("a");
                let b = point("b");
                let c = point("ctrl0");
                let d = point("ctrl1");
                shape(
                    (0..=48)
                        .map(|i| {
                            let t = i as f32 / 48.0;
                            let u = 1.0 - t;
                            pos2(
                                u * u * u * a.x
                                    + 3.0 * u * u * t * c.x
                                    + 3.0 * u * t * t * d.x
                                    + t * t * t * b.x,
                                u * u * u * a.y
                                    + 3.0 * u * u * t * c.y
                                    + 3.0 * u * t * t * d.y
                                    + t * t * t * b.y,
                            )
                        })
                        .collect(),
                    false,
                );
            }
            2 => shape(
                (0..=64)
                    .map(|i| {
                        let t = i as f32 / 64.0 * std::f32::consts::TAU;
                        // Stock Circle uses the rectangle center and width
                        // as diameter, including non-square rects (native DrawA).
                        r.center() + vec2(t.cos(), t.sin()) * r.width() / 2.0
                    })
                    .collect(),
                true,
            ),
            3 => {
                let a = num(&item["amin"], s, row, 0.0);
                let b = num(&item["amax"], s, row, std::f32::consts::TAU);
                let radius = num(&item["radius"], s, row, 20.0) * scale;
                let center = point("c");
                let mut pts: Vec<_> = (0..=64)
                    .map(|i| {
                        let t = a + (b - a) * i as f32 / 64.0;
                        center + vec2(t.cos(), t.sin()) * radius
                    })
                    .collect();
                if fill != Color32::TRANSPARENT {
                    pts.insert(0, center);
                }
                // Native outlined arcs close their endpoints with a chord too.
                shape(pts, true);
            }
            4 => text(
                &p,
                assets,
                r,
                &super::preview::localized_string(&item["text"], s, row, assets),
                TextStyle {
                    font: &string(&item["font"], s, row),
                    scale,
                    color,
                    align: egui::Align2::LEFT_TOP,
                    wrap: true,
                },
            ),
            5 => {
                draw_image(
                    &p,
                    assets,
                    &string(&item["image"], s, row),
                    r,
                    Props { node: item, s, row },
                    scale,
                    // Native Draw B ignores a retained legacy color field.
                    Color32::WHITE,
                );
            }
            6 => {
                p.line_segment([point("a"), point("b")], stroke);
            }
            7 => {
                p.rect(r, 0, fill, stroke, egui::StrokeKind::Inside);
            }
            _ => {}
        }
    }
}

/// A draw layer dragged on the canvas: only the shown copy changes until
/// release, one Undo step, as a control's resize.
#[derive(Clone, Debug)]
pub(super) struct CanvasDrag {
    path: String,
    gesture: Gesture,
}

impl CanvasDrag {
    /// The dragged layer as it is now, in the copy the canvas shows.
    pub(super) fn apply(&self, doc: &mut Value) {
        if let Some(item) = doc.pointer_mut(&self.path) {
            *item = self.gesture.draft.clone();
        }
    }
}

/// The handles of draw layer `shown`, drawn from `origin` at `scale`: one
/// on each point, a rectangle's far corner to size it, and to move it its
/// near corner, or (`inside`: on the canvas, where it is outlined too)
/// anywhere inside it. Returns the handle a drag began on: its field,
/// whether it sizes, and where the pointer pressed. The canvas and the
/// properties' thumbnail both draw these.
pub fn handles(
    ui: &mut Ui,
    id: egui::Id,
    shown: &Value,
    origin: Pos2,
    scale: f32,
    s: &Settings,
    inside: bool,
) -> Option<(&'static str, bool, Pos2)> {
    let colour = ui.visuals().selection.bg_fill;
    let mut started = None;
    let mut begins = |ui: &Ui, r: &egui::Response, field: &'static str, size: bool| {
        if r.drag_started()
            && let Some(pressed) = ui.input(|i| i.pointer.press_origin())
        {
            started = Some((field, size, pressed));
        }
    };
    let sized = (shown["rect"]["w"].is_number() && shown["rect"]["h"].is_number())
        .then(|| rect(&shown["rect"], s, None, origin, scale));
    if let Some(r) = sized.filter(|_| inside) {
        ui.painter().rect_stroke(r, 0, Stroke::new(1.5, colour), egui::StrokeKind::Outside);
        let whole = ui
            .interact(r, id.with("move"), egui::Sense::drag())
            .on_hover_cursor(egui::CursorIcon::Grab);
        begins(ui, &whole, "rect", false);
    }
    const POINTS: [&str; 6] = ["rect", "a", "b", "ctrl0", "ctrl1", "c"];
    for field in POINTS.into_iter().skip(usize::from(inside)) {
        let v = &shown[field];
        if !v["x"].is_number() || !v["y"].is_number() {
            continue;
        }
        let p = origin + coord(v, s, None) * scale;
        let r = ui
            .interact(
                Rect::from_center_size(p, Vec2::splat(12.0)),
                id.with(field),
                egui::Sense::drag(),
            )
            .on_hover_cursor(egui::CursorIcon::Grab);
        ui.painter().circle_filled(p, 4.0, colour);
        begins(ui, &r, field, false);
    }
    if let Some(r) = sized {
        let corner = ui
            .interact(
                Rect::from_center_size(r.max, Vec2::splat(12.0)),
                id.with("size"),
                egui::Sense::drag(),
            )
            .on_hover_cursor(egui::CursorIcon::ResizeNwSe);
        if inside {
            corner.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, true, "Size the draw layer")
            });
        }
        ui.painter().rect_filled(corner.rect.shrink(2.0), 0, colour);
        begins(ui, &corner, "rect", true);
    }
    started
}

/// The draw layer chosen in Layers, on the canvas: its outline, a handle on
/// each point (a rectangle by its corner, or anywhere inside it) and one to
/// size a rectangle. `body` is where its control draws.
pub(super) fn canvas_handles(
    ui: &mut Ui,
    doc: &mut Value,
    state: &mut Canvas,
    body: Option<Rect>,
    scale: f32,
    s: &Settings,
) {
    let chosen = state.draw_item.clone().filter(|(path, _)| *path == state.selected);
    let (Some((control, index)), Some(body)) = (chosen, body) else {
        state.draw_drag = None;
        return;
    };
    let path = format!("{control}/draw_list/{index}");
    let Some(item) = doc.pointer(&path).cloned() else {
        state.draw_drag = None;
        return;
    };
    // A drag of what is no longer the layer under it (Undo, a layer moved
    // or removed, another chosen) is dropped, as a resize is: let go, it
    // wrote the layer as it had been over whatever has its number now.
    let stale = |d: &CanvasDrag| d.path != path || d.gesture.source != item;
    if state.draw_drag.as_ref().is_some_and(stale) || ui.input(|i| i.key_pressed(egui::Key::Escape))
    {
        state.draw_drag = None;
    }
    if let Some(d) = &mut state.draw_drag
        && let Some(p) = ui.input(|i| i.pointer.latest_pos())
    {
        d.gesture.drag_to(p, scale);
    }
    let shown = state.draw_drag.as_ref().map_or(&item, |d| &d.gesture.draft).clone();
    let id = ui.scope_id().with(("nui-canvas-draw", &path));
    if let Some((field, size, pressed)) = handles(ui, id, &shown, body.min, scale, s, true) {
        let gesture = Gesture::begin(&item, field, size, pressed);
        state.draw_drag = Some(CanvasDrag { path: path.clone(), gesture });
    }
    if ui.input(|i| i.pointer.any_released())
        && let Some(d) = state.draw_drag.take()
        && d.gesture.draft != d.gesture.source
        && let Some(item) = doc.pointer_mut(&d.path)
    {
        *item = d.gesture.draft;
    }
}

#[derive(Clone, Debug)]
pub struct Gesture {
    pub source: Value,
    pub draft: Value,
    origin: Pos2,
    field: String,
    size: bool,
}

impl Gesture {
    /// A drag of layer `item`'s `field` (`size`: of its rectangle's size)
    /// that began with the pointer at `origin`.
    pub fn begin(item: &Value, field: &str, size: bool, origin: Pos2) -> Gesture {
        Gesture { source: item.clone(), draft: item.clone(), origin, field: field.into(), size }
    }
    /// The layer with the pointer at `p`: its point (or, sizing, its
    /// rectangle's size) as far from where it was as the pointer is from
    /// where the drag began. A layer written by hand may hold anything
    /// where the point belongs: what is no object is left as it is.
    pub fn drag_to(&mut self, p: Pos2, scale: f32) {
        let delta = (p - self.origin) / scale;
        for (key, delta) in [
            (if self.size { "w" } else { "x" }, delta.x),
            (if self.size { "h" } else { "y" }, delta.y),
        ] {
            let had = self.source[&self.field].get(key);
            let was = had.and_then(Value::as_f64).unwrap_or(0.0);
            // Not moved a point along this axis: what the layer had, as it
            // had it. (Rounded at once, a click on a handle made 10.3 a 10,
            // and 10 a 10.0: an edit from a click.)
            let now = match f64::from(delta).round() == 0.0 {
                true => had.cloned(),
                false => Some(json!((was + f64::from(delta)).round())),
            };
            if let Some(point) = interaction::field(&mut self.draft, &self.field) {
                match (now, point.as_object_mut()) {
                    (Some(now), _) => interaction::set(point, key, now),
                    (None, Some(object)) => {
                        object.remove(key);
                    }
                    (None, None) => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_draw_circle_uses_width_radius_and_outline_arc_closes_chord() {
        // Exact geometry from Creator-authored nui_draw_a, observed in NWN
        // 89.8193.37-17. Test paint output, not just a geometry helper.
        let ctx = egui::Context::default();
        let s = Settings::default();
        let assets = skin::Assets::default();
        for kind in [2, 3] {
            let item = template(kind);
            let mut output = ctx.run_ui(Default::default(), |ui| {
                paint(
                    &ui.ctx().layer_painter(egui::LayerId::background()),
                    &json!({"draw_list":[item]}),
                    Rect::from_min_size(pos2(100.0, 100.0), vec2(200.0, 110.0)),
                    1.0,
                    &s,
                    &assets,
                    None,
                    false,
                    [false; 4],
                );
            });
            output.textures_delta.clear();
            let path = output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Path(path) => Some(path),
                    _ => None,
                })
                .unwrap();
            assert!(path.closed, "native outline must close, kind {kind}");
            assert_eq!(path.fill, Color32::TRANSPARENT);
            let bounds = Rect::from_points(&path.points);
            if kind == 2 {
                assert_eq!(bounds.center(), pos2(180.0, 145.0));
                assert_eq!(bounds.size(), vec2(140.0, 140.0));
            } else {
                assert!((bounds.width() - 100.0).abs() < 0.01);
                assert!((bounds.height() - 50.0).abs() < 0.01);
            }
        }
    }

    /// A polyline of more points than the preview draws is drawn by as
    /// many of them, evenly taken, its first and last among them.
    #[test]
    fn a_polyline_is_drawn_by_a_bounded_number_of_its_points() {
        let origin = pos2(10.0, 20.0);
        let line = |n: usize| -> Vec<Value> {
            (0..n).flat_map(|i| [json!(i as f64), json!((i % 7) as f64)]).collect()
        };
        let few = polyline(&line(5), origin, 2.0);
        assert_eq!(few.len(), 5);
        assert_eq!((few[0], few[4]), (pos2(10.0, 20.0), pos2(18.0, 28.0)));
        // (An odd number left over is no point; what is no number is 0.)
        assert_eq!(polyline(&[json!(1), json!("a"), json!(3)], origin, 1.0), [pos2(11.0, 20.0)]);
        assert_eq!(polyline(&line(POLYLINE_POINTS), origin, 1.0).len(), POLYLINE_POINTS);
        for n in [POLYLINE_POINTS + 1, 100_000, 1_000_000] {
            let drawn = polyline(&line(n), origin, 1.0);
            assert!(drawn.len() <= POLYLINE_POINTS + 1 && drawn.len() > POLYLINE_POINTS / 2);
            assert_eq!(drawn[0], origin);
            assert_eq!(drawn.last().unwrap().x, 10.0 + (n - 1) as f32);
            assert!(drawn.windows(2).all(|p| p[0].x < p[1].x));
        }
    }

    fn layers(n: usize) -> Value {
        let layers: Vec<Value> = (0..n)
            .map(|i| {
                let mut layer = template(7);
                layer["rect"]["x"] = json!(10.0 * i as f64);
                layer
            })
            .collect();
        json!({"type": "spacer", "draw_list": layers})
    }

    /// A drag on the canvas of what is no longer the layer there (Undo
    /// while a handle is held, a layer moved or removed) is dropped, and
    /// the layer left alone: let go, it wrote the layer as it had been
    /// over what has the number now.
    #[test]
    fn a_canvas_drag_of_another_layer_is_dropped() {
        let s = Settings::default();
        let doc = json!({"root": {"type": "col", "children": [layers(2)]}});
        let path = "/root/children/0/draw_list/1";
        let body = Rect::from_min_size(pos2(40.0, 40.0), vec2(300.0, 200.0));
        let dragged = |source: &Value| {
            let mut gesture = Gesture::begin(source, "rect", false, pos2(60.0, 60.0));
            gesture.drag_to(pos2(90.0, 75.0), 1.0);
            assert_ne!(gesture.draft, gesture.source);
            CanvasDrag { path: path.into(), gesture }
        };
        let frame = |drag: CanvasDrag, doc: &Value| {
            let mut state = Canvas {
                selected: "/root/children/0".into(),
                draw_item: Some(("/root/children/0".into(), 1)),
                draw_drag: Some(drag),
                ..Default::default()
            };
            let mut after = doc.clone();
            egui::__run_test_ui(|ui| {
                canvas_handles(ui, &mut after, &mut state, Some(body), 1.0, &s);
            });
            assert_eq!(after, *doc, "nothing is written while it is held");
            state.draw_drag.is_some()
        };
        // The layer's own drag goes on.
        assert!(frame(dragged(doc.pointer(path).unwrap()), &doc));
        // The layer is another by now (the two changed places).
        let mut swapped = doc.clone();
        swapped["root"]["children"][0]["draw_list"].as_array_mut().unwrap().swap(0, 1);
        assert!(!frame(dragged(doc.pointer(path).unwrap()), &swapped));
        // And gone.
        let mut one = doc.clone();
        one["root"]["children"][0]["draw_list"].as_array_mut().unwrap().pop();
        assert!(!frame(dragged(doc.pointer(path).unwrap()), &one));
    }

    /// A draw layer's handle pressed and let go where it was leaves the
    /// layer as it is: a place typed to a tenth stays one, and a whole
    /// number stays written as it was. Moved, the axis moved along is
    /// whole points.
    #[test]
    fn a_layer_s_handle_not_moved_leaves_the_layer_alone() {
        let origin = pos2(50.0, 60.0);
        for source in [
            json!({"type": 7, "rect": {"x": 10.3, "y": 10, "w": 140.5, "h": 70}}),
            json!({"type": 6, "a": {"x": 10.3, "y": 10}, "b": {"x": 150, "y": 80.25}}),
        ] {
            let field = if source["rect"].is_object() { "rect" } else { "a" };
            for size in [false, source["rect"].is_object()] {
                let mut g = Gesture {
                    source: source.clone(),
                    draft: source.clone(),
                    origin,
                    field: field.into(),
                    size,
                };
                g.drag_to(origin, 1.0);
                assert_eq!(g.draft, source, "pressed where it was");
                g.drag_to(origin + vec2(0.4, -0.4), 2.0);
                assert_eq!(g.draft, source, "less than a point");
                // Along x alone: x (or the width) is whole, y as it was.
                g.drag_to(origin + vec2(4.0, 0.0), 2.0);
                let (x, y) = if size { ("w", "h") } else { ("x", "y") };
                let was = source[field][x].as_f64().unwrap();
                assert_eq!(g.draft[field][x], json!((was + 2.0).round()));
                assert_eq!(g.draft[field][y], source[field][y]);
                // Back where it began: the layer again.
                g.drag_to(origin, 2.0);
                assert_eq!(g.draft, source);
            }
        }
    }

    #[test]
    fn repeated_draw_text_preserves_bind_formatting() {
        let mut settings = Settings::default();
        for (name, value) in [
            ("values", json!([15, 255])),
            ("decimals", json!([1.25, 2.75])),
            ("labels", json!(["Mixed", "Case"])),
        ] {
            settings.bindings.insert(name.into(), Binding { value, ..Default::default() });
        }
        for (bind, flags, expected) in [
            ("values", json!({"number_flags":1,"text_flags":2}), ["F", "FF"]),
            ("decimals", json!({"number_precision":2}), ["1.25", "2.75"]),
            ("labels", json!({"text_flags":1}), ["mixed", "case"]),
        ] {
            let mut text = flags;
            text["bind"] = bind.into();
            let item = json!({"type":4,"arrayBinds":true,"text":text});
            for (index, expected) in expected.iter().enumerate() {
                assert_eq!(string(&item["text"], &settings, Some(index)), *expected);
            }
        }
        assert_eq!(settings.bindings["values"].value, json!([15, 255]));
    }
}
