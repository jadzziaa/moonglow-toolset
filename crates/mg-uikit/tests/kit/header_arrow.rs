//! What the area toolbar's consolidation asked of the kit (the owner's
//! ruling on `docs/area-toolbar-proposal.md`, 2026-12-06): a popover
//! unfolded into a header with an arrow joined to its switch, which hangs
//! the rows that the row does not show (named as the popover, opened by
//! the keyboard, closed by Escape); the arrow alone where there is no
//! switch, and none where it would hang nothing; and the unfolded icon
//! toggles as one joined group.

use std::cell::Cell;
use std::rc::Rc;

use egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use mg_uikit::header::{self, EditorHeader, Item, Place};
use mg_uikit::metrics::ICON_BUTTON;
use mg_uikit::popover::{ARROW_WIDTH, JOIN_SEAM, JoinedAt, PopCheck, Popover};
use mg_uikit::{Icon, KitButton};

use crate::common::harness;

const H: &str = "Arrow header";

fn place(h: &Harness<'_>, name: &str) -> Option<Place> {
    header::places(&h.ctx, H).iter().find(|(n, _)| n == name).map(|(_, p)| *p)
}

fn open(h: &Harness<'_>) -> Option<String> {
    header::records(&h.ctx, H).into_iter().next().and_then(|r| r.open)
}

/// The values of the overlays-like popover's rows, kept across frames.
#[derive(Default)]
struct Values {
    shown: bool,
    grid: bool,
    squares: bool,
    minimap: bool,
    ground: bool,
    objects: bool,
    ranges: bool,
}

/// What each test's popover is made with.
#[derive(Clone, Copy)]
struct Shape {
    /// With the master switch.
    switch: bool,
    /// With the arrow.
    arrow: bool,
    /// With the rows only the arrow would hang.
    rest: bool,
    /// Its icons joined.
    join: bool,
}

/// A header with an Overlays-like popover unfolded into it: the switch,
/// Grid (a check row folded, a part of the caller's unfolded, joined),
/// a Subdivide-like check folded only, Minimap an icon toggle, the two
/// walkmesh rows folded only after a separator, and Sound ranges after a
/// separator folded only (none of them on the row).
fn overlays_like(
    shape: Rc<Cell<Shape>>,
    values: Rc<std::cell::RefCell<Values>>,
) -> Harness<'static> {
    harness(vec2(900.0, 400.0), move |ui| {
        let s = shape.get();
        let mut v = values.borrow_mut();
        let Values { shown, grid, squares, minimap, ground, objects, ranges } = &mut *v;
        let mut pop = Popover::new("Overlays").title(Some(Icon::Overlays), "Overlays");
        if s.switch {
            pop = pop.switch(shown, "Show overlays").switch_tip("Overlays: show or hide all");
        }
        if s.arrow {
            pop = pop.unfolded_arrow("Overlay settings");
        }
        if s.join {
            pop = pop.join_unfolded();
        }
        let grid_on = *grid;
        pop = pop.check(PopCheck::new(grid, "Grid")).folded_only();
        if s.rest {
            pop = pop.check(PopCheck::new(squares, "Subdivide")).folded_only();
        }
        pop = pop.unfolded_only_joined("Grid", move |ui, at: JoinedAt| {
            let b = KitButton::new(Some(Icon::Grid), "Grid").toggle(grid_on).icon_only(true);
            let _ = ui.add(at.on(b));
        });
        pop = pop.check(PopCheck::new(minimap, "Minimap").unfolded_icon(Icon::Minimap));
        if s.rest {
            pop = pop
                .separator()
                .folded_only()
                .check(PopCheck::new(ground, "Ground walkmesh"))
                .folded_only()
                .check(PopCheck::new(objects, "Object walkmeshes"))
                .folded_only();
        }
        let row = PopCheck::new(ranges, "Sound ranges").unfolded_icon(Icon::Speaker);
        pop = pop.separator().folded_only().check(row.unfolded_tip("Sound ranges: circles"));
        let item = Item::popover(Some(Icon::Overlays), pop).unfolds();
        let _ = EditorHeader::new(H).right(item).show(ui);
    })
}

fn shaped(shape: Shape) -> (Harness<'static>, Rc<Cell<Shape>>, Rc<std::cell::RefCell<Values>>) {
    let shape = Rc::new(Cell::new(shape));
    let values = Rc::new(std::cell::RefCell::new(Values { shown: true, ..Values::default() }));
    let mut h = overlays_like(shape.clone(), values.clone());
    h.run();
    (h, shape, values)
}

const FULL: Shape = Shape { switch: true, arrow: true, rest: true, join: true };

