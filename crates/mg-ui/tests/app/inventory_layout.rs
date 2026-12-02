//! The Inventory page of a creature, a store and a placeable (the builders'
//! requests of 2 December 2026): the wheel over the contents stays in them
//! (B), the palette and the contents side by side (A).

use crate::common::*;

/// A creature, a store or a placeable blueprint `name` of type `t`, holding
/// 40 of the game's items (a store's on its five pages, Armor, the page
/// shown, holding 32: more than its column shows), open on its Inventory
/// page in `mode` on a screen `size` large; with its key.
pub(crate) fn inventory_harness(
    mode: Mode,
    name: &str,
    t: ResType,
    size: egui::Vec2,
) -> Option<(Harness<'static, Moonglow>, ResKey)> {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return None;
    };
    let copy = format!("inv_{}", t.extension().unwrap_or("x"));
    // (A folder of each call's own: the tests run side by side.)
    static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let call = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = mg_testkit::scratch_dir(&format!("ui-inventory-layout-{copy}-{mode:?}-{call}"));
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    put_in(&mut app, mode);
    app.settings.no_inventory_warning = true;
    app.open_module(&path);
    let game = app.game.as_deref().unwrap();
    let mut items = game.resman.list(ResType::UTI);
    items.sort();
    let carried: Vec<mg_gff::Struct> = (items.iter().step_by(items.len() / 40).take(40))
        .enumerate()
        .map(|(i, r)| {
            let mut s = mg_gff::Struct::new(i as u32);
            s.set("InventoryRes", mg_gff::Value::resref(*r));
            s.set("Repos_PosX", mg_gff::Value::Word((i % 10) as u16));
            s.set("Repos_Posy", mg_gff::Value::Word((i / 10) as u16));
            s
        })
        .collect();
    let mut g = mg_gff::Gff::read(&game.resman.get_named(name, t).unwrap()).unwrap();
    match t {
        ResType::UTM => {
            let on = [32_usize, 2, 2, 2, 2].into_iter().zip([0_u32, 4, 2, 3, 1]);
            let mut pages = Vec::new();
            let mut from = 0;
            for (count, id) in on {
                let mut page = mg_gff::Struct::new(id);
                let mut held = carried[from..from + count].to_vec();
                for s in &mut held {
                    s.set("Infinite", mg_gff::Value::Byte(0));
                }
                from += count;
                page.set("ItemList", mg_gff::Value::List(held));
                pages.push(page);
            }
            g.root.set("StoreList", mg_gff::Value::List(pages));
        }
        _ => {
            g.root.set("ItemList", mg_gff::Value::List(carried));
            if t == ResType::UTP {
                g.root.set("HasInventory", mg_gff::Value::Byte(1));
            }
        }
    }
    let key = ResKey::parse(&copy, t).unwrap();
    app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "copy",
        vec![mg_edit::Edit::SetResource { key, data: Some(g.to_bytes().unwrap()) }],
    )));
    app.blueprint_pages.insert((key, mg_edit::GffPath::root()), "Inventory");
    app.actions.push(mg_ui::Action::OpenTab(Tab::Blueprint(key)));
    close_tab(&mut app, &Tab::ModuleProperties);
    app.palette_dock = false;
    let mut h = timed_harness(app, size.x, size.y);
    settle(&mut h);
    Some((h, key))
}

/// The top of the Inventory page's group (its bar's top): where the page
/// stands on the form's scroll; `None` where it is out of sight.
pub(crate) fn inventory_top(h: &Harness<'_, Moonglow>) -> Option<f32> {
    let group = format!("Inventory{}", mg_uikit::pages::PAGE_GROUP);
    h.query_all_by_label(&group).last().map(|n| n.rect().top())
}

/// The contents' Remove buttons in sight, top to bottom.
pub(crate) fn removes(h: &Harness<'_, Moonglow>) -> Vec<egui::Rect> {
    let mut r: Vec<egui::Rect> = (h.get_all_by_role(egui::accesskit::Role::Button))
        .filter(|n| n.accesskit_node().label().is_some_and(|l| l == "Remove"))
        .map(|n| n.rect())
        .collect();
    r.sort_by(|a, b| a.top().total_cmp(&b.top()));
    r
}

/// `notches` notches of the wheel down at `at`, each given its frames.
pub(crate) fn wheel_down(h: &mut Harness<'_, Moonglow>, at: egui::Pos2, notches: usize) {
    h.hover_at(at);
    for _ in 0..notches {
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, -1.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(4);
    }
    h.run_steps(30);
}

