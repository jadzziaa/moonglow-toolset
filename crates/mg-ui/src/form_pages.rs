//! A form window's pages (M4's U9; the Creature board): the rail of
//! icons at its left (`mg_uikit::pages::PageRail`, each page named in its
//! tooltip; the owner's ruling of 2 December 2026, "sections: icons
//! always", in place of the list of words at 150 wide) and the room beside
//! it, where the pages stand on one scroll (`mg_uikit::pages::PageScroll`).
//! The blueprint windows, Module Properties and Area Properties.

use egui::{Rect, Ui, UiBuilder, pos2, vec2};
use mg_uikit::pages::{PAGE_RAIL, PageRail, PageScroll};

/// The page's margins left and right (`mg_uikit::pages::PAGE_MARGIN`).
const MARGINS: f32 =
    (mg_uikit::pages::PAGE_MARGIN.left + mg_uikit::pages::PAGE_MARGIN.right) as f32;

/// Whether the pages in a room `body` wide (beside the rail) are laid out
/// narrow: judged on the page's own width inside its margins
/// (`blueprint::NARROW_FORM`).
pub(crate) fn narrow(body: f32) -> bool {
    body - MARGINS < crate::blueprint::NARROW_FORM
}

/// What [`list`] gave: the room for the pages beside the rail, and
/// whether a page was chosen there (to be brought to the top, though it
/// is already the page at the top).
pub(crate) struct Listed {
    pub body: Ui,
    pub chosen: bool,
}

/// The pages' rail at `ui`'s left, named `name` (for a screen reader and
/// the tests: "Pages"), the page at the top `top` (set to the one
/// chosen), marking the pages in view as the scroll kept by `id` last
/// showed them; the rest of `ui` for the pages.
pub(crate) fn list(
    ui: &mut Ui,
    id: egui::Id,
    name: &str,
    pages: &[&str],
    top: &mut usize,
) -> Listed {
    let titles: Vec<String> = pages.iter().map(|p| p.to_string()).collect();
    list_titled(ui, id, name, pages, &titles, top)
}