/// The arrow is joined to the switch (a 1 px seam, 16 px wide), named as
/// the popover, a button; clicked, it hangs the rows that the row does
/// not show (Subdivide and the walkmeshes, not Grid's check row, which
/// the Grid part stands for, nor Minimap or Sound ranges), under its
/// title, and a row changes its value; Escape closes it.
#[test]
fn the_arrow_hangs_the_rows_the_row_does_not_show() {
    let (mut h, _, values) = shaped(FULL);
    assert_eq!(place(&h, "Overlays"), Some(Place::Unfolded));
    let switch = h.get_by_label(H).get_by_label("Show overlays").rect();
    let arrow = h.get_by_label(H).get_by_label("Overlays");
    assert_eq!(arrow.accesskit_node().role(), egui::accesskit::Role::Button);
    let a = arrow.rect();
    assert_eq!(a.width(), ARROW_WIDTH, "{a:?}");
    assert!((a.left() - switch.right() - JOIN_SEAM).abs() < 0.01, "joined: {switch:?} {a:?}");
    arrow.click();
    h.run();
    assert_eq!(open(&h).as_deref(), Some("Overlays"));
    let hung: Vec<String> = ["Subdivide", "Ground walkmesh", "Object walkmeshes"]
        .into_iter()
        .filter(|n| h.query_by_label(n).is_some())
        .map(String::from)
        .collect();
    assert_eq!(hung, ["Subdivide", "Ground walkmesh", "Object walkmeshes"]);
    // (Grid, Minimap and Sound ranges are the row's: once each, there.)
    for name in ["Grid", "Minimap", "Sound ranges"] {
        assert_eq!(h.query_all_by_label(name).count(), 1, "{name} once, on the row");
    }
    let expanded = h.get_by_label(H).get_by_label("Overlays").accesskit_node().data().is_expanded();
    assert_eq!(expanded, Some(true), "the arrow says it is open");
    h.get_by_label("Object walkmeshes").click();
    h.run();
    assert!(values.borrow().objects, "a row of the arrow's changes its value");
    assert_eq!(open(&h).as_deref(), Some("Overlays"), "a check row leaves it open");
    h.key_press(egui::Key::Escape);
    h.run();
    assert_eq!(open(&h), None, "Escape closes it");
    assert!(h.query_by_label("Object walkmeshes").is_none());
}

/// The arrow opens by the keyboard as a header's popover does: the focus
/// on it, Enter hangs its rows and gives the first the focus.
#[test]
fn the_arrow_opens_by_the_keyboard() {
    let (mut h, _, _) = shaped(FULL);
    h.get_by_label(H).get_by_label("Overlays").focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    h.run();
    assert_eq!(open(&h).as_deref(), Some("Overlays"));
    assert!(h.get_by_label("Subdivide").accesskit_node().is_focused(), "the focus went in");
    h.key_press(egui::Key::Escape);
    h.run();
    assert_eq!(open(&h), None);
}

/// While the switch is off, the arrow's rows are drawn and said disabled,
/// their values kept.
#[test]
fn the_arrow_s_rows_follow_the_switch() {
    let (mut h, _, values) = shaped(FULL);
    values.borrow_mut().shown = false;
    values.borrow_mut().ground = true;
    h.run();
    h.get_by_label(H).get_by_label("Overlays").click();
    h.run();
    let ground = h.get_by_label("Ground walkmesh").accesskit_node();
    assert!(ground.is_disabled(), "grayed with the switch off");
    assert_eq!(ground.toggled(), Some(egui::accesskit::Toggled::True), "its value kept");
}

/// No arrow without the call, and none where it would hang nothing (the
/// rows it would hang hidden): the row is as it was, the arrow's width
/// and seam none of it.
#[test]
fn no_arrow_where_none_is_asked_or_it_would_hang_nothing() {
    let (mut h, shape, _) = shaped(Shape { arrow: false, ..FULL });
    let without = h.get_by_label(H).get_by_label("Show overlays").rect();
    assert!(h.get_by_label(H).query_by_label("Overlays").is_none(), "no arrow asked");
    let row_without = header::records(&h.ctx, H)[0].places.clone();
    shape.set(Shape { rest: false, ..FULL });
    h.run();
    assert!(h.get_by_label(H).query_by_label("Overlays").is_none(), "nothing to hang");
    assert_eq!(h.get_by_label(H).get_by_label("Show overlays").rect(), without);
    assert_eq!(header::records(&h.ctx, H)[0].places, row_without);
}

/// Without a switch the arrow stands alone, the title's icon and a
/// chevron (36 px, the compact header's popover button), named as the
/// popover, and opens the same rows.
#[test]
fn without_a_switch_the_arrow_is_an_icon_and_a_chevron() {
    let (mut h, _, _) = shaped(Shape { switch: false, ..FULL });
    let arrow = h.get_by_label(H).get_by_label("Overlays");
    let width = arrow.rect().width();
    assert!((width - 36.0).abs() < 0.5, "an icon and a chevron: {width}");
    arrow.click();
    h.run();
    h.get_by_label("Ground walkmesh");
}

