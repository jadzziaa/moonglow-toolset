//! Review a selection and the files its models, materials and TXIs use.
//! Keep the original rows. Only references use the winning layer.

use std::collections::HashSet;

use egui::Ui;
use mg_core::ResType;
use mg_preview::files::Gatherer;
use mg_resman::ResMan;
use mg_uikit::Controls as _;

use super::{ORDER_CHANGED, Row, check_source, current_order, export_rows};
use crate::jobs::Progress;
use crate::{Moonglow, widgets};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Page {
    Selected,
    Dependencies,
    Missing,
    Unreadable,
}

#[derive(Debug)]
pub(super) struct Review {
    load_order: u64,
    // Selected rows first, then custom dependencies, then game dependencies.
    // Excluding game dependencies only removes the last group.
    rows: Vec<Row>,
    selected: usize,
    game: usize,
    missing: Vec<String>,
    unreadable: Vec<String>,
    include_game: bool,
    models: bool,
    page: Page,
}

pub(super) fn start(app: &mut Moonglow, rows: Vec<Row>) {
    app.start_job_anywhere(
        "Find Dependencies",
        move |cx| {
            let game = cx.game.as_deref().ok_or(ORDER_CHANGED)?;
            gather(&game.resman, rows, &cx.progress)
        },
        |app, result| match result {
            Ok(review) if !current_order(app, review.load_order) => app.log.error(ORDER_CHANGED),
            Ok(review) => app.browser.dependencies = Some(review),
            Err(e) => app.log.error(e),
        },
    );
}

fn gather(rm: &ResMan, mut rows: Vec<Row>, progress: &Progress) -> Result<Review, String> {
    let selected = rows.len();
    let mut models = false;
    let mut explicit = HashSet::with_capacity(selected);
    let mut walk = Gatherer::new(rm).with_cancel(progress.cancel_flag());
    for (i, row) in rows.iter().enumerate() {
        if !progress.advance(i, selected) {
            return Err("Export canceled".into());
        }
        let source = row.source.ok_or(ORDER_CHANGED)?;
        let key = row.key;
        check_source(rm, key, source, &row.layer, row.over.is_some())?;
        explicit.insert((key, source));
        if matches!(key.restype, ResType::MDL | ResType::MTR | ResType::TXI) {
            models |= key.restype == ResType::MDL;
            let data = rm
                .get_in(source, &key)
                .map_err(|e| format!("Could not read {key} from {}: {e}", row.layer))?;
            walk.add_dependencies(key, &data).map_err(|e| {
                format!("Cannot find dependencies for {key} from {}: {e}", row.layer)
            })?;
        }
    }
    let missing = walk.missing().to_vec();
    let unreadable: Vec<_> = walk.unreadable().map(|key| key.to_string()).collect();
    let mut stock = Vec::new();
    for file in walk.into_files() {
        if progress.cancelled() {
            return Err("Export canceled".into());
        }
        let source = rm.find(&file.key).ok_or(ORDER_CHANGED)?;
        if !explicit.contains(&(file.key, source)) {
            let row =
                Row { source: Some(source), key: file.key, layer: file.origin.into(), over: None };
            if file.stock {
                stock.push(row);
            } else {
                rows.push(row);
            }
        }
    }
    let game = stock.len();
    rows.extend(stock);
    let page = if !unreadable.is_empty() {
        Page::Unreadable
    } else if rows.len() > selected {
        Page::Dependencies
    } else {
        Page::Selected
    };
    Ok(Review {
        load_order: progress.load_order,
        rows,
        selected,
        game,
        missing,
        unreadable,
        models,
        include_game: true,
        page,
    })
}

impl Review {
    fn count(&self) -> usize {
        self.rows.len() - if self.include_game { 0 } else { self.game }
    }

