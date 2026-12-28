//! Selection and drag targets shared by the tree and canvas.
use super::*;
#[derive(Debug, Clone)]
pub struct Drag {
    pub path: String,
    pub node: Value,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Position {
    Before,
    Inside,
    After,
}

pub fn select(state: &mut Canvas, path: &str, additive: bool) {
    if !additive {
        state.selected_many.clear();
    }
    if additive && state.selected_many.contains(path) {
        state.selected_many.remove(path);
        state.selected = state.selected_many.last().cloned().unwrap_or_else(|| path.into());
    } else {
        state.selected_many.insert(path.into());
        state.selected = path.into();
    }
}

pub fn drag_target(
    ui: &mut Ui,
    response: &egui::Response,
    path: &str,
    state: &mut Canvas,
    inside_only: bool,
) {
    if let Some(payload) = response.dnd_hover_payload::<Drag>() {
        let mode = drop_position(ui, response, inside_only);
        if payload.path != path && !path.starts_with(&format!("{}/", payload.path)) {
            paint_drop(ui, response, mode);
            if response.dnd_release_payload::<Drag>().is_some() {
                state.move_pending = Some(((*payload).clone(), path.into(), mode));
            }
        }
    }
}

pub fn drop_position(ui: &Ui, response: &egui::Response, inside_only: bool) -> Position {
    let pos = ui.input(|i| i.pointer.hover_pos()).unwrap_or(response.rect.center());
    if inside_only {
        Position::Inside
    } else if pos.y < response.rect.top() + response.rect.height() / 3.0 {
        Position::Before
    } else if pos.y > response.rect.bottom() - response.rect.height() / 3.0 {
        Position::After
    } else {
        Position::Inside
    }
}

pub fn paint_drop(ui: &Ui, response: &egui::Response, mode: Position) {
    let stroke = egui::Stroke::new(2.0, ui.visuals().selection.bg_fill);
    if mode == Position::Inside {
        ui.painter().rect_stroke(response.rect, 0, stroke, egui::StrokeKind::Inside);
    } else {
        let y = if mode == Position::Before { response.rect.top() } else { response.rect.bottom() };
        ui.painter().hline(response.rect.x_range(), y, stroke);
    }
}