/// The unfolded icon toggles stand joined: 1 px between Grid (a part of
/// the caller's), Minimap and Sound ranges (check rows, Sound ranges
/// across a separator shown only folded), 4 px after the arrow; without
/// `join_unfolded`, 4 px between each. An icon toggle's tooltip is its
/// unfolded one.
#[test]
fn the_unfolded_icons_stand_joined() {
    let (mut h, shape, _) = shaped(FULL);
    let rect = |h: &Harness<'_>, n: &str| h.get_by_label(H).get_by_label(n).rect();
    let (arrow, grid, minimap, ranges) =
        (rect(&h, "Overlays"), rect(&h, "Grid"), rect(&h, "Minimap"), rect(&h, "Sound ranges"));
    for r in [grid, minimap, ranges] {
        assert_eq!(r.width(), ICON_BUTTON, "an icon: {r:?}");
    }
    assert!((grid.left() - arrow.right() - 4.0).abs() < 0.01, "a gap after the arrow");
    assert!((minimap.left() - grid.right() - JOIN_SEAM).abs() < 0.01, "{grid:?} {minimap:?}");
    assert!((ranges.left() - minimap.right() - JOIN_SEAM).abs() < 0.01, "{minimap:?} {ranges:?}");
    shape.set(Shape { join: false, ..FULL });
    h.run();
    let (grid, minimap) = (rect(&h, "Grid"), rect(&h, "Minimap"));
    assert!((minimap.left() - grid.right() - 4.0).abs() < 0.01, "apart: {grid:?} {minimap:?}");
    // (The unfolded tip, not the row's.)
    h.get_by_label(H).get_by_label("Sound ranges").hover();
    for _ in 0..60 {
        h.step();
    }
    assert!(h.query_by_label_contains("Sound ranges: circles").is_some(), "its unfolded tip");
}

/// A popover drawn unfolded by itself (`Popover::show_unfolded`, no
/// header): its arrow opens and closes what it hangs.
#[test]
fn an_unfolded_popover_alone_opens_its_arrow() {
    let mut values = (true, false, false);
    let mut h = harness(vec2(700.0, 400.0), move |ui| {
        let (shown, grid, squares) = &mut values;
        let _ = Popover::new("Alone")
            .title(Some(Icon::Overlays), "Alone")
            .switch(shown, "Show all")
            .unfolded_arrow("More")
            .check(PopCheck::new(grid, "Grid").icon(Icon::Grid))
            .check(PopCheck::new(squares, "Squares"))
            .folded_only()
            .show_unfolded(ui);
    });
    h.run();
    assert!(h.query_by_label("Squares").is_none());
    h.get_by_label("Alone").click();
    h.run();
    h.get_by_label("Squares");
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.query_by_label("Squares").is_none(), "Escape closes it");
}

/// A row marked `hung_only` is hung where the popover hangs from its own
/// button, but neither on the row nor under its unfolded arrow (the area
/// header's kinds of shadows under Lighting, which the wide row's Shadows
/// split button hangs itself, BR91); a `folded_only` row beside it is the
/// arrow's.
#[test]
fn a_hung_only_row_is_not_the_arrows() {
    let unfolds = Rc::new(Cell::new(true));
    let u = unfolds.clone();
    let mut values = (true, false, false);
    let mut h = harness(vec2(900.0, 400.0), move |ui| {
        let (shown, kinds, fade) = &mut values;
        let pop = Popover::new("Lit")
            .title(Some(Icon::Overlays), "Lit")
            .switch(shown, "Use lit")
            .unfolded_arrow("More")
            .check(PopCheck::new(kinds, "Kinds"))
            .hung_only()
            .check(PopCheck::new(fade, "Fade"))
            .folded_only();
        let item = Item::popover(Some(Icon::Overlays), pop);
        let item = if u.get() { item.unfolds() } else { item };
        let _ = EditorHeader::new(H).right(item).show(ui);
    });
    h.run();
    assert_eq!(place(&h, "Lit"), Some(Place::Unfolded));
    h.get_by_label(H).get_by_label("Lit").click();
    h.run();
    assert!(h.query_by_label("Fade").is_some(), "the folded-only row is the arrow's");
    assert!(h.query_by_label("Kinds").is_none(), "the hung-only row is not");
    h.key_press(egui::Key::Escape);
    h.run();
    // Hung from its own button: both.
    unfolds.set(false);
    h.run();
    assert_eq!(place(&h, "Lit"), Some(Place::Row));
    h.get_by_label(H).get_by_label("Lit").click();
    h.run();
    assert!(h.query_by_label("Kinds").is_some() && h.query_by_label("Fade").is_some());
}
