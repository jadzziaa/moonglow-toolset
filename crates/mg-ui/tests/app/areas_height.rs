//! The Areas group's height in the Module panel (builders' request of
//! 2026-11-24, amending ruling 10): the handle along the well's foot
//! drags it shorter or taller in whole rows, never taller than the fitted
//! well (the groups under it in sight, one scroll bar: the owner's report
//! on 5.7.0), kept in the settings from run to run; Open Out on the
//! group's menu lays the areas out in the tree, which alone scrolls, as
//! before 5.1; Fit fits the well again; a double click on the handle
//! hides the groups under the areas (the owner's ruling on 5.7.0's
//! fixes). With modules of empty areas made for the test: no game needed.

use mg_ui::{AreasHeight, TreeAt};

use crate::common::*;
use crate::module_panel::{areas, group, in_well, n_areas, view_bottom, well, well_rows, wheel};

/// The handle's name ([`mg_ui`]'s `tree::WELL_HANDLE`).
const HANDLE: &str = "Resize the Areas Group";

/// A module of `n` areas (`area_000`...) and 40 scripts open in a window
/// `width` by `height`, with `settings` (a run's before, for a restart).
fn many(
    name: &str,
    n: usize,
    (width, height): (f32, f32),
    settings: Option<mg_ui::Settings>,
) -> Harness<'static, Moonglow> {
    let mut app = app_with(Vec::new());
    match settings {
        Some(s) => app.settings = s,
        // (Fitted, for the tests of the well: opened out is the default.)
        None => app.settings.areas_height = AreasHeight::Fit,
    }
    app.settings.no_last_area = true;
    app.open_module(&n_areas(name, n));
    let mut h = harness(app, width, height);
    settle(&mut h);
    // (The builder unfolds the Left Dock where the width folds it: M3 T14.)
    unfold_left_dock(&mut h);
    h
}

/// The handle along the well's foot, where it is drawn.
fn handle(h: &Harness<'_, Moonglow>) -> Option<egui::Rect> {
    h.query_by_label(HANDLE).map(|n| n.rect())
}

/// The handle dragged `rows` rows down (up where fewer than none), from
/// a point a little off its line (where it was taken stays under the
/// pointer), by small steps.
fn drag_handle(h: &mut Harness<'_, Moonglow>, rows: f32) {
    let at = handle(h).expect("the handle drawn").center() + egui::vec2(0.0, 1.0);
    drag(h, at, at + egui::vec2(0.0, rows * mg_uikit::metrics::ROW_HEIGHT));
    settle(h);
}

/// The Areas group's menu's Areas Group Height › `choice`.
fn choose(h: &mut Harness<'_, Moonglow>, choice: &str) {
    group(h, "Areas").click_secondary();
    settle(h);
    open_submenu(h, "Areas Group Height");
    popup_item(h, choice).click();
    settle(h);
}

