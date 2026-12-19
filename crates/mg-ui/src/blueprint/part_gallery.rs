//! The picture grid shared by creature and armor parts.
use egui::{Id, Ui};
use mg_rules::Choice;
use mg_uikit::{Icon, scrolling::NestedScroll as _};

use crate::model_view::{Pictured, Thumbnails};

/// Parts in the order their fields appear. Use the original index even
/// where a project has hidden or renamed some of the fields.
pub(super) fn tabs<'t>(
    ui: &mut Ui,
    id: Id,
    titles: &[(usize, &'t str)],
    default: usize,
) -> (usize, &'t str) {
    let last = ui.data(|d| d.get_temp::<usize>(id)).unwrap_or(default);
    let mut active = titles.iter().copied().find(|&(i, _)| i == last).unwrap_or(titles[0]);
    // (The Pickers board's flat toggles, the one shown in the accent fill.)
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(4.0, 3.0);
        crate::widgets::field_label(ui, "Pictures of");
        for &(i, title) in titles {
            // (On, the kit's toggle in the accent fill; off, flat, still
            // said as a toggle that is off.)
            let look = match active.0 == i {
                true => mg_uikit::ButtonLook::Toggle,
                false => mg_uikit::ButtonLook::Flat,
            };
            let r = ui.add(mg_uikit::KitButton::new(None, title).toggle(active.0 == i).look(look));
            let on = active.0 == i;
            r.widget_info(move || egui::WidgetInfo::selected(egui::Role::Button, true, on, title));
            if r.clicked() {
                active = (i, title);
            }
        }
    });
    ui.data_mut(|d| d.insert_temp(id, active.0));
    active
}

pub(super) struct Pictures<'a> {
    pub id: Id,
    pub text: &'a str,
    pub choices: &'a [Choice],
    pub current: i64,
    /// Bottom of the lists beside the pictures, if they share a row.
    pub list_bottom: Option<f32>,
    pub kind: Icon,
    pub detailed: bool,
}

impl Pictures<'_> {
    /// Only look up the visible pictures and the grid's next rows.
    /// A click, Enter or Space chooses by model number, never by position.
    pub(super) fn pick(
        self,
        ui: &mut Ui,
        thumbnails: &mut Thumbnails,
        mut key_of: impl FnMut(&mut Thumbnails, u16) -> Option<Pictured>,
    ) -> Option<i64> {
        const SIDE: f32 = 96.0;
        let Self { id, text, choices, current, list_bottom, kind, detailed } = self;
        let label = mg_uikit::gallery::label_height(false, 1, detailed);
        let tall = SIDE + label;
        let (mut keys, mut chosen) = (Vec::new(), None);
        let in_sight = ui
            .is_rect_visible(ui.available_rect_before_wrap().with_max_y(ui.cursor().top() + tall));
        let here = choices.iter().position(|c| c.row as i64 == current);
        let keys_allowed = !crate::shell::keys_blocked(ui.ctx());
        let grid = mg_uikit::gallery::GalleryGrid::new(id.with("pictures"), choices.len(), SIDE)
            .label(label)
            .cursor(here)
            .keys_allowed(keys_allowed)
            .name(format!("Pictures of {text}"));
        // Measure after the part buttons wrap and any mixed value notice.
        // Fill the column down to the last list, with at least two rows
        // for a short column or a gallery stacked above or below its lists.
        let room = list_bottom.map_or(0.0, |bottom| bottom - ui.cursor().top());
        let height = |layout: mg_uikit::gallery::GridLayout| {
            room.max(mg_uikit::gallery::RING_ROOM + layout.height(2 * layout.columns))
        };
        // Decide on the scrollbar at full width. Rechecking after its
        // width was deducted could alternate the layout every frame.
        let seen = ui.clip_rect().right() - ui.cursor().left();
        let whole = ui.available_width().min(seen).max(1.0);
        let full = grid.layout(whole);
        let fits = mg_uikit::gallery::RING_ROOM + full.height(choices.len()) <= height(full);
        let layout = match fits {
            true => full,
            false => grid.layout((whole - ui.spacing().scroll.allocated_width()).max(1.0)),
        };
        let high = height(layout);
        // Opened at the selected part (once for each part, once it is in
        // sight: scrolled out of it, the offset was not kept; and again where
        // the page's width changes its columns, the offset being another row).
        let placed = id.with(("placed", layout.columns));
        let bar = match fits {
            true => egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
            false => egui::scroll_area::ScrollBarVisibility::AlwaysVisible,
        };
        let area = egui::ScrollArea::vertical()
            .id_salt(id)
            .scroll_bar_visibility(bar)
            .max_height(high)
            .min_scrolled_height(high)
            .auto_shrink([false, true]);
        let shown = area.show_nested(ui, |ui| {
            let out = grid.show(ui, |ui, i, rect, tile, r, cell| {
                let c = &choices[i];
                let n = c.row as u16;
                let key = key_of(thumbnails, n);
                let made = key.and_then(|k| thumbnails.made(k));
                let number = n.to_string();
                let detail = (c.text.split_once(" (").map(|(_, d)| d.trim_end_matches(')')))
                    .filter(|_| detailed);
                // Zero leaves a body part out. Armor zero shows the wearer's skin.
                let name = if key.is_none() { &c.text } else { &number };
                let description = format!("{text} {}", c.text);
                let said = if kind == Icon::Creature { &description } else { &c.text };
                mg_uikit::gallery::GalleryCell::new(name, crate::widgets::cell_picture(made))
                    .said(said)
                    .detail(detail)
                    .lines(1)
                    .kind(if key.is_none() { Icon::Close } else { kind })
                    .selected(i64::from(n) == current)
                    .paint(ui, rect, tile, cell, r);
                if r.clone().on_hover_text(description).clicked() {
                    chosen = Some(n);
                }
            });
            // (Enter or Space on the keys' picture: its click.)
            if let Some(i) = out.activated {
                chosen = Some(choices[i].row as u16);
            }
            keys.extend(
                out.ahead.clone().filter_map(|i| key_of(thumbnails, choices[i].row as u16)),
            );
            out
        });
        if in_sight && !ui.data(|d| d.get_temp::<bool>(placed).unwrap_or(false)) {
            let done = match here {
                Some(at) => crate::widgets::open_gallery_at(ui.ctx(), &shown, &shown.inner, at),
                None => true,
            };
            ui.data_mut(|d| d.insert_temp(placed, done));
        }
        thumbnails.show(keys);
        chosen.map(i64::from)
    }
}