/// B: the wheel over a store's, a chest's and a creature's contents
/// scrolls them to their end and no further: 60 notches, and the
/// Inventory page stands where it stood (it went on to the next pages at
/// the list's end: the store's after 2 notches).
#[test]
fn the_wheel_over_the_contents_stays_in_them() {
    for (name, t) in [
        ("nw_storebar01", ResType::UTM),
        ("plc_chest1", ResType::UTP),
        ("nw_bandit001", ResType::UTC),
    ] {
        let Some((mut h, _)) = inventory_harness(Mode::Tabs, name, t, egui::vec2(1280.0, 800.0))
        else {
            return;
        };
        let top = inventory_top(&h);
        let rows = removes(&h);
        let row = *rows.first().unwrap_or_else(|| panic!("{t:?}: a content row in sight"));
        // (Left of the row's Remove: over the row, inside the list.)
        let at = row.center() - egui::vec2(120.0, 0.0);
        wheel_down(&mut h, at, 60);
        let after = removes(&h);
        assert!(
            after.first().map(|r| r.top()) != Some(row.top()) || after.len() != rows.len(),
            "{t:?}: the contents scrolled"
        );
        assert_eq!(inventory_top(&h), top, "{t:?}: the page did not move");
    }
}

/// The Inventory page's group: the page as it stands on the form's scroll.
fn page_rect(h: &Harness<'_, Moonglow>) -> egui::Rect {
    let group = format!("Inventory{}", mg_uikit::pages::PAGE_GROUP);
    h.query_all_by_label(&group).last().expect("the Inventory page").rect()
}

/// The first node named `label` inside the Inventory page.
fn in_page(h: &Harness<'_, Moonglow>, label: &str) -> Option<egui::Rect> {
    let page = page_rect(h);
    h.query_all_by_label(label).map(|n| n.rect()).find(|r| page.contains(r.center()))
}

/// The top of the page after Inventory (its bar), where it is drawn.
fn next_page_top(h: &Harness<'_, Moonglow>) -> Option<f32> {
    let page = page_rect(h);
    (h.query_all_by_label_contains(mg_uikit::pages::PAGE_GROUP))
        .map(|n| n.rect().top())
        .filter(|&t| t > page.top())
        .min_by(f32::total_cmp)
}

/// Whether the next page's bar shows just under the Inventory's columns,
/// which fill the view less the strip the ruling keeps (and the Status
/// Bar under the view); with what was measured.
fn next_page_in_view(h: &Harness<'_, Moonglow>) -> (bool, String) {
    let view = h.ctx.content_rect().bottom();
    let next = next_page_top(h);
    let strip = mg_ui::blueprint::COLUMN_STRIP;
    let shows = next.is_some_and(|t| t + 20.0 < view && t > view - strip - 40.0);
    (shows, format!("the next page at {next:?}, the view to {view}"))
}

/// A click on the first node named `label` inside the Inventory page.
fn click_in_page(h: &mut Harness<'_, Moonglow>, label: &str) {
    let page = page_rect(h);
    let node = h.query_all_by_label(label).find(|n| page.contains(n.rect().center()));
    node.unwrap_or_else(|| panic!("{label} in the page")).click();
    settle(h);
}

/// Whether the palette and the contents stand side by side: the first
/// content row right of the palette's Standard, not under it; with what
/// was measured, for the messages.
fn side_by_side(h: &Harness<'_, Moonglow>) -> (bool, String) {
    let standard = in_page(h, "Standard Palette").expect("the palette's Standard Palette");
    let row = *removes(h).first().expect("a content row in sight");
    let side = row.left() > standard.right() && row.top() < standard.bottom() + 150.0;
    let (page, window) = (page_rect(h), h.ctx.content_rect());
    (side, format!("Standard {standard:?}, the first row {row:?}, the page {page:?} in {window:?}"))
}

/// The window resized so that the Inventory page is `wide` points wide
/// (its group), the rest of the window as it was.
fn page_wide(h: &mut Harness<'_, Moonglow>, wide: f32) {
    for _ in 0..8 {
        let (window, page) = (h.ctx.content_rect().width(), page_rect(h).width());
        if (page - wide).abs() < 1.0 {
            return;
        }
        h.set_size(egui::vec2(window + wide - page, h.ctx.content_rect().height()));
        settle(h);
    }
    let groups: Vec<_> = (h.query_all_by_label_contains(mg_uikit::pages::PAGE_GROUP))
        .map(|n| (n.accesskit_node().label().unwrap_or_default(), n.rect()))
        .collect();
    panic!("the page never {wide} wide: {groups:?} in {:?}", h.ctx.content_rect());
}

/// A page this wide stands the two side by side, a page this narrow
/// stacks them, whether the group's width counts the page's margins or
/// not (28): 40 clear of the ruled 596 either way.
const SIDE: f32 = mg_ui::blueprint::STACKS_UNDER + 28.0 + 40.0;
const STACKED: f32 = mg_ui::blueprint::STACKS_UNDER - 40.0;