/// The handle dragged up three and a half rows makes the well three rows
/// shorter (whole rows), down again as far as the fitted well and no
/// farther (the groups under it in sight), up to its least, five rows,
/// however far; the height dragged to is the settings', and a window
/// started anew with them (and the settings written and read back) shows
/// the well so.
#[test]
fn dragging_the_well_s_foot_sizes_it_in_whole_rows_kept_after_a_restart() {
    let mut h = many("ui-areas-height-drag", 200, (1000.0, 800.0), None);
    let fit = well_rows(&h);
    assert!(fit > 8.0, "fitted: {fit} rows");
    assert_eq!(h.state().settings.areas_height, AreasHeight::Fit);
    // The handle along the foot, its line across the pane: a tip, the
    // resize cursor.
    let at = handle(&h).expect("the handle drawn");
    assert!((at.center().y - group(&h, "Conversations").rect().top()).abs() < 0.5, "{at:?}");
    let tip = tip_at(&mut h, at);
    assert!(tip.as_deref().is_some_and(|t| t.contains("Drag to resize")), "{tip:?}");
    drag_handle(&mut h, -3.4);
    assert_eq!(well_rows(&h), fit - 3.0, "three rows shorter");
    let shorter = AreasHeight::Rows((fit - 3.0) as u16);
    assert_eq!(h.state().settings.areas_height, shorter);
    // Down again: no taller than fitted, every group in sight.
    drag_handle(&mut h, 10.0);
    assert_eq!(well_rows(&h), fit, "stopped at the fitted well");
    let last = group(&h, "Journal and Factions").rect();
    assert!(last.bottom() <= view_bottom(&h) + 0.5, "the groups in sight: {last:?}");
    drag_handle(&mut h, -3.4);
    assert_eq!(h.state().settings.areas_height, shorter);
    // Kept: a window started anew with these settings, and with them
    // written and read back.
    let settings = h.state().settings.clone();
    let (read, unread) = mg_ui::Settings::read_fields(&settings.saved_text()).unwrap();
    assert!(unread.is_empty(), "{unread:?}");
    assert_eq!(read.areas_height, shorter, "written and read");
    drop(h);
    let mut h = many("ui-areas-height-drag-2", 200, (1000.0, 800.0), Some(read));
    assert_eq!(well_rows(&h), fit - 3.0, "after a restart");
    // Up past its least: five rows.
    drag_handle(&mut h, -18.0);
    assert_eq!(well_rows(&h), 5.0, "no fewer than five rows");
    assert_eq!(h.state().settings.areas_height, AreasHeight::Rows(5));
    // Wheeled, it scrolls in itself, the groups staying.
    let first = areas(&h)[0].to_string();
    let groups = group(&h, "Conversations").rect();
    let at = h.get_by_label(&first).rect().center();
    wheel(&mut h, at, -100.0, 3);
    assert!(!in_well(&h, &first), "the well scrolled");
    assert_eq!(group(&h, "Conversations").rect(), groups);
}

