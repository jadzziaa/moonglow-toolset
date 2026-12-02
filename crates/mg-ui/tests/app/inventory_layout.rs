//! The Inventory page of a creature, a store and a placeable (the builders'
//! requests of 2 December 2026): the wheel over the contents stays in them
//! (B), the palette and the contents side by side (A).

use crate::common::*;

/// A creature, a store or a placeable blueprint `name` of type `t`, holding
/// 40 of the game's items (a store's on its five pages, Miscellaneous
/// holding 13), open on its Inventory page in `mode` on a screen `size`
/// large; with its key.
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
    let dir = mg_testkit::scratch_dir(&format!("ui-inventory-layout-{copy}-{mode:?}"));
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
            let on = [8_usize, 8, 6, 5, 13].into_iter().zip([0_u32, 4, 2, 3, 1]);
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
