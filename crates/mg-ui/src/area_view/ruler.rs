//! The area view's Ruler (the owner's request of 3 December 2026: "to
//! measure height and angle between two points"): a click sets the first
//! point, a second click the second (or a press on the first, a drag and
//! a release on the second), each on the surface under the
//! pointer (the top of a placeable or door the pointer is on, else the
//! ground). A line joins them, the second end following the pointer until
//! it is set, and chips beside the line say the distance, the level
//! distance, the height, the slope and the compass bearing. The measure
//! stays until Escape, the next click (a new first point) or another tool;
//! Ctrl+C copies it as text. It changes nothing in the area.

use egui::{Pos2, Ui};
use glam::Vec3;

use super::{AreaView, handles, tools};
use crate::Moonglow;

/// A measure: its first point, and its second once it is clicked.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ruler {
    pub from: Vec3,
    pub to: Option<Vec3>,
}

/// What lies between two points, in metres and degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measure {
    /// The straight distance.
    pub distance: f32,
    /// The distance in X and Y alone (along the ground's plane).
    pub level: f32,
    /// Up (positive) or down from the first point to the second.
    pub height: f32,
    /// Up (positive) or down from level, degrees.
    pub slope: f32,
    /// Clockwise from north (+Y), degrees from 0 to under 360; none where
    /// the second point is straight above or below the first.
    pub bearing: Option<f32>,
}

/// Closer than this in X and Y, the line has no compass bearing, metres.
const STRAIGHT_UP: f32 = 0.005;

impl Measure {
    /// From `a` to `b`.
    pub fn between(a: Vec3, b: Vec3) -> Measure {
        let d = b - a;
        let level = d.truncate().length();
        let slope = if level == 0.0 && d.z == 0.0 { 0.0 } else { d.z.atan2(level).to_degrees() };
        let bearing = (level >= STRAIGHT_UP).then(|| d.x.atan2(d.y).to_degrees().rem_euclid(360.0));
        Measure { distance: d.length(), level, height: d.z, slope, bearing }
    }

    /// Its lines, as the chips show them: "Distance 3.16 m", "Level
    /// 3.00 m", "Height +1.00 m", "Slope +18.4°", "Bearing 90° (E)".
    pub fn lines(&self) -> [String; 5] {
        let bearing = match self.bearing {
            // (Whole degrees, 359.6° and up as 0°.)
            Some(b) => {
                let b = b.round().rem_euclid(360.0);
                format!("Bearing {b:.0}° ({})", compass_point(b))
            }
            None => "Bearing none".to_string(),
        };
        // (Rounded as shown first, and -0 as +0: "Height +0.00 m", not
        // "-0.00 m", where the second point is a hair lower.)
        let shown = |v: f32, places: i32| {
            let scale = 10f32.powi(places);
            (v * scale).round() / scale + 0.0
        };
        [
            format!("Distance {:.2} m", self.distance),
            format!("Level {:.2} m", self.level),
            format!("Height {:+.2} m", shown(self.height, 2)),
            format!("Slope {:+.1}°", shown(self.slope, 1)),
            bearing,
        ]
    }
}

/// The nearest of the eight compass points to `bearing` (degrees).
fn compass_point(bearing: f32) -> &'static str {
    const POINTS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    POINTS[((bearing / 45.0).round() as usize) % 8]
}

impl Ruler {
    /// Its measure, once both points are set.
    pub fn measure(&self) -> Option<Measure> {
        Some(Measure::between(self.from, self.to?))
    }

    /// What Ctrl+C copies: the two points, then the measure's lines.
    pub fn text(&self) -> Option<String> {
        let to = self.to?;
        let p = |v: Vec3| format!("{:.2}, {:.2}, {:.2}", v.x, v.y, v.z);
        let lines = self.measure()?.lines();
        Some(format!("From {} to {}\n{}", p(self.from), p(to), lines.join("\n")))
    }
}