/// The menu's Fit fits the well again, as its Open Out opens the areas
/// out, as View › Reset Layout does.
#[test]
fn fit_on_the_menu_fits_the_well_again() {
    let mut h = many("ui-areas-height-fit", 200, (1000.0, 800.0), None);
    let fit = well_rows(&h);
    h.state_mut().settings.areas_height = AreasHeight::Rows(7);
    settle(&mut h);
    assert_eq!(well_rows(&h), 7.0);
    choose(&mut h, "Fit");
    assert_eq!(h.state().settings.areas_height, AreasHeight::Fit);
    assert_eq!(well_rows(&h), fit, "fitted again");
    // The menu: Open Out, then Fit.
    choose(&mut h, "Open Out");
    assert_eq!(h.state().settings.areas_height, AreasHeight::Open);
    choose(&mut h, "Fit");
    assert_eq!(h.state().settings.areas_height, AreasHeight::Fit);
    assert_eq!(well_rows(&h), fit);
    // The height dragged to is on the menu, chosen.
    h.state_mut().settings.areas_height = AreasHeight::Rows(9);
    settle(&mut h);
    group(&h, "Areas").click_secondary();
    settle(&mut h);
    open_submenu(&mut h, "Areas Group Height");
    let dragged = popup_item(&h, "As Dragged (9 Rows)");
    assert_eq!(dragged.accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    // View › Reset Layout goes to the default, opened out.
    menu_command(&mut h, "View", "Reset Layout");
    settle(&mut h);
    assert_eq!(h.state().settings.areas_height, AreasHeight::Open, "Reset Layout");
}

/// Opened out (Open Out on the Areas group's menu), there is no well:
/// every area is a row of the tree, which alone scrolls (one view: the
/// wheel over the areas moves the whole tree, Module Properties too);
/// an area far down brought into view (a tab chosen) is in the tree's
/// view; End over the tree goes to its end, the groups under every area;
/// Up from Conversations goes to the last area, in sight. It stays opened
/// out as areas are added.
#[test]
fn opened_out_the_areas_are_the_tree_s_rows_and_it_alone_scrolls() {
    let mut h = many("ui-areas-height-open", 300, (1000.0, 800.0), None);
    choose(&mut h, "Open Out");
    assert_eq!(h.state().settings.areas_height, AreasHeight::Open);
    let all = areas(&h);
    // The groups under the areas, out of sight; the handle too.
    let conversations = group(&h, "Conversations").rect();
    assert!(conversations.top() > view_bottom(&h), "below every area: {conversations:?}");
    assert!(handle(&h).is_none(), "the handle out of sight under the last area");
    // The wheel over an area's row moves the tree.
    let top = |h: &Harness<'_, Moonglow>| tree_row(h, "Module Properties").rect().top();
    let was = top(&h);
    let at = h.get_by_label(&all[3].to_string()).rect().center();
    wheel(&mut h, at, -200.0, 3);
    assert!(top(&h) < was - 300.0, "the tree scrolled: {} from {was}", top(&h));
    // An area far down brought into view, by the tree's scroll.
    let far = all[250];
    h.state_mut().tree_reveal = Some((ResKey::new(far, ResType::ARE), false));
    settle(&mut h);
    let row = h.get_by_label(&far.to_string()).rect();
    assert!(row.top() >= 0.0 && row.bottom() <= view_bottom(&h) + 0.5, "{row:?}");
    // End over the tree: its end, the groups under the last area.
    h.hover_at(row.center());
    h.run_steps(2);
    h.key_press(egui::Key::End);
    h.run_steps(2);
    settle(&mut h);
    let last = h.get_by_label(&all[all.len() - 1].to_string()).rect();
    let conversations = group(&h, "Conversations").rect();
    assert!(last.bottom() <= conversations.top() + 0.5, "{last:?} {conversations:?}");
    let journal = group(&h, "Journal and Factions").rect();
    assert!(journal.bottom() <= view_bottom(&h) + 0.5, "at the tree's end: {journal:?}");
    // The handle under the last area, over Conversations' row.
    let foot = handle(&h).expect("the handle under the last area");
    assert!((foot.center().y - conversations.top()).abs() < 0.5, "{foot:?}");
    // The keys: Up from Conversations to the last area, in sight.
    group(&h, "Conversations").click();
    settle(&mut h);
    h.key_press(egui::Key::ArrowUp);
    h.run_steps(2);
    settle(&mut h);
    let last_key = ResKey::new(all[all.len() - 1], ResType::ARE);
    assert_eq!(h.state().tree_cursor, Some(TreeAt::Resource(last_key)));
    let last = h.get_by_label(&all[all.len() - 1].to_string()).rect();
    assert!(last.bottom() <= view_bottom(&h) + 0.5, "{last:?}");
    // A name typed goes to its row, in sight; Home to the tree's top.
    h.event(egui::Event::Text("area_04".into()));
    h.run_steps(2);
    settle(&mut h);
    let typed = ResKey::new(all[40], ResType::ARE);
    assert_eq!(h.state().tree_cursor, Some(TreeAt::Resource(typed)), "typed to area_040");
    let row = h.get_by_label(&all[40].to_string()).rect();
    assert!(row.top() >= 0.0 && row.bottom() <= view_bottom(&h) + 0.5, "{row:?}");
    h.key_press(egui::Key::Home);
    h.run_steps(2);
    settle(&mut h);
    assert_eq!(h.state().tree_cursor, Some(TreeAt::Group("Areas")), "Home");
    let areas_row = group(&h, "Areas").rect();
    assert!(areas_row.top() >= 0.0 && top(&h) > was - 300.0, "at the tree's top: {areas_row:?}");
    // Kept opened out, with more areas.
    let settings = h.state().settings.clone();
    drop(h);
    let h = many("ui-areas-height-open-2", 400, (1000.0, 800.0), Some(settings));
    assert_eq!(h.state().settings.areas_height, AreasHeight::Open);
    let conversations = group(&h, "Conversations").rect();
    assert!(conversations.top() > view_bottom(&h), "still opened out: {conversations:?}");
}

/// The handle dragged far down (the owner's report on 5.7.0: it went on
/// past the tree's end, pushing the groups out of sight under a second
/// scroll bar) stops at the fitted well, held there however far the
/// pointer goes; held still, the frame settles; let go, it is still a
/// well, the groups under it in sight. Twelve areas, fewer than the fitted
/// well would show: it stops at all twelve, not opened out.
#[test]
fn dragged_down_the_well_stops_at_the_fitted_height() {
    let mut h = many("ui-areas-height-past", 200, (1000.0, 800.0), None);
    let fit = well_rows(&h);
    let at = handle(&h).expect("the handle").center() + egui::vec2(0.0, 1.0);
    let row = mg_uikit::metrics::ROW_HEIGHT;
    h.hover_at(at);
    h.run_steps(2);
    press(&h, at, true, egui::Modifiers::NONE);
    h.run_steps(2);
    for i in 1..=40 {
        h.hover_at(at + egui::vec2(0.0, i as f32 * row));
        h.run_steps(2);
    }
    // (Held still: settles.)
    settle(&mut h);
    assert_eq!(well_rows(&h), fit, "held at the fitted well");
    let conversations = group(&h, "Conversations").rect();
    let foot = handle(&h).expect("the handle, at the well's foot").center().y;
    assert!((foot - conversations.top()).abs() < 0.5, "{foot} {conversations:?}");
    let end = at + egui::vec2(0.0, 40.0 * row);
    press(&h, end, false, egui::Modifiers::NONE);
    settle(&mut h);
    assert_ne!(h.state().settings.areas_height, AreasHeight::Open, "not opened out");
    assert_eq!(well_rows(&h), fit);
    let last = group(&h, "Journal and Factions").rect();
    assert!(last.bottom() <= view_bottom(&h) + 0.5, "the groups in sight: {last:?}");
    // Twelve areas, the well six rows: dragged down past them, all twelve.
    let mut h = many("ui-areas-height-twelve", 12, (1000.0, 800.0), None);
    h.state_mut().settings.areas_height = AreasHeight::Rows(6);
    settle(&mut h);
    assert_eq!(well_rows(&h), 6.0);
    drag_handle(&mut h, 10.0);
    assert_eq!(h.state().settings.areas_height, AreasHeight::Rows(12));
    let rows = well(&h);
    assert_eq!((rows.end() - rows.start()) / row, 12.0, "every area");
}

/// Opened out is the default, of an installation made new and of a
/// settings file without the key (where Fit, the default before, was not
/// written), and Fit is kept once chosen.
#[test]
fn opened_out_is_the_default_and_fit_is_kept() {
    let (read, _) = mg_ui::Settings::read_fields("()").unwrap();
    assert_eq!(read.areas_height, AreasHeight::Open, "a file without it");
    let mut h = many("ui-areas-height-default", 200, (1000.0, 800.0), Some(read));
    let conversations = group(&h, "Conversations").rect();
    assert!(conversations.top() > view_bottom(&h), "below every area: {conversations:?}");
    choose(&mut h, "Fit");
    let text = h.state().settings.saved_text();
    let (read, unread) = mg_ui::Settings::read_fields(&text).unwrap();
    assert!(unread.is_empty() && read.areas_height == AreasHeight::Fit, "{text}");
    drop(h);
    let h = many("ui-areas-height-default-2", 200, (1000.0, 800.0), Some(read));
    let journal = group(&h, "Journal and Factions").rect();
    assert!(journal.bottom() <= view_bottom(&h) + 0.5, "fitted after a restart: {journal:?}");
}

/// The handle's right click has the group's heights and Hide Other
/// Groups, in the well, opened out (its line under the last area) and
/// with the groups hidden; its tip names Open Out, and Fit while opened
/// out. The press moves nothing.
#[test]
fn the_handle_s_menu_has_the_heights_and_hide_other_groups() {
    let mut h = many("ui-areas-height-menu", 200, (1000.0, 800.0), None);
    let menu = |h: &mut Harness<'_, Moonglow>, choice: &str| {
        let at = handle(h).expect("the handle").center();
        h.hover_at(at);
        h.run_steps(2);
        h.get_by_label(HANDLE).click_secondary();
        settle(h);
        for row in ["Fit", "Open Out", "Hide Other Groups"] {
            popup_item(h, row);
        }
        popup_item(h, choice).click();
        settle(h);
    };
    let grip = handle(&h).expect("the handle");
    let tip = tip_at(&mut h, grip);
    assert!(tip.as_deref().is_some_and(|t| t.ends_with("right-click for Open Out.")), "{tip:?}");
    h.state_mut().settings.areas_height = AreasHeight::Rows(9);
    settle(&mut h);
    menu(&mut h, "As Dragged (9 Rows)");
    assert_eq!(h.state().settings.areas_height, AreasHeight::Rows(9));
    menu(&mut h, "Fit");
    assert_eq!(h.state().settings.areas_height, AreasHeight::Fit);
    menu(&mut h, "Open Out");
    assert_eq!(h.state().settings.areas_height, AreasHeight::Open);
    // The tree scrolled to its end, the handle under the last area.
    let over = group(&h, "Areas").rect().center();
    h.hover_at(over);
    h.run_steps(2);
    h.key_press(egui::Key::End);
    h.run_steps(2);
    settle(&mut h);
    let grip = handle(&h).expect("the handle under the last area");
    let tip = tip_at(&mut h, grip);
    assert!(tip.as_deref().is_some_and(|t| t.ends_with("right-click for Fit.")), "{tip:?}");
    menu(&mut h, "Fit");
    assert_eq!(h.state().settings.areas_height, AreasHeight::Fit, "back from Open Out");
    // A height dragged to: the tip and the menu there lead back.
    drag_handle(&mut h, -1.0);
    assert!(matches!(h.state().settings.areas_height, AreasHeight::Rows(_)), "dragged");
    let grip = handle(&h).expect("the handle in sight");
    let tip = tip_at(&mut h, grip);
    assert!(tip.as_deref().is_some_and(|t| t.ends_with("right-click for Open Out.")), "{tip:?}");
    menu(&mut h, "Open Out");
    assert_eq!(h.state().settings.areas_height, AreasHeight::Open, "back from a drag");
    choose(&mut h, "Fit");
    menu(&mut h, "Hide Other Groups");
    assert!(h.state().settings.areas_alone);
    menu(&mut h, "Hide Other Groups");
    assert!(!h.state().settings.areas_alone, "from the bar at the foot");
}

