//! Metrics shared by the canvas and NUI property editors.
use egui::Ui;
pub type MetricStamp = (u32, u32, u64);

pub fn metric_stamp(ui: &Ui, font: &egui::FontId) -> MetricStamp {
    (
        font.size.to_bits(),
        ui.ctx().pixels_per_point().to_bits(),
        mg_uikit::fonts::fonts_made(ui.ctx()),
    )
}

/// Cached width of a segmented control whose labels and count stay constant for
/// a given font size, display scale, and font atlas generation.
pub fn segmented_width(ui: &Ui, id: egui::Id, labels: &[&str]) -> f32 {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let stamp = metric_stamp(ui, &font);
    if let Some((was, w)) = ui.ctx().data(|d| d.get_temp::<(MetricStamp, f32)>(id))
        && was == stamp
    {
        return w;
    }
    let pad = 2.0 * mg_uikit::metrics::CONTROL_PADDING_X;
    let sum: f32 = ui.fonts_mut(|f| {
        labels
            .iter()
            .map(|w| {
                f.layout_no_wrap((*w).to_string(), font.clone(), egui::Color32::WHITE).size().x
                    + pad
            })
            .sum()
    });
    let w = sum.ceil() + labels.len().saturating_sub(1) as f32;
    ui.ctx().data_mut(|d| d.insert_temp(id, (stamp, w)));
    w
}