/// [`list`] with each page shown by its title (a project's name for it),
/// its icon by its page.
pub(crate) fn list_titled(
    ui: &mut Ui,
    id: egui::Id,
    name: &str,
    pages: &[&str],
    titles: &[String],
    top: &mut usize,
) -> Listed {
    let room = ui.available_rect_before_wrap();
    let left = Rect::from_min_size(room.min, vec2(PAGE_RAIL, room.height()));
    let mut list_ui = ui.new_child(UiBuilder::new().id_salt("form-pages-list").max_rect(left));
    let seen = PageScroll::seen(ui.ctx(), id).map(|s| s.pages_in_view).unwrap_or_default();
    let mut rail = PageRail::new(id.with("rail")).name(name).pages_in_view(seen);
    for (p, title) in pages.iter().zip(titles) {
        rail = rail.page(crate::properties_panel::page_icon(p), title.as_str());
    }
    let chosen = rail.show(&mut list_ui, top).changed;
    let right = Rect::from_min_max(pos2(left.right(), room.top()), room.max);
    let body = ui.new_child(
        UiBuilder::new()
            .id_salt("form-pages-body")
            .max_rect(right)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    ui.advance_cursor_after_rect(room);
    Listed { body, chosen }
}

/// The least width of a column of pages side by side, its margins
/// included (M4's U10; the WideCreature board's five columns of 480 in
/// its room beside the Right Dock, the coordinator's ruling).
pub(crate) const PAGE_COLUMN: f32 = 480.0;

/// How many columns of pages a room `body` wide (beside the list) stands
/// side by side: as many of at least [`PAGE_COLUMN`] as fit with the lines
/// between them, where four or more do (at 3440 by 1440 every page of a
/// creature in view at once); else one, a page across the room, its
/// sections in columns of their own (`mg_uikit::form::FormColumns`). (From
/// four: a docked editor up to about 2300 wide keeps a placeable's or a
/// door's model beside its Basic page's fields, which a column has no
/// room for.)
pub(crate) fn page_columns(body: f32) -> usize {
    let line = mg_uikit::pages::PAGE_COLUMN_LINE;
    let fit = ((body + line) / (PAGE_COLUMN + line)).floor() as usize;
    if fit >= 4 { fit } else { 1 }
}

/// The scroll of `pages` kept by `id`, each with its icon and name, in
/// `columns` columns ([`page_columns`]), no more than there are pages; it
/// brings the page asked for to the top where `bring`.
pub(crate) fn scroll(
    id: egui::Id,
    pages: &[&str],
    sideways: bool,
    bring: bool,
    columns: usize,
) -> PageScroll {
    let titles: Vec<String> = pages.iter().map(|p| p.to_string()).collect();
    scroll_titled(id, pages, &titles, sideways, bring, columns)
}

/// [`scroll`] with each page headed by its title (a project's name for
/// it), its icon by its page.
pub(crate) fn scroll_titled(
    id: egui::Id,
    pages: &[&str],
    titles: &[String],
    sideways: bool,
    bring: bool,
    columns: usize,
) -> PageScroll {
    // (No more columns than pages: a waypoint's five in five, not six with
    // one empty; and fewer than four, one page across, as `page_columns`.)
    let columns = match columns.min(pages.len()) {
        n if n >= 4 => n,
        _ => 1,
    };
    let mut scroll =
        PageScroll::new(id).sideways(sideways && columns == 1).bring(bring).columns(columns);
    for (p, title) in pages.iter().zip(titles) {
        scroll = scroll.page(crate::properties_panel::page_icon(p), title.as_str());
    }
    scroll
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The room beside the rail a window `width` wide leaves its pages.
    fn body_at(width: f32) -> f32 {
        let mut body = 0.0;
        let mut h = egui_kittest::Harness::builder()
            .with_context_setup(mg_uikit::FieldLabels::install)
            .with_size(egui::vec2(width + 16.0, 400.0))
            .build_ui(|ui| {
                let mut top = 0;
                let listed =
                    list(ui, egui::Id::unique("t"), "Pages", &["Basic", "Scripts"], &mut top);
                body = listed.body.available_width();
            });
        h.run();
        drop(h);
        body
    }

    /// The rail at every width, narrow or wide (the owner's ruling,
    /// "sections: icons always"): the room beside it the window's less the
    /// rail's 32.
    #[test]
    fn the_rail_stands_at_every_width() {
        for at in [400.0, 578.0, 1000.0, 2000.0] {
            assert_eq!(body_at(at), at - PAGE_RAIL, "the rail at {at}");
        }
    }

    /// A page is laid out narrow by its own width, inside its margins: a
    /// room of 410 beside the list leaves it 382.
    #[test]
    fn narrow_is_judged_inside_the_page_s_margins() {
        assert!(narrow(410.0), "382 inside");
        assert!(!narrow(crate::blueprint::NARROW_FORM + 28.0), "400 inside");
        assert!(narrow(crate::blueprint::NARROW_FORM + 27.0));
    }

    /// Pages stand side by side where four columns of at least 480 fit:
    /// the WideCreature board's room beside its Right Dock, about 2400,
    /// five; today's room at 3440 without one, about 2960, six; under
    /// four, one page across.
    #[test]
    fn pages_stand_side_by_side_where_four_columns_fit() {
        assert_eq!(PAGE_COLUMN, 480.0);
        assert_eq!(page_columns(2408.0), 5, "the board's five");
        assert_eq!(page_columns(2960.0), 6);
        assert_eq!(page_columns(4.0 * 480.0 + 3.0), 4, "four and the lines between them");
        assert_eq!(page_columns(4.0 * 480.0 + 2.0), 1, "under four, one page across");
        assert_eq!(page_columns(1500.0), 1);
    }

    /// The rail marks the pages in view, which with pages side by side
    /// need not follow one another: pages between two in view, themselves
    /// out of view, are not marked (the review's B6).
    #[test]
    fn the_list_marks_the_pages_in_view_not_those_between() {
        use egui_kittest::kittest::Queryable as _;
        let pages = ["Basic", "Statistics", "Appearance", "Classes", "Skills", "Feats"];
        let heights = [100.0, 900.0, 100.0, 100.0, 900.0, 100.0];
        // (The page at the top kept from frame to frame, as a host keeps it.)
        let at = std::rc::Rc::new(std::cell::Cell::new(0));
        let kept = at.clone();
        let mut h = egui_kittest::Harness::builder()
            .with_context_setup(mg_uikit::FieldLabels::install)
            .with_size(egui::vec2(2200.0, 316.0))
            .build_ui(move |ui| {
                mg_uikit::apply(ui.ctx(), mg_uikit::Theme::Dark);
                let id = egui::Id::unique("marks");
                let mut top = kept.get();
                let mut listed = list(ui, id, "Pages", &pages, &mut top);
                scroll(id, &pages, false, listed.chosen, 4).show(
                    &mut listed.body,
                    &mut top,
                    |ui, i| {
                        ui.allocate_exact_size(
                            egui::vec2(10.0, heights[i] - 48.0),
                            egui::Sense::hover(),
                        );
                    },
                );
                kept.set(top);
            });
        h.run();
        h.get_by_label("Skills").click();
        h.run();
        let seen = PageScroll::seen(&h.ctx, egui::Id::unique("marks")).unwrap();
        // (Classes, its column's last, reaches down the view.)
        assert_eq!(seen.pages_in_view, vec![1, 3, 4, 5], "all but Basic and Appearance in view");
        let t = mg_uikit::tokens::Tokens::DARK;
        let marks: Vec<egui::Rect> = (h.output().shapes.iter())
            .filter_map(|c| match &c.shape {
                egui::Shape::Rect(r)
                    if r.fill == t.line_soft && r.rect.width() == mg_uikit::pages::IN_VIEW_MARK =>
                {
                    Some(r.rect)
                }
                _ => None,
            })
            .collect();
        // (At the rail's left edge, level with the page's button.)
        let marked = |n: &str| {
            let button = h.get_by_label(n).rect();
            marks.iter().any(|m| m.right() <= button.left() && m.center().y == button.center().y)
        };
        assert!(marked("Statistics") && marked("Classes"), "those in view marked: {marks:?}");
        assert!(!marked("Appearance"), "Appearance between them, out of view, not marked");
    }

    /// Every list's scroll inside a form's pages keeps the wheel
    /// (`mg_uikit::scrolling::NestedScroll`): no scroll under
    /// `blueprint/`, in Module or Area Properties, Grass or the Variables
    /// page ends in a bare `.show(` or `show_rows(`, but the page's own
    /// scroll in `form_ui`. A new one fails naming its file and line.
    #[test]
    fn every_scroll_inside_a_form_s_pages_keeps_the_wheel() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(src.join("blueprint"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "rs"))
            .collect();
        for f in ["module_props.rs", "area_props.rs", "area_grass.rs", "widgets.rs"] {
            files.push(src.join(f));
        }
        let mut bare = Vec::new();
        let mut seen = 0;
        for path in files {
            let text = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
            // (With `/` on Windows too, as the names below are written.)
            let name = path.strip_prefix(&src).unwrap().display().to_string().replace('\\', "/");
            // (widgets.rs: the Variables page alone; its other scrolls are
            // menus, pickers and dialogs of their own.)
            let (from, to) = match name.as_str() {
                "widgets.rs" => {
                    let at = text.find("fn var_body(").expect("var_body");
                    (at, at + text[at..].find("\n}\n").unwrap())
                }
                _ => (0, text.len()),
            };
            let line = |i: usize| text[..i].matches('\n').count() + 1;
            // (The function a place is in: the last `fn ` before it.)
            let fn_of = |i: usize| {
                let head = text[..i].rfind("fn ")?;
                Some(text[head + 3..].split(['(', '<']).next()?.trim().to_string())
            };
            let mut at = from;
            while let Some(i) = text[at..to].find("ScrollArea::").map(|i| i + at) {
                at = i + 1;
                let rest = &text[i..to];
                let show = [
                    "mg_uikit::show_rows",
                    ".show_rows_nested(",
                    ".show_nested(",
                    ".show_nested_both(",
                ]
                .iter()
                .chain(&[".show(", ".show_rows(", ".show_viewport("])
                .filter_map(|s| rest.find(s).map(|j| (j, *s)))
                .min_by_key(|(j, _)| *j);
                let Some((j, how)) = show else { continue };
                seen += 1;
                let nested = match how {
                    "mg_uikit::show_rows" => rest[j..].starts_with("mg_uikit::show_rows_nested("),
                    h => h.contains("nested"),
                };
                let own = name == "blueprint/mod.rs" && fn_of(i).as_deref() == Some("form_ui");
                if !nested && !own {
                    bare.push(format!("{name}:{} ({how})", line(i + j)));
                }
            }
        }
        assert!(seen >= 25, "the scrolls found: {seen}");
        assert!(bare.is_empty(), "scrolls inside a form's pages handing the wheel on: {bare:?}");
    }
}