/// Opened out, a drag on the handle does nothing (the owner's ruling): the
/// setting and the list stay as they are, and nothing says it can be
/// dragged (no resize cursor, no word of it in the tip, not lit); its
/// double click and its right click work as ever. Fitted, it is dragged.
#[test]
fn the_handle_is_not_dragged_while_the_areas_are_opened_out() {
    let mut h = many("ui-areas-height-open-drag", 200, (1000.0, 800.0), None);
    let cursor = |h: &mut Harness<'_, Moonglow>| {
        let at = handle(h).expect("the handle in sight").center();
        h.hover_at(at);
        h.run_steps(2);
        h.output().platform_output.cursor_icon
    };
    assert_eq!(cursor(&mut h), egui::CursorIcon::ResizeVertical, "fitted");
    let tip = |h: &mut Harness<'_, Moonglow>| {
        let at = handle(h).expect("the handle in sight");
        tip_at(h, at).expect("a tip")
    };
    assert!(tip(&mut h).contains("Drag to resize"), "fitted");
    choose(&mut h, "Open Out");
    let over = group(&h, "Areas").rect().center();
    h.hover_at(over);
    h.run_steps(2);
    h.key_press(egui::Key::End);
    h.run_steps(2);
    settle(&mut h);
    assert_eq!(cursor(&mut h), egui::CursorIcon::Default, "opened out");
    let said = tip(&mut h);
    assert!(!said.contains("Drag") && said.starts_with("Double-click to hide"), "{said}");
    let rows = |h: &Harness<'_, Moonglow>| {
        let last = areas(h).last().unwrap().to_string();
        (h.get_by_label(&last).rect(), group(h, "Conversations").rect(), handle(h))
    };
    let before = rows(&h);
    for by in [-1.0, -12.0, 3.0] {
        drag_handle(&mut h, by);
        assert_eq!(h.state().settings.areas_height, AreasHeight::Open, "dragged by {by}");
        assert_eq!(rows(&h), before, "dragged by {by}");
    }
    // Its double click hides the groups, and shows them again.
    let at = handle(&h).unwrap().center();
    double_click_now(&mut h, at);
    settle(&mut h);
    assert!(h.state().settings.areas_alone);
    let at = handle(&h).expect("the bar").center();
    double_click_now(&mut h, at);
    settle(&mut h);
    assert!(!h.state().settings.areas_alone);
    // Fitted again, a drag makes the well shorter.
    choose(&mut h, "Fit");
    let fit = well_rows(&h);
    drag_handle(&mut h, -2.0);
    assert_eq!(h.state().settings.areas_height, AreasHeight::Rows(fit as u16 - 2));
}

