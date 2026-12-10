//! The area view's first-run card (the toolbar rework's TB-8, the owner's
//! ruling of 2026-12-08): the first time an area opens in the desktop
//! app, four notes lie over the view, each beside the place it names (the
//! tool shelf, the header's left group, its right group, and the Status
//! Bar), with a card in the middle that has Got It and a link, "Coming
//! from Aurora?", to the manual's table of where Aurora's toolbars went.
//! It shows by itself once ([`crate::settings::Settings::area_tour_seen`],
//! set as it is first shown); Help › Area View Tour shows it again.

use egui::{Align2, Pos2, Ui, pos2, vec2};
use mg_uikit::Icon;

use super::AreaView;
use crate::Moonglow;

/// The card's accessible name (its group).
pub(crate) const TOUR: &str = "Area View Tour";
/// Its button.
pub(crate) const GOT_IT: &str = "Got It";
/// Its link to the manual's table for Aurora builders.
pub(crate) const FROM_AURORA: &str = "Coming from Aurora?";

/// The four notes: where each stands (its corner against the view),
/// its pointer (a drawn chevron toward the place), and its words.
const NOTES: [(Align2, Icon, &str); 4] = [
    (
        Align2::LEFT_TOP,
        Icon::ChevronLeft,
        "Tools: what a click in the view does. One tool at a time.",
    ),
    (Align2::LEFT_TOP, Icon::ChevronUp, "The tool in hand, by name, and its settings"),
    (
        Align2::RIGHT_TOP,
        Icon::ChevronUp,
        "The view: what it shows, how it is lit, what lies over it, what plays",
    ),
    (Align2::LEFT_BOTTOM, Icon::ChevronDown, "The Status Bar: what the keys and the mouse do now"),
];

/// Shows the card over `view` where it is due: asked for it (Help › Area
/// View Tour), or the first area opened in the desktop app.
pub(super) fn card(app: &mut Moonglow, ui: &mut Ui, view: &AreaView) {
    if app.first_run_cards && !app.settings.area_tour_seen {
        app.settings.area_tour_seen = true;
        app.area_tour = Some(view.area);
    }
    if app.area_tour != Some(view.area) {
        return;
    }
    let rect = view.rect;
    let t = mg_uikit::tokens(ui.ctx());
    let inset = 12.0;
    let at: [Pos2; 4] = [
        pos2(rect.left() + inset, rect.top() + 56.0),
        pos2(rect.left() + inset, rect.top() + inset),
        // (Left of the compass and its buttons.)
        pos2(rect.right() - 72.0, rect.top() + inset),
        pos2(rect.left() + inset, rect.bottom() - inset),
    ];
    // (The tool shelf's note a little lower, out of the header's note's
    // way.)
    let at = [at[0] + vec2(0.0, 40.0), at[1], at[2], at[3]];
    // (Two notes side by side at the top, apart: the view's width less
    // the compass's column, the insets, and their frames' margins.)
    let note_width = ((rect.width() - 72.0 - 3.0 * inset - 40.0) / 2.0).max(120.0);
    for (i, ((pivot, icon, words), pos)) in NOTES.iter().zip(at).enumerate() {
        egui::Area::new(ui.scope_id().with(("area-tour-note", i)))
            .order(egui::Order::Foreground)
            .pivot(*pivot)
            .fixed_pos(pos)
            .interactable(false)
            .show(ui.ctx(), |ui| {
                note_frame(&t).show(ui, |ui| {
                    ui.set_max_width(note_width);
                    ui.horizontal(|ui| {
                        let (mark, _) =
                            ui.allocate_exact_size(vec2(12.0, 12.0), egui::Sense::hover());
                        icon.paint(ui.painter(), mark, t.accent);
                        // (Wrapped within the note's width: a row
                        // does not wrap its labels by itself.)
                        ui.add(egui::Label::new(egui::RichText::new(*words).color(t.text)).wrap());
                    });
                });
            });
    }
    let mut done = false;
    let mut aurora = false;
    egui::Area::new(ui.scope_id().with("area-tour-card"))
        .order(egui::Order::Foreground)
        .pivot(Align2::CENTER_CENTER)
        .fixed_pos(rect.center())
        .show(ui.ctx(), |ui| {
            mg_uikit::name_group(ui, TOUR);
            note_frame(&t).inner_margin(egui::Margin::same(14)).show(ui, |ui| {
                ui.set_max_width(300.0);
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("The Area View").strong().color(t.text));
                    ui.add_space(4.0);
                    ui.label(
                        "Four places hold the area's controls. Right-click any control to hide \
                         it.",
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        done = ui.button(GOT_IT).clicked();
                        ui.add_space(8.0);
                        let link = ui.link(FROM_AURORA).on_hover_text(
                            "Where Aurora's toolbar buttons are in Moonglow, in the manual",
                        );
                        aurora = link.clicked();
                    });
                });
            });
        });
    if aurora {
        crate::manual::open_section(
            app,
            "14-coming-from-aurora.md",
            "Where Aurora's Toolbars Went",
        );
    }
    if done || aurora {
        app.area_tour = None;
    }
}

/// A note's frame: the kit's popover, `overlay` with a `line` edge.
fn note_frame(t: &mg_uikit::Tokens) -> egui::Frame {
    egui::Frame::new()
        .fill(t.overlay)
        .stroke(egui::Stroke::new(1.0, t.line))
        .corner_radius(mg_uikit::metrics::RADIUS)
        .inner_margin(egui::Margin::symmetric(10, 6))
}