impl AreaView {
    /// The point the Ruler takes with the pointer at `pos`: on the top of
    /// the placeable or door the pointer is on (their models), where it is
    /// in front of the ground, else on the ground there (in the area): its
    /// walkmesh, else the floor of the tile there, as Alt + middle click
    /// finds it ([`AreaView::focus_at`]; not height 0, which is under the
    /// floor of a tileset built higher).
    pub(crate) fn ruler_point(&self, pos: Pos2) -> Option<Vec3> {
        let ground = self.focus_at(pos).filter(|p| self.in_area(*p));
        let ray = self.ray(pos)?;
        let along = ground
            .map_or(f32::INFINITY, |g| (g - ray.origin).length() / ray.dir.length().max(1e-6));
        let on = match (self.model.as_ref(), self.scene.as_ref()) {
            (Some(model), Some(scene)) => (0..model.objects.len())
                .filter(|&j| self.surface_kind(model, j))
                .filter_map(|j| scene.ray_hit(model, j, &ray).flatten())
                .filter(|t| *t >= 0.0 && *t < along)
                .min_by(f32::total_cmp)
                .map(|t| ray.origin + ray.dir * t),
            _ => None,
        };
        on.or(ground)
    }
}

/// Whether something else to place was taken while the Ruler is in hand
/// (a paste, a prefab, the start location, a light, an appearance, an
/// outline drawn anew): the Ruler goes down for it.
pub(super) fn displaced(app: &Moonglow, view: &AreaView) -> bool {
    let p = &app.palette;
    view.pasting
        || view.tile_pasting
        || view.redraw.is_some()
        || p.placing_start
        || p.placing_light.is_some()
        || p.placing_appearance.is_some()
}

/// The Ruler's input in `view` (the tool in hand): a click sets a point
/// (the first again after a measure); a drag sets the first where it was
/// pressed and the second where it is let go (egui's drag threshold: a
/// press that hardly moves is a click); Escape clears the measure (and
/// with none, puts the Ruler down), Ctrl+C copies the measure.
pub(super) fn input(app: &mut Moonglow, ui: &Ui, view: &mut AreaView, response: &egui::Response) {
    let typing = ui.ctx().memory(|m| m.focused().is_some());
    let (copy, _, _) = crate::widgets::copy_cut_paste(ui);
    if copy
        && response.hovered()
        && !typing
        && let Some(text) = view.ruler.and_then(|r| r.text())
    {
        ui.ctx().copy_text(text);
    }
    if super::escaped(ui, response) && view.ruler.take().is_none() {
        tools::choose(app, view, tools::AreaTool::Select);
        return;
    }
    let primary = egui::PointerButton::Primary;
    if response.drag_started_by(primary)
        && let Some(pos) = ui.input(|i| i.pointer.press_origin())
        && let Some(p) = view.ruler_point(pos)
    {
        view.ruler = Some(Ruler { from: p, to: None });
    }
    if response.drag_stopped_by(primary)
        && let Some(Ruler { from, to: None }) = view.ruler
        && let Some(pos) = response.interact_pointer_pos()
        && let Some(p) = view.ruler_point(pos)
    {
        view.ruler = Some(Ruler { from, to: Some(p) });
    }
    if response.clicked()
        && let Some(pos) = response.interact_pointer_pos()
        && let Some(p) = view.ruler_point(pos)
    {
        view.ruler = Some(match view.ruler {
            Some(Ruler { from, to: None }) => Ruler { from, to: Some(p) },
            _ => Ruler { from: p, to: None },
        });
    }
}

/// Space between the readout's chips, points.
const CHIP_GAP: f32 = 2.0;
/// How far the readout stands from the line, points.
const CHIP_OFF: f32 = 14.0;