/// With the groups hidden, the areas opened out are fitted, the bar at
/// the panel's foot and the tree not scrolling; shown again, they are
/// opened out (the setting stays).
#[test]
fn hidden_groups_fit_the_areas_opened_out_and_bring_them_back() {
    let mut h = many("ui-areas-alone-open", 300, (1000.0, 800.0), None);
    h.state_mut().settings.areas_height = AreasHeight::Open;
    h.state_mut().settings.areas_alone = true;
    settle(&mut h);
    let row = mg_uikit::metrics::ROW_HEIGHT;
    let bar = handle(&h).expect("the bar in sight");
    assert!(view_bottom(&h) - bar.center().y < row, "at the foot: {bar:?}");
    let top = |h: &Harness<'_, Moonglow>| tree_row(h, "Module Properties").rect().top();
    let was = top(&h);
    let over = h.get_by_label(&areas(&h)[3].to_string()).rect().center();
    wheel(&mut h, over, -200.0, 3);
    assert_eq!(top(&h), was, "the tree stays");
    assert_eq!(h.state().settings.areas_height, AreasHeight::Open, "the setting stays");
    double_click_now(&mut h, bar.center());
    settle(&mut h);
    assert!(!h.state().settings.areas_alone);
    assert_eq!(h.state().settings.areas_height, AreasHeight::Open);
    let conversations = group(&h, "Conversations").rect();
    assert!(conversations.top() > view_bottom(&h), "opened out again: {conversations:?}");
}