/// The ruled widths themselves, so a threshold changed by mistake fails
/// here and not only where it moves a picture.
#[test]
fn the_inventory_s_widths_are_the_ruled_ones() {
    assert_eq!(mg_ui::blueprint::STACKS_UNDER, 596.0);
    assert_eq!(mg_ui::blueprint::PALETTE_COLUMN, 260.0);
    assert_eq!(mg_ui::blueprint::CONTENTS_LEAST, 320.0);
}

/// A: a store's, a chest's and a creature's palette and contents stand
/// side by side on a page wide enough (the owner's ruling, "inventory
/// stacks under 596"), and stack, the palette over the contents, on one
/// too narrow.
#[test]
fn the_palette_and_the_contents_stand_side_by_side_where_they_fit() {
    for (name, t) in [
        ("nw_storebar01", ResType::UTM),
        ("plc_chest1", ResType::UTP),
        ("nw_bandit001", ResType::UTC),
    ] {
        let Some((mut h, _)) = inventory_harness(Mode::Tabs, name, t, egui::vec2(1280.0, 800.0))
        else {
            return;
        };
        page_wide(&mut h, SIDE);
        let (side, seen) = side_by_side(&h);
        assert!(side, "{t:?}: side by side at {SIDE}: {seen}");
        page_wide(&mut h, STACKED);
        let (side, seen) = side_by_side(&h);
        assert!(!side, "{t:?}: stacked at {STACKED}: {seen}");
        let standard = in_page(&h, "Standard Palette").unwrap();
        let row = removes(&h)[0];
        assert!(row.top() > standard.bottom(), "{t:?}: the contents under the palette: {seen}");
    }
}

/// A: the layout follows the page's width alone, never what was drawn
/// before: a store side by side, a category opened and closed, narrowed
/// to stack and widened again, side by side each time it is wide.
#[test]
fn the_inventory_s_layout_follows_the_width_alone() {
    let size = egui::vec2(1280.0, 800.0);
    let Some((mut h, _)) = inventory_harness(Mode::Tabs, "nw_storebar01", ResType::UTM, size)
    else {
        return;
    };
    page_wide(&mut h, SIDE);
    assert!(side_by_side(&h).0, "at first: {}", side_by_side(&h).1);
    for _ in 0..2 {
        click_in_page(&mut h, "Weapons");
    }
    assert!(side_by_side(&h).0, "after a category: {}", side_by_side(&h).1);
    page_wide(&mut h, STACKED);
    assert!(!side_by_side(&h).0, "narrowed: {}", side_by_side(&h).1);
    page_wide(&mut h, SIDE);
    assert!(side_by_side(&h).0, "widened again: {}", side_by_side(&h).1);
}

/// A: side by side, a palette category opened moves nothing on the
/// right, and the palette's Add Item stays in its column's view (the
/// tree scrolls inside it).
#[test]
fn a_category_opened_moves_nothing_beside_it() {
    let size = egui::vec2(1280.0, 600.0);
    let Some((mut h, _)) = inventory_harness(Mode::Tabs, "plc_chest1", ResType::UTP, size) else {
        return;
    };
    assert!(side_by_side(&h).0, "{}", side_by_side(&h).1);
    let row = removes(&h)[0];
    for branch in ["Weapons", "Bladed"] {
        click_in_page(&mut h, branch);
    }
    assert!(in_page(&h, "Longswords").is_some(), "the category opened");
    assert_eq!(removes(&h)[0], row, "the contents did not move");
    let add = in_page(&h, "Add Item").expect("Add Item");
    assert!(add.bottom() <= size.y - mg_ui::blueprint::COLUMN_STRIP, "{add:?} in view");
}

/// A: side by side, each column as tall as the view less the strip
/// (the owner's ruling, "inventory columns: fill the view less a
/// strip"): the contents' rows reach down to it, and the next page's
/// bar shows under them.
#[test]
fn the_columns_fill_the_view() {
    let size = egui::vec2(1280.0, 800.0);
    for (name, t) in [("plc_chest1", ResType::UTP), ("nw_bandit001", ResType::UTC)] {
        let Some((h, _)) = inventory_harness(Mode::Tabs, name, t, size) else { return };
        assert!(side_by_side(&h).0, "{t:?}: {}", side_by_side(&h).1);
        let rows = removes(&h);
        let (first, last) = (rows[0], rows[rows.len() - 1]);
        assert!(last.bottom() - first.top() > 0.5 * size.y, "{t:?}: rows {first:?} to {last:?}");
        let (shows, seen) = next_page_in_view(&h);
        assert!(shows, "{t:?}: the next page's bar under the columns: {seen}");
    }
}