/// The measure drawn over the view: the line and its two ends (the second
/// at the point under `hover` until it is set), the readout's chips
/// beside the line's middle.
pub(super) fn draw(
    view: &AreaView,
    hover: Option<Pos2>,
    (t, colors): (&mg_uikit::Tokens, &handles::Colors),
    canvas: &mut handles::Canvas,
    painter: &egui::Painter,
    segment: &dyn Fn(Vec3, Vec3) -> Option<[Pos2; 2]>,
) {
    let Some(r) = view.ruler else { return };
    let color = colors.scale.1;
    let to = r.to.or_else(|| hover.and_then(|p| view.ruler_point(p)));
    if let Some(to) = to
        && let Some([a, b]) = segment(r.from, to)
    {
        canvas.path(vec![a, b], false, 2.0, color, 1.0, handles::Lay::Top);
        let lines = Measure::between(r.from, to).lines();
        let strips =
            [colors.scale.0, colors.scale.0, colors.axes[2].0, colors.axes[2].0, colors.turn.0];
        // (Beside the line's middle, on its right-hand side as the screen
        // shows it, below it where the line lies flat.)
        let d = b - a;
        let mut side = egui::vec2(-d.y, d.x).normalized();
        if !side.x.is_finite() {
            side = egui::vec2(1.0, 0.0);
        }
        if side.x < 0.0 {
            side = -side;
        }
        let step = handles::CHIP_HEIGHT + CHIP_GAP;
        let tall = lines.len() as f32 * step - CHIP_GAP;
        let at = a + d / 2.0 + side * CHIP_OFF;
        // (Wholly below the point beside it where the line rises to the
        // right, wholly above where it falls, so that it is clear of the
        // line; level with it beside a line that stands upright.)
        let top = match side.y {
            y if y.abs() < 0.2 => at.y - tall / 2.0,
            y if y > 0.0 => at.y,
            _ => at.y - tall,
        };
        // (Above the coordinates' line at the view's foot, where it would
        // meet it: about as wide as its widest chip.)
        let stack = egui::Rect::from_min_size(egui::pos2(at.x, top), egui::vec2(160.0, tall));
        let top = match view.readout_rect {
            Some(r) if r.expand(4.0).intersects(stack) => top.min(r.top() - 4.0 - tall),
            _ => top,
        };
        for (i, (text, strip)) in lines.into_iter().zip(strips).enumerate() {
            let corner = egui::pos2(at.x, top + (i as f32 + 1.0) * step - CHIP_GAP);
            canvas.chip(painter, t, corner, text, strip);
        }
    }
    for p in std::iter::once(r.from).chain(to) {
        if let Some(c) = view.screen_pos(p) {
            canvas.dot(c, 4.0, color, 1.0, handles::Lay::Top);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_measure_gives_distance_level_height_slope_and_bearing() {
        let m = Measure::between(Vec3::new(10.0, 10.0, 0.0), Vec3::new(13.0, 10.0, 1.0));
        assert!((m.distance - 10f32.sqrt()).abs() < 1e-5);
        assert!((m.level - 3.0).abs() < 1e-5 && (m.height - 1.0).abs() < 1e-5);
        assert!((m.slope - (1f32 / 3.0).atan().to_degrees()).abs() < 1e-4);
        assert!((m.bearing.unwrap() - 90.0).abs() < 1e-4, "east");
        assert_eq!(
            m.lines(),
            [
                "Distance 3.16 m",
                "Level 3.00 m",
                "Height +1.00 m",
                "Slope +18.4°",
                "Bearing 90° (E)"
            ]
        );
        // Down to the south-west; north is 0°, not 360°.
        let m = Measure::between(Vec3::new(5.0, 5.0, 2.0), Vec3::new(4.0, 4.0, 1.0));
        assert_eq!(m.lines()[2..], ["Height -1.00 m", "Slope -35.3°", "Bearing 225° (SW)"]);
        let north = Measure::between(Vec3::ZERO, Vec3::new(-1e-7, 2.0, 0.0));
        assert_eq!(north.lines()[4], "Bearing 0° (N)");
        // Straight up: no bearing, a slope of 90°; one point: nothing.
        let up = Measure::between(Vec3::ZERO, Vec3::Z * 3.0);
        assert_eq!(up.lines()[3..], ["Slope +90.0°", "Bearing none"]);
        // A hair lower: +0.00, not -0.00.
        let flat = Measure::between(Vec3::ZERO, Vec3::new(5.0, 0.0, -0.001));
        assert_eq!(flat.lines()[2..4], ["Height +0.00 m", "Slope +0.0°"]);
        let none = Measure::between(Vec3::ONE, Vec3::ONE);
        assert_eq!(
            none.lines()[..4],
            ["Distance 0.00 m", "Level 0.00 m", "Height +0.00 m", "Slope +0.0°"]
        );
    }

    #[test]
    fn the_copied_text_has_both_points_and_the_lines() {
        let r = Ruler { from: Vec3::new(1.0, 2.0, 3.0), to: None };
        assert_eq!(r.text(), None, "not until the second point is set");
        let r = Ruler { to: Some(Vec3::new(1.0, 5.0, 3.0)), ..r };
        assert_eq!(
            r.text().unwrap(),
            "From 1.00, 2.00, 3.00 to 1.00, 5.00, 3.00\nDistance 3.00 m\nLevel 3.00 m\n\
             Height +0.00 m\nSlope +0.0°\nBearing 0° (N)"
        );
    }
}