/// No handle where there is nothing to give: the areas fitting as they
/// are (three areas), the Areas group closed.
#[test]
fn no_handle_where_the_areas_fit_or_are_folded() {
    let mut h = many("ui-areas-height-three", 3, (1000.0, 800.0), None);
    assert!(handle(&h).is_none(), "three areas fit");
    h.state_mut().settings.areas_height = AreasHeight::Open;
    settle(&mut h);
    assert!(handle(&h).is_none(), "three areas, opened out");
    let mut h = many("ui-areas-height-folded", 200, (1000.0, 800.0), None);
    assert!(handle(&h).is_some());
    group(&h, "Areas").click();
    settle(&mut h);
    assert!(handle(&h).is_none(), "the group closed");
}

/// While the Filter has something typed, the well of a height dragged to
/// shows what it finds in no more rows than that, and dragged past them
/// it is not opened out (it shows only some areas); opened out, what it
/// finds is laid out in the tree.
#[test]
fn the_filter_keeps_the_well_s_height_and_does_not_open_it_out() {
    let mut h = many("ui-areas-height-filter", 200, (1000.0, 800.0), None);
    h.state_mut().settings.areas_height = AreasHeight::Rows(6);
    settle(&mut h);
    // (area_190 to area_199: ten.)
    type_into_tree_filter(&mut h, "area_19");
    settle(&mut h);
    assert_eq!(well_rows(&h), 6.0, "six rows of what it finds");
    drag_handle(&mut h, 8.0);
    assert_eq!(well_rows(&h), 10.0, "as high as what it finds");
    assert!(
        matches!(h.state().settings.areas_height, AreasHeight::Rows(_)),
        "not opened out: {:?}",
        h.state().settings.areas_height
    );
    h.state_mut().settings.areas_height = AreasHeight::Open;
    settle(&mut h);
    assert!(handle(&h).is_none(), "ten rows fit");
    let last = h.get_by_label("Module Tree Rows").get_by_label("area_199").rect();
    assert_eq!(last.bottom(), group(&h, "Conversations").rect().top(), "laid out in the tree");
}