/// A: a store's five category tabs wrap where they do not fit on one
/// row (the owner's ruling, "store tabs: wrap as now"): each in the page,
/// at the widths it stacks and stands side by side.
#[test]
fn a_store_s_tabs_wrap_inside_the_page() {
    let size = egui::vec2(1280.0, 800.0);
    let Some((mut h, _)) = inventory_harness(Mode::Tabs, "nw_storebar01", ResType::UTM, size)
    else {
        return;
    };
    for wide in [STACKED, SIDE] {
        page_wide(&mut h, wide);
        let page = page_rect(&h);
        for (_, name) in mg_rules::rows::STORE_PAGES {
            let tab = (h.query_all_by_label_contains(&format!("{name} (")))
                .map(|n| n.rect())
                .find(|r| r.top() >= page.top() && r.left() >= page.left() - 1.0)
                .unwrap_or_else(|| panic!("{name}'s tab at {wide}"));
            assert!(tab.right() <= page.right() + 1.0, "{name}'s tab {tab:?} in {page:?}");
        }
    }
}

/// A: several stores or chests edited together stand side by side as
/// one does, down to the ruled width, by the width alone.
#[test]
fn several_together_stand_side_by_side() {
    for (name, t) in [("plc_chest1", ResType::UTP), ("nw_storebar01", ResType::UTM)] {
        let tweak = |_: usize, s: &mut mg_gff::Struct, _: &mg_rules::GameData| {
            if t == ResType::UTP {
                s.set("HasInventory", mg_gff::Value::Byte(1));
            }
            let item = |i: u32| {
                let mut e = mg_gff::Struct::new(i);
                e.set("InventoryRes", mg_gff::Value::resref("nw_wswls001".parse().unwrap()));
                e
            };
            let items = mg_gff::Value::List((0..3).map(item).collect());
            match t {
                ResType::UTM => {
                    let mut page = mg_gff::Struct::new(4);
                    page.set("ItemList", items);
                    s.set("StoreList", mg_gff::Value::List(vec![page]));
                }
                _ => s.set("ItemList", items),
            }
        };
        let Some((mut h, keys)) = crate::lists_together::together(name, t, 2, "Inventory", tweak)
        else {
            return;
        };
        // (As a tab, which follows the window's width as a floating window
        // narrowed does not.)
        put_in(h.state_mut(), Mode::Tabs);
        close_tab(h.state_mut(), &Tab::Blueprints(keys.clone()));
        h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Blueprints(keys)));
        h.set_size(egui::vec2(1280.0, 800.0));
        settle(&mut h);
        assert!(side_by_side(&h).0, "{t:?}: {}", side_by_side(&h).1);
        let (shows, seen) = next_page_in_view(&h);
        assert!(shows, "{t:?}: the columns fill the view: {seen}");
        page_wide(&mut h, SIDE);
        assert!(side_by_side(&h).0, "{t:?} at {SIDE}: {}", side_by_side(&h).1);
        let (shows, seen) = next_page_in_view(&h);
        assert!(shows, "{t:?}: the next page's bar under the columns: {seen}");
        // (Narrowed and widened again: by the width alone.)
        page_wide(&mut h, STACKED);
        assert!(!side_by_side(&h).0, "{t:?} narrowed: {}", side_by_side(&h).1);
        page_wide(&mut h, SIDE);
        assert!(side_by_side(&h).0, "{t:?} widened again: {}", side_by_side(&h).1);
    }
}

/// A: stacked in a short view, the contents under the palette keep a
/// list at least 200 tall (about five rows), scrolling inside, however
/// little room the view leaves under the palette: the page brought on to
/// the next one (Lock) and back a little, the list in sight whole lays
/// out three rows of 64-point icons (at the 107 the view left, two).
#[test]
fn stacked_contents_keep_five_rows_at_least() {
    let size = egui::vec2(1280.0, 520.0);
    let Some((mut h, _)) = inventory_harness(Mode::Tabs, "plc_chest1", ResType::UTP, size) else {
        return;
    };
    page_wide(&mut h, STACKED);
    assert!(!side_by_side(&h).0, "stacked: {}", side_by_side(&h).1);
    let rail = (h.get_all_by_role(egui::accesskit::Role::Button))
        .find(|n| n.accesskit_node().label().as_deref() == Some("Lock") && n.rect().left() < 80.0);
    rail.expect("the rail's Lock").click();
    settle(&mut h);
    // (Then back up 260 by the wheel over Lock's bar: the list's foot in
    // sight, and the list whole.)
    let bar = h.query_all_by_label("Lock page").last().expect("Lock's page").rect();
    h.hover_at(bar.left_top() + egui::vec2(200.0, 10.0));
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, 260.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    h.run_steps(30);
    let rows = removes(&h);
    assert!(rows.len() >= 3, "the rows laid out: {rows:?}");
}