    fn list(&mut self, ui: &mut Ui, rm: &ResMan) {
        let dependencies = self.count() - self.selected;
        let mut n = 0;
        let mut rows = 0;
        ui.horizontal_wrapped(|ui| {
            for (page, title, size) in [
                (Page::Selected, "Selected", self.selected),
                (Page::Dependencies, "Dependencies", dependencies),
                (Page::Missing, "Missing", self.missing.len()),
                (Page::Unreadable, "Unreadable", self.unreadable.len()),
            ] {
                if page == Page::Unreadable && size == 0 {
                    continue;
                }
                ui.selectable_value(&mut self.page, page, format!("{title} ({size})"));
                if self.page == page {
                    n = size;
                }
                rows = rows.max(size);
            }
        });
        if !self.unreadable.is_empty() {
            ui.label("Unreadable files may have other dependencies.");
        }
        let height = ui
            .text_style_height(&egui::TextStyle::Body)
            .max(ui.text_style_height(&egui::TextStyle::Monospace));
        // Size for the longest list so changing tabs leaves the footer in place.
        let step = height + ui.spacing().item_spacing.y;
        let room = (ui.ctx().content_rect().height() - 240.).clamp(70., 210.);
        let visible = rows.min((room / step) as usize).max(1);
        egui::ScrollArea::vertical()
            .id_salt(("dependency-list", self.page))
            .max_height(visible as f32 * step - ui.spacing().item_spacing.y)
            .auto_shrink([false, false])
            .show_rows(ui, height, n.max(1), |ui, range| {
                if n == 0 {
                    ui.weak(if self.page == Page::Missing {
                        "No missing references"
                    } else {
                        "No dependencies to export"
                    });
                    return;
                }
                for i in range {
                    if self.page == Page::Missing {
                        ui.monospace(&self.missing[i]);
                        continue;
                    }
                    if self.page == Page::Unreadable {
                        ui.monospace(&self.unreadable[i]);
                        continue;
                    }
                    let index = if self.page == Page::Selected { i } else { self.selected + i };
                    let row = &self.rows[index];
                    let file = row.key.to_string();
                    let source = row.source.expect("only real files");
                    let stock = rm.layers().get(source).is_some_and(mg_resman::Layer::is_stock);
                    let game = if stock { " · game" } else { "" };
                    let copy = if row.over.is_some() { " · overridden" } else { "" };
                    let origin = format!("{} (layer {}){game}{copy}", row.layer, source + 1);
                    ui.columns(2, |cols| {
                        cols[0]
                            .add(
                                egui::Label::new(egui::RichText::new(&file).monospace()).truncate(),
                            )
                            .on_hover_text(file);
                        cols[1].add(egui::Label::new(&origin).truncate()).on_hover_text(origin);
                    });
                }
            });
    }
}

pub(super) fn window(app: &mut Moonglow, ctx: &egui::Context) {
    let Some(mut review) = app.browser.dependencies.take() else { return };
    let Some(game) = app.game.as_deref().filter(|_| current_order(app, review.load_order)) else {
        app.log.error(ORDER_CHANGED);
        return;
    };
    let shown = widgets::modal(ctx, "Export with Dependencies").show_foot(ctx, |ui| {
        widgets::fit_min_width(ui, 490.);
        widgets::fit_width(ui, 490.);
        if review.game > 0 {
            ui.check_box(
                &mut review.include_game,
                format!("Include game dependencies ({})", review.game),
            )
            .on_hover_text("Selected game files are always included");
        }
        if review.models {
            ui.check_box(&mut app.browser.models_as_text, "Models as text")
                .on_hover_text("Convert all compiled models in this export to source text");
        }
        review.list(ui, &game.resman);
        let count = format!("{} to export", crate::text::count(review.count(), "file"));
        ((), widgets::Foot::new().note(count).main("Choose Folder…", true).cancel())
    });
    match shown {
        Some(answer) if answer.pressed.main() => {
            review.rows.truncate(review.count());
            export_rows(app, review.rows, Some(review.load_order));
        }
        Some(answer) if answer.pressed.cancelled() => {}
        _ => app.browser.dependencies = Some(review),
    }
}
