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

    /// How a scroll is shown, read from the source after its
    /// `ScrollArea::` (at `at` in `text`), following a `let` that names
    /// it to where it is shown, and a call it is handed to into the
    /// function of `fns` that shows it: `Some(true)` kept the wheel
    /// (`NestedScroll` or `mg_uikit::show_rows_nested`), `Some(false)`
    /// handed it on (`.show(`, `.show_rows(`, `.show_viewport(` or
    /// `mg_uikit::show_rows`), `None` not found.
    fn shown_nested(text: &str, at: usize, fns: &[(String, String)]) -> Option<(bool, usize)> {
        // The statement it is in: from the last `;`, `{` or `}` before it.
        let stmt = text[..at].rfind([';', '{', '}']).map_or(0, |i| i + 1);
        // Handed to a call within its statement: the call's name.
        if let Some(open) = unmatched_open(&text[stmt..at]).and_then(|i| call_of(text, stmt + i)) {
            return Some((handed_to(text, open, fns)?, open));
        }
        // Shown on its own chain, before its statement's end.
        let end = at + text[at..].find(';')?;
        if let Some(shown) = chain_nested(text, at).filter(|&(_, j)| j < end) {
            return Some(shown);
        }
        // Else named by a `let`, to be shown further on.
        let head = text[stmt..at].trim_start();
        let name = head
            .strip_prefix("let ")
            .map(|h| h.trim_start_matches("mut ").split([' ', '=', ':']).next().unwrap_or(""))
            .filter(|n| !n.is_empty())?;
        uses_nested(text, end, name, fns)
    }

    /// The first show called on the chain that starts at `at`.
    fn chain_nested(text: &str, at: usize) -> Option<(bool, usize)> {
        let rest = &text[at..];
        let shows = [
            (".show_rows_nested(", true),
            (".show_nested(", true),
            (".show_nested_in_column(", true),
            (".show_nested_both(", true),
            (".show(", false),
            (".show_rows(", false),
            (".show_viewport(", false),
        ];
        shows
            .iter()
            .filter_map(|(s, nested)| rest.find(s).map(|j| (j, *nested)))
            .min_by_key(|(j, _)| *j)
            .map(|(j, nested)| (nested, at + j))
    }

    /// Where the scroll named `name` (from `from` on) is first shown or
    /// handed to a call; a builder call on it, or its name set again
    /// from itself, is passed over.
    fn uses_nested(
        text: &str,
        from: usize,
        name: &str,
        fns: &[(String, String)],
    ) -> Option<(bool, usize)> {
        let word = |c: char| c.is_alphanumeric() || c == '_';
        let mut at = from;
        while let Some(i) = text[at..].find(name).map(|i| i + at) {
            at = i + name.len();
            let before = text[..i].chars().next_back().is_some_and(word);
            let after = text[at..].chars().next().is_some_and(word);
            if before || after {
                continue;
            }
            let rest = text[at..].trim_start();
            if rest.starts_with('=') && !rest.starts_with("==") {
                continue;
            }
            if rest.starts_with('.') {
                // (Shown on a chain from it within the statement; else a
                // builder call whose result is named again, passed over.)
                let end = at + text[at..].find(';').unwrap_or(text.len() - at);
                match chain_nested(text, i).filter(|&(_, j)| j < end) {
                    Some(shown) => return Some(shown),
                    None => continue,
                }
            }
            // (Handed to a call; in a `Some(` alone, a pattern: passed over.)
            if let Some(open) = unmatched_open(&text[..i]).and_then(|o| call_of(text, o)) {
                return Some((handed_to(text, open, fns)?, open));
            }
        }
        None
    }

    /// The call whose `(` is at `open`, or, for a `Some(` or a tuple's
    /// `(`, the call it is handed to in turn (`None` where there is none:
    /// a pattern).
    fn call_of(text: &str, open: usize) -> Option<usize> {
        let name = text[..open].rsplit(|c: char| !(c.is_alphanumeric() || c == '_')).next();
        match name {
            Some("Some" | "") => unmatched_open(&text[..open]).and_then(|o| call_of(text, o)),
            _ => Some(open),
        }
    }

    /// The last `(` in `text` not closed after it, within its statement.
    fn unmatched_open(text: &str) -> Option<usize> {
        let mut depth = 0;
        for (i, c) in text.char_indices().rev() {
            match c {
                ')' => depth += 1,
                '(' if depth == 0 => return Some(i),
                '(' => depth -= 1,
                ';' | '{' | '}' => return None,
                _ => {}
            }
        }
        None
    }

    /// Whether the call whose `(` is at `open` keeps the wheel of the
    /// scroll handed to it: `NestedScroll`'s and `mg_uikit::show_rows_nested`
    /// do, `mg_uikit::show_rows` does not; a function of `fns` (name and
    /// body) does where it shows its `ScrollArea` parameter nested.
    fn handed_to(text: &str, open: usize, fns: &[(String, String)]) -> Option<bool> {
        let name =
            text[..open].rsplit(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap_or("");
        match name {
            "show_nested" | "show_nested_in_column" | "show_nested_both" | "show_rows_nested" => {
                Some(true)
            }
            "show_rows" => Some(false),
            _ => {
                let (_, body) = fns.iter().find(|(n, _)| n == name)?;
                // (Its parameter of type `egui::ScrollArea`, or an
                // `Option` of one, by name, in its signature.)
                let signature = &body[..body.find('{')?];
                let ty = signature.find("egui::ScrollArea")?;
                let colon = signature[..ty].rfind(':')?;
                let param = signature[..colon].rsplit([' ', '(', '\n', ',']).next()?;
                uses_nested(body, ty, param, &[]).map(|(nested, _)| nested)
            }
        }
    }

    /// Every list's scroll inside a form's pages and a wizard's pages
    /// keeps the wheel (`mg_uikit::scrolling::NestedScroll`): no scroll
    /// under `blueprint/`, in Module or Area Properties, Grass, the
    /// Variables page, the wizards (Blueprint, Creature, Store, Script and
    /// Area) or Tile Properties is shown with a bare `.show(` or
    /// `show_rows(`, but the pages' own scrolls named in `OWN`. A scroll is
    /// followed from its `ScrollArea::` through a `let` and into a
    /// function it is handed to. A new one fails naming its file and line.
    #[test]
    fn every_scroll_inside_a_form_s_pages_keeps_the_wheel() {
        // The pages' own scrolls, which hold the others: (file, the start
        // of the scroll's line, found once in the file; not a function,
        // which may hold a list's scroll too, as the Store Wizard's does).
        const OWN: [(&str, &str); 6] = [
            ("blueprint/mod.rs", "true => egui::ScrollArea::vertical(),"),
            ("blueprint/mod.rs", "false => egui::ScrollArea::both(),"),
            ("script_wizard.rs", "egui::ScrollArea::vertical().auto_shrink([false, false]).show("),
            ("store_wizard.rs", "egui::ScrollArea::vertical().auto_shrink([false, false]).show("),
            ("wizards.rs", "egui::ScrollArea::vertical().auto_shrink([false, false]).show("),
            ("tile_select.rs", "egui::ScrollArea::vertical().id_salt(\"tile-props-scroll\")"),
        ];
        let mut owns_found = 0;
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(src.join("blueprint"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "rs"))
            .collect();
        for f in [
            "module_props.rs",
            "area_props.rs",
            "area_grass.rs",
            "widgets.rs",
            "blueprint_wizard.rs",
            "creature_wizard.rs",
            "store_wizard.rs",
            "script_wizard.rs",
            "wizards.rs",
            "tile_select.rs",
        ] {
            files.push(src.join(f));
        }
        let read = |path: &std::path::Path| {
            let text = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
            // (With `/` on Windows too, as the names above are written.)
            let name = path.strip_prefix(&src).unwrap().display().to_string().replace('\\', "/");
            (name, text)
        };
        let sources: Vec<(String, String)> = files.iter().map(|p| read(p)).collect();
        // Every function of them and of the list helpers, by name, with
        // its text to the next one (to follow a scroll handed to one).
        let helpers = [read(&src.join("list_keys.rs"))];
        let mut fns = Vec::new();
        for (_, text) in sources.iter().chain(&helpers) {
            let heads: Vec<usize> = text.match_indices("fn ").map(|(i, _)| i).collect();
            for (k, &h) in heads.iter().enumerate() {
                let end = heads.get(k + 1).copied().unwrap_or(text.len());
                let name = text[h + 3..].split(['(', '<']).next().unwrap_or("").trim();
                fns.push((name.to_string(), text[h..end].to_string()));
            }
        }
        let mut bare = Vec::new();
        let mut seen = 0;
        for (name, text) in &sources {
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
            // (The text of the line a place is on, from its first word.)
            let line_text = |i: usize| {
                let start = text[..i].rfind('\n').map_or(0, |n| n + 1);
                let end = text[i..].find('\n').map_or(text.len(), |n| i + n);
                text[start..end].trim_start()
            };
            let mut at = from;
            while let Some(i) = text[at..to].find("ScrollArea::").map(|i| i + at) {
                at = i + 1;
                // (A type named, not a scroll made.)
                if !text[i + "ScrollArea::".len()..].starts_with(char::is_lowercase) {
                    continue;
                }
                seen += 1;
                let own =
                    OWN.iter().any(|&(file, own)| file == name && line_text(i).starts_with(own));
                owns_found += usize::from(own);
                match shown_nested(text, i, &fns) {
                    _ if own => {}
                    Some((true, _)) => {}
                    Some((false, j)) => bare.push(format!("{name}:{}", line(j))),
                    None => bare.push(format!("{name}:{} (not followed to its show)", line(i))),
                }
            }
        }
        assert_eq!(owns_found, OWN.len(), "each page's own scroll found once");
        assert!(seen >= 40, "the scrolls found: {seen}");
        assert!(bare.is_empty(), "scrolls inside a form's pages handing the wheel on: {bare:?}");
    }

    /// The sweep's reading of the source, on made-up lines: a chain, a
    /// scroll named by a `let` and built on, one handed to a function of
    /// the sources, and those that hand the wheel on.
    #[test]
    fn the_scroll_sweep_follows_a_scroll_to_where_it_is_shown() {
        let fns = vec![
            (
                "tree".to_string(),
                "fn tree(ui: &mut Ui, area: egui::ScrollArea) {\n    \
                 let out = NestedScroll::show_nested(area, ui, |ui| {});\n}\n"
                    .to_string(),
            ),
            (
                "listed".to_string(),
                "fn listed(ui: &mut Ui, area: Option<egui::ScrollArea>) {\n    \
                 match area {\n        Some(area) => area.show_nested(ui, f),\n    }\n}\n"
                    .to_string(),
            ),
        ];
        let first = |t: &str| shown_nested(t, t.find("ScrollArea::").unwrap(), &fns).map(|s| s.0);
        let cases = [
            ("{ egui::ScrollArea::vertical().max_height(9.0).show_nested(ui, f); }", Some(true)),
            ("{ egui::ScrollArea::vertical().show(ui, f); }", Some(false)),
            (
                "{ let mut list = egui::ScrollArea::vertical();\n list = list.max_height(9.0);\n \
                 list.show_nested(ui, f); }",
                Some(true),
            ),
            (
                "{ let a = egui::ScrollArea::vertical();\n a.show_rows(ui, 9.0, 3, f); }",
                Some(false),
            ),
            ("{ let area = egui::ScrollArea::vertical();\n tree(ui, area); }", Some(true)),
            (
                "{ let out = mg_uikit::show_rows_nested(egui::ScrollArea::vertical(), ui, 3, f); }",
                Some(true),
            ),
            ("{ mg_uikit::show_rows(egui::ScrollArea::vertical(), ui, 3, f); }", Some(false)),
            ("{ let area = egui::ScrollArea::vertical();\n unknown(ui, area); }", None),
            ("{ let area = egui::ScrollArea::vertical();\n listed(ui, Some(area)); }", Some(true)),
        ];
        for (text, want) in cases {
            assert_eq!(first(text), want, "{text}");
        }
    }
}