/// A height kept from a taller window (30 rows in an 800 px one) is held
/// to the fitted well, the groups under it in sight; Up from Conversations
/// goes to the last area, in sight (the well scrolled to it); an area far
/// up the well brought into view is in sight.
#[test]
fn a_height_kept_from_a_taller_window_is_held_to_the_fitted_well() {
    let mut h = many("ui-areas-height-tall", 200, (1000.0, 800.0), None);
    let fit = well_rows(&h);
    h.state_mut().settings.areas_height = AreasHeight::Rows(30);
    settle(&mut h);
    assert!(fit < 30.0, "{fit}");
    assert_eq!(well_rows(&h), fit, "no taller than fitted");
    let journal = group(&h, "Journal and Factions").rect();
    assert!(journal.bottom() <= view_bottom(&h) + 0.5, "the groups in sight: {journal:?}");
    let all = areas(&h);
    let in_sight = |h: &Harness<'_, Moonglow>, label: &str| {
        let r = h.get_by_label("Module Tree Rows").get_by_label(label).rect();
        let filter = h.get(egui_kittest::kittest::by().predicate(tree_filter)).rect();
        r.top() >= filter.bottom() - 0.5 && r.bottom() <= view_bottom(h) + 0.5 && in_well(h, label)
    };
    group(&h, "Conversations").click();
    settle(&mut h);
    h.key_press(egui::Key::ArrowUp);
    h.run_steps(2);
    settle(&mut h);
    let last = all[all.len() - 1];
    assert_eq!(h.state().tree_cursor, Some(TreeAt::Resource(ResKey::new(last, ResType::ARE))));
    assert!(in_sight(&h, &last.to_string()), "the last area in sight");
    // An area far up the well brought into view (a tab chosen).
    let far = all[40];
    h.state_mut().tree_reveal = Some((ResKey::new(far, ResType::ARE), false));
    settle(&mut h);
    assert!(in_sight(&h, &far.to_string()), "{far} in sight");
}

/// The Module panel's settled frame with 2,000 areas (a builder has
/// 1,850) fitted, dragged to 30 rows and opened out, at the top and with
/// area_1000 brought into view: the median of 60 frames each, printed
/// (`--ignored --nocapture`). Opened out costs no more than a well: rows
/// out of sight take their room only, as in the well.
#[test]
#[ignore]
fn frame_times_with_two_thousand_areas() {
    let mut h = many("ui-areas-height-perf", 2000, (1280.0, 900.0), None);
    let mut medians = Vec::new();
    for height in [AreasHeight::Fit, AreasHeight::Rows(30), AreasHeight::Open] {
        for middle in [false, true] {
            h.state_mut().settings.areas_height = height;
            h.state_mut().tree_cursor = None;
            let to = if middle { 1000 } else { 0 };
            let key = ResKey::new(areas(&h)[to], ResType::ARE);
            h.state_mut().tree_reveal = Some((key, false));
            settle(&mut h);
            h.hover_at(egui::pos2(1000.0, 500.0));
            settle(&mut h);
            // (The row brought into view is drawn, in sight.)
            let label = key.resref.to_string();
            let row = h.get_by_label("Module Tree Rows").get_by_label(&label);
            assert!(row.rect().bottom() <= view_bottom(&h) + 0.5, "{height:?} {label}");
            let mut times: Vec<f64> = (0..60)
                .map(|_| {
                    let t = std::time::Instant::now();
                    h.step();
                    t.elapsed().as_secs_f64() * 1000.0
                })
                .collect();
            times.sort_by(f64::total_cmp);
            let median = times[30];
            println!("{height:?}, {}: {median:.2} ms", if middle { "middle" } else { "top" });
            medians.push((height, median));
        }
    }
    let fit = medians[0].1.max(medians[1].1);
    let open = medians[4].1.max(medians[5].1);
    assert!(open < fit * 1.5 + 1.0, "opened out {open:.2} ms, fitted {fit:.2} ms");
}

/// A double click on the handle hides the groups under the areas (the
/// owner's ruling on 5.7.0's fixes): the areas take the room down to the
/// panel's foot, the handle a bar there with a tip that says so, the tree
/// not scrolling (the well's the one scroll bar), whatever height the
/// handle was dragged to; it is not dragged then. A double click there
/// shows the groups again, the well as it was. Kept in the settings
/// (written and read back, a restart), shown while the Filter has
/// something typed, by the Areas group's menu's Hide Other Groups too, and
/// shown again by View › Reset Layout.
#[test]
fn a_double_click_on_the_handle_hides_the_groups_under_the_areas_and_shows_them() {
    let mut h = many("ui-areas-alone", 200, (1000.0, 800.0), None);
    h.state_mut().settings.areas_height = AreasHeight::Rows(7);
    settle(&mut h);
    let at = handle(&h).expect("the handle").center();
    let grip = handle(&h).unwrap();
    let tip = tip_at(&mut h, grip);
    assert!(tip.as_deref().is_some_and(|t| t.contains("double-click to hide")), "{tip:?}");
    double_click_now(&mut h, at);
    settle(&mut h);
    assert!(h.state().settings.areas_alone, "hidden");
    let rows = h.get_by_label("Module Tree Rows");
    let shown = |name: &str| {
        rows.query_all_by(|n| n.label().is_some_and(|l| l.starts_with(&format!("{name} ("))))
            .next()
            .is_some()
    };
    for name in ["Conversations", "Scripts", "Journal and Factions"] {
        assert!(!shown(name), "{name} hidden");
    }
    assert!(rows.query_by_label_contains("other resources").is_none());
    // The areas down to the panel's foot, the handle there.
    let bar = handle(&h).expect("the handle at the foot");
    let row = mg_uikit::metrics::ROW_HEIGHT;
    assert!(view_bottom(&h) - bar.center().y < row, "{bar:?} at {}", view_bottom(&h));
    let room = (bar.center().y - group(&h, "Areas").rect().bottom()) / row;
    assert!(room > 20.0, "the room: {room} rows");
    assert_eq!(h.state().settings.areas_height, AreasHeight::Rows(7), "the height kept");
    let tip = tip_at(&mut h, bar);
    assert!(tip.as_deref().is_some_and(|t| t.contains("show the groups")), "{tip:?}");
    // One scroll bar: the tree does not scroll, the well does.
    let top = |h: &Harness<'_, Moonglow>| tree_row(h, "Module Properties").rect().top();
    let was = top(&h);
    let first = areas(&h)[0].to_string();
    let over = h.get_by_label(&first).rect();
    wheel(&mut h, over.center(), -100.0, 3);
    assert_eq!(top(&h), was, "the tree stays");
    let now = h.get_by_label("Module Tree Rows").query_by_label(&first).map(|n| n.rect().top());
    assert!(now.is_none_or(|y| y < over.top() - 2.0 * row), "the well scrolled: {now:?}");
    // Not dragged.
    let at = bar.center() + egui::vec2(0.0, -1.0);
    drag(&mut h, at, at - egui::vec2(0.0, 5.0 * row));
    settle(&mut h);
    assert!(view_bottom(&h) - handle(&h).unwrap().center().y < row, "not dragged");
    // Kept: written, read back, a restart.
    let settings = h.state().settings.clone();
    let (read, unread) = mg_ui::Settings::read_fields(&settings.saved_text()).unwrap();
    assert!(unread.is_empty() && read.areas_alone, "{unread:?}");
    drop(h);
    let mut h = many("ui-areas-alone-2", 200, (1000.0, 800.0), Some(read));
    assert!(h.get_by_label("Module Tree Rows").query_by_label_contains("Scripts (").is_none());
    // Something typed in the Filter: the groups shown, for what it finds.
    type_into_tree_filter(&mut h, "zqxw");
    settle(&mut h);
    group(&h, "Scripts");
    h.get_by_label("Clear Filter").click();
    settle(&mut h);
    assert!(h.get_by_label("Module Tree Rows").query_by_label_contains("Scripts (").is_none());
    // A double click on the bar: shown again, the well as dragged.
    let at = handle(&h).unwrap().center();
    double_click_now(&mut h, at);
    settle(&mut h);
    assert!(!h.state().settings.areas_alone);
    group(&h, "Journal and Factions");
    assert_eq!(well_rows(&h), 7.0, "as it was");
    // The menu's switch, and View › Reset Layout.
    group(&h, "Areas").click_secondary();
    settle(&mut h);
    popup_item(&h, "Hide Other Groups").click();
    settle(&mut h);
    assert!(h.state().settings.areas_alone, "the menu's");
    menu_command(&mut h, "View", "Reset Layout");
    settle(&mut h);
    assert!(!h.state().settings.areas_alone, "Reset Layout");
    // (Reset Layout folds the Left Dock at this width: unfolded again.)
    unfold_left_dock(&mut h);
    group(&h, "Scripts");
}
